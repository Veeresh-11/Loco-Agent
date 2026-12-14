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

### F-02 — Linux exact-read regression coverage must survive stack reconciliation [Implementation present; integration test seam incomplete]

The current PR #63/#64 Linux adapter bounds the read and explicitly requires the captured byte count to equal the initial opened-handle length before constructing the snapshot. The earlier statement that this check is absent is stale.

PR #62 adds a `read_bounded_exact` helper and deterministic Cursor tests for short, exact and over-limit reads. Those helper/tests are not present in the current PR #63/#64 Linux source blob. Preserve the #62 test seam when reconciling #62 into #63; retain the #63 descendant `NO_XDEV` resolution flag. Add a deterministic truncation/short-reader regression to the resolved combined source tree. Metadata comparison remains best-effort and must not be described as an atomic content snapshot.

### F-03 — Windows native FFI declarations need an ABI/layout gate [High]

The Windows adapter manually declares `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, `BY_HANDLE_FILE_INFORMATION`, and `NtCreateFile`. The declarations use `repr(C)` and `extern "system"`, which are directionally appropriate, but current CI evidence is the hosted Windows runner's target architecture only.

Before relying on these declarations:
- Prefer SDK-backed definitions where practical; otherwise add compile-time size/alignment/offset assertions for every supported target architecture.
- Add a Windows x64 and any intended x86/ARM64 compile/test matrix. If an architecture is not supported, explicitly exclude it from the support matrix.
- Keep the exact native return status and raw NTSTATUS in diagnostic/test context; continue to fail closed for unknown failures.
- Verify desired-access, share-access, create-options, and synchronous-I/O flags against the SDK headers used by the supported Windows SDK.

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

## Platform API notes

| Platform | Current primitive | Required support baseline / caveat |
|---|---|---|
| Linux | `openat2` with `BENEATH`, `NO_SYMLINKS`, `NO_MAGICLINKS`, and descendant `NO_XDEV` | Linux 5.6+; no fallback; workspace root may itself be mounted; descendant mount/bind-mount crossings are rejected |
| macOS | component-wise `openat` with `O_NOFOLLOW` | native APFS/HFS+ and mount behavior still require testing |
| Windows | `CreateFileW` for volume root; `NtCreateFile` with `RootDirectory` and `OBJ_DONT_REPARSE` for descendants | manually declared FFI requires ABI gates; fixed-volume admission is not yet a filesystem allowlist |

## Required implementation/review order

1. Keep F-01 blocked on privileged Linux VM evidence for real bind-mount and distinct-filesystem mount crossings.
2. During stack reconciliation, preserve PR #62's exact-read helper and deterministic short/exact/over-limit tests alongside PR #63's descendant `NO_XDEV` policy; verify the resolved tree.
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


## PR #63 current-live-head follow-up — Linux descendant mount boundary — 2026-12-07

- Re-fetched PR #63 at exact head `cd4a8a16b70faad1d3c1f8341bbd78b3ff19c06a`. The descendant `openat2` resolution includes `RESOLVE_NO_XDEV` in addition to `BENEATH`, `NO_SYMLINKS`, and `NO_MAGICLINKS`; root acquisition omits `NO_XDEV`, so a selected workspace root can be mounted while nested mounts are rejected.
- The implementation is consistent with the explicitly strict policy and documents its compatibility cost: nested bind-mounted dependency/source trees are unsupported. No path-based fallback is added.
- The bind-mount test skips on EPERM/EACCES. Current test success cannot prove the bind-mount branch ran because the skip and assertion both return a successful test result on unprivileged hosts. There is no distinct-filesystem mount test. Require privileged Linux VM evidence with explicit fixture outcome before calling F-01 natively validated.
- Current-head workflow lookups for Rust Core Tests and Contract Validation returned no runs for either pull_request or push events. Earlier CI run IDs in the historical PR body apply to earlier code heads only.
- Declared-base comparison: 6 ahead / 0 behind. Recheck against live PR #62 head before integration; PR #63 currently reports mergeable=false. No submitted reviews or inline threads exist.
- Scoped review found no production resolution-flag bypass in this diff. F-01 remains implementation-present / native-test-incomplete. Independent Linux-native security review and live-parent tree reconciliation remain required. Keep PR #63 draft/open.


## PR #63 exact-current-head review refresh — Linux descendant mount boundary — 2026-12-11

- Re-fetched PR #63 at live head `e65ce2defce56328ac02446d67ad7b67d179b4b1`, branch `security/linux-no-mount-crossing`. Reviewed the complete four-file PR diff and current Linux adapter source blob `a57298b6894192cee7f8bf823a39c39922c72c8c`.
- The production descendant `openat2` call includes `RESOLVE_NO_XDEV` with `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`; root acquisition deliberately omits `NO_XDEV`. This implements the documented strict policy: the selected workspace root may reside on a mounted filesystem, while nested mount/bind-mount traversal is rejected. No path-based fallback is introduced. No production resolution-flag bypass was found in this scoped diff.
- The bind-mount test attempts a real `mount(MS_BIND)` and verifies capture returns `AcquisitionFailed` if setup succeeds. On `EPERM`/`EACCES`, it logs a skip and returns successfully. Thus a green test result alone cannot prove that the mount assertion executed. No current-head workflow run or logs are available to distinguish the paths.
- There is no distinct-filesystem mount-crossing fixture. Require privileged Linux VM execution with explicit fixture outcome for both bind-mount and distinct-filesystem cases before F-01 is marked natively validated.
- Exact-head Rust Core Tests and Contract Validation lookups for `e65ce2defce56328ac02446d67ad7b67d179b4b1` returned no `pull_request` or `push` runs; combined status has no contexts. **Exact-head CI is UNVERIFIED**; prior historical run IDs are not attributed to this SHA.
- Declared-base comparison against `03a315d836b26aab043a26e849410664778defe9`: 7 ahead / 0 behind, merge base equals declared base. Compare against live `main` `51b3ad3848eb89c40a4c41a94eb5cc7a0fdd69bd`: diverged, 173 ahead / 146 behind, merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. These REST counters are not ordered-parent/unique-commit/resolved-tree proof. PR remains open/draft/non-mergeable.
- Formal review submissions: 0; inline review threads: 0. Independent Linux-native security review is absent. The earlier author-authored PR comment is not independent approval.
- Compatibility remains intentionally strict: nested bind-mounted dependency/source trees are unsupported; a workspace root located on a separate mounted filesystem remains admissible. Metadata before/after comparison is best-effort mutation detection, not an atomic snapshot guarantee.

**Disposition:** scoped source review complete with no production bypass found. Keep PR #63 open/draft. F-01 remains implementation-present but native-mount-validation-incomplete. Exact-head CI, privileged Linux mount evidence, Git-enabled ordered-parent/unique-commit/resolved-tree audit and independent Linux-native review remain blockers. No production source or branch history changed.


## PR #63 exact-live-head review — Linux descendant mount boundary — 2026-12-14

- Re-fetched PR #63 at live source head `4d9bc4283721bd6242b47b48f07f48d489ad6c5a`; branch `security/linux-no-mount-crossing`. The current Linux adapter blob is `a57298b6894192cee7f8bf823a39c39922c72c8c`; the scoped production change is in `core/loco-core/src/linux_snapshot_adapter.rs`.
- Re-read the complete four-file PR diff and current source around root acquisition and descendant capture. Descendant `openat2` uses `BENEATH | NO_SYMLINKS | NO_MAGICLINKS | NO_XDEV`; root acquisition does not set `NO_XDEV`. This is consistent with the selected strict policy: the chosen workspace root may itself be on a mount, but every nested mount/bind-mount crossing is rejected. No path-based fallback was introduced, and no bypass was found in this scoped source delta.
- The real bind-mount test attempts `mount(MS_BIND)` under the workspace and asserts capture fails closed if setup succeeds. It returns successfully after logging a skip on `EPERM`/`EACCES`; therefore a green test result alone does not prove the privileged assertion executed. No distinct-filesystem mount-crossing fixture is present. Require privileged Linux VM evidence for both real bind-mount and distinct-filesystem cases, with explicit proof the fixture mounted and the rejection assertion ran.
- Exact-head Rust Core Tests and Contract Validation lookups for `4d9bc4283721bd6242b47b48f07f48d489ad6c5a` returned no `pull_request` or `push` runs; combined commit status has no contexts. **Exact-head CI UNVERIFIED.** Historical run IDs recorded in older PR comments do not validate this head.
- Formal review submissions: 0; inline review threads: 0. Independent Linux-native security review is absent. No direct source defect was confirmed in this narrow PR delta; this is not approval of the inherited adapter or full stack.
- PR #63 is open/draft/non-mergeable. Its declared base SHA is `03a315d836b26aab043a26e849410664778defe9`; current PR #62 head is `dd8233b72ccf156148f5fed140ae1b2dc20bd13b`. Compare #62 -> #63 is **8 ahead / 46 behind**, diverged at the declared base. This aggregate comparison is not ordered-parent, unique-commit or resolved-tree proof. A Git-enabled checkout is required before any rebase, retarget, cherry-pick, merge or branch deletion.
- Corrected stale contradictory wording in `LINUX_SNAPSHOT_ACQUISITION_PLAN.md`: its platform summary and caveats now consistently state that descendant `NO_XDEV` is the chosen policy and that the implementation exists in PR #63.
- **Disposition:** scoped current-source review complete; no new production bypass found. Keep PR #63 open/draft and unaccepted pending exact-head CI, privileged Linux mount evidence, Git-enabled parent/resolved-tree reconciliation and independent Linux-native review. No runtime source or branch history changed.



## PR #62 → #63 → #64 stack ancestry and source-tree audit — 2026-12-14

### Live refs and ordered parents

- PR #62: `fix/linux-snapshot-exact-read-length`, head `dd8233b72ccf156148f5fed140ae1b2dc20bd13b`, base `security/native-filesystem-api-review` at `edd19cce5eb441900d6348f5ee1daa3072a24c4d`.
- PR #63: `security/linux-no-mount-crossing`, head `0285c07c8237f9bb79f4b751c9b51fb86cba4433`, declared base `03a315d836b26aab043a26e849410664778defe9`.
- PR #64: `security/windows-ffi-x64-abi`, head `6968e3cebe25671e2d61f327c3803ef405708b26`, declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`.
- Fetched every PR commit page and inspected commit parent SHAs. PR #63 is a linear child of PR #62's earlier commit `03a315d...`; its ten commits end at `0285c07...`. PR #62 subsequently advances through its exact-read helper/tests and two merge commits to `dd8233b...`. The heads therefore diverge at `03a315d...`; PR #63 does not contain PR #62's later head.
- PR #64's first source commit `de1d7b96e1c312a7242392ebe3d32c745124dc06` has parent `31f7bc93702ba393d87ce9650f339c92d327ba68`, which is an ancestor within PR #63. PR #63 then has six later documentation commits through `0285c07...`; PR #64 has its own twenty-commit line from `31f7bc...`. The current #63/#64 comparison is **20 ahead / 6 behind**, merge base `31f7bc...`. The six commits missing from #64 are documentation-only according to the GitHub compare file summary; the changed documentation paths overlap with files also changed on #64, so merge conflict/resolution still requires a real Git merge-tree.
- PR #62's current head is 46 commits ahead of the #63 declared base; PR #63 is ten commits ahead of that base. Comparing the two live heads is diverged (**10 ahead / 46 behind**) with merge base `03a315d...`. GitHub compare counters and REST parent metadata establish ancestry, not a resolved merge tree.

