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

The tested System/Data firmlinks are real APFS firmlinks. A same-volume nested-firmlink fixture is not available on the hosted runner; supported macOS versions/filesystems, sandbox profiles, long-path limits and independent security review remain release gates. The path attribute supplements, and does not replace, handle-relative opens, post-open descriptor comparison, `f_fsid` checks, or metadata revalidation.


## Current-head parser-alignment correction and review — PR #103 (2026-12-05)

Reviewed PR #103 at exact head `c56bf8208fb8dad82171105fc8bed691c5a086c3`; scoped review #6201949032. During review, the Rust no-firmlink attribute-record parser was found not to enforce the alignment required for the attribute reference and payload. The parser now checks both offsets using `align_of::<libc::attrreference_t>()`, and a synthetic record with a one-byte-shifted payload is rejected. No blocking defect remains in this scoped adapter after that correction.

The adapter continues to use retained descriptor-relative no-follow opens, preflight `getattrlistat` no-firmlink path comparison, post-open `F_GETPATH_NOFIRMLINK` comparison, APFS device/`f_fsid` checks, root containment, hard-link/file-type checks, bounded reads and metadata revalidation. Native API availability is capability-probed; missing capabilities fail closed.

Exact-head Rust Core Tests [run #47502523908](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47502523908) passed Ubuntu, Windows and macOS (118 passed, 0 failed, 1 ignored; nested APFS fixture passed); Contract Validation [run #47502523927](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47502523927) passed; TypeScript CI [run #47502523888](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47502523888) passed Node 20/22.

The branch is 28 ahead / 0 behind its declared base and mergeable. Independent native security review, same-volume nested-firmlink coverage and issue #74 remain unresolved. Keep the PR draft/open and runtime write/patch/command capabilities disabled.



## Current-head review refresh — PR #103 macOS runtime capability and descriptor adapter (2026-12-05)

Reviewed PR #103 at exact head 1826835dc057c9331f7c9271459e54ce5e3923a0; review comment #6202191056. No blocking defect found in the scoped implementation. The adapter combines bounded F_GETPATH_NOFIRMLINK descriptor paths, pre-open extended no-firmlink entry-path comparison, descriptor-relative O_NOFOLLOW opens, post-open exact path equality, component-aware root containment, APFS/device/f_fsid checks, file type/hard-link checks, bounded reads and metadata revalidation. The parser validates aligned attrreference/payload offsets and rejects the one-byte-shifted malformed fixture. Runtime capabilities are descriptive only; the TypeScript client validates names and clears state on process shutdown/exit.

Exact-current-head Rust Core Tests #47502793013 passed Ubuntu/Windows/macOS; TypeScript CI #47502792957 passed Node 20/22; Contract Validation #47502793007 passed. The macOS job reported 118 passed, 0 failed, 1 ignored; the ignored nested APFS mount test was explicitly run and passed. The sandbox handshake omitted F_GETPATH capability while retaining the extended no-firmlink path capability.

The branch is 29 ahead / 0 behind its declared live base d30c70c5f485b2905aed78dd16bb593af3089d8b, mergeable=true. Same-volume nested-firmlink acceptance, issue #74 and independent native security approval remain unresolved. The APFS mount test is not a same-volume firmlink test. Keep draft/open; no runtime write/patch/command enablement.

## PR #103 macOS race-test CI correction — 2026-12-05

- Exact PR head `f812249af10bfe2ac2cfd4d3515757efe30736fc` had successful Contract Validation #47506827889 and TypeScript CI #47506827919, but Rust Core Tests #47506827921 failed only on the macOS job.
- The failing test was `intermediate_directory_swap_never_escapes_retained_workspace_root`. During a concurrent intermediate-path replacement, the pre-open no-firmlink query correctly returned `SnapshotPayloadError::FirmlinkBoundary` for the outside symlink. The test accepted `AcquisitionFailed` only and incorrectly classified this safe fail-closed denial as unexpected. The test's successful-capture assertion already rejects any bytes other than the inside sentinel.
- Commit `b0fb847bcce6653474db2f5275dd651b4a57104c` updates the test to accept both `AcquisitionFailed` and `FirmlinkBoundary` as fail-closed outcomes. It does not change production adapter behavior.
- Current code head is `b0fb847bcce6653474db2f5275dd651b4a57104c`; the one commit after reviewed head `1826835dc057c9331f7c9271459e54ce5e3923a0` is test-only. Exact-head Rust Core Tests rerun is pending; do not mark the matrix green until macOS passes.
- The failed run's macOS job still completed APFS fixture detach/cleanup successfully. Linux and Windows jobs passed; TypeScript CI and Contract Validation passed at `f812249...`.
- Same-volume nested-firmlink evidence, issue #74 and independent native security review remain outstanding. This test correction is not evidence of broader firmlink confinement or authorization.
## Corrected PR #103 exact-head CI completion — 2026-12-05

- The first Rust matrix attempt on `b0fb847bcce6653474db2f5275dd651b4a57104c` was cancelled on Windows before completion; it did not establish a full matrix result. Its macOS and Ubuntu jobs passed, and the macOS APFS fixture cleanup completed.
- The subsequent documentation-inclusive PR head `f0856ddc02f7841da13d372aa1f3341bf2b08112` triggered a complete fresh validation set:
  - Rust Core Tests #47529147584 — Ubuntu, Windows and macOS all passed.
  - TypeScript CI #47529147626 — Node 20/22 passed.
  - Contract Validation #47529147699 — passed.
- Inspected macOS job `145702...`: `intermediate_directory_swap_never_escapes_retained_workspace_root` passed after accepting both safe fail-closed outcomes; Rust unit tests reported 118 passed, 0 failed, 1 ignored. The sandbox capability check passed. The real nested APFS mount-boundary step passed, and APFS fixture detach/cleanup passed.
- This validates the corrected race-test expectation and unchanged adapter code at the tested source head. The later security-document update is documentation-only; do not claim a new workflow run on any subsequent docs-only SHA unless it appears.
- Remaining acceptance gates are unchanged: same-volume nested-firmlink evidence, issue #74, broader supported macOS/filesystem/version scope and independent native security review. This is not authorization to enable workspace writes, patches or commands.