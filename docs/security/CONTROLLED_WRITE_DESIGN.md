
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


## Current-head review — PR #32 validated snapshot request adapter interface — 2026-12-06

Reviewed PR #32 at exact head 35c56b8b3104dad6a7cb8f5e1ebe22f08603f826. The one-file diff changes WorkspaceSnapshotAdapter::capture from separate relative_path/max_bytes arguments to a borrowed SnapshotCaptureRequest.

### Source review
- SnapshotCaptureRequest keeps its path and max_bytes fields private and is constructed through the validated constructor. The adapter trait now receives the same validated request object rather than unconstrained raw arguments, reducing accidental bypass of lexical request checks.
- The request constructor rejects empty/absolute/traversal/ambiguous separators, backslashes, colons, NUL, control characters, trailing dot/space components and Windows reserved device-name stems; max_bytes must be nonzero and at most the global 10 MiB cap.
- No production filesystem acquisition or root binding is introduced by this interface change. SnapshotCaptureRequest is a validated lexical request, not a workspace capability, authorization token, descriptor or proof of containment.
- No blocking defect found in the narrow trait signature change. The implementation must still independently enforce root-relative handle-based acquisition and filesystem policy.

### Validation and ancestry
- Exact-head Contract Validation #44246960281 and Rust Core Tests #44246959513 completed successfully.
- PR #32 is one commit ahead / zero behind declared parent PR #31 head 7bbfb77e4068038eade910115db67621704d65ef; merge base equals base. PR #31 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped interface review complete; no blocking defect found. Keep PR #32 draft/open pending independent review and full ancestry review. Preserve the distinction between lexical validation and filesystem confinement. No privileged capability is introduced.



## PR #32 current-live-head review — validated capture request trait boundary — 2026-12-07

- Re-fetched PR #32 at current branch head `8d474c910eae2227b6c0003aa32e1a177fd90a4e`; the source commit is `35c56b8b3104dad6a7cb8f5e1ebe22f08603f826`, with one documentation-only commit after it.
- Reviewed the unique source delta: `WorkspaceSnapshotAdapter::capture` now accepts `&SnapshotCaptureRequest` instead of separate `&str` path and `usize` byte-limit parameters. The request fields remain private and construction enforces lexical relative-path and 1..=10 MiB request-limit rules.
- This narrows the trait boundary so adapter implementations receive a request that has passed lexical validation. It does not establish filesystem containment, root-handle binding, trusted file identity, race resistance, authorization or a workspace capability. Those remain responsibilities of concrete adapters and higher-level policy.
- **Scoped result:** no blocking defect found in the trait signature change. Existing concrete adapters must continue to validate/acquire relative to retained root handles and enforce the global limit independently.
- Exact current-head Contract Validation [#47622200519](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622200519) and Rust Core Tests [#47622200487](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622200487) passed on `8d474c...`.
- Declared PR #32 base `7bbfb77e4068038eade910115db67621704d65ef`: 2 ahead / 0 behind, clean base. The live PR #31 head is `2c44f51dbd8e4e5f1db8552c4e3ff79d6ec9da28`; comparing PR #32 current head to that parent gives 2 ahead / 2 behind, diverged at `7bbfb77...`. GitHub reports PR #32 open/draft and mergeable=false.
- No formal review submissions or inline threads exist. Keep PR #32 draft/open pending safe ancestry reconciliation with PR #31 and independent security review. No privileged capability is introduced.
