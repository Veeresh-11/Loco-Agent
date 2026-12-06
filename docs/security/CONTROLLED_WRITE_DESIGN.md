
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


## Current-head review — PR #37 Linux hard-link provenance rejection — 2026-12-06

Reviewed PR #37 at exact head 4ff60bd3c0b4691aa8d3df27a5ff928819875045. The two-file unique diff adds HardLinkNotAllowed to SnapshotPayloadError, rejects opened regular files when descriptor metadata reports nlink != 1, and adds an outside-created/in-workspace-hard-link regression.

### Source review
- The adapter obtains metadata from the opened descriptor, rejects non-regular files first, then checks nlink before reading. A regular inode with multiple directory links is rejected as HardLinkNotAllowed.
- The regression creates an outside file, creates a hard link to it inside the workspace, opens the workspace adapter and requires the dedicated error. This exercises the intended external-alias case rather than relying on path-string checks.
- The strict policy can reject legitimate internal hard links as well as external aliases. This is an intentional compatibility tradeoff documented by the PR; it should remain an explicit filesystem policy decision, not an implicit universal requirement.
- The check is a point-in-time metadata observation, not an atomic provenance proof against a concurrent hard-link creation after the check. Descendant PR #40 adds a post-read metadata comparison (including nlink) but that remains best-effort and non-atomic. Do not describe nlink==1 as proof that no external alias can ever exist during the full capture.
- No blocking defect found in the scoped change. No write or privileged capability is added.

### Validation and ancestry
- Exact-head Contract Validation #44248731131 and Rust Core Tests #44248731102 completed successfully. Ubuntu/macOS/Windows jobs passed; the hard-link regression is Linux-targeted.
- PR #37 is one commit ahead / zero behind parent PR #36 head 3394e0d515a109f3c920052a4f416b37e9ca410d; merge base equals declared base. PR #36 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped source/test review complete; no blocking defect found. Keep PR #37 draft/open pending explicit acceptance of the strict hard-link compatibility policy, independent review and full ancestry review. Preserve the race limitation: link-count checks are not atomic inode-provenance proof. No privileged operation is enabled.
