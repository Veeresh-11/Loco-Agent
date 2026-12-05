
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


## PR #152 scoped Rust compiler pin review — 2026-12-05

Re-reviewed PR #152 at code head \`d2a574aaf3446a092c2106a082cbf166ea6c963a\`. Its only unique source change sets the pinned \`dtolnay/rust-toolchain\` action's \`toolchain\` input to \`1.100.0\`; this pins the compiler version rather than merely pinning the action implementation. The pinned action manifest passes this input to rustup toolchain installation and version selection.

Exact-head Authority Native Artifact Builds [run #45592636656](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45592636656) passed immutable-action validation, all four native target builds using Rust 1.100.0, artifact staging/upload, VSIX packaging and four executable archive-membership checks. The trusted-main attestation job was skipped as expected on the PR event. No PR-local defect was confirmed in the one-step compiler pin.

**Stack reconciliation blocker:** PR #152 is based on the older PR #145 head \`e439dd86ae40aed01cf348bc32bc051bef7a74f6\`. The current PR #145 branch has advanced two commits (YAML-aware validator and its review note) to \`bc774e6ccbc6bb9861e922486feb72972d80af18\`. Comparing current #145 against #152 reports 1 commit ahead / 2 behind, status diverged, with merge base at the old \`e439dd86...\`. Therefore #152 and child #153 do **not** inherit the latest YAML-aware action-pin validator; their successful CI used the older regex validator. Reconcile this stack in a git-enabled checkout and rerun exact-head CI before integration.

Pinning rustc 1.100.0 still does not pin hosted runner images, linkers/SDKs or all build inputs. Cargo dependency locking is addressed by child #153. PR #152 remains draft/open pending ancestry reconciliation, updated validator integration, lockfile/reproducibility gates and independent review.
