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


## PR #69 APFS fixture cleanup finding and remediation — 2026-12-07

- Re-reviewed the current workflow after the existing cleanup finding. The previous teardown used `set +e`, ignored the `hdiutil detach` exit status, removed the sparse-image path even if the mount remained, and unconditionally exited zero. That could mask a failed detach and report cleanup success while the APFS volume remained mounted.
- **Remediation committed** in `.github/workflows/rust-core-tests.yml` at `4a2a5033b25d8b35188923f8a0cb8a89af87c570`: cleanup now uses `set -euo pipefail`, captures the mount table before/after detach, fails visibly if detach returns nonzero or the mount remains, emits mount/device diagnostics, and preserves the sparse image on failure. It removes mountpoint/workspace only after confirming no mount remains, and verifies the image is absent after removal. No unconditional `exit 0` remains.
- The prior exact-head Rust Core Tests #45185300748 and Contract Validation #45185300723 validate the previous workflow, not this cleanup remediation. Exact-head workflow lookups for `4a2a5033...` returned no Rust Core Tests or Contract Validation runs and no combined status. **The cleanup fix is submitted but not CI-validated.**
- Current PR #69 remains open/draft and non-mergeable. Its declared base is the earlier PR #68 source head `b15e48ec836b7713e90d461f00d2010544265d44`; current live PR #68 head is `5c5ed8d73a749271b096d285ddcab7430eb15c12`. Compare is 7 ahead / 2 behind, diverged at `b15e48...`. A git-enabled ancestry/resolved-tree audit is required before any rebase/merge.
- The native nested-APFS test remains useful and exact-head green on the prior code/workflow tree: it confirms both roots report APFS, device IDs differ, and capture through the nested mount fails closed. It does not test firmlinks or all APFS mount configurations.
- Disposition: cleanup finding source-remediated; exact-head CI and ancestry validation pending. Keep PR #69 draft/open. Do not accept cleanup until the macOS job demonstrates detach success, post-detach mount absence, and guarded backing-image deletion. No merge/close/rebase/force update/branch deletion.


## Exact-current-head PR #69 review — nested APFS mount fixture and cleanup — 2026-12-08

Reviewed PR #69 head `63d7392d014630044312ccd6297a40cfab3d3407`, including the complete four-file diff, macOS adapter test, Rust Core Tests workflow and documentation.

- The ignored native test requires the workflow-provided workspace path, opens the workspace and nested mount, asserts both filesystems report APFS and their device IDs differ, writes a sentinel on the nested volume, then requires workspace-relative capture to fail with `AcquisitionFailed`. The workflow explicitly invokes this ignored test on macOS after the normal core test step. This is a meaningful regression for a distinct nested APFS volume/device boundary.
- The cleanup remediation now uses `set -euo pipefail`, checks the mount table before/after detach, fails on detach error or residual mount, emits diagnostics, preserves the sparse image on failure, and only removes mountpoint/workspace/image after confirming the volume is detached. Static review found no obvious cleanup path that silently reports success after a failed detach.
- Fixture scope is limited to a separate APFS sparse-image volume on the hosted macOS runner. It does not exercise same-volume rename-out of an already-open intermediate directory, firmlink traversal, HFS+, network/removable filesystems or every APFS mount topology. **Critical F-10 remains unresolved**; this nested-volume test does not close the retained-descriptor ancestry race.
- The PR's declared base is historical PR #68 head `b15e48ec836b7713e90d461f00d2010544265d44`. Current PR #68 head after documentation refresh is `498cd49bfe8b1fb2b1fe42c380f11208f57260fd`; compare is **9 ahead / 6 behind**, diverged at the declared base, and PR #69 is non-mergeable. Current PR/push workflow lookup returned no runs for `63d7392...`; historical green CI on earlier fixture/cleanup heads does not validate this cleanup hardening.
- No formal review submissions or inline threads are present. Independent macOS-native security review remains absent.

**Disposition:** the nested-volume test and cleanup change are source-reviewed with no blocking defect confirmed in this scoped diff, but PR #69 is not validated or merge-ready. Keep draft/open pending exact-head Rust Core Tests (especially macOS fixture setup, assertion and teardown), current-parent ancestry/resolved-tree audit, F-10 remediation and independent native review. Do not merge or claim that the macOS confinement blocker is closed.


## Exact-current-head PR #69 review refresh — 2026-12-09

