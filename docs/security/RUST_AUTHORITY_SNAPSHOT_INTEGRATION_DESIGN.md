# Rust Authority Snapshot Integration — Design and Gate

**Status:** Design checkpoint; implementation is not authorized by this document  
**Base:** PR #128 native-platform + snapshot-approval integration  
**Scope:** Read-only, proposal-evaluation sidecar boundary  
**Security posture:** Fail closed; no workspace writes or command execution

## 1. Current implementation facts

The current `loco-authority` stdio process accepts a `hello`, `evaluate`, and `shutdown` message. The evaluate request contains an `ActionProposal`; the handler calls the pure `evaluate()` policy function and returns a decision. It does not open a workspace root, invoke a snapshot adapter, or call `ApprovalStore`.

The native snapshot adapters are separate Rust APIs. They acquire a retained root handle and expose `capture()` through `WorkspaceSnapshotAdapter`. The captured value carries private snapshot bytes and a Rust-process monotonic capture instant. The approval store accepts `ProposedAction` plus `CapturedWorkspaceSnapshot`, not an untrusted serialized snapshot DTO.

The current TypeScript sidecar client sends proposal-evaluation messages only. Its documentation correctly says an `allow` result is not an execution capability.

Consequently, the approval prototype is not yet in the production request path. This is an intentional gap, not a partially completed authorization path.

## 2. Trust-boundary gaps to close before wiring

1. **No workspace-root registration protocol exists.** A proposal path is not a workspace root and must never be used to infer one.
2. **No Rust-owned workspace registry exists.** The authority process needs to own the adapter and retained root handle for the lifetime of the registration.
3. **No capture-to-approval call path exists.** The authority handler currently does not call an adapter or `ApprovalStore::issue/consume`.
4. **Wire and internal action types differ by layer.** The request contains `ActionProposal`; approval binds its `ProposedAction`. The conversion must preserve the exact action and must not drop fields.
5. **The approval wire DTO is not yet aligned with snapshot binding.** The current `ApprovalChallengeContract` exposes action digest and expiry, but the snapshot-bound challenge also carries a snapshot digest. Any future DTO change needs a versioned contract decision; the TypeScript side must treat digests as opaque.
6. **A policy decision is not authority to perform I/O.** Existing `allow` for a basic read is a policy result only. It must not trigger a read, patch, or command in the extension or sidecar.
7. **Capture is not an atomic filesystem snapshot.** Adapter metadata checks and content hashing detect important changes but do not freeze a file against concurrent mutation. A future operation must reacquire immediately before use and compare the full binding.

## 3. Proposed staged architecture

### Stage A — Rust-owned workspace registration (design and tests first)

- Registration must be an explicit, separate protocol operation; never derive a root from `ProposedAction.path`.
- The caller supplies only a candidate root selected through the host's explicit workspace-selection/trust flow. That path is untrusted input, not proof of identity or authority.
- Rust validates the candidate and creates the platform-specific adapter, retaining its opened root handle in an in-process registry.
- Rust generates an unpredictable, process-local workspace handle identifier. Subsequent capture requests refer to that identifier, not a caller-supplied root path.
- Unknown, expired, revoked, or process-restarted handles fail closed. Handles are never serialized as filesystem paths or persisted as reusable capabilities.
- Registration must enforce an explicit maximum number of roots, identifier length limits, and deterministic cleanup on shutdown.
- A successful registration means only that Rust retained a root handle. It does not mean the caller is authenticated or that a proposal is approved.

**Important limitation:** This process-local handle is an object reference inside the sidecar protocol, not a defense against arbitrary same-user malware or a substitute for platform-authenticator evidence. The existing platform-authenticator research gate remains separate.

### Stage B — Rust-owned capture operation

- Capture requests contain a registered workspace handle, normalized relative path, and bounded byte limit.
- Rust resolves the handle from its registry and invokes the platform adapter; it never accepts caller-provided file identity, file kind, content digest, capture time, or serialized snapshot as trusted data.
- The adapter-created `CapturedWorkspaceSnapshot` remains inside Rust. Only bounded, explicitly necessary display data may be returned to the parent; raw snapshot metadata must not be accepted back as authority.
- The capture API is file-only for v1. Command actions remain unsupported.
- Any platform without a validated adapter or required primitive returns a hard denial. No portable pathname fallback is permitted.

### Stage C — Approval challenge lifecycle

