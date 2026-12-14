# Snapshot Capture Trust-Boundary Audit

**Status:** Audit findings; no production capability is accepted by this document  
**Date:** 2026-11-24  
**Parent:** PR #125, snapshot-bound approval store prototype

## Purpose

This audit distinguishes three properties that must not be conflated:

1. **Payload consistency:** the metadata's byte length and SHA-256 agree with the byte buffer.
2. **Capture freshness:** the capture was stamped using a monotonic clock owned by the Rust process and is still within the prototype freshness window.
3. **Trusted acquisition:** the bytes and identity were obtained from the intended workspace through a platform-specific, handle-relative acquisition path that enforces the supported filesystem boundary.

The first two properties do not establish the third.

## Evidence from the current implementation

The PR #125 implementation adds a private `captured_at_monotonic: Duration` to `CapturedWorkspaceSnapshot`. Its constructors are crate-private, and `new_at` calls `validate_snapshot_payload` before creating the object. The approval store applies the 30-second freshness check at issue and consume.

However, `snapshot_payload.rs` states explicitly that:

- `build_snapshot_contract` constructs metadata from bytes already acquired by the caller;
- the helper does not prove that bytes came from a safely opened file;
- the caller must supply the workspace ID and adapter-derived identity;
- `validate_snapshot_payload` checks contract validity, length and SHA-256 consistency;
- the `WorkspaceSnapshotAdapter` trait describes the intended boundary but says the trait alone does not make an implementation secure.

The PR #125 feature-branch tree contains concrete Linux, macOS and Windows adapter modules. The Linux and macOS adapters implement `WorkspaceSnapshotAdapter` and call `CapturedWorkspaceSnapshot::new` only after their bounded read and metadata/path checks; the Windows adapter similarly constructs the capture after its handle-relative read checks. PR #125 itself changes the generic payload and approval modules, not those adapter files. Crucially, the inspected production authority/sidecar path still does not call the adapters or `ApprovalStore::issue/consume`: the approval-store calls found in `approval_store.rs` are test helpers/tests, and the sidecar protocol/authority remains proposal-evaluation only. The protocol explicitly says an `allow` decision is not an execution capability. Thus the acquisition modules exist, but the end-to-end trust path from IPC request → adapter capture → snapshot-bound approval has not been integrated.

## Findings

### F-1 — Rust timestamp is not equivalent to trusted file acquisition

**Severity:** High for any future authorization use; prototype-only code remains non-production.

A caller within the Rust crate can invoke crate-private constructors. The timestamp is currently assigned by the concrete adapters at their final `CapturedWorkspaceSnapshot::new(...)` call, after their acquisition checks. The issue is API authority: `new` is `pub(crate)`, so any future module in the crate can construct a capture from caller-supplied bytes/metadata using the public metadata builder. The capture type itself does not encode provenance proving that a platform adapter created it.

**Required control:** Sample the authority's monotonic clock immediately before entering native acquisition and carry that private start instant through the capture. Reject acquisition that exceeds the freshness limit; do not replace the start instant with a completion-time sample. Restrict construction to a private acquisition module or sealed adapter-issued capability, and audit every constructor call site.

### F-2 — Freshness uses two monotonic-clock interfaces

The capture timestamp uses `process_monotonic_now()` based on a process-wide `Instant` origin. `ApprovalStore` obtains its current monotonic reading from the injected `ApprovalClock` trait.

The production `SystemApprovalClock` delegates to the same process-wide source, but test or future custom implementations may not share that origin. The existing tests intentionally supply timestamps from a fake clock. This is workable for controlled tests, but the API contract must make the shared-origin requirement explicit and must not allow an injected clock with a different epoch in production.

**Required control:** Prefer one private monotonic clock authority/token for both stamping and freshness comparison, or inject a single clock source into the capture authority and approval store. Keep any fake clock injection test-only. Reject incomparable epochs rather than interpreting them as durations from the same origin.

### F-3 — Approval binding proves metadata equality, not a live filesystem revalidation

The snapshot digest binds workspace ID, relative path, file kind, byte length, content digest and opaque file identity. The store then checks the supplied captured object against that digest. This proves that the presented object matches the stored values, not that the file still has that identity/content in the filesystem at the instant a future operation acts.

