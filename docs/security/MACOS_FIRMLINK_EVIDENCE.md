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


## Current-head scoped review — PR #175 macOS bulk-record parser (2026-12-05)

Reviewed PR #175 at exact head `53d9285c7b1410431c095b786f9e1434473ef6c9`; review comment #6201879012. No blocking defect was found in the scoped parser/request correction. The live `getattrlistbulk` request sets `ATTR_CMNEXT_NOFIRMLINKPATH` in `attrs.forkattr` and uses `FSOPT_ATTR_CMN_EXTENDED`, matching the parser's required returned bitmap. The parser checks record/reference/cursor arithmetic, signed offsets, alignment, payload bounds/overlap, returned attributes, per-entry errors and NUL termination.

Exact-head Rust Core Tests [run #46455375665](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46455375665) passed Ubuntu, macOS and Windows. The macOS job compiled the C probe with strict clang flags and executed it; logs contain native observations for Users, Library, System, private, Applications and usr. Nested APFS fixture preparation, boundary verification and cleanup passed.

The declared parent branch advanced by one documentation-only commit; PR #175 is 1 ahead / 1 behind and diverged at the previous base, though GitHub reports mergeable=true. The descendant PR #176 adds independent descriptor-query continuation after path API errors and synthetic parser fixtures. This remains diagnostic-only; issue #74 and independent native security review are still acceptance gates.


## PR #174 unaccepted request/parser mismatch — current-head recheck (2026-12-05)

At PR #174 exact head `8efafe468260b6a9edfa54132a2225b117cd3c57`, the parser requires the returned `ATTR_CMNEXT_NOFIRMLINKPATH` attribute, but the live `getattrlistbulk` request does not set `attrs.forkattr` and calls the API with options `0`, not `FSOPT_ATTR_CMN_EXTENDED`. This request cannot satisfy the parser's no-firmlink path requirement. Review comments #6201885925 and #6201886908 record the blocking finding. No exact-head native CI is present.

Descendant PR #175 corrects both request settings. PR #174 remains unaccepted/superseded; do not merge. The live parent advanced by one commit in the macOS snapshot adapter, leaving this branch 1 ahead / 1 behind and diverged, although GitHub reports mergeable=true. Keep it open pending final unique-diff/ancestry audit; no branch or PR closure is authorized in this pass.



## Current-head review refresh — PR #175 bulk-record parser (2026-12-05)

Reviewed PR #175 at current head d7f20b071b55ef70ee2dd1984aecf27e35246554; review comment #6202146121. Current head is documentation-only after tested code head 53d9285c7b1410431c095b786f9e1434473ef6c9. The bulk request sets the required returned/common attributes, NOFIRMLINKPATH fork attribute and FSOPT_ATTR_CMN_EXTENDED. The parser handles optional per-entry errors and validates checked/signed offset arithmetic, 4-byte reference/payload alignment, bounds, NUL termination, payload overlap and cursor progression. The name bound is NAME_MAX * 3 + 1 (766 bytes on Darwin).

Exact code-head Rust Core Tests #46455375665 passed Ubuntu/macOS/Windows; macOS strict clang, native probe, nested APFS setup, boundary verification and cleanup passed. The live base advanced by one docs-only commit to bee16c6261bbe614010d407626f3b8b8292bd586; PR #175 is 3 ahead / 1 behind and diverged at c3f35dae2c628ff795869f7c62f26fb38913de2f. GitHub reports mergeable=false. Reconcile the evidence-doc overlap before integration. This remains diagnostic-only; issue #74 and independent native security approval remain open.


## PR #175 exact-current-head review — diagnostic bulk-record parser — 2026-12-14

- Reviewed PR #175 at live head `8e27b53a034ff23e897b294ff888eef5a9330894`; inspected both changed paths.
- The live request sets `ATTR_CMN_NAME` and `ATTR_CMN_FLAGS`, requests `ATTR_CMNEXT_NOFIRMLINKPATH` in `forkattr`, and uses `FSOPT_ATTR_CMN_EXTENDED`. This corrects the earlier PR #174 request/parser mismatch.
- Parser checks include checked size arithmetic, returned attribute mask, optional `ATTR_CMN_ERROR`, nonzero entry errors, fixed-field ordering, signed offsets, 4-byte alignment, payload bounds, exact NUL termination, absolute no-firmlink path and name/path non-overlap. No new direct parser memory-safety or field-offset defect was confirmed in this scoped diff.
- The probe remains diagnostic-only; it does not treat `SF_NOUNLINK`, path differences or firmlink-map membership as authorization.
- Exact current head `8e27b53a034ff23e897b294ff888eef5a9330894`: no `pull_request` or `push` Rust Core Tests run was returned. The PR's cited run #46455375665 is for earlier code head `53d9285c7b1410431c095b786f9e1434473ef6c9`, not this live head. Exact-head CI is **UNVERIFIED**.
- Compared with live PR #106 base branch: 4 ahead / 7 behind, diverged at `c3f35dae2c628ff795869f7c62f26fb38913de2f`; GitHub reports non-mergeable. PR #176 carries descendant synthetic parser/framing and returned-flags fixes; those changes are not assumed to exist in #175. Git-enabled unique-commit/resolved-tree reconciliation is required.
- Scoped review submitted as [review #6329617183](https://github.com/Veeresh-11/Loco-Agent/pull/175#pullrequestreview-6329617183). Independent macOS-native security review remains absent; issue #74 remains open.
- **Disposition:** keep PR #175 open/draft and diagnostic-only. Require exact-head Rust CI, ancestry/resolved-tree reconciliation with #106/#176, and independent macOS-native security review. No merge/rebase/retarget/force-update/branch deletion.


## PR #175 exact-current-head follow-up — 2026-12-15

- Re-fetched PR #175 current head `553a3acb54ad9f42b403916dcb5a298f1beaf2e6`. Compared with previously reviewed source head `8e27b53a034ff23e897b294ff888eef5a9330894`, this head is exactly one commit ahead and the only changed path is this evidence document (+12 lines); the C source blob remains `1a90803f6a5a0b4df6441f347d59a7c6bfa6a649`. Therefore the prior source findings remain current; no new source fix is present.
- Rechecked `scripts/macos-firmlink-record-probe.c`: the bulk loop validates the 4-byte header, record minimum, remaining-buffer bound and checked cursor addition, but does not validate 8-byte record-start alignment or non-final record-length alignment. This is the previously identified actionable record-framing gap (review #6329915733 / #6329617183 follow-up context): a malformed non-final record can leave the next record cursor unaligned even though the parser continues. The later PR #176 branch has `bulk_record_boundary_valid()` and synthetic cases for valid unpadded final records, rejection of unpadded non-final lengths, aligned next starts and unaligned starts; those changes are not present in this PR #175 source blob.
- The request/parser attribute contract remains corrected relative to PR #174: NAME/FLAGS/ERROR requested, NOFIRMLINKPATH in `forkattr`, `FSOPT_ATTR_CMN_EXTENDED`; the parser validates returned required attributes, optional entry errors, checked/signed attrreference offsets, alignment, bounds, exact NUL termination, absolute path and payload non-overlap. The probe remains diagnostic-only.
- Exact-current-head Rust Core Tests lookup for `553a3ac...` returned no pull_request runs; exact-head CI remains UNVERIFIED. The prior #46455375665 pass applies to older code head `53d9285...` only.
- Compare from prior head `8e27b53...` to current `553a3ac...` is one commit ahead / zero behind, docs-only. The current PR is still divergent/non-mergeable against the live #106 base (per prior comparison, 4 ahead / 7 behind); #176 contains the record-framing fix and test harness, but source-level differences and compare counts are not a parent-chain/resolved-tree proof. No independent macOS-native review; issue #74 remains open.

**Disposition:** PR #175 remains unaccepted due to the missing 8-byte bulk-record framing checks, no exact-head CI, divergent stack and absent independent macOS-native review. Keep open/draft; do not merge or close it. Preserve the #176 framing correction and fixtures in any eventual reconciled tree.


## PR #175 follow-up source review — 2026-12-15

Reviewed current PR #175 branch source blob `1a90803f6a5a0b4df6441f347d59a7c6bfa6a649` and compared it directly with PR #176 parser source blob `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`. PR #175's live branch head is `8840ecf608760453789d80bc2f7dc5ea6c91e339`; the head update since its prior source review is documentation-only.

### Findings on PR #175
1. **Outer record framing:** the bulk loop validates minimum record size, remaining-buffer bounds and checked cursor addition, but omits 8-byte record-start alignment and 8-byte alignment of non-final record lengths. The next record can therefore begin at a malformed unaligned cursor. PR #176 has the 8-byte boundary predicate and fixtures for malformed non-final records, unaligned starts and the valid unpadded final record.
2. **Returned flags:** `getattrlistat` checks the returned bitmap, but returns immediately when `ATTR_CMN_FLAGS` is omitted, preventing the independent descriptor observation. In the `fgetattrlist` success path, PR #175 reads the flags word after copying the returned bitmap without checking that the flags bit is present. This can turn an omitted field into a misleading diagnostic value. PR #176's shared reader validates both returned bitmap and reported length.
3. **Independent descriptor observation:** PR #175 returns immediately on `getattrlistat()` syscall failure instead of continuing to `openat()`/`fgetattrlist()`. PR #176 implements the continuation policy and tests present/omitted/malformed states.

The request/parser pairing in #175 is otherwise aligned: the request includes NAME/FLAGS/ERROR, requests NOFIRMLINKPATH in `forkattr`, and uses `FSOPT_ATTR_CMN_EXTENDED`; parser checks required returned attributes, optional per-entry errors, checked/signed offsets, alignment, bounds, exact NUL termination, absolute path and name/path non-overlap.

### Validation / disposition
- Exact-head pull_request workflow lookup at `8840ecf608760453789d80bc2f7dc5ea6c91e339` returned zero runs; commit status is pending with zero contexts. Exact-head CI is **UNVERIFIED**. Historical run #46455375665 is for an earlier source head and does not validate this branch head.
- #175 → #176 compare is 41 ahead / 5 behind, diverged at `53d9285c7b1410431c095b786f9e1434473ef6c9`; no ordered-parent/resolved-tree proof is implied.
- Keep #175 open/draft and unaccepted. Preserve #176's framing, returned-flags and descriptor-continuation fixes in the eventual reconciled tree. This is diagnostic correctness/evidence integrity only; it does not resolve issue #74 or establish production authorization. Independent macOS-native review remains required.


## PR #175 current-head source review — 2026-12-22

- Re-fetched PR #175 live head `6c63e7d3964756f3587bdc40b987ea680945a96a`. Its C source blob remains `1a90803f6a5a0b4df6441f347d59a7c6bfa6a649`; no parser-source change is present in the current head. The branch compare against `test/macos-firmlink-extended-bulk-evidence` is diverged (7 ahead / 12 behind; merge base `c3f35dae2c628ff795869f7c62f26fb38913de2f`). The live base ref has moved, so the declared parent SHA and resolved tree need Git-enabled reconciliation.
- Re-reviewed the bulk parser loop: it checks the record minimum, remaining buffer and checked cursor addition, but does not require an 8-byte-aligned record start or an 8-byte-aligned non-final record length. This remains a framing defect.
- Re-reviewed the path/descriptor diagnostic: a `getattrlistat` syscall error returns before the independent `openat`/`fgetattrlist` sample; an omitted `ATTR_CMN_FLAGS` also stops continuation. The successful `fgetattrlist` path reads the flags word after the returned bitmap without proving that `ATTR_CMN_FLAGS` was actually returned and that the reported buffer length covers the field. These are diagnostic-evidence integrity defects; they do not establish production authorization.
- Descendant PR #176's current source blob `3a42111932ef917a0aac2c792c7d1d1cbc99bc45` contains the returned-bitmap/length-aware `read_returned_flags` helper and continuation to descriptor observation after syscall error or omitted flags. It also contains 8-byte start/non-final framing checks and synthetic fixtures. PR #209 is a separate follow-up based on the #176 branch that tightens the final-record exception to allow omitted padding only when rounded padding cannot fit. These descendant changes are not present in #175's source blob.
- PR #176's current workflow blob `13d39930f4b6b1ec4a5ec816c73e15a334c172e2` contains fail-visible Windows VHDX, Linux bind/ext4 and macOS APFS cleanup logic, but PR #175's workflow is not part of its two-file diff. The #176 branch therefore carries the broader parser/fixture/workflow corrections; do not duplicate those commits into #175 or assume that branch ancestry is reconciled.
- Exact-head validation for #175's current SHA was not established in this pass. The historical successful CI recorded above applies to an older code head only. No independent macOS-native security approval is present; issue #74 remains unresolved.

**Disposition:** PR #175 still has three confirmed source-level diagnostic gaps (bulk framing; returned-flags validation; descriptor continuation). The fixes are present in the #176 descendant line and #209 follow-up, but the branches are diverged and not yet reconciled. Keep #175 open/draft pending unique-commit/resolved-tree audit and explicit disposition; do not merge it independently or claim that the child fixes are inherited.


## PR #175 / #176 ordered-parent reconciliation refresh — 2026-12-22

- Re-fetched current PR heads: #175 `28d8e6923dc8390334779ff50c272f3730a04e43` (first parent `6c63e7d3964756f3587bdc40b987ea680945a96a`); #176 `be9cc1c2cf2529be7ab802e2a9523f4437745556` (first parent `4197fa913208dfebbf80a859c6b2a20963f3303f`). #176's declared base is `53d9285c7b1410431c095b786f9e1434473ef6c9`, not #175's current head.
- GitHub compare confirms #175 declared base `c3f35dae2c628ff795869f7c62f26fb38913de2f` → current head is 8 ahead / 0 behind (merge base equals declared base). #176 declared base `53d9285c7b1410431c095b786f9e1434473ef6c9` → current head is 46 ahead / 0 behind. Comparing current #175 head to current #176 head is **diverged: 46 ahead / 7 behind**, merge base `53d9285c7b1410431c095b786f9e1434473ef6c9`.
- Therefore #176 is not a child of the current #175 tip. The #175 current head contains seven commits not in #176's merge-base line; #176 has 46 commits on its own line. The compare result's file summary is not a resolved-tree proof, and commit-count arithmetic must not be used to choose cherry-picks. Preserve each unique source/workflow/test change and explicitly reconcile the ordered parents and final tree before integration.
- The #176 C final-record padding gap remains present in its current source; PR #209's capacity-aware fix is based on #176's current head and is a separate descendant. Do not close #175/#176 or merge either stack until the source fixes and parent order are reconciled and independent review is recorded.

**Disposition:** ancestry divergence confirmed; no merge or close action. Continue Git-enabled commit/tree reconciliation with exact parent and tree SHAs, then rerun exact-head CI on the resulting candidate.


## PR #175 exact-current-head review refresh — 2026-12-27

- Re-fetched PR #175 current head `6f1d497ded1e4a8dc8fafd4e975c723e9097e907`, full changed-file list (C diagnostic probe + evidence document), formal reviews and inline threads. Source blob is `1a90803f6a5a0b4df6441f347d59a7c6bfa6a649`, identical to the previously reviewed source blob; current head adds documentation-only changes to the evidence file. No exact-head pull_request workflow run returned for this head; CI remains unverified. No independent review submission or inline thread is present; existing reviews are author-associated COMMENTED notes.
- Reconfirmed three source gaps in the unchanged C source:
  1. `getattrlistbulk` cursor loop checks minimum/remaining lengths and checked cursor addition but has no 8-byte record-start or non-final record-length alignment predicate.
  2. `getattrlistat` syscall failure returns immediately; the independent descriptor query is therefore not performed on that path. The same early return occurs when returned flags are omitted.
  3. `fgetattrlist` validates the returned buffer length and copies the returned bitmap, but copies/reports the flags field without requiring `returned.commonattr & ATTR_CMN_FLAGS`.
- Descendant PR #176 contains the returned-bitmap/length-aware flags helper and descriptor continuation; PR #210 carries the capacity-aware 8-byte framing predicate and C fixtures on the #176 line. Those fixes are not in PR #175's unchanged source blob. Do not transfer descendant CI to this branch.
- Compare PR #175 current head → PR #176 current head `248519572c630ca053194d38d7e0ef050b91ebb7` is divergent 80 ahead / 8 behind at merge base `53d9285c...`; full tree/ordered-parent reconciliation remains required. Keep PR #175 open/draft; diagnostic-only; issue #74 and independent macOS security review remain open.