- Convert `ActionProposal.action` to the exact internal `ProposedAction` without changing any field.
- For file-scoped actions, require a fresh adapter capture and call `ApprovalStore::issue(action, capture, ttl)`.
- The challenge binds the canonical action digest and snapshot-binding digest. The store owns freshness, expiry, one-time consumption, and process-epoch checks.
- Any user-confirmation/authenticator ceremony must be designed as a separate authenticated protocol. A UI click or a returned challenge is not human approval.
- At consumption, Rust must obtain a fresh capture from the registered root and require the complete snapshot binding to match. A caller-supplied digest is never evidence.
- A changed path, workspace, file kind, byte length, content digest, file identity, stale capture, missing identity, or unsupported action denies.
- Challenge consumption does not authorize execution. It only records successful verification of this prototype binding.

### Stage D — Policy and protocol semantics

- Keep policy evaluation pure and separate from acquisition and approval verification.
- Preserve the existing `decision` semantics. In particular, `allow` remains a policy result and must not imply that a read was performed or that an executor may run.
- Introduce explicit response fields or message types for capture and approval lifecycle only after the versioned protocol contract is reviewed.
- If the wire approval DTO changes, publish a new contract version or a documented backward-compatible extension. Include `snapshotDigest` only as opaque display/transport data; never accept it back as proof.
- Keep stdout exclusively for bounded protocol frames and stderr for diagnostics. Continue rejecting unknown fields, duplicate request IDs, oversized frames, and invalid state transitions.

## 4. Required negative and lifecycle tests

### Registration
- Reject empty, relative, symlinked, unsupported, or otherwise invalid roots.
- Reject unregistered and fabricated workspace handles.
- Verify handles are process-local, bounded, revoked on shutdown, and invalid after restart.
- Verify the root handle remains bound to the originally opened object if the display pathname is renamed or replaced.
- Verify platform-specific fail-closed behavior when required kernel primitives are unavailable.

### Capture
- Reject traversal, absolute paths, symlinks/reparse points, hard links where the platform policy forbids them, directories, special files, oversized files, and mount/volume boundary escapes.
- Reject a capture whose content length or digest does not match the captured bytes.
- Reject stale captures and monotonic-clock failures.
- Verify no TypeScript-supplied metadata can enter the trusted capture object.

### Approval
- Issue and consume with the same action and full snapshot binding exactly once.
- Reject changed workspace ID, relative path, file kind, byte length, content digest, file identity, and contract version.
- Reject read path mismatch and patch target digest absence/mismatch.
- Reject `RunCommand` under the file-only contract.
- Reject replay, concurrent double-consumption, expired challenges, restart-epoch mismatch, storage errors, and capacity exhaustion.
- Verify a fresh identical recapture can match only when all binding fields are identical; changed recapture denies.

### Protocol / authority
- Reject capture or approval messages before handshake, after shutdown, with duplicate request IDs, unknown fields, invalid handles, and oversized frames.
- Verify a policy `allow` never causes a filesystem read, write, patch, or command.
- Verify no response or client-side API exposes an execution-capability token.
- Verify unsupported platforms and missing adapters deny without fallback.

## 5. Explicit non-goals and release gates

- No workspace write, patch application, process launch, or command execution.
- No claim of authenticated human approval.
- No claim that the parent extension's self-reported name/version authenticates its process.
- No claim that local SQLite is protected against same-user tampering.
- No generic software key, UI click, or policy `allow` may authorize privileged operations.
- No cross-platform fallback from native handle-relative acquisition to pathname-based access.
- Independent security review and the platform-authenticator decision remain mandatory before any privileged executor is considered.

## 6. Implementation order

1. Review and accept this trust-boundary design.
2. Add Rust-only registry types and unit tests without changing the stdio protocol.
3. Add a narrowly scoped registration/capture protocol proposal and contract tests.
4. Integrate adapters into the authority process behind explicit protocol states; keep the registry and captures Rust-owned.
5. Integrate approval issuance/consumption using fresh adapter captures; do not return execution authority.
6. Add cross-platform CI and adversarial lifecycle tests.
7. Obtain independent security review before considering any executor.

**Acceptance criterion for this milestone:** the sidecar can register a selected workspace root, retain it in Rust, capture a file through the platform adapter, and bind an approval challenge to that capture — while still performing no file read on behalf of a proposal, no writes, and no command execution.

## Current implementation alignment and review — 2026-12-08

