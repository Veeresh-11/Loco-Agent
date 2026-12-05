# Rust Handle-Relative Write/Commit Authority — Design Gate

**Status:** proposed security design; no write implementation is enabled  
**Protocol baseline:** workspace protocol v2 remains read-only  
**Parent:** impl/authority-protocol-v2-session-state at 77d0c78b0e6a07685481ff47cba9a58c65ca427a

## 1. Purpose

Define the security contract required before LOCO can apply a reviewed patch to an existing workspace file. The existing Rust authority owns a process-local workspace registry and native root adapters for bounded capture. Its current protocol exposes registration, capture, revocation, policy evaluation and shutdown only. The existing patch validator validates a bounded, single-file unified-diff envelope; it is not a filesystem write API.

This document is a design gate, not authorization to add a write message or turn on a patch executor.

## 2. Current state confirmed in source

- WorkspaceRegistry owns platform adapters and their retained workspace-root handles. It exposes capture and revocation, but no mutation method.
- WorkspaceSnapshotAdapter is a read/capture abstraction. Platform implementations are not yet a common read/write capability interface.
- Linux capture uses root-relative openat2 with beneath/no-symlink/no-magiclink/no-cross-device resolution and bounded reads.
- macOS capture uses descriptor-relative acquisition with platform-specific firmlink and volume checks.
- Windows capture uses retained root/volume handles and reparse-point-aware traversal.
- Protocol v2 exposes registerWorkspace, captureWorkspaceFile, revokeWorkspace, evaluate, and shutdown; it returns capture metadata only, not bytes or OS handles.
- patch_validation.rs validates a bounded patch against a supplied base byte slice and expected digest. It does not write or commit.
- The existing architecture explicitly excludes workspace writes, patch application and command execution. The TypeScript patch writer remains disabled.

## 3. Security objective

A successful commit must replace exactly the file version that was captured, reviewed and approved, inside the same registered workspace and parent-directory identity, without following symlinks/reparse points, crossing mount/volume boundaries, or allowing a path/ancestor substitution to redirect the write.

The critical requirement is atomic conditional replacement: the kernel operation that makes the new content visible must be conditional on the destination still being the exact expected object (or on an equivalently strong OS-enforced invariant). A prior handle check followed by a pathname rename is not sufficient.

## 4. Required operation contract

A future commit request must be Rust-internal or introduced only in a separately versioned and independently reviewed protocol. It must bind all of the following:

- process-local workspace registration handle (lookup only; not authentication);
- portable workspace-relative target path;
- exact snapshot contract version, workspace identity, relative path, file kind, byte length, content digest and native file identity captured by Rust;
- canonical action/patch digest and validated single-file patch;
- Rust-owned approval challenge/consumption result, with fresh recapture immediately before commit;
- strict proposed-content and aggregate resource limits;
- an operation identifier and bounded, replay-safe lifecycle.

No caller-supplied digest, file identity, absolute path, timestamp or serialized snapshot may be accepted as proof. A UI click, policy allow, protocol handle or parent-provided hash is not authenticated approval and must not grant write authority.

## 5. Required commit sequence

1. Resolve the workspace registration inside Rust; reject unknown, revoked, expired or wrong-process handles.
2. Resolve and retain the parent directory from the retained workspace root using platform-native handle-relative traversal. Reject traversal, symlinks/reparse points, mount/volume escapes and unsupported names.
3. Open the existing target without following links; require a regular file and enforce hard-link policy. Capture its native identity and bounded bytes through that handle.
4. Require the fresh capture to match the exact Rust-owned approval binding: workspace, relative path, file identity, byte length, content digest, action digest and contract version.
5. Validate the bounded patch and compute the complete proposed bytes in memory under a hard cap. Do not stream unbounded content or partially modify the destination.
6. Stage the new bytes in the same retained parent directory, with an unpredictable exclusive temporary name, restrictive permissions and bounded writes. Flush the file before commit.
7. Commit only through an OS primitive that enforces the expected destination identity at the point of replacement. If the platform cannot provide the required conditional semantics, return a generic denial and leave the original target unchanged. Do not fall back to path-based rename, a second pathname check, advisory locks, or best-effort rollback.
8. Verify the committed object through the retained parent/root handles, flush directory metadata where supported, and clean up staging artifacts without following links.
9. Consume approval exactly once. Any ambiguous result, partial failure, identity mismatch, failed rollback, or lost commit acknowledgement must fail closed and require a fresh capture/approval; never blindly retry a possibly completed operation.

