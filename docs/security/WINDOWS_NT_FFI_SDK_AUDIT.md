# Windows x64 native FFI and SDK contract audit

**Date:** 2026-11-24  
**Scope:** Source-level comparison of the Windows x64 declarations in `core/loco-core/src/windows_root_handle.rs` against Microsoft's published Win32/WDK definitions, plus the exact hosted Windows test evidence available to this branch.

**Disposition:** The asserted x64 layouts and function parameter shapes match the published definitions reviewed below. This is not an independent security review, a complete audit of every Windows SDK release, or proof of runtime behavior beyond the exact hosted runner tested. One documentation-contract mismatch around `OBJ_DONT_REPARSE` remains an explicit blocker for broad claims.

## ABI declaration comparison

| Rust declaration | Microsoft definition | x64 layout asserted in Rust | Static comparison |
|---|---|---|---|
| `UnicodeString` | `UNICODE_STRING { USHORT Length; USHORT MaximumLength; PWSTR Buffer; }` | size 16, align 8; offsets 0, 2, 8 | Matches |
| `ObjectAttributes` | `OBJECT_ATTRIBUTES { ULONG Length; HANDLE RootDirectory; PUNICODE_STRING ObjectName; ULONG Attributes; PVOID SecurityDescriptor; PVOID SecurityQualityOfService; }` | size 48, align 8; offsets 0, 8, 16, 24, 32, 40 | Matches |
| `IoStatusValue` + `IoStatusBlock` | `IO_STATUS_BLOCK` union of `NTSTATUS` / `PVOID`, followed by `ULONG_PTR Information` | union size/alignment 8; block size 16, align 8; information offset 8 | Matches |
| `FileTime` | `FILETIME { DWORD low; DWORD high; }` | size 8, align 4; offsets 0, 4 | Matches |
| `ByHandleFileInformation` | `BY_HANDLE_FILE_INFORMATION` with three `FILETIME` fields and the documented DWORD fields | size 52, align 4; asserted offsets 0 through 48 | Matches |
| `FileIdInfo` | `FILE_ID_INFO { ULONGLONG VolumeSerialNumber; FILE_ID_128 FileId; }` | size 24, align 8; offsets 0, 8 | Matches |

This is a type/field-layout comparison, not a build-time inclusion of Microsoft's SDK headers. The assertions detect drift in the Rust declarations but cannot automatically detect a future SDK contract change. The module deliberately compile-errors for Windows targets other than x86_64.

## Function signature and parameter audit

### `NtCreateFile`

The Rust declaration has the same 11-parameter order and widths as Microsoft's user-mode `winternl.h` signature:

1. `PHANDLE` output
2. `ACCESS_MASK` desired access
3. `POBJECT_ATTRIBUTES`
4. `PIO_STATUS_BLOCK`
5. `PLARGE_INTEGER` allocation size
6. `ULONG` file attributes
7. `ULONG` share access
8. `ULONG` create disposition
9. `ULONG` create options
10. `PVOID` EA buffer
11. `ULONG` EA length

The Rust pointer to `i64` represents the 8-byte `LARGE_INTEGER` storage used for the optional allocation size. `i32` is the 32-bit `NTSTATUS` return representation; the other scalar parameters are 32-bit unsigned values. `extern "system"` is used, and the module restricts the declaration to x64.

The selected flags align with the documented parameter semantics:
- Directory opens request `FILE_LIST_DIRECTORY | FILE_TRAVERSE | FILE_READ_ATTRIBUTES | SYNCHRONIZE`; they do not request `FILE_READ_DATA` on a directory.
- File opens request `FILE_READ_DATA | FILE_READ_ATTRIBUTES | SYNCHRONIZE`.
- Both use `FILE_OPEN` (open existing, do not create) and `FILE_SYNCHRONOUS_IO_NONALERT`; Microsoft documents that synchronous I/O options require `SYNCHRONIZE`, which is present.
- The directory and file share modes intentionally omit delete and/or write sharing to pin handles and fail closed on conflicts.
- The code checks the returned `NTSTATUS` and treats negative statuses as failure. The supplied `IO_STATUS_BLOCK` is not used as a success substitute.

### Win32 information functions

The declarations for `GetFileInformationByHandle`, `GetFileInformationByHandleEx`, and `GetVolumeInformationW` use pointer, `DWORD`/enum-sized, and BOOL-compatible integer representations consistent with their Win32 signatures. `FileIdInfo` is class value 18 (`0x12`), matching Microsoft's `FILE_INFO_BY_HANDLE_CLASS` enumeration. The adapter does not fall back to the narrower `BY_HANDLE_FILE_INFORMATION` identity if `FileIdInfo` is unavailable; it fails closed.

