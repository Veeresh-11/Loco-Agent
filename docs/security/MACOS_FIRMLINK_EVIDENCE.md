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


## PR #176 current-head C parser review refresh — 2026-12-22

- Re-fetched the current PR #176 branch and reviewed C probe blob `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`, C fixture blob `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`, and workflow blob `13d39930f4b6b1ec4a5ec816c73e15a334c172e2`.
- The C bulk parser still calls `bulk_record_boundary_valid(cursor, record_len, is_last)`; the predicate requires 8-byte starts and non-final lengths but accepts every unaligned final record without receiving remaining output capacity. The current C fixture explicitly expects an unpadded final record to pass unconditionally. This contradicts the capacity-aware XNU rule now implemented in PR #209.
- PR #209's C descendant changes the predicate to accept an unaligned final record only when rounded-up padding cannot fit, rejects records larger than remaining capacity, and adds paired predicate and parser-level tests. Those fixes are not present in PR #176's current source blob. Do not transfer PR #209 CI to #176.
- The current #176 workflow contains the fail-visible Linux, Windows and APFS fixture cleanup logic. That is source review only; no exact-head #176 native execution is established by this review.
- PR #176 remains open/draft, no independent review threads were returned, and issue #74 / independent macOS-native security review remain unresolved. The #175/#176 parent relationship still requires ordered-parent, unique-commit and resolved-tree reconciliation.

**Disposition:** PR #176 has one confirmed current-head C framing gap; the #209 descendant has a scoped correction but is not integrated. Keep #176 unaccepted until stack reconciliation, exact-head CI and independent security review are complete.


## PR #176 sidecar proposal-ID correlation current-source review — 2026-12-22

- Re-fetched `src/core/rustSidecarClient.ts` blob `2601f02f41baa3804c95bf79369e839b5329bcd1` and `src/__tests__/rustSidecarClient.test.ts` blob `1621c87cf819b02a552ee77eb43c31390bb60a95` from the current PR #176 branch.
- `evaluate()` captures the submitted proposal ID, validates it before transport, compares the returned decision's proposal ID to the captured value, validates the decision schema, and terminates the sidecar on malformed/mismatched response. The source uses a single in-flight request guard; the response exchange separately correlates protocol request IDs.
- The test fake echoes the submitted ID by default and has a mismatch mode. Tests cover invalid line terminators (LF, CR, U+2028, U+2029), valid ASCII boundaries, response proposal-ID correlation, and concurrent request rejection. The current source and tests align with the previously recorded exact-ASCII and proposal binding remediation.
- In this scoped review of the proposal-ID path, no additional confirmed defect was identified. This is not a complete review of the TypeScript sidecar lifecycle, nor independent security approval. The existing parser final-record capacity finding remains open on #176 and is addressed only in #209's descendant.

**Disposition:** proposal-ID correlation path scoped-reviewed with no new confirmed finding; current-head C final-record framing issue remains open. Exact-head CI and independent native security review remain separate gates.


## PR #176 sidecar failed-handshake child cleanup review — 2026-12-22

- Scoped review of the public `start()` handshake lifecycle found a cleanup gap: `onStdout()` routes malformed protocol envelopes through `fail()`, which rejects the pending handshake and clears state but does not terminate the child. A direct caller of `start()` therefore received a rejection while the spawned sidecar could remain alive. The `evaluate()` caller had an outer cleanup catch, but direct `start()` did not.
- Corrected `start()` to wrap handshake exchange and contract validation in a catch that awaits `terminate()` before rethrowing. The cleanup is safe when timeout/abort has already initiated termination.
- Added a synthetic invalid-handshake-envelope mode and regression test asserting that direct `start()` rejects, the child is killed, and no capabilities remain advertised.
- Source commit: `868a3af3a472b874b49a1bbb8fa6fd0a3eb875ea`; test commit: `a9572260dcd3ef0a6b2eb6daf63407581e1be5cc`.
- This is a source-level correction pending exact-head TypeScript/Rust Core CI. Do not mark validated until the relevant workflow runs complete. It does not change the diagnostic-only status of the macOS probe or resolve issue #74.

