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

The implementation intentionally exposes no file read, snapshot construction, patch, write, process, or authorization operation.

## Important compatibility and security caveats

1. The initial root is opened directly by a volume GUID root path. The selected workspace path is not passed to `CreateFileW`; it is decomposed and traversed from the retained volume-root handle.
2. The relative-open implementation uses native `NtCreateFile` and a manually declared minimal FFI surface. Its structure layout, calling convention, access mask, and handle ownership must be reviewed for every supported Windows target.
3. Microsoft documentation describes `RootDirectory` relative resolution and `OBJ_DONT_REPARSE`, but the user-mode `NtCreateFile` page has narrower wording for object attributes. The prototype therefore treats every non-success status as a hard failure and also checks returned-handle metadata. Handle identity is read from the stable BY_HANDLE_FILE_INFORMATION structure rather than nightly-only Rust MetadataExt identity accessors. A Windows CI pass is measured compatibility evidence for that runner, not a universal contract across Windows versions, filesystems, or filter drivers.
4. The prototype allows ordinary sharing on the fixed volume-root handle, but denies delete sharing on traversed workspace directory handles. This is intentionally conservative and can cause sharing violations or compatibility issues. Those outcomes are errors, not reasons to fall back.
5. Only local fixed volumes are admitted. Network, removable, and non-NTFS behavior is not claimed.
6. The prototype has not yet opened a final regular file, enforced byte limits, hashed captured bytes, or compared file metadata before/after a read.

## Validation required

The PR CI must compile and run the Windows-only tests on `windows-latest`, as well as retain the existing Linux/macOS test matrix. Before this module can be used for snapshots, follow-up work must add:

- A documented NTSTATUS-to-error mapping and native FFI review.
- Adversarial tests for volume mount-point configurations distinct from directory junctions, component replacement under concurrent pressure, and share violations across supported NTFS configurations.
- Final-file opening with explicit non-directory semantics and opened-handle type/reparse checks.
- Bounded reads and identity/digest construction using the shared snapshot contract.
- A documented supported Windows version and filesystem matrix.

No path-based fallback is permitted. If a required operation or guarantee is unavailable, the Windows adapter must remain unavailable.


## Coding review follow-up — 2026-12-04 (PR #52)

Reviewed PR #52 exact head 52cc705ed21a65d039c96ddfda3e3f01cf75f6bc, including core/loco-core/src/windows_root_handle.rs, the target-specific dependency/module changes, and this prototype note. The implementation uses a retained volume-GUID root handle and one-component NtCreateFile opens relative to retained parent handles. Descendant directory handles omit FILE_SHARE_DELETE; the test attempts workspace and child-directory rename while those handles remain open. Reparse rejection combines OBJ_DONT_REPARSE with post-open handle attribute inspection. Microsoft's OBJECT_ATTRIBUTES reference documents OBJ_DONT_REPARSE as failing when name parsing encounters a reparse point; the relative RootDirectory semantics are also documented. This supports the intended flag semantics, but does not replace runtime compatibility testing or independent FFI review.

**Acceptance finding — volume type is checked, filesystem type is not.** WindowsWorkspaceRoot::open accepts DRIVE_FIXED from GetDriveTypeW, but that API classifies drive type (fixed/removable/remote/etc.), not filesystem type. The implementation does not query the filesystem name from the opened volume. As a result, a fixed ReFS or other non-NTFS volume can pass the current admission check even though this prototype explicitly says non-NTFS behavior is not claimed. Enforce an explicit supported filesystem allowlist from the opened volume and fail closed on unvalidated types, or validate and document each filesystem's reparse, sharing, and identity semantics before admitting it.

**Test-coverage findings:**

1. The tests create and reject an NTFS directory junction (IO_REPARSE_TAG_MOUNT_POINT), but do not create a true volume mount-point/mounted-folder crossing to a second volume. The design gate calls for rejecting volume mount-point crossings; add a Windows test that attempts that configuration and proves it fails closed (or explicitly records why the CI environment cannot provide it).
2. The rename/share tests assert only that std::fs::rename(...).is_err(). An unrelated permission or environment failure would also satisfy those assertions. Assert the expected sharing-violation/access-denied result and verify the original entry/identity remains unchanged, so the test proves the no-delete-share contract rather than merely observing any failure.
3. The directory-symlink test returns normally when symlink creation is unavailable, which reports a passing test rather than an explicit skip. Emit a clear skip reason or use a CI capability gate and record whether the case actually executed. The separate junction test is useful coverage but does not make the symlink test's result observable.

**Native ABI gate remains open:** the repr(C) declarations for UNICODE_STRING, OBJECT_ATTRIBUTES, IO_STATUS_BLOCK, and the extern system NtCreateFile declaration are consistent with the documented field/parameter shapes at static review. Still require explicit size/alignment assertions and compile/runtime validation for every supported Windows architecture (at minimum x64; include x86/ARM64 only if claimed), exact NTSTATUS/IoStatusBlock error handling, and an independent Windows-native review. Do not infer universal behavior from one windows-latest run.

**Exact-head validation:** Rust Core Tests run #45169188911 passed on Ubuntu, macOS, and Windows; Contract Validation run #45169189020 passed. The Windows-only tests execute on the Windows runner; the other platform jobs do not exercise Windows APIs. No PR reviews, inline threads, or prior discussion comments were present at review time. PR #52 remains draft/open and is not accepted for merge. No production adapter, file-read, write, approval, or execution path is introduced by this PR.


## Review and dependency refresh — 2026-12-05

