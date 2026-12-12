# Native filesystem CI matrix

**Status:** this is a record of the hosted CI environments and native filesystem fixtures exercised by the Rust Core Tests workflow. It is not a declaration that every filesystem or operating-system release is supported in production.

## Exact CI run

Rust Core Tests [run #45353310385](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45353310385) completed successfully on all six jobs for the PR #113 environment-capture change. The explicit Windows/macOS matrix [run #45354176701](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354176701) completed successfully on all seven jobs. The expanded Linux/Windows/macOS matrix [run #45354964372](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354964372) completed successfully on all nine jobs: Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel, and macOS 26 arm64/Intel. All native diagnostic steps, platform-specific fixtures, core unit tests, and fixture cleanup steps completed successfully.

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

| Platform | Fixture | Result in run #45353310385 |
|---|---|---|
| Ubuntu 22.04/24.04/26.04 | Bind-mounted directory placed beneath a workspace, with a sentinel outside the workspace | Setup, boundary verification, and cleanup passed on all three explicit runners in run #45354964372 |
| Ubuntu 22.04/24.04/26.04 | 128 MiB ext4 filesystem image loop-mounted beneath a workspace, with a sentinel on the mounted filesystem | Setup, distinct-filesystem boundary verification, and cleanup passed on all three explicit runners in run #45354964372 |
| Windows Server 2022 and 2025 | Secondary NTFS VHDX volume mounted at a directory beneath a workspace | Setup, volume-boundary verification, and cleanup passed on both explicit runner labels in run #45354176701 |
| macOS 15 and 26, arm64 and Intel | Native bulk firmlink metadata and `O_RESOLVE_BENEATH` probes | Passed on all four listed runner builds |
| macOS 15 and 26, arm64 and Intel | Separate APFS volume mounted beneath a workspace | Setup, nested-volume boundary verification, and detach passed on all four runners |
| macOS 15 and 26, arm64 and Intel | Restrictive sandbox capability-loss probe and opened-handle System/Data identity regression | Passed; the latter is separately documented in [the macOS support matrix](MACOS_SNAPSHOT_SUPPORT_MATRIX.md) |

## Interpretation and limits

- These runs prove the workflow diagnostics and listed fixtures execute successfully on these exact hosted runner images. Linux now uses explicit `ubuntu-22.04`, `ubuntu-24.04`, and `ubuntu-26.04` labels; Windows uses explicit `windows-2022` and `windows-2025` labels. Do not infer an immutable OS support promise beyond the recorded builds.
- Linux's three hosted images reported kernels 6.8.0-1070-azure, 7.0.0-1014-aws, and 7.0.0-1020-azure respectively; Ubuntu 22.04's runner did not use the distribution's 5.15 GA kernel. The loop-mounted ext4 fixture is a separate filesystem boundary test. This is not a broad matrix of Linux filesystem types, kernel versions, mount options, or namespace configurations.
- Windows validation covers Windows Server 2022 build 20348 and Windows Server 2025 build 26100, both x64 with NTFS VHDX mountpoint fixtures. ReFS, FAT variants, network filesystems, other Windows builds, and other architectures remain untested here.
- macOS evidence is limited to the exact OS builds and architectures listed above. The System/Data firmlink conclusions remain scoped as stated in [the macOS support matrix](MACOS_SNAPSHOT_SUPPORT_MATRIX.md); this document does not broaden those security claims.
- Passing CI is not independent security review and does not authorize production enablement or merging the security stack.


## PR #115 — explicit Ubuntu runner matrix review — 2026-12-07

Reviewed the complete two-file PR #115 delta at exact head `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef`.

- Workflow delta replaces `ubuntu-latest` with explicit `ubuntu-22.04`, `ubuntu-24.04`, and `ubuntu-26.04` matrix entries; Windows 2022/2025 and macOS 15/26 arm64/Intel legs are preserved. Top-level workflow permission remains `contents: read`; no write/deploy capability is introduced by this PR.
- The CI evidence document records runner distribution/kernel/architecture/filesystem observations and appropriately narrows claims: Ubuntu 22.04 hosted runner used a 6.8 HWE kernel, not the 5.15 GA kernel; the ext4 loop mount proves a distinct filesystem fixture only, not broad kernel/filesystem support.
- Exact-head Rust Core Tests [#45354964372](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354964372) passed all nine matrix jobs. Each Ubuntu leg passed core tests, real bind-mount boundary, distinct ext4 loop-mount boundary and cleanup. Windows and macOS jobs passed their configured tests and platform-specific fixtures.
- PR #115 is merged into `ci/native-filesystem-platform-matrix`. Compare confirms the child branch is 0 ahead / 2 behind that base, with no unique commits remaining. Against current main it is heavily diverged (414 ahead / 106 behind); the merged target branch is the continuing integration line, not main.
- Existing review record is owner-authored COMMENTED only; no independent approval or inline threads. This scoped CI-matrix review found no new defect. It does not approve the underlying native filesystem security boundary.

**Disposition:** completed and superseded by the merged nine-runner platform matrix. Keep branch retirement deferred until repository-wide secondary audit. Do not infer kernel 5.15 coverage or universal platform support from this run.


## Branch `ci/ubuntu-version-matrix` current-head review — 2026-12-12

- Exact branch head `5b981fd4cd91c636dc8a8720ed593b5e2b6671f6` is a documentation-only review commit adding the PR #115 matrix assessment. Its unique diff relative to merge base `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef` changes only this CI matrix document; the nine-runner workflow source is inherited unchanged.
- The underlying PR #115 code head `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef` replaced `ubuntu-latest` with explicit `ubuntu-22.04`, `ubuntu-24.04`, and `ubuntu-26.04` while retaining Windows Server 2022/2025 and macOS 15/26 arm64/Intel. Exact PR #115 run **#45354964372** passed all nine matrix jobs and the configured native fixtures/cleanup.
- Current branch head has no exact-head pull_request/push runs and no combined status contexts; this is expected for its documentation-only tip. The successful source-head run is evidence for the inherited workflow, not a run on this doc commit.
- Compared with current `ci/native-filesystem-platform-matrix` head `e8397421558a389710fa4593987a04d3c61d1434`: 1 ahead / 4 behind, diverged at `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef`. The four commits on the matrix branch are the later integration/documentation updates; no unique runtime/workflow source remains on this branch.
- The inherited workflow still has mutable checkout/toolchain tags, default checkout credential persistence, Cargo invocations without `--locked`, and incomplete main-push path coverage. Those are addressed in part by descendant PR #199, whose current-head Rust Core Tests and native artifact/VSIX workflows have passed; #199 remains unmerged and independent review is pending.
- PR #115 was merged into `ci/native-filesystem-platform-matrix`; this branch is a historical review/documentation branch, not a separate active integration target. No independent security approval is recorded.

**Disposition:** scoped branch review complete; no source-code defect in this documentation-only tip. Preserve for final secondary audit and do not merge/delete until branch retirement decisions. The nine-runner matrix does not itself certify all OS builds/filesystems or the underlying native filesystem security boundary.
