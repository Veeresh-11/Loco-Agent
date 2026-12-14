# Native Filesystem API Review — Snapshot Adapters

**Review date:** 2026-11-23  
**Reviewed branch:** `security/native-filesystem-api-review`  
**Review base:** PR #60, commit `92d9d75f3cb886da4849f3213f8465292fbab6cf`  
**Scope:** Static review of the current Linux, macOS, and Windows read-only snapshot adapters and their native API assumptions.

This is a source-level review, not a certification. No native VM/filesystem testing was performed as part of this document. Findings below are review conclusions and follow-up requirements; do not interpret them as proof of runtime behavior on every supported OS/filesystem.

## Executive summary

The adapters use the right general direction: retain a root directory handle, resolve each descendant relative to a held parent, reject symlinks/reparse points, bound reads, and validate a digest over the returned bytes. The current prototypes still have platform-policy differences and unresolved native compatibility requirements.

**Merge gate: not ready.** Keep the snapshot stack draft until the high-priority decisions and tests below are completed.

## Findings

### F-01 — Linux descendant mount crossings are rejected [Implementation added; native test gate remains]

Linux descendant capture now sets `RESOLVE_NO_XDEV` in addition to `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`. The policy is intentionally strict: **all descendant mount crossings are denied, including bind mounts**, even when the mounted subtree resides on the same underlying filesystem. This aligns the Linux adapter with the macOS device-boundary and Windows volume-boundary intent and avoids silently treating a mounted subtree as ordinary workspace content.

The workspace root itself is acquired without `NO_XDEV`, so a workspace whose root directory resides on a separate mounted filesystem can still be admitted. The restriction applies to resolution below the retained root handle.

Compatibility cost: workspaces that intentionally include nested mounts or bind-mounted dependency/source directories will receive fail-closed acquisition errors for paths beneath those mounts. Users must choose a workspace root that contains the desired files on one mount, or a future separately reviewed trusted-mount admission design must replace this strict policy. No path-based fallback is permitted.

A Linux test now attempts to create a real bind mount beneath the workspace and verifies capture fails closed. It runs the assertion when the runner has mount privileges; hosted unprivileged runners report a permission-based skip. **A privileged Linux VM test remains required before claiming the real bind-mount behavior has been exercised.** A real distinct-filesystem mount test is also still required.

The openat2 API remains Linux 5.6+; unsupported syscall/flag behavior continues to fail closed. Do not add a fallback.

### F-02 — Linux captured byte count must equal the initial file size [Implemented by PR #62]

The Linux adapter now requires the captured byte count to equal the initial opened-handle metadata length before constructing the snapshot. Deterministic helper tests cover exact, short, and over-length results. This is consistency validation only: metadata comparison remains best-effort and does not create an atomic content snapshot.

### F-03 — Windows native FFI declarations have an x64 ABI/layout gate [Partially implemented]

