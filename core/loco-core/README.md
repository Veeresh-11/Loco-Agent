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


## Strict patch envelope follow-up

The follow-up validator prototype deliberately supports one file and one hunk only, and checks unified-diff hunk line counts. Multi-file and multi-hunk patches are rejected. This remains envelope validation, not a patch parser/application engine; tests must confirm behavior before use.


## Current-head review — PR #23 strict unified-diff proposal validation — 2026-12-06

Reviewed PR #23 at current head 6e1e381d7fbda4614b690f4242673cb3df83a075. The source diff is limited to patch_validation.rs; the README update records the review and limitations.

### Parser findings and remediation
- Hunk range parsing now validates both start and count as unsigned integers; old/new signs are enforced; zero start with nonzero count is rejected; the header must use one well-formed opening/closing delimiter pair with exactly two ranges.
- Hunk body validation counts context/deletion/addition lines against the declared old/new counts and accepts only the exact standard no-newline marker. Arbitrary backslash-prefixed metadata is rejected.
- Target path validation now rejects empty/dot/dot-dot components, control characters, trailing dot/space and Windows reserved device stems including COM¹/²/³ and LPT¹/²/³ aliases with extensions. This aligns the patch target's portable lexical policy with the snapshot request hardening.
- Regression tests cover nonnumeric starts, swapped range signs, malformed delimiters, zero start/nonzero count, arbitrary backslash metadata and nonportable target components, in addition to multi-file/multi-hunk/count mismatch cases.
- No patch application, write, authorization or race-safety is implemented. Validation does not apply a diff or prove that a later filesystem operation is safe.

### Exact-head CI and ancestry
- Contract Validation #47623311148 and Rust Core Tests #47623311098 passed on code head 07aadd48f4b25edc5ed1baf50b513adf985f315c, which included strict hunk parsing/sign/marker tests but preceded the later portable-target path tests and corrected test literals.
- Current code head 6e1e381d7fbda4614b690f4242673cb3df83a075 has no associated PR/push workflow runs or combined status checks at the time of this review. Therefore the newest path/range regressions are not yet CI-validated.
- Parent PR #22 advanced to docs-only head a646eaaaa349a34e7742c4dff287f580aa4067e5 after this branch's declared base 37ea33ffe9be17b1fdbd2bd3f4095556e376a0d7. Current comparison is 9 ahead / 1 behind, merge base remains the historical declared base, and GitHub reports mergeable=false. Reconcile the parent documentation commit and inspect the resolved tree before merge.
- No formal review submissions or inline threads were present; independent security review remains pending.

### Disposition
Source hardening changes are committed on the PR branch, but acceptance remains blocked on fresh exact-current-head Contract Validation and Rust Core Tests, parent ancestry/mergeability reconciliation and independent review. Keep PR #23 draft/open. Patch validation remains distinct from patch application, filesystem mutation, authorization and race-safe commit.