- Reviewed PR #69 current head `898dac526c047d330f0d17451ab940f491e9b865`, complete four-file diff, workflow blob `cb43e701cafefbd9d6c02c2cdf14a82e0664d3c2`, and macOS adapter source blob `8fc1b2e6476462360db92f3bc02b69381fa6c0b8`.
- The native ignored test requires `LOCO_MACOS_MOUNT_WORKSPACE`, opens the workspace and nested mount, verifies both report APFS, verifies distinct `st_dev`, writes a mounted-volume sentinel, and requires the real adapter capture to return `AcquisitionFailed`. The workflow explicitly invokes the ignored test on macOS; fixture setup/test failure fails the job.
- Re-reviewed teardown: `set -euo pipefail`; checks the mount table before detach; attempts `hdiutil detach -force` only when the expected mount is present; fails and preserves the sparse image if detach fails; rechecks that the mount is absent; refuses cleanup if still mounted; only then removes empty mountpoint/workspace and backing image, and verifies image removal. Static review found no path that intentionally removes the backing image while the expected mount remains or masks a detach failure. This is source review only, not execution evidence.
- No exact-current-head workflow runs were found for `898dac526c047d330f0d17451ab940f491e9b865` for `pull_request`, `push`, or `workflow_dispatch`. The earlier green Rust/Contract runs predate the cleanup hardening and do not validate this head. No CI pass is claimed.
- Current PR #68 parent head is `3df123aff0aa331c0ad454f40380ef876986d2e2`. PR #69 is **11 ahead / 7 behind**, diverged at merge base `b15e48ec836b7713e90d461f00d2010544265d44`; GitHub reports non-mergeable. A Git-enabled unique-commit and resolved-tree audit is required before any ancestry repair or integration.
- No formal review submissions or inline review threads exist. Independent macOS-native security review remains absent.
- The distinct-volume test proves only the `st_dev` boundary for a separate APFS sparse-image mount. It does not prove firmlink semantics or same-volume rename-out confinement. **Critical F-10 remains unresolved**; this PR does not close the retained-descriptor ancestry race. Keep macOS security-sensitive capture blocked until F-10 is fixed or the feature is disabled.
- **Disposition:** scoped source review complete with no new direct defect confirmed in the nested-volume fixture or cleanup logic; exact-head CI, current-parent ancestry/resolved-tree review, F-10 and independent native review remain blockers. Keep PR #69 draft/open. No merge, close, rebase, force update or branch deletion.


## Exact-current-head review refresh — PR #69 nested APFS fixture — 2026-12-09

Reviewed PR #69 current head `73541ba0c9f9a5e871924198d4d78f8f750aa6de`, including the complete four-file diff, workflow blob `cb43e701cafefbd9d6c02c2cdf14a82e0664d3c2`, macOS adapter source blob `8fc1b2e6476462360db92f3bc02b69381fa6c0b8`, and existing supporting review material.

- The explicitly invoked ignored native test requires the workflow-provided workspace path, verifies both workspace and nested volume report APFS, verifies their device IDs differ, writes a sentinel on the mounted volume, and requires workspace-relative adapter capture to fail with `AcquisitionFailed`.
- Teardown was statically reviewed: strict shell mode; mount-table check; checked detach; failure diagnostics and preservation of the image on detach failure; second mount-table check; refusal to remove fixtures while mounted; removal only after absence; and backing-image absence verification. No new direct defect was confirmed in the scoped fixture/cleanup code.
- Exact-head Rust Core Tests / Contract Validation were not found for PR head `73541ba...`; pull-request and push run lookups returned no runs, and combined commit status returned zero contexts. **No exact-head CI pass is claimed.**
- Current parent PR #68 head is `3df123aff0aa331c0ad454f40380ef876986d2e2`; compare is 13 ahead / 7 behind, diverged at `b15e48ec836b7713e90d461f00d2010544265d44`; GitHub reports non-mergeable. Git-enabled unique-commit and resolved-tree reconciliation is required before integration.
- Formal reviews and inline threads are absent. Independent macOS-native security review remains required.
- This separate-volume test does not prove firmlink semantics or same-volume rename-out confinement. **Critical F-10 remains unresolved:** a retained descriptor plus `O_NOFOLLOW`/same-device checks does not by itself establish continued ancestry beneath the root after a same-volume rename. Keep security-sensitive macOS capture unavailable until a race-resistant guarantee is demonstrated or the capability is disabled.

**Disposition:** scoped source review complete with no new direct defect confirmed; exact-head CI, parent ancestry/resolved-tree audit, F-10 remediation and independent native review remain blockers. PR #69 stays draft/open. No merge, close, rebase, force update or branch deletion.

## PR #69 exact-current-head review refresh — nested APFS mount fixture — 2026-12-10