The manual `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, `IO_STATUS_BLOCK`, and `NtCreateFile` declarations now have compile-time x64 size, alignment, and field-offset assertions. The module explicitly emits a compile error for non-x86_64 Windows targets. The declared support scope is therefore **Windows x64 only**; x86 and ARM64 are unsupported until their ABI/calling-convention declarations and native tests are separately added.

These assertions reduce silent layout drift but do not replace an independent comparison against the exact Windows SDK headers or runtime validation of desired-access/share/create flags and NTSTATUS handling. Prefer SDK-backed definitions for public structures where practical. The FFI gate remains open for independent review before approval integration.

### F-04 — `OBJ_DONT_REPARSE` is documented, but the adapter must retain post-open verification [High]

Microsoft's `OBJECT_ATTRIBUTES` documentation defines `OBJ_DONT_REPARSE` as preventing reparse traversal and specifies `STATUS_REPARSE_POINT_ENCOUNTERED` when reparses are encountered. The adapter also checks the opened handle's reparse attribute, which is the correct defense-in-depth pattern.

Keep both checks. Do not treat the flag alone as a complete security proof. Preserve a native Windows test for intermediate junctions, directory symlinks, final-file symlinks, and real volume mount points. PR #60 does not yet create a real secondary-volume mount point.

### F-05 — Windows sharing modes intentionally trade compatibility for pinning [Partially implemented]

Directory opens omit delete sharing and final-file opens share read only. This prevents conflicting writes/renames while the snapshot handle is held; an already-open incompatible handle must make acquisition fail closed. The adapter does not retry with weaker sharing or reopen by pathname.

PR #65 adds a native Windows test that holds a pre-existing writer handle with no sharing and verifies snapshot capture returns `AcquisitionFailed`. Existing tests cover the inverse direction: an acquired snapshot handle blocks subsequent writes and renames. The test still needs exact-head Windows CI execution. Compatibility failures from editors, indexers, antivirus/filter drivers, sync clients, and other handles remain expected behavior and should be surfaced as acquisition failures.

### F-06 — Windows uses handle-derived 128-bit file identity [Implementation added; approval semantics remain open]

The adapter now calls `GetFileInformationByHandleEx` with `FileIdInfo` (class 18) for every opened root/directory/final-file handle. Its identity value contains the 64-bit volume serial and full 128-bit file identifier. The manually declared `FILE_ID_INFO` layout has compile-time x64 size/alignment/offset assertions. There is **no fallback** to the legacy 32-bit volume serial + 64-bit file index: if the filesystem or OS cannot provide `FileIdInfo`, acquisition fails closed. Microsoft documents the `FileIdInfo` information class as unsupported before Windows 8 / Windows Server 2012, so older Windows versions are outside the adapter's supported baseline.

A Windows-native test checks that repeated opens of the same file return the same identity and distinct files on the same volume have distinct 128-bit IDs. The exact-head Windows job must execute this test.

This improves per-computer handle identity but does **not** make an approval identifier globally unique, permanent, or safe across volume reformat, restore, clone, file-ID reuse, or filesystem migration. Approval records must bind a fresh handle-derived identity to workspace/policy/action and content digest, and enforcement must reacquire the target and compare identity plus digest immediately before the operation. Never trust a serialized old file ID as authorization by itself.

### F-07 — Windows root admission uses an explicit handle-bound NTFS allowlist [Implementation added; broader matrix remains open]

After validating the canonical volume-GUID path and performing the preliminary fixed-volume check, the adapter opens the root and queries its filesystem name with `GetVolumeInformationByHandleW` using that retained root handle. Only case-insensitive `NTFS` is admitted. Query failure, empty/unterminated or invalid UTF-16 output, and every other filesystem name fail closed. The filesystem allowlist decision is therefore handle-bound; the preceding `GetDriveTypeW` fixed-volume classification remains a path-based pre-open gate and should not be described as handle-bound evidence.

A Windows-native test checks that the CI temporary workspace volume reports NTFS and is admitted. Pure decoder/allowlist tests reject malformed output and names including ReFS, FAT32, and exFAT. This establishes coverage only for the Windows CI runner's NTFS volume; it does not validate a real ReFS/FAT/exFAT volume or a secondary-volume mounted-folder boundary. Before expanding the allowlist, add dedicated native tests for each filesystem's file IDs, reparse semantics, hard links, sharing behavior, rename/mount semantics, and metadata behavior.

### F-08 — macOS descriptor-relative traversal is appropriately component-wise, but native filesystem validation remains [Medium]

The adapter opens each directory component relative to a retained descriptor with `O_DIRECTORY | O_NOFOLLOW`, then opens the final file with `O_NOFOLLOW | O_NONBLOCK`. Apple's `open(2)` documentation defines `O_NOFOLLOW` as refusing to follow a final-component symlink; opening one component per `openat` call is therefore important and must be preserved.

The adapter checks `st_dev` for descendants, which rejects different-device mount crossings. Validate this behavior on the supported APFS/HFS+ configurations and explicitly document APFS firmlinks, network filesystems, removable volumes, and other filesystems as supported or unsupported based on native tests—not assumptions.

### F-09 — Snapshot metadata comparisons are not atomic snapshots [Informational, applies to all]

The adapters compare identity/size/link/timestamps before and after bounded reads. This can detect many concurrent modifications but does not freeze content or prove that every intermediate byte came from one atomic version under all filesystem semantics.

Continue to treat the digest as binding the returned bytes to the returned snapshot record only. Approval enforcement must reacquire/revalidate the target immediately before writing or execution; it must not rely on an old snapshot as a lock.

### F-10 — macOS retained intermediate descriptors do not prove workspace ancestry [Critical: security-sensitive capture blocked]

The macOS adapter opens each intermediate directory relative to the retained parent with `openat(O_DIRECTORY | O_NOFOLLOW)`, verifies directory type and `st_dev`, then uses that retained descriptor for the next component. This blocks symlink traversal and cross-device descent, but it does not prove that the opened directory remains beneath the retained workspace root after acquisition.

A same-volume rename can move an already-open intermediate directory outside the selected workspace without invalidating its descriptor. The later `openat(parent, leaf)` can still resolve and read a file from that moved-out directory. `O_NOFOLLOW` does not prevent directory moves; `st_dev` proves device equality, not ancestry; final-file before/after metadata checks do not detect a parent-directory move.

PR #56's deterministic symlink-swap test does not cover this case: it moves the directory to another name inside the workspace before installing a symlink. It does not pause after descriptor acquisition and move that already-open directory outside the workspace.

**Required:** add a deterministic pause-after-open / same-volume rename-out / resume test and prove that no outside sentinel bytes or snapshot are returned. Implement a genuinely race-resistant ancestry/confinement primitive, or keep macOS snapshot capture unavailable for security-sensitive workspace confinement and narrow the claim. Do not rely on path-prefix checks or `F_GETPATH` reconstruction as a proof. This is a blocker, not merely an APFS/HFS+ compatibility test.

## Platform API notes

| Platform | Current primitive | Required support baseline / caveat |
|---|---|---|
| Linux | `openat2` with `BENEATH`, `NO_SYMLINKS`, `NO_MAGICLINKS`, `NO_XDEV` for descendants | Linux 5.6+; no fallback; descendant mount and bind-mount crossings are rejected |
| macOS | component-wise `openat` with `O_NOFOLLOW` | native APFS/HFS+ and mount behavior still require testing |
| Windows | `CreateFileW` for volume root; `GetVolumeInformationByHandleW` on the retained root handle admits NTFS only; `NtCreateFile` with `RootDirectory` and `OBJ_DONT_REPARSE` for descendants | `GetDriveTypeW` remains a preliminary path-based fixed-volume gate; manually declared FFI requires independent ABI review; real secondary-volume and non-NTFS fixtures remain pending |

## Required implementation/review order

1. Run PR #63 bind-mount and distinct-filesystem mount tests on a privileged Linux VM; hosted CI may lack mount privileges.
2. F-02 exact Linux byte-count validation is implemented by PR #62.
3. F-03 Windows ABI/layout assertions and the x64-only target gate are implemented by PR #64; independent SDK-header review remains.
4. Complete F-04/F-05 native Windows reparse and sharing tests, including a real second-volume mount point; PR #65 adds pre-existing sharing-conflict coverage.
5. F-06 now uses `FILE_ID_INFO`; define approval freshness/digest semantics and test supported filesystems.
6. F-07 now admits NTFS only; add native tests before considering ReFS or other filesystems.
7. Complete F-08 native macOS filesystem/mount matrix.
8. Re-run the complete CI matrix and update the roadmap with exact run IDs and platforms actually tested.

## References

- Linux `openat2(2)`: https://man7.org/linux/man-pages/man2/openat2.2.html
- Linux `RESOLVE_NO_XDEV` semantics and bind-mount caveat: https://manpages.ubuntu.com/manpages/noble/man2/openat2.2.html
- Microsoft `OBJECT_ATTRIBUTES` and `OBJ_DONT_REPARSE`: https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes
- Microsoft `CreateFileW`, reparse-point opening: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
- Microsoft `GetVolumeInformationByHandleW`, handle-bound volume/filesystem query and minimum supported client: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew
- Microsoft file sharing semantics: https://learn.microsoft.com/en-us/windows/desktop/FileIO/creating-and-opening-files
- Apple `open(2)`, `O_NOFOLLOW`: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/open.2.html
- Apple `stat(2)`, device and inode metadata: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/stat.2.html

## Review disposition

**Do not approve the snapshot stack for merge yet.** The review found actionable hardening work and policy decisions, but no claim is made here that the adapters are exploitable or that the native APIs fail. Resolve the findings, add the native tests, and obtain an independent review of the Windows FFI and cross-platform mount policy before changing PR readiness.


## PR #67 exact-current-head review and inherited FILE_ID_INFO remediation — 2026-12-07

- Re-fetched PR #67 at source head `dd72dd9f8b5f01f7c30a911a95a7bf62c23213eb`, declared base `f79c1c381ce0ac2657373b0ad7927c103bd885be`; PR remains open/draft and GitHub reports mergeable=false. The live PR #66 parent is `f6687262e6040fe300e3a04e82b1f9cd47c7b24e`; compare is 11 ahead / 5 behind, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`.
- The branch's NTFS implementation is correctly handle-bound for the filesystem allowlist: it acquires and validates the volume root handle, calls `GetVolumeInformationByHandleW` on that retained handle, decodes the returned UTF-16 name, and admits only case-insensitive `NTFS`. Query failure, empty/unterminated output and invalid UTF-16 fail closed. The `GetDriveTypeW` fixed-volume classification remains a preliminary path-based check; the actual filesystem allowlist decision is handle-bound.
- The native test verifies the hosted CI workspace volume reports NTFS. Pure helper tests reject ReFS, FAT32 and exFAT, and decoder tests reject empty, unterminated and invalid UTF-16. No real non-NTFS volume fixture is present; do not claim native ReFS/FAT/exFAT validation.
- **Inherited regression found and remediated in this PR branch:** the branch was based on the pre-sentinel PR #66 tree, so its `query_file_identity()` still constructed `WindowsFileIdentity` directly from `FILE_ID_INFO.file_id`. This omitted PR #66's newer all-zero/all-`0xFF` sentinel rejection. Ported `WindowsRootError::InvalidFileIdentity`, `validate_file_id()`, validation before identity construction, and deterministic tests for zero, all-ones and ordinary values. Source commit: `dd72dd9f8b5f01f7c30a911a95a7bf62c23213eb`. No legacy file-index fallback was introduced.
- Exact-head `pull_request` and `push` workflow lookups returned no runs for `dd72dd9f8b5f01f7c30a911a95a7bf62c23213eb`; combined commit status returned no statuses. Earlier PR #67 runs on `bcaaa1d...` / `bbbbe848...` and earlier PR #66 runs do not validate this new source commit.
- The current branch remains 11 ahead / 5 behind the live PR #66 parent, diverged; GitHub reports non-mergeable. A git-enabled graph and resolved-tree audit is required to reconcile the stack and verify all parent-side fixes. The sentinel validation was explicitly ported so it is not lost in this branch tree.
- No formal review submissions or inline review threads are present. Independent Windows SDK/FFI/API review remains pending. The remaining pre-open `GetDriveTypeW` path-based volume-type check should be assessed against the supported threat model; it is distinct from the handle-bound filesystem allowlist.
- Disposition: NTFS handle-bound admission reviewed; inherited file-ID sentinel gap fixed in source; scoped review complete but acceptance blocked pending exact-head Rust/Contract CI, ancestry reconciliation, real secondary-volume/mounted-folder coverage, broader native filesystem evidence and independent review. Keep PR #67 draft/open; no merge/close/rebase/cherry-pick/force update/branch deletion.


