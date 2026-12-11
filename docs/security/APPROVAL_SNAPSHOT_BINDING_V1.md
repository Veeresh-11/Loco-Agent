# Approval Snapshot Binding v1 — Design

**Status:** Proposed prototype contract; not production authorization  
**Date:** 2026-11-24  
**Depends on:** approval-store prototype through PR #90; workspace snapshot contract v1 and OS-specific adapters

## Problem

The current approval challenge binds only the canonical `ProposedAction` digest and challenge expiry. It does not bind the exact workspace snapshot from which the proposal was derived. A path can still identify a different file object or different bytes by the time approval is consumed. The existing `WorkspaceSnapshot` already carries workspace ID, relative path, file kind, byte length, content SHA-256, and opaque adapter-derived file identity, but that binding is not included in the challenge.

This proposal adds a second, independent digest to the approval challenge. It does not make the challenge authenticated human approval; the platform-authenticator decision in [Approval Trust Boundary](APPROVAL_TRUST_BOUNDARY.md) remains unresolved.

## Required binding

A file-scoped approval must bind both:

1. **Action digest:** canonical Action Digest v1 for the complete action.
2. **Snapshot binding digest:** a domain-separated digest over the complete validated snapshot contract:
   - snapshot contract version;
   - workspace ID;
   - normalized relative path;
   - file kind;
   - byte length;
   - content SHA-256;
   - adapter-derived file identity.

The snapshot digest therefore changes if the workspace, target path, file kind, byte length, content, or opened-object identity changes. The opaque file identity is included as data; it must not be interpreted by another platform or reconstructed from a pathname.

## Canonical encoding proposal

Use a new, separately versioned encoding, not JSON serialization:

- Prefix: `LOCO-SNAPSHOT-BINDING-V1\0`.
- Strings: UTF-8 bytes prefixed by an unsigned 64-bit big-endian byte length.
- Byte length: unsigned 64-bit big-endian.
- File kind: one fixed one-byte enum tag; v1 accepts only regular files.
- Optional values: one-byte presence tag followed by the value when present.
- Hash the complete encoded byte sequence with SHA-256.
- Reject invalid snapshot contracts before encoding; missing content digest or file identity is a hard failure.

Publish fixed test vectors before treating this format as a cross-language contract. Rust is the sole verifier; TypeScript must relay the opaque digest and must not construct trusted snapshot metadata.

## Freshness and lifecycle

- The trusted capture boundary stamps a monotonic capture instant inside the Rust process. No timestamp supplied by TypeScript, Python, a provider, or a serialized snapshot is authoritative.
- Initial prototype maximum snapshot age: **30 seconds** at challenge issuance and again at challenge consumption. The challenge TTL remains independently bounded by the approval store (currently at most 300 seconds).
- The capture instant is process-local and is never persisted or compared across restarts. Existing process-epoch invalidation continues to revoke all outstanding challenges after restart.
- If monotonic time is unavailable, moves backward, or cannot be compared to the capture instant, fail closed.
- Challenge issuance stores the action digest and snapshot binding digest together. Consumption recomputes both from the current Rust-held capture and requires constant-time digest equality.
- A new capture may satisfy the challenge only if it is fresh and its full binding digest is identical. Any changed file identity, content digest, length, path, or workspace denies consumption.
- Immediately before a future write or command, Rust must acquire a fresh target/workspace snapshot again and compare it with the approved binding. Approval never freezes filesystem state.

The 30-second snapshot-age value is a conservative prototype default, not a UX or production policy decision. It should be validated against the actual review flow before release.

## Action-to-snapshot scope

V1 is deliberately limited to file-scoped actions:

- `ReadFile`: action path must exactly equal the snapshot relative path.
- `ProposePatch`: action path must exactly equal the snapshot relative path, and `expected_target_sha256` must be present and equal the snapshot content digest.
- `RunCommand`: **deny as unsupported by this file-only binding**. A single file snapshot does not represent the command's executable identity, arguments, environment, working directory, or complete input state. Command approval requires a separately versioned workspace/command-context snapshot contract.

No missing snapshot, identity-less snapshot, stale capture, mismatched path, absent patch precondition, or unsupported action may fall back to action-only approval.

## Storage and compatibility

- Add a non-null `snapshot_digest` column to the challenge record.
- Existing rows from the previous schema are invalidated by the existing process-epoch rotation; migration must not make old action-only challenges consumable.
- Keep the database row and returned challenge DTO aligned. Do not accept a caller-supplied snapshot digest as proof: Rust derives it from the captured snapshot.
- Preserve immediate SQLite transactions, one-time consumption, process-epoch checks, monotonic challenge deadlines, retention limits, and database/WAL bounds.
- Do not add a production executor or change the meaning of an `allow` policy result in this work.