PR #52's branch has been reconciled with the latest PR #51 design gate using merge commit `adede4ddca427c745161a12b2dea161ece9959c6`. The branch is now 17 commits ahead / 0 behind `security/windows-root-handle-proof`; the latest gate explicitly requires handle-bound NTFS-only admission and rejects a selected workspace that is itself a mounted-folder root.

The existing implementation findings remain open and are not fixed by this parent reconciliation:

1. `GetDriveTypeW == DRIVE_FIXED` checks drive type, not filesystem type. The prototype still needs a handle-bound `GetVolumeInformationByHandleW` query and explicit NTFS-only allowlist, applied to root and descendant handles.
2. The suite still lacks a true second-volume mounted-folder test, including the case where the selected workspace root is itself the mount-point root. A directory junction test is not equivalent.
3. Rename tests still accept any `rename(...).is_err()` result; assert the expected sharing/access error and verify original entry/identity remains unchanged.
4. The symlink test still returns normally when link creation is unavailable; make the skip explicit in CI output or require the capability on the dedicated runner.
5. Manual FFI layout, NTSTATUS/IO_STATUS_BLOCK handling, and independent native review remain acceptance gates.

The previous Rust Core Tests run #45169188911 and Contract Validation #45169189020 validate the pre-reconciliation code head only. Exact-head validation is required after any implementation changes. PR #52 remains draft/open and is not accepted for merge.


## Implementation follow-up — handle-bound NTFS and selected mounted-root rejection (2026-12-05)

The PR #52 prototype now implements several of the previously recorded review requirements:

1. **Handle-bound filesystem allowlist:** `checked_directory_identity` queries `GetVolumeInformationByHandleW` using the opened root/descendant handle itself. The initial allowlist is exactly NTFS, compared case-insensitively. Query failure, empty/unterminated/invalid UTF-16 output, or any other filesystem returns an error. Path-based `GetVolumeInformationW` is not used as proof.
2. **Filesystem policy unit tests:** NTFS case variants are accepted; ReFS, FAT32, exFAT, empty names, and unterminated names fail closed.
3. **Selected mounted-folder root test:** added ignored Windows test `rejects_selected_workspace_that_is_itself_a_volume_mount_point_root`. It derives the containing volume from the parent workspace path, preserves the `mounted` component, and requires handle-relative acquisition to fail with reparse rejection or volume-identity change. This avoids resolving directly to the secondary volume root and omitting the mount-point boundary.
4. **Dedicated VHDX fixture:** Windows CI creates and formats a secondary NTFS VHDX, mounts it at `LOCO_WINDOWS_MOUNT_WORKSPACE/mounted`, runs the ignored selected-root test, then detaches the volume in an `always()` cleanup step.
5. **Rename assertions:** workspace and child rename attempts now require `PermissionDenied` plus Windows error 5 (access denied) or 32 (sharing violation), verify the original entries remain, and re-open the same identity.
6. **Symlink skip visibility:** if the runner cannot create a directory symlink, the test emits an explicit `SKIP:` reason in the Windows test log instead of silently returning.

Implementation commits:
- `2720acee38f5a3b3aa7d6165a2cda1d07f1d126e` — handle-bound NTFS check, selected-mounted-root test, rename assertions, and explicit symlink skip.
- `b06f980830aef9505eeb3b253a70991423c6837d` — borrow the test result in the assertion.
- `0b83bfb3a5eb4a6ddc18efc22e63cfca5bad0051` — Windows VHDX fixture, test invocation and cleanup workflow.

Exact-head Rust Core Tests and Contract Validation must pass before these changes are accepted. The previous #45169188911/#45169189020 and #47471702603/#47471702636 runs predate this implementation and do not validate it. The prototype remains test/design-only: it still does not read files or build WorkspaceSnapshot payloads. Independent native FFI/security review remains required.


## Coding review refresh — 2026-12-05 (PR #52 current exact head)

- Current PR #52 head observed during review: `018c877f2ec74ab87ba29d3adaf9fd5c20a933fa`; PR remains draft/open. The previous review note's `d9ddff...` SHA is no longer current and must not be used as the validation target.
- Re-reviewed the current implementation and workflow diff. Handle-bound `GetVolumeInformationByHandleW` is applied to opened root/descendant directory handles; NTFS is the only admitted filesystem; malformed/query-failure/unsupported names fail closed. The selected-mounted-folder-root test is explicitly invoked by the Windows workflow against a secondary NTFS VHDX fixture. Rename checks assert expected Windows error classes and unchanged entries/identity; symlink inability is logged as an explicit skip.
- Exact-head Rust Core Tests run `47473956225` and Contract Validation run `47473956178` were in progress at the review poll. Ubuntu completed successfully; macOS and Windows jobs were still running, with Windows preparing the VHDX fixture. Contract validation had completed schema/TypeScript stages and was executing Rust tests. Do not mark CI passed until both workflows conclude successfully and the Windows mount fixture cleanup step succeeds.
- No formal GitHub review submissions or inline review threads were present. This source review is not independent Windows SDK/FFI approval.
- Remaining acceptance gates: final exact-head CI, successful real secondary-volume selected-root test and detach/cleanup, independent native FFI/NTSTATUS review, and full branch ancestry review. Keep PR #52 draft/open; no merge, close, or branch deletion is authorized by this review.


## CI failure triage — selected mounted-folder root test compile fix (2026-12-05)