## PR #67 current-head review refresh — handle-bound NTFS allowlist — 2026-12-09

- Re-fetched PR #67 at current documentation-inclusive head `2af0ee11de3c3ecacf948ccd0961b94e1f4cf93f`. Its latest commit changes only `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md`; the implementation source remains at reviewed source head `433bc37556f3b2de48f8cef0b0e4452c42530102`, source blob `393c42c526ac80dce950d10e0937da8b1698369c`.
- Re-reviewed the complete four-path PR diff and the current Windows root adapter. The flow validates the canonical volume-GUID form, performs the preliminary `GetDriveTypeW` fixed-volume check, opens the root, wraps the returned handle in owned `File`, checks handle-derived directory identity, and then calls `GetVolumeInformationByHandleW` on that same retained handle. Only case-insensitive `NTFS` is accepted. Query failure and malformed/empty/unterminated UTF-16 output fail closed. The branch also carries PR #66's `FILE_ID_INFO` zero/all-`0xFF` sentinel rejection; no legacy file-index fallback is present.
- Checked the FFI signature and API contract against Microsoft's `GetVolumeInformationByHandleW` documentation: the handle, optional output pointers, filesystem-name buffer and buffer length match the documented call shape; the API is exported by Kernel32 and lists Windows Vista as its minimum supported desktop client. The implementation's 64-WCHAR buffer is below the documented MAX_PATH+1 maximum and is sufficient for the NTFS name being admitted. Microsoft also documents SMB volume-management calls as unsupported; this branch's fixed-volume/NTFS policy does not claim SMB support. ReFS support by the API does not imply project support: the code intentionally rejects it. Reference: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew.
- Scoped review found no new direct defect in the allowlist implementation or inherited file-ID sentinel validation. The documentation previously named the path-based `GetVolumeInformationW`; corrected it to the actual handle-bound `GetVolumeInformationByHandleW` call and clarified that `GetDriveTypeW` remains a separate pre-open path-based fixed-volume check.
- Tests cover NTFS admission on the hosted Windows CI volume, helper rejection of ReFS/FAT32/exFAT names, and empty/unterminated/invalid UTF-16 decoder inputs. They do not exercise a real non-NTFS volume or a real secondary-volume mounted-folder traversal. Keep NTFS as the only admitted filesystem and retain both native-coverage gaps.
- Exact-head Rust Core Tests and Contract Validation lookups returned no runs for source head `433bc37556f3b2de48f8cef0b0e4452c42530102`; current docs-inclusive head `2af0ee11de3c3ecacf948ccd0961b94e1f4cf93f` also has no pull-request, push or workflow-dispatch runs and no commit status contexts. No exact-head CI pass is claimed. Formal review submissions: 0; inline review threads: 0; independent Windows SDK/FFI review remains absent.
- Declared-base compare against `f79c1c381ce0ac2657373b0ad7927c103bd885be` is 15 ahead / 0 behind with exact merge base. Current live PR #66 parent head is `3b5c1f6987003415e3a2ac55fcbbcfb91acda222`; compare against that head is 15 ahead / 10 behind and diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. GitHub reports PR #67 `mergeable=false`. A Git-enabled unique-commit and full resolved-tree audit is still required; do not rebase, merge, cherry-pick, retarget or force-update based on REST ahead/behind counts.
- **Disposition:** scoped source review complete with no new direct defect confirmed; exact-head CI, live-parent ancestry/resolved-tree reconciliation, real secondary-volume/non-NTFS native coverage and independent Windows SDK/FFI review remain blockers. Keep PR #67 open/draft and the adapter test-only/fail-closed. No PRs merged/closed and no branches deleted.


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