### Exact source-tree identity checks

- At PR #62 head, `core/loco-core/src/linux_snapshot_adapter.rs` is blob `893481974ba161ccebac648b740ee8f88ff43ea8`. It contains the `read_bounded_exact` helper and deterministic Cursor tests for short, exact and over-limit reads. Its descendant `openat2` flags do not include `NO_XDEV`.
- At PR #63 head, the same Linux adapter path is blob `a57298b6894192cee7f8bf823a39c39922c72c8c`. It includes descendant `BENEATH | NO_SYMLINKS | NO_MAGICLINKS | NO_XDEV` and still rejects short reads by comparing the captured byte count to the initial handle length. However, it uses the inline bounded read and does **not** contain PR #62's `read_bounded_exact` helper or its deterministic Cursor regression tests.
- At PR #64 head, the Linux adapter blob is exactly the same `a57298b6894192cee7f8bf823a39c39922c72c8c` as PR #63: the Linux mount-boundary implementation is present once in that tree. PR #64's `core/loco-core/src/windows_root_handle.rs` is blob `09835f510d1a1f6432d3bf502b4c576c1541f541`; the reviewed x64 layout assertions are present in that file. The #64 tree contains both source paths once, but this identity check does not establish how a future merge with #62 will resolve the shared Linux file.
- The #64 tree's `LINUX_SNAPSHOT_ACQUISITION_PLAN.md` and `NATIVE_FILESYSTEM_API_REVIEW.md` blobs differ from PR #63's latest documentation blobs. The source paths are preserved, but the latest #63 documentation follow-ups are not yet in #64.