Microsoft documents `FILE_ID_INFO` as a 64-bit volume serial plus a 128-bit file identifier, with the pair identifying a file on a single computer. The protocol documentation also notes that a filesystem that does not support 128-bit IDs may return zero for the ID; the current adapter treats a successful zero ID as data rather than independently rejecting it. Whether zero identifiers should be rejected for the declared NTFS-only admission policy is a separate policy/test question, not an ABI-layout mismatch.

## Important unresolved contract mismatch: `OBJ_DONT_REPARSE`

The current adapter sets `OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE` on the `OBJECT_ATTRIBUTES` passed to user-mode `NtCreateFile`.

Microsoft's general `OBJECT_ATTRIBUTES` reference defines `OBJ_DONT_REPARSE` as preventing reparse-point traversal during name parsing and says an encountered reparse returns `STATUS_REPARSE_POINT_ENCOUNTERED`.

However, Microsoft's user-mode `NtCreateFile` reference describes the `OBJECT_ATTRIBUTES.Attributes` value more narrowly as zero or `OBJ_CASE_INSENSITIVE`. The two pages do not explicitly reconcile whether the user-mode `NtCreateFile` contract accepts `OBJ_DONT_REPARSE` for the exact `RootDirectory` + single-component relative-open pattern used here.

This discrepancy must remain visible:
- The general flag definition supports the intended semantics.
- The user-mode function page does not clearly list this flag among the accepted values.
- The hosted Windows Server 2022 (build 20348) and Windows Server 2025 (build 26100) runners both empirically passed the tested NTFS reparse scenarios with this flag. This broadens the runtime evidence to two Windows Server generations but does not reconcile the published documentation gap or establish behavior on every Windows release/filesystem.
- The code also checks the returned handle's reparse attribute. That is defense in depth, but a post-open check alone must not be described as proof that no reparse traversal occurred before the handle was returned.

**Required before broad support claims:** run the reparse denial probes on at least two explicit Windows Server runner generations, retain the raw NTSTATUS values for ordinary directory, symlink, and junction controls, and obtain authoritative clarification or a separately documented supported contract for the user-mode call. Until then, keep the Windows path fail closed and do not weaken or remove the flag as a workaround.

## Native CI evidence currently available

