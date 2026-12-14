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

### F-02 — Linux captured byte count is not explicitly compared with the initial file size [Medium]

The Linux adapter bounds the read and compares handle metadata before and after, but unlike the macOS and Windows adapters it does not explicitly require `bytes.len() == metadata.len()` after reading.

Add the exact-length check before constructing the snapshot. This is a low-risk consistency hardening change and should have tests for short reads and concurrent truncation. Metadata comparison remains best-effort and must not be described as an atomic content snapshot.

### F-03 — Windows native FFI declarations have an x64 ABI/layout gate [Partially implemented]

The manual `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, `IO_STATUS_BLOCK`, and `NtCreateFile` declarations now have compile-time x64 size, alignment, and field-offset assertions. The module explicitly emits a compile error for non-x86_64 Windows targets. The declared support scope is therefore **Windows x64 only**; x86 and ARM64 are unsupported until their ABI/calling-convention declarations and native tests are separately added.

These assertions reduce silent layout drift but do not replace an independent comparison against the exact Windows SDK headers or runtime validation of desired-access/share/create flags and NTSTATUS handling. Prefer SDK-backed definitions for public structures where practical. The FFI gate remains open for independent review before approval integration.

### F-04 — `OBJ_DONT_REPARSE` is documented, but the adapter must retain post-open verification [High]

Microsoft's `OBJECT_ATTRIBUTES` documentation defines `OBJ_DONT_REPARSE` as preventing reparse traversal and specifies `STATUS_REPARSE_POINT_ENCOUNTERED` when reparses are encountered. The adapter also checks the opened handle's reparse attribute, which is the correct defense-in-depth pattern.

Keep both checks. Do not treat the flag alone as a complete security proof. Preserve a native Windows test for intermediate junctions, directory symlinks, final-file symlinks, and real volume mount points. PR #60 does not yet create a real secondary-volume mount point.

### F-05 — Windows sharing modes intentionally trade compatibility for pinning [Partially implemented]

Directory opens omit delete sharing and final-file opens share read only. This prevents conflicting writes/renames while the snapshot handle is held; an already-open incompatible handle must make acquisition fail closed. The adapter does not retry with weaker sharing or reopen by pathname.

PR #65 adds a native Windows test that holds a pre-existing writer handle with no sharing and verifies snapshot capture returns `AcquisitionFailed`. Existing tests cover the inverse direction: an acquired snapshot handle blocks subsequent writes and renames. The test still needs exact-head Windows CI execution. Compatibility failures from editors, indexers, antivirus/filter drivers, sync clients, and other handles remain expected behavior and should be surfaced as acquisition failures.

### F-06 — Windows file/volume identity should not be treated as globally unique [Medium]

The current adapter builds identity from the 32-bit volume serial and 64-bit file index exposed by `BY_HANDLE_FILE_INFORMATION`. Treat this only as an identity scoped to the currently held volume/handle context, not as a globally unique or durable identifier for approval records.

Before approval integration, evaluate `GetFileInformationByHandleEx(FileIdInfo)` and its volume/file identifier fields, and define how identity is invalidated across volume reformat, restore, clone, or filesystem changes. Bind approvals to a fresh handle-derived identity and content digest at enforcement time.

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
| Linux | `openat2` with `BENEATH`, `NO_SYMLINKS`, `NO_MAGICLINKS` | Linux 5.6+; no fallback; mount-crossing policy is unresolved |
| macOS | component-wise `openat` with `O_NOFOLLOW` | native APFS/HFS+ and mount behavior still require testing |
| Windows | `CreateFileW` for volume root; `NtCreateFile` with `RootDirectory` and `OBJ_DONT_REPARSE` for descendants | manually declared FFI requires ABI gates; fixed-volume admission is not yet a filesystem allowlist |

## Required implementation/review order

1. Resolve F-01 mount policy and implement real mount/bind-mount tests on a privileged Linux VM.
2. Add F-02 exact Linux byte-count validation.
3. Add F-03 Windows ABI/layout assertions and define supported architectures.
4. Complete F-04/F-05 native Windows reparse and sharing tests, including a real second-volume mount point.
5. Decide F-06 identity format before binding snapshots to approvals.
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


## PR #65 exact-head review — pre-existing Windows share conflict (2026-12-05)

- Reviewed PR #65 exact source diff at head `6b101dee9dcad77d048812c2311b4970c15f5030`. The test creates a workspace file, initializes the retained-handle snapshot adapter, then acquires a pre-existing writer handle with `GENERIC_WRITE` and share mode zero. Capture must return `SnapshotPayloadError::AcquisitionFailed`; the test adds no retry, weaker share mode, or pathname reopen fallback.
- The fixture handle is RAII-owned and remains alive through the capture assertion. The source change is limited to a Windows-only unit test; the accompanying docs update correctly describes the expected compatibility tradeoff. No defect was found in this scoped diff.
- Exact-head Rust Core Tests run `45181874421` passed Windows, Ubuntu and macOS; the Windows core test job passed. Contract Validation run `45181874534` passed.
- No formal reviews or inline review threads were returned.
- **Ancestry blocker:** PR #65's declared base is stale at `624a106af15542a7863f10a04a38d5e550c1c28c`, while the current PR #64 branch head is `e5a7b1cf5cbc1ea7dee8cbfe02ec41553da3ca70`. Compare reports 3 ahead / 2 behind, diverged, mergeability false. The difference includes the new PR #64 documentation commit; no merge/rebase or force update was attempted. Reconcile the stacked branch against the current #64 head and rerun CI on the resulting exact head.
- PR #65 remains draft/open pending current-base ancestry reconciliation and independent Windows native review. The test establishes the expected behavior on the tested hosted Windows runner, not a universal guarantee for every filesystem/filter-driver combination.


## PR #65 current-head scoped re-review — pre-existing Windows share conflict (2026-12-07)

- Re-fetched PR #65 at exact head `94cf0ee88fb34b211b6ba373a0dd78dae854e880`, declared base `624a106af15542a7863f10a04a38d5e550c1c28c`; PR remains open/draft and GitHub reports mergeable=false.
- The complete unique three-file diff adds one 43-line Windows test, a roadmap entry and an F-05 documentation update. The test creates a regular file, constructs the snapshot adapter, opens the file with `GENERIC_WRITE` and share mode zero using `CreateFileW`, keeps the returned handle in `OwnedHandle`, and then requires capture to return `SnapshotPayloadError::AcquisitionFailed`. No retry, weaker share mode or pathname read fallback is introduced. The handle remains live across the capture assertion and is released by RAII.
- No defect was found in this scoped test diff. It checks the expected fail-closed outcome for a pre-existing incompatible writer handle. It does not establish behavior across every filesystem/filter-driver combination.
- Exact-head workflow lookups for `pull_request` and `push` returned no runs for `94cf0ee88fb34b211b6ba373a0dd78dae854e880`; combined commit status returned no statuses. Earlier Rust/Contract runs for the historical source head `6b101dee9dcad77d048812c2311b4970c15f5030` are not exact-head evidence for this commit.
- Declared-base comparison is 4 ahead / 0 behind, merge base equals the declared base. However, the live parent branch `security/windows-ffi-x64-abi` is now `3d656dd2c6b1aa87a051c2629cc0b108e6ed0912`; comparison against that live parent is 4 ahead / 5 behind, diverged at `624a106af15542a7863f10a04a38d5e550c1c28c`. GitHub reports non-mergeable. A git-enabled graph and resolved-tree audit is required before any ancestry operation; do not merge/rebase/force-update based on the stale declared-base comparison.
- No formal review submissions, inline review threads or PR discussion comments were returned. Independent Windows-native review remains absent.
- Disposition: scoped test review complete; acceptance blocked pending exact-head Rust Core Tests/Contract Validation, live-parent ancestry reconciliation and independent Windows-native review. Keep PR #65 draft/open; no merge, close, rebase, cherry-pick, force update or branch deletion.


## PR #65 exact-live-head scoped review — pre-existing Windows share conflict — 2026-12-09

- Re-fetched PR #65 at current head `cc10b0ca35e78cd436a95ac32abd0afb8e676945`. Reviewed its complete three-file unique delta. The Windows-only regression creates a workspace file, constructs the retained-handle adapter, opens the target with `GENERIC_WRITE` and share mode zero using `CreateFileW`, holds the handle in `OwnedHandle`, and requires capture to return `SnapshotPayloadError::AcquisitionFailed`.
- The incompatible handle remains live through the assertion and is released by RAII. The test does not retry with weaker sharing, reopen by pathname, or change production acquisition behavior. It complements the inverse test where an acquired snapshot handle prevents later conflicting writes/renames.
- **No defect was found in this scoped test delta.** It establishes the expected failure behavior on the Windows runtime where the test executes, not a universal guarantee across all filesystems, filter drivers or third-party handles.
- Exact-head pull-request workflow lookup and combined status for `cc10b0ca35e78cd436a95ac32abd0afb8e676945` returned no Rust Core Tests, Contract Validation or status contexts. **Exact-head CI is pending/unverified**; historical runs on older source heads do not validate this commit.
- PR #65 remains open/draft and `mergeable=false`. Against declared base `624a106af15542a7863f10a04a38d5e550c1c28c`, it is 7 ahead / 0 behind. Current live parent PR #64 head is `ed3044526d0cb3ca3008361080ed807ec771112f`; comparison against that live parent is 7 ahead / 8 behind, diverged at `624a106...`. Git-enabled unique-commit and resolved-tree audit is mandatory before any history operation.
- Formal review submissions: 0; inline review threads: 0. Independent Windows-native review remains absent. The parent stack's SDK/FFI, `OBJ_DONT_REPARSE`, IOSB/NTSTATUS, filesystem allowlist and secondary-volume mountpoint gates remain open.

**Disposition:** scoped source/test review complete with no defect found; exact-head CI, live-parent reconciliation and independent native review remain pending. Keep PR #65 draft/open; do not merge, close, rebase, retarget, cherry-pick or delete branches.


## PR #65 exact-live-head reconciliation — pre-existing Windows share conflict — 2026-12-09

- Current PR head: `bbed8326c04f438280534c421712b7374b425bc0`; source blob: `245a1df0b0293be8eddaba7e04d30b77624e4917`.
- Re-fetched and reviewed the complete three-file PR delta. The unique Rust source change is the Windows-only test that opens a pre-existing writer handle with `GENERIC_WRITE` and share mode zero, holds it in `OwnedHandle`, and requires snapshot capture to return `SnapshotPayloadError::AcquisitionFailed`. No weaker-sharing retry, pathname fallback or production behavior change is present. No defect was found in this scoped test.
- Compared the prior source-review head `b496cd9d9da3a36f5196599193b8565a43a74be2` to current head: 4 commits ahead / 0 behind; only the roadmap and this security document changed (20 and 22 additions). Source blob is unchanged.
- Exact-head Rust Core Tests, Contract Validation and combined commit status are absent for current docs-inclusive head `bbed832...`; no CI pass is claimed. The previously reviewed source head also has no exact-head validation.
- Declared-base comparison: 9 ahead / 0 behind, merge base equals declared base. Current live parent PR #64 head is `05ef674b88cb0440a95cf63f4e896e41f4cefe56`; compare against it is 9 ahead / 10 behind, diverged at `624a106af15542a7863f10a04a38d5e550c1c28c`. GitHub reports non-mergeable. Git-enabled unique-commit/ordered-parent/resolved-tree reconciliation is required.
- Formal review submissions: 0; inline review threads: 0. Independent Windows-native review and inherited SDK/FFI, IOSB/NTSTATUS, `OBJ_DONT_REPARSE`, filesystem allowlist and secondary-volume mountpoint gates remain open.
- Review comment: [#7554734956](https://github.com/Veeresh-11/Loco-Agent/pull/65#issuecomment-7554734956).

**Disposition:** scoped source/test review complete with no new defect; exact-head CI, live-parent reconciliation and independent native review remain pending. Keep PR #65 draft/open. No merge, close, rebase, retarget, cherry-pick or branch deletion.


## PR #65 exact-current-head review — pre-existing Windows share-conflict test — 2026-12-09

- Re-fetched PR #65 at current head `49eb4abae0e1a1fd784e72fb8b0a13ab44c67530`; source blob is `245a1df0b0293be8eddaba7e04d30b77624e4917`. Re-read the full three-file PR diff. The only runtime-source addition is a Windows unit test that creates a regular workspace file, opens it first with `CreateFileW(GENERIC_WRITE, share_mode=0, OPEN_EXISTING)`, wraps the valid handle in `OwnedHandle`, then requires the snapshot adapter to fail closed with `SnapshotPayloadError::AcquisitionFailed`.
- The conflicting handle remains alive through the capture assertion and is released by RAII. The test adds no weaker-sharing retry, path-based reopen, or production behavior change. It covers the pre-existing incompatible-handle direction; existing adapter tests cover the inverse direction where the adapter's retained handle blocks later writes/renames. No defect was found in this scoped test diff. The result is a Windows-hosted behavior assertion, not a universal guarantee across every filesystem/filter driver.
- Exact-head pull_request workflow lookup for `49eb4aba...` returned no runs; no exact-head Rust/Contract pass is claimed.
- Against declared base `624a106af15542a7863f10a04a38d5e550c1c28c`, PR #65 is 10 ahead / 0 behind. Against current live PR #64 head `c380b9a2d2b3d5c3edf144ca222e80ab0f476149`, it is 10 ahead / 11 behind, diverged at `624a106...`; GitHub reports non-mergeable. This confirms the stored base is stale and the branch stack requires a Git-enabled unique-commit/ordered-parent/resolved-tree audit. PR #66's stored base also points to a stale PR #65 SHA `6b101dee9dcad77d048812c2311b4970c15f5030`.
- Formal review submissions: 0; inline review threads: 0. Independent Windows-native review and inherited SDK/FFI, NTSTATUS/IOSB, `OBJ_DONT_REPARSE`, NTFS/mount-boundary and macOS F-10 gates remain open.

**Disposition:** scoped test review complete with no defect found; exact-head CI, live-parent reconciliation and independent Windows-native review remain pending. Keep PR #65 draft/open; do not merge, close, rebase, retarget, cherry-pick or delete branches.


## PR #65 exact-current-head scoped review refresh — Windows pre-existing share conflict — 2026-12-10

- Re-fetched PR #65 at docs-inclusive head `595c40abe44478c378520475077437725c1b3d7d`. Source blob `245a1df0b0293be8eddaba7e04d30b77624e4917` is unchanged; compared with prior docs-inclusive head `49eb4abae0e1a1fd784e72fb8b0a13ab44c67530`, the only change is this document (11 additions).
- Reconfirmed the Windows-only test creates a workspace file, opens a pre-existing `GENERIC_WRITE` handle with share mode zero using `CreateFileW`, retains the handle in `OwnedHandle`, and requires snapshot capture to return `SnapshotPayloadError::AcquisitionFailed`. No weaker-sharing retry, pathname fallback or production acquisition change is introduced; RAII releases the conflicting handle after the assertion. No defect was found in this scoped test.
- This is a hosted Windows behavior assertion, not a universal guarantee across all filesystems/filter drivers.
- Exact-head `pull_request`, `push` and `workflow_dispatch` lookups returned no runs for `595c40abe44478c378520475077437725c1b3d7d`. **Exact-head Rust Core Tests and Contract Validation remain UNVERIFIED**; no pass is claimed.
- Live parent PR #64 head `77fe80258e4df0d63667cdf8366959db5dd5fb06`; compare #64 -> #65 is **11 ahead / 13 behind**, diverged at `624a106af15542a7863f10a04a38d5e550c1c28c`. GitHub reports PR #65 non-mergeable. A Git-enabled ordered-parent, unique-commit and resolved-tree audit remains required.
- Formal review submissions: 0; inline review threads: 0. Independent Windows-native review and inherited SDK/FFI, IOSB/NTSTATUS, `OBJ_DONT_REPARSE`, filesystem allowlist, secondary-volume mountpoint and macOS F-10 gates remain open.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/65#issuecomment-7587235373

**Disposition:** scoped test review complete with no defect found; exact-head CI, live-parent reconciliation and independent native review remain pending. Keep PR #65 open/draft. No merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.

## PR #65 exact-current-head review refresh — pre-existing Windows share conflict — 2026-12-10

- Re-fetched PR #65 at docs-inclusive head `6a14746494e1e7157f1e5bf141a92c3dc09b3a65`; reviewed the complete three-file diff and current source blob `245a1df0b0293be8eddaba7e04d30b77624e4917`.
- Compared with prior docs-inclusive head `595c40abe44478c378520475077437725c1b3d7d`: source blob is unchanged. The Windows-only test creates a workspace file, opens a pre-existing `GENERIC_WRITE` handle with share mode zero using `CreateFileW`, retains it in `OwnedHandle`, and requires capture to return `SnapshotPayloadError::AcquisitionFailed`. No weaker-sharing retry, pathname fallback or production behavior change is present; RAII retains the conflicting handle through the assertion.
- No defect was confirmed in this scoped test. It is Windows-runtime evidence only, not a universal filesystem/filter-driver guarantee.
- Exact-head Rust Core Tests and Contract Validation returned no runs for `pull_request`, `push` or `workflow_dispatch`. **Exact-head CI is UNVERIFIED**.
- Live PR #64 parent head `77fe80258e4df0d63667cdf8366959db5dd5fb06`; compare #64 -> #65 is **12 ahead / 13 behind**, diverged at `624a106af15542a7863f10a04a38d5e550c1c28c`. PR #65 is non-mergeable. Git-enabled ordered-parent/unique-commit/resolved-tree audit is required.
- Formal review submissions: 0; inline threads: 0; independent Windows-native review and inherited SDK/FFI, IOSB/NTSTATUS, `OBJ_DONT_REPARSE`, filesystem allowlist, secondary-volume and macOS F-10 gates remain open.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/65#issuecomment-7587528087.
- **Disposition:** keep PR #65 open/draft; no merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #65 exact-current-head review refresh — 2026-12-10

- Current PR head before this note: `6ad63fd3ef4db742a3eb5e1733e2df559bf643f8`. Compared with prior reviewed docs head `6a14746494e1e7157f1e5bf141a92c3dc09b3a65`, the only new commit modifies this review document (+11 lines); the Windows source blob remains `245a1df0b0293be8eddaba7e04d30b77624e4917`.
- Reconfirmed the complete Windows-only regression: create `busy.txt`, construct the retained-handle snapshot adapter, open the file first with `GENERIC_WRITE` and share mode zero via `CreateFileW`, retain the conflicting handle in `OwnedHandle`, and require capture to return `SnapshotPayloadError::AcquisitionFailed`. No weaker-sharing retry, pathname fallback, or production acquisition change is introduced. RAII keeps the incompatible handle live through the assertion.
- No new source defect was found; this is a docs-only successor to the previously reviewed source. The test validates the expected fail-closed behavior on the Windows runner where executed, not all filesystems or filter-driver combinations.
- Exact-head `pull_request`, `push`, and `workflow_dispatch` run lookups for `6ad63fd...` returned no workflows; combined status has no contexts. **Exact-head Rust Core Tests and Contract Validation remain UNVERIFIED.** Historical green runs are not current-head evidence.
- Live parent PR #64 head is `77fe80258e4df0d63667cdf8366959db5dd5fb06`; compare #64 -> #65 is **13 ahead / 13 behind**, diverged at `624a106af15542a7863f10a04a38d5e550c1c28c`. PR #65 reports `mergeable=false`. Compare to main is 186 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. REST counts do not establish a resolved-tree merge.
- Formal reviews: 0; inline review threads: 0. Independent Windows-native review and inherited x64 ABI/SDK, IOSB/NTSTATUS, `OBJ_DONT_REPARSE`, NTFS allowlist, secondary-volume mountpoint and macOS F-10 gates remain outstanding.

**Disposition:** scoped source review remains complete with no defect found in the test. Exact-head CI, live-parent ordered-parent/resolved-tree reconciliation and independent Windows-native review remain pending. Keep PR #65 open/draft/non-mergeable; no merge, close, rebase, retarget, cherry-pick, force-update or branch deletion.


## PR #65 exact-current-head review refresh — Windows pre-existing share-conflict test — 2026-12-11

- Re-fetched PR #65 at docs-inclusive head `c462136b11d87d6e9a6600664ea8f9eca2e8c2d2`, open/draft/non-mergeable. Current Windows source blob is `245a1df0b0293be8eddaba7e04d30b77624e4917`; the unique source change remains the 43-line Windows-only regression test.
- Re-read the test and complete three-file diff. It creates a regular workspace file, constructs the retained-handle adapter, opens the file first with `CreateFileW(GENERIC_WRITE, share_mode=0, OPEN_EXISTING)`, rejects an invalid handle, wraps the valid raw handle in `OwnedHandle`, and keeps it alive through the capture assertion. Snapshot capture must return `SnapshotPayloadError::AcquisitionFailed`. RAII releases the conflicting handle after the assertion. No weaker-sharing retry, pathname fallback, or production behavior change is introduced.
- The test exercises the pre-existing incompatible-writer direction. It complements the existing reverse-direction tests where the adapter's retained snapshot handle blocks later writes/renames. No defect was found in this scoped test. This demonstrates the expected behavior only on Windows runtimes where the test executes; it is not a universal claim for every filesystem, minifilter, antivirus or third-party handle.
- The workflow's `pull_request.paths` includes `core/loco-core/**`, so this source change is within the Rust Core Tests path filter. However, exact-head Rust Core Tests and Contract Validation lookups for `c462136b11d87d6e9a6600664ea8f9eca2e8c2d2` returned no runs for `pull_request`, `push` or `workflow_dispatch`; the exact-SHA Actions run list is empty and combined status has zero contexts. **Exact-head CI is UNVERIFIED**, not passed or failed. Historical green runs do not validate this head.
- Formal review submissions: 0; inline review threads: 0. Independent Windows-native review remains absent.
- Declared-base comparison against `624a106af15542a7863f10a04a38d5e550c1c28c`: 14 ahead / 0 behind, merge base equals declared base. Current live PR #64 head is `0491e02aa6f5fd4e836da092c28d189f139a1558`; comparison PR #64 -> PR #65 is 14 ahead / 14 behind, diverged at `624a106af15542a7863f10a04a38d5e550c1c28c`. PR #65 reports non-mergeable. REST counts are not a resolved-tree proof; Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation remains mandatory. Do not rebase/retarget/merge on this evidence alone.
- Inherited gates remain: independent Windows SDK/FFI review, `NtCreateFile`/IOSB/NTSTATUS and `OBJ_DONT_REPARSE` semantics, NTFS admission and secondary-volume boundary integration, plus critical macOS F-10 same-volume retained-descriptor rename-out confinement.

**Disposition:** scoped source/test review complete with no defect found. Keep PR #65 open/draft. Exact-head CI, current-parent ancestry/resolved-tree reconciliation and independent Windows-native review remain blockers. No production source, PR state, base, or branch history changed.


## PR #65 exact-live-head review refresh — pre-existing Windows share conflict — 2026-12-12

- Re-fetched PR #65 at current head `c338ad1c37d115a7d928e0df1e9cc4ea2a65e14b`; current Rust source blob remains `245a1df0b0293be8eddaba7e04d30b77624e4917`. Re-read the complete three-file unique diff and the Windows regression test.
- The test creates a regular workspace file, constructs the retained-handle snapshot adapter, opens the file first with `CreateFileW(GENERIC_WRITE, share_mode=0, OPEN_EXISTING)`, rejects an invalid handle, owns the valid handle through `OwnedHandle`, and requires capture to return `SnapshotPayloadError::AcquisitionFailed`. The conflicting handle remains live across the assertion and is released by RAII. No weaker-sharing retry, pathname fallback or production acquisition change is introduced.
- **No defect was confirmed in this scoped test delta.** It covers the pre-existing incompatible-writer direction and complements the inverse retained-snapshot-handle sharing tests. It is not a universal guarantee across all filesystems, minifilters or third-party handles.
- Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**: pull_request/push lookups returned zero runs and combined status returned zero contexts for `c338ad1...`. The workflow path filter includes `core/loco-core/**`; absence of a run is not a test pass or fail. Historical runs on older heads do not validate this SHA.
- PR #65 remains open/draft/non-mergeable. Declared-base comparison: 15 ahead / 0 behind, merge base equals `624a106af15542a7863f10a04a38d5e550c1c28c`. Live PR #64 head `bd2cb1f5b9c4942bfe2b8d4a22d7ec33b01b4099`; comparison against that live parent is diverged 15 ahead / 16 behind at the same merge base. Git-enabled ordered-parent, unique-commit and complete resolved-tree reconciliation is required before any history operation.
- Formal review submissions: 0; inline threads: 0. Independent Windows-native review remains absent. Inherited SDK/FFI, `NtCreateFile`/IOSB/NTSTATUS, `OBJ_DONT_REPARSE`, NTFS/filesystem admission, secondary-volume mountpoint and macOS F-10 gates remain open.

**Disposition:** scoped current-head test review complete with no new defect confirmed. Keep PR #65 draft/open and unaccepted. No source, base, PR state or branch history was changed.

## PR #65 exact-live-head scoped review — pre-existing Windows share conflict — 2026-12-14

- Re-fetched PR #65 at exact head `011736bf6fac41bc193589fbb8fda5f164c69ff3`; branch `test/windows-preexisting-share-conflict`; open/draft/non-mergeable. Complete changed-file list: `core/loco-core/src/windows_root_handle.rs`, `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md`, and this review document.
- Re-read the complete unique source hunk. The Windows-only test creates a regular file, constructs the retained-handle snapshot adapter, opens the target first with `CreateFileW(GENERIC_WRITE, share_mode=0, OPEN_EXISTING)`, validates the handle, retains it in `OwnedHandle`, and requires capture to return `SnapshotPayloadError::AcquisitionFailed`. RAII keeps the conflicting writer alive across the assertion. No weaker-sharing retry, pathname fallback, or production acquisition behavior change is introduced.
- **No defect was confirmed in this scoped test delta.** It tests the pre-existing incompatible-writer direction and complements existing tests where the adapter's retained snapshot handle blocks later conflicting writes/renames. It is a Windows runtime behavior assertion only, not a guarantee for every filesystem, filter driver or third-party handle.
- Exact-head Rust Core Tests and Contract Validation queries for `011736bf6fac41bc193589fbb8fda5f164c69ff3` returned no pull_request/push runs; combined status has no contexts. **Exact-head CI is UNVERIFIED.** Historical runs on older source heads are not current-head evidence.
- PR #65 declares base SHA `624a106af15542a7863f10a04a38d5e550c1c28c`; live PR #64 head is `6968e3cebe25671e2d61f327c3803ef405708b26`. Compare live #64 -> #65 is diverged **16 ahead / 17 behind**, merge base `624a106...`. GitHub reports non-mergeable. This requires Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation; do not rebase/retarget/merge based on REST counters.
- Formal review submissions: 0; inline review threads: 0; independent Windows-native review absent. Inherited Windows SDK/FFI, `NtCreateFile`/IOSB/NTSTATUS, `OBJ_DONT_REPARSE`, filesystem admission/secondary-volume and macOS F-10 gates remain open.

**Disposition:** scoped exact-live-head test review complete with no defect confirmed. Keep PR #65 draft/open pending exact-head CI, live-parent resolved-tree reconciliation and independent Windows-native review. No source, PR state, base or branch history changed.
