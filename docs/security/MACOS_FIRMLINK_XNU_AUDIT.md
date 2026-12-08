# macOS firmlink XNU resolution and security-boundary audit

**Status:** source and native audit; a narrow System/Data APFS firmlink boundary is evidenced on macOS 26.7.2, but production acceptance remains pending the supported-platform matrix and independent review.

**Scope:** public XNU/VFS behavior relevant to `getattrlistbulk`, `ATTR_CMN_FLAGS`, `ATTR_CMNEXT_NOFIRMLINKPATH`, path reconstruction, and the adapter's separate preflight/open sequence. This is not an audit of private APFS implementation code or a guarantee for every macOS release.

## Executive finding

The public sources establish three useful facts:

1. Apple's `getattrlistbulk(2)` manual says a firmlink directory entry should report `SF_FIRMLINK` in `ATTR_CMN_FLAGS`, and that the returned attributes describe the firmlink rather than its target.
2. XNU's VFS attribute tables define `ATTR_CMNEXT_NOFIRMLINKPATH` as an extended common attribute whose payload is an `attrreference`. Its table entry has no corresponding `vnode_attr` bit; the source comments explain that zero-bit attributes are synthesized at the VFS layer rather than expected from the filesystem's vnode-attribute response.
3. XNU path reconstruction has an explicit `BUILDPATH_NO_FIRMLINK` mode. Without that mode, `build_path_with_parent` can substitute a firmlink source vnode when the starting vnode is a firmlink target; with the mode, those substitutions are skipped.

These facts explain why a no-firmlink path can differ from the ordinary namespace path. They do **not** explain why hosted macOS 26.7.2 returns `SF_NOUNLINK` rather than the documented `SF_FIRMLINK`, nor do they establish that a userland metadata query and a later `openat` form one atomic authorization operation. The public source does not expose the APFS implementation needed to reconcile the observed flag discrepancy.

## Source findings

### 1. Bulk directory-entry contract

The XNU `getattrlistbulk(2)` manual states that the call returns attributes for directory entries, that symbolic-link metadata describes the link itself rather than its target, and specifically that a firmlink entry should have `SF_FIRMLINK` in `ATTR_CMN_FLAGS`. It further says the bulk attributes are those of the firmlink, not the firmlink target.

The same manual defines the record framing: each record begins with a 32-bit length; `ATTR_CMN_RETURNED_ATTRS` is required and identifies which attributes were actually returned; `ATTR_CMN_ERROR`, when requested and returned, follows the returned-attributes set. The per-entry error field is therefore conditional, not an unconditional word in every record.