## 6. Platform proof obligations

The implementation must supply a platform-specific proof and tests for the exact primitive used. API names alone are not evidence that the operation is conditional.

### Linux
- Anchor all resolution at retained directory descriptors; use kernel-enforced beneath/no-symlink/no-magiclink/no-cross-device constraints.
- Demonstrate whether the chosen commit primitive can atomically compare the existing destination identity as part of replacement. renameat/renameat2 being directory-relative does not by itself prove compare-and-swap semantics.
- If only create-if-absent is supportable, expose it as a distinct create-only capability; it must not be described as replacement of an existing file.

### macOS
- Anchor traversal and staging to retained directory descriptors and validate firmlink/volume identity.
- Demonstrate whether the selected renameatx_np/descriptor-relative operation can enforce expected destination identity atomically. A swap/rename plus a later check is not sufficient if a concurrent actor can change the directory entry.
- Unsupported or ambiguous filesystem semantics must deny.

### Windows
- Anchor traversal to retained directory/volume handles; open components with reparse-point-safe flags and validate volume/file IDs.
- Demonstrate whether the chosen handle-based rename/replace API can atomically enforce the expected target file ID and parent identity.
- Path-based replacement APIs or a pre-check followed by replacement are not sufficient. Unsupported reparse/volume semantics must deny.

### Cross-platform
- No platform may silently fall back to TypeScript, canonicalized path strings, or a weaker pathname writer.
- Capability discovery must be explicit. The default when proof is absent is read-only.

## 7. Failure and concurrency semantics

- A stale target, parent replacement, symlink/reparse swap, hard-link substitution, mount/volume change, duplicate request, replayed approval, concurrent commit, unsupported primitive, resource-limit violation or metadata mismatch denies.
- Two commits against the same snapshot cannot both succeed.
- No write may occur before the complete proposed content has been validated and the required approval is consumed.
- The authority must distinguish a definite pre-commit denial from an ambiguous post-commit result internally, while returning non-sensitive wire errors.
- Staging files must be cleaned up safely; cleanup failure is observable in diagnostics but must not trigger a pathname fallback.
- Crash recovery must never infer approval from a leftover staging file.

## 8. Required adversarial test matrix

| Area | Required adversarial case | Required result |
|---|---|---|
| Target identity | Replace leaf after capture and before commit | Deny; replacement is untouched |
| Parent identity | Rename/replace parent after capture | Deny; no write outside retained parent |
| Link handling | Swap leaf/intermediate component to symlink or reparse point | Deny |
| Hard links | Replace target with multiply linked file where prohibited | Deny |
| Boundaries | Mount, volume, or firmlink boundary substitution | Deny |
| Content | Target bytes change but size remains equal | Digest/identity mismatch; deny |
| Concurrency | Two commits consume the same approval/snapshot | At most one commit |
| Replay | Reuse request ID, approval or workspace handle after revocation/restart | Deny |
| Resource use | Oversized patch, output, path, frame or staging file | Deny before unbounded allocation/write |
| Crash | Crash before, during and after commit acknowledgement | No blind replay; fresh capture/approval required |
| Cleanup | Staging cleanup failure or attacker-created name collision | No target redirection; fail closed |
| Platform | Required OS primitive unavailable or unsupported filesystem | Read-only denial |

Race tests must use barriers/hooks around the actual kernel commit boundary, not only probabilistic stress loops. Tests must assert both the returned decision and the exact contents/identities of every inside/outside target.

## 9. Explicitly prohibited shortcuts

- stat(path) followed by readFile(path) or rename(path).
- Open/compare a target handle, then replace a path without an atomic identity condition.
- Treating renameat, renameat2, renameatx_np, or a Windows handle rename as conditional replacement without proving that semantic.
- Rechecking the path immediately before rename and calling the sequence atomic.
- Advisory locks as protection against non-cooperating same-user processes.
- Best-effort rollback after an unverified swap.
- Returning a generic success after an ambiguous commit result.
- Enabling TypeScript patch apply/restore as a fallback.

## 10. Delivery gates and implementation order