**Required control:** Before every future privileged read/write/replace or command decision, the Rust authority must perform a fresh operation-specific acquisition and revalidate the exact handle, identity, bytes/precondition and filesystem boundary immediately before use. The current store is not a write/command authorization capability.

### F-4 — Snapshot object cloning and reuse must remain safe

`CapturedWorkspaceSnapshot` derives `Clone`, and the capture's monotonic timestamp is copied when cloned. Reusing a clone does not refresh the timestamp, which correctly preserves age, but callers must not mistake a clone for a new acquisition.

**Required control:** Keep clone semantics documented as same-capture duplication only. A recapture must call the concrete adapter and obtain a newly stamped capture. Add tests that cloning does not extend freshness and that a fresh identical recapture is distinguishable by a new capture instant while retaining the same snapshot digest.

## Acceptance work before treating PR #125 as integrated

1. Restrict `CapturedWorkspaceSnapshot` construction to a private acquisition module or sealed adapter-issued capability; keep test constructors behind test-only visibility.
2. Integrate the concrete platform adapter into the Rust authority request path and make `ApprovalStore::issue/consume` reachable only through that trusted capture path. Today, the inspected `.issue()` / `.consume()` references are test-only; the production sidecar remains proposal-evaluation only.
3. Ensure no caller-supplied DTO, path-only helper, TypeScript, or Python layer can bypass capture.
4. Unify the monotonic clock origin used for capture stamps and store comparisons; make fake-clock injection test-only or share a single injected clock source.
5. Add tests for clone/reuse not refreshing age, fresh recapture, clock-origin mismatch, pre-acquisition timestamp propagation, and rejection of slow acquisition.
6. Demonstrate the concrete platform adapter returns this exact type only after bounded handle-relative acquisition, stable identity checks, and post-read mutation checks.
7. Maintain the current fail-closed behavior for unsupported actions and do not enable writes or command execution.
8. Resolve the existing native-platform release gates (including the macOS firmlink signal discrepancy and Windows `OBJ_DONT_REPARSE` contract caveat), then obtain independent security review of the complete integrated call path, native acquisition matrix and platform API assumptions.

## Merge and release decision

Do not merge PR #124/#125 into the default branch or promote the approval store as a production authorization boundary based only on the existing green unit/contract CI. The current PR #125 validation supports the digest/store prototype on its tested CI jobs; it does not replace source-level call-site evidence, end-to-end acquisition integration, a platform authenticator, same-user malware analysis, SQLite ACL protection, or independent review.

No production writes or command execution should be enabled.


## Review refresh against updated PR #125 — 2026-12-06

This audit branch was originally based on PR #125 head `13e286f29d110e96fe80e2c87a3f75954ba20da3`. PR #125 has since been updated to `9730e5621b3219f5b84c3be992ed72fdd110f1f4` with a source correction for SQLite lock-wait freshness: `ApprovalStore::issue` and `consume` now acquire the IMMEDIATE transaction and verify the active process epoch before sampling wall/monotonic time. Two deterministic two-connection tests cover expiry during consume lock wait and post-lock issuance TTL. This closes the lock-wait stale-clock issue in the parent implementation; it does not resolve the remaining findings in this audit.

### Revalidated findings

- **F-1 remains open:** `CapturedWorkspaceSnapshot::new/new_at` are crate-private, not restricted to a dedicated acquisition module. The concrete Linux/macOS/Windows adapters call `new` after their local capture checks, but any future module in the crate can still construct the type. A sealed adapter-issued provenance capability remains required before treating the timestamp as trusted provenance.
- **F-2 remains a design/API gate:** production `SystemApprovalClock` and capture stamping share `process_monotonic_now()`; the store's injected `ApprovalClock` interface still permits a different epoch in custom implementations. The new lock-wait tests use a matching fake clock and do not prove production type-level epoch identity. Unify the capture and store clock authority or make non-system injection test-only.
- **F-3 remains open:** the snapshot digest compares captured metadata; it does not itself reacquire or revalidate the live target at the instant of a future operation. No production operation path is enabled.
- **F-4 remains open:** clone preserves the original capture timestamp, but explicit clone/reuse and fresh-recapture regression tests are still required.
- Rechecked adapter construction call sites in `linux_snapshot_adapter.rs`, `macos_snapshot_adapter.rs` and `windows_root_handle.rs`; all three call `CapturedWorkspaceSnapshot::new` after their adapter-local read/metadata checks. The current `approval_store.rs` issue/consume call references outside the public method declarations are test helpers/tests; `lib.rs` continues to describe the crate as proposal evaluation only, not a filesystem executor or authorization capability.

