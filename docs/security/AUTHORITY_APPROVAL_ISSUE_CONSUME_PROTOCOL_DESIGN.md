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


## Protocol v2.1 raw-frame parser integration — 2026-12-06

Implemented on the v2.1 fail-stop lifecycle stack in branch `fix/v21-raw-json-parser-integration`, stacked on PR #195.

- Ported the strict `DeserializeSeed`/`Visitor` raw JSON scanner into the shared authority dispatcher. The scanner validates UTF-8, rejects duplicate decoded object keys (including escaped-equivalent spellings), recursively visits nested objects and arrays, enforces the 128-level nesting ceiling, and requires full input consumption before constructing `serde_json::Value` or any protocol DTO.
- Applied the scanner before protocol-version dispatch and to every subsequent frame. Both initial hello and follow-up frames in protocol 2.1 therefore fail-stop before request-ID extraction, DTO deserialization, or response generation when the parser rejects the frame. Protocol 2.0 uses the same shared pre-parser.
- Integrated the resource limits from PR #192: at most 4,096 members in any one object and at most 16,384 object members total per frame. Checked arithmetic prevents counter overflow. Each object's duplicate-key set is local, so equal names in distinct sibling objects or separate array objects remain valid.
- Added parser unit tests for ordinary and escaped-equivalent duplicate keys, nested duplicates, sibling/array positive controls, excessive nesting, trailing input, exact per-object and total-member boundaries, and limit-plus-one rejection.
- Added actual v2.1 sidecar subprocess tests for duplicate and escaped-equivalent hello keys, duplicate follow-up envelope keys, duplicate nested action keys, and an over-budget hello rejected before DTO construction.
- Parser errors retain their detailed cause in stderr diagnostics; no request-correlated response is emitted for rejected frames.

### Validation and remaining gates

Exact-head Rust Core Tests, Contract Validation and TypeScript CI are pending for this integration branch. Prior PR #192 runs are historical validation for its own parser-budget branch, not validation of this combined v2.1 stack. PR #178/#192 remain draft/open and diverged from their live parent ancestry; this integration branch does not merge or close either parent. Independent security review is still required. No approval, write, patch-apply or command capability is added by this parser integration.


### Validation refresh — 2026-12-06 (supersedes the pending-validation note above)

