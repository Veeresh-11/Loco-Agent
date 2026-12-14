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

### F-07 — Windows volume type is not the same as a supported-filesystem allowlist [Medium]

The root gate admits `DRIVE_FIXED` volumes. That is not, by itself, a declared filesystem support matrix. The adapter must query and record the actual filesystem type, then explicitly allow only filesystems whose reparse, hard-link, sharing, rename, and metadata semantics have been tested.

Until that allowlist and native tests exist, unsupported or unknown filesystems must fail closed. Keep network/removable/unverified volume types out of scope as already documented.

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
6. Define and test F-07 filesystem allowlist.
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


## PR #66 scoped review result — Windows handle-derived FILE_ID_INFO (2026-12-05)

- Reviewed PR #66 exact source diff at head `f79c1c381ce0ac2657373b0ad7927c103bd885be`, stacked directly on PR #65 code head `6b101dee9dcad77d048812c2311b4970c15f5030`. Compare is 7 ahead / 0 behind with clean ancestry relative to that declared base; PR remains open/draft and GitHub reports mergeable false.
- The adapter queries `GetFileInformationByHandleEx(FileIdInfo)` on each already-opened handle. The declared 24-byte `FILE_ID_INFO` representation has x64 size/alignment/offset assertions; identity retains the 64-bit volume serial and full 128-bit file identifier. The old 32-bit serial/64-bit index is not used as a fallback; query failure returns `MetadataUnavailable` (fail closed).
- The Windows-only test checks repeat-open stability for one file and distinct IDs for two files on the same volume. Source-level review found no defect in this scoped change. The result is a per-volume/host filesystem identifier, not a permanent/global authorization token; ID reuse, volume restore/clone/reformat and filesystem differences remain relevant. Approval must reacquire the handle and compare fresh identity plus content digest immediately before enforcement.
- Exact-head Rust Core Tests run `45182566472` passed Windows, macOS and Ubuntu jobs; Windows job executed the core unit-test step. Contract Validation run `45182566468` passed. No combined commit statuses, formal review approvals or inline review threads were returned.
- The change does not prove compatibility on every filesystem or Windows release, nor independent SDK/FFI review. PR #66 remains draft/open pending independent native review and the broader stack gates.


## PR #66 current-head coding review — FILE_ID_INFO sentinel validation (2026-12-05)

