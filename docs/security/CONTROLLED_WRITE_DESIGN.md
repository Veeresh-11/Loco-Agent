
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


## PR #153 scoped Cargo dependency lock review — 2026-12-05

Re-reviewed PR #153 at code head `33ca68877f087fded146f814c33dc56ded80a550`. The change adds `core/loco-core/Cargo.lock` (lockfile format v4, 59 package entries, registry checksums and target-specific Windows dependencies) and changes the release binary build to `cargo build --locked` using the explicit Rust 1.100.0 toolchain inherited from #152. The lockfile is colocated with `core/loco-core/Cargo.toml`, so the manifest-path invocation resolves the intended lockfile. No concrete defect was confirmed in the lockfile/build change.

Exact-head validation:
- Contract Validation [#45595708190](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708190) passed.
- Rust Core Tests [#45595708243](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708243) passed all nine configured Ubuntu, Windows and macOS runner/architecture jobs.
- Authority Native Artifact Builds [#45595708957](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708957) passed immutable-action validation, all four locked native builds, artifact uploads, VSIX packaging, four executable archive-membership checks and VSIX upload. Trusted-main attestation was skipped as expected on a PR event.

Scope limitation: `--locked` is applied to the release executable build step; this does not prove every Cargo invocation in other workflows is locked. Cargo.lock pins the resolved crate graph/checksums, not hosted runner images, native linkers/SDKs, external build inputs or supply-chain trust. PR-run artifacts remain untrusted release evidence.

**Stack reconciliation blocker:** PR #153 is based on PR #152 code head `d2a574aaf3446a092c2106a082cbf166ea6c963a`. PR #152's branch has since advanced to documentation-inclusive head `650092221dce59a3012e6eb766573b6ad5d52e26`; current comparison is 5 commits ahead / 1 behind, status diverged, with merge base at the old #152 code head. In addition, #152/#153 are based on old PR #145 head `e439dd86...` and do not include the current YAML-aware action-pin validator on PR #145. Their passing CI therefore exercised the older regex validator. Reconcile the stack in a git-enabled checkout and rerun exact-head CI before integration.

No PR-local defect confirmed in the lockfile change. PR #153 remains draft/open; independent review, current #145 validator integration, trusted-main attestation/consumer verification and runner/SDK reproducibility remain separate gates.

## PR #153 current-stack re-review — 2026-12-05

Re-reviewed PR #153 at current head `6a21c60e367ad0951fed6fcea1fadf324a7ad8d2`; review comment #6201732216. The 59-package v4 lockfile is colocated with `core/loco-core/Cargo.toml`, includes registry checksums, and the native release build invokes `cargo build --locked` with Rust 1.100.0. No lockfile placement/checksum defect was identified in this focused review. Historical exact-code CI cited by the PR passed the four native targets, VSIX packaging/archive membership and nine configured Rust Core Test targets; no workflow run was returned for the current docs-only PR head.

**Blocking integration issue:** PR #153 is based on the older compiler-pin branch head `d2a574aaf3446a092c2106a082cbf166ea6c963a`. Its native artifact workflow still uses a line-oriented Python regex to find `uses:` references, which can miss valid YAML forms such as quoted mapping keys and flow-style mappings. Current PR #187 contains the YAML-aware recursive Ruby validator and regression fixtures, plus explicit Rust 1.100.0 pinning. Compare of PR #153 against current PR #152 is diverged 6 ahead / 1 behind. Do not merge #153 as-is or treat its earlier CI as validation of the current action-validator stack.

Required next action: port/recreate the Cargo.lock and `--locked` release-build change as a clean descendant of current PR #187 (or current #145 plus #187's compiler pin), preserve the YAML-aware validator and `persist-credentials: false`, then rerun exact-head contract validation, all four native builds, VSIX packaging and nine-target Rust Core Tests. Keep #153 draft/open until this reconciliation and CI pass. This review is author-associated, not independent approval. Trusted-main attestation, runner/SDK pinning and full build hermeticity remain separate gates.
