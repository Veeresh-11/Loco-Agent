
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


## Current-head review — PR #39 Linux FIFO nonblocking rejection test — 2026-12-06

Reviewed PR #39 at exact head 4e50bc372ba1c3ea27a525737da2712fe09e4118. The two-file diff adds libc as a dev-dependency and adds a Linux FIFO regression.

### Source review
- The production Linux adapter opens with rustix OFlags::RDONLY | CLOEXEC | NONBLOCK before inspecting descriptor metadata. It then rejects any non-regular target with InvalidFileType. This ordering prevents a read-only FIFO open from waiting for a writer before the file type is known.
- The test creates a FIFO with libc::mkfifo, opens the adapter rooted at the temporary directory, captures "pipe", and requires InvalidFileType. The FIFO has no writer, so successful completion is useful evidence that the current O_NONBLOCK path does not wait for a peer.
- The test is scoped inside the Linux-only adapter module, so the Unix mkfifo call is not compiled as a cross-platform test on Windows/macOS. The libc dev-dependency is declared for the crate's test build.
- Non-blocking test-harness limitation: if O_NONBLOCK is accidentally removed, this test can block indefinitely waiting for a FIFO writer; there is no explicit per-test timeout or subprocess guard. The current CI pass proves the present code completes, but a future regression could consume the whole job timeout rather than fail promptly. A bounded child-process test or explicit test harness timeout would improve regression behavior.
- No production defect was found in this PR's test/dependency change. The O_NONBLOCK production flag itself is inherited from parent PR #38 and remains the behavior under test.

### Validation and ancestry
- Exact-head Contract Validation #44248944561 and Rust Core Tests #44248944508 passed. Rust jobs for Ubuntu, macOS and Windows completed successfully. Ubuntu job #134614610718 reports fifo_target_is_rejected_without_blocking passed; suite result 87 passed, 0 failed, 0 ignored.
- PR #39 is one commit ahead / zero behind declared parent PR #38 head c5c851a902f9514c8505492fc60edc2afefba7a5; merge base equals declared base. PR #38 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped source/test review complete; no blocking defect found. Keep PR #39 draft/open pending independent review and full ancestry review. Record the missing explicit timeout as a non-blocking test-hardening follow-up. No privileged capability is enabled.