## PR #67 exact-current-head review refresh — NTFS-only Windows filesystem admission — 2026-12-10

- Re-fetched PR #67 at exact current head `b5e83827a53e0af5abe903cf5291fc5c2a6648e2`, reviewed all four changed paths, the full source patch, current Windows adapter and existing security review.
- The implementation validates canonical volume-GUID syntax, performs a preliminary path-based `GetDriveTypeW` fixed-volume check, opens/owns the root handle, checks handle-derived directory identity, then obtains the filesystem name through `GetVolumeInformationByHandleW` on that same retained root handle. Only case-insensitive NTFS is admitted. Query/API failure, empty/unterminated output, invalid UTF-16 and non-NTFS names fail closed.
- Current implementation source blob remains `393c42c526ac80dce950d10e0937da8b1698369c`. The branch carries the inherited FILE_ID_INFO zero/all-0xFF sentinel rejection and no legacy file-index fallback. No new direct source defect was confirmed in this scoped review.
- Coverage is deliberately described narrowly: hosted Windows tests verify NTFS on the CI runner and pure helpers reject ReFS/FAT32/exFAT and malformed UTF-16. No real non-NTFS volume or secondary-volume mounted-folder traversal has been proven. The pre-open path-based `GetDriveTypeW` fixed-volume check remains a distinct threat-model gate.
- Exact-current-head Rust Core Tests and Contract Validation lookups returned no runs for `pull_request`, `push` or `workflow_dispatch`. **Exact-head CI is UNVERIFIED**; older runs do not validate this SHA.
- Live PR #66 parent head `9789a71dfc1d9578c61a9ebfda08362e37949b0a`; compare #66 -> #67 is **20 ahead / 14 behind**, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. GitHub reports PR #67 non-mergeable. Git-enabled ordered-parent, unique-commit and resolved-tree audit is mandatory.
- Formal review submissions: 0; inline review threads: 0; independent Windows SDK/FFI review remains absent. Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/67#issuecomment-7587430805.
- **Disposition:** keep PR #67 open/draft, NTFS-only and fail-closed. Do not claim ReFS/FAT/exFAT support or perform merge/close/rebase/retarget/force-update/branch deletion. Remaining gates are exact-head cross-platform/Contract CI, real secondary-volume/mountpoint coverage, feasible native non-NTFS evidence, ancestry/resolved-tree reconciliation and independent Windows-native review.

