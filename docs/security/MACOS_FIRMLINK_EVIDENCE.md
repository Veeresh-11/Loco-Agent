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

## Review follow-up — fgetattrlist returned-attribute validation — 2026-12-01

Scoped review of the path-API diagnostic in PR #106 found an asymmetry: the `getattrlistat` branch checks the returned attribute bitmap for `ATTR_CMN_FLAGS` before reading the flags word, but the `fgetattrlist` branch only checks the reported buffer length and then reads the next 4 bytes unconditionally. A sufficiently long result with `ATTR_CMN_FLAGS` omitted could therefore be printed as a flags value even though the field was not returned.

Follow-up: require `returned.commonattr & ATTR_CMN_FLAGS` in the `fgetattrlist` branch before copying/printing the field; otherwise report `flags=NOT_RETURNED`. This is a diagnostic evidence-integrity issue, not a production authorization signal. Review finding posted in PR #106 comment [#7298334650](https://github.com/Veeresh-11/Loco-Agent/pull/106#issuecomment-7298334650). Keep issue #74 open and do not infer `SF_FIRMLINK` from `SF_NOUNLINK`.


## PR #106 current-head review refresh — 2026-12-09

Reviewed PR #106 at code head bee16c6261bbe614010d407626f3b8b8292bd586, including the complete three-file diff. Rust Core Tests #46559187250 passed Ubuntu, Windows and macOS; the macOS job compiled and ran the native probe and passed nested APFS fixture preparation, boundary test and cleanup.

**Branch-local finding remains open:** the fgetattrlist success path reads the flags word after checking only the buffer length; it does not first require returned.commonattr & ATTR_CMN_FLAGS. This can misreport bytes as flags when the attribute was not returned. The current branch still contains this defect; it is diagnostic evidence-integrity, not a production authorization bypass. Keep the probe output non-authoritative for this field until fixed.

The shared `read_returned_flags` correction is now present in the live PR #106 source branch as well as PR #176. A 2026-12-14 source re-fetch at PR #106 head `75e1cba6b4c099bd10c74a5288bdb5df3830d3ec` found the helper in `scripts/macos-firmlink-record-probe.c` (blob `60737d8f860bf5d242027f81fc9555b49ac87d37`); it validates the returned attribute bitmap and reported length before decoding `ATTR_CMN_FLAGS` for both `getattrlistat` and `fgetattrlist`, and retains the descriptor-query continuation policy. PR #176's current branch source also contains the helper (blob `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`) and adds the synthetic C fixture harness. The current PR #175 source branch does not contain this shared helper (blob `1a90803f6a5a0b4df6441f347d59a7c6bfa6a649`), so the earlier #175 stack is stale relative to this correction. Exact-head Rust Core Tests run #48341436988 passed on PR #106's inspected head; #175 and #176 exact-current-head lookups returned no runs. This is a branch-content comparison, not a Git parent-chain/resolved-tree proof; keep the ancestry audit open. The correction remains diagnostic evidence-integrity only and does not establish `SF_FIRMLINK` semantics or authorize workspace access.

PR #106 compare against feat/macos-bulk-firmlink-preflight: 13 ahead / 10 behind, diverged at 5b78582e99230302ee2936f87c60b5ff7a0d1988; GitHub reports mergeable=true. No formal review submissions/threads. This is implementation-author review only; issue #74 and independent native security review remain open.

## Follow-up — returned-attribute validation in descriptor diagnostics (2026-12-09)

A current-head review found that the `fgetattrlist` success path checked only the returned buffer length before reading the next four bytes as `ATTR_CMN_FLAGS`. Buffer length alone does not establish that the kernel returned that attribute. The probe now uses one shared `read_returned_flags` helper for both `getattrlistat` and `fgetattrlist`: it validates the fixed header and reported length, checks the returned `commonattr` bitmap before reading the flags word, distinguishes an omitted attribute from malformed/truncated data, and leaves the caller's output value unchanged when omitted.

The path-API diagnostic also continues to the independent descriptor query when the path syscall fails or the returned bitmap omits `ATTR_CMN_FLAGS`; a malformed successful response remains a hard stop. This prevents an inconclusive path observation from suppressing the descriptor observation without accepting malformed data.

Added `scripts/macos-firmlink-record-probe-tests.c`, a synthetic, host-independent harness for present, omitted and truncated flags fields, truncated returned-attribute headers, and descriptor-query continuation policy. The macOS Rust Core Tests job compiles and runs it with `clang -Wall -Wextra -Werror`.

**Validation boundary:** the source and regression harness are committed, but this update has not yet passed exact-head macOS CI. The change improves diagnostic evidence integrity only. It does not resolve the `SF_FIRMLINK` / observed `SF_NOUNLINK` discrepancy, does not establish firmlink confinement, and does not authorize workspace reads. Issue #74 and independent native security review remain open.

### Validation result — returned-flags diagnostic correction (2026-12-09)

