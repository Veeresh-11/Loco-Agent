# Native Filesystem API Review — Snapshot Adapters

**Review date:** 2026-11-23  
**Reviewed branch:** `security/native-filesystem-api-review`  
**Review base:** PR #60, commit `92d9d75f3cb886da4849f3213f8465292fbab6cf`  
**Scope:** Static review of the current Linux, macOS, and Windows read-only snapshot adapters and their native API assumptions.

This is a source-level review, not a certification. No native VM/filesystem testing was performed as part of this document. Findings below are review conclusions and follow-up requirements; do not interpret them as proof of runtime behavior on every supported OS/filesystem.

## Executive summary

The adapters use the right general direction: retain a root directory handle, resolve each descendant relative to a held parent, reject symlinks/reparse points, bound reads, and validate a digest over the returned bytes. The current prototypes still have platform-policy differences and unresolved native compatibility requirements.

**Merge gate: not ready.** Keep the snapshot stack draft until the high-priority decisions and tests below are completed.

## Findings

### F-01 — Linux descendant mount crossings are rejected [Implementation added; native test gate remains]

Linux descendant capture now sets `RESOLVE_NO_XDEV` in addition to `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`. The policy is intentionally strict: **all descendant mount crossings are denied, including bind mounts**, even when the mounted subtree resides on the same underlying filesystem. This aligns the Linux adapter with the macOS device-boundary and Windows volume-boundary intent and avoids silently treating a mounted subtree as ordinary workspace content.

The workspace root itself is acquired without `NO_XDEV`, so a workspace whose root directory resides on a separate mounted filesystem can still be admitted. The restriction applies to resolution below the retained root handle.

Compatibility cost: workspaces that intentionally include nested mounts or bind-mounted dependency/source directories will receive fail-closed acquisition errors for paths beneath those mounts. Users must choose a workspace root that contains the desired files on one mount, or a future separately reviewed trusted-mount admission design must replace this strict policy. No path-based fallback is permitted.

A Linux test now attempts to create a real bind mount beneath the workspace and verifies capture fails closed. It runs the assertion when the runner has mount privileges; hosted unprivileged runners report a permission-based skip. **A privileged Linux VM test remains required before claiming the real bind-mount behavior has been exercised.** A real distinct-filesystem mount test is also still required.

The openat2 API remains Linux 5.6+; unsupported syscall/flag behavior continues to fail closed. Do not add a fallback.

### F-02 — Linux captured byte count must equal the initial file size [Implemented by PR #62]

The Linux adapter now requires the captured byte count to equal the initial opened-handle metadata length before constructing the snapshot. Deterministic helper tests cover exact, short, and over-length results. This is consistency validation only: metadata comparison remains best-effort and does not create an atomic content snapshot.

### F-03 — Windows native FFI declarations have an x64 ABI/layout gate [Partially implemented]