- Reviewed current PR head `e94279875c9899741dcb20b5f665bb3337e8143d` on `security/windows-file-id-info`, against declared base `6b101dee9dcad77d048812c2311b4970c15f5030`: 8 commits ahead / 0 behind. The three-file delta adds `GetFileInformationByHandleEx(FileIdInfo)`, the 24-byte x64 layout assertions, 128-bit identity representation and same-file/different-file regression test.
- **Blocking finding:** `query_file_identity()` returns the 16-byte `file_id` without validating reserved sentinel values. The Microsoft [MS-FSCC 128-bit file ID specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/98860416-1caf-4c80-a9ab-8d61e1ccf5a5) says filesystems without 128-bit file-ID support must set the value to zero and require it to be ignored; when a unique 128-bit ID cannot be established, the value is all ones and must also be ignored. The current adapter would serialize either sentinel as though it were a stable per-file identifier.
- Required remediation: reject both `[0x00; 16]` and `[0xFF; 16]` before constructing `WindowsFileIdentity`, return a fail-closed error, and add deterministic tests for both sentinel inputs plus a valid ID. Do not fall back to the legacy 64-bit index.
- Exact-head CI lookup for `e94279875c9899741dcb20b5f665bb3337e8143d` returned no Rust Core Tests or Contract Validation runs. Earlier runs #45182566472 and #45182566468 apply to the prior reviewed code head, not this current head. No formal review submissions or inline threads were present.
- **Disposition: source review finding open; exact-head validation pending; PR #66 not accepted.** Retain the independent Windows SDK/FFI review, NTFS-only filesystem admission, and real secondary-volume mount-point tests as separate gates. PR #66 remains draft/open.
- Review discussion: [PR #66 comment #7442930008](https://github.com/Veeresh-11/Loco-Agent/pull/66#issuecomment-7442930008).


## PR #66 sentinel remediation submitted — 2026-12-05

- Code change committed at `d7e2dee41873e0b80e58ec0638e939564b0a2884` in `core/loco-core/src/windows_root_handle.rs`.
- Added `WindowsRootError::InvalidFileIdentity` and a single validation helper used by `query_file_identity()`. It rejects the all-zero and all-`0xFF` 16-byte sentinel values before a `WindowsFileIdentity` can be constructed; no legacy file-index fallback was added.
- Added deterministic unit coverage for both rejected sentinel values and an ordinary accepted 128-bit ID. The existing native same-file stability / distinct-file identity test remains in place.
- This addresses the source-level finding from the preceding review. Exact-head workflow lookup for code commit `d7e2dee41873e0b80e58ec0638e939564b0a2884` returned no pull-request or push workflow runs, and no combined commit statuses were present at the time of this update. **Validation is pending; no CI pass is claimed.**
- PR #66 remains draft/open and non-mergeable. Independent Windows SDK/FFI review, NTFS-only admission, real secondary-volume mount-point evidence, exact-head cross-platform CI, and broader native acceptance remain open.


## PR #66 current-head scoped re-review — Windows FILE_ID_INFO and sentinel validation (2026-12-07)

- Re-fetched PR #66 at exact source head `20f4a792a407835d07bc76b093b4c3406e4d7598`, declared base `6b101dee9dcad77d048812c2311b4970c15f5030`; PR remains open/draft and GitHub reports mergeable=false.
- The complete unique three-file diff adds `GetFileInformationByHandleEx(FileIdInfo)`, a 24-byte `FILE_ID_INFO` representation with x64 size/alignment/offset assertions, a 64-bit volume serial plus full 128-bit file ID, a fail-closed query path without legacy file-index fallback, and sentinel validation/tests. Roadmap and security-note updates document the platform/version support boundary and identity limitations.
- `query_file_identity()` checks API success, passes the returned 16-byte ID through `validate_file_id()`, and only then constructs `WindowsFileIdentity`. The helper rejects all-zero and all-`0xFF` IDs as `InvalidFileIdentity`; deterministic tests reject both sentinels and accept a normal 16-byte value. The existing native test checks repeat-open stability for the same file and distinct IDs for two files on the same NTFS test volume.
- No new defect was found in this scoped identity/sentinel diff. The ID is a handle-derived filesystem identifier, not a globally durable approval token. Fresh handle reacquisition and content-digest verification remain required at enforcement time; unsupported filesystems fail closed if `FileIdInfo` is unavailable.
- Exact-head `pull_request` and `push` workflow lookups returned no runs for `20f4a792a407835d07bc76b093b4c3406e4d7598`; combined commit status returned no statuses. Earlier runs #45182566472 / #45182566468 and the intermediate `d7e2dee...` commit do not validate this current head.
- Declared-base comparison is 11 ahead / 0 behind, merge base equals the declared base. The live parent branch `test/windows-preexisting-share-conflict` is `b496cd9d9da3a36f5196599193b8565a43a74be2`; compare against that live parent is 11 ahead / 2 behind, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`. GitHub reports non-mergeable. Require a git-enabled commit graph and resolved-tree audit before any ancestry operation.
- No formal review submissions or inline review threads are present. Independent Windows SDK/FFI/security review remains absent.
- Disposition: source-level identity/sentinel remediation is present and scoped review complete; acceptance blocked pending exact-head Rust/Contract CI, live-parent ancestry reconciliation, and independent native review. Keep PR #66 draft/open; no merge, close, rebase, cherry-pick, force update or branch deletion.


## PR #66 exact-live-head scoped review — Windows FILE_ID_INFO identity — 2026-12-09

- Re-fetched PR #66 at current head `4490963b7df48b1729bb7da6e928af83088a1eba`, with unique source delta in `core/loco-core/src/windows_root_handle.rs` plus roadmap and native API review updates. Reviewed the complete current three-file PR diff.
- Confirmed the adapter calls `GetFileInformationByHandleEx` with information class 18 (`FileIdInfo`) for opened directory and regular-file handles; the 24-byte x64 `FILE_ID_INFO` representation has size/alignment/offset assertions; identity contains the 64-bit volume serial and complete 128-bit file ID; the legacy 32-bit volume serial / 64-bit file-index fallback is absent; API failure and reserved all-zero/all-0xFF file-ID sentinels fail closed; deterministic sentinel tests and same-file-repeat/different-file identity tests are present.
- Reviewed call sites: directory identity checks use the queried handle identity and compare the 64-bit volume serial with the expected volume; final-file metadata uses the same handle-derived identity before snapshot contract construction. Identity is scoped to the filesystem/volume/host and is not a durable approval token; enforcement still requires fresh handle reacquisition and content-digest verification.
- **No new direct defect was confirmed in the scoped FILE_ID_INFO identity delta.** This review does not independently certify Windows SDK declarations, filesystem behavior beyond tested NTFS, or the inherited Windows adapter and native API contract.

### Validation and ancestry

- Exact-head pull-request workflow lookup for `4490963b7df48b1729bb7da6e928af83088a1eba` returned no Rust Core Tests or Contract Validation runs; combined status returned no contexts. **Exact-head CI is pending/unverified.** Earlier runs on older code heads do not validate this head. The Windows-native identity regression has not been evidenced as executed on this exact SHA.
- PR #66 is open/draft and GitHub reports `mergeable=false`. Against declared base `6b101dee9dcad77d048812c2311b4970c15f5030`, it is 14 ahead / 0 behind with merge base equal to the declared base. Current live parent PR #65 head is `cc10b0ca35e78cd436a95ac32abd0afb8e676945`; comparison against that live parent is 14 ahead / 4 behind, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`. Git-enabled unique-commit and resolved-tree audit is required before any rebase, retarget, cherry-pick or merge.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI/security approval remains absent. Existing NTFS allowlist, real secondary-volume mountpoint, `OBJ_DONT_REPARSE`, IOSB/NTSTATUS and independent native-review gates remain separate blockers. Identity does not resolve approval freshness or content binding by itself.

**Disposition:** scoped source review complete with no new direct defect confirmed; exact-head CI, live-parent reconciliation and independent native approval remain pending. Keep PR #66 draft/open and do not merge, close, rebase, retarget, cherry-pick or delete branches.


## PR #66 exact-live-head scoped review — Windows FILE_ID_INFO identity — 2026-12-09

- Re-fetched PR #66 at exact current head ee7fde1054ba7a3d26216362801078fbb1b42a54; the Windows adapter source blob is b9c44065841a702507c68c3152b14c91b9859e04. Reviewed the complete three-file PR diff: core/loco-core/src/windows_root_handle.rs, the development roadmap, and this native API review.
- Confirmed GetFileInformationByHandleEx is imported from Kernel32 and called with information class 18 (FileIdInfo) on already-opened directory and final-file handles. The repr(C) structure is 24 bytes on the explicitly supported x64 target, with compile-time size/alignment/offset assertions.
- WindowsFileIdentity contains the 64-bit volume serial and complete 128-bit file ID. Both directory identity and regular-file metadata use the handle-derived query. The legacy 32-bit volume serial / 64-bit file-index fallback is not used as identity.
- API failure returns an error (fail closed); all-zero and all-0xFF 128-bit sentinel IDs are rejected before identity construction. Deterministic tests cover both sentinels and a valid value; the Windows-native regression checks same-file repeat-open stability and distinct-file IDs on the same volume.
- The identity is a filesystem/volume/host-scoped handle identity, not a globally durable approval token. File-ID reuse and volume restore/clone/reformat/migration remain relevant. Any future enforcement must reacquire the target handle and revalidate identity plus content digest immediately before the operation.
- No new direct defect was confirmed in the scoped FILE_ID_INFO identity delta. This is not a full audit of the inherited Windows adapter, independent SDK/FFI certification, or proof of behavior on filesystems beyond the tested support scope.

### Exact-head validation and ancestry

- Exact-head workflow lookups for pull_request, push, and workflow_dispatch returned no runs for ee7fde1054ba7a3d26216362801078fbb1b42a54. No exact-head Rust Core Tests or Contract Validation pass is established. The Windows-native identity regression has not been evidenced as executed on this SHA. Older green runs on earlier commits do not validate this head.
- PR #66 remains open/draft and GitHub reports mergeable=false. Against declared base 6b101dee9dcad77d048812c2311b4970c15f5030, it is 16 ahead / 0 behind with merge base equal to the declared base.
- Current live parent PR #65 head is bbed8326c04f438280534c421712b7374b425bc0. Compared with that live parent, PR #66 is 16 ahead / 6 behind and diverged at 6b101dee9dcad77d048812c2311b4970c15f5030. This is a material live-parent reconciliation blocker; REST ahead/behind counts do not identify a safe rebase or establish a correct combined tree. Require a Git-enabled unique-commit and resolved-tree audit before any ancestry operation.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI/security approval remains absent.

### Remaining inherited gates and disposition

- Independent SDK/header and native FFI review; Windows filesystem allowlist (NTFS-only until broader evidence); real secondary-volume mount-point tests; OBJ_DONT_REPARSE support contract; IOSB/NTSTATUS synchronous-completion semantics; and non-atomic snapshot limitations remain separate blockers.
- Disposition: scoped source review complete with no new direct defect confirmed; exact-head CI, live-parent reconciliation and independent native approval remain pending. Keep PR #66 draft/open. Do not merge, close, rebase, retarget, cherry-pick, force-update or delete branches.


## PR #66 exact-live-head reconciliation — Windows FILE_ID_INFO identity — 2026-12-09

- Current PR #66 docs-inclusive head: `3b5c1f6987003415e3a2ac55fcbbcfb91acda222`; current Rust source blob: `b9c44065841a702507c68c3152b14c91b9859e04`.
- Re-reviewed the current source and complete three-file PR delta. `GetFileInformationByHandleEx` is called with information class 18 (`FileIdInfo`) for opened directory and regular-file handles. The 24-byte x64 `FILE_ID_INFO` layout has size/alignment/offset assertions. Identity uses the 64-bit volume serial and full 128-bit file ID; no legacy 32-bit serial/64-bit file-index fallback exists.
- Query failure and all-zero/all-0xFF reserved IDs fail closed before identity construction. Deterministic tests cover both sentinels and a valid ID, plus same-file repeat-open stability and distinct-file IDs on one volume. Directory and final-file metadata paths use the handle-derived identity. No new direct defect was confirmed in this scoped identity delta.
- The current docs-inclusive head is one documentation-only commit after source head `ee7fde1054ba7a3d26216362801078fbb1b42a54`; the only changed path is this document (22 additions). The Rust source is unchanged.
- Exact-head Rust Core Tests, Contract Validation and combined status are absent for `3b5c1f...`; no current-head CI pass is claimed. The Windows-native identity regression has not been evidenced as executed on this SHA.
- Declared-base comparison: 17 ahead / 0 behind, merge base equals declared base. Current live parent PR #65 head: `49eb4abae0e1a1fd784e72fb8b0a13ab44c67530`; comparison is 17 ahead / 7 behind, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`. GitHub reports non-mergeable. A Git-enabled unique-commit/ordered-parent/resolved-tree audit is required before any ancestry operation.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review, NTFS-only admission, real secondary-volume mountpoint tests, `OBJ_DONT_REPARSE`, IOSB/NTSTATUS and broader native acceptance remain separate blockers. The ID is not a durable approval token; future enforcement requires fresh handle reacquisition and content-digest verification.
- Review comment: [#7554773395](https://github.com/Veeresh-11/Loco-Agent/pull/66#issuecomment-7554773395).

**Disposition:** scoped source review complete with no new direct defect confirmed; exact-head CI, live-parent reconciliation and independent native approval remain pending. Keep PR #66 draft/open. No merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #66 exact-current-head review refresh — Windows FILE_ID_INFO identity — 2026-12-09

## Exact-current-head review refresh — PR #66 Windows FILE_ID_INFO identity (2026-12-09)

Reviewed current PR head `77cbc3a05ad13989c5d3faa4e263345c9bf76596`. The latest commit is documentation-only: compare with prior docs-inclusive head `3b5c1f6987003415e3a2ac55fcbbcfb91acda222` is 1 ahead / 0 behind and changes only `docs/security/NATIVE_FILESYSTEM_API_REVIEW.md`. Current Rust source blob remains `b9c44065841a702507c68c3152b14c91b9859e04` (source head recorded as `ee7fde1054ba7a3d26216362801078fbb1b42a54`).

### Source review
- The opened directory and regular-file handles obtain identity using `GetFileInformationByHandleEx` with `FileIdInfo` class 18; the declared 24-byte x64 layout has size/alignment/offset assertions.
- Identity is the 64-bit volume serial plus the full 128-bit file ID. There is no fallback to the legacy 32-bit serial/64-bit file index.
- API failure maps to a fail-closed metadata error. All-zero and all-0xFF 128-bit file IDs are rejected; tests cover both sentinels, a valid ID, repeat-open stability and distinct files on one volume.
- No new direct defect was confirmed in this scoped identity change. This does not make a file ID a durable approval token; fresh handle reacquisition and digest verification remain necessary at any later enforcement point.

### CI and ancestry
- Exact-head Rust Core Tests and Contract Validation lookups for the current head `77cbc3a...` and recorded source head `ee7fde1...` returned no runs. Do not claim current-head CI; the Windows-native identity regression is not evidenced as executed on this head.
- Against declared base `6b101dee9dcad77d048812c2311b4970c15f5030`: 18 ahead / 0 behind, merge base equals base.
- Against live parent PR #65 head `49eb4abae0e1a1fd784e72fb8b0a13ab44c67530`: 18 ahead / 7 behind, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`; GitHub reports mergeable=false. A Git-enabled unique-commit/ordered-parent/resolved-tree audit is required.
- No independent Windows SDK/FFI approval is recorded. NTFS-only admission, real secondary-volume mountpoint tests, `OBJ_DONT_REPARSE` support scope, IOSB/NTSTATUS semantics and inherited platform findings remain separate gates. Keep PR #66 draft/open.


## PR #66 exact-current-head review refresh — Windows FILE_ID_INFO identity — 2026-12-09

- Re-fetched PR #66 at current head `6e06f42807877716b91b22076f0df230e60a4602`, source blob `b9c44065841a702507c68c3152b14c91b9859e04`. Re-read the complete three-file PR diff and the relevant current source call sites.
- `query_file_identity` calls `GetFileInformationByHandleEx` with `FILE_ID_INFO_CLASS = 18` on the already-opened handle, checks API success, rejects all-zero and all-`0xFF` 128-bit IDs before constructing `WindowsFileIdentity`, and retains the 64-bit volume serial plus complete 128-bit file ID. The legacy `BY_HANDLE_FILE_INFORMATION` volume-serial/file-index pair is not used as an identity fallback. The x64 structure has 24-byte size, 8-byte alignment and field-offset assertions.
- Directory identity and final regular-file metadata both call the same handle-derived identity query. The Windows-native test checks repeat-open stability for one file and distinct IDs for two files on the same test volume; sentinel tests reject both reserved values and accept a normal value.
- **No new direct defect was confirmed in this scoped FILE_ID_INFO delta.** The identity remains filesystem/volume/host scoped, not a globally durable approval token. Future enforcement still requires fresh handle reacquisition and content-digest verification immediately before the operation.
- Exact-head `pull_request`, `push`, and `workflow_dispatch` run lookups for `6e06f428...` returned no runs; combined commit status returned no contexts. **Exact-head Rust Core Tests and Contract Validation remain unverified.** Historical green runs on earlier source heads are not attributed to this SHA.
- PR #66 remains open/draft and GitHub reports non-mergeable. Its stored base is `6b101dee9dcad77d048812c2311b4970c15f5030`; current live parent PR #65 head is `595c40abe44478c378520475077437725c1b3d7d`. Compare against the live parent: **19 ahead / 8 behind**, diverged at `6b101dee...`. Git-enabled unique-commit, ordered-parent and resolved-tree audit remains required.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review, NTFS-only admission, real secondary-volume mountpoint evidence, `NtCreateFile` / `OBJ_DONT_REPARSE` contract, IOSB/NTSTATUS semantics, and inherited macOS F-10 remain separate gates.
- **Disposition:** scoped source review complete; exact-head CI, live-parent resolved-tree reconciliation and independent native approval remain pending. Keep PR #66 draft/open; no merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #66 exact-current-head scoped review refresh — Windows FILE_ID_INFO identity — 2026-12-10

- Re-fetched PR #66 at docs-inclusive head `dbac5f301b3ef1e96c2bafd535bc0b5e1da56d07`. The Rust source blob remains `b9c44065841a702507c68c3152b14c91b9859e04`; compared with prior docs-inclusive head `77cbc3a05ad13989c5d3faa4e263345c9bf76596`, two commits changed only this security review document (31 additions), with no Rust source change.
- Reconfirmed the identity path: `GetFileInformationByHandleEx` with information class 18 (`FileIdInfo`) is called on opened directory and regular-file handles; the 24-byte x64 representation has size/alignment/offset assertions; identity includes the 64-bit volume serial and full 128-bit file ID; there is no legacy 32-bit serial/64-bit file-index fallback. API failure and all-zero/all-0xFF reserved identifiers fail closed. Tests cover sentinels, a valid identifier, repeat-open stability and distinct files.
- Directory identity and final-file metadata use the handle-derived query. This identity is filesystem/volume/host scoped, not a globally durable approval token; later enforcement requires fresh handle reacquisition and content-digest verification. No new defect was confirmed in this scoped identity delta.
- Exact-head `pull_request`, `push` and `workflow_dispatch` lookups returned no runs for `dbac5f301b3ef1e96c2bafd535bc0b5e1da56d07`. **Exact-head Rust Core Tests and Contract Validation remain UNVERIFIED**; no Windows execution claim is made for this SHA.
- Live parent PR #65 head `595c40abe44478c378520475077437725c1b3d7d`; compare #65 -> #66 is **20 ahead / 8 behind**, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`. GitHub reports PR #66 non-mergeable. A Git-enabled ordered-parent, unique-commit and resolved-tree audit remains required.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review, NTFS-only admission, real secondary-volume mountpoint evidence, `NtCreateFile` / `OBJ_DONT_REPARSE` support scope, IOSB/NTSTATUS semantics and inherited macOS F-10 remain separate gates.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/66#issuecomment-7587207743

**Disposition:** scoped FILE_ID_INFO review complete with no new direct defect confirmed; keep PR #66 open/draft. Exact-head CI, live-parent reconciliation and independent native approval remain mandatory. No merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.

## PR #66 exact-current-head review refresh — Windows FILE_ID_INFO identity — 2026-12-10

- Re-fetched PR #66 at docs-inclusive head `9789a71dfc1d9578c61a9ebfda08362e37949b0a`; reviewed all three changed paths and source blob `b9c44065841a702507c68c3152b14c91b9859e04`.
- The source blob is unchanged. `GetFileInformationByHandleEx` with class 18 (`FileIdInfo`) is used on opened directory and regular-file handles. The 24-byte x64 structure has size/alignment/offset assertions; identity uses the 64-bit volume serial and full 128-bit file ID; no legacy 32-bit serial/64-bit file-index fallback exists.
- API failure and reserved all-zero/all-0xFF IDs fail closed. Tests cover sentinel/valid values, repeat-open stability and distinct files. Directory identity and final-file metadata both use the handle-derived query. This identity is not a durable approval token; later enforcement requires fresh handle reacquisition and content-digest verification. No new direct defect was confirmed in this scoped identity delta.
- Exact-head Rust Core Tests and Contract Validation returned no runs for `pull_request`, `push` or `workflow_dispatch`. **Exact-head CI is UNVERIFIED**.
- Live PR #65 parent head `6ad63fd3ef4db742a3eb5e1733e2df559bf643f8`; compare #65 -> #66 **21 ahead / 10 behind**, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`. PR #66 is non-mergeable; Git-enabled ordered-parent/unique-commit/resolved-tree audit is required.
- Formal reviews: 0; inline threads: 0. Independent Windows SDK/FFI review, NTFS-only admission, real secondary-volume evidence, `NtCreateFile`/`OBJ_DONT_REPARSE`, IOSB/NTSTATUS and inherited macOS F-10 remain separate gates.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/66#issuecomment-7587538456.
- **Disposition:** keep PR #66 open/draft; exact-head CI, live-parent reconciliation and independent native review remain pending. No merge/close/rebase/retarget/cherry-pick/force-update/branch deletion.


## PR #66 exact-current-head review — FILE_ID_INFO identity refresh — 2026-12-11

- Reviewed PR #66 at exact source/live branch head `6849135914ed13141813e618128b0e23ad70efe4`; Rust source blob `b9c44065841a702507c68c3152b14c91b9859e04`. The PR changes `core/loco-core/src/windows_root_handle.rs` plus the roadmap and this review document. The source blob is the same implementation previously inspected; the head movement since the last recorded review is a documentation/review-history refresh, not a new Rust source change.
- Rechecked the x64 `repr(C)` FILE_ID_INFO representation: 64-bit volume serial at offset 0, 16-byte ID at offset 8, size 24 and alignment 8, all asserted at compile time. `GetFileInformationByHandleEx` is declared with the Windows system ABI, BOOL-compatible 32-bit return, class 18 (`FileIdInfo`), writable 24-byte buffer and exact size. The call operates on the already-opened owned handle; API failure returns `MetadataUnavailable` and there is no fallback to the legacy 32-bit volume serial / 64-bit file index as identity.
- Both directory identity (`checked_directory_identity`) and final regular-file metadata (`query_regular_file_metadata`) use the same handle-derived query. The volume serial comparison is 64-bit and is applied to descendant directory handles. Existing `BY_HANDLE_FILE_INFORMATION` use remains for attributes/link-count metadata, not identity fallback; the adapter continues to reject reparse points and files with link count other than one. Hard links to one underlying file necessarily share file identity, which is why the separate single-link policy remains important; the current distinct-file test does not itself test hard-link identity equivalence.
- Sentinel validation rejects all-zero and all-0xFF 128-bit IDs before constructing `WindowsFileIdentity`. Tests cover both sentinels, a valid value, repeat-open stability for the same file and distinct IDs for separate files on one test volume. These are source/test assertions; no Windows-native execution is evidenced for this exact head.
- No new direct defect was confirmed in this scoped FILE_ID_INFO implementation. The 64-bit volume serial + 128-bit file ID is a filesystem/volume/host-scoped handle identity, not a globally unique or permanent approval token; restore/clone/reformat/migration and ID reuse remain relevant. Any future enforcement must reacquire the handle and revalidate identity plus content digest immediately before the operation.

### Exact-head CI, review and ancestry

- Exact-head `pull_request` and `push` workflow-run queries for `6849135914ed13141813e618128b0e23ad70efe4` returned no runs; combined commit status returned no contexts. **Exact-head Rust Core Tests and Contract Validation are UNVERIFIED.** Older successful runs on prior SHAs are not evidence for this head.
- PR #66 is open/draft/non-mergeable; formal review submissions: 0; inline review threads: 0. Independent Windows SDK/header and FFI review remains absent.
- Declared base `6b101dee9dcad77d048812c2311b4970c15f5030`: 22 ahead / 0 behind (merge base equals declared base). Live parent PR #65 head `c462136b11d87d6e9a6600664ea8f9eca2e8c2d2`: PR #66 is 22 ahead / 11 behind, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`. GitHub reports mergeable=false. Aggregate compare counts do not prove the resolved combined tree or justify a rebase/cherry-pick; require a Git-enabled ordered-parent, unique-commit and resolved-tree audit before integration.
- PR #67 and PR #70 remain separate divergent downstream branches. Do not infer that their NTFS allowlist or real secondary-volume mountpoint test is integrated into PR #66 or vice versa. Inherited gates remain: independent Windows SDK/FFI and native runtime review, NTFS-only handle-bound filesystem admission, real mounted-folder/secondary-volume coverage, `OBJ_DONT_REPARSE` contract, IOSB/NTSTATUS semantics, and macOS F-10 retained-descriptor rename-out confinement. Keep security-sensitive macOS capture disabled until F-10/firmlink acceptance is resolved.

**Disposition:** scoped exact-current-source review refreshed; no new direct FILE_ID_INFO defect confirmed. Exact-head CI, Windows-native runtime evidence, independent review and live-parent resolved-tree reconciliation remain open. Keep PR #66 draft/open. No merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #66 exact-live-head and live-parent reconciliation refresh — 2026-12-11

Reviewed docs-inclusive PR #66 head `59e9377ef6c1381698c9c4eac8684a5597e3785b`; source head remains `6849135914ed13141813e618128b0e23ad70efe4`, and `core/loco-core/src/windows_root_handle.rs` blob `b9c44065841a702507c68c3152b14c91b9859e04` is unchanged.

- Rechecked the x64 `FILE_ID_INFO` declaration: 24-byte size, 8-byte alignment, 64-bit volume serial at offset 0 and 16-byte file ID at offset 8. The `GetFileInformationByHandleEx` declaration uses the Windows system ABI, BOOL-compatible return and class 18; the query passes the exact writable buffer size and fails closed on API failure.
- Root/directory and final-file identity use the same handle-derived query. The legacy 32-bit volume serial / 64-bit file-index pair is not used as an identity fallback. The adapter rejects reparse points and link-count values other than one; all-zero and all-0xFF IDs are rejected. No new direct defect was confirmed in the scoped FILE_ID_INFO source.
- The existing test proves same-file repeat-open stability, distinct-file separation, and sentinel rejection. It does not directly assert that two hard-link paths produce the same file ID; the independent single-link rejection remains the operative guard and hard-link behavior should remain an explicit validation point.
- Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**: no `pull_request`, `push` or `workflow_dispatch` runs and no combined status contexts exist for `59e9377...`. No Windows-native test execution is claimed. Formal reviews and inline threads: 0; independent Windows SDK/FFI review absent.
- Live parent PR #65 is at `c338ad1c37d115a7d928e0df1e9cc4ea2a65e14b`; compare #65 -> #66 is 23 ahead / 12 behind, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`. PR #66 remains open/draft/non-mergeable.
- PR #67 and PR #70 remain divergent downstream trees (27 ahead / 16 behind and 50 ahead / 16 behind respectively, against #66; merge base `f79c1c381ce0ac2657373b0ad7927c103bd885be`). Neither downstream feature is proven integrated into this branch. Require Git-enabled ordered-parent, unique-commit and resolved-tree review before any rebase or integration.
- Inherited gates remain: NTFS-only handle-bound admission and real secondary-volume coverage in the final resolved Windows tree; independent Windows SDK/FFI/native review; `OBJ_DONT_REPARSE` runtime/support contract; IOSB/NTSTATUS semantics; and critical macOS F-10 retained-descriptor same-volume rename-out confinement. File identity is not a durable approval token; enforcement needs fresh handle and digest revalidation.

**Disposition:** scoped current-source review and live-parent/downstream ancestry refresh complete; no new direct FILE_ID_INFO defect confirmed. Exact-head CI, Windows runtime evidence, independent review and Git-enabled resolved-tree reconciliation remain open. Keep PR #66 draft/open; no merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #66 exact-live-head scoped review — Windows FILE_ID_INFO identity — 2026-12-12

- Re-fetched PR #66 at exact head `7ea1f25a0700b0000d78990fa6df2b9b2cc5a548`; branch `security/windows-file-id-info`; Rust source blob `b9c44065841a702507c68c3152b14c91b9859e04` (1,403 lines). Reviewed the complete three-file unique diff and current source call sites.
- `GetFileInformationByHandleEx` is called with information class 18 (`FileIdInfo`) on already-opened directory and regular-file handles. The x64 `FILE_ID_INFO` representation is asserted as 24 bytes, 8-byte alignment, volume serial offset 0 and 16-byte file ID offset 8. The call passes the exact writable buffer size; API failure maps to a fail-closed metadata error. Identity retains the 64-bit volume serial and complete 128-bit ID; no legacy 32-bit serial/64-bit file-index fallback is used.
- All-zero and all-0xFF reserved file IDs are rejected before constructing the identity. Tests cover both sentinels, a valid ID, repeat-open stability and distinct IDs for separate files on one volume. Directory and final-file identity use the same handle-derived query. The identity is filesystem/volume/host scoped, not a permanent approval token; any later enforcement requires fresh handle reacquisition and content-digest verification.
- **No new direct defect was confirmed in this scoped FILE_ID_INFO delta.** A remaining test-coverage improvement is to assert hard-link identity equivalence explicitly (two paths to one file should return the same handle-derived ID), while preserving the adapter's separate single-link rejection policy. Existing distinct-file tests do not prove this hard-link case.
- Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**: pull_request and push workflow lookups returned zero runs and combined status returned zero contexts for `7ea1f25...`. No Windows-native execution is claimed. Formal review submissions: 0; inline review threads: 0; independent Windows SDK/FFI review absent.
- PR #66 remains open/draft/non-mergeable. Declared base `6b101dee9dcad77d048812c2311b4970c15f5030`: 24 ahead / 0 behind, merge base equals declared base. Live PR #65 final docs-inclusive head is `011736bf6fac41bc193589fbb8fda5f164c69ff3`; comparison #65 -> #66 is 24 ahead / 13 behind, diverged at `6b101dee...`. REST counters do not prove ordered-parent preservation or the resolved tree. Git-enabled unique-commit/ordered-parent/resolved-tree audit is mandatory before any ancestry operation.
- PR #67 and PR #70 remain separate downstream acceptance branches; their NTFS allowlist and real secondary-volume mountpoint evidence must not be assumed integrated into PR #66. Inherited `OBJ_DONT_REPARSE`, IOSB/NTSTATUS, filesystem/mount admission, independent Windows SDK/FFI and macOS F-10 gates remain open.

**Disposition:** scoped current-head source review complete with no new direct defect confirmed. Keep PR #66 draft/open and unaccepted pending exact-head CI, explicit hard-link identity regression, independent Windows SDK/FFI review and Git-enabled parent/resolved-tree reconciliation. No source, base, PR state or branch history changed.


## PR #66 exact-current-head refresh — Windows FILE_ID_INFO — 2026-12-12

- Re-fetched PR #66 at live head `6277815e6cc9dee7cdc9f715fd04969f87b94111`, declared base `6b101dee9dcad77d048812c2311b4970c15f5030`, branch `security/windows-file-id-info`. The source file blob remains `b9c44065841a702507c68c3152b14c91b9859e04`; the current PR has three changed paths (Windows adapter, development roadmap and this review document). The implementation under review is unchanged from the previously scoped source review.
- Rechecked `GetFileInformationByHandleEx` with information class 18 (`FileIdInfo`) on owned directory and regular-file handles; 24-byte x64 layout, 8-byte alignment and field offsets are compile-time asserted. Identity retains the 64-bit volume serial and full 128-bit file ID. Query failure and all-zero/all-`0xFF` IDs fail closed; there is no legacy file-index identity fallback.
- Directory and final-file metadata use the handle-derived identity query. Existing tests cover sentinel rejection, a valid identifier, repeat-open stability and distinct files. The adapter separately rejects files whose link count is not one; do not weaken that policy. A direct hard-link identity-equivalence test remains a useful coverage improvement, but no new direct source defect was confirmed in this scoped review.
- Identity remains filesystem/volume/host scoped, not a durable approval token. Any later authorization must reacquire the target handle and revalidate identity plus content digest immediately before enforcement.
- Exact-head Rust Core Tests and Contract Validation lookups for `6277815e6cc9dee7cdc9f715fd04969f87b94111` returned no pull-request or push runs; combined status has no contexts. **Exact-head CI and Windows-native execution are UNVERIFIED.** Formal review submissions: 0; inline review threads: 0; independent Windows SDK/FFI review absent.
- PR #66 remains open/draft/non-mergeable. Declared base is `6b101dee9dcad77d048812c2311b4970c15f5030` (compare 25 ahead / 0 behind). Live parent PR #65 head is `011736bf6fac41bc193589fbb8fda5f164c69ff3`; compare #65 -> #66 is 25 ahead / 13 behind, diverged at `6b101dee9dcad77d048812c2311b4970c15f5030`. Git-enabled ordered-parent, unique-commit and resolved-tree audit remains mandatory before any ancestry repair.
- Live downstream PR #67 compares 30 ahead / 18 behind against #66, diverged at `f79c1c381ce0ac2657373b0ad7927c103bd885be`. PR #70 compares 53 ahead / 18 behind, with the same merge base. Their handle-bound NTFS admission and real secondary-volume coverage are not proven integrated into #66. Preserve these as separate reconciliation requirements.
- Inherited acceptance gates remain: NTFS-only handle-bound filesystem admission; real secondary-volume/mounted-folder coverage; `OBJ_DONT_REPARSE` runtime/support contract; IOSB/NTSTATUS semantics; independent Windows SDK/FFI review; and macOS F-10 retained-descriptor rename-out confinement.

**Disposition:** exact-current-head source review refreshed; no new direct FILE_ID_INFO defect confirmed. Keep PR #66 open/draft and unaccepted pending exact-head CI, hard-link coverage decision, independent Windows SDK/FFI review and Git-enabled parent/resolved-tree reconciliation. No source, PR state, base or branch history changed.

## PR #66 exact-live-head scoped review — Windows FILE_ID_INFO identity — 2026-12-14

- Re-fetched PR #66 at exact head `8b2a8d82c98f42cc556df4693f700273e598ed4c`; branch `security/windows-file-id-info`; open/draft/non-mergeable. Complete changed paths: `core/loco-core/src/windows_root_handle.rs`, `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md`, and this review document. Rust source blob: `b9c44065841a702507c68c3152b14c91b9859e04`.
- Re-reviewed the unique Rust delta and call sites. `GetFileInformationByHandleEx` is called with information class 18 (`FileIdInfo`) on already-opened owned directory and regular-file handles. The x64 `repr(C)` structure is compile-time asserted as 24 bytes, alignment 8, volume serial offset 0 and 16-byte file ID offset 8. The query passes the exact buffer size; API failure and all-zero/all-0xFF reserved file IDs fail closed. Identity uses the 64-bit volume serial and full 128-bit file ID; there is no fallback to the legacy 32-bit serial/64-bit file-index pair.
- Directory and final-file identity use the same handle-derived query. Existing link-count metadata is still checked by capture and rejects files whose link count is not exactly one. Tests cover sentinel rejection, valid ID, same-file repeat-open stability and distinct-file separation. The remaining explicit coverage opportunity is a hard-link fixture proving the two names resolve to the same file ID and the adapter rejects the link-count policy; this is not a confirmed implementation defect.
- **No new direct defect was confirmed in this scoped FILE_ID_INFO delta.** The identity remains volume/filesystem/host scoped, not a permanent approval identifier; later enforcement must reacquire the target handle and revalidate identity plus content digest immediately before use.
- Exact-head Rust Core Tests and Contract Validation queries for `8b2a8d82c98f42cc556df4693f700273e598ed4c` returned no pull_request/push runs; combined status has no contexts. **Exact-head CI and Windows-native execution are UNVERIFIED.** Older green runs on other SHAs do not validate this head.
- PR #66 declares base SHA `6b101dee9dcad77d048812c2311b4970c15f5030`; live PR #65 head is `011736bf6fac41bc193589fbb8fda5f164c69ff3`. Compare live #65 -> #66 is diverged **26 ahead / 13 behind**, merge base `6b101dee...`. GitHub reports non-mergeable. This does not prove ordered ancestry or resolved-tree composition; require Git-enabled unique-commit/ordered-parent/resolved-tree reconciliation before history operations.
- Formal review submissions: 0; inline review threads: 0; independent Windows SDK/header and FFI review absent. Inherited gates include NTFS-only handle-bound admission, real secondary-volume/mounted-folder evidence, `OBJ_DONT_REPARSE` support semantics, IOSB/NTSTATUS correctness, and critical macOS F-10 retained-descriptor rename-out confinement. Downstream #67/#70 admission/mount tests must not be assumed present in #66.

**Disposition:** scoped exact-live-head FILE_ID_INFO review complete with no new direct defect confirmed. Keep PR #66 draft/open pending exact-head CI, Windows-native execution, explicit hard-link coverage decision, independent SDK/FFI review and live-parent resolved-tree reconciliation. No source, PR state, base or branch history changed.
