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


## Follow-up test — nested APFS volume boundary (2026-11-23)

PR #69 adds a macOS CI fixture that creates a sparse APFS disk image and mounts it beneath a temporary workspace root. The dedicated native test confirms the workspace and nested volume both report `apfs`, confirms their `st_dev` values differ, creates a file on the mounted volume, and requires capture through the workspace-relative path to fail with `AcquisitionFailed`.

This directly exercises the adapter's existing same-device descendant rule against a distinct mounted APFS volume. The test is explicitly invoked by the macOS workflow and is not part of the normal test run unless the fixture is prepared. The job must fail if fixture setup or the dedicated assertion fails.

Scope remains narrow: this does not validate APFS firmlinks, HFS+, network/removable volumes, or every APFS mount arrangement. It also does not establish atomic file-content snapshots. Record the exact-head macOS job result before treating this test as executed evidence.


## Follow-up test — real Windows secondary NTFS volume mountpoint (2026-11-23)

PR #70 adds a Windows CI fixture that creates and attaches a VHDX, formats its partition as NTFS, and assigns it to a directory mounted beneath the workspace. The dedicated test verifies that the workspace and mounted directory resolve to distinct volume-GUID roots, confirms the mounted volume is admitted as NTFS on its own, and requires the workspace-relative directory traversal to fail closed with a reparse, relative-open, or volume-identity error.

This is distinct from the existing junction test: it uses a real secondary volume mountpoint rather than a junction to another directory on the same volume. The workflow explicitly invokes the ignored test and detaches the VHDX in an always-run cleanup step. Treat this as executed native evidence only after the exact-head Windows CI job passes.

The test covers the hosted runner's NTFS behavior only. It does not expand the allowlist or validate ReFS, FAT/exFAT, removable/network filesystems, or all Windows storage/filter-driver combinations.


## Follow-up native mount evidence (2026-11-23)

- **Windows secondary NTFS volume:** PR #70 implementation head `f07175b81f7e6c0526f08c829adb18b6db22dc43`; Rust matrix run `45186946850` and Contract Validation `45186946764` passed. The Windows runner created a separate NTFS VHDX mounted beneath the workspace; the capture traversal test and cleanup passed.
- **Linux same-device bind mount:** PR #71 implementation head `dc5f51419261011d4971076693457bcec7562e17`; Rust matrix run `45187459253` and Contract Validation `45187459247` passed. Ubuntu created a real bind mount whose device identity matched the workspace; the explicit `RESOLVE_NO_XDEV` rejection test passed.
- **Linux distinct ext4 mount:** PR #72 initial implementation head `b6d17385bedc767dd940f5a4347b62151a29f7b9` passed Rust matrix run `45187940996` and Contract Validation `45187941018`. Current PR #72 head `70b592b976def580fdcafcb0ff0d097a6311d2a9` was revalidated in Rust matrix run `45188239997` and Contract Validation run `45188239539`; all Ubuntu, Windows, and macOS jobs passed. Ubuntu created and mounted an ext4 loop image with a distinct device identity; capture failed closed as required.
- **macOS nested APFS volume:** rerun in PR #72's matrix; the APFS sparse-image fixture and dedicated mount-boundary test passed.

These are exact hosted CI environment results, not universal platform guarantees. Linux's bind-mount test proves a case that `st_dev` alone cannot distinguish; `RESOLVE_NO_XDEV` is the enforcement tested. The ext4 loop mount tests a different-device crossing. The Windows result is limited to NTFS and the macOS result to APFS. Firmlinks, HFS+, ReFS, FAT/exFAT, network/removable filesystems, and broader native OS/storage combinations remain outside this evidence.


## Consolidated native validation matrix — 2026-11-24

The following records the implementation and hosted-runner evidence accumulated after the source-level review. Passing CI validates the named runner and fixture only; it is not a certification of every release, filesystem, driver, or mount namespace.

| Review area | Implemented control / policy | Native evidence | Current disposition |
|---|---|---|---|
| Linux resolution and mount boundary | `openat2`, Linux 5.6+, `BENEATH \| NO_SYMLINKS \| NO_MAGICLINKS \| NO_XDEV` for descendants; no path fallback; workspace root may itself be on a separate mount | PR #63 exact-head Rust/contract runs #45181351164 / #45181351240; PR #71 real same-device bind mount #45187459253; PR #72 real ext4 loop mount #45188239997 | Hosted bind and distinct-device mount fixtures pass. Strict policy intentionally rejects all descendant mount crossings, including bind mounts. Kernel/version matrix beyond hosted Ubuntu remains open. |
| Linux read completeness | Require captured byte count to equal initial handle size; reject short/over-length results | PR #62 exact-head Rust/contract runs #45180875554 / #45180875545 | Implemented with deterministic helper coverage; metadata-before/after remains non-atomic. |
| Windows ABI | Compile-time x64 size/alignment/offset assertions for manually declared native structures; compile-time exclusion of non-x86_64 targets | PR #64 exact-head Rust/contract runs #45181579566 / #45181579594 | x64 only. x86 and ARM64 are unsupported. Independent comparison with supported Windows SDK headers remains required. |
| Windows reparse and sharing behavior | `OBJ_DONT_REPARSE` plus post-open reparse checks; strict sharing with no weaker-sharing/path retry | PR #58 symlink tests executed in the PR #65 matrix; PR #65 pre-existing incompatible writer test passed on Windows in run #45181874421 | Directory/final symlink, junction and pre-existing share-conflict tests pass on hosted Windows. This does not cover every reparse tag, filter driver, or storage stack. |
| Windows file identity | `GetFileInformationByHandleEx(FileIdInfo)`; 64-bit volume serial + 128-bit file ID; no legacy fallback | PR #66 exact-head Rust/contract runs #45182566472 / #45182566468; Windows test confirms stable identity for repeated opens and distinct IDs for distinct files | Implemented for x64. IDs are handle-derived filesystem identifiers, not permanent/global approval identifiers. Windows 8 / Server 2012 or later is the documented API baseline; unsupported filesystems fail closed. |
| Windows filesystem admission | Canonical volume-GUID root, fixed-volume check, explicit NTFS allowlist | PR #67 exact-head Rust/contract runs #45182767243 / #45182767334; hosted Windows root test passes | NTFS only. ReFS, FAT/exFAT, network/removable and unknown filesystems remain unsupported. |
| Windows nested volume boundary | Reject traversal into a real secondary NTFS VHDX mounted below workspace | PR #70 exact-head Rust/contract runs #45186946850 / #45186946764; dedicated ignored test explicitly executed and passed in Windows job #45188239997 | Hosted secondary-NTFS volume mountpoint fixture passes; no allowlist expansion. |
| macOS filesystem admission | Query retained root descriptor with `fstatfs`; admit APFS only | PR #68 exact-head Rust/contract runs #45184396095 / #45184396003 | APFS only. HFS+, network/removable and other filesystems remain unsupported/unverified. |
| macOS nested mount boundary | Component-wise `openat(O_NOFOLLOW)`; compare descendant device identity with retained root | PR #69 implementation run #45185300723; dedicated APFS sparse-image test reran and passed in macOS job #45188239997 | Hosted nested-APFS volume fixture passes. Firmlinks are not established by this different-device test; see issue #74. |
| Cross-platform metadata/read semantics | Handle identity and metadata revalidation before/after bounded reads; exact byte count and digest | PRs #58–#72 exact-head matrices; current PR #72 Rust matrix #45188239997 and contract #45188239539 pass | Best-effort mutation detection only; not an atomic content snapshot. Approval enforcement must reacquire and revalidate immediately before an operation. |

