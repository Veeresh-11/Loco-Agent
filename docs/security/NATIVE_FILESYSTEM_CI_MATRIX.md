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


## Fixture teardown verification follow-up — 2026-12-05

A review of the merged PR #113 workflow found that the Linux bind-mount and macOS nested-APFS teardown steps used `set +e` and unconditionally exited zero. If `umount` or `hdiutil detach` failed, the mount could remain active while the workflow still reported cleanup success; the APFS step also removed the sparse-image file without first requiring proof of detach.

The follow-up workflow commit `6dc89c9e8709141026eb93ac036fb802dedd1a9a` changes both teardown steps to fail closed:
- Linux bind-mount teardown uses `set -euo pipefail`, checks mount state after `umount`, exits nonzero if still mounted, and only then removes workspace/external fixture directories.
- macOS APFS teardown uses `set -euo pipefail`, checks mount state after `hdiutil detach`, exits nonzero if still mounted, and only then removes the workspace and sparse-image file.

The distinct ext4, tmpfs, Windows NTFS, and other macOS fixture cleanup steps already perform post-detach checks and were not changed. Historical runs #45354964372 and #45355382115 demonstrate fixture setup/test success, but the prior Linux-bind/APFS cleanup commands could not prove teardown because their exit status was forced to zero. Exact-head CI for this follow-up must pass before claiming cleanup verification is hardened.


## Exact-head teardown validation — PR #185 (2026-12-05)