Source: [XNU getattrlistbulk(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2).

### 2. Extended no-firmlink path attribute

XNU's `sys/attr.h` defines `ATTR_CMNEXT_NOFIRMLINKPATH` in the extended common-attribute bitset. Extended common attributes are carried in the `forkattr` field when `FSOPT_ATTR_CMN_EXTENDED` is supplied. The header also defines `attrreference_t` as a signed 32-bit data offset plus a 32-bit length.

In `vfs_attrlist.c`, the `ATTR_CMNEXT_NOFIRMLINKPATH` table entry has an `attrreference` payload, a zero `vnode_attr` bit mask, and a read-attributes authorization action. The surrounding source comment says a zero bit means VFS synthesizes the attribute rather than expecting the underlying filesystem to provide it in the ordinary vnode-attribute response. This is evidence about the VFS attribute contract, not proof that the returned string is an immutable identity or authorization token.

Sources:
- [XNU sys/attr.h](https://github.com/apple/darwin-xnu/blob/main/bsd/sys/attr.h)
- [XNU vfs_attrlist.c](https://github.com/apple/darwin-xnu/blob/main/bsd/vfs/vfs_attrlist.c)

### 3. Firmlink-aware path reconstruction

XNU's `vfs_cache.c` documents `build_path_with_parent` as reconstructing a path from a vnode. Under `CONFIG_FIRMLINKS`, the implementation checks whether the vnode is a firmlink target and, unless `BUILDPATH_NO_FIRMLINK` is set, switches to the associated firmlink source vnode. The same conditional substitution is repeated while walking the parent/mount chain. With `BUILDPATH_NO_FIRMLINK`, these source-vnode substitutions are skipped.

The function also documents that the name-cache lock stabilizes the vnode parent and mount-covered chains while path reconstruction is in progress. That lock is internal to this kernel operation; it is not held across the caller's later userland `openat`, read, or descriptor validation.

The source demonstrates a kernel path-building mode that preserves the target-side path representation. It does not, by itself, prove that the entire lookup was free of firmlink traversal, that the path is stable after the syscall returns, or that a later name-based open refers to the same vnode.

Source: [XNU vfs_cache.c](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_cache.c).

### 4. Lookup and no-follow semantics

Firmlinks are transparent namespace traversal points, not symbolic links. The `FSOPT_NOFOLLOW_ANY` documentation concerns symbolic links; it must not be treated as a general firmlink-denial flag. The public `getattrlistat(2)` contract does not provide an atomic "inspect this directory entry without firmlink resolution, then open that same entry" operation.

Source: [XNU getattrlist(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlist.2).

### 5. Platform design and fixture constraints

Apple's WWDC19 filesystem session describes the Catalina-era system firmlink model as one-to-one traversal points from the System volume to the Data volume that cannot cross a volume-group boundary, with the installer creating the system mappings. The 2019 Filesystems lab answer says end users could not create those system firmlinks at that time, while explicitly noting that synthetic firmlinks were planned. Treat both sources as historical design context, not a complete statement about every current macOS root-level synthetic entity.

Do not conflate a root-level synthetic entry configured through `/etc/synthetic.conf` with a native System-to-Data firmlink. The `synthetic.conf(5)` interface describes synthetic symbolic links and empty directories at `/`; those entries can be user-controlled, but that fact does not establish that they carry the kernel's `SF_FIRMLINK` flag or reproduce the native firmlink lookup semantics. Conversely, Apple's current `FileFlags.firmlink` documentation identifies the corresponding C constant as `SF_FIRMLINK` and states that the flag may only be changed by the superuser. A synthetic.conf entry, ordinary symlink, mount point, or user-created APFS object must therefore not be accepted as a substitute for an OS-provided native firmlink test fixture.

Sources:
- [Apple WWDC19 session 710](https://developer.apple.com/videos/play/wwdc2019/710/)
- [Apple Developer Forums Filesystems lab Q&A](https://developer.apple.com/forums/thread/117521)
- [Apple Developer Documentation — FileFlags.firmlink](https://developer.apple.com/documentation/system/fileflags/firmlink)
- [synthetic.conf(5) manual](https://keith.github.io/xcode-man-pages/synthetic.conf.5.html)

## Reconciliation with native observations

Issue #74 and PR #106 record macOS 26.7.2 (build 25G332, arm64) observations from the hosted runner. For mapped entries, `ATTR_CMN_FLAGS` did not include the documented `SF_FIRMLINK` bit. The same bulk records contained no-firmlink paths under `/System/Volumes/Data` for `Users`, `Applications`, `Library`, and `private`; ordinary controls `System` and `usr` retained their namespace paths.

The returned-attribute mask and raw record bytes were captured, and PR #107 corrected the parser to handle `ATTR_CMN_ERROR` only when that bit is present. That ABI correction removes a record-offset ambiguity, but it does not reconcile the native flag mismatch.

The public VFS code helps explain the shape and purpose of a no-firmlink path. It does not show the private APFS code path that vends the observed `ATTR_CMN_FLAGS` value. No authoritative Apple statement found in this audit says that `SF_NOUNLINK` or `sunlnk` is an alias for `SF_FIRMLINK`; the implementation must not infer that equivalence.

### 6. `O_RESOLVE_BENEATH` does not reject firmlinks

PR #110 tested `openat(parent_fd, child_name, O_RESOLVE_BENEATH)` against the real mappings installed on macOS 26.7.2 (build 25G332, arm64). The control `openat(root_fd, "..", ...)` failed with `ENOTCAPABLE`, confirming the flag was active. Ordinary `/System` and `/usr` controls opened. All four root mappings (`/Users`, `/Applications`, `/Library`, `/private`) and all seven nested `/System/Library` mappings also opened successfully; each opened descriptor's `F_GETPATH_NOFIRMLINK` result pointed under `/System/Volumes/Data`.

This is decisive empirical evidence that `O_RESOLVE_BENEATH` is not a firmlink-denial primitive on the tested OS. It enforces the documented lexical/namespace beneath rule but accepts these firmlink transitions. Do not add it as an authorization substitute.

The same exact run recorded the System and Data volume identities:
- `/System`: `f_fsid=(16777232,26)`, `st_dev=16777229`
- `/System/Volumes/Data`: `f_fsid=(16777229,26)`, `st_dev=16777229`

Thus `st_dev` is not discriminating on this runner, but descriptor-derived `f_fsid` is. The adapter compares `f_fsid` from every opened intermediate directory and final file to the retained root's `f_fsid` **before reading content**. Consequently, the bulk no-firmlink path is an early-denial observation, not the authorization authority: if an entry changes between preflight and `openat`, the actual opened vnode is still checked by its descriptor-associated filesystem identity before any bytes are acquired.

PR #110 adds `opened_system_data_firmlinks_are_rejected_by_handle_volume_identity`, which deliberately bypasses preflight, opens the OS-provided firmlink entries relative to their parent descriptors, and asserts the parent handle has the System `f_fsid` while the opened target has the Data `f_fsid`. This regression passed at exact head `7a86ae80a2b0147fc4c058792abd44c5751219b3`: Rust Core Tests [#45350706796](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45350706796) passed on Ubuntu, Windows, and macOS; Contract Validation [#45350706807](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45350706807) passed. macOS reported 130 passed, 0 failed, 1 ignored.

## Security boundary and acceptance decision

### What the current adapter evidence supports

- A bounded `getattrlistbulk` scan can collect kernel-returned metadata/path observations for directory entries before the application calls `openat`.
- A fresh directory file description per scan avoids sharing the bulk-enumeration offset between concurrent captures.
- `O_NOFOLLOW` rejects symbolic-link final-component substitution; it does not independently reject firmlinks.
- Post-open descriptor-path checks and filesystem identity checks provide independent evidence about the object actually opened.
- The opened-handle `f_fsid` comparison is the authoritative System/Data boundary: the adapter checks every opened intermediate directory and final file against the retained root before reading. The hosted runner confirms System and Data have distinct `f_fsid` values even though `st_dev` is equal.

### What is not established

- The no-firmlink path string is not an atomic capability, vnode handle, or proof that a subsequent name-based open addresses the exact entry observed.
- The VFS name-cache lock used during path reconstruction does not span the userland preflight-to-open interval.
- `SF_NOUNLINK`, `sunlnk`, path differences, and `/usr/share/firmlinks` membership are diagnostic evidence only; none may be promoted to an authorization signal.
- The tested `f_fsid` boundary does not prove confinement for every volume-group layout, supported macOS version, filesystem, sandbox profile, or future APFS behavior.
- Public XNU sources do not explain the hosted runner's missing `SF_FIRMLINK` bit because the relevant APFS implementation is not available in this source audit.
- The nested System/Data regression improves coverage of OS-provided mappings, but it does not prove atomicity against an adversarial concurrent namespace change or establish a same-volume firmlink case.

### Decision

The current design has a **narrow, test-backed System/Data APFS firmlink boundary** on macOS 26.7.2: the no-firmlink path observation rejects known mappings early, and the descriptor-derived `f_fsid` comparison rejects the actual opened Data-volume object before reading if preflight is bypassed or races. The authorization decision does not depend on `SF_FIRMLINK`, `SF_NOUNLINK`, `sunlnk`, or `O_RESOLVE_BENEATH`. The latter was experimentally shown to permit real firmlink traversal.

This is not yet a general production guarantee. Keep fail-closed behavior whenever any required metadata, descriptor, filesystem-identity, containment, or revalidation check is unavailable or inconsistent. Do not generalize beyond the tested System/Data APFS model.

Issue #74 remains open for supported-platform/version bounds and independent review. PRs #104, #106, #107, #108, #109, and #110 remain draft until:
1. the supported macOS/filesystem/version matrix and precise threat/race model are explicitly bounded;
2. the new opened-handle firmlink identity regression passes at exact head;
3. the complete dependency stack receives independent security review; and
4. exact-head validation passes for the reviewed stack.

The observed `SF_FIRMLINK` discrepancy is documented but is no longer a prerequisite for the adapter's authorization decision because the adapter uses descriptor-derived `f_fsid` as the boundary check. No PR in this stack should be merged solely because CI is green.


## Exact-current-head PR #110 review refresh — opened-handle firmlink identity and beneath probe — 2026-12-08

Re-fetched PR #110 / branch `test/macos-openat-resolve-beneath-firmlink` at head `9786b155d7716fdf9699fd86fc593f4b90307d2e`, six changed files, draft/open. The current declared base is `903f736a9f60b7cfef411b3c3d1a36b136e249e7`; live parent `docs/macos-firmlink-xnu-security-audit` is `eac0b15c7aec023f4240aaed18ca2f1ea194019a`. Comparison with the live parent is **20 ahead /1 behind**, diverged at the declared base; GitHub reports mergeable=true. Treat the ancestry divergence as a resolved-tree review gate despite the mergeability flag.

### Scoped source and probe review

- Production `capture()` performs `preflight_entry_path` as an early denial, then opens each intermediate directory and checks descriptor-derived no-firmlink path, root containment, `st_dev`, and descriptor-derived `f_fsid` against the retained root before continuing. The final file descriptor receives the corresponding path, containment, device and `f_fsid` checks before any content read.
- The new native regression deliberately bypasses the bulk preflight, opens OS-provided root and nested System/Data firmlinks relative to retained parent descriptors, asserts the parent `f_fsid` equals System and the opened target `f_fsid` equals Data, and asserts the runner's System/Data `st_dev` equality. This validates the descriptor identity distinction on the tested host.
- The `O_RESOLVE_BENEATH` diagnostic establishes its lexical `..` control and an unflagged baseline for each exact mapping. Ordinary controls must open; mapped-entry denial is only attributed to the flag when the errno matches the per-runner control; successful opens must yield `F_GETPATH_NOFIRMLINK` paths. The recorded macOS 26.7.2 result shows the flag blocks lexical `..` escape but still opens root and nested firmlink mappings. It is not a firmlink authorization control.
- Exact-head Rust Core Tests #45999849332 and Contract Validation #45999849329 passed on `9786b15...`. Existing PR review comment #7454099441 records the source review. Formal review submissions and inline threads are empty; independent macOS/native approval is absent.
- Support-matrix scope is explicitly narrow: macOS 26.7.2 arm64 System/Data APFS is the empirically tested configuration; other versions, architectures, volume layouts and filesystems remain unverified/unsupported until tested.

### Inherited security boundary

The `f_fsid` check addresses the tested System-to-Data volume transition and runs on the actual opened descriptor before file content is read. It does **not** solve F-10: same-volume rename-out of an already-open intermediate directory can preserve the same filesystem identity. Descriptor path/containment checks can detect a move observed before their check, but they do not establish an atomic ancestry lock against a concurrent rename after the check. Keep security-sensitive workspace capture blocked until the same-volume rename-out race is addressed with a race-resistant primitive or explicitly excluded from the capability claim.

**Disposition:** scoped source/probe review complete with no new blocking defect in this PR's tested System/Data firmlink delta. Keep PR #110 draft/open pending live-parent ancestry reconciliation, supported-platform matrix, F-10 resolution or a narrowed capability guarantee, and independent native security review. Do not treat GitHub mergeable=true or green CI as approval.