1. Obtain independent review of this threat model and the conditional-replacement requirement.
2. Prototype the candidate OS primitives independently on Linux, macOS and Windows; record their exact documented and experimentally verified semantics.
3. If a platform cannot meet the conditional-replacement requirement, keep that platform read-only. Consider a separately scoped create-only operation only after review.
4. Define a new versioned Rust-internal commit API and typed errors only after platform proofs are accepted.
5. Implement bounded staging, commit and cleanup per platform, with adversarial tests at the kernel-operation boundary.
6. Integrate with Rust-owned approval consumption and fresh recapture; never accept parent-supplied evidence.
7. Add CI for each supported OS/filesystem combination and independent security review.
8. Only after all gates pass may a separate PR propose enabling the TypeScript UI through the Rust authority. The TypeScript writer itself must remain non-authoritative.

## 11. Acceptance criteria

This design milestone is complete when the threat model, platform proof obligations, failure semantics and adversarial test matrix have independent review approval. Implementation is a later milestone. Until then:

- protocol v2 remains read-only;
- TypeScript patch apply and backup restore remain disabled;
- no workspace write/patch/command capability is advertised or enabled;
- unsupported or unproven platform behavior fails closed.


## 12. Initial public API documentation review — 2026-12-05

This is a documentation-level capability assessment, not a substitute for platform experiments or independent review.

### Linux rename family

The Linux renameat2 documentation describes:
- RENAME_EXCHANGE: atomically exchange the two directory entries.
- RENAME_NOREPLACE: fail if the destination name already exists.

