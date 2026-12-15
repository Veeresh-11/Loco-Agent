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

### F-05 — Windows sharing modes intentionally trade compatibility for pinning [Medium]

The directory opens omit delete sharing, and final-file opens share read only. Windows sharing rules make subsequent conflicting write/delete/rename opens fail while the handle remains open; an existing incompatible handle can also make acquisition fail.

This is a defensible fail-closed strategy, but document that editors, indexers, antivirus/filter drivers, sync clients, and other open handles can cause acquisition failures. Add native tests for pre-existing incompatible handles and record the supported failure behavior. Do not add a fallback that reopens by pathname.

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


## PR #64 scoped review result — Windows x64 FFI gate (2026-12-05)

Reviewed the PR #64 source delta in `windows_root_handle.rs` and the related roadmap/security-note edits.

- The module is explicitly gated to `target_os = "windows"` + `target_arch = "x86_64"`; other Windows architectures fail compilation instead of silently using unverified native layouts.
- Compile-time assertions cover size, alignment and field offsets for `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, `IO_STATUS_BLOCK` and its union.
- The assertion set is consistent with the x64 pointer-sized ABI and the declarations in this branch. No defect was found in this scoped diff.
- Rust Core Tests [run #45181579566](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45181579566) passed Ubuntu, Windows and macOS; Contract Validation [run #45181579594](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45181579594) passed. The Windows job is the relevant compile/test evidence for this Windows-only module.
- A separate SDK-header C11 probe in PR #117 later checked the installed x64 Windows SDK declarations and passed on Windows Server 2022/2025. That is complementary evidence, not a replacement for the source assertions or an independent review of this branch.

The gate remains limited to x86_64 Windows. It does not establish x86/ARM64 support, a universal Windows API contract, or independent native security approval. The branch is a scoped review only; full ancestry and independent review remain pending.


## PR #64 exact-head re-review — 2026-12-05

- Re-fetched PR #64 at documentation-inclusive head `91e9dd335f020caa30df5d9206c465202c574027`, targeting `security/linux-no-mount-crossing`. The PR is open/draft and is four commits ahead / zero behind its declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`.
- Reviewed the exact source delta: Windows-only module guard limits the manually declared native adapter to x86_64; compile-time assertions cover size, alignment and offsets for `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, `IO_STATUS_BLOCK` and its union. The assertions are placed adjacent to the declarations.
- Exact-head Rust Core Tests run `47471799463` completed successfully on Windows, macOS and Ubuntu. Contract Validation run `47471799466` passed. The Windows job compiled the x64-gated module and ran core tests successfully.
- No submitted formal reviews or inline review threads were returned. The change is a compile-time layout guard, not independent confirmation against every SDK/header version, nor runtime validation of every native parameter/NTSTATUS behavior. x86 and ARM64 remain explicitly unsupported.
- Scoped source disposition: no defect found in this 53-line ABI-gate diff. Keep PR #64 draft/open pending independent Windows SDK/FFI/security review and the broader branch ancestry audit. Its stack ancestry is clean relative to the declared base (4 ahead / 0 behind); the branch's comparison to `main` is not an appropriate merge-readiness test for this stacked PR.


## PR #64 current-head re-review — Windows x64 ABI gate (2026-12-05)

- Re-fetched current code head e5a7b1cf5cbc1ea7dee8cbfe02ec41553da3ca70; declared base 31f7bc93702ba393d87ce9650f339c92d327ba68. Compare: 5 ahead / 0 behind; merge base equals declared base; GitHub reports mergeable=true. Three changed files: native Rust module, development roadmap, and this security review.
- Re-read the exact 53-line Rust ABI gate diff. It rejects non-x86_64 Windows targets at compile time and asserts size/alignment/field offsets for UNICODE_STRING, OBJECT_ATTRIBUTES, FILETIME, BY_HANDLE_FILE_INFORMATION, IO_STATUS_BLOCK and its union. No source defect was found in this scoped diff.
- Exact-head Rust Core Tests run 47475634365 passed all three jobs: Ubuntu, Windows and macOS. Contract Validation run 47475634397 passed. Windows job 145534287162 completed successfully.
- No formal review submissions or inline review threads are recorded. This is still not independent Windows SDK/FFI/security approval. The assertions do not independently verify NtCreateFile parameter semantics, IO_STATUS_BLOCK interpretation, OBJ_DONT_REPARSE runtime behavior, or every Windows SDK version.
- Support claim remains Windows x86_64 only; x86 and ARM64 are explicitly unsupported. Keep PR #64 draft/open pending independent native review and full branch ancestry review.

## PR #64 current-head scoped review — Windows x64 ABI gate (2026-12-05)

- Re-reviewed current PR head `87d97215e4a054f803ceeaef55d9bb32669566ee` against declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`; compare is 6 ahead / 0 behind. The three-file diff contains the Windows x64-only compile gate, adjacent ABI size/alignment/offset assertions, and roadmap/review text.
- The source assertions cover `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, and `IO_STATUS_BLOCK`/its union. The current source delta matches the already-reviewed ABI guard; no new defect was found in this scoped pass.
- Exact-head Rust Core Tests [#47484483920](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47484483920) and Contract Validation [#47484483916](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47484483916) passed. No formal review submissions or inline review threads were present.
- Keep Windows support explicitly x86_64 only. This is not independent SDK/FFI approval and does not prove all `NtCreateFile` parameter, NTSTATUS, or `OBJ_DONT_REPARSE` runtime semantics. PR #64 remains draft/open pending independent Windows-native review and the broader filesystem gates.
- Review discussion: [PR #64 comment #7442929503](https://github.com/Veeresh-11/Loco-Agent/pull/64#issuecomment-7442929503).


## PR #64 current-head scoped review — Windows x64 FFI layout gate (2026-12-07)

- Re-fetched current PR #64 head `ec043f92a77f97f13397ae68798a2f0a2d8a1878`, declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`; PR remains open/draft and GitHub reports mergeable=true. Compare against the declared base is 7 ahead / 0 behind, merge base equals the declared base.
- The unique three-file PR diff contains 53 Rust lines adding an explicit compile error for non-x86_64 Windows targets and compile-time size/alignment/field-offset assertions adjacent to the manual `repr(C)` declarations. Assertions cover `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, `IO_STATUS_BLOCK` and its union. Roadmap/security-note edits clarify that Windows native FFI support is x86_64 only.
- No defect was found in this scoped ABI-gate diff. This is not an audit of the complete 1,282-line adapter or all parent-stack commits; the only unique source change in this PR is the ABI gate.
- Exact-head Rust Core Tests [run #47552407138](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47552407138) passed all three jobs: Ubuntu #145774857791, macOS #145774858035 and Windows #145774858068. Each job completed checkout, stable Rust installation and `cargo test --manifest-path core/loco-core/Cargo.toml` successfully.
- Exact-head Contract Validation [run #47552407116](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47552407116) passed schema/example validation, TypeScript digest vectors, and Rust core tests.
- No formal review submissions or inline review threads were present. The workflow runs are push-triggered exact-head runs; no pull_request event run was returned. This is still not independent Windows SDK/FFI/security approval.
- Residual gates: independent comparison with supported Windows SDK headers; review of `NtCreateFile` parameter semantics, `IO_STATUS_BLOCK`/NTSTATUS behavior, `OBJ_DONT_REPARSE` runtime scope, handle ownership and SDK-version compatibility. x86 and ARM64 remain unsupported. The #64 ABI assertions do not resolve the separate #53 user-mode `OBJ_DONT_REPARSE` support-contract ambiguity.
- Disposition: scoped current-head review complete; keep PR #64 draft/open pending independent native review and broader stack audit. No merge, close, or branch cleanup performed.


## PR #64 current-live-head scoped review — Windows x64 FFI layout gate — 2026-12-09

- Re-fetched PR #64 at current head `1e9ebe7631babe63a9627194af5025553e705a09`. Reviewed its complete three-file unique delta against declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`: 53 Rust lines add a Windows x86_64-only compile gate and compile-time size/alignment/offset assertions; accompanying changes update the development roadmap and this review document.
- The assertions cover `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. The asserted x64 layouts are internally consistent with the manually declared pointer-sized fields. Non-x86_64 Windows targets fail compilation. **No defect was found in this scoped ABI-gate delta.** This is not a full audit of the inherited adapter implementation.
- Exact source-head evidence remains Rust Core Tests [#47484483920](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47484483920) and Contract Validation [#47484483916](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47484483916), both passed on source head `87d97215e4a054f803ceeaef55d9bb32669566ee`. Current branch head `1e9ebe7631babe63a9627194af5025553e705a09` is a documentation-only successor; current-head workflow lookup returned no runs/statuses, so no CI is attributed to the docs-only SHA.
- Compared with declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`, current PR is 10 ahead / 0 behind. Compared with current live parent PR #63 head `e65ce2defce56328ac02446d67ad7b67d179b4b1`, it is 10 ahead / 3 behind, diverged at `31f7bc93702ba393d87ce9650f339c92d327ba68`. GitHub reports PR #64 open/draft and non-mergeable. A Git-enabled unique-commit/resolved-tree audit is still required; do not infer safe integration from aggregate counts.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review remains outstanding. The ABI assertions do not resolve `NtCreateFile` parameter semantics, `IO_STATUS_BLOCK`/NTSTATUS behavior, `OBJ_DONT_REPARSE` support scope, or handle ownership. Windows support remains x86_64 only; x86/ARM64 are unsupported.
- Inherited cross-platform findings remain in force, including the macOS same-volume intermediate-directory rename-out confinement issue recorded as F-10. This PR's ABI gate does not remediate that finding.