### Current ancestry and validation

- PR #127 remains documentation-only; no runtime source or test changed in this branch.
- PR #127 declared base was PR #125's old head `13e286f...`. Current PR #125 head is `9730e562...`; compare is 2 ahead / 5 behind with merge base `13e286f...`. GitHub reports PR #127 draft/open and not mergeable. Do not merge or rebase without reconciling the stack.
- No workflow runs or status checks were returned for this documentation-only branch head `fb2068ed28b2295045c037fcab747ce551b92efc`. The parent PR #125's historical green CI does not validate this documentation branch or the parent's newer source changes.
- Corrected the duplicated item number in the acceptance list. No source defect is introduced or fixed by this documentation-only audit.

**Disposition:** the audit remains valid with one additional parent fix recorded: post-lock clock sampling is now corrected in PR #125. F-1 through F-4, native acquisition/authority integration, platform authenticator, same-user tamper protection, IPC identity, independent security review and native-platform release gates remain unresolved. Keep PR #127 draft/open; no production write or command execution is enabled.


## Current-parent refresh — PR #125 / PR #127 — 2026-12-11

Rechecked this audit against PR #125's current docs-inclusive head `8d5ca6be4c44c231855074df4bf79a699c250acd`. The PR #125 source implementation remains the previously reviewed snapshot-binding and post-lock freshness correction; its latest commit adds only this review record to `APPROVAL_SNAPSHOT_BINDING_V1.md`. No runtime source changed in that documentation commit.

- The four findings F-1 through F-4 remain valid and unresolved: crate-wide rather than adapter-private capture construction; separate injectable monotonic clock interface; no live target revalidation at operation time; and missing explicit clone/reuse/fresh-recapture regressions.
- The latest parent head is now `8d5ca6be4c44c231855074df4bf79a699c250acd`. PR #127 still declares the older base `13e286f29d110e96fe80e2c87a3f75954ba20da3`; live compare is 3 ahead / 6 behind, diverged at that old merge base. GitHub reports PR #127 open/draft and non-mergeable. No rebase/retarget/merge should be performed without Git-enabled ordered-parent/unique-commit/resolved-tree review.
- PR #127 remains documentation-only. Exact-head CI is not an acceptance requirement for its documentation change, and no workflow pass is claimed. Its formal review submissions and inline threads remain empty; independent security review remains absent.
- PR #125 itself has no exact-head pull_request/push workflows or combined status contexts on its latest head; the older green runs do not validate the post-lock correction.

**Disposition:** PR #127's trust-boundary audit remains accurate and useful. Keep F-1 through F-4 and all integration/authenticator/native-platform gates open. Keep PR #127 draft/open; no production write or command execution is enabled.


## Review correction — capture timestamp must precede acquisition — 2026-12-14

A fresh review of this audit against PR #125's current implementation found that F-1's existing **Required control** is incorrectly worded: it says to assign the timestamp *after* the adapter has completed its bounded read and post-read checks. That would make a slow acquisition appear newly captured and would violate the 30-second acquisition-age requirement in the parent snapshot-binding design.

The correct requirement is:

- Sample the Rust authority's monotonic clock immediately **before** entering the native adapter acquisition.
- Carry that private start instant with the capture; do not sample a replacement timestamp when constructing the completed snapshot.
- Reject if the adapter acquisition itself exceeds 30 seconds, and recheck age after any SQLite lock wait at issue/consume.
- Do not permit TypeScript, Python, providers, deserialized DTOs, or arbitrary crate callers to supply/backdate the instant. Prefer a sealed adapter-issued capture/provenance token.
- Add deterministic slow-acquisition tests at the adapter boundary and verify clone/reuse does not refresh the original capture age.