## PR #67 exact-live-head review refresh — handle-bound NTFS admission — 2026-12-10

- Re-fetched PR #67 at docs-inclusive head `9a96e99a12fab0c56afb4bff9764191c50a9ecf7`; reviewed all four changed paths and source blob `393c42c526ac80dce950d10e0937da8b1698369c`.
- Source remains unchanged. The root path is canonical-volume-GUID checked and passes a preliminary path-based `GetDriveTypeW` fixed-volume check; the root is then opened/owned, handle identity validated, and filesystem name queried through `GetVolumeInformationByHandleW` on that same retained handle. Only case-insensitive NTFS is admitted; query failure, empty/unterminated or invalid UTF-16 and unsupported names fail closed.
- Inherited FILE_ID_INFO zero/all-0xFF sentinel rejection remains. Pure helpers reject ReFS/FAT32/exFAT and malformed UTF-16; hosted Windows coverage establishes only the runner's NTFS volume, not a real non-NTFS volume. No new direct source defect was confirmed.
- Exact-head Rust Core Tests and Contract Validation returned no runs for `pull_request`, `push` or `workflow_dispatch`. **Exact-head CI is UNVERIFIED**.
- Live PR #66 parent head `6849135914ed13141813e618128b0e23ad70efe4`; compare #66 -> #67 **21 ahead / 15 behind**, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. PR #67 still declares stale base `f79c1c...` and is non-mergeable. Git-enabled ordered-parent/unique-commit/resolved-tree audit is required.
- Formal reviews: 0; inline threads: 0; independent Windows SDK/FFI review absent. Preliminary path-based `GetDriveTypeW` remains a separate threat-model gate; real secondary-volume boundary coverage is on PR #70 but not integrated into this branch's resolved tree.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/67#issuecomment-7587548955.
- **Disposition:** keep PR #67 open/draft, NTFS-only and fail-closed. No merge/close/rebase/retarget/cherry-pick/force-update/branch deletion.


## PR #67 exact-current-head review refresh — Windows NTFS-only admission — 2026-12-10

- Current PR head before this note: `c6a41643c3ee42176a527523d471d756100b2063`. Compared with prior reviewed docs head `9a96e99a12fab0c56afb4bff9764191c50a9ecf7`, the only unique delta is this 11-line documentation update; Windows source blob remains `393c42c526ac80dce950d10e0937da8b1698369c`.
- Reconfirmed the source decision sequence: validate canonical volume-GUID syntax; perform the preliminary `GetDriveTypeW` fixed-volume filter; open and retain the root handle; inspect handle identity; query filesystem name from that exact handle using `GetVolumeInformationByHandleW`; admit only case-insensitive NTFS. Query failure, empty/unterminated output, invalid UTF-16 and non-NTFS names fail closed. There is no path-based filesystem-name query or fallback.
- Reconfirmed inherited 128-bit `FILE_ID_INFO` validation rejects all-zero and all-`0xFF` sentinel IDs. The pure allowlist tests reject ReFS/FAT32/exFAT, but no real non-NTFS volume fixture or secondary-volume mounted-folder test is integrated into this branch. The fixed-volume `GetDriveTypeW` precheck remains a separate path-based classification gate; do not describe it as handle-bound. Its necessity and threat-model role still need explicit independent review.
- No new direct source defect was confirmed in this documentation-only successor. The supported claim remains NTFS-only on the tested hosted Windows environment; it does not establish other filesystem support.
- Exact-head `pull_request`, `push`, and `workflow_dispatch` lookups for `c6a4164...` returned no runs; combined status has no contexts. **Exact-head Rust Core Tests and Contract Validation remain UNVERIFIED.**
- Live parent PR #66 head is `6849135914ed13141813e618128b0e23ad70efe4`; compare #66 -> #67 is **22 ahead / 15 behind**, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. Compare to main is 205 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. PR #67 remains open/draft/non-mergeable. Git-enabled ordered-parent/unique-commit/resolved-tree audit remains mandatory.
- Formal reviews: 0; inline review threads: 0; independent Windows SDK/FFI review absent. Inherited `NtCreateFile`/`OBJ_DONT_REPARSE`, IOSB/NTSTATUS and macOS F-10 gates remain.

