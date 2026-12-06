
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


## Current-head review — PR #43 snapshot replacement stress success assertion — 2026-12-06

Reviewed PR #43 at exact head 8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca. Its one-file diff adds a successful_captures counter and requires at least one successful capture after the 100-iteration capture loop.

### Result and finding
- The added assertion closes one narrow hole in parent PR #42: the stress test can no longer pass if every capture attempt fails under contention.
- Remaining test-coverage gap: the shared Barrier only releases the writer and reader at approximately the same start point. It does not prove the capture loop executes while the writer is still replacing the target. The writer can complete all 100 write/rename iterations before the reader is scheduled; the reader can then capture the final stable file, increment successful_captures and satisfy the new assertion. Therefore the test still does not establish that a successful capture occurred during active replacement.
- This is a test-oracle gap, not evidence of a production snapshot defect. The payload assertions still reject bytes other than the two complete known payloads, verify byte_length, and call validate_snapshot_payload for each successful capture.
- Recommended correction: introduce deterministic phase coordination (ideally a test-only capture seam around descriptor acquisition/read) so the test can prove the writer is actively replacing the path while a capture is in flight, then assert at least one successful capture in that overlap window. A longer loop, sleep or shared-start barrier alone is not sufficient proof.

### Exact-head validation and ancestry
- Exact PR head 8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca has Contract Validation #44249713422 and Rust Core Tests #44249713472 completed successfully. The Linux job #134617113898 reports the stress test passed; macOS and Windows matrix jobs also passed. Green CI proves the test passes, not that its synchronization guarantees actual overlap.
- PR #43 is one commit ahead / zero behind its declared parent PR #42 head 12354f7e0cbc2a941f93fe3987f9276625b6712d; merge base equals declared base. Parent PR #42 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports PR #43 mergeable=true, but this does not close the test-coverage finding or constitute independent security approval.

### Disposition
Keep PR #43 open/draft pending deterministic overlap proof and independent review. Do not treat successful_captures > 0 as proof of capture-during-replacement. No production adapter behavior changed and no privileged capability is enabled.
