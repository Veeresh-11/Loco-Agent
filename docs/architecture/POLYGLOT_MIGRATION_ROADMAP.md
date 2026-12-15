# LOCO Agent Polyglot Migration Roadmap

**Status:** Proposed  
**Principle:** Incremental migration with working checkpoints; preserve existing implementation until replacement parity is demonstrated.

## Phase 0 — Baseline stabilization

**Scope**
- Resolve dependency installation and Jest module-resolution issues.
- Fix lint defects without suppressing rules broadly.
- Establish compile, unit-test, lint, packaging, and Extension Development Host baseline.
- Determine whether generated `out/` files are tracked and define build-artifact policy.
- Record Node/npm/TypeScript toolchain and dependency audit findings.

**Exit criteria**
- Reproducible clean install.
- Tests execute (not zero suites) and results are recorded.
- Compile, lint, and packaging have known outcomes.
- Baseline commit and unresolved defects documented.

## Phase 1 — Architecture contracts and design review (this proposal)

**Scope**
- Language ownership boundaries.
- Threat model and security invariants.
- Versioned action/event/error contracts.
- IPC design and deployment options.
- Migration and rollback strategy.

**Exit criteria**
- Review of architecture proposal.
- Contract format chosen (JSON Schema or equivalent typed schema source).
- Security review of authority and bypass model.
- Python runtime packaging and supported platforms decision.

## Phase 2 — Rust security-core prototype

**Initial scope**
1. Versioned action envelope and typed action model.
2. Workspace/path validation with symlink-aware behavior.
3. Policy engine with deny/allow/approval-required outcomes.
4. Approval binding to exact action and content digest.
5. Patch validation and safe controlled-write interface.
6. Audit event structure with sensitive-data minimization.

**Deliverables**
- Rust crate(s) and test suite.
- Threat-driven test fixtures.
- Sidecar protocol prototype.
- Minimal integration harness independent of VS Code.

**Exit criteria**
- Unit tests and adversarial tests pass.
- Unknown actions fail closed.
- Outside-workspace and symlink escapes rejected.
- Stale or altered approvals rejected.
- No privileged operation bypasses the core in prototype.
- Cross-platform behavior assessed.

## Phase 3 — Python AI service extraction

**Scope**
- Provider adapters and API clients.
- Streaming and error normalization.
- Context construction and retrieval.
- Routing and planning.
- Evaluation metrics and benchmark harness.

**Exit criteria**
- Provider contract tests.
- Deterministic tests using mock providers.
- Measured latency/token/cost metrics (not heuristic claims).
- Bounded request/response sizes and timeouts.
- AI output produces validated proposals only.

## Phase 4 — TypeScript bridge and UI preservation

**Scope**
- Preserve extension UX and VS Code API integration.
- Introduce typed bridge clients.
- Handle component health, cancellation, timeout, errors, and protocol mismatch.
- Render structured proposals and approval states.

**Exit criteria**
- UI behavior parity checklist.
- Component lifecycle and crash handling.
- Integration tests for proposal → approval → Rust validation → result.
- Manual Extension Development Host smoke test.

## Phase 5 — Security integration and adversarial testing

**Scope**
- Prompt injection, path escape, approval tampering, execution bypass, provider abuse, IPC attacks, secret leakage, unsafe writes, resource exhaustion, supply chain, policy downgrade.

**Exit criteria**
- Threat model test suite passes.
- Platform-specific filesystem tests run.
- CI covers contracts, Rust, Python, TypeScript, and integration layers.
- No known critical bypass.
- Fail-closed behavior is demonstrated.

## Phase 6 — Packaging and distribution

**Scope**
- Package Rust binaries per OS/architecture.
- Decide Python distribution strategy (bundled runtime, managed environment, optional dependency, or separate local service).
- Install, upgrade, uninstall, cleanup, permissions, and rollback.
- Supply-chain controls and release signing where feasible.

**Exit criteria**
- Clean-machine installation tested.
- Supported platforms documented.
- No undocumented external runtime prerequisites.
- Upgrade/rollback and service lifecycle verified.

## Phase 7 — Gradual retirement of legacy components

**Scope**
- Replace legacy module only when new module passes parity and security gates.
- Maintain a migration map from old responsibility to new component.
- Remove redundant code in small, reviewable PRs.