- Exact PR #196 head `01e67d7940e61c2eaf4998812109e9fe94393063` passed Rust Core Tests [run #47626242562](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47626242562), all 9/9 configured platform jobs: Ubuntu 22.04, Ubuntu 24.04, Ubuntu 26.04, macOS 15, macOS 15 Intel, macOS 26, macOS 26 Intel, Windows 2022 and Windows 2025.
- Exact-head Contract Validation [run #47626242604](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47626242604) passed.
- No TypeScript CI run was returned for this Rust dispatcher, Rust test and security-documentation change; TypeScript validation is not claimed.
- The earlier integration blocker in section 9 is now implemented on this descendant branch: the common pre-dispatch parser applies to the first hello and all subsequent v2.1 frames before Value/DTO construction, and its member/depth/frame limits and actual sidecar tests are recorded above. Treat the earlier wording as historical state on the pre-integration #151/#195 base, not the state of PR #196.
- PR #196 remains draft/open. Its own source and exact-head CI gates are satisfied, but independent security review and parent-stack ancestry reconciliation remain outstanding. PR #178 is 6 ahead / 11 behind live parent `build/authority-native-artifact-matrix` and diverged; PR #192 is 3 ahead / 0 behind PR #178. No merge/close or branch cleanup is authorized by this validation result.


## Scoped review results — PR #195 fail-stop contract and PR #196 parser integration — 2026-12-06

### PR #195 fail-stop lifecycle review

Reviewed PR #195 exact head `7293cbf8f31137babd39ba4d9be76e8d406d1e28`, including its subprocess tests and fail-stop contract. No blocking defect was found in the scoped test/documentation changes. The tests exercise unknown message type, malformed JSON without correlated response, duplicate request ID rejection, and terminal shutdown with queued later frames ignored. Valid operational denials remain distinguished from process-fatal framing/parser/session-integrity failures.

PR #195 explicitly documents that its own base does not yet reject duplicate raw JSON keys before Value construction. That is a real integration prerequisite and is not satisfied by PR #195 alone. Its standalone Contract Validation #47625903393 passed; standalone Rust Core Tests #47625903271 was cancelled on several matrix jobs and is not a complete matrix pass. The direct child PR #196 is based on this exact PR #195 head and its combined exact-head Rust Core Tests #47626880758 passed all 9/9 configured Linux/macOS/Windows jobs, with Contract Validation #47626880732 passed. This descendant evidence covers the combined stack, while the standalone PR #195 cancellation remains recorded. PR #195 is 4 ahead / 0 behind its declared base; no independent review submission or inline thread exists.

### PR #196 bounded raw JSON parser review

Reviewed PR #196 exact head `83b978698c2d791b14412a514d7b2e22233d1c60`, including `authority_v2.rs`, `sidecar_stdio.rs` and this design record. No blocking source defect was found in the scoped parser integration.

- The first frame is scanned before protocol-version dispatch, Value materialization, request-ID extraction or DTO construction.
- Subsequent frames in both protocol v2.0 and v2.1 use the same strict scanner; v2.1 follow-up frames are checked before dispatch/correlation.
- Duplicate keys are compared after JSON escape decoding, including nested object/array locations. Equal keys in sibling objects remain valid.
- Checked counters enforce 4,096 members per object and 16,384 total members per frame; the scanner also enforces 128 nesting levels and full input consumption.
- The frame reader enforces the 12 MiB bound and rejects blank or unterminated frames.
- Unit and subprocess coverage includes duplicate/escaped-equivalent keys, nested duplicates, sibling/array positive controls, nesting, trailing input, exact and over member limits, duplicate hello/envelope/action keys and over-budget v2.1 hello.

Exact PR #196 head Rust Core Tests #47626880758 passed all 9/9 configured Linux/macOS/Windows jobs; Contract Validation #47626880732 passed. No TypeScript CI result is claimed for this Rust-only parser integration. PR #196 is 6 ahead / 0 behind its declared PR #195 base and GitHub reports mergeable=true. No independent review approval or inline thread is present. PR #178 and #192 ancestry/review gates remain separate; no merge, close or retarget is implied.

Both scoped reviews and their limitations were recorded in the corresponding PR discussions. These reviews do not constitute independent security acceptance, authenticated human approval or authorization to enable privileged operations.


## Follow-up hardening — total JSON array-element budget in protocol v2.1 — 2026-12-06

A resource review found that the parser's object-member limits did not constrain array elements. A 12 MiB frame can contain a very large array of small primitive values; while the duplicate-key visitor itself does not materialize the array, the second `serde_json::Value` parse could allocate a large vector. This left an input-amplification path in the v2.1 dispatcher.

Added `MAX_JSON_TOTAL_ARRAY_ELEMENTS = 16,384` per frame, shared across nested arrays using the existing visitor state. Checked arithmetic rejects the frame when the total would exceed the limit. Existing per-object (4,096), total object-member (16,384), nesting (128) and raw-frame (12 MiB) limits remain in place.

Added nested-array exact-boundary regressions: an outer array plus two inner arrays totaling 16,384 elements is accepted; a total of 16,385 is rejected. The scanner still runs before Value construction, request-ID extraction and v2.1 dispatch.

Implementation commit: `7e3040c7bdd0b30fadeafd65df2b4e43ad33947e`. Exact-head Rust Core Tests and Contract Validation are pending. The earlier PR #196 source-head runs do not validate this new array-budget follow-up. Keep PR draft/open until exact-head validation, independent security review and parent-stack reconciliation complete.


### Exact-head validation refresh — PR #196 v2.1 parser array budget — 2026-12-06

The latest PR #196 head `41753ffbc40e39b4fcb8d37e79bb73ed449030b1` (array-budget source `7e3040c7bdd0b30fadeafd65df2b4e43ad33947e`) passed its exact-head workflows:
- Rust Core Tests [#47632415389](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47632415389): 9/9 Ubuntu/Windows/macOS jobs passed.
- Contract Validation [#47632415376](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47632415376): passed.

The nested-array exact/over budget regressions are included in this exact source head. PR #196 remains draft pending independent security review and PR #195 stack/parent ancestry review; PR #178/#192 remain separate parent gates. No privileged capability is added.

## Current-head scoped review refresh — PR #196 (2026-12-07)

Reviewed current head `8d5b708fc705dda606571b08d8d978a5fd93d535`, including the shared dispatcher parser, v2.0/v2.1 call paths, parser unit tests and v2.1 subprocess tests.

- The initial frame is scanned before protocol-version dispatch, request-ID extraction, Value materialization and DTO construction.
- Subsequent frames for both v2.0 and v2.1 use the same raw-frame parser.
- Duplicate keys are compared after JSON escape decoding; nested arrays/objects are traversed; the scanner enforces 128 nesting levels, 4,096 members per object, 16,384 total object members and 16,384 total array elements with checked arithmetic.
- Full input consumption and the 12 MiB frame bound remain enforced. Tests cover escaped duplicates, nested action duplicates, sibling/array positive controls, exact/over budgets and fail-stop subprocess behavior.
- Exact current-head Rust Core Tests passed all nine platform jobs and Contract Validation passed. No TypeScript CI result is claimed for this Rust-only change.
- No formal review submission, inline thread or independent security approval is present. PR #196 remains draft/open pending independent review and parent-stack ancestry reconciliation.

Scoped review comment #7473525950 records the result. No approval, write, patch application or command capability is enabled by this parser integration.

## Current-head scoped review refresh — PR #196 bounded raw-frame parser — 2026-12-07

Reviewed the current PR metadata head `fbe72fb23eda8c94a2f0e8ab0f62aeeca7759324` and the complete parser integration diff across the shared authority dispatcher, v2.1 subprocess tests and this design record.

- The initial frame is passed through the bounded raw-frame parser before protocol-version dispatch, request-ID extraction, `serde_json::Value` materialization and DTO construction.
- Subsequent v2.0 and v2.1 frames use the same parser before dispatch/correlation.
- Duplicate object keys are compared after JSON escape decoding; nested arrays/objects are traversed; object duplicate sets remain object-local.
- The scanner enforces depth 128, 4,096 members per object, 16,384 total object members and 16,384 total array elements per frame with checked increments, and rejects trailing input. The frame reader retains the 12 MiB bound.
- Tests cover escaped-equivalent duplicates, nested duplicate action keys, sibling/array positive controls, exact/over resource budgets, and v2.1 subprocess fail-stop behavior without an operational response for malformed frames.
- No blocking defect was confirmed in this scoped source review. No protocol capability is added by this parser change.

### Exact-head validation and integration
- Exact current-head Rust Core Tests and Contract Validation were observed running at the time of this review; GitHub check-run records were pending, not passed. Recheck the exact SHA before treating validation as complete.
- PR #196 is 11 commits ahead / 0 behind its declared PR #195 base `7293cbf8f31137babd39ba4d9be76e8d406d1e28`; GitHub reports mergeable=true. This is clean relative to its declared parent, not proof of final integration into `main`.
- No independent security approval or inline review thread is recorded. Keep draft/open pending exact-head CI completion, independent security review and final parent-stack audit.

This is a scoped source review only; it does not authenticate approval, authorize writes, apply patches or enable command execution.



## Current-head scoped code review — PR #196 raw-frame parser integration — 2026-12-07

Reviewed exact PR #196 head `b605d06b051d2472fe4996fce4b66e4c69fb3963`, including the complete three-file diff in `authority_v2.rs`, `sidecar_stdio.rs` and this design record.

- The shared parser is invoked on the first frame before protocol-version dispatch, Value construction, request-ID extraction or DTO deserialization. Both v2.0 and v2.1 follow-up frames pass through the same parser before dispatch.
- The `DeserializeSeed` visitor rejects duplicate decoded keys (including escaped-equivalent spellings), traverses nested objects and arrays, and keeps duplicate sets scoped to each object. Sibling objects and separate array objects can validly reuse key names.
- Resource checks use checked increments: depth 128, 4,096 members/object, 16,384 total object members/frame and 16,384 total array elements/frame. Full input consumption is required; the existing frame reader retains the 12 MiB bound.
- Tests cover duplicate and escaped-equivalent keys, nested object/array duplicates, sibling/array positive controls, depth and trailing-input rejection, exact/over object and total-member budgets, exact/over array budget, and real v2.1 subprocess fail-stop behavior for malformed hello/envelope/action and over-budget hello.
- Review found no blocking defect in this scoped diff. One implementation nuance: array-element accounting increments after parsing each element, so the first over-budget element is traversed before rejection. Traversal remains bounded by the 12 MiB frame cap, depth limit and object/member limits, and no Value is constructed during the scanner pass; this is not treated as a blocker.
- Exact-head Rust Core Tests [#47761873064](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47761873064) passed all nine configured Ubuntu/Windows/macOS jobs; Contract Validation [#47761873048](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47761873048) passed. No TypeScript CI run was returned or claimed for this Rust dispatcher/parser change.
- Declared-base compare to PR #195 head `7293cbf8f31137babd39ba4d9be76e8d406d1e28` is 12 ahead / 0 behind with matching merge base. This establishes child-to-parent ancestry only; PR #178/#192 parent-stack reconciliation and integration into main remain separate.
- Formal review submissions and inline review threads are empty. This is a scoped review, not independent security approval.

**Disposition:** PR #196 remains draft/open pending independent security review and parent-stack reconciliation. The parser change adds no approval, write, patch-apply or command capability. Do not merge/close PR #178/#192 or retarget parent branches based on this review.


## Current-head parser integration review — 2026-12-08

Reviewed PR #196 live head `8c65894613b86618b9d3dbd8b8d607273e8f3858` across `authority_v2.rs`, `sidecar_stdio.rs`, and this design record.

- `parse_frame_value` validates UTF-8, scans with a `DeserializeSeed` visitor, requires full input consumption, and only then materializes `serde_json::Value`. The first frame is parsed before protocol-version dispatch; subsequent v2.0 and v2.1 frames use the same parser before request-ID extraction/dispatch.
- Object keys are decoded to `String` before per-object `HashSet` comparison, so escaped-equivalent names collide. The set is scoped to each object, allowing the same key in sibling objects and distinct array elements.
- Checked counters enforce 128 nesting levels, 4,096 members per object, 16,384 object members per frame, and 16,384 total array elements per frame. The 12 MiB frame limit remains in the frame reader. Tests include exact/over object, total-member and nested-array limits, escaped duplicates, nested duplicates, positive controls, trailing-input rejection, and actual v2.1 fail-stop subprocess cases.
- Resource-boundary nuance retained for follow-up: array-element accounting increments after the child value has been scanned. Thus the first over-limit element's subtree is traversed before rejection. This does not construct `Value` during the scanner pass and remains bounded by the 12 MiB frame, depth and object/member limits, but an adversarial over-limit element can consume the remaining bounded scan work before rejection. Consider pre-incrementing/reserving the element count before `next_element_seed` so rejection occurs before traversing the first over-budget subtree; add a nested oversized-element regression if changed.
- No source blocker was found in the current scoped review. This does not establish exhaustive parser correctness or independent security approval.

### Exact-head validation and stack disposition
- The latest previously recorded green Rust Core Tests #47626242562 and Contract Validation #47626242604 are on older head `01e67d7940e61c2eaf4998812109e9fe94393063`, not current head `8c65894613b86618b9d3dbd8b8d607273e8f3858`.
- Current head is 9 commits ahead / 0 behind that validated commit, with source changes in `authority_v2.rs`; no exact-current-head workflow runs were returned. Rerun Rust Core Tests and Contract Validation before marking this integration validated.
- PR #196 declares PR #195 base at old SHA `7293cbf8f31137babd39ba4d9be76e8d406d1e28`; live PR #195 head is now `d20bd3f39bb1624351735c09124cdabdfe0c97ab`. Compare shows #196 14 ahead / 6 behind and diverged from current #195. Reconcile the child stack onto the corrected parent before merge-readiness claims; do not silently treat the stale base as current.
- Formal reviews and inline threads remain empty. Keep PR #196 draft/open; no privileged capability is added by this parser change.


## Current-head scoped source review — PR #196 — 2026-12-08

Reviewed current PR head `e458ec399719a8dc0635f566d4fbde121e850703`, including the three-file diff, raw JSON scanner, protocol subprocess regressions, and the live parent PR #195 state.

- No concrete blocking defect was confirmed in the scoped parser implementation. The pre-materialization visitor scans the initial hello before version dispatch and all subsequent frames for both v2.0/v2.1; decoded duplicate keys are rejected in nested structures while repeated keys in sibling objects remain valid.
- Limits remain: 12 MiB raw frame, 128 nesting levels, 4,096 members/object, 16,384 total object members/frame, and 16,384 total array elements/frame. Checked counters reject limit-plus-one before ordinary `Value` construction. The full-input check rejects trailing data.
- Parser unit and subprocess regressions cover duplicate and escaped-equivalent hello keys, duplicate follow-up envelope and nested action keys, sibling positive controls, nesting, trailing input, object-member boundaries, total-member boundaries, and nested-array boundaries.
- Exact-current-head Actions lookup returned no runs for `e458ec399719a8dc0635f566d4fbde121e850703`. Historical Rust Core Tests #47626242562 and Contract Validation #47626242604 apply to older source head `01e67d7940e61c2eaf4998812109e9fe94393063`; fresh exact-head Rust/Contract CI is required.
- PR #196's declared base `7293cbf8f31137babd39ba4d9be76e8d406d1e28` is stale against live PR #195 head `d20bd3f39bb1624351735c09124cdabdfe0c97ab`; compare is 15 ahead / 6 behind, diverged, mergeable=false. Reconcile with a Git-enabled checkout and inspect the resolved tree before integration.
- Formal review submissions and inline review threads are absent. This is a scoped first-pass review, not independent security approval.

**Disposition:** keep PR #196 draft/open pending parent-stack reconciliation, fresh exact-head Rust Core Tests and Contract Validation, and independent security review. The parser change does not add human approval or privileged operation authority.


## Exact-current-head parser/stack review refresh — PR #196 — 2026-12-08

- Re-fetched PR #196 at current head `9f7625e2e063f1b432ae15ecf3eb9d6ce2eb11c6`. Compared with source-review head `e458ec399719a8dc0635f566d4fbde121e850703`, the only intervening commit changes this security document (+14 lines); `authority_v2.rs` and `sidecar_stdio.rs` are unchanged.
- Re-reviewed the full three-file unique diff and parser source. The first frame is scanned before protocol-version dispatch, and all subsequent v2.0/v2.1 frames use the same raw parser before request-ID extraction/DTO dispatch. The scanner validates UTF-8, rejects decoded duplicate keys (including escaped-equivalent names) in nested objects/arrays, keeps duplicate sets object-local, enforces 128 nesting levels, 4,096 members/object, 16,384 total object members/frame, 16,384 total array elements/frame, requires full input consumption, and runs before Value materialization. The frame reader caps each newline-delimited frame at 12 MiB.
- Unit/subprocess coverage includes escaped duplicates, nested duplicate keys, sibling/array positive controls, nesting/trailing-input limits, exact/over object/member/array budgets, malformed hello/envelope/action and over-budget v2.1 hello fail-stop behavior.
- **Non-blocking resource-boundary nuance:** array-element accounting increments after `next_element_seed` has parsed the child. The first over-limit element's subtree is therefore traversed before rejection. No ordinary Value is constructed during this scanner pass, and work remains bounded by the 12 MiB frame, nesting and object/member limits; nevertheless, pre-reserving the element budget before scanning an over-limit subtree would make rejection earlier and more deterministic. Add a nested oversized-element regression if this is changed.
- Exact-head Rust Core Tests and Contract Validation lookups returned no runs for source head `e458ec...` or current docs-only head `9f7625...`. Historical green runs #47626242562/#47626242604 validate earlier head `01e67d...`, not this parser source. Exact-head CI remains required.
- Current live parent PR #195 head is `3e9851ca4fc1648c9ac07c648bcf4210e2b3a9cf`; PR #196 is **16 ahead / 8 behind**, diverged at `7293cbf8f31137babd39ba4d9be76e8d406d1e28`. Against its stale declared base it is 16 ahead / 0 behind. Against main it is 538 ahead / 106 behind and diverged. GitHub reports mergeable=false. A Git-enabled unique-commit/resolved-tree audit is required.
- **Critical sibling-stack integration blocker — PR #194 registration-generation lifecycle is not present in this PR #196 tree.** PR #194's current source resolves a Rust-owned `registration_id_by_wire_handle`, passes that generation ID to challenge issue/consume/revoke, invalidates challenges before adapter removal, retains the adapter on storage failure, and invalidates registration-bound challenges at EOF/shutdown. PR #196's current handler instead passes the IPC `workspace_handle` directly to `issue_for_registration`, `consume_for_registration` and `revoke_registration`; it revokes the registry adapter before challenge deletion; and its v2.1 EOF/shutdown paths simply return/drop state without the explicit registration invalidation. These are concrete source differences between the sibling stacks, not parser findings. Do not combine or integrate #194 and #196 until the generation-bound identity, fail-closed revoke ordering and EOF/shutdown cleanup are deliberately preserved in one resolved tree and covered by regression tests.
- Formal review submissions and inline review threads are empty. Keep PR #196 draft/open. Do not rebase/merge/close or retarget the branch without an explicit Git-enabled stack plan. No human approval, authorization, privileged write or command capability is enabled.

**Disposition:** parser implementation receives a scoped review with no confirmed parser correctness blocker; acceptance is blocked by missing exact-head CI, live-parent divergence and the concrete #194/#196 sibling-stack lifecycle mismatch. The post-parse array-budget check is a non-blocking hardening recommendation. Independent security review remains outstanding.


## Exact-current-head parser hardening and contract-parity review — PR #196 — 2026-12-09

### Current source and parser behavior
- Re-fetched PR #196 (`fix/v21-raw-json-parser-integration`) at source head `5ca9d0fef64700750b4511f5024a6fa076547379`. Relevant source blob: `core/loco-core/src/bin/loco_authority/authority_v2.rs` `799fe4b2edc073c08f6d85b1a349bfeef5744b6a`; subprocess regression blob: `core/loco-core/tests/sidecar_stdio.rs` `0b9e9686380dee15173b4eeb6d8ac4cba9c24171`.
- The common pre-materialization parser is invoked on the first frame before protocol-version dispatch and on subsequent v2.0/v2.1 frames before request-ID extraction/DTO dispatch. It validates UTF-8, decoded duplicate keys (including escaped-equivalent names), nested object/array structure, 128-level depth, 4,096 members/object, 16,384 total object members/frame, 16,384 array elements/frame, full input consumption and the 12 MiB frame bound before ordinary `serde_json::Value` construction.
- Existing tests cover duplicate/escaped hello keys, duplicate follow-up envelope and nested action keys, valid repeated names in sibling objects, nesting/trailing input, exact/over object/member/array budgets and v2.1 fail-stop subprocess behavior.

### Hardening change made on this branch
- Found that `visit_seq` previously incremented the array-element counter only after `next_element_seed` had scanned the element. A first over-budget element could therefore have its entire nested subtree traversed before the parser rejected it.
- Added `ArrayElementSeed`, which reserves the shared array-element budget inside the seed's `deserialize` method before delegating to the nested value visitor. Added a regression with 16,384 valid prefix elements followed by an over-budget object containing duplicate keys; it asserts the array-budget error wins, proving the nested object is not scanned first.
- Commit: `5ca9d0fef64700750b4511f5024a6fa076547379`. This is a source change, not yet CI-validated. The exact-head workflow lookup returned no runs; do not reuse historical green runs for this commit.

### Contract and client parity findings — open
- `contracts/sidecar-stdio.schema.json` at blob `533375e7a633958cd5143eb4d95b27c7c5ab4116` describes only the legacy protocol `1.0` hello/evaluate/shutdown messages and responses. No machine-readable protocol 2.0/2.1 schema is present in the `contracts/` tree at this head, despite the Rust DTO/handler and TypeScript client supporting 2.0 and 2.1. The existing schema therefore cannot serve as the authoritative contract or parity gate for the current sidecar protocol.
- `src/core/rustSidecarClient.ts` blob `8c586191b08cdd3b1835699454b8981743de7833` advertises protocol 2.0 by default and an opt-in 2.1 mode, sends 2.1 version negotiation fields, and checks exact response key sets and capability sets. However, `onStdout` decodes UTF-8 then calls `JSON.parse`; duplicate response keys are collapsed before those exact-key checks. This is a parser-asymmetry gap on the child-to-parent boundary. It is not the same trust direction as inbound request validation, but the protocol contract should explicitly decide whether child responses also require duplicate-key rejection and, if so, use a duplicate-aware parser before object construction.
- The TypeScript client has its own 12 MiB stdout frame bound, strict UTF-8 decoding, request-ID correlation, exact envelope/response keys and fail-stop behavior on malformed/mismatched responses. Its runtime checks are not generated from the legacy 1.0 schema, and no v2.0/v2.1 shared fixture/schema test currently establishes cross-language DTO parity.
- Do not silently widen or repurpose the legacy 1.0 schema. The follow-up should add versioned v2.0 and v2.1 schema definitions (or explicitly versioned separate files), derive them from the live Rust DTOs and TypeScript methods, add shared valid/invalid fixtures, and test both language implementations against those fixtures. Keep raw-frame duplicate detection as a separate parser-level rule because JSON Schema validation occurs after ordinary JSON object materialization and cannot detect duplicate source members.

### PR stack and validation disposition
- PR #196 remains open/draft, head `5ca9d0fef64700750b4511f5024a6fa076547379`, declared base PR #195 at stale SHA `7293cbf8f31137babd39ba4d9be76e8d406d1e28`. Live PR #195 head is `3e9851ca4fc1648c9ac07c648bcf4210e2b3a9cf`; compare PR #196 against that live parent is **18 ahead / 8 behind**, merge base remains the stale declared base, and GitHub reports mergeable=false. A Git-enabled stack reconciliation and resolved-tree review are required; do not merge/retarget blindly.
- Exact-head workflow lookup for `5ca9d0f...` returned no runs. Prior green runs recorded for PR #196 are on older source commits and do not validate the new ArrayElementSeed change. Rust Core Tests and Contract Validation must run on the exact new head. No TypeScript CI is claimed.
- PR #196 has no formal review submissions and no inline review threads. This is a scoped first-pass review, not independent security approval. Keep PR #196 draft/open; no approval, writes, patch application or command execution is enabled.

### Next work
1. Obtain exact-head Rust Core Tests and Contract Validation for `5ca9d0f...`; if the PR Actions workflows do not trigger, use the repository's normal authorized CI path rather than treating absence of runs as success.
2. Reconcile PR #196 onto the current PR #195 head and audit the resolved combined tree, including registration-generation identity, fail-closed revocation ordering and EOF/shutdown challenge invalidation requirements already recorded in this design history.
3. Add versioned protocol 2.0/2.1 schemas and shared Rust/TypeScript fixtures; decide and test whether child-to-parent duplicate-key rejection is part of the protocol contract.
4. Only after those gates, request independent security review. Do not merge or close PRs #178/#192/#195/#196 as part of this scoped review.

**Disposition:** array-budget pre-reservation hardening implemented but not CI-validated; parser source review scoped; protocol schema/client parity remains open; PR stack is divergent from its live parent; independent security approval remains absent.


### Versioned schemas and child-response parser parity — 2026-12-09

- Added separate contracts/sidecar-stdio-v2.0.schema.json and contracts/sidecar-stdio-v2.1.schema.json. The legacy sidecar-stdio.schema.json remains the 1.0 schema and was not repurposed. The new schemas cover the v2 handshake, evaluate, register/capture/revoke, shutdown, response and error envelopes; 2.1 additionally covers explicit version negotiation and binding-challenge issue/consume messages.
- Added shared 2.0 and 2.1 hello request fixtures. Rust's raw-frame parser test module now deserializes both with the corresponding strict Rust DTO and calls their validation methods. TypeScript tests load the same fixtures and exercise the 2.1 client selection/handshake path. Added Python Draft 2020-12 schema tests for both positive fixtures and negative downgrade/unknown-field cases.
- Chose to reject duplicate decoded object keys in child-to-parent responses as well as parent-to-child requests. RustSidecarClient.onStdout now runs a recursive raw-text scanner before JSON.parse; it rejects duplicate keys (including escaped-equivalent names), excessive nesting, object-member and array-element budgets, and trailing input. It mirrors the Rust parser's 128-depth, 4,096 per-object, 16,384 total-object-member and 16,384 total-array-element ceilings. A fake-child regression emits a duplicate requestId response member and expects fail-closed termination.
- Latest code head for this work is 1c9847a9635dcd133b8be35b69440c86d5b3ee15. Relevant source/test/schema/fixture updates are included in PR #196. This is submitted code and test coverage, not a test pass: exact-head workflow lookup for this head returned no pull_request or push runs and no commit statuses. Rust Core Tests, Contract Validation and TypeScript CI must validate this exact head before the parser/schema parity work can be accepted.
- Schema parity remains a bounded first pass, not a claim of complete generated parity. JSON Schema string length is character-based and cannot express the Rust DTO's UTF-8 byte ceilings; Rust byte checks and raw-frame limits remain authoritative. JSON Schema also cannot detect duplicate raw object members after materialization. The new Python tests currently exercise hello fixtures and selected handshake failures; expand fixtures to every request/response variant and add cross-language invalid vectors before declaring complete parity.
- A DTO-by-DTO follow-up is still needed for subtle constraints that JSON Schema cannot express directly (for example byte-length semantics and validation performed in Rust after deserialization). Do not infer that schema validation replaces Rust DTO validation, path validation, session sequencing or authorization checks.
- PR #196 is open/draft, latest source head 1c9847a..., 32 commits ahead / 8 behind live PR #195 head 3e9851c..., diverged at stale base 7293cbf...; GitHub reports mergeable=false. No formal review submissions or inline threads exist. No independent security approval. Do not merge/retarget blindly; reconcile ancestry and audit the combined tree first.

Disposition: child-response duplicate-key rejection and versioned schema/fixture scaffolding are implemented on PR #196, but exact-head CI is absent, fixture coverage is incomplete, schema-to-DTO parity needs expansion, parent-stack ancestry is divergent, and independent security review is outstanding. Keep PR #196 draft/open; privileged writes, patches and commands remain disabled.


### Child-response Unicode-scalar parser parity follow-up — 2026-12-09

- A follow-up source review found that JavaScript JSON.parse accepts escaped unpaired UTF-16 surrogate values such as \uD800. The raw duplicate-key scanner previously used JSON.parse to decode string tokens for key comparison and therefore could allow an invalid Unicode scalar sequence to reach the materialized response object, unlike the Rust serde_json parser.
- Added hasValidUnicodeScalars() to the TypeScript raw-frame scanner and validate every decoded JSON string token (both object keys and string values) before returning it. The scanner now rejects unpaired high/low surrogate escapes before ordinary response object materialization.
- Added a fake-child regression that emits a decision message containing an escaped lone high surrogate; the client must fail closed and terminate the child. This complements the separate decision-message scalar-length checks in PR #197; it is raw JSON parser parity, not a replacement for DTO message bounds.
- Source commit 87bc3ba9cf966f466464decbdc6285457743dd82; regression test commit 6959f8606f29d9095fb7d3fb5909aadf75444d3e; current branch head 6959f8606f29d9095fb7d3fb5909aadf75444d3e.
- Exact-head workflow lookup for 6959f8606f29d9095fb7d3fb5909aadf75444d3e returned no pull_request or push runs and no commit statuses. No test pass is claimed. The parser/schema changes remain CI-unvalidated and the PR #196 stack remains divergent from the approval-generation and decision-contract branches.

**Disposition update:** decoded string-token Unicode scalar validity is now checked before materialization on the TypeScript child-response path. Exact-head CI, complete shared fixtures, DTO/schema parity expansion, parent-stack reconciliation and independent review remain open.


### Current-head continuation review — PR #196 — 2026-12-09

- Re-fetched PR #196 at documentation-inclusive branch head `86da836e5b31a467e37ef13c5516a9e5288b0d3a`. The head commit changes this design document only; the current Rust dispatcher source blob is `1c578ae3f08c7cc50bcae6bfb3d1bda0945da292`, subprocess test blob is `0b9e9686380dee15173b4eeb6d8ac4cba9c24171`, TypeScript client blob is `ebea3bdd046194c6f6bedd01c55aee60967ccec9`, and client regression-test blob is `0341fc66dbd73fbd3196d06926f491d0e881ee8a`. The parser source/test code head is `6959f8606f29d9095fb7d3fb5909aadf75444d3e`; the later `86da836...` commit is documentation-only.
- Re-reviewed the Rust `DuplicateKeySeed`/`DuplicateKeyVisitor` scanner. It validates UTF-8 and the full raw frame before materializing `serde_json::Value`; compares decoded keys within each object; traverses nested objects/arrays; and applies checked limits of 128 nesting levels, 4,096 members/object, 16,384 total object members/frame, 16,384 total array elements/frame, and 12 MiB/frame. `ArrayElementSeed` reserves an array slot before descending into the element, so an over-budget nested subtree is rejected before scanning it. The same first-frame parser runs before v2.0/v2.1 version dispatch, and subsequent frames use it before request-ID extraction and DTO dispatch.
- Re-reviewed the TypeScript child-response path. The client now scans raw response text before `JSON.parse`, rejects decoded duplicate keys, trailing input, excessive nesting and object/array budgets, and validates decoded string tokens for paired Unicode scalar values before materialization. The fake-child tests cover duplicate response request IDs and escaped lone-surrogate response values. Rust `serde_json` independently rejects invalid surrogate escapes on inbound frames.
- The separate v2.0/v2.1 schemas and hello fixtures are present, with Python schema checks, Rust DTO fixture deserialization, and TypeScript 2.1 handshake fixture coverage. This remains first-pass parity only: current shared fixture coverage does not exercise every request/response variant, and JSON Schema character-count limits cannot express the Rust UTF-8 byte ceilings. Keep Rust DTO byte validation and raw parser rules authoritative; do not claim schema/DTO parity complete.
- **No exact-current-code-head CI was returned.** Workflow lookup for code/test head `6959f860...` and docs-only branch head `86da836...` returned no pull_request or push runs and no commit statuses. Historical PR #196 green runs refer to older commits and are not evidence for the latest scanner, TypeScript response parser, schemas or fixtures. Rust Core Tests, Contract Validation and TypeScript CI remain required on the current code head.
- **Confirmed sibling-stack integration blocker (not a parser defect):** the live PR #194 source at `fix/approval-registration-generation-lifecycle` resolves the wire workspace handle through `registry.registration_id_by_wire_handle()` and uses that Rust-minted generation ID for challenge issue/consume/revoke; it invalidates challenges before adapter removal, retains the adapter if invalidation fails, and explicitly invalidates registration-bound challenges at EOF/shutdown. The current PR #196 handler still passes the caller-supplied `request.workspace_handle` directly to `issue_for_registration`, `consume_for_registration` and `revoke_registration`; it removes the registry adapter before challenge deletion and its v2.1 EOF/shutdown paths return without the explicit registration-generation invalidation. These differences are confirmed in the current source files, not inferred from PR descriptions. Preserve the #194 generation-bound identity and fail-closed lifecycle semantics when resolving the stack; do not integrate the parser branch in isolation as a complete v2.1 authority handler.
- PR #196 remains draft/open and GitHub reports `mergeable=false`. It declares PR #195 base SHA `7293cbf8f31137babd39ba4d9be76e8d406d1e28`; live PR #195 head is `3e9851ca4fc1648c9ac07c648bcf4210e2b3a9cf`. The current compare is 36 ahead / 8 behind and diverged at the stale declared base. PR #194 is a separate sibling stack; comparison of #194 and #196 is also diverged (40 ahead / 23 behind at their common base). Git-enabled unique-commit and resolved-tree reconciliation is required; REST compare counts do not establish a safe merge/rebase result.
- Formal review submissions: 0; inline review threads: 0. No independent security approval is recorded. Keep PR #196 and sibling PRs #194/#195 open/draft; no merge, close, rebase, retarget or branch deletion is authorized by this review. Workspace writes, patch application and command execution remain disabled.

**Disposition:** the duplicate-aware bounded raw-frame parser and child-response parser parity are implemented and received a scoped current-source review with no new parser defect confirmed. The task is **partially complete**, not accepted: exact-head CI is absent, v2.0/v2.1 fixture/DTO parity is incomplete, PR #196 is diverged from its live parent, and the #194 registration-generation/revoke/EOF lifecycle changes are not present in #196's current resolved source. Independent security review remains required.


## Exact-current-head integration gap review — PR #194 — 2026-12-09

Revalidated PR #194 at head 894417790c15d1a9155659da5ff6c34d07cca366, including its generation-binding source, current v2.1 handler, ApprovalStore and subprocess integration regression. Exact-current-head Rust Core Tests #48130044964 and Contract Validation #48130045026 both completed successfully. No formal review submissions or inline review threads are present.

### Confirmed lifecycle properties

- WorkspaceRegistry mints a separate 256-bit registration_id for each adapter registration. The ID is internal registry state, not accepted from IPC; the wire workspace handle is resolved to the current registration ID by Rust.
- Challenge issue/consume/revoke operations hash and bind the internal registration ID. The subprocess regression registers the same root twice, proves the old challenge is rejected when presented with the new handle, proves the new challenge succeeds for the new generation, and demonstrates that the old generation remains live until explicitly revoked.
- Revoke first invalidates registration-bound challenge rows. If the store operation fails, the handler retains the adapter and returns an error. Only after successful invalidation does it remove the registry entry.
- v2.1 EOF and graceful shutdown invoke transactional invalidation of registration-bound challenge rows before dropping registry/store state. The cleanup deletes persisted rows before removing matching process-global monotonic deadline entries; if the deadline mutex is poisoned after commit, cleanup reports an error but persisted challenges are already unavailable, so this is fail-closed for use with an availability caveat.
- The handler remains sequential. No concurrent registry/store atomicity is claimed. Registration-generation identity is not authenticated user presence, parent-process identity or approval evidence.

### Cross-branch integration blockers

- **PR #190 is not integrated.** In this branch, issue_inner samples wall and monotonic time and checks snapshot freshness before acquiring SQLite's IMMEDIATE transaction. consume_inner also samples both clocks and checks freshness before acquiring its write transaction. A lock wait can therefore consume challenge TTL and allow consume to evaluate expiry using stale pre-wait timestamps. PR #190 contains the post-lock clock-sampling correction and bounded SQLite retention, but it is a separate divergent branch. Do not accept this lifecycle branch without the resolved tree carrying the post-lock semantics.
- **PR #193 is not integrated.** The three adapters on this branch still construct CapturedWorkspaceSnapshot with new() after acquisition; the pre-acquisition monotonic instant is not preserved. PR #193 now has a shared injected-clock/acquisition wrapper and deterministic stale/exact-boundary tests on a separate branch. Merge/reconcile those source changes into the generation-bound tree and re-review the resolved adapters. The PR #193 follow-up also corrected a macOS omission that was present in its earlier implementation.
- **PR #196 is not integrated.** The v2.1 handler in this branch parses raw frames through serde_json::Value before DTO dispatch; duplicate raw object members are therefore collapsed. PR #196 adds the Rust pre-materialization parser and TypeScript child-response duplicate-key scanner plus versioned v2 schemas, but remains on a divergent stack. Preserve the parser on both directions in the combined tree.
- The PR #194 declared parent is impl/authority-approval-protocol-v21 at 17a34db9cf961337f7c7a59a3aed9c637ea9aa6e; PR #194 is linear against that declared base. Its comparison with PR #190's live head 63f2fe2ecf424bb23951cbdd0cca677991a61c7c is divergent (264 ahead / 13 behind at common base f5ea3aab794ecf752a4c107cfeb325d262fc1e92). This is not a safe merge-ready stack; a Git-enabled unique-commit and resolved-tree audit is mandatory.

### Disposition

PR #194's registration-generation lifecycle and fail-closed revocation/EOF cleanup are scoped-reviewed, and exact-head Rust/Contract CI is green. The source branch is **not integration-complete**: post-lock expiry, pre-acquisition capture freshness and duplicate-aware raw-frame parsing are absent from this branch. Keep PR #194 draft/open; reconcile #190/#193/#196 in a single resolved tree and rerun exact-head CI before independent security approval. Do not enable authenticated approval, writes, patch application or command execution.

## Exact-current-head review refresh — PR #195 protocol v2.1 fail-stop lifecycle — 2026-12-08

- Re-fetched PR #195 at head `938a1c99237ef8a58b9ade91db9730cd88f19e9a`. Compared with test/source review head `d20bd3f39bb1624351735c09124cdabdfe0c97ab`, the only intervening commit changes this security document (+35 lines); `core/loco-core/tests/sidecar_stdio.rs` is unchanged. The current eight subprocess regression tests remain the reviewed test source.
- Reconfirmed coverage for unknown message type, malformed JSON, duplicate request ID, terminal shutdown with queued later frame, invalid UTF-8, blank frame, missing newline delimiter and duplicate hello. Tests require process-fatal exit and restrict emitted responses to the accepted handshake or terminal shutdown acknowledgement. No production handler/client implementation is changed by this PR.
- Exact test/source head Rust Core Tests [#48048105754](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48048105754) and Contract Validation [#48048105765](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48048105765) both passed. Current docs-only head `938a1c...` has no new workflow runs; the source test blob is unchanged from the validated head.
- Current declared parent compare is 11 ahead / 0 behind with merge base `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`; compare with main is 529 ahead / 106 behind and diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. GitHub reports mergeable=true against the declared base; this does not establish mainline integration.
- **Integration blocker remains:** the parent v2.1 dispatcher materializes raw frames into `serde_json::Value` before DTO dispatch; duplicate-key and member-budget rejection require the separate strict raw-frame parser integration in PR #196 and a combined resolved-tree validation. PR #195 alone does not establish parser-integrity coverage.
- Formal review submissions and inline threads are empty; independent security approval is absent. Keep PR #195 draft/open pending independent review and parser-stack integration/resolved-tree audit. No production capability, approval authority, privileged write or command execution is enabled.

## Three-stack resolved integration candidate — 2026-12-09

This candidate tree combines the raw duplicate-aware parser and TypeScript response scanner/versioned contracts from PR #196 with Rust registration-generation binding, transactional invalidation-before-adapter-removal, and EOF/shutdown cleanup from PR #194. It also carries the eight fail-stop subprocess tests from PR #195 and the PR #194 EOF cleanup regression. This is a GitHub API-created candidate tree; exact compilation and test validation are required before acceptance. It does not constitute independent security approval.


### Candidate source review and exact-head validation request — PR #200 — 2026-12-09

- Candidate commit: `2727aecd516169a6d93bfc35de6b9c4d2956b2f1`; ordered parents are live PR #195 `3e9851ca4fc1648c9ac07c648bcf4210e2b3a9cf`, PR #194 `5970c6492bd0d89cdaf7931812891d754d6eb224`, and PR #196 `3248ffa3c9ff60bc63584d6c433ad16c7528bf0f`. This is an explicit three-parent integration commit, not a fast-forward or a claim that the component PRs are merged.
- Candidate Rust handler blob `c7b7df061d952f89a1b71fa5198d44db1c3b78d7` was inspected after construction. It retains the shared raw-frame parser on the initial frame and subsequent v2.0/v2.1 frames; issue/consume/revoke resolve the wire handle to a Rust-minted registration ID; revocation invalidates challenges before removing the adapter; EOF and graceful shutdown invalidate all registration-bound challenges before dropping state.
- Candidate ApprovalStore blob `da6b4e2f6ade1eec8b1e108c6b9cc4a304fef681` and WorkspaceRegistry blob `8a853be44bb7e0ebe5ad48cbfb2ad221e56f2741` are the reviewed PR #194 implementations. The merged subprocess file blob `15525b1f62e6c8cd03ee480ee5af0063ec254463` retains the PR #196 duplicate-key/resource tests, all eight PR #195 fail-stop tests, and PR #194's EOF registration cleanup regression (18 v2.1-specific tests in the file).
- The PR #200 compare against the shared protocol base is linear at 73 commits ahead / 0 behind, merge base `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`, with 13 changed files. GitHub currently reports mergeable=true. The three parent SHAs were re-read from the created commit and match the intended component heads.
- Exact-head workflow lookup for `2727aecd...` currently returns no pull_request or push runs and no commit statuses. This candidate is **not yet CI-validated**. Require Rust Core Tests, Contract Validation and TypeScript CI on the final source tree; inspect the resulting logs and do not treat the mergeable flag as a test result.
- This candidate is a scoped first-pass merge construction via GitHub's Git object API; no local compiler or test suite was run. A full independent resolved-tree/security review and formal independent review are still required. Keep PR #200 draft/open and do not merge or close PRs #194/#195/#196.

**Disposition:** the source-level lifecycle mismatch identified between #194 and #196 has been reconciled in a single candidate tree with all three parent histories retained. This advances the stack reconciliation task to **candidate assembled / validation pending**; it does not complete acceptance.


### Exact candidate CI result — PR #200 — 2026-12-09

- After the first CI attempt identified and fixed (1) an incorrectly escaped Rust raw-frame fixture, (2) a missing `FakeChild.decisionMessage` fixture field, (3) serde_json's independent recursion ceiling conflicting with the declared 128-depth parser boundary, and (4) TypeScript scanner `while (true)` lint violations, the corrected source head is `e86fc8d1ab453d74fe550c419acc86a1aee5c327`.
- Enabled serde_json's `unbounded_depth` feature and disabled its independent recursion ceiling only after the duplicate-aware scanner has applied the explicit 128-level bound. Both the scanner pass and subsequent `Value` materialization now use the same bounded raw input. The exact-depth test passes on all Rust CI targets.
- Exact-source-head CI passed:
  - Rust Core Tests run [#48242667210](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48242667210): all 9 platform jobs passed (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15/15 Intel/26/26 Intel).
  - Contract Validation run [#48242667031](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48242667031): passed, including schema tests, digest vectors and cargo tests.
  - TypeScript CI run [#48242667122](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48242667122): Node 20 and Node 22 passed compile, all 45 tests and lint.
- These are CI results for source head `e86fc8d...`. This document update is documentation-only; source/test blobs remain unchanged. No formal PR review submissions or inline review threads exist; independent security approval is still absent.
- PR #200 remains open/draft. GitHub reports mergeable=true against the shared protocol base. Do not merge until an independent reviewer has reviewed the three-parent tree, including the parser's bounded use of `unbounded_depth`, lifecycle invalidation failure paths and all protocol fixtures.

**Disposition:** candidate integration source and cross-platform CI gates now pass at exact code head `e86fc8d...`. The stack reconciliation is **implemented and CI-validated as a candidate**, but it is not approved or merge-ready because independent security review and formal approval are outstanding.


## Current-head fail-stop client review continuation — PR #200 — 2026-12-09

A current-head review of the TypeScript child-response path found a lifecycle gap in `RustSidecarClient.fail()`: when a protocol-integrity failure arrived with no request pending (for example, an unsolicited response between operations), the client cleared capabilities and marked itself not started but left the child process attached/alive. A later start could spawn a replacement while the invalid session process remained alive.

### Correction committed to the integration branch

- Source commit `65b6102c67d82bd53a06aadd70ff5eb40f4308d3`: `fail()` now always invokes `terminate()`, including no-pending protocol-integrity failures. `terminate()` clears the process reference before killing; repeated cleanup from exit and request-level handlers is safe.
- Regression test commit `4493fb24f626e11453c1a8e28fca0a15287c21c6`: after a successful handshake, the fake child emits an unsolicited valid-shaped response with no pending request; the test asserts the child is killed and capabilities are cleared.
- Finding/fix discussion: PR #200 comment #7542859474.

### Validation and disposition

- Current integration head after the correction: `4493fb24f626e11453c1a8e28fca0a15287c21c6`.
- Exact-head workflow lookup currently returns no runs. Run TypeScript CI, Rust Core Tests and Contract Validation on this exact head; prior green results do not cover the new fail-stop correction.
- This correction closes the no-pending unsolicited-frame process-retention gap only. It does not reconcile PR #190's post-SQLite-lock time sampling or PR #193's pre-acquisition snapshot freshness into the resolved tree.
- Keep PR #200 draft/open pending exact-head CI, #190/#193 integration, full resolved-tree review and independent security approval. This is a scoped author-associated review/fix, not independent approval.

## PR #201 scoped security review — approval lock ordering and snapshot freshness — 2026-12-09

### Reviewed source
- Reviewed PR #201 at exact head `99e595db09383f78f131c5deb30b024036aa3cae`, including ApprovalStore, v2.1 authority handler, workspace registry, all three platform snapshot adapters, shared snapshot payload wrapper, raw-frame parser, TypeScript sidecar client/tests and v2.0/v2.1 contract fixtures.
- `issue_inner` and `consume_inner` acquire SQLite `TransactionBehavior::Immediate` and validate the active process epoch before sampling wall/monotonic time or checking snapshot freshness. Thus time spent waiting for the write reservation is included in challenge TTL/expiry and snapshot age. Clock/binding errors occur before row/cache mutation; transaction drop rolls back the reservation.
- Linux, macOS and Windows adapters sample `process_monotonic_now` through `capture_snapshot_with_start_time` before platform-specific acquisition. The resulting `CapturedWorkspaceSnapshot` carries that start instant, so acquisition duration consumes the freshness budget.
- v2.1 issue/consume/revoke resolve the opaque wire handle to the registry's Rust-minted registration ID and bind ApprovalStore records to that ID. Revocation deletes registration-bound challenge rows before dropping the adapter. EOF and graceful shutdown invalidate registration-bound challenges before dropping session state.
- Rust raw-frame parsing still rejects duplicate decoded keys, invalid UTF-8, trailing input and configured nesting/member/array budget violations before `Value` materialization. TypeScript response handling retains duplicate-key and Unicode-scalar validation and terminates the child on protocol-integrity failure.

### Exact-head validation
- Rust Core Tests #48262600500 passed all 9 configured jobs: Ubuntu 22.04/24.04/26.04, Windows 2022/2025 and macOS 15/15 Intel/26/26 Intel.
- Contract Validation #48262600599 passed.
- TypeScript CI #48262600504 passed on Node 20 and Node 22.
- PR #201 is 135 commits ahead / 0 behind its declared v2.1 base and 51 commits ahead / 0 behind PR #200's current head. The declared base merge point matches the live base SHA. Aggregate compare results are not a substitute for a full Git-enabled resolved-tree and ordered-parent audit.

### Review findings and disposition
- The two-connection busy-handler tests are important: they verify consume expiry is rechecked after lock wait and issue TTL begins after lock wait. The wrapper test confirms snapshot acquisition time is included in freshness age.
- Scoped review found no new direct source defect. Review is not independent approval: PR #201 has no formal GitHub review submissions or inline review threads.
- Retain explicit failure semantics: if SQLite challenge invalidation fails during revoke/session cleanup, do not drop a live registration while leaving its outstanding challenges valid. The current revoke path reports failure and retains the adapter; EOF/shutdown cleanup errors fail the session rather than reporting successful shutdown.
- This is still a prototype integration candidate. No human-presence authentication is implied by challenge binding; no write, patch or command capability is authorized.

**Disposition:** first-pass scoped review complete and exact-head CI green. Keep PR #201 draft/open pending independent Rust/security review, full resolved-tree/parent audit and policy acceptance. No merge or branch cleanup.

## Current-head protocol error-handling review — PR #201 / v2.1 — 2026-12-11

Reviewed the current integration branch `integration/v21-approval-snapshot-freshness` at head `f7ea9ebb17ae6a4f8720646d24aba579fca675b2`, alongside the v2.1 component branch `impl/authority-approval-protocol-v21`. This was a scoped source review of the protocol handler, DTO, integration test and current PR discussion; it is not an independent security approval.

### Finding — malformed and unknown messages have inconsistent/fatal handling

In `core/loco-core/src/bin/loco_authority/authority_v2.rs::run_v21`, deserialization and DTO validation failures for known messages still propagate through `?` as a process-level `Err`. The duplicate-`hello` arm returns `Err`, and the unknown-message arm returns `Err`. The extracted `requestId` is unused on these paths, so no correlated error envelope is emitted. This remains true after the PR #201 parser/freshness/registration integration. The raw-frame parser correctly rejects invalid UTF-8, duplicate decoded keys, trailing input and resource-budget violations before DTO construction, but those rejections also terminate the sidecar.

The existing `protocol_v21_rejects_unknown_ipc_fields_and_exits_without_processing_request` regression explicitly expects a malformed DTO to exit the process. Existing tests similarly expect fatal handling for unknown message type and duplicate handshake. They do not define a comprehensive client-visible contract for invalid request IDs, duplicate request IDs, post-shutdown messages, or multiple pending requests when a single malformed request terminates the process.

**Impact:** one malformed or unknown request can terminate the authority process, dropping all process-local workspace registrations and outstanding binding challenges. This creates an avoidable availability / restart surface unless fail-stop behavior is deliberate, documented and mirrored by a robust client lifecycle contract. Fatal termination remains appropriate for raw framing/parser-integrity failures if explicitly specified; it should not be conflated silently with ordinary DTO and session validation errors.

### Required resolution

Choose and document one policy before accepting the v2.1 integration:

1. Recoverable protocol policy: return stable, non-sensitive v2.1 error envelopes correlated to a safely validated request ID for malformed known DTOs, unknown message types and recoverable session errors. Preserve process termination for raw framing/UTF-8/duplicate-key/resource-integrity failures. Ensure error envelopes never echo untrusted fields or disclose paths, challenge existence, storage details or secrets.
2. Explicit fail-stop policy: specify that all malformed/unknown/session-invalid requests terminate the process; define how the TypeScript client fails all pending requests, serializes termination/restart, re-registers workspaces, and prevents retries of privileged operations. Add end-to-end tests proving the contract.

In either policy, validate correlation IDs before use, preserve bounded request/session limits, invalidate outstanding challenges on teardown, and do not automatically retry a read/write/patch/command that might be replayed.

### Validation and disposition

- PR #201 exact head `f7ea9ebb17ae6a4f8720646d24aba579fca675b2`: Rust Core Tests #48722443711 success (9/9 platform jobs), Contract Validation #48722443833 success, TypeScript CI #48722443736 success. These CI results do not resolve the protocol contract finding.
- PR #201 has no independent formal review submissions or inline review threads recorded. Keep PR #201 draft/open.
- This scoped review found no reason to change the fail-closed policy for workspace writes, patch application, command execution or human approval. All remain disabled.
- Full unique-commit/ordered-parent/resolved-tree reconciliation across PR #151/#150/#149 and #194/#195/#196/#190/#193/#200/#201 remains outstanding; REST compare counters are not a substitute. Do not merge, rebase, close or delete branches based solely on compare metadata.

**Disposition:** scoped current-source review complete with an open protocol contract / availability finding; not independently security-approved and not merge-ready.


## Protocol v2.1 malformed-message policy — explicit fail-stop contract (2026-12-11)

### Decision

Adopt the **explicit fail-stop policy** for v2.1 session-invalid input rather than attempting to continue a session after malformed or unsupported requests. The current implementation already treats these conditions as fatal, and the raw-frame parser deliberately rejects ambiguous or integrity-compromised input before DTO construction. Continuing after such failures would require a more complex resynchronization and state-integrity proof. This decision documents the existing behavior; it does not claim that every client-lifecycle acceptance test is complete.

### Failure classes and wire behavior

| Input / condition | Required behavior | Correlated response |
|---|---|---|
| Invalid framing, blank/truncated/oversized frame, invalid UTF-8/JSON, duplicate decoded keys, trailing input, nesting/member/array budget violation | Terminate the v2.1 session; do not attempt resynchronization | None |
| Missing, malformed or invalid request ID; duplicate request ID | Terminate the session; never synthesize or reflect an untrusted ID | None |
| Unknown message type; malformed known DTO; unknown DTO fields; invalid protocol version; invalid session sequencing or duplicate hello | Terminate the session; do not process the request | None |
| Request after accepted shutdown | Ignore subsequent input because shutdown is terminal; emit no further response and exit successfully | None |
| Valid request rejected by policy/domain validation after successful DTO/session validation | Emit the existing bounded v2.1 `error` envelope using the validated request ID and stable error code | Yes |
| Valid shutdown request | Emit the v2.1 shutdown acknowledgement, invalidate all registration-bound challenges, drop registry state and exit | Yes |

Error messages must remain bounded and non-sensitive. Never echo attacker-controlled fields, filesystem paths, challenge contents, registration identifiers, storage details or secrets. A valid request-scoped denial must not be confused with a parser/DTO/session-integrity failure.

### TypeScript client lifecycle contract

- The client permits **one outstanding request per child process**; concurrent requests are rejected before they are written. Therefore a single malformed request cannot fan out across multiple in-flight request promises in the current client architecture.
- Unexpected child exit, protocol-integrity failure, timeout or cancellation rejects the outstanding request, clears runtime capabilities, invalidates the process reference and enters the shared serialized termination path.
- A replacement process must not spawn until the previous child has exited. If termination cannot be confirmed, restart remains blocked.
- Restart is an explicit caller action, bounded by the client's restart budget/backoff. The client must not replay the failed request or automatically retry any operation; callers must reacquire workspace registrations and take a fresh snapshot before a new request.
- A failed or ambiguous operation is treated as having an unknown outcome. No write, patch or command may be automatically retried. Such capabilities remain disabled in this prototype.

### Source review and remaining acceptance tests

The current integration source supports this policy in part: `run_v21` propagates malformed DTO, unknown-message and session-state failures; raw parsing rejects invalid/duplicate-key input; shutdown is terminal; the TypeScript client enforces one outstanding request, rejects its pending exchange on child failure, clears capabilities, serializes termination/restart and does not replay requests. Existing Rust tests cover malformed DTO, unknown message type, malformed JSON, duplicate request ID, duplicate keys and post-shutdown behavior. Existing TypeScript tests cover unexpected exit/capability clearing, unsolicited-frame termination and delayed-exit restart serialization.

Before this contract can be marked validated, add/confirm deterministic tests for: invalid/missing request ID; malformed v2.1 hello; child exit while a request is pending (assert exactly one rejection); timeout/cancellation with no replay; restart-budget exhaustion; failed child termination permanently blocking replacement; and caller-level workspace re-registration/fresh capture after restart. Preserve the one-request invariant unless a separately reviewed multiplexing design is introduced.

**Disposition:** policy decision and source-level alignment documented; **partially complete**, not independently security-approved. Run exact-head TypeScript CI, Rust Core Tests and Contract Validation after the missing lifecycle tests are added. Keep PR #201 draft/open; do not merge, close or delete component branches. No production authority, authenticated human approval, writes, patch application or command execution is enabled.


## Protocol v2.1 lifecycle regression follow-up — 2026-12-11

A focused regression candidate is submitted on branch `test/v21-lifecycle-recovery-acceptance` (stacked on PR #201):

- Rust sidecar integration tests now exercise a v2.1 hello with a missing `requestId` and one with an invalid request ID. Both must terminate before handshake output; no correlated response is emitted.
- TypeScript client tests exercise exhaustion of the three-start budget after repeated handshake failures.
- TypeScript client tests exercise a child that remains alive after both termination signals; the client must permanently refuse to spawn a replacement.
- TypeScript client tests model process-local workspace registrations: after a child restart, the old handle is rejected by the new process and a new registration is required before capture.
- The existing `fails an in-flight request when the child exits unexpectedly` test already verifies that the pending caller rejects on child exit. This is existing coverage, not a newly added test.

**Validation status:** source/test changes are committed; exact-head TypeScript CI, Rust Core Tests and Contract Validation remain pending on the candidate PR. Do not treat this test submission as passing validation or security approval.

**Scope:** tests only; no production transport, approval-store, workspace adapter, write, patch or command behavior is changed. The independent protocol/security review and full ancestry/resolved-tree audit remain open gates.


## PR #202 exact-current-head review — 2026-12-12

Reviewed PR #202 / \`test/v21-lifecycle-recovery-acceptance\` at exact head \`f59b55c6284faf57ad16173915442874060cdc4c\`.

- Rust sidecar integration tests cover missing and invalid v2.1 hello \`requestId\`; both require process failure and zero stdout handshake bytes. The v2.1 request validator uses the shared request-ID validator before emitting the handshake.
- TypeScript fake-child tests cover the three-start budget, refusal to replace a process whose termination is unconfirmed, and workspace re-registration after restart. The production client clears capabilities and serializes termination/restart without replaying the failed request.
- The re-registration regression is fake-child/client-level only. Add/retain a real Rust sidecar process-restart integration test proving a handle issued by process A is rejected by process B; the fake child does not prove the native server lifecycle.
- No direct blocking defect was confirmed in this scoped tests/docs-only delta; no production runtime behavior is changed.
- Exact-head Rust Core Tests #48735953525 passed; Contract Validation #48735953529 passed; TypeScript CI #48735953517 passed.
- PR #202 declares base SHA \`c7bdaaaf3d498869b5bb1c71a574bbdbef63b200\`; live PR #201 head is \`60aea844b8502d94f69fc30110550c4918accc05\`. Compare live PR #201 -> PR #202: 7 ahead / 3 behind, diverged; GitHub reports non-mergeable. Git-enabled ordered-parent and resolved-tree reconciliation remains mandatory.
- Formal review comment/review: https://github.com/Veeresh-11/Loco-Agent/pull/202#pullrequestreview-6310556676.

**Disposition:** scoped review complete; keep PR #202 open/draft pending live-parent reconciliation, a real-process handle-invalidation regression, independent protocol/security review and final resolved-tree audit. Passing exact-head CI is not merge approval.


## Real Rust sidecar process-restart regression added — 2026-12-12

- Added `protocol_v21_rejects_previous_process_handle_after_restart_and_allows_fresh_registration_capture` to `core/loco-core/tests/sidecar_stdio.rs` on PR #202 branch `test/v21-lifecycle-recovery-acceptance`.
- The test starts a real Rust authority process A, completes the v2.1 handshake, registers a workspace, issues a registration-bound challenge, closes stdin and waits for process A to exit through EOF cleanup.
- It then starts a separate real authority process B, completes a new handshake, registers the same workspace root and asserts the new opaque handle differs from process A's handle.
- Process B attempts to issue a challenge with process A's handle and must return `WORKSPACE_NOT_FOUND`. It then captures `README.md` using the fresh process-B handle, verifies the capture acknowledgement and byte length, and completes graceful shutdown.
- This closes the specific gap left by the previous TypeScript fake-child re-registration test: the server-side process-local registry boundary is now exercised across two actual Rust sidecar processes. It does not prove the full VS Code caller orchestration or request cancellation/no-replay behavior end-to-end; retain those as separate client acceptance checks.
- Source/test commit: `1b407858f66cebac8378a72de9c504b30b96d1e0`; test file blob: `eadf7d18e63e8881e351eef7eb3bdb5fbefc178a`.
- At the time this note was written, no Rust Core Tests, Contract Validation or TypeScript CI run/status had appeared for the new exact head. **Validation is pending; no pass is claimed.** Do not reuse the previous green runs on `f59b55c...` as validation for this new test.
- PR #202 remains open/draft and non-mergeable against its stale base. Compare with live PR #201 is diverged (8 ahead / 4 behind at `c7bdaaaf3d498869b5bb1c71a574bbdbef63b200`). This test commit does not reconcile branch ancestry or grant security approval.

**Disposition:** real-process regression added; pending exact-head Rust/Contract/TypeScript CI and code review. Keep PR #202 open/draft. No production code or privileged capability changed.


## PR #202 process-restart regression review — 2026-12-12

Reviewed commit `1b407858f66cebac8378a72de9c504b30b96d1e0` and the real Rust subprocess test in `core/loco-core/tests/sidecar_stdio.rs`.

- Positive coverage: Process A registers the workspace and creates a registration-bound challenge; EOF closes the first process; Process B registers the same root, receives a distinct handle, rejects the old handle with `WORKSPACE_NOT_FOUND`, captures using the new handle, and shuts down.
- The test exercises two real `CARGO_BIN_EXE_loco-authority` processes rather than a fake TypeScript child, so it closes the previously recorded server-registry coverage gap.
- Review limitation: each stdout exchange uses blocking `read_line` and each child uses unbounded `wait_with_output`. A regression that stops responding or fails to exit can hang the test job rather than fail within a bounded timeout. Add a bounded wait/read strategy with guaranteed child cleanup (including the second child on assertion failure) before considering this test robust for CI.
- The test asserts that process B's new handle differs from process A's handle. This is useful to prove a fresh handle was minted, while the decisive authorization assertion remains rejection of the old handle. Keep the old-handle rejection check independent of opaque-handle uniqueness assumptions.
- The challenge-issue request is accepted on process A, but the test does not attempt to consume the old challenge on process B. This is acceptable for proving process-local workspace handle invalidation; challenge replay/epoch rejection remains a separate lifecycle acceptance test.
- The helper creates the temporary directory under the current working directory. Keep filesystem runner assumptions explicit; verify all supported runner platforms can create and clean this location.
- Exact-head GitHub Actions lookup for PR head `9ee47e7e2c968fb2a0fbf3040d2fb2c4cd9eb6f4` returned zero workflow runs and zero commit status contexts. Prior green workflow runs are for `f59b55c6284faf57ad16173915442874060cdc4c`, not this test commit, and are not transferable.
- Current workflow files have pull-request path filters that include the changed Rust test and TypeScript test paths. However, the Actions run lookup still reports no current-head runs; do not infer success or assume a trigger was delivered.
- PR #202 is still draft/open/non-mergeable; current parent #201 head is `c1280d0a7069a048d99230808762083a7d7418dd`. The PR compare remains 10 ahead / 5 behind and diverged from its declared base. A Git-enabled ordered-commit and resolved-tree audit is still required.
- No production code changed, and no privileged action was enabled.

**Disposition:** test intent and process-local boundary are sound at source-review level; add bounded process/read cleanup, obtain exact-head TypeScript/Rust/Contract CI, then request independent protocol/security review and reconcile ordered ancestry. Keep PR #202 draft/open. No merge or branch deletion.


## Bounded subprocess lifecycle hardening — 2026-12-12

Implemented the previously identified test robustness improvement in `core/loco-core/tests/sidecar_stdio.rs`.

- Added a managed sidecar test harness with a 10-second response deadline and a 10-second process-exit deadline.
- Stdout is read on a dedicated thread and delivered over an mpsc channel, so a missing protocol response becomes a bounded test failure rather than a blocking `read_line`.
- Stderr is drained concurrently to avoid a full stderr pipe blocking the child.
- `ManagedSidecar::drop` kills and reaps a still-running child, so assertion failures and response timeouts do not intentionally leave either process alive.
- The normal path waits for process A's EOF cleanup and process B's graceful shutdown, checks successful exit, and includes captured stderr on failure.
- Commit: `9ffb2cf88eb4ecf9210b46a16669054291d70175`; source blob: `42f39207b928ee2e45c29ba4ae46ae2ffb66857d`.

**Validation limitation:** this change was committed through GitHub's file API. No local Cargo execution was available in this workflow, and exact-head Rust Core Tests, Contract Validation and TypeScript CI have not yet been observed for the resulting PR head. Do not claim the code compiles or the CI passes until those exact-head results are present.

**Disposition:** bounded test I/O and child cleanup are implemented at source level; retain PR #202 draft/open pending exact-head CI, independent review and ordered ancestry reconciliation.


## PR #202 bounded subprocess review refresh — 2026-12-14

Reviewed the current code/test head `9b3f71a0de0f477ce9c6dfdf5b4448bdb699477f` and the complete three-path PR delta.

- The real-process regression launches authority process A, performs a v2.1 handshake, registers a workspace and issues a registration-bound challenge; after EOF cleanup, process B starts, registers the same root, rejects A's handle with `WORKSPACE_NOT_FOUND`, captures via its fresh handle, and shuts down.
- The test now uses a managed child wrapper. Stdout is consumed by a dedicated reader thread and bounded channel receive (10-second response deadline); stderr is drained concurrently; process exit is polled to a 10-second deadline; Drop attempts to kill and reap an unconfirmed child. This addresses the prior blocking stdout-read / unbounded wait finding at source level.
- The process-A/process-B test is genuinely a Rust sidecar subprocess test, not only a TypeScript fake-child simulation. It establishes process-local handle invalidation and fresh registration/capture at the protocol boundary. It does not prove VS Code activation/caller orchestration, request cancellation/no-replay end-to-end, or cross-process challenge-store tampering; these remain separate integration/security gates.
- Scoped review result: no new blocking defect confirmed in the bounded test harness or restart assertions. No production runtime code changed.
- Exact-head Actions lookup for code/test head `9b3f71a0de0f477ce9c6dfdf5b4448bdb699477f` returned zero pull-request workflow runs and zero combined status contexts. The prior successful runs #48735953525, #48735953529 and #48735953517 apply to older code head `f59b55c6284faf57ad16173915442874060cdc4c`; they do not validate the real-process regression or bounded harness. **Current exact-head Rust, Contract and TypeScript CI remain unverified.**
- PR #202 is open/draft and GitHub reports non-mergeable. Compare with live parent branch `integration/v21-approval-snapshot-freshness` (head `c1280d0a7069a048d99230808762083a7d7418dd`) is diverged: 13 ahead / 5 behind, merge base `c7bdaaaf3d498869b5bb1c71a574bbdbef63b200`. A Git-enabled ordered-commit/unique-change/resolved-tree audit remains required before rebase, retarget or integration.
- Formal review history contains only an author-associated COMMENTED review; no independent review submission or inline thread exists.

**Disposition:** source/test robustness change reviewed at exact code head; keep PR #202 draft/open. Obtain exact-head Rust Core Tests, Contract Validation and TypeScript CI; reconcile the parent stack and resolved tree; obtain independent protocol/security review. No merge, rebase, force update, retarget, branch deletion or privileged capability enablement is authorized by this review.


## PR #202 workflow-trigger/path-filter audit — 2026-12-14

Inspected the three workflow definitions present on the PR branch:

- `.github/workflows/rust-core-tests.yml` blob `ce52334e43ef88ebc649714fcebbb4f84b1f49ff`: `pull_request.paths` includes `core/loco-core/**`, covering `core/loco-core/tests/sidecar_stdio.rs`.
- `.github/workflows/contract-validation.yml` blob `31db026aae6eb4aa7ba54d588cc68aa684ea7221`: `pull_request.paths` includes `core/loco-core/**`, also covering the Rust integration-test change.
- `.github/workflows/typescript-ci.yml` blob `3011e96109b406476589d539ca5de266e8622e4b`: `pull_request.paths` includes `src/**/*.ts`, covering `src/__tests__/rustSidecarClient.test.ts`.

All three workflows declare pull-request triggers and read-only `contents: read` permissions. Their configured path filters therefore include the affected source/test paths. No `workflow_dispatch` trigger is declared in these workflow files. This audit did not identify a path-filter omission that explains why the exact-code-head Actions lookup is empty.

**Status:** exact-head Rust Core Tests, Contract Validation and TypeScript CI are still unverified for `9b3f71a0de0f477ce9c6dfdf5b4448bdb699477f`. The available GitHub connection can inspect runs and job results but did not expose an Actions workflow-dispatch operation. Do not create an unverified pass claim. A maintainer should trigger/confirm the three runs through an authorized GitHub Actions session and attach results to the exact tested SHA.


## PR #202 exact-current-head review refresh — 2026-12-14

Reviewed PR #202 / `test/v21-lifecycle-recovery-acceptance` at live PR head `0f5ab7e258fe964e95601b96550417c788742443`. The tested source/test head is `9b3f71a0de0f477ce9c6dfdf5b4448bdb699477f`; the final PR head includes the workflow/path-filter documentation refresh. All three changed paths were reviewed.

### Review outcome
- The added Rust regression drives two actual `CARGO_BIN_EXE_loco-authority` processes. Process A registers a workspace and issues a registration-bound challenge, then EOF closes A. Process B starts a new empty registry, re-registers the same root, rejects A's handle with `WORKSPACE_NOT_FOUND`, captures with the new handle and completes graceful shutdown.
- The managed process harness bounds response reads and process exits to 10 seconds, drains stderr concurrently, and attempts child kill/reap on drop. This fixes the prior unbounded-read/wait issue for the new restart regression.
- TypeScript fake-child coverage complements the server-side regression with bounded restart attempts, refusal to replace an unconfirmed-live child, and no reuse of old process capabilities. It is not a replacement for the real Rust process test.
- No production runtime source is changed by PR #202; the change is tests and review documentation only.

### Limitations
1. **Exact-head CI remains unverified.** The current code/test head `9b3f71a0de0f477ce9c6dfdf5b4448bdb699477f` has zero pull_request/push runs and zero combined status contexts in the live GitHub lookup. The historical Rust Core Tests #48735953525, Contract Validation #48735953529 and TypeScript CI #48735953517 apply to the older code head `f59b55c6284faf57ad16173915442874060cdc4c`, not this restart test/harness. Workflow path filters include the changed Rust/TypeScript paths; no workflow_dispatch trigger was found. Do not claim CI success.
2. The bounded harness is used by the newly added two-process regression. Earlier lifecycle helpers in the same test file still contain their original blocking `read_line` / `wait_with_output` behavior; this change does not bound every pre-existing integration test.
3. The real-process test establishes old-handle rejection, fresh registration and capture across process restart. It does not attempt to consume process A's challenge in process B, nor prove complete VS Code activation/re-registration, cancellation and no-replay orchestration. Keep these as separate acceptance items.
4. The stdout reader thread is detached rather than explicitly joined under a separate deadline. It should exit when the child closes stdout; a bounded join/termination assertion could further tighten the harness, but no direct production/security defect was confirmed.

### Ancestry and review
- PR #202 remains open/draft/non-mergeable. Its current declared parent branch `integration/v21-approval-snapshot-freshness` is at `c1280d0a7069a048d99230808762083a7d7418dd`. Compare: diverged **15 ahead / 5 behind**, merge base `c7bdaaaf3d498869b5bb1c71a574bbdbef63b200`.
- Compare against `main`: diverged **674 ahead / 146 behind**, merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`.
- Review submissions: one earlier author-associated COMMENTED review on older code head plus this scoped COMMENT review **#6326068008**; inline review threads: 0. Neither constitutes independent security approval.
- REST comparison counts do not establish ordered-parent, unique-commit or resolved-tree correctness; a Git-enabled stack audit remains mandatory.

**Disposition:** scoped current-head review complete with CI/ancestry/independent-review gates open. Keep PR #202 draft/open. No merge, rebase, retarget, force update, branch deletion or privileged operation is authorized.


## PR #202 latest-head lifecycle harness review refresh — 2026-12-14

Reviewed the live PR metadata and exact current test/design diff for `test/v21-lifecycle-recovery-acceptance`.

### Exact refs and scope

- Current PR head: `c41505b6dc6e8ac7516d824fe43eed91185c90b7`.
- The immediately preceding head `0f5ab7e258fe964e95601b96550417c788742443` differs by one docs-only commit (+25 lines in this design document). The real Rust/TypeScript code-test head remains `9b3f71a0de0f477ce9c6dfdf5b4448bdb699477f`; no production runtime source change was found in the latest commit.
- Reviewed all three PR paths: `core/loco-core/tests/sidecar_stdio.rs`, `src/__tests__/rustSidecarClient.test.ts`, and this design/review document.
- Current PR is open/draft/non-mergeable. Live parent branch head is `0e1062dc809500f22ad626af10a168ecf488813b`; compare is diverged **16 ahead / 6 behind**, merge base `c7bdaaaf3d498869b5bb1c71a574bbdbef63b200`. PR #202's recorded base SHA in its body/metadata remains stale relative to the live branch.

### Confirmed strengths

- The real Rust process-A/process-B test creates a temporary workspace, starts process A, registers it, issues a registration-bound challenge, closes A through EOF, starts process B, rejects A's handle with `WORKSPACE_NOT_FOUND`, registers the same root afresh, captures with the new handle and shuts down.
- TypeScript fake-child tests separately cover bounded restart attempts, capability clearing, refusal to replace a child whose exit is unconfirmed, and fresh registration after restart.
- The real-process regression is a valuable addition over fake-child-only coverage. It is tests/docs only; production protocol behavior is unchanged by PR #202.

### New review finding — cleanup timeout is not actually bounded

The new managed harness advertises a 10-second exit timeout, but both timeout/error cleanup paths call blocking `Child::wait()` without a second deadline:

- In `wait_for_sidecar_exit`, after the 10-second deadline it calls `kill()` and then immediately calls `wait()` before panicking.
- In `ManagedSidecar::drop`, an unconfirmed child is killed and synchronously waited on with no timeout.

If a child does not terminate/reap promptly after the kill request (or the OS wait path stalls), the test can still hang indefinitely. Thus the harness bounds the initial graceful-exit wait, but does **not** bound the complete failure/cleanup path. This is a test reliability finding, not a production sidecar vulnerability.

**Required correction:** after the graceful deadline, send kill, then poll `try_wait()` against a separate bounded cleanup deadline; do not call unbounded `wait()` on the timeout path. Make Drop best-effort/nonblocking (kill + bounded polling where feasible), and report a clear cleanup failure. Keep stdout/stderr draining and avoid leaving a live child silently detached. Add a deterministic harness-level test around the timeout/kill path where practical.

### Other acceptance gaps retained

- Exact current PR-head `pull_request`, `push` and `workflow_dispatch` workflow lookups for `c41505b6dc6e8ac7516d824fe43eed91185c90b7` returned zero runs; combined status has no contexts. Exact-head Rust Core Tests, Contract Validation and TypeScript CI remain **UNVERIFIED**. The code/test head `9b3f71a...` also has no current runs; historical runs on `f59b55c...` do not validate the real-process harness.
- The process test proves old-handle rejection and fresh capture, but not full VS Code caller orchestration, cancellation/no-replay after restart, or cross-process consumption of an old challenge.
- Review submissions are author-associated COMMENTED only; inline review threads: 0. Independent protocol/security review is not present.
- REST compare counters do not prove ordered-parent ancestry, unique commits or resolved-tree equivalence. No rebase/retarget/merge is recommended.

**Disposition:** scoped current-head review complete with one actionable test-harness finding and CI/ancestry/independent-review gates open. Keep PR #202 draft/open. No production runtime change or privileged authority is introduced.


## PR #202 bounded cleanup correction — 2026-12-14

Implemented the scoped harness correction on this branch:

- Added `kill_and_reap_bounded`, which requests termination and polls `Child::try_wait()` against a separate five-second cleanup deadline.
- Replaced the unbounded `Child::wait()` in the 10-second graceful-exit timeout path with the bounded helper.
- Replaced the unbounded wait in `ManagedSidecar::drop` with best-effort bounded kill/reap and explicit stderr diagnostics if cleanup cannot be confirmed.
- Handled the race where the child exits between the first `try_wait()` and `kill()` by rechecking process status after a kill error.
- Source commits: `3d309da0a3c2973d3dc0cf23b12f2a0853f826e7` and `98e058ea60da3fb2c328a1839d62ee21e22509a5`.

**Validation:** no exact-head Rust Core Tests, Contract Validation or TypeScript CI runs/status contexts are visible for the updated head `98e058ea60da3fb2c328a1839d62ee21e22509a5`. No local compilation was run. The bounded timeout/kill path does not yet have a dedicated deterministic harness regression; add that before treating this correction as fully validated. The previous source/test-head results remain unverified.

**Disposition:** code correction committed; validation and a deterministic cleanup-path regression remain open. PR #202 stays draft/open and non-mergeable pending exact-head CI, the remaining caller-level acceptance, independent protocol/security review and Git-enabled ancestry/resolved-tree reconciliation.


## PR #202 bounded cleanup regression coverage added — 2026-12-14

Added two focused tests to `core/loco-core/tests/sidecar_stdio.rs`:

- `bounded_reap_reports_timeout_when_child_never_exits` supplies a deterministic poll closure that never reports process exit and an already-expired deadline. It asserts the cleanup failure is surfaced with the sidecar label. This does not spawn or leave a live process.
- `bounded_kill_and_reap_terminates_a_live_sidecar` starts the actual Rust sidecar with its input pipe open, invokes the bounded kill/reap helper, asserts the child is terminated unsuccessfully (not a graceful shutdown), drops the stdout receiver and joins the stderr reader.

The polling loop is factored into `poll_until_reaped` so the deadline/failure-reporting behavior can be exercised deterministically without OS scheduling or an unkillable process.

Source/test commit: `a0ea42d9b9836decc8d876c4818bcbe045485fe6`; test file blob `585eaef326386d618a208b706d942c1d960a9d53`.

**Validation:** exact-head Rust Core Tests and Contract Validation workflow lookups and combined status for `a0ea42d9b9836decc8d876c4818bcbe045485fe6` returned zero runs/status contexts. No local compilation/test execution was available in the connected GitHub workflow. TypeScript source is unchanged in this commit, but applicable PR CI remains unverified. Do not claim test pass.

PR #202 remains open/draft/non-mergeable. Current parent compare is diverged 21 ahead / 6 behind at merge base `c7bdaaaf3d498869b5bb1c71a574bbdbef63b200`; REST counters are not ordered-parent or resolved-tree proof. Formal reviews remain two author-associated COMMENTED reviews; independent review absent. Keep merge/rebase/retarget/branch deletion blocked pending exact-head CI, caller-level acceptance, independent review and Git-enabled stack reconciliation.


## PR #202 bounded sidecar cleanup exact-head review — 2026-12-14 (follow-up)

Reviewed the live PR head `58f7674d7376c9f09c17dd1c8f086681cd768c87`, all three changed paths, and the complete bounded Rust subprocess harness/test diff. Code/test head is `a0ea42d9b9836decc8d876c4818bcbe045485fe6`; the two later commits are documentation-only.

- Confirmed the earlier unbounded `Child::wait()` timeout/Drop paths have been replaced by kill plus bounded `Child::try_wait()` polling, with a separate five-second cleanup deadline.
- Confirmed the kill/exit race is rechecked, the deterministic expired-deadline test covers timeout reporting, and a real sidecar process is killed/reaped by the integration harness.
- Confirmed the process-A/process-B test rejects the old registration handle, requires a new registration, allows fresh capture and shuts down cleanly. TypeScript fake-child tests separately cover bounded restart attempts, refusal to spawn while old-child termination is unconfirmed and re-registration after restart.
- **Review result:** no new direct blocking defect established in this scoped test/documentation-only delta. The review does not cover the entire inherited authority stack and is not independent security approval.
- Exact-head `pull_request` and `push` workflow lookups for both `a0ea42d...` and current PR head `58f7674...` returned zero runs; combined status contexts were absent. Rust Core Tests, Contract Validation and applicable TypeScript CI remain **UNVERIFIED**. No local compilation/test execution was available.
- PR remains open/draft/non-mergeable. Caller-level VS Code re-registration/cancellation/no-replay acceptance, independent protocol/security review and full ordered ancestry/unique-diff/resolved-tree reconciliation remain open.
- Formal scoped review COMMENT was submitted on PR #202 (review ID `6326486148`).

**Disposition:** keep PR #202 draft/open. No merge, rebase, retarget, branch deletion or production behavior change is authorized by this review.


## PR #202 bounded cleanup follow-up review — 2026-12-14

Rechecked the current PR head `4032225063082b33450e753f5cf08f06e5c40fde`. The only commit since the prior scoped code review is a documentation-only update; the bounded Rust cleanup implementation and tests are unchanged.

### Additional cleanup-path finding

The `ManagedSidecar::drop` implementation logs an initial `Child::try_wait()` error and calls `kill_and_reap_bounded`. That helper itself returns immediately if its initial `try_wait()` errors, before attempting `Child::kill()`. If status inspection persistently fails while the process remains alive, Drop does not attempt termination and may leave the child running. The same path can follow a `wait_for_sidecar_exit` status-inspection panic.

Required correction: on an initial status-check error, attempt `kill()` anyway, then poll `try_wait()` against the existing bounded cleanup deadline and report the original status-check and cleanup errors if reaping cannot be confirmed. Do not use unbounded `wait()`. Add a factored/injected test for the status-check-error/kill path where practical.

Scoped COMMENT review `6326882997` was submitted on PR #202 at this exact head. PR remains open/draft/non-mergeable. No exact-head Rust/Contract/TypeScript CI runs were found for this head; parent comparison remains diverged 23 ahead / 7 behind (merge base `c7bdaaaf3d498869b5bb1c71a574bbdbef63b200`). Independent protocol/security review, caller-level acceptance and Git-enabled ancestry/resolved-tree reconciliation remain outstanding.

## PR #202 cleanup error-path re-review — 2026-12-14

A current-head review re-confirmed the outstanding cleanup finding:

- `kill_and_reap_bounded` currently returns immediately when its first `Child::try_wait()` call returns `Err`; it does not attempt `Child::kill()`.
- `ManagedSidecar::drop` invokes this helper after its own `try_wait()` has already failed. A repeated status-inspection error can therefore prevent termination from being attempted and leave a sidecar process running.
- Required correction: retain the initial status-inspection error, attempt kill even when status inspection fails, then poll `try_wait()` under the existing bounded cleanup deadline. Surface both the original inspection error and the cleanup/reap result; never call unbounded `wait()`.
- Add an injected/factored regression that forces initial `try_wait()` failure and asserts that kill is attempted.
- Scoped COMMENT review #6327560775 records this finding. PR #202 remains open/draft; exact-head Rust/Contract/TypeScript CI is unverified, ancestry is diverged from the live parent, and independent protocol/security review remains mandatory.

## PR #202 cleanup status-error termination correction — 2026-12-14

The bounded test harness cleanup helper was revised after the review finding:

- Added a small `ManagedChildProcess` seam so process status inspection and kill attempts can be deterministically exercised without relying on OS scheduling.
- `kill_and_reap_bounded` now retains an initial `try_wait` error and still attempts `kill`; if kill itself errors, it rechecks process state and reports the kill error, recheck result and original status error together.
- When kill succeeds, it polls `try_wait` under the existing five-second cleanup deadline. If the initial status inspection failed, the returned diagnostic preserves that error and includes the bounded reap result.
- Added `bounded_kill_attempts_termination_when_initial_status_check_fails`, using a synthetic process adapter to force status and kill errors and assert that kill was attempted and both errors are reported.
- Source commits: `7292c8ee21e672c20e67102dd0068995aad351e7`, `81424dc923ee3fef1962e9a187a4f7469a776488`, and `5e84e9fb8d6a8fb1080291a2ac7a36023ffe31c3`.

**Validation status:** this is a new source/test head; exact-head Rust Core Tests, Contract Validation and TypeScript CI have not yet been confirmed. No local compile/test result is claimed. Keep PR #202 draft/open until exact-head validation, a fresh source review, caller-level acceptance, independent protocol/security review and ordered ancestry/resolved-tree reconciliation are complete.

### Exact-head follow-up review result — 2026-12-14

- Scoped COMMENT review #6327626949 reviewed the cleanup correction at docs-inclusive PR head `176782ee433f5c4c11b20530516c7288b91bdd0f`; the previous status-error-before-kill finding is addressed in the reviewed diff.
- Exact-head Rust Core Tests, Contract Validation and TypeScript CI remain unverified: no pull_request or push workflow runs were returned for source head `5e84e9fb8d6a8fb1080291a2ac7a36023ffe31c3` or docs-inclusive head `176782ee433f5c4c11b20530516c7288b91bdd0f`.
- Keep PR #202 draft/open. Caller-level cancellation/no-replay and old-challenge acceptance, independent protocol/security review, and ordered ancestry/resolved-tree reconciliation remain mandatory before merge.

### Bounded status-error retry follow-up — 2026-12-14

- The test-harness `poll_until_reaped` now retries transient `try_wait` errors until its existing bounded deadline rather than returning on the first post-kill status error.
- At deadline, it reports that the process was not confirmed reaped and includes the last status-inspection error, when present. A successful `try_wait(Some(status))` still terminates the poll immediately.
- Added `bounded_reap_retries_status_errors_until_deadline`, which injects repeated status errors, verifies multiple attempts occur inside a short bounded window, and asserts the final diagnostic preserves the last error.
- This is test-harness cleanup hardening only; no production sidecar runtime behavior changed. Exact-head Rust Core Tests, Contract Validation and TypeScript CI must be rechecked after this commit. No local Cargo execution is claimed.

## PR #202 bounded cleanup final source review — 2026-12-14

- Reviewed source/test head `35056af01477aec4e4cc8f9517401eebc7b12f5e` and docs-inclusive PR head `e9fd74e071f3efe3d8f762c4da92f8f222ebf1c8`.
- The initial status-inspection error path in `kill_and_reap_bounded` retains the error and still attempts `kill_process()`.
- If termination is accepted, `poll_until_reaped` retries transient `try_wait` errors until the bounded cleanup deadline and preserves the last status error in its timeout result.
- The deterministic injected test proves kill is attempted after an initial status inspection failure and reports both status and kill failures.
- The bounded-poll test proves repeated status-error polling and deadline/error reporting.
- No unbounded `Child::wait()` was introduced.
- The real process-A/process-B regression verifies that a process-local handle from A is rejected by B, a fresh registration permits capture, and B shuts down; TypeScript fake-child tests cover restart budget, refusal to replace an unconfirmed child, registration refresh and no automatic replay.
- Scope is test harness and documentation. This does not establish caller-level VS Code cancellation/no-replay/old-challenge lifecycle acceptance and does not change production runtime behavior.

### Validation / disposition

- GitHub exact-head lookup for PR #202 head `e9fd74e...` returned no pull_request runs and no combined status contexts. Rust Core Tests, Contract Validation and TypeScript CI remain **UNVERIFIED** for the current head. Earlier passing workflow runs apply to older source commits and are not reused.
- PR #202 remains draft/open/non-mergeable against live PR #201. Ordered-parent, unique-commit and resolved-tree reconciliation is still required.
- Submitted scoped COMMENT reviews (latest source re-review `6327715764`) are author-associated, not independent approval. No reviewer is requested and no inline review thread exists.
- Keep PR #202 open/draft pending exact-head CI, caller-level acceptance, independent protocol/security review and Git-enabled ancestry/resolved-tree audit. No merge, rebase, retarget, force update or branch deletion.

**Next:** obtain exact-head Rust Core Tests, Contract Validation and TypeScript CI through a supported CI environment; then test the extension caller's cancellation/no-replay, fresh registration after restart and invalidation of old challenges. Preserve all privileged-operation restrictions.

## Cross-process approval-challenge invalidation regression and extension caller audit — 2026-12-14

### Cross-process challenge regression (PR #202)

- Extended `protocol_v21_rejects_previous_process_handle_after_restart_and_allows_fresh_registration_capture` in `core/loco-core/tests/sidecar_stdio.rs`.
- Process A now retains the `challengeId` returned by `issueBindingChallenge`, then exits through EOF cleanup.
- Process B registers the same workspace root and receives a new valid handle. Before trying the old handle, it attempts `consumeBindingChallenge` for A's challenge using B's valid handle and the same action.
- The test requires an error with code `BINDING_CHALLENGE_EXPIRED_OR_CONSUMED`, then separately verifies A's old workspace handle receives `WORKSPACE_NOT_FOUND` and B's fresh handle can capture the file.
- This exercises the protocol-visible boundary: `run_v21` creates a fresh process-local `ApprovalStore::in_memory()` for B; the missing challenge is mapped to `BINDING_CHALLENGE_EXPIRED_OR_CONSUMED`. It does not simulate persistent cross-process challenge storage, because the sidecar currently uses an in-memory approval store.
- Source/test commit: `0e4ca151981b62a19423ae4b6351e6f84dbde742`. PR #202 exact head is the same commit.

### VS Code caller integration gap

- Reviewed `src/extension.ts` and `src/core/locoAgent.ts` on the live PR #201 integration branch at `913035a3fcfef12f9b78acb1ff7f317c6af8bf1d`, plus `src/core/rustSidecarClient.ts`.
- `extension.activate()` constructs `LOCOAgent` and `SidebarChatProvider`; it does not construct or inject `RustSidecarClient`.
- `LOCOAgent` continues its provider/RAG/job-queue task path and does not call the sidecar client. The transport class exposes optional protocol 2.1 methods, but they remain isolated from the VS Code activation/task caller.
- Therefore the Rust A/B integration test and TypeScript fake-child tests establish server/client component behavior only. They do not yet establish VS Code `CancellationToken` to `AbortSignal` bridging, selected-workspace root admission, actual caller-managed re-registration after restart, or end-to-end no-replay at the extension boundary.
- Do not add sidecar launch to extension activation as part of this test PR. The separate runtime-verification trust decision, verified packaged executable selection, and independent security review are prerequisites. The caller adapter and its tests remain a later gated integration task.

### Validation and disposition

- GitHub exact-head pull_request and push workflow lookup for `0e4ca151981b62a19423ae4b6351e6f84dbde742` returned no runs; combined status returned no contexts. Rust Core Tests, Contract Validation and TypeScript CI are **UNVERIFIED** for this head. No local compilation/test execution is claimed.
- The workflows are active and their configured path filters include the changed Rust/TypeScript paths, but no successful run may be inferred from that configuration.
- PR #202 remains open/draft/non-mergeable against the stale declared base SHA `c7bdaaaf3d498869b5bb1c71a574bbdbef63b200`; Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation against live PR #201 is still required.
- Review comment/review `6328355905` is a scoped author-associated COMMENT, not independent security approval. No independent reviewer is requested.

**Disposition:** the old-challenge-on-restart regression is added but remains unvalidated by exact-head CI. Keep PR #202 draft/open pending current-head Rust/Contract/TypeScript checks, later gated VS Code caller integration, independent protocol/security review and complete stack reconciliation. No production runtime or privileged behavior changed.