- Re-fetched PR #69 at docs-inclusive head `798e69ef2a0b6749a51d0b4296c03a8f88094cb8`; reviewed all four changed paths, workflow blob `cb43e701cafefbd9d6c02c2cdf14a82e0664d3c2` and macOS adapter blob `8fc1b2e6476462360db92f3bc02b69381fa6c0b8`.
- The workflow creates/mounts a distinct APFS sparse-image volume under the workspace and explicitly runs the ignored native test. The test verifies both roots report APFS, their device IDs differ, writes a mounted-volume sentinel, and requires workspace-relative capture to fail closed.
- Teardown uses strict shell mode, inspects mount state, checks detach status, emits diagnostics and preserves the image on failure, confirms the mount is absent before deleting the mountpoint/workspace/image, and verifies image removal. No new direct defect was confirmed in the scoped fixture/cleanup code.
- Exact-head Rust Core Tests and Contract Validation returned no runs for `pull_request`, `push` or `workflow_dispatch`. **Exact-head CI is UNVERIFIED**.
- Live PR #68 parent head `2ad4feafbd5f1b1bce16ee3a0880f77110c5058e`; compare #68 -> #69 **14 ahead / 9 behind**, diverged at `b15e48ec836b7713e90d461f00d2010544265d44`. PR #69 declares stale base `b15e48...` and is non-mergeable; Git-enabled ordered-parent/unique-commit/resolved-tree audit required.
- **Critical F-10 remains unresolved:** this is a distinct-volume mount test. It does not test a same-volume rename-out of an already-open intermediate directory. The current stress test swaps a pathname to an outside symlink, not the already-open directory itself. Require pause-after-open/rename-out/resume regression plus race-resistant confinement, or keep macOS security-sensitive capture disabled.
- Formal reviews: 0; inline threads: 0; independent macOS-native review absent. Firmlink and broader APFS mount behavior remain unvalidated.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/69#issuecomment-7587576750.
- **Disposition:** keep PR #69 open/draft; exact-head CI, ancestry reconciliation, F-10 and independent review remain blockers. No merge/close/rebase/retarget/cherry-pick/force-update/branch deletion.


## PR #69 exact-current-head workflow review — nested APFS fixture — 2026-12-10

- Current PR #69 docs-inclusive head: `1c9b31f51110f51bf75a52aef38d8fd2133841f7`. Compared with prior review head `73541ba0c9f9a5e871924198d4d78f8f750aa6de`, the two new commits change only this review document (+26 lines). macOS source blob remains `8fc1b2e6476462360db92f3bc02b69381fa6c0b8`; workflow blob remains `cb43e701cafefbd9d6c02c2cdf14a82e0664d3c2`.
- Re-reviewed the native test and workflow. The ignored test is explicitly invoked on macOS; it checks both roots report APFS, verifies distinct `st_dev`, writes a sentinel on the nested sparse-image volume, and requires workspace-relative capture to fail with `AcquisitionFailed`. The workflow uses `set -euo pipefail`, checks detach failure, checks the mount table again, preserves the sparse image on residual mount, and only removes mountpoint/workspace/image after the mount path is absent.
- **New cleanup finding (workflow): mount absence is not proof that the sparse image is detached.** The teardown decides whether to call `hdiutil detach` solely by searching `mount` output for the expected mountpoint. If setup partially attaches the sparse image but fails before the mount is established (or the volume becomes unmounted while the image remains attached), the condition is false; the script skips detach and can proceed to `rm -f "$image"` after checking only that the mountpoint is absent. This leaves the attached-device state unverified and may leave an orphaned image device. Before deleting the backing image, inspect `hdiutil info` for this image/device, detach any attached device even when it is not mounted, and verify the image is no longer attached as well as the mountpoint being absent. Preserve the image and fail if attachment state is unknown.
- Exact-head Rust Core Tests and Contract Validation lookups for `1c9b31f...` returned no `pull_request`, `push`, or `workflow_dispatch` runs; combined status has no contexts. Prior green runs predate the cleanup workflow and do not validate it. **Exact-head CI is UNVERIFIED.**
- **Critical F-10 remains unresolved:** this distinct-volume APFS test does not pause after opening an intermediate directory and move that already-open directory outside the workspace on the same volume. The same-volume rename-out ancestry issue still blocks security-sensitive macOS capture. Firmlink behavior and all APFS mount arrangements are also unproven.
- Live PR #68 parent head is `bf80c4b68e27c9272b20d8474f55f21f7b6d8e70`; compare #68 -> #69 is **15 ahead / 10 behind**, diverged at `b15e48ec836b7713e90d461f00d2010544265d44`. Compare to main is 205 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. PR #69 remains open/draft/non-mergeable. Git-enabled ordered-parent/resolved-tree audit required.
- Formal reviews: 0; inline review threads: 0; independent macOS-native review absent.

