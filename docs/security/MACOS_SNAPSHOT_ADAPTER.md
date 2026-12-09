# macOS workspace snapshot adapter prototype

The macOS adapter pins an absolute, resolved workspace root by walking from `/` with descriptor-relative `openat` calls. Callers must provide the resolved path (for example, the workspace folder's canonical filesystem path); symlink components in that resolved path are rejected. Every path component is opened with `O_NOFOLLOW`; the final directory descriptor is retained as the workspace capability.

Capture walks each requested parent component relative to the retained workspace handle, rejecting symlinks and descendant mount/device crossings. The final file is opened with `O_NOFOLLOW | O_NONBLOCK`, checked as a regular file, rejected when its link count is not one, and read under both request and global byte limits. Device, inode, length, link count, mtime, and ctime are compared before and after the read. The shared snapshot helper creates and validates the content digest.

This is a read-only prototype. Metadata comparisons are best-effort mutation detection, not an atomic snapshot guarantee. It does not implement writes, approvals, authorization, or process execution. Runtime validation on supported macOS versions and filesystems remains required, including mount behavior, concurrent mutation, and filesystem-specific semantics.


## Firmlink containment: pre-open extended path attribute

The adapter now performs a parent-handle-relative preflight for every descendant path component before opening that component.

1. Obtain the parent's firmlink-free path from its retained descriptor with `F_GETPATH_NOFIRMLINK`.
2. Query the child entry with `getattrlistat(parent_fd, name, ...)`, requesting `ATTR_CMNEXT_NOFIRMLINKPATH` in the extended common-attribute namespace using `FSOPT_ATTR_CMN_EXTENDED | FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH`.
3. Construct the expected direct-child path as `parent_nofirmlink_path.join(name)`.
4. Require exact `PathBuf` equality between the returned path and the expected direct-child path. A mismatch returns `SnapshotPayloadError::FirmlinkBoundary` before `openat` is called for that child.
5. After opening, query `F_GETPATH_NOFIRMLINK` on the opened descriptor and require it to equal the preflight path, remain beneath the retained root, and pass the existing device/`f_fsid`, `O_NOFOLLOW`, file-type, hard-link, metadata-revalidation and bounded-read checks.

This permits a workspace root that the user deliberately selected through `/Users`: the root is established once, and its retained descriptor path is already canonicalized. It rejects a descendant entry that introduces a new firmlink redirection beneath that root.

### Native API evidence

The SDK exposes `ATTR_CMNEXT_NOFIRMLINKPATH` as an extended common attribute. XNU's `attrlist_build_path` routes this attribute through `build_path(..., BUILDPATH_NO_FIRMLINK)`; the path builder has explicit `BUILDPATH_NO_FIRMLINK` handling for vnode firmlink relationships. This reconstructs the path from vnode/name-cache metadata rather than reading file contents:

- [XNU vfs_attrlist.c — extended no-firmlink path attribute](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_attrlist.c#L90-L135)
- [XNU vfs_cache.c — build_path and BUILDPATH_NO_FIRMLINK](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_cache.c#L700-L915)
- [XNU sys/attr.h — ATTR_CMNEXT_NOFIRMLINKPATH and FSOPT_ATTR_CMN_EXTENDED](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/attr.h)

The native C probe on macOS 26.7.2 (build 25G332, arm64) verified both `getattrlistbulk` and `getattrlistat` behavior. The `getattrlistat` query used `FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH | FSOPT_ATTR_CMN_EXTENDED`; the bulk enumerator used `FSOPT_ATTR_CMN_EXTENDED`. Both returned:

| Entry | `ATTR_CMNEXT_NOFIRMLINKPATH` |
|---|---|
| `/Users` | `/System/Volumes/Data/Users` |
| `/Applications` | `/System/Volumes/Data/Applications` |
| `/Library` | `/System/Volumes/Data/Library` |
| `/private` | `/System/Volumes/Data/private` |
| `/System` | `/System` |
| `/usr` | `/usr` |

The probe asserts these exact mapped and ordinary-directory controls. The ordinary paths remain unchanged while the three firmlink paths resolve to their firmlink-free locations. The older `SF_FIRMLINK` flag remains absent on this runner; the extended path attribute is the signal used by the adapter.

### Rust tests and exact-head validation

PR #103 head `0841e76e6a0e0765b4ca15e3b16be6360c103c73` passed:
- Rust Core Tests [run #45342237513](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342237513): Ubuntu, Windows and macOS.
- TypeScript CI [run #45342237538](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342237538): Node 20 and Node 22.
- Contract Validation [run #45342237350](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342237350).

The macOS run reported 118 passed, 0 failed, 1 ignored. New tests verify:
- Real `/Users`, `/Applications`, and `/Library` entries are rejected by preflight before target opening.
- Ordinary `/System` and `/usr` entries pass the same preflight.
- A workspace rooted under `/Users` remains usable.
- Malformed, truncated, missing-attribute, relative and unterminated path records fail closed.
- Six concurrent workers can perform repeated preflight checks against the same retained directory descriptor without shared directory-iteration state.

The sidecar advertises `macos_attr_cmnex_nofirmlinkpath` only when the extended attribute query works, and `macos_fcntl_getpath_nofirmlink` only when command 102 works. Under the CI Seatbelt profile that denies `system-fcntl`, the first capability remains available while the second is omitted. The adapter requires both and fails closed if either is unavailable.

### Scope and remaining review

The extended attribute query is a metadata/path query performed before the adapter opens the child descriptor; it does not acquire the target file descriptor or read target content. Kernel path resolution still evaluates the requested directory entry, so this is not a claim that the kernel performs no vnode/name-cache traversal.

Apple's WWDC19 filesystem session describes firmlinks as traversal points from a directory on the System volume to a directory on the Data volume, with one-to-one mappings that cannot cross a volume-group boundary; Apple also states that firmlinks are created by the installer. Apple Developer Forums guidance says end users cannot create firmlinks. A same-volume fixture is therefore not the right acceptance criterion. The hosted runner's `/usr/share/firmlinks` includes nested System/Data mappings below `/System/Library` (for example `Caches`, `Assets`, and `Speech`); the nested-preflight test now enumerates all OS-provided mappings beneath `/System/Library`, including deeper entries such as `/System/Library/CoreServices/CoreTypes.bundle/Contents/Library`, and requires rejection before `openat`. Supported macOS versions/filesystems, sandbox profiles, long-path limits and independent security review remain release gates. The path attribute supplements, and does not replace, handle-relative opens, post-open descriptor comparison, `f_fsid` checks, or metadata revalidation. Sources: [Apple WWDC19 session 710](https://developer.apple.com/videos/play/wwdc2019/710/) and [Apple Developer Forums filesystem lab notes](https://developer.apple.com/forums/thread/117521).


## Branch review follow-up — test/macos-nested-firmlink-preflight — 2026-12-09

Reviewed live branch head `db225ce9e29b73d92afd095b7b028d2fa45f29d8`, including the macOS adapter, nested-firmlink C probe, workflow and this document.

### Existing evidence
- Rust Core Tests [#45347343947](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45347343947) passed Ubuntu, Windows and macOS; Contract Validation [#45347343935](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45347343935) passed.
- The macOS 26.7.2 arm64 job compiled and ran the native C probe, enumerated seven nested entries from the OS firmlink map (including the deeper CoreTypes bundle mapping), passed `bulk_preflight_rejects_nested_system_data_firmlinks`, and passed nested APFS fixture setup/test/cleanup. These are exact runner observations, not general support guarantees.

### Current-head source findings
1. **UTF-8 filename bound is too small:** the Rust bulk parser passes 256 as the maximum name payload; the C nested probe caps at `NAME_MAX + 1` (256). XNU's public `getattrlist(2)` contract allows UTF-8 name payloads up to `NAME_MAX * 3 + 1` bytes (766 on Darwin). Valid multibyte names can therefore be rejected.
2. **Attribute-reference alignment is not enforced:** Rust `attr_reference_range` and the C nested probe check bounds/overlap but do not require the attrreference offset and payload start to be 4-byte aligned, as required by XNU's `getattrlist(2)` layout contract.
3. **Bulk buffer alignment is not guaranteed by the Rust type:** the kernel output buffer is `Vec<u8>`; the type only promises byte alignment, while the bulk ABI requires each record header to begin on an 8-byte boundary. Use explicitly aligned storage (as in the downstream parser branch's `Vec<u64>` buffer) and validate batch record starts/non-final lengths.
4. **Diagnostic returned-flags defect is inherited:** the C probe's `fgetattrlist` success path reads flags after checking length but without checking that the returned bitmap includes `ATTR_CMN_FLAGS`. This can print unrelated bytes as flags if the attribute is omitted.

### Downstream parser status
PR #107 contains the 766-byte name bound, 4-byte attrreference/payload alignment checks, aligned `Vec<u64>` buffer and batch record-boundary validation. Its follow-up code commit `ce5d417f9dc9a332b3dc911aaf8193366e71eb70` also permits an unpadded final record while preserving aligned starts and non-final record lengths. Exact-head CI for the new PR #107 code/docs head has not run; PR #107 remains diverged from this branch and the fix is not integrated here. PR #176 separately contains the tested shared returned-flags decoder, also not integrated into this branch.

### Branch disposition
- No PR is associated with this branch. Compare with `feat/macos-bulk-firmlink-preflight`: 25 ahead / 10 behind, diverged at `5b78582e99230302ee2936f87c60b5ff7a0d1988`. Compare with parser branch `test/macos-bulk-record-parser-hardening-v2`: 9 ahead / 20 behind, diverged at `fd586e2dacbd978fc95f5ea27f34e578013c3fbe`.
- Preserve the historical CI result, but do not call the current source fully reviewed/accepted. The source findings remain on this branch; parser fixes exist only in the downstream branch and have no exact-current-head CI yet. No rebase/merge/branch deletion performed.
- Issue #74's documented `SF_FIRMLINK` discrepancy and independent macOS-native security review remain unresolved. Keep workspace-read capability fail-closed.


## Nested firmlink probe parser hardening and macOS CI failure remediation — 2026-12-09

### Exact-head failure evidence
- Re-fetched PR #108 at head `eb86b09a0708b670f244e44f711ac9e758b81fdb`. Contract Validation run [#48286223622](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48286223622) passed. Rust Core Tests run [#48286223561](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48286223561) failed only on the macOS job; Ubuntu and Windows jobs passed.
- The macOS job reported 130 passed, 2 failed, 1 ignored. Failure 1: `bulk_entry_record_parser_accepts_unpadded_final_record` constructed `b"System\\0"` and `b"/X\\0"` (literal backslash plus zero) instead of NUL-terminated byte strings, so its parser expectation was invalid. Failure 2: `nofirmlink_path_record_parser_fails_closed_on_malformed_records` panicked while building a synthetic record because the aligned record allocation included trailing padding but the helper copied into the entire remaining slice rather than only the payload range.
- APFS fixture teardown completed successfully in that run; the failing job step was the core unit test command, not fixture cleanup.

### Corrective commits
- On dependency branch `test/macos-bulk-record-parser-hardening-v2`, commit `94210f3ac3b05c503bd97249d0f72e58750c4715` corrects the final-record fixture to use actual NUL bytes.
- On the same dependency branch, commit `2e1218a894d0749e7f1005b7d1725ab3b86d758e` changes the padded synthetic no-firmlink builder to copy exactly `path.len()` bytes, preserving zero-filled trailing alignment padding rather than treating it as payload.
- On `test/macos-nested-firmlink-preflight`, commit `542320452e73881201deba3eefa31934e4d705f3` adds a shared checked `attrreference` range validator to the nested C probe. It rejects misaligned reference fields, misaligned payload starts, overlap, undersized/oversized payloads and out-of-record ranges. The filename limit is now `NAME_MAX * 3 + 1` bytes (766 on Darwin), not `NAME_MAX + 1`.
- Commit `f9eb798ef21a5abc92fd06cd832d4de78e0a2dd5` adds synthetic C tests for the maximum UTF-8 filename payload, over-limit rejection, reference/payload alignment, overlap and bounds.
- Commit `13aed4e209ef4b8383d7753486b474ec6a0ed8fc` wires the synthetic tests into the macOS Rust Core Tests job with `clang -Wall -Wextra -Werror`.

### Current validation and disposition
- Re-fetched the changed files after writes. PR #107 dependency source blob is `8027195204eff130e66530c4889a2dd84f7a0c3a`; PR #108 C probe blob is `f59ff1b31ce9e0d484aa6b89c0816d5a12b2dce2`; new C test blob is `8d0c71f8d70343e4849b7283c7d68916dabbcda4`; PR #108 workflow blob is `e6dd30d65c319114805610998e2f1e5c02b76d77`.
- PR #107 current head after the two test-fixture corrections is `2e1218a894d0749e7f1005b7d1725ab3b86d758e`. PR #108 current head after the C probe, tests and workflow changes is `13aed4e209ef4b8383d7753486b474ec6a0ed8fc`.
- Exact-head workflow lookups immediately after the commits returned no runs for either new head. These corrections are committed but **not yet CI-validated**; no green result is claimed.
- PR #108 remains open/draft and non-mergeable. Compare against its current PR #107 base is diverged (10 commits ahead / 25 behind, merge base `fd586e2dacbd978fc95f5ea27f34e578013c3fbe`). The branch's previous direct-preflight evidence remains scoped; this does not prove an atomic no-open/no-read property. Issue #74 and independent macOS-native security review remain unresolved.

Disposition: the two observed macOS test failures have targeted source/test corrections committed, and the nested C parser's name-bound/alignment weaknesses have synthetic coverage. Wait for exact-head Rust Core Tests and Contract Validation; inspect the macOS job logs before marking the corrections validated. Keep PR #108 draft/open and do not merge or retarget the diverged dependency stack without a Git-enabled resolved-tree audit.


### Final-record fixture correction follow-up
- The initial NUL-literal correction exposed a second fixture issue: truncating four bytes from a padded record with only one byte of trailing padding also truncated the path payload. Corrected the synthetic final record to use an eight-byte `/Longer\0` path payload, so the padded record has four trailing padding bytes and the test removes padding only. Dependency branch commit: `6594a8ce7e0d049bc94cb36beeb9d66c7a8bd935`.
- This later correction is on the current PR #107 base branch; PR #108's recorded base SHA and merge ref may still be stale. The current PR #108 mergeability remains false and the branch is diverged. A Git-enabled resolved-tree reconciliation and a fresh PR event CI run are still required before claiming this final fixture passes.
