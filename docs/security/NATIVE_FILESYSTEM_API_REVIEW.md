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


## Follow-up review — PR #71 real Linux bind-mount boundary and cleanup remediation (2026-12-07)

### Exact source and CI review

- Re-fetched PR #71 at original implementation head `dc5f51419261011d4971076693457bcec7562e17`; its declared base is historical `test/windows-real-volume-mountpoint` SHA `f07175b81f7e6c0526f08c829adb18b6db22dc43`.
- Reviewed the complete two-file implementation diff: `.github/workflows/rust-core-tests.yml` and `core/loco-core/src/linux_snapshot_adapter.rs`.
- Confirmed the Linux adapter uses `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV` for snapshot acquisition. This is the relevant control for a same-device bind mount, where comparing `st_dev` alone would not detect the mount boundary.
- The workflow creates a real bind mount below the temporary workspace, writes an external sentinel, verifies the mount exists, explicitly runs the ignored native test, then has an always-run detach step. The dedicated test verifies equal workspace/mount `st_dev`, confirms the external sentinel is visible, and requires capture to fail with `AcquisitionFailed`.
- Exact implementation-head Rust Core Tests run [#45187459253](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45187459253) passed Ubuntu/macOS/Windows; Contract Validation [#45187459247](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45187459247) passed. Inspected the Ubuntu job steps and logs: fixture setup succeeded, the dedicated explicitly invoked test passed (1 passed), and the cleanup step reported success. The normal suite's ignored-test line is expected because the dedicated command runs it separately.
- The inspected log confirms the old cleanup step executed `sudo umount`, but that script's unconditional `exit 0` could mask a failed unmount. Therefore the green original run does not prove fail-visible cleanup.

### Blocking cleanup finding and remediation

- Finding: old cleanup used `set +e`, attempted `sudo umount`, skipped directory deletion if the mount remained, but then unconditionally returned zero. A failed privileged unmount could leave the mount attached while Actions reported a successful cleanup step.
- Remediated in workflow commit `3f8225e99fe758516b008ac1cbd50e8b978db9e9`: cleanup now uses `set -euo pipefail`; an unmount failure emits an Actions error and `findmnt`/mount diagnostics, preserves both fixture directories, and exits nonzero; mount state is checked again after the unmount; fixture directories are removed only after mount absence is confirmed; post-removal absence is asserted. The unconditional `exit 0` is removed.
- This is a workflow-only remediation; Linux adapter runtime source and the bind-mount test are unchanged.
- **No exact-head CI or commit status is available yet for remediation head `3f8225e99fe758516b008ac1cbd50e8b978db9e9`.** The earlier green runs apply to `dc5f514...` only. Re-run Rust Core Tests and Contract Validation and inspect the Ubuntu cleanup step before treating this finding as closed.

### Ancestry and disposition

- The live parent branch `test/windows-real-volume-mountpoint` is now `a28bf48072b2cd7ae5598c1f2a64c81d6cfa176f`. Current PR branch after workflow remediation is 3 ahead / 7 behind, diverged at merge base `f07175b81f7e6c0526f08c829adb18b6db22dc43`; PR metadata still records the historical base SHA. GitHub reports mergeable=true, but this aggregate status does not replace a git-enabled unique-commit and resolved-tree audit. Preserve parent-side Windows volume-mountpoint fixes; do not rebase/cherry-pick based only on counts.
- No formal review submissions or inline review threads exist. Independent Linux/native filesystem review remains outstanding.
- Scope remains the tested hosted Ubuntu runner and Linux `openat2` mount semantics. This does not validate other kernels, namespace configurations, or all bind-mount arrangements, and it does not make snapshots atomic.
- **Disposition: scoped source/test review complete; cleanup remediation submitted; acceptance pending exact-head CI, ancestry audit and independent review.** Keep PR #71 draft/open. No merge, close, rebase, cherry-pick, force update or branch deletion.


### Exact remediation-head CI evidence — 2026-12-07

- Workflow remediation commit `3f8225e99fe758516b008ac1cbd50e8b978db9e9` now has exact-head Rust Core Tests [#47823529444](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47823529444) and Contract Validation [#47823529449](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47823529449), both completed successfully.
- Rust matrix jobs: `Cargo test (ubuntu-latest)`, `Cargo test (macos-latest)`, and `Cargo test (windows-latest)` all succeeded. Contract Validation's `validate` job succeeded.
- Inspected Ubuntu job steps and logs: real bind-mount fixture setup succeeded; the explicitly invoked `rejects_ci_prepared_real_bind_mount_crossing` test passed (1 passed); the new always-run teardown executed the fail-visible `sudo umount` path, mount recheck and post-removal assertions; the job and cleanup step completed successfully.
- This closes the previously outstanding exact-head CI gate for the workflow remediation commit. The latest PR head `9bbe45a0e475c264db96c15cc04d4b978abd09d5` adds only this review document; the tested workflow/source commit is unchanged.
- Remaining gates are independent native security review and git-enabled ancestry/resolved-tree reconciliation (4 ahead / 7 behind live parent). Keep PR draft/open pending those gates.


## Exact-current-head PR #71 review refresh — 2026-12-09

- Reviewed current PR head `ac19c827db104bc7258c6be439bca90a18527d10`, all three changed paths, Linux adapter blob `3a269c044839dcdc14c3bb0bd9cf129e70d0643c`, and workflow blob `fb67df871bd4028cd5d8d94635e2045826e4a0ba`. The latest PR commit `ac19c82...` is documentation-only; the implementation/cleanup source is unchanged from workflow remediation commit `3f8225e99fe758516b008ac1cbd50e8b978db9e9`.
- The adapter's acquisition path uses `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The dedicated ignored test verifies the real bind mount has the same `st_dev` as the workspace, confirms the external sentinel is visible through the mount, and requires adapter capture to fail closed. The workflow explicitly invokes the test after fixture setup; no EPERM skip path is used.
- Re-reviewed cleanup: `set -euo pipefail`; if the mount exists, `sudo umount` failure emits diagnostics, preserves both fixture directories and exits nonzero; mount state is checked again; directories are removed only after the bind mount is absent; post-removal absence is asserted. No new direct defect was confirmed in the scoped workflow/test change.
- Exact remediation-head Rust Core Tests run [#47823529444](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47823529444) passed Ubuntu, macOS and Windows; Ubuntu job `146643835335` explicitly passed bind fixture setup, core tests, the dedicated `rejects_ci_prepared_real_bind_mount_crossing` test, and fail-visible teardown. Exact remediation-head Contract Validation [#47823529449](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47823529449) passed. These runs target workflow remediation commit `3f8225e...`; current PR head `ac19c82...` adds documentation only, so the tested implementation/workflow blobs are unchanged.
- Current PR #70 parent head is `ff4584f5b3bdb19509e6e9144ce5c7d09df5cb1d`. PR #71 is **5 ahead / 10 behind**, diverged at merge base `f07175b81f7e6c0526f08c829adb18b6db22dc43`; GitHub reports non-mergeable. A Git-enabled unique-commit/resolved-tree audit is mandatory before ancestry repair/integration; preserve parent-side Windows mountpoint, FILE_ID_INFO and cleanup changes.
- No formal review submissions or inline review threads exist. Independent Linux/native filesystem review remains outstanding. Scope is the tested hosted Ubuntu runner and the tested Linux `openat2` behavior; it does not validate every kernel, namespace or bind-mount configuration, and snapshots remain non-atomic.
- **Disposition:** scoped source/workflow review and exact remediation-head CI are complete; independent native review and Git-enabled ancestry/resolved-tree reconciliation remain. Keep PR #71 draft/open. No merge, close, rebase, cherry-pick, force update or branch deletion.


## PR #71 exact-live-head cleanup review and dual-platform remediation — 2026-12-09

- Current reviewed pre-documentation head: `a46e384c0c890becd054d038fb1c68f29bd7c043`; Linux adapter blob `3a269c044839dcdc14c3bb0bd9cf129e70d0643c`; workflow blob before remediation `fb67df871bd4028cd5d8d94635e2045826e4a0ba`.
- The Linux adapter uses `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The real bind-mount test checks same `st_dev`, external sentinel visibility and fail-closed capture. No defect was found in this scoped adapter/test logic.
- **Finding 1 — Linux mount query ambiguity:** cleanup used `if mountpoint -q "$mountpoint"`; exit 32 (not a mountpoint) and other nonzero statuses were both treated as false. A query/system error could be mistaken for confirmed absence and permit fixture deletion.
- **Finding 2 — inherited Windows cleanup:** this branch inherited the pre-remediation PR #70 workflow, where `mountvol /L` stderr was suppressed and an empty output could be mistaken for not-mounted without checking query exit status. The `mountvol /D` result was unchecked.
- **Remediation workflow commit:** `97caf06ecb57e2fc5f78bbfa1d79b09cab56802f`; current workflow blob `8eac6c3dd4695ce1b34fe4021872286e3dfd308c`.
  - Linux now maps `mountpoint` exit 0 to mounted and exit 32 to not-mounted; all other statuses (including 1 and 127) fail closed. Inline regressions exercise 0, 32, 1 and 127. Cleanup checks mount state before and after `sudo umount`, preserves both fixture directories on query/unmount/residual-mount errors, and deletes only after confirmed absence.
  - Windows now includes PR #70's `Invoke-MountVol` stdout/stderr/exit capture and `Get-MountState` classifier, positive/negative classifier regressions, checked `mountvol /D`, mandatory post-detach absence confirmation, and helper-script cleanup.
- Static re-fetch confirms both cleanup paths are present. Exact-head Rust Core Tests, Contract Validation and combined status are absent for `97caf06...`; prior successful run #47823529444 validates only the older workflow commit `3f8225e...` and is not transferable. **Both new cleanup paths are runtime-unvalidated.**
- Declared-base comparison: 7 ahead / 0 behind, merge base equals declared base. Current live PR #70 head `a5e5e868ddbe04427c380adaaa8d8f0df1c4dda9`: 7 ahead / 14 behind, diverged at `f07175b81f7e6c0526f08c829adb18b6db22dc43`; GitHub reports non-mergeable. Git-enabled unique-commit/ordered-parent/resolved-tree audit remains mandatory.
- Formal review submissions: 0; inline review threads: 0. Independent Linux/native filesystem review remains outstanding. Scope remains the hosted Ubuntu bind-mount semantics; it does not establish all kernels/namespaces or atomic snapshots.
- Review comment: [#7555074322](https://github.com/Veeresh-11/Loco-Agent/pull/71#issuecomment-7555074322).

**Disposition:** Linux query classification and inherited Windows cleanup are source-remediated, but exact-head runtime validation, live-parent ancestry reconciliation and independent native review remain pending. Keep PR #71 draft/open. No merge, close, rebase, cherry-pick, force update or branch deletion.

## PR #71 exact-current-head review — Linux bind mount and inherited macOS teardown — 2026-12-10

- Re-fetched PR #71 at head `885cc0aa5626974b8ef7524e427c6697b68712de`; reviewed all three changed paths, Linux adapter blob `3a269c044839dcdc14c3bb0bd9cf129e70d0643c` and workflow blob `8eac6c3dd4695ce1b34fe4021872286e3dfd308c`.
- Linux test creates a real same-device bind mount, verifies equal `st_dev`, reads an external sentinel through the mount, and requires capture to fail closed. Dedicated CI setup is mandatory and explicitly invokes the ignored test. The adapter uses `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. Linux cleanup classifies mountpoint exit statuses 0/32 and fails closed on unknown statuses, verifies post-unmount absence before deleting fixture directories, and checks removal. No new direct defect confirmed in the Linux adapter/test.
- **Blocking inherited macOS cleanup finding:** the workflow's APFS teardown still uses `set +e`, does not check `hdiutil detach`, removes fixture paths best-effort and unconditionally exits 0. Failed detach/cleanup can be masked as success. Port the strict PR #69 teardown: checked detach, post-detach mount absence, preserve image on failure, and verify cleanup. Until then, cross-platform fixture cleanup is not fail-closed.
- Windows teardown in this workflow includes the stdout/stderr/exit-aware mountvol classifier, checked detach and post-detach absence checks.
- Exact-head Rust Core Tests and Contract Validation returned no runs for `pull_request`, `push` or `workflow_dispatch`. **Exact-head CI is UNVERIFIED**; previous #47823529444/#47823529449 runs belong to an older head.
- Live PR #70 parent head `6538eae7a63314a3a1f6665a34966193e1aaf170`; compare #70 -> #71 **8 ahead / 16 behind**, diverged at `f07175b81f7e6c0526f08c829adb18b6db22dc43`. PR #71 declares stale base and is non-mergeable. Git-enabled ordered-parent/unique-commit/resolved-tree audit required.
- Formal reviews: 0; inline threads: 0; independent Linux-native review absent. Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/71#issuecomment-7587612637.
- **Disposition:** keep PR #71 open/draft. Linux bind-mount source/test scoped review complete; exact-head CI, inherited macOS teardown remediation, ancestry audit and independent Linux review remain blockers. No merge/close/rebase/retarget/cherry-pick/force-update/branch deletion.

## PR #71 macOS fixture cleanup remediation — 2026-12-10

- Found the inherited APFS teardown still used `set +e`, unchecked `hdiutil detach`, best-effort removal and unconditional `exit 0`, despite PR #69 having a strict fix.
- Ported PR #69's strict cleanup into PR #71 workflow commit `ed9a3d208b914f6c6a15396ad3538b312af85c4c`: strict shell mode, checked detach, diagnostics and image preservation on failure, post-detach mount absence check, then guarded mountpoint/workspace/image removal with image absence verification.
- Re-fetched workflow blob `bb50f40b2c474c51510ec491b9b2445410643d01`; APFS cleanup contains no `set +e` or unconditional `exit 0`. Linux bind and Windows cleanup steps remain unchanged.
- Exact-head Rust Core Tests and Contract Validation are absent for this commit. **Source remediation verified; runtime CI pending.**
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/71#issuecomment-7587677354.


## PR #71 exact-current-head review refresh — Linux bind mount and APFS attachment-safe teardown — 2026-12-11

- Re-fetched PR #71 at current head `d63c461a3824c235275bed57c233a38c267e4061`. Linux adapter blob remains `3a269c044839dcdc14c3bb0bd9cf129e70d0643c`; workflow blob is now `c1e24344deb92e28ff1ee425be41c5c817f11611`. The latest workflow commit changes the APFS teardown; the Linux adapter/test source is unchanged.
- Re-reviewed Linux acquisition: `openat2` uses `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The dedicated CI-prepared bind-mount test requires the workspace and mountpoint to have equal `st_dev`, verifies the external sentinel bytes through the mount, and requires workspace-relative capture to fail with `AcquisitionFailed`. Its fixture setup is a mandatory workflow step; this dedicated test has no EPERM skip. The separate generic local bind-mount test's privilege skip does not weaken the CI-prepared test.
- Re-reviewed Linux teardown: `mountpoint -q` status 0 is classified as mounted, 32 as not-mounted, and every other status fails closed. The workflow checks before and after unmount, preserves both fixture directories on query/unmount/residual-mount errors, and verifies directory removal only after confirmed mount absence. Windows cleanup captures stdout/stderr/exit status for `mountvol`, rejects unknown query results, checks `/D`, rechecks absence and verifies fixture/script removal.
- **New inherited macOS teardown gap found and remediated in workflow commit `d63c461a3824c235275bed57c233a38c267e4061`.** The previous PR #71 teardown checked only the mount table. If the sparse image remained attached but its volume was unmounted, it could miss the attachment and attempt to remove the image. Replaced it with the stricter PR #69 implementation: query `hdiutil info -plist`, match by canonical backing-image path, enumerate device entries, fail closed on hdiutil/Plist ambiguity, detach every matching device, query again to prove no attachment remains, and independently verify the mount path is absent before deleting fixture paths/image. The script preserves the image on unknown state, detach failure or residual attachment.
- Static re-fetch verified the PR #71 workflow now contains the attachment-identity teardown block from PR #69's workflow blob `440e3bf8b978aa2818918f85455175118bc6708a`. This is a source/workflow review only; it is not runtime evidence.
- Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED** for `d63c461...`: GitHub Actions returned zero runs for `pull_request` and `push`, and the commit has zero status contexts. The workflow update should trigger the PR validation path, but no successful run is claimed until GitHub reports it and the Linux/macOS/Windows jobs plus Contract Validation are inspected.
- Ancestry: PR #71 still declares historical base `f07175b81f7e6c0526f08c829adb18b6db22dc43`. Against live PR #70 head `54532637d2444fe77d41bd471425a88576fbc678`, #71 is 12 ahead / 28 behind, diverged at `f07175b81f7e6c0526f08c829adb18b6db22dc43`; GitHub reports non-mergeable. The declared-base comparison is 12 ahead / 0 behind, but does not establish that the latest Windows NTFS allowlist, FILE_ID_INFO sentinel guard, VHDX test and cleanup are preserved in the resolved tree. A Git-enabled ordered-parent/unique-commit/resolved-tree audit is mandatory before integration; no rebase or cherry-pick was attempted.
- Formal PR review submissions: 1 scoped COMMENT review (review ID `6286855836`, commit `d80ff641903de658bd31dbd15831152a39bf3e53`); inline review threads: 0. This is not an approval. Independent Linux-native filesystem review and supported-kernel/namespace scope review remain outstanding. Evidence is limited to the hosted Ubuntu fixture semantics; no atomic snapshot guarantee or universal bind-mount claim is made.
- **Disposition:** Linux adapter and bind-mount assertion scoped review remains clean; the APFS attached-but-unmounted teardown gap is now source-remediated. Exact-head CI, ancestry/resolved-tree reconciliation and independent Linux-native review remain blockers. Keep PR #71 open/draft. No merge, close, rebase, retarget, cherry-pick, force update or branch deletion.


## PR #71 current-head Linux bind-mount review and inherited cleanup remediation — 2026-12-12

- Re-fetched PR #71 current Linux adapter and workflow at source head `6ccdcfd04e4006dbcd487c7ee56dd55dd5a0cfa4` (Linux source blob `3a269c044839dcdc14c3bb0bd9cf129e70d0643c`; workflow blob before remediation `c1e24344deb92e28ff1ee425be41c5c817f11611`). Reviewed the complete three-file PR diff, Linux capture path, race test, CI-prepared bind-mount test and cleanup steps.
- Linux descendant capture calls `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The dedicated CI fixture creates a real bind mount beneath the workspace, confirms equal `st_dev`, reads an external sentinel and explicitly invokes the ignored test requiring `AcquisitionFailed`. The CI-prepared test has no privilege skip; the separate local bind-mount test may skip only on EPERM/EACCES. No new direct defect was found in the scoped Linux adapter/test logic. Evidence remains limited to hosted Ubuntu bind-mount behavior and does not imply atomic snapshot semantics or all kernel/namespace configurations.
- Linux teardown classifies `mountpoint -q` status 0 as mounted, 32 as not mounted and all other statuses as unknown/error; it checks before/after unmount, preserves both fixture directories on unknown/unmount/residual-mount state and verifies removal. No new direct defect found in this cleanup path.
- **Inherited APFS parser schema gap found and source-remediated:** PR #71's prior plist parser used `info.get("images", [])` and unvalidated nested dictionaries, so missing/malformed schema could be interpreted as no attachment. Ported PR #69's strict schema parser: root dictionary, required images list, image-entry dictionaries/non-empty paths, matching system-entities list, entity dictionaries and valid device entries. Unknown state fails before deletion; matching devices are detached, attachment absence is rechecked, and mountpoint absence is independently checked.
- **Inherited Windows VHDX attachment-state gap found and source-remediated:** PR #71's prior cleanup relied on DiskPart and mountvol but did not query backing-image attachment independently. Ported PR #70's strict `Get-DiskImage -ImagePath` classifier: exactly one object and boolean `Attached` required; checks before/after DiskPart detach and immediately before deletion. Attached-but-unmounted or unknown state preserves the VHDX.
- Workflow remediation commit: `707b87a438ef3cb27df627576543b50c2023d8b0`, blob `d1ce9910ad433d617d89892640ed81418b688190`. The current workflow contains both strict cleanup blocks plus the Linux bind fixture setup, explicit native test and fail-closed Linux teardown.
- Exact-head Rust Core Tests pull_request and combined status at `707b87a438ef3cb27df627576543b50c2023d8b0`: 0 runs / 0 contexts. Exact-head Contract Validation is not evidenced. **All three platform workflow paths and the Linux test remain runtime-unverified on this remediation head.** Historical CI runs are not transferable.
- PR #71 remains open/draft/non-mergeable; declared base SHA `f07175b81f7e6c0526f08c829adb18b6db22dc43`. Live PR #70 -> #71 compare is **15 ahead / 35 behind**, diverged at that stale base; PR #71 -> #72 is **30 ahead / 13 behind**, diverged at `dc5f51419261011d4971076693457bcec7562e17`. REST counters do not establish ordered-parent/unique-commit/resolved-tree correctness. One author-associated COMMENTED review exists (not approval), 0 inline threads; independent Linux-native review remains absent.
- PR #70's newest VHDX and APFS cleanup improvements are now represented in PR #71's workflow, but the PR #70 parent/base ancestry is stale and must be reconciled in a Git-enabled checkout before any integration.

**Disposition:** Linux bind-mount source/test review remains clean within scope; inherited APFS schema and Windows VHDX attachment-state cleanup gaps are source-remediated. Exact-head CI, ancestry/resolved-tree audit, independent Linux-native review and full cross-platform acceptance remain open. Keep PR #71 draft/open; no history or PR state changed.

## PR #71 exact-live-head scoped review — Linux real bind-mount boundary and cross-platform fixture cleanup — 2026-12-14

- Re-fetched PR #71 at source/live head `b5a467445fda3621988e6eb0acc464e0abcfa573`; branch `test/linux-real-bind-mount-boundary`; open/draft/non-mergeable. Reviewed all four changed paths: Rust Core Tests workflow, Linux snapshot adapter/tests, development roadmap and this review document.
- The unique Linux test requires a CI-prepared real bind mount, checks workspace and mountpoint `st_dev` equality, reads the external sentinel through the mount, and requires adapter capture to fail closed. The workflow has mandatory setup and explicitly invokes the ignored test; no EPERM skip is present in this CI-prepared test. The adapter's descendant `openat2` policy includes `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`.
- Linux cleanup distinguishes `mountpoint -q` exit 0 (mounted) and 32 (not mounted), rejects unknown statuses, checks before/after unmount, preserves fixture directories on query/unmount/residual-mount errors, and verifies deletion only after confirmed absence. The same workflow carries strict Windows VHDX attachment/mountpoint teardown and macOS plist-backed sparse-image attachment/detach/mountpoint verification.
- **No new direct defect was confirmed in the scoped Linux test/workflow delta.** The evidence is specific to the hosted Ubuntu runner and tested bind-mount semantics; it does not establish every kernel/mount-namespace behavior or atomic snapshot guarantees.
- Exact-head Rust Core Tests and Contract Validation queries for `b5a467445fda3621988e6eb0acc464e0abcfa573` returned no pull_request/push runs; combined status has no contexts. **Exact-head CI and runtime fixture execution are UNVERIFIED.** Earlier green runs belong to older workflow revisions.
- PR #71 declared base SHA `f07175b81f7e6c0526f08c829adb18b6db22dc43`; live PR #70 head is `a7d0a8484d4e0d259066aa5b1e41952741f1a3e6`. PR #71's exact compare against the live parent is required; current GitHub PR metadata still reports non-mergeable and the declared base is stale. Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation must preserve PR #70's current VHDX and APFS teardown plus PR #67's handle-bound NTFS admission. No history operation is safe from REST counters alone.
- Formal reviews: one existing author-associated COMMENT (not independent approval); inline threads: 0. Independent Linux-native filesystem review and supported-kernel/namespace scope review remain outstanding.

**Disposition:** scoped exact-live-head Linux test/workflow review complete with no new direct defect confirmed. Keep PR #71 draft/open pending exact-head CI, live-parent resolved-tree reconciliation and independent Linux-native review. No source, PR state, base or branch history changed.


## PR #71 exact-live-head documentation refresh — 2026-12-15

- Re-fetched PR #71 at live head `cb373806e430c858cc286d066ba54873f009c00e`. Its parent is `b5a467445fda3621988e6eb0acc464e0abcfa573`; GitHub's exact commit comparison confirms **one commit ahead / zero behind** and exactly one changed path: this review document, **12 additions / 0 deletions**. No Rust adapter, workflow, or roadmap source changed in this latest commit. The previously recorded four-file source/workflow review at `b5a467...` therefore remains the applicable code review; this refresh reviews the documentation-only delta at `cb373...`.
- Exact-head Actions lookup for `cb373...` returned **0 workflow runs**; combined commit status is pending with **0 contexts**. This commit has no exact-head Rust Core Tests or Contract Validation evidence. Do not transfer older CI results to this SHA.
- PR #71 remains open/draft/non-mergeable. Its declared base SHA is stale at `f07175b81f7e6c0526f08c829adb18b6db22dc43`; live PR #70 head is `f3b792342f2fce71e2d36a3472a5b69d23c1583a`. Branch compare #70 -> #71 is diverged **18 ahead / 36 behind**, merge base `f07175b...`. PR #71 -> #72 is diverged **34 ahead / 16 behind**, merge base `dc5f51419261011d4971076693457bcec7562e17`; #72 -> main is diverged **243 ahead / 146 behind**, merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. These REST comparisons do not prove ordered-parent preservation, unique-commit completeness, or the final resolved tree.
- Review submissions: two author-associated COMMENTED reviews, neither an independent approval; inline review threads: 0. Independent Linux-native filesystem review and supported-kernel/mount-namespace scope review remain outstanding.

**Disposition:** documentation-only current-head review complete; no source behavior changed and no new source defect inferred. The inherited Linux bind-mount assertion and strict Linux/macOS/Windows fixture teardown source review remains tied to `b5a467...`. Exact-head CI, Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation, and independent native review remain blockers. Keep PR #71 open/draft; no merge, close, rebase, retarget, cherry-pick, force update, or branch deletion.
