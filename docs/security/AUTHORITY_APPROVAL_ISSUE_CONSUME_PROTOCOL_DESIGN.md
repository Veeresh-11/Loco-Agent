# Authority Approval Issue/Consume — Protocol Design

**Status:** Proposed wire contract; implementation gate only  
**Date:** 2026-11-25  
**Base:** Authority registration/capture protocol v2 stack (#132–#138)

## 1. Current state

The versioned registration/capture protocol is already implemented in the open draft chain: #132 design, #133 strict DTOs, #135 Rust session and handlers, #136 TypeScript client, #137 adversarial handler tests, and #138 path parity. Exact-head CI was green for the DTO, Rust handler/session, TypeScript client, adversarial Rust/contract tests, and TypeScript parity commits. These PRs remain unmerged and require dependency-order review.

The Rust `ApprovalStore` exposes unscoped prototype issue/consume APIs and registration-bound issue/consume/revoke APIs. Protocol v2.1 wires the registration-bound APIs through the Rust workspace registry; protocol v2.0 remains unchanged and does not expose approval challenge operations. The store binds canonical action and snapshot digests, checks freshness/expiry, enforces single-use consumption and process-epoch invalidation.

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

Rust resolves the handle, accepts only file-scoped ReadFile/ProposePatch, derives the capture path/limit from the action, captures through the retained native adapter, and calls the registration-bound `ApprovalStore::issue_for_registration` using a Rust-owned generation ID resolved from the live registry. It rejects RunCommand. It accepts no caller-supplied digest, file identity, byte length, timestamp, expiry, or serialized snapshot.

Response `bindingChallengeIssued` returns opaque `challengeId`, `actionDigest`, `snapshotDigest`, and `expiresAtUnix` for display/correlation only. No file bytes or trusted identity leave Rust.

### Consume request

`consumeBindingChallenge` fields:
- `protocolVersion: "2.1"`
- `requestId`
- `workspaceHandle`
- `challengeId`
- complete `action` DTO again

Rust resolves the live handle, recaptures the exact action path through the native adapter immediately before `ApprovalStore::consume`, and lets the store check registration generation, expiry, epoch, action digest, snapshot binding, freshness and single use. Unknown/expired/consumed challenge IDs must not be distinguishable to the caller.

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

## Implementation update — Rust registration-generation lifecycle — 2026-12-06

The v2.1 implementation now maintains a separate Rust-minted 256-bit registration-generation ID for each live workspace registration. The ID is distinct from the wire workspaceHandle, remains internal to the Rust registry, is never accepted from IPC, and is hashed before being persisted as the challenge registration scope.

- WorkspaceRegistry stores { registration_id, adapter } per opaque handle and exposes the generation only to the Rust handler for a live handle.
- ApprovalStore issue_for_registration, consume_for_registration, and revoke_registration now receive the internal generation ID rather than the wire handle.
- Explicit revoke invalidates the generation's challenges before dropping the adapter. If store invalidation fails, the adapter remains registered and the handler returns a fail-closed error.
- EOF and graceful shutdown invoke a transactional session cleanup that deletes all registration-bound challenge rows and clears their in-process monotonic deadlines.
- New unit coverage verifies registration IDs are independent from handles and from one another, session cleanup invalidates outstanding registration-bound challenges, and an injected SQLite revoke failure rolls back without losing the challenge/deadline. Protocol integration coverage exercises same-root re-registration with old-generation rejection and new-generation success, plus EOF cleanup.

### Remaining acceptance limits

- The v2.1 store is currently in-memory at the sidecar handler. This update does not claim durable-store cleanup, authenticated user approval, or cross-process registration identity.
- The stdio handler is sequential. Atomic concurrent registry-revoke / challenge-consume behavior is not claimed; concurrent request processing requires an explicit synchronization design and deterministic tests.
- A storage failure is fail-closed with respect to the adapter: the adapter is retained and revoke reports failure. A deterministic SQLite trigger test now injects a DELETE failure, asserts transaction rollback, and confirms the challenge row and monotonic deadline remain usable after the trigger is removed.
- The EOF cleanup call is explicit and checked, but a failing cleanup currently returns a process error; process teardown then destroys the in-memory store. Persistent-store recovery semantics remain a separate gate.
- Same-root re-registration naturally receives a new generation because each registration mints a fresh internal ID. The protocol integration test now issues a challenge under the replacement registration, rejects the old registration's challenge against it, and successfully consumes the new challenge. Independent review remains required.

**Status:** implementation and both lifecycle regression follow-ups are submitted in draft PR #194. The exact latest validation head before this documentation-only status refresh was `adca3053909c0c3b05e52c1591e1df55698442a7`: Rust Core Tests [#47624693946](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47624693946) passed all nine Linux/Windows/macOS jobs, and Contract Validation [#47624693955](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47624693955) passed. This update only records those completed results; concurrent revoke/consume synchronization, persistent-store lifecycle semantics and independent security review remain open. `bindingVerified` remains a binding result only, not human approval, authorization or an execution grant.


## Independent scoped review follow-up — registration-generation regression isolation — 2026-12-06

A review of the same-root re-registration integration test found that its original sequence revoked the first registration before creating the second. Because revoke already deletes all challenges for the first generation, the test's rejection of the old challenge against the new handle did not independently demonstrate generation binding at the protocol handler boundary; it could pass solely because explicit revocation had removed the challenge.

- Updated `protocol_v21_re_registration_does_not_rebind_old_challenge_to_new_workspace_handle` to register the same filesystem root a second time while the original registration remains live.
- The test now attempts to consume the first generation's still-live challenge using the second handle and expects the generic `BINDING_CHALLENGE_EXPIRED_OR_CONSUMED` denial.
- It then consumes that same challenge successfully using the original handle, proving the challenge was not removed by revoke and is scoped to the original generation.
- Only after that proof does the test explicitly revoke the original registration and verify its handle is no longer usable. The new registration remains usable and consumes its own challenge.
- Existing ApprovalStore unit coverage independently tests rejection with a different registration ID and successful consumption with the matching ID.

The regression improvement is committed in PR #194 at head `e2ce3be2386494b91c2d107030674adecc5c97f3`. The immediately preceding head `d68ab7eba1309b0b71486e7dceae0c9cf77dbdc9` passed Rust Core Tests run #47624864727 (all 9/9 configured Linux/macOS/Windows jobs) and Contract Validation run #47624864770. Those runs predate the integration-test strengthening and are not evidence for the new test. Exact-head Rust Core Tests and Contract Validation must pass on `e2ce3be...` before this follow-up is considered validated.

PR #194 remains draft/open, mergeable against its declared base with a clean 16-ahead/0-behind comparison at this check. No independent review submission or inline review thread is present. The stdio handler is sequential; concurrent revoke/consume atomicity is not claimed. Durable-store lifecycle, authenticated human approval, authorization and privileged execution remain separate gates.

## Current-head scoped review — PR #194 registration-generation lifecycle — 2026-12-07

Reviewed exact current head `986869376713bebb748a95d693a01145d47529c5`.

- No blocking defect was confirmed in the scoped source review. WorkspaceRegistry mints a separate 256-bit generation ID for each registration; it is distinct from the IPC handle and resolved only for live handles.
- ApprovalStore hashes and binds registration-scoped challenge issue/consume/revoke operations to that internal generation. Same-root re-registration tests keep both generations live, reject the old challenge against the new handle, and prove the old challenge remains consumable through the original handle until explicit revoke.
- Explicit revoke invalidates scoped challenges before adapter removal and retains the adapter on store failure. EOF and graceful shutdown call transactional cleanup. Unit coverage checks scoped cleanup, unrelated unscoped challenge preservation and injected SQLite rollback/deadline behavior.
- Exact current-head CI passed: Rust Core Tests 9/9 platform jobs, Contract Validation and GitGuardian.
- Declared parent compare is 17 ahead / 0 behind with mergeable=true. Full parent-stack reconciliation to main is still separate.
- Handler remains sequential; concurrent revoke/consume synchronization and durable-store lifecycle are not claimed. No human approval, authorization or privileged operation is enabled.
- No independent review submission or inline review thread is present.

Scoped review comment #7473624256. Keep PR #194 draft/open pending parent-stack audit and independent security review.



## Current-head independent scoped review — PR #194 — 2026-12-07

Reviewed the complete five-file PR diff at exact current head `3bfe868bdf31ba7f33df9342a24f6373dda007ba`.

- The registration generation is minted inside Rust, stored alongside the adapter, kept distinct from the wire handle, and resolved only for a live handle. Issue/consume/revoke hash and bind that generation; no generation ID is accepted from IPC.
- The same-root integration regression now keeps the original registration live while a second registration is created, rejects the old challenge against the second handle, then proves the old challenge remains consumable through the original handle. This isolates generation binding from explicit revoke cleanup.
- Explicit revoke performs challenge deletion before adapter removal; a storage error retains the adapter. The SQLite trigger regression checks rollback and continued challenge usability. EOF and graceful shutdown use transactional cleanup. The handler remains sequential, so no concurrent revoke/consume atomicity claim is made.
- No blocking defect was confirmed in this scoped diff. Remaining caveat: `invalidate_all_registrations` commits row deletion before pruning the process-global monotonic-deadline map; if that mutex is poisoned, cleanup returns an error after persisted challenges are already deleted. This is fail-closed for challenge use, but the process exits on EOF/shutdown and no availability guarantee is made for poisoned process state. This is not a reason to enable concurrency.
- Exact-current-head Rust Core Tests [#47762438018](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47762438018) passed all nine configured Linux/macOS/Windows jobs; Contract Validation [#47762438013](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47762438013) passed. Push-event lookup returned no runs; the exact-SHA pull_request runs are the validation evidence.
- The declared parent compare is 18 ahead / 0 behind with the merge base equal to the declared base. This establishes declared-base ancestry only, not integration into main. GitHub reports mergeable=true. No formal review submissions or inline review threads exist; this is a scoped review, not independent approval.

**Disposition:** keep PR #194 draft/open pending independent security review and parent-stack reconciliation. Durable-store lifecycle, authenticated human approval, concurrent handler semantics, authorization, and privileged execution remain separate gates. No privileged operation is enabled.


## Exact-current-head review continuation — PR #194 — 2026-12-07

Rechecked the live PR head `a332acb49948e3cc6427df58c5007babfc80ef9e`. The five-file source diff is unchanged from the previously reviewed implementation; this successor adds only the review/status documentation. The declared base is `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`; compare is 19 ahead / 0 behind with the merge base equal to that base. This confirms declared-base ancestry only, not integration into main.

Exact-current-head Rust Core Tests [#47768130909](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47768130909) passed and Contract Validation [#47768130934](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47768130934) passed on `a332acb`. No other workflow result is claimed.

The current scoped review re-confirms the implementation properties recorded above: Rust-only per-registration generation IDs, registration-bound issue/consume/revoke, same-root generation-isolation integration coverage, fail-closed revoke ordering, and EOF/graceful-shutdown cleanup. No blocking defect was confirmed in the scoped diff. The previously documented caveat remains: session cleanup commits deletion of persisted registration-bound rows before pruning the process-global monotonic-deadline map; mutex poisoning can therefore return a cleanup error after the persisted challenges are already deleted. This is fail-closed for challenge use; no availability or concurrency guarantee is claimed. The handler remains sequential.

Review submissions and inline review threads remain empty. This is a scoped source review and exact-head CI check, not independent security approval. Keep PR #194 draft/open pending independent review and parent-stack reconciliation. Durable-store lifecycle, authenticated human approval, authorization and privileged execution remain separate gates; none is enabled here.


## Exact-current-head review revalidation — PR #194 — 2026-12-07

Re-fetched PR #194 at head 311c94ed3bf5f3c92e1ca87e73d5e1d2c4786647 and compared it with the previously reviewed source head 986869376713bebb748a95d693a01145d47529c5. The three-commit successor changes only this design document (40 additions); all five implementation/test files are unchanged. The prior source review therefore remains applicable.

Exact-current-head Rust Core Tests #47774559282 passed all nine configured Linux/macOS/Windows jobs, and Contract Validation #47774559340 passed. No additional workflow result is claimed. The declared parent impl/authority-approval-protocol-v21 is 20 ahead / 0 behind at merge base 17a34db9cf961337f7c7a59a3aed9c637ea9aa6e; this proves declared-base ancestry only, not mainline integration.

Revalidated the existing security boundary: generation IDs are Rust-minted and never accepted over IPC; issue/consume/revoke bind to the internal generation; same-root re-registration keeps both generations live and proves old challenges are not transferable; revoke deletes challenges before adapter removal and retains the adapter on storage failure; EOF and graceful shutdown invoke transactional registration cleanup. The handler remains sequential and no concurrent registry/store atomicity is claimed.

The previously documented availability caveat remains: registration cleanup commits SQLite row deletion before pruning the process-global monotonic-deadline map. If that mutex is poisoned, cleanup reports an error after the persisted challenge rows are already deleted. This fails closed for challenge use; no availability guarantee or concurrency safety claim is made. Durable-store lifecycle, authenticated human approval, authorization and privileged execution remain separate gates.

PR #194 remains draft/open. Formal review submissions and inline threads remain empty; this is scoped review and exact-head CI, not independent security approval. Keep open pending independent review and parent-stack reconciliation.



## Exact-current-head review refresh — PR #194 — 2026-12-08

- Re-fetched PR #194 at head `73979a39d711a508f9d91f6a7ef23fcf8e943b72`. Compared with previously reviewed implementation head `986869376713bebb748a95d693a01145d47529c5`, the four-commit successor changes only this security design document (+54 lines); the five implementation/test files are unchanged.
- Current source blobs: ApprovalStore `da6b4e2f6ade1eec8b1e108c6b9cc4a304fef681`; v2.1 handler `de710a2f0a2e65c62b594c8453083d0a09bec793`; workspace registry `8a853be44bb7e0ebe5ad48cbfb2ad221e56f2741`. The existing scoped review remains applicable to the unchanged source.
- Exact-current-head Rust Core Tests [#47861519392](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47861519392) and Contract Validation [#47861519381](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47861519381) both passed. This validates the source and docs-inclusive head currently queried.
- Declared parent branch `impl/authority-approval-protocol-v21` is 21 ahead / 0 behind at merge base `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`; this is declared-base ancestry only, not mainline integration. Comparison with main is 539 ahead / 106 behind and diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. GitHub reports mergeable=true against the declared base, but no Git-enabled resolved-tree audit has been performed.
- Reconfirmed the Rust-owned generation boundary: separate registration IDs are minted and stored with adapters; IPC supplies only wire handles; challenge issue/consume/revoke resolves and binds the internal ID; same-root re-registration test keeps both generations live and proves old challenges cannot transfer; revoke invalidates before adapter removal; EOF and graceful shutdown clear registration-bound challenge rows.
- Existing caveats remain: handler is sequential; no concurrent revoke/consume atomicity or durable-store lifecycle is claimed. Session cleanup commits challenge-row deletion before pruning the process-global monotonic deadline map, so mutex poisoning can return an error after persisted rows have been deleted. This is fail-closed for challenge use but no availability guarantee is made. No human approval, authorization or privileged operation is enabled.
- Formal review submissions and inline review threads remain empty. Scoped source review and exact-head CI are not independent security approval. Keep PR #194 draft/open pending independent security review and full parent-stack reconciliation.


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


## Current-head continuation review — PR #194 registration-generation lifecycle — 2026-12-09

- Re-fetched current PR #194 head `5970c6492bd0d89cdaf7931812891d754d6eb224`, including WorkspaceRegistry, v2.1 authority handler, ApprovalStore, same-root re-registration, revoke failure and EOF subprocess tests.
- Each registration stores a separate Rust-minted 256-bit internal generation ID alongside its opaque wire handle. Challenge issue/consume/revoke resolve the current live generation ID from the Rust registry; no client-supplied generation ID is accepted.
- The same-root re-registration test now keeps both registrations live, rejects the old challenge against the new handle, accepts the new challenge against the new generation, confirms the old challenge still succeeds against the old live registration, then explicitly revokes the old generation.
- Revoke resolves the generation ID and transactionally deletes its challenge rows before removing the adapter. A SQLite trigger injects a deterministic DELETE failure; transaction rollback preserves both the persistent challenge and monotonic deadline, and the handler retains the adapter on the error path.
- v2.1 EOF and graceful shutdown invalidate registration-bound challenge rows before dropping registry/store state. The store deletes persistent rows transactionally, then prunes in-memory monotonic deadlines. If the deadline mutex is poisoned after commit, persisted rows are already unavailable and cleanup reports an error; this is a fail-closed availability caveat, not a persistence rollback claim.
- The handler is sequential; no concurrent revoke/consume atomicity is claimed. v2.0 remains unchanged and does not expose registration-bound challenge operations.

### Cross-stack requirements

- PR #190 post-SQLite-lock clock sampling remains absent from this branch: issue/consume still sample clocks and check snapshot freshness before SQLite IMMEDIATE lock acquisition.
- PR #193 pre-acquisition monotonic snapshot timestamp wrapper remains absent from this branch.
- PR #196 duplicate-aware raw-frame parser and TypeScript child-response scanner remain absent from this branch.
- Preserve all three changes in the resolved #200 tree together with this #194 generation identity, fail-closed revoke ordering and EOF/shutdown cleanup.

### Validation and disposition

- Exact current head `5970c6492bd0d89cdaf7931812891d754d6eb224`: Rust Core Tests and Contract Validation workflow lookups both returned completed/success. The compare from prior source/test checkpoint `adca3053909c0c3b05e52c1591e1df55698442a7` is 9 commits ahead / 0 behind, including subprocess test and design-record changes.
- PR #194 remains open/draft and mergeable against its declared base only. Formal review submissions: 0; inline review threads: 0; independent security approval absent.
- Review comment: #7542823034. This is a scoped author-associated source review, not independent approval.

**Disposition:** registration-generation lifecycle, fail-closed revoke and EOF/shutdown cleanup are scoped-reviewed and exact-head Rust/Contract CI-validated. PR #194 remains a component branch and is not integration-complete until #190/#193/#196 are reconciled into the resolved tree and independent security review is complete. No merge, close or branch deletion is authorized.


## PR #194 exact-current-head registration-generation review — 2026-12-12

Reviewed PR #194 at exact head \`6bba39b2e726b67d3002f0d90ab11b96b481dbe1\`, all five changed paths and current protocol design.

- WorkspaceRegistry mints a distinct 256-bit registration generation for each registration, stores it beside the retained adapter, and exposes it only through a live Rust-owned wire-handle lookup. The generation is not accepted from IPC and is distinct from the wire workspace handle.
- ApprovalStore hashes the generation ID and binds issue/consume/revoke operations to it. The same-root re-registration test keeps both generations live, rejects the old challenge through the replacement handle, and proves the original challenge remains consumable through the original handle until explicit revoke.
- Explicit revoke invalidates challenge rows before adapter removal. A storage failure retains the adapter; the SQLite trigger regression verifies rollback and continued challenge/deadline usability.
- EOF and graceful shutdown invalidate registration-bound challenges. The handler is sequential; concurrent revoke/consume atomicity is not claimed.
- No direct blocking defect was confirmed in the scoped registration-generation diff. It does not establish human authentication, trusted display, durable-store lifecycle or permission for writes/patches/commands.
- Exact-current-head Rust Core Tests #48246115365 and Contract Validation #48246115359 passed. The PR changes no TypeScript client files; no TypeScript CI result is claimed.
- Compare against declared base \`impl/authority-approval-protocol-v21\` (\`17a34db9cf961337f7c7a59a3aed9c637ea9aa6e\`): 24 ahead / 0 behind, merge base equals declared base. This is not a mainline or three-parent resolved-tree audit.
- The ApprovalStore and WorkspaceRegistry source blobs are retained in PR #200; PR #201 retains the registry and extends ApprovalStore with post-lock freshness ordering. PR #200/#201 extend the dispatcher and subprocess tests for parser/freshness integration.
- No independent formal review submissions or inline review threads existed before this review. Formal scoped COMMENT review: https://github.com/Veeresh-11/Loco-Agent/pull/194#pullrequestreview-6311626933.

**Disposition:** keep PR #194 draft/open pending independent security review and parent-stack/resolved-tree reconciliation. Do not merge or close the component branch independently while PR #200/#201 remain integration successors. No production approval or privileged capability is authorized.