**Disposition:** scoped ABI-gate review complete; PR #64 remains draft/open and unaccepted pending independent native review, current parent-stack reconciliation and full platform security gates. No source change, merge, close, rebase, retarget or branch deletion was made in this review.


## PR #64 exact-live-head scoped review — Windows x64 FFI layout gate — 2026-12-09

- Re-fetched PR #64 at source head `ed3044526d0cb3ca3008361080ed807ec771112f`, declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`; the PR is open/draft and GitHub reports `mergeable=false`.
- Reviewed the complete unique three-file PR diff. The only unique Rust source delta is the 53-line Windows x86_64-only compile gate and adjacent compile-time size/alignment/offset assertions for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. The other two files update the development roadmap and this review record.
- The x64 layouts are internally consistent with the declared pointer-sized `repr(C)` fields. Non-x86_64 Windows targets fail compilation. **No defect was confirmed in this scoped ABI-gate delta.** This is not a full audit of the inherited Windows adapter or proof of all SDK versions.
- Exact-head Rust Core Tests lookups for both `pull_request` and `push` events returned no runs for `ed3044526d0cb3ca3008361080ed807ec771112f`; Contract Validation likewise has no exact-head evidence. Earlier successful runs belong to older source heads and are not attributed to this SHA.
- Declared-base comparison is 11 ahead / 0 behind, with merge base equal to the declared base. This REST comparison does not replace a Git-enabled unique-commit/resolved-tree audit. GitHub reports non-mergeable.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review remains absent. The ABI gate does not resolve `NtCreateFile` parameter semantics, IOSB/NTSTATUS behavior, `OBJ_DONT_REPARSE` runtime/support scope, handle ownership, or the separate PR #53 documentation-contract ambiguity. Windows support remains x86_64 only; x86/ARM64 are unsupported.
- **Disposition:** scoped source review complete with no new defect confirmed; exact-head CI, independent native review and Git-enabled ancestry/resolved-tree audit remain pending. Keep PR #64 draft/open. No merge, close, rebase, retarget or branch deletion.


## PR #64 exact-live-head re-review — Windows x64 FFI ABI gate — 2026-12-09