The manual `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, `IO_STATUS_BLOCK`, and `NtCreateFile` declarations now have compile-time x64 size, alignment, and field-offset assertions. The module explicitly emits a compile error for non-x86_64 Windows targets. The declared support scope is therefore **Windows x64 only**; x86 and ARM64 are unsupported until their ABI/calling-convention declarations and native tests are separately added.

These assertions reduce silent layout drift but do not replace an independent comparison against the exact Windows SDK headers or runtime validation of desired-access/share/create flags and NTSTATUS handling. Prefer SDK-backed definitions for public structures where practical. The FFI gate remains open for independent review before approval integration.

### F-04 — `OBJ_DONT_REPARSE` is documented, but the adapter must retain post-open verification [High]

Microsoft's `OBJECT_ATTRIBUTES` documentation defines `OBJ_DONT_REPARSE` as preventing reparse traversal and specifies `STATUS_REPARSE_POINT_ENCOUNTERED` when reparses are encountered. The adapter also checks the opened handle's reparse attribute, which is the correct defense-in-depth pattern.

Keep both checks. Do not treat the flag alone as a complete security proof. Preserve a native Windows test for intermediate junctions, directory symlinks, final-file symlinks, and real volume mount points. PR #60 does not yet create a real secondary-volume mount point.

### F-05 — Windows sharing modes intentionally trade compatibility for pinning [Partially implemented]

Directory opens omit delete sharing and final-file opens share read only. This prevents conflicting writes/renames while the snapshot handle is held; an already-open incompatible handle must make acquisition fail closed. The adapter does not retry with weaker sharing or reopen by pathname.

PR #65 adds a native Windows test that holds a pre-existing writer handle with no sharing and verifies snapshot capture returns `AcquisitionFailed`. Existing tests cover the inverse direction: an acquired snapshot handle blocks subsequent writes and renames. The test still needs exact-head Windows CI execution. Compatibility failures from editors, indexers, antivirus/filter drivers, sync clients, and other handles remain expected behavior and should be surfaced as acquisition failures.

### F-06 — Windows uses handle-derived 128-bit file identity [Implementation added; approval semantics remain open]

The adapter now calls `GetFileInformationByHandleEx` with `FileIdInfo` (class 18) for every opened root/directory/final-file handle. Its identity value contains the 64-bit volume serial and full 128-bit file identifier. The manually declared `FILE_ID_INFO` layout has compile-time x64 size/alignment/offset assertions. There is **no fallback** to the legacy 32-bit volume serial + 64-bit file index: if the filesystem or OS cannot provide `FileIdInfo`, acquisition fails closed. Microsoft documents the `FileIdInfo` information class as unsupported before Windows 8 / Windows Server 2012, so older Windows versions are outside the adapter's supported baseline.

A Windows-native test checks that repeated opens of the same file return the same identity and distinct files on the same volume have distinct 128-bit IDs. The exact-head Windows job must execute this test.

This improves per-computer handle identity but does **not** make an approval identifier globally unique, permanent, or safe across volume reformat, restore, clone, file-ID reuse, or filesystem migration. Approval records must bind a fresh handle-derived identity to workspace/policy/action and content digest, and enforcement must reacquire the target and compare identity plus digest immediately before the operation. Never trust a serialized old file ID as authorization by itself.

### F-07 — Windows root admission uses an explicit NTFS allowlist [Implementation added; broader matrix remains open]

The Windows root gate now queries the filesystem name with `GetVolumeInformationW` after confirming the volume is fixed and the root path is a canonical volume-GUID path. Only `NTFS` is admitted. ReFS, FAT/exFAT, unknown filesystems, and query failures are rejected; there is no compatibility fallback. The allowlist is intentionally narrow because this adapter's handle-relative traversal, reparse, sharing, file-ID, and hard-link behavior has not yet been validated across other filesystems.

A Windows-native test checks that the CI temporary workspace volume reports NTFS and is admitted. This establishes coverage only for the Windows CI runner's NTFS volume. It does not validate ReFS or other filesystems. Before expanding the allowlist, add dedicated native tests for each filesystem's file IDs, reparse semantics, hard links, sharing behavior, rename/mount semantics, and metadata behavior.

### F-08 — macOS descriptor-relative traversal is appropriately component-wise, but native filesystem validation remains [Medium]

The adapter opens each directory component relative to a retained descriptor with `O_DIRECTORY | O_NOFOLLOW`, then opens the final file with `O_NOFOLLOW | O_NONBLOCK`. Apple's `open(2)` documentation defines `O_NOFOLLOW` as refusing to follow a final-component symlink; opening one component per `openat` call is therefore important and must be preserved.

The adapter checks `st_dev` for descendants, which rejects different-device mount crossings. Validate this behavior on the supported APFS/HFS+ configurations and explicitly document APFS firmlinks, network filesystems, removable volumes, and other filesystems as supported or unsupported based on native tests—not assumptions.

### F-09 — Snapshot metadata comparisons are not atomic snapshots [Informational, applies to all]

The adapters compare identity/size/link/timestamps before and after bounded reads. This can detect many concurrent modifications but does not freeze content or prove that every intermediate byte came from one atomic version under all filesystem semantics.

Continue to treat the digest as binding the returned bytes to the returned snapshot record only. Approval enforcement must reacquire/revalidate the target immediately before writing or execution; it must not rely on an old snapshot as a lock.

## Platform API notes

| Platform | Current primitive | Required support baseline / caveat |
|---|---|---|
| Linux | `openat2` with `BENEATH`, `NO_SYMLINKS`, `NO_MAGICLINKS`, `NO_XDEV` for descendants | Linux 5.6+; no fallback; descendant mount and bind-mount crossings are rejected |
| macOS | component-wise `openat` with `O_NOFOLLOW` | native APFS/HFS+ and mount behavior still require testing |
| Windows | `CreateFileW` for volume root; `NtCreateFile` with `RootDirectory` and `OBJ_DONT_REPARSE` for descendants | manually declared FFI requires ABI gates; fixed-volume admission is not yet a filesystem allowlist |

## Required implementation/review order

1. Run PR #63 bind-mount and distinct-filesystem mount tests on a privileged Linux VM; hosted CI may lack mount privileges.
2. F-02 exact Linux byte-count validation is implemented by PR #62.
3. F-03 Windows ABI/layout assertions and the x64-only target gate are implemented by PR #64; independent SDK-header review remains.
4. Complete F-04/F-05 native Windows reparse and sharing tests, including a real second-volume mount point; PR #65 adds pre-existing sharing-conflict coverage.
5. F-06 now uses `FILE_ID_INFO`; define approval freshness/digest semantics and test supported filesystems.
6. F-07 now admits NTFS only; add native tests before considering ReFS or other filesystems.
7. Complete F-08 native macOS filesystem/mount matrix.
8. Re-run the complete CI matrix and update the roadmap with exact run IDs and platforms actually tested.

## References

- Linux `openat2(2)`: https://man7.org/linux/man-pages/man2/openat2.2.html
- Linux `RESOLVE_NO_XDEV` semantics and bind-mount caveat: https://manpages.ubuntu.com/manpages/noble/man2/openat2.2.html
- Microsoft `OBJECT_ATTRIBUTES` and `OBJ_DONT_REPARSE`: https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes
- Microsoft `CreateFileW`, reparse-point opening: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
- Microsoft file sharing semantics: https://learn.microsoft.com/en-us/windows/desktop/FileIO/creating-and-opening-files
- Apple `open(2)`, `O_NOFOLLOW`: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/open.2.html
- Apple `stat(2)`, device and inode metadata: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/stat.2.html

## Review disposition

**Do not approve the snapshot stack for merge yet.** The review found actionable hardening work and policy decisions, but no claim is made here that the adapters are exploitable or that the native APIs fail. Resolve the findings, add the native tests, and obtain an independent review of the Windows FFI and cross-platform mount policy before changing PR readiness.


## Follow-up finding — macOS filesystem admission (2026-11-23)

The macOS adapter now queries the filesystem type from the retained workspace-root descriptor with `fstatfs`. Only the exact filesystem name `apfs` is admitted. A failed query, invalid filesystem-name encoding, or any other filesystem name fails closed. This avoids treating the existing `st_dev` descendant check as proof that every filesystem has been reviewed.

The native macOS test asserts that the hosted CI temporary workspace reports APFS and that the adapter admits that root. The result is limited to the filesystem actually used by that runner. It does not validate HFS+, network or removable filesystems, APFS firmlinks, or mount arrangements not exercised by the test. Descendant directory and final-file device checks remain the mount-boundary control; native tests are still required to establish their behavior for supported APFS mount configurations.

**Disposition:** APFS is the only admitted macOS filesystem baseline in this prototype. Do not expand the allowlist without filesystem-specific native tests and review. This change remains a read-only snapshot prototype and does not provide atomic file-content snapshots.


## Follow-up test — nested APFS volume boundary (2026-11-23)

PR #69 adds a macOS CI fixture that creates a sparse APFS disk image and mounts it beneath a temporary workspace root. The dedicated native test confirms the workspace and nested volume both report `apfs`, confirms their `st_dev` values differ, creates a file on the mounted volume, and requires capture through the workspace-relative path to fail with `AcquisitionFailed`.

This directly exercises the adapter's existing same-device descendant rule against a distinct mounted APFS volume. The test is explicitly invoked by the macOS workflow and is not part of the normal test run unless the fixture is prepared. The job must fail if fixture setup or the dedicated assertion fails.

Scope remains narrow: this does not validate APFS firmlinks, HFS+, network/removable volumes, or every APFS mount arrangement. It also does not establish atomic file-content snapshots. Record the exact-head macOS job result before treating this test as executed evidence.


## Follow-up test — real Windows secondary NTFS volume mountpoint (2026-11-23)

PR #70 adds a Windows CI fixture that creates and attaches a VHDX, formats its partition as NTFS, and assigns it to a directory mounted beneath the workspace. The dedicated test verifies that the workspace and mounted directory resolve to distinct volume-GUID roots, confirms the mounted volume is admitted as NTFS on its own, and requires the workspace-relative directory traversal to fail closed with a reparse, relative-open, or volume-identity error.

This is distinct from the existing junction test: it uses a real secondary volume mountpoint rather than a junction to another directory on the same volume. The workflow explicitly invokes the ignored test and detaches the VHDX in an always-run cleanup step. Treat this as executed native evidence only after the exact-head Windows CI job passes.

The test covers the hosted runner's NTFS behavior only. It does not expand the allowlist or validate ReFS, FAT/exFAT, removable/network filesystems, or all Windows storage/filter-driver combinations.


## PR #70 current-head review and inherited identity hardening — 2026-12-07

- Re-fetched PR #70 at source/test head `cefa258e8255bd79d4ce0fdf583fb70db097c210`, declared base `b9159e4f41f4338c0386022f293743e41b45c94a` (PR #69 branch `test/macos-nested-apfs-mount-boundary`). PR remains open/draft and GitHub reports mergeable=true. Compare to declared/live #69 base is 15 ahead / 0 behind at the source head; current PR #69 itself is still open/non-mergeable.
- The Windows workflow creates and attaches a secondary VHDX, formats it NTFS, mounts it beneath the workspace, verifies the volume association and NTFS label, explicitly runs the ignored `rejects_real_secondary_ntfs_volume_mountpoint` test, then detaches the VHDX and checks that the mountpoint is gone before deleting the workspace/VHDX.
- The native test writes a sentinel on the mounted volume, resolves the workspace and mounted child to different volume-GUID roots, confirms the mounted volume can be opened as a root, then requires workspace-relative capture through `mounted/probe.txt` to fail closed. This tests a real second NTFS volume mountpoint, not merely a same-volume junction.
- Exact-head Rust Core Tests [#47554770205](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47554770205) passed Ubuntu job #145782358140, macOS job #145782358369 and Windows job #145782358439. The Windows job explicitly passed fixture setup, the ordinary core suite, the dedicated real-volume boundary step and detach/cleanup. Exact-head Contract Validation [#47554770156](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47554770156) passed. The Windows job log summary reports success for each required step; the mount-boundary assertion was not merely left ignored.
- **Inherited identity regression found and remediated in this branch:** the PR #70 source tree was based on a PR #69 parent that did not contain PR #66's later FILE_ID_INFO sentinel guard. Its `query_file_identity()` returned raw 128-bit IDs. Ported `InvalidFileIdentity`, `validate_file_id()`, validation before identity construction and deterministic zero/all-`0xFF`/ordinary-value tests. Source commit: `968db9f029119cdda8de184bd76a339a620d1cbc`. No legacy file-index fallback was added.
- The new source commit has no exact-head `pull_request` or `push` workflow runs and no combined status. The passing runs above validate source/test head `cefa258...`, before the sentinel fix; they must not be attributed to `968db9f...`.
- PR #70's branch is 16 ahead / 0 behind its declared #69 base at the original source head; after the sentinel fix it is 17 ahead / 0 behind that base. PR #69 itself reports mergeable=false. Against the current PR #67 NTFS branch, PR #70 is 26 ahead / 10 behind, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. This PR branch does **not** contain the PR #67 handle-bound NTFS allowlist; its real-volume test verifies an NTFS fixture but does not itself enforce NTFS-only root admission. Reconcile the parallel Windows/macOS stack with PR #67 before treating it as the integrated Windows adapter.
- The workflow's teardown step succeeds in the inspected exact-head run. The attach/detach helper script files are created under runner temp; the current cleanup does not explicitly remove and verify those script files. This is minor ephemeral-runner residue, not a failure of the tested volume detach; consider adding explicit script-file cleanup if the workflow is further hardened.
- No formal review submissions or inline review threads exist. Independent Windows SDK/FFI/security review remains pending.
- Disposition: the real secondary NTFS mount-boundary test/workflow is scoped-reviewed and exact-head CI passed on `cefa258...`; the inherited FILE_ID_INFO sentinel guard is now ported but awaits exact-head CI. Keep PR #70 draft/open pending CI for `968db9f...`, parent-stack reconciliation with PR #67, and independent native review. No merge/close/rebase/cherry-pick/force update/branch deletion.


## Exact-current-head PR #70 review refresh — 2026-12-09

- Reviewed PR #70 current head `a28bf48072b2cd7ae5598c1f2a64c81d6cfa176f`, all five changed paths, Windows adapter blob `8bbe4a43cface9fd105466765124442df2e5524e`, and workflow blob `6eafa5c25eec693650392e4e424ac311c2f42580`.
- The workflow provisions a secondary VHDX, attaches it, creates/formats an NTFS partition, assigns it beneath the workspace, verifies a volume-GUID mount association and NTFS label, explicitly invokes the ignored native test, then detaches the VHDX, verifies the mountpoint is absent, and verifies workspace/VHDX deletion. The current exact-head Rust Core Tests run `47819410989` passed Ubuntu, macOS and Windows; Windows job `146629812075` confirms fixture setup, core tests, dedicated mount-boundary test and teardown all succeeded. Exact-head Contract Validation run `47819411056` passed.
- The native test writes a sentinel on the mounted volume, resolves workspace and mounted child to distinct volume-GUID roots, independently opens the secondary volume root, and requires workspace-relative capture through `mounted/probe.txt` to fail closed. The inherited FILE_ID_INFO sentinel guard is present in this current source tree; `validate_file_id` rejects all-zero and all-`0xFF` 128-bit values before identity construction and deterministic tests cover reserved/valid values.
- **Integration blocker confirmed:** this branch still uses path-based `GetVolumeInformationW`; it does not contain PR #67's handle-bound `GetVolumeInformationByHandleW` allowlist on the retained root handle. The test's NTFS fixture and independent root-open assertion do not substitute for the root-admission policy. Do not treat this branch as the accepted integrated Windows adapter until the PR #67 allowlist is reconciled into the resolved tree.
- Current PR #69 head is `73541ba0c9f9a5e871924198d4d78f8f750aa6de`. PR #70 is **18 ahead / 7 behind**, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`; GitHub reports non-mergeable. Against live PR #67 head `48a888016d34c1914a30346c9726f0c58ae57074`, PR #70 is **28 ahead / 13 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. Git-enabled unique-commit/resolved-tree audit is required; do not merge/rebase from compare counts alone.
- No formal review submissions or inline review threads exist. Independent Windows SDK/FFI/security review remains absent. The workflow leaves its DiskPart attach/detach script files in runner temp; this is minor ephemeral-runner residue and can be cleaned in a future workflow-only change, but the tested mount/VHDX teardown succeeded.
- **Disposition:** exact-head native boundary test and CI are validated; no new direct defect was confirmed in the scoped fixture/test. Overall integration remains blocked by stale path-based filesystem admission, divergent parallel ancestry, and independent native review. Keep PR #70 draft/open; no merge, close, rebase, force update or branch deletion.