**Disposition:** confirmed direct-start failed-handshake process-lifecycle defect corrected with a regression test; CI pending. Keep PR #176 open/draft pending exact-head CI, ancestry/tree reconciliation and independent macOS-native security review.


## Sidecar handshake cleanup review correction — 2026-12-22

- Re-reviewed the current #176 sidecar implementation after checking the direct-start regression. Found that commit `868a3af3` had accidentally placed handshake logic inside `evaluate()` and removed the public `start()` method, leaving evaluation unable to send an evaluate request or return a decision. This was a blocking source regression; the earlier tracker entry incorrectly described the change as an isolated start() cleanup wrapper.
- Corrected `src/core/rustSidecarClient.ts` in commit `68eb336c823fabd00d44ab4a5191015c925dc2d3`: restored the proposal evaluation request/decision validation and finally-reset of the busy flag; restored public `start()` with the original spawn/handshake flow; wrapped handshake exchange and validation in awaited `terminate()` on failure. `terminate()` clears child, started state, capabilities and pending request, then performs bounded termination.
- Source-level review confirms the public `evaluate`, `start` and `shutdown` methods are present again and the direct-start invalid-handshake test remains in `src/__tests__/rustSidecarClient.test.ts`. No exact-head CI run has been returned for this correction; TypeScript compilation and regression tests remain unverified until CI.

**Disposition:** blocking regression identified and corrected in source. Keep PR #176 open; require exact-head TypeScript/Rust workflow run and review logs before treating the handshake fix as validated.


## PR #176 concurrent sidecar startup lifecycle review — 2026-12-22

- Reviewed the current `start()` / `startProcess()` lifecycle after correcting the prior method-body regression. Found that two concurrent direct `start()` calls could both observe `started === false`, spawn separate child processes and race while replacing `this.child`. The first child could become orphaned and the second handshake could collide with the single pending-request slot.
- Added a shared in-flight startup promise (`starting`) so concurrent callers await one `startProcess()` attempt. The reference is cleared in `finally` only by the attempt that installed it; successful startup continues to use the existing `started && child` fast path.
- Added a regression test that calls `start()` twice concurrently, asserts only one spawn occurred, confirms the child remains alive after handshake, and shuts down the client.
- Source commit: `f7fd4fee269799feaaa4f3382d819081f5562a30`; test commit: `2417f56a46b9aeeec9c202d374d9a8954029a226`.
- Exact-head CI has not yet been returned. Treat this as source/test review only until TypeScript compile and the sidecar unit suite pass on the current PR head.

**Disposition:** concurrent-start race fixed with a regression test; CI pending. Keep PR #176 open/draft and do not treat the sidecar lifecycle review as complete until exact-head CI passes and an independent reviewer evaluates the changes.


## PR #176 idle-child protocol failure cleanup review — 2026-12-22

- Reviewed the current `fail()` path and stdout framing behavior. Confirmed that an invalid or unsolicited protocol envelope received when no request is pending called `fail()`, which rejected any pending request and cleared `started`/capabilities but did not terminate the child. With no caller awaiting an exchange rejection, the process remained alive; a subsequent `start()` could spawn a replacement and overwrite the child reference, orphaning the original process.
- Updated `fail()` to initiate `terminate()` after clearing/rejecting protocol state. `terminate()` detaches the child reference and clears pending/capability state before issuing bounded process termination, so repeated cleanup attempts are idempotent with respect to the stored child reference.
- Added a regression test: complete an evaluation, inject an unsolicited protocol-v2 frame while idle, wait for the failure handler, and assert the child is killed and runtime capability is cleared.
- Source commit `f2f98c6d1b6f4bea603f292713730e7e5eed8131`; test commit `a0dee5cc5ec8b7d1537e60034127ec0b5a7c73a8`.
- Exact-head CI not yet available; the test and source compile remain unverified. Independent reviewer approval remains outstanding.

**Disposition:** idle-child protocol failure leak corrected with regression coverage; exact-head CI pending. Keep PR #176 open/draft until validation and independent review complete.


## PR #176 concurrent termination completion review — 2026-12-22

