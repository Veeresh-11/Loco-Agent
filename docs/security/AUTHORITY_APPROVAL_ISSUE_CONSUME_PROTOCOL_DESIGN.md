# Authority Approval Issue/Consume — Protocol Design

**Status:** Proposed wire contract; implementation gate only  
**Date:** 2026-11-25  
**Base:** Authority registration/capture protocol v2 stack (#132–#138)

## 1. Current state

The versioned registration/capture protocol is already implemented in the open draft chain: #132 design, #133 strict DTOs, #135 Rust session and handlers, #136 TypeScript client, #137 adversarial handler tests, and #138 path parity. Exact-head CI was green for the DTO, Rust handler/session, TypeScript client, adversarial Rust/contract tests, and TypeScript parity commits. These PRs remain unmerged and require dependency-order review.

The Rust `ApprovalStore` already exposes `issue(action, captured_snapshot, ttl)` and `consume(challenge_id, action, fresh_snapshot)`. It binds canonical action and snapshot digests, checks freshness/expiry, enforces single-use consumption and process-epoch invalidation. It is not wired into the v2 handler.

The v2 capture handler intentionally discards captured bytes and trusted metadata, returning only a capture acknowledgement and byte length. TypeScript must not provide snapshot metadata back to Rust.

## 2. Critical distinction: binding is not human approval

This milestone must not claim authenticated user approval. There is no platform-authenticator assertion verification in the current authority.

Keep three separate events:

1. **Issue binding challenge:** Rust captures the file via the registered native adapter and stores a challenge bound to the exact action and snapshot.
2. **Authenticate user intent:** a future, separately reviewed platform-authenticator ceremony binds user presence/verification to the challenge.
3. **Consume binding challenge:** Rust recaptures and verifies exact action, snapshot identity/content, freshness, expiry, process epoch and single-use semantics.

Until step 2 exists, success means only `bindingVerified`, never `approved`, `authorized`, `grant`, or an execution token.

## 3. Versioning decision to validate

Keep existing protocol 2.0 unchanged for current clients. Add a strictly versioned **2.1** contract for the new binding-challenge messages. The 2.1 handshake must explicitly negotiate/advertise supported versions and the `approval_binding_challenge` capability. A 2.0 client continues to use registration/capture/revoke only; no silent reinterpretation or downgrade.

### Issue request

`issueBindingChallenge` fields:
- `protocolVersion: "2.1"`
- `requestId` unique for process lifetime
- `workspaceHandle` minted by Rust
- complete `action` DTO (no lossy conversion)
- `ttlSeconds` bounded to 1–300

Rust resolves the handle, accepts only file-scoped ReadFile/ProposePatch, derives the capture path/limit from the action, captures through the retained native adapter, and calls `ApprovalStore::issue`. It rejects RunCommand. It accepts no caller-supplied digest, file identity, byte length, timestamp, expiry, or serialized snapshot.

Response `bindingChallengeIssued` returns opaque `challengeId`, `actionDigest`, `snapshotDigest`, and `expiresAtUnix` for display/correlation only. No file bytes or trusted identity leave Rust.

### Consume request

`consumeBindingChallenge` fields:
- `protocolVersion: "2.1"`
- `requestId`
- `workspaceHandle`
- `challengeId`
- complete `action` DTO again

Rust resolves the live handle, recaptures the exact action path through the native adapter immediately before `ApprovalStore::consume`, and lets the store check expiry, epoch, action digest, snapshot binding, freshness and single use. Unknown/expired/consumed challenge IDs must not be distinguishable to the caller.

Response `bindingVerified: true` confirms only the binding check. It grants no file read, write, patch, command or execution authority.

## 4. State binding and revocation

The challenge must be bound to:
- complete canonical action digest;
- canonical snapshot binding (workspace identity, relative path, file kind, byte length, content digest and file identity);
- workspace registration identity / opaque process-local handle;
- authority process epoch;
- Rust-owned issue time, monotonic freshness and expiry;
- single-use state.

If the current store does not persist registration identity, extend its internal binding before protocol wiring. Workspace revocation must invalidate all challenges for that registration. Shutdown, EOF, process restart and epoch rotation invalidate all outstanding challenges. Re-registration must not revive prior challenges.

## 5. Typed failure outcomes

Use stable non-sensitive codes: `UNSUPPORTED_ACTION`, `WORKSPACE_NOT_FOUND`, `CAPTURE_DENIED`, `INVALID_TTL`, `BINDING_CHALLENGE_INVALID`, `BINDING_CHALLENGE_EXPIRED_OR_CONSUMED`, `BINDING_MISMATCH`, `BINDING_STORE_UNAVAILABLE`, `CAPACITY_EXCEEDED`, `UNSUPPORTED_PROTOCOL_VERSION`.

Never log paths, contents, challenge IDs, handles or raw storage errors. Do not reveal whether an unknown challenge exists.

## 6. Required tests

- Strict 2.1 DTOs; 2.0 compatibility; unknown fields/version rejection; request-ID uniqueness; bounded frames.
- No caller-supplied snapshot metadata accepted.
- Full action DTO preserved across Rust/TypeScript fixtures.
- Valid issue for registered handle; deny revoked/unregistered handle, unsupported platform/action, stale capture, invalid path/TTL, bad patch target, and capacity exhaustion.
- Exact fresh consume succeeds once; changed action/workspace/path/kind/length/digest/file identity/epoch fails.
- Expiry, restart, revocation, stale capture, clock/storage failure fail closed.
- Concurrent double consume yields exactly one success.
- Failed mismatch does not accidentally consume a valid challenge unless explicitly specified.
- EOF/shutdown releases registrations and invalidates challenges.
- No file content returned; no writes, patching, commands, approval grants or execution tokens on any path.

## 7. Non-goals and release gates

- No platform authenticator in this milestone and no claim of human presence, user verification or authenticated consent.
- No workspace writes, patch application, command execution or production activation integration.
- No TypeScript fallback read after capture acknowledgement.
- No use of policy `allow` or `bindingVerified` as an execution capability.
- Independent security review remains mandatory before this can be described as approval.

## 8. Implementation order

1. Review this contract and confirm 2.1 negotiation semantics.
2. Extend internal store binding with workspace registration identity and revocation invalidation.
3. Add strict Rust 2.1 DTOs and shared Rust/TypeScript fixtures.
4. Add Rust handler issue/consume branches using Rust-owned capture and `ApprovalStore`.
5. Add TypeScript client methods exposing only opaque challenge display fields and a binding result.
6. Add replay, concurrency, revocation, restart and failure-path tests.
7. Keep privileged operations disabled and obtain independent security review.

**Acceptance criterion:** a 2.1 client can issue and consume a short-lived, single-use binding challenge tied to an exact action and fresh Rust-owned capture; revocation/restart invalidates it; no human-approval claim or privileged operation is enabled.


## Scoped implementation-alignment review — 2026-12-05

Reviewed this proposed wire contract against the exact Rust source present on this branch: \`ApprovalStore\`, \`ApprovalChallenge\`, \`CapturedWorkspaceSnapshot\`, the native snapshot adapters, and protocol v2 DTO/session code. The three-event distinction is correct: binding issue, a future independent authenticator ceremony, and binding consume are not interchangeable. \`bindingVerified\` must never become an approval grant or execution capability.

Two implementation prerequisites must be closed before the protocol is wired:

### A. Snapshot freshness currently starts too late

The current \`CapturedWorkspaceSnapshot::new(snapshot, bytes)\` records \`process_monotonic_now()\` when the validated object is constructed. The Linux, macOS, and Windows adapters call \`new\` only after opening, reading, and validating the file. \`ApprovalStore::ensure_snapshot_fresh\` then measures the 30-second age from that construction timestamp. A slow acquisition can therefore take longer than the freshness limit and still appear fresh immediately after construction.

Required fix before handler integration:
- Capture the monotonic start instant in Rust immediately before the adapter begins acquisition and pass that instant through \`CapturedWorkspaceSnapshot::new_at\`.
- Reject acquisition that itself exceeds the configured 30-second limit, and reject stale snapshots at both issue and consume.
- Add a deterministic delayed-adapter test proving an acquisition that exceeds the age limit is rejected even when the store is called immediately after the adapter returns.
- Apply the same rule to all three platform adapters; do not let a platform-specific path silently retain completion-time stamping.

### B. Challenge storage does not yet bind workspace registration identity

The current \`approval_challenges\` table stores challenge ID, action digest, snapshot digest, expiry, consumed state and process epoch. It has no registration ID or workspace-handle binding. The snapshot digest includes \`workspace_id\`, but that is not the same as the process-local registration capability whose revocation controls access.

Required fix before handler integration:
- Give each successful workspace registration a fresh, Rust-owned registration identifier distinct from the caller-visible handle and workspace display ID.
- Store that registration identifier with each binding challenge and require it to match the live registration at consume.
- Revoke/invalidate every outstanding challenge for the registration atomically when its handle is revoked, the session terminates/EOFs, or the registration is replaced. A new registration must not revive old challenges, even if it points to the same root or display/workspace ID.
- Add tests for revoke-before-consume, re-register-same-root, stale handle, EOF/shutdown, and concurrent revoke/consume.

### Wire-level failure and compatibility constraints

- The current protocol constant is \`2.0\`; the proposed 2.1 path must negotiate support explicitly during the hello handshake. Unknown or unsupported versions/capabilities must fail closed; 2.0 clients retain only registration/capture/revoke semantics.
- The store distinguishes \`NotFound\` from \`AlreadyConsumedOrExpired\`. The 2.1 handler must normalize unknown, expired, and consumed challenge IDs to the same public response so the protocol does not expose challenge existence/state.
- Keep the existing strict DTO rules: no caller-supplied snapshot fields, digests, identity, expiry or timestamp; bounded frames; unique process-lifetime request IDs; no file bytes in responses; no writes, commands, patch application, approval grants or execution tokens.
- A mismatch must be checked before the atomic consumed-state update. Failed action/snapshot/registration mismatches must not burn a valid challenge unless a separately documented policy deliberately changes this behavior.

No implementation was changed in this documentation-only PR. The above are concrete source-alignment gates, not claims that the issue/consume handler already exists.


## Current-head review confirmation — 2026-12-06

Re-fetched the exact current PR #149 head `bd72f94cf00fea272e1df9987cf60849969e30e5` and checked this design against the current branch source for CapturedWorkspaceSnapshot, ApprovalStore, and the protocol v2 registration/capture handlers.

The two implementation blockers remain confirmed:
1. CapturedWorkspaceSnapshot::new stamps monotonic time at object construction after adapter acquisition. A slow file acquisition can therefore exceed the 30-second freshness budget and still appear fresh. All native adapters must capture the monotonic start before acquisition, pass it through new_at, and reject over-budget acquisition; add deterministic delayed-adapter coverage on Linux, macOS and Windows.
2. The approval challenge table contains action/snapshot digests, expiry, consumed state and process epoch, but no registration identifier. It cannot bind a challenge to the live process-local workspace registration or invalidate it by registration on revoke, EOF/session termination or replacement. Add a Rust-owned registration ID, persist it with the challenge, check it at consume, and atomically invalidate challenges when the registration is revoked/ended/replaced.

The protocol contract's separation of binding verification from future human authentication remains correct. Preserve explicit 2.1 negotiation, 2.0 compatibility, normalized unknown/expired/consumed errors, no caller-supplied snapshot metadata, mismatch-before-consume semantics, and no file bytes or privileged capabilities in responses.

Current ancestry against live base fix/typescript-portable-path-c1-controls remains 2 ahead / 13 behind and diverged at 25c15b442f1afa2994caed2039b7735a5cff9bfa. This documentation-only update does not reconcile ancestry and does not require runtime CI. PR #149 remains draft/open; no independent approval is present.

**Disposition:** design review complete; implementation must not proceed to issue/consume handler wiring until both prerequisites and their adversarial tests are implemented. No approval grant, write, patch, command or execution token is enabled.


## Exact-current-head source revalidation — PR #149 — 2026-12-07

Revalidated PR #149 current head `45ee36f0ed4d33e84056d96d516d2d66eedf2112` and the live Rust source files on `design/authority-approval-binding-v1`. The current PR head is documentation-only (the issue/consume design and this review record); no runtime implementation was added.

### Confirmed blocking prerequisites

1. **Snapshot freshness starts at completion, not acquisition start.** `CapturedWorkspaceSnapshot::new` calls `new_at(..., process_monotonic_now())` when the snapshot payload is constructed. The Linux adapter reads and validates bytes before calling `new` (current file line 130); macOS does the same (line 485); Windows constructs the contract after read/validation and then calls `new` (line 587). `ApprovalStore::ensure_snapshot_fresh` checks the stored timestamp against its 30-second maximum, but because the timestamp is completion-time, a slow acquisition can evade the intended age budget. The previously documented fix remains required: capture monotonic start before acquisition on all three platforms, pass it to `new_at`, and add deterministic delayed-acquisition tests.
2. **Approval challenge is not bound to a live registration.** The current SQLite `approval_challenges` schema contains challenge ID, action digest, snapshot digest, expiry, consumed timestamp and process epoch; there is no registration ID. `WorkspaceRegistry` retains adapters keyed by opaque `WorkspaceHandle`, but does not mint/store a distinct registration identity or connect revocation to challenge invalidation. `revoke` removes the adapter only. Add a Rust-owned registration ID, persist it in each challenge, check it at consume, and atomically invalidate associated challenges on revoke, session termination/EOF and replacement; test stale handles, re-register-same-root and revoke/consume races.
3. **Protocol 2.1 negotiation is not implemented.** The current protocol constant remains `2.0`; `HelloRequestV2` validates the 2.0 envelope/client only and does not negotiate supported versions or capabilities. Issue/consume handlers are not present. Keep 2.0 behavior unchanged and require explicit fail-closed 2.1 capability negotiation before any new message is accepted.
4. **Challenge-state error normalization remains an integration requirement.** `ApprovalStore::consume` distinguishes `NotFound` from `AlreadyConsumedOrExpired`. A future wire handler must normalize unknown, expired and consumed challenge IDs to one public outcome. Binding mismatches must be verified before the atomic consumed-state update, so failed mismatches do not burn a valid challenge.

### PR/branch disposition
- PR #149 current head is `45ee36f...`, base `fix/typescript-portable-path-c1-controls` at `7477b414...`; compare is 3 ahead / 13 behind, diverged from merge base `25c15b442f1afa2994caed2039b7735a5cff9bfa`. GitHub reports mergeable=true, but this is not permission to merge: ancestry reconciliation, the two blocking source prerequisites, implementation tests and independent security review remain.
- The separate tracker branch name `design/authority-approval-issue-consume-contract` is currently 0 ahead / 13 behind that base and has no unique commits. It is a stale/superseded branch ref, not the active PR #149 head. The active PR branch is `design/authority-approval-binding-v1`.
- PR #149 has only owner-authored COMMENTED review; no independent approval or inline review threads. No exact-head CI run was returned for the documentation-only PR head; no runtime CI pass is claimed for `45ee36f...`.

**Disposition:** design contract review and exact-source revalidation complete. Do not begin issue/consume handler wiring until freshness and registration binding are fixed with deterministic adversarial tests and 2.1 negotiation/error normalization is specified. No human approval, privileged write, patch, command or execution capability is enabled.


## PR #149 exact-current-head design review — 2026-12-12

Reviewed PR #149 at exact head b810895b2773b5abc33fb5badd8588702a24a49c, its sole design document and later ApprovalStore/snapshot/protocol implementation assumptions.

- The design's separation remains correct: Rust-owned action/snapshot binding, a future independent authenticated-user ceremony, and challenge consume are distinct. bindingVerified is not human approval, authorization or an execution grant.
- Explicit v2.1 negotiation, 2.0 compatibility, no caller-supplied snapshot metadata, normalized unknown/expired/consumed errors, mismatch-before-consume, registration-bound revocation, no file bytes and no privileged capabilities remain mandatory.
- The original freshness gate has a component implementation in PR #201: pre-acquisition monotonic timestamp wrapper across Linux/macOS/Windows and deterministic SQLite lock-wait freshness tests. Registration-generation/revocation has a component implementation in PR #194. Both remain draft candidates requiring final-stack CI/review.
- Later store-only PR #150 accepts a syntactically valid handle without proving live registry membership; PR #151 gates issue through live registry capture; PR #194 strengthens the handler/store boundary with a separate Rust-minted generation ID. The store API must never be treated as authorization by itself.
- Integrated parser gap remains: PR #151 materializes raw JSON before DTO construction; PR #196 adds bounded raw-frame parsing but its current head has no exact-head CI and is non-mergeable against its stale parent.
- PR #149 is design-only; no runtime source or workflow validation is applicable to this documentation-only head.
- Compare with declared base fix/typescript-portable-path-c1-controls: 4 ahead / 13 behind, diverged at 25c15b442f1afa2994caed2039b7735a5cff9bfa. One prior author-associated COMMENT; no independent review or inline threads.
- Formal scoped COMMENT review: https://github.com/Veeresh-11/Loco-Agent/pull/149#pullrequestreview-6311652091.

**Disposition:** keep PR #149 draft/open as canonical design record; no runtime change or approval is implied. Independent security review and full Git-enabled ancestry/resolved-tree audit remain mandatory.