### Exact hosted runner versions recorded by PR #72 follow-up CI

The workflow now records the OS/kernel build and the runner workspace filesystem on each platform. Exact head `6acb108a3a6342a3e3c64b1e39a699ede48dbc1e` passed Rust Core Tests run [#45342704201](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342704201) and Contract Validation run [#45342704159](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342704159).

| Hosted runner | Recorded environment | Native fixtures executed |
|---|---|---|
| `ubuntu-latest` | Ubuntu 26.04.1 LTS; kernel `7.0.0-1020-azure`; runner temp path on ext4 | Real same-device bind mount and distinct-device ext4 loop mount; both explicit rejection tests passed |
| `macos-latest` | macOS 26.7.2; build `25G332` | Nested APFS sparse-image mount; explicit rejection test passed |
| `windows-latest` | Windows Server 2025 Datacenter; version `10.0.26100`, build `26100`, 64-bit; runner temp volume NTFS | Pre-existing incompatible writer, real secondary NTFS VHDX mountpoint; both explicit tests passed |

The hosted-runner labels remain moving targets. These records improve reproducibility for this run but do not constitute a pinned multi-version support matrix.

### Supported prototype baseline

- **Linux:** kernel 5.6+ with `openat2` and the required resolution flags; descendant mount and bind-mount crossings rejected. Hosted Ubuntu tested with a same-device bind mount and a distinct ext4 loop mount.
- **macOS:** APFS workspace roots only for the current snapshot prototype; hosted nested APFS mount crossing tested. The separate firmlink entry-signal question remains unresolved in issue #74.
- **Windows:** x64 only, Windows 8 / Windows Server 2012 or later for `FileIdInfo`, fixed canonical volume-GUID roots, NTFS only; hosted symlink/reparse, sharing, identity and secondary NTFS volume mount tests pass.

### Remaining priority-2 gates

1. Independent review of the Windows x64 FFI declarations against the exact supported Windows SDK headers and native flags/status handling.
2. Pin and test explicit OS/kernel build versions rather than relying only on moving GitHub-hosted runner labels (`ubuntu-latest`, `macos-latest`, `windows-latest`).
3. Decide whether additional Linux filesystems and mount namespaces are supported; current ext4 fixture is one hosted-runner case.
4. Keep HFS+, ReFS, FAT/exFAT, network/removable filesystems, x86/ARM64 Windows, and untested macOS releases explicitly unsupported until separate fixtures and review exist.
5. Keep the macOS firmlink pre-open entry signal separate from the nested-volume `st_dev` result; the latter does not close issue #74.
6. Obtain independent security review of the full adapter stack before changing draft/merge readiness.

**Disposition:** the high-priority implementation gaps identified by F-01, F-02, F-03, F-05, F-06 and F-07 have corresponding code/policy changes and hosted CI evidence; F-04/F-08 have targeted native fixtures on the named runner. Priority 2 is materially advanced but remains **partially complete** until the SDK/version matrix and independent review gates are satisfied.

## PR #72 current-head review — 2026-12-09

- Reviewed branch `test/linux-distinct-filesystem-mount-boundary` at implementation/documentation head `a816d32c01b9bc910d0345f7648b74e823299e69`, then corrected the inherited Linux bind-mount teardown on this stacked branch in workflow commit `9c85efca6009bda67384f4647b7e3aa9e4fd0d9c`.
- The distinct-filesystem fixture creates a 128 MiB ext4 image, loop-mounts it below a separate workspace, writes a sentinel and exports the workspace path. The ignored native test explicitly asserts workspace and mountpoint `st_dev` differ, verifies the sentinel, and requires the actual adapter capture to fail with `AcquisitionFailed`. The adapter uses `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV` for descendant acquisition.
- Exact implementation-head Rust Core Tests [#45342942931](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342942931) passed Ubuntu/macOS/Windows; Contract Validation [#45342942935](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342942935) passed. Ubuntu job `138270635278` explicitly prepared both bind and ext4 fixtures, passed both dedicated tests and completed both teardown steps. macOS APFS and Windows NTFS fixture/test/cleanup steps passed on their respective matrix jobs.
- **Inherited cleanup defect corrected on PR #72:** its prior bind-mount teardown used `set +e` and unconditional `exit 0`, which could mask failed `umount` and leave a mount active. Workflow commit `9c85efc` now uses `set -euo pipefail`, reports and preserves fixtures on unmount failure, rechecks mount state before deletion, and asserts both fixture paths are removed. This mirrors the fail-visible remediation already present on current PR #71.
- PR #72 still declares base SHA `dc5f51419261011d4971076693457bcec7562e17`, while current PR #71 head is `a46e384c0c890becd054d038fb1c68f29bd7c043`. Compare is **10 ahead / 4 behind**, diverged at `dc5f514...`; GitHub reports non-mergeable. The PR #72 branch is therefore not yet reconciled with the parent remediation history. Do not infer integration from the matching cleanup content; perform a Git-enabled unique-commit and resolved-tree audit before any history operation.
- No formal review submissions or inline review threads exist. The author-authored discussion note is not independent approval. Independent Linux/native filesystem security review remains outstanding. Hosted CI evidence is specific to the recorded runner and ext4 fixture; it does not establish all kernel/filesystem/mount-namespace combinations or atomic snapshot semantics.
- **Disposition:** scoped PR #72 source/workflow review completed; no new defect in the ext4 fixture/test was confirmed. The inherited cleanup defect was corrected in the branch, but new-head CI, parent ancestry reconciliation and independent review remain gates. Keep PR #72 draft/open; no merge/close/rebase/force-push/branch deletion.


## PR #72 exact-current-head review refresh — 2026-12-09

- Current head `ce8d99b9e6ad4cb8bc208d149aff45f4ccacfd9d` retains the 128 MiB ext4 loop-mount fixture, sentinel, distinct `st_dev` assertion and explicit adapter rejection test. `RESOLVE_NO_XDEV` remains the relevant descendant mount-boundary control.
- The inherited bind-mount cleanup correction is present in the workflow: fail-visible unmount, fixture preservation on failure, mount recheck and post-removal assertions. Exact-head CI for this corrected workflow was not discoverable for commit `9c85efca6009bda67384f4647b7e3aa9e4fd0d9c` or current head; historical run #45342942931/#45342942935 predates it.
- Against current PR #71 head `a46e384c0c890becd054d038fb1c68f29bd7c043`, PR #72 is 13 ahead / 4 behind, diverged at `dc5f51419261011d4971076693457bcec7562e17`; GitHub reports non-mergeable. Git-enabled resolved-tree/unique-commit audit is required before ancestry changes.
- No formal reviews/inline threads or independent Linux-native review. Keep draft/open; exact-head CI and ancestry reconciliation remain mandatory.


## PR #72 ext4 fixture teardown remediation — 2026-12-09

- Re-reviewed the current branch workflow and corrected the distinct ext4 loop-mount teardown in commit `490f6a6e27820559b2d1409ae7d96339531e5f7d`.
- The cleanup now classifies `mountpoint -q` exit status explicitly: 0 = mounted, 32 = confirmed not-mounted, and all other statuses = unknown/error. It includes deterministic shell assertions for 0, 32, 1 and 127 before fixture cleanup.
- If the initial state is unknown, unmount fails, or the post-unmount state is anything other than confirmed not-mounted, the job fails and preserves the workspace/image. Removal occurs only after confirmed absence; both workspace and image are checked absent afterward.
- This addresses the permissive cleanup path identified in the prior PR #72 review. It does not by itself validate runtime behavior; exact-head CI remains required, and the classifier assertions execute only when the Linux cleanup step runs.
- PR #72 remains draft/open and diverged from its parent. Do not merge/rebase/retarget until Git-enabled unique-commit and resolved-tree reconciliation is complete. Independent Linux-native security review remains outstanding.

## PR #72 exact-current-head review — ext4 mount boundary and inherited teardown — 2026-12-10

- Re-fetched PR #72 at head 46fcfce09d23d66d6702edbd5204f898e444dd73; reviewed all four changed paths and Linux adapter source blob 8e6ec7139ab6684e557e313405593a85e2d13bba.
- The Linux workflow creates a 128 MiB ext4 image, mounts it below a separate workspace, writes a sentinel, and explicitly invokes the ignored native test. The test verifies distinct device IDs, confirms sentinel visibility, and requires capture to fail closed. Linux teardown classifies mountpoint status 0/32/unknown, rejects unknown state, checks unmount, confirms absence, then removes and verifies workspace/image cleanup. No new direct defect confirmed in the scoped ext4 source/test/cleanup path.
- Blocking inherited Windows teardown finding: current workflow still uses $ErrorActionPreference = Continue, unchecked mountvol /D, suppresses mountvol /L stderr, treats output as mounted only when exit code is zero and output truthy, performs best-effort deletion and unconditionally exits zero. Query errors and cleanup failures can be masked as success. Port the checked stdout/stderr/exit classifier and verified cleanup from hardened PR #70.
- Blocking inherited macOS teardown finding: APFS cleanup still uses set +e, unchecked hdiutil detach, best-effort removal and unconditional exit 0. Port PR #69's checked detach, post-detach absence verification, preserve-image-on-failure and verified cleanup.
- Exact-head Rust Core Tests and Contract Validation returned no runs for pull_request, push or workflow_dispatch. Exact-head CI is UNVERIFIED.
- Live PR #71 parent head c16138f5207239751f0ebb55e3c91f9009966d40; compare #71 -> #72 16 ahead / 7 behind, diverged at dc5f51419261011d4971076693457bcec7562e17. PR #72 is non-mergeable and declares the stale base. Git-enabled ordered-parent/unique-commit/resolved-tree audit required.
- Formal reviews: 0; inline threads: 0; independent Linux-native review absent. Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/72#issuecomment-7587631562.
- Disposition: keep PR #72 open/draft; Linux ext4 boundary is scoped-reviewed, but exact-head CI, Windows/macOS teardown fixes, ancestry audit and independent Linux-native review remain blockers. No merge/close/rebase/retarget/cherry-pick/force-update/branch deletion.

## PR #72 Windows/macOS fixture cleanup remediation — 2026-12-10

- Found inherited fail-open teardown in both Windows and macOS workflow steps.
- Ported the checked Windows cleanup from PR #70 and strict APFS cleanup from PR #69 in workflow commit `5339567c6a7e59ddf8fc6e0ed20445efe2d85cc5`.
- Windows now captures mountvol stdout/stderr/exit status, classifies mounted/not-mounted/unknown, rejects query errors, checks detach and confirms absence before deletion, and verifies workspace/VHDX/helper-script cleanup. macOS now checks detach and post-detach mount absence, preserves the image on failure and verifies cleanup.
- Re-fetched workflow blob `944f6cf334c5d28e6198fb164ea680e6d3c0780a`; both blocks are fail-visible. Linux bind and ext4 teardown blocks are unchanged.
- Exact-head Rust Core Tests and Contract Validation are absent for this commit. **Source remediation verified; runtime CI pending.**
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/72#issuecomment-7587678330.


## PR #72 exact-current-head review — 2026-12-11

- Reviewed PR #72 / `test/linux-distinct-filesystem-mount-boundary` at docs-inclusive head `141f9df0ea45ed193a2a645e51c3211f43b3ffb1`, the complete four-path diff, current Linux snapshot adapter and Rust Core Tests workflow.
- Linux snapshot acquisition uses `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The dedicated ext4 fixture creates a 128 MiB image, mounts it beneath a separate workspace, writes a sentinel, and invokes the ignored native test. The test verifies distinct workspace/mountpoint `st_dev`, confirms sentinel visibility, and requires capture to fail closed with `AcquisitionFailed`.
- Linux ext4 teardown classifies mountpoint exit status 0 as mounted, 32 as confirmed not-mounted, and all other statuses as unknown/error. It fails closed and preserves the fixture on unknown state or unmount failure, rechecks absence before deletion, then verifies workspace/image removal. Windows and macOS cleanup in this current PR workflow also use explicit result checks and post-detach verification.
- No new direct defect was confirmed in this scoped ext4 test/current Linux adapter review. Evidence is limited to the fixture and hosted runner; it does not prove all Linux filesystems, kernels, mount namespaces or atomic snapshot semantics.
- Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**: Actions lookups for `pull_request` and `push` at `141f9df...` returned no runs and the combined commit status has zero contexts. Historical successful runs in the PR description belong to earlier heads and are not transferable.
- Live PR #71 parent head is `6ccdcfd04e4006dbcd487c7ee56dd55dd5a0cfa4`; compare #71 -> #72 is 19 ahead / 12 behind, diverged at `dc5f51419261011d4971076693457bcec7562e17`; GitHub reports PR #72 non-mergeable. Git-enabled ordered-parent, unique-commit and resolved-tree audit remains mandatory. Formal review submissions: 0; inline review threads: 0; independent Linux-native review absent.
- Review comment posted: https://github.com/Veeresh-11/Loco-Agent/pull/72#issuecomment-7625297403.
- Disposition: keep PR #72 open/draft. Exact-head CI, inherited parent-stack reconciliation, independent native review and final resolved-tree verification remain blockers. No merge/close/rebase/retarget/cherry-pick/force update/branch deletion.


## PR #72 exact-current-head review refresh — 2026-12-12

- Refreshed PR #72 at docs-inclusive head `416f29806a90c4428938da73616fb274ee8efe03`. Compare from previously reviewed head `141f9df0ea45ed193a2a645e51c3211f43b3ffb1` is 1 ahead / 0 behind; the sole new commit changes this native review document only. Linux source blob remains `8e6ec7139ab6684e557e313405593a85e2d13bba`; Rust Core Tests workflow blob remains `944f6cf334c5d28e6198fb164ea680e6d3c0780a`.
- Re-read the complete four-path PR patch, current Linux adapter and workflow. The ext4 test verifies distinct workspace/mountpoint `st_dev`, confirms the mounted sentinel is readable, and requires `LinuxWorkspaceSnapshotAdapter::capture` to fail closed. The adapter's descendant `openat2` call uses `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. Linux ext4 teardown classifies util-linux `mountpoint` statuses 0/32/other as mounted/confirmed-absent/unknown; it fails closed on unknown or failed unmount, rechecks absence, and verifies fixture deletion.
- **Inherited macOS cleanup remains stale:** PR #72's workflow only checks whether the expected mount path appears in textual `mount` output before detaching by mountpoint. It does not identify all attached devices by backing-image identity, detach an image attached elsewhere or in an unmounted state, re-query image attachment absence, or preserve the image on unknown plist/attachment state. Live PR #71 workflow blob `c1e24344deb92e28ff1ee425be41c5c817f11611` contains the newer `hdiutil info -plist` / backing-image-identity cleanup. This newer cleanup is not present in PR #72 workflow blob `944f6cf334c5d28e6198fb164ea680e6d3c0780a`.
- **Windows attachment-state gap remains:** the current checked `mountvol` classifier confirms mountpoint state, and DiskPart reports detach success, but the workflow does not independently query whether the VHDX is still attached when it is not mounted. Do not claim complete VHDX attachment cleanup until a validated attachment-state query is added.
- Exact-head Rust Core Tests lookups for `pull_request`, `push`, and `workflow_dispatch` at `416f29806a90c4428938da73616fb274ee8efe03` returned 0 runs; combined status returned 0 contexts. Exact-head Rust/Contract CI is **UNVERIFIED**. Historical green runs in the PR description apply to older heads. Formal review submissions: 0; inline review threads: 0; independent Linux-native security review absent.
- Live PR #71 head is `6ccdcfd04e4006dbcd487c7ee56dd55dd5a0cfa4`; PR #72 base SHA is `dc5f51419261011d4971076693457bcec7562e17`. Compare live #71 -> #72: **20 ahead / 12 behind**, diverged at `dc5f51419261011d4971076693457bcec7562e17`; GitHub reports PR #72 non-mergeable. REST compare is not an ordered-parent, unique-commit or resolved-tree audit.
- **Scoped result:** no new direct defect confirmed in the ext4 boundary test or Linux `RESOLVE_NO_XDEV` acquisition path. The review is not an independent Linux-native security approval. Keep PR #72 open/draft pending APFS cleanup reconciliation, VHDX attachment-state verification, exact-head CI, Git-enabled ancestry/resolved-tree audit and independent Linux-native review.

**Disposition:** no merge, close, rebase, retarget, cherry-pick, force update or branch deletion.


## Exact-current-head review refresh — PR #72 — 2026-12-12

- Refreshed PR #72 at current docs-inclusive head `e87379660399c4c3004d9b12f2c0f21c11b52038`. It is two commits ahead of the previously reviewed head `416f29806a90c4428938da73616fb274ee8efe03`; GitHub compare identifies only documentation changes in `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md` and this review document. Linux adapter source blob remains `8e6ec7139ab6684e557e313405593a85e2d13bba`; workflow blob remains `944f6cf334c5d28e6198fb164ea680e6d3c0780a`.
- Re-read the current Linux adapter and complete PR patch. Descendant acquisition uses `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The ext4 fixture creates a distinct-device loop mount, writes a sentinel, explicitly runs the ignored native test, verifies distinct `st_dev`, confirms sentinel visibility and requires capture to fail closed. Linux teardown classifies mountpoint status 0/32/other as mounted/confirmed-absent/unknown; unknown state and unmount failure preserve the fixture, absence is rechecked before deletion, and workspace/image removal is verified. No new direct defect was confirmed in the Linux adapter or distinct-filesystem test path during this scoped refresh.
- **Inherited APFS cleanup finding remains open:** current PR #72 workflow blob `944f6cf334c5d28e6198fb164ea680e6d3c0780a` identifies the mount by textual `mount` output and detaches by expected mountpoint. It does not query `hdiutil info -plist` to find every device attached to the sparse image by backing-image identity, handle attached-but-unmounted state, re-query attachment absence, or preserve the image when attachment state is unknown. PR #71's current workflow blob `c1e24344deb92e28ff1ee425be41c5c817f11611` contains that newer image-identity cleanup. Port/reconcile that exact behavior before accepting the stacked workflow.
- **Windows VHDX attachment-state gate remains open:** PR #72 checks DiskPart detach and `mountvol` mountpoint state, but neither is an independent query proving the VHDX is detached when it remains attached but has no mountpoint. The workflow contains no validated virtual-disk attachment query. Do not describe VHDX teardown as fully verified for this state.
- Exact-head Rust Core Tests lookups for `pull_request` and `push` at `e87379660399c4c3004d9b12f2c0f21c11b52038` returned zero runs; combined commit status returned zero contexts. **Exact-head Rust Core Tests and Contract Validation are unverified.** Historical successful runs are for earlier heads and do not validate this head. Formal review submissions: 0; inline review threads: 0; independent Linux-native security review absent.
- Live PR #71 head: `6ccdcfd04e4006dbcd487c7ee56dd55dd5a0cfa4`; PR #72 declared base SHA: `dc5f51419261011d4971076693457bcec7562e17`. Compare live PR #71 branch to PR #72 branch: **22 ahead / 12 behind**, diverged at `dc5f51419261011d4971076693457bcec7562e17`; PR #72 remains non-mergeable. Compare against `main`: 231 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. These REST comparisons do not establish ordered-parent preservation or a correct resolved tree. A Git-enabled worktree remains mandatory before any history mutation.
- Branch census was re-paginated to terminal exhaustion: 100 + 100 + 4 + 0 = **204 unique live branch names**. The canonical register's latest prior reconciliation records 204 unique names with zero missing/stale; current exact-head review status is not complete for all branches. **All branches reviewed: NO.**

**Disposition:** PR #72's Linux ext4 boundary source/test path is scoped-reviewed with no new direct defect found. Keep PR #72 draft/open. Required next work: reconcile the PR #71 parent and PR #72 unique histories in a Git-enabled worktree; port APFS image-identity cleanup; add independently verified Windows VHDX attachment-state cleanup; run exact-head Rust/Contract CI; obtain independent Linux-native review. No merge, close, rebase, retarget, cherry-pick, force update or branch deletion.


## PR #72 exact-current-head review refresh — 2026-12-12 (d828da04)

- Refreshed live PR #72 metadata: branch `test/linux-distinct-filesystem-mount-boundary`, head `d828da04f61c4ea439b1ff6b272a3caed1af4f5f`, base branch `test/linux-real-bind-mount-boundary`, declared base SHA `dc5f51419261011d4971076693457bcec7562e17`; open/draft/non-mergeable. Current source blob remains `8e6ec7139ab6684e557e313405593a85e2d13bba`; current workflow blob remains `944f6cf334c5d28e6198fb164ea680e6d3c0780a`. The docs-only head movement does not change the previously reviewed implementation/workflow.
- Re-read the complete PR #72 four-path patch and the full current workflow. Linux adapter descendant opens continue to use `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The ext4 test proves the fixture has a distinct `st_dev`, reads the mounted sentinel and requires capture to return `AcquisitionFailed`; the workflow explicitly invokes the ignored test. Linux teardown distinguishes mountpoint status 0/32/other, rejects unknown state, checks unmount, rechecks confirmed absence and verifies fixture/image removal. No new direct defect was confirmed in this scoped Linux source/test/teardown review.
- **APFS cleanup remains a blocking inherited workflow gap.** PR #72 workflow checks textual `mount` output for the expected mountpoint and detaches by that mountpoint. It does not enumerate `hdiutil info -plist` attachment records by canonical backing-image path, handle attached-but-unmounted or differently mounted image state, detach every matching device, re-query that no image attachment remains, or preserve the sparse image on unknown attachment state. Current PR #71 workflow blob `c1e24344deb92e28ff1ee425be41c5c817f11611` contains the newer backing-image-identity approach; PR #72 workflow blob `944f6cf334c5d28e6198fb164ea680e6d3c0780a` does not. Static presence in #71 is not runtime validation of the #72 resolved stack.
- **Windows VHDX attachment-state verification remains incomplete.** The PR #72 workflow checks DiskPart's process exit code and classifies `mountvol /L` stdout/stderr/exit status for the mountpoint, but it does not independently query the virtual-disk attachment state by VHDX image path. A VHDX that remains attached but has no mountpoint is not positively classified as detached. Add a supported Windows Storage/virtual-disk attachment query, fail closed on query errors/ambiguous results, and test attached, detached, attached-but-unmounted and query-failure states before deleting the image.
- Current PR #71 metadata still reports head `6ccdcfd04e4006dbcd487c7ee56dd55dd5a0cfa4`, base SHA `f07175b81f7e6c0526f08c829adb18b6db22dc43`, and non-mergeable. Its workflow blob is `c1e24344deb92e28ff1ee425be41c5c817f11611`. Compare #71 -> #72 remains **22 ahead / 12 behind**, merge base `dc5f51419261011d4971076693457bcec7562e17`; GitHub reports non-mergeable. REST compare counters do not prove ordered-parent preservation, unique commit membership or the resolved tree. The earlier Git clone attempt failed because this environment could not resolve `github.com`; no Git-enabled graph/tree is available, so no history mutation is safe.
- Exact-head checks at #72 `d828da04...`: Rust Core Tests `pull_request` runs = 0; `push` runs = 0; combined status contexts = 0. Exact-head Contract Validation is not evidenced. **Exact-head CI remains unverified.** PR #72 formal review submissions = 0; inline review threads = 0; independent Linux-native review absent. PR #71 has one scoped COMMENT review, not approval.
- **Disposition:** scoped Linux ext4/adapter review remains clean; PR #72 is not accepted. Keep it draft/open until a Git-enabled resolved-tree reconciliation preserves both Linux fixtures and all platform protections, APFS backing-image identity cleanup and Windows VHDX attachment-state verification are integrated and tested, exact-head Rust/Contract CI passes with teardown logs inspected, and independent Linux-native security review is recorded. Do not merge, close, rebase, retarget, cherry-pick, force-update or delete branches from REST comparison data alone.


## PR #72 APFS and Windows VHDX attachment-state remediation — 2026-12-12

- Current PR #72 head: `2e98585768ffce6a3dc47334fa7c2e6c771598ed` (open/draft/non-mergeable). Workflow blobs: Rust Core Tests `94b754bfd7ea57bdef7ec0743c57b76bca4ab555`; Contract Validation `5d80f96d4f90e1c8e3841aa8e1c77e40e78375a4`.
- **APFS source remediation:** replaced mountpoint-only textual detection with PR #71's backing-image identity approach. The cleanup captures `hdiutil info -plist`, parses plist with Python, resolves the image path, collects every matching `dev-entry`, rejects matching records without device identity, detaches each device, re-queries to prove no matching image attachment remains, then independently snapshots `mount` output to verify the expected mountpoint is absent. Unknown plist/query/attachment state and detach failure preserve the image and fail the step. This handles attached-but-unmounted and differently mounted image states that mountpoint-only lookup misses.
- **Windows source remediation:** added `Get-ActualVhdAttachmentState`, which invokes `Get-DiskImage -ImagePath`, requires exactly one returned image object and a boolean `Attached` property, and fails closed on command errors or unknown output. The pure classifier asserts attached and detached states and rejects null, missing and wrong-type properties. Cleanup checks attachment after DiskPart detach and again immediately before VHDX deletion, independently of `mountvol` state. Microsoft Learn's Windows Server 2025 Storage documentation states that `Get-DiskImage` reports whether the specified ISO/VHD file is currently attached: https://learn.microsoft.com/en-us/powershell/module/storage/get-diskimage?view=windowsserver2025-ps.
- Contract Validation's pull-request path filter now includes `.github/workflows/rust-core-tests.yml`, so changes to the Rust core workflow also request contract validation. The Linux bind and ext4 fixture setup, explicit test invocation and fail-closed teardown blocks remain in the workflow.
- **Validation:** source re-fetch confirms both remediation blocks and Linux fixture blocks are present. Exact-head Actions lookups at `2e985857...` returned zero Rust Core Tests runs, zero Contract Validation runs, zero push runs and zero combined status contexts. Older green run `#45342942931` / `#45342942935` belongs to `a816d32...` and is not transferable. APFS plist behavior, Windows Storage cmdlet output, and actual attached-but-unmounted cleanup remain **runtime-unverified** pending current-head matrix CI.
- **Ancestry:** live PR #71 head `6ccdcfd04e4006dbcd487c7ee56dd55dd5a0cfa4`; compare to PR #72 current head: 26 ahead / 12 behind, merge base `dc5f51419261011d4971076693457bcec7562e17`; diverged and GitHub reports PR #72 non-mergeable. New commits are fast-forward children on PR #72, but the dependency branch remains unreconciled. Do not rebase, merge, retarget or cherry-pick without a Git-enabled resolved-tree audit.
- Formal PR #72 reviews: 0; inline review threads: 0; independent Linux-native review absent. Keep draft/open.

**Disposition:** APFS and VHDX teardown gaps are source-remediated; do not call the task fully accepted until exact-head Ubuntu/macOS/Windows and Contract Validation runs pass and logs show successful cleanup. Parent resolved-tree audit and independent Linux-native review remain blockers.


### APFS plist schema fail-closed hardening — 2026-12-12
- Follow-up workflow commit `7483c62d8743651c584f3e25084c94e401c2d63f` hardens the inline `hdiutil info -plist` parser: the root must be a dictionary with an `images` list; every image entry must be a dictionary with a non-empty backing-image path; a matching image must contain a valid `system-entities` list; each entity must be a dictionary; and any supplied `dev-entry` must be a non-empty string. Missing/malformed plist structure or device identity exits nonzero and preserves the sparse image instead of interpreting an absent field as “detached”.
- Re-fetched Rust Core Tests workflow blob `e0d2ff01d9606f04e7514579eb4bdbdd0a876ff5`; the strict APFS schema checks, all-device detach, post-detach attachment re-query, independent mountpoint check, Windows `Get-DiskImage -ImagePath` classifier/final recheck, and Linux bind/ext4 fixtures remain present.
- Exact-head Rust Core Tests and Contract Validation lookups at implementation commit `7483c62...` returned zero PR runs, zero push runs and zero combined status contexts. Runtime plist schema and Windows Storage cmdlet behavior remain unverified. This is static source evidence only.


## PR #72 exact-current-head refresh — 2026-12-12 (live check)

- Re-fetched PR #72 metadata: head `c5b6c30c06fb19c49c75d645664861d2a1233236`, base `test/linux-real-bind-mount-boundary` at `dc5f51419261011d4971076693457bcec7562e17`; open/draft/non-mergeable. Live PR #71 head is `6ccdcfd04e4006dbcd487c7ee56dd55dd5a0cfa4`.
- Compare #71 -> #72 is **29 ahead / 12 behind**, diverged at `dc5f514...`. A Git-enabled ordered-parent, unique-commit and resolved-tree audit is required; REST compare counts do not prove stack correctness.
- Current-head CI query at `c5b6c30...`: Rust Core Tests pull_request = 0, push = 0, combined status contexts = 0; Contract Validation pull_request/push = 0. Exact-head CI is **UNVERIFIED**.
- Static source recheck confirms Linux descendant acquisition uses `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`, and the ext4 fixture still creates a distinct-device mount with sentinel and fail-closed capture assertion. The APFS workflow contains strict plist/image identity enumeration, all-device detach and post-detach attachment/mountpoint checks. Windows workflow contains `Get-DiskImage -ImagePath` attachment classification and final recheck. These APFS/Windows changes remain runtime-unverified pending exact-head CI and teardown log inspection.
- PR #72 formal reviews = 0; inline review threads = 0. PR #71 has one scoped COMMENT (not approval). Independent Linux-native review absent.
- Live branch inventory reached terminal pagination: 100 + 100 + 4 = **204 unique branches**. Tracker register states 204 unique names with no missing/stale entries; this does not equal code review completion.
- **All branches reviewed: NO.** This is a scoped #72 review refresh only; other branch heads still need code/diff, ancestry, applicable CI and review disposition.

**Next:** secure Git-enabled checkout; resolve PR #71/#72 ancestry/resolved tree without blind rewrite; run exact-head Rust and Contract CI and inspect Linux/APFS/Windows teardown logs; obtain independent Linux-native review. Keep both PRs open/draft; no merge/close/rebase/retarget/cherry-pick/force-update/delete.


## PR #72 exact-current-head review refresh — 2026-12-12 (live head 72892517)

- Refreshed PR #72 / `test/linux-distinct-filesystem-mount-boundary` at exact current head `728925175d38e9cca6cf3b1e99c077bdbf5247c9`, base branch `test/linux-real-bind-mount-boundary`, stored base SHA `dc5f51419261011d4971076693457bcec7562e17`. Reviewed the complete five-path PR diff, current Linux adapter, Rust Core Tests workflow and Contract Validation trigger.
- Linux descendant opens use `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The new ignored test asserts the loop-mount fixture is a distinct device (`st_dev`), confirms the mounted sentinel is readable, and requires capture to fail closed with `AcquisitionFailed`. Workflow setup creates a 128 MiB ext4 image, mounts it below the workspace, writes the sentinel and explicitly invokes the ignored test. Linux teardown classifies mountpoint status 0/32/other as mounted/confirmed-absent/unknown, rejects unknown, fails on unmount failure, rechecks absence and verifies fixture/image removal.
- The same workflow diff adds cross-platform diagnostics and improves fixture teardown: Windows uses `Get-DiskImage -ImagePath`, requires exactly one image object and boolean `Attached`, and checks attachment after DiskPart and immediately before image deletion; macOS validates `hdiutil info -plist` shape, matches backing-image identity, detaches all matching devices, rechecks attachment absence and separately checks mountpoint absence before deleting the image. Unknown states fail closed. These cross-platform cleanup paths are source-reviewed but not runtime-validated on the current head.
- **Scoped source result:** no direct defect confirmed in the Linux distinct-filesystem test/adapter/teardown path. The fixture evidences the hosted Linux loop/ext4 case only; it does not certify all kernels, filesystems, namespaces, races or atomic snapshot semantics. Windows classifier fixtures are inline in the cleanup script and do not replace a live attached-but-unmounted VHDX lifecycle test.
- Exact-head Actions lookup for Rust Core Tests on `pull_request`: 0 runs; `push`: 0 runs. Exact-head Contract Validation is not evidenced. Historical runs in the PR description refer to older heads and are not transferable. **Exact-head CI is UNVERIFIED.** Formal PR reviews: 0; inline review threads: 0; independent Linux-native security review absent.
- Live PR #71 head `b5a467445fda3621988e6eb0acc464e0abcfa573`. Compare #71 -> #72: **30 ahead / 15 behind**, diverged at `dc5f51419261011d4971076693457bcec7562e17`; GitHub reports #72 non-mergeable. REST compare counts do not prove ordered-parent/unique-commit/resolved-tree correctness. A Git-enabled checkout is required before history changes.
- Review comment posted on PR #72: https://github.com/Veeresh-11/Loco-Agent/pull/72#issuecomment-7650400100.

**Disposition:** keep PR #72 draft/open. Require exact-head Rust Core Tests and Contract Validation (inspect Ubuntu ext4, macOS APFS and Windows VHDX teardown logs), Git-enabled #71/#72 ancestry/unique-commit/resolved-tree reconciliation, and independent Linux-native security review. Preserve all #71 bind-mount and updated APFS/VHDX cleanup gates. No merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.

## PR #72 exact-live-head review and Linux bind-mount cleanup remediation — 2026-12-14

- Re-fetched PR #72 at current head `f315fdeeff653db991a37d190d0980a14a48daa7`; branch `test/linux-distinct-filesystem-mount-boundary`; open/draft/non-mergeable. Reviewed the current five-path PR diff, Linux adapter and full Rust Core Tests workflow.
- Linux adapter descendant acquisition continues to use `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The ext4 fixture creates a 128 MiB image, formats/mounts ext4 below the workspace, writes a sentinel, explicitly invokes the ignored test, asserts distinct `st_dev`, verifies sentinel visibility and requires capture to fail closed. The ext4 teardown already classifies mountpoint exit 0/32/other, rejects unknown state, verifies unmount and only then removes workspace/image.
- **Finding in inherited bind-mount teardown:** before this update, the bind cleanup used `if mountpoint -q ...` twice. Any nonzero result (including a command/query failure such as exit 1 or 127) was treated as false/not-mounted, allowing fixture deletion without confirmed absence. This differed from the ext4 cleanup and PR #71's newer fail-closed bind cleanup.
- **Remediation committed:** workflow commit `f315fdeeff653db991a37d190d0980a14a48daa7`, workflow blob `8d9a88131260e768f386d20bf6c531e3f627249c`. Bind cleanup now classifies status 0 as mounted, 32 as confirmed not-mounted and all other statuses as unknown; exercises 0/32/1/127 classifier cases; fails closed and preserves both fixture directories on unknown state or unmount failure; rechecks confirmed absence before deletion; and verifies both directories are removed.
- APFS plist/backing-image identity teardown and Windows `Get-DiskImage -ImagePath` VHDX attachment-state verification are present in the current workflow, but they remain source-only until exact-head platform jobs execute.
- Exact-head Rust Core Tests and Contract Validation lookup for `f315fde...` returned no pull_request/push runs; combined status has no contexts. **Exact-head CI and Linux/macOS/Windows fixture runtime evidence are UNVERIFIED.**
- Live PR #71 docs-inclusive head `cb373806e430c858cc286d066ba54873f009c00e`; compare #71 -> current #72 is diverged **32 ahead / 16 behind**, merge base `dc5f514...`. PR #72 remains non-mergeable. Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation is required before any history operation.
- Formal review submissions before this pass: 0; inline threads: 0; independent Linux-native security review absent.

**Disposition:** the bind-mount cleanup query ambiguity is source-remediated. Keep PR #72 draft/open pending exact-head CI, inspection of Ubuntu ext4/bind, macOS APFS and Windows VHDX teardown logs, Git-enabled #71/#72 resolved-tree reconciliation, and independent Linux-native review. No source adapter behavior, PR state, base or branch history changed.


## PR #72 documentation-only live-head refresh — 2026-12-15

- Re-fetched PR #72 at exact head `957af03d51d0c76d197bfe735e3ee7d9cb543e02`, parent `f315fdeeff653db991a37d190d0980a14a48daa7`. GitHub commit details show the only changed path is this review document (+13 lines); no Rust adapter or workflow source changed in this commit. The prior scoped source/workflow review at `f315fde...` therefore remains applicable to the unchanged code blobs, but does not become a fresh runtime validation.
- Reconfirmed live PR #71 head `cb373806e430c858cc286d066ba54873f009c00e`. Compare #71 -> #72 is diverged **33 ahead / 16 behind**, merge base `dc5f51419261011d4971076693457bcec7562e17`; PR #72 remains non-mergeable. Compare #72 -> `main` is diverged **242 ahead / 146 behind**, merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. These REST counts are not ordered-parent/unique-commit/resolved-tree proof.
- Exact-head Actions query for `957af03...` returned **0 Rust Core Tests runs**, **0 Contract Validation runs**, and commit status has **0 contexts**. Exact-head CI is **UNVERIFIED**; do not transfer older run results. Formal review submissions: 0; inline review threads: 0; independent Linux-native security review absent.
- **Disposition:** documentation-only refresh reviewed; no new source defect can be inferred because no source changed. Existing Linux ext4/bind fixture review remains scoped, while exact-head CI, Git-enabled #71/#72 ancestry/resolved-tree reconciliation, runtime confirmation of APFS/VHDX teardown, and independent Linux-native review remain acceptance gates. Keep PR #72 open/draft. No source behavior, base, PR state or branch history changed.