- Reviewed the interaction between asynchronous `fail()` cleanup and explicit `shutdown()` / evaluation-error cleanup. Found that `fail()` initiates `terminate()` without awaiting it; the first call immediately detaches `this.child` then awaits process exit. A concurrent second call previously saw no child and returned immediately, allowing `shutdown()` to resolve while the original process was still terminating.
- Added a shared in-flight `terminating` promise. It is installed before invoking `kill()` (using a deferred microtask to avoid synchronous exit-callback reentrancy), and all concurrent termination callers await the same promise. The field is cleared in a guarded `finally` after the process exit/timeout and escalation path completes.
- Added a delayed-exit fake child and regression test: trigger idle invalid-frame failure, then call `shutdown()` while termination is in flight; assert shutdown does not resolve until the child exit is observed.
- Source commit `20fd49554e8f9ef9f51bd772796feebb9044ac22`; test commit `390f256f67f19703eefb92823a0a56fb39d739f1`.
- Exact-head CI remains unavailable; source/test are not yet validated by the workflow. Independent review remains outstanding.

**Disposition:** concurrent termination completion race corrected with regression test; exact-head CI pending. Keep PR #176 open/draft pending CI and independent review.


## PR #176 regression-test fixture correction — 2026-12-22

- Re-fetched current source and test blobs after the shared termination change. Confirmed the source contains `private terminating?: Promise<void>` and `terminate()` returns the shared in-flight promise to concurrent callers.
- During review of the new unsolicited-frame and delayed-shutdown regression tests, found that the injected malformed-frame strings used a double-escaped newline (`\\n` in the TypeScript source), which emits literal backslash+n instead of a line terminator. The test would therefore not exercise the stdout line parser as intended.
- Corrected both malformed-frame fixtures to use an actual newline escape (`\n` in TypeScript source). This ensures the unsolicited invalid protocol-v2 JSON is delivered as a complete frame and exercises `onStdout()` → `fail()` → `terminate()`.
- Test fixture correction commit: `6bbec9819c392a32e4a10224b7542a73fa6b1167`. Current PR #176 head is this commit. Exact-head pull_request workflow lookup returned no runs; CI remains unverified.

**Disposition:** shared termination implementation confirmed in source; regression-test framing corrected. Exact-head CI still required before acceptance.


## PR #176 restart/shutdown during in-flight termination review — 2026-12-22

- Re-reviewed `startProcess()` and `shutdown()` after introducing the shared `terminating` promise. Found two callers bypassed that shared completion: `shutdown()` returned immediately when `this.child` was already detached, even if termination remained in flight; `startProcess()` could spawn a replacement while the old child was still exiting.
- Corrected `shutdown()` to await `this.terminating` when no child is currently attached. Corrected `startProcess()` to await prior termination and re-check `closed` before spawning a replacement.
- Added regression test with delayed first-child exit: inject an unsolicited invalid protocol frame, call `start()` while cleanup is running, assert the first child exits before the second spawn and the replacement remains live. The existing delayed-exit shutdown test now exercises the corrected no-child/in-flight-termination branch.
- Source commit `a013f3204950c3708d510bc5c6d3dc0eb51f03fb`; test commit `8b2c45c52993f8eb1c6364829455cd0d66a71f12`.
- Exact-head CI is not available yet. Treat source and tests as unvalidated until TypeScript build and sidecar unit tests pass.

**Disposition:** restart/shutdown cleanup race corrected with regression coverage; CI pending. Keep PR #176 open/draft pending exact-head CI and independent review.


## PR #176 forced-termination exit confirmation review — 2026-12-22

- Reviewed the bounded termination escalation. The previous implementation sent SIGKILL after the graceful-exit timeout but did not await the resulting exit event; `terminate()` could resolve while the child remained alive, and callers such as `shutdown()` could report completion prematurely.
- Updated the escalation path to await the child exit event for a further bounded interval after SIGKILL. If the child still has neither exitCode nor signalCode after that interval, termination now rejects with an explicit error rather than reporting success.
- Extended the fake child with a mode that ignores graceful termination and only exits after SIGKILL. Added a regression test asserting shutdown observes forced termination and the child's exit before resolving.
- Source commit `549755250cf8d9a07a27d1a670342f00dde5f5e6`; test commit `0460da6b278d51ea97010ec3fc4bcc0902906736`.
- Exact-head CI not yet available; compile and test remain unverified.