## Required tests before implementation can be accepted

1. Fixed canonical snapshot-binding test vectors.
2. Changing each individual snapshot field (workspace, path, kind, length, content digest, file identity, contract version) changes the digest or fails validation.
3. Matching action and fresh matching snapshot can issue and consume once.
4. Same action with changed content digest, file identity, path, or workspace is rejected.
5. Patch action with absent or mismatched `expected_target_sha256` is rejected.
6. Read action whose path differs from snapshot path is rejected.
7. Run-command action is rejected by the file-only binding.
8. Snapshot older than 30 seconds at issue or consume is rejected; a missing/backward monotonic reading fails closed.
9. A fresh recapture with identical full binding may satisfy the challenge; a changed recapture cannot.
10. Existing replay, concurrent-consumption, process-restart, TTL, storage-capacity, and SQLite failure tests continue to pass.

## Explicit non-goals and gates

- This is not a signature, MAC, WebAuthn assertion, OS-authenticator result, or proof of human intent.
- A digest stored in local SQLite is not protected against same-user tampering. Authenticator and database ACL decisions remain separate gates.
- No generic software key, UI click, or unsigned DTO may authorize privileged operations.
- The platform-authenticator research issue #82 remains open. Same-user malware, enrollment/recovery/revocation, app/RP identity, IPC peer identity, and OS-owned user-presence semantics require independent decisions.
- No production write or command execution is enabled. Independent security review remains mandatory.


## Implementation checkpoint — 2026-11-24

PR #125 implements this prototype contract in Rust:

- `canonical_snapshot_digest.rs` provides the domain-separated, length-prefixed Snapshot Binding Digest v1.
- `CapturedWorkspaceSnapshot` records a private process-monotonic capture instant; its constructors are crate-private so callers outside the Rust crate cannot manufacture a trusted capture or set its timestamp.
- `ApprovalStore::issue` and `consume` require a captured snapshot and enforce the 30-second maximum age using the same Rust-owned monotonic clock source used by the approval store.
- The challenge DTO and SQLite row both carry the snapshot digest. Consumption verifies action and snapshot digests in constant time.
- `ReadFile` requires an exact path match. `ProposePatch` requires an exact path and a present target digest equal to the captured content digest. `RunCommand` is rejected as unsupported by this file-only contract.
- Existing action-only rows migrate with an empty snapshot digest and remain unusable; process-epoch invalidation remains in force.

