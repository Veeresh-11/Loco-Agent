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

Microsoft documents `FILE_ID_INFO` as a 64-bit volume serial plus a 128-bit file identifier, with the pair identifying a file on a single computer. The protocol documentation also notes that a filesystem that does not support 128-bit IDs may return zero for the ID. Follow-up review found that the adapter previously accepted this all-zero sentinel as a valid identity; commit `8db3b9cc14b972f0010fa3d9c053ede7dfb082ba` now rejects it as `InvalidFileIdentity`, with positive/negative helper tests. The NTFS-only admission policy remains in force; this check prevents an unsupported identity from being used if the filesystem/provider fails to supply a 128-bit ID.

## Important unresolved contract mismatch: `OBJ_DONT_REPARSE`

The current adapter sets `OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE` on the `OBJECT_ATTRIBUTES` passed to user-mode `NtCreateFile`.

Microsoft's general `OBJECT_ATTRIBUTES` reference defines `OBJ_DONT_REPARSE` as preventing reparse-point traversal during name parsing and says an encountered reparse returns `STATUS_REPARSE_POINT_ENCOUNTERED`.

However, Microsoft's user-mode `NtCreateFile` reference describes the `OBJECT_ATTRIBUTES.Attributes` value more narrowly as zero or `OBJ_CASE_INSENSITIVE`. The two pages do not explicitly reconcile whether the user-mode `NtCreateFile` contract accepts `OBJ_DONT_REPARSE` for the exact `RootDirectory` + single-component relative-open pattern used here.

This discrepancy must remain visible:
- The general flag definition supports the intended semantics.
- The user-mode function page does not clearly list this flag among the accepted values.
- The hosted Windows Server 2022 (build 20348) and Windows Server 2025 (build 26100) runners both empirically passed the tested NTFS reparse scenarios with this flag. This broadens the runtime evidence to two Windows Server generations but does not reconcile the published documentation gap or establish behavior on every Windows release/filesystem.
- The code also checks the returned handle's reparse attribute. That is defense in depth, but a post-open check alone must not be described as proof that no reparse traversal occurred before the handle was returned.

