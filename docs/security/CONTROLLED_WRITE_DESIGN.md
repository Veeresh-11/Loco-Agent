
## Platform research notes (initial, documentation-backed)

These notes are an initial evidence pass, not a finalized implementation decision. The research must be validated against the actual Rust crate/platform support matrix and filesystem behavior before implementation.


### Linux — candidate approach, not yet selected

- Linux `openat2()` offers path-resolution controls including `RESOLVE_BENEATH`, `RESOLVE_IN_ROOT`, `RESOLVE_NO_MAGICLINKS`, and `RESOLVE_NO_SYMLINKS`. These are designed for restricting untrusted path resolution; no single flag should be treated as the complete workspace boundary.
- `RESOLVE_NO_SYMLINKS` rejects symlink traversal across path components and implies `RESOLVE_NO_MAGICLINKS`; the implementation should still explicitly consider magic-link behavior and supported kernel versions.
- Directory-fd-relative operations should be considered to reduce dependence on ambient current-directory state.
- `rename()` replacement semantics are documented as atomic with respect to the destination name on Linux, but atomic namespace replacement is not equivalent to durable data or race-free authorization. Durability requires separate flush policy and filesystem consideration.
- Candidate Linux primitives: `openat2`, `O_NOFOLLOW`, `fstat` identity/type checks, and `renameat2` where its flags are appropriate. Kernel/filesystem support and safe fallback policy remain to be decided.

References:
- https://man7.org/linux/man-pages/man2/openat2.2.html
- https://man7.org/linux/man-pages/man2/rename.2.html

### Windows — candidate approach, not yet selected

- Windows reparse points include symbolic links and other filesystem redirection mechanisms; a safe path policy must inspect reparse-point attributes and handle behavior rather than just normalize strings.
- Microsoft documents `FILE_FLAG_OPEN_REPARSE_POINT` / `FILE_FLAG_OPEN_REPARSE_POINT` behavior through `CreateFile`, allowing the caller to open the reparse point itself rather than following normal processing. This is a building block, not a complete traversal defense.
- `ReplaceFile` is a candidate replacement primitive and Microsoft documents preservation of original-file attributes such as creation time, ACLs, and encryption attributes. The desired metadata policy must be explicit; blindly preserving metadata may also preserve unwanted properties.
- File identity, sharing modes, directory-handle traversal, and race behavior require additional research and dedicated Windows tests before a design decision.

References:
- https://learn.microsoft.com/windows/win32/fileio/reparse-point-operations
- https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew
- https://learn.microsoft.com/windows/win32/fileio/moving-and-replacing-files

### macOS — candidate approach, not yet selected

- Apple's Secure Coding guidance recommends exclusive temporary-file creation using `O_CREAT` and `O_EXCL`, followed by descriptor-based operations.
- The guidance also describes using `O_NOFOLLOW` when opening existing files and checking descriptor-based metadata such as ownership, type, and permissions.
- These references provide useful building blocks, but they do not establish a complete directory-relative, atomic replace, durability, or TOCTOU strategy for LOCO Agent. Those details require focused research and tests.

References:
- https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html
- https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/open.2.html

### Research status and guardrails

Linux has a stronger initial candidate set of path-resolution controls documented in the sources above. Windows and macOS references identify useful reparse/no-follow and exclusive-creation primitives but do not yet justify choosing an end-to-end write design. Do not claim identical guarantees across platforms. Next research should compare exact handle-relative traversal, file identity, atomic create/replace, flush/durability, filesystem support, and failure semantics before implementation.


## Current-head review — PR #34 initial Linux openat2 snapshot adapter — 2026-12-06

Reviewed PR #34 at exact head aed9b690a930168f70a2c9be9bc8ed3f71a524f6. The four-file diff adds rustix 1.1.6 with fs support, exports the Linux-only adapter, adds its implementation/tests, and adds acquisition/file-type errors.

### Source review
- Root construction canonicalizes the requested directory, opens it once, verifies the retained handle is a directory, and stores the File handle for subsequent captures. Captures use openat2 relative to that retained root descriptor rather than concatenating a path and reopening it.
- openat2 uses RDONLY | CLOEXEC and BENEATH | NO_SYMLINKS | NO_MAGICLINKS. Path/syscall errors are normalized to AcquisitionFailed; no path-based fallback exists. The opened descriptor is checked for regular-file type before reading.
- The request/global byte ceiling is enforced; metadata larger than the limit is rejected before read, and the read is bounded to limit+1 so growth beyond the limit is rejected. Captured bytes are passed to build_snapshot_contract, which derives byte_length and SHA-256 from those bytes and validates the resulting payload.
- The implementation is correctly Linux-gated and uses the pinned rustix API. No path-based fallback or privileged write behavior is introduced.

### Confirmed limitations / descendant fixes
- **FIFO open could block before file-type validation:** this head uses RDONLY | CLOEXEC without NONBLOCK. A FIFO with no writer may block inside openat2 before metadata.is_file() can reject it. Descendant PR #38 adds OFlags::NONBLOCK; PR #39 adds a no-writer FIFO regression. Treat that descendant fix as required before accepting this adapter chain.
- **Identity length could be stale under concurrent mutation:** this head formats file_identity with pre-read metadata.len(), while the contract byte_length/digest use bytes actually captured. Descendant PR #36 changes the identity to bytes.len().
- **Concurrent mutation is not detected:** this head has no post-read metadata comparison. Descendant PR #40 adds a best-effort before/after descriptor metadata comparison, but it remains non-atomic. The captured-byte digest validates the bytes actually read, not that they represent an atomic point-in-time file snapshot.
- **Mount/bind-mount crossing is not prevented by the flags in this head:** BENEATH/NO_SYMLINKS/NO_MAGICLINKS do not by themselves establish a no-cross-mount boundary. This branch does not set RESOLVE_NO_XDEV. Do not claim nested mount/bind-mount isolation from this implementation; retain the mounted-folder policy and platform-specific tests as a separate acceptance gate.
- File identity is metadata-based (device/inode/length), not a cryptographic identity or provenance proof. Hard-link rejection is added in descendant PR #37 and still has explicit policy/race limits.
- No blocking defect was found in the core root-relative path construction and bounded regular-file acquisition, but the FIFO issue above is a concrete blocker in this branch's own code.

### Validation and ancestry
- Exact-head Contract Validation #44247982601 and Rust Core Tests #44247982493 completed successfully. This validates compilation/tests on the configured matrix, not the missing FIFO/mount/concurrent-mutation guarantees.
- PR #34 is one commit ahead / zero behind parent PR #33 head fa98375916c77e4ac99dc71f65b38a4aac2e3e20; merge base equals declared base. PR #33 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent Linux/native security review remains pending.

### Disposition
Scoped source review complete with a concrete FIFO blocking defect on this historical branch, remediated by descendant PR #38 and regression-tested in #39. Keep PR #34 draft/open and do not accept it standalone. The whole adapter chain remains subject to the stale-identity, best-effort mutation, mount-boundary and independent-review gates. No privileged operation is enabled.
