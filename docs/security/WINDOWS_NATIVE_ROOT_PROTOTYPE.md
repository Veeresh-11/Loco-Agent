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


## Review follow-up — 2026-12-02 (PR #53)

Reviewed PR #53 exact head `dd286e0f7efc71ae2f4478ba6a1fd34ce115967c`, including `core/loco-core/src/windows_root_handle.rs` and this document. The read-only adapter traverses from a volume-GUID root using retained directory handles and uses native `NtCreateFile` for relative opens. Descendant directory opens omit `FILE_SHARE_DELETE`, and final-file opens use `FILE_SHARE_READ`, which are intentionally conservative sharing policies that pin objects against rename/delete and concurrent writes while handles remain open.

**Acceptance finding — the implementation does not enforce its documented filesystem support boundary.** `WindowsWorkspaceRoot::open` calls `GetDriveTypeW` and accepts `DRIVE_FIXED`; that identifies drive type, not filesystem type. No filesystem-name/type check is performed before the adapter is enabled. Consequently a fixed local volume with a non-NTFS filesystem is not rejected, although this document explicitly says non-NTFS behavior is not claimed. The adapter also derives identity from the legacy `BY_HANDLE_FILE_INFORMATION` 64-bit file index, whose uniqueness/availability must not be assumed across unvalidated filesystems.

**Required follow-up:** either enforce the supported filesystem allowlist at root acquisition and fail closed for every unvalidated filesystem, or validate and document the semantics/identity guarantees for each admitted filesystem. If NTFS is the only supported target, query the filesystem type from the opened volume and reject anything else before exposing the adapter. Keep the existing native `NtCreateFile`/FFI contract, `OBJ_DONT_REPARSE`, NTSTATUS handling, and file identity review as separate independent native-review gates; green cross-platform CI is not a substitute for Windows API contract review.

**Validation:** exact-head Rust Core Tests run #45171377621 passed on Ubuntu, macOS, and Windows; Contract Validation run #45171377675 passed. The Windows-only tests execute on the Windows runner; other platform jobs provide compile/test coverage only. No independent review submissions or inline review threads were present. PR #53 remains draft/open and is not accepted for merge.
