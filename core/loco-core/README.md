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


## Patch proposal validation prototype

`patch_validation::validate_patch_proposal` checks a bounded unified-diff envelope, rejects binary patches, binds the patch headers to the requested relative target, and requires the expected SHA-256 of the current target bytes. It does **not** apply the patch, write files, authorize the operation, or provide race-resistant filesystem protection. It is validation groundwork only; real patch application must use secure handle-relative/platform primitives and an authorization/approval gate.


## Current-head review — PR #22 bounded patch proposal validation — 2026-12-06

Reviewed PR #22 at exact head 37ea33ffe9be17b1fdbd2bd3f4095556e376a0d7. The patch validator is a bounded proposal-envelope prototype only.

- Confirms nonempty patch, 1,000,000-byte cap, expected SHA-256 syntax and target-byte digest equality, binary patch rejection, basic relative-target lexical checks, and binding of git/unified file headers to the requested target.
- The initial version only required the presence of diff/file/hunk headers. It did not enforce exactly one file/hunk or reconcile hunk line counts/content. Descendant PR #23 adds those strict checks and associated regressions.
- This PR permits /dev/null creation/deletion header forms (but not both simultaneously). The validator does not apply patches, write files, authorize, or prevent filesystem races. No production patch application should consume this prototype without the later strict envelope work and separate handle-relative/authorization design.
- No blocking defect found within the initial prototype's explicitly limited scope; its initial permissive hunk handling is a known gap addressed by descendant PR #23.
- Exact-head Contract Validation #44243970759 and Rust Core Tests #44243970870 passed.
- PR #22 is 4 commits ahead / 0 behind parent PR #21 head 3848db1aa6989d36ec32e7b98a2ebce1ecdc2416; merge base equals base. No formal reviews or inline threads; GitHub reports mergeable=true. Independent review pending.

Disposition: scoped prototype review complete; keep PR #22 draft/open pending independent review and full ancestry review. Patch validation remains distinct from patch application, authorization and race-safe filesystem mutation.