**Disposition:** forced-termination completion gap corrected with regression test; CI pending. Keep PR #176 open/draft pending exact-head CI and independent review.


## PR #176 termination exit-listener ordering review — 2026-12-22

- Re-reviewed graceful and forced termination exit waits. Found both paths registered the one-shot `exit` listener after calling `child.kill()`. A child implementation/test double that emits exit synchronously can complete before listener registration, causing a false timeout wait and weakening the bounded shutdown contract.
- Corrected ordering: create the graceful-exit promise/listener before sending the graceful kill; if escalation is needed, create the forced-exit listener before sending SIGKILL. Both waits remain bounded and the post-escalation explicit non-exit error is preserved.
- Added fake-child instrumentation recording exit-listener count at each kill signal and a regression test requiring the exit listener to be installed before both graceful and forced signals.
- Source commit `dbd348201a4c89a1820671af197a2b46eace5ee1`; test commit `b6957aa65e703751b3c9d4f011cb3b4a769040e2`.
- Exact-head CI not yet available; compile/test unverified.

**Disposition:** exit-listener ordering corrected with regression coverage; CI pending. Keep PR #176 open/draft pending exact-head CI and independent review.


## PR #176 persistent termination failure / background cleanup review — 2026-12-22

- Reviewed fire-and-forget cleanup paths in `fail()`, request abort/timeout callbacks and VS Code `dispose()`. Forced termination now rejects if the child remains alive after SIGKILL, but background callers previously used `void terminate()`; a rejected cleanup could become an unhandled promise rejection. In addition, once the child reference was detached, later `start()`/shutdown calls could otherwise lose the prior failure and proceed as if cleanup succeeded.
- Added persistent `terminationFailure` state. A failed termination is retained and subsequent start/shutdown attempts fail closed rather than spawning a replacement. Fire-and-forget cleanup paths now attach rejection handlers; the persistent failure remains available to explicit lifecycle operations.
- Added regression coverage with a fake child that ignores both graceful and SIGKILL requests. The test asserts shutdown reports failure and a subsequent start is refused with the retained termination error.
- Source commits `faed3775090e934110a350503a55bd3458a4dad3` and `cb3d9c73c897838d2cb71726b1bbfb4352dd3006`; test commit `9ed72288b4334f5c2029427cbe01074ba75e760f`.
- Exact-head CI not yet available; compile/test unverified. This test includes the existing bounded graceful and forced termination waits, so the negative path can take approximately two seconds.

**Disposition:** persistent termination failure is now retained and restart fails closed; fire-and-forget cleanup rejections are handled; regression test added. Keep PR #176 open/draft pending exact-head CI and independent review.


## PR #176 test teardown correction — 2026-12-22

- Re-reviewed sidecar lifecycle tests and found a test-harness defect in `afterEach(async () => client.shutdown())`: the regression case intentionally configures the fake child to ignore graceful and forced termination, then asserts `shutdown()` rejects and restart is refused. The unconditional `afterEach` called `shutdown()` again; because `terminationFailure` is intentionally persistent, teardown would reject too and fail the suite for the expected negative case.
- Updated test cleanup to skip implicit shutdown only when `child.ignoreForcedKill` is set. This is the specific fake-child test that asserts forced-termination failure; all other tests retain awaited shutdown cleanup. No production source change.
- Test fix commit `dc127f8df968df59c7561f5e6db16cf313997d65`. Exact-head CI lookup pending; prior exact-head #176 workflow lookup returned no runs. This correction is source/test review only; compile and Jest remain unverified.

**Disposition:** expected negative-path test no longer fails again during teardown; regular tests retain shutdown cleanup. Keep PR open pending exact-head CI and independent review.


## PR #176 current-head TypeScript sidecar lifecycle review — 2026-12-27