This design remains a staged target, not an implemented authority path. The live `loco-authority` binary still accepts only `hello`, `evaluate`, and `shutdown`; its evaluate branch calls the pure policy function and does not invoke the workspace registry, native adapter factory, snapshot adapters, or approval store. The process-local registry (PR #130) and platform adapter factory (PR #131) exist on separate branches, but are not yet wired into the sidecar.

### Blocking source findings before issue/consume integration

1. **Capture freshness is sampled after acquisition.** The Linux, macOS and Windows adapters call `CapturedWorkspaceSnapshot::new(...)` after reading the file. `new` assigns `process_monotonic_now()` when the payload object is constructed, while ApprovalStore enforces a 30-second maximum age. A slow acquisition therefore starts its freshness budget only at completion. Capture monotonic start before opening/reading, pass the timestamp through `new_at`, and add deterministic delayed-acquisition tests on all three adapters.
2. **Challenges are not bound to a workspace registration.** SQLite `approval_challenges` stores challenge ID, action digest, snapshot digest, expiry, consumed timestamp and process epoch; it has no registration identifier. Registry `revoke()` drops its adapter entry but cannot invalidate associated stored challenges. Add a Rust-owned registration ID, persist/check it with each challenge, and invalidate challenges atomically on revoke, replacement, session EOF and shutdown. Add re-register-same-root and concurrent revoke/consume tests.
3. **The authority integration path is absent.** Keep adapter factory/registry registration, capture, and approval issue/consume as explicit sequential milestones. Do not use a proposal path as a root-selection input or return caller-provided snapshot metadata to Rust.
4. **Version and error semantics remain gates.** Preserve protocol 2.0; require explicit fail-closed 2.1 capability negotiation before accepting new messages. Normalize unknown, expired and consumed challenge outcomes, and ensure a binding mismatch is checked before the single-use state transition.

These findings do not change the intended separation between binding verification and authenticated human approval. A successful registry lookup or binding check is not human approval, a read result, or execution authority. Platform authenticator, IPC peer identity, SQLite tamper resistance, native filesystem acceptance, and independent review remain separate gates.

### Review evidence and disposition

- Scoped source/design review completed against PR #129 head `17ab28990bda36fd223cecf7e543ddd40bd1251b` on 2026-12-08.
- PR #129 is documentation-only, so no runtime CI result is applicable to this commit.
- The sidecar, registry and factory findings above are source alignment observations, not a claim that the three components were integrated or independently certified.
- Keep PR #129 open/draft until blockers are addressed and an independent security reviewer accepts the design. No workspace writes, patch application, command execution, authenticated approval or execution tokens are enabled.


## Follow-up status and source alignment review — 2026-12-09

The 2026-12-08 blocker list above is historically accurate for the source tree inspected at PR #129 head `17ab289...`, but it must not be read as a description of the newest candidate implementation across all branches.

### Re-check against this branch's current source

- This branch's current authority executable remains protocol 1.0 and accepts only the hello/evaluate/shutdown lifecycle. Its evaluate path invokes the pure policy evaluator; it does not call the workspace registry, snapshot adapter or ApprovalStore. The ApprovalStore on this branch still samples clocks and checks snapshot freshness before acquiring the SQLite IMMEDIATE transaction, and its challenge rows are not registration-bound.
- This branch's `WorkspaceSnapshot` module is a metadata contract only; it explicitly does not acquire or read files. It is not a substitute for the native adapters.
- The current branch head is `f0066ed5043c013f40aca578026d3f83f460e6c7`. Its latest commit changes this design document only. Compare against live `main`: 452 ahead / 129 behind, diverged at merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. This is not a safe integration or resolved-tree claim.

### Newer candidate implementation on a separate branch

- PR #201 (`integration/v21-approval-snapshot-freshness`) now contains a candidate implementation of the previously identified freshness and registration-lifecycle fixes: it samples clocks after acquiring the SQLite write reservation; timestamps snapshot acquisition before native capture on Linux/macOS/Windows; resolves opaque wire handles to Rust-owned registration-generation IDs; and invalidates registration-bound challenges on revoke/session cleanup.
- PR #201 remains draft/open and is not integrated into this branch or `main`. Its current head is `ae4dfb7a6cf91b5b53244a1eb029c844eed1a0f0`. TypeScript CI #48274299126 and Contract Validation #48274299232 pass for that exact head. Rust Core Tests #48274299148 was re-run as attempt 2 after its macOS 26 job was cancelled on attempt 1; all nine platform jobs now pass, including rerun macOS 26 job #148327482069. The workflow run now concludes success on exact head `ae4dfb7...`. This establishes candidate CI green, not independent security approval or merge readiness.
- This branch's design document should therefore be treated as a staged design and historical blocker record, while PR #201 is a separate implementation candidate undergoing validation and independent review.

### Review disposition

The latest documentation-only commit and the current source alignment were reviewed in scope. No new defect was found in the added documentation text itself; however, the historical statements above are now superseded by the separate #201 candidate for two of the blockers. The full inherited branch diff, commit ancestry and resolved tree have not been independently audited. Keep this branch's review status **SCOPED REVIEW ONLY — FULL BRANCH REVIEW PENDING**. Do not merge or delete it based on this review. No authenticated human approval, workspace write, patch, or command authority is enabled.

## Current-head design review — 2026-12-14

- Re-reviewed PR #129 at live head `48daea4fa07eeb5a415acd0b3a6166eaf10d1d1d`. Its only changed path is this design document; no runtime implementation or protocol behavior is changed by PR #129.
- The staged separation remains appropriate: explicit workspace selection, Rust-owned handles/captures, policy `allow` remains non-authorizing, and no filesystem write, patch, or command capability is proposed.
- **Correction to the design's implementation facts:** the statement that the current captured value carries a trustworthy monotonic capture instant must not imply that the 30-second freshness budget starts before acquisition. The concrete adapters currently construct `CapturedWorkspaceSnapshot` after reading, and its constructor samples the clock at construction. Capture-start must be sampled before native acquisition, carried through the read, and captures taking more than 30 seconds must fail. The constructor must not replace the start instant with a completion timestamp.
- **Registration lifecycle gate:** PR #130 now adds a separate process-local registry, but it is not integrated into the sidecar or ApprovalStore. Its random handle is not a registration-generation binding in the challenge record; revoke drops the adapter but does not invalidate persisted challenges. Require generation-bound challenges and atomic invalidation on revoke/replacement/session EOF/shutdown.
- **Adapter provenance and identity gates:** PR #130 accepts a public `WorkspaceSnapshotAdapter` trait implementation and does not seal registration to platform-native factory products. Snapshot file identity also remains an opaque string without enforced platform namespace and identity-format version. Seal/restrict registration and use a typed identity domain/version with cross-platform collision vectors.
- **Protocol sequencing:** no workspace registration/capture/approval protocol is implemented by PR #129 or #130. Preserve explicit protocol-version negotiation, bounded wire handle parsing, fail-closed state transitions, and no caller-supplied snapshot metadata. A registry handle is not authentication, human approval, or execution authority.
- Exact-head PR #129 workflow lookups for `pull_request` and `push` returned no runs; no formal reviews or inline review threads exist. This is a documentation-only PR; no runtime CI pass is claimed.
- Declared-base comparison is 5 ahead / 1 behind, diverged at `14ce4d420c401d3e5ddf4e1983e7816de8974444`; comparison with `main` is 455 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. These are ancestry indicators, not a resolved-tree/merge proof.
- **Disposition:** scoped design review complete with blocking implementation-alignment requirements. Keep PR #129 open/draft; do not treat the design or separate #130/#131 components as integrated authority. Independent security/platform review and Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation remain outstanding. No privileged operation is enabled.


## Current-head continuation review — PR #129 and dependent v2.1 implementation branches — 2026-12-14

### PR #129 design review
Re-reviewed PR #129 / `design/rust-authority-snapshot-integration` at head `f0da7268a0a33a9bb1ad5d346403fc6ebfb82cda`. It remains a one-file, documentation-only design PR; there are no exact-head pull_request/push workflow runs or combined status contexts, and formal review submissions / inline threads are empty. No CI pass is claimed for this documentation branch.

The architecture separation remains sound: selected-root registration is explicit; proposal paths do not select roots; snapshot bytes/metadata stay Rust-owned; policy `allow` is not a read/execute capability; and the milestone does not authorize writes, patches or commands.

### Updated component and integration evidence (not merged into PR #129 or main)
- **Registry PR #130:** bounded process-local registry and random opaque handles. **Factory PR #131:** platform-specific adapter construction. These branches are separate, draft/open and not in #129's base.
- **Protocol PR #151:** separate v2.1 handshake, registration/capture/revoke and challenge issue/consume protocol; 2.0 default is retained in the client. It is still an unmerged component branch.
- **Registration-generation PR #194:** adds a Rust-minted generation ID distinct from the wire handle; stores/uses it for issue/consume/revoke; invalidates registration-scoped challenges on EOF/shutdown; and orders revocation so store invalidation must succeed before the registry drops the adapter. Storage failure retains the adapter and challenge (tested via injected SQLite delete failure). This branch is still draft/open and non-mergeable.
- **Freshness/stack PR #201:** current reviewed branch `integration/v21-approval-snapshot-freshness` at head `c1280d0a7069a048d99230808762083a7d7418dd`. Its Rust source adds the pre-acquisition shared wrapper for Linux/macOS/Windows and post-lock ApprovalStore time/freshness checks; the registry stores Rust-minted registration IDs; and EOF / shutdown invalidates registration-bound challenges. The sidecar dispatches explicit v2.1, uses registration IDs internally for challenge issue/consume, and keeps `bindingVerified` separate from human approval/execution.
- PR #201 has earlier scoped COMMENTED reviews recorded by the author on December 12, not independent security approval; no inline threads exist. The exact currently re-fetched head must be validated against exact-head workflow runs before relying on any older CI records. A separate real-process restart/re-registration regression remains required; fake-child tests do not prove old wire handles fail across a real authority process replacement.

### Remaining implementation blockers and design corrections
1. **Identity namespace/version remains open across the latest branches.** `WorkspaceSnapshot` still holds a single `file_identity: Option<String>`; `validate_contract` only checks it is non-empty. The canonical snapshot digest binds the string but has no platform/adapter namespace or identity-format-version field. Linux and macOS use the same `dev:<device>:ino:<inode>:captured_len:<length>` shape. Require a typed/validated identity domain and format version, include both in canonical encoding, reject unknown domains, and add cross-platform collision and format-version vectors.
2. **Snapshot digest API remains broader than its trust claim.** `canonical_snapshot_binding_digest(&WorkspaceSnapshot)` is public and accepts bare metadata without validating captured bytes/provenance itself. Current approval-store call paths pass a validated `CapturedWorkspaceSnapshot`, so this review did not confirm a direct store bypass. Still narrow the digest function to the validated captured type or make it private to the binding path to prevent future misuse.
3. **Do not revert to legacy completion stamping.** `CapturedWorkspaceSnapshot::new` still stamps the current time at construction; the newer native adapters use `capture_snapshot_with_start_time` to carry a pre-acquisition instant through the read. Make the wrapper/sealed provenance path mandatory, restrict the completion-time constructor, and retain deterministic >30-second acquisition tests plus the post-SQLite-lock freshness tests.
4. **Revoke order matters.** Older protocol-v2.1 candidate source removes the registry adapter before clearing registration challenge state. The PR #194 correction and the later PR #201 current source must keep store invalidation successful before adapter removal. In particular, when invalidation fails, retain the adapter and fail closed; test this through the actual handler and injected SQLite failure.
5. **Registration handles are not authentication.** A handle/generation only scopes local registry/challenges. It does not authenticate the parent process or the human, and the binding result is not an execution grant.
6. **Real-process lifecycle proof remains a release gate.** Spawn process A, register and retain a handle, terminate A, spawn process B, prove the old handle is rejected, re-register, and complete fresh capture/challenge lifecycle. No request replay across the process boundary.
7. Platform authenticator/user presence, same-user malware model, IPC peer identity, local SQLite same-user tamper protection, target revalidation immediately before any future operation, native platform support matrix, independent security review, and Git-enabled resolved-tree audit remain separate gates.

### Current ancestry and disposition
- PR #129 declared parent `integration/snapshot-approval-native-stack` now compares **6 ahead / 2 behind**, diverged at `14ce4d420c401d3e5ddf4e1983e7816de8974444`. The PR #128 branch was updated with its own review note after the recorded parent SHA; this is a live divergence, not a merge proof.
- PR #129 vs `main`: **456 ahead / 146 behind**, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`.
- PR #201 vs its declared v2.1 base: **146 ahead / 1 behind**, diverged at `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`. PR #201 vs PR #194: **123 ahead / 2 behind**, diverged at `5970c6492bd0d89cdaf7931812891d754d6eb224`. These REST counts do not replace a Git-enabled ordered-parent/unique-commit/resolved-tree audit across all parents.
- Keep PR #129 and implementation stacks open/draft. No merge, rebase, retarget, branch deletion or PR closure is authorized by this scoped review. No production read/write, patch or command authority is enabled.

**Disposition:** PR #129 design review is scoped complete; the design remains a useful target, but implementation acceptance is partial and release-blocked. Maintain explicit separation between component branches, integration candidates and `main`.