**Exit criteria**
- Feature parity or intentional product change documented.
- Old implementation has no active callers.
- Regression suite passes.
- Rollback path no longer required and removal approved.

## PR strategy

Prefer one PR per coherent milestone. Keep PRs small, avoid mixing refactors with behavior changes, and avoid destructive replacement before evidence.

Suggested sequence:
1. Architecture proposal and threat model (documentation only).
2. Contract definitions and validation tooling.
3. Rust security core: pure validators/policy.
4. Rust patch and approval controls.
5. Rust sidecar protocol.
6. Python AI service scaffold and provider tests.
7. TypeScript bridge integration.
8. Cross-component adversarial suite.
9. Packaging and release hardening.

## Rollback

- Preserve the legacy extension until migration is proven.
- New services are feature-gated and can be disabled.
- Keep contracts backward-compatible where practical; version breaking changes.
- Do not remove old modules until the new path is default, verified, and reversible.
- Migration PRs are not merged automatically; review and explicit approval are required.

## Progress tracking

For each milestone, record:
- PR/branch and exact commit.
- Scope changed.
- Tests actually run and results.
- Platform(s) verified.
- Security threats addressed and remaining risks.
- Manual checks still pending.
- Rollback steps.


## Approval trust-boundary decision gate — 2026-11-24

See [Approval Trust Boundary](../security/APPROVAL_TRUST_BOUNDARY.md). The existing digest challenge and SQLite replay store are prototypes, not authenticated human approval. Rust must own challenge generation, assertion verification, freshness checks, and atomic consumption. TypeScript is presentation/transport only; Python remains proposal-only.

Do not select or ship a generic signing key as proof of user intent. Platform authenticator selection must first establish the same-user attacker model, OS-owned user-presence prompt, application binding, enrollment/recovery/revocation, and fail-closed behavior independently for Windows, macOS, and Linux. Rust-owned time must replace caller-supplied production timestamps; rollback across machine restart remains a residual risk until a platform-backed source is selected.

Implementation is gated on the ADR's exit criteria. In particular, no production privileged write or command execution may rely on the current unsigned challenge DTO.


## CI workflow security review — Rust Core Tests baseline and descendants — 2026-12-07

Reviewed the original branch ci/rust-core-tests at exact head 3df285889d0cb4215c614fd13bf60d69314bac76. Its unique delta is one 36-line Rust Core Tests workflow, one commit ahead / zero behind parent cd4b1093d673851ea9cccafea06ed93399477f79. The original exact-head run #44241636431 passed its Ubuntu, Windows and macOS jobs. No pull request is associated with this branch; its comparison against main is 22 ahead / 99 behind and diverged, so it is not a standalone integration target.

The workflow is read-only at workflow permission level (contents: read) and runs on pull_request path filters for core/loco-core and the workflow itself. However, it uses mutable action tags actions/checkout@v4 and dtolnay/rust-toolchain@stable, leaves checkout credential persistence at its default, and tests with a moving stable Rust toolchain. This creates supply-chain/reproducibility drift; a read-only GITHUB_TOKEN is still exposed to subsequent untrusted PR code through the checkout credential unless persistence is disabled. The exact workflow only tests three moving latest runners (Ubuntu, Windows, macOS).

The same workflow is inherited by the later ci/native-filesystem-platform-matrix and ci/pin-rust-toolchain-version-reconciled branches, where the matrix expands to nine pinned OS labels (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15/15 Intel/26/26 Intel). The current descendant source head 7be871cc... passed Rust Core Tests #47500729500 (9/9 jobs), Contract Validation #47500729564 and Authority Native Artifact Builds #47500729541 (7/7 jobs). The matrix expansion improves platform specificity, but the Rust Core Tests workflow still uses actions/checkout@v4, dtolnay/rust-toolchain@stable and default credential persistence. The immutable-action validator in authority-native-artifact-builds.yml reads only that artifact workflow; it does not validate rust-core-tests.yml.

