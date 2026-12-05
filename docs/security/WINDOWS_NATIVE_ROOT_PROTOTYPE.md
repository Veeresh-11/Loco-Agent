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
