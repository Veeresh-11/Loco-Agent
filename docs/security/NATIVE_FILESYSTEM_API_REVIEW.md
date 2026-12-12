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

### F-07 — Windows root admission uses an explicit NTFS allowlist [Implementation added; broader matrix remains open]

The Windows root gate now queries the filesystem name with `GetVolumeInformationW` after confirming the volume is fixed and the root path is a canonical volume-GUID path. Only `NTFS` is admitted. ReFS, FAT/exFAT, unknown filesystems, and query failures are rejected; there is no compatibility fallback. The allowlist is intentionally narrow because this adapter's handle-relative traversal, reparse, sharing, file-ID, and hard-link behavior has not yet been validated across other filesystems.

A Windows-native test checks that the CI temporary workspace volume reports NTFS and is admitted. This establishes coverage only for the Windows CI runner's NTFS volume. It does not validate ReFS or other filesystems. Before expanding the allowlist, add dedicated native tests for each filesystem's file IDs, reparse semantics, hard links, sharing behavior, rename/mount semantics, and metadata behavior.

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
| Windows | `CreateFileW` for volume root; `NtCreateFile` with `RootDirectory` and `OBJ_DONT_REPARSE` for descendants | manually declared FFI requires ABI gates; fixed-volume admission is not yet a filesystem allowlist |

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
- Microsoft file sharing semantics: https://learn.microsoft.com/en-us/windows/desktop/FileIO/creating-and-opening-files
- Apple `open(2)`, `O_NOFOLLOW`: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/open.2.html
- Apple `stat(2)`, device and inode metadata: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/stat.2.html

## Review disposition

**Do not approve the snapshot stack for merge yet.** The review found actionable hardening work and policy decisions, but no claim is made here that the adapters are exploitable or that the native APIs fail. Resolve the findings, add the native tests, and obtain an independent review of the Windows FFI and cross-platform mount policy before changing PR readiness.


## Follow-up finding — macOS filesystem admission (2026-11-23)

The macOS adapter now queries the filesystem type from the retained workspace-root descriptor with `fstatfs`. Only the exact filesystem name `apfs` is admitted. A failed query, invalid filesystem-name encoding, or any other filesystem name fails closed. This avoids treating the existing `st_dev` descendant check as proof that every filesystem has been reviewed.

The native macOS test asserts that the hosted CI temporary workspace reports APFS and that the adapter admits that root. The result is limited to the filesystem actually used by that runner. It does not validate HFS+, network or removable filesystems, APFS firmlinks, or mount arrangements not exercised by the test. Descendant directory and final-file device checks remain the mount-boundary control; native tests are still required to establish their behavior for supported APFS mount configurations.

**Disposition:** APFS is the only admitted macOS filesystem baseline in this prototype. Do not expand the allowlist without filesystem-specific native tests and review. This change remains a read-only snapshot prototype and does not provide atomic file-content snapshots.


## PR #68 scoped review result — macOS APFS-only root admission (2026-12-05)

- Reviewed PR #68 exact source diff at head `b15e48ec836b7713e90d461f00d2010544265d44`, branch `security/macos-apfs-filesystem-admission`, based on PR #67 head `468a248f26b3a4c8c989739caa570db1ba7bf285`. Compare reports **4 ahead / 0 behind**, clean ancestry relative to the declared base. PR remains open/draft; GitHub reports mergeable false.
- The macOS adapter queries filesystem type with `fstatfs` on the retained root descriptor after component-wise no-follow acquisition. It admits only the exact `apfs` name and fails closed on query/encoding errors or other filesystems. The existing descendant `st_dev` checks remain. The APFS-specific test is compiled only with the macOS adapter, and the target-specific `libc` dependency supports the production `fstatfs` call; the existing dev-dependency remains separately scoped for tests.
- Scoped review found no defect in this 27-line implementation/test delta. The implementation deliberately does not admit HFS+, network/removable filesystems or unvalidated APFS arrangements. It does not resolve APFS firmlink semantics or prove all APFS mount boundaries; those remain separate native validation requirements. Snapshot metadata comparison is still best-effort, not atomic.
- Exact-head Rust Core Tests run `45184396095` passed macOS, Windows and Ubuntu jobs; the macOS job executed the core unit-test step containing the APFS-root test. Contract Validation run `45184396003` passed. No formal review approvals or inline review threads were returned.
- This is a scoped source review, not independent macOS security approval. Keep PR #68 draft/open pending firmlink/mount-boundary evidence, independent review and the broader stack gates.