- Reviewed `src/core/rustSidecarClient.ts` blob `9335c4d7a223904a29e952483bb2279943c360a9` and `src/__tests__/rustSidecarClient.test.ts` blob `978ac76029bd01871c8ed340517b9098962a0f23` at current PR #176 head `414446c276af05c2b8c9334d479abb623c0c10b5`.
- Confirmed response framing validates UTF-8/JSON/protocol version/request ID and bounds stdout; stderr is retained only as a bounded diagnostic tail; protocol errors terminate the child; termination promise is installed before kill to avoid synchronous exit-callback races; graceful then forced termination waits for exit; unresolved forced termination is retained as a failure and blocks restart. Tests explicitly cover unsolicited invalid frames, forced termination escalation, listener ordering, stuck-child fail-closed restart, unexpected exit, wrong request IDs, oversized frames, cancellation and handshake timeout.
- No additional defect found in this scoped TypeScript lifecycle review. This does not close the independent macOS security review. PR #176's branch currently contains 33 commits ahead of PR #209's declared base; PR #209 has 11 divergent commits from that merge base and overlaps the C parser/test/workflow files. Preserve and reconcile these unique commits explicitly; do not merge either PR based only on the compare status.


## PR #209 capacity-aware framing reconciled onto PR #176 — 2026-12-27

- Created integration branch `reconcile/pr209-capacity-framing-onto-pr176` from PR #176 current head `248519572c630ca053194d38d7e0ef050b91ebb7`.
- Preserved PR #176's current C parser diagnostic implementation and transplanted PR #209's capacity-aware final-record framing implementation and paired C fixtures. Current C parser/test blobs are `4313b44920124f6513dba81fe4900f55b377c408` / `d52a4a1089cc5200d9f5f77a38247f9d3bf4a648`. New rule: reject unaligned final record when round-up padding fits remaining buffer; accept only when padding cannot fit; retain start alignment, non-final alignment, and oversized-length rejection.
- Preserved PR #176 workflow hardening and added PR #209's exact Windows `mountvol /L` NotMounted classifier (exit 1 plus exact `The file or directory is not a reparse point.` message; unknown errors fail closed), classifier fixtures, and `cancel-in-progress: false`. Workflow blob `93123770e25d04786f84e6c472ba29e35f25f835`.
- No evidence was found that PR #209's own exact-head CI had run. The integration branch is not yet CI-validated; do not infer prior PR #208 results or PR #176 historical CI as validation of this combined tree. Exact-head CI must run on the new branch/stacked PR.
- Ancestry is now linear at the new integration branch's base: it starts at #176 current head and adds only the reconciled content commits. This is a new integration candidate, not a merge of PR #209's entire 11-commit history; preserve PR #209 open until unique commit content and resolved tree are accepted.


## PR #210 first CI failure and APFS detach correction — 2026-12-27

- First PR #210 Rust Core Tests run `52067011321`: Ubuntu SUCCESS, Windows SUCCESS, macOS FAILED. Inspected macOS job `160992866174`: strict Clang compilation and all synthetic C parser fixtures passed, including both capacity-aware final-padding cases. Rust core tests 121 passed, 0 failed, 1 ignored; the separately executed ignored nested APFS test passed. Failure was in APFS fixture teardown.
- Log evidence: `hdiutil` reported `"disk7" ejected.` after detaching `/dev/disk7`, then the cleanup loop attempted `/dev/disk7s1` and failed `hdiutil: detach failed - No such file or directory`. The plist parser had emitted both whole-disk and child-slice `dev-entry` values; detaching the whole disk already ejects its slices. This was a duplicate/stale-device cleanup bug, not a parser test failure.
- Corrected `attached_devices_for_image` to validate device identifiers, require a matching whole-disk identity, verify every slice belongs to a listed whole disk, and emit only `/dev/diskN` whole-disk devices for one detach per image. Unknown/malformed identities still fail closed and preserve the image. Workflow commit `bdf9555bed76001eb0ace942cc154eeb3db7e88a`; workflow blob `e8a9f1cda82455b0d2ec18ff495010c8c08f5bbe`.
- New workflow CI after this fix is pending; the prior macOS failure is not treated as validation. The branch remains a draft reconciliation candidate.


