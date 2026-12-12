# Windows Native Root Handle Prototype

Status: prototype / Windows CI validation required. This is not a Windows WorkspaceSnapshotAdapter and does not establish production security parity.

## Implemented boundary

The Windows-only Rust module `windows_root_handle` currently provides:

- Strict parsing of a canonical volume GUID root (`\\?\Volume{GUID}\`).
- A fixed-volume-only admission check.
- Initial root open through `CreateFileW` with directory semantics and open-reparse-point behavior.
- Root metadata inspection through GetFileInformationByHandle on the opened handle; require a directory, reject reparse-point attributes, and capture volume serial + file index.
- One-component-at-a-time directory traversal through `NtCreateFile` using the retained parent handle as `OBJECT_ATTRIBUTES.RootDirectory`.
- `OBJ_DONT_REPARSE` on each relative open, followed by handle metadata inspection and volume-identity comparison.
- Share read/write but deny delete sharing while each directory handle is retained, so the prototype fails closed on concurrent rename/delete attempts.
- Windows tests for current-temp-directory traversal, retained workspace and child-component rename denial, stable identity after a blocked component-replacement attempt, invalid path components, directory-symlink rejection where the runner permits symlink creation, and rejection of a real NTFS `IO_REPARSE_TAG_MOUNT_POINT` junction.

The implementation now includes a read-only `WindowsWorkspaceSnapshotAdapter` that opens final files relative to retained directory handles and captures bounded bytes into the shared snapshot payload contract. It still exposes no patch, write, process, or authorization operation.

## Important compatibility and security caveats

1. The initial root is opened directly by a volume GUID root path. The selected workspace path is not passed to `CreateFileW`; it is decomposed and traversed from the retained volume-root handle.
2. The relative-open implementation uses native `NtCreateFile` and a manually declared minimal FFI surface. Its structure layout, calling convention, access mask, and handle ownership must be reviewed for every supported Windows target.
3. Microsoft documentation describes `RootDirectory` relative resolution and `OBJ_DONT_REPARSE`, but the user-mode `NtCreateFile` page has narrower wording for object attributes. The prototype therefore treats every non-success status as a hard failure and also checks returned-handle metadata. Handle identity is read from the stable BY_HANDLE_FILE_INFORMATION structure rather than nightly-only Rust MetadataExt identity accessors. A Windows CI pass is measured compatibility evidence for that runner, not a universal contract across Windows versions, filesystems, or filter drivers.
4. The prototype allows ordinary sharing on the fixed volume-root handle, but denies delete sharing on traversed workspace directory handles. This is intentionally conservative and can cause sharing violations or compatibility issues. Those outcomes are errors, not reasons to fall back.
5. Only local fixed volumes are admitted. Network, removable, and non-NTFS behavior is not claimed.
6. Final-file capture now requests non-directory semantics, rejects reparse points and non-regular files from opened-handle metadata, rejects files with multiple hard links, enforces the request and global byte limits, and compares file identity, size, link count, attributes, creation time, and last-write time before/after the bounded read. The digest is generated and validated by the shared snapshot payload helper. These checks are fail-closed but are not an atomic filesystem snapshot guarantee.

## Validation required

The PR CI must compile and run the Windows-only tests on `windows-latest`, as well as retain the existing Linux/macOS test matrix. Before this module can be used for snapshots, follow-up work must add:

- A documented NTSTATUS-to-error mapping and native FFI review.
- Adversarial tests for volume mount-point configurations distinct from directory junctions, component replacement under concurrent pressure, and share violations across supported NTFS configurations. The current file-capture tests also cover regular and empty files, over-limit rejection, hard-link rejection, directory rejection, and delete-sharing pinning.
- Final-file opening with explicit non-directory semantics and opened-handle type/reparse checks.
- Bounded reads and identity/digest construction using the shared snapshot contract.
- A documented supported Windows version and filesystem matrix.

No path-based fallback is permitted. If a required operation or guarantee is unavailable, the Windows adapter must remain unavailable.


## Real secondary NTFS volume mount-point validation — 2026-12-05

The Windows test branch adds a real secondary-volume boundary fixture rather than treating a directory junction as equivalent to a volume mount point.

- The Windows workflow creates an expandable VHDX, attaches it, creates and formats an NTFS partition, and assigns it to `$RUNNER_TEMP/loco-windows-workspace/mounted`.
- It verifies the mount path resolves to a volume GUID and the volume label resolves to NTFS before exporting `LOCO_WINDOWS_MOUNT_WORKSPACE`.
- The ignored native test `rejects_real_secondary_ntfs_volume_mountpoint` is explicitly invoked by a dedicated workflow step. It confirms the workspace and mounted child resolve to distinct volume GUID roots, opens the workspace root, and requires capture of `mounted/probe.txt` to fail closed.
- Exact head: `f07175b81f7e6c0526f08c829adb18b6db22dc43`. Rust Core Tests run [#45186946850](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946850) passed Ubuntu, Windows and macOS. Windows job step “Prepare real NTFS volume mountpoint fixture”, “Verify real Windows volume mount boundary”, and “Detach real NTFS volume mountpoint fixture” all completed successfully. Contract Validation run [#45186946764](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946764) passed.
- The workflow's cleanup verifies that the mount point is gone before deleting the workspace directory. Minor maintenance note: the final `exit 0` follows best-effort `Remove-Item` calls and can mask a workspace/VHDX file cleanup failure after successful detach; the mountpoint-detach and residual-mount checks themselves are explicit and fail the job.
- This test establishes the exercised Windows runner's behavior for an NTFS secondary-volume mount point. It does not establish behavior for all Windows versions, storage drivers, filesystems, or arbitrary mount configurations. The branch is a scoped test/workflow review, not independent native API certification.


## Cleanup hardening follow-up — PR #70 real secondary NTFS volume fixture (2026-12-05)

- Scoped review of the current Windows VHDX workflow found that the cleanup step used `$ErrorActionPreference = 'Continue'` and ended with `exit 0` after best-effort `Remove-Item` calls. The mountpoint detach/residual-mount checks were explicit, but a failed deletion of the workspace directory or VHDX file could be masked by the final successful exit.
- Hardened `.github/workflows/rust-core-tests.yml` on branch `test/windows-real-volume-mountpoint`: after each `Remove-Item`, the workflow now checks whether the workspace or VHDX path still exists and throws a clear error if cleanup did not remove it. The existing VHDX detach and mountpoint residual checks remain unchanged.
- Workflow commit: `9f0fbc82eda0680850aecbb13e27a91383cd0af7`.
- The previously validated code head `f07175b81f7e6c0526f08c829adb18b6db22dc43` passed Rust Core Tests #45186946850 and Contract Validation #45186946764, including the real secondary NTFS volume-boundary test and detach/mountpoint cleanup. These earlier runs do **not** validate the new cleanup assertions. Exact-head CI for the workflow change is pending; verify the Windows step and cleanup before accepting this remediation.
- The test still establishes only hosted-runner NTFS secondary-volume behavior. It does not expand the filesystem allowlist or validate ReFS/FAT/exFAT, removable/network filesystems or all filter-driver configurations. Independent Windows SDK/FFI/security review remains required.
- PR #70 remains draft/open. No merge, close or branch deletion was performed.


## Exact-head validation — PR #70 cleanup hardening (2026-12-05)

- Cleanup workflow source commit: `9f0fbc82eda0680850aecbb13e27a91383cd0af7`; current PR/documentation head at this validation record: `1511815d956ba8f0cd0cffec9ab175b49231c41b`.
- Contract Validation [#47553923034](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47553923034) passed.
- Rust Core Tests [#47553923039](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47553923039), attempt 3, completed successfully across Ubuntu, macOS and Windows. The Windows job `145780907400` completed successfully for: secondary NTFS VHDX setup; core tests; explicit `rejects_real_secondary_ntfs_volume_mountpoint` invocation (1 passed); VHDX detach; residual mountpoint check; workspace deletion and post-delete absence check; VHDX deletion and post-delete absence check. Windows core suite reported 106 passed, 0 failed, 1 ignored; the one ignored mountpoint test was then explicitly run and passed.
- The previous attempts were cancelled; attempt 3 is the accepted exact-head evidence. The cleanup finding is addressed and validated on the hosted Windows runner. This does not establish behavior for non-NTFS filesystems, other Windows versions/drivers, or universal mount-manager semantics.
- PR #70 remains draft/open. Independent Windows SDK/FFI/security review and full ancestry reconciliation remain pending. No merge, close or branch deletion.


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


## PR #70 fail-closed VHDX fixture teardown — 2026-12-09

A follow-up review found that the Windows VHDX cleanup treated an empty `mountvol /L` response as proof of absence even when the command had failed; stderr was suppressed and the `mountvol /D` result was unchecked. The cleanup could therefore delete the workspace without proving the mounted volume was gone.

The workflow was hardened on `test/windows-real-volume-mountpoint`:

- `Invoke-MountVol` captures stdout, stderr and exit code separately.
- `Get-MountState` classifies a volume-GUID response as mounted and successful empty output as not mounted; nonzero exit, stderr and unknown output throw and preserve the fixture.
- Inline classifier regressions cover mounted, absent, query failure, unknown output and stderr.
- After DiskPart detach, the workflow checks mount state. If still mounted, it calls `mountvol /D`, checks the command result, and queries again. Workspace/VHDX deletion is reached only after successful confirmation that the mount is absent.
- The workflow removes and verifies the attach/detach DiskPart helper scripts after the fixture is removed.

Commits: `6c4efb49b3bf9cf3e7db557ffdd4dd9bc8472f4e` and `23f90bdb9a3b8f8aa3711aa5fb4323d9a4d64243`.

Static source inspection confirms the fail-closed classifier and post-detach verification are present. Exact-head Rust Core Tests and Contract Validation have not yet run for `23f90b...`; the remediation remains **runtime-unvalidated** until hosted Windows CI executes the VHDX setup, native mount-boundary test and cleanup.

The branch still lacks PR #67's handle-bound NTFS root-admission implementation. The Windows mountpoint test is scoped to its hosted NTFS fixture and does not replace that integration requirement or independent Windows-native review. Keep PR #70 draft/open.


## Exact-current-head review refresh — PR #70 Windows secondary-volume boundary — 2026-12-10

- Re-fetched PR #70 at docs-inclusive head `6538eae7a63314a3a1f6665a34966193e1aaf170`. Compared with prior review head `efb6862aad735616549a3e36f4162230c5427d92`, the only new commit changes `docs/security/NATIVE_FILESYSTEM_API_REVIEW.md` (+10 lines). Windows adapter source blob remains `8bbe4a43cface9fd105466765124442df2e5524e`; workflow blob remains `734c7edc2ba1c2a775155e8d34d85cc6ec5d3e9f`.
- Re-read the source test and full current workflow. The ignored native test is explicitly invoked; it resolves workspace and mounted child to distinct volume-GUID roots, confirms the secondary NTFS volume can be opened independently, writes an outside-mounted sentinel, and requires workspace-relative capture to fail closed. The inherited FILE_ID_INFO zero/all-0xFF sentinel guard remains present.
- Workflow teardown now uses the reviewed fail-closed mount state classifier: captures stdout/stderr/exit code separately; rejects nonzero exit, stderr and unknown output; checks DiskPart detach; runs `mountvol /D` only if still mounted; verifies post-detach absence before deleting workspace/VHDX; and removes/verifies both helper scripts. No new direct source/workflow defect was confirmed in static review.
- Exact-head Rust Core Tests and Contract Validation lookups for `6538eae...` returned no `pull_request`, `push`, or `workflow_dispatch` runs; combined status has no contexts. The prior green #47819410989/#47819411056 runs predate the fail-closed workflow update and do not validate the current workflow. **Current workflow cleanup is runtime-unverified.**
- **Integration blocker remains:** this branch's root admission still uses path-based `GetVolumeInformationW`; it does not include PR #67's handle-bound `GetVolumeInformationByHandleW` NTFS allowlist. The real-volume test proves the boundary on its hosted NTFS fixture, not the integrated root-admission policy. Keep the two changes separate until a Git-enabled resolved tree proves both are present.
- Live PR #69 parent head `1c9b31f51110f51bf75a52aef38d8fd2133841f7`; compare #69 -> #70 is **27 ahead / 9 behind**, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`. Live PR #67 head `424a9b43408d12ac0d365e5870d391d4054ef746`; compare #67 -> #70 is **37 ahead / 20 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. Compare to main is 223 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. PR #70 is open/draft/non-mergeable.
- Formal reviews: 0; inline review threads: 0; independent Windows SDK/FFI/security review absent.

**Disposition:** scoped current-head source/workflow review complete; no new direct defect confirmed. Exact-head CI is unverified for the cleanup remediation. Keep PR #70 open/draft; require current-head Windows CI, PR #67 handle-bound NTFS allowlist integration, live-parent resolved-tree reconciliation and independent native review before acceptance. No merge, close, rebase, retarget, force update or branch deletion.


## PR #70 exact-current-head review — selected-root and cross-volume coverage — 2026-12-10

- Current PR head: `8a26af9c429502b23053c4bb6249284f96076a1a`; Windows source blob `8bbe4a43cface9fd105466765124442df2e5524e`; workflow blob `734c7edc2ba1c2a775155e8d34d85cc6ec5d3e9f`.
- The native test proves a real secondary NTFS volume mounted beneath the workspace is rejected during workspace-relative descendant traversal. It does not prove the selected mounted-folder root is rejected: it converts the mounted child to its volume-GUID root and explicitly expects `WindowsWorkspaceRoot::open(&mounted_volume)` to succeed. PR #51 requires selected mounted-folder roots to be rejected rather than silently canonicalized to the mounted target volume. Add a distinct adversarial selected-root test.
- The current root-admission implementation still queries filesystem type by caller-supplied path using `GetVolumeInformationW` before opening the retained root. This is not handle-bound. PR #67's `GetVolumeInformationByHandleW` allowlist is absent. Do not treat the test branch as an integrated root-admission implementation until both requirements are present in the resolved tree.
- The workflow cleanup statically checks detach status, mountvol query status/output, optional dismount, post-dismount absence and deletion of workspace/VHDX/helper scripts. Exact-head CI is unverified for head `8a26af9...`.
- Keep PR #70 draft/open pending handle-bound NTFS integration, selected-root adversarial coverage, exact-head CI, resolved-tree reconciliation and independent Windows-native review.

## Selected mounted-folder root test added — 2026-12-10

A second ignored Windows-native test now treats the mounted-folder path itself as the selected workspace root. With the secondary NTFS VHDX fixture mounted beneath the workspace, it requires the path-to-volume-relative conversion to produce an empty suffix and requires adapter construction to fail with `InvalidComponent`; the same NTFS volume root remains independently admissible. This is deliberately separate from the existing test that rejects traversal into a mounted volume below a different workspace root.

The Windows Rust Core Tests workflow invokes the new test in its own step. Commits: source `136b271b4fc1acd18f04f3a80984ed73b9b25ecb`, workflow `e2717843146fd3a65bd667e592de2a9b4472d7d7`. Exact-head Windows execution and Contract Validation remain pending. The branch still lacks PR #67's handle-bound NTFS filesystem query and remains non-mergeable pending ancestry/resolved-tree reconciliation and independent native review.


## PR #70 exact-current-head review — FILE_ID_INFO sentinel rejection — 2026-12-11

- Reviewed PR #70 live implementation head `60619d7fa7d206ee076faeda4cfee4c57214437f` against prior reviewed head `8a26af9c429502b23053c4bb6249284f96076a1`; the compare is 7 commits ahead / 0 behind. The unique code delta is in `core/loco-core/src/windows_root_handle.rs` (37 additions) plus three workflow lines; remaining changes are review/roadmap documentation.
- `query_file_identity()` now validates the 128-bit `FILE_ID_INFO.FileId` before constructing `WindowsFileIdentity`. `validate_file_id()` rejects all-zero and all-0xFF sentinel values with `InvalidFileIdentity`; it does not add a weaker file-index fallback. Deterministic tests cover zero, all-0xFF and an ordinary non-sentinel ID. The rejection is applied on the shared identity-query path, so root/directory/file identity acquisition cannot silently accept the reserved sentinels.
- Reviewed the current workflow delta: helper-script cleanup is explicit and verifies removal after the VHDX/mount teardown. Existing fail-closed stdout/stderr/exit classification, DiskPart detach, optional `mountvol /D`, post-detach absence check and guarded deletion remain present. No new direct defect found in this narrow current-head delta.
- Exact-head Rust Core Tests and Contract Validation for `60619d7fa7d206ee076faeda4cfee4c57214437f`: no `pull_request`/`push` runs and no combined status contexts were returned. Earlier green runs predate this sentinel-validation delta; **exact-head CI is unverified**.
- Integration blockers unchanged: the branch still uses path-based `GetVolumeInformationW`, not PR #67's handle-bound `GetVolumeInformationByHandleW` NTFS allowlist; PR #70 vs live PR #67 is 45 ahead / 22 behind, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. Against live PR #69 it is 35 ahead / 12 behind, diverged at `b9159e4f41f4338c0386022f293743e41b45c94a`; against main it is 231 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. These aggregate comparisons do not prove resolved-tree correctness; Git-enabled ordered-parent/unique-commit audit remains required.
- Formal reviews and inline threads: 0. Independent Windows SDK/FFI/security review remains absent. PR #70 remains open/draft/non-mergeable; no merge, close, rebase, retarget, force update or branch deletion.
- **Disposition:** scoped exact-head review of the 7-commit delta complete; no new direct defect found. Exact-head CI, handle-bound NTFS allowlist integration, resolved-tree ancestry and independent native review remain acceptance gates.

## PR #70 exact-current-head refresh — Windows real secondary-volume boundary — 2026-12-11

- Current PR #70 docs-inclusive head before this review note: e505774d938757ba4d9bc3a426ac274dc8e40803; Windows source blob 0687a9b9068afce7a2b0b4ff195623edcbfcc2ad; workflow blob 19f6ce79de5611456771f5c74d193d82e40748ba.
- The Windows fixture creates an NTFS VHDX mounted under the workspace, checks a distinct volume-GUID root, explicitly runs nested mountpoint and selected-mounted-root tests, and verifies fail-closed capture. Exact-head CI is unverified; no runs/status contexts for the current head.
- Integration: current adapter still performs path-based GetVolumeInformationW before root acquisition. It lacks PR #67's retained-handle GetVolumeInformationByHandleW NTFS allowlist. Do not treat the real-volume test as proof of the final handle-bound admission policy.
- Stale inherited macOS workflow: the current workflow still has the older conditional hdiutil detach / unconditional sparse-image removal path. It does not contain PR #69's newer plist-based attachment-state verification and fail-closed teardown. PR #70's declared PR #69 base remains stale; compare to live PR #69 is 37 ahead / 12 behind, diverged at b9159e4...
- PR #67 vs PR #70 is 47 ahead / 26 behind, diverged at 468a248... Git-enabled ordered-parent/unique-commit/resolved-tree review is mandatory before combining the Windows branches.
- Windows cleanup checks DiskPart exit status and mountvol state but has no independent VHDX attachment-state query. Add/verify that condition before treating teardown as fully fail-closed. Keep NTFS/x64 scope bounded; independent Windows SDK/FFI review and macOS F-10 remain blockers.


## PR #70 VHDX attachment-state cleanup — 2026-12-12

The Windows real-secondary-volume fixture now verifies the backing VHDX attachment state independently from the mountpoint state. The workflow requires exactly one `Get-DiskImage -ImagePath` result with a boolean `Attached` property, checks before and after DiskPart detach, and checks again immediately before deleting the VHDX. An attached-but-unmounted image is therefore not treated as safe to delete; unknown state fails closed and preserves the fixture. Workflow commits: `5e0ce68fdbf7050da3abc3a8a99172904f3bcffa` and formatting-only `9c1cc993a18f8f3edc85b2095391ed921fb92d5b`. Exact-head Windows CI is still required.

The branch still uses path-based `GetVolumeInformationW` and lacks PR #67's retained-handle `GetVolumeInformationByHandleW` NTFS allowlist. The new teardown check does not resolve that root-admission integration gap. Keep the branch draft/open pending exact-head CI, Git-enabled resolved-tree reconciliation and independent Windows SDK/FFI review.
