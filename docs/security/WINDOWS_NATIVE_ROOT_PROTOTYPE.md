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


## Coding review follow-up — 2026-12-05 (PR #52/#53 current-head review and downstream remediation check)

### PR #52 — trusted Windows root and relative directory traversal

- Current PR: [#52](https://github.com/Veeresh-11/Loco-Agent/pull/52), draft/open; head branch `security/windows-native-root-prototype`, exact head `ac7ceaee73a3d49b87d88dd5e531dc9c3fd71563`, base branch `security/windows-root-handle-proof`. Compare against the declared base is 16 commits ahead / 1 behind, merge base `555ad8763fac5b6ac580898240940acf87a9829b`. Unique diff: `Cargo.toml`, `lib.rs`, `windows_root_handle.rs`, and `WINDOWS_NATIVE_ROOT_PROTOTYPE.md`.
- Re-reviewed native root acquisition, `NtCreateFile` relative directory opens, manually declared FFI, ownership, post-open reparse/identity checks, share modes, junction and symlink tests.
- **Finding remains open — filesystem admission is not enforced.** `GetDriveTypeW == DRIVE_FIXED` filters drive classes, not filesystem formats. A fixed ReFS/FAT/exFAT volume can pass even though non-NTFS behavior is explicitly not claimed. Require an explicit filesystem allowlist and fail closed on query errors or unsupported formats. This must be bound to the acquired root handle/volume identity, not inferred from drive type.
- **Coverage remains incomplete:** the junction test does not exercise an actual mounted-folder/secondary-volume crossing; rename assertions only require `.is_err()` and can pass for unrelated errors; the symlink test returns success when symlink creation is unavailable without an explicit skip signal. Add precise expected error/identity assertions and visible skip reporting.
- **Native ABI gate remains open:** static layout inspection is not a substitute for explicit size/alignment assertions and supported-target gating. Require audited `NTSTATUS`/`IO_STATUS_BLOCK` behavior and independent Windows-native FFI review. The user-mode `NtCreateFile` documentation wording and exact `OBJ_DONT_REPARSE` contract remain a platform-contract gate.
- Exact-head CI for `ac7cea...`: Rust Core Tests [#47325433433](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47325433433) passed Ubuntu, Windows and macOS jobs; Contract Validation [#47325433465](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47325433465) passed. Windows-only assertions execute on Windows; Linux/macOS matrix jobs are compile/test coverage, not Windows runtime proof.
- No formal review submissions or inline review threads are present. Earlier top-level review comment [#7410127808](https://github.com/Veeresh-11/Loco-Agent/pull/52#issuecomment-7410127808) contains the same findings; these author-authored notes are not independent approval.
- Disposition: keep #52 draft/open and unaccepted. No source change was made in this review.

### PR #53 — bounded Windows file snapshots

- Current PR: [#53](https://github.com/Veeresh-11/Loco-Agent/pull/53), draft/open; exact head `a4bae545566a8e5961ea2aa0b7c3f824d02646ba`, base branch `security/windows-native-root-prototype` at `ac7ceaee73a3d49b87d88dd5e531dc9c3fd71563`. Compare is 10 commits ahead / 1 behind, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`; only the Windows adapter and its security note change.
- Reviewed final-file relative open, regular-file and reparse validation, hard-link rejection, request/global byte bounds, exact read length, pre/post metadata comparison, snapshot digest construction, and the adversarial tests.
- The read-only bounded-capture implementation materially advances the prototype. The open handle and conservative share mode constrain rename/write while capture is in progress; the metadata comparison is still best-effort, not an atomic snapshot.
- **Inherited blocker:** root admission still delegates to `WindowsWorkspaceRoot::open` with the `GetDriveTypeW`-only filesystem check. #53 therefore cannot be accepted until the filesystem allowlist is made reliable and handle-bound.
- **Identity blocker:** this head still uses the legacy `BY_HANDLE_FILE_INFORMATION` 32-bit volume serial + 64-bit file index for snapshot identity. The later #66 branch introduces `FILE_ID_INFO` and a 128-bit ID; that implementation must be reconciled into the integrated chain and reviewed before using file identity in approval binding.
- **Coverage gaps inherited:** no real second-volume mounted-folder traversal test; rename/write-denial assertions should assert the expected Windows error and unchanged object identity, not any failure; unsupported symlink creation is a silent pass in #52's test. Documented native FFI/NTSTATUS and Windows platform-contract review remain open.
- Exact-head CI for `a4bae...`: Rust Core Tests [#46793712957](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46793712957) passed Ubuntu, Windows and macOS; Contract Validation [#46793713204](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46793713204) passed. Windows-specific tests run only on Windows.
- No formal review submissions or inline review threads exist for #53. Keep it draft/open and unaccepted; no privileged operation is enabled.

### Downstream remediation branches checked

- PR #66 (`security/windows-file-id-info`) exact head `f79c1c381ce0ac2657373b0ad7927c103bd885be`, base #65; compare 7 ahead / 0 behind. It switches root/directory/final-file identity to `GetFileInformationByHandleEx(FileIdInfo)` (64-bit volume serial + full 128-bit file ID), explicitly avoids legacy fallback, and adds compile-time x64 layout assertions plus identity tests. Exact-head Rust Core Tests [#45182566472](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182566472) passed Ubuntu/Windows/macOS; Contract Validation [#45182566468](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182566468) passed. This addresses the legacy identity weakness at the code level, but it must be merged/reconciled through the complete dependency chain and independent review before #53 can inherit it. No submitted reviews or inline threads.
- PR #67 (`security/windows-ntfs-allowlist`) exact head `2ddfcaba9cea4a4210c141553c8b30b709c431f9`, base #66; compare 4 ahead / 0 behind. It adds NTFS-only admission via `GetVolumeInformationW` and rejects other names/query failure. Exact-head Rust Core Tests [#47327250513](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47327250513) passed Ubuntu/Windows/macOS; Contract Validation [#47327250869](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47327250869) passed.
- **Blocking #67 finding:** `query_filesystem_name(volume_guid_root)` calls `GetVolumeInformationW` on the caller-provided path before `CreateFileW` obtains the retained root handle. The returned NTFS result is therefore not proven to describe the exact opened volume instance. The current change also tests only that the hosted CI workspace is NTFS and admitted; it does not test non-NTFS rejection, query failure, malformed output, or query/open identity mismatch. Earlier and current comments [#7410390717](https://github.com/Veeresh-11/Loco-Agent/pull/67#issuecomment-7410390717) and [#7414845668](https://github.com/Veeresh-11/Loco-Agent/pull/67#issuecomment-7414845668) record the finding. Require a handle-bound query or a documented identity cross-check tied to the acquired root handle, with deterministic mismatch/failure tests. Do not accept #67 yet.
- PRs #66 and #67 have no submitted review approvals or inline review threads; green CI is not independent approval.

### Review status and next task

- Scoped first-pass review advanced through #51–#53 and inspected downstream #66/#67 remediation. This is not a full ancestry audit of their long stacked histories and does not complete the 186-branch review.
- Next task: remediate #67 so filesystem admission is bound to the acquired root handle, add deterministic failure/mismatch tests and a real secondary-volume mount-point case where infrastructure permits; reconcile #66's `FILE_ID_INFO` code into the snapshot adapter; then rerun exact-head Windows, Linux/macOS matrix, and contract validation. Keep native Windows security review and independent approval as separate gates.
- All PRs remain open/draft; no merge, close, or branch deletion performed. Windows snapshot authorization, writes, patching, and command execution remain disabled.


## Coding review follow-up — 2026-12-05 (PR #53 reconciled with FILE_ID_INFO)

- PR #53 branch `security/windows-bounded-file-snapshot` now contains a selective port of the identity implementation from PR #66. New exact source head: `1c79373c243e018fb8124a8d6a3c0117c4ea3bdc`.
- The PR #66 branch was not cherry-picked wholesale: its ancestry diverges from #53 (49 commits ahead / 3 behind in the branch comparison, with Linux/macOS and documentation changes outside this task). Only the Windows identity changes were applied to #53's existing bounded snapshot source.
- Root, descendant-directory, and final-file identities now use `GetFileInformationByHandleEx(FileIdInfo)`: a 64-bit volume serial and the full 128-bit file ID. `FILE_ID_INFO` layout assertions cover size (24 bytes), alignment (8 bytes), and both field offsets. Query failure returns `MetadataUnavailable`; there is no fallback to the legacy 32-bit volume serial + 64-bit file index.
- `BY_HANDLE_FILE_INFORMATION` remains in use for file attributes, size, link count, and timestamps only; it is no longer used to construct object identity. Snapshot identity serialization now includes the 16-digit hexadecimal volume serial and all 16 file-ID bytes.
- Added a Windows-native test that verifies repeat opens of the same file return the same handle-derived identity and two distinct files on the test volume have distinct IDs.
- Source review of the combined root/directory/final-file path confirms the same handle-derived identity is used consistently for root admission, descendant volume checks, final-file pre/post metadata comparison, and snapshot identity. The existing bounded read, hard-link rejection, reparse checks, and metadata consistency checks remain in place.
- **Validation status:** no Rust Core Tests or Contract Validation workflow runs were returned for the new exact head `1c79373c243e018fb8124a8d6a3c0117c4ea3bdc`. The only exact-head check returned was GitGuardian Security Checks, completed successfully with “No secrets detected”. Treat platform/contract CI as pending/not triggered, not passed. PR #53 remains draft/open.
- **Review status:** PR #53 has no submitted review approvals or inline review threads. The implementation is a scoped source review, not independent Windows SDK/FFI approval or full ancestry review.
- **Remaining blockers:** filesystem admission on the #53 branch still inherits its pre-allowlist root path until the handle-bound NTFS admission is reconciled; a real secondary-volume mounted-folder crossing has not been exercised; exact Windows native API/ABI review remains open; metadata comparison is best-effort, not an atomic snapshot. No writes, patching, approvals, or command execution are enabled.
- **Disposition:** keep #53 draft/open. Do not treat the identity port as accepted until exact-head Windows, Ubuntu, macOS and Contract Validation workflows pass and independent review is recorded.


## Coding review follow-up — 2026-12-05 (PR #52/#53/#67 live-head refresh)

### Trusted-root prerequisite — PR #52
- PR #52 exact head `a011062146f225b095d70f371c58d6fb30e47db4` now has successful exact-head Rust Core Tests run [#47474130173](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474130173) and Contract Validation run [#47474130265](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474130265).
- All three Rust matrix jobs passed. On Windows, the secondary NTFS VHDX fixture was prepared, the selected-mounted-folder-root rejection test executed successfully, and the fixture detach/cleanup step passed. Ubuntu and macOS core test jobs also passed. Contract Validation passed.
- This resolves the previously pending exact-head CI/fixture-execution checkpoint for #52. It does **not** constitute independent Windows SDK/FFI review or production acceptance; #52 remains draft/open.

### NTFS admission remediation — PR #67
- Re-fetched PR #67 exact head `bcaaa1d094d9e5af2d90bda638ff77a5fe8cda69`, based on PR #66 head `f79c1c381ce0ac2657373b0ad7927c103bd885be`.
- Current code acquires the volume root handle first, then calls `GetVolumeInformationByHandleW` on that retained handle. Filesystem-name decoding rejects empty, unterminated and invalid UTF-16 data; the pure allowlist accepts case-insensitive NTFS only and rejects ReFS, FAT32 and exFAT. Query errors fail closed.
- The earlier path-query TOCTOU finding is addressed at the API/call-site level. Exact-head Rust Core Tests [#47469226643](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47469226643) passed Windows, Ubuntu and macOS; Contract Validation [#47469226646](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47469226646) passed.
- Residuals: hosted CI validates NTFS admission only; no real non-NTFS volume or secondary-volume mounted-folder crossing was exercised. The pre-open `GetDriveTypeW` fixed-volume check and native SDK/FFI/NTSTATUS contract still require independent review. PR #67 has no submitted review approval or inline review thread and remains draft/open.

### Current PR #53 source review
- Re-fetched PR #53 exact code head `5a6e3267fc572ede0dcaca8175a7932dfa3e3ca2`, base `security/windows-native-root-prototype` at `a011062146f225b095d70f371c58d6fb30e47db4`. Compare reports **13 commits ahead / 16 behind**, status diverged, and mergeability false. The merge base remains `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`.
- Confirmed the current PR #53 source already contains the selective `FILE_ID_INFO` implementation: 64-bit volume serial, full 128-bit file ID, 24-byte size / 8-byte alignment / field-offset assertions, and no legacy file-index fallback. The earlier identity-port blocker is therefore resolved in this exact source tree, but still requires exact-head CI and independent native review.
- The bounded snapshot path retains the positive properties recorded above: handle-relative final-file open, non-directory/reparse checks, hard-link rejection, request/global byte bounds, exact captured-length check, before/after metadata comparison and shared snapshot digest. The metadata comparison is best-effort, not an atomic snapshot.
- **Blocking root-admission gap:** PR #53's `WindowsWorkspaceRoot::open` still only checks `GetDriveTypeW == DRIVE_FIXED` before opening the root. It does not call `GetVolumeInformationByHandleW` or enforce the NTFS allowlist on the acquired root handle. PR #67's fix is on a sibling dependency chain and is not present in this PR #53 source tree; it must be selectively reconciled without dropping the bounded adapter or FILE_ID_INFO changes.
- **Mounted-folder test is not wired:** the source contains an ignored selected-mounted-folder-root test, but PR #53's current `.github/workflows/rust-core-tests.yml` only runs `cargo test` on Ubuntu/Windows/macOS. It does not provision the secondary NTFS VHDX fixture or explicitly invoke the ignored test. Therefore this test is not part of PR #53's current CI evidence. A real secondary-volume mount-point traversal/crossing case is also not covered on this branch.
- **Validation gap:** no Rust Core Tests or Contract Validation runs were returned for exact code head `5a6e3267fc572ede0dcaca8175a7932dfa3e3ca2`. The PR is 13 ahead / 16 behind its current declared base and mergeability is false; reconcile ancestry/tree before acceptance.
- **Native review gap:** only FILE_ID_INFO has explicit layout assertions in this tree; the manually declared `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, and `IO_STATUS_BLOCK` ABI/NTSTATUS behavior and `OBJ_DONT_REPARSE` contract still need x64 target gating, full layout/contract validation and independent Windows SDK/FFI review.
- No formal review submissions or inline review threads are recorded for PR #53.

### Disposition
- PR #52: exact-head CI and secondary NTFS VHDX selected-root test/cleanup passed; keep draft/open pending independent Windows-native review and other security gates.
- PR #67: handle-bound NTFS admission and exact-head CI pass; keep draft/open pending independent review and real unsupported-filesystem / mounted-volume validation.
- PR #53: keep draft/open and unaccepted. Next implementation task is to reconcile #67's handle-bound NTFS admission into #53, preserve the existing FILE_ID_INFO + bounded snapshot implementation, wire the ignored selected-root test to a real secondary-volume fixture, add/retain a real cross-volume mount boundary test, reconcile the branch against its current base, then run exact-head Rust matrix and Contract Validation. Do not merge or close any PR in this pass.


## Implementation follow-up — 2026-12-05 (PR #53 handle-bound NTFS and real mount boundary tests)

- Updated the PR #53 source on the existing draft branch. Code commit: `fdf53306ac9cf67e54d5b0fd079fad68e227c21e`.
- `WindowsWorkspaceRoot::open` now opens the canonical volume root first, validates the acquired handle's directory identity, then calls `GetVolumeInformationByHandleW` against that same retained handle. It admits only case-insensitive NTFS. API failure, empty/unterminated output and invalid UTF-16 fail closed; deterministic tests reject ReFS, FAT32 and exFAT.
- Added the Windows x64-only compile gate and compile-time layout assertions for the manually declared `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, and `IO_STATUS_BLOCK` structures. The existing `FILE_ID_INFO` 128-bit identity assertions remain in place. This is a compile-time ABI guard, not independent SDK/FFI approval.
- Added two ignored tests that require a real secondary NTFS volume mountpoint: reject selecting the mounted-folder root itself, and reject traversal from the containing workspace into the secondary-volume mountpoint. Both expect reparse rejection or volume-identity change and fail closed.
- Updated `.github/workflows/rust-core-tests.yml` from the already validated PR #52 fixture sequence: create/attach/format a secondary NTFS VHDX, mount it at `LOCO_WINDOWS_MOUNT_WORKSPACE/mounted`, run the core suite, explicitly invoke both ignored mount-boundary tests, and detach/verify cleanup in an `always()` step. Workflow commit: `48cd2866dd831ea6ecdc409e3f6f1ab3c39df652`.
- Source review confirms the bounded snapshot adapter, hard-link rejection, bounded read, metadata-before/after checks, snapshot digest contract and full 128-bit `FILE_ID_INFO` identity remain present. The metadata comparison remains best-effort, not an atomic snapshot.
- Current PR #53 branch head after the code/workflow commits: `48cd2866dd831ea6ecdc409e3f6f1ab3c39df652`. No pull_request or push workflow runs and no combined status checks were returned for that exact head at this poll; therefore CI is **not yet validated**.
- The ancestry problem remains unresolved: compare against the current base branch `security/windows-native-root-prototype` reports 16 ahead / 16 behind, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`, and mergeability false. The PR metadata still records the old base SHA. No merge/rebase/force update was attempted; preserve history until a safe reconciliation is available.
- No formal PR review approval or inline review thread is recorded. Keep PR #53 draft/open. Next gates: reconcile the 16-commit divergent history against the latest #52 base, obtain exact-head Windows/Ubuntu/macOS Rust and Contract Validation runs (including both real mount tests and cleanup), then obtain independent Windows SDK/FFI/NTSTATUS/OBJ_DONT_REPARSE review.


## Reconciliation follow-up — 2026-12-05 (PR #52 test-fix parity and ancestry check)

- Recompared the live PR #52 source/workflow/security note against PR #53 after the handle-bound NTFS and VHDX changes. The #53 tree already carries the substantive #52 root protections, the handle-bound NTFS admission, x64 compile gate/layout assertions, 128-bit `FILE_ID_INFO`, and both real secondary-volume boundary tests with their workflow invocations.
- Found two test-quality fixes present in the validated #52 tree but missing from #53: rename tests only asserted that an error occurred (not the authoritative Win32 error code or path/identity preservation), and the symlink test silently returned when link creation was unavailable.
- Ported those fixes into #53 source commit `b859d3f0f2a1866135cfae9e4f905a03c410526a`: workspace and child rename tests now require raw Win32 status 5 or 32, verify original entries remain and replacement paths are absent, and re-open the workspace to compare retained identity; symlink-creation limitations now emit an explicit `SKIP:` diagnostic.
- The #52 source tree's relevant implementation differences were checked against #53's richer snapshot adapter. The #53 tree preserves its bounded read, hard-link/reparse/type checks, snapshot digest and 128-bit identity while incorporating the missing #52 test assertions. The #53 workflow includes the #52 NTFS VHDX setup/cleanup and adds explicit selected-root plus cross-volume tests. This is a source-tree parity review, not proof of identical commits or a complete inherited-history audit.
- PR #52 exact head `a011062146f225b095d70f371c58d6fb30e47db4` remains validated by Rust Core Tests run `47474130173` (Ubuntu/Windows/macOS, including selected-root VHDX test and cleanup) and Contract Validation run `47474130265`.
- Current PR #53 head after the parity fix: `b859d3f0f2a1866135cfae9e4f905a03c410526a`. No exact-head pull_request/push workflow runs or combined status checks were returned at this poll. Do not infer CI from #52.
- Ancestry remains diverged against `security/windows-native-root-prototype`: **18 ahead / 16 behind**, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`, GitHub mergeability false. No merge commit, rebase, force update or PR merge was attempted because a verified conflict-resolved tree and complete ancestry reconciliation have not been established. Reconcile with a git-enabled checkout and preserve both parent histories before moving the branch.
- PR #53 remains draft/open. No formal review approval or inline review thread is recorded. Exact-head CI and independent Windows SDK/FFI/NTSTATUS/OBJ_DONT_REPARSE review remain required.


## Current-head review update — PR #53 bounded snapshot adapter (2026-12-05)

Reviewed PR #53 current code head `8f2eb1d925d4d55d3e909b0d0b9b2888713a117f`, including:
- `core/loco-core/src/windows_root_handle.rs` (1,279 lines),
- `.github/workflows/rust-core-tests.yml`,
- this security note.

### Current implementation confirmed
- Root acquisition opens the volume-GUID root, validates the opened handle, then queries filesystem type using `GetVolumeInformationByHandleW` on that same handle; only case-insensitive NTFS is accepted. Filesystem query/decoder failures fail closed.
- Root, descendant directories and final files use `FILE_ID_INFO` (64-bit volume serial + 128-bit file ID), with compile-time x64 size/alignment/offset assertions and no legacy file-index identity fallback.
- Directory traversal and final-file acquisition are handle-relative through `NtCreateFile`, `OBJ_DONT_REPARSE`, single-component validation and post-open metadata checks. Final files are opened non-directory with read-only access and `FILE_SHARE_READ`, denying concurrent write/delete sharing while the handle is held.
- Capture rejects hard links, directories, reparse points and cross-volume identity changes; enforces the minimum of request and global byte limits; reads at most limit + 1; requires exact captured length; compares file identity, attributes, size, link count, creation time and last-write time before/after; and validates the shared snapshot payload/digest.
- Windows workflow provisions a secondary NTFS VHDX, explicitly runs selected-mounted-root and cross-volume traversal tests, and detaches/verifies cleanup in an `always()` step. Source also includes NTFS junction and symlink tests, file identity tests, hard-link/oversize tests, and rename/write-sharing checks.

### Scoped review findings / limitations
- No new blocking source defect was confirmed in this scoped current-tree review. This is not an independent Windows SDK/FFI review.
- The source explicitly compile-gates Windows native code to x86_64. The current Rust matrix includes Ubuntu, Windows and macOS, but the Windows-native implementation is only expected to compile/run on Windows x86_64; this must remain explicit in release/platform claims.
- Metadata before/after comparison is best-effort mutation detection, not an atomic filesystem snapshot. The share mode blocks new write/delete opens while the final file handle is held, but does not establish a global immutable workspace view.
- The native declarations and behavior still require independent verification against the supported Windows SDK/WDK contract: `NtCreateFile` signature/calling convention, `IO_STATUS_BLOCK` interpretation, `OBJ_DONT_REPARSE` behavior, NTSTATUS handling, and all manually declared structure layouts. Compile-time assertions are useful guards, not independent proof.
- No exact-head Rust Core Tests, Contract Validation, or combined status checks were returned for code head `8f2eb1d925d4d55d3e909b0d0b9b2888713a117f` at this poll. Do not infer CI from #52/#67 or from earlier #53 heads.
- PR metadata reports `mergeable=false`. Compare against its recorded base SHA `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc` reports 19 commits ahead / 0 behind and merge-base equal to that SHA. This compare result does not explain GitHub's mergeability=false state. A git-enabled checkout is still needed to inspect the merge/conflict state and full commit ancestry; no local clone was available in this execution environment. Do not force-update, rebase, merge or cherry-pick on this evidence alone.
- No formal review approvals or inline review threads are recorded. This scoped review is not independent approval.

### Disposition and next gates
Keep PR #53 draft/open and unaccepted. Require: (1) git-enabled ancestry/conflict reconciliation and explicit resolved-tree audit; (2) exact-current-head Rust Core Tests on Ubuntu/Windows/macOS and Contract Validation, including both VHDX boundary tests and cleanup; (3) independent Windows-native SDK/FFI/NTSTATUS/`OBJ_DONT_REPARSE` review; (4) re-review if the code head changes. No merge/close/branch deletion is authorized by this scoped review.


## PR #53 live-base ancestry refresh — 2026-12-05

Re-fetched the open PR after the #52 base branch advanced. PR #53 currently points to documentation-inclusive head `92a573c7bfeb998a5cd923fd6aca4641cca04e10`; its declared base branch `security/windows-native-root-prototype` now points to `a011062146f225b095d70f371c58d6fb30e47db4`.

The live branch comparison is **20 commits ahead / 16 commits behind**, status `diverged`, with merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. The PR's recorded base SHA is still that merge-base commit. This explains the current non-mergeable state more directly than the earlier comparison against the fixed recorded base SHA, which showed only the branch's ahead commits and did not include the live base's later 16 commits.

The current PR diff still contains the workflow fixture changes, the Windows native snapshot implementation, and this security note. GitHub reports `mergeable=false`. No exact-head workflow runs were returned for documentation-inclusive head `92a573c7...`; do not infer success from #52, #64, #67, or the earlier PR #117 SDK probe.

A git-enabled checkout is still required to inspect the complete divergent graph, identify the 16 base-side commits and 20 head-side commits, resolve any same-file conflicts, and inspect the resulting merged tree. The connected repository operations available in this execution do not provide a conflict-resolved local worktree. **Do not merge, rebase, cherry-pick, force-update, or retarget this PR until that inspection is possible.**

Disposition remains: keep PR #53 draft/open; exact-head Rust Core Tests and Contract Validation, full resolved-tree review, and independent Windows SDK/FFI/NTSTATUS/`OBJ_DONT_REPARSE` review remain required.



## Final-file sharing regression test remediation — 2026-12-05

At code head `eb13f2bffc5bd6304a7f242ab2d80eb77175adc8`, the Windows test `rejects_directories_and_pins_open_file_against_rename` was strengthened in response to the prior broad-`.is_err()` review finding.

The test now:
- Requires rename and write failures to report `ERROR_ACCESS_DENIED` (5) or `ERROR_SHARING_VIOLATION` (32), rather than accepting an arbitrary error.
- Verifies the original `stable.txt` path remains and `moved.txt` is absent.
- Reopens the file relative to the retained parent handle and compares the full handle-derived identity to the pinned handle.
- Reads the original file and verifies its bytes remain `stable` after the denied rename/write attempts.

This is a test-only change; production acquisition behavior is unchanged. The exact-head GitGuardian check passed [#145579961040](https://github.com/Veeresh-11/Loco-Agent/runs/145579961040). No exact-head Rust Core Tests or Contract Validation runs are currently visible for this commit. Do not close the test finding or claim validation complete until the Rust matrix and Contract Validation run on this exact SHA, including the Windows job.

PR #53 remains draft/open and non-mergeable. Branch ancestry reconciliation and independent Windows-native FFI/ABI/NTSTATUS/OBJ_DONT_REPARSE review remain outstanding. Metadata-before/after checks remain best-effort mutation detection, not an atomic workspace snapshot.


## Current-head scoped review — PR #53 bounded Windows snapshot adapter (2026-12-05)

- Reviewed current PR #53 branch head `27bc783019f4da570ff436426e2765e2fded8c3c`; latest source/test commit is `eb13f2bffc5bd6304a7f242ab2d80eb77175adc8`. Inspected `core/loco-core/src/windows_root_handle.rs`, `.github/workflows/rust-core-tests.yml`, and the current security note.
- Confirmed the source retains handle-relative directory/final-file opens, handle-bound NTFS admission, x64 layout assertions, `FILE_ID_INFO` identity, hard-link/reparse/type rejection, request/global byte limits, limit+1 bounded read, exact byte-length validation, before/after metadata comparison, shared snapshot digest validation, and the real secondary NTFS VHDX setup / selected-root / cross-volume tests / cleanup workflow.
- **Blocking inherited identity finding:** this branch's `query_file_identity()` copies the 128-bit ID directly from `FILE_ID_INFO` and does not reject the reserved all-zero or all-`0xFF` values. The separate PR #66 sentinel remediation is not present in this branch. Port/reconcile its fail-closed `InvalidFileIdentity` guard and deterministic tests before treating the value as a valid file identity; do not add the legacy file-index fallback.
- Exact-head workflow lookups returned no Rust Core Tests or Contract Validation runs for current docs head `27bc783...`; latest source/test commit `eb13f2b...` also has no confirmed Rust/Contract run in the available lookup. Do not infer CI from PR #52/#66 or earlier PR #53 heads.
- Compare against live base `security/windows-native-root-prototype` is diverged **23 ahead / 17 behind**, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`; GitHub reports mergeable=false. A git-enabled conflict-resolved tree audit is required before ancestry reconciliation; do not force-update or merge on this evidence.
- Independent Windows SDK/FFI review remains required for `NtCreateFile`, `IO_STATUS_BLOCK`, `OBJ_DONT_REPARSE`, NTSTATUS handling and manually declared ABI layouts. Metadata-before/after checks remain best-effort mutation detection, not atomic snapshots.
- Posted scoped finding: [PR #53 review comment](https://github.com/Veeresh-11/Loco-Agent/pull/53#issuecomment-7443044077). No independent review approval is claimed. PR #53 remains draft/open and unaccepted.


## PR #53 remediation — reject reserved FILE_ID_INFO sentinels (2026-12-05)

- Ported the PR #66 sentinel guard into the bounded snapshot branch so the snapshot adapter does not accept invalid reserved 128-bit file IDs.
- Code commit: `1442e44634b86fe18b3bf020e14acfb6a093b877`, file `core/loco-core/src/windows_root_handle.rs`.
- Added `WindowsRootError::InvalidFileIdentity`; `query_file_identity()` now validates the returned `FILE_ID_INFO.file_id` before constructing `WindowsFileIdentity`. New helper `validate_file_id()` rejects `[0x00; 16]` and `[0xFF; 16]`, and accepts an ordinary non-sentinel 128-bit value.
- Added deterministic regression `file_id_validation_rejects_reserved_sentinel_values` covering all-zero rejection, all-ones rejection and ordinary-ID acceptance. The legacy file-index fallback remains disabled.
- This ports the source-level remediation only. No exact-head Rust Core Tests (Ubuntu/Windows/macOS) or Contract Validation pass is claimed until Actions reports success for code head `1442e446...`; the Windows job must execute this regression.
- PR #53 remains draft/open and non-mergeable. The 23-ahead/17-behind ancestry against the live #52 base, resolved-tree review and independent Windows SDK/FFI/NTSTATUS/`OBJ_DONT_REPARSE` review remain outstanding.


## Current-head coding review — PR #53 bounded Windows snapshot adapter — 2026-12-06

Reviewed the current source tree on `security/windows-bounded-file-snapshot` before the workflow-only remediation below.

### Source review result

- Confirmed the adapter traverses intermediate components with retained directory handles and opens the final component using handle-relative `NtCreateFile`, `FILE_NON_DIRECTORY_FILE`, `OBJ_DONT_REPARSE`, and read-only access.
- Final-file sharing is `FILE_SHARE_READ` only, so the acquisition fails rather than sharing a handle with a concurrent writer or deleter that is incompatible with the requested access/share modes.
- Opened-handle metadata rejects reparse points and directories; the capture path rejects hard links, enforces the lower of request/global byte limits, reads at most limit + 1, checks exact byte length, compares file identity/attributes/size/link count/creation and last-write times before and after, and validates the shared snapshot payload/digest.
- The `FILE_ID_INFO` sentinel guard is present: all-zero and all-`0xFF` IDs fail with `InvalidFileIdentity`; ordinary 128-bit IDs are accepted. No legacy file-index fallback was introduced.
- The NTFS allowlist is checked against the retained root handle using `GetVolumeInformationByHandleW`; query/format/unsupported filesystem errors fail closed.
- These controls provide bounded read-only capture and best-effort mutation detection, not an atomic snapshot of the entire workspace.

### Finding — workflow cleanup could report success after failed file deletion

The Windows VHDX teardown used `$ErrorActionPreference = 'Continue'`, then performed best-effort `Remove-Item` calls and ended with `exit 0`. This could mask failure to remove the workspace fixture or VHDX after successful detach. The same cleanup weakness had already been identified and corrected in the related real-volume fixture work; it was not yet ported to this branch.

### Remediation executed

- Updated `.github/workflows/rust-core-tests.yml` on the PR #53 branch at commit `6c1e290fd2573e8287a0356e3c39444d460ccb2e`.
- After removing the workspace directory, VHDX and DiskPart detach script, the workflow now checks each path is absent and throws an explicit error if it remains.
- Removed the unconditional final `exit 0`, so cleanup failures are not overwritten by a successful exit.
- This is workflow cleanup hardening only; no production adapter behavior or security capability changed.

### Exact-head validation and residual gates

- Current PR head after the workflow change: `6c1e290fd2573e8287a0356e3c39444d460ccb2e`.
- Exact-head Rust Core Tests and Contract Validation were not yet returned by the workflow lookup at the time of this update. The cleanup change is **submitted, not CI-validated**. Inspect the Windows job's fixture creation, both explicitly invoked VHDX tests, detach, residual-mount check and post-delete absence checks when Actions reports completion.
- The live branch comparison against `security/windows-native-root-prototype` is diverged **26 ahead / 18 behind**, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`; GitHub reports `mergeable=false`. A git-enabled checkout is required to inspect the complete graph and resolved tree. Do not rebase, merge, cherry-pick, force-update or retarget from connector metadata alone.
- Independent Windows-native SDK/FFI review remains mandatory for the manually declared `NtCreateFile` ABI, `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, NTSTATUS/IOSB semantics, `OBJ_DONT_REPARSE`, handle ownership and supported Windows builds. Compile-time layout assertions and author-side review are not independent certification.
- No independent approving review was found. PR #53 remains draft/open and unaccepted; no Windows production capture/write/approval/command capability is enabled.



## PR #53 status refresh — 2026-12-06

- Re-fetched current PR #53 head: `84f695987ed2945313336cf00d7e7bf5d4653649`; it remains draft/open and GitHub reports `mergeable=false`.
- Exact-head Rust Core Tests and Contract Validation lookups returned no workflow runs for this head or the preceding workflow remediation commit `6c1e290fd2573e8287a0356e3c39444d460ccb2e`. The cleanup hardening described above remains submitted but unvalidated by exact-head CI.
- Live comparison against `security/windows-native-root-prototype` is now **28 commits ahead / 18 behind**, status `diverged`, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. This supersedes the previously recorded 26-ahead/18-behind comparison. No git-enabled resolved-tree audit is available in this execution; do not merge, rebase, cherry-pick, force-update or retarget based on the compare summary alone.
- The existing source-level review findings and remediation remain as recorded: bounded handle-relative read path; 128-bit `FILE_ID_INFO` sentinel rejection; read-only final-file open; cleanup checks that fail if the workspace, VHDX or detach script remains. Metadata comparisons remain best-effort mutation detection, not atomic snapshot semantics.
- Independent Windows SDK/FFI/ABI/NTSTATUS/`IO_STATUS_BLOCK`/`OBJ_DONT_REPARSE` review remains pending. No formal independent approval is claimed.
- Disposition: keep PR #53 draft/open and unaccepted. Exact-head Rust/Contract validation, Windows VHDX setup and both boundary-test logs, cleanup verification, full ancestry/resolved-tree audit and independent native review remain gates.


## Current-head execution refresh — PR #53 bounded snapshot adapter — 2026-12-06

- Re-fetched live PR #53: head `5827c6a8aa96d5d71ce6cf936a80308b95d635eb`, parent `84f695987ed2945313336cf00d7e7bf5d4653649`, base `security/windows-native-root-prototype`; PR remains open/draft and GitHub reports `mergeable=false`.
- Re-fetched current source `core/loco-core/src/windows_root_handle.rs` (blob `c1798f11caf09b125a59f4546f42a10b56802391`) and workflow `.github/workflows/rust-core-tests.yml` (blob `4da5ce4a193e18fbad0497b2d3b6adde9a31efb9`). Confirmed `validate_file_id()` rejects both reserved 128-bit sentinel values, the deterministic sentinel regression is present, the filesystem allowlist remains bound to the retained root handle, and no legacy file-index fallback is present.
- Rechecked the workflow teardown: it verifies detach status, checks that the residual mount is gone before deleting the workspace, then checks the workspace, VHDX and DiskPart script are absent after removal. The previous unconditional `exit 0` is absent. Both explicitly named secondary-volume tests remain wired into the Windows job.
- Current Actions branch history exposes Rust Core Tests run [#46793712957](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46793712957) and Contract Validation run [#46793713204](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46793713204), both successful on older head `a4bae545566a8e5961ea2aa0b7c3f824d02646ba`. The Rust run completed macOS, Windows and Ubuntu jobs; Contract Validation completed its validation job. These are **not** current-head evidence. No exact-head run was found for current head `5827c6a...` or the workflow cleanup commit `6c1e290...`; do not promote the older green runs as validation of current changes.
- Live compare against `security/windows-native-root-prototype`: **29 ahead / 18 behind**, status `diverged`, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`; GitHub still reports non-mergeable. The count increased from the last recorded 28/18. Connector metadata does not expose a conflict-resolved local tree; a git-enabled graph and resolved-tree audit remains mandatory.
- Scoped source/workflow re-review found no new blocking defect in the sentinel guard, bounded capture path or cleanup assertions. This is not independent approval. Native Windows SDK/FFI/ABI/NTSTATUS/IOSB/`OBJ_DONT_REPARSE` contract review and atomic-snapshot limitation remain open.
- Disposition: keep PR #53 draft/open and unaccepted. Exact-current-head Rust/Contract validation, Windows VHDX log inspection, resolved-tree ancestry audit and independent native review remain blockers. No rebase, merge, cherry-pick, force update or branch deletion was performed.


## Windows VHDX fixture teardown hardening — 2026-12-06

A current-head workflow review found that teardown detached the VHDX with DiskPart and then unconditionally invoked `mountvol <mountpoint> /D`. The same sequence failed in the PR #131 Windows Server 2022/2025 logs after DiskPart had already detached the VHDX. The PR #53 script also did not explicitly inspect the `mountvol /D` exit status and used a residual query that treated any output as a remaining mount.

The workflow follow-up conditionally invokes `mountvol /D` only when a post-DiskPart `mountvol /L` query positively reports a volume association. It then repeats the query and refuses workspace deletion if a volume association remains. It sets `$PSNativeCommandUseErrorActionPreference = $false` so an expected nonzero native query result for an already-unmounted path can be handled through explicit `$LASTEXITCODE` inspection. DiskPart detach errors, a failed explicit `/D`, a positively reported residual mount, and failed post-delete absence checks remain fatal.

This is workflow-only fixture cleanup hardening; it does not change adapter behavior or the trust boundary. Exact-head Rust Core Tests must execute both real secondary-volume tests and pass teardown on Windows Server 2022 and 2025; Contract Validation must also pass. No current-head CI success is claimed until those runs finish.


### Native mountvol invocation follow-up — 2026-12-06

The PR #131 exact-head rerun showed that PowerShell exited at the first mountvol /L query on both Windows Server 2022 and 2025 even after disabling native-command error preference. This branch now uses Start-Process to invoke mountvol.exe, redirects stdout/stderr to temporary files, waits for process completion, and inspects process output/exit status as data. It detects any reported Volume{ association, conditionally invokes /D and checks its exit code, repeats the query, and fails closed if a residual association remains. Temporary output files are removed in a finally block. The mountpoint argument remains a single trailing-backslash path. This is workflow-only; exact-head Windows validation is pending.


### mountvol argument preservation correction — 2026-12-06

The related PR #131 Windows run #47607319212 reached the residual-mount guard after DiskPart detach: the first mountvol query reported the association, /D returned success, but the second query still reported it. The previous Start-Process helper joined/quoted a trailing-backslash mountpoint argument manually. This branch now uses .NET ProcessStartInfo.ArgumentList to pass the mountpoint and switch as distinct arguments, logs captured exit/output, and retains the fail-closed second query. Exact-head Windows CI is pending.


## Independent static Windows x64 FFI / SDK contract review — 2026-12-06

### ABI and function-shape comparison

Compared the current Rust declarations in core/loco-core/src/windows_root_handle.rs with the Microsoft Learn definitions for UNICODE_STRING, OBJECT_ATTRIBUTES, IO_STATUS_BLOCK, NtCreateFile, FILE_ID_INFO and GetVolumeInformationByHandleW.

- UNICODE_STRING field order and types match (USHORT Length, USHORT MaximumLength, PWSTR Buffer); the x64 size/alignment/offset assertions are consistent with that definition.
- OBJECT_ATTRIBUTES field order and types match (ULONG, HANDLE, PUNICODE_STRING, ULONG, PVOID, PVOID); x64 size 48, alignment 8 and offsets 0/8/16/24/32/40 are consistent.
- IO_STATUS_BLOCK's union of NTSTATUS/PVOID followed by ULONG_PTR Information matches the documented shape; x64 size 16, alignment 8 and Information offset 8 are consistent.
- NtCreateFile's 11 parameters, order, pointer/scalar widths and NTSTATUS return match the user-mode winternl.h declaration. The Rust i64 pointer represents LARGE_INTEGER storage; extern "system" is appropriate for the Windows ABI.
- FILE_ID_INFO is ULONGLONG VolumeSerialNumber followed by 16-byte FILE_ID_128; the asserted 24-byte x64 layout and the use of GetFileInformationByHandleEx FileIdInfo class 18 match the Win32 definition.
- GetVolumeInformationByHandleW's HANDLE, WCHAR buffer, DWORD lengths and optional DWORD output pointers match the Win32 signature.
- The code's use of synchronous I/O includes SYNCHRONIZE, and its code relies on the NtCreateFile return NTSTATUS rather than treating IO_STATUS_BLOCK as a success substitute. Microsoft documents that when an NtOpenFile/NtCreateFile-family call does not return STATUS_PENDING, the function return status is authoritative.

No concrete ABI layout or parameter-order defect was found in this scoped static comparison. Compile-time assertions remain useful guards, not an SDK-header compile or independent certification.

### Blocking contract ambiguity — OBJ_DONT_REPARSE in user-mode NtCreateFile

The official general OBJECT_ATTRIBUTES reference documents OBJ_DONT_REPARSE: no reparse points are followed during name parsing, and encountering one returns STATUS_REPARSE_POINT_ENCOUNTERED. The user-mode NtCreateFile reference separately describes its Attributes parameter as zero or OBJ_CASE_INSENSITIVE; it does not list OBJ_DONT_REPARSE. The two official pages therefore remain inconsistent for this exact user-mode call.

A Microsoft Q&A moderator's 2026-10-20 answer reports that Windows SDK 10.0.26100.0 winternl.h includes OBJ_DONT_REPARSE in OBJ_VALID_ATTRIBUTES, but the moderator explicitly states that the answer cannot establish a supported contract and that the namespace scope and filesystem-directory RootDirectory case remain undocumented. The Q&A answer is useful evidence about the header, not an authoritative Windows product-team ruling.

The current Windows Server 2022/2025 x64 NTFS tests empirically demonstrate the tested behavior, including final and intermediate junction positive controls and exact STATUS_REPARSE_POINT_ENCOUNTERED denial. They do not resolve the function-specific documentation discrepancy or establish the behavior's supported scope across all Windows versions, filesystems, redirectors or filter drivers.

### Review disposition

- No confirmed ABI/layout/signature defect in the scoped static review.
- Keep the OBJ_DONT_REPARSE contract/scope discrepancy as a blocking acceptance gate for production claims. Do not claim a universal or fully documented user-mode NtCreateFile guarantee.
- Retain the current fail-closed path design, post-open reparse checks and exact runtime probes; do not replace this caveat with a claim that post-open metadata alone proves no traversal occurred.
- Require an authoritative Windows product-team/Support answer or an explicit accepted support-scope decision before promoting the Windows native adapter beyond its bounded experimental/test status.
- PR #53 remains draft/open and unaccepted. Full resolved-tree ancestry review and exact-head Rust/Contract validation remain separate gates.

### Microsoft references reviewed

- NtCreateFile (winternl.h): https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntcreatefile
- OBJECT_ATTRIBUTES (ntdef.h): https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes
- UNICODE_STRING (ntdef.h): https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_unicode_string
- IO_STATUS_BLOCK (wdm.h): https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_io_status_block
- FILE_ID_INFO (winbase.h): https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info
- GetVolumeInformationByHandleW: https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew
- Microsoft Q&A moderator discussion: https://learn.microsoft.com/en-us/answers/questions/6042974/is-obj-dont-reparse-supported-in-object-attributes


## Exact-current-head scoped coding review — PR #53 bounded Windows file snapshot — 2026-12-07

### Reviewed source and controls

- Re-fetched PR #53 at exact head `d9a0692ef8733891a7ad584c6cabf9459a32d8cc`, base branch `security/windows-native-root-prototype`; PR remains open/draft and GitHub reports `mergeable=false`.
- Reviewed all three changed files: `.github/workflows/rust-core-tests.yml`, `core/loco-core/src/windows_root_handle.rs` (1,330 lines; blob `c1798f11caf09b125a59f4546f42a10b56802391`), and this security document. Workflow blob: `784645307ac77a95f4692e0c501280881f5bf81e`.
- Confirmed this PR's own source tree now contains the x86_64-only compile gate, compile-time size/alignment/offset assertions for the handwritten Windows ABI structures, the 64-bit volume serial + full 128-bit `FILE_ID_INFO` identity, and all-zero/all-`0xFF` file-ID sentinel rejection. This resolves the earlier source-tree omissions recorded against prior PR #53 heads; do not reuse those stale findings as current-source claims.
- Root admission queries NTFS on the retained volume handle. Directory and final-file acquisition are component-relative `NtCreateFile` calls rooted at retained handles, with `OBJ_DONT_REPARSE` and post-open reparse/type checks. No path-based final-file read fallback is present.
- Final-file open requests read-data/read-attributes/synchronize access and uses `FILE_SHARE_READ` only. It rejects reparse points, directories/non-regular files, and files with link count other than one.
- Capture clamps to `min(request.max_bytes(), MAX_SNAPSHOT_BYTES)` (global maximum 10 MiB), rejects an initial size over the cap, reads at most cap + 1, rejects excess or short reads, compares handle-derived identity, attributes, size, link count, creation time and last-write time before/after, then builds and validates the shared SHA-256 snapshot contract.
- Current source includes Windows tests for regular and empty files, request-limit rejection and hard links, directory rejection, final-file rename/write sharing denial with raw Win32 error checks and unchanged original bytes/identity, and stable full file-ID behavior. These tests exist in the source; they are **not CI-validated on this exact head**.

### Findings and acceptance gates

1. **Exact-head CI unavailable.** Lookups for `pull_request`, `push`, and `workflow_dispatch` returned no workflow runs for `d9a0692ef8733891a7ad584c6cabf9459a32d8cc`; combined commit status returned no statuses. Do not infer success from prior PR #52 or earlier PR #53 heads. Require exact-head Rust Core Tests (Ubuntu/macOS/Windows, including both VHDX mount-point tests and teardown) and Contract Validation before acceptance.
2. **Ancestry is divergent.** Live base branch head is `e211123ac9ec4146f2288a502393a7d0f6aeb36a`; PR head is 37 commits ahead / 19 behind, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. GitHub reports non-mergeable. The PR tree contains x64 ABI and file-ID sentinel safeguards that are absent from the current base branch's root source file; preserve these safeguards during any future reconciliation. A git-enabled commit-graph and resolved-tree/conflict audit is still required. Do not rebase, merge, cherry-pick or force-update based only on aggregate counts.
3. **Blocking native API contract ambiguity remains.** The current code still passes `OBJ_DONT_REPARSE` to user-mode `NtCreateFile`. Microsoft's general `OBJECT_ATTRIBUTES` page documents the flag, but the user-mode `NtCreateFile` parameter documentation omits it; the cited Microsoft Q&A response is not an authoritative supported-contract ruling. Keep the adapter bounded/test-only until an authoritative Windows product-team/Support answer or an explicitly accepted, bounded support-scope decision exists. Do not claim universal reparse confinement.
4. **IOSB/NTSTATUS contract remains a review item, not a demonstrated exploit.** The source consumes the `NtCreateFile` return status and does not inspect `IoStatusBlock.Status` / `Information`. The existing static review notes that the function return is authoritative when the call does not return `STATUS_PENDING`; require an explicit synchronous-call contract rationale and independent review rather than overstating this as a proven vulnerability.
5. **Snapshot semantics are bounded, not atomic.** The read-share policy blocks ordinary concurrent writers/deleters while the final-file handle is open on the tested NTFS behavior, and before/after metadata comparison is additional detection. This does not establish a filesystem-wide atomic snapshot or immunity to every filter-driver/kernel-level mutation. Preserve the documented limitation.
6. **Independent review absent.** Current GitHub review submissions and inline review-thread lists are empty. The author-side scoped review and static documentation comparison do not replace independent Windows-native review of ABI, handle ownership, NTSTATUS/IOSB, reparse semantics, filesystem behavior and support scope.

### Disposition

**Scoped current-head source review complete; security acceptance blocked.** No new direct memory-safety defect was proven in this pass. Keep PR #53 draft/open and Windows capture unavailable for security-sensitive production use. No source code was changed by this review. Do not merge, close, rebase, cherry-pick or delete branches until exact-head CI, independent native review and a git-enabled resolved-tree ancestry audit are complete.


## Current PR #53 head reconciliation — 2026-12-07

- Live PR #53 head is `b05884bff25675f553fcdf9aa3be6e85598ee69b`, base branch `security/windows-native-root-prototype`, base SHA `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`; PR remains open/draft and GitHub reports non-mergeable.
- The current head is two commits ahead of the previously source-reviewed head `d9a0692ef8733891a7ad584c6cabf9459a32d8cc`. GitHub's commit comparison reports **documentation-only changes** to this security document (37 additions, 0 deletions); the Windows implementation source blob remains `c1798f11caf09b125a59f4546f42a10b56802391`. Therefore the prior source review remains applicable to the unchanged implementation, while the documentation update is separately reviewed for accuracy.
- The current head's PR/commit workflow lookups for `pull_request` and `push` return no runs. Exact-head Rust Core Tests and Contract Validation remain unverified; no CI pass is claimed.
- Compared against the live base branch, PR #53 remains diverged **39 ahead / 20 behind**, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`; GitHub reports non-mergeable. The REST compare endpoint provides aggregate ancestry and changed-file summaries, not the complete unique-commit/resolved-tree proof required for safe integration.
- Formal review submissions and inline review threads remain empty. The unresolved `OBJ_DONT_REPARSE` user-mode contract/scope ambiguity, IOSB rationale, bounded-but-not-atomic snapshot semantics and independent Windows-native review remain blockers.
- **Disposition:** source review remains valid for the unchanged source blob; current-head CI and resolved-tree ancestry are still outstanding. Keep PR #53 draft/open and the adapter test-only/fail-closed. Do not rebase, merge, cherry-pick or delete branches until a Git-enabled unique-commit/resolved-tree audit, exact-head CI and independent native review are complete.


## Windows test-compilation diagnostic correction — 2026-12-07

- The PR #54 merged-tree Rust Core Tests run 47858026734 reproduced two Windows E0277 test-compilation errors in the base Windows snapshot branch's selected-mounted-root and cross-volume tests. Both assertion messages formatted the entire Result<WindowsDirectoryHandle, WindowsRootError> with {:?}, which requires WindowsDirectoryHandle: Debug.
- Updated core/loco-core/src/windows_root_handle.rs at commit e78c1adda11b941a18b53d6fdb89bde6e3994751 (blob 5bddfddb65b5c981582c1677e4e1d56e8f1eba99) to remove only the success-value debug interpolation. The matches! assertions still require the same fail-closed error variants; no assertion or behavior was weakened.
- Exact-head Windows CI has not yet validated this fix. The previous #54 run's merge ref was generated with base parent 8fd3b07..., before this correction; re-trigger the dependent PR after the base branch advances and verify the new merge-ref tree contains this source.
- PR #53 remains draft/open and non-mergeable pending exact-head CI, independent Windows-native review, OBJ_DONT_REPARSE contract decision, IOSB/NTSTATUS rationale and Git-enabled unique-commit/resolved-tree ancestry audit.



## Merged-tree validation of Windows assertion fix — 2026-12-07

The corrected Windows test source from commit `e78c1adda11b941a18b53d6fdb89bde6e3994751` (blob `5bddfddb65b5c981582c1677e4e1d56e8f1eba99`) was exercised as the base of PR #54's exact-head merged-tree run [#47859106129](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47859106129). The Windows job passed 102 tests with 2 ignored; the two selected-mounted-root/cross-volume assertions compiled and ran without the previous E0277 errors. This validates the corrected Windows source in the PR #54 merged tree, but is not a standalone exact-head PR #53 run. PR #53 still requires its own current-head Rust/Contract evidence and independent Windows-native/ancestry review.



## Current source review refresh — PR #53 — 2026-12-08

### Source reviewed
- Reviewed the current Windows snapshot source and three-file PR change set at source head `c1bc82251babf09d6e179aa9bf03f2f20340f514` on `security/windows-bounded-file-snapshot`.
- Confirmed the x86_64-only compile gate and compile-time size/alignment/offset assertions for the manually declared Windows structures; `FILE_ID_INFO` supplies the full 128-bit file identifier and all-zero/all-0xFF sentinel values are rejected without a legacy file-index fallback.
- Confirmed root filesystem admission is queried from the retained volume handle and restricted to NTFS; directory and final-file opens are handle-relative; reparse points, directories/non-regular files and hard-linked files are rejected.
- The final-file handle uses read-only access/share semantics. Capture enforces the request/global 10 MiB ceiling, reads no more than cap+1, checks exact captured length, compares identity/attributes/size/link count/timestamps before and after, and validates the shared snapshot digest contract.
- The workflow provisions a secondary NTFS VHDX mountpoint fixture, invokes selected-mounted-root and cross-volume mountpoint rejection tests, and verifies detach/residual-mount and fixture cleanup paths.

### Exact-head CI and review state
- Exact-head Actions lookup for source head `c1bc82251babf09d6e179aa9bf03f2f20340f514` returned no pull-request workflow runs. Earlier passing runs and dependent merged-tree results are not evidence for this source head. Rust Core Tests and Contract Validation remain unverified at this head.
- Formal GitHub review submissions: none. Inline review threads: none. Historical author-associated comments are not independent approval.
- GitHub reports PR #53 as non-mergeable. Its declared base SHA is stale relative to the live PR #52 head; a Git-enabled unique-commit and resolved-tree audit is required before any rebase or integration. Do not resolve this from aggregate commit counts alone.

### Acceptance blockers and disposition
1. The user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` supported-contract and scope discrepancy remains unresolved. The general `OBJECT_ATTRIBUTES` reference and the user-mode `NtCreateFile` page do not provide a fully aligned contract. Keep the adapter bounded/test-only until an authoritative Windows product-team/Support clarification or an explicitly accepted bounded support policy exists.
2. `IO_STATUS_BLOCK.Status` and `Information` are not interpreted by this code path. Document and independently review the synchronous-call NTSTATUS authority and expected IOSB behavior. This is a contract-review item, not a demonstrated exploit.
3. Before/after metadata and share-mode controls do not prove a filesystem-wide atomic snapshot or cover every kernel/filter-driver mutation scenario.
4. Independent Windows-native review of FFI/ABI, handle ownership, NTSTATUS/IOSB, reparse behavior and the tested support scope remains required.

**Disposition:** scoped source review complete; no new direct source defect was confirmed in this pass. Security acceptance remains blocked by absent exact-head CI, stale/non-mergeable ancestry, the native API contract decision and independent review. Keep PR #53 open/draft. Do not merge, close, rebase, retarget, cherry-pick, force-update or delete branches as part of this review. No write, patch, approval or command capability is enabled.



## Exact-current-head review refresh — PR #53 — 2026-12-08

### Reviewed refs and source
- Re-fetched PR #53 at exact head `0abbed53d1d87f2ba795f268dbf7cf9f2bb58f0a` (open/draft; GitHub reports `mergeable=false`).
- Reviewed the full three-file PR diff and current branch files. The Windows adapter source blob is `5bddfddb65b5c981582c1677e4e1d56e8f1eba99` (1,330 lines); workflow blob is `784645307ac77a95f4692e0c501280881f5bf81e`; security-document blob before this note is `7e75a437b5f44e9d7a4866573459807eb292b6c3`.
- The source blob is unchanged from the previously reviewed implementation snapshot. Reconfirmed the x86_64-only compile gate and x64 ABI layout assertions; retained-handle NTFS admission; component-relative directory and final-file opens; post-open reparse/type checks; 128-bit FILE_ID_INFO sentinel rejection; hard-link rejection; read-only FILE_SHARE_READ final-file handle; 10 MiB/request cap, cap+1 read and exact-length check; before/after identity/metadata equality; shared snapshot digest validation.
- The workflow creates a secondary NTFS VHDX mountpoint, checks selected-root and cross-volume traversal rejection, and cleanup verifies DiskPart detach, conditional mountvol /D, no residual mount association, and removal of workspace/VHDX/script. This is source/workflow inspection only, not a runtime result.

### Findings and validation
1. **Exact-head CI remains absent.** Pull-request, push and workflow-dispatch workflow lookups for `0abbed53d1d87f2ba795f268dbf7cf9f2bb58f0a` returned no runs. The passing PR #54 merged-tree Windows test is not standalone PR #53 validation. Require exact-head Rust Core Tests (including both real-volume tests and teardown) and Contract Validation.
2. **Live-base ancestry is divergent.** Compared with the current live base branch `security/windows-native-root-prototype` at `eed2ad10326a665aa03dae93fd5f4a45973c7848`, PR #53 is 44 ahead / 20 behind, diverged at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. GitHub reports non-mergeable. Aggregate counts do not replace a Git-enabled unique-commit and resolved-tree/conflict audit.
3. **Native API contract remains a blocker.** The implementation still supplies `OBJ_DONT_REPARSE` to user-mode `NtCreateFile`; the general `OBJECT_ATTRIBUTES` reference and user-mode `NtCreateFile` documentation do not establish a fully aligned supported contract/scope. Keep the adapter test-only/fail-closed until an authoritative Windows product-team/Support clarification or explicit bounded support-policy decision is recorded.
4. **IOSB rationale remains unresolved.** The code consumes the `NtCreateFile` return status but does not inspect `IO_STATUS_BLOCK.Status` / `Information`. Obtain independent review of the synchronous-call contract and expected IOSB behavior; this is a contract-review item, not a demonstrated exploit.
5. **Snapshot limitation remains.** Read sharing and before/after metadata comparison are useful mutation controls but do not establish an atomic filesystem snapshot or cover all kernel/filter-driver mutation scenarios.
6. **Independent review is not evidenced.** Formal review submissions and inline review threads are empty. Prior author-authored comments and scoped static checks do not satisfy independent Windows-native review.

### Disposition
**Exact-current-head scoped source/workflow review refreshed; acceptance remains blocked.** No new direct source defect was confirmed in the unchanged adapter source. Keep PR #53 open/draft and the adapter test-only/fail-closed. Do not rebase, retarget, merge, close, cherry-pick, force-update or delete branches before exact-head CI, independent native review and a Git-enabled resolved-tree ancestry audit. No privileged write, patch, approval-consumption or command capability is enabled.


## Exact-current-head review — PR #53 Windows bounded snapshot — 2026-12-09

- Reviewed exact branch head `c7e3412b33292c6081a1ce5b0014558b4cb4b97e` and all three changed paths: Windows adapter source, Rust Core Tests workflow, and this security record.
- Reconfirmed x64-only ABI assertions; 128-bit `FILE_ID_INFO` sentinel rejection; retained-handle NTFS admission; handle-relative directory/final-file opens; reparse/type/hard-link rejection; read-only final-file share mode; 10 MiB/request cap and cap+1 bounded read; exact-length check; before/after identity and metadata comparison; and shared snapshot digest validation.
- Re-reviewed VHDX mountpoint workflow setup and cleanup. Cleanup explicitly checks DiskPart detach, queries mount association, conditionally removes a remaining mount association, verifies no residual mount remains before deleting the workspace, and verifies fixture files are removed. Source/workflow inspection only; no runtime success is claimed.
- Exact-head workflow lookup returned no pull_request runs and no commit status contexts for `c7e3412b33292c6081a1ce5b0014558b4cb4b97e`. Rust Core Tests and Contract Validation remain pending/unverified.
- PR #53 is draft/open and non-mergeable. Against declared base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`: 45 ahead / 0 behind. Against current live PR #52 head `7f0ad725738c4e960a3e6d41f58e72baa3c4dfa4`: 45 ahead / 22 behind, merge base `52cc705...`; full Git-enabled unique-commit and resolved-tree audit is required.
- No formal review submissions or inline review threads exist. `OBJ_DONT_REPARSE` supported-contract scope, IOSB semantics, best-effort/non-atomic snapshot limitation and independent Windows-native approval remain blockers.
- No new direct source defect confirmed in this scoped pass. Keep PR #53 draft/open and Windows capture test-only/fail-closed; do not merge, close, rebase, retarget, cherry-pick or delete branches.


## PR #53 docs-inclusive head refresh — 2026-12-09

The current PR head advanced to `cce272ffff95726d4926a95f9b61bdb744e79ed8` with a documentation-only commit (`docs/security/WINDOWS_NATIVE_ROOT_PROTOTYPE.md`, +11 lines). Its parent source head is `c7e3412b33292c6081a1ce5b0014558b4cb4b97e`; the Windows adapter source blob `5bddfddb65b5c981582c1677e4e1d56e8f1eba99` and Rust Core Tests workflow blob `784645307ac77a95f4692e0c501280881f5bf81e` are unchanged. Exact current-head pull_request/push/workflow_dispatch lookups returned no runs and commit status is pending with zero contexts. Earlier source-head CI does not constitute exact docs-inclusive-head evidence. PR #53 remains draft/open and test-only/fail-closed; no merge, rebase or branch cleanup is authorized by this review.


## PR #53 IOSB validation remediation — 2026-12-09

### Source change
- At source commit `52ea687316588cea9d5844cf30581b7b0874c4ce` (Windows adapter source blob `8f2036c0ced772d4748ea3ab7869d301dd8364d5`), both directory and final-file `NtCreateFile` paths now validate the native completion contract before accepting a handle.
- For `FILE_OPEN`, acceptance requires function NTSTATUS `STATUS_SUCCESS`, `IO_STATUS_BLOCK.Status == STATUS_SUCCESS`, and `IO_STATUS_BLOCK.Information == FILE_OPENED`. Any inconsistent result fails closed. A non-null handle is transferred into an owned `File` before status/IOSB validation so a rejected completion closes the handle rather than leaking it.
- Added a pure helper regression for the successful `FILE_OPENED` case, IOSB failure status, unexpected `FILE_CREATED` disposition, and failing function NTSTATUS.

### Published API contract review
- Microsoft Learn's user-mode [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile) page documents the `IO_STATUS_BLOCK.Information` completion values and identifies `NtCreateFile` as the user-mode equivalent of `ZwCreateFile`.
- The general [OBJECT_ATTRIBUTES](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes) page documents `OBJ_DONT_REPARSE` and its fail-on-reparse behavior. However, the function-specific `NtCreateFile` description of `OBJECT_ATTRIBUTES.Attributes` lists only zero or `OBJ_CASE_INSENSITIVE`. This leaves a documentation-scope ambiguity for the combination used by this user-mode adapter; do not state that the full combination is authoritatively guaranteed solely from the general structure page. Obtain authoritative Microsoft clarification or keep the feature bounded/test-only with explicit support policy.
- Microsoft documentation describes the IOSB as the final completion status and information output, and the driver contract notes that `STATUS_FILE_LOCK_CONFLICT` can be returned in the function status or IOSB status. This supports validating both fields and the `FILE_OPEN` disposition; it does not by itself prove every filesystem/filter-driver behavior.

### Validation and disposition
- Exact-head pull_request workflow lookup for `52ea687...` currently returns no Rust Core Tests or Contract Validation runs and the commit status is pending with zero contexts. Do not claim CI success. Re-trigger or obtain exact-head Rust/Contract validation before considering this fix complete.
- Independent Windows-native review remains absent; formal PR reviews and inline threads are empty. Best-effort metadata checks are not an atomic snapshot guarantee. PR #53 remains draft/open and the adapter remains test-only/fail-closed.

## PR #53 scoped review — IOSB completion validation — 2026-12-09

- Reviewed PR #53 at head `3c0bb55030ae6293758417db71eaded65003da9e`; its current source delta makes both directory and final-file native opens validate the function NTSTATUS, `IO_STATUS_BLOCK.Status`, and `IO_STATUS_BLOCK.Information == FILE_OPENED`.
- Confirmed the directory-open path transfers any non-null returned handle into an owned `File` before validating status/IOSB, so a rejected completion closes the handle through normal drop.
- The pure helper tests cover successful `FILE_OPENED`, failing IOSB status, unexpected `FILE_CREATED` disposition, and failing function status.
- The helper reads the IOSB union status only after the native call returns. The open flags include `FILE_SYNCHRONOUS_IO_NONALERT`, and the helper rejects every function status other than `STATUS_SUCCESS`; document explicitly that `STATUS_PENDING`/asynchronous completion is unsupported and rejected, and verify the synchronous completion assumption for the supported Windows baseline.
- A remaining test-quality opportunity is a targeted ownership test proving a non-null handle is closed when a deliberately inconsistent completion is rejected. Avoid fabricating invalid kernel handles; use a narrow injectable ownership seam or a Windows-native controlled test.
- Exact-head workflow lookup for `3c0bb55030ae6293758417db71eaded65003da9e` returned no pull-request workflow runs. No exact-head Rust Core Tests or Contract Validation pass is established.
- PR #53 remains open/draft and GitHub reports non-mergeable. Its formal review submissions and inline review threads are empty.
- Existing acceptance blockers remain: the user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` documentation-scope ambiguity; best-effort/non-atomic snapshot semantics; independent Windows-native review; exact-head CI; and Git-enabled unique-commit/resolved-tree ancestry reconciliation.

**Disposition:** scoped source review complete; no new direct defect confirmed in the IOSB validation change. Exact-head CI, explicit synchronous/pending completion policy, independent review and ancestry audit remain blockers. Keep the adapter test-only/fail-closed. No merge, rebase, close or branch deletion.

## Exact-current-head scoped review — PR #53 Windows bounded snapshot adapter (2026-12-09)

- Re-fetched PR #53 current head `cfab1eb3f90cc18cc2e63610e85121136d5eb705`, current source blob `8f2036c0ced772d4748ea3ab7869d301dd8364d5`, and all three changed paths: `.github/workflows/rust-core-tests.yml`, `core/loco-core/src/windows_root_handle.rs`, and this security note.
- Confirmed the current source has an x86_64-only Windows compile gate; compile-time size/alignment/offset assertions for the hand-declared x64 ABI structures; NTFS allowlisting obtained from the retained volume-root handle; full 128-bit `FILE_ID_INFO` identity with all-zero/all-`0xFF` sentinels rejected; handle-relative directory and final-file `NtCreateFile` opens; reparse/type/hard-link rejection; a 10 MiB global/request bound; a cap+1 read; exact byte-length validation; before/after identity and metadata comparison; and shared snapshot digest construction.
- Both the directory and final-file native-open paths now require function `NTSTATUS == STATUS_SUCCESS`, `IO_STATUS_BLOCK.Status == STATUS_SUCCESS`, and `IO_STATUS_BLOCK.Information == FILE_OPENED`. Tests exercise success, failing IOSB status, unexpected disposition and failing function status. The Windows VHDX fixture includes explicit selected-mounted-root and cross-volume traversal tests and teardown checks.
- No new direct source defect was confirmed in this scoped re-review. The read remains best-effort mutation detection rather than an atomic filesystem snapshot; this limitation must remain explicit.
- Exact-current-head Rust Core Tests and Contract Validation were not found for `cfab1eb...` through `pull_request` or `push` workflow lookups; the workflow-dispatch lookup also returned none. Combined commit status returned no contexts. Earlier CI results on older heads do not validate this head.
- Current PR #52 parent head is `4147eddd19641e8bfa5843db61f22fd6ef9eecfa`. Comparing it to PR #53 head gives **50 ahead / 23 behind**, diverged at merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. Comparison with live `main` `940cd9a183a349767157055888c84c11b8ab219b` is **176 ahead / 129 behind**, merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. GitHub reports PR #53 non-mergeable. A Git-enabled unique-commit/resolved-tree audit is required; do not merge, rebase, cherry-pick or force-update from aggregate compare counts.
- The user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` documentation-scope discrepancy remains unresolved. Independent Windows-native review of the supported contract and the synchronous NTSTATUS/IOSB assumptions remains absent. Formal review submissions and inline review threads are empty.
- **Disposition:** scoped current-source review refreshed, but exact-head CI, live-parent ancestry, independent Windows-native review and the published API support-scope decision remain blockers. Keep PR #53 open/draft and test-only/fail-closed. No merge, close, rebase, force-update or branch deletion.



## Current-head workflow review — PR #53 — 2026-12-09

Reviewed PR #53 current head `db35ce8b0260eff3715f39bdd660510f9b1385d7`, including all three changed paths and the Windows VHDX fixture/teardown workflow.

### Finding — fail-open mount inspection in teardown

The workflow's `Invoke-MountVol` helper returns `ExitCode`, `Output`, and `Error`, but the first and second `/L` call sites use only output text containing `Volume{` to decide whether to detach or whether it is safe to delete the workspace/VHDX. Neither checks or classifies the query's exit code/stderr. If mount inspection fails and produces no matching output, cleanup may skip detach and proceed to remove the workspace and VHDX. An unavailable/failed inspection is not proof that the mount is absent.

This is the same fail-open teardown class already identified in PR #112. Require an explicit tested classification of the authoritative not-mounted result, reject unexpected command/inspection failures, preserve the fixture on ambiguity, and require a successful post-detach absence check before deleting files. Add regression coverage for inspection failure and a still-mounted result.

Review comment posted: [#7554352955](https://github.com/Veeresh-11/Loco-Agent/pull/53#issuecomment-7554352955).

### Source review positives and security boundaries

- Current source includes an x86_64 compile gate and local ABI size/alignment/offset assertions; full 128-bit `FILE_ID_INFO` identity and all-zero/all-FF sentinel rejection; handle-bound NTFS admission; NTSTATUS + IOSB `FILE_OPENED` validation; handle-relative final-file opens; hard-link, type and reparse checks; bounded cap+1 reads; exact byte-length validation; before/after metadata checks; and shared snapshot digest construction.
- Before/after metadata equality is mutation detection, not a filesystem-wide atomic snapshot guarantee.
- The user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` documentation-scope issue and independent Windows-native review remain unresolved.

### Exact-head validation and ancestry

- Current PR head: `db35ce8b0260eff3715f39bdd660510f9b1385d7`.
- Exact-head Rust Core Tests and Contract Validation lookups returned no workflows; combined commit status has no contexts. **No exact-head CI pass is claimed.**
- Parent compare (live `security/windows-native-root-prototype` to `security/windows-bounded-file-snapshot`): 51 ahead / 23 behind, diverged at merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`.
- Main compare: 177 ahead / 129 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`.
- No formal independent review submissions or inline threads are present.

**Disposition:** scoped source/workflow review completed with one actionable teardown finding. Keep PR #53 draft/open and the adapter test-only/fail-closed. Obtain a corrective workflow commit, rerun current-head Windows/Linux/macOS Rust tests and Contract Validation, reconcile the unique commit/resolved tree against the live parent, and obtain independent Windows-native review before acceptance. No merge/rebase/closure/branch deletion.


## PR #53 teardown finding — corrective implementation — 2026-12-09

### Change made
- Corrected the Windows Rust Core Tests workflow teardown in commit `8bf1c0310ff2107787f821b4bc23023bd29cbf50` (`.github/workflows/rust-core-tests.yml`).
- Added a mount-state classifier that rejects nonzero `mountvol` exit codes, stderr output and unrecognized stdout. Only a successful, empty response is classified as `NotMounted`; a volume GUID response is classified as `Mounted`.
- The initial inspection now fails closed on an unknown result. A mounted fixture is detached, and teardown checks the `mountvol /D` exit code and stderr. A second successful inspection must establish `NotMounted` before deleting the workspace directory or VHDX.
- Added inline classifier regressions for mounted and not-mounted responses, plus negative cases for nonzero exit, unknown output and stderr. The test path executes before cleanup touches the fixture.

### Validation status
- Re-fetched the workflow file after the write and verified there is exactly one `Get-MountState` definition and one cleanup block; the malformed intermediate duplicate fragment was removed in commit `8bf1c0310ff2107787f821b4bc23023bd29cbf50`.
- Current PR #53 head is `8bf1c0310ff2107787f821b4bc23023bd29cbf50`; PR remains open/draft/non-mergeable.
- Exact-head Rust Core Tests and Contract Validation have not yet appeared in pull_request/push workflow lookup; combined commit status currently has no contexts. No CI pass is claimed. Hosted Windows execution is required to validate PowerShell syntax and the actual `mountvol` empty-response behavior.
- This is a fail-closed cleanup correction, not proof of Windows native adapter production readiness. Independent Windows-native review, supported `NtCreateFile` / `OBJ_DONT_REPARSE` contract decision, and Git-enabled parent ancestry/resolved-tree reconciliation remain open.

**Disposition:** implementation committed and statically re-fetched/checked; execution validation pending. Keep PR #53 draft/open and adapter test-only/fail-closed. Do not merge or delete branches until exact-head CI, ancestry and independent review gates pass.


## Exact-current-head source and workflow review — PR #53 — 2026-12-09

- Re-fetched PR #53 at current head `532427d14a08a486234c5a3fcac1488df980f80d`; source head reviewed: `cfab1eb3f90cc18cc2e63610e85121136d5eb705`, source blob `8f2036c0ced772d4748ea3ab7869d301dd8364d5`. The latest branch commits after the source head update the workflow teardown and this security record; the Rust source blob is unchanged from the reviewed source head.
- Re-reviewed the Windows snapshot path: x86_64 compile gate and local ABI size/alignment/offset assertions; retained-handle NTFS admission; full 128-bit `FILE_ID_INFO` with all-zero/all-FF sentinel rejection; handle-relative directory/final-file `NtCreateFile` opens; `OBJ_DONT_REPARSE` plus opened-handle type/reparse/identity checks; `NTSTATUS` + `IO_STATUS_BLOCK.Status` + `Information == FILE_OPENED` validation; hard-link rejection; cap+1 read bounded by `min(request.max_bytes(), MAX_SNAPSHOT_BYTES)`; exact captured-length and before/after metadata checks; shared snapshot digest contract. No new direct source defect was confirmed in this scoped pass.
- The Windows VHDX fixture tests both selected-mounted-root rejection and traversal across a real secondary-volume mount point. The latest workflow teardown classifies the mount query using exit code, stderr and output; rejects query errors/unknown output; checks detach; requires an authoritative successful not-mounted query before deleting the workspace/VHDX; and includes negative classifier cases. This was verified statically from the re-fetched workflow, not by a hosted Windows run.
- Exact-current-head Actions lookup for `532427d14a08a486234c5a3fcac1488df980f80d` returned no workflow runs; the combined commit status has no contexts. **No exact-head CI pass is claimed.** The earlier passing #52/#53 runs validate older heads only. A fresh run must verify PowerShell behavior, both VHDX tests, detach and post-detach absence on Windows, plus the Linux/macOS regression jobs and Contract Validation.
- Current PR #52 parent head is `4147eddd19641e8bfa5843db61f22fd6ef9eecfa`; comparing the live parent to #53 reports 56 ahead / 23 behind, diverged at merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. Against live `main`, comparison reports 182 ahead / 129 behind, also diverged. GitHub reports #53 non-mergeable. These aggregate counts are not a resolved-tree audit; a Git-enabled unique-commit and resolved-tree review is required before any history reconciliation.
- Remaining security gates: an independent Windows-native review and accepted support decision for user-mode `NtCreateFile` / `OBJ_DONT_REPARSE`; independent ABI/FFI, NTSTATUS/IOSB, and handle-ownership review; x86_64/NTFS-only evidence boundary; and acknowledgement that before/after metadata comparison is mutation detection, not an atomic filesystem snapshot. Formal review submissions and inline review threads remain absent.
- Disposition: keep PR #53 open/draft and the adapter test-only/fail-closed. Do not merge, close, rebase, force-update, delete branches, or enable Windows workspace capture until exact-head CI, ancestry/resolved-tree review, the Windows API support gate and independent approval are complete.


## PR #53 CI trigger and current-head gate reconciliation — 2026-12-09

- Rechecked exact current PR head `c0c63cb520e31f74f13d7d95acae005849d9b3e1`. Both `pull_request` and `push` workflow-run lookups return no runs for this SHA.
- Re-read `.github/workflows/rust-core-tests.yml` at the PR branch. Its `pull_request` trigger is path-filtered to `core/loco-core/**` and `.github/workflows/rust-core-tests.yml`; its `push` trigger is restricted to `main` and the same paths. The latest PR-head commit is a documentation-only review-record update, so it cannot independently trigger the workflow. No workflow-dispatch action is available through the connected GitHub capability. Do not manufacture a source change solely to force CI.
- The PR includes native source/workflow changes in its historical diff, but the current exact-head lookup is still empty; older source-head passes cannot be attributed to the latest docs-inclusive SHA. The required current-head CI gate therefore remains **blocked/unverified**, not passed or failed.
- Required next action: use a legitimate source/workflow change when one is warranted, or an authorized maintainer workflow dispatch / supported manual run against the exact PR head. Verify Windows VHDX fixture creation, both ignored mount-boundary tests, teardown classifier regressions, detach, successful post-detach absence query, workspace/VHDX/script deletion, plus Ubuntu/macOS jobs and Contract Validation.
- No code change was made to trigger CI. PR #53 remains open/draft/non-mergeable and the Windows adapter remains test-only/fail-closed.


## Exact-current-head CI and dependency ancestry refresh — PR #51/#52/#53 — 2026-12-09

### PR #53 current source/workflow and validation
- Re-fetched PR #53 at current documentation-inclusive head `2d5fdf7d44561523dbb806fec667ff0d48ef0e32`; it remains open/draft and GitHub reports `mergeable=false`. The current head's parent is `c0c63cb520e31f74f13d7d95acae005849d9b3e1`.
- The current Windows adapter source blob remains `8f2036c0ced772d4748ea3ab7869d301dd8364d5` (source head reviewed `cfab1eb3f90cc18cc2e63610e85121136d5eb705`); no new Rust source delta was introduced by the latest documentation-only successor. The workflow blob is `c2be67e7d5bfca73076071cfda4b4b96bbc875af`.
- Re-read the workflow and confirmed it provisions a secondary NTFS VHDX, runs the selected-mounted-root and real secondary-volume traversal tests on Windows, and uses a mount-state classifier that rejects nonzero exit codes, stderr and unknown output. It requires a successful post-detach `NotMounted` result before deleting the workspace, VHDX and DiskPart script; negative classifier fixtures cover query failure, unknown output and stderr. This is static review only; hosted Windows execution has not been evidenced on the current head.
- Exact-head workflow lookups for `pull_request`, `push` and `workflow_dispatch` returned no runs for `2d5fdf7...`; combined commit status returned zero contexts. **Exact-head CI remains BLOCKED / UNVERIFIED.** No pass or failure is inferred from older source-head runs.
- Trigger note: the workflow's `pull_request.paths` filter includes both `core/loco-core/**` and the workflow file, and those paths are part of this PR's overall diff. A documentation-only final commit is not, by itself, sufficient reason to conclude that a `pull_request` synchronize event cannot match the PR-level path filter. The authoritative current-head evidence here is simply that no run was returned. The `push` trigger remains restricted to `main`.

### Live parent ancestry and tree evidence
- PR #51 current head: `b9f203a8377d8842848edb5df855af40e6d273b7` (design/documentation-only; base `security/linux-root-handle-acquisition` at `03c07d372193a38c5e40d34bb00da791fb52897b`).
- PR #52 current head: `4147eddd19641e8bfa5843db61f22fd6ef9eecfa`; its stored base SHA remains `07d4ab0415061f93d0be32cac8d0aeda0c364313`, while the live PR #51 head has advanced to `b9f203a...`. GitHub compare from live #51 to #52 is **35 ahead / 2 behind**, merge base `07d4ab0415061f93d0be32cac8d0aeda0c364313`. The commit list includes the #52 two-parent merge commit `adede4ddca427c745161a12b2dea161ece9959c6`, whose second parent is that older base SHA. PR #52 is open/draft; GitHub currently reports mergeable=true, but the live-parent divergence still requires reconciliation.
- PR #53 current head: `2d5fdf7...`; its stored base SHA remains `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`, an ancestor within the older #52 history. GitHub compare from live #52 head `4147eddd...` to #53 is **56 ahead / 23 behind**, merge base `52cc705...`; GitHub reports PR #53 non-mergeable. The #53 branch therefore does not contain the later live #52 tip.
- Recursive Git tree reads completed for the three live heads (not truncated). Relevant current blobs: PR #52 Windows adapter `8d25d5e3d398f6f5179ed56a92f08df5a173e3b7`; PR #53 Windows adapter `8f2036c0ced772d4748ea3ab7869d301dd8364d5`; PR #53 workflow `c2be67e7d5bfca73076071cfda4b4b96bbc875af`. This establishes the current file/tree object identities but does not create or validate a hypothetical merged tree.
- A local Git clone was attempted for ordered-parent and merge-tree validation, but the environment could not resolve `github.com`. GitHub REST commit/compare/tree data is useful ancestry evidence, not a substitute for a Git-enabled checkout, `git merge-tree`/resolved-tree inspection, or build/test validation of the combined result.

### Disposition and next action
- No safe rebase, retarget, cherry-pick, merge, force update or branch deletion is authorized by this audit. Preserve all three PRs open/draft. Keep the Windows snapshot adapter test-only/fail-closed; do not enable workspace capture.
- Obtain an authorized exact-SHA Rust Core Tests and Contract Validation run for PR #53, with explicit Windows VHDX setup, both mount tests, classifier negatives, detach, post-detach absence and fixture-deletion results.
- Repeat the ancestry audit in a Git-enabled checkout and inspect the actual resolved trees for #52 against #51 and #53 against #52 before changing any base refs. Independent Windows-native ABI/FFI and `NtCreateFile` / `OBJ_DONT_REPARSE` contract review remain separate acceptance gates.


## Exact-current-head review refresh — PR #53 bounded Windows snapshot adapter — 2026-12-10

Reviewed current PR #53 head `10ee8ac8bb440b7ba1bf67af1d0419d7ec611904`. Current Rust source blob is `8f2036c0ced772d4748ea3ab7869d301dd8364d5` (1,380 lines); workflow blob is `c2be67e7d5bfca73076071cfda4b4b96bbc875af`. The current head's source and workflow are the same blobs previously inspected at source head `cfab1eb3f90cc18cc2e63610e85121136d5eb705`; the latest head is documentation-inclusive. This is a current-object verification and scoped review refresh, not a claim of new implementation changes.

### Source review result

- Windows target is explicitly x86_64-only, with compile-time size/alignment/offset assertions for the hand-declared x64 native structures and `FILE_ID_INFO`.
- Root and descendant admission use retained handles, handle-bound NTFS checks, component-relative `NtCreateFile` opens, `OBJ_DONT_REPARSE`, post-open metadata checks, 128-bit file IDs, and all-zero/all-0xFF file-ID sentinel rejection. No fallback to the legacy 64-bit file index is present in this source.
- The final-file path opens one validated component relative to the pinned parent handle, requests read-only access, shares only read access, validates the native function NTSTATUS and IOSB status/disposition, then checks regular-file type, reparse attributes, full file identity and link count.
- Capture rejects hard-linked files, enforces `min(request.max_bytes(), MAX_SNAPSHOT_BYTES)`, reads at most cap+1 bytes, rejects over-limit or short reads, compares the before/after handle metadata, builds the shared snapshot contract, and validates the captured payload.
- Tests cover regular/empty files, size limit, hard links, directories, rename/write sharing conflicts, stable/distinct file IDs, selected-mounted-root rejection and traversal across a real secondary NTFS volume mount point.
- No new direct source defect was confirmed in this scoped refresh. Before/after metadata comparison is best-effort mutation detection, not an atomic filesystem snapshot or proof against every memory-mapped/kernel/filter-driver mutation. Keep this limitation explicit.
- The preliminary `GetDriveTypeW` remains a path-based fixed-volume precheck; actual filesystem admission is bound to opened handles. The `NtCreateFile` / `OBJ_DONT_REPARSE` public support-scope caveat remains unresolved and requires independent Windows-native review.

### Workflow and exact-head validation

- The workflow statically includes the secondary NTFS VHDX fixture, selected-mounted-root and cross-volume traversal tests, a mount-state classifier that rejects nonzero exit/stderr/unknown output, detach validation, a successful post-detach `NotMounted` query, and guarded workspace/VHDX/script deletion with classifier negative cases.
- Exact current head `10ee8ac8...`: `pull_request`, `push` and `workflow_dispatch` run lookups returned no runs; combined commit status has zero contexts. **Exact-head CI is UNVERIFIED.** Prior CI on older heads is not attributed to this head.
- Formal review submissions: 0; inline review threads: 0; independent Windows-native approval: absent.

### Live parent ancestry and disposition

- Declared base SHA `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`: GitHub compare reports 59 ahead / 0 behind, with the declared base as merge base.
- Live parent PR #52 head is `4147eddd19641e8bfa5843db61f22fd6ef9eecfa`. Compare from that live parent to PR #53 is **59 ahead / 23 behind**, diverged at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. The current PR API reports mergeability as unknown; do not infer mergeable or non-mergeable from this response. A Git-enabled unique-commit, ordered-parent and resolved-tree audit is required before integration.
- PR #53 remains open/draft. No merge, close, rebase, force-update, base change or branch deletion occurred.

**Disposition:** scoped source/workflow review refreshed; no new direct defect confirmed. Exact-head CI, independent Windows-native review, explicit API support-scope acceptance, non-atomic snapshot limitation and live-parent resolved-tree reconciliation remain blockers. Keep the adapter test-only/fail-closed and do not enable Windows workspace capture.


### Post-review PR metadata verification — 2026-12-10

After the review-document commit, re-fetched PR #53 metadata. The live documentation-inclusive head is `13d9c9644cdfbfad568bd8e3877c6a66232841a7`; PR remains open/draft and GitHub now reports `mergeable=false`, `mergeable_state=dirty`. This is consistent with the 59-ahead / 23-behind divergence from the live PR #52 parent recorded above. Exact-head CI remains unverified; no merge or ancestry repair was attempted.


### Final PR metadata refresh — PR #53 — 2026-12-10

A subsequent GitHub PR metadata read returned `mergeable=null` and `mergeable_state=unknown` for current head `8f0483e5808b29708a9f457534b102fd987f6743` (the preceding post-write read had returned false/dirty while GitHub recalculated). Treat mergeability as **unknown**; the stable ancestry evidence remains 59 ahead / 23 behind the live PR #52 parent, diverged at the declared base. No integration action is appropriate until a Git-enabled resolved-tree audit and fresh validation are available.


### Latest observed PR metadata — 2026-12-10

The subsequent final verification read returned `mergeable=false` / `mergeable_state=dirty` for current head `20f59cc8e142c00536d29acd17b8ba3aec7acee8`. Earlier reads alternated between false/dirty and null/unknown while GitHub recalculated. Treat the PR as **not mergeable** until GitHub reports otherwise and, independently, the 59-ahead / 23-behind live-parent divergence has been reconciled in a Git-enabled resolved-tree audit.


### Exact-current-head scoped review refresh — PR #53 — 2026-12-10 (head 551d571f649219604da61959e5b44c9a45485251)

- Reviewed the current three-file PR patch, Windows snapshot adapter source, Rust Core Tests workflow and this security note. Code blob `8f2036c0ced772d4748ea3ab7869d301dd8364d5` is unchanged from the preceding source review; this refresh does not claim new implementation changes.
- Source controls re-confirmed: x86_64-only compile gate; x64 native ABI layout assertions; root/descendant handle-relative acquisition; NTFS admission queried against the retained root handle; 128-bit FILE_ID_INFO with all-zero/all-0xFF sentinel rejection; `OBJ_DONT_REPARSE`; NTSTATUS + IOSB completion/disposition validation; regular-file, reparse and hard-link rejection; request/global byte limits; cap+1 bounded read; exact-length and before/after metadata checks; shared snapshot contract validation.
- Workflow statically re-confirmed: secondary NTFS VHDX fixture setup; explicit selected-mounted-root and cross-volume traversal tests; mount-state classifier that rejects nonzero exit, stderr and unknown output; detach verification; successful post-detach not-mounted check; guarded workspace/VHDX/script deletion; negative classifier fixtures for query failure, unknown output and stderr.
- No new direct source/workflow defect was confirmed in this scoped static review. Before/after metadata comparison remains best-effort mutation detection, not an atomic filesystem snapshot.
- Exact-head `pull_request`, `push` and `workflow_dispatch` lookups returned no runs for `551d571f649219604da61959e5b44c9a45485251`. **Exact-head Rust Core Tests and Contract Validation remain UNVERIFIED**; no pass is inferred from earlier heads. Hosted Windows PowerShell, VHDX mount tests and cleanup remain unproven on this SHA.
- Live parent PR #52 head: `d77b48800b533928e0af8507341dcb25af907974`. Compare #52 -> #53: **63 ahead / 25 behind**, diverged at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. Compare against main: **189 ahead / 145 behind**, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. GitHub reports PR #53 non-mergeable. These compare counts are not a Git-enabled ordered-parent, unique-commit or resolved-tree audit.
- The user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` supported-contract and RootDirectory scope discrepancy remains unresolved. Empirical probes on named Windows builds do not establish a general supported API contract. No independent review submission or inline review thread is recorded; owner-authored review notes are not independent approval.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/53#issuecomment-7587135340

**Disposition:** keep PR #53 open/draft, test-only and fail-closed. Do not merge, rebase, retarget, force-update, close or delete the branch, and do not enable Windows capture. Remaining gates: authorized exact-head Rust/Contract CI including both Windows VHDX tests and cleanup; Git-enabled parent/resolved-tree audit; authoritative or explicitly accepted Windows API support scope; independent Windows-native security review.


## Current-head coding review refresh — PR #53 (2026-12-10)

Reviewed the live bounded Windows snapshot implementation and workflow from PR #53.

### Scope reviewed

- `core/loco-core/src/windows_root_handle.rs` (source blob `8f2036c0ced772d4748ea3ab7869d301dd8364d5`)
- `.github/workflows/rust-core-tests.yml` (workflow blob `c2be67e7d5bfca73076071cfda4b4b96bbc875af`)
- Existing PR #53 review/discussion state and parent/main comparison.

### Controls present in reviewed source

- Windows x86_64-only compile gate and local ABI layout assertions.
- Handle-bound NTFS-only filesystem admission and retained directory handles.
- Full 128-bit `FILE_ID_INFO` identity; all-zero and all-0xFF sentinel IDs are rejected.
- Handle-relative directory and final-file opens; `OBJ_DONT_REPARSE` plus post-open checks.
- NTSTATUS, IOSB status and `FILE_OPENED` disposition validation.
- Regular-file, reparse-point and hard-link rejection.
- Request/global bounded cap+1 reads, exact length checks and snapshot payload validation.
- Before/after metadata comparison. This detects some mutations but is not an atomic filesystem snapshot guarantee.

### Workflow review

The Windows job creates a real secondary NTFS VHDX, executes selected-mounted-root and cross-volume mount tests, uses a fail-closed mount-state classifier, verifies detach and authoritative post-detach absence, then removes the workspace/VHDX/script. Negative classifier cases include command failure, unrecognized output and stderr. This is static review only; no execution on the current PR head is proven.

### Validation and integration state

- PR #53 current source head: `1fdc3c26925e151b8ed7b8d3aa827b2a1ddad0cd`; current source/workflow blobs listed above.
- Exact-head workflow lookup returned no Rust Core Tests or Contract Validation runs; combined commit status has no contexts. **Exact-head CI unverified**.
- Parent compare (PR #52 branch -> PR #53): 64 ahead / 25 behind, diverged at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. Main compare: 190 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. A Git-enabled ordered-parent/unique-commit/resolved-tree audit remains necessary.
- Formal review submissions: 0; inline threads: 0. Independent Windows-native ABI/FFI review is absent.
- Public support scope for user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` remains an acceptance gate. Empirical CI behavior does not establish a universal supported contract.

### Findings and disposition

No new direct source defect was confirmed in this bounded static review. Keep PR #53 open/draft and Windows snapshot capture disabled until exact-head CI, ancestry reconciliation, accepted Windows API support scope and independent Windows-native review pass. Do not merge, rebase, close or delete the branch based on this review.


## Exact-current-head review refresh — PR #53 bounded Windows snapshot — 2026-12-10

- Re-fetched PR #53 at docs-inclusive head `7d8cd90f045dc744c7b5692a3aa48d524df56ced`. The reviewed Windows source blob is `8f2036c0ced772d4748ea3ab7869d301dd8364d5`; the workflow blob is `c2be67e7d5bfca73076071cfda4b4b96bbc875af`. Source blob matches the PR-described code head `cfab1eb3f90cc18cc2e63610e85121136d5eb705`; the 15 commits after that code head change the workflow and review documentation, not the Rust source.
- Re-read the complete Windows source and relevant tests. Confirmed x86_64-only compile gate and ABI assertions; handle-bound NTFS root admission; full 128-bit `FILE_ID_INFO` with all-zero/all-`0xFF` sentinel rejection; one-component `NtCreateFile` opens with retained parent handles; `OBJ_DONT_REPARSE` plus post-open checks; NTSTATUS + IOSB status + `FILE_OPENED` disposition validation; final regular-file/reparse/hard-link checks; read-only sharing; request/global cap+1 read; exact byte-length check; before/after file identity/metadata equality; and shared snapshot digest construction.
- Re-reviewed the workflow delta from prior workflow blob `784645307ac77a95f4692e0c501280881f5bf81e` to current `c2be67e7d5bfca73076071cfda4b4b96bbc875af`. The current PowerShell helper uses `ProcessStartInfo.ArgumentList`, drains stdout/stderr asynchronously, and classifies mount state fail-closed: nonzero exit, stderr, or unknown output throws; only a recognized volume GUID is Mounted and blank successful output is NotMounted. Negative fixtures cover command failure, unknown output and stderr. Cleanup checks mount state before and after `mountvol /D`, and refuses workspace/VHDX/script deletion until post-detach NotMounted proof; deletion is verified.
- No new direct source/workflow defect was confirmed in this static review. The cleanup logic is not runtime-proven on this head because exact-head CI is absent. Before/after metadata equality remains best-effort mutation detection, not an atomic filesystem snapshot guarantee.
- Exact-head `pull_request`, `push`, and `workflow_dispatch` lookups for source head `cfab1eb...` and docs-inclusive head `7d8cd90...` returned no runs; combined status has no contexts. **Exact-head Rust Core Tests and Contract Validation remain UNVERIFIED.** Do not reuse prior green CI from older heads.
- Live PR #52 parent head is `ea2ec213ddf9e6a1f4456fe496d3aa20b461527a`; compare #52 -> #53 is **65 ahead / 26 behind**, diverged at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. Compare to main is 191 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. PR #53 reports mergeable=false. REST counts are not a Git-enabled ordered-parent/resolved-tree audit.
- Formal review submissions: 0; inline review threads: 0. Independent Windows-native ABI/FFI/security review is absent. The `NtCreateFile`/`OBJ_DONT_REPARSE` supported-contract discrepancy remains unresolved; CI probes cannot establish universal API support.

**Disposition:** current source/workflow review complete at the recorded blobs; no direct defect confirmed in this static pass. Validation and security acceptance remain blocked. Keep PR #53 open/draft and Windows workspace capture disabled until exact-head Rust/Contract CI (including Windows VHDX setup, selected-mounted-root and cross-volume tests, teardown), accepted Windows API support scope, independent native review, and Git-enabled parent/resolved-tree reconciliation are complete. No merge, rebase, retarget, force-update, close or branch deletion.


## Windows VHDX teardown classifier correction — 2026-12-10

- Reproduced the exact prior hosted Windows teardown outcome from PR #54 run [#48561026625](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48561026625): DiskPart detach succeeded, `mountvol /D` succeeded, and post-detach `mountvol /L` returned exit 1 with stdout `The file or directory is not a reparse point.` and empty stderr.
- Updated the owning workflow on `security/windows-bounded-file-snapshot` in commit `f0326db79e1c7edd17e07f87784f293b97529da0`. The classifier accepts only this exact trimmed output with exit 1 and empty stderr as the observed detached/not-a-reparse-point state. It still accepts a successful empty response, and recognizes a volume GUID as mounted only with exit 0.
- Added positive fixture for the exact observed detached response and negative fixtures for generic query failure, access denied, stderr, unknown text and contradictory mounted output with nonzero exit. Cleanup continues to preserve the fixture unless post-detach state is positively classified as not mounted.
- This is a narrow compatibility response observed on the hosted Windows runner, not a general interpretation of nonzero exit codes. Localized/unknown output remains fail-closed. Exact-head CI is pending; no runtime pass is claimed.
- PR #53 remains draft/open/non-mergeable. The Windows native API support-contract, independent Windows-native review and Git-enabled ancestry/resolved-tree audit remain blockers. PR #54 must be revalidated against this updated base workflow before its previous teardown failure can be considered resolved.


## Exact-current-head review refresh — PR #53 Windows bounded snapshot — 2026-12-10

- Re-fetched PR #53 at exact docs-inclusive head `e9fbbf167839d7aea823a5c012b81967e3886624`. Reviewed all three changed paths: `.github/workflows/rust-core-tests.yml`, `core/loco-core/src/windows_root_handle.rs`, and this security document. Current source blob is `8f2036c0ced772d4748ea3ab7869d301dd8364d5` (1,380 lines); workflow blob is the current PR patch's fail-closed VHDX teardown classifier.
- Confirmed source contains the Windows x86_64-only compile gate; size/alignment/offset assertions for `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, `FILE_ID_INFO`, and supporting metadata layouts; and strict `NtCreateFile` completion validation requiring function NTSTATUS success, IOSB status success, and `FILE_OPENED` disposition. Rejected non-null native handles are transferred to owned handles before validation so drop closes them.
- Confirmed retained volume/workspace directory handles, handle-relative component traversal, handle-bound NTFS admission, 128-bit `FILE_ID_INFO` with all-zero/all-0xFF sentinel rejection, final-file regular/reparse/hard-link checks, read-only final-file sharing, request/global size cap, cap+1 bounded read, exact-length check, before/after identity/metadata equality, and shared snapshot-contract/digest construction.
- Test source includes regular/empty-file capture, over-limit/hard-link/directory rejection, file rename/write sharing-conflict checks, stable/distinct file-ID checks, selected-mounted-root rejection, and traversal across a real secondary NTFS volume mount point. No direct new source defect was confirmed in this scoped static review.
- Limitation remains explicit: before/after metadata equality is best-effort mutation detection, not an atomic filesystem snapshot or proof against every memory-mapped, kernel, or filter-driver mutation. `GetDriveTypeW` remains a path-based fixed-volume precheck before handle acquisition; filesystem admission itself is queried from the retained root handle. Public support scope for user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` remains unresolved and requires independent Windows-native review.
- Workflow statically classifies mounted/absent states using exit code, stdout and stderr; accepts the exact observed detached response only when exit 1 and stderr is empty; rejects generic failure, access denied, stderr, unknown output and contradictory mounted output; and preserves artifacts until post-detach absence is positively classified. This is static inspection only.
- Exact-current-head workflow lookup for `e9fbbf167839d7aea823a5c012b81967e3886624` returned **zero runs**. Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**; no historical run is transferred to this head.
- Live parent PR #52 head is `af16ec7cba3d78eec0e9b41fb8725854dd52221b`. Compare from `security/windows-native-root-prototype` to `security/windows-bounded-file-snapshot` is **68 ahead / 29 behind**, diverged at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation is required; no rebase/merge/cherry-pick is attempted.
- Formal review submissions: **0**; inline review threads: **0**; independent Windows-native ABI/FFI approval absent. PR #53 remains open/draft/non-mergeable; keep Windows snapshot capture disabled pending exact-head platform/contract CI, resolved-tree ancestry, accepted native API support policy and independent review.


## Current-head scoped review refresh — PR #53 bounded Windows snapshot adapter — 2026-12-15

- Re-fetched PR #53 at current head `5da9c9191cf139cf1125faba151e0ef66f199a1d`. Source blob remains `8f2036c0ced772d4748ea3ab7869d301dd8364d5`; workflow blob is `df2785a8418d7cd76a2091d9d842309339701f4c`. Compared with prior reviewed head `e9fbbf167839d7aea823a5c012b81967e3886624`, the only commit changes this documentation file (+13 lines); both the Rust source and workflow are unchanged. The current workflow already contains the separate real cross-volume mount-point test invocation.
- Re-reviewed the source: Windows x86_64-only compile gate; compile-time ABI size/alignment/offset assertions for native structures; strict `NtCreateFile` function-status + IOSB-status + `FILE_OPENED` disposition validation; immediate ownership of any returned handle before validation; handle-bound NTFS admission; pinned one-component traversal; post-open reparse/volume checks; 128-bit `FILE_ID_INFO` with zero/all-ones sentinel rejection; regular-file, link-count and metadata checks; read-only sharing that denies concurrent write/delete opens; request/global 10 MiB cap+1 read; exact byte-length check; before/after metadata equality; and shared digest/contract construction.
- Re-reviewed tests: ordinary and empty file capture; oversize and hard-link rejection; directory rejection; rename/write sharing-conflict behavior; stable/distinct file IDs; selected mounted-folder-root rejection; and traversal across a real secondary NTFS mount point. The workflow provisions a real secondary NTFS VHDX, invokes both ignored mount-point tests, and uses a fail-closed teardown classifier that preserves the fixture on unknown/error responses.
- No new direct source defect was confirmed in this scoped static pass. Important limits remain: metadata equality is best-effort, not atomic snapshot proof; support is x86_64 Windows + NTFS only; `GetDriveTypeW` is a path-based fixed-volume precheck while actual filesystem admission is handle-bound; and `NtCreateFile`/`OBJ_DONT_REPARSE` behavior still needs independent Windows SDK/runtime validation.
- The adapter still constructs a legacy free-form `file_identity` string and uses the generic `CapturedWorkspaceSnapshot`/contract. It is not integrated with the typed snapshot identity v2 namespace/provenance and approval-binding gates (#204); that integration must occur in the final resolved tree before this can participate in authorization-grade approval.
- Exact-head `pull_request`, `push` and combined-status lookups for `5da9c91...` returned no runs/contexts. **Exact-head Rust Core Tests and Contract Validation are UNVERIFIED.** Historical CI from older source/document heads is not transferred to this SHA.
- Live PR #52 head is `af16ec7cba3d78eec0e9b41fb8725854dd52221b`; current compare is **69 ahead / 29 behind**, diverged at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. PR #53 is open/draft/non-mergeable. Formal review submissions and inline review threads are empty; independent Windows-native ABI/FFI/security approval is absent.

**Disposition:** Static source/workflow review complete; no new direct defect confirmed. PR #53 is not merge-ready: exact-head Windows/contract CI, accepted native API support scope, typed snapshot identity/provenance integration, Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation and independent Windows-native review remain required. Keep Windows snapshot capture disabled.
