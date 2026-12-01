# macOS bulk firmlink adapter — scoped coding review

**Review date:** 2026-11-30  
**PR:** [#104 — feat(macos): preflight firmlinks with bulk entry metadata](https://github.com/Veeresh-11/Loco-Agent/pull/104)  
**Branch:** feat/macos-bulk-firmlink-preflight  
**Reviewed head:** a52d5b64929c10c3596b45db38ca902ac8f88ecc  
**Review type:** implementation-author scoped review; not independent security approval.

## Scope inspected

- Complete PR #104 patch (Rust macOS snapshot adapter and security evidence changes).
- Current core/loco-core/src/macos_snapshot_adapter.rs at the PR head.
- attr_reference_range, parse_bulk_entry_record, bulk_entry_path_no_firmlink, and preflight_entry_path.
- Synthetic bulk-record fixture builder and malformed-record parser tests.
- PR description, prior review finding, current review submissions/comments, and validation claims.

## Previous finding reconciliation

The earlier finding recorded in the canonical tracker concerned a name payload that could overlap later fixed fields or the no-firmlink path payload. It is addressed in the current PR #104 head:

- minimum_name_start reserves the complete name reference, flags word, and path-reference structure.
- The name payload is rejected unless it lies after the path-reference structure.
- The name payload must end no later than the path payload start.
- The shared reference-range parser checks reference/payload alignment, checked bounds, own-reference separation, and payload-size limits.

## Current parser and scan checks

The reviewed implementation also:
- validates the declared record length against the actual slice and the 64 KiB cap;
- requires the name, flags, and no-firmlink path attributes;
- parses the optional per-entry error word only when returned and rejects nonzero errors;
- validates 4-byte alignment of attrreference offsets and payload starts;
- checks exact NUL termination and rejects embedded NULs;
- requires an absolute no-firmlink path without current/parent components;
- validates each bulk record boundary before parsing and caps a scan at 16,384 entries;
- opens a fresh directory file description for each scan, avoiding shared getattrlistbulk offsets under concurrent callers;
- compares the kernel-returned entry path with the retained parent descriptor path plus the requested child name before the subsequent open/read path.

## Synthetic Rust fixture coverage

Existing PR #104 tests exercise:
- valid records and preservation of raw flags as diagnostic metadata;
- maximum and oversized UTF-8 name payloads;
- records with and without optional ATTR_CMN_ERROR;
- truncated and oversized records;
- name payload overlap with later fixed fields;
- malformed name/path references;
- missing terminators, relative paths, and nonzero per-entry errors;
- missing required returned attributes;
- malformed attrreference ranges and concurrent preflight scans.

No new actionable parser defect was established in this scoped re-review.

## Residual risks and acceptance limits

1. This review is not independent security approval.
2. The adapter's path observation remains a fail-closed preflight check, not a standalone capability or an atomic ancestry proof.
3. The documented XNU SF_FIRMLINK contract and hosted macOS SF_NOUNLINK observations remain unreconciled. Do not equate the flags or infer authorization from path strings.
4. Issue #74 remains open. General firmlink confinement must not be described as production-verified until authoritative semantics, supported OS/filesystem boundaries, race behavior, and independent review are accepted.
5. The Rust synthetic fixtures in this adapter do not test the separate C diagnostic parser. That C probe still needs deterministic synthetic malformed-record fixtures (or an equivalent testable parser boundary) for its own validation branches.

## Disposition

**Scoped implementation-author review: no new actionable finding.** Prior fixed-field/name-path overlap finding is resolved in this head. Keep PR #104 and its dependent stack draft/open; do not merge or close based on this review. Continue with the C diagnostic parser's synthetic-fixture coverage, then obtain independent native security review and reconcile issue #74 before any production acceptance.
## PR #173 nested System/Data mapping regression — scoped coding review — 2026-11-30

**Reviewed head:** `262194542fba081285a1b2ffbdde209c14d2fd65`  
**Review type:** implementation-author scoped coding review; not independent security approval.

Reviewed the complete test-only change in `core/loco-core/src/macos_snapshot_adapter.rs` and the production `bulk_entry_path_no_firmlink` / `preflight_entry_path` functions it exercises.

The regression reads the OS-provided `/usr/share/firmlinks` map, selects nested `/System/Library/` mappings, opens each mapping's parent, queries the kernel no-firmlink path through the hardened bulk-record parser, compares it with the corresponding Data-volume target, and requires `preflight_entry_path` to return `FirmlinkBoundary`. The test itself does not open or read the mapped target, and it asserts at least one mapping was exercised.

**Result:** no new actionable defect was established in this scoped review.

Exact-head Rust Core Tests [#46003225466](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225466) passed Ubuntu, Windows, and macOS. The macOS job completed the native probe, nested APFS fixture, core tests, sandbox capability check, and cleanup. Contract Validation [#46003225480](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225480) also passed at this exact head.

This regression is evidence for the OS-provided nested System/Data mappings on the tested macOS runner. It does not resolve issue #74's documented `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy, prove every supported OS/filesystem configuration, or replace independent native security review. PR #173 remains draft/open.

## PR #106 native diagnostic evidence probe review — 2026-12-01

**Reviewed head:** `c3f35dae2c628ff795869f7c62f26fb38913de2f`  
**Review type:** implementation-author scoped coding review; not independent security approval.

Reviewed the complete PR #106 patch: the C bulk-record diagnostic, the path-API comparison helper, the Rust Core Tests path-filter change, and the evidence note. Exact-head descendant validation in PR #176 run #46464968337 attempt 2 also confirms the current hardened probe and synthetic harness compile with `clang -Wall -Wextra -Werror`; all synthetic fixtures passed, Rust Core Tests passed on all three OS jobs, the sandbox capability check and nested APFS fixture passed, and cleanup completed.

**Actionable finding:** `print_path_api_flags()` checks `ATTR_CMN_FLAGS` in the returned bitmap for the `getattrlistat` result, but the subsequent `fgetattrlist` success path only checks buffer length. It copies the returned bitmap and then unconditionally reads the following 4 bytes as flags without verifying `(returned.commonattr & ATTR_CMN_FLAGS) != 0`. If that attribute is omitted in a sufficiently long result, the probe can print unrelated bytes as a flags value. Require the returned bit before reading/printing the field and emit an explicit `flags=NOT_RETURNED` result otherwise.

This finding affects diagnostic evidence integrity, not authorization behavior. It was posted to [PR #106 comment #7298334650](https://github.com/Veeresh-11/Loco-Agent/pull/106#issuecomment-7298334650). The old PR #106 snapshot's bulk parser also predates the later stricter parser/cursor work in PRs #175/#176; those later changes do not automatically fix the separate `fgetattrlist` returned-bit omission.

**Disposition:** one actionable follow-up remains. Keep the native evidence stack draft/open until fixed, tested, and independently reviewed. Issue #74's `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy remains unresolved.


## PR #104 bulk-entry adapter scoped coding review — 2026-12-01

**Reviewed head:** `a52d5b64929c10c3596b45db38ca902ac8f88ecc`  
**Review type:** implementation-author scoped coding review; not independent security approval.

Reviewed the bulk-entry parser's returned-attribute and per-entry-error handling, checked attrreference arithmetic and payload bounds, name/path terminators and payload separation, fresh directory open-file-description for each scan, bounded directory enumeration, and fail-closed comparison of the kernel-returned entry path against the retained parent descriptor path plus requested name before opening.

**Result:** no new actionable defect was established in this pass. Review comment [#7298468572](https://github.com/Veeresh-11/Loco-Agent/pull/104#issuecomment-7298468572) records the scope and limitations.

**Remaining limitations:** the PR explicitly lacks a same-volume nested-firmlink adversarial fixture. The documented issue #74 discrepancy between published `SF_FIRMLINK` semantics and hosted `SF_NOUNLINK` observations remains unresolved. This review does not establish production confinement correctness or replace independent security review.

## PR #176 returned-flags diagnostic fix — 2026-12-01

Commit `309f46b1551695e2b5b056f26e688818d22e885e` adds shared safe result decoding for `getattrlistat` and `fgetattrlist`: validate the record length, read the returned bitmap, require `ATTR_CMN_FLAGS` before consuming the flags word, and emit `flags=NOT_RETURNED` if omitted. Synthetic tests cover present, omitted, and truncated flags results. Exact-head Rust Core Tests #46560033604 was queued/in progress when recorded; validation remains pending the complete matrix and macOS logs. Diagnostic-only, no authorization changes.


## PR #176 returned-flags regression test compile failure and correction — 2026-12-01

Run [#46560033604](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560033604) failed at the macOS `clang -Wall -Wextra -Werror` compile of the synthetic fixture harness because the test invocation contained a literal escaped newline. The diagnostic probe compiled and executed, but the synthetic tests did not run. Corrected in commit `a75d3f53b9d580ccebc9ea8528915fcf0f6b573b`; exact-head validation remains pending. Do not treat the returned-flags regression as tested until a new macOS run confirms the three new fixtures.


## PR #175 scoped parser review and PR #176 returned-flags CI result — 2026-12-01

PR #175 exact head `53d9285c7b1410431c095b786f9e1434473ef6c9` was reviewed for checked size arithmetic, attrreference relative-offset bounds, required returned attributes, optional per-entry error handling, fixed-field ordering, 4-byte alignment, payload bounds, exact NUL termination, absolute no-firmlink path, name/path overlap, and bulk cursor advancement. No new actionable defect was established. Review comment [#7298664028](https://github.com/Veeresh-11/Loco-Agent/pull/175#issuecomment-7298664028) records the scope. This is implementation-author review, not independent security approval.

PR #176 current head `c9208be56bc38db2123f8a819391bfbbe310bcc1` passed Rust Core Tests [#46560402409](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560402409) on Ubuntu, Windows, and macOS. The macOS job compiled both C files with `clang -Wall -Wextra -Werror`; the returned-flags tests passed for present, omitted, and truncated fields; the existing synthetic bulk parser suite passed; the native probe ran on macOS 26.7.2 (25G332); nested APFS fixture cleanup completed. Contract Validation is not confirmed. The fix is diagnostic-only and does not resolve issue #74 or establish production authorization semantics.


## PR #104 descriptor/path binding follow-up — 2026-12-01

**Reviewed head:** `a52d5b64929c10c3596b45db38ca902ac8f88ecc`  
**Review type:** implementation-author scoped coding review; not independent security approval.

Re-read the live adapter and patch with focus on the descriptor/path binding sequence and bulk scan. Confirmed that each scan opens a fresh directory file description relative to the retained parent; enumeration is bounded; each record length and returned-attribute bitmap is checked; the parser validates fixed-field ordering, aligned checked attrreference ranges, terminators, absolute path shape and name/path payload separation; and malformed records or nonzero per-entry errors fail closed. The preflight path must equal the retained parent descriptor's no-firmlink path joined with the requested name. After open, the descriptor path is compared with the preflight path and checked beneath the retained root, with filesystem identity, file type, link count and before/after metadata checks retained.

**Result:** no new actionable implementation defect was established in this scoped pass. Posted follow-up comment [#7298819067](https://github.com/Veeresh-11/Loco-Agent/pull/104#issuecomment-7298819067).

**Evidence gap:** available native tests cover real System/Data mappings, ordinary entries, symlink controls and concurrent scans, but do not demonstrate a same-volume nested-firmlink adversarial case. Therefore the path-equality and descriptor-binding chain is not established for that topology. This review does not replace independent security review or resolve issue #74's documented `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy. Keep PR #104 and its dependent stack draft/open; no production security acceptance.


## PR #103 TypeScript sidecar proposal binding review — 2026-12-01

**Reviewed head:** `15e9a8ce6d7d1a974fc04e369e8fffb899119916`  
**Review type:** implementation-author scoped coding review; not independent security approval.

Reviewed the TypeScript parent client and its descendant capability-handshake changes for handshake validation, runtime capability-name validation/lifecycle, single-request serialization, transport request-ID correlation, frame parsing, timeout/cancellation termination, and decision payload validation.

**Actionable finding:** `RustSidecarClient.evaluate()` checks that `decision.proposalId` is a string but does not compare it to the proposal ID submitted in the current request. The transport request ID correlates the response frame but does not bind the nested proposal identifier. Consequently, a well-formed `allow` decision carrying another proposal's ID could be returned to the caller for the current proposal. Requested capturing and validating the submitted ID, requiring exact equality before returning the decision, and adding a mismatch regression that verifies rejection and child termination.

Posted [PR #103 comment #7298913003](https://github.com/Veeresh-11/Loco-Agent/pull/103#issuecomment-7298913003). No code fix or test execution is claimed in this review. This is a protocol-integrity issue, not evidence that the sidecar grants execution or workspace-write authority. PR #103 remains draft/open. This review does not replace independent security review or resolve issue #74.


## PR #103 sidecar proposal-ID binding fix — 2026-12-01

The actionable proposal-binding finding was implemented on descendant PR #176 branch test/macos-diagnostic-c-record-fixtures without rewriting the parent branch history. Commit 72e16e87fab6b050a1a68bc799863b84ed97bdfd validates and captures the submitted proposal ID before sidecar evaluation and requires the returned decision's proposalId to match exactly. Commit 315b97c4f1572a652d9395e64908d7258ddc9171 adds a fake-sidecar mismatch regression asserting rejection and child termination.

The modified code was re-read after commit; the mismatch reaches the existing catch/termination path before a decision can be returned. Exact-head workflow lookup currently exposes no associated PR-triggered run, so execution/CI status remains pending and unverified. Do not treat the test as passing until exact-head CI and its logs are inspected. This is protocol-integrity hardening only; it does not enable privileged operations, resolve issue #74, supply same-volume nested-firmlink evidence, or replace independent security review.


## Exact-head CI status update — sidecar proposal-ID fix — 2026-12-01

Correction to the earlier pending note: exact-head workflows are now visible for commit 315b97c4f1572a652d9395e64908d7258ddc9171. Rust Core Tests #46563680463 and TypeScript CI #46563680681 are in progress. Ubuntu and macOS Rust jobs have completed successfully; Windows is still running. macOS logs confirm the sandbox capability check, nested APFS mount-boundary test and APFS fixture cleanup completed. Node 20/22 TypeScript jobs remain in progress; Node 20 install and compile passed and Jest is running, while Node 22 install is still active. The new proposal-ID mismatch test has not yet been confirmed from logs. Exact-head CI remains in progress; no complete matrix pass is claimed.


## Proposal-ID mismatch test correction — 2026-12-01

Exact-head Rust Core Tests #46563680463 passed Ubuntu, macOS and Windows. Exact-head TypeScript CI #46563680681 failed on Node 20 with 33 passed / 1 failed: the client rejected the mismatched proposal but returned the generic invalid-payload message, while the regression expected a proposal-ID-specific message. The mismatch was rejected, but the test assertion did not pass and this head is not accepted. Corrected in commit 16677ebd02eda2e1853593cd45d6a480b031feee by splitting the exact proposal-ID equality check into an explicit branch that throws a dedicated mismatch error before generic payload validation. Re-read source and test confirm the intended code and regression are present. Fresh exact-head TypeScript CI is pending; no test pass is claimed until Node 20/22 logs confirm it.


## Corrected proposal-ID mismatch branch CI — 2026-12-01

PR #176 now points to exact head 16677ebd02eda2e1853593cd45d6a480b031feee. Its body records the sidecar follow-up and the first mismatch-test assertion failure/correction. Fresh exact-head Rust Core Tests #46563903711 and TypeScript CI #46563903230 are active; at the latest poll, all three Rust OS jobs and both Node 20/22 jobs remained in progress. No exact-head pass is claimed. The source contains the dedicated mismatch error and the regression remains present.


## Exact-head sidecar validation and next C diagnostic review — 2026-12-01

PR #176 exact head `16677ebd02eda2e1853593cd45d6a480b031feee` passed Rust Core Tests #46563903711 on Ubuntu/macOS/Windows and TypeScript CI #46563903230 on Node 20/22. Both Node logs confirm `rustSidecarClient.test.ts` passed, all 3 suites and all 34 tests passed, and compile/lint completed. The proposal-ID mismatch regression therefore passes on both supported CI Node versions. macOS logs confirm all three C probes compiled with `clang -Wall -Wextra -Werror`, synthetic parser fixtures passed, Rust tests were 121 passed / 0 failed / 1 ignored, and the nested APFS fixture was detached. Contract Validation is not associated/confirmed for this exact head.

A subsequent scoped review of the current C path-API diagnostic found two diagnostic-quality issues in `print_path_api_flags()`: when `getattrlistat` returns a valid buffer whose returned bitmap omits `ATTR_CMN_FLAGS`, the function logs `NOT_RETURNED` and returns before collecting the independent `fgetattrlist` observation; and six path-API output format strings contain a doubled backslash before `n`, printing literal `\\n` rather than line breaks. The separate APFS volume identity probe was inspected without an additional finding. Posted PR #176 comment #7299079873. No code fix or test execution is claimed for these new findings. They affect diagnostic evidence completeness/readability, not production authorization.

Issue #74's `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy, same-volume nested-firmlink evidence gap, and independent native security review remain unresolved. This scoped implementation-author review is not independent security approval.


## C path-API diagnostic review fixes — 2026-12-01

The two diagnostic-quality findings from scoped review comment #7299079873 were implemented on PR #176. Commit f1139bcfad67dd920307348d45ec8f237d2000aa changes print_path_api_flags() so a valid getattrlistat response omitting ATTR_CMN_FLAGS is reported but does not suppress the independent fgetattrlist observation; malformed responses still return early. It also corrects six doubled newline escapes. Commit 36bbc51c4c6934438c18e5400d265857efc5182e adds a regression for continuation behavior on omitted/present/malformed status values.

The exact source and test were re-fetched at head 36bbc51 and inspected; the changes are present and no doubled newline escapes remain in the path probe. Exact-head TypeScript CI #46564420565 and Rust Core Tests #46564420777 are queued, so validation remains pending. These changes improve diagnostic completeness/readability only and do not change production authorization semantics. Issue #74, same-volume nested-firmlink evidence, independent native review and Contract Validation remain unresolved/not confirmed.


## C path-API diagnostic fix CI progress — 2026-12-01

Exact-head TypeScript CI #46564420565 passed on Node 20 and Node 22: both logs show 3 suites / 34 tests passed, including the sidecar-client tests, with compile and lint steps completed. Exact-head Rust Core Tests #46564420777 has passed Ubuntu and macOS; the macOS job compiled all three C probes with `clang -Wall -Wextra -Werror`, the synthetic harness printed the new descriptor-probe continuation PASS and all-fixtures-passed message, Rust tests reported 121 passed / 0 failed / 1 ignored, and APFS cleanup completed. Windows remained in progress at the latest poll. Full Rust matrix is not yet claimed; Contract Validation is not associated/confirmed.


## Exact-head diagnostic matrix complete and PR #173 test-evidence review — 2026-12-01

PR #176 head `36bbc51c4c6934438c18e5400d265857efc5182e` is now validated by exact-head TypeScript CI #46564420565 (Node 20 and 22; 3 suites / 34 tests each) and Rust Core Tests #46564420777 (Ubuntu, macOS and Windows). The Windows log confirms 121 passed / 0 failed / 1 ignored, the real secondary NTFS mountpoint test passed, and the VHDX was detached during cleanup. The macOS log confirms strict C compilation, the omitted-path-flags continuation regression and synthetic fixtures passed. Contract Validation is not associated/confirmed for this exact head. Existing non-fatal Windows compiler warnings remain.

A scoped review of PR #173 at exact head `262194542fba081285a1b2ffbdde209c14d2fd65` found that its host-map-driven nested System/Library test verifies the no-firmlink path and directly asserts `preflight_entry_path()` returns `FirmlinkBoundary`. However, it does not invoke the adapter's `capture()` path or instrument the later `openat`/content-read boundary, so the test name/description's “before open” claim is stronger than the actual evidence. Review comment #7299248300 requests an end-to-end capture-path assertion or narrower wording. This is a test-evidence gap, not a demonstrated production authorization defect.

This test remains cross-volume System/Data evidence only. It does not close the same-volume nested-firmlink gap, resolve issue #74's `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy, or constitute independent native security approval. The adapter remains unaccepted for production authorization until those gates and independent review are satisfied.


## PR #173 nested-firmlink test claim narrowed; capture sequence scoped review — 2026-12-01

Commit `9e36e45b46f4becf4e84fb18d3a465ce84a26257` renames the nested System/Library test to `preflight_rejects_os_provided_nested_system_library_firmlinks`. PR #173's summary/review wording now accurately states that the test checks the host-map-derived no-firmlink path and the direct `preflight_entry_path()` result of `FirmlinkBoundary`; it does not claim to prove that `capture()` never reaches a later open/read. Follow-up comment #7299325731 records the change. No production authorization code changed.

A subsequent scoped review of the production capture sequence checked `preflight_entry_path()`, `bulk_entry_path_no_firmlink()`, and `MacOsWorkspaceSnapshotAdapter::capture()`. Observed ordering is preflight before each handle-relative `openat`; opened intermediate directories and the final file are rechecked through descriptor-derived no-firmlink paths, component-aware containment and retained-root filesystem identity. The final file is checked for type, link count and size before bounded reading, then metadata is compared after reading. No new actionable defect was established in this scoped implementation-author pass. This is not independent security approval and does not close the known native evidence gaps.

Exact-head Rust Core Tests #46566005736 and Contract Validation #46566005741 for commit 9e36e45 are pending; no validation pass is claimed. Issue #74, same-volume nested-firmlink evidence and independent native security review remain acceptance blockers.


## PR #173 exact-head validation and PR #104 race/identity follow-up — 2026-12-01

PR #173 exact head `9e36e45b46f4becf4e84fb18d3a465ce84a26257` passed Rust Core Tests run #46566005736 on Ubuntu, macOS and Windows, and Contract Validation run #46566005741. Inspected logs show Ubuntu 120 passed / 0 failed / 2 ignored; Windows 121 passed / 0 failed / 1 ignored, including the secondary NTFS mountpoint test and VHDX cleanup; macOS capability handshake and nested APFS mount-boundary test passed with fixture cleanup. These checks validate the test branch head only. The renamed regression asserts direct `preflight_entry_path()` rejection for host-map-provided nested System/Library mappings; it does not instrument `capture()` or prove the absence of a later target open/read.

A further focused implementation-author review of PR #104 at `a52d5b64929c10c3596b45db38ca902ac8f88ecc` checked per-scan directory file descriptions, preflight-before-open ordering, handle-relative opens, post-open descriptor-path equality, component-aware root containment, retained root device/filesystem identity, final file type/link-count/size checks before bounded reads, and before/after metadata comparison. No new actionable defect was established in this pass. Review comment [#7299409834](https://github.com/Veeresh-11/Loco-Agent/pull/104#issuecomment-7299409834) records the scope. This remains implementation-author review, not independent security approval.

Review and validation do not resolve the missing same-volume nested-firmlink adversarial fixture or issue #74's documented published `SF_FIRMLINK` versus hosted `SF_NOUNLINK` discrepancy. Do not interpret `SF_NOUNLINK` or `sunlnk` as a firmlink signal or authorization. Keep the adapter unaccepted for production confinement, privileged writes and command execution disabled, and PRs draft/open pending authoritative native evidence and independent security review.