### Review, CI and integration disposition

- Exact-head workflow lookups for Rust Core Tests and Contract Validation on #62 `dd8233b...`, #63 `0285c07...`, and #64 `6968e3c...` returned no `pull_request` or `push` runs. **Exact-head CI is UNVERIFIED for all three live heads.**
- Formal review submissions: #62 has one author-authored COMMENT review; #63 and #64 have none. Inline review comments: zero on all three. No independent Linux-native or Windows SDK/FFI approval is recorded.
- The source-level integration requirement is explicit: preserve PR #62's deterministic exact-read helper/regression while retaining PR #63's descendant `NO_XDEV` policy, then retain PR #64's x64 ABI assertions. The current #64 tree proves the Linux mount-boundary blob and Windows ABI blob coexist, but it does not prove that the #62 helper/tests can be integrated without conflict or semantic loss.
- A local Git checkout was attempted but could not be obtained because this session could not resolve `github.com`. GitHub's available compare and tree APIs are read-only and do not return a merge-tree result. Therefore the ordered-parent and blob-identity audit is complete, but **resolved combined-tree proof is BLOCKED**.
- Do not rebase, retarget, cherry-pick, merge, close or delete any of #62/#63/#64 until a Git-enabled environment runs an ordered-parent audit and `git merge-tree` (or equivalent) for #62 into #63 and then #63 into #64, resolves the shared Linux source and overlapping documentation deliberately, and verifies the final tree contains the exact-read helper/tests, `NO_XDEV`, and Windows ABI assertions exactly once.
- Keep all three PRs open/draft. Re-run exact-head CI on the final reconciled source tree and obtain independent Linux-native and Windows SDK/FFI reviews before acceptance.

**Disposition:** the live DAG and source blob identities are now documented. The review found a concrete integration gap: #62's deterministic exact-read helper/tests are absent from #63/#64, while #63/#64 carry `NO_XDEV`. The stack is not merge-ready until both are deliberately combined and the resolved tree is verified.