**Disposition:** scoped native test review complete; the APFS mount test is useful for a distinct-volume boundary. Workflow teardown has a new attachment-state verification gap, and F-10 remains critical. Keep PR #69 draft/open; require attached-image verification, exact-head CI, F-10 resolution or disabled capture, independent macOS review and resolved-tree ancestry audit. No merge, close, rebase, retarget, force update or branch deletion.


## PR #69 APFS image-attachment teardown remediation — 2026-12-10

- Addressed the attached-but-unmounted image gap in `.github/workflows/rust-core-tests.yml` at workflow commit `4507bf9726d334e960eaf9ad7456a95a3478e53f` (workflow blob `440e3bf8b978aa2818918f85455175118bc6708a`).
- Teardown now runs `hdiutil info -plist` and parses the image's canonical path plus `system-entities[].dev-entry`. It detaches each device associated with this exact sparse-image path, even when there is no mountpoint in the system mount table. Unknown plist/attachment state, missing device identity for a matching image, detach failure, or a device still attached after re-query fails the step and preserves the sparse image for diagnostics.
- The workflow then independently checks the mount table for the expected mountpoint and refuses to remove fixture paths while mounted. It deletes the image only after image attachment and mount state are both positively absent.
- This is a workflow-only remediation; `macos_snapshot_adapter.rs` and the nested-volume test remain unchanged. The test still covers a distinct APFS volume/device boundary only.
- Exact-head Rust Core Tests and Contract Validation for commit `4507bf9726d334e960eaf9ad7456a95a3478e53f` are pending lookup/execution. Earlier green runs do not validate this workflow change; do not mark it accepted until the macOS job executes setup, ignored mount-boundary assertion, image attachment detection, detach, post-detach absence and cleanup.
- **Critical F-10 remains unresolved:** same-volume rename-out of an already-open intermediate directory and firmlink behavior remain unproven. Keep macOS security-sensitive capture disabled pending a race-resistant guarantee or an explicitly disabled capability, plus independent macOS-native review and resolved-tree ancestry audit.
- **Disposition:** cleanup remediation committed; exact-head validation pending. PR #69 remains open/draft; no merge, close, rebase, retarget, force update or branch deletion.


## PR #69 APFS plist schema fail-closed review and remediation — 2026-12-12

- Reviewed the live PR #69 workflow, native APFS fixture test and complete four-file PR patch at head `7f83e904120e55f480af850c91b63e4c1caf251e`. The nested-volume test checks APFS on both roots, distinct device IDs, a mounted sentinel and fail-closed capture. The teardown correctly identifies backing-image devices independently of mountpoint state, detaches matching devices and separately verifies mount absence.
- **New blocking workflow defect found:** the plist parser used `info.get("images", [])` and `item.get("image-path", "")`. A syntactically valid but schema-incomplete plist with a missing `images` key could be interpreted as an empty attachment list. That converts unknown attachment state into “detached” and could allow deletion of the backing image while its device remains attached. The prior “malformed plist” fail-closed claim was therefore too broad.
- **Remediation committed** in workflow commit `819f987cab471019b4b6a6b853cf29c310522c5c` (workflow blob `b0cedcf1221a7266b363854421b1cf2f8e6d9b43`). Parser now requires a dictionary root and an `images` list; validates every image entry and non-empty image path; requires a valid `system-entities` list for matching images; validates entity dictionaries and any supplied `dev-entry` as a non-empty string; and rejects a matching image without device identity. All unknown schema states return nonzero before image deletion.
- Re-fetched workflow source confirms the strict schema checks are present. No native adapter or test behavior was changed.
- Exact-head Rust Core Tests / Contract Validation for `819f987...` have not been observed yet; runtime plist behavior and the macOS detach sequence remain **CI-unverified**. Do not claim remediation acceptance until exact-head matrix CI passes and the macOS job logs show fixture setup, dedicated test, attachment discovery, detach, post-detach attachment absence, mount absence and guarded deletion.
- PR #69 remains open/draft. Current PR #68 head is `4a88e99e2312fcddcd0fad32fb9d3090dca96263`; compare #68 -> #69 is 18 ahead / 11 behind, diverged at `b15e48ec836b7713e90d461f00d2010544265d44`. Git-enabled ordered-parent/unique-commit/resolved-tree audit remains required.
- Critical F-10 same-volume rename-out of an already-open intermediate directory remains unresolved; this nested-volume test does not address it. Firmlink behavior and broader APFS mount configurations remain unproven. Independent macOS-native security review remains absent.

**Disposition:** scoped PR #69 review found and source-remediated the plist schema fail-open defect. The fix is not runtime-validated; keep PR #69 draft/open. No merge, close, rebase, retarget, cherry-pick, force update or branch deletion.