The fail-closed teardown change at code head `784734cfd080ea11343ad67ba8af2bc580bc3a59` passed Rust Core Tests [run #47491258840](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491258840) on all nine configured runners:
- Ubuntu 22.04, 24.04, and 26.04: real bind-mount boundary tests passed and the hardened Linux bind-mount teardown steps completed successfully on all three.
- Windows Server 2022 and 2025: core tests and the real secondary NTFS VHDX mountpoint fixture/cleanup passed.
- macOS 15 arm64/Intel and macOS 26 arm64/Intel: nested APFS boundary tests and hardened APFS detach steps completed successfully on all four.

All nine jobs and the workflow run concluded successfully. This validates the cleanup workflow on the exact hosted runner builds in this matrix. It does not expand the filesystem/OS support declaration and does not replace independent native security review.

## Mount-state query error handling — PR #185 follow-up (2026-12-05)

The teardown review found that the shell's conditional form treated a failed mount-state query the same as a successful query reporting "not mounted". The Linux cleanup steps now use `scripts/mount-state-query.sh`: util-linux `mountpoint(1)` exit code 0 means mounted, exit code 32 means not mounted, and all other statuses (including query/permission errors) are propagated as failures. See the [util-linux mountpoint(1) exit-status contract](https://man7.org/linux/man-pages/man1/mountpoint.1.html).

The macOS APFS cleanup now captures the full `mount` output via a checked command substitution before matching the fixture path; a failed `mount` query aborts cleanup instead of being interpreted as an empty match.

A mock-based regression script, `scripts/test-mount-state-query.sh`, exercises mounted/unmounted results, Linux query failures (including command-not-found), and macOS mount-query failures. The Rust Core Tests workflow runs this regression on Linux and includes both helper scripts in its path filters.

These are CI-fixture reliability changes only. They do not change production filesystem authorization behavior or establish platform security acceptance. Exact-head CI for the updated workflow must pass before this follow-up is considered validated.


## Current review — PR #185 mount-state query failure handling (2026-12-05)

Reviewed the current helper/workflow implementation on PR #185. The reviewed code change is workflow/test-only; it does not change production filesystem authorization.

### Review result
- `scripts/mount-state-query.sh` distinguishes util-linux `mountpoint -q` exit 0 (mounted) from exit 32 (not a mountpoint). Other statuses are propagated as errors, so an operational/query failure is not treated as proof that cleanup is safe.
- The macOS helper captures `mount` output in a checked command substitution. A failed `mount` invocation propagates before the workflow can remove the APFS workspace/image.
- `scripts/test-mount-state-query.sh` exercises Linux status 0/32 and error statuses 1/127, plus macOS output and error statuses 1/127. The Rust Core Tests workflow runs this regression on Ubuntu jobs.
- The Linux cleanup steps remove fixture paths only after a confirmed unmounted state. The macOS APFS cleanup similarly verifies detach before removing its workspace and sparse image.
- No further defect was confirmed in this scoped helper/workflow review. The prior inline review threads point at the replaced conditional query code and are outdated; they should not be treated as a substitute for validating the replacement.

### Exact validation
- Workflow-code head: `7d2d4e3c117afae0f537757b5c200efa9585fa4e`.
- Rust Core Tests [run #47499247890](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47499247890) completed successfully across all nine jobs: Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, and macOS 15/26 arm64/Intel.
- The new `Test fail-closed mount-state query handling` step passed on all three Ubuntu jobs. The real Linux bind-mount cleanup passed on all three Ubuntu jobs; nested APFS detach passed on all four macOS jobs; NTFS cleanup passed on both Windows jobs.
- The run is attached to the workflow-code commit above. The current PR head `02235361fac2f3860ab4ad63f400902c1c72ae1d` is a documentation-only successor; a separate pull-request event run #47499287078 for that docs head was cancelled. The successful workflow-code run is applicable because the workflow/helper implementation is unchanged by the documentation-only successor.
- PR #185 compare is 8 commits ahead / 0 behind its declared base `fac19f4c2aaef0bfd5e570dd3b93ff741760db61`, with merge base equal to base. GitHub reports the PR mergeable.
- PR review submissions are author-associated COMMENTs only; two old inline threads remain unresolved/outdated. No independent approval is present.

### Disposition
Scoped first-pass review: no blocking defect found in the current helper/workflow code. Record the mount-state query regression and nine-runner evidence as validated on the exact workflow-code head, not as production filesystem security acceptance. PR #185 remains draft/open pending independent native security review and the wider Order 2 gates. This change does not resolve macOS firmlink issue #74 or the Windows native API support-contract question.


## PR #185 exact-current-head review and validation refresh — 2026-12-09

- Re-reviewed exact PR head `ad5d077fc0b8827c55ea69a29dcb6a0da888e108`: complete five-file delta, `scripts/mount-state-query.sh`, `scripts/test-mount-state-query.sh`, Rust Core Tests workflow and both support/evidence documents.
- Linux mount-state helper distinguishes `mountpoint -q` status 0 (mounted) from status 32 (not a mountpoint); other statuses propagate as errors. Linux cleanup confirms unmounted state after teardown before removing fixture directories.
- macOS helper captures the full `mount` table through a checked command substitution; query failure aborts cleanup. APFS teardown rechecks the table after detach before removing workspace/image.
- Mock regression covers Linux statuses 0/32/1/127 and macOS successful output/failures 1/127.
- Exact-current-head Rust Core Tests [run #47526693077](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47526693077) completed successfully on all nine jobs: Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel and macOS 26 arm64/Intel.
- Step-level evidence: the new mount-state regression passed on all three Ubuntu jobs; Linux bind-mount boundary and cleanup passed; nested APFS boundary and detach passed on all four macOS jobs; NTFS VHDX fixture/boundary/cleanup passed on both Windows jobs.
- Compare against declared base `fac19f4c2aaef0bfd5e570dd3b93ff741760db61`: 9 ahead / 0 behind; merge base equals base. This does not replace a full unique-commit/resolved-tree review.
- Review comment posted: [#7554534032](https://github.com/Veeresh-11/Loco-Agent/pull/185#issuecomment-7554534032). No new blocking defect found in this scoped CI-fixture review. Prior inline threads refer to superseded code; no independent native security approval is recorded.
- PR #185 remains draft/open pending independent native review and broader native filesystem/security stack acceptance. This CI-fixture work does not authorize production filesystem capability enablement.


## Current-head refresh — PR #185 mount-state query and fixture teardown — 2026-12-11

- Re-fetched PR #185 at current head `de077b25c943f4dba94742351d40c514d1d73e46`; it remains open/draft and GitHub reports `mergeable=false`. Current changed paths are the Rust Core Tests workflow, two native filesystem evidence/support documents, and the mount-state query helper plus its regression script.
- Re-read the full changed-file patch for the workflow, `scripts/mount-state-query.sh`, and `scripts/test-mount-state-query.sh`. The Linux helper treats util-linux `mountpoint -q` status 0 as mounted and status 32 as confirmed unmounted; other statuses (including command-not-found/operational errors) are propagated. The macOS helper captures `mount` output through a checked command substitution so query failure is not treated as a successful no-match. Cleanup rechecks state after unmount/detach and refuses to remove fixture paths/images while a mount remains or query state is unknown.
- The regression script mocks Linux statuses 0/32/1/127 and macOS successful output/failures 1/127. Workflow path filters include both helper scripts, and the regression runs on Linux jobs. Existing teardown checks are retained for Linux tmpfs/loop/bind roots, macOS APFS, and Windows NTFS fixtures.
- Compared the current branch blobs with previously validated code head `ad5d077fc0b8827c55ea69a29dcb6a0da888e108`: workflow blob `310b61d8b09c5feebbda30bcd05614b5a851047c`, helper blob `af96f5ef32810d3822ae2e2c54ff2418e6b901a0`, and regression blob `2228b5a888aade7f8d978553fdc3d123f46a790e` are unchanged. This establishes source/workflow identity with the previously validated code head; it does not establish that the current documentation-inclusive head itself has a new run.
- Exact current head `de077b25c943f4dba94742351d40c514d1d73e46`: pull_request workflow lookup returned zero runs and combined status returned zero contexts. The current code/workflow blobs are byte-for-byte identical to the previously validated head `ad5d077...`, whose Rust Core Tests run [#47526693077](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47526693077) passed all nine jobs, including the three Ubuntu query-regression/cleanup jobs, four macOS APFS teardown jobs, and both Windows NTFS fixture/cleanup jobs. No new exact-current-head run is claimed.
- PR declared-base comparison is 10 ahead / 0 behind with merge base equal to the declared base `fac19f4c2aaef0bfd5e570dd3b93ff741760db61`. GitHub reports `mergeable=false`; live base movement and resolved-tree state still require reconciliation. The two old inline threads are unresolved but outdated: they point to the superseded query conditionals that the current helper replaces. Preserve them as historical review findings, but do not misclassify them as current-code defects.
- Formal review submissions are owner-associated COMMENTED reviews; no independent native security approval is present. Focused first-party outcome: no new blocking defect found in the current helper/workflow source. Keep PR #185 open/draft pending independent native review, current base ancestry/resolved-tree audit and final stack acceptance. This CI-fixture change does not authorize production filesystem capability enablement.