- The exact-head Rust Core Tests run `47472080134` passed Ubuntu and macOS but failed the Windows compile step. Windows job `145522829898` reported E0277 at the selected-mounted-folder assertion: formatting `Result<WindowsDirectoryHandle, WindowsRootError>` with `{:?}` required `WindowsDirectoryHandle: Debug`. The VHDX fixture preparation and detach cleanup succeeded; the selected-root test did not execute because the test target failed to compile.
- Added `#[derive(Debug)]` to `WindowsDirectoryHandle`; its owned `File` member implements `Debug`. This is a test diagnostic/trait-bound correction and does not alter root acquisition, NTFS admission, handle-relative opens, share modes, or authorization behavior.
- Source fix commit `018c877f2ec74ab87ba29d3adaf9fd5c20a933fa`. PR #52 subsequently advanced to exact head `d78454a8e479ab7f495e4499fa519035d45ea652`; Rust Core Tests `47474043379` and Contract Validation `47474043443` were running at the latest poll. Treat the earlier failed run as superseded only after these exact-head workflows pass and Windows selected-root test plus VHDX detach complete successfully.
- PR #52 remains draft/open; independent Windows SDK/FFI review and full branch ancestry review remain open gates.


## Coding review follow-up — Windows rename assertion CI correction (2026-12-05)

- On implementation head `018c877f2ec74ab87ba29d3adaf9fd5c20a933fa`, Contract Validation run `47473956178` passed. Rust Core Tests run `47473956225` failed only on Windows in `retained_directory_handle_blocks_workspace_rename`: the filesystem operation returned Rust `ErrorKind::Uncategorized`, so the test's `PermissionDenied` kind assertion failed. Ubuntu and macOS jobs passed (94 passed / 1 failed / 1 ignored on Windows). The Windows VHDX fixture setup and detach cleanup both succeeded; the dedicated selected-mounted-root test did not run because the earlier unit-test command failed.
- Corrected the two workspace/child rename assertions in `core/loco-core/src/windows_root_handle.rs`: removed the overly strict Rust `ErrorKind::PermissionDenied` requirement and retained the direct raw Win32 code check for `ERROR_ACCESS_DENIED` (5) or `ERROR_SHARING_VIOLATION` (32). The checks that original entries remain, moved paths are absent, and handle-relative identity is unchanged are retained.
- Correction commit: `3f265551279bb752bc0d3abd946b1d412f438cc8`.
- Exact correction-head workflows: Contract Validation `47474085407` was in progress and Rust Core Tests `47474085799` was pending at the time of this documentation update. No pass claim is made until both conclude successfully and the Windows VHDX test/cleanup steps are inspected.
- PR #52 remains draft/open. This change corrects the test's platform-specific error-kind assumption; it does not relax the runtime security behavior. Independent Windows SDK/FFI review and full branch ancestry review remain open.



## Exact-head coding review and CI reconciliation — 2026-12-05

Reviewed PR #52's five-file change at exact head `a011062146f225b095d70f371c58d6fb30e47db4` (base branch `security/windows-root-handle-proof`, base head `07d4ab0415061f93d0be32cac8d0aeda0c364313`). This corrects the stale head references in earlier review notes.

### Current implementation and executed evidence

