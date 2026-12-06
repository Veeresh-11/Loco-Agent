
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


## Current-head review — PR #25 versioned workspace snapshot contract — 2026-12-06

Reviewed PR #25 at exact head b073397fc0438d5913a71682aeb466104333c22e. The two-file diff exports WorkspaceSnapshot and adds the versioned metadata DTO, contract validation, same_binding comparison and serialization/negative tests.

### Source review
- The DTO carries version, workspace ID, relative path, file kind, byte length, optional SHA-256 and optional opaque platform identity. Validation requires version 1, nonblank workspace ID, strict relative path form, RegularFile kind, lowercase 64-character SHA-256 and nonblank identity.
- same_binding compares version, workspace, path, file kind, byte length, digest and identity presence/value. Missing identity always fails comparison.
- Tests cover valid contract, unsupported version, traversal/ambiguous paths, non-regular kinds, digest requirements, workspace/path/content binding changes, missing/different identity and camelCase serialization.
- No blocking defect found in the DTO's stated metadata-only scope.
- **Fail-closed API caveat:** same_binding does not itself call validate_contract on either input. Two identical but invalid snapshots (for example, an unsupported version or malformed digest with a non-empty identity) can still compare as same_binding=true. Callers must validate both snapshots before using this as a security binding check, or the helper should be changed to return false for invalid inputs. The current comment documents missing-identity behavior but not this precondition.
- **Path-policy parity gap:** validate_contract checks empty/absolute/backslash/colon/NUL/empty/dot/dot-dot components, but does not reject control characters, trailing dot/space or Windows reserved device names. Descendant PR #31 hardens SnapshotCaptureRequest, but this contract validator remains less strict; ensure both layers share a compatible portable path policy before relying on serialized snapshots across platforms. Windows also reserves superscript COM¹/²/³ and LPT¹/²/³ aliases, including extension forms (Microsoft file-naming rules).
- The contract is metadata-only. It cannot prove a snapshot was securely acquired, that file_identity is authentic, or that the file remains current/unchanged.

### Validation and ancestry
- Exact-head Rust Core Tests #44245349405 and Contract Validation #44245349643 completed successfully.
- PR #25 is 5 commits ahead / 0 behind parent PR #24 head d160b4b414e3162ccd4dfe064b839028e409d661; merge base equals declared base. PR #24 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped DTO/contract review complete. Keep PR #25 draft/open pending explicit validation precondition for same_binding, portable path-policy parity between WorkspaceSnapshot and SnapshotCaptureRequest, independent security review and full ancestry review. No authorization or filesystem capability is provided by this contract.