**Disposition:** exact-current-head scoped review complete; no new source defect confirmed. Keep PR #67 open/draft, NTFS-only and fail-closed. Do not claim ReFS/FAT/exFAT support or merge readiness. Exact-head CI, real native filesystem/mount fixtures, independent Windows-native review and parent/resolved-tree reconciliation remain required. No PR state or branch history changed.

## PR #67 exact-current-head review refresh — NTFS-only Windows filesystem admission — 2026-12-10

- Re-fetched PR #67 at docs-inclusive head `424a9b43408d12ac0d365e5870d391d4054ef746`; source blob remains `393c42c526ac80dce950d10e0937da8b1698369c`. Reviewed all four changed files and the current root-admission flow.
- The code validates canonical volume-GUID syntax, performs a preliminary path-based `GetDriveTypeW == DRIVE_FIXED` check, opens/owns the root handle, validates directory/handle identity, then queries filesystem name through `GetVolumeInformationByHandleW` on that same retained handle. Only case-insensitive NTFS is admitted; query failure, empty/unterminated output, invalid UTF-16 and non-NTFS names fail closed.
- Inherited FILE_ID_INFO sentinel validation remains present; there is no legacy file-index fallback. Tests cover helper-level ReFS/FAT32/exFAT rejection, malformed UTF-16 and the hosted Windows runner's NTFS volume. No real non-NTFS volume or secondary-volume mounted-folder traversal is proven. Keep the allowlist NTFS-only.
- No new direct defect was confirmed in the scoped allowlist change. The preliminary path-based `GetDriveTypeW` check remains a separate pre-open threat-model gate, not handle-bound evidence.
- Exact-head Rust Core Tests and Contract Validation lookups returned no runs for `424a9b43408d12ac0d365e5870d391d4054ef746`; exact-head CI is **UNVERIFIED**.
- Live parent PR #66 head `6849135914ed13141813e618128b0e23ad70efe4`; compare is **23 ahead / 15 behind**, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. GitHub reports non-mergeable. Git-enabled ordered-parent/unique-commit/resolved-tree audit remains mandatory.
- Formal reviews: 0; inline threads: 0; independent Windows SDK/FFI review and real secondary-volume/non-NTFS evidence remain outstanding.

**Disposition:** scoped review refreshed; keep PR #67 open/draft, NTFS-only and fail-closed. Do not merge, close, rebase, retarget, force-update or delete the branch. PR discussion comment ID: 7590504826



## PR #67 exact-current-head review refresh — NTFS-only admission — 2026-12-10

- Reviewed PR #67 at current code/docs head `0cd758ffa1539119c5aa58bbdf3e82a431aa86e4`, all four changed paths and Windows source blob `393c42c526ac80dce950d10e0937da8b1698369c`.
- The root is opened and retained before the filesystem decision. `GetVolumeInformationByHandleW` receives that retained handle; only case-insensitive NTFS is admitted. API failure, empty/unterminated output, invalid UTF-16 and non-NTFS names fail closed. The inherited 128-bit FILE_ID_INFO zero/all-0xFF sentinel rejection remains. No direct source defect was confirmed in this scoped review.
- Microsoft documents `GetVolumeInformationByHandleW` as obtaining filesystem/volume information from the supplied file handle (Windows Vista / Server 2008 minimum): https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew.
- Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**; no pull_request run was returned for this SHA. Do not reuse historical runs on older heads.
- The hosted Windows test establishes the runner's NTFS volume only. No real ReFS/FAT/exFAT fixture or secondary-volume mounted-folder traversal is proven in this branch. Keep the allowlist NTFS-only.
- The preliminary `GetDriveTypeW` fixed-volume classification remains a path-based pre-open gate. The filesystem-name decision itself is handle-bound; the full admission sequence must not be described as wholly handle-bound. Its necessity and threat-model role need independent acceptance.
- Live parent PR #66 head: `6849135914ed13141813e618128b0e23ad70efe4`. Compare: 24 ahead / 15 behind, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`; GitHub reports non-mergeable. A Git-enabled ordered-parent, unique-commit and resolved-tree audit is still required.
- Formal review submissions: 0; inline review threads: 0; independent Windows SDK/FFI review absent.

**Disposition:** scoped review complete; no direct source defect confirmed. Keep PR #67 open/draft, NTFS-only and fail-closed. Do not merge or rewrite history until exact-head CI, native coverage, independent review and ancestry reconciliation are complete.