- Root and descendant directory handles are checked with `GetVolumeInformationByHandleW`; the current allowlist is NTFS only, and query/format/unsupported-filesystem failures deny.
- Component-wise opens use `NtCreateFile` with a retained parent handle in `OBJECT_ATTRIBUTES.RootDirectory`, `OBJ_DONT_REPARSE`, and post-open reparse/identity checks.
- Windows CI prepares a secondary NTFS VHDX, runs `rejects_selected_workspace_that_is_itself_a_volume_mount_point_root`, and detaches/cleans the fixture.
- Rename assertions verify Win32 access-denied/sharing-violation codes and preserve the original entry/identity. Symlink creation failure is made visible as an explicit skip.
- Exact-head Rust Core Tests [#47474130173](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474130173): Ubuntu, Windows and macOS jobs all passed. The Windows job executed the VHDX setup, selected-mounted-root test and detach/cleanup successfully; fixture-only steps were correctly skipped on non-Windows runners.
- Exact-head Contract Validation [#47474130265](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474130265): passed.
- GitGuardian check [#145529443212](https://github.com/Veeresh-11/Loco-Agent/runs/145529443212): successful; no secrets reported in the 28 scanned commits.
- A scoped author-side code review was posted on PR #52 (review #6201097643); exact-head validation reconciliation was posted as comment #7433415747. There are still no independent review submissions or inline review threads.

### Residual findings / acceptance gates

1. **High assurance gate — native FFI/ABI:** `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, the `NtCreateFile` signature and handle ownership/close semantics are hand-written. Require explicit size/alignment assertions for every claimed architecture and independent Windows-native ABI/FFI review.
2. **Medium — `IO_STATUS_BLOCK` semantics:** the code consumes the returned NTSTATUS but does not validate the populated `IO_STATUS_BLOCK.Status` / `Information` fields. Document the authoritative status contract or validate expected IOSB state, with failure-closed tests.
3. **Completeness boundary:** this remains a root/directory-handle prototype, not a `WorkspaceSnapshotAdapter`. There is no final regular-file open, bounded file read, content hash, before/after metadata comparison, or snapshot construction. Do not enable Windows workspace capture until those gates are implemented and tested.
4. **Support boundary:** evidence is limited to the tested hosted Windows runner and NTFS VHDX fixture; it does not imply support for ReFS, FAT/exFAT, network/removable volumes, other Windows releases or other CPU architectures.
5. **Independent approval:** the scoped review is author-side and does not satisfy independent security review.

### Disposition

Earlier implementation findings about handle-bound NTFS admission, selected mounted-folder-root coverage, rename assertion specificity and explicit symlink skip visibility are implemented and pass exact-head CI. Keep PR #52 draft/open pending independent Windows-native FFI/security review and subsequent final-file snapshot implementation. No merge, close, branch deletion, or privileged capability promotion.


## Current-head review refresh — PR #52 Windows root-handle prototype (2026-12-05)

- Re-fetched PR #52 and the live branch. Current PR head is documentation-only commit `e00dcde4605837d44be0ef7ea7a904792aac9b30`; current source blob for `core/loco-core/src/windows_root_handle.rs` is unchanged from the previously reviewed source tree. Comparing prior reviewed head `a011062146f225b095d70f371c58d6fb30e47db4` to current head shows exactly one changed file: this security note (29 insertions, 0 deletions). No new source-code delta was introduced.
- Exact-head Rust Core Tests run [#47489414759](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47489414759) completed successfully. Jobs: Ubuntu, Windows and macOS all passed. Inspected the Windows job steps: secondary NTFS VHDX fixture preparation, core unit tests, selected-mounted-folder-root rejection test, and detach/cleanup all completed successfully.
- Exact-head Contract Validation run [#47489414752](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47489414752) completed successfully; its validation job passed.
- Current live base comparison against `security/windows-root-handle-proof` is 29 ahead / 0 behind, merge base `07d4ab0415061f93d0be32cac8d0aeda0c364313`; GitHub reports PR mergeable=true. This does not substitute for independent security approval or release acceptance.
- Existing source findings remain: the manually declared Windows native FFI/ABI (`UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, `NtCreateFile`, handle ownership) still requires independent Windows SDK/FFI review and explicit layout/NTSTATUS/IOSB contract verification. The module remains a root/directory-handle prototype, not a file snapshot adapter; do not enable Windows workspace capture from this PR alone. Tested support evidence is limited to the hosted Windows runner and NTFS VHDX fixture.
- Formal review history contains only an author-side COMMENTED review; no independent approval was found. PR #52 remains draft/open. No merge, close, branch deletion or privileged capability promotion was performed.



## Current exact-head coding review — PR #52 — 2026-12-07

- Re-fetched PR #52 at head `63f999c9143a9b4b817415a49ce67bec3554081e`; the Windows root implementation source blob is `8d25d5e3d398f6f5179ed56a92f08df5a173e3b7`. Reviewed all 818 lines of `windows_root_handle.rs`, the five-file PR diff, the Rust Core Tests workflow, the PR body, and current review/comment history.
- Confirmed handle-bound NTFS-only admission is performed through `GetVolumeInformationByHandleW` on the opened root and descendant directory handles; unsupported/query/invalid-name cases fail closed. Relative opens remain one-component `NtCreateFile` operations against retained `RootDirectory` handles, with `OBJ_DONT_REPARSE`, post-open reparse/type checks, volume identity checks, and descendant handles opened without delete sharing.
- Revalidated the selected-mounted-folder-root fixture path. Exact-head Rust Core Tests [#47553492167](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47553492167) passed Ubuntu, macOS and Windows. The Windows job successfully prepared the secondary NTFS VHDX, ran core tests, ran `rejects_selected_workspace_that_is_itself_a_volume_mount_point_root`, and detached/cleaned the fixture. Exact-head Contract Validation [#47553492231](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47553492231) passed schema, TypeScript digest and Rust tests.
- No new direct memory-safety defect was proven by this scoped source review. The existing root/directory-handle security boundary is still only a prototype; no final file read or snapshot adapter is provided.

### Remaining findings / acceptance gates

1. **High assurance — ABI assertions and architecture scope are absent from this PR's tree.** `UnicodeString`, `ObjectAttributes`, `IoStatusValue`, and `IoStatusBlock` are hand-written `repr(C)` declarations passed to native Windows APIs. The current file has no compile-time size/alignment/offset assertions and no architecture gate. A separate x64 ABI probe/branch is not inherited by this PR merely because it exists elsewhere. Pin the supported architecture (currently evidence supports x64 only) in this branch's own build boundary and add assertions or integrate the independently reviewed SDK-backed definitions before accepting the FFI.
2. **Medium — IO_STATUS_BLOCK output is ignored.** `NtCreateFile` fills `io_status`, but the code only branches on the function's returned NTSTATUS and then inspects the returned handle. No validation or documented justification exists for ignoring `IoStatusBlock.Status` and `Information`. Define the expected result for `FILE_OPEN` (including the information value), check the IOSB status/result consistently with the returned NTSTATUS, and add fail-closed tests for inconsistent/unexpected results where they can be injected or isolated behind a wrapper. Do not overstate this as a demonstrated exploit; it is an unresolved native-contract verification gate.
3. **High assurance — independent native review remains absent.** Current GitHub review history contains only the author-associated COMMENT review; no independent approval or inline review threads exist. Obtain independent review of structure layouts, calling convention/signature, NTSTATUS/IOSB semantics, and `OwnedHandle` conversion/close ownership on the explicitly supported Windows x64 target.
4. **Scope boundary — no snapshot capability.** This module only acquires a trusted volume root and directory handles. It does not open/read final files, enforce byte bounds, hash content, compare before/after file metadata, or construct `WorkspaceSnapshotAdapter` payloads. Keep Windows capture unavailable until downstream PRs implement and independently validate those controls.
5. **Evidence boundary.** Exact-head CI demonstrates the repository's hosted Windows runner and the secondary NTFS VHDX fixture, alongside Ubuntu/macOS compilation/tests. It does not establish support for other Windows versions, ARM64/x86, ReFS/FAT/exFAT, network/removable volumes, or arbitrary filesystem filter drivers.

### Disposition

**Scoped review complete; security acceptance blocked.** Keep PR #52 open/draft. Do not merge or promote the prototype into a security-sensitive capture path until the architecture/ABI and IOSB gates are resolved, independent Windows-native review is recorded, and the downstream final-file snapshot adapter is accepted. No code was changed in this review pass.


## Current-head execution review — PR #52 — 2026-12-07 refresh

Reviewed current PR head `e211123ac9ec4146f2288a502393a7d0f6aeb36a` and its five changed paths: Windows Rust root-handle prototype, module registration, target-specific dependency, native CI VHDX fixture, and this security note.

### Confirmed current behavior
- Filesystem admission uses `GetVolumeInformationByHandleW` against the opened root/descendant handles and allows NTFS only; invalid/query-error/unsupported results fail closed.
- Traversal opens one component at a time with `NtCreateFile` relative to retained parent handles, requests `OBJ_DONT_REPARSE`, then checks the opened handle for directory/reparse/volume identity. Descendant directory handles deny delete sharing.
- Windows CI creates a secondary NTFS VHDX, invokes `rejects_selected_workspace_that_is_itself_a_volume_mount_point_root`, and detaches/cleans the fixture.

### Exact-head CI
- Contract Validation [#47815763006](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47815763006): passed.
- Rust Core Tests [#47815763306](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47815763306): overall failure because macOS was cancelled; Ubuntu and Windows succeeded. The Windows job completed VHDX setup, core tests, selected-mounted-root rejection and detach/cleanup successfully. Do not report the whole matrix as green.

### Residual gates
1. The branch still contains hand-written `repr(C)` native FFI structures with no local layout assertions or compile-time architecture gate. Pin support to the tested x64 target and assert size/alignment/offsets or consume independently validated SDK-derived declarations.
2. `IO_STATUS_BLOCK` is populated but its `Status` and `Information` values are ignored. Define the expected `FILE_OPEN` contract and validate returned IOSB consistently with NTSTATUS; add failure-closed tests via an isolated wrapper where practical.
3. Only an author-associated COMMENT review exists; no independent approval or inline review threads. Independent Windows-native ABI/FFI review is mandatory.
4. This module only acquires directory handles. It still does not provide final-file reads, byte bounds, hashing, mutation checks or snapshot construction. Windows snapshot capture remains unavailable.
5. Do not expand support claims beyond the tested hosted Windows runner and NTFS VHDX fixture.

**Disposition:** scoped current-head review recorded; acceptance blocked by cancelled macOS matrix leg, FFI/IOSB gates, independent review, and missing file-snapshot capability. Keep PR #52 draft/open. No merge or runtime capability promotion.


## Current-head review refresh — PR #52 Windows root-handle prototype (2026-12-09)

- Reviewed the current PR description, exact current head `undefined`, formal review history, and latest current-head CI evidence. The detailed five-file source review and prior line-level findings are preserved in this document; this refresh does not misattribute the previous source review to a newly changed source SHA.
- Current-head Contract Validation run [#47815763006](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47815763006) passed. Rust Core Tests [#47815763306](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47815763306) was incomplete/failed as an overall matrix because macOS was cancelled; Ubuntu and Windows passed. Windows' secondary NTFS VHDX setup, selected-mounted-root test, and detach/cleanup succeeded.
- The live PR remains open/draft at head `undefined`. Formal reviews show one author-associated COMMENT review, no independent approval; inline review-thread list is empty.
- The outstanding FFI/ABI assertion and architecture gate, ignored `IO_STATUS_BLOCK.Status/Information` contract, independent Windows-native review, and absence of final-file snapshot capability remain unchanged. This PR is not accepted and must not be used to enable Windows workspace capture.
- No production code was changed in this review refresh. Keep the PR draft/open; do not merge or close it.


## Current review update — PR #53 Windows bounded snapshot adapter — 2026-12-09

- Reviewed current PR #53 head `undefined`, the complete three-file patch, current PR metadata and review history.
- Source-level positives: x86_64-only compile guard and local ABI layout assertions; `FILE_ID_INFO` 128-bit identity with invalid sentinel rejection; handle-bound NTFS admission; handle-relative directory and final-file opens; reparse/type/hard-link rejection; request/global 10 MiB ceiling and cap+1 bounded read; exact-length validation; before/after metadata comparison; shared snapshot digest validation; and Windows secondary-NTFS VHDX mountpoint tests/cleanup.
- Exact-current-head CI remains unverified: no successful current-head Rust Core Tests or Contract Validation result was found in the checked evidence. Do not infer that prior PR #52 base runs validate this implementation.
- GitHub reports PR non-mergeable. A complete compare/unique-commit/resolved-tree result was not available in this pass; do not guess branch divergence counts. A Git-enabled ancestry/conflict audit remains required.
- Formal review submissions: 0; inline review threads: 0. No independent approval is evidenced.
- Review findings retained: unresolved user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` supported-contract/scope ambiguity; unexamined `IO_STATUS_BLOCK.Status/Information` with no explicit synchronous contract rationale; bounded metadata checks do not prove an atomic snapshot or cover every filter-driver/kernel mutation; independent Windows-native review is not evidenced.
- No new direct memory-safety defect was confirmed in this scoped source pass. Keep PR #53 draft/open and do not promote Windows snapshot capture. No code changed in this review update; no merge/close/rebase/branch deletion.


## Exact-head scoped review — PR #52 — 2026-12-09

Reviewed PR #52 at exact current head `7f0ad725738c4e960a3e6d41f58e72baa3c4dfa4`. Source blob `8d25d5e3d398f6f5179ed56a92f08df5a173e3b7` (818 lines), workflow blob `542773779170ce784500691139f56a4ebc914abe`, five-file PR diff and review metadata were inspected.

### Confirmed
- `WindowsWorkspaceRoot::open` validates the canonical volume-GUID form, obtains and retains a root handle, then validates its directory identity and requires NTFS using `GetVolumeInformationByHandleW` against the opened handle.
- Every descendant is opened as one validated component relative to the retained parent handle using `NtCreateFile` and `OBJ_DONT_REPARSE`. The resulting handle is checked for directory/reparse/volume identity; descendant opens deny delete sharing.
- The workflow's selected-mounted-root test is backed by a real secondary NTFS VHDX fixture. Exact-head Rust Core Tests [#48237980045](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48237980045) passed all three jobs; the Windows job passed VHDX setup, core tests, selected-mounted-root rejection, and detach/cleanup. Exact-head Contract Validation [#48237980109](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48237980109) passed.

### Residual findings / acceptance gates
1. **Native ABI proof is incomplete in this branch.** `UnicodeString`, `ObjectAttributes` and `IoStatusBlock` are handwritten `repr(C)` declarations, and `NtCreateFile` is handwritten FFI. This branch contains no compile-time size/alignment/offset assertions or architecture gate. Another branch's ABI probe does not automatically protect this branch. Pin the explicitly supported target (current test evidence is Windows x64 only) and bring reviewed assertions/SDK-derived bindings into this source tree before use.
2. **IOSB result is not validated.** `NtCreateFile` populates `io_status`, but only the returned NTSTATUS and non-null handle are checked. `IoStatusBlock.Status` and `Information` are ignored. Specify and validate the `FILE_OPEN` result contract and status relationship fail-closed; add wrapper-level negative tests for unexpected/inconsistent IOSB results.
3. **Independent native review is absent.** Formal reviews contain only the author-associated COMMENT review; there are no independent approvals or inline review threads. Obtain independent Windows-native review of ABI, calling convention, status semantics and handle ownership.
4. **Prototype scope remains directory-only.** There is no final-file open/read, byte-bound enforcement, digest or snapshot payload in this module. Windows workspace capture remains unavailable until the descendant adapter is reconciled and accepted.
5. **Evidence is bounded.** CI establishes behavior on the hosted Windows runner with the NTFS VHDX fixture plus Ubuntu/macOS regression jobs; it does not claim support for other Windows releases, architectures, or filesystems.

### Disposition
The source review and exact-head CI gates are complete for this scoped prototype, but security acceptance remains blocked by ABI/IOSB proof and independent review. Keep PR #52 open/draft. Do not merge, enable Windows snapshot capture, or treat the green CI as security approval. PR #53 remains the separate downstream snapshot workstream.


## Exact-current-head review refresh — PR #52 — 2026-12-10

Reviewed the live PR #52 head `4147eddd19641e8bfa5843db61f22fd6ef9eecfa`. The Windows implementation blob remains `8d25d5e3d398f6f5179ed56a92f08df5a173e3b7` (818 lines); the Rust Core Tests workflow blob is `542773779170ce784500691139f56a4ebc914abe`. The source and workflow blobs match the previously inspected implementation; this refresh confirms their exact current-head identity and validation rather than claiming a new source change.

### Current-head source and workflow findings

- The root is opened from a syntactically validated volume-GUID path, retained as an owned handle, and checked for directory/reparse metadata plus handle-bound NTFS filesystem identity.
- Descendants are opened one validated component at a time with `NtCreateFile`, `OBJECT_ATTRIBUTES.RootDirectory` set to the retained parent handle, `OBJ_DONT_REPARSE`, and post-open directory/reparse/volume checks. Descendant handles omit delete sharing.
- The implementation still uses hand-written `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK` and `NtCreateFile` declarations. This branch has no local compile-time size/alignment/offset assertions or explicit architecture gate. Do not infer that a separate ABI-probe branch validates these declarations unless the reviewed definitions and assertions are actually integrated into this tree.
- `IO_STATUS_BLOCK.Status` and `Information` are populated but not inspected. The expected `FILE_OPEN` result contract and relationship to the returned NTSTATUS remain to be documented and validated fail-closed.
- Root acquisition uses path-based `GetDriveTypeW` only as a preliminary fixed-volume filter; the actual filesystem allowlist is subsequently checked against the retained root and descendant handles with `GetVolumeInformationByHandleW`. Do not describe the preliminary drive-type check as handle-bound evidence.
- Directory identity still uses `BY_HANDLE_FILE_INFORMATION` and its 64-bit file index in this prototype. Reconcile this diagnostic identity representation with the later full `FILE_ID_INFO` identity contract before composing it with the bounded snapshot adapter; do not assume the separate file-ID branch is inherited by this PR's tree.
- This remains directory-root/traversal code only. It does not open/read final files, enforce read bounds, hash content, compare file metadata before/after capture, or construct a `WorkspaceSnapshot`.

### Exact-head validation and repository state

- Current PR head: `4147eddd19641e8bfa5843db61f22fd6ef9eecfa`; source blob and workflow blob are recorded above.
- Rust Core Tests [#48247971424](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48247971424): exact-head run succeeded. Ubuntu and macOS core-test jobs passed; the Windows job passed fixture preparation, core tests, selected-mounted-folder-root rejection, and VHDX detach/cleanup.
- Contract Validation [#48247971362](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48247971362): exact-head run succeeded.
- Exact-head push and workflow_dispatch lookups returned no runs; combined commit status has no contexts. The required PR-triggered checks above are the evidence for this head.
- GitHub compare against the live declared base `security/windows-root-handle-proof` (`07d4ab0415061f93d0be32cac8d0aeda0c364313`) reports 35 ahead / 0 behind, with the base itself as merge base. GitHub reports mergeable=true. This is consistent with an ancestor relationship, but it is not a local Git-enabled ordered-parent/resolved-tree audit and is not independent security approval.
- Formal review history contains one author-associated COMMENTED review and no independent approval; inline review threads: 0. PR #52 remains open/draft.

### Disposition

**Current-head scoped source and CI review refreshed; security acceptance remains blocked.** No new direct source defect was confirmed in this refresh. Keep PR #52 draft/open. Require independent Windows-native ABI/FFI review, explicit supported-architecture assertions or SDK-backed definitions, validated IOSB semantics, reconciliation with the full file-ID contract, and downstream final-file snapshot acceptance before any Windows capture capability is enabled. No source code, PR state, base ref or branch history was changed by this review.


### Live parent comparison refresh — PR #52 — 2026-12-10

The declared base SHA remains `07d4ab0415061f93d0be32cac8d0aeda0c364313`, but the live PR #51 parent branch `security/windows-root-handle-proof` is now `b9f203a8377d8842848edb5df855af40e6d273b7`. Comparing that live parent to PR #52 code head `4147eddd19641e8bfa5843db61f22fd6ef9eecfa` reports **35 ahead / 2 behind**, diverged at the old declared-base SHA. GitHub PR metadata currently reports mergeable=true / unstable; do not treat that as proof that the two newer parent commits have been reconciled in a resolved tree. A Git-enabled ordered-parent/resolved-tree audit remains required before integration.


## Exact-current-head review refresh — PR #52 Windows native root prototype — 2026-12-10

- Re-fetched PR #52 at docs-inclusive head `d77b48800b533928e0af8507341dcb25af907974`. Compared with prior reviewed head `4147eddd19641e8bfa5843db61f22fd6ef9eecfa`, the only unique delta is two documentation commits (+33 lines) in this prototype document. The Windows source blob remains `8d25d5e3d398f6f5179ed56a92f08df5a173e3b7`; workflow blob remains `542773779170ce784500691139f56a4ebc914abe`.
- Re-reviewed the exact source/workflow blobs. Root acquisition uses a validated volume-GUID root handle; NTFS admission is queried from retained root/descendant handles; traversal is one validated component at a time through `NtCreateFile` with retained parent handles, `OBJ_DONT_REPARSE`, post-open reparse/type/volume checks, and descendant handles without delete sharing.
- Exact-head Rust Core Tests [#48376865499](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48376865499) passed Ubuntu, macOS and Windows. Windows job successfully prepared the real secondary NTFS VHDX fixture, ran core tests, ran `rejects_selected_workspace_that_is_itself_a_volume_mount_point_root`, and detached/cleaned the fixture. Contract Validation [#48376865474](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48376865474) passed.
- No new direct source defect was confirmed in this docs-only successor. Existing blockers remain: hand-written `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK` and `NtCreateFile` declarations lack local compile-time layout assertions/explicit architecture gate; IOSB `Status`/`Information` are populated but not interpreted; directory identity remains the older 64-bit file-index representation; and this module is directory-only, not a final-file bounded snapshot adapter. Independent Windows-native ABI/FFI/NTSTATUS review remains absent.
- Current live parent PR #51 branch head is `74f128024ee678501b01b817dda31d8706f32d86`. Compare live parent -> PR #52 is **37 ahead / 3 behind**, diverged at old declared-base SHA `07d4ab0415061f93d0be32cac8d0aeda0c364313`. PR metadata reports mergeable=true / unstable, but the parent has advanced and a Git-enabled ordered-parent/resolved-tree audit is still required. Compare to main remains 151 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`.
- Formal review history: one author-associated COMMENTED review; independent approvals: 0; inline threads: 0. No new PR review submission was made.

**Disposition:** exact-current-head source and CI refresh complete; security acceptance remains blocked by independent native FFI review, IOSB/NTSTATUS semantics, identity-contract reconciliation, downstream final-file snapshot acceptance, and live-parent resolved-tree audit. Keep PR #52 open/draft; no merge, close, rebase, retarget, force update or branch deletion.

## Exact-current-head scoped review refresh — PR #52 — 2026-12-10

Reviewed PR #52 at docs-inclusive head `ea2ec213ddf9e6a1f4456fe496d3aa20b461527a`. Current Rust source blob: `8d25d5e3d398f6f5179ed56a92f08df5a173e3b7`; workflow blob: `542773779170ce784500691139f56a4ebc914abe`.

### Exact-head validation
- Rust Core Tests run [#48563609684](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48563609684): passed.
- Contract Validation run [#48563609701](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48563609701): passed.
- These runs validate this exact head only. The Windows job is hosted-runner evidence for the configured Windows/NTFS fixture, not a universal OS/filesystem support claim.

### Current findings
1. **High assurance — FFI ABI gate is absent from this branch's own tree.** The handwritten `UnicodeString`, `ObjectAttributes`, `IoStatusBlock` and `NtCreateFile` declarations have no local size/alignment/offset assertions or explicit Windows x86_64-only target gate. The separate PR #64 ABI branch is not inherited in this branch's resolved tree. Do not infer its assertions protect PR #52. Reconcile the ABI gate into this dependency before any Windows capture acceptance and obtain independent SDK/FFI review.
2. **IOSB contract remains unvalidated.** `open_relative_directory` uses the returned NTSTATUS and checks the output handle, but does not inspect `IoStatusBlock.value.status` or `information`. Document why the function status is sufficient for the supported `FILE_OPEN` operation, or validate the expected IOSB/function-status relationship fail-closed with native tests.
3. **High — Windows fixture cleanup treats unknown state as detached.** In `.github/workflows/rust-core-tests.yml`, the post-detach `mountvol /L` result is rejected only when exit code is zero and output is nonempty. Any nonzero query failure is therefore accepted as absence, followed by workspace and VHDX deletion. This fails to distinguish a known not-mounted response from access denied, command failure or unknown output. Replace it with an explicit typed/known-response classifier; add positive mounted/absent and negative error/stderr/unknown fixtures; preserve artifacts unless absence is positively established. The later safer classifier on PR #53 is not present in this PR #52 tree.
4. **Prototype boundary remains narrow.** This module is directory traversal only; it has no final-file open/read, bounded content capture, digest, before/after mutation check or snapshot adapter. Keep security-sensitive Windows capture unavailable.
5. **Independent approval is absent.** Current review history contains one author-associated review and no inline threads; no independent Windows-native approval is recorded.

### Ancestry and disposition
- Live declared base `security/windows-root-handle-proof` head: `74f128024ee678501b01b817dda31d8706f32d86`.
- PR #52 head `ea2ec213ddf9e6a1f4456fe496d3aa20b461527a` compares **38 ahead / 3 behind**, merge base `07d4ab0415061f93d0be32cac8d0aeda0c364313`. GitHub reports mergeable=true; this does not replace Git-enabled ordered-parent/unique-commit/resolved-tree inspection.
- Exact-head Rust Core Tests and Contract Validation passed, but the FFI/IOSB and cleanup findings remain open. Keep PR #52 draft/open. No merge, rebase, retarget, force update or branch deletion.
- PR discussion: https://github.com/Veeresh-11/Loco-Agent/pull/52#issuecomment-7590467269

## Windows fixture cleanup classifier remediation — 2026-12-10

- Finding: the prior cleanup step treated any nonzero `mountvol /L` exit as proof that the mountpoint was absent, then removed the workspace and VHDX. This could misclassify access denied, generic command failure or unknown output as successful detach.
- Workflow commit `8ffea579534c6b01cdec17d9ff2180faf1c11aef` replaces the permissive check with an explicit classifier that captures exit code/stdout/stderr, recognizes only a mounted volume GUID or the two observed not-mounted responses (empty output/exit 0; exact detached/not-a-reparse-point message/exit 1), rejects stderr and all unknown/contradictory results, and preserves fixtures on uncertainty.
- Positive fixtures cover mounted and absent states plus the exact detached response. Negative fixtures cover generic failure, access denied, stderr, unknown output and a volume GUID paired with nonzero exit. Cleanup verifies absence before deleting workspace/VHDX/script.
- Exact-current workflow lookup for the new head returned no `pull_request` or `push` runs yet. **The correction is submitted but not validated**; previous green runs apply to the pre-fix workflow.
- This change does not resolve the separate branch-local native FFI ABI/architecture gate, unchecked `IO_STATUS_BLOCK` contract, independent Windows-native review, or missing final-file snapshot implementation. Keep PR #52 draft/open and Windows capture unavailable.
- PR discussion: https://github.com/Veeresh-11/Loco-Agent/pull/52#issuecomment-7590566183



## Current-head scoped review refresh — PR #52 Windows native root prototype — 2026-12-15

- Re-fetched PR #52 at exact head `af16ec7cba3d78eec0e9b41fb8725854dd52221b`. Current source blob is `8d25d5e3d398f6f5179ed56a92f08df5a173e3b7`; workflow blob is `c94b4dded51c926b5d6e0918ae6ed6ae71d54036`.
- Re-reviewed the root prototype: validates a canonical volume-GUID root, uses a path-based `GetDriveTypeW` fixed-volume precheck, opens/retains the root handle, verifies directory/reparse attributes, and queries NTFS from the opened root/descendant handles with `GetVolumeInformationByHandleW`. Relative traversal passes one validated component through `NtCreateFile` with a pinned `RootDirectory`, denies delete sharing on descendant directory handles, checks `OBJ_DONT_REPARSE`/reparse status and post-open metadata, and compares volume identity.
- The workflow now has the fail-closed VHDX teardown classifier (stdout/stderr/exit-code classification plus positive/negative fixtures) and runs the real secondary NTFS VHDX selected-mounted-folder-root test. Exact-head Contract Validation **48577037350: SUCCESS**; Rust Core Tests **48577037467: SUCCESS**, all macOS/Ubuntu/Windows jobs. The configured Windows runner evidence covers this hosted NTFS fixture only.
- Two source-level FFI gates remain open in this branch: (1) handwritten `UnicodeString`, `ObjectAttributes`, `IoStatusBlock` and `NtCreateFile` declarations have no local size/alignment/offset assertions or explicit x86_64-only compile gate; (2) `open_relative_directory` checks NTSTATUS/handle but does not validate `IO_STATUS_BLOCK.Status` or `Information`/open disposition. PR #53 contains later corrections, but its divergent tree is not inherited by this branch.
- Prototype scope remains directory traversal only: no final-file open/read, bounded content capture, digest, before/after file mutation comparison or `WorkspaceSnapshotAdapter`. Keep Windows snapshot capture unavailable on this branch.
- Live PR #51 gate head is `8df7d89e8b9d697c054be4580bbae5ef4e755456`; PR #52 compare is **41 ahead / 4 behind**, diverged at `07d4ab0415061f93d0be32cac8d0aeda0c364313`. The latest PR metadata reports open/draft; mergeability is not resolved-tree proof. Formal review history contains one owner-authored scoped review, not independent Windows-native approval.

**Disposition:** The selected-root test and cleanup remediation now pass exact-head CI. FFI ABI and IOSB validation remain blockers, and the prototype is not a snapshot adapter. Keep PR #52 draft/open; do not infer that #53's later code fixes are integrated here.