The implementation and synthetic harness passed exact-code-head Rust Core Tests run [#48341053741](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48341053741) on code head `4be4a30818c5b9f3bbf3601835525e6bce477b07`. Ubuntu, macOS and Windows jobs all completed successfully. The macOS job compiled both the native probe and the synthetic harness with `clang -Wall -Wextra -Werror`; the returned-flags present/omitted/truncated and descriptor-query continuation fixtures passed. The native metadata probe, sandbox capability check, nested APFS volume preparation, real mount-boundary test and detach/cleanup also passed.

This validates the diagnostic parser/test change on the hosted macOS runner and the Rust matrix on this exact code head. It does not validate the documented `SF_FIRMLINK` semantics discrepancy, establish a general firmlink confinement guarantee, or replace independent native security review. The subsequent evidence-document update is documentation-only.


## PR #106 current-head parser framing review and remediation — 2026-12-15

Reviewed PR #106 at code/test head `64cb0e2f6449ed566b56d8b7d901e68fd4a3fceb`, including the native bulk-record parser and synthetic C harness.

### Finding and correction
- The outer `getattrlistbulk` loop validated minimum record size and remaining-buffer bounds but did not enforce 8-byte record-start alignment or 8-byte alignment of non-final record lengths. The inner `attrreference_t` 4-byte alignment checks do not substitute for the outer framing contract.
- Added `bulk_record_boundary_valid(cursor, record_len, is_last)`: every record cursor must be 8-byte aligned; every non-final record length must preserve 8-byte alignment; the final record may end without trailing padding.
- The parser rejects invalid framing before calling `dump_record`.
- Added synthetic cases for the unpadded-final exception, rejection of unpadded non-final records, acceptance of aligned non-final records, and rejection of an unaligned record start.
- Corrected diagnostic strings that emitted literal backslash-n sequences instead of line breaks.

### Commits and validation
- Parser change: `d31ed2f1bf4e2620c17afa5c42917c31db638096`.
- Synthetic tests: `64cb0e2f6449ed566b56d8b7d901e68fd4a3fceb`.
- Current parser/test blobs: `5e9c7335d653b2b90a94061c9b8b662693a30e35` / `0ecf952f2455f3292543631b7207dc120af15399`.
- Exact-head Rust Core Tests run [#49500425288](https://github.com/Veeresh-11/Loco-Agent/actions/runs/49500425288) was queued for code/test head `64cb0e2f6449ed566b56d8b7d901e68fd4a3fceb` at the last poll. It is not yet a pass; inspect all three jobs and the macOS strict-clang/parser/APFS teardown logs before changing the status.
- This is diagnostic parser framing/evidence hardening only. It does not resolve issue #74, explain the documented `SF_FIRMLINK` versus observed `SF_NOUNLINK` discrepancy, or establish an authorization/ancestry capability.

### Remaining gates
- PR #106 remains open/draft. No formal reviews or inline review threads are recorded; independent macOS-native security review is absent.
- GitHub reports mergeable=true against `feat/macos-bulk-firmlink-preflight`, but the branch remains divergent in the stacked history. A Git-enabled ordered-parent, unique-commit and complete resolved-tree audit is still required.
- PR #107 and #176 are separate descendants/alternatives. Do not infer that this parent fix is present in either branch until their exact current source blobs and ancestry are compared.
- Keep issue #74, same-volume firmlink evidence, supported macOS/filesystem/sandbox matrix and independent native review open.

**Disposition:** the 8-byte outer-record framing gap and malformed diagnostic line endings are source-remediated with synthetic coverage. Exact-head CI is queued/unverified; PR #106 remains draft/open and is not accepted for integration.


## PR #106 exact-current-head CI and macOS runtime review — 2026-12-15

- Re-fetched PR #106 current docs-inclusive head `4aaeae14fb8d5f97dce2af6b4b0961db99334667`; parser source blob `5e9c7335d653b2b90a94061c9b8b662693a30e35`, synthetic harness blob `0ecf952f2455f3292543631b7207dc120af15399`, Rust Core Tests workflow blob `3d4def04b73176593fe191e3ee748119a91146fb`.
- Earlier Rust Core Tests run #49500425288 for code/test head `64cb0e2f6449ed566b56d8b7d901e68fd4a3fceb` was cancelled; it is not a pass. The current docs-inclusive head has a separate exact-head run [#49500553319](https://github.com/Veeresh-11/Loco-Agent/actions/runs/49500553319), which completed SUCCESS on Ubuntu, Windows and macOS.
- Ubuntu job created and verified a real bind mount and a distinct ext4 loop-mounted filesystem; the two corresponding ignored boundary tests were explicitly invoked and passed, followed by successful detach/cleanup. Windows created a secondary NTFS VHDX mountpoint, ran the ignored secondary-volume boundary test successfully, and detached the VHDX. macOS compiled the native probe, synthetic harness and APFS identity probe with `clang -Wall -Wextra -Werror`; all synthetic framing/returned-flags/descriptor-continuation cases reported PASS; the native probe and sandbox capability check passed; nested APFS volume creation, ignored boundary test and detach/cleanup all succeeded.
- The native macOS runner again reported `SF_NOUNLINK`-related values for mapped `Users`, `Applications` and `Library` paths and the expected no-firmlink paths under `/System/Volumes/Data`; controls `System` and `usr` showed distinct raw flags. The output is diagnostic evidence only and does not explain the absence of `SF_FIRMLINK` or establish authorization semantics.
- Scoped source review of the outer bulk-record framing change found the 8-byte record-start/non-final-length predicate is applied before record parsing; the final-record unpadded exception is covered. Synthetic tests cover the valid final exception and invalid non-final framing. No new defect was confirmed in this narrow parser/test delta.
- PR #106 remains open/draft; formal review submissions and inline review threads: 0. Compare to declared base `feat/macos-bulk-firmlink-preflight` at `5b78582e...`: 23 ahead / 0 behind with base as merge base; GitHub reports mergeable=true. This does not reconcile the broader dependent PR stack. Issue #74 and independent macOS-native security review remain open.

**Disposition:** PR #106's current docs-inclusive head passed exact-head cross-platform Rust CI and the platform-specific native fixtures. Diagnostic evidence framing is reviewed; the firmlink flag discrepancy, issue #74, ancestry/resolved-tree reconciliation and independent native approval remain blockers. Keep draft/open; do not enable workspace-read capability on this evidence alone.
