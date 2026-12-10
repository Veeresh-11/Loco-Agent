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


## Coding review follow-up — 2026-12-04 (PR #67 NTFS filesystem admission)

- PR: [#67 security(windows): allow only tested NTFS volumes](https://github.com/Veeresh-11/Loco-Agent/pull/67); branch `security/windows-ntfs-allowlist`; exact code head reviewed: `468a248f26b3a4c8c989739caa570db1ba7bf285`; base PR #66; draft/open.
- Reviewed `core/loco-core/src/windows_root_handle.rs` and this native-root security note. The change adds a narrow NTFS-only allowlist and rejects a failed filesystem query or any returned name other than NTFS. This is the correct direction for an explicit support boundary; ReFS/FAT/exFAT remain unsupported.
- **Blocking finding — path-based filesystem query is not bound to the acquired root handle:** `query_filesystem_name(volume_guid_root)` calls `GetVolumeInformationW` on the volume-GUID path before `CreateFileW` acquires the retained root handle. The later `FILE_ID_INFO` identity is not used to prove that the queried filesystem name belongs to the exact opened volume instance. A volume/path state change between the query and open can invalidate the allowlist decision. Acquire/validate the root handle first, then obtain filesystem identity from that handle using a documented handle-bound API or a rigorously validated procedure that proves the queried volume is the one represented by the retained handle; fail closed if the binding cannot be established.
- **Coverage gap:** the new Windows test confirms only that the hosted CI temp volume is NTFS and admitted. It does not exercise non-NTFS rejection, query failure, malformed/empty filesystem-name output, or query/open identity mismatch. Add deterministic tests around an injectable query/binding boundary and native unsupported-filesystem coverage on a suitable VM. Do not expand beyond NTFS.
- Exact-head CI: Rust Core Tests [#45182767243](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182767243) passed Ubuntu, Windows, and macOS jobs; Contract Validation [#45182767334](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182767334) passed. Windows-gated tests ran on Windows. CI does not resolve the handle-binding finding or establish non-NTFS behavior.
- No prior PR review submissions, inline review threads, or discussion comments were present. Review finding posted as [top-level PR comment #7410390717](https://github.com/Veeresh-11/Loco-Agent/pull/67#issuecomment-7410390717). This is a source-level review, not independent Windows-native security approval.
- PR #67 remains draft/open and unaccepted pending handle-bound filesystem identity and stronger tests. No PRs merged/closed and no branches deleted.

 
## Coding review follow-up — 2026-12-05 (PR #67 handle-bound filesystem admission remediation)

- Updated exact code head: `64388b2bbc0eacdb0b3195a003aa2e6c5ce21929` on `security/windows-ntfs-allowlist`.
- Replaced path-based `GetVolumeInformationW(volume_guid_root)` with `GetVolumeInformationByHandleW(root_handle)`. Root acquisition now proceeds in this order: validate canonical volume-GUID syntax; perform the existing fixed-volume precheck; acquire the volume root with `CreateFileW`; validate the opened directory and handle-derived `FILE_ID_INFO`; query the filesystem name from that same retained root handle; admit only NTFS. Query failure, empty/unterminated output, and invalid UTF-16 fail closed.
- Added a Windows-native assertion that queries NTFS from the acquired root handle, plus deterministic decoder tests for empty, unterminated, and invalid UTF-16 output.
- Microsoft documents `GetVolumeInformationByHandleW` as retrieving filesystem/volume information for the supplied file handle, and `GetVolumeInformationW` directs callers to the handle API when a handle is required: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew and https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationw.
- **Disposition:** the previously recorded path-to-handle TOCTOU finding is addressed at the API selection/call-site level. Exact-head CI has not yet appeared for this commit at the time of this update. Do not mark PR #67 accepted until Windows CI executes the new handle-bound test and the full platform/contract checks pass.
- **Residual validation:** hosted Windows CI currently proves only NTFS admission on its runner. No non-NTFS native volume test or actual secondary-volume mounted-folder traversal test has been run. The legacy `GetDriveTypeW` fixed-volume precheck still uses the canonical volume path before root open; assess whether that classification is sufficiently constrained by the canonical volume-GUID path and handle-bound NTFS check, or add a handle-bound local-volume proof if required by the supported threat model. Independent Windows SDK/FFI review remains open.
- The code does not enable writes, patch application, approval, or command execution. PR #67 remains draft/open pending exact-head validation and independent review.

 
### PR #67 remediation follow-up — exact head `5e2678d11e8401f129ab8d68400e081a3d6fd373`

- Added a pure NTFS allowlist policy helper and tests proving case-insensitive NTFS acceptance and fail-closed rejection of ReFS, FAT32, and exFAT.
- The handle-bound API query remains `GetVolumeInformationByHandleW` against the retained root handle. Empty, unterminated, and invalid UTF-16 output is rejected by deterministic decoder tests; API failure maps to `MetadataUnavailable` and root acquisition fails closed.
- Exact-head workflows: Rust Core Tests [#47469202932](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47469202932) and Contract Validation [#47469202915](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47469202915) were pending at the time this entry was written. Verify job conclusions before treating validation as complete.
- Still not covered by hosted tests: a real non-NTFS volume and a real secondary-volume mounted-folder traversal. Independent Windows SDK/FFI review and assessment of the pre-open fixed-drive-type check remain open. Keep PR #67 draft.


## Current-head scoped review — PR #67 handle-bound NTFS admission (2026-12-05)

- Reviewed exact head `bcaaa1d094d9e5af2d90bda638ff77a5fe8cda69`, base `security/windows-file-id-info` at `f79c1c381ce0ac2657373b0ad7927c103bd885be`; compare 8 ahead / 1 behind, merge base equals declared base, four changed files.
- The previous path-to-handle TOCTOU finding is addressed in the current code: root acquisition and handle-derived FILE_ID_INFO validation occur before `GetVolumeInformationByHandleW` queries the filesystem name from the retained root handle. Query failure, empty/unterminated output and invalid UTF-16 fail closed; the allowlist admits NTFS only.
- Exact-head Rust Core Tests #47469226643 passed Ubuntu/Windows/macOS. Windows job #145513481304 reports 108 passed, 0 failed, 0 ignored and explicitly passed the handle-bound NTFS query, non-NTFS allowlist-helper rejection and filesystem-name decoder tests. Contract Validation #47469226646 passed.
- Residual: no real non-NTFS volume and no real secondary-volume mounted-folder traversal were exercised. Pure policy tests do not replace native unsupported-filesystem evidence. The pre-open GetDriveTypeW fixed-volume check remains path-based as a preliminary gate; the filesystem-name allowlist decision is now bound to the acquired handle. Assess the remaining classification gate against the threat model.
- No formal review submissions or inline threads were present. Review comment #7431960095 records this scoped review. Keep PR #67 draft/open pending secondary-volume coverage and independent Windows SDK/FFI/security review; keep ReFS/FAT/exFAT unsupported.

## Current-head review refresh — PR #67 NTFS-only admission (2026-12-05)

- Re-fetched PR #67 current head `bbbbe848903cbd26a457e13420df5b6a4a577607`, based on `security/windows-file-id-info` at recorded base SHA `f79c1c381ce0ac2657373b0ad7927c103bd885be`. Since previously reviewed code head `bcaaa1d094d9e5af2d90bda638ff77a5fe8cda69`, the only new commit changes this security note (9 insertions, 0 deletions); the implementation source is unchanged. The previously reviewed handle-bound filesystem query and fail-closed NTFS policy remain the current code.
- Exact-head Rust Core Tests run [#47479531438](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47479531438) passed Ubuntu, Windows and macOS. Windows job `145546917182` completed the core unit-test step successfully. Exact-head Contract Validation run [#47479531410](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47479531410) passed.
- **Coverage limitation:** this workflow revision has no dedicated secondary-volume VHDX setup or mounted-folder traversal test; the Windows job only runs the core unit tests. Existing NTFS admission tests query the CI host volume and deterministic helpers reject ReFS/FAT32/exFAT names, but this does not prove behavior on a real non-NTFS volume or mount-point boundary. Keep those as explicit pending native coverage gates.
- Compare with the live base branch is diverged **81 ahead / 3 behind**, merge base `555ad8763fac5b6ac580898240940acf87a9829b`; GitHub reports mergeable=true. The prior reviewed code SHA is an ancestor and the new delta is documentation-only, but full stack ancestry and inherited-tree review remain necessary before integration.
- The pre-open `GetDriveTypeW` fixed-volume classification remains path-based; the filesystem-name allowlist decision itself is queried from the retained root handle. Assess the preliminary classification gate against the threat model. Independent Windows SDK/FFI/ABI review remains outstanding.
- No formal review submissions or independent approval were found. PR #67 remains draft/open; keep NTFS as the only supported filesystem and do not infer ReFS/FAT/exFAT support. No merge, close or branch deletion was performed.


## PR #67 exact-current-head review and inherited FILE_ID_INFO remediation — 2026-12-07

- Re-fetched PR #67 at source head `dd72dd9f8b5f01f7c30a911a95a7bf62c23213eb`, declared base `f79c1c381ce0ac2657373b0ad7927c103bd885be`; PR remains open/draft and GitHub reports mergeable=false. The live PR #66 parent is `f6687262e6040fe300e3a04e82b1f9cd47c7b24e`; compare is 11 ahead / 5 behind, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`.
- The branch's NTFS implementation is correctly handle-bound for the filesystem allowlist: it acquires and validates the volume root handle, calls `GetVolumeInformationByHandleW` on that retained handle, decodes the returned UTF-16 name, and admits only case-insensitive `NTFS`. Query failure, empty/unterminated output and invalid UTF-16 fail closed. The `GetDriveTypeW` fixed-volume classification remains a preliminary path-based check; the actual filesystem allowlist decision is handle-bound.
- The native test verifies the hosted CI workspace volume reports NTFS. Pure helper tests reject ReFS, FAT32 and exFAT, and decoder tests reject empty, unterminated and invalid UTF-16. No real non-NTFS volume fixture is present; do not claim native ReFS/FAT/exFAT validation.
- **Inherited regression found and remediated in this PR branch:** the branch was based on the pre-sentinel PR #66 tree, so its `query_file_identity()` still constructed `WindowsFileIdentity` directly from `FILE_ID_INFO.file_id`. This omitted PR #66's newer all-zero/all-`0xFF` sentinel rejection. Ported `WindowsRootError::InvalidFileIdentity`, `validate_file_id()`, validation before identity construction, and deterministic tests for zero, all-ones and ordinary values. Source commit: `dd72dd9f8b5f01f7c30a911a95a7bf62c23213eb`. No legacy file-index fallback was introduced.
- Exact-head `pull_request` and `push` workflow lookups returned no runs for `dd72dd9f8b5f01f7c30a911a95a7bf62c23213eb`; combined commit status returned no statuses. Earlier PR #67 runs on `bcaaa1d...` / `bbbbe848...` and earlier PR #66 runs do not validate this new source commit.
- The current branch remains 11 ahead / 5 behind the live PR #66 parent, diverged; GitHub reports non-mergeable. A git-enabled graph and resolved-tree audit is required to reconcile the stack and verify all parent-side fixes. The sentinel validation was explicitly ported so it is not lost in this branch tree.
- No formal review submissions or inline review threads are present. Independent Windows SDK/FFI/API review remains pending. The remaining pre-open `GetDriveTypeW` path-based volume-type check should be assessed against the supported threat model; it is distinct from the handle-bound filesystem allowlist.
- Disposition: NTFS handle-bound admission reviewed; inherited file-ID sentinel gap fixed in source; scoped review complete but acceptance blocked pending exact-head Rust/Contract CI, ancestry reconciliation, real secondary-volume/mounted-folder coverage, broader native filesystem evidence and independent review. Keep PR #67 draft/open; no merge/close/rebase/cherry-pick/force update/branch deletion.


## PR #67 exact-live-head review refresh — handle-bound NTFS admission — 2026-12-09

- Current PR head: `48a888016d34c1914a30346c9726f0c58ae57074`; source blob: `393c42c526ac80dce950d10e0937da8b1698369c`.
- Re-reviewed the complete four-file PR delta and current Windows root-admission flow. The code validates canonical volume-GUID syntax, performs a preliminary path-based `GetDriveTypeW` fixed-volume check, opens and owns the volume root, checks directory/handle identity, then queries filesystem name using `GetVolumeInformationByHandleW` against that exact retained handle. Only case-insensitive NTFS is admitted.
- Query/API failure, empty or unterminated output, invalid UTF-16 and non-NTFS names fail closed. Tests cover NTFS admission on the hosted Windows temp volume, ReFS/FAT32/exFAT helper rejection, malformed decoder output, and inherited FILE_ID_INFO all-zero/all-0xFF sentinel rejection. No new direct defect was confirmed in the scoped implementation.
- Compared with previously reviewed source head `433bc37556f3b2de48f8cef0b0e4452c42530102`, current head is 3 commits ahead / 0 behind; only the roadmap and native API review docs changed (11 additions and 27 additions / 4 deletions). The implementation source is unchanged.
- Exact-head Rust Core Tests, Contract Validation and combined commit status are absent for `48a888...`; no current-head CI pass is claimed.
- Declared-base comparison: 16 ahead / 0 behind, merge base equals declared base. Current live parent PR #66 head is `77cbc3a05ad13989c5d3faa4e263345c9bf76596`; comparison is 16 ahead / 11 behind, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. GitHub reports non-mergeable. A Git-enabled unique-commit/ordered-parent/resolved-tree audit remains mandatory.
- Residual gates: the preliminary `GetDriveTypeW` fixed-volume classification remains path-based and requires explicit threat-model acceptance; it is distinct from the handle-bound filesystem-name decision. No real non-NTFS volume or secondary-volume mounted-folder traversal test is present. Independent Windows SDK/FFI review and broader native support evidence remain absent. Keep NTFS as the only admitted filesystem.
- Formal review submissions: 0; inline review threads: 0. Review comment: [#7554818233](https://github.com/Veeresh-11/Loco-Agent/pull/67#issuecomment-7554818233).

**Disposition:** scoped source review complete with no new direct defect confirmed; exact-head CI, live-parent reconciliation, fixed-volume precheck threat-model acceptance, secondary-volume tests and independent Windows-native review remain blockers. Keep PR #67 draft/open; no merge, close, rebase, retarget, cherry-pick, force update or branch deletion.


## PR #67 exact-current-head review refresh — handle-bound NTFS admission — 2026-12-09

- Re-fetched PR #67 at current head `86acdc673f3d1b90a7b4cdd83bb3144e10c22916`; Windows source blob `393c42c526ac80dce950d10e0937da8b1698369c`; Rust workflow blob `fdcc6d6fde882b69993c27ea6a3762153d57ef9f`. Reviewed the complete four-file PR delta and current root-admission call path.
- `WindowsWorkspaceRoot::open` validates the canonical volume-GUID form, performs a preliminary path-based `GetDriveTypeW == DRIVE_FIXED` check, opens and owns the root handle, validates directory/handle identity, then queries the filesystem name with `GetVolumeInformationByHandleW` using that retained handle. Only case-insensitive `NTFS` is admitted. Query failure, empty/unterminated output, invalid UTF-16 and every non-NTFS name fail closed.
- `decode_filesystem_name` rejects missing terminators, empty names and invalid UTF-16. Tests cover the Windows CI root's NTFS name, case-insensitive NTFS admission, ReFS/FAT32/exFAT rejection, malformed decoder outputs and inherited FILE_ID_INFO sentinel rejection. No real ReFS/FAT/exFAT volume fixture or secondary-volume mounted-folder traversal fixture is present in this PR.
- Microsoft Learn's `GetVolumeInformationByHandleW` contract confirms the function obtains filesystem/volume information for the supplied file handle, and its non-filesystem output parameters are optional; the implementation's null optional outputs and handle-bound filesystem-name query match that documented interface: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew.
- **No new direct defect was confirmed in the scoped NTFS allowlist implementation.** The preliminary `GetDriveTypeW` check remains path-based and is not itself handle-bound proof; its necessity and threat-model role must be explicitly accepted. The actual filesystem-name decision is handle-bound to the retained root.
- Exact-head `pull_request`, `push`, and `workflow_dispatch` lookups for `86acdc673...` returned no runs; combined commit status returned no contexts. **Exact-head Rust Core Tests and Contract Validation remain unverified.** The workflow currently runs the general Ubuntu/Windows/macOS core test matrix only; this branch does not add a real non-NTFS or secondary-volume fixture.
- PR #67 remains open/draft and non-mergeable. Stored base is `f79c1c381ce0ac2657373b0ad7927c103bd885be`; current live parent PR #66 head is `6e06f42807877716b91b22076f0df230e60a4602`. Compare against the live parent: **17 ahead / 12 behind**, diverged at `f79c1c3...`. Git-enabled unique-commit/ordered-parent/resolved-tree audit remains required.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review, the fixed-volume precheck threat-model decision, real secondary-volume boundary coverage, and inherited `NtCreateFile` / `OBJ_DONT_REPARSE`, IOSB/NTSTATUS and macOS F-10 gates remain open.
- **Disposition:** scoped source review complete with no new direct defect confirmed; exact-head CI, ancestry/resolved-tree reconciliation and independent native approval remain blockers. Keep PR #67 draft/open and the adapter test-only/fail-closed. No merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #67 exact-current-head review refresh — NTFS allowlist — 2026-12-11

PR #67 current source head `63454b038441796177afd5d34a490364b549528b` was rechecked. The two commits since previously reviewed head `424a9b43408d12ac0d365e5870d391d4054ef746` are documentation-only; Windows source blob remains `393c42c526ac80dce950d10e0937da8b1698369c`. The retained root is opened first, and `GetVolumeInformationByHandleW` queries the filesystem name from that exact handle. Only case-insensitive NTFS is admitted; API failure, empty/unterminated output, invalid UTF-16 and non-NTFS values fail closed. FILE_ID_INFO all-zero/all-0xFF sentinels remain rejected, with no legacy file-index fallback. The preliminary path-based `GetDriveTypeW` fixed-volume check remains a separate pre-open gate and must be assessed independently; do not describe the whole chain as handle-bound.

Exact-head Rust Core Tests and Contract Validation are unverified for `63454b0...` (no run/status evidence). PR #67 is diverged from live parent PR #66 (25 ahead / 15 behind, merge base `f79c1c3...`) and main (208 ahead / 146 behind, merge base `270ff96...`). PR #70's real secondary-volume tests remain on a separate divergent branch; resolved-tree integration is not established. Keep NTFS-only/fail-closed and draft/open pending exact-head CI, Git-enabled ancestry/resolved-tree audit, real mounted-volume integration and independent Windows SDK/FFI review.


## PR #67 handle-bound NTFS allowlist live-parent refresh — 2026-12-11

- Current PR #67 head `85d3048f8f4bda596aef31d4a86d027718cb42ae`; source blob `393c42c526ac80dce950d10e0937da8b1698369c` unchanged. The root handle is acquired and checked before `GetVolumeInformationByHandleW` obtains the filesystem name from that retained handle. Only case-insensitive NTFS is admitted; API/UTF-16/empty/unterminated/unsupported results fail closed.
- The `GetDriveTypeW` check remains path-based and preliminary. Do not describe it as handle-bound local-volume proof. A separate real non-NTFS fixture is absent.
- Exact-head Rust/Contract CI unverified (no pull_request/push runs or status contexts); no formal reviews or inline threads; independent Windows SDK/FFI review absent.
- Live PR #66 head `7ea1f25a0700b0000d78990fa6df2b9b2cc5a548`; #66 -> #67 is 27 ahead / 17 behind and diverged. PR #70 remains divergent (47 ahead / 24 behind against #67) and still uses path-based `GetVolumeInformationW`, so its real secondary-volume test is not integrated with this handle-bound allowlist.
- Keep x64/NTFS-only scope. `OBJ_DONT_REPARSE`, IOSB/NTSTATUS, independent native review and macOS F-10 remain separate gates. No branch-history or PR-state changes.