## PR #70 Windows VHDX teardown review finding and remediation — 2026-12-09

- Re-reviewed the live Windows cleanup step in workflow head `23f90bdb9a3b8f8aa3711aa5fb4323d9a4d64243`.
- **Finding:** the previous cleanup suppressed `mountvol /L` stderr and deleted the workspace whenever its output was empty. A nonzero inspection failure could therefore be misclassified as a confirmed not-mounted state. The cleanup also did not check the `mountvol /D` result. This is a fail-open fixture-teardown condition: the workspace directory could be removed without proving that the secondary volume mountpoint was absent.
- **Remediation:** added `Invoke-MountVol` to capture exit code/stdout/stderr separately and `Get-MountState` to distinguish mounted (volume-GUID output), not-mounted (successful empty output), and ambiguous/error states (nonzero exit, stderr or unknown output). Ambiguous states throw and preserve the fixture. Inline regression checks cover mounted, not-mounted, nonzero exit, unknown output and stderr.
- Cleanup now classifies the mount after DiskPart detach; if still mounted, it calls `mountvol /D`, checks exit code/stderr, and re-queries. Workspace/VHDX deletion is reached only after a successful not-mounted classification. Cleanup also removes and verifies both DiskPart helper scripts after fixture removal.
- Workflow commits: `6c4efb49b3bf9cf3e7db557ffdd4dd9bc8472f4e` (fail-closed query and detach checks) and `23f90bdb9a3b8f8aa3711aa5fb4323d9a4d64243` (mountpoint path normalization).
- Static re-fetch confirms the current cleanup block contains one command-capture helper, one state classifier, regression cases, a checked optional `mountvol /D`, a required post-detach state, and post-delete checks for workspace, VHDX and helper scripts.
- Exact-head Rust Core Tests, Contract Validation and combined status are absent for `23f90b...`; hosted Windows execution is required before closing this finding. Earlier successful run #47819410989 is on an older head and is not transferable.
- Declared-base comparison: 23 ahead / 0 behind. Current live PR #69 head `73541ba0c9f9a5e871924198d4d78f8f750aa6de`: 23 ahead / 7 behind, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`. Current PR #67 head `86acdc673f3d1b90a7b4cdd83bb3144e10c22916`: 33 ahead / 14 behind, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. Git-enabled unique-commit/ordered-parent/resolved-tree reconciliation remains mandatory.
- The branch still does not include PR #67's handle-bound `GetVolumeInformationByHandleW` NTFS root-admission implementation. This remains a separate integration blocker. Independent Windows-native security review remains absent.
- Review comment: [#7554925684](https://github.com/Veeresh-11/Loco-Agent/pull/70#issuecomment-7554925684).

**Disposition:** the fail-open query classification has been corrected in source/workflow; runtime validation is pending, so the finding is not closed. Keep PR #70 draft/open and do not merge or delete branches.

## PR #70 exact-current-head review refresh — Windows secondary-volume mount boundary — 2026-12-10

- Re-fetched PR #70 at docs-inclusive head `a5e5e868ddbe04427c380adaaa8d8f0df1c4dda9`; reviewed all five changed paths and current Windows workflow/adapter patches. Workflow blob: `734c7edc2ba1c2a775155e8d34d85cc6ec5d3e9f`.
- The workflow creates/attaches a secondary VHDX, formats it NTFS, mounts it beneath the workspace, verifies the volume-GUID association and NTFS label, explicitly invokes `rejects_real_secondary_ntfs_volume_mountpoint`, then checks DiskPart detach, classifies `mountvol /L` output fail-closed, checks any `mountvol /D`, confirms the mount is absent before workspace deletion, and removes/verifies the VHDX and both DiskPart scripts. Negative fixtures cover nonzero query, unknown output and stderr. The native test resolves distinct workspace/mounted volume roots, writes a sentinel and requires workspace-relative capture to fail closed.
- The inherited FILE_ID_INFO all-zero/all-0xFF sentinel validation and deterministic tests are present. No new direct defect was confirmed in this scoped source/workflow review.
- Exact-head Rust Core Tests and Contract Validation returned no runs for `pull_request`, `push` or `workflow_dispatch`. **Exact-head CI is UNVERIFIED**. Historical successful runs on `a28bf480...` are not attributed to the current SHA.
- Critical integration gap: PR #70 still uses path-based `GetVolumeInformationW` and does not include PR #67's handle-bound `GetVolumeInformationByHandleW` NTFS allowlist. The secondary-volume test does not itself prove the final root-admission policy.
- Live PR #69 parent head `798e69ef2a0b6749a51d0b4296c03a8f88094cb8`: compare #69 -> #70 **25 ahead / 8 behind**, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`. Against current PR #67 head `b5e83827a53e0af5abe903cf5291fc5c2a6648e2`: **35 ahead / 18 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. GitHub reports #70 non-mergeable; Git-enabled ordered-parent/unique-commit/resolved-tree audit remains required.
- Formal reviews: 0; inline threads: 0; independent Windows SDK/FFI/security review absent. Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/70#issuecomment-7587453087.
- **Disposition:** keep PR #70 open/draft. Preserve the real-volume boundary test and fail-closed teardown, but do not treat this branch as the integrated Windows adapter until PR #67's handle-bound NTFS admission and inherited identity fixes are reconciled in the resolved tree. Exact-head CI, ancestry audit and independent review remain blockers. No merge/close/rebase/force-update/branch deletion.

## PR #70 live-parent ancestry refresh — 2026-12-10

- PR #70 remains at docs-inclusive head `efb6862aad735616549a3e36f4162230c5427d92`; workflow blob `734c7edc2ba1c2a775155e8d34d85cc6ec5d3e9f` and Windows adapter blob `8bbe4a43cface9fd105466765124442df2e5524e` are unchanged.
- Reconfirmed the real secondary NTFS VHDX fixture, explicit ignored native test, checked DiskPart detach, fail-closed `mountvol` state classifier, checked optional `mountvol /D`, required post-detach absence, and verified cleanup of workspace/VHDX/helper scripts. No new direct defect confirmed in this scoped static review.
- Exact-head Rust Core Tests and Contract Validation remain absent for pull_request/push/workflow_dispatch. No exact-head pass is claimed.
- Live PR #69 parent head `1c9b31f51110f51bf75a52aef38d8fd2133841f7`: compare #69 -> #70 **26 ahead / 9 behind**, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`. Against live PR #67 head `c6a41643c3ee42176a527523d471d756100b2063`: **36 ahead / 19 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. PR #70 is non-mergeable.
- Integration gap persists: PR #70 still uses path-based `GetVolumeInformationW` and lacks PR #67's handle-bound NTFS allowlist. Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation is mandatory.
- Formal reviews: 0; inline threads: 0; independent Windows SDK/FFI review absent. Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/70#issuecomment-7587588847.
- **Disposition:** keep PR #70 open/draft; exact-head CI, handle-bound NTFS integration, resolved-tree audit and independent native review remain blockers. No merge/close/rebase/retarget/cherry-pick/force-update/branch deletion.


## PR #70 exact-current-head review — secondary Windows volume mountpoint — 2026-12-10

- Reviewed PR #70 current head `8a26af9c429502b23053c4bb6249284f96076a1a`, all five changed paths, Windows adapter source blob `8bbe4a43cface9fd105466765124442df2e5524e`, and workflow blob `734c7edc2ba1c2a775155e8d34d85cc6ec5d3e9f`.
- The VHDX workflow creates and mounts a secondary NTFS volume beneath the workspace, checks its volume-GUID association and NTFS label, invokes the ignored native test explicitly, and performs checked teardown. The native test confirms distinct workspace/mounted volume roots, writes a sentinel, and requires workspace-relative traversal through the descendant mountpoint to fail closed. This is useful real cross-volume descendant coverage on the hosted NTFS runner.
- **Selected-root coverage is missing:** the test calls `WindowsWorkspaceRoot::open(&mounted_volume)` and expects success. It does not test selecting the mounted-folder directory itself as the workspace root. PR #51's design contract explicitly says a selected workspace directory that is itself a mounted-folder root must be rejected and must not be silently canonicalized to the target volume root. Add a separate adversarial selected-mounted-root test; do not treat the descendant traversal assertion as covering it.
- **Inherited root-admission blocker:** `WindowsWorkspaceRoot::open` calls `query_filesystem_name(volume_guid_root)` before opening the root; `query_filesystem_name` calls path-based `GetVolumeInformationW`. The filesystem decision is therefore not bound to the retained handle. PR #70 lacks PR #67's `GetVolumeInformationByHandleW` implementation. This is the previously identified path-query/open race, not a newly introduced regression in the mountpoint test. Keep the handle-bound NTFS allowlist as a required integration gate.
- Teardown static review: DiskPart detach status is checked; mountvol output/error/exit are captured; unknown/error states fail closed; optional `mountvol /D` is checked; absence is re-queried before deleting the workspace; workspace/VHDX/helper scripts are verified absent. No new cleanup defect confirmed statically.
- Exact-head Rust Core Tests and Contract Validation returned no runs for pull_request, push or workflow_dispatch at `8a26af9...`. **Exact-head CI is UNVERIFIED**; older green runs are not transferable.
- Live PR #69 head `5418c6580a3ea3557afc7b3d46b576d9dd39fa28`; PR #69 -> #70 is 28 ahead / 10 behind, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`. Live PR #67 head `63454b038441796177afd5d34a490364b549528b`; #67 -> #70 is 38 ahead / 22 behind, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. PR #70 remains open/draft/non-mergeable.
- Formal review submissions: 0; inline threads: 0; independent Windows SDK/FFI review absent.

**Disposition:** scoped review complete. The descendant mount-boundary fixture and static teardown are present, but selected-mounted-root coverage, handle-bound NTFS admission, exact-head CI, ancestry/resolved-tree audit and independent native review remain blockers. Keep PR #70 draft/open; no merge, close, rebase, retarget, force update or branch deletion.

## Selected mounted-folder workspace-root regression test — 2026-12-10

- Added a separate ignored native test, `rejects_selected_secondary_ntfs_mountpoint_as_workspace_root`, using the existing real secondary NTFS VHDX fixture. It resolves the mounted-folder path to its volume mount point, asserts that the selected root has an empty workspace-relative suffix, confirms the NTFS volume root is independently admissible, and requires `WindowsWorkspaceSnapshotAdapter::new` to reject the selected mounted-folder root with `InvalidComponent` rather than silently treating the mount alias as the volume root.
- Added a dedicated Windows workflow step to invoke this ignored test separately from `rejects_real_secondary_ntfs_volume_mountpoint`; the existing descendant cross-volume traversal test remains unchanged.
- Source commit: `136b271b4fc1acd18f04f3a80984ed73b9b25ecb`; workflow commit: `e2717843146fd3a65bd667e592de2a9b4472d7d7`. Windows execution and exact-head Rust Core Tests / Contract Validation are pending; no runtime pass is claimed.
- This addresses the missing selected-root test case only. It does not integrate PR #67's handle-bound `GetVolumeInformationByHandleW` NTFS admission, resolve PR #69/#70 divergent ancestry, or replace independent Windows SDK/FFI/security review.

## PR #70 exact-current-head refresh — real Windows secondary-volume mount boundary — 2026-12-11

Reviewed PR #70 at docs-inclusive head e505774d938757ba4d9bc3a426ac274dc8e40803; current Windows adapter source blob is 0687a9b9068afce7a2b0b4ff195623edcbfcc2ad, and current workflow blob is 19f6ce79de5611456771f5c74d193d82e40748ba. These differ from the prior review's source/workflow blobs, so older CI and review evidence does not transfer to this head.

- Reconfirmed the Windows test obtains the workspace and mounted-child volume-GUID roots and requires them to differ, independently opens the secondary volume, writes a sentinel, and requires capture through the workspace-relative mountpoint to fail closed. The selected-mounted-folder-root test separately checks an empty relative path and requires InvalidComponent.
- The workflow creates/attaches a VHDX, formats it NTFS, mounts it beneath the workspace, checks mountvol /L output and an NTFS volume label, explicitly runs both ignored native tests, then checks DiskPart detach status, mountvol output/exit/stderr classification, optional mountvol /D, post-detach NotMounted state, and workspace/VHDX/helper-script deletion. This is static workflow review only; no current-head runtime evidence is available.
- Current integration gap remains: this branch's adapter still calls path-based GetVolumeInformationW before opening the root handle. It does not include PR #67's GetVolumeInformationByHandleW query on the retained root handle. The test proves a secondary-volume boundary for this branch's current root-admission implementation; it does not prove that the final integrated handle-bound NTFS policy rejects the same mountpoint.
- Inherited APFS workflow regression/stale-parent gap: PR #70's current workflow still contains the older macOS teardown (set +e, conditional detach only when mount shows the mountpoint, then unconditional rm -f of the sparse image and exit 0). It does not contain PR #69's current hdiutil info -plist attachment-state matching, detach-even-if-unmounted, post-detach attachment absence verification, or preserve-on-unknown-state behavior. This is consistent with PR #70 being based on stale PR #69 commit b9159e4..., not live PR #69 head 7f83e904120e55f480af850c91b63e4c1caf251e. Do not accept this workflow stack until the hardened PR #69 cleanup is reconciled and re-reviewed.
- The Windows teardown checks DiskPart's process exit code and mountvol state and verifies workspace/VHDX/helper-script deletion. It does not independently query the VHDX device attachment state; retain explicit attachment-state verification as a cleanup-hardening point, particularly for an attached-but-unmounted fixture.
- Exact-head Rust Core Tests and Contract Validation are UNVERIFIED: no pull_request, push or workflow_dispatch runs and no combined status contexts exist for e505774... Historical successful runs on earlier source/workflow blobs do not validate this head. Formal review submissions: 0; inline threads: 0; independent Windows SDK/FFI/security review absent.

### Live-parent and integration ancestry

- PR #69 live head 7f83e904120e55f480af850c91b63e4c1caf251e; compare #69 -> #70 is 37 ahead / 12 behind, diverged at b9159e4f41f4338c0386022f293743e41b45c94a. The declared base is still that stale merge-base commit. GitHub reports PR #70 open/draft/non-mergeable.
- PR #67 live head 12b214195132bfeb0bdc0d48ac9dc04be7fbd82b; compare #67 -> #70 is 47 ahead / 26 behind, diverged at 468a248f26b3a4c8c989739caa570db1ba7bf285. PR #67's handle-bound NTFS allowlist and PR #70's real secondary-volume fixture are distinct divergent trees. Git-enabled ordered-parent, unique-commit and resolved-tree review is required before combining them.
- No source or workflow changes were made. Keep PR #70 draft/open; do not merge, close, rebase, retarget, cherry-pick, force-update or delete branches. Preserve x64/NTFS-only support claims, independent Windows review and critical macOS F-10.

Disposition: current source/test review refreshed; no new direct defect in the Windows boundary assertion was confirmed. The stale APFS teardown is a concrete inherited workflow blocker; the handle-bound NTFS allowlist and real-volume test are not integrated; exact-head CI, attachment-state verification, ancestry reconciliation and independent native review remain open.


## PR #70 exact-current-head review — 2026-12-11 (live patch refresh)

- Re-fetched PR #70 and reviewed its current five-file patch at head `54532637d2444fe77d41bd471425a88576fbc678`. The review includes `core/loco-core/src/windows_root_handle.rs`, the complete `.github/workflows/rust-core-tests.yml` diff, and the Windows root prototype notes. PR #70 remains open/draft/non-mergeable.
- The Windows adapter continues to call `query_filesystem_name(volume_guid_root)` before opening/retaining the volume-root handle. That helper uses path-based `GetVolumeInformationW`. The filesystem allowlist therefore is not bound to the exact retained handle and is exposed to path-resolution/open disagreement. PR #67's `GetVolumeInformationByHandleW`-based handle-bound NTFS admission is not present in this branch. **Blocking integration finding; do not accept this branch as the integrated Windows root-admission implementation.**
- The Windows workflow still includes the real secondary NTFS VHDX fixture and separately invokes both ignored native tests: descendant cross-volume traversal rejection and selected-mounted-folder-root rejection. Static review confirms the mountvol state classifier checks exit code/stdout/stderr, rejects unknown responses, checks DiskPart detach, checks optional `mountvol /D`, re-queries absence before deleting workspace, and verifies workspace/VHDX/helper-script deletion. However it does not independently query VHDX attachment state, so an attached-but-unmounted image state is not independently proven absent before deletion. Add a disk/virtual-disk attachment-state query or document a validated DiskPart query that proves the VHDX is detached; fail closed on unknown state.
- **Inherited macOS workflow cleanup regression remains:** the same workflow has the older best-effort APFS teardown: it conditionally runs `hdiutil detach` based on a textual `mount` check, then removes the sparse image and exits success without checking hdiutil exit status or verifying the image is no longer attached by image identity. It does not contain PR #69's newer plist/attachment-state-based detach, post-detach absence verification, or preserve-on-unknown-state behavior. Reconcile the live PR #69 cleanup into the resolved workflow and retain fail-closed cleanup semantics before this mixed-platform workflow is accepted.
- The selected-root regression exists separately from the descendant boundary test. The source asserts the path resolves to an empty relative suffix and requires adapter construction to return `InvalidComponent`; it is wired into a dedicated Windows workflow step. The FILE_ID_INFO all-zero/all-0xFF reserved sentinel rejection and deterministic unit test are also present. No new defect was confirmed in those individual assertions by static inspection.
- Exact-head Rust Core Tests and Contract Validation lookups for `54532637d2444fe77d41bd471425a88576fbc678` returned no `pull_request`, `push`, or `workflow_dispatch` runs, and no combined status contexts. **Exact-head CI is UNVERIFIED.** Historical passing runs on earlier source/workflow blobs do not validate this head.
- Live PR #69 head is `7f83e904120e55f480af850c91b63e4c1caf251e`; compare #69 -> #70 is 39 ahead / 12 behind, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`. Live PR #67 head is `12b214195132bfeb0bdc0d48ac9dc04be7fbd82b`; compare #67 -> #70 is 49 ahead / 26 behind, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. These REST comparisons do not establish ordered parents, unique commits or a resolved tree. A Git-enabled ancestry/resolved-tree audit remains required before any reconciliation.
- Formal review submissions: 0; inline review threads: 0; independent Windows SDK/FFI/security review absent. Posted scoped findings to PR #70 comment [#7610214952](https://github.com/Veeresh-11/Loco-Agent/pull/70#issuecomment-7610214952).

**Disposition:** scoped exact-current-head review complete. Blocking items: handle-bound NTFS admission from PR #67, APFS cleanup reconciliation from live PR #69, independent VHDX attachment-state verification, exact-head Rust/Contract CI, Git-enabled ancestry/resolved-tree audit, and independent Windows-native security review. Keep PR #70 open/draft. No merge, close, rebase, retarget, force update, or branch deletion.


## PR #70 exact-current-head review refresh — 2026-12-12

- Re-fetched PR #70 at docs-inclusive head `91e766685a25fc948af5303c9ab3437aab66a332`; the Windows adapter source blob remains `0687a9b9068afce7a2b0b4ff195623edcbfcc2ad` and the Rust Core Tests workflow blob remains `19f6ce79de5611456771f5c74d193d82e40748ba`. The source/workflow are unchanged from the previously reviewed implementation head; the current head advances documentation only. The full current five-file PR patch and both Windows native test bodies were re-read.
- The two native tests cover distinct boundaries: (1) capture through a workspace descendant that is a real secondary NTFS volume mountpoint must fail closed; (2) selecting the mounted-folder alias itself must yield an empty workspace-relative suffix and fail adapter construction with `InvalidComponent`. The shared FILE_ID_INFO path rejects all-zero/all-0xFF sentinel IDs; no weaker file-index fallback is added.
- The Windows fixture creates/attaches an NTFS VHDX, verifies a volume-GUID mount association and NTFS label, runs both ignored tests explicitly, then uses DiskPart detach plus `mountvol` state checks and verifies workspace/VHDX/helper-script removal. The teardown still lacks an independent query proving that the VHDX is detached in an attached-but-unmounted state. A successful DiskPart exit plus absent mountpoint is not independent attachment-state evidence.
- The workflow still carries the older macOS APFS fixture teardown: conditional `hdiutil detach` based on textual mount output followed by sparse-image removal, without PR #69's plist/backing-image identity matching, detach-even-if-unmounted, post-detach absence verification or preserve-on-unknown-state behavior. This mixed-platform workflow must be reconciled with live PR #69 before acceptance.
- The Windows adapter still calls path-based `GetVolumeInformationW` before acquiring the retained root handle. PR #67's handle-bound `GetVolumeInformationByHandleW` NTFS allowlist is absent. The real-volume tests are useful complementary coverage but do not prove the final combined root-admission policy.
- Exact-head `pull_request` workflow lookup for `91e766685a25fc948af5303c9ab3437aab66a332` returned 0 runs; combined commit status returned 0 contexts. Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**. Formal review submissions: 0; inline review threads: 0; independent Windows SDK/FFI/security review absent.
- Current live PR #67 head is `7efebe853b3d95b079bf8464cf6d5123d3d8d1de`; compare #67 -> #70 is **50 ahead / 27 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. Current live PR #69 head is `7f83e904120e55f480af850c91b63e4c1caf251e`; compare #69 -> #70 is **40 ahead / 12 behind**, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`. These REST comparisons do not prove ordered-parent preservation, unique-commit membership or resolved-tree correctness; Git-enabled review remains mandatory.
- **Scoped result:** no new implementation delta was introduced since the previously reviewed source/workflow blobs, and no new source defect was confirmed in the two test bodies by this refresh. Acceptance remains blocked by the three integration/cleanup findings above, exact-head CI, Git-enabled ancestry/resolved-tree audit and independent Windows-native review.

**Disposition:** keep PR #70 open/draft/non-mergeable. Do not merge, close, rebase, retarget, cherry-pick, force-update or delete branches based on REST compare counts. No production authority or privileged write/command capability is enabled.


## PR #70 exact-current-head cleanup review and remediation — 2026-12-12

- Reviewed the current PR #70 Windows fixture workflow and native adapter source at code head `e505774d938757ba4d9bc3a426ac274dc8e40803` (workflow blob `19f6ce79de5611456771f5c74d193d82e40748ba`, Windows source blob `0687a9b9068afce7a2b0b4ff195623edcbfcc2ad`). The selected-mounted-root and descendant cross-volume tests are present; the FILE_ID_INFO all-zero/all-0xFF sentinel guard is present.
- **Cleanup defect found and source-remediated:** the old Windows teardown checked DiskPart and mountvol state but did not independently query VHDX attachment. A VHDX can be attached yet have no mountpoint; mountvol absence alone is not proof that the backing image can be deleted. Workflow commit `5e0ce68fdbf7050da3abc3a8a99172904f3bcffa` adds strict `Get-DiskImage -ImagePath` classification: exactly one image object and a boolean `Attached` property are required; it checks before/after DiskPart detach and again immediately before deletion. Unknown/missing/multiple state or still-attached state fails and preserves the VHDX. A follow-up formatting-only workflow commit is `9c1cc993a18f8f3edc85b2095391ed921fb92d5b` (workflow blob `9584b0c824d1a66e54bba0f82e337e0df18316bf`).
- **Stale macOS teardown defect remediated:** PR #70's workflow previously conditionally detached based on mount output, unconditionally removed the sparse image and returned success. Replaced the step with the strict PR #69 attachment-state procedure: query `hdiutil info -plist`, validate plist schema, match backing-image identity, detach every matching device regardless of mount state, re-query and require no attachment, independently verify mountpoint absence, then remove image. Unknown/malformed state preserves the image and fails. This is source-present only until macOS CI runs on the exact current head.
- **Integration blockers remain:** PR #70's Windows root admission still uses path-based `GetVolumeInformationW`; it lacks PR #67's handle-bound `GetVolumeInformationByHandleW` NTFS allowlist. The FILE_ID_INFO sentinel check does not substitute for handle-bound filesystem admission. The inherited macOS adapter still carries the critical F-10 same-volume rename-out risk; the current symlink swap test does not move an already-open intermediate directory outside the workspace. Keep security-sensitive macOS capture unavailable until a race-resistant guarantee exists.
- Exact-head Rust Core Tests pull_request/push and combined status at `9c1cc993a18f8f3edc85b2095391ed921fb92d5b`: 0 runs / 0 contexts. Contract Validation exact-head run was not returned. **Both workflow remediations are source-verified but runtime-unverified.** No PowerShell/macOS hosted logs are available for this head.
- Live PR #69 -> #70 comparison: **43 ahead / 15 behind**, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`. Live PR #67 -> #70: **53 ahead / 27 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. GitHub reports PR #70 non-mergeable. REST counts are not a resolved-tree or ordered-parent audit. Formal reviews/inline threads remain absent; independent Windows SDK/FFI review remains pending.

**Disposition:** PR #70 workflow cleanup defects are source-remediated; exact-head CI and native runtime validation are pending. Handle-bound NTFS integration, F-10, ancestry/resolved-tree reconciliation and independent review still block acceptance. Keep PR #70 draft/open; no merge, close, rebase, retarget, cherry-pick, force update or branch deletion.

## PR #70 exact-live-head scoped review — real secondary-volume mount boundary and fixture teardown — 2026-12-14

- Re-fetched PR #70 at source/live head `a7d0a8484d4e0d259066aa5b1e41952741f1a3e6`; branch `test/windows-real-volume-mountpoint`; open/draft/non-mergeable. Reviewed all five changed paths: Rust Core Tests workflow, Windows root-handle adapter/tests, development roadmap, this review and Windows native-root prototype note.
- Windows workflow provisions an NTFS VHDX under a workspace mountpoint, verifies mount association and NTFS label, explicitly runs both ignored tests (`rejects_real_secondary_ntfs_volume_mountpoint` and `rejects_selected_secondary_ntfs_mountpoint_as_workspace_root`), and tears down with separate attachment and mountpoint checks. `Get-DiskImage` must return exactly one object with a boolean `Attached`; DiskPart detach is checked; `mountvol` stdout/stderr/exit are classified; unknown/error states preserve the fixture; optional `mountvol /D` is followed by an absence query; workspace/VHDX/helper deletion is verified.
- The macOS teardown in the same workflow uses `hdiutil info -plist`, validates plist/image/entity schema, identifies the backing image by real path, detaches matching devices, re-queries attachment state, independently checks the mount table, and only then removes fixture paths. Unknown/malformed state fails closed and preserves the image.
- The real Windows test checks workspace and mounted child resolve to distinct volume-GUID roots and requires workspace-relative capture into the secondary volume to fail closed. The selected-root test checks the mounted path resolves to an empty relative suffix and adapter construction rejects that empty component, while the secondary NTFS volume root remains independently openable. These are distinct cases.
- **No new direct defect was confirmed in the scoped test/workflow delta.** However, the current Windows adapter still calls path-based `GetVolumeInformationW(volume_guid_root)` before root-handle acquisition. It does not include PR #67's `GetVolumeInformationByHandleW` allowlist bound to the retained root handle. The real-volume test does not replace that root-admission requirement. Keep PR #67 and #70 as separate changes until a Git-enabled resolved tree proves both implementations are present.
- The workflow also exercises the inherited macOS adapter; the critical F-10 same-volume rename-out of an already-open intermediate descriptor remains unresolved. The existing symlink-swap test is not proof of that race-resistant ancestry property. Keep security-sensitive macOS capture unavailable until F-10 is independently resolved.
- Exact-head Rust Core Tests and Contract Validation queries for `a7d0a8484d4e0d259066aa5b1e41952741f1a3e6` returned no pull_request/push runs; combined status has no contexts. **Exact-head CI and Windows/macOS runtime execution are UNVERIFIED.** Prior successful runs on older heads do not validate this workflow revision.
- PR #70 declared base SHA `b9159e4f41f4338c0386022f293743e41b45c94a`; live PR #69 head is `1f3d681e7d997d95a179fcaa7b73eb419d13c1c9`. Compare live #69 -> #70 is diverged **46 ahead / 15 behind**, merge base `b9159e4...`. Live PR #67 head is `d0d22d2059baf1f96c8f8bc0bee5f2d8a6c0297b`; compare #67 -> #70 is diverged **56 ahead / 28 behind**, merge base `468a248...`. Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation is mandatory; do not merge/rebase from aggregate counters.
- Formal review submissions: 0; inline threads: 0; independent Windows SDK/FFI and macOS-native security reviews absent. Keep support claims limited to the tested NTFS fixture; no non-NTFS support is established.

**Disposition:** scoped source/workflow review complete with no new direct defect confirmed. Keep PR #70 draft/open pending exact-head CI, resolved-tree integration of #67's handle-bound NTFS admission, independent Windows/macOS native review and F-10 resolution. No source, PR state, base or branch history changed.


## PR #70 current-head refresh — 2026-12-15

- Re-fetched PR #70 at head `f3b792342f2fce71e2d36a3472a5b69d23c1583a`; reviewed the current full patch, including VHDX fixture preparation, descendant volume-boundary test, selected-mounted-folder-root test, FILE_ID_INFO sentinel rejection and APFS teardown.
- The current workflow explicitly invokes both Windows ignored tests and checks VHDX attachment separately from mountpoint state. It requires exactly one `Get-DiskImage` object with a boolean `Attached` property, checks DiskPart detach, classifies mountvol exit/stdout/stderr, verifies post-detach absence, and verifies fixture/helper removal. macOS cleanup parses `hdiutil info -plist`, matches image backing path, detaches discovered devices, verifies attachment absence and separately checks mountpoint absence before image deletion.
- The Windows adapter still uses path-based `GetVolumeInformationW`; PR #67's `GetVolumeInformationByHandleW` decision on the retained root handle is not present in this branch. Integrate both only after Git-enabled unique-commit/ordered-parent/resolved-tree review. The real-volume tests are complementary; they do not substitute for handle-bound root admission.
- Exact-head Rust Core Tests and Contract Validation for `f3b792342f2fce71e2d36a3472a5b69d23c1583a`: no pull_request workflow runs returned; exact-head validation is **UNVERIFIED**. Do not inherit prior CI on older commits.
- Formal review submissions: one author-associated COMMENTED review; inline review threads: 0; independent Windows-native/SDK review absent. PR remains open/draft/non-mergeable.
- No source change was made in this review. No PR merged/closed, no rebase/retarget/force update and no branch deletion.

**Disposition:** retain PR #70 as draft/open. Exact-head CI, PR #67/#69 ancestry/resolved-tree reconciliation, handle-bound NTFS admission and independent Windows-native review remain acceptance gates.
