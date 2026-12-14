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

## Current-head registry implementation review — 2026-12-14

### Scope and evidence

- Reviewed PR #130 / `security/rust-workspace-registry-v1` at exact head `4142b0dd89fab1dff745865104d4f4aefe9c9ee1`.
- Complete unique diff: `core/loco-core/src/lib.rs`, new `core/loco-core/src/workspace_registry.rs`, and this design document. The runtime delta is a Rust in-process map that owns boxed snapshot adapters, mints 256-bit random hex lookup handles, enforces a 16-entry limit, routes capture requests through the retained adapter, and drops an adapter on explicit revoke.
- Exact-head Contract Validation run #45431484151 and Rust Core Tests run #45431484166 completed successfully. These are candidate CI results only; they do not establish independent security acceptance or end-to-end sidecar integration.
- Formal PR reviews: 0. Inline review threads: 0. PR #130 remains draft/open and GitHub reports non-mergeable.

### Findings and required corrections

1. **Registration is not bound to approval challenges.** The registry's opaque handle is only a map key. It is not persisted or passed to ApprovalStore, and revoke only removes the adapter. A challenge issued against a registration can therefore remain in the store after that registration is revoked or replaced. Add a Rust-owned registration-generation ID to the capture/approval path and challenge record; atomically invalidate/check it on revoke, replacement, session EOF and shutdown. Test re-register-same-root and concurrent revoke/consume races.
2. **The adapter trait is not sealed at the registry boundary.** `WorkspaceSnapshotAdapter` is a public, externally implementable trait and `WorkspaceRegistry::register` is public and accepts any boxed implementation. The documentation says the registry should retain a platform-native adapter constructed through explicit host selection, but this invariant is not enforced by the type/API boundary. Seal the trait or restrict registration to a crate-private/factory-owned path that can only accept approved native adapter implementations; add compile/API-boundary tests.
3. **Capture freshness remains completion-stamped.** The registry delegates to `adapter.capture` without establishing a capture-start instant. Its test adapter calls `CapturedWorkspaceSnapshot::new`, which samples monotonic time at construction. This does not fix the previously identified Linux/macOS/Windows adapter behavior: start time must be sampled immediately before acquisition, carried through the read, and acquisition duration over 30 seconds must fail. Add deterministic delayed-acquisition tests at the adapter boundary.
4. **Adapter identity namespace/version remains unenforced.** The registry accepts the generic snapshot adapter contract and does not require a platform/adapter namespace or identity-format version. The test adapter's `test-device:inode:1` identity demonstrates only a non-empty opaque string. Require a typed/sealed identity domain and format version, with cross-platform collision and version-change vectors.
5. **Lifecycle limits are incomplete.** The 16-entry capacity and process-local random handles are useful, but there is no session ownership/expiry or protocol-level handle-length/format validation in this PR. Define which authority session owns a registration and ensure session EOF/shutdown revokes it; enforce bounded wire parsing before constructing/looking up handles. The process restart naturally clears this in-memory map, but that alone does not invalidate persisted ApprovalStore challenges.
6. **Tests do not prove adapter destruction or per-registration isolation.** Add a drop-observer test proving revoke and registry drop release the retained adapter/root handle. Current fake adapters use identical workspace and identity strings, so add tests that prove a handle can only route to its own registered adapter and cannot be confused with another registration.

### Scope and integration disposition

- PR #130 does not change the stdio authority handler or protocol, does not add workspace-root construction, and does not connect registry revoke to ApprovalStore. PR #131's factory is a separate branch; the registry and factory are not yet one integrated, reviewed path.
- The registry is a process-local object reference, not an OS capability, authenticated user identity, human approval, or execution token. Policy `allow` remains non-authorizing.
- Comparison against PR #129's live branch: 2 ahead / 3 behind, diverged at merge base `17ab28990bda36fd223cecf7e543ddd40bd1251b`. Comparison against PR #128's current branch: 3 ahead / 1 behind, diverged at merge base `14ce4d420c401d3e5ddf4e1983e7816de8974444`. PR #130's ancestry is not a resolved-tree or safe-merge proof; a Git-enabled ordered-parent/unique-commit/resolved-tree audit remains mandatory.
- PR #129 itself remains documentation-only at head `48daea4fa07eeb5a415acd0b3a6166eaf10d1d1d`; its declared-base comparison is 4 ahead / 1 behind and its comparison to `main` is 454 ahead / 146 behind, both diverged. No exact-head workflow runs, formal reviews or inline threads were found for #129.
- Keep PR #130 and #129 open/draft. Do not wire registry/approval operations into the sidecar until the registration binding, sealed adapter provenance, capture-start timing, identity namespace/version, lifecycle and protocol gates are closed and independently reviewed. No filesystem writes, patch application, backup restore, or command execution is enabled.