## PR #68 current-head scoped review — macOS APFS-only root admission (2026-12-07)

- Re-fetched PR #68 exact head `d8efb1841a141319317987746e2e9fbdbc2914ec`, declared base `468a248f26b3a4c8c989739caa570db1ba7bf285` (PR #67 historical head). PR remains open/draft and GitHub reports mergeable=false. Declared-base comparison is 5 ahead / 0 behind; live PR #67 branch is `433bc37556f3b2de48f8cef0b0e4452c42530102`; comparison is 5 ahead / 10 behind, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`.
- The unique macOS implementation queries `fstatfs` on the retained root descriptor after component-wise `openat` acquisition, reads `f_fstypename`, and admits only exact `apfs`. Query/encoding failure and any other filesystem name fail closed. Descendant `st_dev` checks remain. The test verifies that the hosted macOS temporary volume reports APFS and that the adapter admits it.
- No defect was found in this scoped 27-line macOS implementation/test diff. Exact-head Rust Core Tests [#47476305462](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47476305462) passed macOS #145536472146, Ubuntu #145536472314 and Windows #145536472350; each ran the core test step. Contract Validation [#47476305546](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47476305546) passed schema/examples, TypeScript digest vectors and Rust tests.
- **Inherited Windows-tree reconciliation blocker:** this PR branch is based on the older PR #67 tree at `468a248...`. Its current `windows_root_handle.rs` still uses path-based `GetVolumeInformationW` rather than the later handle-bound `GetVolumeInformationByHandleW`, and `query_file_identity()` returns raw `FILE_ID_INFO.file_id` without the all-zero/all-`0xFF` sentinel guard. These are stale parent-side Windows fixes, not defects in the macOS-only delta. Do not integrate this branch as the current full stack until its ancestry/tree is reconciled with live PR #67 and both fixes are present.
- The APFS-only admission does not validate HFS+, network/removable filesystems, APFS firmlink semantics, or all nested APFS mount arrangements. The separate PR #69 native nested-APFS volume fixture is required for mount-boundary evidence. Metadata comparisons remain best-effort, not atomic.
- No formal review submissions or inline review threads exist. Independent macOS/native filesystem review remains pending.
- Disposition: scoped macOS source review and exact-head CI complete; stack acceptance blocked by 5-ahead/10-behind divergence against live PR #67 and stale inherited Windows security state. Keep PR #68 draft/open; no merge/rebase/cherry-pick/force update/branch deletion until a git-enabled resolved-tree audit preserves all parent fixes.


## Exact-current-head review refresh — PR #68 — 2026-12-08

Re-fetched PR #68 live head `ca263e55e8222b6ffd7cf6da810c5042ab586f3b` and reviewed its complete four-file diff. The unique functional source delta remains limited to macOS root-filesystem admission plus its target dependency and APFS test; the other changes update project/security documentation.

- `filesystem_name` calls `fstatfs` on the retained root descriptor, converts the filesystem name from the native fixed-size field, and fails closed on query or UTF-8 conversion errors. The constructor admits only exact `apfs`; descendant `st_dev` checks remain. The native test checks the runner's temp root reports APFS and that the adapter admits it.
- No blocking defect was confirmed in this narrow APFS admission delta. It does not establish support for HFS+, network/removable filesystems, firmlinks or all nested APFS mount arrangements. The test is an environment assertion, not a fixture matrix.
- **F-10 remains critical and unresolved:** component-wise retained `openat(O_DIRECTORY | O_NOFOLLOW)` descriptors plus `st_dev` do not prove continued ancestry. A same-volume rename can move an already-open intermediate directory outside the workspace while its descriptor remains usable. The required deterministic pause-after-open / rename-out / resume regression and a race-resistant confinement guarantee are still absent. Keep macOS security-sensitive snapshot capture blocked until resolved or explicitly disabled.
- **Inherited Windows state is demonstrably stale on this branch:** its `windows_root_handle.rs` contains path-based `GetVolumeInformationW` and lacks `GetVolumeInformationByHandleW` and `validate_file_id`; the current PR #67 branch contains the handle-bound query and all-zero/all-`0xFF` FILE_ID_INFO sentinel validation. This is not a defect in PR #68's macOS-only delta, but it blocks integration until the resolved tree preserves both Windows fixes.
- Current PR #67 head is `2af0ee11de3c3ecacf948ccd0961b94e1f4cf93f`. Comparing PR #68 head to it yields **8 ahead / 12 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`; GitHub reports PR #68 `mergeable=false`. Its declared base is that stale historical PR #67 head.
- Exact-current-head PR and push workflow lookups returned no runs for `ca263e5...`; older CI cannot validate this head. Formal review submissions and inline threads are empty; independent macOS-native security review is absent.

**Disposition:** current-head scoped macOS source review refreshed; no blocker in the isolated APFS admission hunk, but overall PR #68 acceptance remains blocked by F-10, stale inherited Windows hardening, 8/12 divergence, absent exact-head CI and independent review. Keep draft/open. No rebase, retarget, merge, cherry-pick, force update or branch deletion performed.


## Exact-current-head scoped review — PR #68 APFS-only root admission (2026-12-09)

- Re-fetched PR #68 current head `498cd49bfe8b1fb2b1fe42c380f11208f57260fd`, macOS source blob `ce4b243753013d7fa582691aa70ac842bc0d6be2`, and the four changed paths: `core/loco-core/Cargo.toml`, `core/loco-core/src/macos_snapshot_adapter.rs`, `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md`, and this review document.
- The isolated APFS admission change calls `fstatfs` on the retained workspace-root descriptor and admits only the exact filesystem name `apfs`. Query failure and invalid UTF-8 fail closed. The target-specific `libc` dependency is present, and a macOS-gated test asserts that the hosted temporary root reports APFS and is admitted. No defect was confirmed in this narrow filesystem-name allowlist hunk.
- **F-10 remains critical and unresolved.** The existing `intermediate_directory_swap_never_escapes_retained_workspace_root` test repeatedly renames `workspace/nested` to another name *inside the workspace*, places an outside symlink at the original name, and races capture. It does not pause after the adapter opens the intermediate directory and then move that already-open directory outside the workspace. Its barrier starts reader and writer concurrently but does not deterministically place the rename between descriptor acquisition and final-file open. Therefore it does not prove protection from the same-volume rename-out attack already described by F-10.
- The implementation still uses component-wise `openat(O_DIRECTORY | O_NOFOLLOW)` and descendant `st_dev` checks. These reject symlink traversal and cross-device descent but do not prove that an already-open intermediate directory remains beneath the workspace after a same-volume rename. Keep macOS security-sensitive snapshot capture disabled/unaccepted until a race-resistant confinement primitive and deterministic pause-after-open / rename-out / resume regression are present. The separate PR #54 one-shot beneath-root work must be reconciled into this branch only after resolved-tree review; this branch does not contain that fix.
- The inherited Windows tree in this branch is stale: its `windows_root_handle.rs` uses path-based `GetVolumeInformationW`, does not contain `GetVolumeInformationByHandleW`, and lacks the `validate_file_id` all-zero/all-`0xFF` sentinel guard present on live PR #67. These are inherited parent-tree integration blockers, not findings in the narrow APFS hunk.
- Exact-current-head Rust Core Tests, Contract Validation and commit-status contexts were not found for `498cd49...`; the `pull_request`, `push` and `workflow_dispatch` lookups returned no runs. Formal review submissions and inline review threads are empty; independent macOS-native review is absent.
- Live PR #67 head is `48a888016d34c1914a30346c9726f0c58ae57074`. PR #68 is **10 ahead / 13 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`; GitHub reports non-mergeable. Compared with main `940cd9a183a349767157055888c84c11b8ab219b`, it is **196 ahead / 129 behind**, merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. A Git-enabled unique-commit/resolved-tree audit is required before ancestry changes or integration.
- **Disposition:** scoped APFS allowlist review complete with no new defect in that isolated hunk; overall PR #68 remains blocked by F-10, stale inherited Windows hardening, absent exact-head CI, divergent parent/main ancestry and absent independent macOS review. Keep draft/open; no rebase, retarget, cherry-pick, force update, merge, close or branch deletion.



## PR #68 exact-current-head review refresh — APFS-only root admission and F-10 — 2026-12-09

- Re-fetched PR #68 at current head `3df123aff0aa331c0ad454f40380ef876986d2e2`; reviewed its complete four-file diff. The unique functional source delta is the macOS `fstatfs` root-filesystem query, exact APFS allowlist, target-specific `libc` dependency and APFS-root test. Source blob remains `ce4b243753013d7fa582691aa70ac842bc0d6be2`.
- `filesystem_name` calls `fstatfs` on the retained root descriptor, reads the filesystem name from the native `statfs` field and fails closed on query/UTF-8 errors. Root admission requires exact `apfs`; descendant `st_dev` checks remain. The native test asserts the hosted macOS temp root reports APFS and that the adapter admits it. **No new direct defect was confirmed in this narrow APFS allowlist hunk.**
- **Critical F-10 remains unresolved.** The existing `intermediate_directory_swap_never_escapes_retained_workspace_root` test renames the intermediate directory to another name inside the workspace, installs an outside symlink at the original name and races capture. It does not pause after descriptor acquisition and move that already-open directory outside the workspace before the final-file open. Component-wise `openat(O_DIRECTORY | O_NOFOLLOW)` and `st_dev` checks do not prove continued same-volume workspace ancestry. Require a deterministic pause-after-open / same-volume rename-out / resume regression and a genuinely race-resistant confinement guarantee; until then keep macOS security-sensitive snapshot capture unavailable/unaccepted.
- The PR #68 branch also carries stale inherited Windows source: its Windows adapter still uses path-based `GetVolumeInformationW` and lacks the live PR #67 handle-bound `GetVolumeInformationByHandleW` allowlist and PR #66 `FILE_ID_INFO` sentinel validation. This is not a defect in the isolated macOS hunk, but it is a resolved-tree integration blocker.
- Exact-head `pull_request`, `push`, and `workflow_dispatch` lookups for `3df123aff...` returned no runs; combined commit status returned no contexts. **Exact-head Rust Core Tests and Contract Validation remain unverified.** Earlier successful CI on older heads is not attributed to this SHA.
- Against the current live PR #67 head `b5e83827a53e0af5abe903cf5291fc5c2a6648e2`, PR #68 is **11 ahead / 17 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`; GitHub reports non-mergeable. The branch's declared base is that stale historical PR #67 commit. Git-enabled unique-commit/ordered-parent/resolved-tree audit is mandatory before any ancestry operation.
- Formal review submissions: 0; inline review threads: 0. Independent macOS-native review, APFS firmlink/mount policy, F-10, inherited Windows fixes and exact-head validation remain open.
- **Disposition:** scoped APFS admission review complete with no new defect confirmed in the isolated hunk; overall PR #68 remains blocked. Keep draft/open; no rebase, retarget, cherry-pick, force update, merge, close or branch deletion.

## PR #68 exact-current-head review refresh — APFS-only macOS root admission — 2026-12-10

- Re-fetched PR #68 at current head `6b3fdcb974ef104751e1fd41d441da07759132dd`; reviewed all four changed paths and macOS source blob `ce4b243753013d7fa582691aa70ac842bc0d6be2`.
- The isolated functional change uses `fstatfs` on the retained workspace-root descriptor and admits exact `apfs`; query and UTF-8 failures fail closed. The target-specific `libc` dependency and APFS runner test are present. No new direct defect was confirmed in this narrow APFS admission hunk.
- **Critical F-10 remains unresolved:** retained intermediate `openat(O_DIRECTORY | O_NOFOLLOW)` descriptors and `st_dev` do not prove continued workspace ancestry. A same-volume rename can move an already-open directory outside the workspace while its descriptor remains usable. Existing stress tests do not deterministically pause after open, rename that same directory outside, and resume. Require a race-resistant confinement primitive plus deterministic regression, or keep macOS security-sensitive capture unavailable.
- Inherited Windows source on this branch remains stale: path-based `GetVolumeInformationW`, no handle-bound `GetVolumeInformationByHandleW`, and no FILE_ID_INFO zero/all-0xFF sentinel guard. Reconcile these parent-side fixes into the resolved tree before integration.
- Exact-head Rust Core Tests and Contract Validation returned no runs for `pull_request`, `push` or `workflow_dispatch`. **Exact-head CI is UNVERIFIED**.
- Live PR #67 parent head `9a96e99a12fab0c56afb4bff9764191c50a9ecf7`; compare #67 -> #68 **12 ahead / 19 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. PR #68 is non-mergeable and declares the stale historical base. Git-enabled ordered-parent/unique-commit/resolved-tree audit required.
- Formal reviews: 0; inline threads: 0; independent macOS-native review absent. APFS-only admission does not establish firmlink or nested-mount behavior.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/68#issuecomment-7587565099.
- **Disposition:** keep PR #68 open/draft; F-10, inherited Windows fixes, exact-head CI, ancestry reconciliation and independent macOS review remain blockers. No merge/close/rebase/retarget/cherry-pick/force-update/branch deletion.


## PR #68 exact-current-head review refresh — macOS APFS admission — 2026-12-10

- Current PR #68 head: `2ad4feafbd5f1b1bce16ee3a0880f77110c5058e`. The reviewed macOS source blob is `ce4b243753013d7fa582691aa70ac842bc0d6be2`; Cargo manifest blob is `09fdc0f00cc94f60d245b748b91164df61b1e0f1`. Source blob is identical to the source code head `498cd49bfe8b1fb2b1fe42c380f11208f57260fd`; the three commits after it modify only this review document (+37 lines).
- Re-read the APFS admission implementation: `fstatfs` is called on the retained workspace-root descriptor, `f_fstypename` is decoded as UTF-8, and only exact `apfs` is admitted. Query and encoding failures fail closed. The target-specific libc dependency and APFS-native root test are present. No new direct defect was found in this isolated source hunk.
- **Critical inherited F-10 remains unresolved:** component-wise `openat(O_DIRECTORY | O_NOFOLLOW)` and same-device checks do not prove that an already-open intermediate directory remains beneath the retained workspace root after a same-volume rename. The existing stress test moves the directory to another name inside the workspace and installs an outside symlink; it does not pause after descriptor acquisition, move that opened directory outside the workspace on the same volume, then resume the final open. Until race-resistant ancestry is implemented and deterministically tested, macOS security-sensitive snapshot capture must remain unavailable.
- Inherited Windows tree remains stale in this branch: path-based `GetVolumeInformationW`, no handle-bound `GetVolumeInformationByHandleW`, and no `FILE_ID_INFO` all-zero/all-`0xFF` sentinel guard. PR #67 fixes are not integrated into this branch's resolved tree.
- Exact-head Rust Core Tests, Contract Validation and combined status lookups for `2ad4fea...` returned no runs/contexts. **Exact-head CI is UNVERIFIED.**
- Live PR #67 parent head `424a9b43408d12ac0d365e5870d391d4054ef746`; compare #67 -> #68 is **13 ahead / 20 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. Compare to main is 199 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. PR #68 remains open/draft/non-mergeable. Git-enabled ordered-parent/unique-commit/resolved-tree audit is required.
- Formal review submissions: 0; inline threads: 0; independent macOS-native review absent. APFS-only admission does not establish firmlink or nested-mount behavior.

**Disposition:** scoped exact-head source review complete; no defect in the isolated APFS admission hunk. Overall security acceptance remains blocked by critical F-10, stale inherited Windows fixes, unverified exact-head CI, ancestry reconciliation and independent macOS-native review. Keep PR #68 open/draft; do not merge, rebase, retarget, cherry-pick, force-update, close or delete.


## PR #68 exact-current-head re-review — APFS root admission and inherited F-10 — 2026-12-11

- Re-fetched PR #68 current docs-inclusive head `bf80c4b68e27c9272b20d8474f55f21f7b6d8e70`, source blob `ce4b243753013d7fa582691aa70ac842bc0d6be2`, and Cargo manifest blob `09fdc0f00cc94f60d245b748b91164df61b1e0f1`. The functional source/Cargo delta is unchanged; the latest head's added material is review/documentation-only.
- Re-read the complete macOS adapter. Root acquisition walks from `/` with descriptor-relative `openat(O_DIRECTORY | O_NOFOLLOW)`; `fstatfs` is called on the retained root descriptor and only exact `apfs` is admitted. Query and UTF-8 conversion failures fail closed. Descendant opens use retained parent descriptors with `O_NOFOLLOW`; device identity, file type, hard-link count, bounded read length and before/after metadata are checked.
- No new direct defect was confirmed in the isolated APFS filesystem-admission hunk. The target-specific `libc` dependency and macOS APFS-root assertion are present. This is a scoped static review, not independent macOS security approval or proof of atomic file-content snapshots.
- **Critical F-10 remains unresolved and is confirmed by the current test structure:** `intermediate_directory_swap_never_escapes_retained_workspace_root` renames `nested` to another name inside the workspace, places an outside symlink at the original name, and races capture. It does not pause after the adapter opens an intermediate directory and move that same already-open directory outside the workspace on the same volume before the final relative open. `O_NOFOLLOW` and `st_dev` do not prove continued ancestry after same-volume rename. Require a deterministic pause-after-open / same-volume rename-out / resume regression plus a genuinely race-resistant confinement guarantee; otherwise keep macOS security-sensitive capture disabled.
- Inherited Windows state on this branch remains stale: the resolved Windows adapter uses path-based `GetVolumeInformationW` and lacks PR #67's retained-handle `GetVolumeInformationByHandleW` NTFS allowlist and the FILE_ID_INFO sentinel validation. These are integration blockers, not defects in the isolated macOS change.
- Exact-head Rust Core Tests, Contract Validation and combined status are **UNVERIFIED**: no runs were returned for `pull_request`, `push` or `workflow_dispatch`, and no commit status contexts were returned for `bf80c4b...`. Historical green runs on older source/workflow heads are not transferable.
- Live ancestry checks: against current PR #67 head `7efebe853b3d95b079bf8464cf6d5123d3d8d1de`, PR #68 is 14 ahead / 27 behind, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. Against live PR #69 head `7f83e904120e55f480af850c91b63e4c1caf251e`, PR #68 is 10 ahead / 18 behind, diverged at `b15e48ec836b7713e90d461f00d2010544265d44`. GitHub reports PR #68 non-mergeable. A Git-enabled ordered-parent, unique-commit and resolved-tree audit is mandatory before integration; REST comparisons are not a safe rebase plan.
- Formal review submissions: 0; inline review threads: 0; independent macOS-native review absent.
- **Disposition:** scoped APFS admission review refreshed with no new direct defect in the isolated hunk. Overall PR #68 remains open/draft and blocked by F-10, stale inherited Windows hardening, unverified exact-head CI, divergent ancestry and independent native review. No merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #68 exact-current-head Coding Review — APFS admission, F-10 and inherited Windows tree — 2026-12-12

- Re-fetched PR #68 current source head `4a88e99e2312fcddcd0fad32fb9d3090dca96263`, complete four-file PR patch, macOS adapter source blob `ce4b243753013d7fa582691aa70ac842bc0d6be2`, Cargo manifest blob `09fdc0f00cc94f60d245b748b91164df61b1e0f1`, current Rust Core Tests workflow blob `fdcc6d6fde882b69993c27ea6a3762153d57ef9f`, and inherited Windows source on both PR #68 and live PR #67 branches.
- The unique macOS source change calls `fstatfs` on the retained root descriptor and admits only exact `apfs`; query/UTF-8 failure and unsupported filesystems fail closed. The macOS test asserts the hosted temp root is APFS. No new direct defect was confirmed in this narrow filesystem-admission hunk. The test is not a firmlink or APFS mount-topology matrix.
- **Critical F-10 remains unresolved:** the existing `intermediate_directory_swap_never_escapes_retained_workspace_root` stress test moves the directory to another name inside the workspace and substitutes an outside symlink at the original name. It does not pause after opening an intermediate directory and rename that already-open directory outside the workspace on the same volume before the final relative open. Retained descriptors, `O_NOFOLLOW` and `st_dev` do not prove continued ancestry after that rename. Require a deterministic pause-after-open / same-volume rename-out / resume regression and a race-resistant confinement guarantee; otherwise keep macOS security-sensitive capture unavailable.
- **Inherited Windows hardening is stale and directly confirmed by comparing source blobs:** PR #68 `windows_root_handle.rs` blob `25c3f510fe125a741fc7d52dc898c948335a3121` contains path-based `GetVolumeInformationW`, but lacks `GetVolumeInformationByHandleW` and `validate_file_id`. Live PR #67 branch source blob `393c42c526ac80dce950d10e0937da8b1698369c` contains the handle-bound query and sentinel validation. These are not defects in PR #68's isolated macOS diff; they are blocking inherited-tree integration defects. Preserve both Windows fixes in the final resolved tree.
- The Cargo manifest has a target-specific macOS `libc` dependency for production `fstatfs` and a separate dev-dependency for tests; no issue found in this configuration. The workflow's macOS matrix step runs the core test suite, but the current head has no associated Actions evidence.
- PR #68 current head exact lookups: Rust Core Tests pull_request/push/workflow_dispatch/schedule = 0; combined status contexts = 0. Contract Validation exact-head runs were not returned either. **Exact-head CI is UNVERIFIED**; historical runs on earlier source heads do not apply.
- Live PR #67 head is `7efebe853b3d95b079bf8464cf6d5123d3d8d1de`; compare #67 -> #68 is **15 ahead / 27 behind**, diverged at `468a248f26b3a4c8c989739caa570db1ba7bf285`. GitHub reports PR #68 non-mergeable. No formal review submissions or inline threads exist; independent macOS-native security review is absent. REST ahead/behind counts are not a resolved-tree or ordered-parent audit.

**Disposition:** PR #68 narrow APFS admission source review refreshed with no new direct defect in that isolated hunk. Overall branch acceptance remains blocked by F-10, stale inherited Windows hardening, exact-head CI, diverged ancestry and independent native review. Keep PR #68 open/draft. No merge, close, rebase, retarget, cherry-pick, force update or branch deletion.