Scoped disposition: no test correctness defect was confirmed in the original 36-line workflow. Exact CI passed on the original three-runner matrix and later nine-runner descendant. The remaining actionable hardening is to pin checkout/toolchain actions to reviewed full commit SHAs, set persist-credentials: false, and choose an explicit Rust compiler policy aligned with the native build (or define a deliberate compatibility matrix). Extend the action-pin validation to cover rust-core-tests.yml, including regression fixtures for YAML syntax if the validator is shared. No source change was made in this review; keep the CI workflow security finding open.


## Rust Core Tests workflow supply-chain hardening follow-up — 2026-12-07

The earlier workflow review found mutable action tags, default checkout credential persistence, a moving stable Rust toolchain, and a validator scoped only to the native artifact workflow. This follow-up hardens the inherited Rust Core Tests workflow without changing its nine-platform matrix:

- Pin actions/checkout and dtolnay/rust-toolchain to the full immutable commit SHAs already used by the native artifact workflow.
- Set persist-credentials: false on checkout so the read-only GITHUB_TOKEN is not left in the local Git configuration for PR-controlled test code.
- Pin Rust Core Tests to Rust 1.100.0 to match the native release build, and run cargo test --locked using the committed core/loco-core/Cargo.lock.
- Extend the existing YAML-aware recursive action-pin validator to inspect both authority-native-artifact-builds.yml and rust-core-tests.yml; add the Rust workflow to the artifact validator's pull_request and main-push path filters so this check runs when that workflow changes.
- Preserve the explicit Ubuntu/Windows/macOS runner matrix and native diagnostics/ABI probes.

This is CI supply-chain and reproducibility hardening only; no runtime behavior changes. Hosted runner images and SDK/linker contents remain externally managed and are not pinned by this change. Exact-head Rust Core Tests, Contract Validation, immutable-action validation, all four native builds and VSIX package/archive checks must pass before the follow-up is accepted. Trusted-main attestation remains a separate release gate.


## Rust Core Tests workflow hardening — scoped current-head review — 2026-12-07

Reviewed PR #199 branch `ci/harden-rust-core-tests-workflow` at original code head `c3fe531824e23843d40005c295bae076f68760de`, including the unique workflow changes in `.github/workflows/rust-core-tests.yml` and `.github/workflows/authority-native-artifact-builds.yml`.

- Rust Core Tests now pins `actions/checkout` and `dtolnay/rust-toolchain` to full commit SHAs, disables checkout credential persistence, fixes the Rust compiler version at 1.100.0, and applies `cargo test --locked` to all nine test invocations across Ubuntu 22.04/24.04/26.04, Windows 2022/2025 and macOS 15/15 Intel/26/26 Intel.
- The native artifact workflow's recursive YAML validator now scans both workflow files and the path filters trigger validation when either workflow changes. Both workflows use only full-SHA third-party action references. The validator still executes from the PR-controlled workflow checkout and is not an independent trust boundary.
- Exact-head Rust Core Tests run #47785525426 passed all nine jobs. Linux jobs successfully prepared and exercised real bind, distinct-filesystem, tmpfs and mounted-workspace-root fixtures; Windows jobs passed SDK ABI and NTFS volume-mountpoint probes; macOS jobs passed firmlink metadata, sandbox capability and nested APFS checks.
- Exact-head Authority Native Artifact Builds run #47785525105 passed the validator, all four native builds and VSIX packaging/archive membership checks. Trusted-main attestation was skipped on the PR event as expected. Contract Validation was not triggered because the unique delta is workflow/documentation-only.
- **Small consistency correction:** the macOS sidecar capability smoke step built `loco-authority` without `--locked`, while the test invocations used it. Added `--locked` to that build in commit `2959052a45e0b3efd42b805b72907e6efca46568`. This ensures the only Cargo build command in this workflow also respects the committed lockfile. The new commit requires fresh exact-head CI before acceptance.
- PR #199 remains open/draft with no independent review submissions or inline threads. Its declared parent is `ci/pin-rust-toolchain-version-reconciled` at `57e7c982fb6f7a192318cb84c3bee8d064cb2217`; the original branch delta was 2 commits ahead / 0 behind. Compared with current main the branch is heavily diverged (514 ahead / 106 behind at this snapshot), so it is not a direct mainline integration candidate. Preserve its stack ancestry; do not rebase/merge blindly.

Residual scope: runner images, SDK/linker contents and registry availability are not pinned by action SHAs or Cargo.lock. The validator is a PR self-check, not an independent trust boundary. Independent CI/security review, protected-main required checks and trusted-main provenance verification remain separate acceptance gates.


