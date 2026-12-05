# Native filesystem snapshot adapter — CI environment matrix

**Status:** evidence inventory for the exact hosted CI environments recorded below. This is not a production support declaration and does not imply compatibility with every OS release, architecture, filesystem, mount namespace, or APFS layout.

## Latest explicit full matrix

Rust Core Tests [run #45354964372](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354964372) passed all nine jobs:
- Ubuntu 22.04, 24.04, and 26.04 (x86_64)
- Windows Server 2022 and 2025 (x64)
- macOS 15 arm64 and Intel
- macOS 26 arm64 and Intel

The earlier six-job PR #113 environment-capture run [#45353310385](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45353310385) is historical baseline evidence, not the latest full matrix. The nine-job run supersedes it for the explicit OS/architecture matrix.

## Recorded environments

| OS / runner | Exact OS build / kernel | Architecture | Temporary filesystem / fixture evidence |
|---|---|---|---|
| Ubuntu `ubuntu-22.04` | Ubuntu 22.04.5 LTS; kernel `6.8.0-1070-azure` | x86_64 | ext4 workspace; bind mount and distinct ext4 loop-mount fixtures passed |
| Ubuntu `ubuntu-24.04` | Ubuntu 24.04.5 LTS; kernel `7.0.0-1014-aws` | x86_64 | ext4 workspace; bind mount and distinct ext4 loop-mount fixtures passed |
| Ubuntu `ubuntu-26.04` | Ubuntu 26.04.1 LTS; kernel `7.0.0-1020-azure` | x86_64 | ext4 workspace; bind mount and distinct ext4 loop-mount fixtures passed |
| Windows `windows-2022` | Windows Server 2022 Datacenter, version `10.0.20348`, build `20348` | x64 | NTFS temporary volume; secondary NTFS VHDX mountpoint fixture passed |
| Windows `windows-2025` | Windows Server 2025 Datacenter, version `10.0.26100`, build `26100` | x64 | NTFS temporary volume; secondary NTFS VHDX mountpoint fixture passed |
| macOS `macos-15` | macOS 15.8.2, build `24H232` | arm64 | APFS probes, nested APFS fixture, and opened-handle System/Data identity regression passed |
| macOS `macos-15-intel` | macOS 15.7.9, build `24G830` | x86_64 | APFS probes, nested APFS fixture, and opened-handle System/Data identity regression passed |
| macOS `macos-26` | macOS 26.7.2, build `25G332` | arm64 | APFS probes, nested APFS fixture, and opened-handle System/Data identity regression passed |
| macOS `macos-26-intel` | macOS 26.6.1, build `25G76` | x86_64 | APFS probes, nested APFS fixture, and opened-handle System/Data identity regression passed |

The Ubuntu 22.04 hosted runner used a 6.8 HWE/Azure kernel, not the distribution's 5.15 GA kernel. Do not infer 5.15 validation from the Ubuntu 22.04 label. The Linux `findmnt` type `ext4` is the specific filesystem; `stat -f` may report the generic `ext2/ext3` statfs family and must not be interpreted as ext2/ext3.

## Additional fixture evidence

- Nested tmpfs mount rejection passed on Ubuntu 22.04/24.04/26.04 in Rust Core Tests [#45356798536](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45356798536).
- Positive tmpfs workspace-root capture passed on all three Ubuntu runners in [#45358956133](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45358956133).
- Positive bind-mounted workspace-root capture passed on all three Ubuntu runners in [#45363679116](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45363679116); Contract Validation [#45363679156](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45363679156) passed.
- The full combined nine-job matrix after the tmpfs and platform-matrix additions passed in [#45359453083](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45359453083); Contract Validation [#45359454019](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45359454019) passed.
- Windows SDK ABI probe compiled against the installed SDK headers on Server 2022 and 2025 in [#45358148067](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45358148067).

## What this evidence establishes

- The explicit matrix validates the listed hosted OS builds and architectures, not every release or hardware configuration.
- Linux evidence covers the listed Ubuntu runners, ext4 workspace storage, bind mounts, a distinct ext4 loop mount, and the named tmpfs cases. It is not a broad matrix of filesystems, kernels, mount namespaces, or container configurations.
- Windows evidence covers Server 2022 build 20348 and Server 2025 build 26100, both x64/NTFS. ReFS, FAT variants, network/removable filesystems, other Windows builds, and other architectures remain unverified.
- macOS evidence is limited to the four exact OS/build/architecture combinations listed above. Earlier/future releases, non-APFS filesystems, external APFS volumes, snapshots, sealed-system variants, and unusual volume-group layouts remain unverified.
- Hosted runner labels and images can change. Refresh exact OS/kernel/image observations for subsequent runs rather than treating these observations as a stable minimum-version contract.
- Passing CI does not replace independent security review and does not authorize production enablement or merging the security stack.

## Related evidence

- [Native filesystem CI matrix and fixture details](NATIVE_FILESYSTEM_CI_MATRIX.md)
- [Native filesystem API review](NATIVE_FILESYSTEM_API_REVIEW.md)
- [macOS firmlink-specific support matrix](MACOS_SNAPSHOT_SUPPORT_MATRIX.md)
- [macOS firmlink XNU audit](MACOS_FIRMLINK_XNU_AUDIT.md)
- [PR #113 — Linux and Windows environment capture](https://github.com/Veeresh-11/Loco-Agent/pull/113)
