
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


## Reconciled Rust compiler pin — PR #187 (2026-12-05)

The earlier PR #152 compiler pin was reviewed as a one-step change to `toolchain: 1.100.0`, but its base was the older action-validator branch head and had diverged from the current YAML-aware validator/checkout fix. Rather than rebase or cherry-pick across that divergent graph, this follow-up is based directly on current PR #145 head `bc774e6ccbc6bb9861e922486feb72972d80af18`.

The native artifact workflow now explicitly sets `toolchain: 1.100.0` on the already SHA-pinned `dtolnay/rust-toolchain` action in commit `33069ec8d127a0ecf71c1e634fc6198ace8bdf13`. This reconciles the compiler pin with the current validator branch without dropping `persist-credentials: false` or the YAML-aware action-pin validation. The existing lockfile/ `cargo build --locked` work remains a separate follow-up and must be reconciled independently.

Exact-head native build/package CI is required for this new stack head. This pins the Rust compiler version only; hosted runner images, linkers/SDKs, registry availability, action source/dependencies and trusted-main attestation policy remain separate controls. Keep draft until CI and independent review pass.


## Reconciled compiler pin exact-head validation — PR #187 (2026-12-05)

Exact-head Authority Native Artifact Builds [run #47491620928](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491620928) completed successfully at branch code head `33069ec8d127a0ecf71c1e634fc6198ace8bdf13` / PR head `0e389586180da6e16ba97dd0eb5c6f381e9840b8`:
- Immutable action reference validator passed.
- Linux x86_64, Windows x86_64 MSVC, macOS arm64 and macOS Intel native build/stage/upload jobs passed using Rust 1.100.0.
- VSIX packaging and archive-membership checks passed.
- Trusted-main attestation was skipped as expected on a pull-request event; this is not trusted-release provenance evidence.

The reconciled branch is a clean two-commit descendant of current PR #145 head `bc774e6ccbc6bb9861e922486feb72972d80af18` (one workflow change plus this validation note). PR #187 remains draft/open pending independent review and the separate Cargo.lock/locked-build stack reconciliation. The successful run validates this exact PR branch and its current action-validator/compiler pin composition; it does not make the build hermetic or establish action-source safety.

## PR #187 compiler-pin first-pass review — 2026-12-05

Reviewed PR #187 at exact head `4da1152b7d23b022f2e2755db31ec614e1830e57`; review comment #6201724960. The branch is three commits ahead of current PR #145 head `bc774e6ccbc6bb9861e922486feb72972d80af18`, with the merge base equal to #145's head and no divergence.

The scoped review found no blocking defect in the workflow diff:
- External workflow actions remain pinned to full lowercase 40-character commit SHAs; the YAML-aware recursive validator covers nested mappings/arrays and quoted-key/flow-style regression fixtures.
- Checkout steps preserve `persist-credentials: false`; the validator uses a pinned checkout and no third-party validation action.
- Native builds explicitly use Rust `1.100.0`; four target artifacts and VSIX archive membership are consistent.
- Exact-head Authority Native Artifact Builds [run #47492012350](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492012350) passed the validator, Linux/Windows/macOS native builds and VSIX packaging. Trusted-main attestation was skipped as expected for a PR event.

Limitations remain separate gates: `core/loco-core/Cargo.lock` and `cargo build --locked` are not included; the validator is PR-controlled self-checking rather than an independent trust boundary; runner images, SDK/linkers, registry availability and action source/dependencies are not made hermetic by pinning the compiler. Keep PR #187 draft pending independent review and lockfile/locked-build reconciliation. This is an author-associated first-pass review, not independent security approval.

## Cargo lockfile reconciled onto current validator/compiler stack — 2026-12-05

The previous PR #153 branch was based on the older regex-based action validator and diverged from the current PR #187 branch. Rather than merge that stale branch, the lockfile/build change has been ported directly onto `ci/pin-rust-toolchain-version-reconciled` (PR #187), whose `core/loco-core/Cargo.toml` is byte-identical to the reviewed #153 manifest (blob `1e0667cf002bd274836894b1cbb754f0181030fa`).

- Added the Cargo-generated v4 lockfile (59 packages, registry checksums) from reviewed #153 lock blob `28f1601918961730d5d65931a3dd28fc68a4170c`; commit `1422ee925849acf21a0b205cd10a90f34fda388c`.
- Changed the four-target native release build command to `cargo build --locked --release --manifest-path core/loco-core/Cargo.toml --bin loco-authority --target ...`; commit `78202675c1b13c0666189fab95c29160b1bd5446`.
- Preserved the current YAML-aware Ruby action validator, quoted-key/flow-map regression fixtures, full-SHA action pins, Rust 1.100.0 compiler pin, and `persist-credentials: false` checkout settings.
- The previous #153 exact-code run demonstrated that this same manifest/lockfile and `--locked` command built on Linux, Windows and macOS, but the new combined stack requires fresh exact-head CI. Do not claim the combined current validator + compiler + lockfile stack is validated until its own Contract Validation, four native builds, VSIX packaging/archive checks and nine-target Rust Core Tests pass.
- PR #153 remains draft/open and mergeability=false; it is not the integration target. PR #187 is the clean integration target. No branch was deleted or PR merged.

This remains build reproducibility hardening, not a hermetic build or trusted-release provenance claim. Hosted runner images, SDK/linkers, registries, action source/dependencies and trusted-main attestation remain separate controls.


## PR #187 integrated Cargo lock/compiler stack — exact-head review and CI evidence (2026-12-05)

Reviewed the complete three-file follow-up diff at PR head `6b1ca0681ce780b344c4239f801d0284e86e70f1`; scoped review comment #6201800210. No blocking defect was found in the lockfile/compiler/locked-build integration.

- `core/loco-core/Cargo.lock` is Cargo format v4 with 59 package entries and registry checksums; the lockfile is colocated with the crate manifest.
- The four-target native artifact workflow pins Rust `1.100.0` and executes `cargo build --locked --release`.
- The YAML-aware Ruby action-reference validator and quoted-key/flow-mapping regression fixtures remain; external actions retain full 40-character commit pins and checkout keeps `persist-credentials: false`.
- Exact-head Contract Validation [run #47499955859](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47499955859) passed (1/1 job); Rust Core Tests [run #47499955824](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47499955824) passed (9/9 jobs); Authority Native Artifact Builds [run #47499955914](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47499955914) passed (7/7 jobs), including Linux, Windows, macOS arm64, macOS Intel builds and VSIX packaging/archive verification.
- PR #187 is 7 commits ahead / 0 behind its current #145 base, merge base equals base, and GitHub reports mergeable=true.

This is a scoped author-associated review, not independent approval. The PR-event workflow skipped trusted-main attestation; therefore these results do not establish trusted release provenance. Compiler pinning and Cargo.lock do not make hosted runners, SDKs/linkers, registries or action source/dependencies hermetic. Keep PR #187 draft/open until independent review and the wider artifact trust/release gates are satisfied.


## PR #187 current integrated lock/compiler stack exact-head validation — 2026-12-07

- Current branch head reviewed: 7be871ccaf5995515ad3efbf071f43c33321f9f6. The branch includes the YAML-aware recursive Ruby action-pin validator and quoted-key/flow-style regression fixtures, immutable action SHAs, persist-credentials: false checkout settings, explicit Rust 1.100.0 pin, the byte-identical 59-package v4 Cargo.lock and cargo build --locked release command.
- Exact current-head Rust Core Tests #47500729500 passed all nine configured Ubuntu/Windows/macOS jobs; Contract Validation #47500729564 passed; Authority Native Artifact Builds #47500729541 passed all seven jobs, including immutable-action validation, Linux x86_64, Windows x86_64, macOS arm64, macOS Intel builds, VSIX packaging and archive-membership checks. Trusted-main attestation was skipped as expected on the PR event.
- PR #153's lockfile and manifest were compared byte-for-byte with this branch and are identical. Its old workflow still uses a line-oriented Python regex and does not contain the current YAML-aware validator; the lockfile/build delta is therefore superseded by this PR #187 stack.
- This is an author-associated scoped review, not independent approval. PR #187 remains draft/open; PR-run artifacts are not trusted-main provenance, and compiler/lock pinning does not make runners, SDKs/linkers, registries or action dependencies hermetic.



## PR #152 supersession cross-reference — 2026-12-08

PR #152's isolated Rust `1.100.0` toolchain pin is preserved in this reconciled branch, but PR #152 itself is not the integration target: it is based on the old regex action validator and lacks Cargo.lock/`--locked`. The reconciled PR #187 stack includes the YAML-aware recursive Ruby validator with quoted-key/flow-style fixtures, immutable action pins, checkout credential persistence disabled, Rust `1.100.0`, the 59-package Cargo.lock and `cargo build --locked`.

At PR #187 head `57e7c982fb6f7a192318cb84c3bee8d064cb2217`, exact-head Contract Validation #47784625851, Rust Core Tests #47784625760 (9/9) and Authority Native Artifact Builds #47784625759 (four native targets + VSIX packaging/archive checks) passed. PR-event attestation was skipped. Current GitHub PR metadata reports #187 open/draft and mergeable=false, despite a 10-ahead/0-behind comparison to its declared base; investigate current mergeability rather than relying on ancestry counts. No independent approving review or trusted-main attestation/consumer verification is recorded. This cross-reference is documentation only; no runtime capability or release trust is enabled.


## PR #187 exact-current-head stack reconciliation — 2026-12-12

### Current implementation contents
- Live PR #187 head: `5c2c149e5f24d85842315ee63ce4bd36f1e8de94`. Compared with previously reviewed `57e7c982fb6f7a192318cb84c3bee8d064cb2217`, the one-commit delta is documentation-only (`docs/security/CONTROLLED_WRITE_DESIGN.md` +8 lines).
- The current workflow retains the Ruby YAML-aware action-pin validator, quoted-key and flow-style fixtures, full-SHA pins for all 15 external `uses` references, pinned checkout with `persist-credentials: false`, Rust `1.100.0`, and `cargo build --locked`.
- `core/loco-core/Cargo.lock` is Cargo lockfile format v4 with 59 package entries and checksums.
- The build/package jobs are read-only. The trusted-main attestation job is guarded to push on main and scopes `id-token: write` and `attestations: write` to that job. PR-event validation does not exercise trusted-main attestation.

### Newly confirmed trigger-coverage gap
- The current PR #187 workflow still filters pull_request and main-push events only to `core/loco-core/**` and the workflow file.
- It does **not** carry forward the expanded path filters present in current PR #145 workflow source commit `b5bd59457dc320eacacdcdf2b0c9af248ff0aa4f`: nested Cargo manifests/lockfiles, Rust toolchain and `.cargo` configuration, extension `src/**`, `resources/**`, package manifests/lockfile, `.vscodeignore`, TypeScript config, README/changelog/licenses.
- As a result, changes to build configuration or extension/package inputs can bypass native/VSIX build and archive verification on this branch. Carry the expanded PR and main-push path filters into this candidate before integration.

### Exact-head validation and ancestry
- Exact-head workflow lookup for `5c2c149e5f24d85842315ee63ce4bd36f1e8de94` returned **no runs**; combined commit status is empty. Prior runs #47784625851, #47784625760 and #47784625759 are historical evidence for earlier code heads, not current-head CI.
- Compared with current live PR #145 head `1a750e3ed0eaa1c94a6914cc6d4e9949c7b8c2b6`: PR #187 is **11 ahead / 6 behind**, diverged at `bc774e6ccbc6bb9861e922486feb72972d80af18`. Its declared base is that older PR #145 commit; it does not inherit the later path-filter fix.
- Compared with live main: 513 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. GitHub currently reports PR #187 mergeable=false.
- The compiler and lockfile improve build repeatability, but hosted runner images, SDKs/linkers, registries, pinned action source/dependencies and trusted-main provenance are not hermetic. The validator remains PR-controlled and requires protected-main review/check enforcement. No independent approval is recorded.

**Disposition:** PR #187 is a stronger compiler/lockfile integration candidate than stale PR #152, but it is not ready for integration. Add the current #145 path filters, reconcile the stack against live parent ancestry, rerun exact-head Contract Validation/Rust Core Tests/native builds/VSIX packaging, and obtain independent review. Keep open/draft; no trusted release or runtime launch authorization is implied.


## PR #187 trigger-filter remediation — 2026-12-12

- Updated `.github/workflows/authority-native-artifact-builds.yml` in source commit `0078021f92ea24ff2a3748a7e20fa68207909775` to carry the current PR #145 path filters into both `pull_request` and main-push triggers.
- The filters now include `core/loco-core/**`, nested `Cargo.toml`/`Cargo.lock`, Rust toolchain and `.cargo` configuration, `src/**`, `resources/**`, `package.json`, `package-lock.json`, `.vscodeignore`, `tsconfig*.json`, README, changelog, licenses and the workflow file itself.
- The updated YAML was re-fetched from the branch; both trigger blocks contain the full set of 15 patterns. This closes the specific trigger-coverage gap identified in the prior current-head review.
- Exact-head workflow lookup for source commit `0078021f92ea24ff2a3748a7e20fa68207909775` returned no run and combined commit status is empty at this check. The available GitHub connector does not expose workflow dispatch. Do not claim the filter change has passed CI; keep exact-head native build/package validation pending.
- The branch remains based on old PR #145 head `bc774e6ccbc6bb9861e922486feb72972d80af18`; current PR #145 head is `1a750e3ed0eaa1c94a6914cc6d4e9949c7b8c2b6`. Reconcile ordered ancestry/resolved tree before integration. Compiler pin, lockfile and `cargo build --locked` remain present; no trusted-main attestation was exercised by a PR run.

**Disposition:** path-filter source correction committed; CI verification pending. Keep PR #187 open/draft and not merge-ready until exact-head Contract Validation, Rust Core Tests, four native builds, VSIX package checks, ancestry reconciliation and independent security review are complete.

## PR #187 current workflow trigger correction — 2026-12-12

- Follow-up source commit `0078021f92ea24ff2a3748a7e20fa68207909775` expands both pull_request and main-push path filters in `.github/workflows/authority-native-artifact-builds.yml` to include nested Cargo manifests/lockfiles, Rust toolchain and `.cargo` configuration, extension `src/**` and `resources/**`, package manifests/lockfile, `.vscodeignore`, TypeScript configs, README/changelog/licenses and the workflow itself. The docs-inclusive branch head is now `1f3e835ae1fd55683fe7b43db86c30ab73b7b737`.
- This resolves the previously recorded native/VSIX trigger-coverage gap for the artifact workflow. The validator, 15 full-SHA external action refs, `persist-credentials:false`, Rust 1.100.0, v4 Cargo.lock and `cargo build --locked` remain unchanged.
- Exact-head workflow lookup for source commit `0078021...` returned no runs and combined status is empty; no current-head pass is claimed. Historical Contract/Rust/Native runs #47784625851/#47784625760/#47784625759 apply to older source heads only.
- The separate `.github/workflows/rust-core-tests.yml` in this branch still uses mutable `actions/checkout@v4` and `dtolnay/rust-toolchain@stable`, default credential persistence, and Cargo commands without `--locked`. PR #199 carries the corresponding hardened Rust test workflow and should be reconciled as part of the stack rather than treating the artifact workflow fix as complete CI hardening.
- Current PR #145 head is `1a750e3ed0eaa1c94a6914cc6d4e9949c7b8c2b6`; PR #187 compares 14 ahead / 6 behind, diverged at `bc774e6ccbc6bb9861e922486feb72972d80af18`, and remains mergeable=false. Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation is still required.

**Disposition:** path-filter source correction is present, but exact-head CI is unavailable for the current source commit; Rust Core Tests supply-chain hardening and ancestry reconciliation remain outstanding. Keep PR #187 open/draft; do not merge or close it.