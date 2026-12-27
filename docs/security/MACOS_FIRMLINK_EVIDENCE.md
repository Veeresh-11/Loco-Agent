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


## Closed candidate audit — PR #105 bulk parser hardening (2026-12-05)

Audited the complete unique diff of closed PR #105 at head `e5aa965e1e994012a3d766c720acf541c533b387`. It is not safe to resurrect or merge. The parser requires `ATTR_CMN_ERROR` in every returned record, while the XNU `getattrlistbulk(2)` sample conditionally checks the returned bit before consuming the error field. It limits the UTF-8 name payload to 256 bytes, while XNU `getattrlist(2)` specifies up to `NAME_MAX * 3 + 1` bytes (766 on Darwin). It also omits 4-byte attribute-reference/payload alignment checks.

PR #107 is not an ancestry descendant of #105 (35 ahead / 4 behind from common base `87ddb5e136f104007d7192af5acab38144c8b97c`), but independently replaces the parser with optional error handling, the 766-byte name bound and alignment validation. Thus #105 is semantically superseded, not commit-integrated. Keep the closed branch in the register until final secondary unique-diff/ancestry audit; do not delete it yet.

Reference contracts: [XNU getattrlistbulk(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2) and [XNU getattrlist(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlist.2).


## PR #107 bulk-record final-alignment correction — 2026-12-09

At code head `ce5d417f9dc9a332b3dc911aaf8193366e71eb70`, corrected an over-restrictive record-length check in the live macOS bulk parser.

The prior parser required every record length to be divisible by eight. XNU's public `getattrlistbulk(2)` contract says each record's leading length word begins at an 8-byte-aligned address; it does not say every record length is always a multiple of eight. The XNU implementation rounds a bulk record's allocated length up to eight bytes only when the caller's remaining buffer can fit the padding; otherwise it retains the unrounded length and copies the record. Therefore a valid final record in a returned batch can be unpadded. References: [XNU getattrlistbulk(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2) and [XNU vfs_attrlist.c](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_attrlist.c).

Correction:
- Parser now validates record length equality, fixed header, bounds and payload alignment without requiring the final record length to be 8-byte divisible.
- The batch loop validates that every record starts at an 8-byte boundary and that every non-final record length preserves alignment for the next record. Only the final record may omit trailing 8-byte padding.
- Added a synthetic unpadded final-record positive regression and explicit boundary tests rejecting unaligned starts/non-final lengths. Existing malformed-record and overflow checks remain.

Exact-head Rust Core Tests and Contract Validation were queried for `ce5d417f9dc9a332b3dc911aaf8193366e71eb70`; no workflow runs or status contexts were returned. The code change is implemented but **not CI-validated**. PR #107 remains draft/open and its live comparison with the advanced #106 base is 23 ahead / 2 behind, diverged; no ancestry reconciliation was performed.

Inherited diagnostic issue remains: this branch's C `fgetattrlist` success path still needs to verify returned `ATTR_CMN_FLAGS` before decoding the flags word. The tested correction exists downstream in PR #176 but is not yet integrated into this branch. Do not treat this diagnostic output as authoritative until reconciled.


## Current-head scoped review follow-up — PR #107 returned-attribute diagnostics — 2026-12-09

Reviewed branch `test/macos-bulk-record-parser-hardening-v2` at current head `83a8ed1c5b7f5c1763be14e047ea16c1f153abc7`. The parser correction in the Rust adapter and its unpadded-final-record test are present, but the separate C diagnostic probe still has an inherited returned-attribute integrity gap:

- In `print_path_api_flags()`, the `fgetattrlist` success path validates the buffer length and copies the returned `attribute_set_t`, but it does not require `returned.commonattr & ATTR_CMN_FLAGS` before reading the following 32-bit value as flags. If the filesystem omits the requested attribute while the returned buffer is otherwise long enough, unrelated bytes can be presented as flags.
- In the `getattrlistat` success path, an omitted `ATTR_CMN_FLAGS` currently prints `NOT_RETURNED` and returns before the independent descriptor-based `fgetattrlist` query. Omission is diagnostic evidence, not a reason to skip the descriptor observation.
- The same output should distinguish present, omitted and malformed/truncated results. The requested bitmap is not proof that an attribute was returned.

A downstream implementation pattern exists in PR #176: `read_returned_flags()` validates the returned bitmap before decoding and distinguishes present (1), omitted (0) and malformed (-1); `should_probe_descriptor_after_path_result()` allows the descriptor query to proceed after a syscall error or omitted field while retaining a stop for malformed successful data. Its synthetic harness tests present, omitted and truncated flag fields. This is evidence of a candidate correction, **not** evidence that the fix is integrated into PR #107.

Required follow-up on this branch:
1. Port the small returned-flags helper and descriptor-continuation behavior into this branch without importing unrelated PR #176 changes.
2. Add synthetic C coverage for `getattrlistat` and `fgetattrlist`: returned, omitted (sentinel unchanged), truncated/malformed, and descriptor-query continuation.
3. Run the strict macOS clang fixture harness and exact-head Rust Core Tests on the resulting commit; run Contract Validation only if the changed paths make that workflow applicable.
4. Reconcile the branch with the live PR #106 base in a Git-enabled checkout and inspect the resolved tree before any merge/rebase/retarget.

Validation boundary:
- PR #107 source branch head: `83a8ed1c5b7f5c1763be14e047ea16c1f153abc7`.
- The last source commit containing the unpadded-final-record correction is `ce5d417f9dc9a332b3dc911aaf8193366e71eb70`; the current head adds this evidence document.
- No exact-head Rust Core Tests or Contract Validation run/status context was found for `83a8ed1...`. The historical #107 runs on earlier heads do not validate the final-record correction or this current branch head.
- Live PR #106 base branch head is `62d07e4bbc52907a4911cb7274e9b3902b7cb401`; compare is 24 ahead / 2 behind and diverged at `c3f35dae2c628ff795869f7c62f26fb38913de2f`. No ancestry operation was performed.
- Issue #74's documented/observed firmlink flag discrepancy remains unresolved. Diagnostic flags and no-firmlink path observations are not authorization evidence.

Disposition: **reviewed with an open diagnostic correctness finding; not accepted**. Keep PR #107 draft/open pending the targeted correction, exact-head CI, ancestry/resolved-tree reconciliation and independent macOS-native security review. This self-review is not independent approval.


## Returned-attribute diagnostic remediation — 2026-12-09

Implemented the targeted follow-up on PR #107 branch `test/macos-bulk-record-parser-hardening-v2`:

- Commit `ddd3b00e38ca04b1c871f87e32476fa68f4ab0d9`: added `read_returned_flags()`, which validates the response length and returned `ATTR_CMN_FLAGS` bitmap before decoding. It returns distinct present/omitted/malformed states and leaves the output flags unchanged when omitted.
- The `getattrlistat` path now records the path result and proceeds to the independent descriptor-based `fgetattrlist` query after a syscall error or omitted attribute. A malformed successful path response remains a hard stop for that sample.
- The `fgetattrlist` path uses the same decoder, so it cannot interpret unrelated bytes as flags when the returned bitmap omits the attribute.
- Commit `4f80b1ea0f79e6fd16f91e1973e4bea54c304c40`: added `scripts/macos-firmlink-record-probe-tests.c` with synthetic tests for present flags, omitted flags (including unchanged sentinel), truncated flags, truncated returned-attribute header, and descriptor-query continuation policy.
- Commit `c82fbfde5837d7dac65415582e57d997b9adc9df`: wired the fixture harness into the macOS Rust Core Tests workflow using `clang -Wall -Wextra -Werror`, and executes it after compilation. The workflow already watches `scripts/macos-*.c`, so the test source is within the trigger scope.

### Validation status and remaining gates
- Re-fetched the PR and files after the commits. Current PR #107 head is `c82fbfde5837d7dac65415582e57d997b9adc9df`; source blob `cc07b712dc4a17d048b5b550699ef5bd6e766531`; test blob `eee0f3c6832aee15a07816b175b9032b420ba6a9`; workflow blob `3d4def04b73176593fe191e3ee748119a91146fb`.
- The current workflow contains the strict compile and test execution steps.
- Exact-head workflow lookup and commit-status lookup for `c82fbfd...` returned **no runs and no status contexts** at the time of this update. Therefore the code and tests are implemented, but **not yet CI-validated**. No claim of successful native macOS compilation or test execution is made.
- The current environment did not provide a macOS SDK/runtime, so local native compilation was not possible. The committed macOS CI job is the required validation.
- PR #107 remains draft/open and GitHub reports it non-mergeable. The previously recorded base-branch divergence and resolved-tree reconciliation requirement remain open. Issue #74 and independent native security review remain blockers.

Disposition: the two returned-attribute diagnostic findings are **remediated in source and covered by committed synthetic tests**, pending exact-head macOS CI. Keep the PR draft/open until CI, ancestry/resolved-tree review and independent security review complete.


## Synthetic macOS fixture corrections — 2026-12-09
- `94210f3ac3b05c503bd97249d0f72e58750c4715`: corrected the unpadded-final-record regression to use actual NUL terminators rather than literal backslash-zero bytes.
- `2e1218a894d0749e7f1005b7d1725ab3b86d758e`: fixed the aligned synthetic no-firmlink record builder to copy only the path payload length and preserve trailing padding.
- `6594a8ce7e0d049bc94cb36beeb9d66c7a8bd935`: adjusted the final-record fixture's path payload to eight bytes so truncating four bytes removes padding only and leaves the full path. This is the intended 4-mod-8 final record case.
- These commits were prompted by the macOS job failures in dependent PR #108 run #48286223561. Exact-head CI for the latest dependency head is still absent; these fixture corrections are committed but not validated. Do not treat the old successful PR #107 runs as evidence for these commits.


## PR #107 current-head review refresh — 2026-12-15

Reviewed PR #107 at live head `aa6b99f7df3ecdef2cc97700bc6d2e4fab54f58b`. Current source blobs: Rust adapter `9a8cc4d3bcde2bafca6077b5e2b7fab4f23c18eb`, diagnostic C probe `cc07b712dc4a17d048b5b550699ef5bd6e766531`, C helper harness `eee0f3c6832aee15a07816b175b9032b420ba6a9`, and Rust Core Tests workflow `3d4def04b73176593fe191e3ee748119a91146fb`.

### Scoped source review

- Re-reviewed the Rust bulk-record parser and acquisition path. The parser bounds each record to 64 KiB, requires the embedded length to equal the supplied slice, checks returned NAME/FLAGS/NOFIRMLINKPATH attributes, treats ATTR_CMN_ERROR as optional but rejects nonzero per-entry errors, uses checked signed attrreference offsets, enforces 4-byte reference/payload alignment and payload bounds, reserves later fixed fields, rejects name/path overlap, enforces exact NUL termination and absolute paths without dot/parent components.
- The Rust batch loop checks 8-byte record-start alignment and requires non-final record lengths to preserve alignment while allowing the documented unpadded final-record case. The 16K-entry cap and fresh open-file-description scan handle are retained. Existing Rust fixtures cover optional entry-error presence, malformed references, overlap, missing attributes, maximum name payload, unpadded final record and framing predicate boundaries.
- The C diagnostic probe's bulk loop still advances by each declared record length without applying the Rust parser's 8-byte start/non-final-length framing predicate. Its length and remaining-buffer checks prevent a direct out-of-bounds read in the inspected loop, but malformed framing is not explicitly rejected by this separate diagnostic parser. PR #176 contains a later C framing predicate and synthetic coverage; its changes are not integrated into #107.
- The C `read_returned_flags()` helper correctly validates response length and the returned attribute bitmap before decoding, distinguishes present/omitted/malformed, and preserves the output sentinel when omitted. The descriptor-continuation policy correctly permits a descriptor query after syscall failure or omitted flags and stops on malformed successful data.
- Residual test limitation: the 79-line C harness exercises the pure decoder and continuation-policy helper; it does not inject a real `getattrlistat()` syscall error and observe that `fgetattrlist()` is actually called. This remains a diagnostic coverage limitation, not a demonstrated parser memory-safety defect.
- The diagnostic C output strings in `print_path_api_flags()` contain escaped backslash-n sequences that are printed literally; exact macOS runner output in run #49278717126 shows multiple `getattrlistat`/`fgetattrlist` records concatenated with literal `\\n`. This is a non-security log-formatting defect that should be corrected for readable evidence.
- No new direct Rust parser out-of-bounds or attrreference field-offset defect was confirmed in this scoped review. The C framing omission and log-formatting issue remain review findings; no authorization interpretation is added.

### Exact-head CI and dependency status

- Exact-head Rust Core Tests lookup and combined-status lookup for PR #107 head `aa6b99f...` returned no workflow runs and no status contexts. **PR #107 exact-head CI is UNVERIFIED.** Historical successful runs are not transferable to this head.
- PR #106 current head is `fd2c319db1ae81026ed2e7be86b94120c8ba55c6`. Its exact-head Rust Core Tests run [#49278717126](https://github.com/Veeresh-11/Loco-Agent/actions/runs/49278717126) completed successfully on Ubuntu, macOS and Windows. The macOS job compiled and executed the native C probe and returned-flags harness; the macOS nested APFS fixture was prepared, verified, and detached successfully. This validates PR #106's head/workflow only, not PR #107's different Rust adapter source.
- PR #107 declared base `8c4a2d0bced52c76fa528a3aab2ecc13328a3cde`; compare to its current head reports 40 ahead / 0 behind with merge base equal to that declared base. However, current PR #106 head `fd2c319...` compared with PR #107 head `aa6b99f...` is diverged 33 ahead / 8 behind, merge base `c3f35dae2c628ff795869f7c62f26fb38913de2f`. PR #107's declared base is stale relative to the live PR #106 branch. Aggregate compare counters do not establish ordered-parent preservation, unique-commit completeness or a conflict-free resolved tree.
- PR #107 current head compared with PR #176 head `8df06baccfd1f7b4c244a971735d67305c5014ea` is diverged 39 ahead / 33 behind, merge base `c3f35dae...`. PR #176 contains the later C 8-byte framing predicate and broader fixture harness, but it is not a verified descendant/resolved-tree replacement for #107.
- PR #107 has no formal review submissions or inline review threads in the current GitHub review listing. Independent macOS-native security approval remains absent. Issue #74 and the SF_FIRMLINK/SF_NOUNLINK discrepancy remain unresolved.

**Disposition:** scoped Rust parser review is complete for this head, with C diagnostic framing/logging findings and a syscall-injection coverage limitation. Keep PR #107 open/draft and unaccepted. Require a targeted C diagnostic correction, exact-head Rust Core Tests, current #106/#107 ordered-parent and unique-commit/resolved-tree reconciliation, and independent macOS-native security review. Do not merge, rebase, retarget, force-update or delete branches.


## PR #107 C diagnostic follow-up — framing, output and descriptor-query test seam — 2026-12-15

Implemented a targeted diagnostic-only follow-up on the PR #107 branch after the scoped review above:

- Added `bulk_record_boundary_valid()` to the C probe and applied it in the `getattrlistbulk` record loop. The C loop now requires every record start to be 8-byte aligned and every non-final record length to preserve the next aligned start, while allowing the unpadded final record.
- Added synthetic tests for the valid unpadded final record, rejection of an unpadded non-final record, acceptance of an aligned non-final record, and rejection of an unaligned record start.
- Refactored descriptor-query continuation through the same production callback used by `print_path_api_flags()`. The harness now opens a real test directory descriptor, injects a path-API error/omitted/malformed result state, and verifies whether the production descriptor-query callback actually invokes its injected `fgetattrlist` function. The callback test confirms invocation after syscall error and omitted flags, and no invocation after malformed successful data. This tests the branch/control flow with a stubbed `fgetattrlist`; it is not a real kernel `getattrlistat()` failure injection.
- Corrected the C diagnostic output strings so they emit actual line breaks rather than literal backslash-n text.
- No production Rust adapter behavior or firmlink authorization semantics were changed. The Rust adapter source blob remains `9a8cc4d3bcde2bafca6077b5e2b7fab4f23c18eb`. Updated C source blob is `098d29440832896a3f41e7189b87a71a09b003c2`; updated C harness blob is `7550bfc30a352b5480a413823c02057f83f1c7f2`; workflow blob remains `3d4def04b73176593fe191e3ee748119a91146fb`.
- Exact-head Rust Core Tests lookup at source head `71127531407bab487e6f1353a1ff59d7167284c0` returned no pull_request or push runs; combined status returned no contexts. **The new C framing/continuation changes are implemented but CI-UNVERIFIED.** The available GitHub actions interface in this pass did not expose a workflow-dispatch action, so no run was fabricated or treated as successful.
- Keep PR #107 open/draft. Before accepting this follow-up, require strict macOS clang compilation, synthetic fixture execution, exact-head Rust Core Tests and inspection of native probe/APFS setup-test-teardown logs. The stale #106 base, ordered-parent/unique-commit/resolved-tree reconciliation, issue #74 and independent macOS-native security review remain blockers.

## PR #107 C diagnostic current-head review — 2026-12-15

Re-fetched current source blobs at PR #107 head `d773e7da4ab77554520f167db210e5a72f060118`:
- Rust adapter `9a8cc4d3bcde2bafca6077b5e2b7fab4f23c18eb`.
- C probe `098d29440832896a3f41e7189b87a71a09b003c2`.
- C synthetic harness `7550bfc30a352b5480a413823c02057f83f1c7f2`.
- Rust Core Tests workflow `3d4def04b73176593fe191e3ee748119a91146fb`.

### Review result
- The Rust bulk parser enforces the 64 KiB record limit, returned-attribute requirements, optional per-entry error, checked/aligned attrreferences, reserved fixed fields, payload disjointness, exact NUL termination, absolute no-dot/no-parent paths, and 8-byte batch record framing (including the unpadded final-record exception).
- The C diagnostic loop now uses the same 8-byte batch record-start/non-final-length predicate. The returned-bitmap-aware flag decoder distinguishes present/omitted/malformed and avoids reading an omitted field. The descriptor-query callback runs after path syscall failure or omitted flags and stops after malformed successful data. Diagnostic output line endings are corrected.
- The synthetic C harness executes the callback with a real opened directory descriptor and a stubbed `fgetattrlist`, and verifies returned/omitted/truncated flag cases plus 8-byte framing cases. This closes the prior gap where only the policy helper was exercised.
- No new direct memory-safety or diagnostic-decoding defect was confirmed in this scoped review. This does not establish firmlink authorization or same-volume containment.

### Validation and acceptance
- Exact-head Rust Core Tests for `d773e7d...`: no run returned; combined commit status: zero contexts. **Strict macOS clang and the current synthetic fixture harness remain unverified on this exact head.**
- Formal PR review submissions and inline threads: zero. Independent macOS-native review absent.
- Current #106 → #107 compare: 42 ahead / 11 behind, diverged at `c3f35dae2c628ff795869f7c62f26fb38913de2f`; #107 declared base is stale. Require Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation.
- Issue #74 remains open. Hosted `SF_NOUNLINK` observations and no-firmlink-path differences must not be treated as `SF_FIRMLINK` authorization.

**Disposition:** scoped current-source review complete; CI, ancestry, issue #74 and independent review remain blockers. Keep PR #107 open/draft and all macOS workspace snapshot capability gates closed.

## PR #107 current-head Rust parser review — 2026-12-15

- Re-fetched PR #107 at current head `80f25c397c1ad380ab41fd600f2fc162e8d10117`, declared base PR #106 older head `8c4a2d0bced52c76fa528a3aab2ecc13328a3cde`. Current Rust macOS adapter blob: `9a8cc4d3bcde2bafca6077b5e2b7fab4f23c18eb`; C probe blob: `098d29440832896a3f41e7189b87a71a09b003c2`; C synthetic harness blob: `7550bfc30a352b5480a413823c02057f83f1c7f2`; workflow blob: `3d4def04b73176593fe191e3ee748119a91146fb`.
- Reviewed the full current Rust parser/capture path and relevant tests. Parser validates required returned attributes, optional per-entry error, checked signed attrreference offsets, 4-byte reference/payload alignment, minimum fixed-field placement, payload bounds and non-overlap, exact NUL termination, absolute paths without dot/parent components, record size cap, and 8-byte batch framing with the unpadded-final-record exception. The caller requests `ATTR_CMNEXT_NOFIRMLINKPATH` and uses `FSOPT_ATTR_CMN_EXTENDED`; it opens a fresh directory file description for each scan and bounds total scanned entries.
- Capture path preflights each component against the descriptor-derived no-firmlink path, opens components with `O_NOFOLLOW`, checks APFS filesystem identity and descriptor path containment, rejects non-regular/hardlinked files, bounds reads, compares before/after metadata, and binds the returned bytes into the snapshot contract. Raw flags are retained as diagnostic metadata only and are not used as authorization.
- The Rust synthetic fixtures cover valid entries with/without optional per-entry error, unpadded final records, aligned/non-final framing, maximum/oversized name payload, truncated/oversized records, name/path reference overlap, malformed offsets/references, terminators, absolute-path checks, entry errors and additional malformed cases. The C probe/harness carries the corresponding 8-byte framing and returned-flags protections.
- No new direct out-of-bounds read, offset arithmetic, or field-order defect was confirmed in this scoped source review. The parser fails closed on malformed or omitted required entry data; this may reject a directory containing an unrelated entry with a nonzero error or omitted requested attribute, which is conservative availability behavior rather than an authorization bypass.
- Exact-head Rust Core Tests lookup for `80f25c3...` returned 0 runs; no exact-head push run was returned. **Current-head CI is UNVERIFIED.** Do not transfer PR #106's successful run to this divergent branch. No formal review submissions or inline threads were found.
- PR #107 is open/draft/non-mergeable. It is 50 commits ahead / 0 behind its declared old base `8c4a2d0...`, but comparison against current PR #106 head `4aaeae14...` is diverged (43 ahead / 11 behind, common base `c3f35dae...`). The GitHub comparison API does not prove the correct final resolved tree or unique-change preservation. Keep Git-enabled parent/unique-commit/resolved-tree reconciliation outstanding.
- Issue #74 remains unresolved. The observed `SF_NOUNLINK` and no-firmlink path results must not be converted into an `SF_FIRMLINK` authorization signal. Independent macOS-native security review remains absent.

**Disposition:** scoped current-head source review complete with no confirmed new defect; exact-head CI, ancestry/resolved-tree reconciliation, issue #74 and independent native review remain blockers. Keep PR #107 open/draft; do not merge or close it.


## PR #107 current-head review refresh — 2026-12-15

- Re-fetched PR #107 live head `4ac98051d5c882010aaa492c2b75d0150506c65d`. Source blobs reviewed: Rust adapter `9a8cc4d3bcde2bafca6077b5e2b7fab4f23c18eb`; native C probe `098d29440832896a3f41e7189b87a71a09b003c2`; C harness `7550bfc30a352b5480a413823c02057f83f1c7f2`; workflow `982db690ae2c9909668a97e0691bd5dc418fa239`.
- Re-reviewed parser limits and returned-attribute validation, conditional entry error handling, attrreference bounds/alignment, fixed-field reservation, name/path disjointness, exact NUL termination, absolute-path restrictions, and 8-byte batch record framing. No direct parser memory-safety defect was confirmed in this scoped review.
- Re-reviewed diagnostic probe and harness: framing validation, returned-bitmap-aware flags decoding, omitted/error continuation into descriptor query, malformed-success stop behavior, real opened descriptor callback test, and synthetic present/omitted/truncated/framing cases are present. No new direct diagnostic integrity defect was confirmed.
- Exact-head Actions lookup for `4ac98051...` returned no workflow runs; strict macOS clang/harness execution and Rust Core Tests remain **UNVERIFIED**. Do not transfer historical green runs from prior heads.
- Current compare against live #106 is 45 ahead / 12 behind, diverged at `c3f35dae2c628ff795869f7c62f26fb38913de2f`; declared #107 base is stale. Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation remains required.
- Formal reviews and inline threads: 0; independent macOS-native security review absent. Issue #74 remains unresolved. No firmlink authorization signal is inferred from flags/path observations.
- Disposition: scoped source review refreshed; exact-head CI, ancestry, issue #74 and independent security acceptance remain blockers. Keep PR #107 open/draft.


## PR #107 exact-current-head review refresh — 2026-12-22

Reviewed live PR #107 at head `a27d312234e4a806de210351bf665f8bcd51532e`. Re-fetched source blobs: Rust adapter `9a8cc4d3bcde2bafca6077b5e2b7fab4f23c18eb`; C probe `098d29440832896a3f41e7189b87a71a09b003c2`; C fixture harness `7550bfc30a352b5480a413823c02057f83f1c7f2`; workflow `982db690ae2c9909668a97e0691bd5dc418fa239`.

### Review result
- Rust parser: revalidated bounded/exact record lengths, returned NAME/FLAGS/NOFIRMLINKPATH checks, optional ATTR_CMN_ERROR handling, checked signed attrreference ranges, 4-byte reference/payload alignment, fixed-field reservation, name/path disjointness, exact NUL termination, absolute path and no dot/parent components.
- Rust batch loop: checks each record start is 8-byte aligned, non-final record lengths preserve alignment, and the final record may be unpadded. The C diagnostic loop has the corresponding start/non-final-length predicate. Existing synthetic Rust/C fixtures exercise valid and malformed framing, attrreference overlap, missing attributes, terminators, maximum name bounds and descriptor-query diagnostic continuation.
- **Finding OPEN / contract clarification:** both Rust `bulk_record_boundary_is_valid` and C `bulk_record_boundary_valid` accept any unaligned final record solely because it is last. Their comments justify an unpadded final record only when the remaining output buffer cannot fit its rounded-up padding, but neither predicate receives remaining capacity nor checks that condition. The Rust/C tests currently assert unconditional acceptance of an unpadded final record. Confirm the exact XNU/API rule and either enforce the buffer-capacity condition or document authoritative evidence that final records may always be unpadded. Add paired tests where padding would and would not fit. Do not silently broaden the exception based only on the current comments.
- The `getattrlistbulk` caller uses a 64 KiB buffer aligned by a `Vec<u64>` allocation and bounds record slices before parsing. No new direct out-of-bounds or attrreference field-offset defect was confirmed in this scoped review.
- The C harness exercises decoder and descriptor-query callback behavior with a stubbed fgetattrlist; this is not a real kernel syscall-failure injection. Treat it as a scoped test seam, not proof of kernel behavior.
- Exact-head pull_request workflow lookup for `a27d312...` returned no runs. **Exact-head CI UNVERIFIED**; historical runs on older heads do not validate this SHA. No formal review threads were returned; independent macOS-native security review remains absent.
- Current PR #106 head `a6dd6b360b2fdcf20c4a167119086fb3bbad0c3f` compared with #107 head is **diverged 46 ahead / 12 behind**, merge base `c3f35dae2c628ff795869f7c62f26fb38913de2f`. The declared base is stale. Aggregate compare data is not an ordered-parent/unique-commit/resolved-tree proof.
- Issue #74 and the documented `SF_FIRMLINK` / `SF_NOUNLINK` discrepancy remain unresolved. Diagnostic flags and no-firmlink path observations are not authorization evidence.

**Disposition:** scoped source review refreshed with the final-record padding condition as an open contract finding. Keep PR #107 open/draft/non-mergeable. Require authoritative XNU semantics, targeted fixture correction, exact-head CI, Git-enabled ancestry/resolved-tree reconciliation and independent macOS-native security review before acceptance.

## PR #107 final-record padding contract correction — 2026-12-22

- Confirmed the contract against Apple's XNU source: `bsd/vfs/vfs_attrlist.c` rounds bulk attribute records to 8 bytes only when the rounded length fits in the remaining buffer; otherwise it leaves the record unpadded. The public `getattrlistbulk(2)` man page independently specifies 8-byte-aligned record starts. Sources: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_attrlist.c and https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2.
- Corrected Rust and C framing predicates to accept an unpadded final record only when its rounded-up length exceeds the remaining output capacity. Both now reject records larger than remaining capacity and retain aligned-start/non-final-record checks.
- Replaced the unconditional-unpadded-final tests with paired cases: 60-byte final record in 64 bytes (reject; padding fits), and 60-byte final record in 60 bytes (accept; padding cannot fit). Added oversized-record rejection in both test suites.
- Source edits are prepared on `fix/macos-bulk-final-record-padding`, based on PR #107 head `493c4e27ca4d80e0a80159c169ac43f6b630884a`. This is a scoped contract correction, not a firmlink authorization change.
- Validation remains pending until the new branch's exact-head CI runs. No macOS-native execution or independent security review is claimed.

**Disposition:** the previously open final-record padding finding is addressed in source and paired fixtures; keep acceptance gated on exact-head Rust tests, strict macOS C probe/harness execution, full CI and the existing PR #107 ancestry/security blockers.


## PR #208 exact-head handoff — 2026-12-22
- PR #208 is open/draft against the exact #107 source branch; code-bearing source commit: `5c1274c54bb8072285e53e46df6d5bc5e3c7fbcf` (the PR tip subsequently advanced with evidence/tracker-only commits). The change is isolated to the Rust parser, C diagnostic probe, paired synthetic tests, this evidence record and tracker.
- Exact-head Actions lookup returned zero pull_request runs; combined status has zero contexts. Rust and native macOS test execution are therefore unverified. Do not merge based on source review alone.
- Review disposition: conditional final-record padding contract implemented with paired positive/negative capacity tests. Await exact-head CI and independent native review. Parent #107's ancestry reconciliation and issue #74 remain separate blockers.


## PR #208 native macOS strict-Clang callback signature correction — 2026-12-22

- Exact-head Rust Core Tests run #51030637589 completed Ubuntu and Windows successfully but failed the macOS job during the first strict-Clang command, before the C probe or fixture harness could execute.
- Compiler diagnostic: `fgetattrlist_call_t` was declared as `int (*)(int, struct attrlist *, void *, size_t, unsigned long)`, while the macOS SDK declares `fgetattrlist` with parameter types `int (int, void *, void *, size_t, unsigned int)`. Clang correctly rejected assignment of the SDK function to the incompatible callback pointer.
- Corrected the callback typedef to match the SDK declaration exactly: `int (*)(int, void *, void *, size_t, unsigned int)`. The call site continues to pass the same `struct attrlist *` object through the SDK's `void *` parameter; this is an ABI/type declaration correction, not a change in requested attributes or runtime behavior.
- The failure prevented strict compilation of the bulk-record probe, synthetic C harness and APFS identity probe on that head; no native probe result is claimed. Exact-head CI must be rerun and all three clang/harness steps inspected.

**Disposition:** source-level signature mismatch corrected; strict native macOS compilation and fixture execution pending on the new head.


## PR #208 second native macOS strict-Clang callback fixture correction — 2026-12-22

- Corrected-head Rust Core Tests run #51032939123 completed Ubuntu SUCCESS and Windows SUCCESS but macOS FAILED during the synthetic C fixture compilation. The production diagnostic probe itself compiled and executed first: the runner emitted the six target directory records and independent getattrlistat/fgetattrlist observations. This is diagnostic output only, not firmlink authorization evidence.
- The synthetic harness callback `counted_fake_fgetattrlist` retained the old signature `int (int, struct attrlist *, void *, size_t, unsigned long)`, while the corrected `fgetattrlist_call_t` now requires `int (int, void *, void *, size_t, unsigned int)`. Strict Clang rejected the incompatible function pointer at `scripts/macos-firmlink-record-probe-tests.c:101`.
- Updated the fake callback to use the exact typedef signature: `int (int, void *, void *, size_t, unsigned int)`. The fixture still treats the attributes argument as opaque and does not change the behavior under test. Source commit: `13599d1927de1e47166514e18c35d12565a49ed5`.
- The failed run did not execute the synthetic harness or APFS identity probe. The cleanup step ran and exited successfully. The exact new head must rerun the macOS job; inspect strict compilation of the production probe, synthetic harness, APFS probe, harness output and APFS fixture result separately.

**Disposition:** second ABI-aligned test-seam correction committed; exact-head CI pending. PR #208 remains open/draft. No native firmlink authorization or independent security acceptance is claimed.


## PR #208 macOS CI retry result and unpadded-record fixture failure — 2026-12-22

- Re-ran the cancelled macOS job `157618779905` from Rust Core Tests run `51035386759`. GitHub created retry job `157716433821`; it completed with FAILURE. Ubuntu job `157716436215` and Windows job `157618782678` completed SUCCESS. Contract Validation run `51035386696` remains SUCCESS.
- Inspected the macOS job log. Rust unit suite: 130 passed, 1 failed, 1 ignored. Failure: `macos_snapshot_adapter::tests::bulk_entry_record_parser_accepts_unpadded_final_record` at `core/loco-core/src/macos_snapshot_adapter.rs:658`; panic is `called Result::unwrap() on an Err value: InvalidRoot`. The remaining real nested APFS mount-boundary test is explicitly ignored in the Rust test binary and is handled separately by the workflow's real APFS mount setup; the job teardown detached the test image successfully.
- This is a real native macOS test failure, not a compile or environment cancellation. The failing synthetic unpadded-record fixture needs correction and rerun. Do not mark PR #208 native macOS validation passed.
- Exact current #176 and #209 pull_request workflow lookups returned no runs. #176 source/test work remains unverified by CI. #209 latest head also unverified.

**Disposition:** PR #208 Ubuntu/Windows and Contract Validation pass; macOS retry failed on the unpadded-final-record parser fixture. Investigate and fix fixture/parser semantics before another macOS retry. No merge.


## PR #208 unpadded-final-record fixture correction — 2026-12-22

- Followed up the native macOS CI failure in `bulk_entry_record_parser_accepts_unpadded_final_record`. Root cause was the synthetic fixture, not the production parser: the test truncated a fixed four bytes from a rounded record, but on the macOS ABI used by CI the generated payload length was already 8-byte aligned. The truncation therefore removed four bytes of the actual path payload, and `parse_bulk_entry_record()` correctly returned `InvalidRoot`.
- Corrected fixture payload from `/Longer` to `/LongerX`, making the unrounded payload end 7 bytes before the helper's rounded record length, and now truncate exactly those seven trailing padding bytes. Updated expected parsed path to `/LongerX`. The test now preserves the full attrreference payload and removes only synthetic trailing padding.
- Fix commit: `57edbbeffed6583cb661a6ce2966cd16863e7722`. Exact-head workflow lookup immediately after push returned no run yet; macOS rerun remains pending. Do not claim CI success until the new exact-head run completes.

**Disposition:** identified and corrected faulty test fixture truncation. Production parser unchanged. Await exact-head Ubuntu/Windows/macOS CI, especially native macOS rerun.


## PR #208 corrected-head CI and macOS retry — 2026-12-22

- Exact corrected PR #208 head: `51187b33a25f39e45816a37da91c3cd2700a5416` (includes fixture correction and evidence update). Exact-head workflow lookup returned Contract Validation run `51085339901` SUCCESS and Rust Core Tests run `51085336992` initially CANCELLED.
- Rust Core Tests jobs: macOS `157740932355` CANCELLED, Ubuntu `157740932964` SUCCESS, Windows `157740933028` CANCELLED. Requested a retry of the exact-head macOS job `157740932355`; GitHub accepted the retry. Retry result is pending. No native macOS pass claimed.
- Re-reviewed corrected fixture: `/LongerX` payload leaves exactly seven bytes of synthetic trailing padding; truncating seven bytes preserves the complete path attribute payload, then updates record length. Parser assertion expects `/LongerX`; this addresses the prior InvalidRoot caused by truncating actual payload bytes.

**Disposition:** Contract Validation passes on corrected head; Ubuntu Rust Core Tests pass; exact-head macOS retry pending; Windows job cancelled and needs a separate retry if required. Keep PR open pending full exact-head CI and native macOS review.


## PR #208 exact-head CI rerun and C probe framing review — 2026-12-22

- Latest exact-head Contract Validation run `51091469435` SUCCESS. Rust Core Tests run `51091469579`: Ubuntu job `157777264089` SUCCESS; Windows job `157777171569` SUCCESS; macOS job `157762349280` was CANCELLED. Requested retry of that exact-head macOS job; GitHub accepted and created job `157777169072`, currently QUEUED. Native macOS result remains pending.
- Re-reviewed changed C probe `scripts/macos-firmlink-record-probe.c` at blob `ea72d9f4816f37114dde5034f4df01ef31ce5f27`: bulk loop validates header availability, minimum/maximum record length, cursor 8-byte alignment, non-final record alignment and final unpadded exception only when rounded padding cannot fit; increments cursor by declared record length; per-record parser bounds-checks attr references, NUL termination and name/path non-overlap. `read_returned_flags` validates returned length and uses returned bitmap; descriptor query is attempted after path syscall errors or omitted flags, but not after malformed successful result. No new source defect identified in this pass. This is a source review only, not native runtime validation.
- Branch inventory refreshed: 211 live entries, 211 unique, zero missing from tracker. **All branches reviewed: NO.** Full individual branch review/ancestry and independent approval remain incomplete.

**Disposition:** exact-head Contract Validation, Ubuntu and Windows pass; macOS retry queued. C probe source review completed for the changed framing/attribute parsing path; native macOS validation remains pending. No merge.


## PR #208 macOS retry — 2026-12-22

- Re-ran only the cancelled macOS job from Rust Core Tests run `51096048062` using GitHub's per-job rerun. GitHub accepted the retry.
- Latest job inventory: macOS job `157807841185` has no terminal conclusion yet (in progress); Ubuntu `157807843288` SUCCESS; Windows `157807922736` SUCCESS. Contract Validation run `51096048101` SUCCESS.
- This is an active retry, not a native validation pass. Inspect the terminal job and logs before changing status.


## PR #208 second macOS retry — 2026-12-22

- Refreshed exact current PR head: `6fd2e7c09028799b5c4ce9c1fb2ae4178bdde551` (this head includes security evidence update).
- Exact-head Contract Validation run `51104769554` SUCCESS. Exact-head Rust Core Tests run `51104769609` concluded FAILURE because macOS job `157809108684` was CANCELLED; Ubuntu `157809109399` SUCCESS and Windows `157809109629` SUCCESS. This was a cancellation, not a test failure.
- Requested another retry of macOS job `157809108684`; GitHub accepted. Retry result is pending. Native macOS validation remains unverified.
- The prior retry job `157807841185` is now terminal CANCELLED. Do not report either as passed.


## PR #208 repeated macOS cancellation — 2026-12-22

- Exact-head Contract Validation `51108936561` SUCCESS. Rust Core Tests `51108936418`: Ubuntu `157823781639` SUCCESS; Windows `157823782074` SUCCESS; macOS `157823781283` CANCELLED. Earlier retry jobs also cancelled. macOS job logs were unavailable (BlobNotFound), so cancellation root cause is not established.
- Reviewed current workflow concurrency setting `cancel-in-progress: true`; a newer same-ref workflow run can cancel an active run, but there is no log evidence proving it caused these cancellations. Keep this as a workflow risk, not confirmed cause.
- Native macOS validation remains unverified.


## PR #208 current-head review and macOS CI retry — 2026-12-26

- Re-fetched PR #208 head `91df48f121b9e811163ff9a6061a8bfc40b12a7c` and reviewed current C probe, C parser fixtures and Rust adapter test changes. The C framing predicate rejects unaligned starts, unaligned non-final records, oversized records, and unaligned final records when rounded padding fits; it accepts an unaligned final record only when rounded padding cannot fit in remaining capacity. The C fixture suite exercises these cases. No new blocking defect found in this scoped framing review.
- Prior exact-head Contract Validation #51116374313 passed. Rust Core Tests #51116374330 had Ubuntu and Windows success but macOS job `157850009807` was cancelled. Re-ran the cancelled macOS job; latest jobs fetch shows macOS job `160615125314` queued, Ubuntu/Windows remain successful. This is pending, not a native macOS pass.
- PR remains open/draft; review-thread endpoint returned no inline threads. Native macOS review and independent security approval remain outstanding.


### Follow-up poll — 2026-12-26

- Retried macOS job `157850009807`; replacement job `160615125314` transitioned from queued to **cancelled**. Ubuntu and Windows remained successful. Attempt to retrieve cancelled-job logs returned GitHub `BlobNotFound`, so the cancellation reason cannot be established from available logs. No macOS native pass is claimed. The retry therefore did not complete the platform gate; investigate cancellation source/runner availability and obtain a completed macOS run.


## PR #208 / #209 conditional final-record padding source review — 2026-12-27

### PR #208 — Rust + C padding fix
- Reviewed current PR #208 head `f7d87b9eadf2df6e457225fa16e9668af0d329b7`, including `core/loco-core/src/macos_snapshot_adapter.rs`, `scripts/macos-firmlink-record-probe.c`, `scripts/macos-firmlink-record-probe-tests.c`, and the evidence/tracker deltas.
- The framing predicate rejects unaligned starts and records larger than remaining capacity; accepts aligned record lengths; rejects unaligned non-final records; and permits an unaligned final record only when checked round-up to 8 bytes exceeds the remaining capacity. Rust and C tests use paired capacity values and oversized-record controls.
- The Rust malformed fixture was adjusted to use a longer NUL-terminated path so truncation removes only synthetic record padding, not the attrreference payload.
- Exact-head Contract Validation run `51948997051` passed. Rust Core Tests run `51948997066`: Ubuntu and Windows passed; macOS job `160616427138` was cancelled. Strict macOS Clang/harness/APFS execution remains unverified on this head. No macOS pass is claimed.
- No formal review submissions/inline threads returned. Independent macOS-native review remains pending.

### PR #209 — separate diagnostic parser path
- Reviewed current PR #209 C predicate and fixtures plus workflow teardown corrections. The tests cover both conditional final-record capacity states, unaligned non-final rejection, oversized records, parser-level boundary handling and fail-visible fixture cleanup. No new defect confirmed in this scoped review.
- PR #209 exact-head workflow lookup returned no runs; CI is unverified. No formal review submissions/inline threads returned.
- PR #176 → #209 compare is diverged 8 ahead / 33 behind at merge base `be9cc1c2cf2529be7ab802e2a9523f4437745556`; a Git-enabled ancestry/unique-commit/resolved-tree audit is required before integration. This review does not imply a safe rebase or merge.

**Disposition:** scoped framing source review complete; #208 macOS CI and #209 exact-head CI remain unverified. Issue #74 and independent macOS-native security review remain open. Both PRs remain draft/open; no firmlink authorization signal is established.


## PR #208 CI concurrency cancellation guard — 2026-12-27

- Rechecked PR #208 current head and the inherited Rust Core Tests workflow after repeated macOS matrix cancellations. The branch still had `concurrency.cancel-in-progress: true`, which permits a newer run on the same ref to cancel an active native matrix. This is a plausible cancellation mechanism, not proof of the cause of any particular prior cancellation.
- Changed the PR #208 workflow to `cancel-in-progress: false`, with a comment preserving active native OS matrix jobs. Commit/current PR head `320fb77bc0249dadba66815b2c14fe5ea3dfc4b3`; workflow blob `f01ae2b0303bc549608738be1abdfe03b4fae91b`. Re-fetched workflow and PR metadata to verify exact head and setting.
- Exact-head pull_request workflow lookup returned no run immediately after push. No CI pass claimed. The prior exact-head matrix at `f7d87b9...` had Ubuntu/Windows success and macOS cancelled; it does not validate this workflow change. Keep PR #208 open/draft pending fresh exact-head Contract Validation and all native matrix jobs, including macOS strict Clang, C harness and APFS probe logs.


## PR #208 macOS CI failure and follow-up fixes — 2026-12-27

- Exact-head Contract Validation run `52062022533` succeeded. Rust Core Tests run `52062022555`: Ubuntu passed, Windows passed, macOS failed. Inspected macOS job `160978695192` logs (macOS 26 arm64). Rust unit tests: 130 passed, 1 failed, 1 ignored. Failure: `bulk_entry_record_parser_accepts_unpadded_final_record` asserted `record.len() % 8 == 4`, but the fixture truncates seven bytes from an 8-byte-aligned record, so the actual remainder is 1. This is a test expectation defect, not evidence of a production parser failure. Strict C compile/harness and APFS boundary validation were not reached because the Rust test step failed.
- Corrected the assertion and message in `core/loco-core/src/macos_snapshot_adapter.rs`; commit `8df17ac85680be16ad7462c4fc394ce8862f3eba`. The same review of the actual macOS cleanup log exposed the branch still used `set +e`, ignored `hdiutil detach` failure and unconditionally deleted the sparseimage. Replaced it with fail-closed detach/recheck/preserve semantics in workflow commit `dae8c8e29885a8b051154aa1260bf5dd20ccfdb2`.
- Re-fetched source and workflow: Rust blob `09a26a47bce1658a3715455addfc0726f79dadeb`; workflow blob `7adf6a3fbe7333c380f90b572e7a73e9e9b62a55`. PR current head after source/workflow fixes `dae8c8e29885a8b051154aa1260bf5dd20ccfdb2`. Exact-head workflow lookup returned no run yet; fix not CI-validated. Contract Validation success on prior head does not validate this new head.
- Existing cancellation guard `cancel-in-progress: false` remains in workflow. Prior macOS job used the merge ref and stable toolchain inherited from this branch; this PR branch is not the newer PR #199 pinned-toolchain branch. No independent macOS security approval.


## PR #208 corrected-head native CI validation — 2026-12-27

- Exact current PR head `baf26973b02fadf796a8dcdd6a76750e8072d03c` completed Contract Validation run `52063104447` SUCCESS and Rust Core Tests run `52063104347` SUCCESS. Job IDs: Ubuntu `160980542807`, Windows `160980543018`, macOS `160980543051`; all completed successfully.
- Inspected all three job logs. macOS 26 arm64: Rust core tests 131 passed, 0 failed, 1 ignored; the ignored nested APFS test was separately executed and passed (1 passed). Returned-attribute C diagnostic tests passed; native APFS probe emitted volume identity records; the native nested APFS mount fixture was created, the test `rejects_nested_apfs_volume_mount` passed, and hardened detach cleanup ran. The job completed successfully, so the corrected test assertion and fail-closed APFS cleanup are validated on this exact head. Ubuntu/Windows also passed their native mount-boundary fixtures and cleanup.
- This establishes CI/native-runner validation for PR #208, not independent security approval and not approval to merge. PR #208 remains open; no integration action taken.