## PR #210 APFS synthesized-disk teardown follow-up — 2026-12-27

- Second PR #210 Rust Core Tests run `52067379007`: Ubuntu and Windows SUCCESS; macOS FAILED in the same cleanup block after the first whole-disk-only correction. Inspected job `160994040523`: all strict Clang/C fixtures passed; Rust 121 passed, 0 failed, 1 ignored; separately executed nested APFS test passed. Cleanup log showed `"disk7" ejected`, then `/dev/disk8` detach failed `No such file or directory`. The APFS image exposes a synthesized child whole-disk device as well as its backing disk; detaching the backing disk can eject both.
- Updated cleanup to re-query backing-image attachment state before every candidate detach and skip a device only when a successful fresh plist query confirms it has already disappeared. Query/parse failures remain fail-closed; after loop the existing final query still requires no devices before deleting the image. Workflow commit `1e91fc9d8ec82bee482768ec19040b07f56729d5`; workflow blob `d457634853580363de983c52152668ea64a0818f`.
- This is a second evidence-driven cleanup correction. Fresh exact-head CI pending; do not treat either previous failed macOS run as passing. The APFS test itself passed; failure remains teardown verification.


## PR #210 workflow cancellation status — 2026-12-27

- After the second APFS teardown correction, exact commit `1e91fc9d8ec82bee482768ec19040b07f56729d5` triggered Rust Core Tests run `52067722616`, but GitHub marked the run `cancelled` before creating any jobs (`fetch_workflow_run_jobs` returned an empty job list). Run metadata identifies the intended PR #210 head/base correctly. The workflow was re-fetched and still has `cancel-in-progress: false`. No cancellation cause is established; do not claim the retry ran or passed.
- Current PR #210 head is `5cb7600447c0c856d70481f0e0baa62845dabacf` after evidence documentation commit. Latest source/workflow changes remain unvalidated. Need a fresh non-cancelled exact-head run and inspect macOS teardown.


## PR #210 native matrix passed after APFS cleanup re-query fix — 2026-12-27

- Exact PR head `d71c9c7bf4774f699045fab33974caf8686f9ca9`; Rust Core Tests run `52068137036` completed SUCCESS. Jobs: macOS `160996549589`, Ubuntu `160996549842`, Windows `160996549889`; all three SUCCESS. Run metadata head exactly matches current PR #210 head.
- Inspected macOS log: strict Clang compiled both production diagnostic probe and synthetic parser harness with `-Wall -Wextra -Werror`; all synthetic fixtures passed, including reject-final-padding-fits and accept-final-padding-cannot-fit. Rust core tests 121 passed, 0 failed, 1 ignored; separately executed ignored `rejects_nested_apfs_volume_mount` passed. APFS probe emitted native volume identity records. Teardown ejected `/dev/disk7`, then fresh hdiutil query confirmed synthesized child `/dev/disk8` had already been ejected; cleanup skipped stale detach and continued successfully.
- Inspected Windows log: Rust 121 passed, 0 failed, 1 ignored; real secondary NTFS mount boundary passed; mountvol observed exit 0 + volume GUID while mounted, then exit 1 + exact not-reparse-point text after `/D`; teardown succeeded. Ubuntu Linux mount tests/cleanup succeeded.
- Exact-head pull_request workflow lookup shows Rust Core Tests SUCCESS. No Contract Validation run was returned for this head; do not claim it passed. PR #210 remains draft/open; native CI is now green, but independent security approval and final resolved-tree/integration review are still required.


## PR #209 → PR #210 content-level unique-delta audit — 2026-12-27

