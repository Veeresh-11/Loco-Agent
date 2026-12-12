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


## 9. Protocol v2.1 malformed-frame and session-failure lifecycle

**Decision: v2.1 uses fail-stop semantics for framing, parser-integrity and session-integrity failures.** The handler must not attempt to recover and continue processing after any of the following:

- Invalid frame length, blank frame, missing frame delimiter or other framing failure.
- Invalid UTF-8 or malformed JSON.
- Duplicate JSON object keys, including escaped-equivalent keys, or parser resource-limit violations. These must be rejected by the strict raw-frame parser before DTO construction.
- Missing/invalid `messageType`, unknown message type, duplicate/unexpected hello, or malformed/unknown fields in a known request DTO.
- Invalid request identifiers, duplicate request IDs, invalid handshake/session sequencing, or any request received after terminal shutdown.

These failures terminate the sidecar process/session without emitting a request-correlated error envelope. The request identifier is not trusted until the complete frame has passed bounded framing, UTF-8, JSON duplicate-key and DTO validation. In particular, do not reflect a partially parsed or attacker-controlled request ID in a response.

**Recoverable request-scoped failures remain typed v2.1 error envelopes.** Examples include invalid workspace selection, denied capture, unsupported binding action, invalid TTL, missing/revoked workspace handle, expired/consumed challenge, binding mismatch, and bounded store-capacity/storage failures. These are emitted only after a complete known DTO has passed structural validation and its request ID has been accepted by the session state machine. A valid typed error does not close the session; a later valid request may proceed.

**Shutdown is terminal.** A valid shutdown request receives its correlated acknowledgement, releases process-local workspace and approval state, and ends the process. Any bytes queued after shutdown are not processed and receive no response. EOF likewise ends the session and releases process-local state.

### Required client lifecycle

The TypeScript client treats unexpected sidecar exit or missing response for an in-flight request as failure of the entire active session: reject the pending operation, clear negotiated capabilities and handles, and do not replay the operation automatically. A new session requires a new process and handshake. This is not a recoverable request-level error.

### Contract verification

Rust wire-level tests on this PR cover malformed known DTOs, unknown message types, malformed JSON, duplicate request IDs, and post-shutdown frames. **Important integration blocker:** the PR #151 base currently parses frames directly into `serde_json::Value`; it does not yet contain the strict raw-frame duplicate-key/member-budget parser from the separate PR #178/#192 stack. Therefore duplicate-key rejection is a required prerequisite, not evidence supplied by this PR. Integrate that parser into the v2.1 dispatch path and run its escaped-equivalent/nested/member-budget regressions on the combined stack before claiming the complete parser-integrity contract. TypeScript client tests cover unexpected child exit, in-flight rejection, capability clearing, strict response correlation and no automatic replay.

This fail-stop decision is specific to v2.1 framing/parser/session-integrity failures. It does not convert valid operational denials into process-fatal failures and does not claim that the protocol is resilient to a malicious peer beyond its bounded input and fail-closed behavior.


## 10. PR #195 scoped fail-stop lifecycle review — 2026-12-07

