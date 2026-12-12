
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


## PR #143 scoped immutable action pin review — 2026-12-05

Re-reviewed PR #143 at workflow code head `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`. Its only unique path is `.github/workflows/authority-native-artifact-builds.yml`; the six external action references (checkout, Rust toolchain, artifact upload/download, Node setup, provenance attestation) use full lowercase 40-character commit SHAs. Retrieved each upstream `action.yml` at its exact pinned SHA successfully; this confirms the refs resolve, not that their full source/bundled dependencies are safe.

Exact-head Authority Native Artifact Builds [run #45589239943](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45589239943) passed all four native build/stage/upload jobs and the dependent VSIX packaging/archive-membership validation. The trusted-main attestation job was skipped as expected on a pull-request event; no claim is made that trusted-main attestation generation was exercised by this run.

Remaining gates:
- At the time of the initial manifest review, both checkout steps relied on the default `persist-credentials: true`. The follow-up below now explicitly sets `persist-credentials: false` on both pinned checkout steps in this PR branch.
- The Rust toolchain action is pinned, but its `toolchain` input is omitted and therefore follows moving `stable`; explicit compiler-version pinning is tracked separately in #152.
- Action manifest/ref inspection is not a complete source or transitive-dependency audit, and provenance attestation on main still needs trusted policy/verification review.

No defect found in the scoped immutable-reference replacement itself. PR #143 is one commit ahead / zero behind its declared base #141, with the PR head as merge base. This is a scoped workflow review, not independent supply-chain approval or merge authorization. Review comment #6200911461 records the re-review.


## PR #143 checkout credential follow-up — 2026-12-05

Re-review of the pinned native-artifact workflow found that its two `actions/checkout` steps still relied on the action's default `persist-credentials: true`. The workflow token is read-only, but leaving it in local Git configuration unnecessarily exposes that credential to subsequent PR-controlled build/package scripts.

Both pinned checkout steps now explicitly set `persist-credentials: false` in workflow commit `89b8fb9ae78b7b8832532b546e698e3be4d366e0`. This retains immutable action references while preventing checkout from persisting the token in Git configuration. Exact-head Authority Native Artifact Builds CI must pass after this change; the prior successful run is pre-fix and does not validate this correction.

Separate gates remain: the Rust toolchain action is pinned but defaults to moving `stable`; immutable action SHAs do not replace source/bundled-dependency review; and trusted-main provenance attestation has not yet been exercised under a protected-main trust policy.



## PR #143 current-head permission, action-pin and ancestry review — 2026-12-08

Reviewed `ci/pin-authority-workflow-actions` at live branch head `5385c688eb3abd14a39a61425b56d51de48bbc4d`; current workflow file blob is `1ab409349e2f0adcc84e6455af868392978df9bb`. The branch is five commits ahead / zero behind PR #141 head `171f3c3d4197b463135baf8fd0b018c39a2d3ec5`; its unique delta touches the authority artifact workflow and this security document. Current-main comparison is 501 ahead / 106 behind, diverged; do not infer mergeability with main.

The current workflow retains the parent PR #141 least-privilege boundary:
- Workflow-wide permissions are `contents: read`.
- Native build and VSIX packaging jobs explicitly retain `contents: read`.
- Only `attest-release-artifacts` receives `id-token: write` and `attestations: write`, and its condition requires both a push event and `refs/heads/main`.
- The attestation job downloads build/package artifacts; it does not rebuild them.
- All six external action references use full lowercase 40-character commit SHAs.
- Both checkout steps explicitly set `persist-credentials: false`, so checkout does not persist the read-only token in local Git configuration for later PR-controlled build/package scripts.

No new blocking defect was found in this scoped workflow review. PR #141 exact-head run #45588125878 passed the native build and VSIX packaging jobs, but it validates the parent before PR #143's action pin and checkout-credential changes. PR #143 run #47491495866 was cancelled on workflow-code head `48f2271547afc422a8faccff7a2c46f3c1b7aa89`; it is not a passing result. Earlier PR #143 green run #45589239943 predates the credential hardening. Fresh applicable CI for the credential-hardened workflow remains required.

Remaining gates:
- The Rust toolchain action is SHA-pinned but its `toolchain` input is omitted, so it still selects moving `stable`; explicit compiler pinning is tracked in #152 and the reconciled #187 stack.
- Resolving pinned `action.yml` manifests and refs does not complete an audit of action source, bundled code, transitive dependencies, runner images or build inputs.
- PR-event CI intentionally skips trusted-main attestation. A protected-main attestation and downstream structured-claim verification against the approved repository/ref/workflow/subject/digest policy remain unvalidated.
- PR #142 is a separate runtime-verification design PR, not an ancestor of PR #143. Its hybrid platform-signing plus provenance design remains a gate; the document itself says runtime launch must stay disabled until independent review and implementation exit criteria pass.
- PR #143 has owner-authored COMMENTED review submissions only; no independent approval or inline review threads were found.

Disposition: scoped current-head workflow review complete; no new blocking defect confirmed. Keep PR #143 draft/open pending fresh CI, independent action-source/dependency review, explicit compiler pin, trusted-main attestation/consumer verification, and deliberate stack/mainline ancestry reconciliation. No merge, close, branch deletion, or runtime capability enablement.


## PR #143 exact-current-head workflow refresh — 2026-12-12

- Re-fetched PR #143 at live head `b2f839cd8d3a27a324955797de896258f085b3a2`; the unique workflow change pins all 14 external `uses` references to lowercase 40-character commit SHAs. Both checkout steps set `persist-credentials: false`.
- Workflow permissions remain least privilege: top-level and build/package jobs use `contents: read`; only the `attest-release-artifacts` job has `id-token: write` and `attestations: write`, and that job is conditional on a push to `refs/heads/main`. The PR event correctly skips trusted-main attestation.
- Exact-current-head Authority Native Artifact Builds run **#48118319657** concluded failure because the macOS arm64 build job was cancelled. Linux x86_64, Windows x86_64 and macOS Intel build jobs succeeded; VSIX packaging and attestation were skipped because the matrix did not complete. This is not a green current-head validation. Earlier run #45589239943 passed four native builds and VSIX packaging but predates the checkout-credential hardening; it is not a substitute for the current run.
- The workflow still selects moving Rust `stable`; explicit compiler version is supplied only in later #152/#187 candidates. The workflow also has no YAML-aware action-pin validator; the child #144 validator was added separately but failed because it omitted checkout, and #145/#187 carry the corrected validator.
- Trigger filters remain narrow: only `core/loco-core/**` and the workflow file. They do not cover Cargo/toolchain/.cargo inputs or extension/package/VSIX inputs. Current #145/#187 candidates now carry expanded filters; #143 is not the complete integration target.
- Current live PR #142 head is `e28950e1c3bedbf3f6511faadcfbab3b0ffdfbb1`; compare #143 -> live #142 is 7 ahead / 4 behind, diverged at `0e61e1e4f4dab3a23940ba5c4f0f7efad563df2d`. The declared base SHA is stale; GitHub's mergeable=true flag does not replace ancestry/resolved-tree review.
- Existing reviews are author-associated COMMENTED; no independent supply-chain/security approval exists. Pinned ref resolution is not an audit of upstream action source, bundled dependencies, runner images or build inputs.

**Disposition:** scoped current-head workflow review refreshed; no direct defect in the SHA replacements or permission boundary. Current-head CI is incomplete due cancellation, and the branch is superseded by the #145/#187 child stack for validator, credential, path-filter and compiler/lock hardening. Keep PR #143 open/draft pending successful exact-head CI, stack ancestry reconciliation, independent action-source/dependency review and trusted-main attestation/consumer verification. No merge or runtime enablement is recommended.


## PR #143 exact-current-head refresh — 2026-12-12

- Re-fetched PR #143 at docs-inclusive head `ea0b75acbff3bcb6eb8ae55943b517f63db4bf41`. Its tip commit changes only this review document; the workflow source remains the pinned-action/credential-hardened version previously reviewed. It contains 14 external `uses` references, all lowercase 40-character commit SHAs. Both checkout steps set `persist-credentials: false`.
- Permission boundary remains least privilege: top-level and build/package jobs use `contents: read`; only the main-push-only attestation job receives `id-token: write` and `attestations: write`. The attestation job consumes artifacts produced by the same workflow run and does not rebuild them.
- Exact-head Authority Native Artifact Builds run **#48950313796** is present for this docs-inclusive SHA and was still `in_progress` at the latest poll. Do not mark current-head CI green until all four target builds and VSIX packaging finish successfully; PR-event attestation is expected to be skipped.
- Inherited integration gaps remain: the Rust action is commit-pinned but its `toolchain` input is omitted, so compiler selection follows moving `stable`; the workflow has no YAML-aware recursive action-reference validator; PR and main-push path filters cover only `core/loco-core/**` and this workflow, not Cargo/toolchain/.cargo, native C probes, extension/package/VSIX inputs; and the release build does not pass `--locked`. Later #145/#187/#199 branches contain portions of these improvements, but they are separate, ancestry-diverged candidates and are not integrated into this branch or main.
- Compared with current PR #145 head `1a750e3ed0eaa1c94a6914cc6d4e9949c7b8c2b6`, this branch is 11 ahead / 6 behind and diverged at `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`. Compared with current PR #187 head `8e56d4e8814c757f9210e8c05854b653b3d4d53a`, it is 20 ahead / 6 behind and diverged at the same ancestor. Do not infer integration or mergeability from PR metadata alone.
- Existing reviews/comments are owner-associated; no independent supply-chain/security approval exists. Full-SHA pins and resolved action manifests do not constitute a full source/bundled-dependency audit, runner image pin, or trusted-main provenance consumer verification.

**Disposition:** exact-head workflow/source review refreshed; no new defect in the SHA replacements, credential setting or job permission boundary. CI remains in progress; compiler, validator, trigger-scope and lockfile limitations remain. Keep PR #143 open/draft and do not merge until exact-head CI succeeds, the newer child stack is reconciled, and independent action-source/dependency and provenance review is complete.