- Compared PR #209 current head `f323cba77d2dd079caaf23a0dc6015f3cc17031f` with PR #210 source/workflow-validated head `d71c9c7bf4774f699045fab33974caf8686f9ca9`, and separately compared PR #210 with its declared PR #176 base `248519572c630ca053194d38d7e0ef050b91ebb7`.
- Exact C parser blob is identical on #209 and #210: `4313b44920124f6513dba81fe4900f55b377c408`. Exact C fixture blob is identical: `d52a4a1089cc5200d9f5f77a38247f9d3bf4a648`. This preserves the full final capacity-aware predicate, parser-level paired capacity fixtures, corrected `/SystemX` non-aligned fixture, and malformed/oversized framing cases. No parser/test content loss was detected.
- The exact Windows `Get-MountState` classifier and its mounted / exact-not-mounted / unknown-fails-closed fixtures are present in both workflow versions. Both disable same-ref cancellation. PR #210's workflow additionally replaces the old APFS detach enumeration with validated device IDs and fresh backing-image attachment re-query before each detach; the final empty-attachment and mount-table checks remain. Exact #210 run #52068137036 passed this cleanup on macOS; latest docs-inclusive head run #52068565955 also passed all three OS jobs.
- PR #209's evidence file has historical unique context not line-for-line copied to #210. Summarized here to preserve the material findings: (1) initial macOS final-padding test false-negative was caused by `/System` plus NUL being 8 bytes/aligned; changed fixture to `/SystemX` plus NUL (9 bytes) to exercise the unaligned final branch; (2) Windows `mountvol /L` exit 1 with exact `The file or directory is not a reparse point.` is the observed confirmed-not-mounted response; other errors remain unknown; (3) original C parser review found no additional defect beyond the capacity-aware framing gap. The final parser/test blobs are identical to #209 after these fixes.
- PR #210 is 9 commits ahead / 0 behind its declared #176 base, merge base equal to base. PR #209 is 11 commits ahead of its stale base `be9cc1c2...`; #209 → #210 compare is divergent 43 ahead / 11 behind at that merge base. The compare includes inherited #176 TypeScript sidecar source/test changes; their blobs on #210 match #176 (`9335c4d7a223904a29e952483bb2279943c360a9` / `978ac76029bd01871c8ed340517b9098962a0f23`) and they are not part of PR #210's four-file diff against #176.
- Content-level C/test/workflow delta has been accounted for, but GitHub REST compare output does not expose the ordered parent list and complete tree walk needed to certify all 11 #209 commit identities and the final resolved tree. Keep PR #209 open/draft until Git-enabled ordered-parent/unique-commit/resolved-tree review and independent macOS security review complete. No merge or close action taken.


## Correction: ordered parent chains and resolved content inventory — 2026-12-27

- Follow-up GitHub REST compare retrieval exposed each ordered commit and its parent (the earlier note above saying the REST compare did not expose parent lists is superseded).
- PR #209 is a linear 11-commit chain from stale base `be9cc1c2cf2529be7ab802e2a9523f4437745556`: `01c3ce0` → `0c6c788` → `9ac84fd` → `02ce993` → `d10ac25` → `779dd5c` → `dafad38` → `2d0b1e6` → `acde70a` → `a7d2617` → `f323cba`. Each commit's sole parent is the immediately preceding SHA.
- PR #210 is a separate linear 11-commit chain from current PR #176 base `248519572c630ca053194d38d7e0ef050b91ebb7`: `e4fc7fc` → `69a314d` → `36a6d05` → `0e08b7a` → `bdf9555` → `3a8fae7` → `1e91fc9` → `5cb7600` → `d71c9c7` → `fcefe98` → `a6753f1`. Each commit's sole parent is the immediately preceding SHA. Compare #176 base → #210 head is 11 ahead / 0 behind, merge base equals base; #210 is not a descendant of the PR #209 chain.
- Final compare #209 head → #210 source head is divergent 43 ahead / 11 behind at merge base `be9cc1c2...`. Its final changed-file inventory is six paths: the C parser and C harness have byte-identical blobs across #209/#210; workflow carries the exact Windows classifier and cancellation guard plus the stronger APFS re-query teardown; evidence doc includes the #209 historical failure/correction summaries above; TypeScript sidecar source/test blobs match PR #176's current base and are inherited base content, not #210's four-file PR diff.
- Resolved-content disposition: all four PR #209 final changed paths are accounted for; the only two extra comparison paths are unchanged inherited PR #176 TypeScript blobs. Intermediate #209 commits are not ancestors of #210, so preserve #209 as a separate historical branch until its 11 commit identities and content are explicitly accepted/superseded in final review. No merge/close performed.