- Reviewed PR #195 current head `7293cbf8f31137babd39ba4d9be76e8d406d1e28` (draft/open; base `impl/authority-approval-protocol-v21`). The PR changes `core/loco-core/tests/sidecar_stdio.rs` and this design document only; it adds no production handler/client implementation.
- The four added subprocess tests assert: an unknown v2.1 message type exits unsuccessfully without a correlated response; malformed JSON exits without a correlated response; reuse of the hello request ID is fatal; and shutdown acknowledges once then ignores a queued evaluate frame. Existing adjacent tests cover malformed known DTOs. These are appropriate fail-stop assertions for the exercised cases; no blocking defect was confirmed in the scoped additions.
- Source-path cross-check: the base v2.1 dispatcher returns errors for malformed frames/JSON, invalid DTOs, unknown message types and session-state violations, which terminate the process through the caller. Valid operational failures remain explicit typed error envelopes. The PR's own description correctly identifies that its base lacks raw-frame duplicate-key/member-budget parsing; do not attribute duplicate-key protection to PR #195 itself. PR #196's child-stack parser integration supplies separate combined-stack evidence.
- Coverage limitation: the new tests do not independently exercise every documented fatal class (for example invalid UTF-8, framing boundary failures, duplicate hello and all session sequencing transitions). The document's broader contract therefore remains dependent on adjacent tests and the integrated parser stack; this PR alone is not exhaustive proof.
- Exact-head CI: Rust Core Tests run [#47625903271](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47625903271) completed with mixed outcomes: Ubuntu 22.04 and Ubuntu 26.04 jobs succeeded, while Windows 2022/2025 and macOS 15/26 jobs were cancelled. Contract Validation [#47625903393](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47625903393) succeeded, including its Rust core test step and TypeScript digest vectors. Push-event lookup returned no runs. Thus the required native matrix is not green on this exact head; PR #196's successful child-stack matrix is not a substitute for PR #195's own exact-head result.
- GitHub reports mergeable=true against the declared base; compare is 4 ahead / 0 behind with matching merge base. This proves ancestry to that base only, not integration to main. Formal review submissions and inline threads are empty; independent security approval remains outstanding.
- Keep PR #195 draft/open. No production change, approval claim, privileged operation or merge readiness is established by this scoped review.


## Exact PR-head review reconciliation — 2026-12-07

GitHub's live PR metadata currently identifies PR #195 head as `d9ef8ce56c2127039af74a39af8621e83713c810` (draft/open, unmerged), based on `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`. This supersedes the prior section's reference to `7293cbf8f31137babd39ba4d9be76e8d406d1e28`; that SHA is not the current PR head returned by the live PR endpoint. The current PR changed-file list remains exactly `core/loco-core/tests/sidecar_stdio.rs` and this document.

### Refreshed scoped review

- Re-read all four tests in the current PR patch and the v2.1 dispatcher at the declared base. Unknown message type and malformed JSON terminate without a request-correlated error; reusing the hello request ID is rejected by the session request-ID state; valid shutdown emits one acknowledgement and returns before reading the queued later frame. No blocking defect was confirmed in these four additions.
- The tests are narrowly valid for those cases, not exhaustive coverage of every documented fatal condition. Invalid UTF-8, malformed frame boundaries, duplicate hello, and all handshake/session transitions still require adjacent tests or explicit additional regressions.
- Important integration blocker confirmed directly in the v2.1 dispatcher: frames are deserialized from raw UTF-8 into `serde_json::Value` before DTO dispatch. This PR does not itself reject duplicate JSON object keys or enforce parser member budgets. Its own PR description correctly leaves that protection to the strict raw-frame parser stack; do not claim complete parser-integrity coverage until the parser is integrated and combined-stack escaped-key, nesting, and member-budget tests pass.
- Exact-current-head Rust Core Tests [#47769180135](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47769180135) and Contract Validation [#47769180145](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47769180145) both completed successfully on `d9ef8ce`. This supersedes the older mixed/cancelled matrix cited in the earlier review section. No push-event runs were returned. The green Rust/Contract workflows validate this exact PR head but do not replace independent review or parser-stack integration.
- Declared-base comparison is 5 ahead / 0 behind, with merge base equal to the declared base. This is ancestry against the declared parent only, not proof of integration into `main`. GitHub reports mergeable=true. Formal review submissions and inline review threads are empty.

### Disposition

Scoped lifecycle review complete with no blocking defect confirmed in the four added tests. Keep PR #195 draft/open: independent security review, exhaustive fatal-path coverage, strict raw-frame parser integration, and parent-stack reconciliation remain open. No production handler/client changes are included in this PR; no approval claim, privileged operation, or merge readiness is established.


## Exact-current-head lifecycle review refresh — PR #195 — 2026-12-08

Re-fetched PR #195 live head `d20bd3f39bb1624351735c09124cdabdfe0c97ab`, declared base `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`, and reviewed the complete current two-file diff. The changes remain test/documentation-only: 131 added lines in `core/loco-core/tests/sidecar_stdio.rs` and 55 added documentation lines. No production handler/client code changed.

### Current-head test review

The current diff adds subprocess regressions for:
- Unknown v2.1 message type: process exits unsuccessfully; only the successful hello is emitted.
- Malformed JSON: process exits without a correlated error envelope.
- Duplicate request ID (reusing the hello ID): session rejects the request and terminates.
- Terminal shutdown: exactly one shutdown acknowledgement is emitted; a queued later evaluate frame is ignored.
- Invalid UTF-8: process exits without a correlated response.
- Blank frame: process exits with framing error and no correlated response.
- Missing newline delimiter: unterminated frame is rejected.
- Duplicate/unexpected hello: second hello terminates the established session.

Cross-checking the v2.1 dispatcher at the declared parent confirms that malformed framing/UTF-8/JSON, malformed DTOs, duplicate or invalid request IDs, unknown message types, duplicate hello and invalid shutdown lifecycle propagate as process-fatal errors. Valid operational denials remain typed request-scoped errors. Shutdown acknowledges, drops process-local registry/store state, and returns before reading later queued frames.

No blocking defect was confirmed in the eight current added subprocess tests. The assertions check nonzero exit and constrain emitted messages to the handshake response (or handshake plus terminal shutdown acknowledgement). They do not establish exhaustive coverage of every session transition or prove OS-level child cleanup beyond process termination.

### Parser-integrity boundary

PR #195's declared parent dispatcher still parses raw frames directly into `serde_json::Value`; duplicate JSON object keys can be overwritten during materialization and per-frame member budgets are not enforced there. PR #195 does not itself close this gap. PR #196 is the descendant parser integration, but its current head is diverged from this live parent and has no exact-head CI; therefore the combined parser/fail-stop contract is not yet validated as an integrated resolved tree.

### Exact-head validation and ancestry

- Current-head Rust Core Tests [#48044415811](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48044415811) completed successfully.
- Current-head Contract Validation [#48044415675](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48044415675) completed successfully.
- Push-event lookup returned no runs.
- Compare against declared base: 10 ahead / 0 behind; merge base equals the declared base. GitHub reports mergeable=true. This is declared-parent ancestry only, not integration into main or reconciliation with child PR #196.
- Formal review submissions and inline review threads are empty; no independent security approval is present.

**Disposition:** current-head scoped test/documentation review complete with no blocking defect found in the additions. Keep PR #195 draft/open pending independent security review and resolved-tree validation with the strict parser child stack. Do not claim parser-integrity completion based on PR #195 alone. No production capability, approval authority, write or command execution is enabled.


## Exact-current-head review refresh — PR #195 protocol v2.1 fail-stop lifecycle — 2026-12-08

- Re-fetched PR #195 at head `938a1c99237ef8a58b9ade91db9730cd88f19e9a`. Compared with test/source review head `d20bd3f39bb1624351735c09124cdabdfe0c97ab`, the only intervening commit changes this security document (+35 lines); `core/loco-core/tests/sidecar_stdio.rs` is unchanged. The current eight subprocess regression tests remain the reviewed test source.
- Reconfirmed coverage for unknown message type, malformed JSON, duplicate request ID, terminal shutdown with queued later frame, invalid UTF-8, blank frame, missing newline delimiter and duplicate hello. Tests require process-fatal exit and restrict emitted responses to the accepted handshake or terminal shutdown acknowledgement. No production handler/client implementation is changed by this PR.
- Exact test/source head Rust Core Tests [#48048105754](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48048105754) and Contract Validation [#48048105765](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48048105765) both passed. Current docs-only head `938a1c...` has no new workflow runs; the source test blob is unchanged from the validated head.
- Current declared parent compare is 11 ahead / 0 behind with merge base `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`; compare with main is 529 ahead / 106 behind and diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. GitHub reports mergeable=true against the declared base; this does not establish mainline integration.
- **Integration blocker remains:** the parent v2.1 dispatcher materializes raw frames into `serde_json::Value` before DTO dispatch; duplicate-key and member-budget rejection require the separate strict raw-frame parser integration in PR #196 and a combined resolved-tree validation. PR #195 alone does not establish parser-integrity coverage.
- Formal review submissions and inline threads are empty; independent security approval is absent. Keep PR #195 draft/open pending independent review and parser-stack integration/resolved-tree audit. No production capability, approval authority, privileged write or command execution is enabled.


## Current-head fail-stop review continuation — PR #195 — 2026-12-09

- Re-fetched PR #195 current head `3e9851ca4fc1648c9ac07c648bcf4210e2b3a9cf`, including Rust subprocess tests, v2.1 handler and TypeScript session lifecycle.
- Rust subprocess coverage at this head includes fatal unknown message types, malformed JSON, invalid UTF-8, blank/unterminated frames, duplicate request IDs, duplicate hello and terminal shutdown with later queued frames ignored. The fail-stop distinction remains: parser/session-integrity failures terminate without correlated responses; valid request-scoped operational denials remain recoverable.
- Exact-head Rust Core Tests and Contract Validation returned completed/success. Formal review submissions and inline review threads remain empty.
- **Inherited TypeScript client gap:** `RustSidecarClient.fail()` clears capabilities and sets `started=false`, but does not itself terminate the child. An unsolicited response received while no request is pending has no request-promise catch path to invoke `terminate()`, so an invalid child can remain alive while a later start spawns another process.
- Fixed in the combined PR #200 branch (not backported to this component): source commit `65b6102c67d82bd53a06aadd70ff5eb40f4308d3` makes `fail()` always terminate the child; regression commit `4493fb24f626e11453c1a8e28fca0a15287c21c6` verifies an unsolicited no-pending response kills the child and clears capabilities. Exact-head CI for the #200 correction remains pending.
- PR #195 does not contain the #196 raw duplicate-key parser or #194 generation-bound revoke/EOF lifecycle. Preserve both in the resolved #200 tree.
- Review comment #7542 (current conversation comment ID recorded on PR #195); this is a scoped author-associated review, not independent approval.

**Disposition:** Rust fail-stop tests and exact-head Rust/Contract CI are scoped-reviewed and green. PR #195 remains draft/open as a component branch pending integrated parser/lifecycle resolution and independent security review.


## PR #195 exact-current-head fail-stop lifecycle review — 2026-12-12

Reviewed PR #195 at live head 144def842ec0b6049d62fa86539b26fc97f3995f, both changed files, all eight v2.1 fail-stop subprocess tests and the current protocol lifecycle contract.

- Tests cover unknown message type, malformed JSON, duplicate request ID, terminal shutdown with queued later frames, invalid UTF-8, blank frame, missing newline delimiter, and duplicate/unexpected hello. Assertions require process-fatal behavior without reflecting an untrusted request ID; shutdown emits its acknowledgement and ignores queued later input.
- Cross-checking the v2.1 handler/session state confirms malformed DTO/framing/UTF-8/JSON, invalid session sequencing, duplicate IDs and unknown message types propagate as process-fatal errors. Valid request-scoped operational denials remain typed/recoverable errors. The client contract is fail-stop/no automatic replay; this PR itself changes no production handler or TypeScript client source.
- No direct blocking defect was confirmed in the scoped test/documentation additions.
- Coverage is not exhaustive: this PR's tests do not cover missing/invalid request IDs on a subsequent request, the one-pending-request caller lifecycle, or a real child restart followed by workspace re-registration/fresh capture. PR #202 adds some additional tests, but it is a separate child branch with a diverged base and cannot be treated as reconciled evidence here.
- PR #195 alone does not provide raw-frame duplicate-key/member-budget parsing. That prerequisite is supplied by PR #196's parser integration, which currently has no exact-head CI and is non-mergeable against this stale parent.
- Exact-current-head Rust Core Tests #48246446068 and Contract Validation #48246446015 passed. No TypeScript files changed; no TypeScript CI result is claimed.
- Live PR head is 144def842ec0b6049d62fa86539b26fc97f3995f; the PR description's validation section still names older head d20bd3f39bb1624351735c09124cdabdfe0c97ab.
- Compare against declared base: 13 ahead / 0 behind, merge base equals declared base. No independent formal review submissions or inline review threads existed before this review.
- Formal scoped COMMENT review: https://github.com/Veeresh-11/Loco-Agent/pull/195#pullrequestreview-6311634196.

**Disposition:** scoped fail-stop test/documentation review complete; keep PR #195 draft/open pending independent security review and reconciliation with strict parser child PR #196. Reconcile the child to this live parent and rerun Rust, Contract and TypeScript CI. No merge or branch cleanup before full ordered-parent/resolved-tree audit. No production approval or privileged capability is authorized.