This correction is supported by the current call sites: Linux, macOS and Windows adapters acquire/read bytes and then call `CapturedWorkspaceSnapshot::new`; that constructor samples `process_monotonic_now()` at construction time. Thus current code timestamps completion, not capture start. The prior F-1 sentence and any acceptance text implying a post-read timestamp are superseded by this correction.

### Current review disposition — PR #127

- Reviewed the complete documentation-only audit at head `a9a74dc46d4957cd9fed27b690b50ab87483576a`; its one changed path is `docs/security/SNAPSHOT_CAPTURE_TRUST_BOUNDARY_AUDIT.md`.
- The audit correctly separates payload consistency, freshness and trusted acquisition, and correctly retains the no-production-capability, no-sidecar-integration and no-write/command boundaries.
- Finding F-2 (shared monotonic clock authority), F-3 (live target revalidation), F-4 (clone/reuse and fresh recapture), adapter provenance, production authority integration and platform/security gates remain valid.
- The audit's F-1 required-control sentence is a substantive documentation defect and is corrected by this addendum. The rest of the document is not a substitute for implementation changes or independent review.
- PR #127 compares with current PR #125 parent as **4 ahead / 7 behind**, diverged at `13e286f29d110e96fe80e2c87a3f75954ba20da3`; current parent head is `1c67f09a41a8522f2a05d2758ec53f3b8a3f4c12`. PR #127 remains non-mergeable. No workflow runs were returned for its documentation-only head; no CI pass is claimed.
- No formal review submissions or inline threads; no independent security approval.

**Disposition:** scoped documentation review complete with a required correction recorded; PR #127 remains draft/open and not merge-ready pending parent-stack reconciliation and independent security review. No runtime code changed and no privileged operation was enabled.


## Current-head review refresh — PR #127 / PR #125 — 2026-12-15

- Re-fetched PR #127 at exact head `405de2f12b40642355c9266e27459ac0f78e7b7c`. Its unique delta remains the single documentation file `docs/security/SNAPSHOT_CAPTURE_TRUST_BOUNDARY_AUDIT.md`; no runtime source or tests changed.
- Re-fetched parent PR #125 at exact head `100522f8ff538cb9fe605dc31f57383b2b28e530`. The parent has one commit after the previously reviewed `1c67f09...`; compare shows that commit changes only `docs/security/APPROVAL_SNAPSHOT_BINDING_V1.md`. The current `snapshot_payload.rs` source blob remains unchanged from the prior source review.
- Re-inspected the current parent `snapshot_payload.rs`: `CapturedWorkspaceSnapshot::new` still samples `process_monotonic_now()` at construction. The #125 branch does not itself carry the newer pre-acquisition wrapper from the #201 integration line; the earlier adapter call-site evidence shows the constructor is reached after the bounded read. Therefore completion-time stamping remains an open F-1 defect on the #125 branch. Do not treat the pre-acquisition correction on a separate integration branch as integrated into #125.
- PR #127 versus its live parent #125 is **5 ahead / 8 behind**, diverged at merge base `13e286f29d110e96fe80e2c87a3f75954ba20da3`. GitHub currently reports `mergeable=true`, but the compare remains diverged and this flag is not ordered-parent, unique-commit or resolved-tree proof. Keep the stack unreconciled until a Git-enabled tree audit.
- Exact-head workflow lookup for #125 head `100522f...` returned no pull-request runs; no current-head CI is claimed. PR #127 is documentation-only; no CI requirement is asserted for its audit text.
- No formal independent review submission or inline review thread was recorded for PR #127. The scoped document review confirms the audit's three-property distinction and F-1–F-4 limitations; no new runtime defect was introduced by #127.

**Disposition:** The F-1 required-control and acceptance-test wording above is now aligned to capture-start timing. F-1 remains an implementation blocker in PR #125; F-2 clock-origin control, F-3 live target revalidation, F-4 clone/reuse tests, native acquisition integration, authenticated approval, independent review and stack reconciliation remain open. Keep PR #127 draft/open. No production writes or commands are enabled.