Rust Core Tests [run #45367727222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45367727222) passed Ubuntu, Windows, and macOS. Contract Validation [run #45367727547](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45367727547) passed.

This is still a prototype. The store does not authenticate a human, protect SQLite against same-user tampering, or invoke a platform authenticator. A future privileged operation must reacquire and compare the target/workspace snapshot immediately before use. No production write or command path is enabled.


## Current-head code review — PR #125 lock-wait freshness correction (2026-12-06)

Reviewed PR #125 at its original exact head `13e286f29d110e96fe80e2c87a3f75954ba20da3`, including the complete snapshot-binding/store delta, canonical encoding, payload validation, migration, retention and capacity logic, tests, workflow evidence and declared base.

The review found an inherited freshness defect in `ApprovalStore::issue` and `consume`: both sampled wall-clock and monotonic time before acquiring SQLite's IMMEDIATE write transaction. A busy wait could therefore consume the challenge TTL or allow a consume operation to evaluate expiry against stale timestamps. This is the same lock-wait class already corrected in the later PR #90 approval-store source, but PR #125 had not incorporated that correction.

The branch was corrected by acquiring the IMMEDIATE transaction and checking the active process epoch before sampling clocks. Snapshot age and action/snapshot binding are checked after the lock is obtained; issue TTL, monotonic deadline and persistent cleanup cutoff are therefore based on post-lock time. Consume likewise samples time only after it owns the write reservation and has verified the active epoch.

Added deterministic two-connection SQLite busy-handler regressions:
- `consume_rechecks_expiry_after_waiting_for_immediate_transaction` holds the write lock, advances wall and monotonic clocks to the challenge deadline, then releases the waiter; consume must reject and leave the row unconsumed.
- `issue_starts_wall_and_monotonic_ttl_after_lock_wait` holds the write lock, advances both clocks while a fresh snapshot remains within the 30-second capture-age bound, and verifies the challenge expiry is computed from the post-lock clock sample.

Source/test commits: `77d64a623ab92fcc4086b1233ac04e07057562c9` (post-lock clock sampling), `70ac523aab9373efbb2714c1fa548be002a94cfb` (two-connection regression tests), and `78da567156c5c1e7feeacf213efe184bda7b0438` (test capture fix).

The original PR #125 exact-head Contract Validation #45368316728 and Rust Core Tests #45368316957 passed on `13e286f...`; these predate the correction and do not validate the current head. New exact-head CI is required.

Ancestry remains unresolved: PR #125 declares `design/approval-snapshot-binding-v1` as base; current compare is 19 ahead / 1 behind with merge base `c990d4e086f0572a7d168ed9627875903aabda27`, and GitHub reports the PR not mergeable. The current base branch has advanced since the feature branch forked. The branch also predates the latest PR #90 store changes and has a divergent relationship to `security/sqlite-storage-bounds`; do not force-rebase or merge until the stack owner reconciles the intended dependency order.

No other blocking defect was identified in the reviewed unique snapshot-binding delta. The canonical digest covers contract version, workspace, path, file kind, byte length, content digest and file identity; action/path/precondition checks fail closed; RunCommand remains unsupported; legacy action-only rows remain unusable; and persistent/in-memory capacities and database/WAL controls are explicitly bounded with the documented WAL caveat.

This remains a prototype, not authenticated human approval. Same-user SQLite tampering, platform authenticator/user presence, IPC peer identity, target revalidation immediately before any future operation, independent security review and release gates remain open. No production write or command execution is enabled.


## Current-head Coding Review — PR #125 / `security/snapshot-bound-approval-store-v1` — 2026-12-11

Reviewed the current PR #125 head `9730e5621b3219f5b84c3be992ed72fdd110f1f4`, all eight changed paths, the snapshot payload/capture type, canonical digest encoder, approval binding, SQLite issue/consume path, PR discussion, review submissions/threads, workflow lookups and live base comparisons.

### Scoped source findings

- `CapturedWorkspaceSnapshot` has private fields and crate-private constructors. Construction runs `validate_snapshot_payload`, enforcing the 10 MiB cap, exact byte length and recomputed SHA-256. The capture timestamp is set from the Rust process monotonic clock by the normal constructor; callers outside the crate cannot construct or set it. The bytes and snapshot are exposed read-only.
- The canonical snapshot digest is domain-separated with `LOCO-SNAPSHOT-BINDING-V1\0`, uses length-prefixed UTF-8 strings, a fixed file-kind tag, big-endian byte length and explicit optional-value tags. The fixed vector and field-sensitivity tests are present.
- `ReadFile` requires exact path equality; `ProposePatch` requires exact path plus a present expected target digest equal to the captured content digest; `RunCommand` fails closed as unsupported. Challenge action and snapshot digests are compared in constant time.
- Legacy action-only rows are migrated with an empty snapshot digest and process-epoch rotation invalidates old rows. Issue/consume acquire an IMMEDIATE SQLite transaction and verify the active process epoch before sampling wall and monotonic clocks. Snapshot freshness and binding are checked after lock acquisition. The two-connection busy-handler regressions described in the trust-boundary note cover consume expiry during lock wait and issue TTL beginning after lock wait.
- No new direct defect was confirmed in the scoped snapshot-bound challenge/store implementation during this review.

### Acceptance blockers and limitations

- Exact-head `pull_request` and `push` workflow lookups for `9730e5621b3219f5b84c3be992ed72fdd110f1f4` returned no runs; combined status has no contexts. The historical green Rust/Contract runs in the PR body predate the lock-wait source/test corrections and are not current-head evidence. **Exact-head CI is UNVERIFIED.**
- PR #125 remains draft/open and GitHub reports `mergeable=false`. Against its declared design base, the compare is 24 ahead / 1 behind, diverged at `c990d4e086f0572a7d168ed9627875903aabda27`. Against the live `security/sqlite-storage-bounds` branch it is 25 ahead / 8 behind, diverged at `3a86a7337d48167970d340e082e2d8d065655d13`. Do not rebase, retarget or merge from REST counts; a Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation is required.
- Formal review submissions: 0; inline review threads: 0. The single PR discussion comment is author-associated and does not constitute independent security approval.
- The snapshot's `file_identity` remains an opaque string at this abstraction. The digest binds it but does not prove OS-handle provenance or a namespaced/versioned adapter identity. That contract must be enforced by the native adapter factory/integration layer and tested across Linux/macOS/Windows before treating the digest as a trusted object identity.
- This remains a prototype, not authenticated human approval. Platform authenticator/user presence, same-user SQLite tamper protection, IPC peer identity, lifecycle/recovery/revocation, and immediate target revalidation before any future privileged operation remain separate gates. No production write or command execution is enabled.

### Disposition

**Scoped source review complete; branch not fully reviewed and not merge-ready.** The source-level snapshot binding and post-lock freshness correction look coherent in the reviewed delta, but exact-head CI, Git-enabled ancestry/resolved-tree proof, adapter identity namespace/provenance acceptance and independent security review remain open. Keep PR #125 draft/open.
