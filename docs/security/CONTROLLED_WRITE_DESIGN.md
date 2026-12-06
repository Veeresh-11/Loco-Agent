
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


## Current-head review — PR #38 Linux nonblocking snapshot open — 2026-12-06

Reviewed PR #38 at exact head c5c851a902f9514c8505492fc60edc2afefba7a5. Its one-line production diff adds OFlags::NONBLOCK to the existing openat2 flags: RDONLY | CLOEXEC | NONBLOCK. The BENEATH, NO_SYMLINKS and NO_MAGICLINKS resolution constraints are unchanged.

### Source review
- O_NONBLOCK is applied at the open operation, before descriptor metadata inspection. This is the required ordering for a FIFO: a read-only FIFO open with no writer must not block before the adapter can identify and reject the non-regular file.
- Ordinary regular-file reads are unaffected by O_NONBLOCK on Linux regular files.
- The adapter continues to inspect the opened descriptor with metadata and reject non-regular files before reading. Existing root-relative openat2 constraints and hard-link policy are unchanged.
- Scope limit: O_NONBLOCK is not a universal guarantee that every special device or filesystem object has a nonblocking open implementation; device-specific behavior can vary. The supported claim should remain focused on FIFO/nonblocking semantics verified by the descendant PR #39 regression, not all special files.
- No blocking defect found in this one-line change. The exact-head tests validate compilation and existing behavior; the explicit no-writer FIFO regression is added in descendant PR #39.

### Validation and ancestry
- Exact-head Contract Validation #44248883329 and Rust Core Tests #44248883301 completed successfully. The Rust matrix jobs for Ubuntu, macOS and Windows passed; the Linux adapter is target-gated.
- PR #38 is one commit ahead / zero behind declared parent PR #37 head 4ff60bd3c0b4691aa8d3df27a5ff928819875045; merge base equals declared base. PR #37 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped source review complete; no blocking defect found. Keep PR #38 draft/open pending independent review and full ancestry review. Retain the narrow FIFO claim and do not generalize O_NONBLOCK into a universal special-device guarantee. No privileged operation is enabled.
