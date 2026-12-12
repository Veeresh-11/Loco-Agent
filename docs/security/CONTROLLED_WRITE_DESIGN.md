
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


## PR #154 VSIX package-boundary re-review — 2026-12-05

Re-reviewed PR #154 at exact code head `dcb4993530424ee4c828cde7fd6bcf49eaa59643`. The current `.vscodeignore` uses root-owned `src/**` and `core/**` exclusions rather than recursive `**/src/**` and `**/core/**`, preserving similarly named directories in runtime dependencies. The workflow now positively checks the compiled extension entrypoint, package metadata, and the declared production dependency `uuid`; it unpacks the VSIX, resolves `uuid` from the extension root, and executes v4/validate/version smoke assertions. The current `package.json` has `uuid` as its only production dependency, so the positive runtime dependency assertion covers the current declared dependency set.

The archive negative assertions are now scoped to repository-owned source/test/build paths rather than rejecting every nested dependency `src/` or `core/` directory. No additional defect was confirmed in this follow-up diff.

Exact-head Authority Native Artifact Builds [run #45848679359](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45848679359) passed immutable-action validation, all four native builds and artifact uploads, VSIX packaging, native executable membership checks, runtime entrypoint/manifest checks, UUID resolution/execution, negative archive assertions, and VSIX upload. Trusted-main attestation was skipped as expected for a PR event; this is not provenance evidence.

**Stack blocker:** PR #154 is based on old PR #153 code head `33ca68877f087fded146f814c33dc56ded80a550`. Current #153 has advanced to `6a21c60e367ad0951fed6fcea1fadf324a7ad8d2`; compare is 11 ahead / 1 behind and diverged at the old #153 code head. The #153/#154 chain also does not include the latest YAML-aware action-pin validator on PR #145. Reconcile #145 → #152 → #153 → #154 in a git-enabled checkout and rerun exact-head CI before integration.

Package CI is not a dependency security clearance. The separate #155 dependency audit/remediation, independent package/dependency review, trusted-main provenance verification, signing and release acceptance remain required. Keep PR #154 draft/open.


## PR #154 current-head package-boundary review — 2026-12-05

Re-reviewed branch `ci/vsix-package-boundary` at current head `f3fc75342967c9acaf24562aa105d9a9658e3374`. Its three-file unique delta adds root-scoped VSIX exclusions, archive assertions and a runtime dependency smoke test, plus this review record. The current `package.json` declares `uuid` as its only production dependency. The workflow asserts `uuid/package.json` is in the VSIX, resolves the dependency from the unpacked extension root, and executes its v4/validate/version APIs. The ignore rules preserve compiled `out/**`, package metadata, runtime dependencies and the four staged native executables while excluding repository-owned source/build/test/map/config paths.

Exact code-head Authority Native Artifact Builds [#45848679359](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45848679359) passed all four native build/stage/upload jobs, VSIX packaging, archive membership/negative assertions, and UUID resolution/execution. The current branch successor is documentation-only. No additional defect was confirmed in this scoped package-boundary delta.

**Integration blocker remains:** current PR #153 head `6a21c60e367ad0951fed6fcea1fadf324a7ad8d2` versus this PR head is 12 ahead / 1 behind, diverged at merge base `33ca68877f087fded146f814c33dc56ded80a550`. This stack does not inherit the current YAML-aware action-pin validator from PR #145. Reconcile the dependency stack in a git-enabled checkout and rerun exact-head CI before integration. Independent package/dependency review, #155 dependency remediation, trusted-main provenance verification, signing and release acceptance remain separate gates.


## PR #154 exact-current-head package-boundary review refresh — 2026-12-12

### Current implementation and test evidence
- Re-fetched PR #154 at docs-inclusive head `e55f4ccb47b6d9ec08816f28d8f455fd6ee8a19c`. Compared with source head `dcb4993530424ee4c828cde7fd6bcf49eaa59643`, the two-commit successor changes only this security document; workflow, `.vscodeignore` and package manifest are source-identical.
- The package boundary positively asserts the four native executable paths, compiled `extension/out/extension.js`, extension package metadata and `uuid/package.json`; it unpacks the VSIX, resolves `uuid` from the extension root, and executes v4/validate/version smoke assertions. The current package manifest declares `uuid` as its only production dependency.
- Root-scoped exclusions preserve runtime dependency paths while excluding repository-owned `src/**`, `core/**`, build/test/config files. The negative archive matcher checks known source/test/map/build-config patterns.
- Exact source-head Authority Native Artifact Builds run **#45848679359** passed validator, all four native builds/uploads, VSIX packaging, executable membership checks, runtime entrypoint/manifest checks, UUID resolution/execution, negative archive assertions and VSIX upload. Trusted-main attestation was skipped on the PR event. No exact workflow run/status exists for current docs-only head `e55f4cc...`.

### Blocking trigger and validator gaps
- The workflow's `pull_request` and main-push `paths` still include only `core/loco-core/**` and the workflow file. They omit `.vscodeignore`, `package.json`, `package-lock.json`, `src/**`, `resources/**`, `tsconfig*.json` and other VSIX inputs. A change to the package manifest, lockfile, ignore rules or extension sources can therefore bypass the package-boundary validation. Carry forward the expanded path set from current #145/#187.
- The `validate-action-pins` job still uses a line-oriented Python regex rather than YAML parsing; quoted mapping keys and flow-style mappings can evade its scan. Current #145/#187 use the Ruby YAML-aware recursive validator with regression fixtures. This PR branch does not inherit that correction.
- The workflow validates the currently declared `uuid` runtime dependency but does not enforce a complete archive allowlist or explicitly reject absolute/parent-traversal archive names, duplicate paths or symlink entries. The unpacked runtime smoke test is valuable but does not cover those archive-shape cases. Add explicit path normalization/type checks if this package boundary is used as a security control.
- The workflow's package checks are PR-controlled and are not an independent enforcement boundary. Pinned action refs do not audit action source/transitive dependencies. The separate #155 dependency audit/remediation, independent package review and trusted-main provenance verification remain required.

### Stack ancestry
- Current PR #153 head is `70a6117717e7d34839c3d9691af6c375963870ec`; PR #154 is 13 ahead / 4 behind, diverged at old base `33ca68877f087fded146f814c33dc56ded80a550`. The PR #153 current head has advanced beyond the declared base.
- This branch does not inherit the current YAML-aware validator/path-filter changes from #145/#187. The newer #187 stack has compiler pin, Cargo.lock/locked build, YAML parser and expanded filters, but is itself ancestry-diverged and lacks exact-head CI. Do not assume these separate branches are integrated into #154.
- PR #154 remains open/draft and mergeable=false. Existing reviews are author-associated; no independent package/security approval exists.

**Disposition:** the source-level package checks are materially stronger and the source-head run passed, but PR #154 is not merge-ready. Fix package-input path filters and YAML validator, add archive path/type checks, reconcile the stack in a Git-enabled checkout, rerun exact-head CI, and complete #155 dependency remediation plus independent package/security review. Keep open/draft; no trusted release or runtime authorization is implied.
