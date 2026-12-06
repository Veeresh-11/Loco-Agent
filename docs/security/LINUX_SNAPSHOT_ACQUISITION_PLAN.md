# Linux Workspace Snapshot Acquisition Prototype Plan

Status: implementation plan only. This document does not claim secure acquisition exists.

## Scope
First concrete adapter will be Linux-only and fail closed on unsupported kernels/syscalls. Other platforms return explicit unsupported until separately reviewed implementations exist.

## Proposed mechanism
Use a workspace directory descriptor as trust anchor. Acquire files relative to that descriptor with Linux openat2 and strict resolution:
- RESOLVE_BENEATH: prohibit resolution escaping the supplied directory descriptor.
- RESOLVE_NO_SYMLINKS: reject symlink components.
- RESOLVE_NO_MAGICLINKS: reject proc-style magic links.
- Consider RESOLVE_NO_XDEV as an explicit policy choice; it rejects mount crossings (including bind mounts) and may break legitimate workspace layouts.

Open read-only and close-on-exec. Never fall back to path-based std::fs::File::open if openat2 is unavailable. Treat ENOSYS, unsupported flags, EAGAIN, and resolution failures as explicit errors; retries must be bounded.

## Post-open validation
1. Query metadata from the opened descriptor, not a separate path.
2. Require a regular file; reject directories, devices, sockets, FIFOs.
3. Enforce the 10 MiB hard ceiling and request limit.
4. Read at most limit + 1 to detect oversize/growth; fail if exceeded.
5. Derive identity from descriptor metadata (device/inode plus relevant fields); document that it is a snapshot identifier, not cryptographic identity.
6. Hash captured bytes and construct metadata using existing builder.
7. Validate metadata and bytes before returning.

## Threat-oriented test matrix
- Normal/empty file, exact cap, cap + 1.
- Absolute path, parent traversal, repeated separators, reserved names.
- Symlink at leaf/intermediate component; magic-link attempt.
- Directory, FIFO, socket, device where safely testable.
- Rename/unlink after open; replacement before open.
- Concurrent path swap stress test.
- Hard-link policy documented and tested.
- Kernel lacking openat2 or syscall blocked: fail closed.
- Mount-crossing behavior if NO_XDEV selected.
- Identity from opened descriptor; digest from captured bytes.

## Implementation gate
Pin the exact rustix version and API, review signatures, and compile/test on Linux before claiming implementation. API research indicates rustix exposes openat2, OpenHow, ResolveFlags, fstat, and descriptor-oriented I/O. Confirm against the chosen version.

## References
- rustix filesystem API: https://docs.rs/rustix/latest/rustix/fs/index.html
- ResolveFlags: https://docs.rs/rustix/latest/rustix/fs/struct.ResolveFlags.html
- Linux openat2 manual: https://man7.org/linux/man-pages/man2/openat2.2.html

## Caveats
- Lexical validation is defense-in-depth, not the boundary.
- No acquisition implementation is included here.
- Open-handle metadata does not make file contents immutable; digest describes captured bytes, and consistency guarantees need testing.
- Hard links are not path escapes but may expose content linked from elsewhere; define provenance policy if required.
- NO_XDEV is not mandatory until compatibility tradeoffs are assessed.


## Current-head design review and implementation reconciliation — 2026-12-06

Reviewed PR #33 at exact head fa98375916c77e4ac99dc71f65b38a4aac2e3e20. This is documentation-only; no acquisition implementation or CI workflow is changed here. The plan correctly states that secure acquisition is not implemented by this document and makes the Linux-only/fail-closed scope explicit.

### Design review result
- The directory descriptor as trust anchor and root-relative openat2 approach are appropriate design candidates. BENEATH, NO_SYMLINKS and NO_MAGICLINKS are distinct path-resolution controls; lexical request validation remains defense-in-depth only.
- The plan correctly separates descriptor metadata, regular-file/type and byte-limit checks, captured-byte digest, identity metadata and validation. It explicitly avoids claiming that open-handle metadata makes contents immutable.
- RESOLVE_NO_XDEV remains an unresolved policy decision. The implementation branch PR #34 does not set it; therefore nested mount/bind-mount isolation is not established. Decide compatibility policy and document supported workspace layouts before claiming mount containment.
- The threat-oriented matrix calls for FIFO, concurrent rename, hard-link, unsupported-kernel and mount-crossing cases. Descendant review confirms these are separate gates, not all delivered by the first adapter.

### Descendant implementation/review reconciliation
- PR #34 implemented the first Linux openat2 adapter, but its initial open omitted O_NONBLOCK; a FIFO could block before file-type validation. PR #38 added O_NONBLOCK and PR #39 added a no-writer FIFO regression. The FIFO test itself still lacks an explicit timeout/subprocess guard.
- PR #36 changed file_identity to use captured bytes length rather than pre-read metadata length.
- PR #37 added strict nlink==1 hard-link rejection; this can reject legitimate internal hard links and is a point-in-time check, not atomic provenance proof.
- PR #40 added before/after descriptor metadata comparison; it is explicitly best-effort, not an atomic snapshot guarantee.
- PR #41 tests the metadata predicate; its mutation test exercises a length change, not timestamp-only/same-length mutation.
- PRs #42/#43 add replacement stress tests. PR #43 requires at least one successful capture, but both share a start Barrier that does not prove a capture overlaps the writer's rename loop. Deterministic overlap coordination remains required.
- Later Windows/macOS adapter work is separate; this plan must not be generalized into cross-platform guarantees.

### Acceptance gates that remain open
1. Resolve RESOLVE_NO_XDEV/mount-crossing policy and add supported/unsupported filesystem tests.
2. Replace the rename stress shared-start-only synchronization with deterministic capture/writer overlap proof.
3. Preserve FIFO nonblocking behavior and add a bounded timeout strategy for its regression test.
4. Decide whether strict hard-link rejection is acceptable for legitimate internal workspace layouts; document the provenance limits.
5. Keep metadata checks explicitly best-effort and avoid claiming atomic content snapshots; define any stronger snapshot requirement separately.
6. Complete independent Linux/native security review, full branch ancestry reconciliation and exact-head CI for the final integrated stack.

### Disposition
The design document is source-reviewed and remains a plan, not implementation proof. Its major caveats are still relevant and are now linked to concrete descendant findings. Keep PR #33 draft/open pending explicit mount policy, deterministic race test coverage, independent review and parent-stack reconciliation. No privileged capability is enabled.