Neither documented flag expresses “replace this destination only if its current file identity equals the identity previously captured by the caller.” RENAME_EXCHANGE is an atomic namespace swap, not an identity compare-and-swap. RENAME_NOREPLACE is suitable only for a distinct create-if-absent operation. See the [Linux rename(2) manual](https://man7.org/linux/man-pages/man2/renameat.2.html).

### macOS rename family

The macOS renameatx_np documentation describes RENAME_SWAP and RENAME_EXCL, with support dependent on the mounted filesystem. RENAME_SWAP atomically exchanges names; RENAME_EXCL refuses an existing destination. The documented flags do not express an expected destination file identity. A volume reporting swap support is not evidence of conditional replacement. See the [macOS rename(2) manual](https://manp.gs/mac/2/rename) and [Apple volume swap-renaming capability key](https://developer.apple.com/documentation/foundation/urlresourcekey/volumesupportsswaprenamingkey?language=objc).

### Windows rename-by-handle family

Microsoft documents FILE_RENAME_INFORMATION_EX with a RootDirectory handle for relative destination resolution and FILE_RENAME_REPLACE_IF_EXISTS to replace an existing destination. The documented structure does not carry an expected destination file ID or compare condition. SetFileInformationByHandle acts on the source file handle, but that fact alone does not make destination replacement conditional on the previously observed target identity. See [Microsoft FILE_RENAME_INFORMATION_EX](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/4217551b-d2c0-42cb-9dc1-69a716cf6d0c), [FILE_RENAME_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info), and [SetFileInformationByHandle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle).

### Result of this first-pass research

No reviewed API description above establishes the required atomic expected-target-identity replacement. This is a bounded conclusion about the documented APIs inspected, not proof that no lower-level or filesystem-specific mechanism exists. The implementation gate therefore remains closed. The next research task is to prototype and adversarially test candidate primitives on supported filesystems, then obtain independent review of their exact guarantees. Until then, Linux/macOS/Windows remain read-only for replacement of existing workspace files; create-only semantics, if pursued, must be separately specified and reviewed.

## First-pass design review findings — PR #188 (2026-12-05)

Reviewed at exact head `abb9e0a3634d0dcbae0281283764f4b7e7c1c02b`; review comment #6201726577. The branch is a clean two-commit descendant of its declared parent `impl/authority-protocol-v2-session-state` at `77d0c78b0e6a07685481ff47cba9a58c65ca427a`. The change is documentation-only; no workflow run was returned.

The review confirms the design's strong boundaries: handle-relative traversal is not confused with conditional replacement; Linux/macOS/Windows rename APIs are not overclaimed; the future operation is bound to Rust-owned registration, fresh capture, target identity/content, canonical action digest and Rust-owned approval; adversarial race/replay/crash cases are enumerated; protocol v2 and the TypeScript patch/restore path remain read-only/disabled.

**Required clarification before implementation:**

1. Define a durable approval/commit state machine. The design must specify how Rust atomically reserves a single-use approval, records an operation ID/commit-in-progress state, and finalizes definite success, definite pre-commit failure, or ambiguous post-commit outcome. A simple consume-after-commit can leave a committed write with an apparently reusable approval after a crash; consume-before-commit can burn approval without a write. SQLite and filesystem replacement are not one atomic transaction. Prove concurrent requests cannot both reach the kernel commit boundary.
2. For each OS/filesystem, record exact API/flags, documented guarantees, tested kernel/filesystem versions, and barrier-controlled race tests proving expected destination identity is checked at the replacement operation itself.
3. Specify recovery if replacement succeeds but post-commit identity/flush/cleanup verification fails. Never report ordinary success or blindly roll back; require durable operation state and fresh capture/approval after an indeterminate outcome.

No runtime defect exists in this documentation-only PR. This is an author-associated first-pass review, not independent security approval. Keep PR #188 draft. No workspace write, patch, restore or command capability may be enabled until independent review and platform proof gates pass.


## 13. Durable approval/commit operation state machine — review remediation (2026-12-05)

This section closes the design ambiguity identified in the first-pass review. It specifies a fail-closed protocol; it does **not** claim that a database transaction and filesystem mutation are atomic or that the protocol alone solves same-user database tampering.

### 13.1 Durable records and invariants

The Rust authority must persist an operation record before entering the filesystem commit boundary. The record is keyed by a cryptographically random operation ID and binds:
- challenge ID and approval-record version;
- process/workspace registration epoch and registration identity;
- canonical target path, parent identity and expected target identity;
- snapshot contract version, content digest and byte length;
- canonical action/patch digest and proposed-content digest;
- selected platform primitive/capability version;
- creation time, state version and bounded diagnostic outcome.

The database must enforce uniqueness for both the challenge claim and operation ID. A challenge may have at most one operation claim. The operation ID is generated and owned by Rust; callers cannot choose or reuse it. State transitions use compare-and-update predicates inside SQLite transactions. The authority must use an IMMEDIATE transaction (or equivalently serialized durable claim) so competing processes/threads cannot both claim the same challenge.

The persisted database is not itself an authenticator. Local ACLs, integrity/tamper protection, rollback resistance and recovery from database replacement remain separate security requirements. If the threat model includes a same-user attacker able to rewrite the authority database, this state machine is insufficient until that storage boundary is independently solved.

### 13.2 States

| State | Meaning | Permitted next states |
|---|---|---|
| `Issued` | Valid, unclaimed challenge; no operation owns it | `Reserved`, `Expired`, `Revoked` |
| `Reserved` | One operation ID atomically claimed the challenge; no filesystem commit call has been entered | `CommitAttempted`, `Aborted` |
| `CommitAttempted` | Durable intent recorded immediately before invoking the single accepted kernel primitive; outcome may become unknowable after a crash | `Committed`, `Aborted`, `Indeterminate` |
| `Committed` | Primitive returned a documented success and required post-commit verification succeeded | terminal |
| `Aborted` | A documented pre-commit failure proves no destination mutation occurred | terminal |
| `Indeterminate` | Commit may have happened, or post-commit verification/flush/cleanup failed | terminal for this challenge; new capture and approval required |
| `Expired` / `Revoked` | Challenge cannot be claimed | terminal |

No transition from `Reserved`, `CommitAttempted`, `Committed`, `Aborted` or `Indeterminate` returns the challenge to `Issued`. A terminal operation record is retained under a bounded retention policy sufficient to reject replay and support diagnostics.

### 13.3 Required transition protocol

1. **Reserve:** after Rust validates the fresh capture, patch and approval binding, begin an IMMEDIATE transaction. Re-check challenge expiry, process epoch, registration binding, snapshot/action digests and unclaimed state using time sampled after acquiring the transaction. Insert the unique operation record and change the challenge from `Issued` to `Reserved` in the same transaction. Commit before staging/commit work proceeds. A uniqueness/conditional-update failure denies.
2. **Stage:** create and write the bounded staging object through the retained parent handle. Flush it as required. A failure before the commit attempt may transition `Reserved` to `Aborted` only after the implementation proves the target was not modified; remove staging safely. The challenge remains consumed.
3. **Arm commit:** immediately before the one kernel commit call, persist `CommitAttempted` with a compare-and-update from `Reserved`. If this durable transition cannot be confirmed, do not call the kernel primitive.
4. **Invoke once:** call the accepted conditional primitive exactly once. Never retry automatically. A documented success proceeds to verification. A documented failure may become `Aborted` only if the OS contract guarantees that this result means no replacement occurred. Any error whose mutation semantics are not definitive becomes `Indeterminate`.
5. **Finalize:** after documented success, verify the committed identity/content through retained handles and perform supported durability steps. Persist `Committed` only after those checks succeed. If verification, directory flush, cleanup, or durable finalization fails, persist/retain `Indeterminate` where possible and return a non-sensitive indeterminate result; never report ordinary success or attempt blind rollback.
6. **Recover:** on process startup, every `Reserved` record may be safely finalized as `Aborted` only if the implementation can prove no commit call can have occurred before `CommitAttempted`; otherwise fail closed. Every `CommitAttempted` record without a durable terminal state is converted to `Indeterminate`. It is never replayed, retried or inferred successful from the target pathname or a leftover staging file. The associated challenge remains unusable and a new capture/approval is mandatory.

### 13.4 Concurrency and crash properties

- The unique challenge claim plus serialized conditional update ensures at most one request obtains `Reserved`; all competitors deny before the filesystem boundary.
- Only the operation holding the durable `Reserved` → `CommitAttempted` transition may call the kernel primitive. The transition is single-use and is never reset.
- A crash after persisting `CommitAttempted` but before the syscall is intentionally indistinguishable from a crash after the syscall but before recording its result. Recovery chooses `Indeterminate`, sacrificing availability rather than risking a duplicate write.
- A crash after filesystem success but before database finalization is also `Indeterminate`; no blind replay or rollback is allowed.
- A definite pre-commit failure can be `Aborted` only where the implementation can prove the kernel commit operation was never entered. A primitive error is not presumed to be a no-op without a documented guarantee.
- Filesystem state and SQLite state are not one transaction. The protocol provides single-use reservation and conservative recovery, not cross-resource atomic commit.
- Approval is not authenticated merely because the record exists. The separate human-authenticator and storage-integrity threat-model gates remain mandatory.

### 13.5 Required deterministic tests

Add barrier-controlled tests for: two concurrent reservations of one challenge (exactly one wins); crash after reservation; crash after `CommitAttempted` but before syscall; crash immediately after syscall but before finalization; definite no-op primitive failure; ambiguous primitive error; post-commit identity mismatch; directory flush failure; cleanup failure; database busy/commit failure at each transition; replay after restart; and database record rollback/tamper assumptions.

For each test assert the durable state, challenge usability, operation-ID uniqueness, number of kernel primitive invocations, target bytes/identity, staging cleanup result and externally returned outcome. The crash-after-arm cases must end `Indeterminate` and must never invoke the primitive during recovery.

### 13.6 Acceptance status

This is a design-level resolution of the state-machine ambiguity, not implementation or proof of storage integrity. It does not close platform conditional-replacement proof, independent review, authenticated human presence, or same-user database tamper resistance. No writer may be implemented or enabled until those gates are separately accepted.


### 13.7 Durable-store requirements before implementation

The state machine depends on a durable reservation record, so the implementation must not treat a successful SQLite API return as sufficient without a pinned durability contract. Before any commit API is implemented, the storage design must:

- Pin and document the SQLite version, VFS, journal mode, synchronous setting, filesystem, and platform-specific flush behavior used by the authority.
- Require a durability mode that synchronizes the transaction log and commit record before returning success from the `Reserved` and `CommitAttempted` transitions. The implementation must explicitly configure and verify the selected settings at startup; it must not inherit ambient SQLite defaults.
- On macOS, evaluate and explicitly configure the stronger full-flush behavior where supported; on Windows and Linux, document the exact VFS flush primitive and its guarantees. A setting name alone is not evidence that the underlying device/filesystem honors the guarantee.
- Treat database creation, journal/WAL creation, checkpointing, replacement, backup, restore and directory-entry durability as part of the storage threat model. A copied or rolled-back database must not silently restore an earlier `Issued` state.
- Fail closed if the selected VFS/filesystem cannot provide the required durability contract. Do not enter the filesystem commit boundary if persistence of `CommitAttempted` is uncertain.
- Add process-crash and host/power-loss recovery tests for each supported platform/filesystem. Process termination tests alone do not prove persistence across power loss.

The required durable-commit configuration and same-user tamper/rollback defense are still **unaccepted design inputs**. The current state machine is therefore not implementation-ready.

## 14. Platform conditional-replacement proof-of-concept execution record — 2026-12-05

### 14.1 Evidence inspected in this pass

- Re-fetched PR #188 at exact head `e7a1ebf35a8bc603ef095e470e7891f3f7d4b023`. Its compare against declared parent `77d0c78b0e6a07685481ff47cba9a58c65ca427a` is 4 commits ahead / 0 behind and changes only this design document.
- Re-fetched the protocol-v2 `core/loco-core/src/patch_validation.rs`. Its module contract explicitly says it performs strict bounded diff-envelope validation only and provides no apply/write API, authorization, approval or race-resistant filesystem behavior.
- Inspected the available Rust Core Tests workflow from `ci/rust-core-tests`: it has Ubuntu, Windows and macOS runners, but currently runs only `cargo test --manifest-path core/loco-core/Cargo.toml`. It contains no conditional-replacement probe, commit-boundary barrier or expected-destination-identity assertion.
- Exact-head PR and push workflow-run lookups for `e7a1ebf35a8bc603ef095e470e7891f3f7d4b023` returned no runs. PR #188 is documentation-only, so this absence is expected and no CI result is claimed.

### 14.2 Platform result matrix

| Platform | Candidate API family reviewed | Documented expected-target identity condition | Native POC executed in this pass | Disposition |
|---|---|---|---|---|
| Linux | `renameat2(RENAME_EXCHANGE/RENAME_NOREPLACE)` | Not documented by the inspected API contract | No | Existing-file replacement remains unsupported/read-only |
| macOS | `renameatx_np(RENAME_SWAP/RENAME_EXCL)` | Not documented by the inspected API contract | No | Existing-file replacement remains unsupported/read-only |
| Windows | `SetFileInformationByHandle(FILE_RENAME_INFORMATION_EX)` | Not documented by the inspected structure/API contract | No | Existing-file replacement remains unsupported/read-only |

This pass did **not** execute native experiments on Linux, macOS or Windows. The GitHub connector can inspect source and Actions metadata but does not provide an interactive native host or workflow-dispatch capability. The available three-OS workflow does not yet contain the required experiment. It would be incorrect to report native POC success or failure based only on API documentation or an unrelated cargo-test matrix.

### 14.3 Required native experiment before any positive result

For each candidate API and each admitted filesystem, the experiment must use two independently opened target identities and a deterministic synchronization barrier immediately before the kernel replacement call:

1. Create target A and retain its identity/handle; create a staging object with proposed bytes.
2. Pause the committing process after it has captured/validated A and before the actual replacement syscall.
3. In a competing process, atomically replace the target directory entry with object B, retaining B's identity and distinct sentinel bytes.
4. Resume the committing process and invoke the candidate primitive exactly once with the previously captured expected identity for A.
5. Accept the primitive only if the kernel rejects the operation without modifying B, and the test verifies B's identity and bytes remain unchanged. A result that replaces B, succeeds based only on the destination name, or depends on a userspace re-check is a failure.
6. Repeat with the non-raced expected target, concurrent competing commits, source/destination directory swaps, crash/failure injection, and every supported filesystem/version. Record OS build, kernel, filesystem, mount options, API flags, error/result, before/after file IDs and hashes, and runner identity.

The test must exercise the exact native primitive, not Rust `std::fs::rename` as a proxy for API-specific guarantees. A passing test is necessary but not sufficient: the documented OS/filesystem contract and independent platform security review must agree with the observed behavior.

### 14.4 Task disposition

**Platform POC task: BLOCKED / NOT EXECUTED.** The documentation-level API assessment remains negative for the required identity condition, but no native experiment was run. No platform is accepted for existing-file replacement. The next executable step is to add a separately reviewed, isolated native probe and barrier-controlled tests to the three-OS workflow only after candidate APIs and safety constraints are reviewed. Protocol v2 remains read-only; TypeScript patch apply/restore remain disabled; no write capability is introduced.