## PR #67 exact-current-head review refresh — NTFS allowlist and retained-root handle — 2026-12-11

- Current PR head reviewed: `63454b038441796177afd5d34a490364b549528b`; compared with prior reviewed head `424a9b43408d12ac0d365e5870d391d4054ef746`, the two-commit delta is documentation-only. Windows source blob remains `393c42c526ac80dce950d10e0937da8b1698369c`; workflow blob remains `fdcc6d6fde882b69993c27ea6a3762153d57ef9f`.
- Rechecked current source: canonical volume-GUID validation; preliminary path-based `GetDriveTypeW == DRIVE_FIXED`; root handle acquisition/retention; directory identity validation; `GetVolumeInformationByHandleW` invoked with the retained root handle; case-insensitive NTFS-only admission; failure for API error, empty/unterminated filesystem name, invalid UTF-16 and non-NTFS values. No path-based filesystem-name lookup or weaker fallback is used for the allowlist decision.
- Rechecked `FILE_ID_INFO` 128-bit identity validation: all-zero/all-0xFF sentinel IDs return `InvalidFileIdentity`; no `BY_HANDLE_FILE_INFORMATION` fallback. Tests cover sentinel values, valid IDs, NTFS case-insensitivity, ReFS/FAT32/exFAT rejection and malformed filesystem-name buffers. No new direct defect found in this documentation-only current-head delta or source review refresh.
- Threat-model qualification: `GetDriveTypeW` remains a preliminary path-based pre-open fixed-volume filter; only the filesystem-name allowlist decision is handle-bound. Independent review must decide whether this pre-open classification creates an exploitable TOCTOU or is acceptable as a conservative gate. Do not call the entire admission chain wholly handle-bound.
- Exact-head Rust Core Tests and Contract Validation for `63454b038441796177afd5d34a490364b549528b`: no `pull_request`/`push` runs or combined status contexts were returned; **exact-head CI unverified**. Historical passing runs do not transfer to this head.
- Live PR #66 parent is `6849135914ed13141813e618128b0e23ad70efe4`; compare PR #67 vs #66 is 25 ahead / 15 behind, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. Against main: 208 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. Git-enabled ordered-parent, unique-commit and resolved-tree audit remains required.
- PR #70 now contains real secondary-NTFS mount-boundary and selected-mounted-folder-root tests, but it remains a separate divergent branch. Do not infer those tests are integrated into PR #67's resolved tree. No real ReFS/FAT/exFAT volume fixture is proven; supported admission remains NTFS-only.
- Formal reviews: 0; inline review threads: 0; independent Windows SDK/FFI/security review absent. Keep PR #67 open/draft, NTFS-only and fail-closed; no merge/close/rebase/retarget/force update/branch deletion.


## PR #67 exact-live-head / live-parent refresh — handle-bound NTFS allowlist — 2026-12-11

Reviewed PR #67 docs-inclusive head `85d3048f8f4bda596aef31d4a86d027718cb42ae`; source blob `393c42c526ac80dce950d10e0937da8b1698369c` is unchanged from previously reviewed source head `63454b038441796177afd5d34a490364b549528b`. The intervening unique commits are documentation-only.

- Root acquisition still performs canonical volume-GUID validation, a preliminary path-based fixed-volume `GetDriveTypeW` check, then opens/retains the root handle, checks directory/reparse/identity metadata, queries filesystem name with `GetVolumeInformationByHandleW` on that same handle, and admits only case-insensitive `NTFS`.
- The FFI declaration's parameter shape and use were checked against Microsoft Learn: `GetVolumeInformationByHandleW` accepts a file handle and returns information for the associated volume; optional output pointers may be null, output buffer lengths are in WCHARs, and BOOL nonzero/zero indicates success/failure. The implementation uses a writable 64-WCHAR buffer and fails closed on API failure.
- UTF-16 decoding rejects empty, unterminated and invalid sequences. Unsupported names (including ReFS, FAT32 and exFAT) are rejected by the allowlist. Tests cover a real NTFS runner, pure allowlist decisions, malformed output, canonical volume-GUID paths and junction/mounted-folder boundaries. There is no real non-NTFS volume fixture on this branch.
- No new direct source defect was confirmed. The path-based `GetDriveTypeW` remains a preliminary classification rather than proof of the filesystem or local-volume identity; independent threat-model review remains necessary.
- Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**: no `pull_request`/`push` runs or combined status contexts for `85d3048...`. Formal reviews/threads: 0; independent Windows SDK/FFI approval absent.
- Live PR #66 head `7ea1f25a0700b0000d78990fa6df2b9b2cc5a548`; compare #66 -> #67 is 27 ahead / 17 behind, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. PR #67 remains open/draft/non-mergeable.
- PR #70 remains a separate divergent branch: 47 ahead / 24 behind relative to #67, merge base `468a248f26b3a4c8c989739caa570db1ba7bf285`. Its current source still calls path-based `GetVolumeInformationW` before root acquisition and therefore does not integrate the handle-bound NTFS allowlist. The real-volume fixture is complementary but must be combined only after Git-enabled resolved-tree review.

