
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


## Current-head review — PR #40 Linux snapshot mutation detection — 2026-12-06

Reviewed PR #40 at exact head 450f2968af7294a8d8f2e8a92cd2779aede630db. The two-commit unique change modifies only core/loco-core/src/linux_snapshot_adapter.rs: retain the opened File after the bounded read and compare descriptor metadata before/after.

### Source review
- The adapter opens the target relative to the retained workspace root with openat2 and BENEATH | NO_SYMLINKS | NO_MAGICLINKS, requires a regular file, rejects link count other than one, enforces the minimum of request/global byte limits, and reads at most limit+1 bytes.
- After the bounded read it obtains metadata again from the same open file descriptor and fails closed if device, inode, length, link count, mtime seconds/nanoseconds or ctime seconds/nanoseconds differ.
- The change borrows the File mutably for take/read_to_end so the descriptor remains available for the post-read metadata query. This is a correct ownership/lifetime adjustment; no blocking defect was found in the scoped change.
- The implementation explicitly treats metadata comparison as best-effort and the captured-byte digest as authoritative. It does not provide an atomic snapshot: a same-length in-place mutation or metadata changes hidden by filesystem timestamp granularity/behavior may not be detected. Do not promote this predicate into a security proof of immutable content.
- Existing size/type/symlink/hard-link checks remain in place. No fallback path or write capability is added.

### Validation and ancestry
- Exact-head Contract Validation #44249187613 and Rust Core Tests #44249187547 completed successfully; Rust jobs for Ubuntu, macOS and Windows passed. The change is Linux-specific, and the test matrix still validates crate compilation/tests on all three OS runners.
- PR #40 is 2 commits ahead / 0 behind its declared parent PR #39 head 4e50bc372ba1c3ea27a525737da2712fe09e4118; merge base equals declared base. PR #39 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; no independent security approval is present.

### Disposition
Scoped production-source review complete; no blocking defect found. Keep PR #40 draft/open pending independent security review and full ancestry review. Preserve the explicit best-effort/non-atomic limitation. The later PR #41 adds unit tests for the metadata predicate; PRs #42/#43 add stress tests but their deterministic overlap proof remains outstanding. No privileged operation is enabled.
