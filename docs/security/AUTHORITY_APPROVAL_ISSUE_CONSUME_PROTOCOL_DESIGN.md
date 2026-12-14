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

## Current-head lifecycle review and TypeScript restart serialization — 2026-12-10

### Rust-owned registration lifecycle review
- Reviewed the integrated v2.1 handler, `WorkspaceRegistry`, `ApprovalStore` registration-scoped methods and subprocess tests at integration source head `e86fc8d1ab453d74fe550c419acc86a1aee5c327` (the six relevant Rust source/test blobs are unchanged on the later integration branch head).
- Confirmed the registry mints a process-local registration identity independently of the opaque wire handle and never accepts that identity from IPC. v2.1 issue/consume resolve the live registration identity from the current handle; the store persists only its digest and checks it on consume.
- Confirmed revoke invalidates registration-bound challenges before removing the adapter; storage failure retains the adapter. EOF and graceful shutdown invoke registration-bound challenge cleanup before dropping the registry/store.
- Existing subprocess/store tests cover same-root re-registration, old-generation challenge rejection, revocation, legacy-consumer separation, EOF cleanup, graceful shutdown and storage-delete rollback. No new defect was established in this scoped Rust lifecycle review.
- Separate known gate remains: `ApprovalStore::issue_inner` and `consume_inner` sample wall/monotonic time before acquiring SQLite `BEGIN IMMEDIATE`. Lock wait is therefore not included in freshness/TTL sampling. The PR #201 post-lock clock correction is not present in this integration tree and must be reconciled before treating the approval freshness path as accepted.

### TypeScript fail-stop/restart race — finding and correction
- Current-head review found that the unsolicited-response `fail()` correction still allowed `start()` to spawn a replacement while the old child was asynchronously terminating: `terminate()` cleared `this.child` before awaiting exit, and `start()` did not await an in-progress termination.
- Source commit `a4ebc1b370e22b9685d2271692ff9b23b4b68227` adds a shared termination promise; `start()` awaits it before spawning and rechecks after restart backoff. If the old child remains alive after the SIGKILL grace period, restart is permanently blocked.
- Test commit `bdda73544adf9730668836276d50b033e155b1a0` adds a delayed-exit child regression proving a replacement is not spawned until the old child exits. Follow-up test corrections: newline framing `853e752d65153f76b51ccb3cac7abae57a59278c`; await the asynchronous fail-stop task in the original unsolicited-frame test `598c082e90e2c3e799e92bd3ae9885fb823d70e6`.
- TypeScript CI #48543042727 failed on the initial test frame escaping; TypeScript CI #48543127523 on `853e752...` failed the old immediate-kill assertion. Both failures were test timing/fixture issues; they are corrected in `598c082...`, but fresh TypeScript CI for that exact source/test head is not yet visible. Do not claim a TypeScript pass.
- Rust Core Tests #48242667210 (9/9) and Contract Validation #48242667031 passed at `e86fc8d...`; the relevant Rust files remain blob-identical. These runs do not validate the later TypeScript changes.

**Disposition:** scoped Rust lifecycle review complete with the separate freshness gate retained; TypeScript restart race remediation committed, CI pending. Keep PR #200 open/draft pending fresh TypeScript CI, full three-parent resolved-tree review, PR #190/#193/#201 freshness integration, and independent security approval. No privileged operation is enabled.


## PR #200 exact-current-head review — 2026-12-12

Reviewed PR #200 at exact head \`b2d70395ed214773c562471ecec026686ee01cfb\`, including its 14 changed paths and unique TypeScript restart/response-parser delta relative to the successor integration PR #201.

- PR #200 combines the v2.1 raw-frame parser, registration-generation lifecycle, challenge revocation/session cleanup and TypeScript child-response validation.
- Exact-head Rust Core Tests #48543486991, Contract Validation #48543487005 and TypeScript CI #48543487072 passed.
- **Blocking standalone acceptance finding:** PR #200 still samples issue/consume clocks before SQLite \`BEGIN IMMEDIATE\`; time spent waiting for the write reservation is therefore omitted from freshness evaluation. Do not accept or merge this branch standalone.
- PR #201 is the intended successor. It moves transaction acquisition and active-epoch validation before clock sampling, adds a shared pre-acquisition monotonic capture wrapper to all three platform adapters, and adds deterministic two-connection lock-wait regressions.
- PR #200 and PR #201 have identical TypeScript client and client-test blob SHAs: \`794d43d81bad8f06f74959a26d59540bc19d94ab\` and \`9b436442ff2721fbeedffb002681e37b3e8c40a1\`. This confirms those source/test contents are ported; it does not reconcile commit ancestry.
- PR #200 has no independent formal review submissions or inline review threads recorded before this review. Formal scoped COMMENT review: https://github.com/Veeresh-11/Loco-Agent/pull/200#pullrequestreview-6311623089.
- Compare PR #201 head \`60aea844b8502d94f69fc30110550c4918accc05\` against PR #200 head: diverged, 60 behind / 6 ahead at merge base \`8da3301325bb7617a3eda54773aa29610137fea7\`. A Git-enabled unique-commit, ordered-parent and resolved-tree audit remains required.