**Additional Microsoft Q&A evidence (reviewed 2026-11-24):**
- A Microsoft External Staff moderator reported testing user-mode `NtCreateFile` with a filesystem `RootDirectory` plus one relative `ObjectName` on Windows 11 build 26200 / local NTFS. The reported tests rejected both final and intermediate junction traversal with `STATUS_REPARSE_POINT_ENCOUNTERED`, while a plain directory succeeded. The answer also explicitly distinguished measured behavior from the published documentation and noted that the function-specific page's narrower wording was still present: [Microsoft Q&A, September 14, 2026](https://learn.microsoft.com/en-us/answers/questions/6001857/is-obj-dont-reparse-supported-by-user-mode-ntcreat).
- A separate Microsoft External Staff moderator advised not to treat the same combination as a fully documented, version-stable user-mode security contract, because the `NtCreateFile` page does not expressly list `OBJ_DONT_REPARSE`; a November 6 follow-up reiterated that no published documentation confirms this exact combination across Windows versions, filesystems, and filter drivers: [Microsoft Q&A, November 2–6, 2026](https://learn.microsoft.com/en-us/answers/questions/6056645/does-user-mode-ntcreatefile-support-obj-dont-repar).
- These are useful, attributed Q&A observations and interpretations, not a revised Microsoft API specification or a formal support statement. The two answers agree that the general flag definition exists and that the function page is narrower; they differ in how confidently the general definition can be applied to this user-mode call. The repo's Windows Server 2022/2025 NTFS tests add local evidence on those exact builds but do not resolve the contractual scope.
- The same November answer mentions `CreateDirectory2W(DIRECTORY_FLAGS_DISALLOW_PATH_REDIRECTS)` for path-based directory creation on Windows 11 24H2 / Server 2025. That is not a drop-in replacement for the retained-parent-handle, file-opening operation in this adapter, so this implementation does not switch to it.

**Required before broad support claims:** the two explicit Windows Server generations and their raw reparse tests are now complete. Still obtain authoritative clarification or a separately documented supported contract for the user-mode call, and test any additional Windows versions, filesystems, or filter-driver environments before claiming them. Until then, keep the Windows path fail closed and do not weaken or remove the flag as a workaround.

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

## Native Windows SDK compile-time ABI verification (2026-11-24)

The source-level layout audit is now backed by a C11 compile-time probe, `scripts/windows-ffi-abi-probe.c`, which includes the installed SDK's actual `windows.h` and `winternl.h` declarations. The workflow compiles it with the x64 MSVC toolchain on both explicit Windows runner generations.

The probe uses `_Static_assert` for:
- x64 sizes, alignments, and field offsets of `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, and `FILE_ID_INFO`;
- `OBJ_DONT_REPARSE == 0x1000` and its inclusion in `OBJ_VALID_ATTRIBUTES`;
- `FileIdInfo == 18`; and
- assignment of the SDK's `NtCreateFile` declaration to the full expected `NTAPI` function-pointer signature.

Rust Core Tests [run #45358148067](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45358148067) passed all nine matrix jobs. The native ABI compile step passed on:
- Windows Server 2022 runner: Windows SDK `10.0.26100.0`, MSVC `19.44.35230.0` (VS 2022).
- Windows Server 2025 runner: Windows SDK `10.0.26100.0`, MSVC `19.52.37029.0` (VS 18).

The full Rust tests also passed on both Windows jobs. This is compile-time evidence for these two installed x64 SDK/toolchain combinations; it is not a formal Microsoft guarantee for all Windows versions or proof of runtime behavior for every filesystem/filter driver. In particular, it does not resolve the separate documentation-scope caveat for using `OBJ_DONT_REPARSE` with user-mode, handle-relative `NtCreateFile`.

## Native `OBJ_DONT_REPARSE` runtime status probe (2026-11-24)

A test-only direct `NtCreateFile` probe now records the raw NTSTATUS for handle-relative opens with and without `OBJ_DONT_REPARSE`. The fixture uses a real NTFS junction and verifies its target is traversable through the ordinary Win32 path API before interpreting the native statuses.

Rust Core Tests [run #45362986206](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45362986206) passed all nine matrix jobs; Contract Validation [run #45362986234](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45362986234) passed. The raw probe output was identical on both Windows builds:

| Probe | Windows Server 2022 | Windows Server 2025 |
|---|---:|---:|
| Ordinary directory with `OBJ_DONT_REPARSE` | `0x00000000` (success) | `0x00000000` (success) |
| Ordinary file with `OBJ_DONT_REPARSE` | `0x00000000` (success) | `0x00000000` (success) |
| Final junction, no flag | `0x00000000` (success) | `0x00000000` (success) |
| Final junction, `OBJ_DONT_REPARSE` | `0xC000050B` | `0xC000050B` |
| Intermediate junction, no flag | `0x00000000` (success) | `0x00000000` (success) |
| Intermediate junction, `OBJ_DONT_REPARSE` | `0xC000050B` | `0xC000050B` |

The flagged denial value `0xC000050B` equals `STATUS_REPARSE_POINT_ENCOUNTERED`. The Win32 path control independently read the outside sentinel through the junction, confirming that the junction fixture itself was active. The raw native baseline also succeeded for both final and intermediate junction paths without the flag.

This is direct runtime evidence for the exact user-mode, handle-relative `NtCreateFile` call shape on Windows Server 2022 build 20348 and Windows Server 2025 build 26100, both x64/NTFS. It materially narrows the earlier uncertainty about whether the flag is honored by this call shape on these builds. It still does not create a universal or version-stable Microsoft API contract, nor does it cover other Windows releases, architectures, filesystems, or filter drivers. Retain the documentation caveat and fail-closed production behavior pending broader authoritative clarification and independent security review.


## Documentation-contract follow-up (2026-11-26)

A further review of Microsoft's current documentation and two October 2026 Microsoft Q&A moderator responses narrows the question but does **not** close the support-contract gate.

### What the sources establish

- The general Microsoft `OBJECT_ATTRIBUTES` reference explicitly defines `OBJ_DONT_REPARSE`: name parsing must not follow reparse points, and encountering one returns `STATUS_REPARSE_POINT_ENCOUNTERED`. It also permits a filesystem directory handle as `RootDirectory` and a relative `ObjectName`: [Microsoft OBJECT_ATTRIBUTES](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes). [Source](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes)
- Microsoft's user-mode `NtCreateFile` reference documents a relative name through `RootDirectory`, but its function-specific `Attributes` description still says zero or `OBJ_CASE_INSENSITIVE`; it does not expressly list `OBJ_DONT_REPARSE`: [Microsoft NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile). [Source](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile)
- A Microsoft External Staff moderator's October 19, 2026 answer reports that Windows SDK 10.0.26100.0 `winternl.h` lists `OBJ_DONT_REPARSE` under valid `OBJECT_ATTRIBUTES.Attributes` values and includes it in `OBJ_VALID_ATTRIBUTES`. The answer also notes that the user-mode `NtCreateFile` page remains narrower and does not expressly reconcile this exact call shape: [Microsoft Q&A answer](https://learn.microsoft.com/en-us/answers/a/13008163).
- A separate Microsoft External Staff moderator's November 2–6, 2026 answer advises not to treat user-mode `NtCreateFile` + filesystem `RootDirectory` + `OBJ_DONT_REPARSE` as a fully documented, version-stable security contract, because the function-specific page does not expressly list the flag: [Microsoft Q&A thread](https://learn.microsoft.com/en-us/answers/questions/6056645/does-user-mode-ntcreatefile-support-obj-dont-repar).

### Security interpretation and disposition

The SDK-header evidence strengthens the case that the flag is a valid object-attributes bit in the reviewed SDK. The general structure documentation defines its intended no-reparse behavior. The two Microsoft Q&A responses are moderator guidance, not a replacement specification; the more cautious response explicitly distinguishes implementation observations from a version-stable guarantee. The function-specific page has not been reconciled in the evidence reviewed here.

Together with the repository's raw runtime probes on Windows Server 2022 build 20348 and Server 2025 build 26100 (both x64/NTFS), this supports a bounded empirical statement: the tested user-mode, handle-relative call rejected final and intermediate NTFS junctions with `STATUS_REPARSE_POINT_ENCOUNTERED` on those two builds. It does **not** establish the same behavior for other Windows releases, architectures, filesystems, redirectors, filter drivers, or third-party reparse tags.

**Decision unchanged:** retain `OBJ_DONT_REPARSE`, retain the post-open reparse-attribute and file-identity checks, and fail closed on every unexpected status. Do not remove the flag, weaken the post-open checks, or claim universal Windows support to work around the documentation gap. The remaining gate is authoritative clarification for the exact user-mode combination (or a separately documented supported construction), a deliberately bounded support matrix, and independent native security review. No production authorization or write behavior is enabled by this documentation update.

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


## PR #112 exact-head Windows adapter follow-up review — 2026-12-01

Reviewed PR #112 at exact head da6b484b908fc56364e43bbfa01aad0b3de85739. The scoped pass covered canonical volume-GUID root validation and fixed-local/NTFS admission; retained root and per-component handle-relative opens; OBJ_DONT_REPARSE use with post-open reparse/directory attribute checks; FILE_ID_INFO volume and file identity; all-zero 128-bit ID sentinel rejection; final regular-file type, link-count and size checks; bounded reads; and before/after metadata/identity comparison. The final file open's sharing mode does not grant concurrent writers or deleters compatible sharing. No additional actionable defect was established in this implementation-author pass. PR comment [#7299478467](https://github.com/Veeresh-11/Loco-Agent/pull/112#issuecomment-7299478467) records the review scope and result. This is not independent security approval.

Exact-head Rust Core Tests [#45949106596](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45949106596) passed all nine matrix jobs; Contract Validation [#45949106692](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45949106692) passed. Both Windows Server 2022/2025 jobs reported 124 passed / 0 failed / 1 ignored; the real secondary NTFS volume fixture and the all-zero/nonzero file-ID tests passed. macOS 15 arm64 and Intel each reported 130 passed / 0 failed / 1 ignored. These are exact-runner observations, not universal platform guarantees.

Disposition unchanged: retain OBJ_DONT_REPARSE, post-open checks, and fail-closed behavior. The user-mode NtCreateFile documentation caveat remains unresolved; the tested matrix does not cover other Windows releases, architectures, filesystems, redirectors, or filter drivers. Keep PR #112 draft/open pending authoritative contract clarification and independent native security review.


## Runtime probe test-strengthening review — 2026-12-05

A scoped source review found that the previous probe allowed unflagged final/intermediate junction opens to fail and accepted any negative status from flagged opens. That meant the test could pass without proving that the unflagged call traversed the junction or that the flagged call failed specifically because of `OBJ_DONT_REPARSE`.

The probe test now enforces both sides of the control:
- Unflagged final-junction open must return NTSTATUS success and a handle.
- Unflagged intermediate-junction open must return NTSTATUS success, a handle, and the outside sentinel bytes.
- Flagged final and intermediate opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and no handle.
- Ordinary directory and file opens with `OBJ_DONT_REPARSE` remain positive controls.

Source commit: `71dca10d119bff672f7c6b2a8a4c9d29be00bb9b`. The exact-head Rust Core Tests and Contract Validation workflows triggered by this source change must pass before this strengthening is accepted. Earlier runs #45362986206 and #45362986234 established successful baseline/flagged statuses on Windows Server 2022 and 2025, but do not validate the new stronger assertions until rerun.

This remains a test-only probe. The runtime evidence is specific to the tested Windows Server builds and does not resolve the narrower public documentation wording or provide a universal API contract. Independent native security review remains required.


### Exact-head validation of strengthened positive controls — 2026-12-05

The follow-up probe assertions at head `c77f1f5fa64e0982dce4bb1f59155a9fd0a4b0ea` have now passed the full exact-head matrix:

- Rust Core Tests [run #47470908527](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47470908527): all nine jobs passed — Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel, and macOS 26 arm64/Intel.
- Contract Validation [run #47470908516](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47470908516): passed.
- Both Windows jobs completed the `Record raw Windows OBJ_DONT_REPARSE runtime statuses` step successfully, as well as the Windows SDK ABI compile, core unit tests, real secondary NTFS mount-point fixture, verification and detach steps.
- Both Windows jobs reported 124 passed, 0 failed, 1 ignored. The workflow's raw-status probe step completed successfully on both Windows Server generations.

This validates the stronger test assertions on the two hosted Windows Server builds and the listed OS matrix. It is not a universal Windows API contract, and the documented user-mode `NtCreateFile` support-scope caveat remains unresolved. Independent native security review remains required.


## Exact-head review refresh — PR #184 OBJ_DONT_REPARSE positive controls (2026-12-05)

- Re-fetched PR #184 at head `23809e8bcf66ebcd8a3e6a15fc6187f05d308b8e`, draft/open, targeting `test/macos-15-firmlink-matrix`. Its two-file scoped diff tightens `obj_dont_reparse_runtime_status_for_final_and_intermediate_junctions` and records the result in this audit.
- The source now requires the unflagged final-junction open to return success and a handle; the unflagged intermediate-junction open must return success, a handle and the outside sentinel bytes. The flagged final and intermediate opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and no handle. Ordinary directory/file opens remain positive controls.
- The fixture uses `mklink /J` and first verifies the junction target through the ordinary Win32 path API. This makes a broken fixture fail before NTSTATUS interpretation. No defect was found in this narrow test-only diff.
- Exact-head Rust Core Tests run `47471470006` completed successfully across all nine jobs. Both Windows Server 2022 and 2025 jobs passed the SDK ABI check, core unit tests, raw `OBJ_DONT_REPARSE` status probe, real NTFS volume-boundary fixture, and detach/cleanup. Ubuntu 22.04/24.04/26.04 and macOS 15/26 Intel/arm64 jobs passed their applicable native tests.
- Exact-head Contract Validation run `47471470022` passed.
- No submitted review approvals or inline review threads were present. This is a scoped PR diff review and hosted-runner observation only. It does not establish a universal user-mode `NtCreateFile` contract, nor does it replace independent Windows SDK/FFI/security review. Keep PR #184 draft/open pending independent review and branch ancestry review.


## Scoped current-head review — PR #184 (2026-12-05)

- Reviewed PR #184 code head `43192fe406e354084d6b6e4bb821beace8423012`, declared base `test/macos-15-firmlink-matrix` at `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`; compare 5 ahead / 0 behind, merge base equal to declared base, two changed files.
- The test-only diff requires successful unflagged final/intermediate junction traversal with valid handles (and outside sentinel bytes for the intermediate case), exact `STATUS_REPARSE_POINT_ENCOUNTERED` for both flagged opens, and no returned handles on denial. It retains ordinary directory/file positive controls and validates the mklink-created junction via Win32 path resolution before interpreting native statuses. No blocking defect found in the scoped diff.
- Exact-head Rust Core Tests #47475335390 passed all nine jobs; Contract Validation #47475335404 passed. Windows Server 2022 and 2025 both passed the SDK ABI check, unit tests, raw runtime probe, real NTFS volume-boundary fixture and detach/cleanup. Each Windows job reported 124 passed, 0 failed, 1 ignored. Both emitted the expected statuses: unflagged junction opens success (0x00000000), flagged junction opens STATUS_REPARSE_POINT_ENCOUNTERED (0xC000050B).
- No formal review submissions or inline threads were present. Review comment #7431848993 records this scoped review. Evidence is limited to the two hosted Windows Server builds; it is not a universal user-mode NtCreateFile contract or independent security approval. Keep PR #184 draft/open pending independent review and full branch ancestry review.

## Current-head review refresh — PR #184 OBJ_DONT_REPARSE probe (2026-12-05)

Reviewed PR #184 at current head `4eb313778707130ff30cfcda75f0a8c2f8d5dc2a`; scoped review comment #6201806637. This head adds a documentation-only commit after tested code head `43192fe406e354084d6b6e4bb821beace8423012`. The native test source is unchanged from that tested code head.

The test requires a valid unflagged positive control for both final and intermediate junction traversal; the intermediate open reads the outside sentinel. With `OBJ_DONT_REPARSE`, both opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` and no handle. The fixture first confirms the junction through ordinary Win32 path resolution, and ordinary directory/file controls remain.

Exact code-head Rust Core Tests [run #47475335390](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47475335390) passed all nine jobs; Contract Validation [run #47475335404](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47475335404) passed. Both Windows Server 2022 and 2025 jobs passed the SDK ABI check, core tests, raw runtime status probe, real NTFS volume fixture and detach/cleanup.

No blocking defect was found in this scoped test-only diff. The PR API reports `mergeable=false`, although compare reports 6 ahead / 0 behind and merge base equal to declared base; reconcile this discrepancy before any merge. This review is author-associated, not independent security approval. Evidence remains limited to Windows Server 2022 build 20348 and Windows Server 2025 build 26100, x64/NTFS; it does not establish a universal user-mode `NtCreateFile` contract or resolve the documented API caveat. Keep PR #184 draft/open pending mergeability reconciliation, full branch ancestry review and independent Windows/native security review.


## Scoped current-head review — PR #184 OBJ_DONT_REPARSE positive controls (2026-12-05)

Reviewed the live PR #184 diff at PR head `5316e2a70be13cc4b41846bda45b99954fa0c02b`. The current PR includes a test-source change in `core/loco-core/src/windows_root_handle.rs` and this evidence document. The source change is the strengthened final/intermediate junction probe.

### Review result
No blocking defect was found in this scoped test-only change:
- The unflagged final-junction open must return NTSTATUS success and a handle.
- The unflagged intermediate-junction open must return success and a handle, and read the expected outside-junction sentinel bytes.
- The flagged final and intermediate opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and return no handle.
- The existing ordinary directory/file positive controls remain in the test.
- The probe is diagnostic/test-only; production path acquisition and authorization behavior are unchanged.

### Exact-head and ancestry evidence
- Live PR head: `5316e2a70be13cc4b41846bda45b99954fa0c02b`.
- Commit `5316e2a70be13cc4b41846bda45b99954fa0c02b` is documentation-only after code head `43192fe406e354084d6b6e4bb821beace8423012`; the native test source is unchanged after that tested code head.
- Exact code-head Rust Core Tests [run #47475335390](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47475335390) passed all nine matrix jobs; Contract Validation [run #47475335404](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47475335404) passed. Both Windows Server 2022 and 2025 jobs passed the SDK ABI check, core tests, raw runtime status probe, real NTFS volume fixture and detach/cleanup.
- The current documentation-only PR head has no PR-event workflow runs visible in the commit-workflow lookup. The above tests remain applicable to the unchanged source code, but are not claimed as a new CI run on the documentation commit.
- Compare against declared base `test/macos-15-firmlink-matrix` (`5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`): 7 commits ahead / 0 behind, merge base equals declared base. GitHub PR metadata still reports `mergeable=false`; reconcile this state before merge.

### Limits and disposition
The runtime evidence is limited to Windows Server 2022 build 20348 and Windows Server 2025 build 26100, both x64/NTFS. It does not establish a universal user-mode `NtCreateFile` contract or resolve the function-specific documentation/support-scope caveat. Existing `OBJ_DONT_REPARSE`, post-open reparse checks and file-identity checks must remain fail-closed. No independent Windows/native security approval is present; this is author-associated scoped review only. Keep PR #184 draft/open pending mergeability reconciliation, full branch ancestry review and independent native security review.


## Current-head exact-delta refresh — PR #184 OBJ_DONT_REPARSE probe (2026-12-05)

- Re-fetched current PR #184 head `c3d7ea215e21d064c6d7427ce687d5b13076703c`. Compared with prior reviewed head `5316e2a70be13cc4b41846bda45b99954fa0c02b`, the only new commit changes this audit document (23 insertions, 0 deletions); no Rust source or workflow delta was introduced.
- The latest native test source remains the strengthened positive-control probe: unflagged final-junction open must succeed and return a handle; unflagged intermediate-junction open must succeed and read the outside sentinel; flagged final/intermediate opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and no handle; ordinary directory/file opens remain positive controls. The fixture independently verifies the Win32 junction target before interpreting the native statuses.
- Exact source-code head `43192fe406e354084d6b6e4bb821beace8423012` has Rust Core Tests [#47475335390](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47475335390) passed all nine jobs and Contract Validation [#47475335404](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47475335404) passed. Both Windows Server 2022 and 2025 jobs completed SDK ABI validation, core tests, raw OBJ_DONT_REPARSE status probe, real NTFS volume-boundary fixture and detach/cleanup. Documentation-only heads `5316e2a...` and `c3d7ea2...` do not introduce new source code; no new workflow run is claimed for the current docs-only head.
- Current PR comparison against declared base `test/macos-15-firmlink-matrix` (`5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`) is 8 ahead / 0 behind, merge base equal to the declared base; GitHub still reports `mergeable=false`. Reconcile the mergeability discrepancy before integration.
- No blocking defect found in this narrow test/documentation delta. This is not a universal user-mode `NtCreateFile` contract; evidence is limited to Windows Server 2022 build 20348 and Server 2025 build 26100, x64/NTFS. Independent Windows/native security review remains pending. PR #184 remains draft/open.


## Current-head exact-delta review — PR #184 (2026-12-06)

- Re-fetched PR #184 current head `1f4d89989503754860a02e4f40de4d78aa86c58a`; the current head commit is documentation-only (`docs(security): record PR184 exact-head review refresh`).
- Compared the current `core/loco-core/src/windows_root_handle.rs` blob with the previously tested source head `43192fe406e354084d6b6e4bb821beace8423012`: both resolve to blob `4c29d756a2009878d2be523a7331e7215f1f1c52`. The native source is byte-for-byte unchanged from the tested code head.
- Re-reviewed the complete probe: ordinary directory and file opens with `OBJ_DONT_REPARSE` are positive controls; the Win32 path API verifies the junction target and outside sentinel; unflagged final and intermediate relative opens must succeed; the intermediate unflagged open must read the outside sentinel; flagged final and intermediate opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and no handle. The exact-status assertions prevent unrelated negative NTSTATUS values from satisfying the rejection test.
- No new blocking defect was found in this unchanged test-only source. The previous exact source-head evidence remains Rust Core Tests [#47475335390](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47475335390) (nine jobs passed) and Contract Validation [#47475335404](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47475335404). No workflow runs are associated with current documentation-only head `1f4d899...`; do not describe the current PR head as freshly CI-green.
- Current comparison against `test/macos-15-firmlink-matrix` is 9 ahead / 1 behind, merge base `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`. GitHub reports `mergeable=false`. Although the merge base equals the declared base, the base has one newer commit; a git-enabled resolved-tree/ancestry audit and fresh mergeability check are required before integration.
- Review submissions contain one owner-authored `COMMENTED` review and no inline threads; no independent approval is present. Runtime evidence remains bounded to Windows Server 2022 build 20348 and Windows Server 2025 build 26100, x64/NTFS. It does not resolve the documented user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` support-scope ambiguity or establish a universal Windows contract.
- Disposition: scoped source review complete for the unchanged probe code; current docs-only head has no new CI; PR #184 remains draft/open and unaccepted pending independent Windows-native review, ancestry reconciliation and mergeability refresh. No merge/close/branch deletion or capability promotion.


## Exact-current-head review refresh — PR #184 OBJ_DONT_REPARSE runtime probe — 2026-12-06

Refreshed PR #184 at current head b755cda86acdd74b870f55391904fe3fe1d1487b. This is a documentation-only successor: the native source blob is 4c29d756a2009878d2be523a7331e7215f1f1c52 and remains unchanged from the reviewed/tested probe implementation. The latest head commit changes only this audit document.

### Source review result
- Re-read the full native test and helper. The fixture creates a real NTFS mount-point junction using cmd.exe mklink /J, writes an outside sentinel, and independently confirms ordinary Win32 path resolution reaches that sentinel before interpreting native NTSTATUS values.
- Ordinary directory and file opens with OBJ_DONT_REPARSE are required to succeed.
- Unflagged handle-relative final-junction open is required to succeed and return a handle.
- Unflagged intermediate-junction open is required to succeed, return a handle and read exactly the outside sentinel.
- Flagged final and intermediate opens are required to return exactly STATUS_REPARSE_POINT_ENCOUNTERED (0xC000050B) and no handle. This rejects unrelated negative NTSTATUS outcomes as false positives.
- No blocking defect was found in this scoped test-only change. Production path acquisition/authorization code is not changed by this PR.

### Exact-head CI evidence and runtime observations
- Rust Core Tests #47471470006 passed all nine jobs; Contract Validation #47471470022 passed on code/docs head 23809e8bcf66ebcd8a3e6a15fc6187f05d308b8e. The PR's earlier code head c77f1f5fa64e0982dce4bb1f59155a9fd0a4b0ea also had Contract Validation #47470908516 and Rust Core Tests #47470908527 pass.
- Inspected both Windows jobs from Rust run #47471470006. Windows Server 2022 job #145520790931 and Windows Server 2025 job #145520790965 both passed the SDK ABI check, real NTFS volume mountpoint fixture, core tests, raw OBJ_DONT_REPARSE status probe, real volume-boundary verification and detach/cleanup.
- Both raw status logs report ordinary directory=0x00000000, ordinary file=0x00000000, final junction unflagged=0x00000000, final junction flagged=0xC000050B, intermediate junction unflagged=0x00000000, intermediate junction flagged=0xC000050B. Both Windows jobs report 124 passed, 0 failed, 1 ignored in the main core test step.
- Current documentation-only head b755cda... has no associated PR workflow runs. The code-head results remain applicable because the native source is unchanged; do not claim fresh CI on b755cda itself.

### Ancestry and disposition
- Declared base branch test/macos-15-firmlink-matrix currently points to fac19f4c2aaef0bfd5e570dd3b93ff741760db61; the PR declared base SHA remains 5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0.
- Compare against the live base branch is 10 ahead / 1 behind, with merge base equal to the historical declared base. GitHub reports mergeable=false. The one-behind state must be reconciled and resolved-tree/ancestry reviewed before integration.
- One owner-authored COMMENT review is present; no inline threads or independent approval exist.
- Runtime evidence is limited to Windows Server 2022 build 20348 and Windows Server 2025 build 26100, x64/NTFS. It is not a universal user-mode NtCreateFile contract and does not resolve the documented SDK/API support-scope caveat.

Disposition: scoped source review complete for unchanged probe code; exact code/docs-head Rust/Contract evidence is green and Windows raw statuses match the intended control behavior. Keep PR #184 draft/open pending live-parent ancestry reconciliation, mergeability refresh and independent Windows/native security review. No merge, close, branch deletion or capability promotion.


## Current-head scoped review — PR #184 positive-handle controls — 2026-12-08

- Reviewed PR #184 at source head 6d5e7deb1166dde974b93ac29bc5abb75908c272. The source blob for windows_root_handle.rs was 4c29d756a2009878d2be523a7331e7215f1f1c52 before this follow-up.
- The exact-status strengthening is appropriate: unflagged final and intermediate junction opens must succeed; the intermediate open reads the outside sentinel; flagged final and intermediate opens must return STATUS_REPARSE_POINT_ENCOUNTERED (0xC000050B) and no handle.
- Review finding: ordinary-directory and ordinary-file positive controls asserted NTSTATUS success but then dropped Option<File> without asserting Some. A malformed probe result could therefore pass the positive-control checks without returning a handle.
- Remediation committed to the PR branch at 7548f707f4082e236d4123f82442f5f0090e013e: both ordinary positive controls now require a returned handle with expect() before dropping it. The final/intermediate junction controls already required handles.
- Re-fetched the updated source and PR diff; the new assertions are present exactly in both ordinary controls. This remains a test-only change; production adapter behavior is unchanged.
- Exact-head Rust Core Tests and Contract Validation lookup for 7548f707f4082e236d4123f82442f5f0090e013e currently returns no runs. Earlier green runs #47471470006/#47471470022 and #47475335390/#47475335404 predate this additional positive-handle assertion and do not validate the latest source head.
- PR #184 remains open/draft and GitHub reports mergeable=false. Current base branch test/macos-15-firmlink-matrix is 3 commits ahead of the declared base; comparison is 12 ahead / 3 behind, diverged at merge base 5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0. Resolve ancestry and inspect the resolved tree before integration.
- One owner-authored COMMENTED review exists; no inline review threads or independent Windows-native approval. The runtime evidence remains limited to Windows Server 2022/2025 x64 NTFS and does not resolve the user-mode NtCreateFile / OBJ_DONT_REPARSE documentation-scope caveat.

Disposition: positive-control handle omission corrected at source level; exact-head CI pending; no new production defect identified. Keep PR #184 draft/open pending exact-head CI, ancestry reconciliation and independent Windows-native review.

## Current-head scoped review — PR #184 positive-handle controls — 2026-12-09

- Re-fetched PR #184 at documentation-inclusive head `50f6843a20de31a7af6f9e5b0033affbde30c375`; source blob for `core/loco-core/src/windows_root_handle.rs` is `90614cca45b9e7130077e4a31695107f22b57da4`.
- Reviewed the current test source. Ordinary directory and file controls require NTSTATUS success and a returned handle; unflagged final/intermediate junction opens require success and handles; the intermediate open reads the outside sentinel; flagged final/intermediate opens require exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and no handle. The fixture confirms ordinary Win32 resolution reaches the sentinel before interpreting native status.
- No new blocking defect found in this scoped test-only change. Production acquisition/authorization code is unchanged.
- Latest source correction is commit `7548f707f4082e236d4123f82442f5f0090e013e`. Exact-head pull_request workflow lookup and combined commit status returned no CI runs/contexts. Earlier green runs predate the ordinary positive-control `Some(File)` assertions and do not validate this source commit. No CI pass is claimed.
- Current PR head `50f6843a20de31a7af6f9e5b0033affbde30c375` is documentation-inclusive and also has no workflow runs/status contexts.
- Live declared-base comparison `test/macos-15-firmlink-matrix` -> `test/windows-obj-dont-reparse-runtime-probe`: 13 ahead / 12 behind, diverged at merge base `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`. GitHub reports non-mergeable. Full unique-commit/resolved-tree audit is required; do not rebase/merge from aggregate counts.
- Review comment: [#7554570295](https://github.com/Veeresh-11/Loco-Agent/pull/184#issuecomment-7554570295). One author-associated COMMENTED review; no inline threads or independent Windows-native approval.
- Keep PR #184 draft/open pending exact-head Rust/Contract CI, ancestry reconciliation and independent Windows-native review. Runtime evidence remains bounded to the tested Windows Server/NTFS configurations and does not resolve the universal user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` support-contract question.


## Exact-current-head review refresh — PR #184 (2026-12-09)

## Scoped current-head source review — PR #184 OBJ_DONT_REPARSE positive controls

Reviewed the current code change at `7548f707f4082e236d4123f82442f5f0090e013e`; the current PR/branch head `50f6843a20de31a7af6f9e5b0033affbde30c375` adds a documentation-only successor.

### Source review
- Ordinary directory and file controls now require both NTSTATUS success and a returned handle.
- The unflagged final-junction control requires success and a handle.
- The unflagged intermediate-junction control requires success, a handle, and the expected outside sentinel bytes.
- Flagged final/intermediate junction opens require exactly `STATUS_REPARSE_POINT_ENCOUNTERED` and no handle.
- The fixture verifies the junction target through the Win32 path API before interpreting the native probe result. This is a test-only change; production acquisition/authorization code is unchanged.
- No new blocking defect was confirmed in this narrow source delta.

### Validation and integration gates
- Exact-head pull_request workflow lookup for source head `7548f707...` returned no runs; current docs-only head `50f6843...` also has no runs. Earlier green Rust/Contract runs predate the latest `Some(File)` positive-control assertions and do not validate this source change.
- Against the declared base `test/macos-15-firmlink-matrix` at `5c4de73f...`, compare is 14 ahead / 0 behind, merge base equal to declared base. Against the live base branch tip `6bce0058...`, compare is 14 ahead / 12 behind and diverged. GitHub reports mergeable=false. Git-enabled unique-commit and resolved-tree review remains required.
- No independent Windows-native review/approval is present. The probe evidence, when rerun, remains limited to the specified Windows Server/NTFS configurations and does not establish a universal user-mode NtCreateFile contract.

Keep PR #184 draft/open. Required next gates: exact-head Rust Core Tests (including both Windows raw-status jobs), Contract Validation, live-base ancestry/resolved-tree reconciliation, and independent Windows-native review.


## Exact-current-head review — PR #184 OBJ_DONT_REPARSE positive-handle controls — 2026-12-10

Reviewed live PR #184 head `b0a7a7df8f663d785106836aa4f2e68010acdb99`, source blob `90614cca45b9e7130077e4a31695107f22b57da4` (1,664 lines), and current audit-document blob `298373279f963a9e9b7c911f092f17c4d4fa6cc3`. The PR's scoped source delta strengthens the test-only runtime probe; it does not change production acquisition or authorization behavior.

### Source review result

- Ordinary directory and ordinary file opens with `OBJ_DONT_REPARSE` must return NTSTATUS success and a non-null handle; the test now requires `Some(File)` rather than merely dropping an optional handle.
- The fixture creates a real junction with Windows `cmd.exe mklink /J`, then independently confirms ordinary Win32 path resolution reaches the outside sentinel before native status values are interpreted.
- Unflagged final-junction open must succeed and return a handle.
- Unflagged intermediate-junction open must succeed, return a handle, and read the expected outside sentinel bytes.
- Flagged final and intermediate opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and no handle. This prevents an unrelated negative NTSTATUS from satisfying the test.
- No new blocking defect was confirmed in this narrow test-only change. The probe's raw NTSTATUS result is useful runtime evidence for the tested environment, but it does not establish a universal user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` contract.

### Exact-head CI and ancestry

- Exact current head `b0a7a7df8f663d785106836aa4f2e68010acdb99`: pull_request, push and workflow_dispatch run lookups returned no runs; combined commit status has zero contexts. **Exact-head CI is UNVERIFIED**, not passed or failed. Prior green runs predate this source correction and are not attributed to this head.
- The workflow includes `core/loco-core/**` in its pull-request path filter and has Windows Server 2022/2025 jobs that run the raw probe. No authorized workflow-dispatch action was available in this pass; no artificial source edit was made to force a run.
- Declared base `test/macos-15-firmlink-matrix` SHA `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`: compare reports 15 ahead / 0 behind, merge base equal to declared base.
- Live base branch now points to `6bce0058cf2caba55478c7d9c398c5cc1cc20e4f`: compare reports 15 ahead / 12 behind, diverged at `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`. GitHub reports PR `mergeable=false` / `dirty`. A Git-enabled unique-commit, ordered-parent and resolved-tree audit is required before any base change or integration.
- Formal review history contains one owner-associated COMMENTED review; independent approvals: 0; inline review threads: 0.

### Disposition

**Scoped source review complete; validation and integration acceptance blocked.** Keep PR #184 open/draft. Obtain fresh exact-head Rust Core Tests and Contract Validation, inspect both Windows raw-status logs, reconcile the 12-commit live-base divergence in a Git-enabled checkout, and obtain independent Windows-native review. Keep the broader `NtCreateFile` / `OBJ_DONT_REPARSE` support-scope caveat explicit; this test does not resolve it. No production code, PR state, base ref or branch history was changed in this review.


## Current-head refresh — PR #184 OBJ_DONT_REPARSE probe — 2026-12-11

- Re-fetched PR #184 at live head `18f8e47dc6a62f0fc100ad9312fb22d37132ba11`; it remains open/draft and GitHub reports `mergeable=false`. Current changed paths are `core/loco-core/src/windows_root_handle.rs` and this audit document.
- Re-read the full current test helper and `obj_dont_reparse_runtime_status_for_final_and_intermediate_junctions` test. The ordinary directory and file controls require NTSTATUS success and `Some(File)`; the fixture creates a real junction with `mklink /J` and confirms Win32 resolution reaches the outside sentinel; unflagged final/intermediate handle-relative opens must succeed and return handles; the intermediate open must read the sentinel; flagged final/intermediate opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and no handle. The test remains diagnostic/test-only and does not change production acquisition or authorization.
- Compared the live source blob with the corrected source commit `7548f707f4082e236d4123f82442f5f0090e013e`: both are blob `90614cca45b9e7130077e4a31695107f22b57da4`. Thus the current test source is byte-for-byte the previously reviewed correction; the current diff also adds documentation evidence.
- Focused first-party finding: no new blocking defect in this narrow test-only source delta. This does not establish a universal user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` support contract, does not replace independent Windows-native review, and does not validate production root-handle behavior beyond this probe.
- Exact current PR head `18f8e47dc6a62f0fc100ad9312fb22d37132ba11`: pull_request workflow lookup returned zero runs and combined commit status returned zero contexts. Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**. Earlier green runs on older code heads do not validate this current head; the latest source correction at `7548f707...` also has no exact-head run in the retrieved evidence.
- PR declared-base comparison from `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`: 16 ahead / 0 behind, merge base equals declared base. This does not describe the live base branch's full current history. PR metadata reports non-mergeable; reconcile the live base divergence and ordered-parent/resolved-tree state with a Git-enabled checkout before integration.
- Formal review history has one owner-associated COMMENTED review; no independent approval and no inline review threads. Keep PR #184 open/draft. Required gates remain exact-head Rust/Contract CI (both Windows Server 2022/2025 raw-status steps), Git-enabled live-base ancestry/resolved-tree reconciliation, and independent Windows-native security review. Evidence scope remains the tested Windows Server x64/NTFS runner configurations only.



## Exact-current-head review refresh — PR #184 OBJ_DONT_REPARSE positive controls — 2026-12-11

- Refreshed PR #184 from GitHub: open/draft, current head `dce39b45e3cc79c90b6c63c6573749c998cccb2a`, declared base `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`; changed paths are `core/loco-core/src/windows_root_handle.rs` and this audit document.
- Re-read the complete current source patch. The ordinary directory/file positive controls now require a successful NTSTATUS and a returned handle; unflagged final/intermediate junction opens require success and handles; the intermediate open reads the outside sentinel; flagged final/intermediate opens require exactly `STATUS_REPARSE_POINT_ENCOUNTERED` (`0xC000050B`) and no handle. The fixture verifies the junction target using ordinary Win32 resolution before interpreting native status values.
- The current source blob is `90614cca45b9e7130077e4a31695107f22b57da4`, byte-for-byte identical to source correction commit `7548f707f4082e236d4123f82442f5f0090e013e`. The current PR delta adds no production acquisition/authorization code. No new blocking defect was found in this scoped test-only source review.
- Exact current PR head `dce39b45e3cc79c90b6c63c6573749c998cccb2a`: pull_request workflow lookup returned **0 runs**, combined commit status returned **0 contexts**. Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**. The Rust Core Tests workflow is enabled (`state=active`) and its pull_request path filter includes `core/loco-core/**`; however, no workflow-dispatch action is available through the connected GitHub actions in this session. Do not manufacture a source change to trigger CI and do not reuse earlier runs as exact-head evidence.
- Earlier successful runs #47475335390 (Rust Core Tests 9/9) and #47475335404 (Contract Validation) validated older source code head `43192fe406e354084d6b6e4bb821beace8423012`, before the ordinary positive-control `Some(File)` assertions. They are historical evidence only and do not validate the current source blob.
- Compare against the live base branch `test/macos-15-firmlink-matrix` at `6bce0058cf2caba55478c7d9c398c5cc1cc20e4f`: **17 ahead / 12 behind**, diverged at merge base `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`. GitHub reports PR `mergeable=false`. The historical declared-base compare (16 ahead / 0 behind) does not account for the live base's 12 commits. No Git-enabled checkout or local ordered-parent/resolved-tree reconciliation was available; preserve both histories and do not rebase/merge from REST counts alone.
- Formal review history: one owner-associated `COMMENTED` review; **0 independent approvals**, **0 inline review threads**. Existing author-authored comments are not independent approval.
- Disposition: focused current-source review complete; CI and integration acceptance remain blocked. Keep PR #184 draft/open. Remaining gates: exact-head Rust Core Tests (including Windows Server 2022/2025 raw-status output), exact-head Contract Validation, Git-enabled unique-commit/ordered-parent/resolved-tree reconciliation against the live base, and independent Windows-native ABI/FFI/security review. Runtime evidence remains bounded to the tested Windows Server x64/NTFS configurations and does not establish a universal user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` support contract.