## PR #199 exact-current-head reconciliation — 2026-12-07

- Re-fetched PR #199 at current head 3a42f7adc73e49b398b9c7eadd910aabeb16e050. Compared it with the previously reviewed code head c3fe531824e23843d40005c295bae076f68760de: the two-commit successor changes only rust-core-tests.yml by adding --locked to the macOS sidecar capability cargo build, plus this roadmap documentation. No other workflow or runtime source changed.
- Re-reviewed the complete current Rust Core Tests workflow and the action-pin validator. The nine-runner matrix is unchanged; both external actions remain pinned to full lowercase 40-character SHAs; checkout credential persistence remains disabled; toolchain remains 1.100.0; all nine Cargo test/build commands now use --locked.
- Re-reviewed the validator's recursive YAML traversal and quoted-key/flow-mapping fixtures. It validates both authority-native-artifact-builds.yml and rust-core-tests.yml and runs on pull_request/main-push changes to either workflow. Residual limitation: the validator is part of the PR-controlled workflow tree and is not an independent enforcement boundary.
- Exact-current-head Rust Core Tests run #47834611355 completed successfully: all nine jobs passed across Ubuntu 22.04/24.04/26.04, Windows 2022/2025, and macOS 15/15 Intel/26/26 Intel.
- Exact-current-head Authority Native Artifact Builds run #47834611312 completed successfully: immutable-action validation, all four native builds and VSIX packaging/archive checks passed. Trusted-main attestation was skipped for the PR event as expected.
- Parent relationship is 4 commits ahead / 0 behind declared parent ci/pin-rust-toolchain-version-reconciled at 57e7c982fb6f7a192318cb84c3bee8d064cb2217. The branch remains heavily diverged from main (516 ahead / 106 behind; merge base 270ff96dfb500bcd0e2629c0d43f3317f72ba0f0), so do not merge it directly to main or flatten its parent stack.
- No formal PR review submissions or inline review threads exist. Scoped current-head source/workflow review is complete; independent CI/security review and protected-main enforcement verification remain pending. PR #199 remains draft/open.



## PR #199 exact-current-head follow-up — 2026-12-08

- Current PR head: `3b5425756305bf2408eaf1f93de77d3f3f9ec5d9`. Re-fetched all three changed paths and re-reviewed the current workflow diff. No runtime behavior changes are present.
- Authority Native Artifact Builds #47859223659 passed immutable action validation, all four native build targets and VSIX packaging. Trusted-main attestation was skipped on the PR event as expected.
- Rust Core Tests #47859223758 initially had 8/9 jobs successful and macOS 15 cancelled. The cancelled macOS 15 job was explicitly re-run (job ID `146768466536`); the new job ID is `147697586563`. At this update the retry is queued and the remaining eight matrix jobs have succeeded. Do not claim full Rust matrix success until macOS 15 completes.
- Live declared-parent comparison is 5 ahead / 1 behind (diverged at `57e7c982fb6f7a192318cb84c3bee8d064cb2217`). Compare to main is 517 ahead / 106 behind. Keep the branch stacked; no blind rebase or direct main merge.
- No formal review submissions or inline threads exist. Scoped workflow review is complete; independent CI/security review, protected-main enforcement and trusted-main provenance gates remain open.



## PR #199 current-head CI and supply-chain review refresh — 2026-12-09

Re-fetched PR #199 current head `43ada36c32c014f14d5681274beea85b8bd47438`, source workflow blobs and exact-head workflow evidence.

