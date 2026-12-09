# Native filesystem CI matrix

**Status:** this is a record of the hosted CI environments and native filesystem fixtures exercised by the Rust Core Tests workflow. It is not a declaration that every filesystem or operating-system release is supported in production.

## Exact CI run

Rust Core Tests [run #45353310385](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45353310385) completed successfully on all six jobs for the PR #113 environment-capture change. The explicit Windows/macOS matrix [run #45354176701](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354176701) completed successfully on all seven jobs. The expanded Linux/Windows/macOS matrix [run #45354964372](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354964372) completed successfully on all nine jobs: Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel, and macOS 26 arm64/Intel. The native Windows SDK ABI probe also passed on both Windows runner generations in [run #45358148067](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45358148067). The positive Linux tmpfs workspace-root case passed on all three Ubuntu runners in [run #45358956133](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45358956133). The positive Linux bind-mounted workspace-root case also passed on all three Ubuntu runners in [run #45363679116](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45363679116); Contract Validation [run #45363679156](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45363679156) passed. After merging the nested tmpfs test and positive tmpfs-root test into PR #112's feature branch, the exact combined head passed all nine jobs in [run #45359453083](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45359453083); Contract Validation [run #45359454019](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45359454019) also passed.

## Runner environments observed

| Runner | OS / build | Architecture | Workspace temporary filesystem |
|---|---|---|---|
| `ubuntu-22.04` | Ubuntu 22.04.5 LTS; kernel `6.8.0-1070-azure` | `x86_64` | `findmnt` reports `ext4` on `/dev/sda1`; `stat -f` reports the generic `ext2/ext3` statfs family; block size 4096 |
| `ubuntu-24.04` | Ubuntu 24.04.5 LTS; kernel `7.0.0-1014-aws` | `x86_64` | `findmnt` reports `ext4` on `/dev/mapper/cow-root`; `stat -f` reports the generic `ext2/ext3` statfs family; block size 4096 |
| `ubuntu-26.04` | Ubuntu 26.04.1 LTS; kernel `7.0.0-1020-azure` | `x86_64` | `findmnt` reports `ext4` on `/dev/nvme0n1p1`; `stat -f` reports the generic `ext2/ext3` statfs family; block size 4096 |
| `windows-2022` | Microsoft Windows Server 2022 Datacenter, version `10.0.20348`, build `20348`; PowerShell `7.6.10` | `X64` | Drive `D:`, NTFS, label `Temporary Storage`, allocation unit 4096 bytes |
| `windows-2025` | Microsoft Windows Server 2025 Datacenter, version `10.0.26100`, build `26100`; PowerShell `7.6.10` | `X64` | Drive `D:`, NTFS, label `Temporary Storage`, allocation unit 4096 bytes |
| `macos-15` | macOS `15.8.2`, build `24H232` | `arm64` | APFS native probes and nested APFS fixture passed; the workspace volume is hosted runner-managed |
| `macos-15-intel` | macOS `15.7.9`, build `24G830` | `x86_64` | APFS native probes and nested APFS fixture passed; the workspace volume is hosted runner-managed |
| `macos-26` | macOS `26.7.2`, build `25G332` | `arm64` | APFS native probes and nested APFS fixture passed; the workspace volume is hosted runner-managed |
| `macos-26-intel` | macOS `26.6.1`, build `25G76` | `x86_64` | APFS native probes and nested APFS fixture passed; the workspace volume is hosted runner-managed |

The Linux `findmnt` filesystem type (`ext4`) is the specific mount type. The `stat -f` value (`ext2/ext3`) is the generic statfs family string and must not be read as evidence that the mount is ext2 or ext3.

## Native filesystem fixtures exercised

| Platform | Fixture / native probe | Validation evidence |
|---|---|---|
| Ubuntu 22.04/24.04/26.04 | Bind-mounted directory placed beneath a workspace, with a sentinel outside the workspace | Setup, boundary verification, and cleanup passed on all three explicit runners in run #45354964372 |
| Ubuntu 22.04/24.04/26.04 | 128 MiB ext4 filesystem image loop-mounted beneath a workspace, with a sentinel on the mounted filesystem | Setup, distinct-filesystem boundary verification, and cleanup passed on all three explicit runners in run #45354964372 |
| Ubuntu 22.04/24.04/26.04 | 16 MiB tmpfs mounted beneath the ext4 workspace, with a sentinel on the tmpfs mount | Setup, `RESOLVE_NO_XDEV` rejection, and cleanup passed on all three runners in Rust Core Tests run #45356798536; all nine combined jobs later passed in #45359453083 |
| Ubuntu 22.04/24.04/26.04 | 16 MiB tmpfs mounted as the workspace root, with a direct-child sentinel | Root admission, exact-byte snapshot capture, payload validation, and unmount cleanup passed on all three runners in Rust Core Tests run #45358956133; all nine combined jobs later passed in #45359453083 |
| Ubuntu 22.04/24.04/26.04 | Bind-mounted directory mounted as the workspace root, with a source-directory sentinel | Root admission, exact-byte snapshot capture, payload validation, and unmount cleanup passed on all three runners in Rust Core Tests run #45363679116; Contract Validation #45363679156 passed |
| Windows Server 2022 and 2025 | Secondary NTFS VHDX volume mounted at a directory beneath a workspace | Setup, volume-boundary verification, and cleanup passed on both explicit runner labels in run #45354176701 |
| Windows Server 2022 and 2025 | C11 compile-time ABI probe against installed `windows.h` / `winternl.h` | All x64 layout assertions, `OBJ_DONT_REPARSE` valid-mask check, `FileIdInfo` enum value, and `NtCreateFile` signature passed with SDK 10.0.26100.0 in run #45358148067 |
| macOS 15 and 26, arm64 and Intel | Native bulk firmlink metadata and `O_RESOLVE_BENEATH` probes | Passed on all four listed runner builds |
| macOS 15 and 26, arm64 and Intel | Separate APFS volume mounted beneath a workspace | Setup, nested-volume boundary verification, and detach passed on all four runners |
| macOS 15 and 26, arm64 and Intel | Restrictive sandbox capability-loss probe and opened-handle System/Data identity regression | Passed; the latter is separately documented in [the macOS support matrix](MACOS_SNAPSHOT_SUPPORT_MATRIX.md) |

## Interpretation and limits

- These runs prove the workflow diagnostics and listed fixtures execute successfully on these exact hosted runner images. Linux now uses explicit `ubuntu-22.04`, `ubuntu-24.04`, and `ubuntu-26.04` labels; Windows uses explicit `windows-2022` and `windows-2025` labels. Do not infer an immutable OS support promise beyond the recorded builds.
- Linux's three hosted images reported kernels 6.8.0-1070-azure, 7.0.0-1014-aws, and 7.0.0-1020-azure respectively; Ubuntu 22.04's runner did not use the distribution's 5.15 GA kernel. The loop-mounted ext4 and tmpfs fixtures both verify that `RESOLVE_NO_XDEV` rejects mount crossings beneath the workspace. This does not establish root-workspace support for every filesystem or cover all kernel versions, mount options, or namespace configurations. The tmpfs root positive test demonstrates capture only on the three listed hosted runner builds. The bind-mounted root test demonstrates the same narrow positive case for a directory bind mount on those exact Ubuntu runner builds; it does not change the descendant no-cross-mount rule.
- Windows validation covers Windows Server 2022 build 20348 and Windows Server 2025 build 26100, both x64 with NTFS VHDX mountpoint fixtures. ReFS, FAT variants, network filesystems, other Windows builds, and other architectures remain untested here.
- macOS evidence is limited to the exact OS builds and architectures listed above. The System/Data firmlink conclusions remain scoped as stated in [the macOS support matrix](MACOS_SNAPSHOT_SUPPORT_MATRIX.md); this document does not broaden those security claims.
- Passing CI is not independent security review and does not authorize production enablement or merging the security stack.


## Branch review follow-up — Linux mount-root fixtures (2026-12-09)

The following merged test-only changes were source-reviewed against their unique diffs, native fixtures, cleanup and exact-head CI. Their merge destinations are the PR #112 feature branch, not the repository default branch.

- **PR #116 — nested tmpfs mount rejection:** branch `test/linux-tmpfs-mount-boundary`, head `143587fcd6394dea41f886d9d7957f147761711d`, merge commit `4a1c2692a632103d14fc31b580a19a1869babb91`. The fixture mounts 16 MiB tmpfs beneath the ext4 workspace, writes a sentinel, and the explicit ignored test checks distinct `st_dev`, sentinel bytes and fail-closed adapter capture. Cleanup uses `set -euo pipefail`, unmounts, rechecks mount state and only then removes the fixture. Rust Core Tests [#45356798536](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45356798536) passed all nine jobs (all three Ubuntu jobs explicitly passed setup, test and cleanup); Contract Validation [#45356798521](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45356798521) passed. The earlier PR description's eight-of-nine/queued note is stale; all nine jobs are now confirmed successful.
- **PR #118 — tmpfs workspace-root capture:** branch `test/linux-tmpfs-workspace-root`, head `10474957bcd2d804757e7f7bd526c433a8a1b5c2`, merge commit `9cf3611fb954ee51ccd335e025952ec9337a55f2`. The positive test checks root-device distinction from its parent, sentinel visibility, retained root path, exact direct-child bytes and snapshot payload validation. Cleanup fails visibly if unmount or residual-mount checks fail. Rust Core Tests [#45358956133](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45358956133) passed all nine jobs; Contract Validation [#45358956095](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45358956095) passed. Evidence is limited to Ubuntu 22.04.5, 24.04.5 and 26.04.1 runner builds.
- **PR #121 — bind-mounted workspace-root capture:** branch `test/linux-bind-mounted-workspace-root`, head `ddee8b86b00debbf55912540df986b273ec832dd`, merge commit `6a599e197d0877b68cff6fd81509b4d6f2b516e7`. The positive test verifies the source sentinel through the bind mount, accepts and retains the mounted root, captures exact bytes and validates the payload. Cleanup uses `set -euo pipefail`, unmounts, rechecks the mount and only then removes both fixture paths. Rust Core Tests [#45363679116](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45363679116) passed all nine jobs; Ubuntu 22.04/24.04/26.04 jobs explicitly passed the bind-root test and cleanup. Contract Validation [#45363679156](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45363679156) passed.

### Inherited bind-mount cleanup correction

Reviewing PR #121's stacked workflow exposed that the earlier **nested bind-mount fixture teardown** still used `set +e` and unconditional `exit 0`, unlike the newer tmpfs/ext4/root fixture cleanup steps. A failed unmount could therefore be hidden. Corrected the shared workflow on the current PR #112 branch in commit `a6a7c0f07392fdd71db6570819286d60bcf75ddf`: it now fails on unmount errors, preserves both fixture directories, rechecks that the mount is absent, and asserts cleanup. Exact-head CI for this correction is pending; no run was returned at the time of this update.

These are scoped fixture/code reviews, not independent security approval. All results remain limited to the named hosted runner builds; no general filesystem support expansion or production authorization change is implied.


## PR #112 workflow teardown follow-up — 2026-12-09

Reviewed the native fixture cleanup in the current PR #112 workflow and corrected two fail-open/incompletely verified paths:

- **macOS nested APFS:** replaced `set +e` and unconditional `exit 0` with `set -euo pipefail`; a failed `hdiutil detach` now reports failure and preserves the workspace/image. The workflow verifies the mount is absent before removing the mountpoint, workspace and sparse image, then asserts cleanup.
- **Windows secondary NTFS volume:** changed PowerShell to Stop semantics; checks DiskPart and mountvol exit codes; verifies the mountpoint is absent before workspace deletion; and asserts workspace and VHDX removal.

Workflow commit: `f6ad3baaaa06e47028b523e208af464db22766fd`.

No exact-head Rust Core Tests or Contract Validation run/status was found for this commit. Historical successful matrices in this document apply to earlier trees only and do not validate this workflow correction. Keep the cleanup validation pending until exact-head CI completes. This is implementation-author review, not independent platform security approval.


### PR #112 APFS setup-failure cleanup refinement

The APFS teardown now removes the mountpoint/workspace directories only when they exist, so an earlier fixture-setup failure does not create a secondary `rmdir` error. Final absence assertions remain mandatory. Workflow follow-up commit: `31f2c15b802ecc0a2fc11c992e95c5ab1457210c`. Exact-head CI remains pending.


## APFS cleanup mount-table inspection hardening — 2026-12-09

The nested APFS fixture teardown previously used `if mount | grep ...`; under `set -euo pipefail`, a failed `mount` command could be interpreted by the conditional as “no matching mount” and allow cleanup to continue. The cleanup now captures the complete mount-table output and explicitly fails while preserving the workspace/image if the initial inspection or post-detach inspection fails. It uses a shell substring check against the captured output, detaches only when the mountpoint is present, rechecks after detach, and refuses fixture deletion if still mounted.

- Workflow commit: `e7a200631580871e484c3b32f1275df3493d6938`.
- This is a cleanup-safety change only; it does not alter the APFS adapter or production filesystem policy.
- Exact-head Rust Core Tests and Contract Validation for the new head are pending; no success is claimed until all nine platform jobs and applicable contract checks finish. PR #112 remains draft/open pending dependency ancestry, authoritative Windows API contract resolution and independent native security review.


## PR #112 current-head cleanup review — 2026-12-09

Reviewed current branch head `74ee69908761e82cd5a63bddf6a58fb6473c3d86` and workflow blob `c27813a40fd3fed50d850cb8ed029717d43a2938`.

### Confirmed scoped result

- The APFS teardown captures the mount table, fails while preserving the workspace/image when inspection fails, detaches only when the mount is present, rechecks after detach, and removes fixture paths only after the mount is absent.
- The macOS resolve-beneath probe now verifies that the unguarded parent traversal succeeds before checking that the guarded traversal is denied. It accepts the observed EACCES and ENOTCAPABLE denial codes.
- The Linux tmpfs/bind-root tests assert the mounted-root capture and mount-crossing behavior; teardown steps use strict shell error handling and refuse removal while a mount remains.

### Finding — Windows mount-state query can fail open

The Windows secondary NTFS cleanup runs `mountvol $mountpoint /L` twice. It records `$LASTEXITCODE`, but does not fail when the query itself returns a non-zero status. In the first query this skips `mountvol /D`; in the second it skips the “mount remains” guard. The script then proceeds to delete the workspace and VHDX. An unsuccessful/ambiguous mount-state inspection is not proof that the mount is absent.

**Required correction:** explicitly distinguish a documented “not mounted” outcome from an inspection/command failure for the supported Windows runners. Fail and preserve fixture paths on an ambiguous or failed query. Apply the same fail-closed rule to post-detach verification. Add regression coverage for query failure and a still-mounted volume. Do not assume all non-zero `mountvol /L` results mean “not mounted” without verifying that contract.

Review comment: [PR #112 comment #7552421091](https://github.com/Veeresh-11/Loco-Agent/pull/112#issuecomment-7552421091).

### Validation and disposition

- PR #112 remains open/draft and GitHub reports non-mergeable.
- Exact-head pull_request/push workflow lookups for `74ee69908761e82cd5a63bddf6a58fb6473c3d86` returned no workflow runs; exact-head status contexts were not available. Historical green runs are for earlier commits and do not validate this head.
- The Windows `OBJ_DONT_REPARSE` user-mode contract caveat, macOS firmlink semantics, dependency ancestry/resolved-tree reconciliation, and independent native security review remain open.
- **Disposition:** scoped current-head review completed with one actionable Windows cleanup finding. Not CI-validated and not merge-ready. Keep draft/open until corrected and exact-head matrix validation passes.