**Disposition:** keep PR #200 open/draft as a historical candidate; do not merge standalone. Do not close/delete it until the final secondary audit confirms PR #201 preserves every required change and the repository owner approves cleanup. No privileged operation is authorized.


## PR #200 exact-current-head stack review — 2026-12-14

Reviewed PR #200 / `integration/v21-parser-registration-lifecycle` at live head `e9c35ecfdc724d560591ec6cf3a4dd5c2fe1cc73`; 14 changed paths were enumerated. Exact-head pull_request workflow runs are all green:
- TypeScript CI #48946327896 — success.
- Rust Core Tests #48946326169 — success; all 9/9 configured jobs passed (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15/26 arm64 and Intel variants).
- Contract Validation #48946326167 — success.
Combined legacy status contexts: none. The current head has one prior author-associated COMMENTED review and no inline review threads; no independent review is recorded.

### Stack/source review findings
- PR #200 combines bounded raw JSON duplicate-key/resource parsing, v2.0/v2.1 schemas/fixtures, Rust-minted registration-generation binding, EOF/shutdown cleanup, store-first revoke semantics, TypeScript child-response duplicate-key/scalar validation and fail-stop restart serialization.
- Blob comparison against current PR #201 found identical content for `authority_v2.rs`, `workspace_registry.rs`, `authority_protocol_v21.rs`, `rustSidecarClient.ts` and `rustSidecarClient.test.ts`. In particular, the authority handler contains the corrected sequence: obtain the live registration generation; invalidate its challenge rows; only then remove the adapter. On storage failure, the adapter remains live and the handler reports failure. EOF and graceful shutdown invalidate all registration-bound challenge rows.
- The key source delta is `approval_store.rs`. In PR #200 issue samples wall/monotonic time and checks snapshot freshness **before** SQLite `BEGIN IMMEDIATE` at lines 301–320; consume likewise samples and checks freshness before acquiring its write reservation at lines 445–455. A busy wait can therefore make the capture/challenge timing stale. This is a blocking freshness-ordering defect for standalone use.
- PR #201's store reorders the write reservation and active epoch check before clock sampling/freshness validation for both issue and consume, and includes deterministic two-connection lock-wait tests for TTL expiry and snapshot staleness. The later PR #201 source does not alter the corresponding authority/parser/registry/client/test blobs noted above, preserving this PR's parser/lifecycle work at source-file level. Blob equivalence is not ancestry or resolved-tree proof.
- The current snapshot contract still represents file identity as a non-empty opaque string without enforcing platform/adapter namespace and identity-format version. The public snapshot digest API still accepts a bare `WorkspaceSnapshot`; keep these as separate outstanding security review gates.
- No runtime write/patch/command executor or authenticated human-approval ceremony is enabled by this PR.

### Ancestry and disposition
- PR #200 base `impl/authority-approval-protocol-v21` live compare: diverged 91 ahead / 1 behind at `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`.
- PR #200 vs current PR #201 head `c1280d0a7069a048d99230808762083a7d7418dd`: diverged 7 ahead / 62 behind at `8da3301325bb7617a3eda54773aa29610137fea7`. PR #200 vs main: diverged 609 ahead / 146 behind at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`.
- A previously submitted scoped COMMENT review on #200 is author-associated; this current review note records the same scoped finding, not an independent approval.
- Keep #200 open/draft as historical component evidence. Do not merge it standalone because the pre-lock freshness race is present. PR #201 is the intended freshness-corrected successor candidate, but remains non-mergeable/diverged and requires exact-current-head CI, real-process lifecycle acceptance, independent Rust/security review and Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation. Do not close/delete #200 until the full successor audit and owner approval. No privileged behavior is authorized.