- `rust-core-tests.yml` now uses full commit SHAs for checkout/toolchain actions, disables checkout credential persistence, pins Rust 1.100.0, and uses `--locked` for all Cargo test/build invocations.
- `authority-native-artifact-builds.yml` recursively validates both workflow YAML documents with Ruby's YAML parser and quoted-key/flow-map fixtures; both action workflows currently use full-SHA external action references.
- Exact-head Rust Core Tests [run #48128584664](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48128584664) succeeded. Exact-head Authority Native Artifact Builds [run #48128584830](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48128584830) succeeded, including immutable-action validation, four target builds and VSIX package/archive checks. Trusted-main attestation skipped for PR event as expected.
- Scoped review comment posted to PR #199: [#7553176206](https://github.com/Veeresh-11/Loco-Agent/pull/199#issuecomment-7553176206). Current source review found a workflow trigger parity gap: `rust-core-tests.yml` watches both `scripts/macos-*.c` and `scripts/windows-*.c`; `authority-native-artifact-builds.yml` watches only macOS script paths and omits the Windows script glob. A Windows-only native probe edit will not run the artifact workflow's validator/build. Add the Windows glob to both artifact-workflow pull_request and main-push path filters, or document the intentional boundary.
- Formal review submissions and inline threads remain empty. PR #199 compare to its declared #187 base is 6 ahead / 1 behind (diverged); compare to main is 518 ahead / 129 behind. It is not a mainline merge candidate until Git-enabled ancestry/resolved-tree reconciliation.
- The validator is PR-controlled self-checking, not independent enforcement. Hosted runner images, SDK/linker contents, registries and action source/dependencies remain outside the pinning controls. PR-run attestation is not trusted-main release provenance.

**Disposition:** scoped current-head source/workflow review complete; exact-head CI green; one actionable workflow path-filter parity finding; independent review, ancestry reconciliation, protected-main enforcement and trusted-main provenance remain pending. Keep PR #199 draft/open.


## PR #199 native-artifact trigger coverage correction — 2026-12-09

- Re-fetched the live `.github/workflows/authority-native-artifact-builds.yml` at the PR branch head and compared its triggers with `rust-core-tests.yml`. The artifact workflow did not include either native C-probe glob; the earlier review note that only the Windows glob was absent was incomplete for the fetched live file.
- Added both `scripts/macos-*.c` and `scripts/windows-*.c` to both `pull_request.paths` and `push.paths` in the native-artifact workflow. The updated file was fetched again and verified to contain each glob in both trigger blocks.
- Change commit: `b19ba31e14c4623e6ad8c1d5875d0bbb19f3891a`. Workflow blob: `0a1776b39e0a46d4ac05c4942ff1517a560936df`.
- Exact-head workflow lookup for both `push` and `pull_request` returned no run for this commit at the time of verification. Therefore YAML/action validation, native builds and VSIX packaging have **not yet been rerun** for this correction. Do not treat the earlier #48128584830 run as validation of this newer head.
- PR #199 remains open/draft. Its declared-base compare is now 8 ahead / 1 behind (diverged); main compare is 519 ahead / 129 behind (diverged). GitHub mergeability currently reports false. Keep the branch stacked and do not merge/rebase without Git-enabled ancestry and resolved-tree review.
- Remaining review scope: expand/justify the inherited artifact trigger paths for Cargo/toolchain/extension packaging inputs identified in the prior PR review; obtain independent security review; verify protected-main and trusted-main provenance gates. This correction only closes the two native C-probe glob omissions.


## PR #199 inherited artifact workflow trigger coverage reconciliation — 2026-12-09

- Compared the current PR #199 artifact workflow with the earlier PR #140 native-artifact matrix workflow. PR #140's intended artifact validation surface included Rust manifests/lockfiles/toolchain and .cargo config, extension source/resources, package manifests/lockfile, VS Code ignore/config, README/changelog/license packaging inputs, and the artifact workflow itself.
- Expanded both PR #199 pull_request.paths and main push.paths to include **/Cargo.toml, **/Cargo.lock, **/rust-toolchain*, **/.cargo/**, src/**, resources/**, package.json, package-lock.json, .vscodeignore, tsconfig*.json, README.md, CHANGELOG.md, LICENSE*, both scripts/macos-*.c and scripts/windows-*.c, and both workflow files.
- Re-fetched the committed workflow at code head d54144c60e34631eb537b29fadfd7062b82c5871 (blob d3ecd7348de66dc4e4ab0681af9336e590e70f6a) and verified each intended filter appears in both trigger blocks.
- Exact-head pull_request workflow lookup returned no run for d54144c60e34631eb537b29fadfd7062b82c5871 at verification time. The prior exact-head successes predate these filter edits and do not validate this code head. Fresh CI is pending.
- This restores the broader inherited PR #140 trigger coverage and includes the two native C-probe globs. It does not close the separate independent review, ancestry/resolved-tree, protected-main or trusted-main provenance gates. Keep PR #199 open/draft.
## PR #199 Rust workflow trigger-input parity — 2026-12-12

- Rechecked PR #199 at source head `50a2c0e6ad9525112363fba2a9334af4838a16f7`. The two-commit delta from the prior reviewed head `5c5233bcaa6d253c25558fb6471a59df9840841e` removed duplicate `rust-core-tests.yml` entries from both artifact-workflow path lists and added the missing Windows native C-probe push trigger to Rust Core Tests. Exact-head Rust Core Tests #48537029522 passed all 9 jobs; Authority Native Artifact Builds #48537029474 passed validator, four native builds and VSIX packaging/archive checks; trusted-main attestation was skipped for the PR event.
- Found one remaining trigger-coverage asymmetry: Rust Core Tests still watched `core/loco-core/**`, native C probes and its workflow, but did not watch workspace Cargo manifests/lockfiles or root/toolchain `.cargo` configuration. A change to a root `rust-toolchain*` or `.cargo/**` input could run the native artifact workflow without the nine-platform test matrix.
- Added `**/Cargo.toml`, `**/Cargo.lock`, `**/rust-toolchain*` and `**/.cargo/**` to both `pull_request.paths` and main `push.paths` in `.github/workflows/rust-core-tests.yml`. The existing core source and macOS/Windows native C-probe globs remain.
- Correction commit: `bc2085ec0ad67a16db64a11eceeb8382a1f14065`; workflow blob `a4496a7f62599bd6df360377137e5442ee7bd923`. The workflow file change should trigger both Rust Core Tests and the artifact workflow's validator/build; exact-head run lookups are pending and prior green runs do not validate this correction.
- The artifact workflow continues to validate both YAML documents with recursive Ruby YAML parsing and quoted-key/flow fixtures. Both workflows use full-SHA action references, checkout credentials are disabled, Rust is pinned to 1.100.0 and Cargo commands use `--locked`. The validator remains PR-controlled and not an independent trust boundary.

**Disposition:** one further Rust CI input-trigger gap corrected; exact-head Rust nine-platform and native artifact/VSIX runs pending. Keep PR #199 open/draft pending fresh CI, independent security review and Git-enabled parent/resolved-tree reconciliation.

## PR #199 current-head workflow review refresh — 2026-12-15

- Re-fetched PR #199 and its live branch. Current docs-inclusive head is `f4fb1a19e9201c0cdf5659172d9c6c3e9d40aaf9`; the source/workflow correction is commit `bc2085ec0ad67a16db64a11eceeb8382a1f14065`, with the current head adding only this roadmap documentation update.
- Reviewed the four-commit unique delta since previously reviewed head `5c5233bcaa6d253c25558fb6471a59df9840841e`: Windows native C-probe push trigger, removal of duplicate artifact-workflow path entries, Rust Core Tests trigger coverage for Cargo manifests/lockfiles, rust-toolchain files and .cargo configuration in both pull_request and main-push blocks, and this documentation-only update.
- Confirmed the native artifact workflow path lists include the corresponding Rust/Cargo/toolchain/.cargo and extension packaging inputs, both native C probe globs, and both workflow files. The recursive Ruby YAML validator scans both workflow YAML documents; action references are full immutable SHAs, checkout credentials are disabled, Rust is pinned to 1.100.0, and Cargo test/build commands use `--locked`.
- Scoped review found no new direct workflow correctness defect in this delta. The path globs are intentionally broad and may run extra CI for unrelated Cargo manifests; this is a cost/noise tradeoff, not a correctness blocker. The validator remains PR-controlled self-checking, not an independent enforcement boundary.
- Exact-current-head Rust Core Tests [#48949697600](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48949697600) and Authority Native Artifact Builds [#48949697588](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48949697588) both ran on `f4fb1a19...` and ended **cancelled**. No exact-head green validation is established. The earlier green #48537029522/#48537029474 results validate the preceding `50a2c0e6...` head only and are not transferred.
- Formal reviews are author-associated COMMENTs only; no inline review threads or independent approval. PR #199 remains open/draft/non-mergeable. Keep it stacked; do not merge/rebase to main until ancestry, protected-main, independent review and trusted-main provenance gates pass.
