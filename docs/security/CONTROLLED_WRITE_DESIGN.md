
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


## PR #145 immutable-action validator and checkout hardening — 2026-12-05

Reviewed the child fix branch at code head `fa4141816e1397aa609cc3b275ce489e66001cf2`. It corrects the PR #144 validator's missing-checkout failure by adding the pinned `actions/checkout` step before reading the workflow file, with `persist-credentials: false`. The same credential-persistence setting is applied to build and package checkouts.

The prior line-oriented action-reference scan was replaced with Ruby's standard-library YAML parser. The validator recursively inspects every mapping key named `uses`, accepts local `./` action paths, and requires external action revisions to be full lowercase 40-character commit SHAs. Quoted-key and flow-style YAML regression fixtures are executed in the validator job.

Exact-head Authority Native Artifact Builds [run #47485799079](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47485799079) passed:
- Validator: 15 action references checked; quoted-key and flow-style fixtures passed
- Linux x86_64, Windows x86_64 MSVC, macOS arm64, and macOS Intel release builds, staging and artifact uploads passed
- VSIX dependency install, extension compile, package creation, four executable-path membership checks, and VSIX artifact upload passed

This resolves the observed missing-checkout failure and the regex parser blind spot in the reviewed workflow. The validator is still a PR-controlled self-check, not an independent trust boundary; protected-main review/branch policy is required. Immutable action refs do not prove action source/bundled-dependency safety. The Rust toolchain action remains pinned to a commit but defaults to moving `stable`; explicit compiler-version pinning remains tracked separately in #152. Trusted-main attestation was not exercised by this PR-event run.

PR #145 remains open/draft. Its branch is 3 commits ahead / 0 behind PR #144's head, with merge base equal to that base. Keep the parent/child stack unmerged until the full source/dependency review and compiler-version pin gates are completed.


## PR #144/#145 immutable authority action-pin validator — current-head reconciliation — 2026-12-07

The current review reconciles the original validator defect with its descendant fix:

- PR #144 parent head `bfcac60fac94875c3c369c585ecc6980ae3a4855` still has no checkout in `validate-action-pins`. Its exact-head run #45589370471 fails when the validator attempts to read the workflow file from an empty workspace. Its line-oriented `uses:` regex also misses quoted mapping keys and flow-style YAML mappings. Do not merge this parent branch by itself.
- PR #145 descendant head `bc774e6ccbc6bb9861e922486feb72972d80af18` contains the corrective workflow. The validator first checks out the workflow using a full-SHA-pinned checkout action and disables credential persistence. Build and package checkouts also set `persist-credentials: false`. The validator uses Ruby's standard-library YAML parser, recursively inspects `uses` mapping keys, requires external references to end in a lowercase 40-character SHA, accepts local `./` actions, and runs quoted-key and flow-style regression fixtures.
- The current workflow has 15 `uses` references; all 15 use full lowercase 40-character commit SHAs. Native builds depend on successful validation.
- Exact-head run [#47486102461](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47486102461) passed the validator, Linux x86_64, Windows x86_64 MSVC, macOS arm64, macOS Intel, and VSIX package/archive membership checks. Trusted-main attestation was skipped on this PR event; this is not a trusted release attestation result.
- PR #145 is 4 commits ahead / 0 behind its declared parent PR #144 head. Both PRs remain open/draft. Review submissions are owner-authored COMMENTED only; no independent approval or inline review threads are recorded.

**Security boundary:** this validator is controlled by the same PR that supplies the workflow, so it is a regression check, not an independent trust boundary. Full-SHA syntax does not audit pinned action source/bundled dependencies. The Rust toolchain action is SHA-pinned but still selects moving `stable`; explicit compiler version remains a separate gate in PR #152. Protected-main review/check enforcement, independent action-source review, trusted-main attestation validation and runtime provenance verification remain required.

**Disposition:** the two observed defects in the parent validator (missing checkout and regex parser coverage) are corrected in the child and the child's exact-head CI is green. This is scoped implementation completion only; do not merge either branch until the stack is reconciled with compiler pinning and independent review. Preserve the earlier 2026-12-05 review record above as historical evidence.


### Documentation-head refresh — 2026-12-07

This addendum is a documentation-only successor commit `80ea2945adc6478fa912ab31c64534bc34745d54`. The workflow source remains unchanged from code head `bc774e6ccbc6bb9861e922486feb72972d80af18`; exact-head run #47486102461 validates that workflow source. The child branch is now 5 commits ahead / 0 behind PR #144's head. The docs-only commit did not trigger the native artifact workflow because its path filters do not include `docs/**`. Do not describe #47486102461 as a workflow execution on the documentation commit itself.


## Current-head stack review refresh — PR #144/#145 — 2026-12-08

Revalidated the parent/child immutable-action validator stack against live PR metadata and the current descendant workflow.

- Parent PR #144 head `bfcac60fac94875c3c369c585ecc6980ae3a4855` remains incomplete as a standalone branch: it does not checkout the repository before reading the workflow file, and its regex does not parse all valid YAML mapping forms. Its exact-head run #45589370471 failed at the missing file; do not merge #144 alone.
- Child PR #145 live head is `2de0951605cbc523dcc4e731d5dc21e7267ffc54`, six commits ahead / zero behind PR #144. The workflow code head is `fa4141816e1397aa609cc3b275ce489e66001cf2`; the latest head is documentation-only. The workflow uses a pinned checkout with `persist-credentials: false`, Ruby YAML safe-load plus recursive `uses` mapping traversal, quoted-key and flow-style fixtures, full lowercase 40-character external SHA validation, and build dependency on the validator.
- Exact workflow code-head Authority Native Artifact Builds run #47485799079 passed: 15 action refs and both fixtures, Linux/Windows/macOS arm64/macOS Intel builds, artifact staging/uploads, VSIX compilation/package and executable archive-membership checks. The exact-head workflow lookup for the latest documentation-only SHA returned run #47834380331 success, but the workflow's `paths` filters exclude `docs/**`; this does not represent a fresh native workflow execution on that docs commit. Continue to attribute native build validation to code head `fa4141816e1397aa609cc3b275ce489e66001cf2`.
- PR #145 remains open/draft and GitHub reports mergeable=true against its declared PR #144 base. Compare is six ahead / zero behind. The full comparison against current main is 504 ahead / 106 behind and diverged; this is a historical feature branch stack, not mainline integration evidence.
- No new blocking defect found in the descendant implementation. The self-validator remains PR-controlled and is not an independent trust boundary. SHA syntax does not review pinned action sources/dependencies. Rust compiler selection still uses moving `stable`; trusted-main attestation was not exercised by PR CI. Formal reviews remain owner-authored COMMENTED only; inline threads absent; independent review outstanding.

**Disposition:** parent #144 is not merge-ready alone; child #145's workflow fix is source-reviewed and code-head CI-validated, but the stack remains pending independent security review, explicit compiler pin, action-source/dependency review, trusted-main attestation validation and deliberate ancestry reconciliation.

## PR #145 current-head workflow path-filter review — 2026-12-12

- Re-fetched the child workflow at source head `b5bd59457dc320eacacdcdf2b0c9af248ff0aa4f`. The YAML-aware immutable-action validator and all pinned `uses` references are unchanged; 15 external action references remain full lowercase 40-character commit SHAs. The three checkout steps retain `persist-credentials: false`.
- Found and corrected an inherited trigger-coverage gap: the workflow's `pull_request.paths` and `push.paths` previously watched only `core/loco-core/**` and the workflow file. That could skip the VSIX/package checks when extension source or packaging inputs changed, and skip native builds when Cargo/toolchain configuration changed outside the core subtree.
- Expanded both trigger path lists to cover the same build/package inputs used by the reviewed native artifact workflow: all nested Cargo manifests/lockfiles, rust-toolchain files, `.cargo/**`, `src/**`, `resources/**`, package manifest/lock, `.vscodeignore`, TypeScript configs, README, changelog, licenses and the workflow itself, in addition to `core/loco-core/**`.
- The validator remains before the build matrix; the build depends on validator success; package depends on build; trusted-main attestation depends on build and package and is restricted to pushes to `main`. Permissions remain read-only for validation/build/package; only the main-only attestation job requests `id-token: write` and `attestations: write`.
- Source commit: `b5bd59457dc320eacacdcdf2b0c9af248ff0aa4f`; workflow blob `abc5bc47528c0ecd1cd23df70f19e667926039a5`. Exact-head workflow lookup currently returns no run/status for this commit; the previous green run #48113732325 validates the preceding workflow and does **not** validate these expanded filters. No new CI pass is claimed.
- PR #145 remains open/draft. Its branch is one commit ahead / zero behind the previously reviewed code head `25b3f3c503a1c0cadd39fd034363ab8ae160cdcb`; compare with PR #144 parent remains 4 ahead / 0 behind at the parent's exact head. Parent #144 still fails its own exact-head validator because it has no checkout; the child is the corrected implementation candidate.
- Other gates remain: explicit Rust compiler version is still moving `stable` despite the action itself being SHA-pinned; full-SHA syntax does not audit the pinned action source/dependencies; the validator is PR-controlled and not an independent trust boundary; trusted-main attestation is not exercised by PR-event CI; independent security review and ordered-parent/resolved-tree reconciliation are pending.

**Disposition:** trigger-coverage source fix implemented on PR #145; exact-head CI pending. Keep PR #144 unaccepted standalone and PR #145 open/draft pending exact-head native build/package run, compiler pin, action-source review, independent approval and ancestry reconciliation.


## PR #144/#145 immutable-action stack exact-current-head review — 2026-12-12

### Parent PR #144 disposition
- Parent branch `ci/enforce-immutable-authority-action-pins` remains at `bfcac60fac94875c3c369c585ecc6980ae3a4855`. Its validator job does not checkout the repository before reading `.github/workflows/authority-native-artifact-builds.yml`; exact-head run **#45589370471** failed with the validator file-not-found error and skipped build/package/attestation jobs.
- The parent's line-oriented `uses:` regex is not a YAML parser and misses valid quoted mapping keys and flow-style mappings. Do not accept or merge PR #144 as a standalone parent.

### Child PR #145 current head
- Re-fetched PR #145 at exact head `b5bd59457dc320eacacdcdf2b0c9af248ff0aa4f`, eight commits ahead / zero behind its declared PR #144 base `bfcac60...`.
- The child adds a pinned checkout before the validator reads the workflow and sets `persist-credentials: false` on validator, build and package checkouts.
- It replaces the regex with Ruby's standard-library YAML safe parser and recursive traversal of every `uses` mapping. Quoted-key and flow-style regression fixtures are run. The current workflow has 15 `uses` references; all 15 are lowercase 40-character commit-SHA pins.
- The current child also carries the expanded PR and main-push path filters for Cargo manifests/lockfiles, Rust toolchain and `.cargo` inputs, extension sources/resources, package manifests/lockfile, VSIX ignore file, TypeScript config, README/changelog/licenses and the workflow itself. This closes the trigger-coverage gap recorded against the earlier `25b3f3c...` child head.
- Build depends on successful `validate-action-pins`; package depends on build. Trusted-main attestation is a separate job guarded by `github.event_name == 'push' && github.ref == 'refs/heads/main'`, with `id-token: write` and `attestations: write` scoped only to that job. PR events do not receive the attestation permissions/job.
- Native build and package checkouts disable credential persistence. All external `uses` references in this workflow are SHA-pinned; this is a syntax/integrity pin check, not an audit of the pinned action source or its bundled dependencies.

### Exact-head CI state
- Current-head Authority Native Artifact Builds run **#48949483798**: validator completed successfully; Linux and macOS arm64 builds were in progress at the last job poll; macOS Intel job was still finalizing; Windows job was cancelled. The run was not complete and no green overall conclusion is claimed. The trusted-main attestation job is not expected on this PR event.
- Prior exact code-head run **#48113732325** on the predecessor child head `25b3f3c...` passed validator, four native builds, artifact uploads and VSIX archive assertions. That prior result does not substitute for the current-head run.
- The Rust toolchain action is pinned to a commit but still selects moving `stable`; explicit compiler-version pinning remains a separate gate (#152).

### Stack ancestry and security disposition
- PR #144 is one ahead / five behind live PR #143 head `b2f839cd8d3a27a324955797de896258f085b3a2`, diverged at `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`. PR #145 is eight ahead / zero behind its declared PR #144 base. Git-enabled ordered-parent/resolved-tree reconciliation remains necessary.
- The validator is controlled by the PR supplying the workflow and is not an independent trust boundary. Require protected-main review/check enforcement, independent review of pinned action sources/dependencies, explicit Rust compiler version, successful current-head CI and trusted-main attestation verification before release use.
- **Disposition:** child PR #145 contains the required source-level fixes for parent #144's missing-checkout and regex-parser defects, and it carries forward the expanded trigger filters. Current-head native CI is still in progress/partially cancelled; do not mark the child fully validated or merge-ready. Keep #144/#145 open/draft pending completed CI, compiler pin, independent review and ancestry audit.