**Disposition:** scoped current-source review refreshed; no new direct defect confirmed. Exact-head CI, real non-NTFS coverage, PR #70 integration, Git-enabled resolved-tree reconciliation and independent native approval remain open. Keep PR #67 draft/open; no merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #67/#69/#70 reconciliation checkpoint — 2026-12-11

- Refreshed live PR heads: #67 `12b214195132bfeb0bdc0d48ac9dc04be7fbd82b`; #69 `7f83e904120e55f480af850c91b63e4c1caf251e`; #70 `54532637d2444fe77d41bd471425a88576fbc678`. All remain open/draft/non-mergeable.
- Reconfirmed the required final tree must include three distinct pieces: (1) PR #67's retained-root-handle `GetVolumeInformationByHandleW` NTFS-only allowlist; (2) PR #69's APFS sparse-image backing-attachment discovery by `hdiutil info -plist`, detach of matching devices regardless of mount state, post-detach attachment absence check, separate mountpoint absence check and preserve-on-unknown-state cleanup; (3) PR #70's real secondary-NTFS VHDX/mountpoint boundary test and fail-closed Windows teardown.
- Current integration defects remain: #70's Windows source uses path-based `GetVolumeInformationW`, not #67's handle-bound allowlist; #70's macOS cleanup is stale relative to #69's latest plist-based attachment-state validation. No evidence from the available REST/patch data establishes those changes in a single resolved tree.
- Exact-head Actions lookup and combined commit status returned no runs/contexts for all three current heads. **Exact-head CI unverified**. Formal reviews and inline threads: 0 for all three. Independent Windows SDK/FFI and macOS-native security review remain absent.
- GitHub reports all three PRs non-mergeable. Safe reconciliation requires Git-enabled ordered-parent, unique-commit and resolved-tree audit; REST compare counts are not sufficient to guide rebase/cherry-pick. No history or PR state was changed.
- Disposition: keep all three PRs open/draft. No new source defect confirmed in this reconciliation-only pass; acceptance remains blocked on resolved-tree integration, exact-head CI, Windows/macOS native independent review, Windows attachment-state verification and the inherited macOS F-10 same-volume rename-out confinement issue.

## PR #67 exact-live-head scoped review — handle-bound NTFS allowlist — 2026-12-14

- Re-fetched PR #67 at source/live head `7efebe853b3d95b079bf8464cf6d5123d3d8d1de`; branch `security/windows-ntfs-allowlist`; open/draft/non-mergeable. Reviewed all four changed paths: `core/loco-core/src/windows_root_handle.rs`, the development roadmap, this native API review, and `docs/security/WINDOWS_NATIVE_ROOT_PROTOTYPE.md`.
- The unique source delta declares `GetVolumeInformationByHandleW` and queries the filesystem name from the already-acquired retained root handle. The root handle is acquired and its directory/FILE_ID_INFO identity checked before the filesystem allowlist decision. Only case-insensitive `NTFS` is admitted; API failure, empty/unterminated output, invalid UTF-16 and non-NTFS names fail closed. No path-based filesystem-name query or fallback is introduced.
- Tests cover NTFS on the hosted Windows volume, pure allowlist rejection for ReFS/FAT32/exFAT, malformed/empty/unterminated UTF-16 decoder output, and inherited FILE_ID_INFO sentinel rejection. No real non-NTFS volume or real secondary-volume mounted-folder traversal fixture is present. Do not claim those native cases validated.
- **No new direct defect was confirmed in the scoped handle-bound allowlist change.** Residual threat-model boundary: `GetDriveTypeW` remains a preliminary path-based fixed-volume check before root acquisition; it is distinct from the actual handle-bound filesystem-name decision. The support policy must not describe this preliminary classification as handle-bound proof. Keep the allowlist NTFS-only until native tests justify expansion.
- Exact-head Rust Core Tests and Contract Validation lookups for `7efebe853b3d95b079bf8464cf6d5123d3d8d1de` returned no pull_request/push runs; combined status has no contexts. **Exact-head CI and Windows-native execution are UNVERIFIED.**
- PR #67 declares base SHA `f79c1c381ce0ac2657373b0ad7927c103bd885be`; live PR #66 docs-inclusive head is `71a93734ac8fcc86ddec38f9897d3ce847eab987`. Compare live #66 -> source #67 is diverged **30 ahead / 20 behind**, merge base `f79c1c...`. GitHub reports non-mergeable. Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation is required before any ancestry repair.
- Formal review submissions: 0; inline review threads: 0; independent Windows SDK/FFI review absent. The `GetDriveTypeW` preliminary gate needs explicit threat-model disposition; secondary-volume mounted-folder evidence, non-NTFS native rejection, `OBJ_DONT_REPARSE`, IOSB/NTSTATUS and inherited macOS F-10 gates remain open.

**Disposition:** scoped exact-live-head source review complete with no new direct defect confirmed. Keep PR #67 draft/open pending exact-head CI, real secondary-volume/mount tests, fixed-volume precheck threat-model disposition, independent Windows SDK/FFI review and live-parent resolved-tree reconciliation. No source, PR state, base or branch history changed.