Rust Core Tests [run #45354176701](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354176701) passed all seven jobs (Ubuntu, Windows Server 2022, Windows Server 2025, macOS 15 arm64/Intel, and macOS 26 arm64/Intel).

- Windows Server 2022 Datacenter: version `10.0.20348`, build `20348`, x64, PowerShell `7.6.10`, NTFS temporary volume.
- Windows Server 2025 Datacenter: version `10.0.26100`, build `26100`, x64, PowerShell `7.6.10`, NTFS temporary volume.

Both Windows jobs passed 121 unit tests (0 failed, 1 ignored), then separately ran the ignored real-secondary-NTFS-volume fixture and passed it (1 passed each). The logs show these named reparse tests passed on both builds:
- `rejects_directory_symlink_when_creation_is_permitted`
- `rejects_ntfs_junction_mount_point_reparse_tag`
- `snapshot_adapter_rejects_final_file_symlink_reparse_tag`
- `snapshot_adapter_rejects_intermediate_directory_symlink_reparse_tag`
- `snapshot_adapter_rejects_intermediate_ntfs_junction`
- `intermediate_junction_replacement_race_never_captures_outside_bytes`

This is evidence for the two listed hosted Windows Server builds and their NTFS fixtures only. It does not resolve the `OBJ_DONT_REPARSE` documentation mismatch, and it does not establish compatibility for other Windows builds, architectures, or filesystems.

## Sources

- Microsoft [`UNICODE_STRING`](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_unicode_string) — field types and byte-count semantics.
- Microsoft [`OBJECT_ATTRIBUTES`](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes) — field types, RootDirectory-relative naming, and `OBJ_DONT_REPARSE` definition.
- Microsoft [user-mode `NtCreateFile`](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile) — function signature, access masks, synchronous I/O requirements, share modes, disposition/options, and the narrower Attributes wording.
- Microsoft [`IO_STATUS_BLOCK`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_io_status_block) — union and pointer-sized Information field.
- Microsoft [`BY_HANDLE_FILE_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information) — field order and identity limitations.
- Microsoft [`FILE_ID_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info) and [`FILE_ID_128`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-file_id_128) — 64-bit volume serial and 128-bit identifier.
- Microsoft [`GetFileInformationByHandleEx`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex) — `FileIdInfo` class value 18.

## Review disposition

The static x64 layout comparison found no field-size or offset mismatch in the declarations listed above. This is not independent approval. Keep the Windows FFI and workspace snapshot PR stack draft until the `OBJ_DONT_REPARSE` user-mode contract discrepancy, expanded Windows version matrix, and independent native security review are resolved.


## PR #114 scoped branch review — Windows SDK/FFI audit and explicit runner matrix (2026-12-05)

Reviewed merged PR #114 at head `2c878152d06301f5cd84ab0d14083bf04d3f3e09`. The complete PR diff changed four paths: the Rust Core Tests workflow and the three security/CI evidence documents (`NATIVE_FILESYSTEM_API_REVIEW.md`, `NATIVE_FILESYSTEM_CI_MATRIX.md`, and this SDK audit).

- The workflow replaces the moving `windows-latest` matrix entry with explicit `windows-2022` and `windows-2025` entries while retaining Ubuntu and the four macOS runner/architecture entries. This makes the Windows runner generations explicit rather than silently following a moving alias.
- The audit documents the x64 structure layout comparisons and `NtCreateFile` parameter-shape review. It also retains the important unresolved user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` published-contract mismatch and explicitly avoids claiming independent approval or universal Windows compatibility.
- Rust Core Tests run [#45354176701](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354176701) passed all seven jobs on the tested PR code head `4848f5affe1c2a0e6871b9f6f69ce47fae379ab5`. Both Windows Server 2022 and Windows Server 2025 jobs passed core tests, the real secondary-NTFS VHDX mount-boundary test, and detach/cleanup; Ubuntu and all four macOS jobs also passed. The workflow run associated with merged PR head `2c878152...` is not a substitute for the explicit tested code-head evidence; the PR records the subsequent changes as documentation-only.
- No formal review submissions or inline review threads were present on PR #114. No defect was found in the scoped workflow/documentation diff. This is a scoped implementation-author review, not independent Windows security approval and not a resolution of the `OBJ_DONT_REPARSE` documentation gap.

Ancestry is reconciled: PR #114 was merged into `ci/native-filesystem-platform-matrix`. Comparing that current base (`6411f55e71497e7484ca368a38f3781106ba024a`) against branch head `2c878152...` reports 0 ahead / 4 behind, with the PR head as merge base and no unique commits remaining on the branch. The branch is therefore historical/merged and has no outstanding unique source diff. The independent native review and documented contract clarification remain separate stack-wide gates.


## Current branch-head review — ci/native-filesystem-platform-matrix — 2026-12-12

- Re-fetched branch head `480ac803f27096606724b09a6cb49918a32ca53e`. Its unique commit diff is documentation-only: it appends the scoped PR #114 Windows SDK/FFI and explicit-runner-matrix review record to this audit. No workflow, Rust, native-probe or production source file changes in this tip commit.
- Re-reviewed the branch's `.github/workflows/rust-core-tests.yml`. The matrix is explicit across Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025 and macOS 15/26 arm64/Intel (nine runner labels). The workflow has top-level `contents: read` and runs core tests plus Linux bind/ext4, Windows NTFS VHDX and macOS firmlink/APFS fixtures. The historical matrix evidence remains bounded to the exact hosted runner builds recorded in `NATIVE_FILESYSTEM_CI_MATRIX.md`.
- Inherited workflow limitations remain on this branch: `actions/checkout@v4` and `dtolnay/rust-toolchain@stable` are mutable references; checkout credential persistence is not disabled; Cargo test/build commands omit `--locked`; and the main-push path filter omits `scripts/windows-*.c` even though the PR filter and native workflow source surface include native probes. The authority-native-artifact workflow is not present on this branch. These are inherited branch limitations, not changes introduced by the documentation-only tip.
- Exact nine-runner Rust Core Tests evidence is run [#45354964372](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354964372), which passed all nine jobs for the expanded Ubuntu/Windows/macOS matrix. The separate explicit Windows/macOS matrix run [#45354176701](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354176701) passed all seven jobs. The current documentation-only tip has no fresh workflow run; do not describe the historical code-head runs as execution on commit `480ac803...`.
- The current matrix branch is a long-lived feature-stack base, not a direct mainline integration candidate: compare with `main` is 416 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. The workflow hardening descendant PR #199 now has exact-head Rust Core Tests and native-artifact runs passing on its own head; that does not make this branch's old workflow secure or imply #199 is integrated into main.
- No new defect was found in the documentation-only tip. Keep this branch as a historical/stack base for final ancestry and resolved-tree audit; do not merge it directly to main or delete it during this pass. The `OBJ_DONT_REPARSE` published-contract discrepancy and independent native security review remain unresolved.

**Disposition:** scoped current-head unique-delta review complete; inherited workflow limitations recorded; historical matrix CI evidence preserved with exact scope. This is not independent security approval or production filesystem acceptance.
