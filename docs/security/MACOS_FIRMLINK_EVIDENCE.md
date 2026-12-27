# macOS firmlink native evidence reconciliation

**Status:** investigation only; no production authorization guarantee is added by this document.

## Documented API contract

The public XNU `getattrlistbulk(2)` manual says:

- the call returns attributes for directory entries;
- a firmlink directory entry has `SF_FIRMLINK` in `ATTR_CMN_FLAGS`; and
- the attributes returned for that entry describe the firmlink, not its target.

Source: [Apple XNU getattrlistbulk(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2).

Apple's `FileFlags.firmlink` documentation identifies the corresponding C constant as `SF_FIRMLINK`: [Apple Developer Documentation](https://developer.apple.com/documentation/system/fileflags/firmlink).

## What the hosted runner has actually shown

The issue #74 investigation records exact-head runs on macOS 26.7.2 (build 25G332, arm64). For the known root mappings `/Users`, `/Applications`, and `/Library`, the BSD metadata surfaces returned `0x00100000` (`SF_NOUNLINK`), not `0x00800000` (`SF_FIRMLINK`). The diagnostic compared bulk attributes, `getattrlistat`, `fgetattrlist`, no-follow/follow `fstatat`, and `fstat` on opened handles. The recorded probe also reported the returned attribute bitset and raw record bytes, so the recorded result was not explained by the flag bit being omitted from the returned set.

Sources and exact runner records:
- [Issue #74 native investigation](https://github.com/Veeresh-11/Loco-Agent/issues/74)
- [PR #100 BSD stat diagnostic](https://github.com/Veeresh-11/Loco-Agent/pull/100)
- [Run 45334961812](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45334961812)

The separate `ATTR_CMNEXT_NOFIRMLINKPATH` experiment recorded these bulk results on the same hosted macOS image:

| Entry | `ATTR_CMN_FLAGS` | no-firmlink path |
|---|---:|---|
| `Users` | `0x00100000` | `/System/Volumes/Data/Users` |
| `Applications` | `0x00100000` | `/System/Volumes/Data/Applications` |
| `Library` | `0x00100000` | `/System/Volumes/Data/Library` |
| `private` | `0x00108000` | `/System/Volumes/Data/private` |
| `System` | `0x00080000` | `/System` |
| `usr` | `0x00088000` | `/usr` |

Source: [Issue #74 bulk extended-path result](https://github.com/Veeresh-11/Loco-Agent/issues/74#issuecomment-7124124696).

These observations distinguish the mapped entries from the ordinary controls by their no-firmlink path values, but they do not explain why `SF_FIRMLINK` is absent or prove the complete kernel traversal/race property required for a general authorization guarantee.

## Fixture limitation

Apple's Filesystems lab answer states that firmlinks cannot be created by end users and are currently reserved to the system. A user-created APFS image or an ordinary symlink is therefore not a valid substitute for an OS-provided firmlink fixture.

Source: [Apple Developer Forums — Filesystems lab Q&A](https://developer.apple.com/forums/thread/117521).

Apple's WWDC19 explanation describes firmlinks as one-to-one mappings used to connect the system and data volumes, and says they cannot cross a volume-group boundary: [What's New in Apple File Systems](https://developer.apple.com/videos/play/wwdc2019/710/).

## Probe and CI changes in this PR

The native C probe now requests `ATTR_CMNEXT_NOFIRMLINKPATH` through the extended common-attribute mode of `getattrlistbulk`, reports both the raw common flags and returned no-firmlink path, and includes `/private` and ordinary `/System` and `/usr` controls. It remains diagnostic: it does not turn `SF_NOUNLINK`, a path string, or any other marker into `SF_FIRMLINK`.

The Rust Core Tests workflow now triggers when `scripts/macos-*.c` changes. Previously the workflow's path filters omitted the probe directory, so a probe-only edit could fail to schedule the native macOS job.

## Acceptance decision

- Do not infer `SF_FIRMLINK` from `SF_NOUNLINK`, `sunlnk`, or a path difference.
- Do not create a fake firmlink fixture or treat a user-created APFS image as equivalent.
- Keep issue #74 open until the documented flag discrepancy is explained by authoritative Apple guidance or a supported OS-provided fixture is available.
- Keep the workspace-read capability unsupported/unverified for the unresolved property. Preserve existing fail-closed behavior and the separately tested distinct-volume boundary.
- Require independent security review before merging the workspace-read stack.


## Review follow-up — 2026-11-27

A scoped review of the complete PR #106 patch found that the diagnostic C record parser checked that the no-firmlink path payload was inside the record and NUL-terminated, but did not require its start to follow the attrreference_t itself. It also did not require an absolute path or prevent the name payload from overlapping the path payload. These checks matter even in a diagnostic probe: malformed offsets could otherwise be interpreted as plausible path evidence.

The probe is hardened in commit `fbf79969c4a2ad73eef9fbc371e6602d70534d4e`:

- require the name payload to start after the name reference and the subsequent fixed fields;
- require the no-firmlink path payload to start after its own reference;
- require an absolute, exactly NUL-terminated path with no embedded NUL;
- reject overlap between the name and no-firmlink path payloads.

This changes only diagnostic record validation; it does not alter adapter authorization or reinterpret any filesystem flag. Exact-head CI for the new commit must complete before the probe change is considered validated. The previous run #45344892209 applies to the earlier head only.


### CI finding and correction

The first exact-head run after the parser hardening exposed a compile error in the diagnostic C probe: the name-range variables were scoped inside the optional name-attribute block but referenced later during the path-overlap check. The macOS job failed at the clang compile step before running the native probe. Corrected in code commit `e4fa7d51a0ab56040d7caa3d13fd4afe3820d306` by retaining the name start/length in the enclosing record scope and applying the absolute-path check. The failed run is [#45984098897](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45984098897); its failure is a real compile regression in the review fix, not a runner issue. A new exact-head run is required.


## Diagnostic parser follow-up — 2026-11-27

A subsequent source review found that the name payload lower bound reserved the flags word and extended-path reference unconditionally, although the parser has branches for records where those attributes are omitted. It also accepted an embedded NUL before the final name terminator. Both conditions are now handled in commit `b9361b2e1c4303e6b9f8bf9edfac98e4dca0776f`: the fixed-field reservation follows the returned-attribute bitmap, and the name must be exactly NUL terminated. This is parser robustness only; it does not change the diagnostic meaning of flags or paths. Exact-head CI is pending.


## Exact-head CI and dependency refresh — 2026-11-27

PR #106 updated head `ba088e03e610e5c835f6b131b90a22ac75334877` passed Rust Core Tests run [#45997726375](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45997726375) on Ubuntu, Windows and macOS. The parser robustness fixes are validated by that matrix; the flag semantics discrepancy remains unresolved.

PR #107 has been reconciled onto the validated #106 head in merge commit `e013d8e0fa5be7e14e0a4ed38a50bfe5cdeda5bb`. Exact-head Contract Validation [#45998186236](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45998186236) was in progress and Rust Core Tests [#45998186291](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45998186291) queued at the last poll. These workflows must complete on the reconciled commit before #107 is considered CI-green.


## Returned-flags diagnostic correction — 2026-12-01

Follow-up to the PR #106 review finding: commit `309f46b1551695e2b5b056f26e688818d22e885e` adds `read_returned_flags` and uses it for both `getattrlistat` and `fgetattrlist` results. The helper validates the returned record length and checks `ATTR_CMN_FLAGS` in the returned bitmap before reading the subsequent flags word. If the bit is absent, the probe emits `flags=NOT_RETURNED`; malformed or truncated results are rejected.

Synthetic fixtures now cover (1) a present flags bit and correct extraction, (2) an omitted bit with a sentinel value proving the following bytes are not read as flags, and (3) a truncated flags field. Exact-head Rust Core Tests [#46560033604](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560033604) was queued/in progress when recorded; this correction is not considered CI-validated until the full matrix and macOS fixture log complete. Diagnostic-only; no authorization behavior changes. Issue #74's native signal discrepancy remains unresolved.


## Returned-flags fixture compile correction — 2026-12-01

The first exact-head run after adding the regression helper, [#46560033604](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560033604), failed at strict C compilation of `macos-firmlink-record-probe-tests.c`: the test invocation contained a literal escaped newline. The diagnostic probe compiled and executed, but the synthetic harness did not compile or run. Corrected the test entrypoint in commit `a75d3f53b9d580ccebc9ea8528915fcf0f6b573b`. New exact-head CI is pending; no fixture pass is claimed until the corrected harness is executed on macOS.


## PR #176 follow-up review — 2026-12-04

At exact head `36bbc51c4c6934438c18e5400d265857efc5182e`, two diagnostic/validation findings remain open:

1. The TypeScript parent-side `isValidId()` still uses `/^[A-Za-z0-9._:-]+$/`. JavaScript's end anchor can match before a final line terminator, so trailing LF, CR, U+2028 or U+2029 can pass the parent check even though the Rust byte/ASCII validator rejects them. Add exact ASCII validation and shared parent/Rust regression vectors for all four terminators.
2. `print_path_api_flags()` still returns immediately when `getattrlistat()` itself fails, suppressing the independent `openat()` + `fgetattrlist()` observation. The current synthetic test checks only the returned-flags status helper; it does not exercise a syscall-error branch or prove the descriptor query is attempted. Preserve the path API error as evidence and continue to the descriptor query when the path can still be opened. Keep malformed returned-buffer data as a separate early-return condition and test all three outcomes.

Exact-head TypeScript CI [#46564420565](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46564420565) passed Node 20/22 (3 suites, 34 tests each). Rust Core Tests [#46564420777](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46564420777) passed Ubuntu, macOS and Windows; the macOS job compiled and ran the synthetic fixture harness and completed APFS fixture cleanup. No Contract Validation run is associated/confirmed for this exact head. The passing tests do not cover the two findings.

Review details are recorded in [PR #176 comment #7415459064](https://github.com/Veeresh-11/Loco-Agent/pull/176#issuecomment-7415459064). Keep PR #176 draft/open until both issues are corrected and exact-head CI is rerun. These are diagnostic/validation findings, not evidence that the native production authorization boundary has been independently accepted. Issue #74 and the separate approval-store post-lock freshness gate remain open.


## Current-head review — PR #174–#176 diagnostic parser chain (2026-12-05)

### PR #174 request/parser mismatch — branch-local finding

At PR #174 exact head `8efafe468260b6a9edfa54132a2225b117cd3c57`, the parser requires the returned `forkattr` bitmap to include `ATTR_CMNEXT_NOFIRMLINKPATH`, but the live `getattrlistbulk` request in that branch sets only `commonattr` and does not set `attrs.forkattr`. The diagnostic therefore does not request the path attribute that its parser requires. No exact-head CI run was found for this SHA. PR #175's descendant code explicitly sets `attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH` and calls `getattrlistbulk(..., FSOPT_ATTR_CMN_EXTENDED)`; the correction applies to that descendant, not retroactively to #174's own head. Keep #174 unaccepted/superseded; do not port its request as-is.

### PR #175 request/parser parity

At exact head `53d9285c7b1410431c095b786f9e1434473ef6c9`, the bulk request sets the required fork attribute and uses extended common-attribute mode, matching the parser's required returned bitmap. Checked record parsing includes overflow-safe addition, reference/payload bounds, alignment, required attributes, per-entry error handling, exact terminators, absolute path validation, overlap rejection and bounded cursor advancement. Rust Core Tests #46455375665 passed Ubuntu, macOS and Windows. This validates the Rust matrix but does not establish a native runtime execution of the standalone probe or independent security approval. A prior scoped review also records the remaining descriptor-query suppression on path API syscall failure in descendant #176.

### PR #176 current-head findings

Reviewed exact head `43402287a16e6aaa5b7f0d16db91962266c2cea7` on `test/macos-diagnostic-c-record-fixtures`, based on `fix/macos-diagnostic-probe-record-bounds-v2` head `53d9285c7b1410431c095b786f9e1434473ef6c9`.

Two findings remain open:

1. The parent-side TypeScript `isValidId()` still uses `/^[A-Za-z0-9._:-]+$/`. JavaScript's `$` can match before a final line terminator, so trailing LF, CR, U+2028 or U+2029 may pass this check although Rust's byte/ASCII validator rejects them. Add exact ASCII validation and parity tests. PR #177 adds proposal-ID correlation and recursive duplicate-key rejection, but its current diff still uses the same validator and does not resolve this specific edge case.
2. `print_path_api_flags()` logs a `getattrlistat()` syscall error and returns before attempting the independent `openat()` + `fgetattrlist()` observation. Preserve the error and continue to the descriptor query when possible; distinguish syscall failure, omitted attribute and malformed returned buffer in tests.

Exact-head Rust Core Tests #47361973514 and TypeScript CI #47361973475 passed on current #176 head. These tests do not cover the two findings; no Contract Validation run is confirmed for this head. No formal review submissions or inline review threads are present. Review comment [#7431743265](https://github.com/Veeresh-11/Loco-Agent/pull/176#issuecomment-7431743265) records the scoped review.

**Disposition:** #176 is scoped-reviewed-with-findings, not accepted. Keep it draft/open until both issues are corrected and exact-head validation is rerun. The probe remains diagnostic-only. Issue #74, same-volume firmlink evidence and independent native security review remain open.


## PR #176 remediation follow-up — 2026-12-05

At code head `4b360a3b24d866bea06230679e1a011d809206ea`, both findings from the 2026-12-05 scoped review have been addressed in the branch:

1. Parent-side proposal ID validation now iterates every UTF-16 code unit and accepts only the permitted ASCII letters, digits, period, underscore, colon and hyphen, with the existing 1–128 length bound. It no longer relies on JavaScript's `$` end-anchor semantics. Table-driven tests cover trailing LF, CR, U+2028 and U+2029 and valid short/maximum-length IDs.
2. The diagnostic path-API continuation policy now treats a `getattrlistat()` syscall error as recorded evidence and continues to the independent `openat()` + `fgetattrlist()` observation. A malformed successful result remains an early return; omitted attributes and syscall errors continue. The synthetic policy test covers syscall error, omitted attribute, present attribute and malformed result.

The updated C source and tests were re-fetched and checked for the new helper signature, continuation branch and test cases. Exact-head TypeScript CI, Rust Core Tests and Contract Validation have not yet appeared for this commit. These fixes are therefore **implemented but not yet CI-validated**. Re-run all relevant workflows and inspect the macOS strict C compile, synthetic fixtures, native probe and cleanup before marking complete. PR #176 remains draft/open. This does not resolve issue #74, prove general firmlink confinement, or replace independent native security review.


## PR #176 exact-head CI completion — 2026-12-05

The fake-child proposal-ID test fixture was corrected at code head `ec5eebaf6bb6ebed830c18555f0a9db519d8ffe4`: by default it now echoes the submitted proposal ID, while the mismatch test retains an explicit override. This resolves the test-only cause of the prior Node 20/22 failure; no production validator change was required for that failure.

Exact-head validation now passes:
- TypeScript CI #47478343873 — Node 20 and Node 22 passed.
- Rust Core Tests #47478343939 — Ubuntu, macOS and Windows passed.
- macOS job #145543041787 compiled the native C probe and synthetic fixture harness with `clang -Wall -Wextra -Werror`. The path/descriptor continuation policy tests passed, all synthetic bulk-record fixtures passed, the native metadata probe succeeded, the nested APFS fixture and boundary test succeeded, and fixture cleanup succeeded. Rust macOS core tests reported 121 passed, 0 failed, 1 ignored.

No Contract Validation run is associated with this latest code head; that gate remains unconfirmed. The ignored Rust test is not counted as a pass; the workflow's real nested APFS mount-boundary step independently passed. PR #176 remains draft/open. The diagnostic is still not an authorization signal; issue #74 and independent native security review remain acceptance gates.


## Current-head scoped review — PR #176 macOS diagnostic parser fixtures (2026-12-05)

Reviewed PR #176 at exact head `45f94636aa586fbfed38f4664b9b860bcb06d626`; review comment #6201868146. No blocking defect was found in the scoped C parser/diagnostic remediation. Checked arithmetic, reference bounds/alignment, exact string termination, overlap, required returned attributes, per-entry errors, bulk cursor progression and returned-flags semantics are covered by the implementation and synthetic fixtures.

Exact-head Rust Core Tests [run #47478550038](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47478550038) passed Ubuntu, Windows and macOS; TypeScript CI [run #47478550073](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47478550073) passed Node 20/22. The macOS job compiled the C probe and synthetic harness with strict clang flags, ran all synthetic fixtures, executed the native metadata probe, and passed nested APFS fixture preparation, boundary verification and cleanup.

Residual test limitation: the path-API error continuation case tests the extracted decision helper, while the real native run observed successful path API calls; no injected syscall failure proves the descriptor query executes after a real path-API error. This is diagnostic-only evidence and does not establish firmlink confinement or authorization. Issue #74 and independent native security review remain unresolved.



## Current-head review refresh — PR #176 synthetic macOS diagnostic parser fixtures (2026-12-05)

Reviewed PR #176 at exact head 8d828b37d1c951611276fdd1e7d7d6385c141c20; review comment #6202135789. Exact-head Rust Core Tests #47501765259 passed Ubuntu/macOS/Windows; TypeScript CI #47501765254 passed Node 20/22. The macOS job compiled the C probe and synthetic harness with strict clang flags, ran all fixtures successfully, executed the native metadata probe, prepared the nested APFS image, explicitly ran the real ignored nested-mount boundary test successfully, and detached/cleaned the fixture.

The harness covers optional/missing returned attributes, per-entry errors, malformed/truncated records, signed/extreme offsets, alignment, payload bounds/overlap, NUL termination, relative paths and bulk cursor progression. The path diagnostic now continues to the descriptor query after syscall error or omitted flags. Residual limitation: syscall-error continuation is tested through the extracted policy helper, not by injecting a real getattrlistat() failure in the native run. Contract Validation was not triggered because no contract/core Rust files changed. The live parent is d7f20b071b55ef70ee2dd1984aecf27e35246554; PR #176 is 27 ahead / 2 behind, diverged at old base 53d9285c7b1410431c095b786f9e1434473ef6c9; GitHub reports mergeable=false. Keep draft/open pending ancestry reconciliation, issue #74 and independent native security approval.


## Current-head review — PR #176 synthetic parser fixtures and PR #174 superseded request recheck — 2026-12-12

### PR #176 — current head `e2c45cacebe44dc0537186aa281aeb4dd643d2e9`

- Reviewed all six changed paths: the C diagnostic parser, 470-line synthetic fixture harness, Rust Core Tests workflow invocation, TypeScript sidecar client and tests, and this evidence document. Current blobs: parser `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`, fixtures `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`, workflow `3d4def04b73176593fe191e3ee748119a91146fb`.
- The previously reported 8-byte framing defect is fixed in current source: `bulk_record_boundary_valid()` requires 8-byte-aligned record starts and 8-byte-aligned non-final record lengths; the final record may omit trailing padding. `dump_bulk_records()` checks the predicate before parsing. Normal synthetic records are padded to 8 bytes; a separate final-record fixture tests the unpadded exception.
- The fixture suite covers valid records with/without optional per-entry error, truncated/mismatched lengths, missing attributes, nonzero entry errors, negative/extreme offsets, unaligned payloads, oversized lengths, fixed-field and payload overlap, embedded/missing NUL, relative paths, concatenated records, invalid non-final framing, too many records, zero count, short header and out-of-buffer record length. Predicate tests include an unaligned record start.
- Rechecked checked-size arithmetic, returned attribute masks, fixed-field order, attrreference bounds/alignment, payload separation, exact NUL termination, absolute no-firmlink path, per-entry error handling, bulk cursor progression and returned-flags present/omitted/truncated behavior. No new direct out-of-bounds read or field-offset defect was confirmed.
- TypeScript proposal ID validation uses a 1–128 length bound and explicit ASCII code-unit allowlist; the submitted ID is captured before transport and the returned decision must match. Tests cover LF, CR, U+2028, U+2029, valid boundaries and mismatched child response.
- Residual test limitation: path-API error continuation is tested via the extracted policy helper; the native run does not inject a real `getattrlistat()` syscall failure and observe the descriptor query. Do not describe this as production firmlink authorization.
- Exact current head `e2c45cacebe44dc0537186aa281aeb4dd643d2e9`: Rust Core Tests pull_request = 0, push = 0, workflow_dispatch = 0; no exact-head TypeScript/Rust workflow result was returned. The PR body’s `c9208be...` and prior successful runs refer to different SHAs. Contract Validation is not evidenced. **Exact-head CI UNVERIFIED**; workflow source wiring alone is not runtime validation.
- Formal review submissions are author-associated COMMENTED reviews only. Framing threads #4871747504 and #4871747528 remain marked unresolved; the source correction is now present, so thread disposition should be updated after confirming this head. No independent macOS-native approval.
- Live PR #175 base head `8e27b53a034ff23e897b294ff888eef5a9330894`; compare #175 -> #176 is 33 ahead / 3 behind, diverged at `53d9285c7b1410431c095b786f9e1434473ef6c9`; GitHub reports non-mergeable. Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation remains required.
- PR review comment: https://github.com/Veeresh-11/Loco-Agent/pull/176#issuecomment-7650480114.

### PR #174 — current-head recheck

- Current head `14471ad8bdf5b0b4c84c6134398d621bb1e9fb08` is documentation-only; C source blob remains `0b83c6f882b5884ecd8daf95390d0cce27c34c34`.
- Blocking request/parser mismatch persists: parser requires returned `ATTR_CMNEXT_NOFIRMLINKPATH`, but `main()` leaves `attrs.forkattr` zero and calls `getattrlistbulk(..., 0)` instead of `FSOPT_ATTR_CMN_EXTENDED`. PR #175 adds the missing request fields/options; PR #176 carries later synthetic parser/framing fixes. Descendant corrections do not retroactively repair #174.
- Exact-head Rust Core Tests pull_request/push = 0. Live declared base `test/macos-nested-system-data-mappings` at `a464b84c21fba92fe4707281848392a4416ea105`; compare #174 is 3 ahead / 4 behind, diverged at `262194542fba081285a1b2ffbdde209c14d2fd65`; GitHub reports non-mergeable.
- PR comment: https://github.com/Veeresh-11/Loco-Agent/pull/174#issuecomment-7650489508.
- Disposition: #174 remains unaccepted/superseded by #175; retain until secondary unique-diff/ancestry audit confirms all unique changes are preserved. Do not merge or delete.


## PR #173 current-head scoped review refresh — 2026-12-12

- Reviewed live PR #173 head `a464b84c21fba92fe4707281848392a4416ea105`, its complete two-path diff and review history. The source delta is only the macOS test `preflight_rejects_os_provided_nested_system_library_firmlinks`; no production adapter code changes.
- The test reads `/usr/share/firmlinks`, selects `/System/Library/` mappings, opens each source parent, obtains the physical no-firmlink path through `bulk_entry_path_no_firmlink`, compares it with `/System/Volumes/Data/<target>`, and requires `preflight_entry_path()` to return `FirmlinkBoundary`. It fails if no matching mapping is exercised.
- Evidence boundary is correctly limited to preflight rejection. The test does not call `MacOsWorkspaceSnapshotAdapter::capture()` through the later open/read, instrument `openat`, or prove no target bytes are read. It does not cover same-volume firmlinks or every firmlink class. No new blocking defect found in the scoped test-only diff.
- Exact docs-inclusive head `a464b84...`: Rust Core Tests pull_request/push = 0. Historical Rust #46566005736 and Contract Validation #46566005741 apply to earlier source head `9e36e45...`; current docs head has no fresh run. Do not describe those as exact-current-head runs.
- Live parent `feat/macos-bulk-firmlink-preflight` is `5f782bd942afd182fc13eb9f810008c366b72b62`; compare #173 -> live parent: 7 ahead / 9 behind, diverged at `a52d5b64929c10c3596b45db38ca902ac8f88ecc`; GitHub reports non-mergeable. Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation remains required.
- Formal reviews are author-associated COMMENTED reviews; inline threads = 0; independent native security approval absent. F-10 same-volume rename-out and issue #74 remain separate acceptance blockers.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/173#issuecomment-7650501518.
- Disposition: keep PR #173 open/draft. Do not claim end-to-end no-open/no-read proof; require ancestry/resolved-tree reconciliation and independent macOS-native security review before integration.


## PR #176 current-head review — synthetic diagnostic parser fixtures — 2026-12-14

- Re-reviewed PR #176 at live PR metadata head `6887f6e10e00e3f7dce3bb42b0b1655473b08b43`; inspected the six changed paths, full C parser, synthetic fixture harness, workflow invocation, evidence updates and TypeScript proposal-ID binding changes.
- Parser review confirmed checked size arithmetic, record and attrreference bounds, returned-attribute gating, optional per-entry error handling, 4-byte attrreference/payload alignment, signed offset validation, payload bounds/overlap checks, exact NUL termination, absolute no-firmlink path validation and checked bulk cursor advancement.
- The 8-byte outer bulk-record framing correction is present: each cursor must be 8-byte aligned; non-final record lengths must be 8-byte aligned; an unpadded final record is allowed. Fixtures include valid concatenated records, valid unpadded final record, malformed non-final length and unaligned cursor predicate cases.
- Synthetic fixtures cover valid records with/without optional ATTR_CMN_ERROR, missing attributes, nonzero entry errors, malformed/truncated references, negative/extreme offsets, oversized payloads, fixed-field and payload overlap, embedded/missing NULs, relative paths, count/header/buffer boundary cases and returned ATTR_CMN_FLAGS present/omitted/truncated.
- TypeScript proposal-ID validation uses explicit ASCII code-unit checks and binds the response ID to the submitted ID. LF/CR/U+2028/U+2029 and mismatch regressions are present.
- No new direct parser memory-safety or field-offset defect was confirmed. The path-API syscall-error continuation test exercises an extracted policy helper; it does not inject a real getattrlistat() failure and observe fgetattrlist(). Keep this as a diagnostic test-coverage limitation.
- Exact current PR metadata head `6887f6e10e00e3f7dce3bb42b0b1655473b08b43`: Rust Core Tests pull_request/push lookups returned zero runs. Earlier CI recorded for `e2c45cacebe44dc0537186aa281aeb4dd643d2e9` is a different SHA and cannot validate this head. Exact-head Rust/TypeScript CI is **UNVERIFIED**; no Contract Validation evidence is present for this head.
- Compare against declared PR #175 base: 35 ahead / 3 behind, diverged at `53d9285c7b1410431c095b786f9e1434473ef6c9`; GitHub reports non-mergeable. Git-enabled ordered-parent, unique-commit and full resolved-tree reconciliation is required before integration.
- Both original 8-byte framing review threads were resolved on 2026-12-12 after verifying the predicate and fixture cases. Formal reviews remain author-associated COMMENTED reviews only; independent macOS-native security approval is absent.
- Scoped review submitted at [review #6329596763](https://github.com/Veeresh-11/Loco-Agent/pull/176#pullrequestreview-6329596763).
- **Disposition:** keep PR #176 open/draft and diagnostic/test-only. This does not resolve issue #74 or establish a production firmlink authorization signal or general containment guarantee. Require exact-head Rust/TypeScript CI, Git-enabled ancestry/resolved-tree reconciliation, and independent macOS-native review. No merge/rebase/retarget/force-update/branch deletion.


## Current-head review refresh — PR #176 synthetic diagnostic parser fixtures — 2026-12-15

- Re-fetched PR #176 at live head `0bcd3c7961eb44ab4c5e2d5bcbcdf69736d2e72f`. The head commit is documentation-only; source blobs are unchanged: C parser `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`, synthetic fixture harness `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`, Rust Core Tests workflow `3d4def04b73176593fe191e3ee748119a91146fb`.
- Re-reviewed the changed C parser and 470-line harness. The implementation checks 8-byte outer record starts and non-final lengths, bounds each record to the remaining buffer, uses checked cursor arithmetic, validates returned attributes and optional entry errors, validates signed attrreference offsets/alignment/bounds, rejects fixed-field and payload overlap, enforces exact NUL termination and absolute no-firmlink paths, and advances only by validated record lengths. Fixtures include an unpadded final record exception, malformed non-final framing, and unaligned cursor coverage.
- Re-reviewed the TypeScript proposal-ID change: explicit ASCII code-unit validation is used before sending, and returned decision proposalId is compared with the captured submitted ID. LF, CR, U+2028/U+2029, mismatch and boundary cases are represented in tests.
- No new direct parser memory-safety or field-offset defect was confirmed in the scoped current source. Residual diagnostic test limitation remains: syscall-error continuation uses an extracted policy helper; the suite does not inject a real `getattrlistat()` failure and observe `fgetattrlist()`.
- Exact-head Actions queries for the live SHA returned no `pull_request` or `push` runs and combined status returned no contexts. The previous successful Rust run `#47501765259` and TypeScript run `#47501765254` are for older SHA `8d828b37...`, not this current head. **Exact-head CI is UNVERIFIED**. Contract Validation is not evidenced at this head.
- Compared the current head with declared base `53d9285c7b1410431c095b786f9e1434473ef6c9`: GitHub reports 36 ahead / 0 behind with merge base equal to base. This is not a Git-enabled ordered-parent/unique-commit/resolved-tree proof; PR metadata remains non-mergeable. No independent macOS-native review exists; formal review entries are author-associated COMMENTs only.
- Existing 8-byte framing review threads are resolved; this refresh does not treat the author's earlier resolution/review as independent approval.
- **Disposition:** scoped first-pass source review current; keep PR #176 open/draft and diagnostic-only. Issue #74, exact-head CI, ancestry/resolved-tree reconciliation and independent macOS-native security review remain open. No merge/rebase/retarget/force-update/branch deletion.



## PR #175 → #176 dependency reconciliation — GitHub-side review — 2026-12-15

- Refreshed PR #175: current head `553a3acb54ad9f42b403916dcb5a298f1beaf2e6`, declared base `c3f35dae2c628ff795869f7c62f26fb38913de2f`, open/draft/non-mergeable. Its current parser blob is `1a90803f6a5a0b4df6441f347d59a7c6bfa6a649`; evidence document blob is `271137c666572bb4aa3c660dffb6a58a9d22cd57`.
- Refreshed PR #176: current head `49f3d541b5975c826603b1a8ce6d64e31ee6c935`, declared base `53d9285c7b1410431c095b786f9e1434473ef6c9`, open/draft/non-mergeable. Its current parser blob is `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`; evidence document blob is `2b6def140620eb244536e400b4507eeb9acf0735`.
- GitHub compare #175 head → #176 head reports **37 ahead / 4 behind**, with merge base `53d9285c7b1410431c095b786f9e1434473ef6c9`. PR #176's declared base is exactly that merge-base/code-head SHA. This is consistent with #176 building from the #175 code head while not carrying the four commits added to the #175 branch after that code head; the #175 latest head commit is documentation-only, but the connector does not expose the complete ordered commit list for independently classifying every one of the four commits.
- The current parser blobs differ. The #176 parser contains the extracted `dump_bulk_records()` flow, 8-byte outer record boundary predicate, checked cursor handling and corresponding synthetic test harness; the #175 parser blob does not contain the 8-byte outer framing predicate or this harness. Thus #176 contains meaningful later parser/test corrections beyond the reviewed #175 source. Do not merge #175 separately or infer its entire branch history is preserved solely from aggregate compare counters.
- #175 → #176 compare lists the workflow, evidence doc, synthetic C tests, parser, and TypeScript sidecar/test paths as changed. #176's evidence document has a larger independent history than #175's current evidence document, but a Git tree diff/commit walk is still needed to prove whether every unique #175 documentation change is retained or superseded.
- PR #175 -> declared base compare: 5 ahead / 0 behind, merge base equal to base. PR #176 -> declared base compare: 37 ahead / 0 behind, merge base equal to base. These compare results establish GitHub's merge-base and aggregate reachability view, not ordered-parent review, commit uniqueness, conflict-free resolved tree or final merge equivalence.
- PR #106 -> #107 historical comparison: 16 ahead / 0 behind, merge base equal to the supplied #106 code head; only `core/loco-core/src/macos_snapshot_adapter.rs` appears in the comparison file summary. This does not replace a current Git-enabled audit of the full #106/#107/#175/#176 chain.
- Review history refresh: PR #175 has five author-associated COMMENTED reviews and no inline threads; PR #176 has four author-associated COMMENTED reviews and two inline thread records. Neither PR has independent macOS-native security approval. Both remain open/draft/non-mergeable; no merge, rebase, retarget, force update or branch deletion performed.
- **Disposition:** GitHub-side dependency review is partial. Treat #176 as the later parser/test candidate and #175 as a predecessor whose post-code documentation commits still require unique-diff disposition. Do not integrate either PR until a Git-enabled checkout verifies ordered parents, all unique commits, and the complete resolved tree across #106/#107/#175/#176. Exact-head CI and independent native security review remain separate blockers.


## PR #176 current-head review refresh — 2026-12-15

- Re-fetched PR #176 at current docs-inclusive head `8df06baccfd1f7b4c244a971735d67305c5014ea`, declared base `53d9285c7b1410431c095b786f9e1434473ef6c9`. Current blobs: C probe `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`, C synthetic harness `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`, TypeScript sidecar client/tests and Rust Core Tests workflow re-fetched at this branch head.
- Re-reviewed all six changed paths. The C parser uses checked addition for record/reference arithmetic; enforces 8-byte outer framing (aligned record starts and non-final lengths, unpadded final exception); validates required returned attributes, optional entry error, reference/payload bounds and alignment, fixed-field ordering, payload non-overlap, exact NUL termination and absolute no-dot/no-parent paths. The harness pads ordinary records, exercises the final unpadded exception, malformed non-final framing, out-of-buffer/short records, optional error fields, bad offsets, overlap and terminators.
- Returned `ATTR_CMN_FLAGS` is read only when the returned bitmap contains it; omitted and truncated values remain distinct. The path API diagnostic preserves syscall errors and invokes the descriptor-query callback after syscall error or omitted flags, while malformed successful responses stop the sample. The current harness now tests the actual callback invocation with an opened directory and stubbed `fgetattrlist`, not only the decision predicate.
- Parent TypeScript validation uses explicit ASCII code-unit checks with 1–128 length bounds; it rejects LF, CR, U+2028 and U+2029. The submitted proposal ID is captured before transport and the returned decision ID must match it; synthetic child tests cover mismatch and accepted/rejected ID cases.
- No new direct parser memory-safety, framing, field-offset or proposal-ID validation defect was confirmed in this scoped review. Residual limitation: the descriptor continuation harness injects the path syscall result into the extracted control seam; it does not force a real macOS `getattrlistat()` failure in the native environment. Treat this as diagnostic test coverage, not a firmlink authorization proof.
- Exact-current-head Rust Core Tests lookup for `8df06b...` returned zero runs; no exact-head push run was found. **Exact-head Rust/TypeScript CI is UNVERIFIED.** Prior successful runs on `8d828b...` or earlier commits do not validate this moved head. No Contract Validation run is evidenced for this C/TypeScript-only diff.
- PR #176 has author-associated COMMENTED review submissions only; no independent macOS-native review. The two historical 8-byte framing threads are resolved on current head (one marked outdated). No additional thread action was needed.
- Declared base branch `fix/macos-diagnostic-probe-record-bounds-v2` has advanced to `553a3acb54ad9f42b403916dcb5a298f1beaf2e6`. Compare is 38 ahead / 4 behind, diverged at original base `53d9285...`; GitHub reports PR non-mergeable. Require Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation before integration.
- Issue #74 remains open and the observed `SF_NOUNLINK` values / no-firmlink path results remain diagnostic only. They do not establish `SF_FIRMLINK` semantics or a general same-volume authorization boundary.

**Disposition:** scoped current-head review complete with no new confirmed defect; exact-head CI, ancestry/resolved-tree reconciliation, issue #74 and independent macOS-native security review remain blockers. Keep PR #176 open/draft; do not merge or close.


## PR #176 current-head source review and CI refresh — 2026-12-15

- Re-fetched live PR #176 head `8e451d7be104baa710d05aaa35755f8bcfd53796`. Current source blobs: C parser `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`; C synthetic harness `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`; TypeScript client `2601f02f41baa3804c95bf79369e839b5329bcd1`; TypeScript tests `1621c87cf819b02a552ee77eb43c31390bb60a95`.
- Re-reviewed all six PR paths. The parser's 8-byte outer framing predicate and final-record exception are present; checked record/reference arithmetic, returned bitmap, optional entry errors, signed/aligned references, bounds, non-overlap, exact NUL termination and absolute path checks remain present. Synthetic harness covers valid/invalid framing, optional/missing attributes, errors, truncation, malformed offsets, overlap and string termination.
- Returned-flags decoding checks the returned attribute bitmap before reading the flags field. The path API error/omitted-field path continues to descriptor-based `fgetattrlist`; malformed successful buffers stop. The harness exercises callback invocation with a real opened directory descriptor and a stubbed descriptor API.
- TypeScript proposal ID validation uses explicit ASCII code-unit checks and enforces the 1–128 character range; LF, CR, U+2028 and U+2029 are rejected. The response proposal ID is correlated with the originally submitted ID.
- No new direct parser memory-safety, framing, field-offset or proposal-ID validation defect was confirmed. Residual limitation: path syscall-error continuation is tested through the extracted control seam, not by injecting a real native `getattrlistat()` failure and observing `fgetattrlist`.
- Exact-head Rust Core Tests lookup for `8e451d7...` returned zero runs; exact-head Rust/TypeScript CI remains **UNVERIFIED**. Do not transfer earlier successful runs to this SHA. No Contract Validation evidence is required/claimed for this C/TypeScript diagnostic-only diff.
- PR #176 remains open/draft/non-mergeable. Compare #175 → #176 is 40/5 divergent; #106 base → #176 is 41/12 divergent. A Git-enabled ordered-parent, unique-commit and resolved-tree audit is required before integration.
- No independent macOS-native security approval is recorded. Issue #74 remains open; no firmlink authorization/containment conclusion is inferred.
- Disposition: scoped current-source review complete with no new confirmed defect; CI, ancestry, issue #74 and independent native review remain blockers. Keep #176 open/draft.


## Firmlink PR-chain validation and Git-object reconciliation — 2026-12-15

### Exact-head CI
- PR #106 current head `a6dd6b360b2fdcf20c4a167119086fb3bbad0c3f`: Rust Core Tests run [#49534383717](https://github.com/Veeresh-11/Loco-Agent/actions/runs/49534383717) completed successfully on exact head. Ubuntu, macOS and Windows jobs passed. macOS log confirms strict clang compilation of the C parser, fixture harness and APFS identity probe; native metadata probe; all focused framing/returned-flags/descriptor-continuation fixtures; Rust tests (130 passed, 0 failed, 1 ignored); and explicit execution/pass of the ignored nested-APFS boundary test. APFS fixture setup and detach steps completed successfully.
- PR #107 head `a27d312...`, #175 head `6c63e7d...`, and #176 head `d370a40...`: no exact-head Rust Core Tests run returned for pull_request, push or workflow_dispatch; commit statuses are pending with zero contexts. Exact-head CI remains UNVERIFIED for these three heads. No workflow-dispatch tool is exposed; no run was initiated.
- The #106 run does not validate other PR heads and does not resolve the SF_FIRMLINK/SF_NOUNLINK discrepancy.

### Git ancestry and resolved-tree evidence
- Current PR commit lists: #106 24 commits; #107 53; #175 7; #176 41.
- #106/#107 share seven commits through `c3f35dae...`, then diverge. #107 has two two-parent merge commits (`e013d8e...`, `3241f0b...`). Compare #106 → #107: 46 ahead / 12 behind, merge base `c3f35dae...`.
- #175 begins with `53d9285...` on the same ancestry; #176 begins with `0db2f999...` whose parent is `53d9285...`. #176 forked from #175's initial code commit, not its later docs-inclusive head. Compare #106 → #175: 7 ahead / 12 behind at `c3f35dae...`; #175 → #176: 41 ahead / 6 behind at `53d9285...`.
- Complete recursive tree reads (not truncated) show the Rust macOS adapter blob is identical on #106/#175/#176 (`26ef8f1...`) but distinct on #107 (`9a8cc4d...`). The four C parser blobs differ; #175 has no synthetic C harness; #106/#107/#176 have distinct harness blobs. #106/#107/#175 share sidecar TypeScript blobs; #176 contains distinct proposal-ID validation changes. #107/#176 share the Rust Core Tests workflow blob, while #106 and #175 differ.
- These observations are path-level tree evidence, not a full semantic review of every changed file or a proof that a final integration tree is safe. #107's distinct 422-line macOS adapter and both merge parents require dedicated review. Preserve all unique changes and do not automatically merge/rebase/close any branch.

**Disposition:** #106's exact-head Rust validation is complete and green. #107/#175/#176 remain CI-unverified; all four branches remain unreconciled for integration. Issue #74 and independent native security review remain blockers. Snapshot authorization stays fail-closed/unsupported.


## PR #176 live-head review refresh — 2026-12-15

- Re-fetched PR #176 at live head `d5becf399f1b7130f013a3355cfaebc317b8b40c`. Compared with the previously reviewed head `6887f6e10e00e3f7dce3bb42b0b1655473b08b43`, the branch is 7 commits ahead / 0 behind and the complete unique delta is documentation/workflow-comment-only: `.github/workflows/rust-core-tests.yml` (+2 comment lines) and this evidence document (+86 lines at the time of review). No C parser, synthetic fixture, TypeScript client or TypeScript test source changed.
- The unchanged source still enforces 8-byte bulk-record starts and 8-byte non-final record lengths, with the final-record padding exception. The fixture builder pads ordinary records and covers valid concatenated records, unpadded final records, malformed non-final lengths and predicate-level unaligned-start rejection.
- `read_returned_flags()` checks returned attributes and reported length before reading `ATTR_CMN_FLAGS`. Path API syscall errors and omitted flags proceed to descriptor-based diagnostic observation; malformed successful results remain a hard stop. Parent-side proposal IDs use an explicit ASCII allowlist and response IDs are correlated to the submitted proposal ID.
- No new direct parser memory-safety or field-offset defect was found in the current head's unique delta. The remaining descriptor-continuation test limitation is unchanged: the syscall-error branch is exercised through the policy helper, not by injecting a real `getattrlistat()` failure and observing the descriptor call.
- Exact current head `d5becf399f1b7130f013a3355cfaebc317b8b40c`: no `pull_request` workflow run returned. Exact-head Rust Core Tests and TypeScript CI remain **UNVERIFIED**; previous green runs refer to older SHAs. Contract Validation is not applicable to this docs/workflow-comment-only delta.
- Live PR #175 head is `6c63e7d3964756f3587bdc40b987ea680945a96a`. Compare #175 → #176 is **diverged 42 ahead / 6 behind**, merge base `53d9285c7b1410431c095b786f9e1434473ef6c9`. This does not prove ordered-parent ancestry, unique-commit completeness or a safe resolved tree.
- Formal review submissions remain author-associated COMMENTED only; independent macOS-native security review is absent. Issue #74 and same-volume firmlink acceptance remain unresolved. All probes remain diagnostic-only; no production authorization or containment claim is made.
- Review feedback posted to PR #176 as [comment #7740179054](https://github.com/Veeresh-11/Loco-Agent/pull/176#issuecomment-7740179054).

**Disposition:** scoped current-head review refreshed with no new source finding in the docs/workflow-comment-only delta. Keep PR #176 open/draft. Require exact-head applicable CI, Git-enabled #175/#176 stack reconciliation, issue #74 resolution and independent macOS-native security review before acceptance.


## PR #176 current-head parser and inherited cleanup re-review — 2026-12-22

- Re-fetched PR #176 at docs-inclusive head `fba01833ec60cb16396f5b45ad083dbfd4abb8c6`. Current parser blob `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`; synthetic harness blob `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`; workflow blob `982db690ae2c9909668a97e0691bd5dc418fa239`.
- Rechecked the C parser and fixtures: 8-byte outer framing, checked cursor bounds, required returned-attribute masks, optional error field, checked signed attrreference ranges, fixed-field lower bounds, exact NUL termination, payload overlap rejection and returned-flags semantics are present. Fixtures cover name overlap with a later fixed field, name/path overlap, negative/extreme offsets, truncation, omitted attributes, malformed framing and the unpadded-final-record exception. No new direct parser memory-safety or field-offset defect found. The path-API syscall-error continuation remains tested at an extracted policy seam rather than through real syscall injection.
- **Inherited workflow finding remains open:** the current #176 workflow still uses fail-open Windows cleanup (`$ErrorActionPreference = 'Continue'`, unchecked `mountvol /D`, unconditional `exit 0`), Linux bind cleanup (`set +e`, best-effort `umount`, unconditional `exit 0`) and macOS APFS cleanup (`set +e`, unchecked `hdiutil detach`, best-effort deletion, unconditional `exit 0`). Current PR #72 workflow blob `8d9a88131260e768f386d20bf6c531e3f627249c` has fail-visible state classification, detach/unmount checks, fixture preservation on failure and post-cleanup absence checks. Port/reconcile those cleanup semantics without replacing unrelated workflow changes.
- Exact-head Rust Core Tests and TypeScript CI lookup for `fba01833...` returned no runs. Exact-head CI **UNVERIFIED**. PR #176 is open/draft/non-mergeable; compare to live PR #175 is diverged **43 ahead / 6 behind** at `53d9285c7b1410431c095b786f9e1434473ef6c9`. Git-enabled ordered-parent/unique-commit/resolved-tree audit remains required. Formal reviews remain author-associated; independent macOS-native approval absent.
- **Disposition:** retain parser/test work as scoped-reviewed, but keep PR #176 draft/open and diagnostic-only until cleanup is fail-visible, exact-head CI passes, stack ancestry/tree is reconciled and independent native review is recorded. Issue #74 remains unresolved; no production firmlink signal or containment claim is made.
- Review comment: PR #176 current-head refresh posted in the conversation thread on 2026-12-22.


## PR #176 fail-visible native fixture cleanup remediation — 2026-12-22

- Reconciled the four cleanup steps in `.github/workflows/rust-core-tests.yml` with PR #72's fail-visible teardown semantics. Workflow commit: `4197fa913208dfebbf80a859c6b2a20963f3303f`; workflow blob: `13d39930f4b6b1ec4a5ec816c73e15a334c172e2`.
- Windows VHDX cleanup now uses strict PowerShell error handling, typed attachment-state classification (unknown state fails and preserves artifacts), checked DiskPart detach, independent `Get-DiskImage` state verification, mountvol exit/stdout/stderr classification, post-detach mountpoint absence and final attachment recheck before deleting fixtures.
- Linux bind and ext4 cleanup classify mountpoint status 0 as mounted, 32 as confirmed not-mounted, and all other statuses as unknown; failed unmount or unknown/residual state exits nonzero and preserves fixtures. Successful cleanup rechecks absence and verifies workspace/image removal.
- macOS APFS cleanup identifies attached devices by backing-image identity using hdiutil plist, checks each detach, re-queries attachment state, independently verifies the mountpoint is absent from the mount table, and only then removes workspace/image with post-removal checks.
- Only the four teardown step bodies were replaced; fixture preparation, native probe, C parser/harness and TypeScript test paths remain unchanged. Re-fetched workflow blob confirms the committed content. Exact-head Rust Core Tests / TypeScript CI lookup for `4197fa913208dfebbf80a859c6b2a20963f3303f` returned no runs; **CI UNVERIFIED**. This is source-level cleanup remediation, not proof of successful native execution.
- PR #176 remains open/draft/non-mergeable. Independent macOS-native review, issue #74, and Git-enabled ordered-parent/unique-commit/resolved-tree audit remain outstanding. Diagnostic-only disposition unchanged; no production firmlink signal or containment claim.
- Review comment: PR #176 cleanup remediation posted 2026-12-22.


## PR #176 conditional final-record padding correction — 2026-12-22

- Ported the XNU capacity-aware final-record framing rule to the C diagnostic parser on `fix/macos-diagnostic-final-record-padding`, based on PR #176 head `be9cc1c2cf2529be7ab802e2a9523f4437745556`.
- The C predicate now receives remaining output capacity, rejects records larger than that capacity, requires aligned record starts and non-final lengths, and accepts an unaligned final record only when its rounded-up 8-byte length cannot fit.
- Updated predicate fixtures for aligned/non-final, unaligned start, unaligned non-final, oversized record, and paired final-record cases: 7 bytes in 8 bytes (reject because padding fits) versus 7 bytes in 7 bytes (accept because padding cannot fit).
- Updated the bulk parser fixture to test both capacity states against the actual parser, not only the predicate.
- Exact-head CI and strict macOS clang/native probe execution are pending. This diagnostic-only correction does not establish firmlink authorization or resolve issue #74. PR #176's fail-visible cleanup and ancestry/security gates remain separate acceptance requirements.

**Disposition:** source and paired C fixtures updated; await exact-head Rust Core Tests and TypeScript CI, inspect native macOS logs, and reconcile the PR #175/#176 stack before integration.


## PR #209 Windows mountpoint classifier correction — 2026-12-22

- First exact-head Rust Core Tests run #51031841525 exposed a Windows cleanup classifier mismatch. Core tests and the real secondary NTFS mount-boundary test passed; teardown then called `mountvol <path> /L` after successful `mountvol /D`. Windows returned exit code 1 with stdout `The file or directory is not a reparse point.`, which is the expected confirmed-not-mounted state, not an unknown command failure.
- Updated the inherited Windows cleanup classifier to accept only that exact exit-1/message combination as `NotMounted`; a successful volume GUID response remains `Mounted`, while all other exit/output/stderr combinations remain unknown and fail closed.
- Added PowerShell classifier fixtures for mounted, confirmed-not-mounted and unknown/error responses. The VHDX attachment-state checks, detach verification, final attachment recheck and fixture-preservation behavior remain intact.
- This is a workflow correction based on the observed Windows runner log, not a change to production filesystem code. Re-run exact-head CI and inspect Windows teardown plus native macOS C/harness logs before acceptance.

**Disposition:** initial Windows failure is understood and source-remediated; validation of the revised workflow is pending.


## PR #209 native macOS fixture failure and test-data correction — 2026-12-22

- Inspected the native macOS job log for run #51032288466, job #157570835507. Strict Clang successfully compiled the production C probe, synthetic parser harness and APFS identity probe. The synthetic harness then failed at `reject unpadded final record when padding fits: expected exit 2, got 0`; subsequent parser fixtures passed. The APFS teardown step ran afterward; the overall job failure is attributable to the synthetic parser fixture assertion, not a Clang compile error.
- Root cause: the shared `valid_path` fixture was `/System` (including NUL, 8 bytes). With the aligned path payload offset, the supposed unpadded final record length was already 8-byte aligned, so it did not exercise the conditional-padding branch. The assertion was invalid test data, not evidence that the capacity-aware predicate accepted a malformed unaligned final record.
- Changed the synthetic absolute path fixture to `/SystemX` (including NUL, 9 bytes), making the final record end unaligned while keeping the payload valid and NUL-terminated. This exercises the intended paired cases: backing buffer has room for rounded padding (reject) versus buffer ends at the unpadded record boundary (accept).
- Test-data correction commit: `779dd5cbc37df965d4eb765e8f6330dc5eddf026`. The latest PR #209 head is this commit. Exact-head CI has not yet returned a run at this poll; native validation remains pending.

**Disposition:** test fixture corrected after a reproducible macOS-only assertion failure; rerun exact-head CI and inspect all C harness cases and APFS identity/cleanup output. No production parser change made in this correction.


## PR #209 C probe and CI teardown source review — 2026-12-22

- Re-reviewed PR #209 changed C probe and synthetic parser tests. Bulk framing predicate checks 8-byte cursor alignment, rejects oversized records, accepts aligned lengths, rejects unaligned non-final records, and permits unaligned final length only when rounded padding exceeds remaining capacity. The parser checks returned attribute bitmap, fixed-field bounds, signed attrreference offsets, payload bounds, exact NUL termination, absolute no-firmlink path and name/path non-overlap. Synthetic fixtures cover malformed references, truncated fields, embedded NUL, overlapping payloads, non-final unaligned length, and both final-record padding cases.
- Re-reviewed Windows NTFS teardown classifier and Linux mountpoint classifiers in `.github/workflows/rust-core-tests.yml` at blob `c2f7f16c8a921acb76a54644089e29f53e062c95`: only confirmed not-mounted exit/message statuses are treated as absent; unknown/error statuses fail closed and preserve fixture/image. macOS cleanup discovers attachment by backing-image identity, validates plist structure, detaches devices, rechecks attachment, independently checks mount table and only then removes fixtures. No new source defect identified in this pass.
- PR #209 exact-head workflow lookup returned no run; CI remains unverified. This review is source-level only, not native macOS execution. Review threads: zero returned.

**Disposition:** PR #209 changed C parser/test and teardown workflow reviewed; no new defect found. Exact-head CI and independent approval remain pending.


## PR #209 CI concurrency cancellation guard — 2026-12-27

- Rechecked PR #209's inherited Rust Core Tests workflow after PR #208's repeated macOS cancellations. PR #209 also had `concurrency.cancel-in-progress: true`, allowing a newer same-ref run to cancel an active native matrix.
- Changed to `cancel-in-progress: false` with an explanatory comment. Commit/current PR head `acde70a51abbbc24aa8943a01f4293e538940952`; workflow blob `2f3e29d8139f64a632d36766c9c736ccde6b4606`. Re-fetched workflow and PR metadata to verify.
- Exact-head pull_request workflow lookup returned no run immediately after push. No CI pass claimed; run fresh exact-head validation before accepting. This removes the cancellation mechanism but does not establish the cause of prior cancelled jobs on other branches.


## PR #209 C parser current-head follow-up review — 2026-12-27

- Re-read current C parser and synthetic test files at PR #209 head `a7d2617a9c2df9b446568786aaa659b52a379af3` (parser blob `4313b44920124f6513dba81fe4900f55b377c408`; test blob `d52a4a1089cc5200d9f5f77a38247f9d3bf4a648`). Confirmed bulk parser checks minimum header, record length against remaining buffer, 8-byte record start alignment, non-final record length alignment, and final unaligned record only when rounded padding cannot fit. Parser validates returned attribute bitmap, optional entry error, attrreference ranges/overlap, NUL termination and absolute no-firmlink path. Synthetic fixtures cover two concatenated records, final padding-fit rejection, no-room acceptance, non-final unaligned rejection, count/buffer truncation and malformed references.
- No new defect found in this scoped C parser/test review. This does not validate macOS native compilation or execution. PR #209 exact-head workflow lookup remains empty; CI unverified. Declared base is PR #176 head `be9cc1c2...` while PR #176 has advanced to `414446c...`; PR #209 reports mergeable=false. Ordered-parent, unique-commit and resolved-tree reconciliation remains required.
