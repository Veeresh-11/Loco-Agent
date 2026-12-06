# loco-core — Rust security-core prototype

This is the initial Rust policy-evaluation prototype for LOCO Agent.

## Scope (prototype only)

- Deserialize typed action proposals.
- Reject unsupported contract versions and missing IDs.
- Apply a basic relative-path syntax guard.
- Allow basic read proposals only when the prototype read policy is enabled.
- Require approval for patch and command proposals.
- Reject invalid limits and empty executable strings.

## Explicitly not implemented

- No filesystem reads or writes.
- No command/process execution.
- No canonical workspace containment.
- No symlink or TOCTOU protection.
- No cryptographic approval binding or replay prevention.
- No persistent policy, capabilities, or audit ledger.
- No IPC/sidecar.
- The read `allow` decision is only a policy prototype result and must not be wired to actual file I/O until filesystem enforcement is implemented.

## Tests

Unit tests cover the prototype decision logic and basic path syntax. Run locally from this crate:

```sh
cargo test
```

Do not treat these tests as a security certification. This is groundwork for the next milestone: filesystem-aware workspace boundary validation and approval binding.


## Bounded workspace read prototype

`workspace_fs::read_workspace_file` provides a bounded read helper with path validation, regular-file checks, metadata size precheck, and a capped read to detect growth. It is not wired into proposal execution or authorization. Path validation/open remain separate and can race; production use requires handle-relative/race-resistant OS primitives, action authorization, and approval enforcement. No write or command executor is implemented in this PR.

## Action approval binding prototype

The approval binding module hashes a Rust-serialized action and checks that a supplied challenge digest matches the action currently being evaluated, plus an expiry timestamp. Digest comparison uses constant-time equality.

Important limitations:
- Challenge IDs are caller-supplied and not guaranteed unique.
- No signature/MAC authenticates challenge or approval data.
- No replay/one-time consumption store exists.
- Caller-provided time is trusted input; a trusted clock must be provided.
- The Rust serde JSON representation is not a cross-language canonical JSON format. Python/TypeScript must not independently compute this digest until canonical serialization is standardized.
- This is not yet connected to action execution.

This provides a binding-validation prototype, not a complete approval system.


## Audit event DTO

`audit_event` provides typed v1.0 audit metadata and bounded scalar `details` validation (32 keys, 128-byte keys, 2,000-byte string values). Call `AuditEvent::validate()` before serialization/storage. It is not a redaction engine and scalar fields can still contain secrets; sensitive-value filtering is a separate required layer.


## Current-head review — PR #21 typed Rust audit-event DTO — 2026-12-06

Reviewed PR #21 at exact head 3848db1aa6989d36ec32e7b98a2ebce1ecdc2416. The four-file diff adds the Rust AuditEvent DTO, serde wire representation, bounded metadata validation/tests and README scope note.

### Source review
- DTO enums and camelCase fields provide a typed v1.0 event representation. Details are restricted to scalar String/Number/Boolean/Null values in a BTreeMap; validation caps detail count, keys/strings, identifiers, reason codes and action digest format.
- Tests cover serialization, valid event, too many details, malformed digest, oversized string and explicit non-redaction behavior.
- The README correctly states this is metadata only: no redaction, trusted time, durable append-only storage, tamper-evident chain or authorization is provided.
- **Known Rust/schema parity gaps on this historical head:** identifier/detail key/string limits use UTF-8 byte length rather than JSON Schema character-count semantics; Rust deserialization ignores unknown top-level fields by default; Option fields accept explicit null even if the schema only describes absence; occurredAt is an unconstrained String with no timestamp syntax validation. These are not hidden: descendant PR #181 later adds Unicode character-count parity, deny_unknown_fields, optional-null schema parity and bounded RFC3339 syntax/calendar validation.
- AuditScalar::String and details are not redacted or classified. A syntactically valid scalar may contain secrets; callers must apply a separate minimization/redaction policy.
- No blocking defect beyond the recorded contract parity gaps for this initial DTO milestone. Do not accept this branch as the final cross-language audit contract.

### Validation and ancestry
- Exact-head Contract Validation #44243653510 and Rust Core Tests #44243653436 completed successfully.
- PR #21 is 4 commits ahead / 0 behind parent PR #20 head 88fe60f2e32e28dbf26ff6da061050a2ec15a500; merge base equals declared base. PR #20 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped DTO review complete with known parity gaps tracked to descendant PR #181. Keep PR #21 draft/open pending integrated schema parity, independent security review and full ancestry review. The DTO is not a redaction, storage, trusted-time or authorization boundary.