- Re-fetched PR #64 at current docs-inclusive head `6e53f7384d09a8c50569d2a7343833761ccfcf6b`; current source blob remains `09835f510d1a1f6432d3bf502b4c576c1541f541`.
- Reviewed the complete three-file PR delta. The only unique Rust source change is the Windows x86_64-only compile gate and adjacent compile-time size/alignment/offset assertions for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. The asserted x64 layouts are internally consistent with the declared `repr(C)` fields. **No defect was found in this scoped ABI-gate delta.**
- Compared prior source-review head `ed3044526d0cb3ca3008361080ed807ec771112f` with current head: one commit ahead, zero behind; the only changed path is this document (11 additions). The Rust source is unchanged.
- Exact-head Rust Core Tests, Contract Validation and combined commit status lookups returned no runs/status contexts for `6e53f738...`. Historical green runs belong to older heads and are not attributed to this SHA.
- Declared-base comparison: 12 ahead / 0 behind, merge base equals declared base. Against live parent PR #63 head `e65ce2defce56328ac02446d67ad7b67d179b4b1`: 12 ahead / 3 behind, diverged at `31f7bc93702ba393d87ce9650f339c92d327ba68`; GitHub reports non-mergeable. Aggregate REST counts do not replace a Git-enabled unique-commit/ordered-parent/resolved-tree audit.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review remains outstanding. The ABI assertions do not validate `NtCreateFile` parameter semantics, IOSB/NTSTATUS behavior, `OBJ_DONT_REPARSE` support scope, handle ownership or SDK-version compatibility. Windows support remains x86_64 only; x86/ARM64 are unsupported. Inherited macOS F-10 remains a separate security-sensitive capture blocker.
- Review comment: [#7554692646](https://github.com/Veeresh-11/Loco-Agent/pull/64#issuecomment-7554692646).

**Disposition:** scoped ABI-gate source review complete with no new defect confirmed; exact-head CI, independent native review and parent-stack ancestry audit remain pending. Keep PR #64 draft/open. No merge, close, rebase, retarget or branch deletion.


## PR #64 exact-live-head review refresh — 2026-12-09

## Exact-live-head review refresh — PR #64 Windows x64 FFI ABI gate (2026-12-09)

Reviewed current branch head `05ef674b88cb0440a95cf63f4e896e41f4cefe56`. The latest commit is a documentation-only update to this review record; the Rust source blob remains `09835f510d1a1f6432d3bf502b4c576c1541f541`, previously reviewed at source head `87d97215e4a054f803ceeaef55d9bb32669566ee`.

### Source and validation
- Reconfirmed the x86_64-only Windows compile gate and adjacent compile-time size/alignment/offset assertions for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. The asserted layouts are internally consistent with the declared x64 `repr(C)` fields. Non-x86_64 Windows targets fail compilation. No new source defect was found; no production source change occurred in the latest docs-only commit.
- Exact source-head Rust Core Tests [#47484483920](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47484483920) and Contract Validation [#47484483916](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47484483916) passed on source head `87d97215...`. No exact-head CI is claimed for documentation-inclusive head `05ef674...`.
- This scoped ABI layout gate does not establish correctness of every `NtCreateFile` parameter, `IO_STATUS_BLOCK`/NTSTATUS behavior, `OBJ_DONT_REPARSE` runtime/support scope, handle ownership, or all SDK versions. Windows support remains x86_64 only; x86/ARM64 remain unsupported. Inherited macOS F-10 remains a separate critical capture blocker.

### Ancestry and disposition
- Declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`: 13 ahead / 0 behind; merge base equals declared base.
- Live parent PR #63 head `e65ce2defce56328ac02446d67ad7b67d179b4b1`: 13 ahead / 3 behind, diverged at `31f7bc93702ba393d87ce9650f339c92d327ba68`. PR #64 is open/draft and GitHub reports mergeable=false.
- Formal reviews and inline threads remain absent. Keep PR #64 draft/open pending Git-enabled unique-commit/ordered-parent/resolved-tree reconciliation, independent Windows SDK/FFI review and the inherited platform security gates. No merge/close/rebase/retarget/deletion.


## PR #64 exact-live-head re-review — Windows x64 FFI ABI gate — 2026-12-09

- Re-fetched branch `security/windows-ffi-x64-abi` and PR #64 at current head `c380b9a2d2b3d5c3edf144ca222e80ab0f476149`. The commit message and parent show this is a documentation-only update on top of previously reviewed head `05ef674b88cb0440a95cf63f4e896e41f4cefe56`; the current Rust source blob remains `09835f510d1a1f6432d3bf502b4c576c1541f541`.
- Re-read the complete PR diff: the only Rust source delta remains the x86_64-only Windows compile gate and compile-time size/alignment/offset assertions for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. No new runtime code or source defect was found in this scoped refresh.
- Exact-head Rust Core Tests and Contract Validation lookups for `c380b9a...` returned no workflow runs for either `pull_request` or `push`. Historical green runs are tied to older source heads and are not attributed to this SHA.
- Compared with live parent PR #63 head `e65ce2defce56328ac02446d67ad7b67d179b4b1`, PR #64 is 14 ahead / 2 behind, diverged at `31f7bc93702ba393d87ce9650f339c92d327ba68`; GitHub reports PR #64 non-mergeable. PR #63 itself is open/draft/non-mergeable. The current PR #65 child still targets stale PR #64 base SHA `624a106af15542a7863f10a04a38d5e550c1c28c`; PR #66 targets stale PR #65 base SHA `6b101dee9dcad77d048812c2311b4970c15f5030`. The stack requires a Git-enabled unique-commit/ordered-parent/resolved-tree audit before reconciliation.
- Formal review submissions and inline threads for PR #64 are empty. Independent Windows SDK/FFI review, NtCreateFile parameter semantics, IOSB/NTSTATUS behavior, OBJ_DONT_REPARSE runtime/support scope and handle ownership remain outstanding. x86/ARM64 remain unsupported. Inherited macOS F-10 remains a separate critical capture blocker.
- Disposition: scoped current-head refresh complete, no new source defect; keep PR #64 draft/open. No merge, close, rebase, retarget or branch deletion.


## PR #64 exact-current-head scoped review refresh — Windows x64 ABI gate — 2026-12-10

- Re-fetched PR #64 at documentation-inclusive head `290001cc745ba85792a65a421d8ee1f8add4305b`. The Rust source blob remains `09835f510d1a1f6432d3bf502b4c576c1541f541`; compared with prior documentation-inclusive head `05ef674b88cb0440a95cf63f4e896e41f4cefe56`, the two new commits change only this security review document (27 additions), with no Rust source change.
- Reconfirmed the unique source delta: explicit Windows x86_64-only compile gate and compile-time size/alignment/offset assertions for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. The asserted layouts are internally consistent with the declared x64 `repr(C)` fields. No new defect was confirmed in this scoped ABI-gate delta. x86 and ARM64 remain unsupported.
- Exact-head `pull_request`, `push` and `workflow_dispatch` lookups returned no runs for `290001cc745ba85792a65a421d8ee1f8add4305b`. **Exact-head Rust Core Tests and Contract Validation are UNVERIFIED**; older successful runs are not attributed to this SHA.
- Declared-base comparison (`security/linux-no-mount-crossing`) is 15 ahead / 3 behind, merge base `31f7bc93702ba393d87ce9650f339c92d327ba68`. Live parent PR #63 head `e65ce2defce56328ac02446d67ad7b67d179b4b1` -> PR #64 is also 15 ahead / 3 behind, diverged at the same merge base. GitHub reports PR #64 non-mergeable. These REST comparisons do not replace Git-enabled ordered-parent, unique-commit and resolved-tree inspection.
- Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review remains outstanding. The ABI gate does not resolve `NtCreateFile` parameter semantics, IOSB/NTSTATUS behavior, `OBJ_DONT_REPARSE` support scope, handle ownership or SDK-version compatibility. Inherited macOS F-10 remains a separate critical capture blocker.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/64#issuecomment-7587175549

**Disposition:** scoped ABI-gate review complete with no new defect confirmed; keep PR #64 open/draft. Exact-head CI, independent Windows-native review and Git-enabled parent/resolved-tree reconciliation remain mandatory. No merge, close, rebase, retarget or branch deletion.


## PR #64 exact-current-head review refresh — Windows x64 FFI ABI gate — 2026-12-11

- Re-fetched PR #64 at current head `77fe80258e4df0d63667cdf8366959db5dd5fb06`; current Rust source blob is `09835f510d1a1f6432d3bf502b4c576c1541f541`. The three-file unique diff consists of the x64 ABI gate in `core/loco-core/src/windows_root_handle.rs` and related roadmap/review documentation.
- Reconfirmed that the module explicitly fails compilation for non-x86_64 Windows targets. Compile-time assertions cover size, alignment and offsets for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`; the asserted values are internally consistent with the declared x64 `repr(C)` fields. No defect was confirmed in this scoped ABI-gate source delta.
- Exact-head Rust Core Tests and Contract Validation: no runs or status contexts for `pull_request`, `push` or `workflow_dispatch`; exact-SHA Actions run listing also returned none. **Exact-head CI UNVERIFIED.** Historical green runs are not attributed to this head.
- Formal review submissions: 0; inline review threads: 0; requested reviewers: none. The ABI assertions do not prove all Windows SDK variants, `NtCreateFile` desired/share/create parameter semantics, `IO_STATUS_BLOCK`/NTSTATUS behavior, `OBJ_DONT_REPARSE` supported runtime contract, or handle ownership/lifetime. The separate PR #117 C11 SDK-header probe provides complementary historical x64 SDK evidence on Windows Server 2022/2025, not independent approval of this PR's runtime semantics.
- PR remains open/draft/non-mergeable. Declared-base comparison is 16 ahead / 0 behind with merge base equal to declared base; a stale parent branch-name comparison returned 404. Live parent PR #63 remains open/draft/non-mergeable at `e65ce2defce56328ac02446d67ad7b67d179b4b1`. Git-enabled ordered-parent, unique-commit and resolved-tree audit is still required before stack integration.
- Windows support is explicitly x86_64 only; x86/ARM64 remain unsupported. Inherited Windows filesystem/volume integration gates and macOS F-10 same-volume retained-descriptor rename-out confinement remain unresolved.

**Disposition:** scoped current-head review complete, no new source defect confirmed; keep PR #64 draft/open. Exact-head CI, independent Windows-native SDK/FFI review and parent-stack ancestry audit remain blockers. No source/PR/base/history change was made.


## PR #64 exact-live-head review refresh — Windows x64 FFI ABI gate — 2026-12-11

- Re-fetched PR #64 at live head `0491e02aa6f5fd4e836da092c28d189f139a1558`, branch `security/windows-ffi-x64-abi`, declared base `security/linux-no-mount-crossing` at `31f7bc93702ba393d87ce9650f339c92d327ba68`. The current unique patch is three files: `core/loco-core/src/windows_root_handle.rs`, `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md`, and this review document. The most recent commit `0491e02...` is documentation-only; the Rust source blob remains `09835f510d1a1f6432d3bf502b4c576c1541f541`.
- Re-read the complete Rust source delta. The compile-time guard deliberately limits the manually declared Windows native adapter to x86_64. The const assertions cover size, alignment and field offsets for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. The asserted values are internally consistent with the declared x64 `repr(C)` fields. **No defect was confirmed in this narrow ABI-gate delta.** This is not a complete review of the inherited Windows adapter.
- Exact-head Rust Core Tests and Contract Validation: `pull_request` and `push` run lookups returned no runs; combined commit status has no contexts. **Exact-head CI is UNVERIFIED.** Historical green runs on older heads are not attributed to this SHA.
- PR state: open/draft/non-mergeable. Declared-base comparison is **17 ahead / 0 behind**, merge base equals the declared base. Comparison against live PR #63 head `e65ce2defce56328ac02446d67ad7b67d179b4b1` is **17 ahead / 3 behind**, diverged at `31f7bc93702ba393d87ce9650f339c92d327ba68`. These REST counts do not establish ordered parents, unique commits or the resolved tree; a Git-enabled ancestry/resolved-tree audit remains mandatory.
- Formal review submissions: **0**; inline review threads: **0**; requested reviewers: none. The review comment was posted to PR #64 (comment #7609997040). Author-associated comments and this scoped review are not independent security approval.
- Residual gates: independent comparison with the supported Windows SDK headers; `NtCreateFile` desired/share/create parameter semantics; `IO_STATUS_BLOCK`/NTSTATUS handling; `OBJ_DONT_REPARSE` runtime/support scope; handle ownership/lifetime; SDK-version compatibility; Windows filesystem/mount admission; inherited macOS F-10 same-volume retained-descriptor rename-out confinement. The documented supported Windows target remains x86_64 only; x86 and ARM64 remain unsupported.

**Disposition:** scoped source review complete with no new defect confirmed; keep PR #64 open/draft. Exact-head CI, independent Windows-native SDK/FFI review and Git-enabled parent/resolved-tree reconciliation remain blockers. No runtime source, base, PR state or branch history was changed.


## PR #64 exact-live-head review refresh — Windows x64 FFI ABI gate — 2026-12-12

- Re-fetched PR #64 at live head `59769b4f5760b06a7210440d9d42eb24c66f637f`, branch `security/windows-ffi-x64-abi`; source blob `09835f510d1a1f6432d3bf502b4c576c1541f541` is unchanged. The current three-file PR diff still contains the x86_64-only compile guard, compile-time ABI assertions, and supporting roadmap/review documentation.
- Re-read the complete unique Rust source delta and assertions for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. The sizes, alignments and offsets remain internally consistent with the declared x64 `repr(C)` layouts. **No new defect was confirmed in this narrow ABI-gate delta.** This does not independently validate SDK header versions or the inherited Windows adapter runtime contract.
- Exact-head Rust Core Tests and Contract Validation are **UNVERIFIED**: pull_request and push workflow lookups returned zero runs and combined commit status returned zero contexts for this SHA. Historical passes on older heads are not carried forward.
- The declared base SHA remains `31f7bc93702ba393d87ce9650f339c92d327ba68`; live parent PR #63 head has advanced to `4d9bc4283721bd6242b47b48f07f48d489ad6c5a`. REST compare: 18 ahead / 4 behind, diverged at the declared base. GitHub reports PR #64 non-mergeable. A Git-enabled ordered-parent, unique-commit and resolved-tree audit is required before reconciliation; no rebase or merge was attempted.
- Formal reviews: 0; inline threads: 0; requested reviewers: none. Windows support remains x86_64 only. Independent SDK/FFI review, `NtCreateFile` parameter semantics, IOSB/NTSTATUS behavior, `OBJ_DONT_REPARSE` support scope, handle lifecycle, SDK compatibility and inherited macOS F-10 remain open gates.
- **Disposition:** current-head scoped review recorded; PR #64 remains draft/open and unaccepted. No source or branch history changed. No privileged capability is enabled.


## PR #64 exact-live-head scoped re-review — Windows x64 ABI gate — 2026-12-14

- Re-fetched PR #64 at docs-inclusive head `bd2cb1f5b9c4942bfe2b8d4a22d7ec33b01b4099`; branch `security/windows-ffi-x64-abi`; current source file blob for `core/loco-core/src/windows_root_handle.rs` is `09835f510d1a1f6432d3bf502b4c576c1541f541`. The PR still changes the Windows adapter, development roadmap and native API review document.
- Re-read the 53-line unique Rust ABI-gate hunk and the complete current three-file PR diff. The module explicitly rejects non-x86_64 Windows targets. Compile-time size/alignment/offset assertions cover `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`; the asserted x64 layouts are internally consistent with the declared `repr(C)` fields. No new defect was confirmed in this scoped ABI-gate delta. This is not a full review of inherited adapter behavior or every unique ancestor commit.
- Exact-head `pull_request`, `push` and `workflow_dispatch` run lookups returned no runs for `bd2cb1f5b9c4942bfe2b8d4a22d7ec33b01b4099`; combined commit status returned no contexts. **Exact-head Rust Core Tests and Contract Validation are UNVERIFIED.** Earlier successful runs on older heads are not attributed to this SHA.
- PR #64 remains open/draft/non-mergeable; formal reviews: 0; inline review threads: 0; requested reviewers: none. The prior PR #117 C11 SDK-header probe provides complementary historical x64 header-layout evidence on Windows Server 2022/2025, but it is not independent review of this PR's runtime calls.
- Refreshed PR #63 metadata: live parent head `4d9bc4283721bd6242b47b48f07f48d489ad6c5a`, open/draft/non-mergeable. Compare live PR #63 head -> PR #64 branch: **19 ahead / 4 behind**, diverged at `31f7bc93702ba393d87ce9650f339c92d327ba68`. PR #64 declared base still points to `security/linux-no-mount-crossing` at the stale base SHA `31f7bc93702ba393d87ce9650f339c92d327ba68`. Aggregate REST counts do not prove ordered parent preservation, unique commits or the resolved combined tree; a Git-enabled ordered-parent/unique-commit/resolved-tree audit is required before any ancestry operation.
- Residual security gates remain: independent Windows SDK/FFI review; `NtCreateFile` desired/share/create-option semantics; `IO_STATUS_BLOCK`/NTSTATUS handling; `OBJ_DONT_REPARSE` runtime/support scope; handle ownership/lifetime and SDK compatibility; Windows filesystem/mount admission; and inherited macOS F-10 same-volume retained-intermediate-descriptor rename-out confinement. Windows support remains x86_64 only; x86/ARM64 are unsupported.
- **Disposition:** scoped current-head ABI-gate review refreshed; no new defect confirmed in the unique ABI hunk. Keep PR #64 open/draft and unaccepted pending exact-head CI, independent Windows-native SDK/FFI approval and Git-enabled parent/resolved-tree reconciliation. No source, PR state, base or branch history was changed.



## PR #63/#64 native filesystem review follow-up — 2026-12-14

### PR #63 Linux mount-boundary source review
- Re-read the complete four-file PR diff and current Linux adapter source at head `271607e1a81d18bd60b6991e701bdb269fdba790`.
- The descendant file acquisition includes `RESOLVE_NO_XDEV` with `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`; workspace-root acquisition intentionally omits `NO_XDEV`. This implements a strict policy rejecting all descendant mount crossings, including same-filesystem bind mounts, with no path fallback.
- The bind-mount fixture is conditional: `EPERM/EACCES` causes an early return, so a green unprivileged CI result alone does not prove the mount was created or the resolver rejected it. There is no real distinct-filesystem fixture in this PR. Require privileged Linux VM execution of both bind-mount and distinct-filesystem cases before native mount-boundary acceptance.
- Source comparison with current PR #62 confirms that #63's Linux source does not include #62's reader-level `read_bounded_exact<R: Read>` helper/Cursor tests. The final combined source must preserve those tests along with `RESOLVE_NO_XDEV`; do not infer that the stacked branch has both merely from the PR descriptions.
- Current-head Rust Core Tests and Contract Validation lookups returned no workflow runs at #63 head; exact-head CI is **UNVERIFIED**. Formal review submissions: 0. No new fix is committed in this pass.

### PR #64 Windows x64 ABI source review
- Re-read the unique Rust source hunk at current head `0734e45ccc8c33fa5346aa1b51eb6382d2044893` from the PR metadata. It restricts the manually declared Windows native FFI implementation to x86_64 and includes compile-time size/alignment/offset assertions for its native structures.
- The assertions are a useful architecture guard but do not by themselves verify all `NtCreateFile` parameter semantics, `IO_STATUS_BLOCK`/NTSTATUS handling, runtime `OBJ_DONT_REPARSE` behavior, handle ownership/lifetime, or all SDK variants. Windows x86/ARM64 remain unsupported by this implementation.
- Current-head Rust Core Tests and Contract Validation lookups returned no workflow runs; exact-head CI is **UNVERIFIED**. Formal review submissions: 0; inline review threads: 0. Independent Windows SDK/FFI review remains required.

### Disposition
Both PRs remain open/draft/non-mergeable. This is a scoped source review, not independent approval. The Linux privileged mount tests, exact-head CI, Windows runtime/API contract review, and Git-enabled stack reconciliation remain acceptance blockers. No refs or code were changed.



## Git-data ancestry and source-tree reconciliation — PR #62/#63/#64 — 2026-12-14

### Ordered commit-parent evidence
- Re-fetched live PR metadata and full Git commit objects through GitHub's Git-data API. PR #62 head dd8233b72ccf156148f5fed140ae1b2dc20bd13b has parent 99293ec49c0a87dc5b866d50939e2a4c58041dcd and tree 0b31a4ab61f45adf8efa5468abde7db1d8370605. PR #63 head 271607e1a81d18bd60b6991e701bdb269fdba790 has parent 947cdf05542c34483072f7b1161010aef46ccfcc and tree 0f080f2541e6e303b88f9e4974c1912aea11e3b4. PR #64 current head ecb168cdad66265d5619eac6454f63254905848d has parent 0734e45ccc8c33fa5346aa1b51eb6382d2044893 and tree 87e641740b41f0f5b643d7f4bb3f3f598879fb8a.
- Full compare #62 head -> #63 head returns 12 ahead / 46 behind, merge base 03a315d836b26aab043a26e849410664778defe9. Its 12 commits are a linear chain rooted at that stale base. PR #63's chain contains Linux implementation commit 5b9076ce3903702a4f567db4ca7b860278421c1d, then subsequent documentation commits through current head. It does not descend from current PR #62 head.
- Full compare #63 head -> #64 head returns 22 ahead / 8 behind, merge base 31f7bc93702ba393d87ce9650f339c92d327ba68. PR #64's 22 commits form a linear chain rooted at that merge-base commit, including Windows x64 ABI source commit de1d7b96e1c312a7242392ebe3d32c745124dc06 and subsequent documentation commits. This establishes that #64 retains the Linux source introduced at #63's 31f7bc... commit, but does not include #63's later eight documentation commits.

### Resolved-source blob comparison
- PR #62 Linux adapter blob: 893481974ba161ccebac648b740ee8f88ff43ea8; contains read_bounded_exact<R: Read> and deterministic short/exact/over-limit reader checks; it does not contain RESOLVE_NO_XDEV.
- PR #63 Linux adapter blob: a57298b6894192cee7f8bf823a39c39922c72c8c; contains RESOLVE_NO_XDEV but does not contain read_bounded_exact.
- PR #64 current tree has the same Linux adapter blob a57298b6894192cee7f8bf823a39c39922c72c8c and Windows adapter blob 09835f510d1a1f6432d3bf502b4c576c1541f541. Thus the current #64 tree demonstrably retains the Linux no-crossing policy and Windows x64 ABI assertions, but omits PR #62's exact-reader helper/tests. This is a confirmed source-tree integration gap, not merely a compare-counter inference.
- The source-tree comparison also confirms that #64's Windows file blob is the expected ABI-gated implementation. The current #64 head ecb168c... is documentation-only relative to the reviewed Windows source blob.

### Disposition and next execution
- The branch stack is not reconciled: current #62 changes are not ancestors of #63/#64, and the #64 tree lacks the #62 exact-read source/test seam. Git parent and tree objects now provide stronger evidence than the earlier REST-only compare summaries, but no candidate combined tree has yet been constructed or tested.
- Next task: create a separate reconciliation candidate based on the current #64 tree, port the bounded exact-read helper and its regression tests from #62 into the #64 Linux adapter while preserving RESOLVE_NO_XDEV, inspect the full resulting Linux adapter and test diff, then run exact-head Rust Core Tests and Contract Validation. Keep source branches unchanged until the candidate is reviewed and green.
- PR #62/#63/#64 remain open/draft/non-mergeable. No rebase, retarget, merge, force-update, close or branch deletion was performed. Independent Linux/Windows native review and privileged bind-mount/distinct-filesystem tests remain acceptance gates.
- All branches reviewed: NO. This pass refreshes evidence for these three branches only; the remaining live branch heads still need exact-SHA review and disposition.

## Current-head review refresh — PR #64 Windows x64 ABI gate — 2026-12-15

- Re-fetched PR #64 at current head `593733c4d3e0bef82ddb872d4edef770ed75f79c`. Compared with the previous reviewed head `ecb168cdad66265d5619eac6454f63254905848d`, the only new commit changes this review document (+21 lines); the Windows source blob remains `09835f510d1a1f6432d3bf502b4c576c1541f541`.
- Re-reviewed the 53-line source delta: explicit Windows x86_64-only compile gate plus adjacent compile-time size/alignment/offset assertions for `UnicodeString`, `ObjectAttributes`, `FileTime`, `ByHandleFileInformation`, `IoStatusValue` and `IoStatusBlock`. No defect was found in the narrow ABI-layout assertions.
- Important scope: this PR #64 source tree does **not** contain `FileIdInfo` or the strict `validate_ntcreatefile_open_result` IOSB/disposition validator present in the separate PR #53 Windows snapshot branch. Its IOSB assertions prove layout only, not IOSB semantic handling. Do not use #64's ABI assertions as proof that #53's additional declarations and calls have been validated; reconcile and assert every structure in the final selected source tree.
- Exact-head pull_request and push workflow lookups plus combined status for `593733c...` returned no runs/contexts. Historical CI on earlier source heads does not validate this documentation-inclusive current head.
- Current PR #63 head is `271607e1a81d18bd60b6991e701bdb269fdba790`; #64 compare is **23 ahead / 8 behind**, diverged at `31f7bc93702ba393d87ce9650f339c92d327ba68`. GitHub reports PR #64 open/draft/non-mergeable. No formal reviews or inline threads exist.
- The current #64 tree retains PR #63's Linux `RESOLVE_NO_XDEV` policy but omits PR #62's `read_bounded_exact` helper and deterministic short/exact/over-limit reader tests. This is a source-tree integration gap confirmed by the distinct Linux adapter blobs, not just an ahead/behind inference.

**Disposition:** ABI layout gate reviewed; no new defect in the 53-line delta. It remains a partial gate on an older Windows source tree, not independent Windows-native approval. Next task is a separate reconciliation candidate based on current #64 that ports the #62 exact-read helper/tests while preserving #63's `RESOLVE_NO_XDEV`, then validates the resolved tree with exact-head Rust and Contract workflows. Keep PR #64 draft/open.


## Reconciliation candidate — Linux exact reads and privileged mount-boundary tests — 2026-12-15

### Parent/source reconciliation status
- Created a separate candidate branch from the current PR #64 head `5f7e559d7763e7c058d4c034b858ebec090e0355` (`security/windows-ffi-x64-abi`). The original #62/#63/#64/#205 branches were not modified.
- Current source heads inspected: PR #62 `dd8233b72ccf156148f5fed140ae1b2dc20bd13b`; PR #63 `271607e1a81d18bd60b6991e701bdb269fdba790`; PR #64 `5f7e559d7763e7c058d4c034b858ebec090e0355`; PR #205 `048ca749c032e3d2e4e2ddef0bcfbe38454c744c`.
- REST compare evidence shows #62 -> #63 diverged 12 ahead / 46 behind, #63 -> #64 diverged 25 ahead / 8 behind, and #64 -> #205 diverged 4 ahead / 2 behind. These counts do not establish ordered-parent ancestry or a unique-commit resolved tree. A Git-enabled audit remains required; this candidate is a deliberate new source tree based on current #64, not a claim that the historical stack was merged cleanly.

### Candidate source changes
- Ported PR #62's `read_bounded_exact<R: Read>` into the current #64 Linux adapter. It rejects expected lengths above the effective limit, reads at most limit+1, rejects over-limit output, and requires exact equality with the initial opened-handle metadata length. Production capture still reads from the already-opened descriptor.
- Ported deterministic Cursor tests for short, exact and over-limit reads.
- Preserved PR #63/#64's descendant `RESOLVE_NO_XDEV` alongside `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`. Workspace-root acquisition remains without `NO_XDEV`, so the selected root may itself reside on a mount.
- Hardened the existing bind-mount test: permission failures remain a local skip for ordinary developer runs, but become a hard failure when `LOCO_REQUIRE_PRIVILEGED_MOUNT_TESTS` is set.
- Added a real tmpfs distinct-filesystem descendant mount test with fail-closed capture assertion and verified unmount cleanup.
- Added a Linux CI step that runs both privileged mount tests as root with `LOCO_REQUIRE_PRIVILEGED_MOUNT_TESTS=1`. A missing capability now fails the required CI step instead of being counted as a passing skipped fixture.

### Current candidate commits
- Linux source/test changes: `845b49c8225070daf9ae7f9069ab411b4134f478` and `05bba22063ca95b3a2864f9c1b9e5c37758c3cff`.
- Workflow privileged-mount gate: `d9b73c1a44c3a9ab8868924adbcbd9e02005cd89`.
- Exact-head Rust/Contract CI has not yet been observed for this candidate; no privileged fixture result is claimed. Inspect the Linux job log and require both tests to execute without permission skip. Ubuntu/Windows/macOS matrix and Contract Validation must pass on the final docs-inclusive head.

### Remaining acceptance gates
- Git-enabled ordered-parent, unique-commit and resolved-tree comparison against #62/#63/#64/#205; preserve all unique source work and verify the candidate tree.
- Exact-head CI and explicit successful execution of both privileged mount fixtures. If the hosted runner cannot mount, use a genuinely privileged Linux runner/VM; do not weaken the required flag or count a skip as success.
- Independent Linux/Windows native security review; full Windows ABI/runtime and inherited filesystem review; no path fallback.
- Keep PR #62/#63/#64/#205 open/draft until the candidate and complete stack are independently reviewed. No branch cleanup, merge or history rewrite is authorized by this candidate.

**Disposition:** candidate source now combines exact-read coverage with the strict descendant NO_XDEV policy and adds mandatory privileged bind/tmpfs checks. It is not accepted until exact-head CI and privileged fixture logs are green, followed by Git-enabled resolved-tree and independent native review.


## PR #207 current-head review — Linux exact reads and required mount-boundary fixtures — 2026-12-15

Reviewed PR #207 exact head `cb370d39650c0bd210543626e407efd9bc62003b` (base #64 head `5f7e559d7763e7c058d4c034b858ebec090e0355`).

### Source and test review
- `read_bounded_exact<R: Read>` first rejects expected length above the effective limit, reserves only the expected length, reads at most limit+1, rejects output above limit and rejects any final byte count different from the initially observed opened-handle length. The production caller passes the already-open `File` descriptor obtained from `openat2`, not a reopened path.
- Deterministic Cursor tests cover early EOF, exact EOF and over-limit data. The existing `captured_length_matches` unit test remains in place.
- Descendant resolution preserves `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`. The workspace root itself is still acquired without `NO_XDEV`, allowing the selected root to reside on a mount while rejecting descendant mount crossings.
- The bind-mount test retains ordinary developer-mode EPERM/EACCES skip behavior but panics when `LOCO_REQUIRE_PRIVILEGED_MOUNT_TESTS` is set. The added tmpfs test mounts a distinct filesystem below the workspace, writes a sentinel, verifies capture fails closed and uses a Drop guard that asserts unmount succeeds.
- No direct defect was found in the reviewed bounded-read or mount-boundary delta. Metadata before/after checks remain best-effort mutation detection, not an atomic snapshot guarantee.

### Exact-head validation
- Rust Core Tests run `49481570733` succeeded on exact head `cb370d3...`: Ubuntu, macOS and Windows matrix jobs all passed. The Ubuntu privileged mount-boundary step also passed. Its conditional step was skipped on macOS/Windows as designed.
- Contract Validation run `49481570814` succeeded on the same exact head, including schema/examples, TypeScript digest vectors and Rust core tests.
- Formal PR review submissions: 0; inline review threads: 0. CI success is not independent security approval.

### Ancestry and disposition
- Compare #206 -> #207 is diverged 4 ahead / 5 behind at `5f7e559...`; compare #205 -> #207 is diverged 6 ahead / 4 behind at `593733c...`. The candidate is based on #64 and has mergeable=true against that declared base, but those facts do not prove all unique #205/#206 commits are preserved in a resolved integration tree.
- Require Git-enabled ordered-parent, unique-commit and complete resolved-tree audit across #62/#63/#64/#205/#206/#207. Keep all these PRs draft/open until that audit and independent Linux/Windows native security review are complete.

**Disposition:** scoped current-head source review complete; exact-head Rust Core Tests and Contract Validation passed, including the required privileged Linux bind/tmpfs test step. Integration acceptance remains pending Git-enabled ancestry/resolved-tree review and independent security review.


## PR #207 current live-head correction and CI evidence refresh — 2026-12-15

- Re-fetched the live PR metadata: exact current head is `35673c23a6757cd87e4c0a871dd453fec294296c`, not the earlier checkpoint `cb370d39650c0bd210543626e407efd9bc62003b`. Base remains PR #64 head `5f7e559d7763e7c058d4c034b858ebec090e0355`.
- Exact-head Rust Core Tests run `49483349303` succeeded on Ubuntu, Windows and macOS. Contract Validation run `49483349241` succeeded.
- Inspected Ubuntu job `152332017809`: the standard suite reported 107 passed / 0 failed. The privileged step ran with `LOCO_REQUIRE_PRIVILEGED_MOUNT_TESTS=1` and explicitly reported both the bind-mount and distinct-filesystem tmpfs tests as `ok`; final result 2 passed / 0 failed. No permission skip was accepted in the required step.
- The PR #207 source patch remains the scoped review target: bounded exact reads from the opened descriptor; deterministic short/exact/over-limit tests; descendant `RESOLVE_NO_XDEV`; required privileged bind/tmpfs fixtures and guarded unmount.
- Current PR review submissions: 0; inline threads: 0. CI and scoped source review do not replace independent Linux/Windows native security approval.
- Compare #64 → #207: 5 ahead / 0 behind, merge base equals #64 head. Compare #206 → #207: 5 ahead / 5 behind, diverged. Compare #205 → #207: 7 ahead / 4 behind, diverged. A Git-enabled ordered-parent/unique-commit/resolved-tree audit remains required.
- **Disposition:** exact-head CI and both privileged Linux mount fixtures are now verified; PR #207 remains open/draft pending independent native review and full ancestry/resolved-tree reconciliation. No merge or branch cleanup.



## Git object ancestry and resolved-tree reconciliation — 2026-12-15

### Scope and method
- Refreshed live PR metadata and current heads for #62, #63, #64, #205, #206 and #207. Retrieved GitHub compare commit lists, ordered parent metadata for each live head, and recursive Git trees for all six exact head SHAs.
- All six recursive trees were complete and non-truncated (**179 entries each**). The tree snapshots were compared path-by-path; this is Git object/tree evidence, not a local checkout or a constructed/tested synthetic merge result.
- Current heads: #62 `dd8233b72ccf156148f5fed140ae1b2dc20bd13b`; #63 `271607e1a81d18bd60b6991e701bdb269fdba790`; #64 `5f7e559d7763e7c058d4c034b858ebec090e0355`; #205 `048ca749c032e3d2e4e2ddef0bcfbe38454c744c`; #206 `959c9793fb6f50a1c3d62d8955529c838bc8b700`; #207 `6067c302bc1f59691d9a3dd091825e1acf9ec6a2`.

### Ordered-history findings
- #62 contains 22 commits after its declared base `edd19cce5eb441900d6348f5ee1daa3072a24c4d`; its history includes merge commits carrying earlier Windows/native review work.
- #63 contains 12 commits after declared base `03a315d836b26aab043a26e849410664778defe9`. Comparing current #62 → #63 is **diverged, 12 ahead / 46 behind**, merge base `03a315d...`. #63's current head is not a descendant of #62's current head; the later #62 exact-read commits are not present in #63's current Linux source.
- #64 contains 25 commits after declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`. Comparing current #63 → #64 is **diverged, 25 ahead / 8 behind**, merge base `31f7bc9...`. The #64 Linux adapter blob matches #63's Linux adapter blob, preserving `RESOLVE_NO_XDEV`; #64 adds the Windows x64 ABI-gate source and associated documentation, but this does not make the full branch history linear.
- #205's recorded base SHA `593733c4d3e0bef82ddb872d4edef770ed75f79c` is behind current #64 head. Current #64 → #205 is **diverged, 4 ahead / 2 behind**, merge base `593733c...`. Its final Linux adapter source blob is `8d5bacd9caa427763287fc07f6b6dd9fc21ff788`.
- #206 and #207 both start exactly at current #64 head `5f7e559...`; #206 is a clean 5-commit descendant and #207 a clean 6-commit descendant of that base. However, #206 → #207 is **diverged, 6 ahead / 5 behind**, merge base #64 head: these are sibling candidates, not a stacked parent-child sequence.
- #205 and #206 final recursive trees differ only in documentation blobs; their Linux adapter source blob is identical (`8d5bacd9...`). #205 remains a stale-base/diverged history even though its source content matches #206.
- #207's tree differs from #64 in three file blobs: `.github/workflows/rust-core-tests.yml`, `core/loco-core/src/linux_snapshot_adapter.rs`, and this review document. It retains the #64 Windows source tree and adds the exact-read helper plus required privileged bind-mount/distinct-filesystem test workflow. Its Linux adapter blob is `7e049d884b1b9052e6ef9358ea9162a25cc7b5e7`.

### Tree/content disposition
- #62 Linux adapter blob: `893481974ba161ccebac648b740ee8f88ff43ea8` (bounded exact-read implementation).
- #63 and #64 Linux adapter blob: `a57298b6894192cee7f8bf823a39c39922c72c8c` (NO_XDEV policy; later #62 exact-read helper absent).
- #205 and #206 Linux adapter blob: `8d5bacd9caa427763287fc07f6b6dd9fc21ff788` (exact-read helper ported into the #64 tree while retaining NO_XDEV).
- #207 Linux adapter blob: `7e049d884b1b9052e6ef9358ea9162a25cc7b5e7` (exact-read helper plus privileged fixture assertions); workflow adds the required privileged Linux test step.
- Path-level tree comparisons: #62→#63 changes four file blobs; #63→#64 changes four file blobs; #64→#205 changes three file blobs; #64→#206 changes two file blobs; #64→#207 changes three file blobs; #205→#206 changes documentation only.
- This confirms #207 is the most complete current Linux candidate among these heads, but does **not** establish an accepted integration result. No synthetic merge commit/tree was created, no branch was rewritten, and no PR was merged or closed.

### Review and acceptance status
- PR #62 has one author-associated COMMENTED review; #63/#64/#205/#206/#207 have zero formal review submissions in the queried review lists. Inline review threads: zero for all six.
- Prior #207 source/workflow CI evidence passed on code head `35673c23a6757cd87e4c0a871dd453fec294296c`; current docs-inclusive head is `6067c302...`. Treat that CI as validation of the unchanged source/workflow tree only, not as a run on the docs-inclusive head.
- Required next gates: independent Linux/Windows native security review; explicit confirmation of the final chosen tree; exact-head CI on the selected candidate after any source/workflow change; and local Git checkout/merge rehearsal before integration. Keep all six PRs open/draft until these gates pass.
- **All branches reviewed: NO.** The 209-name inventory is complete, but this audit covers only six related PR heads and does not complete repository-wide current-head code review.
