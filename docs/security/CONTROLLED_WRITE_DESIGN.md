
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


## Current-head review — PR #28 snapshot contract builder — 2026-12-06

Reviewed PR #28 at exact head 81a1593dff46d143948efe98da2ca59f2007b6f1. The one-file diff adds build_snapshot_contract and its positive/negative tests.

### Source review
- The builder rejects payloads over the 10 MiB hard ceiling, computes SHA-256 from the supplied byte slice, derives byte_length from bytes.len(), sets the regular-file contract fields, and runs WorkspaceSnapshot::validate_contract before returning.
- It requires workspace_id, relative_path and file_identity as caller-supplied inputs; contract validation rejects invalid workspace/path/empty identity. The tests cover consistent construction, empty identity and invalid path.
- No blocking defect found in the scoped builder.
- Security boundary is explicit: this function does not acquire bytes, bind a file descriptor, establish that file_identity is authentic or adapter-derived, prevent concurrent mutation, or authorize access. The caller-supplied identity is only as trustworthy as the adapter that supplies it. Later PRs introduce CapturedWorkspaceSnapshot validation and concrete platform adapters.
- The builder's digest and length identify the byte slice provided to it; they do not prove that the slice is an atomic or immutable view of a filesystem object.

### Validation and ancestry
- Exact-head Contract Validation #44246037787 and Rust Core Tests #44246037902 completed successfully.
- PR #28 is one commit ahead / zero behind parent PR #27 head 2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6; merge base equals declared base. PR #27 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped builder review complete; no blocking defect found. Keep PR #28 draft/open pending independent review and full ancestry review. Preserve caller-supplied identity and non-atomic acquisition limitations. No privileged capability is added.


## PR #28 exact-live-head revalidation — 2026-12-06

Re-fetched PR #28 and reviewed the live branch at `fcb4847e4046f2dd0503d00e7516220b0d2c807a`. The source change remains the previously reviewed `build_snapshot_contract` helper and its tests; the latest commit only refreshes this review record.

Exact-current-head Contract Validation [#47622623935](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622623935) and Rust Core Tests [#47622623930](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622623930) both completed successfully on `fcb4847...`.

Compare against PR #28's declared base SHA `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6`: 2 ahead / 0 behind with a clean common base. GitHub PR metadata currently reports `mergeable=false`; preserve that reported status. PR #28 remains draft/open with no independent review submission.

The source conclusion is unchanged: the helper enforces the 10 MiB byte ceiling, derives length and SHA-256 from the supplied bytes, fixes file kind to regular file, and validates the resulting contract. The supplied workspace ID, relative path and file identity remain caller-provided values; this helper does not prove their provenance, bind an OS handle, acquire bytes atomically or authorize filesystem access. No blocking defect was found in this scoped helper. No production capability is added.
