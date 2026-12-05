# LOCO Agent — Project Progress Tracker

**Last reconciled:** 2026-12-04  
**Canonical tracker:** This file is the source of truth for roadmap status, task ordering, acceptance criteria, dependencies, and estimates. Update it in the same PR whenever scope or task status changes.

## How to use this tracker

1. Before starting work, check this file and the linked PR/issue state.
2. Work only on the next unblocked task in the ordered plan unless a security dependency requires otherwise.
3. Every task must have an acceptance condition and evidence (tests, exact-head CI, review, or release verification).
4. Update the status, evidence, dependency, and estimate when work changes. Do not mark a task complete because code was submitted or a PR is mergeable.
5. A PR being CI-green is not equivalent to security acceptance or merge. Stacked PRs must be merged in dependency order after review.
6. Keep this tracker current in the same PR that changes the plan. Add a dated entry to the change log below.
7. Do not close a PR until its change is integrated or intentionally superseded and its dependent branches have been reconciled.

## Status definitions

- **Not started:** no implementation/design work yet.
- **Design:** requirements or architecture being specified; no accepted implementation.
- **In progress:** implementation or tests underway.
- **Submitted:** implementation exists in an open PR; validation/review incomplete.
- **CI green:** exact PR head passed its required CI, but review/integration may remain.
- **Partially complete:** meaningful evidence exists, but one or more exit criteria remain.
- **Blocked:** cannot safely proceed until a named dependency is resolved.
- **Complete:** all acceptance criteria pass, required independent review is recorded, integrated into the intended branch, and release/security limitations are documented.



## Repository-wide audit and reconciled delivery plan — 2026-11-26 (final repository-wide audit and completion baseline)

### Audit scope, confidence and live snapshot

This is a fresh repository-wide inventory and delivery-plan reconciliation on 2026-11-26. It includes the live default branch tree, canonical tracker, complete paginated branch-name search, complete PR REST pagination, open issue detail, exact-head dependency workflow runs and artifact inspection for the latest Azure candidate, selected PR metadata/reviews, and source inspection on the main and authority-protocol branches. It is not a line-by-line security review of all 145 open PRs; that is explicitly retained as the final independent secondary audit after implementation is complete.

- Repository: `Veeresh-11/Loco-Agent`; default branch: `main`.
- Live main tip at audit: `3fb4289dea837aa0f6590353c205c3d0f20bdd99`.
- Live branch inventory: **169 branches**.
- Complete PR inventory: **164 PRs** — **145 open**, **19 closed**, **12 merged** (the remaining 7 closed PRs are unmerged).
- Canonical tracker branch: `docs/project-progress-tracker`; tracker PR #148 remains draft/open and has not been merged to main.
- Two open product/security issues: [#74 macOS firmlink detection](https://github.com/Veeresh-11/Loco-Agent/issues/74) and [#82 platform authenticator adapters](https://github.com/Veeresh-11/Loco-Agent/issues/82).
- Main branch protection endpoint previously returned `protected:false`, `protection.enabled:false`, and required-check enforcement off. A fresh endpoint read in this pass was denied by GitHub integration permission (403); do not infer protection has changed. Governance remains a blocker until owner settings are confirmed and enforced.
- Selected review checks for #148, #150, #151, #162 and #166 show no independent review submissions in the retrieved review lists. This is not an all-PR review census. Author-authored commits/comments are not independent approval.
- The GitHub connector budget limited full diff/review/CI detail for every open PR. Inventory counts are complete from paginated REST reads; detailed evidence is sampled on active delivery chains. Every open PR must be classified again in the final secondary audit before closure or deletion.

### Mainline reality and current product baseline

The live `main` tree still contains the original TypeScript VS Code extension, compiled `out/` artifacts/source maps, npm manifest/lockfile, and older product/security documentation. It does **not** contain `core/loco-core`, Rust authority runtime, current canonical tracker, or the newer artifact/provenance workflows. `src/extension.ts` on main still directly creates/uses the TypeScript `LOCOAgent`; it does not perform the intended Rust authority startup/registration path.

The protocol v2/v2.1 stack is present on separate branches. The inspected authority binary on `impl/authority-approval-protocol-v21` still contains the v1 protocol path and branches to v2/v2.1 handling only when the incoming protocol version says 2.0 or 2.1. These are component branches; production activation and normal user work have not been cut over.

Main `README.md` still describes “auto-apply patches” and claims “Ready for production deployment”. These statements are inconsistent with the documented disabled/controlled security status and should be corrected before release. Main `package.json` retains TypeScript-ESLint v6, `@vscode/vsce@^3.7.1`, and `uuid@^9`; the checked-in lockfile root metadata has stale/extra root entries (including axios and jest-util) compared with the manifest. The historical npm audit counts in old PRs are baselines only; the current production manifest+lockfile must be freshly audited immediately before dependency promotion and release.

### Confirmed current findings

1. **Governance and tracker are not integrated.** #148 remains draft on a tracker branch; main is not protected by enforced required checks/review in the observed branch API response. The tracker must be accepted and merged early after its scope/order is agreed; protection must be set before production integration.
2. **Dependency remediation remains candidate-only.** PRs #155–#166 hold diagnostic and remediation workflows. No production dependency manifest/lockfile promotion has been accepted. TypeScript-ESLint v7 (#161) and v8 (#162) are alternatives, not cumulative updates. The v8 branch's exact head `198645acb8639362c28032387044ff9ace5b930b` passed Node 20/22 TypeScript CI and related lockfile workflows; its candidate audit artifact still contained 23 records (17 high, 5 moderate, 1 low), so it is not accepted. The semver-safe candidate #163 exact run #45797728997 succeeded and produced 5 records (2 high Azure and 3 moderate tooling), while #165's exact run #45794905621 passed its Node 20/22 matrix and left two high Azure records with its candidate overrides. Both are candidate artifacts, not promoted production dependency state.
3. **PR #166 now has exact-head green candidate CI, but audit is not clean.** Corrected workflow commit `6025b8ffed313db2828161687c5359a38bf2b814` passed exact-head run [#45801230999](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45801230999). Node 20.20.2 and Node 22 clean installs, compile, Jest (38 tests), lint and VSIX packaging all passed. Candidate lock graph places `@azure/identity@4.13.0` and `@azure/msal-node@3.8.10` beneath `@vscode/vsce`, with Identity engine `>=20.0.0` and MSAL engine `>=16`. Fresh audit artifact #15108115415, SHA-256 `870c0e123bce8476f8d2e60820d8ff8dbc8b43f85936a9acd91109a673b92a76`, reports **3 moderate records, 0 high, 0 critical**: Azure Identity (via MSAL Node), MSAL Node (via uuid), and uuid (`uuid@8.3.2`, advisory range <11.1.1). This does not clear all advisories. #166 remains draft/open; no independent review submitted; production manifests remain unchanged.
4. **Azure 4.13.0 is a plausible candidate, not a release acceptance.** The published Azure Identity 4.13.0 manifest uses MSAL Node ^3.5.0 and Node >=20. The candidate run proves lock metadata and project checks for LOCO's current workflow, but still needs API/call-site compatibility tests, fresh complete audit after uuid remediation, and independent dependency review. Do not promote overrides simply because their CI passes.
5. **Native filesystem security is partially implemented, not certified.** Linux/Windows platform runs and native probes are recorded in the workstream history; supported kernels, filesystems, OS versions, FFI ABI, mount/reparse behavior, races, post-open verification and failure semantics still need a bounded explicit support matrix and independent review. macOS firmlink issue #74 remains open; do not treat `SF_NOUNLINK`/generic `sunlnk` as `SF_FIRMLINK`. If a deterministic native firmlink proof cannot be established, affected configurations must remain explicitly unsupported/fail-closed.
6. **Approval binding is not authenticated human presence.** #149–#151 provide design, challenge binding and v2.1 components. Issue #82 remains open for platform-backed authenticator assertions, user presence/user verification, app/RP identity, nonce and action digest verification, enrollment/recovery/revocation, remote/headless behavior, and independent review. A challenge binding check alone is not authenticated approval.
7. **Production authority integration is still missing.** #128–#138 and #149–#151 provide native registration, DTO, session, client, handler and challenge components on separate stacks. #139 records the integration gap: activation, task execution, reads/disclosure, writes, patch actions and commands still are not routed through Rust authority on main. Process-local registry handles are identifiers, not OS capabilities or authentication. Integration must register/capture/revoke natively and fail closed if authority startup, protocol negotiation, IPC or verification fails.
8. **Controlled writes and command execution are not production-ready.** Existing design/prototype PRs #22–#25 and surrounding roadmap work do not prove full implementation. No write/command capability is enabled until native filesystem acceptance, Rust authority production cutover, authenticated approval, bounded policy, rollback/recovery, output/time/cancel controls and adversarial integration tests have passed.
9. **Artifact build is not artifact trust.** #140–#147 and #152–#154 provide platform build, action pinning, provenance/verification design and package-boundary work in draft branches. Build success alone does not verify trusted-main provenance. Need a verifier that validates provenance/attestation against trusted policy and exact executable digest, signing and protected installation by platform, no unsafe PATH/workspace/temp/env fallback, race-resistant launch binding, SBOM/license checks, and independent review.
10. **Legacy product branch chain is not mainline.** #6–#8 represent a validated-feature/retrieval/path-test chain, but remain open, old and separate from current main. Review provider streaming/fallback, RAG retrieval/evaluation/deduplication, patch preview/rollback and Extension Host behavior; transfer only the changes that pass current requirements and tests.
11. **No release-ready claim is supported.** Current main's README production statement and auto-apply wording must be corrected. End-to-end tests, packaging integrity, signing, trust verification, upgrade/uninstall/rollback and final reviewer sign-off remain required.

### Delivery sequence — existing TODO scope only

Small security fixes, correctness corrections, compatibility improvements, test coverage, CI hardening and documentation updates required for the existing acceptance criteria stay in this release. Large new workflows, providers, broad autonomy, new UI/product directions or generalized remote execution are deferred to a next-version backlog.

| Order | Workstream | Primary PR/issue families | Current status | Remaining estimate (working days) | Completion gate |
|---:|---|---|---|---:|---|
| 0 | Repository governance + canonical plan | #148; #167; main protection | **In progress — README correction submitted; admin governance and independent review remain blocked** | 1–2 | Confirm branch protection/rules; require independent review and exact CI checks; obtain independent review and merge accepted tracker #148; merge README correction #167 after exact-head validation/review; verify clean main CI. |
| 1 | Dependency and package hygiene | #155–#171; especially #155–#171 | **PR #171 PR-workflow privilege-boundary finding remediated; exact-head Node 20/22, packaging, archive fixture, root/tool audits and candidate workflows pass; independent review and dependency/release gates remain open** | 2–5 | Candidate evidence remains valid for the inspected head: separated root/tool lockfiles; Node 20/22 app checks; Node 22 packaging; `.vscodeignore` positive/negative, dotfile, negation and nested path archive assertions; zero-finding root/tool candidate audits. Security finding/remediation: PR-triggered `commit-validated-lockfiles` job granted `contents:write` and `actions:write` to a workflow definition supplied by the PR head and injected `github.token`; same-repository-head filtering was not a trust boundary. Removed the entire write-back/dispatch job in commit `a57073ec581cd15ff022c63429f7c760fe1ef709`. Rechecked workflow head: only top-level/job-level `contents:read` permissions remain; no `actions:write`, `GH_TOKEN`, explicit `github.token`, branch push or workflow dispatch. Exact-head validation passed: isolated VSCE package/fixture/audit run #45943142803, TypeScript CI #45943142807, Azure/MSAL #45943142796, npm audit #45943142833, lockfile reconciliation #45943142868, UUID-removal #45943142799, semver-safe #45943142760, and TypeScript-ESLint v8 #45943142889. Remaining after remediation: independent dependency/API review of minimatch 11.0.9 against VSCE's declared `^10.2.6`; upstream VSCE tests; Azure provider token acquisition/refresh/error/cancellation regression; explicit Node 22 packaging policy; SBOM/license and release acceptance. |
| 2 | Native filesystem acceptance | #33–#78, #100–#121; #74 | **Partially complete — PR #112 retains bounded macOS/Windows evidence; follow-up Windows identity review rejected all-zero FILE_ID_128 sentinel; exact-head Rust/contract validation running; OBJ_DONT_REPARSE contract and independent native review still block acceptance** | 4–8 | Close platform API findings; prove or constrain macOS firmlink handling; exact Linux/Windows/macOS tested OS/filesystem/version matrix; validate races, mount/reparse and post-open object identity; fail-closed tests; independent native security review. |
| 3 | Rust authority transport, registration and read-only snapshots | #91–#99, #128–#139 | **Component stacks; no mainline cutover** | 4–7 | Reconcile the protocol stack; package/start Rust sidecar safely; TS client with versioned IPC; registration/capture/revoke; session and snapshot freshness; malformed IPC, replay, cancellation, teardown and stale-handle tests; no TS privileged bypass. |
| 4 | Authenticated approval | #15–#21, #79–#90, #149–#151; #82 | **Binding prototype only** | 4–8 | Platform-specific OS user presence and assertion; nonce + app/RP identity + exact action digest; Rust verification; same-user threat model; lifecycle/recovery/revocation; monotonic time and bounded store/DB; fail closed; independent review. |
| 5 | Controlled writes and bounded patch application | #22–#25 plus native/authority/approval dependencies | **Not complete / disabled** | 4–7 | Handle-relative replace/write, bounded strict diff grammar, immediate target identity/freshness check, atomicity and recovery, no arbitrary path fallback, authenticated approval, audit event, race/failure tests. |
| 6 | Command execution policy and authority enforcement | #20–#24 and #94–#99 plus integration follow-ups | **Not complete / disabled** | 3–6 | Rust-enforced executable identity, argument/env/cwd allow policy, no shell interpolation, time/output/stream/cancel limits, approval and audit; prove TS cannot bypass. |
| 7 | Python AI service and bridges | Existing roadmap priority 6/7; related TS/Rust bridge | **Pending** | 3–6 | Minimal existing-provider/RAG/evaluation contract; bounded process lifecycle, backpressure, cancellation, input/output schemas; integration tests. Defer new service workflows. |
| 8 | End-to-end security, product and platform validation | #6–#8; #112–#147; all integration stacks | **Component tests only** | 4–8 | Full VS Code flows; supported OS matrix; provider streaming/fallback/RAG/patch preview; privilege bypass scan; adversarial IPC/filesystem/approval/write/command tests; install/upgrade/uninstall/rollback. |
| 9 | Release readiness and primary security review | #140–#154 plus release docs | **Not ready** | 3–6 | Reproducible builds; trusted provenance verification; signing/notarization/protected install; SBOM/licenses/dependency scan; package contents; supported-platform claims; independent code/security review and release notes. |
| 10 | Secondary branch/PR audit and cleanup | All remaining branches and PRs | **Must occur after orders 0–9** | 3–6 | Independent reviewer inspects final main and every branch/PR for unique commits, ancestry, unmerged changes, review threads, CI and security. Classify each PR as integrated, transfer, superseded, rejected or retain; close/delete only after recording destination commit/reason. |

**Effort estimate:** 33–63 working days of primary implementation/integration/release work plus the secondary audit included above, assuming one primary engineer, focused scope, available test runners and no major redesign. The estimate excludes unpredictable external review turnaround, platform hardware/host limitations, signing account setup, marketplace approval and remediation discoveries. Calendar time can extend to roughly 8–14 weeks with one engineer and external waits. This replaces the older 43–88 day / 9–16 week broad estimate because the current plan explicitly avoids major new-version features and groups duplicate candidate/stack work rather than treating every PR as additive.

### Merge and branch-consolidation strategy

The target is one authoritative `main` containing all accepted existing-TODO work, with every retained branch either merged or explicitly marked as a deliberate temporary exception. “Main ahead of all existing branches” is a final cleanup condition, not a reason to force-merge unrelated histories.

1. Protect `main` before implementation merges: required CI, at least one independent approving review for security-sensitive changes, stale-approval dismissal on new commits, no direct pushes, restricted bypass, and signed/reproducible release gate as appropriate.
2. Merge in dependency order, not PR-number order. The dependency chain for current package candidates is #155 -> #156 -> #157/#158 -> #159 -> choose #161 **or** #162 -> #163 -> #164 -> #165 -> #166, with the final winner determined by fresh combined audit, runtime/package compatibility, review and lockfile correctness. Some candidates may be superseded rather than merged. Do not merge both ESLint v7 and v8 alternatives.
3. Complete filesystem support gates before enabling any privileged workspace write. Complete authority registration, snapshot path, protocol and IPC before approving runtime operations. Complete authenticated approval before writes or commands.
4. Integrate Rust protocol v2/v2.1 as an explicit supported version with downgrade/fallback policy. Do not assume separate DTO/client/handler branches are one coherent stack until their merge bases and exact tree are reconciled.
5. After each merge, run CI on the resulting main SHA, inspect the merge diff, rerun relevant platform/security tests and update this tracker. Do not bulk-merge draft PRs.
6. The final main branch must contain every accepted required commit. For each remaining branch, compare its full ancestry and diff with final main. A branch can be closed/deleted only if its unique changes were integrated/transferred or explicitly rejected and the decision is recorded. If a retained branch has unique needed work, main is not yet final.
7. Do not use force pushes to manufacture an “ahead of all branches” appearance. Merge or cherry-pick accepted unique commits, reconcile branch bases, and close branches only after secondary review.

### Mandatory security, code-review and release checklist

A feature is not done until all applicable gates are evidenced:

- Static analysis, type checking, test suite, lint, dependency audit and secret scan on the exact final commit.
- SAST/dependency/SBOM/license review, pinned GitHub Actions, least-privilege workflow permissions and provenance verification.
- Rust unsafe/FFI review, ABI assertions, memory/size bounds, error mapping and malformed input testing.
- IPC framing, schema/version negotiation, peer identity, replay, request caps, timeouts, cancellation, child process lifetime and teardown tests.
- Filesystem path traversal, symlink/reparse/firmlink, mount crossing, hard-link/special-file, TOCTOU, rename/replacement races, file identity, partial reads, and unsupported-filesystem fail-closed behavior.
- Approval challenge replay/expiry/rollback, OS user presence, binding to exact action+snapshot, revocation and cross-process persistence.
- Writes/patches: strict input grammar, handle-relative operation, no unintended overwrite, rollback/recovery and audit trail.
- Commands: fixed executable policy, arguments without shell interpolation, bounded environment/cwd, output/time limits, cancellation and approval.
- Platform package contents, executable digest launch binding, signing/notarization or protected install, upgrade/uninstall/rollback and VS Code Extension Host end-to-end validation.
- Independent reviewer (not the author) signs off sensitive code and final mainline. Record accepted residual risks and exact supported platform versions. Do not state “secure” or “production-ready” as an absolute guarantee; describe residual constraints.

### Secondary audit — scheduled by phase, not background job

The secondary audit is a required final project phase (order 10), to start only after orders 0–9 are complete and release candidate is frozen. This is not a scheduled recurring automation. Use an independent reviewer who did not author the implementation. The reviewer must inspect final main and all remaining PRs/branches, compare ancestry/diffs and unique commits, inspect CI/reviews/thread resolution, workflows/permissions, package and lockfiles, secrets, native FFI/filesystem/IPC, approval/replay, launch verification, privilege boundaries and docs. Record a disposition for every remaining PR/branch:
- **Merge** — unique required changes validated and integrated.
- **Transfer/cherry-pick** — useful commits moved to the final integration branch with destination SHA.
- **Close as superseded** — complete change is contained in another accepted PR/main.
- **Close as not planned** — outside agreed release scope, with rationale.
- **Retain temporarily** — named dependency/review is still outstanding, with owner/exit criteria.

Only after that classification may unwanted PRs be closed and branches deleted. Final audit then re-runs all gates on final main and records main SHA, complete PR/branch inventory, every closure/deletion reason, independent reviewer sign-off and documented residual risks.

### Release-scope guard

Keep in this release: fixes to existing requirements, dependency/vulnerability remediation, compatibility, platform correctness, security, tests, CI, packaging, documentation and integration necessary to make existing TODOs actually work. Put new providers, general autonomous coding, new UI/product workflows, remote authority mode, broad new filesystem support, multi-workspace concurrency expansion and other substantial capabilities into a next-version backlog. A newly discovered small hardening change is in scope when it closes a security or correctness gap in an existing task; large capability growth is not.

### Audit limitations

This repository audit reconciles the full branch and PR counts and inspects important live source/evidence, but it is not the final independent line-by-line review of all 145 open PRs. The connector could not retrieve every branch tip/PR diff/review/CI artifact within the single-pass call budget, and the branch-protection endpoint was denied on the latest attempted read. The final secondary audit is the explicit mechanism to close these gaps. No PRs were merged or closed, and no branches were deleted in this reconciliation.


## A. Security-core workstream — snapshot, authority and approvals

**Status:** meaningful components exist in draft branches, but no production authority cutover or authenticated approval is complete.

| Item | Task | Current status | Confirmed implementation / evidence | Remaining work / acceptance |
|---|---|---|---|---|
| A1 | Snapshot-bound action digest / approval binding contract | **Prototype/design; not accepted production approval** | Approval digest and snapshot-contract components exist in earlier security branches. | Canonical cross-language serialization; target identity/freshness; tampering, stale-state and action-mismatch tests. |
| A2 | Trust boundary / human approval design | **Design only; implementation blocked** | `APPROVAL_TRUST_BOUNDARY.md` separates trusted display, OS-owned authentication and Rust verification; UI click is not consent proof. | Independent review and platform-capability decision before implementation. |
| A3 | Process-local workspace registry | **Implemented in draft #130; unmerged** | 16-workspace cap; opaque 32-byte random handles; owns adapter/root handle; bounded capture/revoke APIs. Handles are lookup identifiers, not OS capabilities or authentication. | Fresh exact-head CI; concurrency/lifetime design; connect actual factory/protocol; revoke on process teardown. |
| A4 | Native workspace adapter factory | **Implemented in draft #131; unmerged** | Explicitly selected root and retained native root handle are passed into adapter; constructor success is not approval or execution permission. | Verify admission/lifetime; connect registry and protocol; native API independent review. |
| A5 | Protocol v2 registration/capture/session | **Components in #132–#138; not production path** | Strict DTOs, session ordering, request-ID uniqueness/budget, handlers, TS client, adversarial tests and portable-path parity exist on separate draft branches. Inspected binary still declares v1.0. | Integrate one executable/client pair; explicit v1/v2 negotiation; native registration/capture/revoke; exact-head full CI. |
| A6 | Registration-bound approval challenge issue/consume | **Binding implementation in #149–#151; not authenticated approval** | #150 atomically inserts registration digest with challenge; #151 adds v2.1 DTOs/handlers and lifecycle wiring. Challenge success is binding verification only. | Reconcile bases; fresh CI; preserve atomic consume/replay, revocation, process epoch and stale snapshot behavior; no human-approval claims. |
| A7 | Adversarial lifecycle/IPC/replay tests | **Component tests exist; historical CI only** | #137/#151 cover malformed DTOs, duplicate IDs, consume/replay, revocation, stale capture, re-registration and concurrent challenge consumption on recorded heads. | Rerun current heads after integration; add shutdown/EOF, time rollback, cancellation, concurrent captures and integrated-binary/TS-client coverage. |
| A8 | Platform authenticator and independent review | **Blocked; issue #82 open** | API survey only; no accepted cross-platform authenticator assertion. | Same-user attacker model; supported OS/version matrix; OS-owned user presence; nonce/app identity/action digest verification by Rust; credential lifecycle; fail-closed behavior; independent review. |

**Security-core completion rule:** A3/A4 component code and A5/A6/A7 test coverage are not completion. No privileged operation is enabled until A8 and runtime integrity are accepted.

## B. Platform filesystem and snapshot workstream

**Status:** narrow platform-specific prototypes exist. Do not claim universal filesystem or OS support.

| Platform / item | Current status | Evidence boundary | Acceptance still required |
|---|---|---|---|
| Shared request/path contracts | **Prototype; tests exist** | #29–#32/#45–#50/#138 provide strict requests and cross-language portable path cases. | Keep lexical checks separate from native handle authority; integrated TS/Rust conformance fixtures. |
| Linux snapshot | **Narrow tested environments** | #33–#43/#62–#63 and #71/#72/#116/#118/#121 cover openat2, bounded reads, mutation/race, special files and tested mount boundaries. | Exact supported kernel/filesystem matrix; short-read/malformed input; mount crossing and root identity; reject unsupported network/FUSE cases unless proven. |
| Windows snapshot | **Prototype plus selected ABI/filesystem test evidence** | #47/#52/#53/#64–#67/#70/#114/#117/#119/#120 cover retained roots, FFI, NTFS, volume/reparse and sharing cases. | Resolve `OBJ_DONT_REPARSE` and post-open semantics, FFI ABI and architecture support; exact NTFS/Windows support list; independent review. |
| macOS APFS / descriptor-relative snapshot | **Partial implementation; bounded support only** | #54/#68/#69/#73/#100–#112 and intermediate #113–#121 carry native probes and matrices. | Exact supported OS/architecture/runner policy; current-head matrix; nested mappings/race semantics; independent review. |
| Firmlink traversal | **Blocked — issue #74 open** | Hosted runner reported `ATTR_CMN_FLAGS=0x00100000`, not documented `SF_FIRMLINK=0x00800000`; `SF_NOUNLINK` / generic `sunlnk` are not equivalent. XNU audit and no-firmlink path observations are not proof of an authoritative entry signal. | Prove supported parent-handle-relative pre-open signal and deterministic denial, or explicitly mark configuration unsupported/unverified; never accept unrelated flags. |
| Native filesystem API review | **Static/source review completed; not certification** | `NATIVE_FILESYSTEM_API_REVIEW.md` records Linux, Windows and macOS findings and required tests. | Remediate each finding; test exact APIs/OS/filesystems; document unsupported cases; independent platform review. |
| Cross-platform CI fixtures | **Significant PR stack; not in main** | #112 and #113–#121 include hosted OS/mount/filesystem fixtures; some were merged only into intermediate branches. | Reconcile dependency graph, rerun exact current heads, integrate only after issue #74 and native review have an accepted outcome. |

**Boundary:** read-only snapshot acquisition does not imply safe writes, execution rights, authenticated approval or general filesystem support.

## C. Runtime packaging and provenance workstream

**Status:** build/package and workflow-hardening components exist; authenticated runtime verification and launch remain disabled.

| Item | Current status | Evidence | Remaining work |
|---|---|---|---|
| Production integration gap | **Documented, unresolved** | #139 says activation does not instantiate `RustSidecarClient`; regular task path does not register workspace through Rust and file/shell/patch operations are not authority-routed. | Integrate and prove actual live path; documentation alone does not close the gap. |
| Native build matrix | **CI prototype** | #140 builds Linux x64, Windows x64, macOS arm64 and Intel artifacts and stages them for VSIX. | Refresh exact head; verify artifact identity, platform target and package content. |
| Provenance | **Workflow implementation; trusted-main evidence not verified** | #141 splits trusted-main attestation and scopes `id-token:write` / `attestations:write` to that job. PR event intentionally skips attestation. | Trigger trusted-main/release run; verify five subjects (four executables + VSIX) and trust policy independently. |
| Action/toolchain pinning | **Candidate implementation** | #143–#145 pin action SHAs and validate; #152 pins Rust; #153 adds Cargo lockfile / locked build. | Recheck current heads and upstream action code/transitive dependencies; record runner/SDK/linker drift; SHA-format checks are not source security review. |
| Runtime verification | **Architecture decision only** | #142 proposes hybrid code signing plus provenance; #147's normalized evidence object is caller-constructible, not cryptographic proof. | Implement maintained verifier, signed/trusted policy, trust-root lifecycle, exact package-member verification and same-file launch binding; tamper tests and independent review. |
| VSIX package boundary | **CI candidate / historical pass** | #154 has assertions preserving entrypoint/manifest/four binaries and excluding Rust/dev-source duplication; recorded pass was for an earlier head. | Current-head rebuild/archive inspection; runtime dependency/license/SBOM review. |
| Dependency remediation | **Candidate-only; not resolved** | #155 initial audit found 32 records; #164 candidate recorded five remaining; #165 targets glob/minimatch and its latest run failed before checks. | Fix #165 workflow; choose one TS-ESLint major path; review API callers; production lockfile from manifest; fresh audit and independent dependency review. |
| Repository governance | **Blocking** | Main branch API reports protection disabled and required checks off. | Configure main rules, required checks/reviews, restrict bypass, then verify protection state by rereading settings. |
| Signing/install trust | **Not implemented/evidenced** | Runtime decision requires Authenticode, Developer ID/notarization or Linux protected installation. | Establish identities, signing/notarization, revocation/update policy, exact-file verification and install/upgrade/rollback tests before launch. |

**Disabled until gates are met:** production sidecar launch, workspace writes, patch apply, shell/command execution, approval grants and execution tokens.

## D. Product integration and release roadmap

| Priority | Workstream | Current status | Acceptance / dependency |
|---:|---|---|---|
| D1 | Controlled Rust workspace writes | **Not implemented as accepted production capability** | Snapshot + native handles + authenticated approval + runtime trust; bounded patch grammar, immediate target revalidation, safe replacement/recovery, audit and adversarial tests. |
| D2 | Rust authorization and command execution | **Policy prototype; production executor absent/disabled** | Rust-only allowlists for executable/args/env/cwd; timeout, cancellation, output bounds, audit; no TS bypass; independent review. |
| D3 | Python AI service extraction | **Pending** | Minimal versioned service contract for existing provider/RAG/evaluation responsibilities; bounded lifecycle/backpressure/cancellation; package and test; no model-output trust. |
| D4 | TypeScript production integration | **Component migrations only; live path remains outside Rust** | Start verified authority only after runtime trust gate; actual registration/capture; migrate workspace/process/disclosure paths and retire direct privileged bypasses. |
| D5 | Full product end-to-end | **Not accepted/demonstrated** | Complete VS Code workflow; provider fallback/streaming/retrieval/evaluation and safe modification; privacy/permission/adversarial tests; Extension Host smoke tests. |
| D6 | Packaging/release | **Not release-ready** | Trusted provenance/signing, SBOM/license/audit, exact package boundary, install/upgrade/uninstall/rollback, release docs and independent sign-off. |

**Legacy feature stack:** #6–#8 remain open non-draft PRs; #1–#5 were closed unmerged. Evaluate them separately for streaming/provider behavior, retrieval baseline/dedup, patch preview/rollback and Extension Host validation. Do not merge stale ancestry without reviewing diffs and exact current checks.

## E. Immediate execution queue

The queue is ordered by dependency. Work only on the first unblocked item, and parallelize only tasks that cannot change downstream security assumptions.

| Order | Task | Status now | Action / exit evidence |
|---:|---|---|---|
| E0 | Repair #165 exact-head CI failure and validate persistent dependency overrides | **Complete as candidate validation; audit still has two high Azure findings; no production promotion** | Exact-head run [#45794905621](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45794905621) completed successfully on `562bad242a10ce0dadddfa980441dd8572a4d943`: candidate lock generation, Node 20/22 clean installs, installed patched glob/minimatch assertions, compile, 38 Jest tests, lint, VSIX packaging, original-manifest byte comparison, persistent override re-generation and clean install all passed. Artifact [#15105160202](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45794905621/artifacts/15105160202), SHA-256 `680061250326f4f0ee30fcd88c33785e79d05ca6e97a2d8bdf2fca6e3d86644a`, inspected locally. Lock entries include `@vscode/vsce` nested `glob@14.0.6` and `minimatch@11.0.9`; `@typescript-eslint` nested minimatch `11.0.9`. `npm audit` still reports 2 high package records: `@azure/identity` and `@azure/msal-node` (MSAL advisory GHSA-xcx6-jx8p-x3h5); no moderate/critical/low. Therefore this is a successful candidate validation, not a clean security audit. Keep #165 draft; production manifest/lockfile unchanged; do not promote until Azure remediation and independent review are complete. |
| E1 | Close dependency candidate set #155–#166 | **In progress; #165 tooling candidate passes; #166 exact-head CI passes with three moderate advisories; #168 UUID remediation candidate running; no production promotion** | PR #160 exact-head run [#45795664888](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45795664888) passed Node 20/22 installs, compile, 38 Jest tests, lint and VSIX packaging, but its audit has 8 records (6 high, 2 moderate) and `@azure/identity@4.14.1` / `@azure/core-process@1.0.0` declare Node >=22; do not accept as Node 20-compatible. PR #162 v8 lockfile is committed in [1651f1f4e3819c5c9050333e37f524e8f8721251](https://github.com/Veeresh-11/Loco-Agent/commit/1651f1f4e3819c5c9050333e37f524e8f8721251); on final head `198645acb8639362c28032387044ff9ace5b930b`, TypeScript CI [#45797225344](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797225344), lockfile reconciliation [#45797225002](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797225002), Azure/UUID workflow [#45797225381](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797225381) and candidate workflow [#45797224927](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797224927) passed. Artifact [#15105571451](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797224927/artifacts/15105571451) audit: 23 records (17 high, 5 moderate, 1 low). PR #163 semver-safe audit workflow syntax fixed in `c14f500eef2c05d62ea975a010c9ff05d87214f1`; exact-head run [#45797728997](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797728997) passed Node 20/22 installs, compile, Jest, lint and VSIX packaging. Its artifact [#15105318222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797728997/artifacts/15105318222), SHA-256 `56cf7b652d3ed95fe4816ad2420fc0a8e6324a92b31f4202cbea1740d1cdf8fb`, confirms semver-safe lockfile candidate audit reduced to **5 records (2 high, 3 moderate; 0 low/critical)**: high `@azure/identity` and `@azure/msal-node`; moderate `@vscode/vsce`, `glob`, and `minimatch`. Candidate resolves `@vscode/vsce@3.9.2`, root `brace-expansion@1.1.22`, root `glob@13.0.7`, root `minimatch@11.0.9`, but nested `@vscode/vsce`/glob minimatch remains 10.2.6. PR #164 candidate run [#45768809831](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45768809831) had the same 5-record audit after temporary brace-expansion override. PR #165 exact-head candidate run [#45794905621](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45794905621) has only 2 high Azure records after temporary glob/minimatch overrides, but its candidate changes are not production-persisted and require independent compatibility review. PR #166's later exact-head run [#45801230999](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45801230999) passed Node 20/22 installs, compile, 38 Jest tests, lint and VSIX packaging. Its artifact [#15108115415](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45801230999/artifacts/15108115415) reports 3 moderate records (Azure Identity, MSAL Node and uuid@8.3.2), with no high/critical/low. New draft PR #168, stacked on #166 at head `119a45ba43178c94448f8babdeb8ca8537391525`, tests a scoped `@azure/msal-node` -> `uuid@11.1.1` candidate override; exact-head run [#45805156426](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45805156426) is in progress (candidate job started; Node 20/22 checks, lock graph persistence and fresh audit not yet reported). The override is a major-version transitive change and is not accepted without API compatibility evidence, full exact-head CI, fresh audit artifact and independent dependency review. Keep #155–#168 draft/open; production manifest/lockfile unchanged. |
| E2 | Establish main governance and tracker/product accuracy | **Partially complete — README correction PR #167 opened; branch protection/rulesets and independent review remain unresolved** | Repo-level rulesets endpoint returned an empty array; branch-protection detail endpoint returns 403 to this integration. Request owner/admin confirmation of org-level controls and configure required checks/reviews; obtain independent review and merge tracker PR #148; validate and merge README PR #167; run CI on the resulting main SHA. |
| E3 | Fresh exact-head verification of native/protocol stacks | **Partially refreshed; full refresh outstanding** | Recheck #112, #128–#138, #140–#154 (especially #130/#131/#135–#138/#141–#147/#150/#151/#152–#154). Record head/base SHA, exact run/job status, review threads and parent stack; rerun on moved heads. |
| E4 | Native filesystem acceptance | **Blocked by #74 and Windows API caveats** | Resolve firmlink proof or narrow macOS scope; settle Windows `OBJ_DONT_REPARSE`, ABI and post-open checks; close Linux/Windows/macOS static-review findings; fresh native matrix and independent review. |
| E5 | Integrate Rust workspace registry, adapter and read-only protocol | **Unmerged component stacks** | Reconcile #128–#138 and #149–#151 in DAG order; merge minimal required components; align protocol binary/client; test actual registration, bounded capture/revoke, malformed IPC, stale/replay/re-registration and teardown in integrated executable. |
| E6 | Authenticated platform approval | **Blocked / issue #82** | Prototype platform APIs, threat model, user presence, challenge binding, credential lifecycle, fail-closed unsupported targets, Rust assertion verification and independent reviewer acceptance. |
| E7 | Trusted runtime verification and sidecar lifecycle | **Design/build only** | Trusted-main provenance; verifier and trust policy; platform signing/install integrity; exact executable digest/no replacement gap; no fallback; process/IPC lifecycle and adversarial launch tests. |
| E8 | Production TypeScript cutover and bypass retirement | **Not started as complete cutover** | Wire verified sidecar from activation; route sensitive read/write/process/disclosure paths through Rust; remove direct TS bypasses; Extension Host tests across supported platforms. |
| E9 | Controlled writes and commands | **Disabled / not production implemented** | Only after E4–E8: native handle-relative mutation, fresh snapshot checks, authenticated approval, policy-bounded commands, audit/rollback/cancel/output limits. |
| E10 | Python extraction and existing product workflows | **Pending** | Extract existing scope only; integrate, package and test already-planned workflows. Defer new major features. |
| E11 | Release hardening and secondary audit | **Deferred until E0–E10 complete** | Freeze candidate; independent code/security/dependency/provenance review; rerun complete CI and release checks; then audit every PR/branch and close/delete only proven superseded/unwanted refs. |

**Branch merge and cleanup policy**

- Merge accepted PRs into one integration chain in dependency order using the exact current head SHA; never bulk-merge the stack or merge children before parents.
- After each merge, run CI on the resulting mainline commit, rerun affected platform tests, inspect the merge diff and update this tracker.
- Close a PR only after its unique commits are merged/transferred or explicitly rejected and dependent branches are reconciled.
- Compare remaining branch tips to final main only in the cleanup phase. Delete only branches with no required unique commit and no active dependency; branches with unique work must be merged/transferred or explicitly deferred.
- Run the mandatory secondary audit after task completion and freeze, not concurrently with feature integration. Keep a disposition record for every PR closure and branch deletion.

**Mandatory post-completion secondary audit:** Start after orders 0–9 are complete and the release candidate is frozen. A reviewer who did not author the implementation must audit final main and every remaining open PR/branch for ancestry/unique commits, CI/review threads, docs, secrets, manifests/lockfiles, workflow permissions, artifact contents, IPC, filesystem/path/handle boundaries, approval replay, launch verification and TypeScript bypasses. Classify each as merge, transfer/cherry-pick, close-as-superseded, close-as-not-planned or retain. Record reason and destination commit for every closure/deletion. Only then close PRs and delete branches proven unwanted. Finish with complete tests/scans on final main and reviewer sign-off.

**Scope guard:** Include small security fixes, bugs, compatibility, regression tests, CI, docs and integration needed for current acceptance criteria. Defer new providers, generalized autonomy, UI redesign, arbitrary command capabilities, broad filesystem support, multi-workspace concurrency, remote authority and new product workflows to the next version.

## F. Delivery estimate

**Estimate basis:** one primary engineer, with independent security review and platform test support available as needed. Working days represent engineering effort and exclude idle waiting for reviewers, signing credentials, administrator policy changes or runner availability. Tasks overlap where safe; do not mechanically sum every row.

| Milestone | Remaining effort | Dependencies / confidence |
|---|---:|---|
| E0 #165 workflow repair + full exact-head candidate CI | 1–2 days | High; current failure is a candidate-workflow JSON newline defect. |
| E1 dependency decisions, artifact review, independent review and production lock/manifest update | 2–4 days | Medium; API compatibility and Node 20 policy may change scope. |
| E2 main governance, tracker/README correction, clean main CI | 1–3 days | Medium; requires admin config and independent PR review. |
| E3 critical current-head CI/review refresh and branch ancestry mapping | 2–4 days | Medium-low; large stack and runner/connector availability. |
| E4 native filesystem acceptance and independent platform review | 3–8 days | Low; issue #74 may require limiting supported macOS scope. |
| E5 integrated registry/protocol/snapshot read-only path | 3–6 days | Medium-low; depends on E3/E4 and stack reconciliation. |
| E6 platform authenticator and independent review | 5–12 days | Low; API differences and Linux availability are external. |
| E7 trusted provenance verifier, signing and secure sidecar launch | 5–10 days | Low; signing identity, trust root and exact-file launch design. |
| E8 production TS/Rust migration and bypass retirement | 4–8 days | Medium; needs accepted E5–E7. |
| E9 controlled writes and command authorization | 7–13 days | Low; needs all prior security gates and adversarial testing. |
| E10 Python service extraction and existing product integration | 5–9 days | Medium; design can overlap, final integration cannot. |
| E11 final end-to-end, release and secondary audit/branch cleanup | 5–9 days | Medium-low; depends on prior work and reviewer availability. |

**Planning range:** approximately **43–88 working days** of remaining effort, with overlap. For one primary developer and sequential security gates, plan around **9–16 calendar weeks** after reviewer/admin/signing prerequisites are available. External wait time can extend beyond that. The earlier **6–10-day** estimate is only a narrow A1–A7 security-core checkpoint; it is not full product completion or release.

**Small updates vs next version:** include only changes required to make existing acceptance criteria safe, testable, compatible, supportable and releasable. Major features outside the current roadmap should be deferred to a separate next-version backlog.

**Estimate confidence:** medium-low overall; revisit after E0–E4, when dependency and native-support uncertainties are better resolved.

## G. Change log

- **2026-11-25 (PR #141 provenance CI completion and PR #143 stack reconciliation):** Exact-head PR #141 run #45588125878 completed successfully: all four native executable build/stage/upload jobs passed; the package job downloaded all four, staged them, compiled the extension, packaged the VSIX, verified all four expected executable paths in the archive, and uploaded the VSIX. The isolated trusted-main attestation job was skipped as designed on the pull_request event; this run does not validate the five attestation invocations. Also reconciled PR #143's workflow snapshot with the latest permission-isolated workflow and pinned checkout, Rust toolchain, upload/download, Node setup and provenance actions to immutable SHAs in commit `00fb438734bef9861bd6ef341ef519424b2beb3d`. PR #143 remains draft and currently reports mergeable=false; exact-head CI and base reconciliation remain pending.

- **2026-11-25 (PR #141 provenance permission remediation):** Implemented commit `171f3c3d4197b463135baf8fd0b018c39a2d3ec5`. Removed workflow-wide `id-token: write` and `attestations: write`; explicitly set `contents: read` on build and packaging jobs; moved all five provenance attestations into a separate job guarded by `github.event_name == 'push' && github.ref == 'refs/heads/main'`, with write permissions scoped only to that job. The trusted job downloads the four native executable artifacts and VSIX from upstream jobs and does not rebuild them. Exact-head Authority Native Artifact Builds run #45588125878 completed successfully; all four native build/stage/upload jobs and the VSIX packaging job passed, and all four executables were verified inside the VSIX. Because this is a PR event, the trusted-main attestation job is intentionally skipped and its artifact downloads/attestation steps are not exercised. Trusted-main artifact-path/attestation behavior and independent review remain pending. No runtime launch or privileged operation is enabled.

- **2026-11-25 (provenance workflow permission audit):** While A8 remained blocked on independent reviewer availability, advanced the separate provenance workstream. Inspected PR #141's workflow patch and found `id-token: write` and `attestations: write` granted at workflow scope; guarding only the attestation steps with a trusted-main `if` does not remove those permissions from other PR jobs/steps. Filed review COMMENT #6055131932 recommending an isolated trusted-main-only attestation job/workflow and job-scoped permissions. Updated the PR #141 tracker row and immediate queue. No runtime launch or privileged operation is enabled; finding remediation, trusted-main attestation evidence, and independent review remain pending.

- **2026-11-25 (A8 review-gate reconciliation):** Rechecked live PR metadata for #132–#138 and #147/#149–#151. No requested reviewer was present on the inspected open/draft PRs; discussions checked on #147, #150 and #151 contained no independent review submission. Completed a limited pre-review patch/status audit of #147/#150/#151; it did not establish a new actionable defect and is explicitly not independent security approval. Corrected the immediate queue's stale contradictory #151 Rust status (eight of nine vs all nine) and reordered it around the actual A8 reviewer dependency. The next action requires a reviewer who did not author the changes; all privileged runtime gates remain disabled.

- **2026-11-25:** Initial canonical tracker created from the two user-provided roadmap snapshots and live repository state. Added PRs #128–#131 and #139–#147; confirmed #130 and #131 exact-head CI success and #145 six-job CI success.
- **2026-11-25 (reconciliation):** Checked PRs #132–#138 and exact-head CI. The versioned registration/capture protocol is already implemented in draft PRs #132–#138: #133 Rust DTO CI green (#45561353483/#45561353697), #135 Rust session/handler CI green (#45563628930/#45563628849), #136 TypeScript CI green (#45564926678), #137 Rust/contract CI green (#45568074629/#45568074945), and #138 TypeScript CI green (#45568062826). Reclassified A5 as implemented in an unmerged draft stack. Opened [PR #149](https://github.com/Veeresh-11/Loco-Agent/pull/149) for the A6 approval issue/consume protocol design; it is design-only and draft. PR #147 exact-head run #45573727400 (Rust Core Tests), #45573727596 (Contract Validation), and #45573727647 (Authority Native Artifact Builds) all completed successfully; PR remains draft and unreviewed.

- **2026-11-25 (A6 store implementation):** PR #150 adds workspace-registration-scoped challenge issue/consume APIs, stores only a SHA-256 digest of the opaque registration handle, prevents the legacy unscoped consume API from consuming scoped challenges, and deletes challenges on registration revocation. Four tests cover wrong-handle rejection, legacy API isolation, revocation invalidation and malformed handles. Initial exact-head Rust Core Tests #45577413052 exposed a Rust borrow-lifetime error in the new schema migration; corrected in commit `4b932d8cb74acddf9e2910574b0f6284f6d92bb7`. New Contract Validation run #45577556503 was in progress at this update; no green CI claim yet.

- **2026-11-25 (A6 protocol integration):** PR #150's corrected exact head `4b932d8cb74acddf9e2910574b0f6284f6d92bb7` passed Rust Core Tests #45577556479 and Contract Validation #45577556503. Opened [PR #151](https://github.com/Veeresh-11/Loco-Agent/pull/151) stacked on #150: added strict protocol 2.1 DTOs and explicit negotiation, retained protocol 2.0 unchanged, wired Rust-owned registry capture to registration-bound challenge issue/consume, revoked challenges on workspace revocation, and added TypeScript 2.1 client methods plus Rust/TypeScript lifecycle tests. At tracker update, exact-head Rust Core Tests #45579121240, Contract Validation #45579121249 and TypeScript CI #45579121194 were running. #151 remains draft; binding verification is not authenticated human approval, and no privileged operation is enabled.

- **2026-11-25 (A6 validation correction):** PR #151's initial TypeScript CI #45579121194 found a TypeScript narrowing error when checking negotiated server capabilities. Corrected the capability-list cast in commit `ff8987bd2946298505bcc5e48b4978a3057e7415`. Latest exact-head validation is Contract #45579362411 (running), TypeScript #45579363592 (running), and Rust Core Tests #45579363081 (pending). Earlier head #c8350de13be10def8c382f7efdd32173714b9b6d had Contract Validation pass and Ubuntu 22.04/26.04 Rust jobs pass; its Node 22 compile failed on the now-corrected type error. No all-green claim is made.

- **2026-11-25 (A6 CI update):** On PR #151 exact head `ff8987bd2946298505bcc5e48b4978a3057e7415`, Contract Validation #45579362411 passed and TypeScript CI #45579363592 passed on Node 20 and Node 22. Rust Core Tests #45579363081 passed Ubuntu 22.04, Ubuntu 24.04, Ubuntu 26.04 and macOS 26; Windows 2022, Windows 2025, macOS 15, macOS 15 Intel and macOS 26 Intel remained in progress at this checkpoint. The earlier TypeScript TS18046 error was fixed before these green runs. A6 remains submitted/in progress, not complete; the cross-platform Rust matrix and independent security review are outstanding.

- **2026-11-25 (A6 cross-platform CI progress):** Rust Core Tests #45579363081 additionally passed Windows 2022, Windows 2025 and macOS 15 Intel. Only macOS 15 and macOS 26 Intel remained in progress at this check; Contract Validation and TypeScript (Node 20/22) remain green on the same PR #151 head.

- **2026-11-25 (A6 exact-head CI complete):** PR #151 head `ff8987bd2946298505bcc5e48b4978a3057e7415` passed Rust Core Tests #45579363081 on all nine configured targets (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15/15 Intel/26/26 Intel), Contract Validation #45579362411, and TypeScript CI #45579363592 on Node 20 and Node 22. Store tests also cover internal-time expiry, stale snapshots, action mismatch without consumption, process-epoch restart invalidation and concurrent single-use consumption. PR #151 remains draft pending review; binding verification is not human approval. Next queue item is review of PR #147.

- **2026-11-25 (PR #147 review):** Reviewed `authority_artifact_verification.rs` against the attestation-readiness constraints. The package member validator rejected POSIX absolute paths, backslashes and dot traversal, but accepted Windows drive-qualified/drive-relative paths (for example `C:/...`) and ADS syntax because it did not reject colons. Added colon and ASCII control-character rejection, tests for drive-qualified/drive-relative/ADS paths, and direct coverage of the `WrongTarget` branch on PR #147. Latest exact-head `71bfe8cda54cc58f60f0028e970f70fa6819e428`: Contract Validation #45580071069 running, Rust Core Tests #45580071318 pending, Authority Native Artifact Builds #45580071097 queued. PR remains draft; normalized verifier booleans are not cryptographic proof and no runtime launch integration is added.

- **2026-11-25 (PR #147 CI progress):** On exact head `71bfe8cda54cc58f60f0028e970f70fa6819e428`, Contract Validation #45580071069 passed. Authority Native Artifact Builds #45580071097 passed all four native target builds and VSIX packaging. Rust Core Tests #45580071318 remained pending at this check. PR review COMMENT #6054439923 records the archive-path remediation and the caller-constructible normalized-evidence limitation; PR remains draft.


- **2026-11-25 (A5 protocol-chain review and PR #147 CI completion):** Rechecked draft PRs #132–#138 and their exact-head CI. PR #133 passed Rust Core Tests #45561353483 and Contract Validation #45561353697; #135 passed Rust #45563628930 and Contract #45563628849; #136 passed TypeScript CI #45564926678; #137 passed Rust #45568074945 and Contract #45568074629; #138 passed TypeScript CI #45568062826. Reviewed the protocol proposal, strict DTOs, session state machine, Rust handlers, TypeScript client, adversarial tests and Rust/TypeScript path-validator parity. The #138 ASCII-only case-folding change aligns TypeScript with Rust's ASCII reserved-name normalization; C1 control rejection is covered on both sides. No blocking issue was identified in this pass; this is not independent security approval. PRs #132–#138 remain open/draft and unmerged. Also confirmed PR #147 exact-head Rust Core Tests #45580071318 passed all nine configured targets; Contract #45580071069 and Native Artifact Builds #45580071097 were already green. Updated PR #147 validation text and retained the independent-review gate.


- **2026-11-25 (A6 store concurrency review):** Reviewed PRs #149–#151. Found that #150 originally inserted a challenge with an empty registration digest and updated the digest in a second transaction, allowing a legacy consumer on another SQLite connection to race the scope update. Refactored challenge creation through a shared internal method so the registration digest is inserted atomically with the challenge row; added a regression test using an independent SQLite connection. Submitted review COMMENT #6054558494 on PR #150. Updated exact head is `387ea67fc6bae0d8352e566890f0b7b195c6dbcf`; Contract Validation #45581381364 and Rust Core Tests #45581381473 passed on the updated #150 head (all nine Rust targets). Rebased #151 onto that exact #150 head as `8f5bdc351896962d052058353cdf33acf88e1aa5`; fresh Rust #45581872657 is pending, Contract #45581872681 and TypeScript #45581872683 are queued. No privileged behavior is enabled; `bindingVerified` remains a binding result, not human approval.


- **2026-11-25 (A6 rebased protocol CI update):** PR #151 rebased head `8f5bdc351896962d052058353cdf33acf88e1aa5` now passes Contract Validation #45581872681 and TypeScript CI #45581872683 on Node 20 and Node 22. Rust Core Tests #45581872657 is still running across the nine-target matrix; no all-green claim yet. PR #150 head `387ea67fc6bae0d8352e566890f0b7b195c6dbcf` has passed both Contract Validation #45581381364 and all nine Rust Core Tests #45581381473.


- **2026-11-25 (A7 lifecycle regression coverage):** Inspected the existing PR #151 sidecar tests, workspace registry and protocol session. Existing tests already cover challenge issue/consume/replay, workspace revocation invalidation, unsupported command rejection, registry handle revocation, store concurrent single-use consume, process-epoch restart invalidation, and strict malformed DTO rejection. Added two missing end-to-end protocol 2.1 cases on PR #151: (1) mutate the captured file after challenge issue, assert consume returns `BINDING_MISMATCH` without consuming the challenge, restore the original bytes and verify retry succeeds; (2) revoke a workspace registration, re-register the same root, assert a fresh handle is minted, the old challenge cannot be consumed with the new handle, the old handle cannot capture, and the new handle can capture; (3) send caller-controlled snapshot metadata as an unknown issue-message field and assert strict IPC deserialization fails closed. Latest head `90ef0f3e851dabb77fa759c9576026a831613eae`. Fresh Rust Core Tests #45583064509 is pending, Contract Validation #45583064526 is in progress, and TypeScript CI #45583064494 is in progress. Prior rebased head `8f5bdc351896962d052058353cdf33acf88e1aa5` had Contract #45581872681 and TypeScript #45581872683 pass; its Rust matrix had eight targets pass and macOS 15 was cancelled when superseded by the new test commit. No latest-head all-green claim is made.


- **2026-11-25 (A7 malformed IPC regression):** Added a third protocol 2.1 sidecar integration test to PR #151: an `issueBindingChallenge` message containing caller-controlled `snapshotDigest` metadata is rejected by the strict `deny_unknown_fields` DTO and the sidecar exits unsuccessfully instead of processing it. Latest head is `47665a5824cd94d7b06c47f7087db12b22f4f140`. CI from the preceding A7 commit was superseded; fresh exact-head workflow runs had not appeared at the time of this tracker update. A7 remains partially implemented and is not considered complete until exact-head CI and independent review.


- **2026-11-25 (A7 exact-head CI started):** On PR #151 head `47665a5824cd94d7b06c47f7087db12b22f4f140`, fresh Rust Core Tests #45583199600 started across nine targets, Contract Validation #45583199565 started, and TypeScript CI #45583199603 started on Node 20/22. All three workflows were still in progress at this check; no pass/fail claim yet.


- **2026-11-25 (A7 TypeScript CI result):** Latest PR #151 head `47665a5824cd94d7b06c47f7087db12b22f4f140` passed TypeScript CI #45583199603 on both Node 20 and Node 22. Contract Validation #45583199565 is still running; Rust Core Tests #45583199600 is running across nine targets. A7 remains partially implemented pending the two remaining workflow results and independent review.


- **2026-11-25 (A7 Contract Validation result):** Latest PR #151 head `47665a5824cd94d7b06c47f7087db12b22f4f140` passed Contract Validation #45583199565 and TypeScript CI #45583199603 (Node 20/22). Rust Core Tests #45583199600 is the remaining exact-head gate and is still running across the nine-target matrix.


- **2026-11-25 (A7 Rust matrix progress):** On latest PR #151 head `47665a5824cd94d7b06c47f7087db12b22f4f140`, Contract Validation #45583199565 and TypeScript CI #45583199603 (Node 20/22) have passed. Rust Core Tests #45583199600 has passed Ubuntu 22.04, Ubuntu 24.04, Ubuntu 26.04, Windows 2022, Windows 2025 and macOS 26; macOS 15 Intel and macOS 26 Intel were still running; macOS 15 was queued. Exact-head Rust CI is therefore not yet green.


- **2026-11-25 (A7 Rust matrix progress update):** Rust Core Tests #45583199600 on latest head `47665a5824cd94d7b06c47f7087db12b22f4f140` now has six passing targets: Ubuntu 22.04/24.04/26.04, Windows 2022/2025 and macOS 26. macOS 15 Intel and macOS 26 Intel remain in progress; macOS 15 remains queued. Contract Validation #45583199565 and TypeScript CI #45583199603 remain green. Do not mark A7 CI complete until all nine Rust targets finish.


- **2026-11-25 (A7 exact-head Rust matrix recheck):** Re-fetched jobs for Rust Core Tests #45583199600 on PR #151 head `47665a5824cd94d7b06c47f7087db12b22f4f140`. Eight of nine targets have completed successfully: Ubuntu 22.04, Ubuntu 24.04, Ubuntu 26.04, Windows 2022, Windows 2025, macOS 15 Intel, macOS 26 and macOS 26 Intel. The macOS 15 job remains queued (not failed, but not yet passed). Contract Validation #45583199565 and TypeScript CI #45583199603 (Node 20/22) are green. A7 remains partially complete; no merge or independent security approval is implied.


- **2026-11-25 (A7 lifecycle coverage audit):** Re-opened the exact PR #151 sidecar integration test source and reviewed the protocol 2.1 lifecycle cases. Confirmed existing tests exercise issue/consume/replay, challenge invalidation on workspace revocation, stale-handle rejection after same-root re-registration, stale-capture failure without challenge consumption followed by successful retry, strict unknown-field IPC rejection, unsupported command rejection, and graceful shutdown. The 2.0 sidecar test also covers capture denial after revocation. No additional deactivation test was added because revocation is the implemented deactivation operation and already has end-to-end coverage. Rust Core Tests #45583199600 passed all nine targets; Contract #45583199565 and TypeScript #45583199603 passed. This is a source-coverage audit, not independent security approval.


- **2026-11-25 (A7 exact-head CI completion):** Rechecked workflow run #45583199600 and its nine jobs on PR #151 head `47665a5824cd94d7b06c47f7087db12b22f4f140`. All nine targets are now completed successfully: Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15, macOS 15 Intel, macOS 26 and macOS 26 Intel. Contract Validation #45583199565 and TypeScript CI #45583199603 (Node 20/22) also passed. A7 is now exact-head CI green, but remains unaccepted pending independent security review and integration. Corrected the stale #150 Rust status: #45581381473 passed all nine targets.


- **2026-11-25 (execution queue advanced):** Reordered the immediate queue after the final macOS 15 job completed successfully. A7 implementation/CI work is no longer the immediate task; the next blocking task is independent security review by a reviewer who did not author the changes. Local review and CI evidence are not substitutes. PR #147 and A5–A7 remain unmerged/draft; no privileged runtime path is enabled.

- **2026-11-25 (PR #145 exact-head CI completion):** Run #45589549206 completed successfully on head `730832f09903a04049db28f91dede35d567b3cb1`. The pinned checkout bootstrap and immutable-SHA validator passed; all four native targets (Linux x86_64, Windows x86_64, macOS arm64, macOS Intel) built, staged and uploaded; VSIX packaging passed and verified all four executable paths in the archive. The trusted-main attestation job was skipped as expected for a PR event. Five artifacts were attached to this run: four native executables and VSIX. Artifact digests: Linux `sha256:ee24463de48f373623b71835ae78538ea1db858be02215118f1d039d67f57aa8`; Windows `sha256:c674d174f4a7d1334a67cb65cf4ddba6d741b3e669421a8401467e384a4bfb22`; macOS arm64 `sha256:ea7182ad757a6378816808010247c65008cb78d249ccc3f22fdf08450866a0df`; macOS Intel `sha256:027ce9becdfb61f5c38316c692e290a457d0710091f58a30a8230a8d14d9508a`; VSIX `sha256:c9a8bf2e8ed84dd80c730d8d0555540755a909fc17789e18bd3d6bdbeaeba594`. These are PR-run artifacts, not trusted release evidence.

- **2026-11-25 (immutable action pin source availability check):** Fetched `action.yml` from each external action repository at the exact commit pinned in PR #143: `actions/checkout@11d5960a326750d5838078e36cf38b85af677262`, `dtolnay/rust-toolchain@39008827e6b4319a349e9a42dfc90579dd25f1ca`, `actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02`, `actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093`, `actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020`, and `actions/attest-build-provenance@e8998f949152b193b063cb0ec769d69d929409be`. All six commit refs resolved to action metadata files. This confirms the referenced commits exist and contain action manifests; it does not establish that each SHA corresponds to the intended version tag or that transitive dependencies/source are safe. Those still need reviewer verification.

- **2026-11-25 (checkout credential persistence hardening):** Source review of the pinned `actions/checkout` manifest confirmed `persist-credentials` defaults to true. The workflow runs repository-controlled Rust build scripts and npm packaging after checkout, and none of those steps requires authenticated Git commands. Added `persist-credentials: false` to all three checkout steps (validator, native build, package) on PR #145 as commit `e439dd86ae40aed01cf348bc32bc051bef7a74f6`, avoiding leaving the read-only `GITHUB_TOKEN` in local Git configuration while build/package code runs. PR #145 now compares 2 commits ahead / 0 behind on #144. The previous exact-head run #45589549206 was fully green; the new hardening head has Authority Native Artifact Builds run #45590338482 queued; no result yet. Keep draft until its exact-head CI and review complete.

- **2026-11-25 (PR #145 exact-head CI complete):** Run #45589549206 completed successfully on head `730832f09903a04049db28f91dede35d567b3cb1`. The pinned checkout bootstrap and immutable-SHA validator passed; all four native target builds (Linux x86_64, Windows x86_64, macOS arm64, macOS Intel) staged and uploaded artifacts; VSIX packaging, all four embedded executable path checks, and VSIX upload passed. Trusted-main attestation was skipped as intended on a pull_request event. PR #145 is exact-head CI green, but remains draft pending independent review and downstream trusted-main attestation evidence. Combined with PR #143 run #45589239943, the action-pin + validation stack has green native/package CI; this is not independent action-source review or trusted release provenance.

- **2026-11-25 (action-pin review and PR #145 native CI):** Independently resolved all six immutable action SHAs in their declared upstream GitHub repositories: checkout `11d5960a326750d5838078e36cf38b85af677262`, rust-toolchain `39008827e6b4319a349e9a42dfc90579dd25f1ca`, upload-artifact `ea165f8d65b6e75b540449e92b4886f43607fa02`, download-artifact `d3f86a106a0bac45b974a628896c90dbdf5c8093`, setup-node `49933ea5288caeca8642d1e84afbd3f7d6820020`, and attest-build-provenance `e8998f949152b193b063cb0ec769d69d929409be`. This verifies commit existence/identity, not source safety. On PR #145 exact-head run #45589549206, pinned checkout and immutable-SHA validation passed, and all four native build/stage/upload jobs passed; VSIX packaging was queued at the latest check. No trusted-main attestation or independent review is claimed.

- **2026-11-25 (action-pin CI results):** PR #143 exact-head run #45589239943 completed successfully: all four native build/stage/upload jobs passed, VSIX packaging and embedded-binary archive checks passed, and the trusted-main attestation job was skipped as intended on the PR event. PR #144 run #45589370471 failed only at the validator because it attempted to read the workflow before checkout; native/package/attestation jobs were skipped. PR #145 exact-head run #45589549206 completed successfully: pinned checkout and immutable-SHA validator passed; all four native build/stage/upload jobs passed; VSIX packaging and archive-membership checks passed; the trusted-main attestation job was skipped as expected on PR event. No trusted-main provenance evidence or independent review is claimed.

- **2026-11-25 (provenance workflow stack reconciliation):** Reconciled PR #143 onto the current PR #141 head, reducing its branch comparison from 2 ahead / 1 behind to 1 ahead / 0 behind and narrowing its workflow diff to immutable action-pin substitutions only. New #143 head `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`; exact-head Authority Native Artifact Builds run #45589239943 passed all four native target jobs and VSIX packaging/archive-membership verification; trusted-main attestation job was skipped as expected on PR event. Reconciled PR #144 onto #143's new head, preserving only the action-pin validator job and its build dependency; new #144 head `bfcac60fac94875c3c369c585ecc6980ae3a4855`, compare 1 ahead / 0 behind. Exact-head run #45589370471 failed because the validator tried to read the workflow before checkout; downstream jobs were skipped. Reconciled PR #145 onto #144, adding the already-pinned checkout step before the validator as `730832f09903a04049db28f91dede35d567b3cb1`, compare 1 ahead / 0 behind. Exact-head run #45589549206 passed pinned checkout, immutable-SHA validator, all four native builds/staging/uploads, VSIX packaging and embedded-binary archive checks. Trusted-main attestation was skipped on PR event. All three PRs remain draft/open; no merge, trusted-main attestation, independent review, or runtime security acceptance is claimed.


- **2026-11-25 (PR #145 credential-persistence CI progress):** Rechecked exact-head run #45590338482 on `e439dd86ae40aed01cf348bc32bc051bef7a74f6`. The immutable-action validator passed; Linux x86_64 and Windows x86_64 native build/stage/upload jobs passed; macOS x86_64 was still building and macOS aarch64 remained queued. The previous head's fully green run #45589549206 does not substitute for validation of this latest hardening commit. PR #145 remains draft and the tracker row now reflects the latest run as in progress; do not mark the stack green until macOS, VSIX packaging and archive checks complete.


- **2026-11-25 (PR #143 pinned-action manifest audit):** Reviewed the PR #143 workflow diff and fetched the `action.yml` manifest at each of its six exact pinned action commits. Confirmed checkout's default `persist-credentials: true` stores the default GitHub token in local Git config; PR #145 now explicitly disables this for all three checkout uses. The Rust toolchain action defaults to moving `stable` and bootstraps rustup by downloading an installer over HTTPS and piping it to the shell; immutable action SHA therefore does not make the selected compiler reproducible. Upload/download-artifact and setup-node are Node 20 JavaScript actions. The pinned build-provenance action's composite manifest calls two further actions at immutable SHAs (predicate `1176ef556905f349f669722abf30bce1a6e16e01`, attest `ce27ba3b4a9a139d9a20a4a07d69fabb52f1e5bc`); the predicate manifest uses Node 20, while the attest action package declares semver-ranged runtime dependencies that are bundled into its distribution. This is a limited manifest-level audit, not a complete source/bundle/dependency or tag-to-SHA security review. No confirmed exploitable defect was established. Follow-up: independent reviewer to verify source and bundled dependency provenance; decide whether to pin an explicit Rust toolchain version for reproducible builds. PR #143 remains draft.

- **2026-11-25 (PR #143 action tag-to-SHA provenance check):** Queried upstream Git refs for the pinned workflow actions. The `v4` tags for `actions/checkout`, `actions/upload-artifact`, `actions/download-artifact` and `actions/setup-node` each resolve directly to the exact commit SHA pinned in PR #143. The annotated `actions/attest-build-provenance` `v2` tag dereferences to the exact pinned commit `e8998f949152b193b063cb0ec769d69d929409be`; GitHub reports the annotated tag object as unsigned (`verification.verified=false`, reason `unsigned`), so this is a tag target match, not a cryptographic tag-signature validation. `dtolnay/rust-toolchain` is pinned to the current `stable` branch head `39008827e6b4319a349e9a42dfc90579dd25f1ca`, not a version tag, reinforcing the moving-toolchain/reproducibility limitation. No mismatch was found among the queried refs. This source-side verification does not substitute for independent review of action implementation/bundled dependencies. PR #143 remains draft.

- **2026-11-25 (updated remaining delivery estimate):** Rebased the estimate on work already implemented and CI-verified in A5–A7 and the artifact workflow stack. Remaining integrated security-core milestone is estimated at 6–10 focused working days (1.5–2.5 calendar weeks), assuming an independent reviewer is assigned within two business days and no major security redesign is required. The estimate covers independent review, remediation, ordered stack reconciliation and final cross-platform CI. A8 reviewer availability is an external blocker and makes calendar completion unbounded if not resolved. Production release/signing/provenance and later D1–D6 product milestones are excluded; the release gates may add 5–10+ working days or remain externally blocked.


- **2026-11-25 (PR #145 exact-head credential-persistence CI complete):** Rechecked run #45590338482 on `e439dd86ae40aed01cf348bc32bc051bef7a74f6`. Immutable-action validation, all four native target build/stage/upload jobs, VSIX packaging, embedded executable archive-membership checks and VSIX upload passed. Trusted-main attestation was skipped as designed on a PR event. PR #145 is CI green, still draft pending independent review and ordered integration.

- **2026-11-25 (Rust compiler version pin submitted):** Inspected the successful PR #145 Linux native-build log and confirmed it used `rustc 1.100.0` (commit `0ef1bc386059596dada8fb65b50425aab2ea637a`, dated 2026-11-09). Opened draft PR #152 stacked on #145, replacing moving `stable` with explicit `toolchain: 1.100.0` while retaining the immutable toolchain-action commit. Head `d2a574aaf3446a092c2106a082cbf166ea6c963a`; exact-head run #45592636656 has passed the action-pin validator and started the native matrix. At the latest check Linux x86_64 was building, macOS Intel and Windows were installing the pinned toolchain, and macOS arm64 was queued. Compiler pin improves version stability but does not pin runner images, linkers, registry availability or all build inputs; do not call this hermetic.


- **2026-11-25 (PR #152 Rust toolchain pin exact-head CI complete):** Rechecked run #45592636656 on head `d2a574aaf3446a092c2106a082cbf166ea6c963a`. The immutable-action validator passed; all four native targets (Linux x86_64, Windows x86_64, macOS Intel x86_64, macOS arm64) installed Rust 1.100.0, built, staged and uploaded; VSIX packaging, compile, embedded executable archive-membership checks and VSIX upload passed. Trusted-main attestation was skipped as expected for a PR event. PR #152 is exact-head CI green but remains draft pending independent review and integration.

- **2026-11-25 (dependency-lock follow-up identified):** Checked both `core/loco-core/Cargo.lock` and repository-root `Cargo.lock` at PR #152 head; neither exists (GitHub returned 404 for both paths). The successful native build log reported `Locking 58 packages to highest compatible versions`, confirming dependency resolution occurred dynamically. This is a separate reproducibility gap from the Rust compiler channel. Follow-up candidate: generate and commit the lockfile for the binary/package workspace, validate it with `cargo build --locked` across all four targets, and confirm any other Cargo manifests/workspaces are covered. No lockfile was fabricated or committed in this pass.


- **2026-11-25 (Cargo dependency lockfile follow-up started):** Confirmed there is no repository-root `Cargo.lock` and no `core/loco-core/Cargo.lock` at PR #152 head; successful build logs reported 58 packages resolved dynamically. Opened draft PR #153 (`0b4609b43837b9c6a50c17ac1f422f52e822483e`), stacked on #152, to generate a lockfile, temporarily capture its exact contents from the CI log, and require `cargo build --locked`. The bootstrap step is explicitly temporary and must be removed after committing the lockfile. No exact-head workflow run had appeared at the first check; implementation remains unvalidated. This task is dependency reproducibility hardening, not full hermetic build reproducibility.


- **2026-11-25 (Cargo lockfile bootstrap CI portability correction):** Initial PR #153 run #45594257722 passed the immutable-action validator and generated the lockfile successfully on Linux and Windows, but failed on both macOS runners because GNU-specific `base64 -w0` is unsupported by the macOS base64 utility. Replaced it with portable `base64 ... | tr -d '\n'` in commit `95070475d8d2852c478390d8010e56dc432dd826`. New exact-head run #45594434591 is pending at this check. The first run is a tooling portability failure, not a Cargo dependency/build failure; no lockfile has yet been committed.


- **2026-11-25 (PR #153 bootstrap portability follow-up):** The prior run #45594434591 still failed on macOS because Apple `base64` requires `-i` before the input filename (the portable newline-removal fix alone was insufficient); Linux and Windows passed lockfile generation and locked builds. Updated the bootstrap command to `base64 -i core/loco-core/Cargo.lock | tr -d '\\n'` in commit `b9190c9faec3a048f0805eb94ef164d3062d62c5`. Exact-head run #45594949739 passed immutable-action validation and lockfile generation on Linux, Windows and macOS Intel; native builds are still running and macOS arm64 is queued at this check. The generated lockfile has not yet been captured/committed, and no full matrix or VSIX pass is claimed.


- **2026-11-25 (PR #153 lockfile captured and bootstrap removed):** Retrieved the complete generated Cargo lockfile from the successful Linux job log in run #45594949739, decoded and validated it as Cargo lockfile version 4 with the `loco-core` root package and 59 package entries, then committed it as `core/loco-core/Cargo.lock` in commit `041846b0bb48fb5a2ee0e3367ee1a68d80beb753`. Removed the temporary per-run `cargo generate-lockfile` and base64 log-capture step; retained `cargo build --locked` in commit `33ca68877f087fded146f814c33dc56ded80a550`. Exact-head runs #45595708957 (native builds + VSIX), #45595708190 (contract validation), and #45595708243 (Rust core tests) are pending/in progress. Bootstrap run #45594949739 passed lockfile generation and locked native build/stage/upload on Linux, Windows and macOS Intel; macOS arm64 and VSIX jobs were cancelled by the newer commit. Do not claim final matrix/package success until exact-head runs complete.

- **2026-11-25 (PR #153 exact-head CI update):** On head `33ca68877f087fded146f814c33dc56ded80a550`, Contract Validation #45595708190 completed successfully. Authority Native Artifact Builds #45595708957 passed immutable-action validation; all four native target jobs are in progress with locked builds underway. Rust Core Tests #45595708243 has passed Ubuntu 22.04; Ubuntu 24.04/26.04, Windows 2022/2025 and macOS 26/26 Intel are running, while macOS 15 and macOS 15 Intel are queued. No full native/package or Rust matrix pass is claimed yet.


- **2026-11-25 (PR #153 exact-head matrix progress recheck):** Re-fetched jobs for head `33ca68877f087fded146f814c33dc56ded80a550`. Contract Validation #45595708190 remains green. Native/package run #45595708957: immutable-action validation passed; Linux x86_64, Windows x86_64 and macOS arm64 builds/stage/uploads passed; macOS Intel x86_64 remains in the locked Cargo build step, so VSIX packaging has not yet started. Rust Core Tests #45595708243 now has eight of nine targets passed (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 26, macOS 26 Intel, macOS 15 Intel); macOS 15 remains queued. Keep PR #153 in progress until the final macOS 15 test, macOS Intel native build, VSIX packaging/archive checks and uploads complete. No full matrix/package success is claimed.


- **2026-11-25 (PR #153 exact-head matrix recheck):** Re-polled exact-head runs #45595708957 and #45595708243. Contract Validation #45595708190 remains passed. Native/package: immutable-action validator, Linux x86_64, Windows x86_64 and macOS arm64 passed; macOS Intel x86_64 remains in progress, and VSIX packaging/archive checks have not started. Rust Core Tests: 8/9 configured targets passed; macOS 15 remains queued. No final native/package or full Rust matrix success is claimed. The next A8 independent-review gate remains externally blocked on a maintainer assigning a reviewer who did not author the changes; do not self-approve or merge draft PRs.


- **2026-11-25 (PR #153 exact-head CI complete):** On head `33ca68877f087fded146f814c33dc56ded80a550`, Contract Validation #45595708190 passed; Rust Core Tests #45595708243 passed all nine configured targets (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15/15 Intel/26/26 Intel); Authority Native Artifact Builds #45595708957 passed immutable-action validation and all four native builds, packaged the VSIX, verified all four expected executable paths inside the archive, and uploaded the VSIX. Uploaded artifact SHA-256: `0c2b4709ae8053841c6e0b96b0c517a7f9a596199d24ae59ec11ef8185ab4b6b`. Trusted-main attestation job was skipped as expected on the pull_request event. PR #153 is exact-head CI green but remains draft pending independent review and dependency-ordered integration. Lockfile/compiler pinning does not pin runner images, linkers or OS SDKs and is not a hermetic build claim.


- **2026-11-25 (PR #146 repository governance and attestation readiness follow-up):** Queried live GitHub repository rulesets and branch metadata. The rulesets endpoint returned an empty array; the branch listing reported `protected: false` for each returned branch, including `main`. A direct request for `main` branch-protection details returned HTTP 403 `Resource not accessible by integration`, so required status checks, review requirements and admin-enforced restrictions could not be inspected. This is evidence of missing visible rulesets/unprotected listed branches, not proof that no organization-level controls exist. Updated the PR #146 tracker row to reflect this partial validation. Next action requires repository-admin confirmation/configuration of branch protection and required checks, plus a trusted-main push to exercise the attestation job; neither can be performed safely through the current read-only/admin-restricted connection. PR #146 and all implementation PRs remain draft; independent A8 review remains unassigned.

- **2026-11-25 (VSIX packaging hygiene audit; follow-up queued):** Inspected the exact-head PR #153 package job #45595708957 logs. `vsce package` emitted warnings because neither `.vscodeignore` nor a `package.json` `files` allowlist exists; it reported 284 packaged files (4.69 MB), including `tsconfig.tsbuildinfo` (32.75 KB) and 76 files under `node_modules/` (120.4 KB). This establishes an uncontrolled package boundary and avoidable build metadata, but does not establish that every included dependency is unnecessary: `uuid` is a production dependency and the VSIX also carries the native authority payloads. No exclusions were applied in this audit to avoid breaking runtime resolution. D6 now tracks a bounded packaging-hygiene follow-up: derive an explicit allowlist from runtime imports and workflow staging, exclude only proven build/test/development material, and require VSIX manifest/content assertions plus all four native executable archive checks. This is a packaging-quality finding, not a release-readiness or security-acceptance claim.

- **2026-11-25 (VSIX package-boundary implementation submitted):** Created draft PR #154, stacked directly on PR #153 head `33ca68877f087fded146f814c33dc56ded80a550` (base branch `ci/lock-authority-cargo-dependencies`) to avoid duplicating the parent stack. Added `.vscodeignore` exclusions for repository metadata, editor/test files, TypeScript sources, compiled test output, source maps, build-info and compiler/test configuration. Kept compiled `out/` runtime JavaScript, `package.json`, all `node_modules` (not proven removable), and `resources/authority/**` native payloads. Extended `.github/workflows/authority-native-artifact-builds.yml` with assertions that `extension/out/extension.js` and `extension/package.json` remain present and excluded source/test/map/build-config paths are absent. PR #154 head `9b86c9b15a49ad79eccae261f4f8462ff5442dfa`; TypeScript CI #45599705855 and Rust Core Tests #45599705907 queued; Contract Validation #45599706101 in progress at tracker update. Exact-head native/package workflow result is not yet confirmed. Keep draft until all four native builds, VSIX membership checks, negative assertions and independent review pass. This conservative pass does not claim to reduce node_modules; runtime dependency minimization remains open.


- **2026-11-25 (PR #154 workflow repair and exact-head validation):** Rechecked canonical tracker and PR #154. Exact-head TypeScript CI #45599705855 passed on Node 20/22, Rust Core Tests #45599705907 passed all nine configured targets, and Contract Validation #45599706101 passed. Review of PR #154's patch found that the initial package-content assertion had been inserted into the middle of the `grep` command, corrupting the workflow. Restored the workflow from the PR #153 base version and inserted the complete assertion block after the four native executable membership checks. Corrected head: `547466cdd5710f25dedbfce6dc0b4b561eb72653`. Native Artifact Builds run #45600320706 is now triggered; immutable-action validation job #139157229424 passed, while four native build jobs were still in progress at this update. D6 remains submitted/in progress; do not claim VSIX/package success until the package job and archive checks complete. No independent review, trusted-main attestation, signing, or release acceptance is claimed.


- **2026-11-25 (PR #154 package-content failure and correction):** Native Artifact Builds run #45600320706 completed all four target builds, staging and artifact uploads successfully, and immutable-action validation passed. The VSIX package step itself succeeded (208 files, 4.6 MB), and all four native executable paths plus `extension/out/extension.js` and `extension/package.json` were present. The new negative-content assertion then failed as intended: Rust source files under `extension/core/loco-core/src/` were still included. Corrected `.vscodeignore` to exclude `core/**` and `dist/**` (Rust source and duplicate native staging artifacts; staged runtime executables remain under `resources/authority/**`) and strengthened the CI assertion to reject Rust `.rs` source and `dist/` staging paths. Current PR #154 head `4b5f27e546ea13b35dd4f970819f96110fee953f`; rerun #45601046236 is pending. D6 remains in progress until that exact-head archive passes. The previous package log also reported 30 npm audit vulnerabilities (1 low, 8 moderate, 20 high, 1 critical); dependency remediation/audit is separate and must be assessed before release. Trusted-main attestation was skipped on the PR event; no release/security acceptance is implied.


- **2026-11-25 (PR #154 recursive ignore correction queued):** After the previous package job demonstrated that root-level ignore globs did not exclude nested Rust source paths, added recursive `**/core/**` and `**/src/**` patterns to `.vscodeignore`. Current PR #154 head is `5f878e8e443c307baacd23d69b0c177bb6cc5238`; exact-head Authority Native Artifact Builds run #45601071639 is queued. The prior head's native builds passed but the VSIX negative-content assertion failed on packaged Rust source; no success is claimed until the new run completes and the archive assertions pass. The earlier package log reported 30 npm audit vulnerabilities (1 low, 8 moderate, 20 high, 1 critical); dependency remediation/audit remains a separate release concern. No trusted-main attestation, signing, independent review, or release acceptance is claimed.


- **2026-11-25 (PR #154 nested-source exclusion refinement):** The first rerun #45601046236 was cancelled by a newer push before validation completed. The package failure from #45600320706 showed nested Rust sources under `extension/core/loco-core/src/`; root-only `core/**` did not match the packaged nested path. Refined `.vscodeignore` with `**/core/**` and `**/src/**` in addition to `core/**`/`src/**`, retaining `out/**` compiled runtime files and `resources/authority/**`. Current PR #154 head `5f878e8e443c307baacd23d69b0c177bb6cc5238`; exact-head native workflow #45601071639 is running. Immutable-action validation job #139159850584 passed; four native build jobs are in progress. D6 remains submitted/in progress pending final VSIX archive assertions and independent review.


- **2026-11-25 (PR #154 exact-head native matrix update):** On PR #154 head `5f878e8e443c307baacd23d69b0c177bb6cc5238`, exact-head run #45601071639 passed immutable-action validation and all four native target build/stage/upload jobs (macOS arm64, macOS Intel x86_64, Linux x86_64 and Windows x86_64). VSIX package job #139161315616 successfully downloaded and staged all native artifacts; Node setup was still in progress at this check, with locked dependency install, compile, packaging, native-membership and negative-content assertions still pending. D6 remains submitted/in progress; no archive success is claimed. Prior-head package run #45600320706 had demonstrated the negative assertion catches nested Rust source, motivating the recursive ignore correction. Runtime dependency audit and independent review remain separate gates.


- **2026-11-25 (PR #154 archive-check false positive and refinement):** Exact-head run #45601071639 passed immutable-action validation and all four native build/stage/upload jobs. VSIX packaging succeeded (171 files, 2.4 MB); all four native executable paths, `extension/out/extension.js`, and `extension/package.json` were present. The negative-content assertion failed because its unanchored `(^|/)dist/` expression also matched valid runtime dependency files in `extension/node_modules/uuid/dist/`. Narrowed this check to `^extension/dist/` in commit `f27303dd28d4635b7115d616cb57c7d2acf4b084`, preserving dependency distribution files while still rejecting extension-level duplicate build output. The exact-head workflow rerun had not yet appeared at the time of this update. The archive did not show the previously observed nested Rust source failure; nevertheless, no overall package-validation pass is claimed until the refined assertion succeeds. npm install again reported 30 vulnerabilities (1 low, 8 moderate, 20 high, 1 critical); dependency triage remains separate. D6 remains submitted/in progress.

- **2026-11-25 (PR #154 refined archive assertion queued):** New exact-head Authority Native Artifact Builds run #45601829202 started for `f27303dd28d4635b7115d616cb57c7d2acf4b084`. The prior run's native matrix and package creation succeeded; only the overbroad negative `dist/` assertion failed. Await the new run's archive checks before marking D6 CI green.

- **2026-11-25 (PR #154 refined-run native matrix update):** Exact-head run #45601829202 on `f27303dd28d4635b7115d616cb57c7d2acf4b084` passed immutable-action validation and all four native build/stage/upload jobs. Package job #139163367484 downloaded and staged all native artifacts and reached Node setup; dependency installation, compilation, VSIX creation, archive assertions and upload remain pending. The prior archive assertion failure was isolated to the broad `dist/` matcher; the narrowed `^extension/dist/` check is not yet validated. D6 remains in progress.


- **2026-11-25 (PR #154 exact-head package boundary validated):** Exact-head run #45601829202 on `f27303dd28d4635b7115d616cb57c7d2acf4b084` passed immutable-action validation, all four native builds/stage/uploads, locked npm install, TypeScript compilation, VSIX packaging, four native executable membership checks, `extension/out/extension.js` and `extension/package.json` presence, and negative source/test/map/build-config assertions. Final VSIX: 171 files, 2.4 MB. Uploaded artifact ID `15015713004`; uploaded artifact ZIP SHA-256 `f7bed63a6ef340b42dc1774f5de936f25ac1bf140837bc2c17d50218e26898b0`. The prior false-positive matcher was narrowed to `^extension/dist/`, allowing legitimate `node_modules/uuid/dist/` runtime files. D6 is now exact-head CI green, not complete: PR remains draft pending independent review; npm audit reported 30 vulnerabilities (1 low, 8 moderate, 20 high, 1 critical), and trusted-main attestation, signing and release verification remain outstanding. Next actionable work: PR #155 adds a bounded, read-only audit report workflow for the locked npm dependency graph; inspect its exact-head JSON artifact before any dependency changes. Do not run force upgrades or alter versions before advisory/path triage.

- **2026-11-25 (D6 exact-head acceptance and npm audit follow-up):** Confirmed PR #154 exact-head run #45601829202 fully green, including immutable-action validation, four native builds, locked dependency installation, TypeScript compile, 171-file/2.4 MB VSIX packaging, four native executable paths, runtime entrypoint/manifest, negative source/test/map/build-config checks, and artifact upload (artifact ID `15015713004`; uploaded ZIP SHA-256 `f7bed63a6ef340b42dc1774f5de936f25ac1bf140837bc2c17d50218e26898b0`). Reclassified D6 as CI green, not complete: independent review, trusted-main attestation, platform signing and release acceptance remain. Opened draft PR #155 stacked on #154 to produce a detailed, machine-readable audit report for the previously observed 30 npm findings (1 low, 8 moderate, 20 high, 1 critical). PR #155 changes no dependencies and intentionally does not force-fix; exact-head audit workflow evidence is pending. Tracker commit: `3889f128b7ae145af05f8868be1c3b9b89737dbf` for the D6 validation update; this entry records the subsequent #155 follow-up.

- **2026-11-25 (PR #155 audit workflow progress):** Exact-head npm Dependency Security Audit run #45602428334 started on `96bf0598bb15fc0b9e76f92ad55ff97055f030e8`. Checkout and Node 20 setup passed; `npm ci` was still running at the latest check. The audit JSON summary and artifact upload have not yet run, so no advisory/package path analysis or remediation decision is claimed. PR #155 remains draft and changes no dependency versions.


- **2026-11-25 (PR #155 audit artifact inspected; dependency triage):** Exact-head audit workflow run #45602428334 completed all steps successfully, including `npm ci`, JSON generation and artifact upload. The audit command itself returned exit code 1 (expected because findings exist); the reporting job succeeded and uploaded JSON artifact ID `15016885326` (ZIP SHA-256 `13a2528eb0fa5294280ca907e9e1260b7db920fbbf12687f83e5902e97149892`). Report counts: 32 vulnerable package records — 1 low, 9 moderate, 21 high, 1 critical. Four are direct manifest dependencies (`@typescript-eslint/eslint-plugin`, `@typescript-eslint/parser`, `@vscode/vsce`, `uuid`); 28 are transitive. Critical `handlebars` is transitive. `axios` is a high-severity transitive audit record with multiple advisories and is present in `package-lock.json` root dependencies (`^1.6.0`) despite being absent from `package.json` dependencies; `jest-util` likewise appears in lock root devDependencies but not the manifest. This lock/manifest drift is a concrete remediation target and may explain unexpected package graph content. `@vscode/vsce` and `uuid` have suggested fixes requiring major-version changes (2.32.0 and 14.0.3 respectively); most other records advertise a fix, but this is not proof the entire dependency graph can be safely updated without compatibility checks. No versions were changed in this triage step. Next implementation: reconcile package manifest and lockfile, establish whether `axios` is actually required by runtime imports, then update non-major transitive fixes and separately test any required major upgrades. Keep PR #155 draft until the report format and remediation policy are reviewed; do not force-upgrade dependencies.

- **2026-11-25 (npm audit triage and lockfile reconciliation PR #156):** Inspected audit artifact #15016885326 from PR #155 run #45602428334. Confirmed 32 vulnerable package records (1 critical, 21 high, 9 moderate, 1 low); critical `handlebars` is transitive and locked at 4.7.8. The lockfile root metadata contains `axios@^1.6.0` and `jest-util@^30.2.0` although neither is present in `package.json`. Inspected the full tracked TypeScript/JavaScript source set at the package-boundary base: no `axios` occurrence/import is present. The lock graph also shows `axios@1.13.2` and `jest-util@30.2.0` root-only metadata entries. Created draft PR #156 stacked on PR #155 (`security/npm-lockfile-reconciliation`, head `61edd12fd13b02935fff2b2da174032aa4edd621`). It adds a pinned-action workflow to regenerate the lockfile from the manifest, validate it with `npm ci --ignore-scripts`, and upload the regenerated lockfile plus a fresh audit report. The workflow artifact is not auto-committed; inspect it before committing any lock update. No manifest ranges or dependency versions changed; no force-fix or major upgrade was run. Exact-head run #45638140715 started and passed lockfile regeneration plus `npm ci --ignore-scripts`; the npm audit step was still running and artifact upload had not begun at the latest check. PR #155 remains the read-only audit-report PR. The next task after lockfile reconciliation is to review its fresh audit graph and apply narrowly scoped patched transitive updates, then separately test major migrations for `uuid` and `@vscode/vsce`. Independent security review and release attestations remain external gates; no runtime privileged capability is enabled.
- **2026-11-25 (PR #156 lockfile reconciliation exact-head validation):** Exact-head run #45638140715 on `61edd12fd13b02935fff2b2da174032aa4edd621` completed successfully. CI regenerated the package lock from `package.json`, `npm ci --ignore-scripts` succeeded, the audit report was generated, and the artifact was uploaded (ID `15033183629`, 83,026 bytes, SHA-256 `e7aa57ad0ec8b11a72d911e9aa387cd6d1fc1aec3c678273e24660314cc0b20a`). Inspected the artifact: regenerated `package-lock.json` now has 786 package entries; root dependencies contain only `uuid:^9.0.0`, and root devDependencies match the manifest. The stale `axios` package entry and stale root `jest-util` declaration are removed (Jest still has the version it actually requires transitively). The regenerated graph's fresh audit report is 30 package records (1 critical, 20 high, 8 moderate, 1 low), down from 32 (1 critical, 21 high, 9 moderate, 1 low) before reconciliation. Critical `handlebars@4.7.8` remains transitive; the direct `uuid` and `@vscode/vsce` advisories still require separate compatibility handling. This validates reconciliation but is not yet a committed lockfile change or remediation completion: the artifact is a CI output, so commit it after final review and rerun all dependent extension/package validation. PR #156 remains draft pending the generated lockfile commit, fresh audit inspection and dependent CI. Next task: commit the reconciled lockfile, run the security/package regression matrix, then separately assess safe transitive patch updates and major migrations.
- **2026-11-25 (PR #156 lockfile remediation investigation; exact-head follow-up):** The first reconciliation workflow run #45638140715 passed lock regeneration, `npm ci --ignore-scripts`, audit generation and artifact upload. Its generated lockfile artifact #15033183629 (83,026 bytes; SHA-256 `e7aa57ad0ec8b11a72d911e9aa387cd6d1fc1aec3c678273e24660314cc0b20a`) was inspected. It removed stale root `axios` and `jest-util` declarations and reduced the npm audit to 30 records (1 critical, 20 high, 8 moderate, 1 low). `handlebars@4.7.8` was traced to `ts-jest@29.4.6`, whose declared range is `^4.7.8`; an override to compatible patched `handlebars@4.7.10` was added to `package.json`, and the reconciliation workflow asserts that exact resolved version. A new run (#45638724600) passed lock regeneration, `npm ci`, and the `handlebars@4.7.10` assertion, but existing TypeScript/audit workflows failed at `npm ci` because the reconciled lock remains a CI artifact and is not committed to the PR branch. An attempted CI auto-commit was abandoned after write-back failed; the workflow has been restored to read-only permissions and checkout credentials are not persisted. Current PR #156 head `29f6d2a62608f9b57a15b97ba5f0e9fd8850f07c` is queued for a fresh exact-head run (#45639322531 reconciliation, #45639322211 TypeScript, #45639322048 audit). No workflow write permissions are retained. The generated lockfile artifact still needs review and a normal PR-branch commit before TypeScript/audit can validate the reconciled graph. The override is a patch-level fix; do not mark dependency remediation complete until all checks pass and a fresh audit confirms `handlebars` is no longer reported. PR #156 remains draft. No privileged operations or release gates changed.
- **2026-11-25 (PR #156 patched dependency graph verified in artifact):** Final read-only workflow run #45639322531 on head `29f6d2a62608f9b57a15b97ba5f0e9fd8850f07c` passed lockfile regeneration, `npm ci --ignore-scripts`, and the explicit `handlebars@4.7.10` assertion; audit generation passed and artifact #15034038439 uploaded (82,271 bytes; SHA-256 `4de9e6bb8d5440060393f2a2d523d0077c02bc475a4be7eff395ded18cd31db5`). Inspected the artifact: regenerated lockfile has 786 package entries, no root `axios` or `jest-util` declarations, and `handlebars@4.7.10`. Fresh npm audit now reports 29 package records — 0 critical, 20 high, 8 moderate, 1 low (down from 32 including one critical before reconciliation; 30 with one critical after lock cleanup before the handlebars override). The critical finding is therefore eliminated in the generated dependency graph. This is CI artifact evidence, not a committed lockfile state: TypeScript CI #45639322211 and the existing npm audit workflow #45639322048 failed at `npm ci` because the branch still contains the previous committed lockfile. A safe workflow write-back attempt was abandoned; PR #156 workflow is read-only (`contents: read`, `persist-credentials: false`). Required next step: commit the reviewed lockfile artifact to `security/npm-lockfile-reconciliation` via a normal PR-branch contents update, then rerun Node 20/22 TypeScript checks, security audit, and VSIX/native package validation on the updated exact head. Do not mark dependency remediation or PR #156 complete until those checks pass. PR #156 remains draft; no force upgrades or major migrations were attempted.
- **2026-11-25 (next task: semver-compatible transitive remediation candidate PR #157):** Re-opened the canonical tracker and completed the next actionable dependency task after the generated lockfile audit. Inspected the exact #156 audit artifact (artifact #15034038439): 29 vulnerable package records remain in that candidate graph — 0 critical, 20 high, 8 moderate, 1 low. The critical Handlebars finding is eliminated by the `handlebars@4.7.10` override, but 29 residual package records remain. Triage shows most residual records advertise semver-compatible fixes; direct `@typescript-eslint/eslint-plugin` and `@typescript-eslint/parser` findings remain within their declared major 6 ranges, while `@vscode/vsce` and `uuid` have major-only fixes and are explicitly excluded from this task. Created draft PR #157 on branch `security/npm-semver-remediation`, stacked on #156. It adds a read-only workflow that runs `npm audit fix --package-lock-only --ignore-scripts --no-fund` (without `--force`), validates the candidate with `npm ci --ignore-scripts`, asserts `handlebars@4.7.10`, generates a machine-readable audit summary, and uploads the candidate lockfile/report. No manifest ranges were widened, no major upgrades were requested, and no workflow write permissions or persisted checkout credentials were introduced. PR #157 head is `1c025b7f71b1783a49e6409df02acb3f5a4c7d5a`; it is open and draft. No workflow run was yet returned by GitHub's commit-associated run lookup at the time of this tracker update; exact-head validation and artifact review are pending. PR #156's generated lockfile is still not committed, so its normal TypeScript/audit checks remain blocked at `npm ci`. Next steps: verify #157's exact-head workflow, inspect its candidate graph and audit counts, then commit only the reviewed lockfile through a normal PR branch update and rerun Node 20/22, tests, lint, audit and VSIX packaging.
- **2026-11-25 (PR #157 semver remediation CI diagnosis and workflow correction):** Inspected exact-head run #45640617817 for PR #157 (`1c025b7f71b1783a49e6409df02acb3f5a4c7d5a`). The job failed at `npm audit fix --package-lock-only --ignore-scripts --no-fund`; this was not a package-install/compatibility failure. The command completed its remediation pass and printed an updated audit summary of 11 remaining vulnerabilities (3 moderate, 8 high), with zero critical/low in that output. Remaining reported paths included `@azure/identity` → `@azure/msal-node`, `@vscode/vsce`/ESLint dependency trees → `glob`/`minimatch`, and `uuid` (moderate; npm says its fix requires `uuid@14.0.3` and `--force`, so it is intentionally not upgraded here). The command exits 1 when audit findings remain, and the original workflow's default shell `-e` stopped the job before `npm ci`, JSON report generation and artifact upload. Corrected `.github/workflows/npm-semver-remediation.yml` in commit `0ce95c95a35ae19c45bc9ed72fe00edd1cc73937` to capture npm's exit status and continue for the expected audit-findings exit while still failing on unexpected exit codes greater than 1. No dependency manifest/lockfile changes were committed by this workflow correction, no force upgrades were used, and workflow remains read-only. The corrected exact-head workflow run #45655118234 on `0ce95c95a35ae19c45bc9ed72fe00edd1cc73937` is now running. Checkout and Node 20 setup passed; the remediation step is still running, while `npm ci`, the Handlebars assertion, JSON audit report and artifact upload are pending. PR #157 remains draft. The 11-count is the console summary from the failed run, not a separately generated JSON artifact or accepted final audit result. Next: get corrected run to execute, inspect candidate lockfile and JSON report, validate `npm ci`, then only commit reviewed dependency changes.
- **2026-11-26 (PR #157 semver candidate successfully generated and validated; expanded regression matrix):** Corrected workflow run #45655118234 on head `0ce95c95a35ae19c45bc9ed72fe00edd1cc73937` completed successfully. All steps passed: `npm audit fix --package-lock-only` (without `--force`), `npm ci --ignore-scripts`, assertion that `handlebars@4.7.10` remains resolved, JSON audit generation, and artifact upload. Inspected artifact #15043205397 (75,159 bytes; SHA-256 `53c7a69a6daaa5e4dbbc4a8c4df6d1dbb91db32a44dd47c6d6280145e0713ca5`). Candidate lockfile has 767 package entries (down from 786 in the prior reconciled candidate) and retains `handlebars@4.7.10`. Its machine-readable npm audit reports 11 package records: 0 critical, 8 high, 3 moderate, 0 low. Remaining records: `@azure/identity`, `@azure/msal-node`, `@typescript-eslint/eslint-plugin`, `@typescript-eslint/parser`, `@typescript-eslint/type-utils`, `@typescript-eslint/typescript-estree`, `@typescript-eslint/utils`, `@vscode/vsce`, `glob`, `minimatch`, and `uuid`. The report marks semver-compatible fixes available for the first ten; `uuid` requires `uuid@14.0.3` (major) and is intentionally not force-upgraded. No manifest version ranges were widened; generated lockfile remains an artifact, not yet committed. Extended `.github/workflows/npm-semver-remediation.yml` in commit `30964e93f1e6523ef0c6466a9208df9e1e5c4aed` to run compile, Jest tests, lint and VSIX packaging against the generated candidate on Node 20, then reinstall and repeat on Node 22. This expanded regression run is pending. PR #157 remains draft. Do not accept the candidate for merge until both runtime matrices pass and the generated lockfile has been committed and independently re-audited. Next: inspect the new exact-head run; resolve any test/package failures; then prepare a normal PR branch lockfile update and verify downstream PR #156 CI.
- **2026-11-26 (expanded Node matrix run started):** PR #157 exact-head workflow run #45694056878 is running on commit `30964e93f1e6523ef0c6466a9208df9e1e5c4aed`. Checkout and Node setup passed; npm semver remediation is currently executing. Candidate `npm ci`, Handlebars assertion, Node 20 compile/test/lint/VSIX packaging, Node 22 reinstall and compile/test/lint/VSIX packaging, audit report and artifact upload are queued behind that step. No result is claimed for these pending checks.
- **2026-11-26 (PR #157 full Node 20/22 regression matrix passed):** Exact-head run #45694056878 on `30964e93f1e6523ef0c6466a9208df9e1e5c4aed` completed successfully. Every step passed: semver remediation candidate generation (`npm audit fix --package-lock-only`, no `--force`), `npm ci --ignore-scripts`, Handlebars `4.7.10` assertion, Node 20 compile/Jest/ESLint/VSIX packaging, Node 22 reinstall and compile/Jest/ESLint/VSIX packaging, audit JSON generation and artifact upload. Artifact #15060520922 (75,159 bytes; SHA-256 `2e10ac750e84c3d8d0b2b86cdd23c9185441a078021b616a3ce21638b1ee25a4`) inspected: lockfile contains 767 package entries, root dependency declarations remain unchanged (`uuid:^9.0.0`; dev dependencies as declared), Handlebars resolves to `4.7.10`; audit remains 11 records (0 critical, 8 high, 3 moderate, 0 low). The semver-safe remediation command reports `up to date` and did not alter the lockfile graph; the 11 findings persist. The artifact has passed compile/test/lint/package on both supported Node versions, but is still a workflow artifact, not committed to a PR branch. Thus #157 is a successful validation harness, not a completed vulnerability fix. Remaining audit entries include `@azure/identity`/`@azure/msal-node`, `@typescript-eslint` 6.x packages, `@vscode/vsce` 3.x, `glob`, `minimatch`, and `uuid`; the latter's proposed fix is major `uuid@14.0.3` and is not included. Next task is a separately scoped compatibility assessment for direct major-version boundaries (`@typescript-eslint` 6→7, `@vscode/vsce` 3→4 and `uuid` 9→14) before any manifest changes. The lockfile candidate still requires a normal PR-branch commit and downstream CI before merge. PR #157 remains draft; no merge, force-upgrade or branch-protection change performed.
- **2026-11-26 (next dependency task: remove unused direct uuid dependency; PR #158):** Following the successful full Node matrix on PR #157, reviewed the remaining advisory inventory and inspected repository-wide GitHub code search for `uuid`. The only code-search result was `package.json`; no source import/use was found. The root `uuid:^9.0.0` dependency was therefore identified as unused and removable without changing runtime source or migrating to vulnerable/major uuid releases. Created draft PR #158 (`security/remove-unused-uuid`) stacked on PR #156. Its manifest diff removes only the direct `uuid` declaration (verified minimal one-line deletion). Added `.github/workflows/remove-unused-uuid.yml`, read-only, to regenerate the lockfile without `--force`, run `npm ci`, assert uuid is no longer a root dependency, run compile/Jest/ESLint/VSIX packaging on Node 20 and Node 22, generate a fresh audit JSON and upload the candidate lockfile/report. PR #158 head `62c46a0fab38dc40affc0eacff0040fda3bac835`; PR is open, draft, mergeable. No workflow run was visible in Actions or commit-associated run lookup at tracker update time; CI and audit artifact remain pending. This removes the unused direct declaration only; uuid may still appear transitively and the audit must confirm whether the advisory is eliminated. No lockfile was committed, no major upgrades/force flags used, and no PR merged.
- **2026-11-26 (PR #158 CI started):** GitHub Actions has now created four exact-head runs for `62c46a0fab38dc40affc0eacff0040fda3bac835`: Remove Unused uuid Dependency #45696569362, npm Dependency Security Audit #45696569340, TypeScript CI #45696569319, and npm Lockfile Reconciliation #45696569253. All four were `in_progress` at the time of this update. No CI result or post-removal audit count is claimed yet.
- **2026-11-26 (PR #158 early CI observations):** The dedicated removal workflow #45696569362 has regenerated the lockfile on both Node 20 and 22, and both jobs passed `npm ci` plus the assertion that `uuid` is no longer a root dependency. Compile/test/lint/package is still running in both matrix jobs; audit generation and artifact upload remain pending. The normal TypeScript CI #45696569319 and dependency audit #45696569340 failed at `npm ci` because the candidate lockfile is generated only inside the dedicated workflow and has not yet been committed to the branch; compile/tests/audit steps were consequently skipped. Lockfile reconciliation run #45696569253 passed lockfile consistency and Handlebars assertion and is still generating its audit report. This is a known lockfile-commit sequencing blocker, not evidence of a source compilation failure. Do not claim PR #158 CI complete until the dedicated matrix and audit artifact finish, and do not merge before the reviewed lockfile is committed and all standard workflows pass.
- **2026-11-26 (PR #158 completed validation; UUID advisory remains transitively):** Exact-head run #45696569362 on `62c46a0fab38dc40affc0eacff0040fda3bac835` completed successfully for both Node 20 and Node 22. Both matrix jobs regenerated the lockfile, passed `npm ci`, verified `uuid` is absent from root dependencies, and passed compile, Jest tests, ESLint and VSIX packaging. Node 20 generated and uploaded artifact #15059979822 (82,080 bytes; SHA-256 `8708f9e53bc1b9764648ebe7a540b277e2520c1c9e79b9a19f198bacaa6da306`). Inspected artifact: lockfile root has no uuid dependency; one transitive `node_modules/@azure/msal-node/node_modules/uuid` remains at `8.3.2`. The artifact's npm audit JSON reports 29 package-level findings (0 critical, 20 high, 8 moderate, 1 low), including `uuid` moderate (<11.1.1), so removing the unused direct declaration does NOT eliminate the UUID advisory. It is still a valid dependency hygiene improvement, but must not be described as resolving the UUID vulnerability. Audit and TypeScript standard workflows #45696569340 and #45696569319 failed at `npm ci` on the PR branch because package-lock.json is not yet committed alongside the manifest change; their compile/test/audit stages were skipped. Run #45696569253 (lockfile reconciliation) passed its manifest-lock consistency and Handlebars assertion and completed successfully. The lockfile remains an artifact pending a deliberate reviewed commit. Next: decide whether to commit the candidate lockfile to PR #158 and rerun standard CI; separately assess a safe transitive UUID override/update compatible with `@azure/msal-node` and the rest of the graph. Do not use `--force` or claim audit clean. PR #158 remains draft and unmerged.
- **2026-11-26 (transitive UUID compatibility assessment):** Inspected the reconciled lockfile dependency contract before attempting an override. `@azure/msal-node@3.8.4` declares `uuid:^8.3.0` and currently resolves its nested `uuid@8.3.2`; the npm audit advisory range flags UUID versions `<11.1.1`. The root application's direct `uuid:^9.0.0` was separate and is now removed in PR #158. A global override to UUID 11.x would violate the upstream `@azure/msal-node` declared major range (`^8.3.0`) and risks runtime/API incompatibility; no forced override or unverified major migration was applied. Safe next route is to identify an `@azure/msal-node`/`@azure/identity` release whose declared UUID dependency is patched, or verify an upstream-supported patched release/override in an isolated candidate with dedicated tests. Current #158 audit still shows UUID moderate transitively, so this advisory remains open.
- **2026-11-26 (transitive UUID remediation candidate identified; PR #159):** Reopened the canonical tracker, confirmed PRs #156–#158 remain open draft PRs, and resumed the next unblocked task: remove the vulnerable UUID 8.x transitive dependency without a cross-major override. Inspected the reconciled lockfile: `@azure/identity@4.13.0` permits `@azure/msal-node@^3.5.0`, resolving `@azure/msal-node@3.8.4` with `uuid:^8.3.0` and nested `uuid@8.3.2`. Upstream Microsoft release notes establish a compatible remediation path: `@azure/identity@4.13.2` raises its minimum MSAL Node dependency to `^5.1.5`, and the MSAL Node 5.1.5 changelog explicitly records replacement of UUID with Node's built-in `node:crypto` to address the UUID advisory. This is an upstream-supported dependency migration, not a forced UUID override. Added draft PR #159 on `security/azure-msal-uuid-remediation`, stacked on #158, with a read-only candidate workflow. The workflow updates only the lockfile's Azure Identity dependency graph, asserts identity 4.13.2 / MSAL Node 5.1.5 / no MSAL UUID dependency or UUID 8.x package, then runs `npm ci`, compile, Jest, ESLint and VSIX packaging on Node 20 and 22 and uploads an audit/lockfile artifact. Commit: `5d52e24547fda97464bfaeccdb076944248785d3`; PR: https://github.com/Veeresh-11/Loco-Agent/pull/159. At tracker update time no Actions run was yet visible for this head, so candidate lockfile generation, graph assertions, regression matrix and audit remain pending. External evidence: Azure Identity 4.13.2 changelog (https://github.com/Azure/azure-sdk-for-js/blob/main/sdk/identity/identity/CHANGELOG.md) and MSAL Node changelog (https://github.com/AzureAD/microsoft-authentication-library-for-js/blob/dev/lib/msal-node/CHANGELOG.md). No lockfile or dependency manifest change has been committed, no force upgrade used, and no PR merged. Next: inspect #159 exact-head CI and its audit artifact; if the graph assertion or compatibility tests fail, stop and revise rather than broadening overrides.

- **2026-11-26 (PR #159 exact-head CI launched):** GitHub Actions run #45697382868 is now running against PR #159 head `5d52e24547fda97464bfaeccdb076944248785d3`. Both Node 20 and Node 22 matrix jobs started and completed checkout; Node setup was in progress at last inspection. Lockfile update, candidate installation, dependency assertions, compile/test/lint/package, audit generation and artifact upload have not yet completed. No validation result is claimed while the run is in progress.

- **2026-11-26 (PR #159 first candidate run diagnosed; assertion corrected):** Exact-head run #45697382868 on initial PR head `5d52e24547fda97464bfaeccdb076944248785d3` failed in both Node 20 and Node 22 jobs after lockfile update and `npm ci` succeeded. The failure was an overly strict workflow assertion: npm resolved `@azure/identity@4.13.1`, while the workflow required exactly 4.13.2. Compile/tests/lint/package and audit steps were skipped; no artifact was produced and no runtime failure was observed. Corrected the workflow in commit `cf10160bbe1424f530a1fc0dad86c1338e86eb2d` to assert the documented compatible minimums (`@azure/identity>=4.13.1`, `@azure/msal-node>=5.1.5`), confirm MSAL no longer declares UUID, and report all UUID packages without incorrectly failing on unrelated UUID dependencies. Updated PR #159 description accordingly. New exact-head run #45697878635 is queued against the corrected head; validation and audit are pending. This correction does not claim the advisory is fixed until the fresh graph and npm audit artifact are inspected.

- **2026-11-26 (PR #159 compatible MSAL candidate validated):** Reopened the canonical tracker and verified PR #159 remains open/draft/unmerged at exact head `cf10160bbe1424f530a1fc0dad86c1338e86eb2d`. Corrected exact-head workflow run #45697878635 completed successfully on Node 20 and Node 22: both jobs passed lockfile update, `npm ci`, patched MSAL dependency assertions, TypeScript compile, Jest, ESLint and VSIX packaging. Node 20 additionally generated and uploaded artifact #15061857385 (82,004 bytes; SHA-256 `eae07148d5a72844547ff031c34685e0c9ec8deeb3ba19a08ae478d051ace616`); Node 22's separate audit/artifact steps were intentionally skipped by workflow conditions. Inspected the artifact: candidate lockfile contains 785 package entries; `@azure/identity@4.13.1` resolves `@azure/msal-node@5.6.0`, whose dependency list no longer includes UUID; no `uuid` package remains in the candidate lockfile. Candidate npm audit reports 28 findings (0 critical, 22 high, 5 moderate, 1 low), so this only resolves the transitive UUID finding and does not make the dependency graph audit-clean. Important sequencing note: the validated lockfile exists only in artifact #15061857385; the PR branch's committed `package-lock.json` is still stale (root still lists the removed UUID dependency), so normal TypeScript/dependency-audit workflows have not yet been rerun against the candidate. No lockfile commit or merge was made. PR #159 remains draft; PR #158 and its parent stack remain unmerged. **Next:** reconcile/commit the exact artifact lockfile to the PR branch, then rerun standard TypeScript CI and dependency audit on that committed exact head; separately triage the remaining 28 audit records by semver-compatible vs major-version fixes before attempting further dependency changes.

- **2026-11-26 (PR #159 artifact reconciliation and residual audit triage):** Re-downloaded and inspected exact artifact #15061857385 from successful exact-head run #45697878635 (artifact SHA-256 `eae07148d5a72844547ff031c34685e0c9ec8deeb3ba19a08ae478d051ace616`). Confirmed the generated lockfile root has no direct dependency section for UUID, `@azure/identity@4.13.1` resolves `@azure/msal-node@5.6.0`, and the full 785-entry package graph contains no `uuid` package. Confirmed PR #159's committed `package.json` already matches PR #158's UUID removal, but its committed `package-lock.json` still declares stale root `uuid:^9.0.0`; therefore the candidate artifact is not yet reconciled to the branch and standard TypeScript/npm audit workflows remain unverified on the candidate. Inspected the artifact's complete npm audit JSON: 28 findings (0 critical, 22 high, 5 moderate, 1 low). Most report a semver-compatible fix, including Azure Identity/MSAL, Babel, TypeScript-ESLint 6.x, and transitive packages; exceptions include `@vscode/vsce` (npm proposes `2.32.0` as a semver-major downgrade relative to the current 3.x line) and `glob` whose reported fix is coupled to that vsce change. Do not apply blanket `npm audit fix --force`; assess each remaining direct dependency's declared range and compatibility, and isolate any major migration. The UUID advisory is removed from this candidate graph, but the overall audit remains non-clean. PR #159 remains open/draft/unmerged; PRs #156–#158 remain in the dependency stack. **Next required action:** commit/reconcile the exact generated lockfile with the branch manifest in PR #159, then rerun standard TypeScript CI and dependency audit on that exact commit; after that, handle remaining audit items in narrowly scoped semver-compatible batches and evaluate major migrations separately. No merge or force upgrade performed.

- **2026-11-26 (PR #159 exact-artifact lockfile reconciliation initiated):** Added a narrowly scoped, one-time reconciliation workflow in commit `97fa8c9875606a743c49a7a406cea18ed44f432a` (`.github/workflows/reconcile-azure-lockfile.yml`). It downloads only the previously reviewed artifact #15061857385 from exact successful run #45697878635, validates the lockfile against the branch manifest and expected Azure Identity 4.13.1/MSAL Node 5.6.0 versions, asserts there are no UUID packages, runs `npm ci`, then commits that exact artifact lockfile to the PR branch and dispatches the standard TypeScript CI and npm dependency audit workflows. It uses a one-run scoped write permission and immutable action pins; the prior candidate workflow remains read-only. Reconciliation run #45699848763 started on commit `97fa8c9875606a743c49a7a406cea18ed44f432a`. Checkout and Node setup passed; artifact download passed; candidate graph assertions and `npm ci` are in progress. The lockfile has not yet been committed by the reconciliation workflow, and standard checks have not yet been dispatched. PR #159 remains draft/unmerged. **Next:** verify the reconciliation job completes, record the new lockfile commit, then inspect exact-commit TypeScript CI and npm audit results. Do not claim lockfile reconciliation or standard CI success until confirmed.

- **2026-11-26 (PR #159 exact candidate lockfile committed; standard PR checks running):** Reconciliation run #45699848763 successfully downloaded artifact #15061857385, validated the exact 785-entry graph (`@azure/identity@4.13.1`, `@azure/msal-node@5.6.0`, zero UUID package paths), and passed `npm ci`. It committed the artifact lockfile to PR #159 in commit `09f02ee6df7bc3f0f3954a62c7c70a84f817c8b2`; branch `package-lock.json` now has no stale root dependencies and matches the PR manifest. The reconciliation job's final dispatch step failed because the standard TypeScript and npm audit workflows do not declare `workflow_dispatch`; a permission adjustment did not change that trigger limitation. The lockfile commit itself triggered the normal pull-request workflows. The temporary reconciliation workflow was removed after use (deletion commit `3350ef8c336efa11a37e81a21c65d3c141bb6f0d`; no permanent writeback workflow remains). Standard PR workflows on follow-up head `cd66b2f1113b19e3b0e14325610ca79ecaed6445` are in progress: TypeScript CI #45699968999, npm Dependency Security Audit #45699969065, Azure MSAL candidate matrix #45699968837, lockfile reconciliation #45699968842, and unused-UUID regression #45699969004. The latest PR head includes removal of the temporary workflow; the lockfile commit is an ancestor of this tested head. These checks have not yet completed, so no standard CI/audit pass is claimed. **Next:** await and inspect all exact-lockfile PR runs; if green, separately triage the 28 remaining audit findings without force upgrades. PR #159 remains draft/unmerged.


- **2026-11-26 (PR #159 committed-lockfile exact-head validation completed):** Rechecked the final PR #159 head `3350ef8c336efa11a37e81a21c65d3c141bb6f0d`. All five exact-head workflows completed successfully: Azure MSAL Transitive UUID Remediation #45700055382 (Node 20/22), TypeScript CI #45700055411 (Node 20/22), npm Lockfile Reconciliation #45700055451, npm Dependency Security Audit #45700055473, and Remove Unused uuid Dependency #45700056442 (Node 20/22). The standard npm audit job passed installation/report generation and uploaded artifact #15062562003 (SHA-256 `e1c7e1977aa3e7ce5e9a848933c8393ec55c3e1ff5ef1d8b2e0c5d50ae5360d6`). Inspected its report: 28 vulnerable package records remain (0 critical, 22 high, 5 moderate, 1 low); UUID is absent, confirming the Azure MSAL migration removes the transitive UUID finding. Residual records include semver-compatible fixes across Azure/Babel/TypeScript-ESLint and other transitive packages; `@vscode/vsce`'s suggested `2.32.0` is a major-version downgrade from the current 3.x line, and the `glob` fix is coupled to that downgrade. PR #159 remains draft/open/unmerged. **Next task executed:** created draft PR #160, branch `security/semver-safe-audit-remediation`, stacked directly on #159, with a read-only workflow to generate a `npm audit fix --package-lock-only` candidate (no `--force`), validate `npm ci`, compile/Jest/ESLint/VSIX on Node 20 and 22, and upload a lockfile plus machine-readable audit report. PR #160 head `987fa2a518f9566ae73dda9dd9e01fa0ae04730b`; exact-head workflow run and artifact inspection are pending. Major-only `@vscode/vsce` migration/downgrade is deliberately excluded. No dependencies were changed by the new PR workflow, no PR was merged, and independent review remains outstanding.


- **2026-11-26 (PR #160 semver-safe candidate generation passed; regression matrix in progress):** Exact-head run #45700549071 on `987fa2a518f9566ae73dda9dd9e01fa0ae04730b` successfully completed the non-forced `npm audit fix --package-lock-only` candidate-generation step, `npm ci --ignore-scripts` candidate validation, and the assertion that `handlebars@4.7.10` remains resolved. At latest inspection the Node 20 compile/Jest/ESLint/VSIX step was still running; Node 22 validation, audit JSON generation and artifact upload were pending. Therefore this is not yet a successful end-to-end run, and no candidate lockfile has been committed. PR #160 remains draft/open. **Next:** await the full Node 20/22 matrix and inspect the uploaded machine-readable audit report; only then decide whether any candidate lockfile change is safe to commit. No `--force`, manifest range change, major upgrade or merge was performed.


- **2026-11-26 (PR #160 semver-safe candidate validation completed; residual audit triage):** Reopened PR #160 and its exact-head Actions run. Run #45700549071 on head `987fa2a518f9566ae73dda9dd9e01fa0ae04730b` completed successfully: candidate generation with `npm audit fix --package-lock-only` (no `--force`), candidate `npm ci`, Handlebars 4.7.10 assertion, compile/Jest/ESLint/VSIX packaging on Node 20 and Node 22, audit JSON generation and artifact upload all passed. Downloaded and inspected artifact #15062567683 (SHA-256 `51f73ecc97bf4cf948567213c468a5836a828858e444ad004af68aaabe66e827`). Candidate lockfile has 766 package entries; Handlebars 4.7.10 remains, Azure Identity 4.13.1/MSAL Node 5.6.0 remain, and UUID is absent. Candidate npm audit report contains 10 package-level vulnerable records: 0 critical, 8 high, 2 moderate, down from the prior committed graph's 28 records (0 critical, 22 high, 5 moderate, 1 low). Remaining records are Azure Identity/MSAL Node, TypeScript-ESLint 6.x, @vscode/vsce, glob and minimatch. The audit JSON marks fixes available for these records, but that flag alone does not establish that each fix fits the repository's declared dependency ranges; notably the direct TypeScript-ESLint dependencies remain on 6.x under `^6.0.0`, while their advisory ranges extend through 7.5.0, and @vscode/vsce remains on 3.9.2 under `^3.7.1`. Do not force a major upgrade or assume these are safe lockfile-only changes. The candidate artifact is read-only and has not been committed; PR #160 remains draft/open/unmerged, and no dependency manifest changes or merges were made. **Next:** inspect each remaining advisory's patched version and parent dependency constraints, then implement only explicitly compatible targeted updates in a fresh candidate and rerun exact-head Node 20/22 CI plus audit.

- **2026-11-26 (PR #160 residual advisory compatibility triage and targeted Azure identity remediation):** Inspected the full machine-readable report from candidate artifact #15062567683 rather than relying only on npm's `fixAvailable` flag. Identified the MSAL Node advisory GHSA-xcx6-jx8p-x3h5: affected versions are `>=5.0.0-beta.0 <7.1.0`, patched in 7.1.0. The candidate's `@azure/identity@4.13.1` declares `@azure/msal-node:^5.1.0`, so it cannot safely resolve the patched MSAL major. Verified the published `@azure/identity@4.14.1` release declares `@azure/msal-node:^7.1.0`; the existing parent `@vscode/vsce@3.9.2` declares `@azure/identity:^4.1.0`, so 4.14.1 is within the parent semver range. Microsoft MSAL changelog confirms 7.1.0 is the advisory fix and 7.1.2 is a subsequent patch release. Added a guarded workflow step to update only the Azure Identity lockfile subtree via `npm update @azure/identity --package-lock-only`, then assert Identity 4.14.1 and an MSAL Node 7.x resolution before clean installation and the existing Node 20/22 compile/Jest/ESLint/VSIX matrix. Workflow change committed to PR #160 in `774c4b2bc2f45edb946667bcb99beab42b28567c`; no manifest range was changed, no force override was used, and no lockfile candidate has yet been committed. Remaining TypeScript-ESLint 6.x advisories require a major-version compatibility decision; the glob/minimatch advisories require parent-range updates because current `@vscode/vsce@3.9.2` declares glob `^13.0.6` and minimatch `^10.2.2`, while the published fixes require glob 14.0.2 and minimatch 11.0.1. No unsafe cross-major override/downgrade was applied. PR #160 remains draft/open/unmerged. **Next:** validate the new exact-head workflow run; if the Azure identity/MSAL upgrade passes, inspect its audit artifact and then plan isolated TypeScript-ESLint and vsce/glob migration work.


- **2026-11-26 (PR #160 Azure/MSAL candidate attempt diagnosed; workflow corrected):** Inspected exact-head run #45701652398 for commit `774c4b2bc2f45edb946667bcb99beab42b28567c`. The run failed at the targeted Azure Identity update step before candidate install/tests: `npm update @azure/identity --package-lock-only` retained locked `@azure/identity@4.13.1` (the declared range was satisfied), so the workflow's expected 4.14.1 assertion correctly stopped execution; all subsequent validation/audit steps were skipped. This is a candidate-generation/selection failure, not a runtime regression or a passing remediation. Corrected the workflow on PR #160 in commit `e300868899035fcfa62ee84f6baeeb2e2ac6a0f1`: it now applies a temporary exact `overrides.@azure/identity=4.14.1` only while generating the lockfile, restores the original `package.json` immediately, then asserts the patched Identity/MSAL dependency chain. The override is not intended to persist in the repository manifest; the candidate must still pass clean `npm ci`, Node 20/22 compile/Jest/ESLint/VSIX and audit before acceptance. No lockfile candidate has been committed, no manifest range was changed, and no merge occurred. PR #160 remains draft/open. **Next:** inspect the new exact-head workflow run and its audit artifact; if the temporary override does not produce a compatible install, stop and reassess rather than force an upgrade.
- **2026-11-26 (PR #160 Azure identity candidate blocked by Node 20 engine; TypeScript-ESLint migration assessed):** Reopened the tracker and inspected exact-head PR #160 run #45701867341 on commit `e300868899035fcfa62ee84f6baeeb2e2ac6a0f1`. The temporary override successfully resolved `@azure/identity@4.14.1` and `@azure/msal-node@7.2.3`, reducing the candidate audit output from 10 to 8 vulnerable package records (2 moderate, 6 high), but npm reported that Azure Identity 4.14.1 and `@azure/core-process@1.0.0` require Node `>=22.0.0`; the project explicitly validates Node 20 and 22. The workflow then stopped at its version assertion before clean install, tests, packaging, audit JSON or artifact upload. The assertion also used an over-escaped 7.x regex, so the observed failure is a workflow assertion defect, not proof the dependency itself failed installation. Regardless, the Node engine requirement makes this candidate unsuitable for the supported Node 20 matrix; do not commit it or suppress engine warnings. PR #160 remains draft/open/unmerged and no lockfile or manifest change was committed.

  Assessed the next isolated TypeScript-ESLint advisory boundary against the current manifest/lockfile: direct `@typescript-eslint/eslint-plugin` and `@typescript-eslint/parser` are constrained to `^6.0.0` and resolve to 6.21.0; ESLint resolves to 8.57.1. Published TypeScript-ESLint 7.18.0 metadata shows Node `^18.18.0 || >=20.0.0` and ESLint peer range `^8.56.0`, which is compatible with the repository's Node 20/22 and ESLint 8.57.1 baselines. This makes a coordinated direct major bump of both parser and plugin to 7.18.0 a viable *candidate for isolated CI validation*, not an accepted fix. Next task: create a separate draft PR for the coordinated TypeScript-ESLint 6→7 migration, run clean install, compile, Jest, ESLint and VSIX packaging on Node 20/22, and inspect the resulting audit report. Keep the Azure/MSAL path blocked unless a patched Azure Identity release supports Node 20 or the project's supported Node policy is deliberately changed and reviewed. Sources for published package metadata: https://github.com/apache/atlas/blob/ATLAS-5121/dashboard/package-lock.json and https://github.com/typescript-eslint/typescript-eslint/releases (verify exact release metadata before implementation).
- **2026-11-26 (next task executed: isolated TypeScript-ESLint 6→7 migration candidate PR #161):** Following the Node 20 engine blocker in PR #160, created draft PR #161 on branch `security/typescript-eslint-v7-remediation`, stacked on PR #159. The only manifest changes upgrade `@typescript-eslint/eslint-plugin` and `@typescript-eslint/parser` together from `^6.0.0` to `^7.18.0`; ESLint remains `^8.40.0` (locked 8.57.1), and no other direct dependency range was changed. Added a read-only workflow that generates the candidate lockfile, asserts both packages resolve exactly to 7.18.0 with Node 20 and ESLint 8.56-compatible peer metadata, runs clean `npm ci`, compile, Jest, ESLint and VSIX packaging on Node 20 and Node 22, then uploads the candidate lockfile and npm audit JSON. Published 7.18.0 package metadata confirms Node `^18.18.0 || >=20.0.0` and ESLint peer `^8.56.0`; this fits the repository's Node 20/22 and ESLint 8.57.1 validation targets (external metadata evidence: https://apache.googlesource.com/atlas/+/refs/heads/ATLAS-5121/dashboard/package-lock.json). PR #161: https://github.com/Veeresh-11/Loco-Agent/pull/161; initial head `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0`; manifest commit `283b084a7e6f6389efb56f441a8a8f9435ed96ad`; workflow commit `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0`. PR is open/draft and mergeable; no exact-head Actions run was visible at the latest check, so candidate generation, clean install, Node 20/22 regression matrix, artifact and audit results are pending. No lockfile candidate was committed, no `--force` used, and no PR merged. **Next:** inspect the exact-head run and its artifact; if all validation passes, reconcile the reviewed lockfile in a normal PR commit and rerun standard TypeScript/audit/package workflows. PR #160 remains blocked because Azure Identity 4.14.1 requires Node 22+; the @vscode/vsce/glob/minimatch migration remains a separate compatibility task.
- **2026-11-26 (PR #161 exact-head validation underway; candidate lockfile install accepted):** Rechecked PR #161 head `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0` and Actions. Dedicated candidate run #45702263404 successfully generated the lockfile, asserted both TypeScript-ESLint packages resolve to 7.18.0 with compatible engine/peer metadata, and passed clean `npm ci` on Node 20. Its Node 20 compile/Jest/ESLint/VSIX step was still running; Node 22 reinstall/matrix, audit report and artifact upload were pending, so the migration is not yet CI green. The PR-triggered standard TypeScript CI #45702263486 and npm Dependency Security Audit #45702263223 failed at `npm ci` because the candidate lockfile is generated inside the dedicated read-only workflow and is not yet committed to the PR branch; this is the known lockfile sequencing issue, not evidence of a compile/test regression. The PR-triggered npm Lockfile Reconciliation run #45702263199 passed lockfile generation, manifest consistency and Handlebars 4.7.10 assertions, generated audit data and uploaded artifact #15062699159 (81,784 bytes; SHA-256 `e4dca42731e2e2ec54250d563e7b0ac4664d74b07823035748025d8860cf29a5`). The Remove Unused uuid workflow's Node 22 job #139515140710 passed compile/Jest/ESLint/VSIX; its Node 20 job also passed those steps and was generating its audit artifact at latest inspection. These workflows validate adjacent baseline work but do not substitute for PR #161's complete matrix. PR #161 remains draft/open/unmerged; no lockfile has been committed and no dependency migration is accepted yet. **Next:** finish run #45702263404, inspect its audit artifact, then commit only the exact validated lockfile candidate through a normal PR update and rerun standard CI/audit on that commit.
- **2026-11-26 (PR #161 full matrix passed; audit disproved v7 as a security fix; PR #162 v8 candidate opened):** Rechecked exact-head run #45702263404 for PR #161 commit `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0`. The dedicated TypeScript-ESLint v7 candidate workflow completed successfully on both Node 20 and Node 22: candidate lock generation, exact v7.18.0/engine/peer assertions, clean `npm ci`, compile, Jest, ESLint and VSIX packaging all passed. Downloaded and inspected artifact #15062893411 (81,790 bytes; SHA-256 `981915b2735fcb5cbb47fbb4f8c759955f537d4e558cd5e71507c88235085608d`), containing candidate lockfile and npm audit JSON. Audit totals remain 28 vulnerable package records: 0 critical, 17 high, 10 moderate, 1 low. Crucially, `@typescript-eslint/eslint-plugin`, `@typescript-eslint/parser`, `@typescript-eslint/type-utils`, `@typescript-eslint/typescript-estree`, and `@typescript-eslint/utils` are reported affected through versions 8.72.2; the candidate's 7.18.0 is therefore still vulnerable. Do **not** commit the v7 candidate lockfile or mark PR #161 as a security remediation despite its green compatibility matrix. Standard TypeScript CI #45702263486 and npm audit #45702263223 on the v7 PR head failed at `npm ci` because the candidate lockfile was generated only inside the isolated workflow and not committed; the dedicated candidate workflow is the valid source for its compatibility matrix.

  Executed the next task: created draft PR #162, branch `security/typescript-eslint-v8-remediation`, based directly on PR #159, to test a coordinated parser/plugin upgrade to 8.74.0. This version is beyond the audit's affected range ending at 8.72.2. Published package metadata shows Node `^18.18.0 || ^20.9.0 || >=21.1.0` and ESLint peer `^8.57.0 || ^9.0.0 || ^10.0.0`, matching the project's Node 20/22 and ESLint 8.57.1 targets (sources: https://www.npmjs.com/package/%40typescript-eslint/eslint-plugin?activeTab=versions ; https://www.npmjs.com/package/%40typescript-eslint/parser?activeTab=versions ; https://github.com/typescript-eslint/typescript-eslint/releases). Added a separate read-only workflow to generate the candidate lockfile, assert both packages at 8.74.0 and the compatible peer/engine ranges, run clean install/compile/Jest/ESLint/VSIX on Node 20 and 22, and upload lockfile plus npm audit JSON. PR #162: https://github.com/Veeresh-11/Loco-Agent/pull/162; head `78bc7adae93b9bb96900cbcc60722108ab1adffa`; manifest commit `4ec83cf96bf17501e868634bbcd9d9b04da9a0d4`; workflow commits `e5ec1199143f614997f986314c7a8e7274b88a26` and `78bc7adae93b9bb96900cbcc60722108ab1adffa`. PR is open/draft and mergeable; no workflow run was visible at the latest check, so v8 candidate generation and validation are pending. No lockfile committed, no force upgrades, and no PR merged. **Next:** inspect PR #162's exact-head workflow run and audit artifact; accept only if the direct and transitive TypeScript-ESLint advisories clear and the full Node 20/22 matrix passes. PR #161 remains a successful compatibility experiment but not an accepted security fix.
- **2026-11-26 (PR #162 v8 matrix passed; TypeScript-ESLint advisories cleared; next packaging-tool major is blocked by Node 20 policy):** Rechecked PR #162 exact head `78bc7adae93b9bb96900cbcc60722108ab1adffa`. Dedicated workflow run #45762287646 completed successfully: generated the v8 candidate lockfile, asserted parser/plugin 8.74.0 plus Node/ESLint peer metadata, passed clean `npm ci`, compile, Jest, ESLint and VSIX packaging on Node 20 and Node 22, generated the audit report and uploaded artifact #15090219391 (82,195 bytes; SHA-256 `1f75de14e84b80a2dd399c15c1a59a1856c04a69001fee67c2a335d06062357b`). Inspected both files in the artifact. All TypeScript-ESLint advisory records that remained on v7 (plugin, parser, type-utils, typescript-estree, utils) are absent from the v8 audit output; the candidate audit fell from 28 to 23 vulnerable package records (0 critical, 17 high, 5 moderate, 1 low). This is a real improvement but the overall dependency graph remains vulnerable. Remaining notable records include Azure Identity/MSAL, @vscode/vsce, glob, minimatch, and other transitive packages. The candidate lockfile remains generated only in the dedicated workflow. Standard TypeScript CI #45762287595 and npm audit #45762287530 failed at locked `npm ci` for the same uncommitted-lockfile sequencing reason; the dedicated run is green for candidate compatibility. Lockfile reconciliation #45762287504 and unused-uuid validation #45762287550 passed. PR #162 remains draft/open; no candidate lockfile committed and no merge.

  Investigated the next @vscode/vsce/glob/minimatch advisory cluster before attempting a major bump. Audit fix metadata proposes `@vscode/vsce@4.1.1`, but published package metadata explicitly requires Node 22+, which conflicts with the project's existing Node 20 validation/support policy (npm package requirements: https://www.npmjs.com/package/%40vscode/vsce?activeTab=code; upstream package manifest: https://github.com/microsoft/vscode-vsce/blob/main/package.json). The upstream 3.9.3-6 tag's package manifest instead requires Node `>=20.19`, but its declared dependencies still include `glob@^13.0.6` and `minimatch@^10.2.2`, which fall within the current audit's affected ranges; it is not a proven fix either (tag manifest: https://github.com/microsoft/vscode-vsce/blob/2aa478719e5a6c46b14a6c623c26f411f4b94942/package.json). Do not bump to 4.1.1 or pin a prerelease and claim remediation while Node 20 remains supported. Next: keep the vsce/glob/minimatch cluster blocked pending a Node policy decision or a Node-20-compatible upstream release, and work on the remaining independently patchable audit records (Azure/MSAL Node-engine-compatible route, plus fast-uri, form-data, js-yaml, linkify-it, lodash, markdown-it, picomatch, qs, tmp, underscore, undici, brace-expansion, browserslist, ajv and baseline-browser-mapping) in isolated compatibility candidates.
- **2026-11-26 (next task executed: semver-safe transitive audit candidate PR #163 opened):** Rechecked PR #162's exact-head workflow #45762287646 and its audit artifact #15090219391. The TypeScript-ESLint v8.74.0 candidate passed clean install, compile/Jest/ESLint/VSIX on Node 20 and Node 22; audit output contains 23 vulnerable package records (0 critical, 17 high, 5 moderate, 1 low), with TypeScript-ESLint advisory records cleared. The unresolved findings include independently patchable transitive packages and the Node-20-blocked Azure/vsce dependency clusters. Executed the next task by creating draft PR #163 on branch `security/semver-safe-transitive-audit-remediation`, based on PR #162. Added a read-only candidate workflow that runs default `npm audit fix --package-lock-only` (no `--force`), asserts `package.json` is byte-for-byte unchanged, then validates clean installs, compile, Jest, ESLint and VSIX packaging on Node 20/22 and uploads candidate lockfile plus audit JSON. PR #163: https://github.com/Veeresh-11/Loco-Agent/pull/163; head `4b408707ce27dbaf17480957bfa8e83aa4723543`; workflow commit `4b408707ce27dbaf17480957bfa8e83aa4723543`. PR is open/draft and mergeable; no Actions run was visible immediately after PR creation, so candidate lockfile generation, Node matrix, audit reduction and artifact review are pending. No lockfile or manifest change committed, no force upgrade, and no merge. **Next:** inspect PR #163's exact-head run; review the candidate lockfile diff and npm audit report, and accept only if manifest remains unchanged, both Node matrices pass, and the vulnerable package set is demonstrably reduced.

- **2026-11-26 (PR #163 candidate workflow failure diagnosed and hardened):** Rechecked the canonical tracker and PR #163. Exact-head run #45763804530 (head `4b408707ce27dbaf17480957bfa8e83aa4723543`) failed in the audit-fix step before either Node matrix ran. Job logs show `npm audit fix --package-lock-only --ignore-scripts --no-fund` successfully rewrote the candidate lockfile but returned exit code 1 because six advisories remained (3 moderate, 3 high: Azure/MSAL, brace-expansion, glob/minimatch and the vsce dependency chain). The shell's default `-e` behavior stopped the job before the manifest equality assertion and subsequent validation, so this was a workflow control-flow issue, not evidence that the candidate lockfile itself failed installation. Fixed the workflow on PR #163 with commit `f6378859b5e9197ccaca8344d4665514f9562186`: capture the audit-fix exit code without aborting, preserve the byte-for-byte `package.json` assertion, and continue to clean-install/test/lint/package and final audit reporting so residual advisories can be evaluated rather than masking compatibility evidence. PR remains draft/open and unmerged. At the time of this tracker update, GitHub had not yet exposed a run for the new head, so candidate Node 20/22 validation, artifact review and audit reduction remain pending. No lockfile/manifest change was committed; no `--force` used. **Next:** obtain an exact-head run for `f6378859b5e9197ccaca8344d4665514f9562186`, inspect its generated lockfile/audit artifact and accept only compatible, demonstrably improved changes.

- **2026-11-26 (PR #163 exact-head candidate validation passed; audit reduced to six records):** Rechecked the canonical tracker, PR #163 and exact-head workflow. Follow-up head `f6378859b5e9197ccaca8344d4665514f9562186` passed workflow run [#45764377804](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45764377804). The single candidate job completed successfully, which means candidate lockfile generation, the unchanged-`package.json` assertion, clean install, compile, Jest, ESLint and VSIX packaging on both Node 20 and Node 22 completed, followed by final audit generation and artifact upload. Downloaded and inspected artifact #15091581043 (74,827 bytes; SHA-256 `b72a0b79e026f693a2429371d65147ac46d9e5cae33bbe60a0e7746fed89cf75`). Audit fell from the PR #162 baseline of 23 vulnerable package records (0 critical, 17 high, 5 moderate, 1 low) to 6 (0 critical, 3 high, 3 moderate, 0 low). Remaining records: `@azure/identity` high, `@azure/msal-node` high, `@vscode/vsce` moderate, `brace-expansion` high, `glob` moderate, and `minimatch` moderate. Candidate lockfile resolves Azure MSAL to 5.6.0 (Node >=20), vsce to 3.9.2 (Node >=20), glob to 13.0.7 and nested minimatch to 10.2.6; however audit still flags Azure Identity/MSAL and vsce/glob/minimatch advisory ranges. npm fix metadata proposes `@vscode/vsce@4.1.1` as a semver-major change, so do not adopt it under the existing Node 20 support matrix without a deliberate policy decision. Root `brace-expansion@1.1.12` also remains vulnerable. PR #163 remains draft/open and unmerged; artifact is candidate-only and no lockfile was committed. **Next:** isolate the remaining root brace-expansion dependency chain and Azure Identity/MSAL advisory path, then test any narrowly scoped Node-20-compatible remediation independently; keep the vsce major bump blocked pending explicit Node support decision.

- **2026-11-26 (next task executed: isolated root brace-expansion Node 20/22 candidate PR #164; Azure/MSAL path remains blocked):** Reopened this canonical tracker and inspected PR #163 plus its candidate audit artifact. Confirmed the vulnerable root brace-expansion@1.1.12 is reached through root minimatch@3.1.5 (which requires brace-expansion@^1.1.7); the candidate lockfile already has separate nested brace-expansion@5.1.0 copies for the newer minimatch trees. The current npm release history identifies patched maintenance release brace-expansion@1.1.21 and newer 1.1.22; advisory ranges include all versions below 1.1.21. Created draft PR #164, branch security/brace-expansion-node20-candidate, based on PR #163 head f6378859b5e9197ccaca8344d4665514f9562186. Its isolated workflow temporarily applies exact npm override brace-expansion@1.1.21, generates a candidate lockfile, asserts the resolved version, performs clean install plus compile/Jest/ESLint/VSIX packaging on Node 20 and Node 22, restores and byte-compares the original manifest, and uploads the lockfile and audit JSON. PR #164: https://github.com/Veeresh-11/Loco-Agent/pull/164; workflow commit 3dde62dd703ca55bc0cdcc248e95b977bcd1faee. At first inspection GitHub had not yet exposed a workflow run (Actions API returned zero runs for the new branch); exact-head validation and artifact/audit review therefore remain pending. No production manifest/lockfile change committed and no merge.

  Azure/MSAL path review: candidate lock resolves @azure/identity@4.13.1 (Node >=20) and @azure/msal-node@5.6.0 (Node >=20). The MSAL advisory GHSA-xcx6-jx8p-x3h5 is patched at @azure/msal-node@7.1.0 (affected range <7.1.0). Stable Azure Identity 4.14.0 changelog only advances MSAL to ^6.0.0, which remains inside the affected range; current stable Identity 4.14.1 requires Node >=22 and depends on MSAL ^7.1.0 plus Node-22-only Azure packages. Identity 4.15.0-beta.1/2 also moves to MSAL ^7.1.0 but is prerelease and not an acceptable stable production fix without separate compatibility and API review. Therefore no safe stable Node-20-compatible Azure/MSAL path is evidenced yet; keep it blocked rather than force an out-of-range MSAL override or accept a prerelease/Node-22-only Identity. Sources checked: https://github.com/advisories/GHSA-xcx6-jx8p-x3h5 ; https://github.com/Azure/azure-sdk-for-js/blob/main/sdk/identity/identity/CHANGELOG.md ; https://www.npmjs.com/package/%40azure/identity?activeTab=versions ; https://www.npmjs.com/package/brace-expansion?activeTab=versions .

  **Next:** inspect PR #164's exact-head run and audit artifact. Accept the brace-expansion candidate only if the root package resolves to 1.1.21, both Node matrices pass, the vulnerable record clears, and no unrelated advisory regression occurs. Continue searching for a stable Node-20-compatible Azure Identity/MSAL upstream release; keep the vsce major bump blocked pending the Node support decision.

- **2026-11-26 (PR #164 exact-head run started; candidate lock generation passed):** The PR #164 workflow is now visible as exact-head run [#45765513100](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45765513100) on commit 3dde62dd703ca55bc0cdcc248e95b977bcd1faee. The temporary exact brace-expansion override and candidate lockfile generation step passed, including the assertion that root brace-expansion resolves to 1.1.21. The clean Node 20 install is currently running; compile/Jest/ESLint/VSIX, Node 22, audit and artifact upload have not yet run. No artifact is available yet. PR #164 remains draft/open; do not accept or commit the candidate until the entire matrix and audit report are inspected.

- **2026-11-26 (next task executed: isolate the root brace-expansion fix; Azure/MSAL engine boundary re-verified):** Reopened the PR #163 candidate artifact and traced the remaining audit records to exact package paths. The root `node_modules/brace-expansion` is still `1.1.12` and is independently reported vulnerable through `1.1.20`; the candidate also contains separate patched `brace-expansion@5.1.0` copies under TypeScript-ESLint/vsce/glob. Current GitHub advisories show the root 1.x line needs at least `1.1.21` to clear all recorded issues (including GHSA-q2hr-2g5m-vwhr, fixed at 1.1.21; prior stack/recursion fixes require 1.1.18–1.1.20). Added an isolated, lockfile-only `npm update brace-expansion@1.1.21` step and an exact root-version assertion to PR #163's candidate workflow, before the existing semver-safe audit pass. Commit: `fe0372fe07e70e23d3cb4caca076a7840586e6ac`; no package manifest changes and no lockfile committed. GitHub currently reports no workflow run for this commit, so whether npm can resolve this targeted update within the existing dependency ranges and whether the Node 20/22 regression matrix passes are **pending**. Do not count the brace-expansion finding as fixed until the generated audit confirms it.

  Rechecked the Azure/MSAL boundary against the actual audit JSON and upstream package metadata. The audit's Azure Identity range is `4.13.1 - 4.14.0 || 4.15.0-beta.1`, via MSAL Node `>=5.0.0-beta.0 <7.1.0`; MSAL's patched release is 7.1.0. Upstream MSAL 7.1.x metadata shows Node `>=20`, but Azure Identity 4.14.1 (the stable release outside the audited range) declares Node `>=22` and depends on MSAL `^7.1.0`. Thus upgrading MSAL alone may clear its direct advisory but does not clear the Azure Identity advisory, while upgrading the owning Azure Identity package breaks the current Node 20 support matrix. Keep the Azure Identity cluster blocked pending a Node-20-compatible Azure Identity release or an explicitly reviewed Node policy change; do not suppress engine constraints. References: https://github.com/advisories/GHSA-q2hr-2g5m-vwhr ; https://github.com/advisories/GHSA-qhr7-859c-m2p7 ; https://github.com/advisories/GHSA-6j4f-fj2g-mc7p ; https://github.com/advisories/GHSA-xcx6-jx8p-x3h5 ; https://github.com/Azure/azure-sdk-for-js/blob/main/sdk/identity/identity/CHANGELOG.md ; https://github.com/AzureAD/microsoft-authentication-library-for-js/blob/dev/lib/msal-node/CHANGELOG.md . **Next:** obtain and inspect the exact-head PR #163 workflow run for `fe0372fe07e70e23d3cb4caca076a7840586e6ac`; accept brace-expansion only if the targeted resolution, exact version assertion, unchanged manifest, full Node 20/22 checks and audit all pass. Continue to defer Azure Identity and vsce until supported-engine fixes exist.

- **2026-11-26 (PR #164 brace-expansion candidate fully validated; audit surfaced a second scoped package; follow-up candidate expanded):** Rechecked the canonical tracker and PR #164 exact-head workflow [#45765513100](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45765513100) on commit `3dde62dd703ca55bc0cdcc248e95b977bcd1faee`. All workflow steps passed: temporary override resolved root `brace-expansion@1.1.21`; clean install, compile, Jest, ESLint and VSIX packaging passed on Node 20 and Node 22; original `package.json` was restored and byte-compared unchanged; audit JSON and lockfile artifact uploaded. Downloaded artifact #15092165549 (81,545 bytes; SHA-256 `dc4b6c8fefff008ea4e4988ccab48a323a62e9ce374342c78f62c69d5e743035`) and inspected both files. Root `brace-expansion@1.1.21` is confirmed in the lockfile and its previous advisory record is absent. The audit now reports 22 package records (0 critical, 16 high, 5 moderate, 1 low); however, it still reports the distinct package `@isaacs/brace-expansion@5.0.0` as high severity. The upstream advisory GHSA-7h2j-956f-4vf2 / CVE-2026-25547 affects versions through 5.0.0 and is fixed in 5.0.1 (source: https://github.com/advisories/GHSA-7h2j-956f-4vf2). This package is a dependency of glob's nested minimatch 10.1.1, not the root unscoped package. Therefore PR #164 proves the root 1.x remediation is Node-20/22-compatible, but the broader brace-expansion workstream is not complete and its candidate must not be accepted as clearing all brace-expansion advisories.

  Executed the next narrow follow-up in PR #164: updated its isolated CI-only override to include `@isaacs/brace-expansion@5.0.1`, added an exact lockfile assertion, and extended the installed-package version checks on Node 20/22. Commit `5df2ffd30d04c1fc6683db0b7aa3f8e73da58bbf`. This remains candidate-only; no production manifest/lockfile was changed. GitHub had not yet exposed an exact-head workflow run for this follow-up commit at the time of this tracker update, so compatibility and audit clearance are pending. PR #164 remains draft/open; no merge.

  Also rechecked PR #163 after its extra `npm update brace-expansion@1.1.21` step: exact-head run #45765609769 failed in the candidate-generation step, so the clean-install/test/matrix/audit/artifact steps were skipped and no artifact was produced. The separate PR #164 workflow is the validated path for isolating this package update; do not treat PR #163's failed run as evidence of a runtime regression. **Next:** inspect the exact-head run for PR #164 commit `5df2ffd30d04c1fc6683db0b7aa3f8e73da58bbf`; if both scoped and unscoped brace packages resolve to their fixed versions and both Node matrices pass, inspect the full audit to quantify remaining unrelated advisories. Keep Azure Identity/MSAL and vsce blocked under the Node 20 policy until compatible upstream releases or an explicit policy decision.

- **2026-11-26 (PR #163 targeted brace update failed; PR #164 first compatibility matrix passed but audit candidate is not acceptable):** Inspected PR #163 exact-head run #45765609769 on commit `fe0372fe07e70e23d3cb4caca076a7840586e6ac`. The candidate job failed in the initial “Capture manifest and apply semver-safe audit fixes” step; all install/test/package/audit steps were skipped. The run therefore provides no evidence for the direct `npm update brace-expansion@1.1.21` approach; do not treat it as a remediation. Rechecked the isolated PR #164 workflow and its first exact-head run #45765513100 (head `3dde62dd703ca55bc0cdcc248e95b977bcd1faee`). Its temporary override resolved root `brace-expansion@1.1.21`; clean install, compile, Jest, ESLint and VSIX packaging passed on Node 20 and Node 22, and the manifest was restored unchanged. However, artifact #15092165549 (81,545 bytes; SHA-256 `dc4b6c8fefff008ea4e4988ccab48a323a62e9ce374342c78f62c69d5e743035`) reports 22 vulnerable package records (0 critical, 16 high, 5 moderate, 1 low), including a high advisory for `@isaacs/brace-expansion@5.0.0`; root brace-expansion itself is at 1.1.21 and no longer appears in the audit. This audit is substantially worse than PR #163's six-record candidate because PR #164's plain lockfile regeneration did not preserve the semver-safe updates from the earlier candidate lock; therefore the green matrix alone does not make this candidate acceptable. PR #164 has since been updated to also target `@isaacs/brace-expansion@5.0.1`; current head `5df2ffd30d04c1fc6683db0b7aa3f8e73da58bbf`, exact-head run #45765803024 is in progress (candidate lock generation and Node 20 clean install passed; compile/test/lint/package currently running). **Next:** inspect run #45765803024 and artifact; then revise PR #164 candidate generation to preserve the six-record semver-safe baseline from PR #163 while applying only the scoped brace-expansion changes. Accept only if the resulting audit is no worse than the six-record baseline and the full Node 20/22 matrix passes. Azure Identity and vsce remain blocked on Node 20 compatibility.

- **2026-11-26 (PR #164 expanded brace advisory fix validated; semver-safe baseline preservation added):** Inspected exact-head run #45765803024 for PR #164 commit `5df2ffd30d04c1fc6683db0b7aa3f8e73da58bbf`. All steps passed: temporary overrides resolved root `brace-expansion@1.1.21` and `@isaacs/brace-expansion@5.0.1`; clean install, compile, Jest, ESLint and VSIX packaging passed on Node 20 and Node 22; original `package.json` was restored and byte-compared unchanged; audit artifact uploaded. Downloaded and inspected artifact #15090829879 (81,464 bytes; SHA-256 `f954cacc2b1c167d66785bcb0cc42bc2911e3a686fb2aa87a859b181b23e90d2`). Both brace-expansion packages resolve to the targeted fixed versions and neither appears as an audit record. However, audit still reports 21 package records (0 critical, 15 high, 5 moderate, 1 low), compared with six in PR #163's semver-safe candidate. The package paths show other direct/transitive upgrades were lost because this workflow regenerated from the base lockfile rather than applying the normal semver-safe audit update first. Thus the brace packages themselves are remediated in an isolated candidate, but the full candidate is not acceptable to replace PR #163's six-record baseline.

  Executed the next task: amended PR #164's candidate workflow to run `npm audit fix --package-lock-only --ignore-scripts --no-fund` first (capturing a nonzero exit without aborting, as in PR #163), then apply the temporary exact overrides for root `brace-expansion@1.1.21` and `@isaacs/brace-expansion@5.0.1`, assert both lockfile versions, and retain the existing Node 20/22 checks and unchanged-manifest verification. Commit `a535ffc1f1e9435efd38f8afd5631b4807849dc6`. GitHub had not yet exposed a workflow run for this latest commit at tracker update; candidate generation, both runtime matrices and audit review remain pending. No production manifest or lockfile change committed; PR #164 remains draft/open/unmerged. **Next:** inspect exact-head workflow for `a535ffc1f1e9435efd38f8afd5631b4807849dc6`; accept only if the two brace advisories clear, total audit is no worse than the six-record semver-safe baseline, and Node 20/22 checks pass. Azure Identity/MSAL and vsce remain separately blocked by Node 20 engine constraints.


- **2026-11-26 (PR #164 candidate assertion failure diagnosed; nested scoped-package verification corrected):** Inspected exact-head PR #164 run [#45765963736](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45765963736) for commit `a535ffc1f1e9435efd38f8afd5631b4807849dc6`. The initial semver-safe audit update completed and retained the six-record baseline (3 high, 3 moderate). Root `brace-expansion@1.1.21` was resolved, but the workflow failed its scoped-package assertion because `@isaacs/brace-expansion` is nested beneath a dependency and does not exist at the lockfile's root `node_modules/@isaacs/brace-expansion` key. This was a test-assumption error, not evidence that npm could not resolve the scoped package; subsequent Node 20/22 checks and artifact/audit inspection were skipped. Corrected PR #164's CI-only workflow on commit `fe82a7479d71eb522c7a0e4a79e015b6fab5099a`: inspect every nested lockfile entry ending in `/node_modules/@isaacs/brace-expansion` and require all to be 5.0.1, then verify installed scoped-package versions with `npm ls` on both Node 20 and Node 22. The workflow continues to apply semver-safe audit fixes first, use temporary overrides only in CI, restore and compare the original manifest, run compile/Jest/ESLint/VSIX checks, and upload the candidate audit and lockfile. PR #164 remains draft/open/unmerged; no production manifest or lockfile has changed. At tracker update, GitHub had not yet exposed an exact-head run for `fe82a7479d71eb522c7a0e4a79e015b6fab5099a`; candidate lock resolution, both runtime matrices and final audit review remain pending. **Next:** inspect the exact-head run and artifact; accept only if both brace packages resolve to fixed versions, Node 20/22 checks pass, and audit remains at or below the six-record semver-safe baseline. Azure Identity/MSAL and vsce remain blocked by Node 20 engine compatibility.


- **2026-11-26 (PR #164 second assertion failure diagnosed; scoped dependency absence handled safely):** Inspected exact-head PR #164 run [#45766501202](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45766501202) for commit `fe82a7479d71eb522c7a0e4a79e015b6fab5099a`. The semver-safe audit step again completed with the known six-record baseline (3 high, 3 moderate), and the root `brace-expansion@1.1.21` resolution succeeded. The corrected nested-package assertion then failed because the generated lockfile contained **no** `@isaacs/brace-expansion` entry at all. This means the scoped package was absent from this candidate dependency graph after the semver-safe update; the previous candidate's vulnerable 5.0.0 copy is not present in this lockfile. No Node matrix or artifact ran, so this is not yet accepted as full remediation. Executed a further workflow correction on PR #164 head `c502166acfe20516aefb45c4ce6e9537c467adb9`: allow the scoped package to be absent (since it is no longer in the graph), but if any scoped entries exist, require every one to be 5.0.1; make `npm ls` informational rather than failing when the package is legitimately absent. Root 1.x must still resolve exactly to 1.1.21. No production dependency files changed. PR #164 remains draft/open/unmerged. **Next:** inspect the exact-head run for `c502166acfe20516aefb45c4ce6e9537c467adb9`, ensure Node 20/22 compile/Jest/lint/package pass, then inspect the audit artifact and confirm it is no worse than the six-record baseline with neither brace advisory present.

- **2026-11-26 (PR #164 exact-head workflow #45767229756 started; validation pending):** Reopened PR #164 and confirmed it remains draft/open/unmerged at head `c502166acfe20516aefb45c4ce6e9537c467adb9`, based on the six-record semver-safe candidate branch. Exact-head Actions run [#45767229756](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45767229756) is in progress. Checkout and Node 20 setup passed; temporary override/candidate lock generation is still running. Node 20 compile/Jest/ESLint/VSIX, Node 22 checks, manifest restoration, audit generation and artifact upload have not yet run. No candidate is accepted and no production manifest/lockfile change or merge has been made. **Next:** inspect this exact-head run through completion, download and inspect its audit/lockfile artifact, and accept only if both brace advisories are absent, audit remains at or below the six-record baseline, the manifest is unchanged, and all Node 20/22 checks pass.

- **2026-11-26 (PR #164 exact-head run #45767229756 diagnosed; Node 22 scoped-package assertion corrected):** Inspected completed exact-head run [#45767229756](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45767229756) for PR #164 commit `c502166acfe20516aefb45c4ce6e9537c467adb9`. Candidate generation passed and resolved root `brace-expansion@1.1.21`; the scoped `@isaacs/brace-expansion` package was absent from the lockfile/dependency graph, which the lockfile assertion correctly allowed. Node 20 clean install, compile, all 38 Jest tests (3 suites), ESLint and VSIX packaging passed. Node 22 clean install and root-version check also passed, but the workflow then failed because its Node 22 step still unconditionally required `@isaacs/brace-expansion@5.0.1`, unlike the Node 20 step and candidate lock assertion which allow absence. This is a workflow assertion inconsistency, not a demonstrated application/test regression. Manifest restoration, audit generation and artifact upload were skipped; no final audit evidence exists, so the candidate is not accepted. Corrected the Node 22 check to mirror the safe rule: if scoped package entries exist, every installed version must be 5.0.1; if absent, log that absence and continue. Workflow-only commit `1a5ad3e15aacf3d90be2b62eb72e09a889dd04e4`; no production manifest/lockfile changes. At update time GitHub had not exposed an exact-head workflow run for this commit. **Next:** obtain and inspect the new exact-head run through audit artifact upload; accept only if both Node matrices pass, the manifest remains unchanged, neither brace advisory is present, and total audit is no worse than the six-record baseline. PR #164 remains draft/open/unmerged.

- **2026-11-26 (PR #164 corrected Node 22 assertion; exact-head run #45767800421 underway):** Rechecked the canonical tracker and confirmed the follow-up workflow-only commit `1a5ad3e15aacf3d90be2b62eb72e09a889dd04e4` is now the open draft PR #164 head. Exact-head Actions run [#45767800421](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45767800421) has passed checkout, Node 20 setup and candidate lock generation; Node 20 clean install is in progress. The candidate generation again asserts root `brace-expansion@1.1.21` and permits absence of scoped `@isaacs/brace-expansion`. The previous run's Node 20 project checks passed, but its Node 22 scoped-package check failed due to the inconsistent assertion; this run tests the corrected symmetric rule. Node 22 matrix, manifest restoration, audit and artifact remain pending. No production dependency files changed; PR #164 remains draft/open/unmerged. **Next:** inspect this exact-head run to completion and examine its audit artifact; retain the six-record baseline and Node 20 compatibility as acceptance conditions.

- **2026-11-26 (PR #164 exact-head validation passed; candidate audit improved to five records):** Inspected completed exact-head run [#45767800421](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45767800421) for PR #164 head `1a5ad3e15aacf3d90be2b62eb72e09a889dd04e`. All workflow steps passed: candidate lock generation, clean install, compile, Jest, ESLint and VSIX packaging on Node 20 and Node 22, unchanged-manifest restoration/comparison, audit generation and artifact upload. The run confirms root `brace-expansion@1.1.21`; scoped `@isaacs/brace-expansion` is absent from the candidate dependency graph. Downloaded artifact #15092696990 (74,121 bytes; SHA-256 `97d7ff6e47feee707732c1ae4df8130c0d31f29777cf028dc7311bebb1947dc1`) and inspected both files. Candidate lockfile contains root brace-expansion 1.1.21 and no scoped @isaacs package. Audit reports **5 package records** (0 critical, 2 high, 3 moderate, 0 low), down from the six-record semver-safe baseline; the root brace-expansion advisory record is absent, and no @isaacs/brace-expansion record exists. Remaining records are @azure/identity (high), @azure/msal-node (high), @vscode/vsce (moderate), glob (moderate), and minimatch (moderate). The original manifest remained unchanged (workflow restoration and byte comparison passed). Thus PR #164 is **CI green as an isolated candidate**, and its audit is better than the baseline; this is not yet a production dependency fix because no package manifest/lockfile change is committed. PR #164 remains draft/open/unmerged pending independent review and a decision to promote the candidate lockfile change into the production dependency branch. Azure Identity/MSAL and vsce constraints remain as documented: do not force a Node-22-only stable Azure Identity or a vsce major upgrade under the current Node 20 support policy. Artifact evidence: [workflow run #45767800421](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45767800421), artifact ID `15092696990`. **Next:** request/complete independent dependency review, then prepare a minimal production lockfile-only remediation based on the validated candidate (without retaining temporary npm overrides in package.json); separately pursue Node-20-compatible upstream fixes for Azure/MSAL and glob/minimatch, keeping the vsce major bump blocked pending an explicit runtime-support decision.

- **2026-11-26 (PR #164 override-free lockfile reproducibility gate added; exact-head CI pending):** Rechecked the tracker and PR state: #163 and #164 remain open draft PRs; #164 head before this change was `1a5ad3e15aacf3d90be2b62eb72e09a889dd04e4`, with successful exact-head run #45767800421 and five audit records (2 high, 3 moderate). Inspected artifact #15092696990 locally: the candidate lockfile is v3 with 759 package entries; root `brace-expansion` is 1.1.21 (also used by nested minimatch paths), no `@isaacs/brace-expansion` entry exists, and the audit records are `@azure/identity`, `@azure/msal-node`, `@vscode/vsce`, `glob`, and `minimatch`. Found a missing acceptance check: the workflow restored the original `package.json` after matrix checks but did not run a clean install against that restored manifest. Added an explicit `npm ci` after restoration, with no temporary overrides, plus an installed root-version assertion and scoped-package tree inspection. Workflow-only commit: `aa8581793d08fd239947df8b86b57f3b0f7ad60d`. Initial workflow-run lookup did not yet return a run for this commit, so override-free install, audit artifact and Node 20/22 candidate status remain pending. No production manifest/lockfile was changed; PR #164 remains draft/open/unmerged. **Next:** inspect the exact-head run for `aa8581793d08fd239947df8b86b57f3b0f7ad60d`; require the override-free `npm ci` to pass and the five-record audit to remain unchanged before preparing a lockfile-only production PR. Independent dependency review remains a separate gate; do not merge either stacked PR.

  Follow-up observation: exact-head run [#45768466461](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45768466461) is now visible and in progress for commit `aa8581793d08fd239947df8b86b57f3b0f7ad60d`. Checkout and Node 20 setup passed; candidate lock generation is running. The new override-free `npm ci`, audit and artifact steps have not executed yet.

- **2026-11-26 (PR #164 override-free install exposed lockfile/manifest mismatch; reconciliation step added):** Inspected exact-head run [#45768466461](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45768466461) for commit `aa8581793d08fd239947df8b86b57f3b0f7ad60d`. Candidate generation, Node 20 clean install plus compile/Jest/ESLint/VSIX, Node 22 clean install plus the same project checks, and original-manifest restoration all passed. The new override-free `npm ci` failed with npm EUSAGE because the generated lockfile was not in sync with the restored manifest: npm reported missing `brace-expansion@5.1.0` and `balanced-match@4.0.4` lock entries. This is a real reproducibility defect in the candidate process; the five-record audit/artifact steps were skipped. Corrected the workflow to first reconcile `package-lock.json` against the restored, unmodified manifest using `npm install --package-lock-only --ignore-scripts --no-audit --no-fund`, then run clean `npm ci` and report actual installed brace/scoped package versions. Workflow-only commit `513f4a640c277a146f59c43da017512af233d52d`. Exact-head workflow run has not yet appeared in GitHub's commit-run lookup. No production dependency files changed; PR #164 remains draft/open/unmerged. **Next:** inspect the exact-head run for `513f4a640c277a146f59c43da017512af233d52d`; require reconciliation and clean install to pass, inspect the regenerated audit for both brace advisories and total counts, and retain Node 20/22 checks. Do not promote the prior candidate lockfile, which failed `npm ci` with the original manifest.

- **2026-11-26 (PR #164 override-free lockfile reconciliation validated; five-record audit retained):** Inspected exact-head run [#45768809831](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45768809831) for PR #164 commit `513f4a640c277a146f59c43da017512af233d52d`. All steps passed: candidate generation; Node 20 clean install, compile, Jest, ESLint and VSIX packaging; Node 22 clean install and the same project checks; restoration and byte-comparison of the original manifest; lockfile reconciliation with the unmodified manifest; override-free `npm ci`; audit report generation; and artifact upload. The override-free install added 749 packages and confirmed installed root `brace-expansion@1.1.21`; `@isaacs/brace-expansion` is absent from the dependency graph. Downloaded artifact #15093446530 (74,286 bytes; SHA-256 `7914b50010f597ec76498f646c68512bd9f64e7ad7cbf2f25d72d06afc890e0e`) and inspected both files: lockfile v3, 759 package entries; root brace-expansion 1.1.21; nested brace-expansion copies are 5.1.0 under typescript-estree, vsce and glob paths. Audit remains **5 records** (0 critical, 2 high, 3 moderate, 0 low): `@azure/identity` (high), `@azure/msal-node` (high), `@vscode/vsce` (moderate), `glob` (moderate), and `minimatch` (moderate); neither brace-expansion package appears in the audit. Audit exit code 1 is expected while those five advisories remain. This validates candidate reproducibility with the unchanged manifest and preserves the five-record result, but it is still a CI artifact only: no production lockfile was committed. PR #164 remains draft/open/unmerged and PR #163 remains draft/open/unmerged. **Next:** obtain independent dependency review before promoting the candidate lockfile into the production dependency branch; review the remaining Azure/MSAL, vsce, glob and minimatch advisories separately. Keep Azure Identity/vsce changes constrained by the current Node 20 support policy; do not merge or close the stacked PRs without review and ordered integration.


- **2026-11-26 (PR #164 independent-review gate checked; residual advisory triage completed):** Re-fetched PR #164 and its review state. PR #164 remains open/draft/unmerged at head `513f4a640c277a146f59c43da017512af233d52d`, based on PR #163; PR #163 also remains open/draft/unmerged. PR #164 has no requested reviewers, no submitted reviews and no PR discussion comments. Therefore the required independent dependency review has not occurred and no reviewer can be inferred or assigned; candidate promotion remains blocked. No merge or production lockfile change was made.

  Completed an internal package-path/advisory triage using the exact PR #164 artifact #15093446530 (SHA-256 `7914b50010f597ec76498f646c68512bd9f64e7ad7cbf2f25d72d06afc890e0e`) and its npm audit JSON. The five residual records are confirmed at these paths/versions: `@azure/identity@4.13.1` via `@azure/msal-node@5.6.0`; `@vscode/vsce@3.9.2`; `glob@13.0.7`; and nested `minimatch@10.2.6` under vsce and glob. The root `minimatch@3.1.5` is outside the reported advisory range (which begins at 7.0.0), and the TypeScript-ESLint nested `minimatch@11.0.9` is already above the patched floor. For glob, GHSA-3g3m-2fjr-6pw4 covers `>=9.0.0 <=14.0.1` and the advisory lists `14.0.2` as patched; the candidate's 13.0.7 is therefore still in the affected range. For minimatch, GHSA-g3hv-75wg-m249 affects `>=7.0.0 <11.0.1`; the candidate's 10.2.6 copies remain affected and 11.0.1 is the patched floor. Do not force a major minimatch override across the declared ^10 dependency contracts without compatibility tests. For Azure/MSAL, GHSA-xcx6-jx8p-x3h5 is fixed in MSAL Node 7.1.0, but the current stable Azure Identity release with that MSAL line requires Node >=22; the current project still validates Node 20. For vsce, npm audit proposes 4.1.1 as a major upgrade; retain the Node-support/API compatibility gate rather than applying it automatically. This was an internal technical triage, **not** an independent review or security acceptance.

  External advisory evidence: GHSA-xcx6-jx8p-x3h5 (https://github.com/advisories/GHSA-xcx6-jx8p-x3h5), GHSA-3g3m-2fjr-6pw4 (https://github.com/advisories/GHSA-3g3m-2fjr-6pw4), and GHSA-g3hv-75wg-m249 (https://github.com/advisories/GHSA-g3hv-75wg-m249). **Next:** obtain an independent reviewer for the candidate lockfile/remaining package changes; then address glob/minimatch through upstream-compatible dependency ranges and tests, and revisit Azure Identity/vsce only when the Node 20 policy boundary is resolved. PRs #163/#164 stay draft and unmerged.


- **2026-11-26 (dependency-review gate checked; no independent reviewer evidence yet):** Re-read this tracker and rechecked the stacked dependency candidates before taking the next action. PR [#164](https://github.com/Veeresh-11/Loco-Agent/pull/164) is still draft/open/unmerged at head `513f4a640c277a146f59c43da017512af233d52d`; PR [#163](https://github.com/Veeresh-11/Loco-Agent/pull/163) is still draft/open/unmerged at head `fe0372fe07e70e23d3cb4caca076a7840586e6ac`. GitHub reports no requested reviewers on either PR, no submitted reviews on either PR, and no inline review threads on #164. Re-inspected both PR patches: #164 changes only its CI workflow (one file) and keeps temporary npm overrides inside the workflow; #163 likewise changes only its candidate workflow. The prior exact-head #164 CI/artifact evidence remains valid as candidate validation, but it does not satisfy independent dependency/security review or production integration acceptance. **Task result:** reviewer-evidence audit completed; independent review remains **Blocked / pending external reviewer**. No reviewer identity was provided, so none was guessed or assigned; no production manifest/lockfile was changed, and neither PR was merged or closed. **Next action:** have a maintainer/reviewer with dependency-security context review the candidate lockfile/audit and Node 20 compatibility, then record the review outcome before preparing any production lockfile-only change.

- **2026-11-26 (remaining glob/minimatch advisories investigated; isolated Node 20/22 candidate PR opened):** Re-read the canonical tracker and inspected the latest candidate dependency graph from PR #164's validated artifact plus the underlying semver-safe dependency branch. The outstanding package families are not solved by the earlier brace-expansion candidate: vulnerable modern copies of `glob` and `minimatch` remain. Current upstream advisory research found: `glob` GHSA-3g3m-2fjr-6pw4 is fixed from 14.0.2 (versions 9.0.0 through 14.0.1 are affected); `minimatch` GHSA-g3hv-75wg-m249 is fixed from 11.0.1 (versions 7.0.0 through 11.0.0 are affected). A separate newer minimatch cache-retention advisory affects 11.0.3–11.0.7 and is fixed in 11.0.8, so the candidate uses 11.0.9 rather than the minimum 11.0.1. Upstream release evidence identifies `glob@14.0.6` as a current release and `minimatch@11.0.9` as current; published compatibility reports indicate Node 20 is supported by these major lines. These are major-version behavior changes, so engine metadata alone is not treated as API compatibility proof. References: [glob advisory](https://github.com/advisories/GHSA-3g3m-2fjr-6pw4), [minimatch advisory](https://github.com/advisories/GHSA-g3hv-75wg-m249), [minimatch cache advisory](https://github.com/isaacs/minimatch/security/advisories/GHSA-hqmv-qgp3), [glob npm releases](https://www.npmjs.com/package/glob), [minimatch npm releases](https://www.npmjs.com/package/minimatch). Created draft [PR #165](https://github.com/Veeresh-11/Loco-Agent/pull/165), branch `security/glob-minimatch-node20-candidate`, head `650b00935d6ff7babd8c021ba83135825f1d2bf5`, stacked on #164. The new workflow-only candidate applies temporary scoped overrides for vulnerable `glob@^11`/`glob@^13` ranges to `glob@14.0.6`, and `minimatch@^9`/`minimatch@^10` ranges to `minimatch@11.0.9`, while retaining the validated brace-expansion CI overrides. It asserts no vulnerable modern glob/minimatch entries remain in the generated lockfile, runs clean install/compile/Jest/ESLint/VSIX packaging on Node 20 and 22, restores and byte-compares the original manifest, reconciles and clean-installs the lockfile without overrides, and uploads audit/lockfile evidence. Workflow commit `650b00935d6ff7babd8c021ba83135825f1d2bf5` is committed; GitHub had not yet exposed a PR-triggered workflow run at tracker update. **Status: Submitted — draft; exact-head CI, artifact audit and actual package-call-site compatibility remain pending.** No production manifest/lockfile change was made; PRs #163/#164 remain unmerged. **Next:** inspect exact-head PR #165 workflow; only accept the candidate if Node 20/22 checks and override-free reproducibility pass, audit records for glob/minimatch clear, and relevant API behavior is validated. Independent review remains mandatory before production promotion.

- **2026-11-26 (PR #165 exact-head candidate exposed a workflow assertion defect; corrected verification committed):** Inspected exact-head run [#45770443490](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45770443490) for PR #165 head `650b00935d6ff7babd8c021ba83135825f1d2bf5`. Candidate lock generation and the Node 20 clean install passed, but the project-check step failed before compile/tests because the workflow tried `require('glob/package.json')` from the repository root. In this dependency graph glob is nested under `@vscode/vsce`, so there is no root-resolvable `glob` package; this was a faulty workflow assertion, not evidence that the candidate install itself failed. The same log's pre-override `npm audit fix` baseline reported six vulnerabilities (3 moderate, 3 high), including the known old glob/minimatch and brace-expansion entries; that output is not the final candidate audit. The generated candidate lock graph listed modern `@vscode/vsce/node_modules/glob@14.0.6` and `minimatch@11.0.9`, with legacy glob 7/minimatch 3 copies retained for older consumers. Corrected PR #165 workflow in commit `fbbb3666e04c67ca9f5b24ec02cdb1a799d79ad4`: inspect installed package manifests using each lockfile package path (rather than root `require`), enforce patched floors including the separate minimatch 11.0.3–11.0.7 cache advisory (require 11.0.8+), and apply the same advisory-floor assertions after override-free lockfile reconciliation. The follow-up commit has been pushed to the existing draft PR branch. At tracker update time GitHub had not yet returned a PR-triggered run for the new head, so Node 20/22 project checks, override-free install, final audit artifact and exact-head result remain pending. PR #165 remains draft/open/unmerged; no production manifest/lockfile was changed. No submitted review or inline review thread exists on #165, so independent review remains pending. **Next:** inspect the exact-head run for `fbbb3666e04c67ca9f5b24ec02cdb1a799d79ad4`; require Node 20/22 compile/Jest/ESLint/VSIX, nested installed-version checks, override-free reconciliation and a final audit artifact before considering this candidate validated. API behavior review and independent review remain separate acceptance gates.

  Follow-up observation: GitHub has now created exact-head run [#45770812749](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45770812749) for the corrected PR #165 head `fbbb3666e04c67ca9f5b24ec02cdb1a799d79ad4`. Checkout and Node 20 setup passed; candidate lock generation is in progress. No result is claimed yet; all later checks and the audit artifact remain pending.

- **2026-11-26 (PR #165 Node 20 assertion failure diagnosed and corrected):** Inspected exact-head workflow run [#45770812749](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45770812749) for PR #165 head `fbbb3666e04c67ca9f5b24ec02cdb1a799d79ad4`. Candidate lock generation and Node 20 `npm ci` passed. The installed-version/project-check step then failed before compile/Jest/ESLint/VSIX because its JavaScript regular expression was over-escaped (`/(^|\\\\/)node_modules\\\\/(glob|minimatch)$/`), producing an unterminated-group SyntaxError on Node 20. This is a workflow assertion defect, not a package compatibility result; Node 22, override-free reconciliation, final audit and artifact upload were skipped. The candidate lock graph output before failure showed modern `@vscode/vsce/node_modules/glob@14.0.6`, `@vscode/vsce/node_modules/minimatch@11.0.9`, and `@typescript-eslint/.../minimatch@11.0.9`; old glob 7/minimatch 3 copies remain for legacy consumers outside the investigated modern advisory ranges. Replaced the faulty regex-based installed-package enumeration with exact lockfile package-path enumeration followed by reading each installed `package.json`; enforce glob >=14.0.2 and minimatch >=11.0.8 for modern entries. Fix committed to PR #165 branch as `78db23cd8e9331f7458144ea6e1587ccf874f4d3`. GitHub commit-run lookup had not yet exposed a workflow run for this commit at reconciliation time. **Status remains In progress / draft; exact-head validation is pending.** No production manifest/lockfile changes were made. PR #165 has no submitted review or inline review threads. **Next:** inspect the exact-head run for `78db23cd8e9331f7458144ea6e1587ccf874f4d3`; require Node 20/22 compile/Jest/ESLint/VSIX, override-free reconciliation, final audit artifact inspection, API-call-site compatibility review, and independent dependency review before any production promotion.

- **2026-11-26 (PR #165 corrected exact-head workflow run started):** After fixing the prior Node 20 regex SyntaxError in commit `78db23cd8e9331f7458144ea6e1587ccf874f4d3`, GitHub exposed exact-head workflow run [#45778030293](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45778030293) for PR #165. Live job inspection confirms checkout and Node 20 setup passed; candidate lockfile generation is currently in progress. Candidate `npm ci`, installed-version/API checks, compile/Jest/ESLint/VSIX, Node 22, override-free reconciliation, final npm audit and artifact upload are pending. The log endpoint was not yet available for this in-progress job. PR #165 remains open/draft; no requested reviewers, submitted reviews or inline review threads are recorded. The tracker records the previous failure and fix, and PR #165's description now includes the validation history. **Status: In progress; do not infer CI green.** No production manifest or lockfile changes. **Next:** recheck run #45778030293 to completion; if the package-call-site/API check is not adequately covered, add a focused compatibility test before promoting any dependency change. Independent review remains a mandatory gate.


- **2026-11-26 (A–F pre-audit correctness audit and section reconciliation):** Reopened the full tracker and replaced the prior copied/pre-audit sections A–F with reconciled versions based on the owning PR branches, source and design documents. The change log itself was preserved verbatim before this new entry; no earlier log entry was edited or removed. Key corrections: (1) A3/A4 registry and adapter factory are draft implementation components, not integrated capabilities; (2) v2 session/handlers, v2 TypeScript client, and v2.1 binding protocol exist in separate draft branches, but the inspected authority executable still declares protocol v1.0, so the live sidecar is not described as v2/v2.1; (3) challenge binding is not human approval, and platform authenticator issue #82 plus independent security review remain blockers; (4) Linux/Windows/macOS support is constrained to documented tested matrices and residual native API caveats, especially macOS firmlink issue #74 and Windows OBJ_DONT_REPARSE/post-open verification; (5) source-level API reviews, XNU audits, threat-boundary designs, and runtime-verification decisions are identified as research/design evidence rather than certification or implemented runtime controls; (6) PR CI build/package success is separated from trusted-main attestation, cryptographic runtime verification, signing/notarization and secure installation; (7) #139's production-integration gap assessment is reflected: the normal extension activation/task path is not yet using the Rust sidecar as the authority boundary; controlled writes, command execution, Python extraction and full end-to-end user workflow remain incomplete; (8) the old E queue's 32-record npm audit baseline is treated as historical, with later #164 candidate audit (five records) and #165 not-yet-verified glob/minimatch candidate represented separately; #161/#162 remain alternative TS-ESLint candidates; (9) the 6–10 working-day estimate is retained only for an optimistic A1–A7 security-core checkpoint and not represented as overall product completion; the broad remaining roadmap estimate is revised to 39–72 working days with explicit assumptions and external blockers. Source check included current PR metadata/state for #128, #130, #131, #135–#138, #141, #145, #150, #151, #153, #154, #164, #165; direct source inspection of registry, factory, protocol session/DTO, protocol 2.1 and approval store files; and full owning-branch reads of approval trust boundary, macOS firmlink XNU audit, native filesystem API review, runtime-verification decision, protocol v2 integration gap, TypeScript privileged-operation inventory and local storage/IPC boundary. Issues #74 and #82 remain open. Historical CI run IDs already in this file are explicitly labelled as recorded evidence for historical exact heads, not fresh validation of current heads. No implementation PR was merged or closed. Next: perform a fresh exact-head Actions/review/status pass for E0–E4, especially #165, #112, #128–#151, #140–#154 and #155–#165; then select integration order with independent reviewer and admin governance decisions.

- **2026-11-26 (final repository-wide audit and delivery-order reconciliation):** Reopened the canonical tracker and queried live repository state. Confirmed main tip `3fb4289dea837aa0f6590353c205c3d0f20bdd99`, 168 branch names, canonical tracker still in open/draft PR #148, and open security issues #74/#82. Main branch API reports protection disabled and required status checks off. Re-read main README, package manifest/lockfile, extension entry point and roadmap; main still activates TypeScript `LOCOAgent` directly, lacks Rust authority implementation/tracker, and README retains unsupported auto-apply / production-ready claims. Main lockfile root metadata contains `axios` and `jest-util` not present as root manifest dependencies; lockfile has 789 package entries. Inspected #165 exact head `78db23cd8e9331f7458144ea6e1587ccf874f4d3`, run #45778030293, job steps and failing logs. The run failed because the candidate workflow wrote literal `\\n` into the temporary manifest; npm returned EJSONPARSE. Candidate install, Node 20/22 project checks, override-free install, final audit and artifact steps were skipped. This is a candidate-workflow defect; no production package files changed. #165 remains draft/open/unmerged with no submitted review. Reconfirmed #163/#164/#165 bases/heads; #164's five-record audit is candidate artifact evidence only; #161/#162 are alternative TypeScript-ESLint paths. Checked review state on selected PRs #148/#141/#150/#151/#154/#165; no independent review evidence appeared in those submissions. Rechecked #74/#82 criteria. Reordered existing todos, added main governance, exact merge/cleanup rules, mandatory secondary audit, minor-hardening vs next-version scope boundary, and updated remaining estimate to 43–88 working days / 9–16 calendar weeks for one primary engineer, excluding unpredictable external waits. Preserved every prior G changelog entry verbatim and appended this entry only. No implementation PRs merged/closed and no branches deleted. Limitation: this is a broad repository audit, not a line-by-line review of every open PR or exact-head CI refresh of every branch; E3 tracks that required pre-merge work.
- **2026-11-26 (PR #165 candidate manifest newline fix and fresh validation):** Resumed from E0 and re-read the current tracker, PR #165 metadata, candidate workflow and prior exact-head failure. Confirmed PR #165 remained open/draft on branch `security/glob-minimatch-node20-candidate`, based on PR #164; its previous head `78db23cd8e9331f7458144ea6e1587ccf874f4d3` failed run #45778030293 in temporary manifest generation because `JSON.stringify(...)+'\\\\n'` wrote a literal backslash-n sequence, causing npm EJSONPARSE. Updated only `.github/workflows/glob-minimatch-node20-candidate.yml` so the temporary manifest writer appends an actual newline; committed as `4c98e0c7eabd8e7a2892c03072784b1ebacb5604`. Verified the changed workflow source contains the corrected writer and no production `package.json` or `package-lock.json` was changed. GitHub created exact-head run [#45793357576](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45793357576) against that commit; run metadata reports `in_progress` with one candidate job. The job log endpoint returned a temporary blob-not-found response while it was running, so no step-level pass/fail evidence is claimed. Updated E0 to “fix committed; fresh CI in progress.” PR #165 remains draft/open/unmerged; no artifact, final audit count, Node 20/22 result, override-free lock result or independent dependency review is claimed. Next: recheck run #45793357576 to completion and inspect its artifact/audit; only then decide whether the candidate can be promoted into a production dependency PR. No PR merged/closed and no branches deleted.
- **2026-11-26 (PR #165 second CI failure and follow-up workflow corrections):** Reopened the tracker and inspected exact-head run #45793357576 and its job log. The prior literal-newline defect was fixed, but the workflow then failed in lockfile inspection because the JavaScript regex was over-escaped (`SyntaxError: Invalid regular expression`) before `npm ci`; later Node 20/22 checks, restore/override-free reconciliation, final audit and artifact steps were skipped. The log's pre-override `npm audit fix` output reported 6 advisories (3 moderate, 3 high), naming `@azure/msal-node`, `brace-expansion`, `glob` and `minimatch`; this is baseline/pre-override evidence, not a final candidate audit. Updated the candidate workflow to match package paths using `endsWith`/exact path checks, fixed the summary newline and expanded the minimatch vulnerable-version predicate to include 11.0.0–11.0.7; then corrected the override-free assertion's row key from `path` to `entry`. Latest workflow commits: `4e46261f37d43b1aea2e5e6e513360d728f632d3` and `fda720076e37ea96635da0056ce58b52041da4c0`. At the time of tracker update, no Actions run had yet appeared for the latest `fda7200` head. PR #165 remains draft/open/unmerged; production package manifest/lockfile remain untouched; no candidate audit/artifact or Node 20/22 pass is claimed. E0 remains the next active task; E1 must not start until E0 validation is green and independent dependency compatibility review is available. No PR merged/closed and no branches deleted.
- **2026-11-26 (PR #165 latest run queued):** A follow-up exact-head query now returns Actions run [#45793764628](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45793764628) for head `fda720076e37ea96635da0056ce58b52041da4c0`, currently queued. E0 remains open pending completed run/job evidence and artifact inspection.
- **2026-11-26 (PR #165 exact-head progress):** Rechecked run #45793764628 for head `fda720076e37ea96635da0056ce58b52041da4c0`. The candidate lockfile generation and Node 20 clean install both completed successfully, resolving the earlier workflow blockers. The combined installed-version assertion and Node 20 compile/Jest/lint/VSIX checks are still in progress. Node 22, original-manifest byte-restore verification, override-free lock reconciliation/clean install, final audit and artifact upload have not yet run; the run currently exposes no artifacts. PR #165 remains draft/open/unmerged, and production dependency files remain unchanged.
- **2026-11-26 (PR #165 override-free reconciliation finding):** Inspected exact-head run #45793764628. Candidate lock generation, clean installs and all Node 20/22 compile/Jest/lint/VSIX checks passed; original manifest restore/byte comparison also passed. The last step failed because removing temporary overrides allowed `@vscode/vsce`'s nested glob dependency to resolve `minimatch@10.2.6`, inside the affected range. This confirms the fix must be validated as a persistent package-manager override, not as an override-free lockfile update. Updated the CI-only workflow to byte-verify the original manifest, reapply the exact proposed overrides for final lock regeneration and clean install, assert patched versions, then proceed to audit/artifact upload. Workflow commits: `bc4f2f4493068f1f9abdcef51cbdd752f794746d` and newline normalization `562bad242a10ce0dadddfa980441dd8572a4d943`. Latest run for the new head had not yet appeared. No production dependency files changed; #165 remains draft and no PR/branch cleanup was performed.
- **2026-11-26 (PR #165 candidate completed):** Exact-head Actions run [#45794905621](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45794905621) passed all workflow steps, including Node 20/22 clean installs and project checks, patched glob/minimatch assertions, persistent override reconciliation, audit report generation and artifact upload. Artifact #15105160202 was downloaded and inspected; audit reports two remaining high Azure package records (`@azure/identity`, `@azure/msal-node`), so the candidate is not security-clean and no production lockfile was promoted.
- **2026-11-26 (dependency candidate set review):** Reviewed PRs #155/#157/#159/#160/#161/#162/#164/#165 and exact-head CI/review evidence. PR #160 failed because its regex assertion incorrectly escaped the dot and because the proposed Azure Identity 4.14.1 chain declares Node >=22 while Node 20 is still in the validation matrix. Fixed the faulty assertion in workflow-only commit `61493bd36f945a7992979ffafc5862b606cd05fd`; exact-head run was not yet visible. PRs #161/#162 have candidate workflow success but full PR `npm ci` fails from stale lockfiles after manifest changes. No independent reviews were present for #159/#160/#162. No PRs were merged or closed and no branches deleted.
- **2026-11-26 (dependency candidate exact-head results):** Rechecked PR #160 run #45795664888 and inspected artifact #15103909482. Exact-head CI passed Node 20/22 clean installs, compile, 38 Jest tests, lint and VSIX packaging. Candidate graph uses `@azure/identity@4.14.1` and `@azure/msal-node@7.2.3`, removing Azure findings, but Identity and `@azure/core-process@1.0.0` declare Node >=22; the candidate's final npm audit still has 8 records (6 high, 2 moderate), so it is not clean and is not promoted. Rechecked PR #162 candidate run #45762287646 and artifact #15090219391: the workflow-generated v8 lock graph uses TypeScript-ESLint 8.74.0 and minimatch 11.0.9 and passed its candidate Node 20/22 compile/test/lint/package steps, but its audit has 23 records (17 high, 5 moderate, 1 low). The workflow artifact does not commit the generated lockfile, so PR #162's full PR `npm ci` remains stale-lockfile failing. #161 v7 remains an alternative, not additive. Updated E1 with exact run/artifact evidence and explicit promotion blockers. No production package files changed; no PRs merged/closed and no branches deleted.
- **2026-11-26 (PR #162 lockfile reconciliation):** Generated and committed the v8 candidate lockfile to `security/typescript-eslint-v8-remediation` as commit [1651f1f4e3819c5c9050333e37f524e8f8721251](https://github.com/Veeresh-11/Loco-Agent/commit/1651f1f4e3819c5c9050333e37f524e8f8721251). Verified lockfile v3 root dependencies match package.json, both TypeScript-ESLint packages resolve to 8.74.0, and minimatch resolves to 11.0.9. Initial automation attempt failed because Actions checked out the synthetic PR merge ref and its push was not fast-forward; corrected workflow checkout to the PR head (`34dc5ab743ced44ea7377adeaaf664aa36c15da7`). Corrected candidate run [#45796871927](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45796871927) committed the lockfile successfully, passed candidate graph assertions and Node 20 `npm ci`; Node 20 compile/test/lint/package was still running at tracker update, with Node 22 and fresh audit pending. PR #160 still has 8 audit records and Node >=22 engine declarations; #162 candidate audit previously had 23 records. This is lockfile reconciliation, not dependency acceptance or production promotion. No PR merged/closed and no branches deleted.
- **2026-11-26 (PR #162 exact-head lockfile and CI complete):** Verified final PR head `198645acb8639362c28032387044ff9ace5b930b`. Full TypeScript CI [#45797225344](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797225344) passed on Node 20 and 22 (`npm ci`, compile, Jest and lint); lockfile reconciliation [#45797225002](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797225002), Azure/UUID remediation workflow [#45797225381](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797225381), and exact-head candidate workflow [#45797224927](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797224927) also passed. Inspected exact-head artifact [#15105571451](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797224927/artifacts/15105571451), SHA-256 `b662723cd307270fb7cb8210e1b9c4ba0c62b0079f79f1e1a270d6af099ec885`: audit still reports 23 records (17 high, 5 moderate, 1 low; no critical), including Azure, glob/minimatch, brace-expansion and other transitive packages. `@vscode/vsce`/glob fix metadata requires major `@vscode/vsce@4.1.1`, so it needs separate compatibility evaluation. Removed temporary workflow write permission after committing lockfile; final candidate workflow is read-only. PR #162 remains draft/open and not accepted; no production dependency changes, merges, closures or branch deletions.
- **2026-11-26 (semver-safe audit candidate #163 repair):** Inspected PR #163 run #45765609769; it failed before validation because `npm update brace-expansion@1.1.21` is invalid npm syntax (`EUPDATEARGS`), and the exact-root-version assertion did not belong in the generic semver-safe audit workflow. Removed those two lines in workflow-only commit `c14f500eef2c05d62ea975a010c9ff05d87214f1`. Exact-head run [#45797728997](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797728997) passed candidate semver-safe audit lockfile generation and Node 20 clean install; Node 20 compile/test/lint/package was running, with Node 22 and fresh audit pending. No package manifest or production lockfile was changed.
- **2026-11-26 (PR #163 semver-safe audit candidate complete):** Fixed invalid npm update syntax in workflow-only commit `c14f500eef2c05d62ea975a010c9ff05d87214f1`; exact-head run [#45797728997](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797728997) completed successfully on Node 20 and 22, including clean installs, compile, Jest, lint and VSIX packaging. Inspected artifact [#15105318222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45797728997/artifacts/15105318222), SHA-256 `56cf7b652d3ed95fe4816ad2420fc0a8e6324a92b31f4202cbea1740d1cdf8fb`: semver-safe lockfile remediation reduced audit from the v8 candidate's 23 records to 5 (2 high Azure Identity/MSAL; 3 moderate `@vscode/vsce`, glob, minimatch; no low/critical). Candidate lock resolves `@vscode/vsce@3.9.2`, brace-expansion 1.1.22, glob 13.0.7 and minimatch 11.0.9, but nested minimatch 10.2.6 remains. PR #165 candidate artifact has only 2 high Azure records under temporary glob/minimatch overrides; no production lockfile changes have been made. Next dependency work is a Node-20-compatible Azure remediation path and durable vsce/glob/minimatch resolution.
- **2026-11-26 (Azure Node 20 candidate #166 opened):** Reconciled the live tracker against PR metadata, branch manifests/lockfiles and exact-head run evidence. PR #165 is green on head `562bad242a10ce0dadddfa980441dd8572a4d943`; its artifact #15105160202 leaves only the two high Azure audit records. The current semver-safe lock graph (`@azure/identity@4.13.1`, `@azure/msal-node@5.6.0`) is within the audit's affected ranges. The alternative `@azure/identity@4.14.1` / `@azure/msal-node@7.2.3` candidate uses `@azure/core-process@1.0.0`, whose lock metadata requires Node >=22, so it is not acceptable for the Node 20 matrix. Published Azure Identity changelog shows 4.13.1 introduced MSAL Node 5.1.0, while 4.13.0 uses the 3.5.0 dependency line; GitHub advisory GHSA-xcx6-jx8p-x3h5 affects MSAL Node >=5.0.0-beta.0 <7.1.0, and GHSA-m5vv-6r4h-3vj9 patches the older MSAL 2.x issue from 2.9.2. Added draft PR [#166](https://github.com/Veeresh-11/Loco-Agent/pull/166) with a CI-only nested `@vscode/vsce` override to `@azure/identity@4.13.0`, candidate assertions, Node 20/22 clean installs, compile/Jest/lint/VSIX packaging and audit artifact. Commit `0e9a9774ceb8347deb7924caf044a4e637510a9d`; exact-head run [#45798669609](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45798669609) started and was still in candidate lock generation at tracker update. No audit outcome is claimed. Production package files unchanged; #166 remains draft/open; no PR merged/closed and no branches deleted. Sources: https://github.com/Azure/azure-sdk-for-js/blob/main/sdk/identity/identity/CHANGELOG.md ; https://github.com/advisories/GHSA-xcx6-jx8p-x3h5 ; https://github.com/advisories/GHSA-m5vv-6r4h-3vj9 .
- **2026-11-26 (PR #166 first-run failure and correction):** Exact-head run [#45798669609](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45798669609) failed during candidate lock assertions before Node 20/22 project checks. The workflow placed the Azure Identity override under `@vscode/vsce`, but npm's lock graph hoisted `@azure/identity` to the root `node_modules/@azure/identity`; the scoped override therefore did not change the hoisted package and the expected lock entry was absent from the generated candidate. The log confirms the candidate audit still contained high MSAL Node 5.0.0-beta.0–7.0.2 and the associated Azure Identity 4.13.1–4.14.0 range, plus the three tooling advisories. Corrected both candidate manifest-generation blocks to use a global `@azure/identity: 4.13.0` override in workflow-only commit `d150604df0771215223c82785e726dbbc2c868d1`. This is intended to govern the hoisted single copy and is not yet validated; exact-head Actions run for the new head had not appeared at tracker update. PR #166 remains draft/open; production package files unchanged; no merges/closures/deletions.
- **2026-11-26 (PR #166 corrected candidate rerun started):** The corrected workflow head `d150604df0771215223c82785e726dbbc2c868d1` triggered exact-head Actions run [#45799185760](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45799185760). At this tracker refresh, checkout and Node 20 setup passed; candidate lock generation remained in progress, and Node 20/22 project validation, persistent lock reconciliation, audit and artifact upload had not yet run. Do not treat the global Azure Identity override as validated until the lock assertion and full matrix pass. No production package changes or PR disposition changes.

- **2026-11-26 (PR #166 second failure and lock-path assertion correction):** Rechecked PR #166 live metadata and exact-head run [#45799185760](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45799185760) for commit `d150604df0771215223c82785e726dbbc2c868d1`. The candidate workflow failed in its first lock assertion: it looked only at `node_modules/@azure/identity`, but the candidate lock did not contain that root entry; npm's audit output still showed Identity 4.13.1 with MSAL Node 5.6.0, confirming the override had not been applied to the dependency graph. Retrieved the checked-in candidate lock and confirmed the Azure package is currently at the root path, so no successful 4.13.0/MSAL 3.x graph is established. Also independently fetched the published `@azure/identity@4.13.0` package manifest from npm/Azure SDK source: it declares Node `>=20.0.0`, `@azure/msal-node ^3.5.0`, and `@azure/msal-browser ^4.2.0`; this supports its metadata compatibility target but is not runtime/API compatibility evidence. Updated the two workflow assertions to enumerate every lockfile location for Azure Identity and MSAL Node and reject any non-4.13.0 Identity or MSAL major >=5; workflow-only commit `6025b8ffed313db2828161687c5359a38bf2b814`. No new Actions run had appeared at tracker update because the workflow's pull-request path filter only watches the workflow file and no GitHub Actions write/run trigger is available through the current GitHub connector. Therefore #166 remains **in progress / validation pending**, not CI-green. Production `package.json`/`package-lock.json` unchanged; PR #166 remains draft/open; no PRs merged/closed and no branches deleted. Next: trigger a fresh PR validation by a workflow edit/approved workflow dispatch, then inspect the generated lockfile at all nested paths, ensure no Node 20 engine conflict, test Azure auth consumer API compatibility, run Node 20/22 project checks and inspect the fresh audit artifact. Independent dependency review remains required.

- **2026-11-26 (final repository-wide audit, live counts and updated execution baseline):** Re-read the live default branch tree, canonical tracker, complete paginated GitHub branch inventory and PR REST collection, open issues #74/#82, README and authority protocol source on `impl/authority-approval-protocol-v21`. Current inventory: 169 branch names; 164 PRs total, 145 open, 19 closed, 12 merged; two open issues #74 (macOS firmlink proof) and #82 (platform authenticator). Main tip remains `3fb4289dea837aa0f6590353c205c3d0f20bdd99`; main tree does not contain `core/loco-core`, the Rust authority runtime, or the canonical tracker; main activation remains TypeScript direct path. Tracker PR #148 remains draft/open. Earlier branch-protection read returned unprotected/required checks off; the later branch protection read was denied to this integration (403), so this pass does not assert that governance changed. Inspected current dependency workflow inventory and new PR #166 exact-head result [#45801230999](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45801230999) for head `6025b8ffed313db2828161687c5359a38bf2b814`: all workflow steps passed on Node 20.20.2 and Node 22, including clean install, compile, Jest (38 tests), lint, VSIX package, persistent candidate override reconciliation and artifact upload. Downloaded/inspected artifact #15108115415 (SHA-256 `870c0e123bce8476f8d2e60820d8ff8dbc8b43f85936a9acd91109a673b92a76`): `@azure/identity@4.13.0` and `@azure/msal-node@3.8.10` resolve under `@vscode/vsce`; Node engine metadata supports Node >=20; npm audit still reports 3 moderate findings (Azure Identity via MSAL Node; MSAL Node via uuid; uuid@8.3.2 below 11.1.1), no high or critical. PR #166 remains draft/open and no reviews were returned; this is a green candidate workflow but not accepted production remediation. #165 exact run #45794905621 passes its candidate checks but still has two high Azure audit records; #163 semver-safe candidate recorded 5 audit records; #162 v8 candidate passes TypeScript CI but recorded audit artifact still has 23 records, so v7/v8 remain alternatives and neither is accepted. Reconciled the delivery sequence around dependencies -> native filesystem acceptance -> Rust sidecar/registration/read-only snapshots -> authenticated approval -> controlled writes -> bounded commands -> Python/bridge -> end-to-end/security/release -> independent secondary branch/PR audit. Replaced effort plan with 33–63 working days for primary completion plus 3–6 days for secondary audit (single primary engineer, no external waits included), and explicitly reserved large new features for next version. Added strict merge order, final-main/branch ancestry rules, security review checklist and branch/PR disposition criteria. This remains a comprehensive planning audit, not a line-by-line review of all 145 open PRs; complete independent PR/branch review is scheduled as order 10 after orders 0–9. No implementation PRs merged/closed and no branches deleted.

- **2026-11-26 (Order 0 governance/documentation execution):** Re-read the canonical tracker on `docs/project-progress-tracker` and confirmed Order 0 is next. Inspected live `main` README and manifest. The README still claimed auto-apply patches and “Ready for production deployment”, with stale 10/10 test counts; the tracker says Rust authority, authenticated approval, native filesystem acceptance, controlled writes, command policy and release verification are not yet accepted on main. Created documentation-only branch `docs/release-status-readme-accuracy` and draft PR [#167](https://github.com/Veeresh-11/Loco-Agent/pull/167), head `459370a9f031b57919a283a5e9c2abbd1b7e4203`. It removes the unsupported production/auto-apply claims, states the legacy patch path is not security-certified, directs users to keep `loco.autoApplyPatches` disabled, removes stale test-count claims, and links the canonical tracker. No runtime or dependency files changed. Exact-head check-runs endpoint currently returns 0 checks for this commit; validation and independent review are therefore pending. Rechecked governance: repository rulesets endpoint returns an empty array; branch protection details remain inaccessible (403). This does not rule out organization-level controls, so owner/admin confirmation is required. PR #148 remains open/draft with no independent approval; it was not merged. Order 0 is **partially complete**, not complete: README correction submitted; branch protection, independent review, tracker acceptance/merge and clean-main CI remain blockers. No PRs were merged/closed and no branches deleted.

- **2026-11-26 (Order 1 dependency remediation continuation):** Rechecked live #166: exact-head run #45801230999 is green on Node 20/22, compile, 38 Jest tests, lint and VSIX packaging. Its inspected audit artifact #15108115415 has 3 moderate records (Azure Identity, MSAL Node and uuid@8.3.2), with no high/critical/low. Created diagnostic-only draft PR [#168](https://github.com/Veeresh-11/Loco-Agent/pull/168), stacked on #166, head `119a45ba43178c94448f8babdeb8ca8537391525`, to test scoped `@azure/msal-node` -> `uuid@11.1.1` override without changing production manifests/lockfile. Exact-head Actions run [#45805156426](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45805156426) completed successfully on Node 20 and 22: candidate lock generation, clean installs, compile, Jest, lint, VSIX packaging, persistent graph regeneration, fresh audit and artifact upload all passed. Inspected artifact [#15108978176](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45805156426/artifacts/15108978176), SHA-256 `f61cbc13f10194e545c1a1cb74fd1da819c6fc95f9498ac80cb0b99f32d1ddcb`: candidate lock has a single `uuid@11.1.1` and MSAL Node 3.8.10; fresh npm audit reports **0 total vulnerabilities** (0 critical/high/moderate/low). However, MSAL declares `uuid` range `^8.3.0`, so the major-version override is outside its declared semver contract; the project suite does not establish full MSAL runtime/API compatibility. PR #168 has no independent review submissions. Keep #168 draft/open and diagnostic only; require a focused MSAL/UUID runtime compatibility test and independent dependency review before considering promotion. No production dependency files changed, no PRs merged/closed, and no branches deleted. Order 1 remains in progress.
- **2026-11-26 (PR #168 MSAL runtime compatibility follow-up):** After inspecting the successful #168 artifact, confirmed that `@azure/msal-node@3.8.10` declares `uuid@^8.3.0` while the candidate graph resolves `uuid@11.1.1`; this is an out-of-range major override even though the candidate audit is clear. Added a CI-only smoke test to PR #168 in commit `bd8bdce7e5ad19f81d037b0edcc72840c3b4ab2c`: resolve UUID from MSAL's own module context, exercise UUID v4/validate/version, load MSAL Node, instantiate `PublicClientApplication`, and check its device-code API on both Node 20 and Node 22. The earlier exact-head run #45805156426 and artifact #15108978176 remain evidence for the pre-smoke-test candidate only; the new head has no associated PR workflow run visible yet. PR #168 remains draft/open and diagnostic-only; no production manifest/lockfile changes or integration. Independent dependency review remains absent. Order 1 remains in progress.
- **2026-11-26 (PR #168 runtime smoke-test correction):** Exact-head run [#45805686549](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45805686549) validated the Node 20 candidate install, compile, 38 Jest tests, lint and VSIX packaging, then failed at the newly added MSAL smoke test because the test attempted to resolve `@azure/msal-node` from the repository root. Logs show MSAL is nested beneath `node_modules/@vscode/vsce/node_modules/@azure/msal-node`, with declared UUID range `^8.3.0` and candidate UUID 11.1.1 hoisted to root. This was a test-harness resolution error, not evidence of MSAL runtime incompatibility. Corrected the smoke test in commit `30300e43a88e1231e879b6d0994c6ad8721cf4e5` to resolve `@vscode/vsce` first, create a require context from vsce, resolve MSAL from that dependency tree, and load UUID relative to MSAL. The corrected exact-head workflow run [#45805823214](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45805823214) has started; at this update, Node 20 setup passed and candidate lock generation is in progress, with runtime smoke test, Node 22, persistence, and fresh audit still pending. PR #168 remains draft/open and candidate-only; no production dependency files changed, no PRs merged/closed and no branches deleted. Order 1 remains in progress; wait for the corrected Node 20/22 run, persistent graph check, and fresh audit, then obtain independent review before any promotion.
- **2026-11-26 (PR #168 corrected MSAL runtime candidate validation complete):** Rechecked exact-head run [#45805823214](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45805823214) for commit `30300e43a88e1231e879b6d0994c6ad8721cf4e5`; all steps passed on Node 20 and Node 22, including candidate lock generation, clean installs, compile, Jest (38 tests), lint, VSIX packaging, corrected MSAL/UUID smoke test, persistent graph regeneration, fresh audit and artifact upload. The corrected smoke test resolves `@azure/msal-node` from the nested `@vscode/vsce` dependency tree, loads UUID relative to MSAL, verifies UUID v4/validate/version, loads `PublicClientApplication`, and checks the device-code API. Inspected artifact [#15110415096](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45805823214/artifacts/15110415096), SHA-256 `c40a426805dfee5a878cce33827bc548c79f33b6abe785d41edf666df5f4ce6d`: candidate lock resolves `@azure/msal-node@3.8.10` whose declared UUID range is `^8.3.0`, with one hoisted `uuid@11.1.1`; fresh npm audit records **0 vulnerabilities** (0 critical/high/moderate/low). The smoke test establishes module loading and selected API shape only; it is not a full authentication-flow regression test and does not make the out-of-range major override semver-supported. PR #168 remains draft/open with no independent review submissions. No production manifest/lockfile changes; no PRs merged/closed and no branches deleted. Order 1 remains in progress pending a semver-supported remediation or explicit reviewed risk acceptance, complete dependency-chain/package compatibility review, and independent approval.

- **2026-11-26 (Order 1 stable Azure/MSAL compatibility-path investigation):** Re-read the live dependency candidate chain and checked current upstream release metadata before changing any production dependency. Azure Identity 4.14.1 is the current stable release and its changelog updates `@azure/msal-node` to `^7.1.0`; MSAL Node 7.1.2's published lock metadata has only `@azure/msal-common` and `jsonwebtoken` dependencies (no UUID), and requires Node >=20. However, Azure Identity 4.14.1 itself declares Node >=22 because its dependency graph includes `@azure/core-process@1.0.0` and other Node-22-only Azure core packages. This invalidates it for LOCO's required Node 20/22 matrix despite solving the MSAL/UUID advisory at the package-family level. Sources: [Azure Identity changelog](https://github.com/Azure/azure-sdk-for-js/blob/main/sdk/identity/identity/CHANGELOG.md#L201-L217), [Azure Identity 4.14.1 package metadata and Node engine](https://github.com/microsoft/typescript-bot-test-triggerer/blob/master/package-lock.json), [MSAL Node 7.1.2 package metadata](https://github.com/microsoft/llmwiki/blob/main/package-lock.json). Created diagnostic-only draft PR [#169](https://github.com/Veeresh-11/Loco-Agent/pull/169) on branch `security/azure-identity-4141-msal71-candidate`, head `3e002b0d49383fd2515cc2389d4981753f8a1b4f`, to evaluate the stable Identity 4.14.1/MSAL 7.1 graph without the UUID 11 override. Preflight research shows the Node 20 engine assertion will reject this graph; no exact-head workflow run was returned by GitHub at the time of this update, so no CI or audit success is claimed. PR #169 remains draft/open as a diagnostic record, not an accepted candidate. PR #168 remains draft/open; its UUID 11.1.1 override is still outside MSAL 3.8.10's declared `^8.3.0` range and has no independent review. No production package manifest/lockfile changes, PR merges/closures or branch deletions. **Order 1 remains blocked**: do not promote a Node-22-only Identity package or an out-of-range MSAL/UUID override. Next investigation must find a semver-supported Node-20-compatible Azure/MSAL release path or document an explicit product decision to raise the minimum Node engine (outside this release's current acceptance scope), then rerun the complete dependency graph, audit and compatibility review.

- **2026-11-26 (Order 1 TypeScript-ESLint audit reconciliation and MSAL UUID API-path verification):** Re-read the live tracker and exact candidate PRs. Downloaded and inspected PR #162's exact-head audit artifact #15105148077 (run #45797224929, SHA-256 `b2f7dfd929a224770414e2adc4203d69311d1466b0a7eca1214b2c7304838b50`). The v8.74.0 candidate has 23 npm audit package records: 17 high (`@azure/identity`, `@azure/msal-node`, `@isaacs/brace-expansion`, `brace-expansion`, `browserslist`, `fast-uri`, `flatted`, `form-data`, `js-yaml`, `linkify-it`, `lodash`, `markdown-it`, `minimatch`, `picomatch`, `tmp`, `underscore`, `undici`), 5 moderate (`@vscode/vsce`, `ajv`, `baseline-browser-mapping`, `glob`, `qs`), 1 low (`@babel/core`), 0 critical. All six candidate workflows on #162's exact head `198645acb8639362c28032387044ff9ace5b930b` completed successfully, including Node 20/22 TypeScript CI, lock reconciliation, UUID removal, Azure UUID candidate, v8 compatibility and audit. This validates build/test candidate behavior only; the 23-record audit means the v8 candidate is not an acceptable dependency set. PR #162 has no independent reviews. The follow-on semver-safe candidate #163's inspected artifact #15105318222 reduced this to 5 records (2 high Azure, 3 moderate tooling); #165's artifact #15105160202 then reduced to 2 high Azure records; #166's artifact #15108115415 reduced the candidate to 3 moderate Azure/MSAL/UUID records. These remain candidate artifacts and do not change production manifests/lockfile.

  Separately inspected Microsoft's MSAL Node 3.8.9 source at tag `msal-node-v3.8.10` (the source package manifest in that tag reports 3.8.9): `GuidGenerator.generateGuid()` imports and calls only the named `uuid.v4` API; `CryptoProvider.createNewGuid()` delegates to that generator, and `CryptoProvider` is exported from the package. The UUID advisory GHSA-w5hq-g745-h8pq is specifically an unchecked output-buffer bounds issue in v3/v5/v6, with fix 11.1.1; it does not describe the v4 API exercised by MSAL. This narrows the compatibility question but does not change the dependency semver contract: MSAL 3.8.10 declares `uuid ^8.3.0`, while candidate #168 resolves 11.1.1 outside that range. Strengthened PR [#168](https://github.com/Veeresh-11/Loco-Agent/pull/168) with candidate-only tests on Node 20 and 22 that exercise the actual exported `CryptoProvider.createNewGuid()` path against UUID 11.1.1, in addition to the existing module/API smoke test. New workflow commits: `f1a782840cb7e86610704133647b7493664df564` (added real MSAL GUID-generator test) and `f718d30afa0d2571fdd5110ce9ed029cad59c80c` (removed duplicate package step). The exact-head PR workflow query returned no run for the new head when checked; no new CI/audit result is claimed. PR #168 remains draft/open; independent dependency review remains absent. Production package files remain unchanged. **Order 1 stays blocked** until a semver-supported Node-20-compatible Azure/MSAL route or formally reviewed and accepted exception is available, the strengthened #168 exact-head matrix/audit is inspected, and independent dependency review is recorded. No PRs merged/closed and no branches deleted. Sources: [MSAL Node v3.8.9 GuidGenerator](https://github.com/AzureAD/microsoft-authentication-library-for-js/blob/msal-node-v3.8.10/lib/msal-node/src/crypto/GuidGenerator.ts), [MSAL Node v3.8.9 CryptoProvider](https://github.com/AzureAD/microsoft-authentication-library-for-js/blob/msal-node-v3.8.10/lib/msal-node/src/crypto/CryptoProvider.ts), [uuid advisory](https://github.com/advisories/GHSA-w5hq-g745-h8pq).

- **2026-11-26 (PR #168 strengthened MSAL UUID runtime candidate run started):** GitHub Actions has now scheduled exact-head run [#45806823577](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45806823577) for workflow commit `f718d30afa0d2571fdd5110ce9ed029cad59c80c`. At the latest job-step read, checkout and Node 20 setup completed successfully; candidate lock generation is in progress. The real `CryptoProvider.createNewGuid()` test, Node 20 project checks, Node 22 checks, persistent candidate graph regeneration, fresh audit and artifact upload are still pending. Do not claim this run green until every step completes and the audit artifact is inspected. PR #168 remains draft/open; production dependency files unchanged; Order 1 remains blocked pending this evidence and independent dependency review.

- **2026-11-26 (Order 1 Azure/MSAL candidate acceptance checks):** Rechecked the strengthened #168 exact-head workflow [#45806823577](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45806823577) for `f718d30afa0d2571fdd5110ce9ed029cad59c80c`. Node 20 setup, candidate graph generation, clean install, compile, Jest, lint, VSIX packaging and the new actual MSAL `CryptoProvider.createNewGuid()` UUID v4 test all completed successfully. Node 22 clean-install/test/packaging is still running; persistent graph regeneration, fresh npm audit and artifact upload remain pending. No green conclusion or audit claim is made yet. Reviewed the completed exact-head workflow for diagnostic PR [#169](https://github.com/Veeresh-11/Loco-Agent/pull/169), run [#45806364322](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45806364322), job `139862593057`: it correctly fails its Node 20 engine assertion because `@azure/identity@4.14.1` and `@azure/core-process@1.0.0` both declare Node `>=22.0.0`. The same candidate install reports 6 audit findings (3 high, 3 moderate): high MSAL Node 5.0.0-beta.0–7.0.2 authorization-code-flow advisory (GHSA-xcx6-jx8p-x3h5) through Azure Identity, high brace-expansion advisories, and moderate glob/minimatch advisories. The candidate workflow intentionally stops before Node 22, final audit and artifact upload because the Node 20 engine assertion fails. This independently confirms PR #169 cannot meet the current Node 20 minimum, and its Azure/MSAL graph is not a clean audit solution either. PR #169 remains draft/open; no independent reviews. PR #168 remains draft/open and its UUID 11.1.1 override remains outside MSAL 3.8.10's declared `^8.3.0` range, despite the Node 20 runtime smoke test passing. Production manifests/lockfile unchanged; no PR merges/closures or branch deletions. **Order 1 remains blocked**; continue only with Node-20-compatible, semver-supported package graph candidates and inspect #168's completed Node 22 run plus audit artifact before reconsidering.

- **2026-11-26 (PR #168 strengthened exact-head validation and artifact audit complete):** Exact-head workflow [#45806823577](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45806823577), commit `f718d30afa0d2571fdd5110ce9ed029cad59c80c`, completed successfully. All Node 20 and Node 22 steps passed: candidate lock generation, clean install, compile, Jest, lint, VSIX packaging, actual MSAL `CryptoProvider.createNewGuid()` UUID v4 validation, persistent candidate graph regeneration, fresh npm audit and artifact upload. Downloaded and inspected artifact [#15110041838](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45806823577/artifacts/15110041838), SHA-256 `ea3660b7ae12a9f8865acd9d85248c667bebd02aa202c667a58c6fe5feba3dbd`: audit JSON reports **0 vulnerabilities** (0 critical/high/moderate/low); candidate lockfile contains one `uuid@11.1.1`, resolved under `@vscode/vsce`, while the nested `@azure/msal-node@3.8.10` metadata still declares UUID `^8.3.0`. Thus candidate runtime/build checks and npm audit are green, but the dependency override remains outside MSAL's declared semver range; these tests are not a full authentication-flow regression and do not establish vendor support. PR #168 remains draft/open with no independent review. PR #169's Node 20 incompatibility and 6 audit findings are recorded above. Production `package.json` and `package-lock.json` remain unchanged; no PRs merged/closed and no branches deleted. **Order 1 remains blocked** until a semver-supported Node-20-compatible dependency graph is found or an independent reviewer and owner explicitly accept a documented exception, and the remaining dependency candidate chain is reconciled.

- **2026-11-26 (Order 1 missed Azure Identity 4.13.1 / MSAL 5.1.5+ path identified and candidate validation started):** Re-read the candidate lockfiles and compared the exact PR #166 workflow with upstream package metadata. Found a viable-looking release path omitted by the earlier version sweep: `@azure/identity@4.13.1` declares Node `>=20.0.0` and `@azure/msal-node ^5.1.0`; the resolved MSAL 5.6.0 lock metadata declares Node `>=20` and dependencies only on `@azure/msal-common` and `jsonwebtoken` (no UUID). MSAL Node's upstream changelog records that 5.1.5 replaced UUID with `node:crypto` specifically to resolve GHSA-w5hq-g745-h8pq. This is materially different from the rejected Identity 4.13.0/MSAL 3.8.10 route and the Node-22-only Identity 4.14.1 route. Upstream evidence: Azure Identity 4.13.1 metadata in Microsoft's published lockfile [source](https://github.com/microsoft/llmwiki/blob/main/package-lock.json); MSAL Node changelog [source](https://github.com/AzureAD/microsoft-authentication-library-for-js/blob/dev/lib/msal-node/CHANGELOG.md#513). Created diagnostic draft PR [#170](https://github.com/Veeresh-11/Loco-Agent/pull/170), branch `security/azure-identity-4131-msal51-node20-candidate`, based on #166, with candidate-only CI that pins Identity 4.13.1 and asserts all installed Identity copies accept Node 20, every MSAL Node copy is >=5.1.5 and declares no UUID dependency, then runs clean Node 20/22 compile, Jest, lint, VSIX packaging, lockfile regeneration and fresh npm audit. PR head commit `96dda1f0ddb81dbc6b4f7ce56b023bef55cfdd47`; exact-head workflow [#45807587623](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45807587623) is queued/in progress at this update, so no CI/audit result is claimed yet. PR #170 remains draft/open; no production manifest/lockfile changes, no PRs merged/closed and no branches deleted. **Order 1 remains in progress** pending exact-head workflow completion, downloaded artifact inspection, broader Azure authentication/API compatibility assessment and independent dependency review. This new route is a candidate, not yet an accepted remediation.

- **2026-11-26 (PR #170 exact-head candidate validation complete; Azure/MSAL path rejected):** Rechecked exact head `96dda1f0ddb81dbc6b4f7ce56b023bef55cfdd47`, PR [#170](https://github.com/Veeresh-11/Loco-Agent/pull/170), and workflow [#45807587623](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45807587623). The workflow completed successfully. Candidate generation, clean install, compile, Jest, lint and VSIX packaging passed on both Node 20 and Node 22; persistent lockfile regeneration assertions passed. Downloaded and inspected artifact [#15110466900](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45807587623/artifacts/15110466900), archive SHA-256 `9643f4a5e0295dc2cd88e957baba55355feaec30fbba0b2f457e04df1a4d63ea`. Its lock graph resolves `@azure/identity@4.13.1` -> `@azure/msal-node@5.6.0`; both declare Node >=20, and MSAL 5.6.0 no longer declares UUID, so the earlier UUID advisory is removed. However, the exact npm audit JSON reports **3 high findings** (0 critical, 0 moderate, 0 low): `@azure/msal-node` GHSA-xcx6-jx8p-x3h5 (affected >=5.0.0-beta.0 and <7.1.0, fixed 7.1.0), inherited by `@azure/identity` and `@vscode/vsce`. This is a security rejection despite successful CI. The official advisory documents the affected/fixed range [here](https://github.com/advisories/GHSA-xcx6-jx8p-x3h5); MSAL's changelog confirms the 7.1.0 fix [here](https://github.com/AzureAD/microsoft-authentication-library-for-js/blob/dev/lib/msal-node/CHANGELOG.md). Additional packaging-tool research: upstream `@vscode/vsce` v4.1.0's published lockfile declares Node >=22 and pulls `@azure/identity@4.14.1` / `@azure/msal-node@7.2.0`, which removes the MSAL high advisory but does not satisfy a Node 20 packaging-tool matrix; upstream lockfile [source](https://github.com/microsoft/vscode-vsce/blob/main/package-lock.json), release [source](https://github.com/microsoft/vscode-vsce/releases). Therefore the next dependency decision is whether packaging-tool execution may be Node-22-only while the extension/runtime compatibility checks remain Node 20+22, or whether Node 20 must remain a supported packaging environment. No such policy change is assumed. PR #170 remains draft/open as diagnostic evidence; production manifests and lockfile unchanged; no PR merged/closed and no branches deleted. **Order 1 remains blocked** pending a semver-supported patched Azure/MSAL path or an explicit reviewed tooling/runtime policy decision, plus independent dependency review.

- **2026-11-26 (next Order 1 task started: isolate VSCE 4.1 as a Node 22 packaging-only toolchain):** PR [#171](https://github.com/Veeresh-11/Loco-Agent/pull/171) was created as a draft on branch `security/isolate-vsce-node22-toolchain`, based on the exact PR #166 candidate head `6025b8ffed313db2828161687c5359a38bf2b814`. Root `package.json` removes `@vscode/vsce` from application devDependencies and redirects the package script to a separate `tools/vsce` package pinned to `@vscode/vsce@4.1.0`. The new read-only workflow regenerates separate lockfiles, asserts the root application graph contains no VSCE/Azure Identity/MSAL packages, validates compile/Jest/lint on Node 20 and Node 22, installs and validates the Node >=22 packaging toolchain, packages the VSIX on Node 22, and produces separate root/tool audit reports. Exact PR head `edf29d44ae55d6c65999b1485f6ccf13a7e366a7`; candidate workflow run [#45808249260](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45808249260) has passed checkout, Node 20 setup and root lockfile generation; Node 20 validation is in progress, with Node 22 validation, isolated VSCE install/metadata assertions, VSIX packaging, both audits and artifact upload pending. Standard PR workflows (TypeScript CI, lockfile reconciliation, TypeScript-ESLint v8 candidate, unused UUID) also started on the same exact head and are not yet accepted. This is a diagnostic build-tool separation, not a policy decision or production acceptance: it deliberately tests Node 22-only packaging while preserving Node 20/22 application checks. Need inspect both audit graphs and consider contributor/release toolchain requirements before any promotion. No PRs merged/closed, no branches deleted, and no production package lockfile committed.

- **2026-11-26 (PR #171 first split-toolchain run passed functional checks; audit findings identified and candidate tightened):** Initial exact-head candidate workflow [#45808249260](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45808249260) completed successfully on head `edf29d44ae55d6c65999b1485f6ccf13a7e366a7`: root application compile/Jest/lint passed on Node 20 and Node 22; isolated `@vscode/vsce@4.1.0` installed under Node 22, its Azure Identity/MSAL engine/dependency assertions passed, and VSIX packaging succeeded. Inspected artifact [#15109724596](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45808249260/artifacts/15109724596), SHA-256 `417519ce57975be227a9a2b5a249767f65e743bea8ac9f229db3218fd4f5f660`. Initial separate audit results were not acceptable: root application graph had 9 package records (6 high, 2 moderate, 1 low), primarily older brace-expansion/browserslist/flatted/js-yaml/minimatch/picomatch plus ajv and baseline-browser-mapping; isolated VSCE tool graph had 2 moderate records, `@vscode/vsce` and `minimatch@10.2.6` (the VSCE 4.1.0 manifest declares minimatch `^10.2.6`, while the advisory fix is >=11.0.1). Candidate was therefore revised rather than accepted. PR #171 now persists the root candidate's scoped brace-expansion/glob/minimatch overrides in `package.json` so its generated lockfile can be reproduced, and adds an explicit isolated VSCE tool override to minimatch 11.0.9. These minimatch/glob overrides cross declared major ranges and remain exploratory, requiring independent API review and explicit risk acceptance; they are not represented as semver-safe fixes. Updated PR body to disclose this. Current exact head `f0d91c2307dcd68e9f72341e10fe7958c3633670`; revised exact-head workflow [#45808782296](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45808782296) is queued, with standard PR checks also running. The earlier initial workflow artifact is evidence only; no lockfiles from it were committed. Standard TypeScript CI/audit still fail at npm ci because the PR branch's committed lockfile has not yet been reconciled with the updated manifest; candidate workflow will generate the new lockfiles, which must be inspected and then committed before rerunning standard exact-head checks. PR #171 remains draft/open; no PR merged/closed and no branches deleted.

- **2026-11-26 (PR #171 revised exact-head progress):** On current PR head `f0d91c2307dcd68e9f72341e10fe7958c3633670`, revised candidate workflow [#45808782296](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45808782296) has successfully completed the root candidate lock generation and Node 20 application validation (clean install, compile, Jest and lint). Node 22 application validation is still in progress; isolated VSCE Node 22 install/metadata assertions, VSIX packaging, separate audit reports and artifact upload remain pending. Do not infer final audit results from the initial candidate's 9/2 findings; the revised exact-head artifact must be downloaded and inspected. The root manifest now carries the candidate overrides, so the final artifact's root lockfile can be committed reproducibly if and only if the full candidate and both audit graphs are reviewed. PR remains draft; no production lockfile has been committed.

- **2026-11-26 (PR #171 candidate validation, lockfile reconciliation and standard CI/audit completed):** Re-read canonical tracker, then completed exact-head candidate run [#45809718093](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45809718093) for PR [#171](https://github.com/Veeresh-11/Loco-Agent/pull/171). All candidate steps passed: Node 20 application clean install/compile/Jest/lint; Node 22 application clean install/compile/Jest/lint; isolated VSCE 4.1.0 Node >=22 engine and Azure/MSAL dependency assertions; VSIX packaging; separate audit generation; artifact upload. Inspected artifact [#15111510993](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45809718093/artifacts/15111510993), archive SHA-256 `139487a22e9dbd04b04b33ffd4a47f3c5ce03e440706749326d62e2f9372414b`: root application graph 515 package entries and **0 vulnerabilities**; isolated VSCE graph 137 entries and **0 vulnerabilities**. Root graph resolves TypeScript-ESLint parser 8.74.0, minimatch 11.0.9, brace-expansion 1.1.21, browserslist 4.29.6, flatted 3.4.4, js-yaml 4.3.2, ajv 6.15.0 and baseline-browser-mapping 2.11.39. VSCE graph resolves `@vscode/vsce@4.1.0` (Node >=22), `@azure/identity@4.14.1` (Node >=22), `@azure/msal-node@7.2.3`, and minimatch 11.0.9. **Important caveat remains:** root glob/minimatch and VSCE minimatch overrides cross declared major-version ranges; zero audit findings and passing tests do not prove API compatibility or vendor support. The exact candidate lockfiles were committed by the workflow's guarded same-repository PR job to PR head `6c10d33d8967428eb1882708d4041e5ee16d824f`; Git blob SHA checks matched the artifact byte-for-byte: root lock `47d449a41860df38d80b757412c7bcfb85b5e330`, tool lock `5a8ef27aea5a3748425b61ad5579d544a2452271`. The standard lockfile-reconciliation workflow was corrected to run `npm audit fix --package-lock-only` before regenerating the lock. Run [#45809717921](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45809717921) passed; inspected artifact [#15111945448](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45809717921/artifacts/15111945448) also reports **0 vulnerabilities**, and its generated root lockfile exactly matches the candidate lockfile. Standard workflow-dispatch verification on the committed PR head succeeded: TypeScript CI [#45810075549](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45810075549) passed Node 20 and Node 22 clean install, compile, Jest and lint; npm audit [#45810079190](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45810079190) passed, and inspected artifact [#15111166721](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45810079190/artifacts/15111166721) reports 0 findings. Note: automatic pull_request runs on the bot-written lockfile commit were marked `action_required` with no jobs; the successful workflow_dispatch runs above executed the checks against that same exact commit. PR #171 remains draft/open and has **no independent reviews**. Order 1 is not yet accepted: independent dependency/API review of all cross-major overrides, explicit Node 22-only packaging policy acceptance, and release-level review remain mandatory. No PR merged/closed and no branches deleted.

- **2026-11-26 (Order 2 native filesystem acceptance — reconcile firmlink evidence and exact-head matrix):** Re-read the canonical tracker, issue [#74](https://github.com/Veeresh-11/Loco-Agent/issues/74), and the live stacked PRs #110–#112. Issue #74 remains open. PR [#112](https://github.com/Veeresh-11/Loco-Agent/pull/112) is still draft/open at exact head `f0357859b298ee1ea40564deab351d03b1b2fc40`, based on `test/macos-26-intel-firmlink-matrix`; it has no independent review submissions or requested reviewers. Its Rust Core Tests run [#45365335615](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45365335615) and Contract Validation [#45365335173](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45365335173) both completed successfully on that exact head. The nine native matrix legs passed: Ubuntu 22.04/24.04/26.04; Windows Server 2022/2025; macOS 26 arm64/Intel; macOS 15 arm64/Intel. The issue's recorded native observations bound macOS evidence to macOS 15.8.2 build 24H232 arm64, macOS 15.7.9 build 24G830 x86_64, and macOS 26.7.2 build 25G332 arm64; do not extrapolate to other releases, architectures, APFS layouts or filesystems. The opened-handle System/Data boundary uses descriptor-derived `f_fsid` checks before reading content; `O_RESOLVE_BENEATH` is explicitly not a firmlink authorization primitive, and `SF_NOUNLINK`, `sunlnk`, map membership and path strings are not accepted as authorization signals. PR #112 also carries Linux mount/tmpfs/bind-root fixtures, Windows SDK ABI probe and native support-matrix documentation. This closes the previously recorded *missing exact-head matrix evidence* for the tested configurations, not the native security acceptance gate: independent review, a final supported-platform policy, remaining race/failure review and the wider stack reconciliation are still outstanding. Keep #74 and PR #110–#112 open/draft; no merge, closure or branch deletion performed. Order 2 remains partially complete and Order 3 remains gated by Order 2 acceptance.

- **2026-11-26 (Order 2 Windows API contract follow-up):** Re-read the canonical tracker and continued the native filesystem workstream without advancing past its acceptance gate. Updated [PR #112](https://github.com/Veeresh-11/Loco-Agent/pull/112), branch `test/macos-15-firmlink-matrix`, with a source-grounded addendum in `docs/security/WINDOWS_NT_FFI_SDK_AUDIT.md`. The addendum distinguishes (a) Microsoft's general `OBJECT_ATTRIBUTES` definition of `OBJ_DONT_REPARSE` and `RootDirectory` semantics, (b) the user-mode `NtCreateFile` page's narrower `Attributes` wording, (c) an October 19, 2026 Microsoft External Staff moderator answer reporting that Windows SDK 10.0.26100.0 `winternl.h` includes the flag in `OBJ_VALID_ATTRIBUTES`, and (d) a separate November 2–6, 2026 moderator answer cautioning that the exact user-mode, filesystem-relative combination is not established as a version-stable contract. The addendum links the Microsoft documentation and both Q&A answers, and preserves the bounded runtime evidence: raw final/intermediate NTFS junction rejection with `STATUS_REPARSE_POINT_ENCOUNTERED` on Windows Server 2022 build 20348 and Server 2025 build 26100, x64. **Conclusion unchanged:** retain `OBJ_DONT_REPARSE`, post-open reparse checks and identity checks; fail closed; do not claim support for untested Windows versions/filesystems/filter drivers. PR #112's new documentation-only head is `79eeaa29a76d49f380f4c8025edc918c740d258a`; updated audit document blob is `ccb47b4d4355b015c4af8ff7246de751b51592cf`. The PR remains draft/open with no independent reviews. The existing Rust and contract workflows are path-filtered to source/contracts/workflow changes, so this documentation-only commit did not trigger those workflows; no new test result is claimed. No production code changed, no PR merged/closed and no branch deleted. Order 2 remains partially complete, pending authoritative contract resolution or a separately documented supported construction, bounded platform policy and independent native security review.

- **2026-11-26 (Order 2 exact-head test applicability check):** Verified PR #112's latest head `79eeaa29a76d49f380f4c8025edc918c740d258a` against its parent `f0357859b298ee1ea40564deab351d03b1b2fc40`. GitHub commit metadata confirms the new commit changes exactly one file, `docs/security/WINDOWS_NT_FFI_SDK_AUDIT.md`; it changes no Rust source, native probe, workflow, contract or test fixture. The parent code head `f0357859b298ee1ea40564deab351d03b1b2fc40` has the already-verified nine-job Rust Core Tests run [#45365335615](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45365335615) and Contract Validation [#45365335173](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45365335173), both successful. Therefore those runs remain applicable to the unchanged executable/test tree; no new CI result is asserted for the documentation-only commit. Rechecked PR #112 reviews: none are present. This closes the test-applicability bookkeeping item only; it does not close the Windows contract, platform-policy or independent-review gates. No code changes, merges, closures or branch deletions.

---

# Final audit refresh — 2026-11-26 (latest PR #171 reconciliation)

> This section supersedes only earlier time-sensitive inventory counts and stale dependency-candidate status above. Earlier findings and detailed history remain preserved. Exact count inventory below reflects the latest complete list result available in this execution; the connector exposed the first 100 open PRs in descending recency, so it is **not** a complete all-open-PR census.

## Latest repository state

- Repository: `Veeresh-11/Loco-Agent`; default branch: `main`.
- Latest observed `main` tip after the previous tracker reconciliation: `b402ac9f9c846418112f25f26225f355c236354b`. This is the roadmap update commit from the prior pass.
- Canonical tracker requested by the project owner: `docs/PROJECT_PROGRESS_TRACKER.md` on branch `docs/project-progress-tracker`; current blob before this update: `d58d4d4178381b6bb162a62bb69230cea51f6cb7`.
- PR #148 remains open/draft. Its branch is **183 commits ahead and 2 commits behind** `main` at the observed comparison; its diff from the merge base contains only `README.md` (+2) and the new 604-line tracker. Do not merge it as a raw 183-commit feature branch. Rebase/recreate the documentation-only changes onto current `main`, resolve README link/wording conflicts, run docs validation, request review, then merge only the tracker/README change.
- Current accessible open PR listing returned 100 latest open PRs, #171 through #56; do not report this as the complete open PR count. Earlier 169-branch / 145-open-PR snapshot is historical and must be refreshed with paginated exhaustive inventory during the final secondary audit.
- Branch API snapshot in the preceding audit showed branches unprotected; the main-branch ruleset/branch-protection configuration still needs owner verification and enforced required checks before sensitive integration.

## Dependency candidate: current decision

### PR #171 is the leading candidate, not production-approved

- PR #171: [isolate VSCE 4.1 packaging toolchain on Node 22](https://github.com/Veeresh-11/Loco-Agent/pull/171); open/draft; latest head `3a8fef182785a60929d45d17903926224ea63b52`; base `security/azure-node20-compatible-candidate`. The earlier candidate/standard CI evidence applies to prior head `6c10d33d8967428eb1882708d4041e5ee16d824f` only; exact-head CI/audit for the updated branch is pending.
- Its candidate workflow [#45809718093](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45809718093) succeeded. Artifact #15111510993 was uploaded and PR description reports zero findings for both separated dependency graphs. PR description also reports standard TypeScript CI #45810075549 and standard npm audit #45810079190 succeeded and that the standard audit artifact reported zero findings.
- PR #171's first-pass review found root `glob@^11`, `glob@^13`, `minimatch@^9`, and `minimatch@^10` selectors inert against the committed root lock graph (no matching parent ranges). The PR branch now removes those selectors, adds a Node >=22 packaging guard and README prerequisite, and adds Jest tests for the guard. The active `tools/vsce` `minimatch@11.0.9` override remains a cross-major substitution against VSCE's declared `^10.2.6`; direct `.vscodeignore` archive fixtures and upstream VSCE tests remain required. Earlier VSCE source inspection found only public `minimatch(path, pattern, { dot: true })` use in the inspected packaging callsite; this is not complete upstream compatibility proof.
- Review list checked in this execution returned no submitted review for #171. A first-pass review comment is recorded at [#7195744462](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195744462); the remediation update is [#7195842361](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195842361). Do not mark accepted, ready, or production-clean until exact-head CI/audits pass, an independent dependency/API reviewer accepts the active tool override, Node 22 packaging policy is agreed, and Azure provider flows are tested.
- #170 is not the best final candidate: its own description states three high Azure/MSAL findings remained. PR #169 (head `3e002b0d49383fd2515cc2389d4981753f8a1b4f`) was reviewed: exact-head run [#45806364322](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45806364322) failed at the Node 20 engine gate because Azure Identity 4.14.1 and Azure Core Process 1.0.0 declare Node `>=22.0.0`; no Node 20/22 app validation, package, or fresh audit steps ran. Review finding posted at [#7195817936](https://github.com/Veeresh-11/Loco-Agent/pull/169#issuecomment-7195817936). This rejects 4.14.1 as a Node 20 application dependency candidate; it does not prove the Azure auth flow. #168 is another candidate-only UUID override. #161 (TS-ESLint v7) and #162 (v8) are alternatives, not both to merge; #162's previously inspected audit still had 23 records. #163–#166 are diagnostic candidate PRs, not production dependency changes.
- No production npm manifest/lockfile promotion is accepted by this update.

### Active dependency decision task

1. Obtain a reviewer who did not author the candidate changes; no independent review is present yet.
2. Recheck every root/tool lockfile entry and remaining `overrides` rule. Root inert `glob`/`minimatch` selectors were removed on #171; the tool-level `minimatch@11.0.9` override remains outside VSCE's declared `^10.2.6` range.
3. Add and run direct VSIX archive fixtures for `.vscodeignore` positive/negative patterns, dotfiles, negation and path separators; run relevant upstream VSCE tests. The current #171 remediation adds a Node >=22 packaging guard and README policy, but updated-head CI is pending.
4. Run Azure provider regression flows for token acquisition success/failure, refresh, tenant/client configuration, error mapping and cancellation. PR #169's failed engine-gate run is not auth-flow evidence.
5. Package and install the resulting VSIX in a clean VS Code test host; produce SBOM/license evidence.
6. If independent review accepts the final exact graph, move only that graph into production manifest/lockfiles in a dedicated promotion PR; run and inspect a fresh full audit on the exact main candidate head. Otherwise retain a semver-compatible/isolated toolchain and do not promote cross-major overrides.

## Priority order for finishing existing TODOs

Keep scope bounded to existing TODOs and security fixes. New provider families, generalized autonomous workflows, major UI redesigns, remote execution and unrelated product features are next-version work unless required to fix a current acceptance/security defect.

| Order | Remaining work | PR / issue scope | Exit criteria | Estimate |
|---:|---|---|---|---:|
| 0 | Finalize canonical tracker and governance | #148, #167, main branch rules | Rebase documentation-only tracker/README diff onto current main; make tracker path canonical from README; enforce PR reviews and CI on main; exact-head docs validation; merge tracker change after independent review | 1–2 days |
| 1 | Finish dependency/package hygiene | #155–#171 | Independent review of PR #171 exact manifests/lockfiles/overrides; Node 22 packaging policy; Azure auth regression; clean install/compile/test/lint/package on supported Node matrix; zero-findings fresh audit; SBOM/license report; promote one accepted graph only | 2–5 days |
| 2 | Complete native filesystem acceptance | #33–#78, #100–#121, #74 | Resolve or explicitly constrain macOS firmlink entry behavior; close Windows API-contract uncertainty or maintain a narrower support statement; document exact Linux/Windows/macOS matrix; race/mount/reparse/failure tests; independent native API review | 4–8 days |
| 3 | Integrate Rust authority and read-only workspace flow | #91–#99, #128–#140 | Reconcile registration factory, versioned protocol, session, TS client and native snapshot adapters into one dependency-ordered stack; launch/IPC trust verification; registration/capture/revoke; prove all reads/disclosure go through Rust; no TS direct FS/process bypass; exact cross-platform integration CI | 4–7 days |
| 4 | Complete authenticated approval | #15–#21, #79–#90, #149–#151, issue #82 | OS-backed presence/verification on declared platforms; nonce + relying-party/app identity + exact action digest; Rust verification; enrollment/recovery/revocation; anti-replay/expiry/restart; fail-closed headless behavior; independent review | 4–8 days |
| 5 | Controlled writes and patch application | #22–#25 and authority dependencies | Handle-relative writes, strict bounded patch parsing, fresh target identity/digest, atomic replace/rollback/recovery, approval-bound action, audit records, adversarial race/crash tests | 4–7 days |
| 6 | Command execution authority | #20–#24 plus #94–#99 and integration tasks | Rust-enforced executable identity, executable allowlist, argument/env/cwd policy, no unsafe shell interpolation, process tree isolation, deadline/output/cancel bounds, approval and audit; prove no TS bypass | 3–6 days |
| 7 | Python service and bridges — minimum existing scope | Roadmap priorities 6–7 | Inventory existing Python model/RAG functions; define bounded schema and lifecycle; transport/error/timeout/cancellation/backpressure; connect to current TS/Rust route; tests. Defer new provider/UI workflows | 3–6 days |
| 8 | End-to-end product/security validation | #6–#8 and all accepted work | VS Code Extension Host flows across TS/Rust/Python; supported-OS matrix; read/approval/write/command negative+positive cases; provider/RAG/patch flows; install/upgrade/uninstall/rollback; privacy/disclosure tests | 4–8 days |
| 9 | Release readiness and primary code/security review | #140–#154 and release docs | Reproducible builds; verifier for trusted provenance and exact file digest; signing/notarization or documented protected install; SBOM/license/dependency audits; VSIX archive checks; install/upgrade/rollback; independent code review and release sign-off | 3–6 days |
| 10 | Secondary audit and branch/PR cleanup | All open PRs, branches, issues | Independent reviewer audits final main and every open PR/branch. Classify each unique commit; integrate needed code, transfer, supersede or reject with reasons. Close PRs and delete branches only after proving all useful changes are included in main or explicitly deferred/rejected. Verify main is at least as advanced as every retained/reviewed branch; no required work stranded | 3–6 days |

**Planning estimate:** 33–63 focused working days for the remaining existing scope, including the final secondary review/cleanup allowance. This assumes one primary engineer, existing CI runners and no major redesign. Add independent reviewer turnaround, platform hardware/API access, signing credentials and marketplace approval as external elapsed time; calendar completion can be roughly 8–14 weeks with a single engineer, and can extend if review or native-platform proof is delayed. Treat estimates as ranges, not delivery promises.

## Merge strategy — target one authoritative main

"Main ahead of all existing branches" means every required accepted commit is represented in main and every surviving branch has been classified. It does **not** mean force-merging all 169+ branch tips or merging every PR.

1. Protect main first: require exact CI checks, independent reviewer approval, stale review dismissal after new commits, restrict direct push and bypass, and require status checks for any merge.
2. Rebase/recreate PR #148's documentation-only changes onto current main; do not merge its 183-commit branch history blindly.
3. Choose one compatible production dependency path. #171 is the current leading candidate but must be independently reviewed and tested; do not merge all alternative candidate PRs.
4. Merge native filesystem chain in tested dependency order only after independent acceptance. Keep issue #74 open or narrow platform support if authoritative firmlink proof remains unavailable. Keep issue #82 open until authenticated approval is implemented/reviewed.
5. Merge authority components in a reconciled order: native registry/factory -> protocol DTO/session/handlers -> TypeScript client -> snapshot capture -> approval issue/consume; ensure exact tree and integration tests at each merge.
6. Only implement/enable writes after native filesystem acceptance + Rust authority + authenticated approval. Only implement/enable commands after separate command policy and sandbox/identity/audit gates.
7. Merge artifact build/provenance and verifier only after trusted policy, exact-file binding, signing/protected installation and adversarial replacement tests.
8. After each merge, run tests on the new main SHA, inspect resulting diffs, update tracker and ensure no dependent PR targets stale or unrelated bases.
9. At the end, perform the independent secondary audit against main. For each open PR and branch, record: head SHA, base SHA, unique commits, changed files, CI applicability, reviews/threads, merge ancestry, destination commit, action (merge/transfer/close/defer/reject). Only then close superseded/duplicate/rejected PRs and delete branches.
10. Finally fetch every branch tip and compare it to final main. Any branch with required unique work means consolidation is not finished. Do not force-push branches to create a cosmetic ahead count.

## Mandatory quality, security and threat-review gates

### Per-task / per-PR review
- Exact-head CI: Rust tests, TypeScript compile/Jest/lint, contract/schema checks, native C/SDK probes, package boundary and target OS tests as applicable.
- Static analysis, format, type checks, dependency audit and secret scanning; pin actions by full commit SHA; least-privilege workflow permissions; no persisted checkout credentials for untrusted build steps.
- Inspect changes for input validation, path traversal, symlink/reparse/mount races, TOCTOU, identity/content mismatch, bounds/overflow, IPC spoofing, replay, expiry, privilege escalation, logging of secrets, error disclosure, cancellation and cleanup.
- Review unsafe Rust/FFI, ABI layouts, native API contracts, platform/version differences and fail-closed behavior.
- Unit, integration, negative, adversarial and regression tests. For security-critical features require independent review before merge/enablement.

### Final primary and secondary audit
- Independent reviewer must not be an implementation author for the changes being audited.
- Full diff from main, every unique commit, branch ancestry and PR discussions/review threads.
- SAST and dependency vulnerability scan; SBOM and license policy; secret scan; provenance/attestation and binary digest verification.
- Native filesystem and process-boundary threat model; IPC framing/size/authentication, local attacker/same-user malware, workspace hostile-content, package tampering, update/revocation and rollback.
- Review all public README/docs claims against actual runtime capability. Remove any unearned "production-ready", auto-apply, trusted, secure or supported-platform claims.
- Verify CI checks are required at the repository ruleset level, not merely passing opportunistically.

### Security capabilities that remain disabled until accepted
- Workspace writes and patch application.
- Arbitrary command execution.
- Sidecar launch as an enforcement authority in the production user path.
- Human approval grants / execution tokens without a supported OS-backed authenticator and Rust-side verification.
- Broad macOS firmlink support outside the exact tested/accepted scope.

## Small updates vs next-version scope

**Allowed in this delivery:** bug fixes, security hardening, test coverage, type safety, bounded input/output, accessibility/usability corrections, docs, CI reliability, supported-platform compatibility and small changes needed to complete stated acceptance criteria.

**Defer to next version:** new provider families, major conversational UX redesign, generalized autonomous file editing, remote execution, new marketplace integrations, new broad RAG workflows and features that expand permissions or threat surface without being in the current TODO. Put deferred items in a separate "Next version" backlog with no impact on this release's completion estimate.



### Dependency/package review and remediation update — 2026-11-26 (PR #171/#169)

- Re-fetched the canonical tracker, current PR metadata, exact PR diffs, review lists/threads and workflow evidence before acting. PR #171 remains open/draft and has no submitted review. Its previous successful candidate, standard Node matrix and audit runs apply to head `6c10d33d8967428eb1882708d4041e5ee16d824f`, not the updated head.
- First-pass review of #171 identified inert root override selectors `glob@^11`, `glob@^13`, `minimatch@^9`, and `minimatch@^10` because no parent ranges in the root lock graph match them. Posted detailed review comment [#7195744462](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195744462).
- Implemented the safe cleanup on #171: removed those four inert selectors; added `scripts/check-packaging-node.js` and a `npm run package` Node >=22 preflight; added Jest tests accepting Node 22/24 and rejecting Node 16/18/20/21 and invalid versions; documented the Node 22 packaging prerequisite and isolated install commands in README. Commits: `0cb39054f4f2f8bf7fcf2b43408cba284c200726`, `784307892d830859aa183f2616240c98d11989dc`, `e610f08fa38682dc4eb79d6437aacbc92c2f5844`, `87775fad72e0cefed5e05b5acdef6e13670cb66f`, README-only follow-up `481809706ef0b43faa69287c885ef3ce0a23cee7` (removed a duplicated packaging heading), and workflow corrections `7c3025290ff99ff6f4aebca100dbfc641a40ea53`, `582709321be6cba9f260bdb3e881fda8e0f414a3`, `86ae3b68c154025fc0090604e9fd45d64b444865`, `4f03ff93a621e262119f73017fbb458ae2666156`, `8d41767d0122394cee49ad0a8684d2e6ce395e92`, and `3a8fef182785a60929d45d17903926224ea63b52`. Posted update comments [#7195842361](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195842361) and [#7195930076](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195930076). Code/test head `87775fad72e0cefed5e05b5acdef6e13670cb66f` was exercised by TypeScript CI [#45846037026](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846037026) (success), npm audit [#45846036964](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846036964) (success), and lockfile reconciliation [#45846037105](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846037105) (success). The isolated VSCE candidate [#45846037021](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846037021) was cancelled after Node 20 application validation succeeded; Node 22 application validation was cancelled and VSCE lock validation, packaging, and candidate audits were skipped. The later README-only cleanup commit `481809706ef0b43faa69287c885ef3ce0a23cee7` removed a duplicated packaging heading; no new exact-head candidate run was observed for latest head `481809706ef0b43faa69287c885ef3ce0a23cee7`. Treat Node 20 app tests as partial evidence on the earlier code/test head only. Rerun of the cancelled candidate job was requested and is now queued on code/test head `87775fad72e0cefed5e05b5acdef6e13670cb66f` (run [#45846037021](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846037021)); it must complete before claiming Node 22 app tests, candidate packaging, or candidate audit passed.
- The active tool-level `minimatch@11.0.9` override remains a major-version substitution against VSCE's declared `^10.2.6`. Focused archive-content tests for positive/negative `.vscodeignore` patterns, dotfiles, negation and path separators, plus upstream VSCE tests, are still open. Full Azure provider token-flow regression and independent dependency/API review are also open. #171 remains draft; no production dependency promotion.
- Reviewed next Azure candidate PR #169 at exact head `3e002b0d49383fd2515cc2389d4981753f8a1b4f`. Its exact-head run [#45806364322](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45806364322) failed in the candidate graph gate: `@azure/identity@4.14.1` and `@azure/core-process@1.0.0` require Node >=22, so the proposed Node 20-compatible path is invalid. Subsequent Node 20/22 app tests, packaging and fresh audit were skipped. Posted review comment [#7195817936](https://github.com/Veeresh-11/Loco-Agent/pull/169#issuecomment-7195817936). Keep #169 draft/unmerged; it is not evidence of a working Node 20 Azure path or full Azure auth behavior.
- No PRs merged/closed, no branches deleted, no production manifests/lockfiles promoted, and no privileged capabilities enabled.

### Exact-head CI follow-up — 2026-11-26 (Node 22 packaging guard integration)

- Latest PR #171 branch head: `3a8fef182785a60929d45d17903926224ea63b52`. The branch removes the four inert root glob/minimatch override selectors, adds a Node >=22 packaging guard and README guidance, adds Jest coverage for the runtime guard, and aligns diagnostic workflows so Node 20 runs compile/test/lint while Node 22 performs VSIX packaging. The UUID-removal workflow's Node 20/22 matrix passed after packaging was moved to the Node 22 leg.
- Exact-head TypeScript CI [#45846663225](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663225) passed Node 20 and Node 22. npm audit [#45846663504](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663504) passed; its job log reports **0 vulnerabilities**. Lockfile reconciliation [#45846663182](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663182) passed. Azure/MSAL candidate applicability [#45846663193](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663193) passed on Node 20/22 by explicitly skipping the root-only candidate steps because Azure Identity is absent from the root graph (packaging dependencies are isolated under `tools/vsce`).
- Semver-safe candidate [#45846663239](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663239) and TypeScript-ESLint v8 candidate [#45846663222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663222) each passed Node 20 install/compile/Jest/lint and were running the Node 22 compile/test/lint/package step at the latest poll. Isolated VSCE candidate [#45846663616](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663616) passed Node 20 application validation and was running Node 22 application validation; lockfile isolation, VSIX packaging and separate audit steps had not yet run. These three jobs are not yet green/complete.
- The earlier exact-head run was cancelled by later branch updates before Node 22/package/audit completion; the rerun also became superseded. The current runs above correspond to the latest branch head. Do not use the previous run's cancellation as a code failure, but do not claim packaging success until the current isolated VSCE candidate finishes.
- Remaining acceptance gates: actual VSIX archive fixtures for VSCE's minimatch 11 override (positive/negative `.vscodeignore`, dotfiles, negation and path separators); relevant upstream VSCE tests; full Azure provider token acquisition/refresh/error/cancellation regression; independent dependency/API reviewer; explicit Node 22 packaging policy acceptance; SBOM/license review. PR #171 remains draft/open. PR #169 remains draft/unmerged after its Node >=22 engine incompatibility finding. No production dependency promotion, PR merge/closure, branch deletion or privileged capability activation.
- Review discussion: PR #171 comments [#7195744462](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195744462), [#7195842361](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195842361), [#7195930076](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195930076); PR #169 finding [#7195817936](https://github.com/Veeresh-11/Loco-Agent/pull/169#issuecomment-7195817936).

### Dependency candidate artifact and minimatch regression fixture — 2026-11-26

- Exact candidate run [#45846663616](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663616) on PR #171 code head `3a8fef182785a60929d45d17903926224ea63b52` passed Node 20 and Node 22 application validation, VSCE 4.1.0 engine/dependency checks, VSIX packaging, separate audit generation and lockfile artifact verification. Artifact [#15130663152](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663616/artifacts/15130663152) was downloaded and inspected: root lockfile has 515 package entries and **0 vulnerabilities**; isolated tool lockfile has 137 entries and **0 vulnerabilities**. Root graph has no VSCE/Azure/MSAL; tool graph contains VSCE 4.1.0 (Node >=22), Azure Identity 4.14.1 (Node >=22), MSAL 7.2.3 and minimatch 11.0.9. Both audit JSON metadata objects report total 0. The lockfile write-back job verified both reports and confirmed the validated lockfiles already match the PR branch; no new lockfile commit was needed.
- Standard PR workflows on the same head passed: TypeScript CI [#45846663225](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663225) on Node 20/22; npm audit [#45846663504](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663504) (log: 0 vulnerabilities); lockfile reconciliation [#45846663182](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663182); UUID-removal candidate [#45846663392](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663392); Azure/MSAL root candidate applicability [#45846663193](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663193); semver-safe candidate [#45846663239](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663239); TypeScript-ESLint v8 candidate [#45846663222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663222). The latter two passed Node 20 and Node 22 including package execution after workflow changes.
- Added `tools/vsce/test-ignore-patterns.js` and a step in `.github/workflows/isolate-vsce-node22-toolchain.yml` to package a temporary VSIX fixture and assert include/exclude results for ordinary files, nested ignore patterns, dotfiles, negation and nested path separators. Commits: `a3aff0d38e8653c950a0f599bcf4aa458e81344e` and `8ea83039601efe649fd9ab69c5a6204652a0cbfc`. Posted PR comment [#7195995804](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195995804). Latest PR #171 head is now `8ea83039601efe649fd9ab69c5a6204652a0cbfc`; the newly added fixture has **not yet** run on this head, so its outcome is pending.
- Acceptance remains incomplete: direct fixture result and upstream VSCE tests, Azure provider token acquisition/refresh/error/cancellation regression, independent dependency/API reviewer, explicit Node 22 packaging policy acceptance, SBOM/license review. Tool-level minimatch 11.0.9 is still outside VSCE's declared `^10.2.6` range; no production promotion. PR #171 remains draft/open. No merges, closures, branch deletions or privileged capability activation.

### Latest-head fixture validation status — 2026-11-26

- PR #171 latest head is `8ea83039601efe649fd9ab69c5a6204652a0cbfc`. Current-head TypeScript CI [#45847106063](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847106063) passed Node 20 and Node 22; npm audit [#45847106118](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847106118) passed; lockfile reconciliation [#45847105909](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105909) passed; Azure/MSAL applicability [#45847105941](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105941) passed with expected root-graph steps skipped; UUID-removal candidate [#45847106073](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847106073) passed Node 20/22.
- The new exact-head isolated VSCE candidate [#45847105958](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105958) is in progress. Node 20 application validation passed; Node 22 application validation is running. Isolated tool lock checks, VSIX packaging, the new minimatch ignore-pattern fixture, and separate root/tool audits have not yet completed. Semver-safe and TypeScript-ESLint v8 candidate workflows are also still running.
- The previous completed candidate artifact [#15130663152](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45846663616/artifacts/15130663152) proves the two lock graphs had zero audit findings and the tool graph versions noted above, but it predates the newly added fixture script/step. Do not use it as evidence that the new fixture passed.
- The new archive fixture checks include/exclude patterns, dotfiles, negation and nested path patterns using the actual VSCE package command and inspects the resulting VSIX members. Its exact-head outcome is pending. Keep PR #171 draft until the current run and independent review gates complete.

### PR #171 minimatch archive fixture passed — 2026-11-26

- Latest PR #171 head `8ea83039601efe649fd9ab69c5a6204652a0cbfc` passed exact-head isolated VSCE candidate run [#45847105958](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105958). All steps succeeded: Node 20/22 application checks, isolated VSCE tool lock/engine checks, VSIX packaging on Node 22, the newly added minimatch archive fixture, separate audit generation and artifact upload.
- The fixture output explicitly reported `result: passed`, included `extension/keep.txt`, `extension/docs/keep.md`, `extension/src/sub/keep.txt`, and excluded `extension/ignored.txt`, `extension/deep/nested-ignore.txt`, `extension/.secret/token.txt`, `extension/docs/drop.md`, and `extension/src/sub/skip.txt`. This exercises ordinary ignore matching, recursive paths, dotfile matching, negation and nested path separators against the real VSCE packaging CLI and inspects actual VSIX archive members.
- Exact-head artifact [#15132172956](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105958/artifacts/15132172956) downloaded and inspected: root lockfile 515 package entries; isolated tool lockfile 137 entries; root and VSCE audit JSON both report 0 critical/high/moderate/low/total vulnerabilities. Tool graph still resolves `@vscode/vsce@4.1.0` (Node >=22), `@azure/identity@4.14.1` (Node >=22), `@azure/msal-node@7.2.3`, and `minimatch@11.0.9`; the VSCE manifest's declared minimatch range remains `^10.2.6`. VSIX output was 4,877 files / 16.74 MB; VSCE emitted its standard bundling/performance warning, not a packaging failure.
- Current-head standard TypeScript CI [#45847106063](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847106063) passed Node 20/22; npm audit [#45847106118](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847106118) passed; lockfile reconciliation [#45847105909](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105909) passed; Azure/MSAL applicability [#45847105941](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105941) and UUID-removal candidate [#45847106073](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847106073) passed; semver-safe [#45847105920](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105920) and TypeScript-ESLint v8 [#45847105854](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105854) candidate workflows passed as well.
- PR #171 remains open/draft. No independent review is recorded. The archive fixture materially reduces the compatibility uncertainty but does not prove vendor support or replace the upstream VSCE test suite. Remaining gates: independent dependency/API reviewer; full Azure provider token acquisition/refresh/error/cancellation regression; upstream VSCE tests; explicit Node 22 packaging policy decision; SBOM/license review. No production dependency promotion, merge, PR closure, branch deletion or privileged capability activation.
- PR discussion update: [#7195995804](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7195995804).

### Packaging boundary and protocol v2.1 follow-up reviews — 2026-11-26

- **PR #154 package-boundary finding remediation:** First-pass review comment [#6076111389](https://github.com/Veeresh-11/Loco-Agent/pull/154#issuecomment-6076111389) identified overbroad recursive `.vscodeignore` globs (`**/src/**`, `**/core/**`) that could remove same-named paths from runtime dependencies, and no assertion that the declared `uuid` dependency is actually present/resolvable in the VSIX. On branch `ci/vsix-package-boundary`, removed the two recursive globs while retaining root-owned `src/**` and `core/**`; narrowed archive negative assertions to repository-owned paths; added a positive archive check for `extension/node_modules/uuid/package.json`; unpacks the VSIX and resolves/executes UUID v4, validate and version APIs. Commits: `d11cdf1a9b02c0545f25dca17a5a910fd993ecb1` and `dcb4993530424ee4c828cde7fd6bcf49eaa59643`. Follow-up review comment [#7196216500](https://github.com/Veeresh-11/Loco-Agent/pull/154#issuecomment-7196216500). Exact-head native/package run [#45848679359](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45848679359) remains queued in the latest run metadata. Last detailed job poll showed immutable-action validation plus Linux, Windows and macOS arm64 native build/stage/upload jobs passed; macOS Intel x86_64 was still building. VSIX packaging and the new dependency assertions remain unverified; no pass claimed. PR #154 remains draft/open. The separate dependency audit, trusted-main attestation, signing and independent review remain gates.
- **Next code review — PR #151 protocol v2.1 integration:** Reviewed exact head `47665a5824cd94d7b06c47f7087db12b22f4f140`, all seven changed files, v2.1 dispatcher/DTOs/handler, approval store and registry interactions, sidecar integration tests and TypeScript client. Found two protocol correctness defects: (1) v2.1 handler reused shared `send_error()` which hard-coded protocol version 2.0, causing the TypeScript client to reject valid v2.1 error replies as malformed envelopes and terminate the sidecar; (2) TypeScript `shutdown()` sent the fixed 2.0 version even for a negotiated 2.1 session, so graceful shutdown was rejected and fallback termination masked the defect. Corrected on PR #151 branch `impl/authority-approval-protocol-v21`: dedicated `send_error_v21()`, switched v2.1 error paths, added Rust integration assertions for error envelope version; shutdown now uses `this.protocolVersion` and a TypeScript regression test asserts the 2.1 shutdown envelope. Commits: `2e71b4cc4e9aab0fc075d815f54a8cbf1b40e38b`, `9887710d8b5593f9ca956f57791c08439be385ba`, `8d8a3a0655f66027374ef9610fc7903b76c9519b`, `700db55d1177de51f274feed790d00cc89e79502`, `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`. Review comment [#7196258385](https://github.com/Veeresh-11/Loco-Agent/pull/151#issuecomment-7196258385). Latest exact-head workflow poll: TypeScript CI [#45849013451](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45849013451) completed successfully; Contract Validation [#45849013673](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45849013673) and Rust Core Tests [#45849013440](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45849013440) remain pending. The TypeScript fix and regression test passed the Node 20/22 CI workflow, but full Rust/contract validation remains pending; no overall PR validation pass is claimed. PR #151 remains draft; independent security review still required.
- **Safety boundary:** PR #151's binding verification result is explicitly not human approval, authorization or execution permission. Sidecar production activation, workspace writes, patch application, command execution and execution tokens remain disabled. No PRs merged/closed and no production branch modified.

## Validation and next code-review follow-up — 2026-11-27

### Exact-head CI reconciliation

- **PR #151 protocol v2.1** — head `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`: TypeScript CI [#45849013451](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45849013451) passed on Node 20/22; Rust Core Tests [#45849013440](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45849013440) passed all nine configured Linux/Windows/macOS jobs; Contract Validation [#45849013673](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45849013673) passed. All three workflows are now green. PR description updated. This is component CI, not independent security acceptance; binding verification remains distinct from human approval.
- **PR #154 VSIX package boundary** — head `dcb4993530424ee4c828cde7fd6bcf49eaa59643`: Authority Native Artifact Builds [#45848679359](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45848679359) completed successfully. Immutable-action validation, all four native target builds/stage/uploads, VSIX packaging and archive assertions passed. The trusted-main attestation job was skipped on the PR event by design; this is not trusted-main provenance evidence. PR description updated. Independent review, dependency triage, trusted-main attestation and signing remain open.

### Next dependency/toolchain code review — PR #171

- Reviewed exact PR head `8ea83039601efe649fd9ab69c5a6204652a0cbfc`, changed files, full diff, isolated VSCE manifest/lockfile, Node packaging guard/tests, README policy, minimatch archive fixture, and PR review/comments. No submitted review approvals were present.
- **Blocking security finding:** `.github/workflows/isolate-vsce-node22-toolchain.yml` runs a `commit-validated-lockfiles` job on `pull_request` with `contents:write` and `actions:write`. The workflow itself is supplied by the PR branch; checking that the head repository equals the base repository does not authenticate the contributor or workflow. A PR can modify the workflow and use the explicitly injected `github.token` to exfiltrate credentials or push/dispatch workflows. `persist-credentials: false` on checkout does not mitigate this explicit token injection. The required remediation is to keep PR candidate validation read-only and move write-back/dispatch to a separately controlled workflow defined on a protected trusted ref, with independently validated inputs.
- Posted an inline security review comment on workflow line 137 and a PR review comment; GitHub rejected `REQUEST_CHANGES` because the connected account authored the PR, so the finding was submitted as a `COMMENT` review rather than misrepresented as an independent reviewer decision. PR #171 description now records the blocker. Keep draft/open; do not merge or promote.
- Existing candidate evidence remains useful but limited: exact-head isolated candidate run [#45847105958](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45847105958) passed Node 20/22 application checks, VSCE 4.1.0 Node 22 packaging, minimatch archive fixture and separate zero-finding root/tool audit artifacts. The tool-level `minimatch@11.0.9` remains outside VSCE's declared `^10.2.6` range; archive behavior tests do not establish full upstream/vendor API compatibility. Upstream VSCE tests, Azure provider token-flow regressions, independent dependency/API review, Node 22 policy acceptance and SBOM/license review remain open.
- The review is self-review only. It does not satisfy the required independent reviewer gate. No production dependency promotion, merge/closure, branch deletion or privileged capability activation.

### PR #171 privilege-boundary remediation — 2026-11-27

- Executed the corrective change on `security/isolate-vsce-node22-toolchain`: commit `a57073ec581cd15ff022c63429f7c760fe1ef709` removes the complete PR-triggered `commit-validated-lockfiles` job, including write permissions, explicit token injection, branch push and workflow dispatch.
- Re-fetched the workflow at the new head (blob `a1adb91334486e4bd3864e95864c8e5c1d9f6e9e`) and verified only top-level/job-level `contents: read` permissions remain; no `actions: write`, `GH_TOKEN`, `github.token`, push or dispatch references remain.
- Candidate validation and artifact upload remain available, but lockfiles are no longer auto-written to the PR branch. The security finding is considered remediated in source, pending exact-head workflow execution and verification.
- Added PR comment [#7210266920](https://github.com/Veeresh-11/Loco-Agent/pull/171#issuecomment-7210266920) and updated PR description. The earlier review finding is documented in the review thread. The connected account authored this PR, so GitHub rejected a `REQUEST_CHANGES` submission; the review was submitted as a `COMMENT`, not an independent approval.
- Commit workflow lookup returned no PR-triggered run yet for `a57073ec581cd15ff022c63429f7c760fe1ef709`; do not claim exact-head validation. PR #171 remains draft/open and cannot be merged/promoted until the updated workflow is validated and the independent dependency/API, upstream VSCE, Azure provider-flow, Node 22 policy and SBOM/license gates are completed.

### PR #171 remediation exact-head validation — 2026-11-27

- Security-remediation commit `a57073ec581cd15ff022c63429f7c760fe1ef709` passed exact-head isolated VSCE candidate run [#45943142803](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142803). Node 20/22 application checks, VSCE 4.1.0 engine/dependency assertions, Node 22 VSIX packaging, the minimatch archive fixture, separate root/tool audits and artifact upload all passed.
- The run's audit log reports root graph: 0 critical/high/moderate/low/total findings; VSCE tool graph: 0 critical/high/moderate/low/total findings; both audit exit codes 0. Artifact [#15172504855](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142803/artifacts/15172504855), uploaded ZIP SHA-256 `6d1a555e9f821a200018f6596916d3296640d521c9d9d4d5f8760093c93aecb4`.
- Standard TypeScript CI [#45943142807](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142807) passed Node 20/22; Azure/MSAL applicability [#45943142796](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142796) passed Node 20/22; npm audit [#45943142833](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142833) and lockfile reconciliation [#45943142868](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142868) passed.
- UUID-removal candidate [#45943142799](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142799), TypeScript-ESLint v8 candidate [#45943142889](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142889), and semver-safe candidate [#45943142760](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943142760) all passed.
- The source-level privilege remediation is verified: PR workflow has only `contents: read` at workflow/job scope, with no write-back job, explicit token, branch push or workflow dispatch. Exact-head CI now validates the remaining candidate workflow after removal of the write-capable job.
- PR #171 remains draft/open. This does not close the independent dependency/API review, VSCE upstream test, Azure provider token-flow, Node 22 policy, SBOM/license or release gates. The tool-level `minimatch@11.0.9` override remains outside VSCE's declared `^10.2.6` range; archive behavior tests are not full vendor compatibility proof.

## Native filesystem follow-up review — 2026-11-27

### PR #112 Windows handle identity review

- Re-read the current PR #112 branch (`test/macos-15-firmlink-matrix`), Windows x64 adapter, SDK ABI probe, macOS firmlink probes, support matrices, and `docs/security/WINDOWS_NT_FFI_SDK_AUDIT.md`. No independent review submissions were present.
- Found a fail-closed identity gap: `query_file_identity` accepted a successful `GetFileInformationByHandleEx(FileIdInfo)` response with an all-zero `FILE_ID_128`. Windows documents the all-zero value as the sentinel when a filesystem does not support 128-bit IDs. Treating it as a real ID could cause distinct files to collide in snapshot/approval identity strings.
- Fixed in commit `8db3b9cc14b972f0010fa3d9c053ede7dfb082ba`: add `InvalidFileIdentity`, reject the all-zero sentinel before constructing `WindowsFileIdentity`, and add positive/negative helper tests. Updated `docs/security/WINDOWS_NT_FFI_SDK_AUDIT.md` in commit `0a5b0518112035d5f74b747bead29d9128a83971` and `docs/security/NATIVE_FILESYSTEM_API_REVIEW.md` in commit `cc2dfd29cbfa9a4319285528d3a5888387dfe46e`.
- Posted review comment on the Windows identity path and updated PR #112 description/comment: [review thread](https://github.com/Veeresh-11/Loco-Agent/pull/112#pullrequestreview-6083705115), [follow-up comment](https://github.com/Veeresh-11/Loco-Agent/pull/112#issuecomment-7210315316). This is self-review only, not independent security approval.
- Exact-code-head Contract Validation [#45943488541](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943488541) passed. Its first Rust Core Tests run [#45943488537](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943488537) was superseded/cancelled by subsequent PR synchronization. On the latest combined code+documentation head `cc2dfd29cbfa9a4319285528d3a5888387dfe46e`, Contract Validation [#45943563474](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943563474) passed. Rust Core Tests [#45943563516](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943563516) remains in progress: Ubuntu 22.04/24.04/26.04, macOS 15 arm64 and macOS 26 arm64 have passed; Windows Server 2022/2025 and macOS 15 Intel / macOS 26 Intel remain in progress. Do not claim matrix completion until all nine jobs pass.
- Reviewed the macOS probe fallback: the `ENOTCAPABLE` numeric fallback of 107 matches Apple's XNU `bsd/sys/errno.h` (`ENOTCAPABLE 107`); the code also verifies an unflagged parent-open baseline before accepting `EACCES` as the `O_RESOLVE_BENEATH` denial. No change was made to that behavior.
- Existing Windows `OBJ_DONT_REPARSE` contract discrepancy remains unresolved despite SDK header and exact Windows Server 2022/2025 NTFS runtime evidence. Keep the tested support matrix bounded; no universal Windows/macOS/filesystem claims. PR #112 remains draft/open pending authoritative contract resolution or separately documented supported construction, exact-head matrix success and independent native security review.

## Change log — 2026-11-26 final audit refresh

- Reconfirmed canonical tracker branch/file and latest blob SHA.
- Reconciled PR #171 as the leading dependency candidate; recorded exact candidate head, successful candidate run/artifact claims from PR description, zero-findings candidate audit claim, and independent override/API review risks.
- Recorded PR #148's main-vs-tracker divergence and the safe documentation-only rebase/recreate plan.
- Refined task order, acceptance criteria, remaining effort estimate and the required two-stage review: per-task primary review, then independent secondary audit after all existing TODOs finish.
- No PRs merged/closed, no branches deleted, no production dependency promotion and no privileged capabilities enabled during this update.

## Branch inventory and coding-review coverage — 2026-11-27

### Live branch census

- Re-read the canonical tracker from `docs/project-progress-tracker` before work. Current tracker blob at start of this pass: `ca952c327ce7c7a360b3c093972185fca81ab2d9`.
- Enumerated GitHub branches using both pages of the repository branch endpoint: **175 branches total** (100 on page 1, 75 on page 2). This is the complete branch-name/head inventory returned by the API at this time.
- Enumerated open pull requests using both pages of the open-PR endpoint. The repository-wide audit baseline records 164 PRs total (145 open, 19 closed); this pass used the live open-PR listing for branch/PR cross-reference. Branch existence or a PR's existence is not evidence of a code review.
- **All branches reviewed? NO.** The 175-branch census is an inventory, not a 175-branch line-by-line code review. Existing review coverage is selective and focused on active delivery chains (including PRs #112, #151, #154 and #171). The repository's final secondary branch/PR audit (order 10) remains outstanding. Do not mark unreviewed branches as reviewed and do not close/delete branches until each is classified by unique commits, ancestry, PR/review threads, exact-head CI, security findings and disposition.
- Add all branches not individually inspected to the existing **Mandatory security, code-review and release checklist → Per-task / per-PR review** backlog. The review backlog is repository-wide, not limited to branches that currently have open PRs. Review in dependency order; start with the next native filesystem gate below.

### Next native filesystem review — PR #112 Windows `OBJ_DONT_REPARSE`

- Rechecked PR #112 code head `cc2dfd29cbfa9a4319285528d3a5888387dfe46e`, `windows_root_handle.rs`, the Windows SDK/FFI audit, the native filesystem API review, and current PR metadata. Rust Core Tests [#45943563516](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943563516) has completed successfully on all nine jobs (confirmed by the job endpoint): Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel, and macOS 26 arm64/Intel. Contract Validation [#45943563474](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45943563474) passed. The review-document-only follow-up commit `da6b484b908fc56364e43bbfa01aad0b3de85739` is now the PR head; workflow lookup returned: [{"id":45949106692,"status":"in_progress","conclusion":null},{"id":45949106596,"status":"queued","conclusion":null}].
- Source review confirms the adapter still supplies `OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE` to handle-relative `NtCreateFile`, maps `STATUS_REPARSE_POINT_ENCOUNTERED` to a fail-closed error, and independently rejects a returned handle with `FILE_ATTRIBUTE_REPARSE_POINT`. The all-zero `FILE_ID_128` sentinel is now rejected before identity construction (commit `8db3b9cc14b972f0010fa3d9c053ede7dfb082ba`, with documentation update commit `cc2dfd29cbfa9a4319285528d3a5888387dfe46e`).
- The documented contract mismatch remains: the general Microsoft `OBJECT_ATTRIBUTES` page defines `OBJ_DONT_REPARSE`, but the user-mode `NtCreateFile` page's function-specific `Attributes` description remains narrower. SDK header checks and raw runtime probes on Windows Server 2022 build 20348 and Server 2025 build 26100 (x64/NTFS) are bounded empirical evidence, not a version-stable guarantee. No safe code change is justified from the evidence currently available; removing the flag or post-open checks would weaken the security boundary. Keep the implementation fail-closed and the Windows support claim bounded.
- Disposition: **code review performed for this scoped path; contract gate unresolved; independent native security review still required.** No code change in this pass. PR #112 remains draft/open. Next evidence required: authoritative clarification for this exact user-mode call shape or a separately documented supported construction, followed by independent native security review.

### Branch review backlog rule

For every branch not explicitly listed as reviewed in a dated review entry, status remains **not yet reviewed**. The final audit must enumerate each branch by name and head SHA, link its PR(s) where present, inspect unique commits and full changed-file diffs, record review threads and exact-head CI, identify duplicate/stacked/superseded branches, and assign one disposition: integrate, transfer, superseded, rejected, or retain temporarily. A sampled review or green CI must never be reported as all-branch review completion.


- Review document updated on PR #112 branch in commit `da6b484b908fc56364e43bbfa01aad0b3de85739` (`docs/security/NATIVE_FILESYSTEM_API_REVIEW.md`). The new commit records the completed nine-job matrix, the zero-ID rejection and the unresolved `OBJ_DONT_REPARSE` contract gate. This docs-only head's workflow state must be read from the linked PR after CI starts; the previous code head's nine-job result is not silently treated as CI for the new docs commit.

## Next native code review — PR #110 macOS firmlink probe hardening — 2026-11-27

### Prior exact-head validation reconciliation

- PR #112 head `da6b484b908fc56364e43bbfa01aad0b3de85739` now has both exact-head workflows completed successfully: Rust Core Tests [#45949106596](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45949106596) and Contract Validation [#45949106692](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45949106692). Rust Core Tests completed all nine matrix jobs. PR #112 remains draft/open; its Windows `OBJ_DONT_REPARSE` contract uncertainty and independent native security review remain unresolved.

### PR #110 review finding and remediation

- Following the task order's native filesystem work (order 2), reviewed PR #110 (`test/macos-openat-resolve-beneath-firmlink`) next: complete changed-file patch, C probe, macOS adapter regression, workflow invocation, support matrix, and probe interpretation document.
- Found a diagnostic false-attribution gap in `scripts/macos-openat-resolve-beneath-firmlink-probe.c`: each failed flagged `openat` was labeled `blocked` and returned success without first proving that the same mapping could be opened without `O_RESOLVE_BENEATH`. The separate `..` control proves lexical escape rejection, but does not exclude a per-entry permission error, missing target or fixture drift. Such a failure could be mistaken for firmlink-specific policy behavior.
- Fixed in commit `545b566cd856e40637b2bbb2af309386b9c1319b`: every mapping now has an unflagged `openat` baseline; the probe fails if that baseline is unavailable, logs its no-firmlink descriptor path, and then performs the flagged open. Production adapter behavior is unchanged; this is test/diagnostic hardening.
- Updated `docs/security/MACOS_RESOLVE_BENEATH_FIRMLINK_PROBE.md` in commit `a50177ea675db654fd7a2f625d5bd7910bb35665` with the finding, fix and validation caveat. Posted PR #110 review follow-up comment [#7216006797](https://github.com/Veeresh-11/Loco-Agent/pull/110#issuecomment-7216006797). This is primary self-review, not independent approval.
- PR #110 current head is `a50177ea675db654fd7a2f625d5bd7910bb35665` (branch `test/macos-openat-resolve-beneath-firmlink`). Commit-associated workflow listings for the code and documentation commits returned [{"id":45982920256,"name":"Rust Core Tests","status":"in_progress","conclusion":null},{"id":45982920311,"name":"Contract Validation","status":"completed","conclusion":"cancelled"},{"id":45982960193,"name":"Rust Core Tests","status":"pending","conclusion":null},{"id":45982960286,"name":"Contract Validation","status":"in_progress","conclusion":null}]. No exact-head validation result is available yet; do not claim the probe change passed. Require macOS compile/native probe plus all required Rust and contract checks on the final PR head.
- Disposition: scoped code review performed and test-quality defect corrected; exact-head CI pending; PR #110 remains draft/open. Existing observation that `O_RESOLVE_BENEATH` permits tested System/Data firmlinks remains bounded to the prior probe revision and macOS 26.7.2 arm64 until the hardened probe is rerun.

### Branch inventory status reaffirmed

- Live branch census remains **175 branches** (100 + 75 across two API pages). **All branches reviewed: NO.** The census is complete for branch names at the time checked, but the detailed line-by-line review remains selective. Every branch not explicitly reviewed by head SHA in the dated review register is still `not yet reviewed` and remains in the repository-wide secondary audit backlog (priority order 10). No branches or PRs were closed/deleted.


## Native filesystem review continuation — 2026-11-27

### PR #110 exact-head validation completed

- Rechecked PR #110 metadata: still draft/open, head `a50177ea675db654fd7a2f625d5bd7910bb35665`.
- Exact-head Rust Core Tests [#45982960193](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45982960193) completed successfully. All three platform jobs (Ubuntu, Windows, macOS) passed; Linux bind/distinct-filesystem fixtures, Windows NTFS volume-mount fixture, macOS native firmlink inspection and nested APFS fixture ran on their applicable platforms and passed.
- Exact-head Contract Validation [#45982960286](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45982960286) passed schema/examples, TypeScript digest vectors and Rust core tests.
- The earlier PR #112 documentation-only head `da6b484b908fc56364e43bbfa01aad0b3de85739` was also rechecked: Rust Core Tests [#45949106596](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45949106596) and Contract Validation [#45949106692](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45949106692) both completed successfully; the Rust matrix had all nine jobs green. The Windows `OBJ_DONT_REPARSE` contract discrepancy and independent native security review remain unresolved.
- PR #110's per-mapping unflagged-open baseline fix is validated by CI at its final head. This does not expand the empirical macOS support claim beyond the exact runner/build/architecture recorded in the probe documentation, nor does it satisfy independent security acceptance.

### Next dependency-chain code review — PRs #109, #108 and #107

- PR #109 (`docs/macos-firmlink-xnu-security-audit`, head `903f736a9f60b7cfef411b3c3d1a36b136e249e7`) was reviewed against its complete one-file diff and resulting `docs/security/MACOS_FIRMLINK_XNU_AUDIT.md`. The audit consistently separates public XNU/VFS source behavior from private APFS implementation and hosted-runner observations; it explicitly rejects treating the no-firmlink path as an atomic capability, `SF_NOUNLINK`/path strings as authorization, or the name-cache lock as spanning userland preflight-to-open. No source-level contradiction or actionable defect was established in this scoped documentation review. The document correctly retains the general firmlink-confinement decision as unverified and keeps the stack gated on authoritative semantics, bounded support/race model, independent review and exact-head validation.
- PR #108 (`test/macos-nested-firmlink-preflight`, head `db225ce9e29b73d92afd095b7b028d2fa45f29d8`) was reviewed across its Rust integration test, native C probe and security-documentation diff. The test derives fixtures from the OS-provided `/usr/share/firmlinks` map, restricts to nested `/System/Library` sources, checks every discovered mapping, and fails on missing fixtures or a preflight result other than `FirmlinkBoundary`. The C probe independently verifies each mapping's no-firmlink path against its expected Data-volume target and fails on malformed/missing records. No actionable defect was established in this scoped patch review. Native execution evidence remains tied to the hosted macOS runner and exact stack head; no same-volume synthetic-firmlink claim is made.
- PR #107 (`test/macos-bulk-record-parser-hardening-v2`, head `677e9bf2859102df37141d3aca4e734ef51a62d1`) was reviewed across the parser refactor and synthetic regression tests. The parser checks exact record length and bounded size, returned-attribute presence, conditional per-entry error framing, checked/aligned attrreference ranges, name/path non-overlap, terminators, absolute path form and parent/current components; flags remain diagnostic only. Tests cover optional error-field presence, malformed/truncated records, missing attributes, overlaps, invalid references, terminators, relative paths and nonzero entry errors. No actionable defect was established in this scoped diff review. Exact-head CI stated in the PR description is historical evidence for that head and is not substituted for a fresh run on a later stack head.
- These are primary code/documentation reviews, not independent approvals. PRs #107–#110 remain draft/open and stacked; do not merge them independently or infer security acceptance from CI.
- **Next review target:** PR #106 (`test/macos-firmlink-extended-bulk-evidence`), then continue down the dependency chain toward #104, while retaining the unresolved Apple/APFS flag discrepancy and the requirement for independent native security review.

### Branch review coverage reaffirmed

- Live paginated branch census on this pass: 100 branches on page 1 and 75 on page 2 (175 total).
- **All branches reviewed? NO.** This pass reviewed selected native-filesystem PR diffs only. It did not inspect every branch head or every open PR. Every branch not individually reviewed by exact head SHA remains not yet reviewed in the existing repository-wide secondary audit backlog (priority order 10). Branch census is not review coverage. No PRs were merged/closed and no branches were deleted.


## Next native filesystem review — PR #106 extended firmlink evidence probe — 2026-11-27

- Re-read the canonical tracker before work. Continued the order-2 native filesystem chain from PR #106, the next review target after #109/#108/#107.
- Reviewed PR #106's complete three-file diff and full native C probe, evidence note, and workflow path filters. The probe correctly keeps `SF_NOUNLINK`, `sunlnk`, and path differences diagnostic-only and records the flags/path from the same bulk record. The CI path filter now schedules Rust Core Tests for `scripts/macos-*.c` changes on PR and main pushes.
- Found a diagnostic parser-hardening gap: the C probe validated that the no-firmlink path range fit within the record and was NUL-terminated, but did not require the payload to begin after its `attrreference_t`, require an absolute path, or prevent name/path payload overlap. A malformed reference could therefore be rendered as plausible diagnostic evidence.
- Fixed in code commit `fbf79969c4a2ad73eef9fbc371e6602d70534d4e`: enforce name payload placement after the name reference and later fixed fields; enforce path payload placement after its own reference; require an absolute path with exactly one trailing NUL; and reject name/path payload overlap. Production adapter and authorization behavior are unchanged.
- Updated `docs/security/MACOS_FIRMLINK_EVIDENCE.md` in commit `c195e0006d3e2c3ffbb438f1b361e749e18059bc` with the finding, exact checks and validation caveat. Updated PR #106 description and posted self-review comment [#7216174092](https://github.com/Veeresh-11/Loco-Agent/pull/106#issuecomment-7216174092).
- PR #106 remains draft/open at final head `c195e0006d3e2c3ffbb438f1b361e749e18059bc`. Rust Core Tests [#45984098897](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45984098897) is queued at the final documentation head. No Contract Validation run was returned for that final head at this check. Previous Rust run #45344892209 passed the earlier head only and is not evidence for this change. **Status: scoped review/fix complete; exact-head CI pending; independent security review outstanding.**
- The source-level evidence discrepancy remains unresolved: public XNU documentation specifies `SF_FIRMLINK`, while the hosted macOS 26.7.2 arm64 observations recorded `SF_NOUNLINK` values and Data-volume no-firmlink paths. No authorization inference was added. Issue #74 remains open; general firmlink confinement remains unverified and the stack remains draft.
- **Next review target:** PR #104 (`feat/macos-bulk-firmlink-preflight`), inspect the complete adapter diff and tests against the native record evidence and its documented fail-closed boundary. Do not merge the stack before authoritative semantics/support-boundary resolution and independent native security review.

### Branch review coverage reaffirmed

- Live branch inventory rechecked on this pass: 100 branch heads on page 1 and 75 on page 2, 175 total.
- **All branches reviewed? NO.** This pass reviewed the selected PR #106 dependency branch only; it did not individually inspect all 175 branch heads or all open PRs. Every branch not explicitly reviewed by exact head SHA remains not yet reviewed in the existing repository-wide secondary audit / coding-review backlog (priority order 10). Keep the backlog repository-wide, not limited to branches with open PRs. Branch census and green CI do not constitute code review.
- No PRs were merged or closed; no branches were deleted.


### PR #106 CI correction update — 2026-11-27

- Exact-head Rust Core Tests [#45984098897](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45984098897) ran against merge commit `16420ecf02933f13f4e05a0161dc7d1cb2812f14` and failed in the macOS native-probe compile step. The compiler identified out-of-scope `name_start` and `name_ref` references in the new name/path overlap check. Linux and Windows jobs were still running at inspection; the overall run must not be described as passed.
- Corrected the code in `e4fa7d51a0ab56040d7caa3d13fd4afe3820d306`: keep name start/length in record scope, use the retained length for overlap validation, and require the returned no-firmlink path to begin with `/`. Updated `docs/security/MACOS_FIRMLINK_EVIDENCE.md` in `cc7758783760ca5c940fe5d438cae445322a585d`; updated PR #106 body and added a second self-review comment [#7216196685](https://github.com/Veeresh-11/Loco-Agent/pull/106#issuecomment-7216196685).
- Current PR #106 head is `cc7758783760ca5c940fe5d438cae445322a585d`, draft/open. New Rust Core Tests [#45984257580](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45984257580) is pending at this head. No Contract Validation run has been observed at this head. **Current disposition: review finding fixed; CI validation pending; no claim of task validation or completion.** Continue polling exact-head CI and inspect any new failure before proceeding to #104.

## Native filesystem review continuation — PR #106 validation and PR #104 adapter review — 2026-11-27

### PR #106 exact-head validation reconciled

- Rechecked PR #106 metadata: draft/open, final head cc7758783760ca5c940fe5d438cae445322a585d.
- Rust Core Tests [#45984257580](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45984257580) completed successfully at that exact head. The job endpoint confirms Ubuntu, Windows and macOS jobs all passed. The macOS job successfully compiled and executed the extended-attribute probe, native firmlink inspection, nested APFS fixture and sidecar capability omission check.
- Commit-associated workflow lookup returned only Rust Core Tests for this head; no Contract Validation run was found. Do not claim Contract Validation passed for #106. The Rust workflow success validates the changed native probe and platform test workflow, not Apple's documented SF_FIRMLINK discrepancy, general firmlink confinement, or independent security acceptance.
- Updated PR #106's description to record the final exact-head result and the absence of Contract Validation. No code or production authorization behavior changed in this reconciliation.

### Next task — PR #104 bulk firmlink adapter review

- Reviewed PR #104 metadata and its complete two-file patch, the full resulting core/loco-core/src/macos_snapshot_adapter.rs, sidecar capability documentation, and the adapter tests.
- Found a parser-hardening gap in attr_reference_range / bulk_entry_path_no_firmlink: a payload is required to begin after its own attrreference_t, but the parser does not first reserve the complete fixed-field region (including ATTR_CMN_FLAGS and the no-firmlink path reference). It also does not reject overlap between the returned name and path payload ranges. Malformed records can therefore cause bytes belonging to another fixed field/reference or payload to be interpreted as a plausible name/path.
- Existing tests cover negative/out-of-record references, own-reference overlap, length limits, symlink alias behavior and concurrent scans, but do not cover these cross-field and name/path overlap cases.
- Posted scoped review finding and requested remediation/tests in PR #104 comment [#7216947965](https://github.com/Veeresh-11/Loco-Agent/pull/104#issuecomment-7216947965). No code change was made in this pass; the issue is recorded for the PR author to address before the adapter is considered reviewed/validated. Historical Rust Core Tests [#45344512869](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45344512869) and Contract Validation [#45344512880](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45344512880) passed at head 5b78582e99230302ee2936f87c60b5ff7a0d1988, but predate the current review finding and cannot validate a future correction.
- PR #104 remains draft/open. Independent blockers remain: unresolved documented SF_FIRMLINK vs hosted-runner SF_NOUNLINK observation, lack of a valid same-volume nested-firmlink adversarial fixture, authoritative Apple semantics, and independent native security review. Do not merge or promote this adapter as a production confinement guarantee.

### Live branch inventory and review coverage

- Re-enumerated both pages of the GitHub branches endpoint: 100 branches on page 1 and 75 on page 2, 175 branches total.
- All branches reviewed? NO. This pass reviewed the active #106/#104 native-filesystem path, not all 175 branch heads. Every branch not individually reviewed by exact head SHA remains not yet reviewed and stays in the existing repository-wide secondary audit / coding-review backlog (priority order 10). The branch census is complete for this snapshot; it is not a code-review census.
- No PRs were merged or closed; no branches were deleted. Continue the order-2 native filesystem chain after #104's parser finding is addressed, while retaining the all-branches backlog and independent-review gates.


### Firmlink fixture acceptance-contract reconciliation — 2026-11-27

- Rechecked live canonical tracker branch 'docs/project-progress-tracker', native review document and issue #74. PR #104 remains draft/open at parser-integration head 'a52d5b64929c10c3596b45db38ca902ac8f88ecc'; issue #74 remains open.
- Researched Apple's primary sources: WWDC19 session 710 describes firmlinks as one-to-one System-volume to Data-volume traversal points that cannot cross a volume-group boundary and are created by the installer ([Apple session](https://developer.apple.com/videos/play/wwdc2019/710/)); Apple Developer Documentation describes the same System/Data model and maps the API flag to 'SF_FIRMLINK' ([FileFlags.firmlink](https://developer.apple.com/documentation/system/fileflags/firmlink)); Apple's Filesystems lab forum response says end users cannot create firmlinks ([forum thread](https://developer.apple.com/forums/thread/117521)). XNU's 'getattrlistbulk(2)' manual says 'SF_FIRMLINK' is reported for firmlink directory entries; XNU 'stat.h' defines 'SF_NOUNLINK' and 'SF_FIRMLINK' as distinct values.
- **Acceptance decision:** remove the requirement for a same-volume nested-firmlink fixture; it does not match Apple's documented supported firmlink topology and is not an end-user-creatable test fixture. Do not claim same-volume firmlinks are universally impossible. Replace it with deterministic denial tests over actual OS-provided nested System/Data firmlink mappings, including deep descendants, asserting denial before target open/content acquisition. Keep nested mount-boundary tests separate and do not describe them as same-volume firmlinks. This changes the test criterion, not the security requirement.
- Refreshed review of 'test/macos-nested-firmlink-preflight': compare against current PR #104 is 25 ahead / 1 behind, merge base '5b78582e99230302ee2936f87c60b5ff7a0d1988'. Branch still has a 256-byte parser cap/no 4-byte alignment checks; C probe lacks explicit attrreference alignment and embedded-NUL name rejection. Nested mapping assertions are candidates for selective transfer only; adapter docs also need implementation/API wording reconciliation. No branch code changed; do not merge as-is.
- Native filesystem workstream remains **Partially complete / blocked** by issue #74's unresolved 'SF_NOUNLINK' vs documented 'SF_FIRMLINK' observation, independent native review, and remaining supported-signal evidence. PR #104 parser integration exact-head Rust Core Tests #46001917390 (Ubuntu/Windows/macOS) and Contract Validation #46001917511 passed; this does not clear issue #74.
- Next task: selectively port the nested System/Data mapping assertions onto current #104 head using its hardened parser, then validate exact-head macOS CI and inspect native logs. Keep PRs draft/open; no merge, close or branch deletion. **All branches reviewed: NO.**


### Nested System/Data mapping regression implementation and next probe review — 2026-11-27

- Executed the next code task by creating draft PR #173: [test(macos): reject nested System/Data firmlink mappings](https://github.com/Veeresh-11/Loco-Agent/pull/173). Branch `test/macos-nested-system-data-mappings` is stacked directly on PR #104's parser-integrated branch `feat/macos-bulk-firmlink-preflight` at base `a52d5b64929c10c3596b45db38ca902ac8f88ecc`.
- PR #173 adds one macOS-only Rust test (+36 lines, no production changes). It reads `/usr/share/firmlinks`, selects nested `/System/Library/` mappings, opens only each mapping's parent, checks the production hardened bulk parser's no-firmlink path against `/System/Volumes/Data/<target>`, and asserts preflight returns `FirmlinkBoundary` before opening the mapped target or reading content. It requires at least one matching mapping to avoid a vacuous pass. It does not import the stale 256-byte nested-branch parser or its C parser.
- PR #173 head: `33e60738d7f2745fd57b0777f27019e5c34a487f`. Exact-head Contract Validation run #46003028674 and Rust Core Tests run #46003028684 have started; both were still in progress at this update. Do not mark validation green until both finish and the macOS job actually runs the nested mapping test. PR remains draft/open.
- Continued coding review into PR #104's active native C diagnostic probe `scripts/macos-firmlink-record-probe.c`. Findings: its name attrreference parser lacks 4-byte alignment checks; it accepts embedded NULs before the final terminator; its buffer bound is expressed as `NAME_MAX * 3 + 1` (766 bytes when Darwin `NAME_MAX` is 255), rather than a named shared limit; and it does not require the complete requested attribute set before interpreting fields. Probe is diagnostic-only, so these are probe robustness findings, not production parser vulnerabilities or firmlink authorization evidence. No C code changed in this pass.
- Next task: harden the C diagnostic parser to match record bounds, 766-byte limit, 4-byte alignment, exact NUL and returned-attribute checks, and add malformed-record fixtures where practical. Keep it diagnostic-only. Issue #74 remains open; no production authorization behavior changed. **All branches reviewed: NO.**


### PR #173 first CI failure, correction and rerun — 2026-11-27

- First exact-head Rust Core Tests #46003028684 failed only on macOS compilation: the new test passed `&OsStr` to `preflight_entry_path(&str)` (E0308). Ubuntu and Windows jobs passed; Contract Validation #46003028674 passed.
- Corrected the test with checked UTF-8 conversion for the mapping entry name in commit `262194542fba081285a1b2ffbdde209c14d2fd65`. This is test-only; no production code changed.
- Fresh exact-head Contract Validation #46003225480 and Rust Core Tests #46003225466 are now running on the corrected head. Validation remains pending; PR #173 stays draft/open until the macOS job exercises the nested mapping assertions.
- Precision correction: the C probe's `NAME_MAX * 3 + 1` buffer is 766 bytes when Darwin `NAME_MAX` is 255, matching the Rust parser's effective limit. This is not an undersized-buffer defect; the review now recommends making the assumption explicit rather than treating it as a demonstrated gap. Alignment and embedded-NUL checks remain valid findings.


## Latest execution update — 2026-11-30 — PR #104 adapter review continuation

### Tracker reconciliation and next review target

- Re-read the canonical tracker on branch `docs/project-progress-tracker` and reconciled the native-filesystem review sequence with the latest main-branch diagnostic-probe review.
- The tracker’s next native adapter review target was PR #104, following the PR #106 probe review. Re-reviewed PR #104's complete current adapter implementation at head `a52d5b64929c10c3596b45db38ca902ac8f88ecc`, including `attr_reference_range`, `parse_bulk_entry_record`, `bulk_entry_path_no_firmlink`, `preflight_entry_path`, the scan bounds, and synthetic malformed-record tests.
- The prior tracker finding is fixed in this head: the name payload must begin after the name-reference structure plus the flags and path-reference fixed fields, and must end before the path payload. The parser also checks 4-byte alignment, declared record size, required returned attributes, optional per-entry error framing/nonzero errors, payload bounds, exact NUL termination, absolute path form, and a 16,384-entry scan cap.
- The scan opens a fresh directory file description per request, avoiding shared `getattrlistbulk` offsets. The adapter compares the kernel-returned entry path with the retained parent descriptor path plus the requested child name before continuing to the open/read path.
- Existing Rust synthetic fixtures cover valid/max-name records, optional error-field omission, truncated/oversized records, fixed-field and payload overlap, malformed references, terminators, relative paths, nonzero per-entry errors, missing returned attributes, and concurrent scans.
- **Review result:** no new actionable parser defect established in this scoped re-review. This is implementation-author review, not independent security approval. The earlier fixed-field/name-path overlap finding is resolved at the reviewed head.
- Posted the scoped re-review disposition on [PR #104](https://github.com/Veeresh-11/Loco-Agent/pull/104) and created [`docs/security/MACOS_BULK_ADAPTER_REVIEW.md`](https://github.com/Veeresh-11/Loco-Agent/blob/main/docs/security/MACOS_BULK_ADAPTER_REVIEW.md) on main with scope, checks, prior-finding reconciliation, fixture coverage, residual risks, and disposition.
- The PR #104 Rust synthetic fixtures do not exercise the separate C diagnostic parser. The C parser's deterministic malformed-record coverage remains an independent follow-up.

### Next task — C diagnostic parser synthetic fixtures

- **Next implementation task:** add deterministic synthetic record fixtures for `scripts/macos-firmlink-record-probe.c`, covering malformed/truncated records, missing requested attributes, unaligned references/payloads, invalid offsets/lengths, fixed-field/payload overlap, embedded NULs, and optional/nonzero per-entry errors.
- Prefer a testable parser boundary returning structured errors over process termination from parser internals. Keep the diagnostic executable's behavior fail-closed and keep the C probe separate from production authorization.
- Validate the fixture suite on macOS CI with warnings-as-errors; retain the real-host probe execution as a separate integration/evidence step. Do not infer that a synthetic parser pass resolves Apple's `SF_FIRMLINK` versus hosted `SF_NOUNLINK` discrepancy.
- Estimate: **1–2 focused working days**, excluding independent review.
- Issue #74 remains open; independent native security review remains outstanding. Keep PRs draft/open and do not merge or delete branches as part of this scoped review.

### Branch and PR disposition

- Live branch inventory last fully paginated in the preceding pass: **178 branches**. This is a census, not review coverage; all branches reviewed remains **NO**.
- PR #104 remains open/draft. PR #175 remains open/draft with exact-head Rust Core Tests green; no independent review has been submitted.
- No PRs were merged or closed and no branches were deleted. No production authorization behavior or privileged capability was enabled.

**Execution result:** the ordered PR #104 adapter review was completed and recorded. The next task is the synthetic C diagnostic parser fixture suite. The tracker remains on its PR #148 documentation branch; it is not yet integrated into main.


## Implementation submission update — 2026-11-30 — synthetic C diagnostic parser fixtures

- Executed the next queued task by submitting draft [PR #176](https://github.com/Veeresh-11/Loco-Agent/pull/176), stacked on PR #175's exact head `53d9285c7b1410431c095b786f9e1434473ef6c9`.
- Added `scripts/macos-firmlink-record-probe-tests.c`, a synthetic byte-buffer harness that includes the actual C diagnostic parser and executes it in child processes to verify expected success/fail-closed exit codes.
- Fixtures cover valid records with and without optional `ATTR_CMN_ERROR`; truncated and declared-length mismatch records; missing requested attributes; nonzero per-entry errors; unaligned name/path payloads; negative and oversized references; name overlap with later fixed fields; name/path payload overlap; embedded NULs; relative paths; and unterminated names/paths.
- Updated `.github/workflows/rust-core-tests.yml` to compile the harness with `clang -Wall -Wextra -Werror` and run it on macOS before the existing real-host probe.
- Exact PR #176 head: `0db2f9997ea1741e25cc22c6c5b99911cf9f5600`. Workflow lookup returned no run at the last poll; exact-head macOS compile and fixture execution are **pending**. Do not mark CI green until the workflow run and macOS step logs confirm it.
- This is diagnostic/test-only; no production adapter or authorization behavior changed. Issue #74 and the documented `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy remain unresolved.
- Updated `docs/security/MACOS_DIAGNOSTIC_BULK_PROBE_REVIEW.md` on main to record the submitted fixture PR and pending validation.
- Next task: poll exact-head CI for #176, fix any compiler/test issue, and inspect the fixture cases for false positives. Estimate remaining for this task: **0.5–1 focused working day**, contingent on macOS CI; independent review is additional.
- PR #176 remains draft/open. No PRs were merged or closed and no branches were deleted. All branches reviewed remains **NO**; issue #74 and independent native security review remain blockers.

**Execution result:** the synthetic C fixture harness and macOS workflow integration were submitted in #176. Validation is pending; no completion or security-acceptance claim is made.


### PR #176 initial CI observation — 2026-11-30

- Exact-head Rust Core Tests run [#46463334752](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463334752) started for `0db2f9997ea1741e25cc22c6c5b99911cf9f5600`.
- Ubuntu completed successfully, including the real bind-mount and distinct-filesystem checks.
- The macOS “Inspect native macOS firmlink metadata” step completed successfully. This step compiles and executes both the real-host diagnostic probe and the new synthetic C fixture harness with `clang -Wall -Wextra -Werror`; therefore the harness compile and fixture process returned success on the macOS runner.
- macOS and Windows Cargo/core test jobs were still in progress at the last poll. The full matrix is **not yet green**; no Contract Validation result has been confirmed for this head.
- PR #176 description and the review record were updated to distinguish the successful harness step from the still-pending full matrix.


### PR #176 fixture review correction — 2026-11-30

- The initial head `0db2f9997ea1741e25cc22c6c5b99911cf9f5600` completed Rust Core Tests run [#46463334752](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463334752) successfully on Ubuntu, macOS, and Windows. macOS native probe/synthetic fixture compilation and execution, core tests, sandbox capability check, nested APFS boundary test, and fixture cleanup all passed.
- A source review of the harness found the original negative-offset test only generated a positive but unaligned computed address. Corrected the fixture to force a genuinely negative computed payload offset and added an `INT32_MAX` positive-offset case.
- Corrected head: `8aa16d8ccbeb77c60647c5f6047203536cde6d43`. A fresh exact-head run is pending; the earlier green run is not evidence for the corrected head.
- PR #176 remains draft/open. Keep status **Submitted / exact-head validation pending** until the rerun completes. No Contract Validation result is confirmed.


### PR #176 corrected-head rerun queued — 2026-11-30

- Exact-head Rust Core Tests run [#46463734660](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463734660) is queued for corrected head `8aa16d8ccbeb77c60647c5f6047203536cde6d43`.
- Previous head `0db2f9997ea1741e25cc22c6c5b99911cf9f5600` passed the complete Rust Core Tests matrix, but its negative-offset fixture was corrected afterward; that prior pass does not validate the new head.
- Current status remains **Submitted / exact-head validation pending**. No Contract Validation run is confirmed.


### PR #176 synthetic fixture coding review — 2026-11-30

- Re-read the current tracker and reviewed the complete `scripts/macos-firmlink-record-probe-tests.c` harness and its macOS workflow integration at exact head `8aa16d8ccbeb77c60647c5f6047203536cde6d43`.
- No false-positive expectation or new parser defect was established in the current fixture cases. The corrected negative computed name offset is genuinely below zero; the `INT32_MAX` name offset is out of bounds; fixed-field overlap and name/path payload overlap exercise separate parser rejection paths.
- The valid records with and without optional `ATTR_CMN_ERROR`, missing required attributes, nonzero per-entry error, alignment, payload bounds, exact terminators, embedded NULs, relative path, and overlap cases were checked against the actual `dump_record` implementation.
- Coverage gaps to carry forward (not identified production defects): no negative/extreme path-reference fixture; no fixture truncating the optional error/fixed-field area while keeping the declared record length internally consistent; and the harness calls `dump_record` directly, so it does not exercise the outer multi-record `getattrlistbulk` cursor loop.
- Posted this scoped review on [PR #176](https://github.com/Veeresh-11/Loco-Agent/pull/176) as comment 7285028844. This is implementation-author review, not independent security approval.
- Exact-head Rust Core Tests [#46463734660](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463734660) is still queued for macOS; Ubuntu and Windows have passed. The previous head's green run does not validate this corrected head. No Contract Validation run is confirmed.
- **Status:** implementation submitted; scoped source review complete; exact-head validation pending. Keep PR #176 draft/open. Next: await macOS job, address any failure, then decide whether to add the listed coverage before closing this task. Issue #74 and independent native security review remain open blockers.


### PR #176 fixture-coverage expansion and cursor review — 2026-11-30

- Executed the follow-up task from the prior coding review on branch `test/macos-diagnostic-c-record-fixtures`.
- Added synthetic path-reference cases for a genuinely negative computed payload offset, `INT32_MAX` offset, and `UINT32_MAX` payload length.
- Added internally consistent short-record fixtures: the declared length matches the available bytes while the optional `ATTR_CMN_ERROR` field is truncated, and a name `attrreference_t` fixed field is one byte short. These reach the parser's fixed-field bounds checks rather than only the declared-vs-available length mismatch check.
- Extracted the existing outer multi-record cursor loop into `dump_bulk_records(buffer, buffer_len, count)` and made the real `getattrlistbulk` path call this helper. The helper retains checked header-end arithmetic, minimum/remaining record-length checks, checked monotonic cursor advancement, and dispatch to `dump_record`.
- Added bulk-helper fixtures for two concatenated valid records, count exceeding available records, zero count, too-short record header, and record length exceeding remaining buffer.
- Current PR #176 head: `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd`. Scoped source review of the helper extraction and new fixtures found the original cursor validation order preserved and no new defect established. Posted review comment 7285109670 on [PR #176](https://github.com/Veeresh-11/Loco-Agent/pull/176).
- Exact-head Rust Core Tests [#46464968337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46464968337) is pending; no compile/test pass is claimed yet. Earlier run #46463734660 was cancelled after the branch advanced, so it is not validation of this head. Contract Validation remains unconfirmed.
- **Status:** implementation and scoped coding review complete; exact-head CI pending. Keep PR #176 draft/open. This remains diagnostic/test-only and is not independent security approval. Issue #74 and independent native security review remain open gates.


### PR #176 exact-head CI poll — 2026-11-30

- Run [#46464968337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46464968337) is now queued/running for exact head `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd`.
- Ubuntu completed successfully, including core tests, Linux bind-mount and distinct-filesystem boundary checks, and cleanup.
- Windows is in progress at `Run core unit tests`; the NTFS fixture was prepared successfully.
- macOS job remains queued. Its native `clang -Wall -Wextra -Werror` compile/run of the diagnostic parser and expanded synthetic harness is not yet validated.
- Exact-head matrix remains pending. Do not mark this task fully validated until the macOS job and Windows job complete successfully. Contract Validation remains unconfirmed.


### PR #176 cancelled macOS attempt and retry — 2026-11-30

- Polled exact-head Rust Core Tests [#46464968337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46464968337), targeting `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd`. Attempt 1 concluded **failure**: Ubuntu and Windows completed successfully, but the macOS job was cancelled. The cancelled job exposed no step summaries and its log download returned BlobNotFound, so no compiler/test failure is established; equally, the required native macOS harness result is not validated.
- Re-ran the cancelled macOS job through GitHub Actions. Attempt 2 is now queued on the same exact head; its new macOS job is `142025998832`. Ubuntu is already successful in attempt 2. Continue polling until macOS and Windows complete and inspect the macOS native-probe step. Contract Validation remains unconfirmed.
- PR #176 stays open/draft. Status: implementation and scoped coding review complete; exact-head CI **pending retry**. Do not infer success from the first attempt's Linux/Windows results or from the earlier green run on a previous head.

### Next coding review — PR #175 diagnostic C parser hardening — 2026-11-30

- After reconciling the PR #176 test/validation status, reviewed PR #175's complete one-file diff and resulting `scripts/macos-firmlink-record-probe.c` at exact head `53d9285c7b1410431c095b786f9e1434473ef6c9`.
- Inspected checked size arithmetic, attrreference bounds/alignment/signed offsets, fixed-field separation, required returned attributes, optional/nonzero entry errors, exact NUL rules, absolute path requirement, payload non-overlap, bounded copies, and outer bulk header/count/cursor handling.
- **Review result:** no new actionable defect established in this scoped implementation-author review. The diagnostic parser does not grant authority or interpret `SF_NOUNLINK` as firmlink proof. PR #175 has no review submissions or inline review threads; this comment is not independent approval.
- Posted the review result to [PR #175](https://github.com/Veeresh-11/Loco-Agent/pull/175) (comment 7285696804). PR #175 remains open/draft. Exact-head Rust Core Tests #46455375665 previously passed all three OS jobs; Contract Validation was not reported for this C-only change.
- **Next:** finish exact-head PR #176 macOS retry. Then continue the native-filesystem chain's independent review / issue #74 evidence reconciliation; do not merge or close the stack until independent review and the documented signal discrepancy are resolved. All branches reviewed remains **NO**.

### PR #176 retry progress and PR #173 nested-mapping review — 2026-11-30

- PR #176 exact-head Rust Core Tests [#46464968337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46464968337) attempt 1 concluded failure because the macOS job was cancelled; its logs/step summaries were unavailable. This is not a confirmed code failure and is not a passing native result.
- Re-ran the cancelled macOS job. Attempt 2 is active on exact head `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd`: Ubuntu and Windows have completed successfully (including their respective mount-boundary fixtures and cleanup); macOS job `142025998832` remains queued. Exact-head matrix remains pending; Contract Validation remains unconfirmed.
- Completed the next scoped coding review on PR #173 at exact head `262194542fba081285a1b2ffbdde209c14d2fd65`. Reviewed the nested System/Library mapping test and the production parser/preflight functions it calls. No new actionable defect was established. The test derives expected Data-volume paths from the OS map, requires preflight `FirmlinkBoundary`, and fails if no matching mappings are exercised.
- PR #173 exact-head Rust Core Tests [#46003225466](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225466) passed Ubuntu, Windows, and macOS; the macOS job completed the native probe, nested APFS fixture, core tests, sandbox capability check, and cleanup. Contract Validation [#46003225480](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225480) also passed at this head.
- Posted scoped review comment [#7285719618](https://github.com/Veeresh-11/Loco-Agent/pull/173#issuecomment-7285719618), and updated `docs/security/MACOS_BULK_ADAPTER_REVIEW.md`. This remains implementation-author review, not independent security approval.
- PR #173 remains open/draft. The nested System/Data regression improves evidence but does not resolve issue #74 or certify general firmlink confinement. No PRs were merged/closed and no branches were deleted.
- **Next:** complete PR #176 attempt 2 macOS job and record exact-head outcome; then continue independent native security review and issue #74 reconciliation. All branches reviewed remains **NO**.

### PR #176 exact-head CI completion and PR #106 diagnostic probe review — 2026-12-01

- Exact-head Rust Core Tests [#46464968337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46464968337), attempt 2, completed **successfully** on head `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd`. Ubuntu, Windows, and macOS all passed. The macOS log confirms both C files compiled with `clang -Wall -Wextra -Werror`, the synthetic fixture harness printed `All synthetic macOS bulk-record parser fixtures passed`, Rust tests reported 121 passed / 0 failed / 1 ignored, sandbox capability check passed, nested APFS fixture passed, and cleanup detached the APFS image.
- The only workflow associated with this exact commit is Rust Core Tests; Contract Validation is not associated/confirmed. PR #176 is therefore **Rust Core Tests CI green**, not fully accepted. Keep draft/open pending any required independent review and the stack's unresolved native-security gates.
- Completed the next scoped review of PR #106's diagnostic evidence probe at head `c3f35dae2c628ff795869f7c62f26fb38913de2f`. Found one actionable diagnostic correctness issue: the `fgetattrlist` branch reads/prints the flags word without first requiring `ATTR_CMN_FLAGS` in the returned bitmap. If the bit is omitted in a sufficiently long record, unrelated bytes may be presented as flags. Posted finding [#7298334650](https://github.com/Veeresh-11/Loco-Agent/pull/106#issuecomment-7298334650). This is evidence integrity, not an authorization bypass.
- PR #106's bulk parser/cursor code is an older snapshot; the stricter parser and synthetic harness validation are in descendant PRs #175/#176. The identified `fgetattrlist` check remains a follow-up for the current descendant probe branch; do not mark the evidence probe fully reviewed/accepted until corrected and tested.
- Updated `docs/security/MACOS_BULK_ADAPTER_REVIEW.md` and the PR #106 evidence note. PRs #104/#106/#175/#176 remain open/draft; no merge/closure or branch deletion. Issue #74 remains open; never equate `SF_NOUNLINK` with `SF_FIRMLINK`.
- **Next:** fix the missing `ATTR_CMN_FLAGS` returned-bit check in the current descendant C probe, add/execute an appropriate regression check, then update exact-head CI and review records. Independent native security review remains a separate gate.


### PR #176 returned-flags diagnostic fix and PR #104 coding review — 2026-12-01

- Rechecked this tracker first. Executed the next follow-up from the prior review: commit `309f46b1551695e2b5b056f26e688818d22e885e` on branch `test/macos-diagnostic-c-record-fixtures` refactors path-API result decoding into `read_returned_flags`. It validates the result length and returned bitmap before reading the flags word; omitted `ATTR_CMN_FLAGS` returns an explicit `flags=NOT_RETURNED` result, while malformed/truncated results are rejected.
- Added synthetic regression cases for a present flags attribute, an omitted returned bit (including a sentinel proving the following bytes are not consumed), and a truncated flags field. The helper is used for both `getattrlistat` and `fgetattrlist` results.
- Exact-head Rust Core Tests [#46560033604](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560033604) was created for this commit. At the time of this update it is queued/in progress (Ubuntu/macOS jobs started; Windows queued); no result is claimed yet. Contract Validation is not confirmed. PR #176 remains draft/open pending exact-head completion.
- Posted implementation follow-up [#7298467975](https://github.com/Veeresh-11/Loco-Agent/pull/176#issuecomment-7298467975). The fix changes diagnostic evidence integrity only; it does not alter production adapter authorization or resolve issue #74.
- Next scoped coding review: PR #104 at head `a52d5b64929c10c3596b45db38ca902ac8f88ecc`. Reviewed the bulk-entry parser, returned-attribute and per-entry-error handling, checked attrreference bounds/arithmetic, name/path termination and separation, fresh directory open-file-description per scan, bounded enumeration, and fail-closed pre-open path comparison. No new actionable defect was established in this pass; comment [#7298468572](https://github.com/Veeresh-11/Loco-Agent/pull/104#issuecomment-7298468572) records the scoped result. This is implementation-author review, not independent security approval.
- PR #104's own same-volume nested-firmlink fixture gap remains, as does issue #74's documented `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy. Keep PRs #104/#106/#175/#176 open/draft; no merges, closures, or branch deletions. All branches reviewed remains **NO**.
- **Next:** poll run #46560033604 to completion, inspect the macOS strict C compile and synthetic harness logs, record exact-head outcome, then continue the remaining native adapter review/independent security review and issue #74 reconciliation.


### PR #176 CI failure and corrected test entrypoint — 2026-12-01

- Exact-head Rust Core Tests run [#46560033604](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560033604) did **not** validate commit `309f46b1551695e2b5b056f26e688818d22e885e`. The macOS job failed during strict C compilation of the fixture harness: the test invocation had been inserted with a literal `\\n` token in the source. The native probe itself compiled and ran, but the synthetic harness did not compile/run. Ubuntu core tests passed; Windows was cancelled after the macOS failure. This is a real test-source compile error, not a runner issue.
- Corrected the test entrypoint in follow-up commit `a75d3f53b9d580ccebc9ea8528915fcf0f6b573b` (the call is now on a real new line). This does not change the returned-flags helper or production code. Exact-head workflow association for the corrected commit was not yet visible at the time of this tracker update; validation remains **pending**.
- Do not describe the returned-flags regression as tested until a new macOS run compiles and executes all three synthetic fixtures (present, omitted, truncated) with `clang -Wall -Wextra -Werror`, and the complete matrix result is recorded.
- PR #176 remains draft/open. Previous PR #176 head's successful CI does not validate either follow-up commit. Contract Validation remains unconfirmed for the follow-up.


### Corrected PR #176 head and fresh CI queued — 2026-12-01

- The test-entrypoint correction was committed at `a75d3f53b9d580ccebc9ea8528915fcf0f6b573b`. An evidence-note documentation commit then advanced the same PR branch and caused the run associated with that intermediate code head (#46560276829) to be cancelled before tests ran; no pass is claimed from that cancelled run.
- Added a final comment-only C source change to ensure the workflow runs against the branch's current exact head, `c9208be56bc38db2123f8a819391bfbbe310bcc1`. Rust Core Tests [#46560402409](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560402409) is now **pending** for this exact head. Validation remains pending; inspect macOS strict compile and fixture output before updating status to green.
- Current source still contains the returned-bitmap guard and the corrected real-newline test invocation. No further commits should be made to the PR branch until this run completes, to avoid superseding the exact-head validation.


### PR #176 returned-flags fix exact-head CI green; PR #175 next coding review — 2026-12-01

- Exact-current-head Rust Core Tests [#46560402409](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560402409) completed **successfully** on head `c9208be56bc38db2123f8a819391bfbbe310bcc1`. macOS, Ubuntu, and Windows jobs all passed. The macOS log confirms both the diagnostic probe and synthetic test harness compiled with `clang -Wall -Wextra -Werror`; the new cases printed PASS for returned flags present, omitted flags not read, and truncated flags rejected. The full existing bulk-record fixture suite printed `All synthetic macOS bulk-record parser fixtures passed.` The macOS native probe executed on macOS 26.7.2 (build 25G332), the nested APFS fixture was created and detached, and Rust tests completed in the job. Run #46560402409 is Rust Core Tests only; no Contract Validation run is associated/confirmed for this head.
- This validates the diagnostic returned-bitmap handling and fixture harness at this exact head. It does not resolve issue #74 or validate production authorization semantics. PR #176 remains draft/open.
- Completed the next scoped coding review on PR #175 at exact head `53d9285c7b1410431c095b786f9e1434473ef6c9`. Reviewed checked size arithmetic and relative attrreference ranges, required returned attributes, per-entry error handling, fixed-field layout, 4-byte alignment, payload bounds, exact NUL termination, absolute no-firmlink path, symmetric name/path overlap rejection, and outer bulk cursor bounds/advance. No new actionable defect was established. Posted [review comment #7298664028](https://github.com/Veeresh-11/Loco-Agent/pull/175) (comment ID recorded below) — this is implementation-author review, not independent security approval.
- PR #175 remains draft/open and stacked below #176. The remaining same-volume nested-firmlink fixture gap and issue #74's `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy remain unresolved. No PRs merged/closed and no branches deleted. All branches reviewed remains **NO**.
- **Next:** continue scoped review of the next production-adapter change in PR #104/#173 stack, prioritizing same-volume nested-firmlink behavior and fail-closed descriptor/path binding; do not mark acceptance until independent security review and issue #74 gates are satisfied.


### PR #104 descriptor/path binding follow-up review — 2026-12-01

- Re-read the canonical tracker and inspected the live PR #104 adapter source and patch at exact head `a52d5b64929c10c3596b45db38ca902ac8f88ecc`, including bulk directory enumeration, returned-attribute parsing, attrreference bounds, preflight comparison, post-open descriptor-path verification, root containment, filesystem identity and metadata revalidation.
- Confirmed the scan creates a fresh directory file description with `openat(parent, ".", ...)`, bounds enumeration to 16,384 entries, validates record lengths before parsing, requires returned NAME/FLAGS/NOFIRMLINKPATH attributes, rejects malformed references and nonzero per-entry errors, and compares the returned no-firmlink entry path with the retained parent descriptor path plus the requested name before opening.
- After open, the adapter checks the opened descriptor path against the preflight path and retained root, and retains filesystem identity, file-type, link-count and before/after metadata checks. No new actionable implementation defect was established in this scoped implementation-author review.
- Posted follow-up review comment [#7298819067](https://github.com/Veeresh-11/Loco-Agent/pull/104#issuecomment-7298819067). PR #104 has no formal review submissions or inline review threads; the comment is not independent approval.
- **Evidence gap remains:** available native tests exercise System/Data mappings, ordinary entries, symlink controls and concurrency, but do not establish behavior for a same-volume nested-firmlink adversarial fixture. Do not infer that the descriptor/path equality chain is proven for that topology.
- **Status:** scoped code review complete; production security acceptance remains blocked by the same-volume fixture gap, issue #74's `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy, and independent native security review. Keep PR #104 and dependent stack open/draft. No merges, closures or branch deletions. All branches reviewed remains **NO**.
- **Next:** obtain a valid same-volume nested-firmlink test environment or authoritative equivalent evidence; independently review the complete native adapter and reconcile issue #74 before production acceptance.


### PR #103 TypeScript sidecar decision-to-proposal binding review — 2026-12-01

- Re-read the tracker and continued to the next dependency in the native adapter stack: PR #103's TypeScript parent-side sidecar client and its descendant capability-handshake implementation at head `15e9a8ce6d7d1a974fc04e369e8fffb899119916`.
- Reviewed handshake validation, capability-name validation and lifecycle clearing, one-outstanding-request enforcement, request-ID correlation, frame parsing, timeout/cancellation termination, and decision payload validation.
- **Actionable finding:** `RustSidecarClient.evaluate()` verifies that the returned `decision.proposalId` is a string but does not require it to equal the proposal ID submitted in the current request. Transport `requestId` correlation does not bind this nested semantic identifier. A valid-shaped `allow` decision for a different proposal could be returned to the caller as the result for the current proposal.
- Requested capture/validation of the submitted proposal ID, exact equality check on the returned decision, and a regression test where a fake sidecar returns a valid decision with a different proposal ID and must be rejected/terminated. Posted [PR #103 comment #7298913003](https://github.com/Veeresh-11/Loco-Agent/pull/103#issuecomment-7298913003).
- **Status:** actionable finding open; no code fix or test execution is claimed. This is protocol-integrity hardening, not evidence of a privileged-operation authorization bypass. PR #103 remains draft/open; its dependent PR #104 and broader stack remain unmerged. This scoped review is not independent security approval.
- Issue #74 remains open. Same-volume nested-firmlink evidence and independent native security review remain release gates. No PRs merged/closed; no branches deleted. All branches reviewed remains **NO**.
- **Next:** fix the proposal-ID binding on the current descendant client branch, add and run the mismatched-proposal regression, validate the exact head across CI, then review the updated client and preserve all native-firmlink acceptance gates.


### PR #103 sidecar proposal-ID binding fix on descendant PR #176 — 2026-12-01

- Executed the prior next task on the current top descendant branch test/macos-diagnostic-c-record-fixtures (PR #176), preserving the existing stacked history without rewriting parent branches.
- Source commit 72e16e87fab6b050a1a68bc799863b84ed97bdfd updates src/core/rustSidecarClient.ts: capture the submitted proposal.proposalId, require it to satisfy the existing protocol ID grammar before starting/evaluating, and reject any returned decision.proposalId that is not an exact match.
- Test commit 315b97c4f1572a652d9395e64908d7258ddc9171 updates src/__tests__/rustSidecarClient.test.ts: the fake sidecar can return a different semantic proposal ID; the regression expects rejection and verifies child termination. Existing matching-ID and transport request-ID mismatch tests remain.
- Re-reviewed the modified client and test: the check is performed before returning a decision, independent of transport request-ID correlation; mismatch flows through the existing catch/terminate fail-closed path. No privileged operation is enabled by this client result.
- Validation: exact head is 315b97c4f1572a652d9395e64908d7258ddc9171. Workflow lookup currently returns no associated PR-triggered run; test execution and CI are therefore pending/unverified. Do not claim the new regression passed until exact-head Node/TypeScript CI is visible and its test logs are inspected. PR #176 remains draft/open.
- Posted a follow-up note on PR #103 to link the implementation in its descendant branch. This scoped implementation-author review is not independent security approval.
- Native acceptance gates are unchanged: issue #74 remains open; no supported resolution of the SF_FIRMLINK / hosted SF_NOUNLINK discrepancy, same-volume nested-firmlink evidence, or independent native security review is claimed. All branches reviewed remains NO. No PRs merged/closed and no branches deleted.
- Next: obtain and inspect exact-head TypeScript CI for 315b97c4...; if the workflow is not automatically triggered, use the repository's supported CI trigger or record the limitation. Then continue the next unreviewed component without relaxing native acceptance gates.


### Exact-head CI status update for sidecar proposal-ID fix — 2026-12-01

- Correction to the earlier pending note: workflows are now visible for exact head 315b97c4f1572a652d9395e64908d7258ddc9171. Rust Core Tests run #46563680463 and TypeScript CI run #46563680681 are both in progress.
- Rust Core Tests: Ubuntu completed successfully; macOS completed successfully, including the sandbox capability check, nested APFS mount-boundary test and APFS fixture cleanup. Windows remains in progress. This is not yet a complete matrix pass.
- TypeScript CI: Node 20 and Node 22 are still in progress. Node 20 npm install and compile succeeded; its Jest run is active. Node 22 npm install remains active at this snapshot. The mismatched-proposal regression result is not yet verified from logs.
- Keep the fix status **implemented; exact-head CI in progress**. Do not claim tests passed or change PR #176 out of draft. No Contract Validation run is associated/confirmed at this snapshot.


### Sidecar proposal-ID regression assertion correction — 2026-12-01

- Exact-head Rust Core Tests run #46563680463 passed Ubuntu, macOS and Windows. macOS logs confirm the sandbox capability check, nested APFS boundary test and fixture cleanup succeeded.
- Exact-head TypeScript CI run #46563680681 failed on Node 20: 33 tests passed and the new mismatch test failed only because the client returned the generic Invalid sidecar decision payload error while the test expected a proposal-ID-specific message. The code did reject the mismatched decision and entered the existing termination path; however, the regression did not pass, so this head is not accepted. Node 22 was still running at this point.
- Corrected the source in commit 16677ebd02eda2e1853593cd45d6a480b031feee: explicitly compare the returned proposal ID with the submitted ID and throw a dedicated mismatch error before generic payload-shape validation. The equality condition is no longer hidden inside the generic validation expression. The mismatch regression remains unchanged and now asserts the dedicated error.
- Re-read the exact source and test on the corrected branch; both changes are present. Exact-head workflows for 16677eb... are not yet visible in the latest lookup. Validation remains **pending**; do not claim the regression passed until fresh Node 20/22 test logs pass. PR #176 remains draft/open.


### Corrected proposal-ID mismatch branch exact-head CI — 2026-12-01

- Current PR #176 head: 16677ebd02eda2e1853593cd45d6a480b031feee. The PR body now records the sidecar follow-up and the first test assertion failure/correction.
- Fresh exact-head workflows are active: Rust Core Tests #46563903711 and TypeScript CI #46563903230. At the latest poll, all three Rust OS jobs and both Node 20/22 jobs were still in progress. No result is claimed yet.
- The dedicated proposal-ID mismatch error is present in the source, and the mismatch regression remains in the test file. The prior 315b97c4 TypeScript failure is retained in the history; only the new exact-head run can validate the correction.


### Corrected sidecar proposal-ID fix validated; next C diagnostic review — 2026-12-01

- Exact PR #176 head `16677ebd02eda2e1853593cd45d6a480b031feee` passed Rust Core Tests run #46563903711 on Ubuntu, macOS and Windows, and TypeScript CI run #46563903230 on Node 20 and Node 22.
- Node 20 and Node 22 logs both show `rustSidecarClient.test.ts` passed, all 3 suites passed and all 34 tests passed; TypeScript compile and lint steps completed successfully. The new mismatched-proposal-ID regression passed on both Node versions.
- macOS logs show all three C probes compiled with `clang -Wall -Wextra -Werror`; synthetic bulk-record parser fixtures passed, including truncated returned-flags rejection; Rust tests passed (121 passed, 0 failed, 1 ignored), nested APFS fixture was exercised and detached. Ubuntu and Windows Rust jobs also passed. Contract Validation is not associated/confirmed for this exact head.
- Updated PR #176 description with the sidecar follow-up and initial assertion failure/correction. The sidecar finding is now **implemented and validated at exact head**; this does not enable privileged operations or resolve issue #74.
- Next scoped review: current C path-API diagnostic in `scripts/macos-firmlink-record-probe.c` plus `scripts/macos-apfs-volume-identity-probe.c` on the same exact descendant head. Found two diagnostic-quality defects in `print_path_api_flags()`: (1) when `getattrlistat` omits `ATTR_CMN_FLAGS`, the function returns early and suppresses the independent `fgetattrlist` observation; (2) six output format strings use a doubled backslash before `n`, printing literal `\\n` rather than line breaks. The APFS volume identity probe showed no additional defect in this scoped pass.
- Posted review comment [#7299079873](https://github.com/Veeresh-11/Loco-Agent/pull/176#issuecomment-7299079873). These findings affect diagnostic completeness/readability, not production authorization. No fix or test execution is claimed for these new findings yet.
- Issue #74, same-volume nested-firmlink evidence and independent native security review remain blockers. PR #176 remains draft/open; no PRs merged/closed and no branches deleted. All branches reviewed remains **NO**.
- Next task: correct the two path-API diagnostic issues, add synthetic/helper coverage where practical for independent result collection and newline output, run exact-head C strict compile and CI, then continue remaining native adapter review.


### C path-API diagnostic review findings executed — 2026-12-01

- Followed the next task from scoped review comment #7299079873. Implemented both diagnostic-quality fixes on PR #176 branch test/macos-diagnostic-c-record-fixtures.
- Commit f1139bcfad67dd920307348d45ec8f237d2000aa changes scripts/macos-firmlink-record-probe.c: a valid getattrlistat response with omitted ATTR_CMN_FLAGS is now reported as NOT_RETURNED without suppressing the independent openat + fgetattrlist measurement; malformed buffers still return early. The six affected path-API format strings now use actual newline escapes.
- Commit 36bbc51c4c6934438c18e5400d265857efc5182e adds synthetic test coverage for the continuation policy: missing/present flag states continue; malformed status does not.
- Re-fetched source/test at the new exact head and confirmed the helper, branch behavior, regression test and absence of doubled newline escapes. PR #176 body and follow-up comment were updated with the fix and CI status.
- Exact-head TypeScript CI #46564420565 and Rust Core Tests #46564420777 are queued for 36bbc51; validation remains pending. No test/compile pass is claimed for these latest commits until logs are inspected.
- The prior sidecar proposal-ID fix remains validated on previous exact head 16677eb (Rust Core Tests #46563903711 and TypeScript CI #46563903230); latest diagnostic commits supersede that head and require fresh CI before PR status is updated.
- Issue #74, the same-volume nested-firmlink evidence gap, independent native security review, and Contract Validation remain unresolved/not confirmed. PR #176 remains draft/open; no PRs merged/closed and no branches deleted. All branches reviewed remains NO.
- Next: inspect exact-head CI #46564420565/#46564420777 and C strict compile output; then continue review of the production adapter descriptor/path acquisition sequence without relaxing the native acceptance gates.


### C path-API diagnostic fix CI progress — 2026-12-01

- Exact-head TypeScript CI #46564420565 completed successfully on Node 20 and Node 22. Both logs show all 3 suites and all 34 tests passed, including `rustSidecarClient.test.ts`; compile and lint steps completed.
- Exact-head Rust Core Tests #46564420777: Ubuntu and macOS jobs completed successfully. The macOS job confirms all three C probes compiled under `clang -Wall -Wextra -Werror`; the synthetic harness printed `PASS descriptor probe continues when path flags are omitted` and `All synthetic macOS bulk-record parser fixtures passed`; Rust tests reported 121 passed, 0 failed, 1 ignored; APFS fixture cleanup completed. Windows job remains in progress at the latest poll.
- Status for commits f1139bc... and 36bbc51... is **TypeScript matrix passed; Rust macOS/Ubuntu passed; Windows pending**. Do not mark full Rust matrix green until the Windows job concludes. Contract Validation not associated/confirmed.


### Exact-head diagnostic matrix complete; PR #173 nested-mapping test review — 2026-12-01

- Re-polled Rust Core Tests run #46564420777 for PR #176 head `36bbc51c4c6934438c18e5400d265857efc5182e`. Windows job completed successfully; its log shows the full Rust test suite at 121 passed / 0 failed / 1 ignored, the secondary NTFS mountpoint test passed, and the VHDX was detached during cleanup. Together with the previously inspected Ubuntu/macOS successes and TypeScript CI #46564420565 Node 20/22 successes (3 suites / 34 tests each), the exact-head Rust Core Tests matrix and TypeScript matrix are now green.
- Windows emitted existing non-fatal compiler warnings (unused mut/import and unused rustix dependency); no job failure. Contract Validation remains not associated/confirmed for this exact head.
- Continued the next scoped review on PR #173, exact head `262194542fba081285a1b2ffbdde209c14d2fd65`, the host-map-driven nested System/Library mapping regression. The test verifies the OS firmlink-map target path and directly asserts `preflight_entry_path()` returns `FirmlinkBoundary` for each selected mapping.
- **Review evidence gap:** despite the test name/PR description saying “before open”, the test calls the preflight helper directly; it does not invoke `MacOsWorkspaceSnapshotAdapter::capture()` or instrument the later `openat`/content-read boundary. Posted review comment [#7299248300](https://github.com/Veeresh-11/Loco-Agent/pull/173#issuecomment-7299248300), requesting an end-to-end capture-path/no-open assertion or narrower claim. This is a test-evidence limitation, not a demonstrated production authorization defect.
- PR #173 still tests cross-volume System/Data mappings only; it does not supply the missing same-volume nested-firmlink fixture. Issue #74's `SF_FIRMLINK` versus hosted `SF_NOUNLINK` discrepancy and independent native security review remain blockers. PRs remain draft/open; no merges/closures/branch deletions. All branches reviewed remains **NO**.
- **Next:** address PR #173's end-to-end evidence gap or narrow its claim, then continue the independent production-adapter race/identity review. Keep all native acceptance gates unchanged.


### PR #173 nested-firmlink test claim narrowed; capture sequence reviewed — 2026-12-01

- Addressed review comment #7299248300 by choosing the accurate-claim option rather than asserting an uninstrumented no-open guarantee. Commit [9e36e45b46f4becf4e84fb18d3a465ce84a26257](https://github.com/Veeresh-11/Loco-Agent/commit/9e36e45b46f4becf4e84fb18d3a465ce84a26257) renames the test to `preflight_rejects_os_provided_nested_system_library_firmlinks`; production code and test assertions are otherwise unchanged.
- Updated PR #173 summary and review section to state the precise evidence: the host-map-driven test verifies the mapped no-firmlink path and that `preflight_entry_path()` returns `FirmlinkBoundary`. It does **not** prove that `capture()` never reaches a later target open/read. Posted follow-up comment #7299325731. This is a test-scope/wording correction, not an end-to-end no-open test.
- Exact-head workflows for 9e36e45 are pending at the latest poll: Rust Core Tests #46566005736 queued; Contract Validation #46566005741 in progress. Do not claim validation until both complete and logs are checked.
- Next scoped production-code review: re-read `MacOsWorkspaceSnapshotAdapter::capture()`, `preflight_entry_path()`, bulk-entry parser, and descriptor checks at the PR #173 branch head. Reviewed ordering: preflight precedes each handle-relative `openat`; each opened directory/file is rechecked using no-firmlink descriptor path, component-aware root containment and root volume identity; final file type/link-count/size are checked before bounded read and metadata is compared after read. No new actionable defect established in this pass. This remains a scoped implementation-author review, not independent security approval.
- Issue #74 native signal discrepancy, same-volume nested-firmlink evidence and independent security review remain unresolved. PR #173 remains draft/open. No merges/closures or branch deletions; All branches reviewed remains **NO**.


### PR #173 exact-head validation complete; next adapter race/identity review — 2026-12-01

- Re-polled and inspected exact-head workflows for PR #173 commit `9e36e45b46f4becf4e84fb18d3a465ce84a26257`: Rust Core Tests run #46566005736 passed Ubuntu, macOS and Windows; Contract Validation run #46566005741 passed.
- Inspected all four job logs. Ubuntu full Rust suite: 120 passed / 0 failed / 2 ignored. Windows full suite: 121 passed / 0 failed / 1 ignored; the secondary NTFS mountpoint test passed and VHDX cleanup completed. macOS capability handshake and nested APFS volume-mount rejection test passed; APFS fixture cleanup completed. Contract validation completed successfully. These results validate the exact test branch head; they do not prove a capture-path no-open guarantee or same-volume firmlink behavior.
- Posted PR #173 follow-up comment #7299409162 recording the exact-head validation and retained limitations. PR #173 remains draft/open.
- Continued the next focused production-adapter race/identity review on PR #104 exact head `a52d5b64929c10c3596b45db38ca902ac8f88ecc`: checked fresh directory file descriptions for bulk scans, preflight/open ordering, handle-relative `openat`, post-open descriptor-path equality, component-aware root containment, retained root `dev` and `fsid` checks, regular-file/link-count/size checks before bounded read, and before/after metadata comparison. No new actionable defect was established in this scoped implementation-author pass. Posted PR #104 comment #7299409834.
- This review is not independent security approval. The same-volume nested-firmlink fixture gap, issue #74's published `SF_FIRMLINK` versus hosted `SF_NOUNLINK` discrepancy, and independent native security review remain blockers. `SF_NOUNLINK`/ `sunlnk` is not treated as firmlink authorization. No privileged operation is enabled; no PRs merged/closed and no branches deleted. All branches reviewed remains **NO**.
- **Next:** obtain authoritative same-volume nested-firmlink evidence or keep the affected macOS adapter unsupported/fail-closed; independently reconcile issue #74 and complete the full native security review before acceptance. Continue remaining branch reviews only after re-reading this tracker.


### PR #112 exact-head validation and next Windows adapter review — 2026-12-01

- Re-read the canonical tracker before selecting the next native-filesystem task. PR #112 is the active cross-platform support-matrix branch; its latest head is da6b484b908fc56364e43bbfa01aad0b3de85739.
- Exact-head Rust Core Tests [#45949106596](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45949106596) completed successfully across all nine jobs (Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel and macOS 26 arm64/Intel). Contract Validation [#45949106692](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45949106692) passed.
- Inspected representative exact-head job logs, including both Windows and both macOS 15 architectures. Windows Server 2022 and 2025 each reported 124 passed / 0 failed / 1 ignored; the separate real secondary-NTFS-volume fixture passed on both. The all-zero FILE_ID_128 rejection and nonzero-ID acceptance tests passed on both. macOS 15 arm64 and Intel each reported 130 passed / 0 failed / 1 ignored. Linux Ubuntu 24.04 reported 120 passed / 0 failed / 5 ignored; the matrix jobs and contract job all concluded success.
- Continued scoped coding review of PR #112's Windows x64 adapter at that exact head: canonical volume-GUID root validation, fixed-local/NTFS admission, retained root handle, per-component handle-relative NtCreateFile with OBJ_DONT_REPARSE, post-open reparse/directory checks, volume/file identity checks, final regular-file metadata, bounded read, and before/after identity/metadata comparison. Confirmed the file-open sharing mode does not permit concurrent writers or deleters, and unsupported identity queries/all-zero ID sentinels fail closed.
- Review result: no additional actionable defect established in this scoped implementation-author pass. Posted PR #112 comment [#7299478467](https://github.com/Veeresh-11/Loco-Agent/pull/112#issuecomment-7299478467). This is not independent security approval.
- PR #112 remains draft/open. The OBJ_DONT_REPARSE user-mode NtCreateFile documentation caveat remains unresolved; runtime/ABI evidence is bounded to the exact listed hosted builds, x64 and NTFS. Keep the adapter fail-closed and do not generalize support claims. Issue #74's macOS SF_FIRMLINK / hosted SF_NOUNLINK discrepancy, OS-provided nested mapping evidence limitations, and independent native security review remain separate blockers. No PRs merged/closed, no branches deleted; All branches reviewed remains NO.
- Next: continue the remaining native adapter review against the next unreviewed branch/PR, then seek authoritative clarification for the Windows call contract and macOS firmlink signal. Production acceptance remains blocked until independent review and the platform-specific gates are complete.


### PR #112 security-documentation commit and validation scope clarification — 2026-12-01

- The Windows security audit update was committed on PR #112's head branch as documentation-only commit 5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0. Its diff changes only docs/security/WINDOWS_NT_FFI_SDK_AUDIT.md; no adapter code or tests changed.
- The latest PR #112 head is therefore 5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0, while the nine-job Rust matrix and Contract Validation results recorded above ran against the immediately preceding code head da6b484b908fc56364e43bbfa01aad0b3de85739. No workflows were associated with the documentation-only commit (the workflow path filters do not include this audit document), and the combined status list is empty. Do not label the new documentation commit itself as freshly CI-validated; the reviewed/tested code is unchanged from the validated parent.
- PR #112 remains draft/open pending authoritative OBJ_DONT_REPARSE contract clarification and independent native security review.


## Live reconciliation — 2026-12-01 (continuation handoff)

### Repository and open-PR census

- Repository default branch: `main`. Canonical progress tracker for this workstream remains `docs/PROJECT_PROGRESS_TRACKER.md` on `docs/project-progress-tracker` (PR #148 / reconciliation PR #172 ancestry). A direct lookup on `main` does not find this tracker; do not silently switch the source of truth.
- Re-enumerated `GET /branches?per_page=100`: page 1 has 100 branches and page 2 has 79 branches, for **179 branches** at this snapshot. This supersedes the older 175-branch count. Every branch head must still be reviewed individually before it can be marked reviewed.
- Re-enumerated open PRs: page 1 has 100 and page 2 has 55, for **155 open PRs** at this snapshot. Open PRs are not necessarily unique active work (several are stacked/ancestor branches); map each to its branch/head and unique delta before cleanup.
- **All branches reviewed? NO.** A complete branch inventory is not a code review. Every branch not reviewed at its current exact head SHA remains pending in the repository-wide coding-review / secondary-audit backlog. No branches were deleted and no PRs were merged/closed in this pass.
- The repository metadata reports default branch `main`; the tracker branch is not mainline yet. Do not describe the tracker as already merged into main.

### PR #176 — current diagnostic/sidecar descendant status

- Current branch: `test/macos-diagnostic-c-record-fixtures`; current PR head: `36bbc51c4c6934438c18e5400d265857efc5182e`; base: `fix/macos-diagnostic-probe-record-bounds-v2` (PR #175 branch).
- Six changed files: Rust Core Tests workflow, firmlink evidence note, synthetic C record fixture harness, diagnostic C probe, TypeScript sidecar client test, and TypeScript sidecar client.
- Exact-head Rust Core Tests [#46564420777](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46564420777) passed Ubuntu, macOS and Windows. macOS strict C compilation used `clang -Wall -Wextra -Werror`; the synthetic parser fixtures and returned-flags continuation case passed; APFS boundary fixture cleanup completed. Windows NTFS mount fixture passed and was detached.
- Exact-head TypeScript CI [#46564420565](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46564420565) passed Node 20 and Node 22; three suites / 34 tests passed on each, including proposal-ID mismatch rejection and sidecar termination.
- No Contract Validation workflow is associated with this exact head; leave that gate **not confirmed**, not passed.
- The proposal-ID binding fix and C diagnostic returned-bitmap/path-API corrections are implemented and tested on this head. The C changes remain diagnostic-only; they do not resolve issue #74 or authorize using observed flags/path strings as a security decision.
- Formal PR reviews: no review submissions and no inline review threads returned for #176 at this check; no requested reviewers. Existing PR comments are author-posted implementation notes, not independent approval.
- PR #176 remains open/draft. Keep independent native review separate from implementation-author review.

### PR #112 — platform matrix and Windows review disposition

- Current PR #112 head is documentation-only commit `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`, parent `da6b484b908fc56364e43bbfa01aad0b3de85739). The nine-job Rust matrix and Contract Validation runs recorded in the earlier entry apply to the parent code head, not to the documentation-only head itself; workflow path filters did not trigger a new validation run for the documentation-only commit.
- The scoped Windows adapter review found no additional actionable defect at the prior code head. This is implementation-author review, not independent security approval.
- Keep `OBJ_DONT_REPARSE`, post-open reparse/identity checks, and fail-closed behavior. The user-mode `NtCreateFile` documentation-contract caveat remains unresolved; evidence is bounded to the exact hosted x64/NTFS builds tested.
- PR #112 remains open/draft. Do not represent the docs-only head as newly CI-validated.

### Active blockers and next execution order

1. Obtain an independent native security review (reviewer must not be the implementation author) covering the macOS, Windows and Linux workspace adapters, their threat model, races, and supported-platform matrix.
2. Resolve the macOS `SF_FIRMLINK` versus hosted `SF_NOUNLINK` observation using authoritative Apple/APFS evidence; never use `SF_NOUNLINK`, `sunlnk`, `st_dev`, or path-string heuristics as a substitute authorization signal.
3. Obtain authoritative clarification or an independently reviewed safe alternative for the Windows `OBJ_DONT_REPARSE` / user-mode `NtCreateFile` contract.
4. Continue the branch-by-branch review backlog by unique commit delta and exact head SHA; prioritize code-bearing native and authority branches, then documentation/test-only branches, then stale/zero-unique-commit ancestors.
5. Complete approval/authenticator, runtime executable verification, and release provenance gates before any privileged operations. Workspace writes, patch application, command execution, approval grants and execution tokens remain disabled.
6. Only after acceptance: integrate stacked changes in dependency order, run a secondary audit of all remaining PRs/branches, close only demonstrably superseded PRs, and delete only branches whose unique work is preserved.

### Change log — 2026-12-01

- Corrected branch census from the old 175 snapshot to the live 179 branch snapshot (100 + 79).
- Added live open-PR census (155 across two pages).
- Reconciled PR #176 exact-head Rust/TypeScript CI as passed and Contract Validation as unconfirmed.
- Reaffirmed that no branch is considered reviewed solely because it was inventoried or belongs to a PR with green CI.
- Reaffirmed pending independent review and the unresolved macOS/Windows native API acceptance gates.


## Coding review continuation — 2026-12-02

### Repository-wide branch and PR inventory

- Refreshed the paginated GitHub branch endpoint after the documentation update: **179 branches** (page 1: 100; page 2: 79).
- Refreshed open pull requests: **155 open PRs** (page 1: 100; page 2: 55).
- **All branches reviewed? NO.** The inventory below is the current exact-head review backlog snapshot. A branch may be marked reviewed only where a dated coding-review entry names that exact SHA and describes the inspected diff. CI success, PR existence, or branch enumeration does not count as review.
- Keep every branch below in the coding-review backlog until its current head is individually reconciled against the dated review register. Where a prior review names an older SHA, the current head remains pending until the diff since that reviewed SHA is inspected.
- The current branch `security/macos-handle-snapshot-adapter` is the exception for this cycle: exact head `a208428764504626de5abd02cf5658aaea172b0d` received a scoped code review; the branch now includes a documentation-only follow-up commit `ef155b669cd82a1b502a3790efd282034adfc483`. The code finding applies to the unchanged adapter code. The documentation-only head has no new CI run because the Rust workflow path filter excludes this docs file.

### Next task executed — PR #54 macOS workspace snapshot adapter review

- Reviewed PR #54 (`security/macos-handle-snapshot-adapter`) at exact code head `a208428764504626de5abd02cf5658aaea172b0d`; changed files were `core/loco-core/src/lib.rs`, `core/loco-core/src/macos_snapshot_adapter.rs`, `core/loco-core/src/windows_root_handle.rs`, and `docs/security/MACOS_SNAPSHOT_ADAPTER.md`.
- Inspected the full macOS adapter, shared snapshot request/payload contract, Linux adapter as a comparison point, workflow path filters, PR comments/reviews, and exact-head CI.
- **Finding — high priority: intermediate-directory rename-out race.** `capture()` opens each intermediate directory using descriptor-relative `openat(O_DIRECTORY | O_NOFOLLOW)`, checks directory type and `st_dev`, then retains the descriptor. If a concurrent actor renames that directory outside the workspace after it has been opened, the retained descriptor remains usable and a later `openat` can read a file from the moved-out directory. `O_NOFOLLOW` blocks symlinks, not directory rename/move; `st_dev` equality does not prove the directory remains beneath the retained workspace root. This invalidates a general beneath-root confinement claim for this implementation under the stated concurrent-mutation threat model.
- **Required remediation:** deterministic adversarial test pauses after intermediate-directory acquisition, renames that directory outside the workspace, resumes capture, and asserts that no outside bytes are returned. Implement a race-resistant ancestry/confinement mechanism; if macOS APIs cannot provide it, explicitly keep this adapter unsupported for security-sensitive confinement and narrow its claim. Do not rely on a path-string check with a check/use race.
- Additional limitations retained: before/after metadata comparison is best-effort, not atomic snapshot semantics; `st_dev` checks do not independently establish firmlink exclusion or authorization.
- Exact-head Rust Core Tests [#45171448779](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45171448779) and Contract Validation [#45171448758](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45171448758) passed on the reviewed code head. These workflows do not include the rename-out adversarial case.
- PR #54 has no formal review submissions or inline review threads. GitHub rejected a formal `REQUEST_CHANGES` review because the repository owner cannot request changes on their own PR. The finding was recorded as PR conversation comment [#7332369497](https://github.com/Veeresh-11/Loco-Agent/pull/54#issuecomment-7332369497).
- Updated `docs/security/MACOS_SNAPSHOT_ADAPTER.md` on the PR branch in documentation-only commit `ef155b669cd82a1b502a3790efd282034adfc483`. This head has no associated workflow runs and no combined status; the previous code-head CI is recorded separately and is not claimed as a fresh run for the docs-only head.
- PR #54 remains draft/open. No adapter code was changed, no merge/closure/deletion was performed, and no independent security approval is claimed.

### Existing coding-review backlog — exact branch-head snapshot

Every branch below remains pending unless the dated review register explicitly records the exact same SHA as reviewed. For previously reviewed branches whose head has advanced, review the unique diff since the recorded SHA before changing status.

- `architecture/action-contracts` — `a9fc23f1906fd002ad99fe0e51579052d76fe57c` — reviewed at exact head on 2026-12-04; schema/docs review found path absolute-form gaps, non-expiring `allow` decisions permitted by schema, and unbounded audit `details`; findings recorded in Coding review continuation below. No CI run found for this commit.
- `architecture/polyglot-foundation` — `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8` — reviewed at exact head on 2026-12-04; all three architecture/threat-model files are byte-identical to the already reviewed files on `architecture/action-contracts`; found JSON-RPC vs custom NDJSON terminology mismatch. No CI run found.
- `build/authority-native-artifact-matrix` — `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3` — **pending full review at refreshed live head**; scoped source reviews at code head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8` cover patch validation, workspace read/snapshot contract, approval clock/store/binding, v2 protocol handler, factory/registry/payload, canonical snapshot digest, portable path, Linux retained-root snapshot adapter/adversarial tests, and TypeScript sidecar client. Findings include malformed unified-diff hunk offsets, schema/Rust DTO mismatches, missing relative-path byte ceiling, path-based TOCTOU and Linux root-filesystem admission gaps, pre-lock approval expiry sampling, missing capture-to-approval integration, and raw Rust duplicate-key parsing. Exact-head artifact build passed, but does not replace Rust protocol/approval tests; 83-path ledger, inherited findings, full exact-head matrix and independent review remain incomplete. Details are recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- `ci/automated-quality-gates` — `a86ab0488cda6d67fae63e6a3c881bbef4e97936` — **reviewed at exact head on 2026-12-04**; reviewed `.github/workflows/quality.yml` and `.eslintrc.json`; Node 20/22 Quality Gates run #44119059326 passed compile, Jest and ESLint. Findings and scope limits are recorded in the 2026-12-04 coding-review continuation. The branch remains 48 commits behind main and is not a merge candidate without rebase/reconciliation.
- `ci/enforce-immutable-authority-action-pins` — `bfcac60fac94875c3c369c585ecc6980ae3a4855` — **reviewed at exact head on 2026-12-04**; unique one-commit delta adds a pre-build pin validator. Exact-head run #45589370471 failed because the validator reads the workflow file before checkout; descendant PR #145 adds bootstrap checkout and `persist-credentials: false`. Blocking follow-up: regex scanning is not YAML parsing and can miss quoted `uses` keys/flow-style steps; review comment #7414929493. PR #144 remains draft/open; independent review pending.
- `ci/lock-authority-cargo-dependencies` — `33ca68877f087fded146f814c33dc56ded80a550` — **reviewed at exact head on 2026-12-04** (PR #153 comment #7414973378); committed Cargo.lock v4 and registry checksums reviewed; release build uses `cargo build --locked`; five-commit clean descendant of #152. Exact-head Contract Validation #45595708190, Rust Core Tests #45595708243 (9 targets), and Authority Native Artifact Builds #45595708957 (4 targets + VSIX checks) passed. Trusted-main attestation skipped on PR event as expected. No new defect confirmed; `--locked` scope is only the native release build step. Inherits #145 YAML-aware action-validator finding. Independent review pending.
- `ci/native-filesystem-platform-matrix` — `6411f55e71497e7484ca368a38f3781106ba024a` — reviewed at exact head on 2026-12-04 (PR #113 comment #7414995379); unique platform-matrix delta adds explicit Ubuntu 22.04/24.04/26.04 labels and updates runner evidence. Rust Core Tests #45354964372 passed all nine jobs including Linux bind/ext4 and Windows NTFS/macOS APFS fixtures. PR #113 is already merged into its feature-stack parent (not main); no default-branch merge inferred. Doc table heading should clarify that expanded Ubuntu rows cite #45354964372, not initial #45353310385. Independent security review and native adapter findings remain.
- `ci/pin-authority-workflow-actions` — `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206` — **reviewed at exact head on 2026-12-04** (PR #143 comment #6075911378); unique 14-line workflow delta pins all six third-party action references to immutable commit SHAs. Exact-head run #45589239943 passed native builds and VSIX packaging; trusted-main attestation skipped as expected for PR event. Remaining caveats: `dtolnay/rust-toolchain` still defaults to moving `stable` (tracked by #152), and checkout credential persistence is true on this branch; descendant PR #145 disables it. The descendant action-pin validator still has the YAML-regex parsing finding recorded in PR #145 comment #6075946519. Independent action-source/bundle review remains outstanding.
- `ci/pin-rust-toolchain-version` — `d2a574aaf3446a092c2106a082cbf166ea6c963a` — **reviewed at exact head on 2026-12-04** (PR #152 comment #6076069150); unique workflow change pins `toolchain: 1.100.0` while retaining the immutable toolchain-action SHA. Exact-head Authority Native Artifact Builds #45592636656 passed immutable-action validation, four native targets and VSIX packaging/archive membership; trusted-main attestation skipped as expected on PR event. No PR-local defect in this narrow change. Cargo.lock absent and dependency resolution remains floating (descendant PR #153 addresses lockfile); runner images/linker/SDK and crates.io inputs remain outside this compiler pin. Inherits PR #145 regex-only YAML action-validator finding; independent review and lockfile integration remain.
- `ci/rust-core-tests` — `3df285889d0cb4215c614fd13bf60d69314bac76` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `ci/ubuntu-version-matrix` — `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `ci/vsix-package-boundary` — `dcb4993530424ee4c828cde7fd6bcf49eaa59643` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `consolidation/validated-feature-stack` — `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `contract/workspace-read-request-v1` — `76cbb675e132053fd5e35b9e3d986b717cdac4aa` — reviewed at exact head; blocking Rust/TS control-character mismatch, JSON Schema character-vs-byte length mismatch, and integer lexical parity test gap in PR #96 comment #7411272960.
- `design/approval-snapshot-binding-v1` — `c990d4e086f0572a7d168ed9627875903aabda27` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `design/authenticated-approval-boundary` — `b2e15bcf701cbd9045b4c1d6b232e3a166211706` — reviewed at exact head; trust-boundary ADR and platform survey correctly keep authenticator selection/replay/time/target-freshness as gates; inherits stale PR #73 docs finding #7411042825 and PR #79 ID-bound finding #7411060431. Review comment #7411083312.
- `design/authority-approval-binding-v1` — `0697bc834049c2ad7dd82d81dc4a753c70c12d26` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `design/authority-approval-issue-consume-contract` — `25c15b442f1afa2994caed2039b7735a5cff9bfa` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `design/authority-workspace-protocol-v1` — `a5e3cc4ffd3342bf71bb1ca9e8a1bfc4a2293a22` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `design/rust-authority-snapshot-integration` — `17ab28990bda36fd223cecf7e543ddd40bd1251b` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `design/rust-sidecar-stdio-protocol` — `1623ad08aa05e6e6e997c54015a7d185d47c407a` — reviewed at exact head; NDJSON schema/docs scoped to proposal evaluation; raw duplicate-JSON-key detection absent from schema tests. Finding posted in PR #92 comment #7411212525.
- `design/secure-workspace-read-acquisition` — `4acbee29e26fc93896c9f74c6adffe89f4c555cc` — reviewed at exact head; handle-relative acquisition design and platform-specific gates appropriately scoped; inherits PR #96 contract parity and PR #94 transport findings. Review comment #7411281917.
- `docs/accurate-capabilities-and-limitations` — `bd561a604a29aa52f5fca8c938419ba683c20d74` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/authority-attestation-verification-readiness` — `71523ae58a98a8faf168094b38ab98cd8fefee68` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/authority-runtime-verification-contract` — `71e64e8ce84da231c0222b20fca987d30b6543d1` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/complete-typescript-operation-inventory` — `3416964f94bf021ff8295b82d05f21c12a045ed2` — reviewed at exact head against source files; RAG 1 MB stat filter is not a hard read cap because stat/read are separate and readFile is unbounded. Finding #7411303861; correct doc and keep full transitive inventory pending.
- `docs/local-storage-ipc-security-boundary` — `867cad59ed6c0f2c85b315cf22b7bc72d8b10413` — live head advanced after the prior exact-head review; current head remains pending review. Previous review at `a9328a73b01c12b8827af62850fb89ec60e65abe` is not silently carried forward.
- `docs/macos-firmlink-xnu-security-audit` — `903f736a9f60b7cfef411b3c3d1a36b136e249e7` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/macos-volume-boundary-validation` — `adff4bb5b62ee27daf8a064ac73b5dda0e1da8e8` — reviewed at exact head; new f_fsid scope text is accurate, but stale PR #73 enforcement claims remain in the prior roadmap/security-note paragraphs and PR count includes issue #74 as a PR. Corrections requested in PR #78 comment #7411042825; keep pending acceptance until corrected.
- `docs/native-filesystem-roadmap-status-2026-11-24` — `c28d09b5671952889b1a376c5c1606b3379d4b34` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/project-progress-tracker` — `8de63eaaf76fb40e79580df8b4a7ba3e594603e3` — live branch tip at pre-update census; tracker-only branch, not a product-code review. This documentation update advances the branch again.
- `docs/protocol-v2-production-integration-gap` — `4a2be06d7fcb408b2141c3af7b77882c78d4c720` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/reconcile-project-roadmap-2026-11-24` — `4a013692e3ddc4e8adb29ca3e6f425ef40c34610` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/release-status-readme-accuracy` — `459370a9f031b57919a283a5e9c2abbd1b7e4203` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/roadmap-snapshot-approval-status-2026-11-24` — `3374c1eeba68962f5413ef9039cfa5b494b23e7b` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/tracker-mainline-reconciliation` — `fd767ba12f71cf102b71d584844704caaaff9ed1` — live branch tip at census; documentation branch, code review pending. — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/typescript-privileged-operation-inventory` — `c953b8ccc4cb729a70c2281b5de6324f7c8946dd` — reviewed at exact head; inventory/migration gates reviewed; literal `\\n\\n` formatting defect in RAG section posted in PR #95 comment #7411257617.
- `docs/update-authority-roadmap-stages` — `ac326d40baacbab266dc5f06ca7c8da62862c7a9` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `docs/windows-nt-ffi-sdk-audit` — `2c878152d06301f5cd84ab0d14083bf04d3f3e09` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `feat/macos-bulk-firmlink-preflight` — `a52d5b64929c10c3596b45db38ca902ac8f88ecc` — independently reviewed exact head; hardened bulk parser and synthetic fixtures verified; 129 macOS tests passed, 1 ignored; inherits APFS cleanup, issue #74 and parent protocol gates. Review comment #7411409962.
- `feat/macos-bulk-firmlink-preflight-rebase` — `bf2d918a761f8b2ef5f93316674f293a63046e80` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `feat/macos-firmlink-runtime-capability` — `15e9a8ce6d7d1a974fc04e369e8fffb899119916` — reviewed at exact head; pre-open `ATTR_CMNEXT_NOFIRMLINKPATH`, retained-handle path/volume cross-checks and macOS regression passed; inherits parent protocol, APFS cleanup and same-volume firmlink acceptance gates. Review comment #7411398821.
- `feat/real-streaming-provider-tests` — `7ce37bbc8ef3d46a57487f5c251be2ccb8f571aa` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `feat/retrieval-evaluation-baseline` — `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `feat/rust-sidecar-stdio-server` — `9b884836ee1b76aee60be0217d478edb124263db` — reviewed at exact head; bounded Rust child stdio server/DTO/tests checked; blocking duplicate JSON key handling and request-limit off-by-one findings in PR #93 comment #7411231814.
- `feat/safe-patch-preview-rollback` — `d75ddc50268f24665106c99eb5390a5dee0a442c` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `feat/typescript-rust-sidecar-client` — `d30c70c5f485b2905aed78dd16bb593af3089d8b` — reviewed at exact head; blocking proposal-ID binding, strict response/capability validation, duplicate-key parser and full-source lint scope findings in PR #94 comment #7411248227.
- `fix/typescript-sidecar-proposal-binding-and-json-duplicates` — `b2ab397d794f0a9b3c3e048ca2e923a9ea2e1357` — **reviewed at exact head on 2026-12-04** (PR #177 comment #7415109715); submitted proposal ID is validated and decision proposal ID must match; recursive duplicate-key scanner checks decoded object keys before JSON.parse. Exact-head TypeScript CI #47352006953 passed Node 20/22 install, compile, Jest and lint. Follow-up coverage requested for escaped-equivalent duplicate keys and deeply nested frames. Author review only; independent review pending.
- `fix/audit-event-contract-parity` — `8b8273eb6672f33fefd83d7a795449a7e295ec55` — draft PR #181; Rust audit-event validator/schema parity changes and regression tests submitted. Contract Validation #47392855340 passed; Authority Native Artifact Builds #47392855360 passed all 4 target builds plus VSIX packaging. Rust Core Tests #47392855298: 8/9 matrix jobs passed; macOS 26 remains queued. Independent review pending.
- `fix/canonical-proposal-id-validation` — `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8` — reviewed at exact head; shared ASCII proposal-ID grammar is enforced in Rust, TypeScript and schema, and decisions are bound to the submitted proposal ID. Exact-head TypeScript CI #47387740104, Rust Core Tests #47387739901 and Contract Validation #47387739935 passed; native arm64 macOS build #145232686256 was cancelled and VSIX packaging skipped, so artifact validation remains incomplete. Independent review pending.
- `fix/authority-action-pin-validation-checkout` — `e439dd86ae40aed01cf348bc32bc051bef7a74f6` — reviewed at exact head (PR #145 review #6075946519); bootstrap checkout uses a pinned SHA with `persist-credentials: false`, and build/package checkouts disable credential persistence. Exact-head run #45590338482 passed validator, four native builds and packaging/archive checks. Inherits #144 regex/YAML parser evasion finding; independent review and explicit Rust compiler-version pin (#152) remain.
- `fix/linux-snapshot-exact-read-length` — `03a315d836b26aab043a26e849410664778defe9` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `fix/macos-diagnostic-probe-record-bounds` — `8efafe468260b6a9edfa54132a2225b117cd3c57` — **reviewed at exact head; blocked/pending remediation**. PR #174 review comment #7415513042: bulk parser requires `ATTR_CMNEXT_NOFIRMLINKPATH`, but `main()` never sets `attrs.forkattr` in the `getattrlistbulk` request; no exact-head CI run found.
- `fix/macos-diagnostic-probe-record-bounds-v2` — `53d9285c7b1410431c095b786f9e1434473ef6c9` — **reviewed at exact head**. PR #175 confirms the #174 missing-forkattr request is corrected (`attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH`, `FSOPT_ATTR_CMN_EXTENDED`); exact-head Rust Core Tests #46455375665 passed Ubuntu/macOS/Windows. Inherited `getattrlistat`-error descriptor-continuation finding remains tracked on #176; same-volume nested-firmlink evidence and issue #74 remain open. Review comment #7415549870.
- `fix/retrieval-evaluation-dedup` — `c9de1650dc383dceaf9288d119ba077b585067fc` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `fix/typescript-portable-path-c1-controls` — `7477b4146be22b75d39c5096d22256018710b4a0` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `fix/typescript-sidecar-ci-scope` — `590ba5c5462223b21e85e6484357f7fbbed32e81` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `fix/rust-authority-duplicate-json-key-rejection` — `b1b6f5a973b90238ae04536e543389eb19b99fe2` — reviewed at exact head; raw Rust v2 frames are duplicate-key scanned before `serde_json::Value`/DTO construction, including decoded escaped-equivalent keys, nested objects and a 128-level nesting bound. Exact-head Rust Core Tests #47385982026 passed 9/9, Contract Validation #47385982025 passed, and Authority Native Artifact Builds #47385981932 passed all four native builds plus VSIX packaging. Independent review pending.
- `fix/security-decision-required-message` — `9ea7747b10ccc4ce45ea555b21ca99e778fab9e0` — draft PR #183; schema, Python and Rust serde regressions submitted for the required `message` field. Contract Validation #47394373901 passed. Rust Core Tests #47394374104: 7/9 jobs passed and 2 macOS jobs queued. Authority Native Artifact Builds #47394373912: 3/4 target builds passed and 1 queued. Independent review pending.
- `fix/v2-relative-path-byte-limit` — `2e5269b8d64f800c95bccea86e185a90ef09dbc4` — draft PR #180; source self-review recorded, independent review pending. Exact-head TypeScript CI #47391046930, Contract Validation #47391046925, Authority Native Artifact Builds #47391047005 and Rust Core Tests #47391046934 all passed; all 9 Rust matrix jobs completed successfully. Do not count as independently reviewed or security accepted.
- `hardening-path-boundary-tests` — `392cd82af24d9bb34fcaf8a992cfbc8e4a8dea09` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `impl/authority-approval-protocol-v21-rebased` — `8f5bdc351896962d052058353cdf33acf88e1aa5` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `impl/authority-approval-protocol-v21` — `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `impl/authority-approval-registration-binding` — `387ea67fc6bae0d8352e566890f0b7b195c6dbcf` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `impl/authority-protocol-v2-dtos` — `805c4fb3cbacfd8f79da87faa06c06342ff3a269` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `impl/authority-protocol-v2-session-state` — `77d0c78b0e6a07685481ff47cba9a58c65ca427a` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `impl/typescript-authority-protocol-v2-client` — `328ad3d338f7da9cf31ec3aa72be531ad4a2e615` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `integration/snapshot-approval-native-stack` — `14ce4d420c401d3e5ddf4e1983e7816de8974444` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `investigate/macos-apfs-volume-identity` — `dc3de28df3b7e4ad19db5f01ddd7f4664cc862a5` — reviewed at exact head; native macOS probe shows `f_fsid`/mount source distinguishes System and Data volumes although `st_dev` matches; diagnostic-only, no enforcement. Review comment #7411014525; issue #74 remains open.
- `investigate/macos-fcntl-nofirmlink` — `cdaf70e0fa835f8df61ae13148721f782bcbe779` — reviewed at exact head; F_GETPATH/F_GETPATH_NOFIRMLINK rename stress and ATTR_CMNEXT_NOFIRMLINKPATH outputs verified; sandbox denies command 102; diagnostic only. Inherits APFS detach cleanup finding #7411356671. Review comment #7411376589.
- `investigate/macos-firmlink-native-records` — `09d9e66718589ae1e10fc36d8adcf001cc74873d` — reviewed at exact head; raw C probe confirms tested `/Users`, `/Applications`, `/Library` entry flags and path/handle queries return `0x00100000`, not `SF_FIRMLINK`; diagnostic-only, no production enforcement. Review comment #7410998796; issue #74 remains open.
- `investigate/macos-stat-firmlink-flags` — `52202489cb1deafe0cadf8e45b6c4a906a5ce7b2` — reviewed at exact head; BSD `fstatat`/opened-handle flags also report `0x00100000`, not `SF_FIRMLINK`; diagnostic only. APFS cleanup still suppresses detach failure; finding #7411356671.
- `main` — `a9a77ea4d7c2323598684142037650d8b184e655` — live default-branch tip at census; baseline reference, not counted as a reviewed product feature branch. — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/action-approval-binding` — `28a0c286fd11a650ba6fd7bfa2a72385d9130b43` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/approval-monotonic-deadlines` — `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602` — reviewed at exact head; dual wall/monotonic deadlines checked; blocking pre-lock stale clock sampling, unbounded deadline HashMap, and post-commit orphan deadline findings posted in PR #86 comment #7411141711. Fix required.
- `security/approval-snapshot-binding` — `94f73c4163f2e9e3fa520e780b00f77cf4d65309` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/approval-store-concurrent-consumption` — `a2cad679a5f9e8402c81c5848ff92450c5f19aa7` — reviewed at exact head; SQLite IMMEDIATE transaction, 5-second busy timeout, conditional single-use UPDATE and two-connection test reviewed; CI passed. Inherits PR #79 unbounded challenge-ID finding #7411060431. Review comment #7411071900.
- `security/approval-store-input-bounds` — `659b6c07e2331454a46a74576b48ac3993d95975` — reviewed at exact head; digest and SQLite i64 timestamp validation correct; challenge ID remains unbounded. Finding posted in PR #79 comment #7411060431; add max length/control-character validation before acceptance.
- `security/audit-event-contract-validation` — `f2317609132a3e6bc5e5e5f2df9b5e5003923ad5` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/authority-build-provenance-attestations` — `171f3c3d4197b463135baf8fd0b018c39a2d3ec5` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/azure-identity-4131-msal51-node20-candidate` — `96dda1f0ddb81dbc6b4f7ce56b023bef55cfdd47` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/azure-identity-4141-msal71-candidate` — `3e002b0d49383fd2515cc2389d4981753f8a1b4f` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/azure-msal-uuid-remediation` — `3350ef8c336efa11a37e81a21c65d3c141bb6f0d` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/azure-node20-compatible-candidate` — `6025b8ffed313db2828161687c5359a38bf2b814` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/bound-approval-challenge-cache` — `f5ea3aab794ecf752a4c107cfeb325d262fc1e92` — reviewed at exact head; 1,024 deadline cap/pruning verified; blocking map-mutex→SQLite lock-order inversion posted in PR #88 comment #7411168032. PR #89 changes lock order.
- `security/bounded-filesystem-ops` — `cd4b1093d673851ea9cccafea06ed93399477f79` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/brace-expansion-node20-candidate` — `513f4a640c277a146f59c43da017512af233d52d` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/canonical-action-digest-v1` — `ac55ef066da67ac41bc67237b2533c5b99f3f15b` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/controlled-write-design` — `d160b4b414e3162ccd4dfe064b839028e409d661` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/cross-language-contract-verification` — `18706772f4c78c917a0db7870da512c44c66fd9c` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/fifo-snapshot-rejection-test` — `4e50bc372ba1c3ea27a525737da2712fe09e4118` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/glob-minimatch-node20-candidate` — `562bad242a10ce0dadddfa980441dd8572a4d943` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/invalidate-approval-challenges-on-restart` — `4763e74c1e5c761e5e064d46340587188d0b3523` — reviewed at exact head; persisted process epoch and stale-handle checks reviewed; restart test injects epochs in-process, not a real subprocess. Inherits PR #83 stale-clock-before-lock finding #7411104564. Review comment #7411128258.
- `security/isolate-vsce-node22-toolchain` — `a57073ec581cd15ff022c63429f7c760fe1ef709` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/linux-intermediate-directory-race-tests` — `c4371895e3d7e447aa05c5a694f2c6d76575c186` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/linux-no-mount-crossing` — `31f7bc93702ba393d87ce9650f339c92d327ba68` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/linux-openat2-acquisition-design` — `fa98375916c77e4ac99dc71f65b38a4aac2e3e20` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/linux-openat2-snapshot-adapter` — `aed9b690a930168f70a2c9be9bc8ed3f71a524f6` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/linux-root-handle-acquisition` — `03c07d372193a38c5e40d34bb00da791fb52897b` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/linux-snapshot-adversarial-tests` — `10a0762ab93f9f6f9491b21e48429cf28efde0f2` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/macos-apfs-filesystem-admission` — `b15e48ec836b7713e90d461f00d2010544265d44` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/macos-firmlink-volume-identity` — `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` — reviewed at exact head; retained-handle `f_fsid` compared at root/intermediate/final descriptors; System-to-Data same-`st_dev`/distinct-`f_fsid` test passed on macOS. Review comment #7411028049. Same-volume firmlink behavior and independent Darwin ABI review remain open.
- `security/macos-handle-snapshot-adapter` — `ef155b669cd82a1b502a3790efd282034adfc483` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/msal-uuid-11-node20-candidate` — `f718d30afa0d2571fdd5110ce9ed029cad59c80c` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/native-filesystem-api-review` — `e7dab6d7f39916b17253d79323fd498fbff9149e` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/native-workspace-adapter-factory-v1` — `2238a9786d44344c0bde64364a99dc8708b540e6` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/nonblocking-snapshot-open` — `c5c851a902f9514c8505492fc60edc2afefba7a5` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/npm-audit-report` — `96bf0598bb15fc0b9e76f92ad55ff97055f030e8` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/npm-lockfile-reconciliation` — `29f6d2a62608f9b57a15b97ba5f0e9fd8850f07c` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/npm-semver-remediation` — `30964e93f1e6523ef0c6466a9208df9e1e5c4aed` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/patch-proposal-validation` — `37ea33ffe9be17b1fdbd2bd3f4095556e376a0d7` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/persistent-approval-replay-store` — `4b8b7fe42c7ce2ab7398951dd77006d6772d0995` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/persistent-approval-retention` — `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9` — reviewed at exact head; 4,096-row cap, 256-row pruning, transaction serialization and consistent SQLite→cache lock order reviewed. Inherits pre-lock clock sampling finding #7411104564/#7411141711. Review comment #7411177392.
- `security/platform-authenticator-review` — `a53dc3190b7ef6c00243d997e432355f164e04aa` — reviewed at exact head; Windows WebAuthn, macOS LA/Secure Enclave and Linux libfido2 capability claims appropriately scoped; no authenticator selected. Inherits PR #86 blocking runtime findings #7411141711. Review comment #7411154354.
- `security/portable-invalid-character-tests` — `92870126190dbafab247cb05957e6f7e6e748f0d` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/portable-snapshot-path-hardening` — `7bbfb77e4068038eade910115db67621704d65ef` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/random-approval-challenge-nonce` — `a89300917000fbc08d0fdfa50d48eef9320f6b62` — reviewed at exact head; OS CSPRNG 256-bit nonce generation and strict 64-hex consume validation checked; exact-head CI passed. Inherits PR #83 stale-time finding #7411104564. Review comment #7411111484.
- `security/reject-hardlinked-snapshot-targets` — `4ff60bd3c0b4691aa8d3df27a5ff928819875045` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/remove-unused-uuid` — `62c46a0fab38dc40affc0eacff0040fda3bac835` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/rust-audit-event-dto` — `3848db1aa6989d36ec32e7b98a2ebce1ecdc2416` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/rust-core-policy-prototype` — `a69941d7bd540e5524e5d3750c55a6346225518b` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/rust-owned-approval-clock` — `2b19247d975ba7800ec2a030d0d94366aeaf2665` — reviewed at exact head; Rust-owned clock/TTL/rollback guard checked; blocking stale-time-before-IMMEDIATE-lock finding posted in PR #83 comment #7411104564. Fix and add deterministic lock-wait expiry test.
- `security/rust-workspace-path-validation` — `76e770b305a7433e493c037853c571f466e5006a` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/rust-workspace-registry-v1` — `4142b0dd89fab1dff745865104d4f4aefe9c9ee1` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/security-decision-contract-alignment` — `0be5e964591139f3ac6e1fda324aff337975932c` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/semver-safe-audit-remediation` — `61493bd36f945a7992979ffafc5862b606cd05fd` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/semver-safe-transitive-audit-remediation` — `c14f500eef2c05d62ea975a010c9ff05d87214f1` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/shared-portable-path-validator` — `93b42540956ff531d99c3c7a8abddbff425d401b` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-adapter-request-integration` — `35c56b8b3104dad6a7cb8f5e1ebe22f08603f826` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-bound-approval-store-v1` — `13e286f29d110e96fe80e2c87a3f75954ba20da3` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-capture-request` — `ae730c9c92e22d11780c77f095c9f4eec044bb3e` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-capture-trust-boundary-audit` — `fb2068ed28b2295045c037fcab747ce551b92efc` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-contract-builder` — `81a1593dff46d143948efe98da2ca59f2007b6f1` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-identity-captured-length` — `3394e0d515a109f3c920052a4f416b37e9ca410d` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-mutation-detection` — `450f2968af7294a8d8f2e8a92cd2779aede630db` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-mutation-detection-tests` — `1c57f24a236ef945076060dd440d7841abdf360c` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-payload-validation` — `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-rename-race-assert-success` — `8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/snapshot-rename-race-tests` — `12354f7e0cbc2a941f93fe3987f9276625b6712d` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/sqlite-storage-bounds` — `61330e6564e6067a56bfd0ff582dffefc72d6c9d` — **implementation updated; exact-head review and CI pending**. Moves both clock samples after SQLite IMMEDIATE transaction acquisition and adds two-connection lock-wait regressions plus issue rollback coverage. Initial exact-head CI on intermediate commit `584b19b55c859ddcd46ea0d329bf291526dd3bfb` failed to compile the test callback (capturing closure incompatible with rusqlite's fn-pointer API) and flagged one mutable binding; corrected in `61330e6`. New-head CI #47366482266 / #47366482273 is running.
- `security/strict-unified-diff-validation` — `0f150641e8eba9b1e5b5bf7605c3533cf952dcf3` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/typescript-eslint-v7-remediation` — `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/typescript-eslint-v8-remediation` — `198645acb8639362c28032387044ff9ace5b930b` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/typescript-operation-regression-gate` — `488fe97d9276570239c29e7964aefa43cdfee5b9` — reviewed at exact head; CI failed both Node versions at lint before static step; duplicate CI step, baseline false positives, incomplete AST syntax coverage and no inventory linkage. Findings in PR #99 comment #7411327335.
- `security/windows-bounded-file-snapshot` — `a4bae545566a8e5961ea2aa0b7c3f824d02646ba` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/windows-ffi-x64-abi` — `624a106af15542a7863f10a04a38d5e550c1c28c` — reviewed at exact head; x64 layout assertions checked; independent Windows SDK-header/ABI verification remains pending. PR #64 remains draft/open.
- `security/windows-file-id-info` — `f79c1c381ce0ac2657373b0ad7927c103bd885be` — reviewed at exact head; FILE_ID_INFO/no-fallback/identity scope checked; independent SDK and supported-filesystem validation remain pending. PR #66 remains draft/open.
- `security/windows-native-root-prototype` — `ac7ceaee73a3d49b87d88dd5e531dc9c3fd71563` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/windows-ntfs-allowlist` — `2ddfcaba9cea4a4210c141553c8b30b709c431f9` — reviewed at code head `468a248f26b3a4c8c989739caa570db1ba7bf285`; documentation-only review follow-up at current head `2ddfcaba9cea4a4210c141553c8b30b709c431f9`; handle-bound filesystem identity finding remains open, independent native approval pending.
- `security/windows-path-validation-cases` — `f4d090d43c39c4718ccc95f98a46bf2cbd7275dc` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/windows-root-handle-acquisition-gate` — `b2f93a0f6c1bbd851053049b57ff3c6c91693789` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/windows-root-handle-proof` — `8ea94d4323b0b468877dfcab5a1581e2ae59f402` — review state: reviewed at code head 555ad8763fac5b6ac580898240940acf87a9829b; documentation-only follow-up at 8ea94d4323b0b468877dfcab5a1581e2ae59f402; independent approval pending.
- `security/windows-snapshot-acquisition-design` — `5df9f48048005a15234e18dc2dd6ded35c2e8ac5` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/windows-superscript-device-names` — `63c3c56d7a62eb885994c2fdeaff89c19e97c7f5` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/workspace-snapshot-adapter-contract` — `700bdbd6422c07baa6d2849c38493d5f002f16e6` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/workspace-snapshot-adapter-research` — `47b07b50526db530a96d7691fe05e934be932c94` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `security/workspace-snapshot-contract-v1` — `b073397fc0438d5913a71682aeb466104333c22e` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/authority-artifact-verification-contract` — `71bfe8cda54cc58f60f0028e970f70fa6819e428` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/authority-v2-adversarial-handler` — `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/canonical-action-digest-edge-vectors` — `34f51ac1e165ff141e67f44d592aebbb2b72c383` — draft PR #182; shared TypeScript/Node/Python edge vectors submitted. Contract Validation #47393977598 passed (Python schema/example tests, Node 24 TypeScript digest runner, and Rust core tests). Independent review pending.
- `test/linux-bind-mounted-workspace-root` — `ddee8b86b00debbf55912540df986b273ec832dd` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/linux-distinct-filesystem-mount-boundary` — `a816d32c01b9bc910d0345f7648b74e823299e69` — reviewed at exact head; distinct-device ext4 loop-mount test, sentinel, RESOLVE_NO_XDEV rejection, exact-head Ubuntu/macOS/Windows matrix and cleanup verified; review comment #7410968959. Inherits PR #71 bind-cleanup finding #7410956765.
- `test/linux-real-bind-mount-boundary` — `dc5f51419261011d4971076693457bcec7562e17` — reviewed at exact head; same-device real bind-mount sentinel and RESOLVE_NO_XDEV fail-closed assertion reviewed; cleanup masks umount failure and finding posted in PR #71 comment #7410956765. Fix and rerun Linux CI.
- `test/linux-tmpfs-mount-boundary` — `143587fcd6394dea41f886d9a7957f147761711d` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/linux-tmpfs-workspace-root` — `27e565bd3da80b797766ad2cb27aad648e7416b3` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/macos-15-firmlink-matrix` — `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/macos-26-intel-firmlink-matrix` — `6f0979aa9a78030d8cc29d44c799a37bb3a6b5d1` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/macos-bulk-record-parser-hardening` — `e5aa965e1e994012a3d766c720acf541c533b387` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/macos-bulk-record-parser-hardening-v2` — `2d2a153c8775f075f69bd79a162be550bea11472` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/macos-diagnostic-c-record-fixtures` — `43402287a16e6aaa5b7f0d16db91962266c2cea7` — live head advanced after the prior exact-head review; current head remains pending review. Previous review at `36bbc51c4c6934438c18e5400d265857efc5182e` found the JS ID trailing-line-terminator and path-API error-continuation issues; refresh the review at this head.
 ID regex accepts trailing line terminator; path-API error currently suppresses independent fgetattrlist probe. Review comment #7411460145.
- `test/macos-firmlink-extended-bulk-evidence` — `bee16c6261bbe614010d407626f3b8b8292bd586` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/macos-firmlink-volume-boundary` — `eb0928ff1519b6c3606823ff41433fbc8ecf2004` — reviewed at exact head; no firmlink enforcement/test exists in current diff; only diagnostics and nested-APFS test run. Blocking finding posted in PR #73 comment #7410981718; earlier signal mismatch #7121196759 remains unresolved.
- `test/macos-intermediate-directory-swap-race` — `147164f5e28359dc4a3cbb59bc43d8c38c57eb8a` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/macos-nested-apfs-mount-boundary` — `b9159e4f41f4338c0386022f293743e41b45c94a` — reviewed at exact head; APFS sparse-image fixture and distinct-device boundary assertion reviewed; blocking cleanup finding posted in PR #69 comment #7410946984. Exact-head tests pass, but detach-failure cleanup must fail visibly and preserve the backing image.
- `test/macos-nested-firmlink-preflight` — `db225ce9e29b73d92afd095b7b028d2fa45f29d8` — reviewed at exact head; compared with PR #173, confirmed direct `preflight_entry_path()` rejection and correct preflight-before-`openat` ordering in `capture()`; no end-to-end no-open/no-read claim. Native C bulk probe verifies mapped Data-volume paths. Review comment #7415632852; issue #74 and independent native review remain open.
- `test/macos-nested-system-data-mappings` — `9e36e45b46f4becf4e84fb18d3a465ce84a26257` — independently reviewed exact head; OS firmlink-map nested System/Library entries and direct preflight rejection checked; claim correctly excludes capture no-open proof. Review comment #7411488334; issue #74 remains open.
- `test/macos-openat-resolve-beneath-firmlink` — `9786b155d7716fdf9699fd86fc593f4b90307d2e` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/windows-final-file-mutation-race` — `f2e5c0a27ec6cad8a1039a7e4477615d61720718` — reviewed at exact head; deterministic writer/capture overlap finding posted in PR #59 comment #7410904464; exact-head CI passed; keep pending acceptance until overlap synchronization is fixed.
- `test/windows-intermediate-reparse-race` — `c6d74d0319acc237b28ae3bf1e4bec3a499b5d4d` — reviewed at exact head; deterministic junction-window finding posted in PR #57 comments #7410855984/#7410874229; exact-head CI passed; fix pending.
- `test/windows-junction-race-retry` — `2471e6ea950c6ca24895e02982c936f0dff47d20` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/windows-obj-dont-reparse-runtime-probe` — `5b55ac42231aae4253830c545dc430c400d2d16f` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/windows-preexisting-share-conflict` — `6b101dee9dcad77d048812c2311b4970c15f5030` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/windows-real-volume-mountpoint` — `f07175b81f7e6c0526f08c829adb18b6db22dc43` — reviewed at exact head; real secondary NTFS VHDX/mounted-folder fixture, distinct volume GUIDs, fail-closed capture, explicit test invocation and cleanup verified from Windows logs; review comment #7410934595. NTFS/hosted-runner scope only.
- `test/windows-sdk-abi-probe` — `34392a1594160fa616944d6e8aca5e64dd640471` — review state: pending unless a dated coding-review entry explicitly records this exact head SHA; branch census alone is not a code review.
- `test/windows-symlink-reparse-coverage` — `0f955a203aef37535c35e3d328a570f1e41fc6cd` — reviewed at exact head; symlink creation fails test rather than silently skipping; descendant PR #59 Windows matrix exercised both tests successfully; inherits unresolved PR #57 finding. Review comment #7410910842.
- `test/windows-volume-mountpoint-coverage` — `43b4397877885a8c5277bb83d642051468ab9a32` — review state: reviewed at code head 92d9d75f3cb886da4849f3213f8465292fbab6cf; documentation-only review follow-up at current head 43b4397877885a8c5277bb83d642051468ab9a32; real two-volume mounted-folder test remains outstanding.

### PR #58 — preliminary CI reconciliation for next review

- PR #58 exact head `0f955a203aef37535c35e3d328a570f1e41fc6cd`; draft/open. Rust Core Tests workflow #45177367441 is marked failed at workflow level, but its job breakdown shows Ubuntu and Windows jobs succeeded while macOS was cancelled. Therefore this is a cancelled/incomplete matrix, not a demonstrated test failure on the executed platforms. Contract Validation #45177367465 passed.
- The cancelled macOS job log could not be retrieved (GitHub artifact/log endpoint returned BlobNotFound). No cause is inferred. Re-run or obtain a fresh exact-head macOS result before calling the Rust matrix green.
- No PR #58 review submissions or inline threads were present at the last check. Its code review remains the next task: inspect symlink creation assertions, ensure the Windows test actually runs without silent skip, then confirm the macOS matrix outcome separately.

### Next review order

1. PR #67 `security/windows-ntfs-allowlist` — review the handle-bound filesystem query, explicit NTFS allowlist, failure handling, and descendant volume consistency.
2. PR #64 `security/windows-ffi-x64-abi` and PR #66 `security/windows-file-id-info` — inspect ABI/layout and stable 128-bit handle-derived identity claims.
3. PR #57–#59 and PR #70 — review intermediate reparse races, symlink coverage, final-file mutation, and real secondary-volume mount-boundary behavior.
4. Continue remaining native adapter/platform branches in dependency order, then authority/approval, CI/dependency, and documentation branches. Reconcile each exact head before marking reviewed.
5. **All branches reviewed: NO** until all current branch heads have dated review records.

### Change log — 2026-12-02

- Updated live branch inventory: 179 branches.
- Updated live open-PR inventory: 155 PRs.
- Added PR #54 macOS adapter rename-out race finding to the coding-review backlog and updated its security document.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-02 (PR #55 Linux race-test review)

### Live inventory and branch-review status

- Refreshed complete branch pagination: **179 branches** (100 + 79).
- Refreshed open pull-request pagination: **155 open PRs** (100 + 55).
- PR #55 branch `security/linux-intermediate-directory-race-tests` remains at exact head `16c95dea3a40cf2463c8cac35f30ca99c69b5920`.
- **All branches reviewed? NO.** The inventory is complete, but branch enumeration is not code review. Each branch remains pending unless a dated coding-review entry records the exact current head SHA. The existing exact-head branch inventory above remains the authoritative pending list; no branch is promoted to reviewed by this census.

### PR #55 review result

- PR: [#55 test(linux): exercise intermediate-directory swap races](https://github.com/Veeresh-11/Loco-Agent/pull/55); draft/open; stacked on PR #54.
- Reviewed changed file: `core/loco-core/src/linux_snapshot_adapter.rs`; exact PR head `16c95dea3a40cf2463c8cac35f30ca99c69b5920`. The production adapter code is unchanged; this is a test-only delta.
- Adapter path acquisition uses one descriptor-relative `openat2` call with `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`; no adapter escape was demonstrated by this test review.
- **Finding:** the barrier does not guarantee reader/writer overlap. There is no assertion that a capture ran while the intermediate path was renamed or while the outside symlink was installed, nor that a fail-closed acquisition was observed. The writer may finish before the reader is scheduled and all 400 captures can pass after restoration. The test is stress coverage, not deterministic evidence that the race window was exercised.
- **Required correction:** coordinate a phase where the outside symlink remains installed during a capture and assert fail-closed behavior; add an observed-overlap assertion to the stress phase. Retain the outside-sentinel and digest checks. Do not overstate this test as proving race resistance.
- Exact-head CI: Rust Core Tests run [#45173309705](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45173309705) passed on Ubuntu/macOS/Windows; Contract Validation run [#45173309746](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45173309746) passed. The Linux-only test executes on the Linux runner. CI success does not resolve the determinism finding.
- No independent review submissions or inline review threads were present. A top-level PR comment records the finding. PR #55 remains draft/open; no merge/close/delete action taken.
- Respective document updated: `docs/security/LINUX_SNAPSHOT_ACQUISITION_PLAN.md` on the PR #55 branch with exact-head review evidence, finding, and acceptance criteria.

### Next review order

1. PR #56 `test/macos-intermediate-directory-swap-race` — inspect its test determinism, retained-descriptor behavior, outside-sentinel assertions, and exact-head macOS CI; keep PR #55's correction pending in parallel.
2. PR #53 `security/windows-bounded-file-snapshot` — revalidate current head and unique delta against the Windows adapter review record, including root binding and identity checks.
3. Continue remaining native adapter/platform test branches in dependency order, then authority/approval branches, then CI/dependency/documentation branches.
4. Reconcile every branch to PR ancestry and unique commits. Set all-branches YES only after every exact current head has a dated review record.

### Change log — 2026-12-02

- Reconfirmed 179 branches and 155 open PRs using complete pagination.
- Reviewed PR #55 exact head and recorded the race-test determinism finding in the PR discussion and Linux acquisition plan.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-02 (PR #56 macOS race-test review)

### PR #56 review result

- PR: [#56 test(macos): exercise intermediate-directory swap races](https://github.com/Veeresh-11/Loco-Agent/pull/56); branch `test/macos-intermediate-directory-swap-race`; exact head `459c3f723a88da3fd34f858233ef50bff50f44d7`; base PR #55; draft/open.
- Reviewed `core/loco-core/src/macos_snapshot_adapter.rs` and `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md`.
- **High-priority finding:** test moves the real `nested` directory to `workspace/nested-held-{index}` (still inside workspace), then installs an outside symlink at the original name. This tests symlink replacement rejection but not the retained-directory-descriptor escape: after the adapter opens an intermediate directory, an attacker may rename that directory outside the workspace on the same device before the adapter opens the final file relative to the retained descriptor. The adapter checks `st_dev == root_device`, but same-device equality is not proof of ancestry beneath the root.
- **Required test/fix:** deterministically pause after intermediate directory acquisition; move the opened directory outside the workspace on the same filesystem/device; resume capture and assert no outside sentinel bytes are returned. Implement race-resistant ancestry/confinement, or narrow the claim and keep macOS adapter unavailable for security-sensitive confinement if the platform cannot guarantee it. Do not use a racy path-string check. The symlink stress test also needs explicit phase coordination or observed reader/writer overlap; its barrier alone is insufficient.
- Exact-head CI: Rust Core Tests run [#45174757146](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45174757146) passed; Contract Validation run [#45174756537](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45174756537) passed. CI does not exercise the retained-descriptor rename-out scenario.
- No independent review submissions or inline review threads were present. Top-level PR comment records the finding. PR #56 remains draft/open; no merge/close/delete action taken.
- Respective documents updated on PR #56 branch: `docs/security/MACOS_SNAPSHOT_ADAPTER.md` and `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md` with the exact-head finding and acceptance requirements.

### Next review order

1. PR #53 `security/windows-bounded-file-snapshot` — revalidate current head and unique delta against the Windows adapter review record, including root binding and identity checks.
2. Keep PR #55 deterministic Linux race-test correction and PR #56 macOS retained-descriptor confinement correction as blocking follow-ups; do not accept their green CI as security closure.
3. Continue remaining native adapter/platform test branches in dependency order, then authority/approval branches, then CI/dependency/documentation branches.
4. Reconcile every branch to PR ancestry and unique commits. **All branches reviewed: NO** until every exact current head has a dated review record.

### Change log — 2026-12-02

- Reviewed PR #56 exact head and recorded the retained-descriptor rename-out confinement gap; updated the macOS security adapter doc and development roadmap on the PR branch.
- Reconfirmed complete inventory: 179 branches and 155 open PRs; all branches reviewed: NO.
- No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-02 (PR #53 Windows adapter revalidation)

### PR #53 review result

- PR: [#53 security(windows): add bounded handle-based file snapshots](https://github.com/Veeresh-11/Loco-Agent/pull/53); branch `security/windows-bounded-file-snapshot`; exact head `dd286e0f7efc71ae2f4478ba6a1fd34ce115967c`; base `security/windows-native-root-prototype`; draft/open.
- Reviewed `core/loco-core/src/windows_root_handle.rs` and `docs/security/WINDOWS_NATIVE_ROOT_PROTOTYPE.md`. The adapter is read-only and uses retained volume/workspace handles; descendant directory handles deny delete sharing, final-file handle denies write/delete sharing, and the capture path checks opened-handle type/reparse/link/size and before/after metadata.
- **Acceptance finding:** root admission calls `GetDriveTypeW` and accepts `DRIVE_FIXED`, but does not query/enforce filesystem type. A fixed local volume with an unvalidated/non-NTFS filesystem is therefore not rejected even though the security document explicitly says non-NTFS behavior is not claimed. The 64-bit `BY_HANDLE_FILE_INFORMATION` file index identity also must not be assumed reliable across filesystems without validation.
- **Required follow-up:** enforce the supported filesystem allowlist at root acquisition (fail closed on unvalidated filesystems), or validate/document each admitted filesystem's reparse, sharing, identity and file-index semantics. Keep native `NtCreateFile` FFI layout/calling convention/access mask, `OBJ_DONT_REPARSE` contract, NTSTATUS mapping, and independent Windows-native security review as separate gates.
- Exact-head CI: Rust Core Tests run [#45171377621](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45171377621) passed on Ubuntu/macOS/Windows; Contract Validation run [#45171377675](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45171377675) passed. Windows-only tests execute on Windows; other jobs are not native Windows validation.
- No independent review submissions or inline review threads were present. Top-level PR comment records the finding. PR #53 remains draft/open; no merge/close/delete action taken.
- Respective Windows prototype security document updated with this support-boundary finding and required acceptance gate.

### Next review order

1. Continue native platform acceptance with PR #52/Windows root acquisition and the remaining Windows reparse/mount-point/identity test branches; keep PR #53 blocked on filesystem allowlisting and independent FFI/API review.
2. Keep PR #55 Linux race-test determinism and PR #56 macOS retained-descriptor rename-out confinement as blocking follow-ups.
3. Continue remaining native adapter/platform test branches in dependency order, then authority/approval branches, then CI/dependency/documentation branches.
4. Reconcile every branch to PR ancestry and unique commits. **All branches reviewed: NO** until every exact current head has a dated review record.

### Change log — 2026-12-02

- Revalidated PR #53 exact head and recorded missing filesystem-type admission enforcement; updated Windows prototype security document and PR discussion.
- Complete branch/open-PR inventory remains 179/155; all branches reviewed: NO.
- No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (PR #52 Windows root-handle prototype)

### Repository-wide inventory and branch-review status

- Refreshed GitHub branch pagination: **179 branches** (100 + 79); refreshed open PR pagination: **155 open PRs** (100 + 55).
- Reconciled the exact branch names and SHAs in the existing coding-review backlog against this census. No branch was added or removed. The branch-head list was refreshed to the current census; documentation branches that receive commits during this tracker update naturally advance after the census snapshot.
- **All branches reviewed? NO.** The inventory is complete, but most exact branch heads remain pending. A branch is reviewed only when the dated register records the exact same SHA and inspected delta. Branch census, PR existence, or green CI do not count as code review.

### PR #52 review result

- PR: [#52 security(windows): prototype trusted root and relative directory handles](https://github.com/Veeresh-11/Loco-Agent/pull/52); branch security/windows-native-root-prototype; exact head 52cc705ed21a65d039c96ddfda3e3f01cf75f6bc; base PR #51; draft/open.
- Reviewed core/loco-core/src/windows_root_handle.rs, core/loco-core/Cargo.toml, core/loco-core/src/lib.rs, and docs/security/WINDOWS_NATIVE_ROOT_PROTOTYPE.md.
- Positive implementation evidence: opens a canonical volume-GUID root; traverses one validated component at a time relative to retained parent handles; combines OBJ_DONT_REPARSE with post-open reparse-attribute checks; denies delete sharing on retained descendant directories. Microsoft's OBJECT_ATTRIBUTES documentation supports the intended OBJ_DONT_REPARSE and RootDirectory semantics. Static FFI review did not identify a confirmed struct-layout defect, but independent Windows-native review remains required.
- **Finding 1 — filesystem support boundary:** GetDriveTypeW == DRIVE_FIXED checks drive type, not filesystem type. The root API does not query the filesystem name from the opened volume, so fixed ReFS/non-NTFS volumes can pass even though non-NTFS behavior is not claimed. Require a filesystem allowlist or validate/document every admitted filesystem; fail closed otherwise. This is a support-boundary mismatch, not a reproduced exploit.
- **Finding 2 — test gap:** suite tests an NTFS directory junction but not a true volume mount-point/mounted-folder crossing to a second volume. Add explicit fail-closed test or record why the CI environment cannot create it.
- **Finding 3 — weak rename assertions:** rename(...).is_err() accepts unrelated permission/environment failures. Assert the expected sharing violation/access denied and verify entry/identity remains unchanged.
- **Finding 4 — silent symlink-test skip:** the test returns successfully if symlink creation is unavailable. Report an explicit skip/capability result so CI distinguishes executed coverage from skipped coverage.
- **Native FFI gate:** manual repr(C) declarations and extern system NtCreateFile look consistent with documented structures at static inspection, but require size/alignment assertions, target-architecture validation, precise NTSTATUS/IoStatusBlock handling, and independent native review.
- Exact-head CI: Rust Core Tests [#45169188911](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45169188911) passed on Ubuntu/macOS/Windows; Contract Validation [#45169189020](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45169189020) passed. Windows-only tests execute on Windows; non-Windows jobs do not validate Windows APIs.
- No PR review submissions, inline threads, or prior discussion comments existed at review time. Finding posted as a top-level PR comment. Respective security note updated on the PR branch. PR #52 remains draft/open; no merge/close/delete action taken.

### Next review order

1. PR #51 Windows trusted-root design gate — inspect the exact design against the implementation and ensure every acceptance condition is covered by testable criteria, including volume mount points and filesystem admission.
2. Continue the remaining Windows native branches: filesystem allowlist, FFI x64 ABI, file-ID semantics, reparse/mount-point races, and SDK ABI probes. Keep PR #52 and #53 unaccepted pending native API/filesystem gates.
3. Keep PR #55 Linux deterministic race-test correction and PR #56 macOS retained-descriptor rename-out confinement correction as blocking follow-ups.
4. Continue other native adapter/platform branches, then authority/approval branches, then CI/dependency/documentation branches. Reconcile each exact head before marking reviewed.
5. **All branches reviewed: NO** until all current branch heads have dated review records.

### Change log — 2026-12-04

- Reconciled the complete 179-branch inventory against the prior 179-branch snapshot; no branch additions/removals. Refreshed the exact SHA list.
- Reconfirmed 155 open PRs.
- Reviewed PR #52 exact head and recorded filesystem admission, volume-mount-point coverage, rename assertion, symlink skip, and native FFI acceptance gates in the PR discussion and Windows security note.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.


### PR #52 documentation-head reconciliation — 2026-12-04

- The code review was performed against the PR #52 code head `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. The review follow-up was then committed to `docs/security/WINDOWS_NATIVE_ROOT_PROTOTYPE.md` as documentation-only commit `ac7ceaee73a3d49b87d88dd5e531dc9c3fd71563`; PR #52 now points to that documentation head.
- The Rust Core Tests run #45169188911 and Contract Validation run #45169189020 are evidence for code head `52cc705...`, not fresh CI on the documentation-only head. No code changed in the follow-up.
- Updated the exact branch-head inventory row for `security/windows-native-root-prototype` to the current PR head. The tracker branch's own SHA is necessarily the pre-update census snapshot; this tracker update advances it again.


## Coding review continuation — 2026-12-04 (PR #51 Windows trusted-root acquisition gate)

### Repository-wide inventory and branch-review status

- Refreshed paginated GitHub branch inventory: **179 branches** (100 + 79); refreshed open-PR inventory: **155 open PRs** (100 + 55). No branch names were added or removed from the prior census.
- Replaced the existing exact-head coding-review backlog rows with the live 179-branch SHA snapshot. The tracker branch itself is recorded at the pre-update census SHA and advances when this tracker commit is written.
- PR #51 branch head was reviewed at code/design SHA `555ad8763fac5b6ac580898240940acf87a9829b`. The security document follow-up was committed as docs-only SHA `8ea94d4323b0b468877dfcab5a1581e2ae59f402`; no code changed in that commit.
- **All branches reviewed: NO.** The inventory is complete, but most exact branch heads remain pending. Enumeration, PR existence, and CI do not count as code review.

### PR #51 review result

- PR: [#51 security(windows): define trusted workspace root acquisition gate](https://github.com/Veeresh-11/Loco-Agent/pull/51); branch `security/windows-root-handle-proof`; code/design head `555ad8763fac5b6ac580898240940acf87a9829b`; base PR #50; draft/open.
- Reviewed the complete 101-line `docs/security/WINDOWS_ROOT_HANDLE_ACQUISITION_GATE.md` addition. Positive design controls include volume-GUID root acquisition, retained parent handles, single-component `NtCreateFile` traversal, post-open reparse inspection, no path fallback, bounded read contract, and fail-closed unsupported behavior.
- **Finding 1 — filesystem allowlist not executable:** the document states non-NTFS is unsupported but does not specify a handle-bound filesystem-name query or explicit allowlist enforcement. Require `GetVolumeInformationByHandleW` (or a validated equivalent against the opened handle), an explicit allowlist (NTFS-only if that is the declared scope), fail closed on query failure/non-allowlisted result, and confirm volume/filesystem consistency for descendants. Microsoft documents the handle-bound filesystem/volume query: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew
- **Finding 2 — selected mounted-folder root ambiguous:** host path-to-volume resolution can map a selected mounted-folder root directly to its target volume GUID, avoiding traversal of the mount-point component. Specify whether such a selected root is rejected or deliberately accepted as an independent root, and add a separate adversarial test from nested mount-point crossing.
- Exact-head CI: no workflow runs and no commit statuses were returned for code/design head `555ad876...`. This is a design-only PR; no CI success is claimed.
- No prior review submissions, inline threads, or discussion comments existed. Findings posted as top-level comment [#7410244791](https://github.com/Veeresh-11/Loco-Agent/pull/51#issuecomment-7410244791).
- Updated the PR's security design document with both findings and disposition. PR #51 remains draft/open; Windows snapshot capture remains unavailable pending spec correction and native proof. No PRs merged/closed and no branches deleted.

### Next review order

1. PR #60 Windows mounted-folder-root coverage, directly addressing the selected-root ambiguity.
2. PR #67 Windows NTFS allowlist, directly addressing filesystem admission.
3. PR #64 FFI x64 ABI and PR #66 128-bit file identity.
4. PR #57–#59 reparse/mutation tests and PR #70 real secondary-volume mount boundary.
5. Continue remaining branch heads by dependency order. **All branches reviewed: NO.**

### Change log — 2026-12-04

- Reconciled 179 branch heads and 155 open PRs; refreshed all exact-head backlog rows.
- Reviewed PR #51 exact design head, posted findings, and updated its security design note.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (PR #60 Windows mounted-folder root admission coverage)

### Repository-wide inventory and branch-review status

- Refreshed paginated GitHub branch inventory: **179 branches** (100 + 79); refreshed open-PR inventory: **155 open PRs** (100 + 55).
- Replaced all existing exact-head backlog rows with the current 179-branch SHA snapshot. No branch names were added or removed from the previous census. The tracker branch itself is recorded at its pre-update census SHA and advances with this tracker update.
- PR #60 code was reviewed at `92d9d75f3cb886da4849f3213f8465292fbab6cf`; the roadmap review note was committed as docs-only head `43b4397877885a8c5277bb83d642051468ab9a32`.
- **All branches reviewed: NO.** The inventory is complete, but the vast majority of exact heads remain pending; enumeration and green CI are not code review.

### PR #60 review result

- PR: [#60 test(windows): reject mounted-folder paths as trusted roots](https://github.com/Veeresh-11/Loco-Agent/pull/60); branch `test/windows-volume-mountpoint-coverage`; code head `92d9d75f3cb886da4849f3213f8465292fbab6cf`; base PR #59; draft/open.
- Reviewed `core/loco-core/src/windows_root_handle.rs` and `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md`.
- Positive scope: Windows-gated test confirms that a normal DOS path supplied to `WindowsWorkspaceRoot::open` is rejected as `InvalidVolumeGuidRoot`; parser tests reject extended drive-letter and UNC roots. This is lexical/root-admission coverage and makes no production adapter change.
- **Remaining acceptance gap:** the test uses an ordinary `tempfile::tempdir()`, not an actual mounted-folder root. It does not exercise the upstream selected-path-to-volume-GUID resolver, so it does not settle whether a selected mounted-folder root is rejected or accepted as an independent root, nor prove that resolver cannot broaden the trusted root. Require a privileged native Windows VM with two test volumes, a real mounted-folder mount point, actual resolver + adapter entry-point coverage, and assertions for the selected-root policy and containment. Keep this separate from junction and lexical parser tests.
- Exact-head CI: Rust Core Tests run [#45178926550](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45178926550) concluded **failure** at workflow level: Ubuntu and Windows jobs passed, macOS job was cancelled. Contract Validation [#45178926525](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45178926525) passed. The Windows job did execute and pass; this is not evidence for a real secondary-volume mount point.
- No previous PR review submissions, inline threads, or discussion comments existed. Findings/limitation posted as [top-level PR comment #7410293358](https://github.com/Veeresh-11/Loco-Agent/pull/60#issuecomment-7410293358).
- Updated the respective roadmap with review findings and remaining native acceptance test. PR #60 remains draft/open; PR #51's mounted-folder-root design ambiguity remains open. No merges/closures/branch deletions.

### Next review order

1. PR #64 `security/windows-ffi-x64-abi` and PR #66 `security/windows-file-id-info` — inspect ABI/layout and stable 128-bit handle-derived identity claims at their current exact heads.
2. PR #57–#59 Windows reparse/mutation tests and PR #70 real secondary-volume mount point.
3. Continue dependency-ordered native and repository-wide review. **All branches reviewed: NO.**

### Change log — 2026-12-04

- Refreshed 179 branch heads and 155 open PRs; preserved all branches in the coding-review backlog.
- Reviewed PR #60 exact code head, posted findings, and updated the roadmap with its evidence boundary.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (PR #57 Windows intermediate junction replacement race)

### Repository inventory and branch-review status

- Repository/default branch rechecked: `Veeresh-11/Loco-Agent`, default `main`.
- Live branch search returned 179 branches (100 + 79 across two pages). The open-PR query currently returned 155 open PRs in the paginated inventory captured for this tracker cycle. These counts are a point-in-time inventory, not proof of review completion.
- Canonical tracker is still on `docs/project-progress-tracker`; it is not integrated into `main`.
- **All branches reviewed: NO.** Branch names and current heads must be individually inspected; a PR-specific review does not automatically review every branch at its current head. Keep every unreviewed or changed-head branch pending in the existing coding-review backlog.

### PR #64 / #66 Windows ABI and identity review checkpoint

- PR #64 exact head: `624a106af15542a7863f10a04a38d5e550c1c28c`; open/draft. Reviewed `core/loco-core/src/windows_root_handle.rs` and its ABI assertion additions. It adds x86_64-only compilation plus compile-time size/alignment/field-offset assertions. Exact-head Rust Core Tests run [#45182566472](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182566472) and Contract Validation [#45182566468](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182566468) passed. No review submissions, inline threads, or comments were present at review time.
- PR #64 disposition: useful guard, but compile-time assertions over manually declared Rust structs are not an independent comparison to the Windows SDK ABI or complete proof of NT native call semantics. Require the SDK-header C probe/runtime evidence and independent Windows FFI review; keep x86/ARM64 explicitly unsupported. No approval submitted.
- PR #66 exact head: `f79c1c381ce0ac2657373b0ad7927c103bd885be`; open/draft. Reviewed the `FILE_ID_INFO` declaration, class-18 call, no-fallback behavior, 24-byte layout assertions and stability/distinct-file test. Exact-head Rust Core Tests run [#45182566472](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182566472) and Contract Validation [#45182566468](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182566468) passed for the PR #66 head. No review submissions, inline threads, or comments were present.
- PR #66 disposition: the code correctly documents that file IDs are volume/computer scoped and not durable approval identifiers. Keep fresh handle identity plus content digest checks mandatory at enforcement. No confirmed new defect was posted from this pass; independent SDK/FFI review and supported-filesystem validation remain open.

### PR #57 — review completed with deterministic-test finding

- PR: [#57 test(windows): cover intermediate junction replacement races](https://github.com/Veeresh-11/Loco-Agent/pull/57); branch `test/windows-intermediate-reparse-race`; exact reviewed head `c6d74d0319acc237b28ae3bf1e4bec3a499b5d4d`; base PR #56; open/draft.
- Reviewed the full two-file PR patch, including the Windows junction rejection test, concurrent rename/junction replacement test, and roadmap update.
- Positive: the direct junction test uses a distinct outside sentinel and requires capture failure. The race test validates every successful capture against the in-workspace bytes/digest and requires at least one directory replacement.
- **Finding — race window is not proven to overlap a capture.** The writer installs a junction, yields once, then removes it/restores the directory; the reader only uses a two-party start barrier and then runs 600 captures. No synchronization proves a capture happens while the junction is definitely installed. The test can pass with writer replacements but reader captures entirely outside the attack window.
- Required fix: writer installs junction, signals an installed-state barrier and waits; reader must attempt capture while that junction is known to exist and acknowledge the attack phase before the writer removes it. Assert the reader actually exercised the attack window; retain the no-outside-sentinel invariant and fail-closed error contract.
- Exact-head CI for the reviewed code head: Rust Core Tests [#45176246965](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45176246965) and Contract Validation [#45176247014](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45176247014) both completed successfully. This proves the existing test passed, not that its race synchronization is adequate.
- No submitted reviews or inline threads were present. Posted the finding as [PR comment #7410855984](https://github.com/Veeresh-11/Loco-Agent/pull/57#issuecomment-7410855984); its follow-up comment [#7410874229](https://github.com/Veeresh-11/Loco-Agent/pull/57#issuecomment-7410874229) corrects the head/branch metadata. This is first-pass self-review, not independent Windows-native approval.
- Keep PR #57 draft/open until the deterministic attack window is implemented and the corrected exact-head Windows job passes. No PR merged/closed and no branch deleted.

### Next review order

1. PR #58 Windows intermediate/final symlink tests; verify they cannot pass via an unexecuted or unsupported symlink setup and inspect the exact Windows job.
2. PR #59 final-file mutation race; verify reader/writer overlap and that a successful capture cannot be mistaken for an atomic snapshot.
3. PR #70 real secondary-volume mount-point workflow and cleanup; verify the fixture actually creates a second NTFS volume, boundary assertions execute, and cleanup failure cannot leave unsafe state.
4. Continue the remaining Windows branches, then reconcile Linux/macOS and authority/security branches. **All branches reviewed: NO.**

### Change log — 2026-12-04

- Refreshed live branch/PR inventory and retained the repository-wide exact-head review backlog.
- Reviewed PR #64 and #66 at their current exact heads; recorded their historical exact-head CI evidence and remaining independent SDK/security gates.
- Reviewed PR #57 and posted the deterministic race-window finding; exact-head CI is green but does not prove adversarial overlap.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #58 symlink reparse coverage and PR #59 final-file mutation)

### Live branch census and exact-head backlog

- Refreshed both pages of GitHub branch search: **179 branches** (100 + 79). The full exact-head backlog remains the 179-entry register above. Branch search returns names only; it does not expose current head SHAs. The five reviewed Windows rows below were checked against their current PR heads; other rows remain pending unless their exact SHA is explicitly recorded in a dated review entry.
- The open-PR search returns a maximum of 100 results per call; this pass did not claim a new exhaustive open-PR count. The last fully reconciled tracker snapshot records 155 open PRs. Re-run paginated PR inventory when the connector exposes a continuation cursor.
- **All branches reviewed: NO.** 179 branches are inventoried, but most exact heads have not received line-by-line review. Every branch row still marked pending remains in the existing coding-review backlog; no branch is considered reviewed based on census, PR existence, or CI alone.

### PR #58 — Windows symlink reparse coverage

- PR: [#58 test(windows): cover symlink reparse points in snapshot adapter](https://github.com/Veeresh-11/Loco-Agent/pull/58); branch `test/windows-symlink-reparse-coverage`; exact reviewed head `0f955a203aef37535c35e3d328a570f1e41fc6cd`; base PR #57; draft/open.
- Reviewed both added tests and the roadmap diff. Intermediate-directory and final-file symlinks point to outside sentinel targets; both require snapshot acquisition to return `AcquisitionFailed`.
- Both symlink creation calls use `.expect(...)`, so lack of Windows symlink privilege fails the test rather than silently skipping the attack path. No production adapter behavior changes.
- PR #58's own Rust workflow #45177367441 had Ubuntu and Windows jobs pass but macOS was cancelled; Contract Validation #45177367465 passed. This is an incomplete workflow-level matrix, not an observed Windows test failure.
- The exact PR #58 head is inherited by PR #59. Descendant Rust run [#45177881612](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45177881612) passed Ubuntu, macOS, and Windows; Windows job #137703756031 passed with the inherited symlink tests. Contract Validation [#45177881677](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45177881677) passed.
- No prior review submissions or inline threads were present. Review result posted as [PR comment #7410910842](https://github.com/Veeresh-11/Loco-Agent/pull/58#issuecomment-7410910842). PR #58 is reviewed at this exact head but not independently mergeable: it inherits the unresolved PR #57 deterministic junction-window finding and awaits independent native Windows API review.

### PR #59 — Windows final-file mutation race

- PR: [#59 test(windows): cover final-file mutation during snapshot capture](https://github.com/Veeresh-11/Loco-Agent/pull/59); branch `test/windows-final-file-mutation-race`; exact reviewed head `f2e5c0a27ec6cad8a1039a7e4477615d61720718`; base PR #58; draft/open.
- Reviewed the unique code diff and roadmap update. The test restricts successful capture bytes to two complete payloads and validates the snapshot digest; only `AcquisitionFailed` is accepted during contention. It also requires at least one successful writer operation.
- **Finding — actual writer/capture overlap is not guaranteed.** The shared start barrier does not prove a write attempt overlaps a capture; the writer can complete its loop before the reader runs, or vice versa. `successful_writes > 0` does not establish concurrent mutation during capture. Add deterministic synchronization or phase counters that assert capture and mutation phases overlap, while retaining the complete-payload and fail-closed invariants.
- Exact-head Rust Core Tests run [#45177881612](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45177881612) passed Ubuntu/macOS/Windows. Windows job #137703756031 passed. Contract Validation [#45177881677](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45177881677) passed. Green CI does not resolve the determinism finding.
- No prior reviews, inline threads, or comments were present. Finding posted as [PR comment #7410904464](https://github.com/Veeresh-11/Loco-Agent/pull/59#issuecomment-7410904464). Keep PR #59 draft/open until deterministic overlap is implemented and exact-head CI reruns. It also inherits the unresolved PR #57 junction-window finding.

### Updated next review order

1. PR #70 `test/windows-real-volume-mountpoint` — review the real second-volume/mounted-folder fixture, selected-root policy, containment assertions, teardown and cleanup guarantees. This is the next code-bearing review.
2. PR #57 and #59 fixes — verify deterministic adversarial overlap is asserted, not inferred from shared-start barriers.
3. PR #64 independent Windows SDK ABI probe/review; PR #66 supported-filesystem and approval freshness semantics; PR #67 handle-bound filesystem identity correction.
4. Continue remaining Windows native branches, then Linux and macOS mount/firmlink branches, then authority/approval, CI/dependency and documentation branches in dependency order.
5. **All branches reviewed: NO** until every current branch head in the register has a dated exact-SHA review.

### Change log — 2026-12-04

- Refreshed the 179-branch inventory; kept all unreviewed exact-head rows pending.
- Reviewed PR #58 at exact head; confirmed symlink creation cannot silently skip and that descendant PR #59's Windows job executed both tests.
- Reviewed PR #59 at exact head and posted the deterministic writer/capture overlap finding.
- Updated exact-head backlog rows for PR #64, #66, #57, #58 and #59.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #70 real Windows secondary-volume mountpoint)

### Repository-wide branch census reconciliation

- Refetched GitHub REST branch pages 1 and 2: **179 branches**. Compared every live branch name and commit SHA against the existing 179-row exact-head coding-review register: no missing names, no stale names, and no changed SHAs except `docs/project-progress-tracker`, which is expected to advance with this tracker update. The tracker row records its pre-update head `e45a3cf006d1fd19167b231d6c9996bd8fdef2f5`.
- Refetched open PR pages 1 and 2: **155 open PRs**. This is the full paginated count for this census.
- The exact-head register remains the authoritative pending queue. Branches with no dated review for their current SHA remain pending; review status is not inferred from green CI or PR metadata.
- **All branches reviewed: NO.** The inventory is complete (179/179 names and SHAs reconciled), but only a subset have dated code-review records. All other rows remain pending.

### PR #70 — real Windows secondary-volume mountpoint

- PR: [#70 test(windows): verify real secondary-volume mount boundary](https://github.com/Veeresh-11/Loco-Agent/pull/70); branch `test/windows-real-volume-mountpoint`; exact reviewed head `f07175b81f7e6c0526f08c829adb18b6db22dc43`; base PR #69; draft/open.
- Reviewed the complete workflow, native test, development roadmap and native filesystem API review note.
- Windows workflow creates/attaches a VHDX, creates and formats an NTFS partition, mounts it beneath a temporary workspace, checks the mount's volume GUID and NTFS filesystem, exports the workspace path, and explicitly invokes the ignored native test.
- The native test proves workspace and nested mount resolve to distinct volume-GUID roots, verifies the secondary NTFS root is independently admitted, and requires workspace-relative capture to fail closed.
- Exact-head Rust Core Tests run [#45186946850](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946850) passed Ubuntu/macOS/Windows; Contract Validation [#45186946764](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946764) passed. Inspected Windows job [#137734945279](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946850) and its logs: fixture setup succeeded; standard Windows tests passed; dedicated `rejects_real_secondary_ntfs_volume_mountpoint` test passed (1/1); cleanup ran and DiskPart reported successful VHDX detach.
- No prior review submissions, inline threads or comments were present. Review posted as [PR comment #7410934595](https://github.com/Veeresh-11/Loco-Agent/pull/70#issuecomment-7410934595). No blocking finding identified in the scoped diff.
- Acceptance remains limited to hosted Windows NTFS. This does not validate ReFS/FAT/exFAT, removable/network volumes, arbitrary filter drivers or every mount-manager race. Independent Windows native API/FFI review remains required. Keep PR #70 draft/open; no merge/close/delete action taken.

### PR #58 and #59 completion checkpoint

- PR #58 exact head `0f955a203aef37535c35e3d328a570f1e41fc6cd` reviewed: both symlink tests use `.expect` for link creation, so they fail rather than silently skip when privilege is unavailable. The descendant PR #59 Windows job passed with both tests executed. Review comment #7410910842. PR #58 inherits unresolved PR #57 junction-window finding.
- PR #59 exact head `f2e5c0a27ec6cad8a1039a7e4477615d61720718` reviewed. The complete-payload and digest assertions are useful, but the shared start barrier does not guarantee writer/capture overlap. Finding posted as PR comment #7410904464; deterministic overlap remains required. Exact-head Rust matrix and Contract Validation passed, but green CI does not resolve the finding.
- Existing PR #57 finding remains open: its reader is not synchronized to a guaranteed installed-junction window. PR #59 inherits the PR #58/#57 stack; do not accept descendants until the upstream race-test requirement is resolved.

### Updated next review order

1. PR #69 `test/macos-nested-apfs-mount-boundary` — review the APFS sparse-image fixture, actual distinct-volume evidence, adapter containment assertion, and detach/cleanup. This is the base dependency of PR #70 and must be reviewed before accepting that stack.
2. PR #57 and #59 deterministic race-window fixes; verify actual adversarial overlap, not shared-start barriers.
3. PR #64 independent Windows SDK ABI probe; PR #66 approval freshness/file-ID semantics; PR #67 handle-bound filesystem identity fix.
4. Continue Linux mount-boundary branches (#71–#72), remaining Windows native branches, macOS firmlink/platform branches, then authority/approval and CI/dependency work in dependency order.
5. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reconciled all 179 live branch names and SHAs against the tracker register; only the tracker branch advanced due to its own update.
- Reviewed PR #70 and verified exact-head Windows setup, real mounted-volume test and cleanup from job logs.
- Completed scoped reviews for PR #58 and #59; recorded deterministic overlap findings and exact-head CI evidence.
- Updated exact-head backlog rows for PR #57–#59, #64, #66, and #70.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #69 APFS mount fixture cleanup review)

### PR #69 — nested APFS mount-boundary fixture

- PR: [#69 test(macos): verify nested APFS mount boundary](https://github.com/Veeresh-11/Loco-Agent/pull/69); branch `test/macos-nested-apfs-mount-boundary`; exact reviewed head `b9159e4f41f4338c0386022f293743e41b45c94a`; base PR #68; draft/open.
- Reviewed the full workflow, native macOS test, development roadmap and native filesystem API review note.
- Positive: the workflow explicitly creates/mounts a separate APFS sparse image; the dedicated test verifies both volumes report APFS, their `st_dev` values differ, and workspace-relative capture into the nested mount fails closed. The ignored test is explicitly invoked by the macOS job.
- Exact-head Rust Core Tests [#45185300748](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45185300748) and Contract Validation [#45185300723](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45185300723) passed.
- **Blocking cleanup finding:** the `always()` cleanup script uses `set +e`, ignores detach failure, skips mountpoint-directory removal if the volume remains mounted, but still removes the backing sparse-image path and exits 0. This can mask a failed detach and report cleanup success while the volume remains mounted. Required: fail nonzero if detach/recheck fails; preserve the backing image until mount absence is confirmed; only then remove mountpoint and image.
- Finding posted as [PR comment #7410946984](https://github.com/Veeresh-11/Loco-Agent/pull/69#issuecomment-7410946984). No prior reviews or inline threads were present. Keep PR #69 draft/open until cleanup is corrected and exact-head macOS CI reruns. No merge/close/delete action taken.

### Updated next review order

1. PR #69 cleanup correction and exact-head macOS rerun; do not accept PR #70's dependency stack until PR #69 cleanup is safe.
2. PR #71 Linux real bind-mount boundary — inspect privileged fixture setup, mount namespace/permissions, exact boundary assertion and cleanup; distinguish actual bind-mount execution from privilege-based skip.
3. PR #72 Linux distinct-filesystem mount boundary and subsequent Linux/macOS native branches.
4. PR #57/#59 deterministic adversarial overlap fixes; PR #64 SDK ABI probe; PR #66 approval freshness semantics; PR #67 handle-bound filesystem identity.
5. Continue remaining Windows/macOS, authority/approval, CI/dependency and documentation branches in dependency order.

### Change log — 2026-12-04

- Reviewed PR #69 exact head and posted blocking cleanup finding #7410946984.
- Updated the exact-head backlog row for `test/macos-nested-apfs-mount-boundary`; PR #70 remains reviewed at its exact head but dependent on PR #69 acceptance.
- **All branches reviewed: NO.** 179 branches are inventoried; all rows without dated exact-head review remain pending. No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #71 Linux real bind-mount boundary)

### PR #71 — same-device Linux bind mount

- PR: [#71 test(linux): require real bind-mount boundary validation](https://github.com/Veeresh-11/Loco-Agent/pull/71); branch `test/linux-real-bind-mount-boundary`; exact reviewed head `dc5f51419261011d4971076693457bcec7562e17`; base PR #70; draft/open.
- Reviewed the workflow fixture, Linux native test and PR discussion/review state.
- Positive: fixture creates an external sentinel and a real bind mount below the workspace. The native test asserts the workspace and mountpoint have the same `st_dev`, verifies the sentinel through the mount, then requires snapshot capture to fail closed. This specifically exercises the same-device bind-mount boundary and the intended `RESOLVE_NO_XDEV` policy.
- Exact-head Rust Core Tests [#45187459253](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45187459253) and Contract Validation [#45187459247](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45187459247) passed.
- **Blocking cleanup finding:** the always-run Linux cleanup script uses `set +e`, attempts `sudo umount`, skips deletion if the mount remains, but unconditionally exits 0. A failed unmount can leave a privileged bind mount in the runner namespace while CI reports cleanup success. Required: re-check mount state, emit diagnostics and exit nonzero if still mounted; preserve fixture directories until mount absence is confirmed.
- Finding posted as [PR comment #7410956765](https://github.com/Veeresh-11/Loco-Agent/pull/71#issuecomment-7410956765). No prior review submissions, inline threads or comments were present. Keep PR #71 draft/open until cleanup is fail-visible and exact-head Linux CI reruns.

### Updated next review order

1. PR #72 `test/linux-distinct-filesystem-mount-boundary` — review real distinct-filesystem mount setup, explicit native assertion, filesystem/device identity, and cleanup semantics. PR #71 is the same-device bind-mount case; PR #72 is separate and must not be conflated.
2. Fix and rerun cleanup handling in PR #69 (macOS detach) and PR #71 (Linux umount); both currently suppress cleanup failure.
3. PR #57/#59 deterministic race-window fixes; PR #64 SDK ABI probe; PR #66 approval freshness semantics; PR #67 handle-bound filesystem identity.
4. Continue remaining native Windows/macOS/Linux branches, then authority/approval and CI/dependency branches in dependency order.
5. **All branches reviewed: NO** until every exact current branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #71 at exact head; posted cleanup-failure finding #7410956765.
- Updated the exact-head backlog row for `test/linux-real-bind-mount-boundary`; kept the cleanup fix as an acceptance gate.
- **All branches reviewed: NO.** The full 179-branch inventory remains reconciled; unreviewed rows remain pending. No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #72 Linux distinct-filesystem mount boundary)

### PR #72 — distinct-device ext4 loop mount

- PR: [#72 test(linux): validate distinct filesystem mount boundaries](https://github.com/Veeresh-11/Loco-Agent/pull/72); branch `test/linux-distinct-filesystem-mount-boundary`; exact reviewed head `a816d32c01b9bc910d0345f7648b74e823299e69`; base PR #71; draft/open.
- Reviewed the unique workflow/test/documentation diff. The workflow records runner/kernel/filesystem details, creates a 128 MiB ext4 image, mounts it below a separate workspace, writes a sentinel and exports the workspace path. The ignored native test verifies distinct `st_dev`, reads the sentinel and requires capture to fail closed.
- The new ext4 cleanup is fail-visible: `set -euo pipefail`, unmount, recheck mountpoint, nonzero exit if still mounted, then remove workspace/image.
- Exact-head Rust Core Tests [#45342942931](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342942931) and Contract Validation [#45342942935](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45342942935) passed. Inspected Ubuntu job #138270635278: same-device bind fixture and ext4 fixture setup passed; both dedicated tests passed; ext4 cleanup passed. macOS APFS and Windows NTFS fixture/test/cleanup steps passed in their platform jobs.
- No new blocking defect found in the unique PR #72 diff. Review posted as [PR comment #7410968959](https://github.com/Veeresh-11/Loco-Agent/pull/72#issuecomment-7410968959).
- **Inherited blocker remains:** PR #72 is stacked on PR #71, whose same-device bind-mount cleanup suppresses `umount` failure and exits 0. This finding is tracked in PR #71 comment #7410956765; PR #72 does not fix it. Keep PR #72 draft/open until the dependency is corrected and native/security review is complete.

### Updated next review order

1. Correct PR #71 bind-mount cleanup and PR #69 APFS detach cleanup; both must fail visibly and preserve mounted backing resources on detach failure.
2. PR #73 `test(macos): verify APFS /Users firmlink boundary` — review whether it proves the intended same-volume firmlink entry semantics and whether the native fixture/diagnostics are sound; keep issue #74 acceptance separate.
3. PR #74-related macOS firmlink entry signal work; do not infer same-volume firmlink coverage from nested APFS mount tests.
4. PR #57/#59 deterministic race-window fixes; PR #64 SDK ABI probe; PR #66 approval freshness semantics; PR #67 handle-bound filesystem identity.
5. Continue remaining Windows/Linux/macOS branches, then authority/approval, CI/dependency and docs branches in dependency order.
6. **All branches reviewed: NO** until all 179 exact current branch heads have dated review records.

### Change log — 2026-12-04

- Reviewed PR #72 at exact head; verified Linux ext4 fixture, bind-mount and ext4 test execution, and ext4 cleanup from Ubuntu logs.
- Updated exact-head backlog row for `test/linux-distinct-filesystem-mount-boundary`; retained inherited PR #71 cleanup finding.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #73 macOS firmlink boundary claim)

### PR #73 — current exact-head review

- PR: [#73 test(macos): verify APFS /Users firmlink boundary](https://github.com/Veeresh-11/Loco-Agent/pull/73); branch `test/macos-firmlink-volume-boundary`; exact reviewed head `eb0928ff1519b6c3606823ff41433fbc8ecf2004`; base PR #72; draft/open.
- Reviewed all current changed files and the exact-head macOS workflow log. The unique Rust adapter diff only reformats existing open statements and adds a comment that firmlink containment is not claimed. No parent-entry metadata lookup, `SF_FIRMLINK` enforcement, or firmlink-specific native rejection test is present at this head.
- The workflow's `ls -ldO` and `/usr/share/firmlinks` step is diagnostic only. Exact-head Rust Core Tests [#45320296367](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45320296367) and Contract Validation [#45320296469](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45320296469) passed. Inspected macOS job #138196948114: the nested APFS test passed, but no firmlink-specific test ran. Therefore green CI does not validate firmlink rejection.
- Earlier PR comment [#7121196759](https://github.com/Veeresh-11/Loco-Agent/pull/73#issuecomment-7121196759) records a previous experiment where the runner exposed `0x00100000`, not `SF_FIRMLINK (0x00800000)`. The current exact head does not resolve that mismatch.
- **Blocking finding:** either keep this explicitly diagnostic/research-only, or implement a documented parent-entry firmlink signal and a native test that discovers a real firmlink and verifies capture is rejected before opening. Do not reinterpret `sunlnk`, `SF_NOUNLINK`, or unrelated flags as firmlink without authoritative evidence. Finding posted as [PR comment #7410981718](https://github.com/Veeresh-11/Loco-Agent/pull/73#issuecomment-7410981718).
- Keep PR #73 draft/open; issue #74 remains a separate firmlink acceptance gate. No merge/close/delete action taken.

### Updated next review order

1. PR #75 `test(macos): inspect raw firmlink attribute records` — review the raw native-record probe, record bounds, requested attribute set/order, and whether its evidence can distinguish firmlinks from `sunlnk`/`SF_NOUNLINK` without guessing.
2. PR #76 APFS volume identity investigation, then PR #77 handle-derived volume identity and PR #78 validation notes; reconcile same-volume firmlink semantics with actual XNU/API evidence.
3. Fix PR #69 APFS and PR #71 Linux bind-mount cleanup failure handling; verify PR #72's ext4 cleanup remains fail-closed.
4. PR #57/#59 deterministic race fixes; PR #64 SDK ABI probe; PR #66 approval freshness; PR #67 handle-bound filesystem identity.
5. Continue remaining native platform and authority/approval branches in dependency order.
6. **All branches reviewed: NO** until every exact current branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #73 exact head and found no current firmlink enforcement/test despite the PR title; posted blocking finding #7410981718.
- Updated exact-head backlog row for `test/macos-firmlink-volume-boundary`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #75 raw macOS firmlink records)

### PR #75 — diagnostic native record probe

- PR: [#75 test(macos): inspect raw firmlink attribute records](https://github.com/Veeresh-11/Loco-Agent/pull/75); branch `investigate/macos-firmlink-native-records`; exact reviewed head `09d9e66718589ae1e10fc36d8adcf001cc74873d`; base PR #73; draft/open.
- Reviewed the 203-line C probe and workflow integration. The probe uses SDK types, validates record bounds/name references/optional per-entry error and flags field, and prints raw record bytes. It is diagnostic-only and does not alter production capture behavior.
- Exact-head macOS log on macOS 26.7.2 build 25G332 shows `getattrlistbulk` returns `ATTR_CMN_FLAGS = 0x00100000` for `/Users`, `/Applications`, and `/Library`; `/System` returned `0x00080000`. Descriptor-relative `getattrlistat` and `fgetattrlist` also return `0x00100000`; `openat(O_NOFOLLOW)` succeeds. These values do not equal `SF_FIRMLINK = 0x00800000`.
- Exact-head Rust Core Tests [#45321068097](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45321068097) completed successfully across Ubuntu, macOS and Windows. MacOS job #138199466878 compiled/executed the probe; APFS fixture/test/cleanup passed. The run provides diagnostic evidence only, not a firmlink rejection test.
- No blocking issue found in the diagnostic-only scope. Review posted as [PR comment #7410998796](https://github.com/Veeresh-11/Loco-Agent/pull/75#issuecomment-7410998796). Keep PR #75 draft/open; issue #74 remains unresolved and no firmlink enforcement is established.

### Updated next review order

1. PR #76 `investigate/macos-apfs-volume-identity` — inspect the APFS volume identity experiment and whether it can distinguish System/Data/firmlink traversal from ordinary same-volume paths.
2. PR #77 `security/macos-firmlink-volume-identity` and PR #78 validation notes — review the production control claim against the actual identity evidence; do not confuse cross-volume rejection with same-volume firmlink entry detection.
3. Continue PR #79–#81 approval-store validation and authenticated approval boundary work only after native snapshot evidence is correctly scoped.
4. Fix PR #69/71 cleanup failure handling, PR #57/59 deterministic races, PR #64 SDK ABI review, PR #66 approval freshness and PR #67 handle-bound filesystem identity.
5. **All branches reviewed: NO** until every current exact head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #75 at exact head and verified native macOS raw-record output; recorded negative `SF_FIRMLINK` evidence without reinterpreting unrelated flags.
- Updated exact-head backlog row for `investigate/macos-firmlink-native-records`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #76 APFS System/Data volume identity probe)

### PR #76 — descriptor-derived APFS volume identity evidence

- PR: [#76 test(macos): compare APFS System/Data volume identities](https://github.com/Veeresh-11/Loco-Agent/pull/76); branch `investigate/macos-apfs-volume-identity`; exact reviewed head `dc3de28df3b7e4ad19db5f01ddd7f4664cc862a5`; base PR #75; draft/open.
- Reviewed the full C probe and workflow integration. The diagnostic opens `/`, `/System`, `/System/Volumes/Data`, `/Users`, `/Applications`, `/Library`, and `/System/Volumes/Preboot`, then records descriptor-derived `st_dev`, inode, `f_fsid`, filesystem type and mount source.
- Exact-head Rust Core Tests [#45321751506](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45321751506) passed Ubuntu/macOS/Windows. Inspected macOS job #138201688630: probe compiled and ran.
- Native output on macOS 26.7.2 build 25G332: `/` and `/System` use `fsid=(16777232,26)` from the System volume; `/System/Volumes/Data`, `/Users`, `/Applications`, and `/Library` use `fsid=(16777231,26)` from the Data volume, while `st_dev` remains `16777231` for both groups. `/System/Volumes/Preboot` has another fsid. This supports `f_fsid` as a potentially useful System/Data distinction on this runner, not a universal firmlink guarantee.
- No blocking issue found in this diagnostic-only PR. Review posted as [PR comment #7411014525](https://github.com/Veeresh-11/Loco-Agent/pull/76#issuecomment-7411014525). The next implementation must bind identity checks to retained handles and fail closed; issue #74 remains unresolved.

### Updated next review order

1. PR #77 `security/macos-firmlink-volume-identity` — inspect whether it binds volume identity to the retained root/descendant handles, rejects System/Data crossings safely, and does not weaken normal APFS workspace behavior.
2. PR #78 APFS volume-boundary validation note; reconcile exact native evidence and limits.
3. PR #69/71 cleanup corrections; PR #57/#59 deterministic race fixes; PR #64 SDK ABI review; PR #66 approval freshness; PR #67 handle-bound filesystem identity.
4. Continue PR #79–#86 approval-store/authentication work and remaining branches in dependency order.
5. **All branches reviewed: NO** until every exact current branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #76 at exact head; recorded the native System/Data `f_fsid` distinction and its scope.
- Updated exact-head backlog row for `investigate/macos-apfs-volume-identity`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #77 macOS handle-derived volume identity)

### PR #77 — production volume-boundary control

- PR: [#77 security(macos): confine snapshots by handle volume identity](https://github.com/Veeresh-11/Loco-Agent/pull/77); branch `security/macos-firmlink-volume-identity`; exact reviewed head `cfe0510ea6deff4f74476b622ceffd9d5d6da82b`; base PR #76; draft/open.
- Reviewed the full macOS adapter diff. `filesystem_id` calls `fstatfs` on the live descriptor, retains the root `f_fsid`, and compares each opened intermediate directory and final file descriptor against that root identity in addition to `st_dev`. Query failure and all-zero root identity fail closed.
- The native regression test opens `/` and `/Users`, asserts same `st_dev` but different `f_fsid`, creates a sentinel under the hosted runner's home directory, constructs a test-only root adapter and requires capture to fail closed before target content acquisition.
- Exact-head Rust Core Tests [#45322641807](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641807) passed Ubuntu/macOS/Windows; Contract Validation [#45322641628](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641628) passed. Inspected macOS job #138205173894: `rejects_system_to_data_firmlink_by_handle_volume_identity` executed and passed.
- No blocking defect identified in this scoped diff. Review posted as [PR comment #7411028049](https://github.com/Veeresh-11/Loco-Agent/pull/77#issuecomment-7411028049). This enforces handle-derived volume confinement for the observed System/Data APFS boundary; it does not detect a hypothetical same-volume firmlink. Keep issue #74 open for that distinct case.
- Independent Darwin `fsid_t`/`f_fsid` ABI review remains appropriate. The test-only `/` adapter must not affect public root admission. Keep PR #77 draft/open pending independent review and dependency-ordered integration.

### Updated next review order

1. PR #78 `docs/macos-volume-boundary-validation` — reconcile the recorded APFS/System/Data evidence and ensure it does not overstate same-volume firmlink detection or universal support.
2. PR #79–#86 approval-store/authenticated-boundary stack — inspect persistent challenge replay, input/resource bounds, concurrency, monotonic deadlines, restart invalidation and cryptographic nonce lifecycle in dependency order.
3. PR #69/71 cleanup failure fixes; PR #57/#59 deterministic race fixes; PR #64 SDK ABI probe; PR #66 approval freshness; PR #67 handle-bound filesystem identity.
4. Continue remaining platform/native branches, then authority, CI/dependency and docs branches.
5. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #77 at exact head; verified the macOS same-`st_dev`/distinct-`f_fsid` regression on the native macOS job.
- Updated exact-head backlog row for `security/macos-firmlink-volume-identity`; kept same-volume firmlink scope and independent ABI review open.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #78 APFS volume-boundary documentation)

### PR #78 — documentation accuracy review

- PR: [#78 docs(security): record APFS volume-boundary validation](https://github.com/Veeresh-11/Loco-Agent/pull/78); branch `docs/macos-volume-boundary-validation`; exact reviewed head `adff4bb5b62ee27daf8a064ac73b5dda0e1da8e8`; base PR #77; draft/open.
- Reviewed all three changed documentation files. The new `f_fsid` section correctly distinguishes handle-derived cross-volume confinement from universal/same-volume firmlink detection and cites the exact PR #77 native evidence.
- **Documentation accuracy finding:** `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md` and `docs/security/NATIVE_FILESYSTEM_API_REVIEW.md` retain older paragraphs claiming PR #73 added a `getattrlistbulk` `SF_FIRMLINK` check and a native firmlink rejection test. PR #73's current exact head has no such production check or firmlink-specific test; it only adds diagnostics and explicitly disclaims firmlink containment. Its current macOS workflow ran the nested APFS test, not a firmlink rejection test. Correct both stale paragraphs to diagnostic-only/unresolved and link issue #74.
- The roadmap also says PRs #6–#77 are 72 PRs. PR #74 is an issue, not a PR (GitHub pull request #74 returns 404); correct the range count to the actual PR inventory or avoid the arithmetic.
- Review finding posted as [PR comment #7411042825](https://github.com/Veeresh-11/Loco-Agent/pull/78#issuecomment-7411042825). This is a docs-only PR; no CI run is expected or claimed. Keep draft/open until the text corrections are made and rechecked against exact PR #73 code.

### Updated next review order

1. PR #79 `security/approval-store-input-bounds` — review bounds, parsing, storage invariants and denial behavior.
2. PR #80 concurrent approval consumption; PR #81 authenticated approval boundary; continue PR #82–#86 trusted-time, restart invalidation, nonce and platform-authenticator dependencies in order.
3. Keep issue #74 same-volume firmlink semantics open; PR #77 only enforces different-volume identity boundaries.
4. Resolve PR #69/71 cleanup failure handling, PR #57/#59 deterministic race windows, PR #64 independent SDK ABI review, PR #66 approval freshness and PR #67 handle-bound filesystem identity.
5. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #78 at exact head; requested correction of stale PR #73 firmlink-enforcement claims and incorrect PR count.
- Updated exact-head backlog row for `docs/macos-volume-boundary-validation`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #79 approval-store input bounds)

### PR #79 — SQLite approval challenge validation

- PR: [#79 fix(security): validate approval store bounds](https://github.com/Veeresh-11/Loco-Agent/pull/79); branch `security/approval-store-input-bounds`; exact reviewed head `659b6c07e2331454a46a74576b48ac3993d95975`; base PR #77; draft/open.
- Reviewed the unique `approval_store.rs` diff and the complete current approval store/binding context.
- Positive: `issue()` validates action digests as exactly 64 ASCII hex characters and rejects expiry values above `i64::MAX`; `consume()` rejects `now_unix` above `i64::MAX` before casting/binding. Tests cover non-hex, non-ASCII, expiry overflow, consume overflow and verify overflow rejection does not consume the challenge.
- Exact-head Rust Core Tests [#45323227325](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45323227325) passed Ubuntu/macOS/Windows; Contract Validation [#45323227338](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45323227338) passed.
- **Finding — challenge ID has no maximum length or character policy.** Both `issue()` and `consume()` only reject whitespace-only IDs; arbitrary-length strings and embedded NUL/control characters can reach SQLite TEXT parameters. Define a protocol-level maximum/format and apply identical validation before transaction/SQL, with boundary, multibyte, NUL and control-character tests.
- Finding posted as [PR comment #7411060431](https://github.com/Veeresh-11/Loco-Agent/pull/79#issuecomment-7411060431). Keep PR #79 draft/open until ID bounds are implemented and exact-head CI reruns.
- The PR correctly leaves trusted clock, authenticated approval origin, database ACLs, restart/replay semantics and immediate target freshness as separate gates. No merge/close/delete action taken.

### Updated next review order

1. PR #80 `security/approval-store-atomic-consume` — inspect transaction isolation, competing consumers, crash/restart behavior and single-use guarantees.
2. PR #81 authenticated approval boundary; then #82–#86 trusted-time, nonce lifecycle, platform authentication, restart invalidation and end-to-end verification in dependency order.
3. Resolve PR #69/71 cleanup failures, PR #57/#59 deterministic races, PR #64 SDK ABI review, PR #66 approval freshness and PR #67 handle-bound filesystem identity.
4. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #79 at exact head; recorded unbounded challenge-ID finding #7411060431.
- Updated exact-head backlog row for `security/approval-store-input-bounds`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #80 atomic approval consumption)

### PR #80 — concurrent single-use challenge consumption

- PR: [#80 fix(security): serialize concurrent approval consumption](https://github.com/Veeresh-11/Loco-Agent/pull/80); branch `security/approval-store-concurrent-consumption`; exact reviewed head `a2cad679a5f9e8402c81c5848ff92450c5f19aa7`; base PR #79; draft/open.
- Reviewed the complete `approval_store.rs` diff. Each connection receives a 5-second SQLite busy timeout. `consume()` now starts an `IMMEDIATE` transaction before reading challenge state, then retains the conditional update requiring unconsumed state and unexpired timestamp; it commits only when exactly one row changes.
- The new regression uses two independent connections to one file-backed SQLite database, synchronizes consumer starts, asserts exactly one succeeds and verifies the row is persisted as consumed.
- Exact-head Rust Core Tests [#45323460406](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45323460406) and Contract Validation [#45323460133](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45323460133) passed.
- No blocking defect found in this unique diff. A held-lock test could further demonstrate the busy-timeout wait path; the current test verifies one-time outcome across connections but not the exact timeout path.
- PR #80 inherits PR #79's unbounded challenge-ID finding [#7411060431](https://github.com/Veeresh-11/Loco-Agent/pull/79#issuecomment-7411060431). Do not accept the dependency stack until ID length/control validation is fixed. Review posted as [PR comment #7411071900](https://github.com/Veeresh-11/Loco-Agent/pull/80#issuecomment-7411071900).

### Updated next review order

1. PR #81 `security/authenticated-approval-evidence` — inspect cryptographic authenticity, signer/approver identity binding, replay prevention, challenge/action/expiry binding, and failure behavior.
2. PR #82–#86 trusted-time, nonce lifecycle, platform authentication and restart invalidation in dependency order.
3. Resolve PR #79 ID bounds, PR #69/71 cleanup failure handling, PR #57/#59 deterministic races, PR #64 SDK ABI review, PR #66 approval freshness and PR #67 handle-bound filesystem identity.
4. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #80 at exact head; verified IMMEDIATE transaction and two-connection one-time consumption test.
- Updated exact-head backlog row for `security/approval-store-concurrent-consumption`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #81 authenticated approval trust boundary)

### PR #81 — design gate and platform API survey

- PR: [#81 docs(security): define authenticated approval trust boundary](https://github.com/Veeresh-11/Loco-Agent/pull/81); branch `design/authenticated-approval-boundary`; exact reviewed head `b2e15bcf701cbd9045b4c1d6b232e3a166211706`; base PR #80; draft/open.
- Reviewed the new Approval Trust Boundary design, migration roadmap and development-status additions.
- Positive: the ADR makes Python/provider output untrusted, TypeScript presentation-only, Rust the sole challenge/time/verification/consumption authority, OS authenticators candidate trust anchors, and SQLite replay state non-authoritative against same-user tampering. It binds assertion requirements to nonce/action digest/application identity/user presence and requires immediate target freshness revalidation.
- Platform survey is research-only and does not prematurely select a common authenticator: Windows WebAuthn is a candidate; macOS LocalAuthentication/Keychain needs a cryptographic action-binding design; Linux platform-authenticator availability remains unresolved.
- No runtime CI is expected for this documentation-only PR. It references PR #80's existing successful exact-head Rust/contract evidence; no new runtime test result is claimed.
- Inherited correction required: `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md` still contains a false/stale PR #73 statement that firmlink detection via `SF_FIRMLINK` is implemented and tested. PR #78 comment #7411042825 requested the correction; it remains unresolved in this descendant. PR #81 also inherits PR #79's unbounded challenge-ID finding #7411060431. Review posted as [PR comment #7411083312](https://github.com/Veeresh-11/Loco-Agent/pull/81#issuecomment-7411083312).
- No new protocol-design blocker found in the unique additions. Keep PR #81 draft/open until inherited documentation and implementation gates are resolved; no merge/close/delete action taken.

### Updated next review order

1. PR #82 platform authenticator capability investigation — inspect exact native API claims, proof-of-user-presence semantics, same-user threat model, application/RP identity, enrollment/recovery, and fail-closed downgrade behavior.
2. PR #83–#86 trusted-time, nonce, authenticator enrollment, restart invalidation and platform-specific verification in dependency order.
3. Fix PR #79 challenge-ID bounds; PR #69/71 cleanup failures; PR #57/#59 deterministic races; PR #64 SDK ABI; PR #66 approval freshness; PR #67 handle-bound filesystem identity.
4. Correct inherited PR #73 documentation in PR #78/descendants; keep issue #74 open.
5. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #81 exact head; trust-boundary design is scoped correctly, with inherited stale-doc and ID-bound findings retained.
- Updated exact-head backlog row for `design/authenticated-approval-boundary`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #83–#84 Rust-owned approval time and nonce)

### PR #83 — Rust-owned approval clock

- PR: [#83 feat(security): make approval store own challenge time](https://github.com/Veeresh-11/Loco-Agent/pull/83); branch `security/rust-owned-approval-clock`; exact reviewed head `2b19247d975ba7800ec2a030d0d94366aeaf2665`; draft/open.
- Reviewed the new process-wide `SystemApprovalClock`, `OnceLock<Mutex<Option<u64>>>` backward-time guard, bounded 1–300 second TTL, and API migration that removes caller-supplied timestamps. Exact-head Rust Core Tests [#45324423421](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45324423421) and Contract Validation [#45324423448](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45324423448) passed.
- **Blocking finding — time sampled before SQLite lock:** `consume()` reads the clock before acquiring `TransactionBehavior::Immediate`, which may wait up to the 5-second busy timeout. A challenge can expire during the wait and still be consumed using the stale pre-lock timestamp. Move clock sampling after lock acquisition and add a deterministic held-lock/clock-advance test. Finding posted as [PR comment #7411104564](https://github.com/Veeresh-11/Loco-Agent/pull/83#issuecomment-7411104564).
- Wall-clock rollback across process/machine restart remains explicitly unresolved. Challenge IDs were still caller-supplied at this head. Keep draft/open.

### PR #84 — cryptographically random challenge nonce

- PR: [#84 feat(security): generate cryptographic approval challenge nonces](https://github.com/Veeresh-11/Loco-Agent/pull/84); branch `security/random-approval-challenge-nonce`; exact reviewed head `a89300917000fbc08d0fdfa50d48eef9320f6b62`; base PR #83; draft/open.
- Reviewed the `getrandom` 32-byte OS entropy call, lowercase 64-hex encoding, entropy-failure propagation, caller-ID removal and exact format validation on consume. The nonce is bound to action digest and store-owned expiry; docs correctly state it is not authenticated approval.
- Exact-head Rust Core Tests [#45324816580](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45324816580) and Contract Validation [#45324816690](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45324816690) passed.
- No new blocking defect in the unique PR #84 diff. It inherits PR #83's stale-time-before-lock finding #7411104564; do not accept the stack until fixed. Review posted as [PR comment #7411111484](https://github.com/Veeresh-11/Loco-Agent/pull/84#issuecomment-7411111484).

### Updated next review order

1. PR #85 `security/approval-clock-monotonic-deadline` — review monotonic deadline semantics, wall-clock jumps, sleep/resume, process restart and how persisted expiry is reconciled.
2. PR #86 platform-authenticator/nonce binding and verification boundary; then continue subsequent platform-specific branches in dependency order.
3. Fix PR #83 stale time read before lock; PR #79 ID bounds are improved by #84; PR #69/71 cleanup; PR #57/#59 deterministic races; PR #64 SDK ABI; PR #66 freshness; PR #67 handle-bound FS identity.
4. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #83 and #84 exact heads; recorded stale-clock-after-lock acceptance gate and nonce-generation evidence.
- Updated exact-head backlog rows for `security/rust-owned-approval-clock` and `security/random-approval-challenge-nonce`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #85 process-restart approval invalidation)

### PR #85 — persisted process epoch

- PR: [#85 feat(security): invalidate approval challenges across restarts](https://github.com/Veeresh-11/Loco-Agent/pull/85); branch `security/invalidate-approval-challenges-on-restart`; exact reviewed head `4763e74c1e5c761e5e064d46340587188d0b3523`; base PR #84; draft/open.
- Reviewed the `approval_runtime` singleton epoch, challenge `process_epoch` column/migration, startup rotation, issue/consume active-epoch checks, stale-handle behavior and tests.
- Positive: old rows migrate with empty epoch and fail closed; new challenge rows bind to current epoch; issue/consume require active runtime epoch; a stale handle fails after a different epoch takes over. Exact-head Rust Core Tests [#45325513104](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45325513104) and Contract Validation [#45325513079](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45325513079) passed.
- Test limitation: `reopening_store_invalidates_prior_process_challenges_and_stale_handles` injects `process-one` and `process-two` in one process through `initialize_with_epoch`; it proves persisted epoch takeover logic, not actual subprocess restart or `OnceLock` process-epoch generation. Add a subprocess test or narrow the claim.
- **Inherited blocking finding:** PR #83 samples time before acquiring the IMMEDIATE transaction, so a busy-timeout wait can allow an expired challenge to be consumed with stale time. Finding #7411104564 remains open. PR #85 does not fix it.
- Review posted as [PR comment #7411128258](https://github.com/Veeresh-11/Loco-Agent/pull/85#issuecomment-7411128258). Keep PR #85 draft/open pending the clock fix, process-boundary evidence, and single-active-authority/IPC review.

### Updated next review order

1. PR #86 `security/approval-runtime-owner-lock` — inspect single-authority enforcement, database ownership/lease semantics, stale-process recovery and cross-process races.
2. Continue platform authenticator prototype/research branches and IPC peer identity; do not treat nonce+epoch as authenticated human approval.
3. Fix PR #83 stale-time-after-lock, PR #79/84 challenge input policy, PR #69/71 cleanup failures, PR #57/59 deterministic race windows, PR #64 SDK ABI and PR #67 handle-bound identity.
4. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #85 at exact head; recorded process epoch semantics and subprocess-test gap.
- Updated exact-head backlog row for `security/invalidate-approval-challenges-on-restart`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #86 monotonic approval deadlines)

### PR #86 — process-local monotonic expiry

- PR: [#86 Enforce monotonic approval challenge deadlines](https://github.com/Veeresh-11/Loco-Agent/pull/86); branch `security/approval-monotonic-deadlines`; exact reviewed head `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602`; base PR #85; draft/open.
- Reviewed the `ApprovalClock::monotonic_now` implementation, `Instant` origin, process-wide `MONOTONIC_DEADLINES` registry, issue/consume integration, tests and documentation.
- Positive: consumption requires both wall-clock and monotonic deadlines; challenges without an in-memory deadline fail closed; deterministic test proves monotonic expiry while wall clock is unchanged. Exact-head Rust Core Tests [#45326035567](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45326035567) and Contract Validation [#45326035339](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45326035339) passed.
- **Finding 1 — stale clock samples before lock:** both wall and monotonic time are read before acquiring the IMMEDIATE SQLite transaction, which may wait 5 seconds. An expired challenge may still be consumed using stale pre-wait values. Move both reads after acquiring the write reservation and test by holding the lock while advancing both clocks. This inherits PR #83 finding #7411104564.
- **Finding 2 — unbounded process-wide map:** `MONOTONIC_DEADLINES` inserts each issued challenge but does not remove expired/failed challenges, so memory grows indefinitely. Add expiry pruning/capacity bounds and concurrency-safe lifecycle.
- **Finding 3 — post-commit orphan:** the DB transaction commits before deadline-map insertion. If the map lock is poisoned, issue returns an error but leaves a persisted challenge without a deadline. Handle cleanup/orphan state and bound it.
- Findings posted as [PR comment #7411141711](https://github.com/Veeresh-11/Loco-Agent/pull/86#issuecomment-7411141711). Keep PR #86 draft/open until all three are resolved and exact-head CI reruns.

### Updated next review order

1. PR #87 `security/approval-ipc-peer-identity` — inspect whether Rust can authenticate the calling UI/extension peer and bind requests to the intended user/session without trusting caller-supplied identity.
2. PR #88–#90 platform authenticator prototypes, enrollment/recovery, and verifier integration; ensure no software-key or UI-click downgrade.
3. Fix PR #83/#86 post-lock freshness; PR #86 deadline registry bounds; PR #79–#84 ID/nonce/time; PR #69/71 cleanup; PR #57/#59 deterministic races; PR #64 SDK ABI; PR #67 handle-bound FS identity.
4. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #86 at exact head; posted three blocking findings on clock sampling, deadline map bounds and post-commit orphan handling.
- Updated exact-head backlog row for `security/approval-monotonic-deadlines`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #87 platform authenticator capability survey)

### PR #87 — cross-platform authenticator research

- PR: [#87 Review cross-platform approval authenticator capabilities](https://github.com/Veeresh-11/Loco-Agent/pull/87); branch `security/platform-authenticator-review`; exact reviewed head `a53dc3190b7ef6c00243d997e432355f164e04aa`; base PR #86; draft/open.
- Reviewed the new capability survey in `docs/security/APPROVAL_TRUST_BOUNDARY.md`.
- Windows WebAuthn/Windows Hello is described as a candidate native assertion path with RP/client-data/UV verification gates. macOS LocalAuthentication is correctly distinguished from a signed action-bound assertion; Secure Enclave/Keychain is treated as a separate protected-key envelope requiring enrollment/recovery and app identity. Linux libfido2 is correctly described as an optional roaming-key/device path, not a universal built-in platform authenticator.
- The survey correctly avoids claiming the authenticator displays the full LOCO action, requires Rust-side verification, and mandates fail-closed behavior without UP/UV or supported device. No authenticator is selected.
- No runtime CI is expected for this docs-only PR. No new runtime test result is claimed. No material factual/security overclaim identified in the new text.
- Inherited blockers remain: PR #86 has blocking clock-sampling, unbounded deadline-registry and post-commit orphan findings #7411141711; the trust-boundary docs also retain stale PR #73 firmlink-enforcement wording flagged in PR #78 comment #7411042825. Review posted as [PR comment #7411154354](https://github.com/Veeresh-11/Loco-Agent/pull/87#issuecomment-7411154354).
- Keep PR #87 draft/open pending inherited fixes and the remaining RP/application identity, transaction-display, same-user threat model, enrollment/recovery, IPC and independent platform security gates.

### Updated next review order

1. PR #88 platform authenticator prototype — inspect whether it implements a native user-presence assertion or only a local key-signing shortcut; verify nonce/RP/action binding and downgrade behavior.
2. PR #89–#90 authenticator verifier and enrollment/recovery integration, if present; keep platform-specific capability and protocol boundaries explicit.
3. Fix PR #83/#86 post-lock freshness and deadline-map lifecycle; PR #79–#84 nonce/ID/clock issues; PR #69/71 cleanup; PR #57/#59 race tests; PR #64 SDK ABI and PR #67 handle identity.
4. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #87 exact head; confirmed platform capability claims are carefully scoped and authenticator selection remains open.
- Updated exact-head backlog row for `security/platform-authenticator-review`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #88–#90 approval-store resource bounds)

### PR #88 — bounded in-memory challenge cache

- PR #88 exact head `f5ea3aab794ecf752a4c107cfeb325d262fc1e92` reviewed. It adds a 1,024-entry cap and prunes expired deadlines; exact-head Rust Core Tests #45326385333 and Contract Validation #45326385313 passed.
- **Finding — lock-order inversion:** issue held the cache mutex before SQLite while consume held SQLite before cache. Posted as PR comment #7411168032. PR #89 changes both paths to SQLite transaction then cache mutex; retain the review record and verify the fix in the descendant.

### PR #89 — persistent challenge retention

- PR #89 exact head `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9` reviewed. Adds bounded 256-row cleanup and a 4,096-row persistent cap, uses an IMMEDIATE transaction, aligns SQLite→cache lock order, and removes cache entry if commit fails.
- Exact-head Rust Core Tests #45326697672 and Contract Validation #45326697669 passed. No new blocking issue in the unique retention diff. It still samples wall/monotonic time before acquiring the transaction; stale-time finding #7411104564/#7411141711 remains.
- Review posted as PR comment #7411177392.

### PR #90 — SQLite main DB/WAL bounds

- PR #90 exact head `3a86a7337d48167970d340e082e2d8d065655d13` reviewed. `max_page_count` derives a 16 MiB main DB page ceiling and initialization verifies the effective page count/configuration. WAL limit 1 MiB and 128-page auto-checkpoint are configured per connection; documentation correctly states they do not create a hard instantaneous WAL quota when readers pin checkpoints.
- Tests cover PRAGMA configuration, oversized existing database rejection and writes beyond the page ceiling. Exact-head Rust Core Tests #45327152665 and Contract Validation #45327152699 passed. No blocking issue in the unique diff.
- PR #90 inherits the pre-lock wall/monotonic time sampling issue (#7411104564/#7411141711). Review posted as PR comment #7411185547.

### Updated next review order

1. PR #91 next approval-store hardening step — review exact changed code and tests; keep stale-time-after-lock as the top inherited acceptance gate until fixed.
2. Resolve PR #83/#86/#89/#90 post-lock freshness; PR #86/#88/#89 cache lifecycle/locking; PR #90 persistent/WAL storage limitations.
3. Continue platform authenticator, IPC peer identity, enrollment/recovery and verification branches; no production approval until the full ADR exit criteria pass.
4. Resolve native platform cleanup/race/ABI gates: PR #69/71 cleanup, PR #57/#59 deterministic races, PR #64 SDK ABI, PR #67 Windows filesystem identity and PR #77 macOS volume identity.
5. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #88–#90 at exact heads; recorded lock inversion, persistent retention, and SQLite page/WAL limits.
- Updated exact-head backlog rows for `security/bound-approval-challenge-cache`, `security/persistent-approval-retention`, and `security/sqlite-storage-bounds`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #91–#92 local storage and sidecar protocol)

### PR #91 — local storage and IPC boundary

- PR #91 exact head `a9328a73b01c12b8827af62850fb89ec60e65abe` reviewed. The new document accurately distinguishes SQLite main DB page ceiling from aggregate DB/WAL/SHM/temp/backup quota, specifies private per-user storage and recovery requirements, and compares Linux/macOS/Windows peer-credential candidates without claiming they prove human approval.
- No runtime CI is expected for docs-only scope. Inherited roadmap inaccuracies remain: PR #83 challenge IDs are described as caller-supplied despite PR #84 generating OS-random IDs, and PR #73 firmlink enforcement is overstated. Finding posted as PR #91 comment #7411200251.

### PR #92 — Rust sidecar stdio protocol

- PR #92 exact head `1623ad08aa05e6e6e997c54015a7d185d47c407a` reviewed. The v1 schema and protocol doc define proposal-evaluation-only NDJSON, 12 MiB bounded frames, correlation IDs, strict schema, one outstanding request, deadlines, stderr-only diagnostics, parent-owned child lifecycle, and explicit non-authorization semantics.
- Contract Validation [#45327902987](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45327902987) passed. No Rust Core Tests are expected for this schema/docs-only PR; no working Rust binary target or TypeScript bridge exists yet.
- **Finding — duplicate JSON keys:** the protocol says duplicate keys are rejected, but JSON Schema and the current Python tests validate parsed objects and cannot detect duplicate keys after parser collapse. Require raw-token/parser-level duplicate detection and add raw NDJSON vectors for duplicate top-level/nested keys, plus escaped control characters in IDs. Finding posted as PR #92 comment #7411212525.

### Updated next review order

1. PR #93 next sidecar implementation/contract integration branch — inspect raw framing parser, duplicate-key detection, bounded allocation, stdout/stderr isolation, child lifecycle and cross-language parity.
2. Resolve PR #83/#86 stale clock reads; PR #86/#88/#89 deadline cache lifecycle and lock ordering; PR #90 DB/WAL aggregate quota limits; PR #79 challenge ID policy.
3. Correct stale roadmap docs in PR #78/#91 descendants; keep issue #74 same-volume firmlink unresolved.
4. Resolve native cleanup/race/ABI gates: PR #69/71 cleanup, PR #57/#59 deterministic races, PR #64 SDK ABI, PR #67 Windows filesystem identity and PR #77 macOS volume identity.
5. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #91 and #92 at exact heads; recorded stale roadmap status and duplicate JSON key parser requirements.
- Updated exact-head backlog rows for `docs/local-storage-ipc-security-boundary` and `design/rust-sidecar-stdio-protocol`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #93–#97 sidecar and workspace-read contracts)

### PR #93 — Rust child-side stdio server

- Exact head `9b884836ee1b76aee60be0217d478edb124263db` reviewed. Bounded 12 MiB frame reader, strict DTOs, handshake/evaluate/shutdown, stdout/stderr split and subprocess tests reviewed. Exact-head Rust Core Tests #45328109282 and Contract Validation #45328109250 passed.
- Blocking: serde_json Value parsing collapses duplicate JSON keys before validation; process request limit is off by one because hello consumes one ID and loop exits at `seen_ids.len() >= 4096`, preventing graceful shutdown after 4,095 evaluations. Findings posted in PR #93 comment #7411231814.

### PR #94 — TypeScript parent sidecar client

- Exact head `d30c70c5f485b2905aed78dd16bb593af3089d8b` reviewed. Exact-head TypeScript CI #45331451761 passed Node 20/22 compile, Jest and lint.
- Blocking: returned `proposalId` is not compared with the submitted proposal; extra response fields/capabilities are accepted; JSON.parse cannot detect duplicate keys; `npm run lint` was narrowed to only two sidecar files and bypasses legacy `src` lint. Findings in PR #94 comment #7411248227.

### PR #95 — TypeScript privileged-operation inventory

- Exact head `c953b8ccc4cb729a70c2281b5de6324f7c8946dd` reviewed. The inventory distinguishes workspace reads, RAG, Git metadata, patch writes, editor context and history; correctly states the Rust sidecar is not yet the enforcement point.
- Markdown formatting defect: RAG section contains literal `\\n\\n` characters rather than actual newlines. Finding posted in PR #95 comment #7411257617. Docs-only; no runtime CI.

### PR #96 — bounded workspace-read request contract

- Exact head `76cbb675e132053fd5e35b9e3d986b717cdac4aa` reviewed. Rust Core Tests #45333696637, Contract Validation #45333696370, and TypeScript CI #45333696426 passed.
- Blocking parity gaps: Rust `char::is_control` rejects DEL/C1 controls while TypeScript only rejects C0; JSON Schema `maxLength` counts Unicode characters while runtime validators enforce 4,096 UTF-8 bytes; confirm `1.0` integer lexical behavior across schema/TS/Rust. Findings in PR #96 comment #7411272960.

### PR #97 — secure workspace read acquisition design

- Exact head `4acbee29e26fc93896c9f74c6adffe89f4c555cc` reviewed. Design correctly requires retained root handles, host-owned workspace IDs, handle-relative traversal, per-component no-follow checks, bounded same-handle reads, platform-specific mount/volume policies, and no TypeScript fallback. No runtime CI expected.
- No new blocker in the unique design. It inherits PR #96 contract parity and PR #94 transport findings. Review comment #7411281917.

### Updated next review order

1. PR #98 implementation branch, if present — verify actual Rust-owned workspace registration/read capability is not enabled until platform adapters and contract parity pass. Otherwise continue the next dependency branch from the exact-head register.
2. Fix PR #93/#94 raw duplicate-key handling, proposal correlation, strict response validation, request limit and lint scope; resolve PR #96 shared validator parity.
3. Fix approval store PR #83/#86/#88–#90 freshness/cache/locking; PR #69/71 cleanup; PR #57/#59 deterministic races; PR #64 SDK ABI; PR #67 Windows filesystem identity; PR #73–#78 firmlink/docs accuracy.
4. Continue exact-head reviews for all remaining branches in dependency order. **All branches reviewed: NO.**

### Change log — 2026-12-04

- Reviewed PRs #93–#97 at their exact heads; posted findings and recorded exact-head CI evidence where applicable.
- Updated the exact-head register for the Rust sidecar, TypeScript parent, operation inventory, workspace-read contract and acquisition design branches.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #98 expanded TypeScript data-flow inventory)

### PR #98 — expanded source inventory

- PR: [#98 Document TypeScript workspace and data-disclosure inventory](https://github.com/Veeresh-11/Loco-Agent/pull/98); branch `docs/complete-typescript-operation-inventory`; exact reviewed head `3416964f94bf021ff8295b82d05f21c12a045ed2`; base PR #97; draft/open.
- Reviewed the new inventory against the exact source files on the branch: `locoAgent.ts`, `ragEngine.ts`, `extension.ts`, webview host, provider manager, history store and secrets helper.
- Positive: separates workspace path handoff, editor-context disclosure, RAG acquisition, fixed Git metadata subprocess, direct agent patch write, user-selected history export, VS Code globalState, secret storage and provider fallback. It explicitly limits audit scope and does not claim runtime behavior changed.
- **Finding — 1 MB RAG check is not a hard read cap:** `RAGEngine.indexWorkspace` checks `stat.size > 1_000_000` and then separately calls `workspace.fs.readFile`. A file can grow/be replaced after stat, and the full new content is read without a byte-limited handle. The 1 MB threshold is only a pre-read filter, not a guaranteed maximum read. Correct the document and retain this as a resource/identity gap until bounded same-handle acquisition exists.
- Confirmed `LOCOAgent.readFile` has no byte/containment/identity bound and hides all errors as empty string; `applyPatch` writes directly through VS Code APIs; provider fallback can move context to another provider; history has entry-count but no serialized-byte cap.
- Review finding posted as [PR comment #7411303861](https://github.com/Veeresh-11/Loco-Agent/pull/98#issuecomment-7411303861). Docs-only; no runtime CI expected or claimed.

### Updated next review order

1. PR #99 next TypeScript static regression gate / privileged API audit — verify it catches direct filesystem/process APIs across the whole source tree without false confidence from a narrow lint scope.
2. Complete transitive provider/dependency audit and define aggregate RAG byte/chunk budgets; no Rust read capability until handle-relative adapters are implemented and tested.
3. Resolve PR #94 strict parent protocol, PR #93 duplicate-key/request cap, PR #96 path/numeric parity, and approval-store PR #83–#90 freshness/cache findings.
4. Correct docs findings PR #73/#78/#91/#95/#98 and native cleanup/race/ABI findings.
5. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #98 at exact head against the relevant TypeScript source files; posted the RAG pre-read-stat gap.
- Updated exact-head backlog row for `docs/complete-typescript-operation-inventory`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #99 TypeScript privileged-operation regression gate)

### PR #99 — AST static regression guard

- PR: [#99 security: add TypeScript privileged-operation regression gate](https://github.com/Veeresh-11/Loco-Agent/pull/99); branch `security/typescript-operation-regression-gate`; exact reviewed head `488fe97d9276570239c29e7964aefa43cdfee5b9`; base PR #98; draft/open.
- Reviewed the AST scanner, TypeScript CI workflow, package script and inventory docs.
- Exact-head TypeScript CI [#45334666975](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45334666975) failed both Node 20 and Node 22 at `npm run lint` (`no-control-regex` in `workspaceReadContract.ts:22`). The new static gate steps were skipped; no passing static-gate result exists.
- **Finding 1:** CI workflow runs `npm run security:check-privileged-operations` twice; remove duplicate.
- **Finding 2:** scanner reports every `fs`/`child_process`/`worker_threads` import and has only one direct-call exception, so it will flag already-inventoried baseline operations in `locoAgent.ts`, `ragEngine.ts`, and `rustSidecarClient.ts`. Add a machine-readable reviewed baseline/allowlist and fail only on newly introduced/unapproved call sites.
- **Finding 3:** AST walk scans only `.ts`, not `.tsx/.mts/.cts`, and misses CommonJS `require`, dynamic import, `createRequire`, and common alias forms such as `const workspaceFs = vscode.workspace.fs`. Expand coverage/tests or narrow the claim.
- **Finding 4:** the guard only checks that the inventory file exists; it does not verify that an allowlisted operation has a matching inventory record. Lint remains narrowed to selected files and is not full-source coverage.
- Findings posted as [PR comment #7411327335](https://github.com/Veeresh-11/Loco-Agent/pull/99#issuecomment-7411327335). Keep PR #99 draft/open until all are addressed and the exact-head Node 20/22 jobs pass through the static gate.

### Updated next review order

1. PR #100 next implementation branch — inspect exact changes after the static-gate work; preserve exact-head review and CI evidence.
2. Fix PR #94/#99 parent transport and static gate; PR #93 duplicate JSON keys/request limit; PR #96 cross-language contract parity; PR #98 RAG hard-cap documentation.
3. Resolve approval-store PR #83–#90 freshness, map lock order/lifecycle and persistent quota; native PR #69/71 cleanup, PR #57/59 races, PR #64 ABI, PR #67/77 volume identity.
4. **All branches reviewed: NO** until every exact current branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #99 exact head; recorded failed lint, duplicate CI step, baseline false positives and AST bypass gaps.
- Updated exact-head backlog row for `security/typescript-operation-regression-gate`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #100 BSD stat firmlink diagnostics)

### PR #100 — additional native stat surfaces

- PR: [#100 test(macos): inspect BSD stat flags for firmlink entries](https://github.com/Veeresh-11/Loco-Agent/pull/100); branch `investigate/macos-stat-firmlink-flags`; exact reviewed head `52202489cb1deafe0cadf8e45b6c4a906a5ce7b2`; draft/open.
- Reviewed the C probe, workflow trigger, macOS adapter note and roadmap evidence.
- Exact-head Rust Core Tests [#45360170324](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45360170324) passed Ubuntu, Windows and macOS. The macOS job compiled both C probes with `clang -Wall -Wextra -Werror` and ran them.
- For `/Users`, `/Applications`, and `/Library`, parent-relative `fstatat(AT_SYMLINK_NOFOLLOW)`, followed `fstatat`, opened-handle `fstat`, `getattrlistat`, and `fgetattrlist` all returned `0x00100000`; no tested surface exposed `SF_FIRMLINK (0x00800000)`. This is useful negative diagnostic evidence only; it does not authorize path traversal.
- **Blocking cleanup issue:** the APFS fixture cleanup uses `set +e`, ignores detach failure, conditionally skips mountpoint removal but still removes the image and exits 0. A failed detach can be hidden while leaving a mounted volume. This duplicates PR #69 cleanup finding #7410946984 and is posted on PR #100 as #7411356671.
- Keep PR #100 draft/open; issue #74 remains unresolved and independent native review is required.

### Updated next review order

1. PR #102 onward firmlink-entry diagnostics/implementation — verify every claimed signal against exact native macOS logs and authoritative Apple/XNU semantics; distinguish diagnostics from enforcement.
2. Resolve APFS cleanup in PR #69/#100 and Linux unmount cleanup in PR #71; ensure failures are visible and mounted resources/backing images are preserved.
3. Continue platform branches and then approval/IPC implementation; do not mark the security core complete until inherited findings are fixed and integration is independently audited.
4. **All branches reviewed: NO** until every current exact branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #100 at exact head; verified all BSD stat surfaces still report `0x00100000` on the tested macOS runner.
- Updated exact-head backlog row for `investigate/macos-stat-firmlink-flags` and retained the duplicated APFS cleanup gate.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #102 macOS no-firmlink path diagnostics)

### PR #102 — descriptor-path and extended attribute diagnostics

- PR: [#102 test(macos): probe descriptor paths without firmlink resolution](https://github.com/Veeresh-11/Loco-Agent/pull/102); branch `investigate/macos-fcntl-nofirmlink`; exact reviewed head `cdaf70e0fa835f8df61ae13148721f782bcbe779`; base PR #100; draft/open.
- Exact-head Rust Core Tests [#45343331492](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45343331492) passed Ubuntu, Windows and macOS. Inspected macOS job #138271898373.
- `F_GETPATH`/`F_GETPATH_NOFIRMLINK` descriptor paths, sequential rename/replacement, and 2,000-cycle concurrent rename stress passed; log reported 4,000 paired observations, zero path errors/unexpected paths/writer errors, and stable descriptor identity.
- Parent-entry common attributes showed `entry_parentid` matched the retained root but `entry_fsid` matched the opened Data-volume target, not the System root. `ATTR_CMNEXT_NOFIRMLINKPATH` returned Data-volume paths for `/Users`, `/Applications`, `/Library`, `/private`, while `/System` and `/usr` remained unchanged; ordinary symlink alias was preserved. `getdirentriesattr` returned `ENOTSUP` on APFS.
- Custom Seatbelt profile allowed `F_GETPATH` but denied `F_GETPATH_NOFIRMLINK` command 102 with errno 1, confirming command-specific sandbox restrictions. Capability must remain optional and fail closed.
- No blocking defect in the diagnostic-only diff. Finding/summary posted as [PR comment #7411376589](https://github.com/Veeresh-11/Loco-Agent/pull/102#issuecomment-7411376589). APFS cleanup still inherits PR #69/#100 detach-failure issue #7411356671.

### Updated next review order

1. PR #103 `security/macos-firmlink-preflight` — review the production pre-open `ATTR_CMNEXT_NOFIRMLINKPATH` check and post-open descriptor cross-check. Verify parent/child expected-path construction, malformed response handling, exact retained-handle binding, concurrency, and sandbox capability fallback.
2. PR #104 bulk preflight and #107 parser hardening — ensure the live production path uses the hardened parser and retains per-entry bounds/alignment/non-overlap validation.
3. PR #108 nested System/Data firmlink tests — review actual OS-provided mapping selection and fail-closed assertions; distinguish cross-volume System/Data from same-volume cases.
4. Fix APFS detach cleanup in PR #69/#100/#102 and Linux umount cleanup in PR #71; continue approval/IPC and all remaining branch reviews.
5. **All branches reviewed: NO** until every exact current branch head has a dated review record.

### Change log — 2026-12-04

- Reviewed PR #102 exact head and inspected the macOS diagnostic output, rename stress, sandbox denial and filesystem identity results.
- Updated exact-head backlog row for `investigate/macos-fcntl-nofirmlink`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #67 Windows NTFS filesystem admission)

### Repository-wide inventory and branch-review status

- Refreshed both pages of the live GitHub branch inventory: **179 branches** (100 + 79). Refreshed both pages of open PRs: **155 open PRs** (100 + 55). No branch names were added or removed from the preceding census.
- Reconciled the complete exact-head backlog against the live branch census. The inventory remains repository-wide; branches without a dated review of their exact current SHA remain pending. The tracker branch is recorded at the pre-update census SHA and advances again when this tracker update is committed.
- PR #67 code was reviewed at `468a248f26b3a4c8c989739caa570db1ba7bf285`; its security-document follow-up is documentation-only commit `2ddfcaba9cea4a4210c141553c8b30b709c431f9`.
- **All branches reviewed: NO.** A complete 179-branch inventory is not a line-by-line review. Exact-head review status is recorded per branch in the existing coding-review backlog.

### PR #67 review result

- PR: [#67 security(windows): allow only tested NTFS volumes](https://github.com/Veeresh-11/Loco-Agent/pull/67); branch `security/windows-ntfs-allowlist`; code head `468a248f26b3a4c8c989739caa570db1ba7bf285`; base PR #66; draft/open.
- Reviewed `core/loco-core/src/windows_root_handle.rs`, `docs/security/WINDOWS_NATIVE_ROOT_PROTOTYPE.md`, and the PR discussion/review state.
- Positive change: root admission now uses an explicit NTFS-only allowlist and fails closed when the filesystem query fails or returns any other name. ReFS/FAT/exFAT remain unsupported.
- **Blocking finding — filesystem identity is queried by path before root-handle acquisition:** `query_filesystem_name(volume_guid_root)` calls `GetVolumeInformationW` on the volume-GUID path, then separately opens the root with `CreateFileW`. The query is not bound to the exact handle retained as authority; a volume/path state change between calls can invalidate the allowlist decision. Acquire/validate the root handle first, then query filesystem identity from that handle using a documented handle-bound API or a rigorously validated volume-identity procedure that proves the query refers to the retained handle. Fail closed if binding cannot be established.
- **Coverage gap:** the new test proves only that the current Windows CI temp volume is NTFS and admitted. It does not test non-NTFS rejection, query failure, malformed/empty filesystem-name output, or query/open identity mismatch. Add deterministic tests around an injectable query/binding boundary and native unsupported-filesystem coverage on a suitable VM. Do not expand the allowlist beyond NTFS.
- Exact-head CI: Rust Core Tests [#45182767243](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182767243) passed Ubuntu, Windows, and macOS jobs; Contract Validation [#45182767334](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45182767334) passed. Windows-gated tests executed on Windows. These results do not resolve the handle-binding finding or establish non-NTFS behavior.
- No prior review submissions, inline threads, or discussion comments were present. Finding posted as [top-level PR comment #7410390717](https://github.com/Veeresh-11/Loco-Agent/pull/67#issuecomment-7410390717). This is a source-level review, not independent Windows-native security approval.
- Updated the respective Windows native-root security note on the PR branch; docs-only follow-up commit `2ddfcaba9cea4a4210c141553c8b30b709c431f9`. PR #67 remains draft/open and unaccepted pending the handle-bound query correction and stronger tests. No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Refreshed the complete 179-branch and 155-open-PR inventories and retained all branches in the coding-review backlog.
- Reviewed PR #67 at exact code head `468a248f26b3a4c8c989739caa570db1ba7bf285`, posted the blocking finding, and updated the Windows native-root security document.
- Updated the exact-head backlog row for `security/windows-ntfs-allowlist` to its documentation follow-up head; next review order is PR #64/#66, then PR #57–#59/#70.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.
## Coding review continuation — 2026-12-04 (PR #103–#104 and current top descendant PR #176)

### Live inventory reconciliation

- Refetched both GitHub REST branch pages and both open-PR pages: **179 branches** and **155 open PRs**.
- Compared all 179 live branch names and head SHAs with the existing exact-head register: **0 missing branches, 0 stale branch names, 0 product-branch SHA mismatches**. The only SHA difference was `docs/project-progress-tracker` itself, which advances with this documentation update. The row records its pre-update head `4cb4448c3c4ef57bd8040bfb92415a3e8fd776d5`.
- **All branches reviewed: NO.** The full inventory is reconciled, but many exact heads remain pending. Branch census is not code review; each pending row remains in the coding-review backlog.

### PR #103 — macOS pre-open firmlink preflight

- Exact head `15e9a8ce6d7d1a974fc04e369e8fffb899119916` independently reviewed. `getattrlistat(parent_fd, name, ATTR_CMNEXT_NOFIRMLINKPATH, ...)` preflights before `openat`, then post-open descriptor path/root/f_fsid checks fail closed. Exact-head Rust, TypeScript and contract workflows passed; macOS reported 118 passed, 0 failed, 1 ignored.
- No new blocking defect in the unique adapter implementation. Same-volume firmlink semantics, independent XNU review, parent protocol defects and APFS cleanup remain. Review comment #7411398821.

### PR #104 — bulk firmlink preflight/parser integration

- Exact head `a52d5b64929c10c3596b45db38ca902ac8f88ecc` independently re-reviewed. Production path calls the hardened length-delimited bulk-record parser; tests cover optional errors, required attributes, 766-byte UTF-8 name cap, alignment, fixed-field separation, overlapping payloads, NUL and malformed references.
- Exact-head Rust Core Tests #46001917390 and Contract Validation #46001917511 passed. macOS job #140515454612: 129 passed, 0 failed, 1 ignored. No new parser/descriptor-binding defect identified.
- Acceptance still blocked by issue #74 semantics, APFS detach cleanup, parent protocol defects, native support matrix and independent security review. Review comment #7411409962.

### PR #176 — current top descendant diagnostic/parser fixture branch

- Exact head `36bbc51c4c6934438c18e5400d265857efc5182e` reviewed. Synthetic C parser harness now covers returned-flags omission/malformed records and bulk-record parser cases; TypeScript parent checks returned proposal ID equality with submitted proposal ID.
- Exact-head TypeScript CI #46564420565 passed Node 20/22; Rust Core Tests #46564420777 passed Ubuntu/macOS/Windows. Contract Validation was not confirmed for this head.
- **Finding — JavaScript ID regex trailing newline:** `isValidId()` uses `^[A-Za-z0-9._:-]+$`, which can match before a final line terminator. A provider-supplied `proposalId` such as `p-1\\n` can pass TypeScript and then be rejected by Rust, consuming the bounded child restart budget. Reject trailing LF/CR/U+2028/U+2029 and share fixtures with Rust.
- **Diagnostic gap:** `print_path_api_flags()` returns immediately on a `getattrlistat` syscall error and suppresses the independent `openat` + `fgetattrlist` result. Record the path error but continue the descriptor-based probe when possible. Findings posted as PR #176 comment #7411460145.
- PR #176 still inherits duplicate raw JSON key handling and strict response-shape issues from PR #92–#94. Keep draft/open.

### Next execution/review order

1. Fix PR #176 trailing-line-terminator ID validation and independent descriptor probe continuation; rerun exact-head TypeScript/Rust/contract CI.
2. Resolve PR #69/#100/#102 APFS detach cleanup; PR #71 Linux umount cleanup; PR #57/#59 deterministic race windows.
3. Resolve approval-store stale wall/monotonic samples before SQLite lock (PR #83/#86/#89/#90), bounded deadline map/lock lifecycle (PR #86/#88/#89), and challenge/nonce/epoch contracts.
4. Resolve PR #93/#94 duplicate JSON keys, request-limit off-by-one, response proposal binding/strict capabilities and full-source lint; PR #96 Rust/TS/schema parity; PR #98 RAG hard-read cap; PR #99 static guard baseline/bypass gaps.
5. Correct PR #73/#78/#91 stale firmlink/status documentation and keep issue #74 open. Continue the remaining 179-branch exact-head backlog in dependency order.
6. **All branches reviewed: NO.** Do not merge/close PRs or delete branches until the full secondary audit is complete.

### Change log — 2026-12-04

- Reconciled all 179 live branch names/SHAs and 155 open PRs against the tracker.
- Reviewed PR #103, #104 and current top descendant #176 at exact heads; posted review comments and recorded CI evidence.
- Updated exact-head backlog rows for the three branches.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Coding review continuation — 2026-12-04 (PR #173 nested System/Data firmlink regression)

### PR #173 — OS-map-driven preflight test

- PR: [#173 test(macos): reject nested System/Data firmlink mappings](https://github.com/Veeresh-11/Loco-Agent/pull/173); branch `test/macos-nested-system-data-mappings`; exact reviewed head `9e36e45b46f4becf4e84fb18d3a465ce84a26257`; base PR #104; draft/open.
- Independently reviewed the test-only diff and production bulk parser/preflight helpers. It reads `/usr/share/firmlinks`, selects nested `/System/Library/` mappings, compares `bulk_entry_path_no_firmlink` with the mapped Data-volume target, and asserts `preflight_entry_path()` returns `FirmlinkBoundary` for each selected entry. `tested > 0` prevents a vacuous pass.
- The PR correctly limits the claim to direct preflight rejection; it does not claim to exercise `capture()`'s later open/read boundary or prove target bytes are never read.
- Exact-head Rust Core Tests [#46566005736](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46566005736) and Contract Validation [#46566005741](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46566005741) passed. No new actionable defect found in this scoped test.
- Review posted as [PR comment #7411488334](https://github.com/Veeresh-11/Loco-Agent/pull/173#issuecomment-7411488334). This test covers hosted System/Data mappings only; same-volume firmlink semantics and issue #74 remain open. PR #173 inherits APFS cleanup, parent protocol and independent native-review gates.

### Next execution order

1. Fix PR #176 trailing-line-terminator ID validation and independent descriptor diagnostic continuation; rerun exact-head CI.
2. Fix APFS detach and Linux umount cleanup in PR #69/#100/#102 and #71; ensure no mounted backing image or bind mount is removed/hidden after failed detach.
3. Resolve PR #83/#86/#89/#90 clock freshness and deadline registry lifecycle; PR #93/#94/#99 protocol/static gate; PR #96 cross-language parity; PR #98 RAG hard-read cap.
4. Resolve PR #57/#59 deterministic race windows, PR #64 SDK ABI review, PR #66 approval freshness, PR #67 Windows filesystem identity, and issue #74 firmlink semantics.
5. Continue all remaining branches in the exact-head register. **All branches reviewed: NO.**

### Change log — 2026-12-04

- Independently reviewed PR #173 at exact head and verified the exact-head Rust/contract workflows.
- Updated exact-head backlog row for `test/macos-nested-system-data-mappings`.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.

## Exact-head review register refresh — 2026-12-04

- Refreshed the current branch census: 179 branches (100 + 79), 155 open PRs (100 + 55). Compared all branch names/SHAs with the register: no missing names, no stale names, and no product-branch SHA mismatches. Only the tracker branch advances with each tracker commit.
- Updated the latest exact-head backlog occurrence for the branches reviewed in this continuation. Historical snapshots earlier in the document are preserved.
- Reviewed-at-exact-head rows in this continuation include PRs #57–#59, #64, #66, #69–#73, #75–#81, #83–#100, #102–#104, #173 and #176 where the recorded SHA matches the reviewed head. All other current branch rows remain pending.
- **All branches reviewed: NO.** The 179-branch inventory is reconciled; the unreviewed exact-head rows remain in the existing coding-review backlog. No PRs merged/closed and no branches deleted.
## Tracker integrity repair — 2026-12-04

- Retained the latest complete canonical tracker copy and removed an accidental duplicated/corrupted copy from the document body.
- Added the missing current branch row `test/macos-diagnostic-c-record-fixtures` at exact head `36bbc51c4c6934438c18e5400d265857efc5182e`; its review findings are recorded in PR #176 comment #7411460145.
- The current branch register is intended to contain all 179 live branches exactly once. The tracker branch itself advances with this repair commit; its row records the pre-update head above.
- **All branches reviewed: NO.** All unreviewed rows remain pending; no PRs merged/closed and no branches deleted.
### Register counts — 2026-12-04

- Current register: 179 unique branch rows; 43 product branches have exact-head review records, 135 product branches remain pending, and one row is the tracker branch itself.
- The current branch/PR inventory remains 179 branches and 155 open PRs. All product branch names and SHAs match; only the tracker branch changes with this commit.
- **All branches reviewed: NO.**

# Coding review continuation — 2026-12-04 (PR #93 Rust sidecar child)

### PR #93 — bounded Rust stdio sidecar

- PR: [#93 feat(rust): add bounded stdio authority sidecar](https://github.com/Veeresh-11/Loco-Agent/pull/93); branch `feat/rust-sidecar-stdio-server`; exact reviewed head `9b884836ee1b76aee60be0217d478edb124263db`; base PR #92; draft/open.
- Reviewed the complete child-side Rust diff, protocol/schema changes, subprocess tests, and existing PR discussion.
- Positive implementation: uses bounded frame reads (12 MiB), stderr-only diagnostics, handshake before evaluate, strict serde unknown-field rejection for message DTOs and proposal DTOs, request ID uniqueness, 4,096 request lifecycle cap, sequential decision responses, and graceful shutdown. No workspace read/write or command execution is implemented.
- Exact-head Contract Validation run #45328109250 passed; exact-head Rust Core Tests run #45328109282 passed (both completed successfully).
- No formal GitHub review submissions or inline review threads were present at this head. The connector timeline contains a prior author-posted review comment with the following findings; they remain unresolved:
  1. **Duplicate JSON object keys are not rejected before serde_json::Value parsing.** `serde_json::from_str::<Value>` accepts repeated object keys and retains the last value. Add duplicate-key rejection at raw JSON token/deserializer level before any Value construction, with top-level, nested, escaped-key, and duplicate critical-field fixtures.
  2. **Request-limit boundary is inconsistent/off by one.** The code increments `request_count` and checks `> MAX_REQUESTS_PER_PROCESS`, then separately checks `seen_ids.len() >= MAX_REQUESTS_PER_PROCESS` after every message. Since the handshake consumes one ID, the post-loop condition can terminate at the configured count before the explicit evaluate limit response; the advertised 4,096 evaluation allowance is not actually the same as total unique IDs. Define whether the cap includes handshake/shutdown, enforce one consistent limit before accepting the next request, and test exactly at and one beyond the boundary.
  3. **Frame/parser regression tests are incomplete.** Add explicit CRLF, exact maximum, max+1 with newline, unterminated max+1, empty/blank, invalid UTF-8, malformed JSON, duplicate keys, repeated hello, unknown message type, and unknown fields in each envelope. Include multi-frame input and assert stdout contains only complete protocol JSON lines.
  4. **Schema/runtime error behavior differs.** Some malformed/unsupported requests terminate with stderr only while schema defines correlated error frames. Document the deliberate mapping and test every fatal/nonfatal category. Never emit an error response with an unvalidated/malformed request ID.
  5. Child cannot enforce deadlines while blocked reading stdin; retain parent-enforced handshake/request timeout and process termination/reaping as an integration requirement in PR #94.
- Review disposition: do not merge #93 yet. It remains a proposal-evaluation-only prototype and cannot provide authorization or enable privileged functionality.
- Existing discussion contains findings; no new PR comment was added in this pass. Do not count a prior author comment as independent approval.

### Next execution/review order

1. Fix #93 duplicate-key rejection, request-limit semantics, and frame/error contract tests; rerun exact-head Contract Validation and Rust Core Tests.
2. Re-review #94 parent bridge at its newest head after checking whether the previously recorded proposal-ID binding, exact capability/response schema, duplicate-key detection, cleanup, and full-source lint findings are resolved.
3. Continue #176, APFS/Linux cleanup, approval-store freshness/concurrency, native filesystem trust, and cross-language parity in dependency order.
4. Preserve fail-closed behavior: no writes, patch application, command execution, or production activation until all upstream native, approval, protocol, integration, and review gates pass.

### Change log — 2026-12-04

- Reviewed PR #93 at exact head `9b884836ee1b76aee60be0217d478edb124263db`; confirmed successful Contract Validation #45328109250 and Rust Core Tests #45328109282.
- Recorded duplicate JSON key handling, ambiguous request-limit boundary, frame/error test gaps, and parent deadline dependency.
- **All branches reviewed: NO.** No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (architecture/action-contracts)

### Branch review — `architecture/action-contracts`

- Exact branch head: `a9fc23f1906fd002ad99fe0e51579052d76fe57c`. Confirmed the live branch ref is identical to this SHA using commit comparison (0 ahead / 0 behind).
- Compared against `main`: branch is 9 commits ahead and 48 behind; merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. Unique delta contains nine added contract/architecture/threat-model files: action proposal, security decision and audit event schemas; examples; contract README; polyglot architecture, migration roadmap and threat model.
- Reviewed all nine added files at the exact branch head. No workflow runs were returned for this SHA for either push or pull_request events; schema/contract CI is therefore **not verified** in this review.
- Positive findings: proposal schema rejects unknown top-level/action fields; version is explicit; action types are enumerated; documentation correctly states model output is untrusted, JSON Schema is not authorization, filesystem validation must occur at point of use, and Rust remains the authority. Threat model covers prompt injection, traversal, approval replay, bypass, provider abuse, IPC, secrets, unsafe writes, DoS and supply chain.

### Findings — remediation required before this contract is accepted

1. **Blocking contract gap — allow decisions can be non-expiring.** `security-decision.schema.json` requires `issuedAt` but leaves `expiresAt` optional for every decision. The contract README says an `allow` must be narrowly scoped and time-limited. The schema currently accepts an `allow` decision with no expiry. Add conditional schema rules that require a bounded expiry for allow decisions (and define the permitted relationship between issuedAt/expiresAt); add negative/positive validator fixtures.
2. **Path-schema absolute-path gap.** `workspaceRelativePath` rejects a leading forward slash and drive-letter prefix, but does not reject a leading backslash/UNC path. A value such as `\\\\server\\share\\file` or `\\Windows\\system.ini` can pass the schema pattern despite being absolute on Windows. Reject both leading slash forms and test UNC, rooted-backslash, drive-relative, mixed-separator and parent-segment variants. This remains a syntactic defense only; Rust must still resolve and enforce the actual filesystem boundary.
3. **Audit event resource bounds are incomplete.** `details` is described as bounded metadata but has no `maxProperties`, key length/pattern restriction, or string-value maximum; an event can therefore contain arbitrarily many/large metadata keys and strings. Bound property count, key length and string values, and set numeric limits; test over-limit cases.
4. **Patch size unit is ambiguous.** JSON Schema `maxLength` constrains string characters, not UTF-8 bytes. The schema sets patch maxLength to 1,000,000 but the contract does not define the corresponding byte cap. Define both character and encoded-byte limits at the receiving implementation and test multi-byte payloads around the boundary.
5. **Approval/expiry semantics are underspecified in schema.** `approvalChallenge` is optional without decision-dependent validation, and `expiresAt` is optional. Define the exact allowed shape for `deny`, `approval_required`, and `allow`; do not infer authorization from schema-valid shape alone. Ensure runtime validation enforces challenge/action-digest binding and freshness.

- Example patch digest is a syntactically valid placeholder (`aaaa…`); mark it explicitly as illustrative and ensure examples are never treated as real approval evidence.
- Documentation correctly warns that `format: date-time` requires format assertion; CI must prove the chosen validator enables format checking.
- Disposition: mark this branch reviewed at its exact head, but keep the contract **not accepted** until findings 1–5 are addressed and validator tests pass. This review is a contract/design review, not proof of runtime enforcement or an independent security approval.

### Branch census and review status — 2026-12-04

- Refreshed both live branch-search pages: **179 branch names** (100 + 79). The exact-head register contains **179 unique rows** with no missing live names, stale names or duplicate rows.
- Before this review, the tracker counted 43 product branches reviewed at exact head, 135 product branches pending, plus the tracker branch's documentation-only self-update. This review adds one product branch: **44 product branches reviewed; 134 product branches pending; 1 tracker branch**.
- **All branches reviewed? NO.** The full inventory is reconciled, but 134 product branches remain pending exact-head code review. The branch search endpoint supplies names only; current SHAs were independently verified here only for `architecture/action-contracts`. Do not infer that every other register SHA still matches its live branch head without a per-branch compare.
- Next coding-review target: `architecture/polyglot-foundation` at the SHA recorded in the exact-head register; verify its live head first, then inspect its full unique diff. Continue in dependency order after that.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed all nine files in `architecture/action-contracts` at exact head; recorded five contract/security findings and no CI evidence.
- Refreshed branch-name census and exact-head register consistency: 179/179 names accounted for.
- Updated exact-head review counts to 44 product branches reviewed, 134 pending, plus one tracker branch.


## Coding review continuation — 2026-12-04 (architecture/polyglot-foundation)

### Branch review — `architecture/polyglot-foundation`

- Exact branch head: `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`; verified the live branch ref is identical to this SHA (0 ahead / 0 behind).
- Compared against `main`: 3 commits ahead, 48 behind; merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. The unique branch delta consists of three added files: `docs/architecture/POLYGLOT_ARCHITECTURE.md`, `docs/architecture/POLYGLOT_MIGRATION_ROADMAP.md`, and `docs/security/POLYGLOT_THREAT_MODEL.md`.
- Fetched and reviewed all three files at this exact head. Their blob SHAs exactly match the corresponding three files already inspected on `architecture/action-contracts`; this is a duplicate documentation stack, not an additional implementation delta. No push or pull_request workflow runs were returned for this SHA.
- Positive findings: incremental migration and rollback are explicit; TypeScript is presentation/integration, Python produces untrusted proposals, Rust is the enforcement authority; the threat model covers prompt injection, path traversal, stale/replayed approval, execution bypass, provider abuse, IPC, secret leakage, unsafe writes, resource exhaustion, supply chain, local-service misconfiguration and policy downgrade. It explicitly warns Rust is not a sandbox by itself.

### Finding

1. **Protocol terminology mismatch:** `POLYGLOT_ARCHITECTURE.md` specifies “JSON-RPC over stdio”, while the current sidecar contract and implementation use a custom versioned NDJSON envelope, not JSON-RPC framing/semantics. Correct the architecture wording to “versioned NDJSON over stdio” or formally adopt JSON-RPC with a versioned migration and compatible schemas. Do not allow the architecture document to imply a protocol contract that the implementation does not satisfy.

- No additional distinct finding was found in the migration roadmap or threat model beyond the contract/schema findings recorded for `architecture/action-contracts`.
- Disposition: reviewed at exact head; documentation is useful as a proposal but is not an accepted implementation or security approval. Resolve the protocol terminology mismatch and reconcile duplicate documentation ownership before merging either architecture branch. No PR exists for this branch in the current PR search snapshot; do not create a PR merely to duplicate content already present on another branch.

### Updated branch review status — 2026-12-04

- Two product branches reviewed in this continuation: `architecture/action-contracts` and `architecture/polyglot-foundation`.
- Current exact-head register: **45 product branches reviewed; 133 product branches pending; 1 tracker branch** (179 total).
- **All branches reviewed? NO.** 133 product branches remain pending exact-head review. All 179 branch names match the register; current SHA was independently compared only for branches reviewed in this continuation and the immediate next branch target.
- Next coding-review target: `build/authority-native-artifact-matrix` at the exact-head SHA in the register. Verify the live branch head before reviewing the full diff and artifact/provenance claims.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed all three architecture/threat-model files on `architecture/polyglot-foundation`; confirmed their blob identities match the already reviewed architecture files.
- Recorded the JSON-RPC vs NDJSON terminology mismatch and absence of exact-head CI evidence.
- Updated exact-head counts to 45 product branches reviewed, 133 pending, plus one tracker branch.


## Scoped coding review — 2026-12-04 (build/authority-native-artifact-matrix)

### Exact-head and scope

- Live branch `build/authority-native-artifact-matrix` is identical to tracker-recorded head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8` (0 ahead / 0 behind).
- Compared with `main`, this is a very large stacked branch: 494 commits ahead, 48 behind, with 80 changed files in the unique delta. A complete review of all 80 files and 494 commits is not claimed here.
- Performed a scoped review of `.github/workflows/authority-native-artifact-builds.yml`, `core/loco-core/Cargo.toml`, and `package.json` at this exact branch head.
- Exact-head Authority Native Artifact Builds workflow run #45569754321 completed successfully. This is workflow evidence only; it does not close the review findings below.

### Findings from scoped review

1. **Supply-chain pinning gap:** the artifact workflow uses mutable action/toolchain references (`actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `actions/upload-artifact@v4`, `actions/download-artifact@v4`, `actions/setup-node@v4`). Use verified full commit-SHA pins with documented update automation and least-privilege permissions. A separate immutable-action branch exists but this workflow file itself must be checked for the pinned versions at its final accepted head.
2. **Non-reproducible Cargo build invocation:** `cargo build --release` is invoked without `--locked`. Require a committed Cargo.lock and `--locked` (or `--frozen`) for release artifact builds; fail if lockfile resolution would change.
3. **Lint coverage regression in the stacked package manifest:** `package.json` sets `lint` to only `src/core/rustSidecarClient.ts` and its test, while moving the prior full `eslint src --ext ts` command to `lint:legacy`. The standard CI invokes `lint`, not `lint:legacy`; this excludes the rest of the extension source and can produce a misleading green result. Restore full-source lint or explicitly gate a temporary baseline/exclusion with a tracked expiry.
4. **Review scope limitation:** this branch includes the entire Rust authority, platform adapters, approval store, protocol, extension bridge, workflows and docs in a single large stack. The scoped workflow review does not validate native filesystem code, approval logic, protocol implementation, or packaging behavior end-to-end.

- Positive: workflow requests only `contents: read`, uses separate platform jobs, uploads per-target binaries, checks non-empty staged files, and verifies all four expected native paths are present in the VSIX listing.
- No conclusion is made that native artifacts are safe or release-ready; the run proves only that this workflow completed successfully on the recorded head.
- Disposition: **partial/scoped review only; keep the branch pending in the exact-head register** until all 80 files/unique changes are reviewed and the above findings are resolved or explicitly accepted by independent review.

### Next review work

1. Continue this branch's full-diff review by dependency order: Cargo lock/dependency graph and action pinning; then Rust approval store and authority protocol; then Linux/macOS/Windows filesystem adapters; then TypeScript parent bridge and package contents.
2. Do not mark this branch reviewed based on one workflow or a scoped file inspection.
3. Current full inventory remains 179 branches, 45 product branches reviewed, 133 product branches pending, plus one tracker branch. **All branches reviewed: NO.**
4. Next independent branch after this scoped stack review: `ci/automated-quality-gates`; verify its live head before inspecting the full diff.

### Change log — 2026-12-04

- Reviewed the artifact build/package workflow and package/Cargo manifests at exact head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- Recorded mutable action/toolchain refs, missing `--locked` build enforcement, narrowed lint coverage, and the 80-file/494-commit review limitation.
- Exact-head workflow #45569754321 passed; branch remains pending overall. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (build/authority-native-artifact-matrix: dependency, protocol and filesystem-adapter sections)

### Exact-head confirmation and scope

- Re-confirmed that live branch `build/authority-native-artifact-matrix` is identical to recorded commit `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8` (compare result: identical, 0 ahead / 0 behind).
- Compared with `main`: 494 commits ahead, 48 behind, merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`, 80 files in the unique diff. This remains a partial review of the large stack; it is not a complete review of all 80 files or 494 commits.
- Inspected the Cargo/package manifests and lockfile presence; four relevant GitHub Actions workflows; the approval binding/clock/store and security-decision DTO; v2 protocol DTO/session/handler and stdio tests; canonical action digest and audit-event DTO; workspace registry/factory; and key Linux, macOS and Windows adapter paths, shared portable-path/snapshot validation, plus the existing native filesystem API review and support-matrix documents.
- `package-lock.json` is present and the VSIX workflow uses `npm ci`. Neither `core/loco-core/Cargo.lock` nor root `Cargo.lock` exists at this branch head.

### Additional findings — dependency, workflow and protocol

1. **High — Rust dependency graph is not locked.** The native crate declares semver ranges in `core/loco-core/Cargo.toml`, but there is no committed Cargo.lock at the crate or repository root. Artifact builds and Rust test workflows run Cargo without `--locked`/ `--frozen`. The same source commit can therefore resolve a different transitive dependency graph over time. Commit the correct lockfile and enforce locked resolution in every build/test job; add a CI assertion that fails if lockfile resolution would change.
2. **High — duplicate JSON object keys are not rejected before typed decoding.** The v1 and v2 sidecar handlers first deserialize frames into `serde_json::Value`, then convert the value into typed request structs. Duplicate keys can be collapsed by the intermediate map representation before `deny_unknown_fields` and typed validation run. Reject duplicate keys at the original byte-stream deserialization boundary (including nested proposal/action objects) and add adversarial tests for duplicate `protocolVersion`, `requestId`, `messageType`, `action`, and action fields. Do not rely on last-key-wins behavior for security-sensitive protocol messages.
3. **Medium — native-artifact workflow path filters are incomplete for the package it produces.** The workflow builds and packages a VSIX but its pull-request and push path filters focus on `core/loco-core/**` and the workflow file. Changes to packaging inputs such as `package.json`, `package-lock.json`, `.vscodeignore`, packaging scripts, or native-resource inclusion rules can change the produced VSIX without triggering this artifact/package verification workflow. Expand the path filters to all package inputs or add a separate always-required packaging job with equivalent archive assertions.
4. **High — mutable GitHub Action/toolchain references remain in the reviewed workflows.** The artifact workflow and the contract/Rust/TypeScript workflows still use version tags such as `actions/checkout@v4`, `actions/setup-node@v4`, `actions/setup-python@v5`, `actions/upload-artifact@v4`, `actions/download-artifact@v4`, and `dtolnay/rust-toolchain@stable`. Pin every third-party action to a verified full commit SHA, pin the Rust toolchain to an explicit supported version, and automate reviewed updates. The separate immutable-action branches do not remediate these files until their changes are integrated and verified at the accepted head.
5. **High — approval is not connected to the v2 authority operation path.** The SQLite approval store and action/snapshot binding are explicitly prototypes; the v2 handler currently evaluates proposals and captures files but does not issue/consume approval challenges or bind a verified human-authenticator assertion to an operation. The capture response returns only an acknowledgement/byte length and drops the captured bytes inside Rust. Treat neither a policy decision nor a challenge record as permission to write or execute. Keep privileged operations disabled until a complete Rust-owned, authenticated, freshness-checked end-to-end path exists.

### Platform filesystem adapter review — partial

- **Linux:** the reviewed capture path uses a retained root descriptor, `openat2` with `BENEATH | NO_SYMLINKS | NO_MAGICLINKS | NO_XDEV`, regular-file checks, a one-link hard-link policy, bounded reads, exact captured-length checks, and before/after metadata comparison. The tests cover symlinks, traversal, root replacement, hard links, FIFOs, size limits and mount crossings. Metadata comparison remains best-effort, not an atomic content snapshot; the code and design documents correctly require later target reacquisition/freshness checks.
- **macOS:** the reviewed path opens components descriptor-relatively with `O_NOFOLLOW`, compares no-firmlink descriptor/entry paths, checks device/filesystem identity, rejects hard links, bounds reads and compares metadata before/after. The adapter admits APFS only. The bulk-attribute parser has malformed-record/overlap/entry-error tests. This remains narrow APFS evidence, not a general macOS filesystem guarantee.
- **Windows:** the adapter is explicitly x86_64-only, uses a volume-GUID root, handle-relative `NtCreateFile` traversal with `OBJ_DONT_REPARSE`, post-open reparse checks, handle-derived `FILE_ID_INFO`, NTFS-only admission and restrictive sharing modes. The existing API review records an unresolved documentation/contract discrepancy: Microsoft's general `OBJECT_ATTRIBUTES` documentation defines `OBJ_DONT_REPARSE`, while the user-mode `NtCreateFile` documentation does not clearly establish that exact combination as a stable contract. Keep this gate open pending authoritative clarification and independent Windows FFI/SDK review.
- No new platform-adapter escape was established by this partial source review. That is not a security certification. Existing support-matrix observations are specific to the listed hosted runner builds/filesystems; do not generalize them to untested OS versions, architectures, filesystems, mounts or filter drivers.

### Disposition and next work

- This continuation adds actionable findings but does **not** complete the branch review. Keep `build/authority-native-artifact-matrix` pending in the exact-head coding-review backlog; do not change its register status to reviewed.
- Required remediation/evidence: committed Rust lockfile and locked Cargo jobs; duplicate-key rejection tests; complete package-trigger coverage; immutable action/toolchain pins; documented non-production approval boundary; independent Windows native API/FFI review; then a complete review of the remaining adapter code, tests, TypeScript bridge, package contents, docs and all other unique changed files.
- Next code-review section on this branch: finish the remaining Linux/macOS/Windows adapter and adversarial-test diffs, then review the TypeScript parent bridge and packaged-resource resolver. Only after this branch is complete should the next independent pending branch be advanced.
- Refreshed live branch census: 179 names across two pages, 179 unique. The existing coding-review backlog contains 179 unique branch rows; there are no missing live names, stale rows or duplicate rows.
- Current exact-head status remains **45 product branches reviewed; 133 product branches pending; 1 tracker branch** (179 total). **All branches reviewed: NO.** Branch-name reconciliation is not code review; each pending branch still requires exact-head verification and inspection.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Confirmed the exact live head of `build/authority-native-artifact-matrix` and reviewed the dependency/lockfile, protocol parsing, workflow trigger/pinning, approval prototype and platform-adapter sections described above.
- Added findings for missing Cargo.lock/locked builds, duplicate JSON keys, incomplete artifact workflow path filters, mutable action/toolchain references, and the unintegrated approval path; recorded platform-specific support limits and the unresolved Windows FFI contract.
- Kept the branch pending; exact-head branch counts unchanged at 45 reviewed and 133 pending. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (build/authority-native-artifact-matrix: TypeScript parent bridge)

### Scope and exact-head status

- Continued the same exact-head review at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`, already verified identical to the live branch.
- Reviewed `src/core/rustSidecarClient.ts` and `src/__tests__/rustSidecarClient.test.ts` (the two TypeScript files in this branch's unique diff). Also checked `src/extension.ts` and `src/core/locoAgent.ts` against `main`; both blobs are identical to main and are not integration changes in this branch.
- The client has useful fail-closed transport controls: fixed protocol v2, one in-flight request, request-ID correlation, bounded frames/stderr/restarts/request count, strict UTF-8/JSON parsing, timeouts, cancellation, child termination, exact outer response-key checks, portable path checks and bounded capture acknowledgements. Tests cover normal flow, wrong response IDs, legacy downgrade, malformed capabilities, oversized frames, cancellation, timeouts, child exit, duplicate in-flight calls, and workspace handle/path/limit validation.

### Finding

1. **Medium/High — decision proposal identity is not checked against the request.** `RustSidecarClient.evaluate(proposal)` validates that the returned `decision.proposalId` is a bounded non-empty string, but it does not require it to equal the submitted `proposal.proposalId`. Transport request-ID correlation alone does not bind the policy result to the exact proposal payload. Require a valid submitted proposal ID and exact equality on the response; add a test where the sidecar returns a different proposal ID for the correctly correlated request and assert the client terminates/rejects. Consider also enforcing exact keys on the nested decision object, not only the outer envelope.
2. **Integration remains absent, not a new branch-only code change.** `src/extension.ts` and `src/core/locoAgent.ts` are byte-identical to `main`: activation does not construct/dispose `RustSidecarClient`, and the normal task path still reads files through `vscode.workspace.fs` and executes the restricted Git subprocess directly. The sidecar client is therefore an isolated transport prototype on this branch, not an active enforcement boundary. Do not describe this branch as production-integrated; retain the existing production-integration blocker and require activation lifecycle, workspace registration/revocation, Rust-owned content consumption, and bypass-removal tests in a later integration change.
3. **Medium — no packaged executable resolver is supplied.** The client deliberately requires an injected `resolveExecutable` callback and correctly documents that it must resolve only an extension-packaged binary. This branch does not provide the production resolver or prove that it selects the correct target artifact, verifies packaged-file integrity/permissions, or fails closed when the artifact is missing. Keep native packaging/launch integration as a separate release gate.

### Disposition and next work

- No source change was made to the product branch; this is a review-only continuation. Keep `build/authority-native-artifact-matrix` pending because the branch's 80-file/494-commit unique stack is not fully reviewed and findings remain unresolved.
- Next review work on this branch: finish the uninspected adapter/test/documentation diffs and verify artifact/package contents against the platform matrix. Then independently review the remaining branch diff before changing its status.
- Exact-head register remains **45 product branches reviewed; 133 product branches pending; 1 tracker branch** (179 total). **All branches reviewed: NO.** Live branch names and backlog rows remain reconciled at 179/179; exact-head SHA review is still required for every pending branch.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed the TypeScript v2 sidecar client and its adversarial tests; recorded missing proposal-ID binding and missing packaged-executable resolver/integration evidence.
- Confirmed extension activation and the normal agent task path are unchanged from `main`, so the sidecar is not yet the production enforcement path.
- Kept the large authority-artifact branch pending; repository-wide counts remain unchanged. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (build/authority-native-artifact-matrix: platform adapters and workspace capture stack)

### Exact-head and diff-scope correction

- Re-confirmed the live branch is exactly `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8` (compare against recorded SHA: identical, 0 ahead / 0 behind).
- A fresh compare against `main` reports **494 commits ahead, 48 behind, and 83 changed files**. This supersedes the earlier 80-file count recorded in the prior continuation; use 83 as the current compare result. The branch remains a large stacked diff and this review is not a complete audit of all 83 files/494 commits.
- The exact-head pull-request workflow lookup returned the Authority Native Artifact Builds workflow as completed/successful (run #2). The lookup did not return an exact-head Rust Core Tests matrix result; do not infer that the complete native test matrix passed on this SHA from the packaging workflow alone.

### Platform adapter and adversarial-test review

- **Linux adapter:** reviewed root descriptor acquisition, descendant `openat2` flags (`BENEATH | NO_SYMLINKS | NO_MAGICLINKS | NO_XDEV`), regular-file and hard-link checks, bounded reads, exact byte-count checks, before/after metadata checks, and in-module adversarial tests for symlinks, root/path replacement, hard links, FIFOs, traversal, limits and mount crossings. The source-level controls are coherent for the stated Linux 5.6+ design; metadata checks remain explicitly best-effort rather than an atomic snapshot.
- **macOS adapter:** reviewed component-wise descriptor-relative `openat` with `O_NOFOLLOW`, APFS-only root admission, device/filesystem identity checks, descriptor/no-firmlink path comparisons, `getattrlistbulk` entry-record parsing and bounds, and malformed/overlap/entry-error/firmlink/mount tests. The parser checks record sizes, requested attribute presence, offsets, non-overlap, NUL termination and absolute no-firmlink paths. The directory scan has a 16,384-entry bound and fails closed if the requested entry is not found within the bounded scan. This is narrow APFS evidence, not general macOS filesystem support.
- **Windows adapter:** reviewed x86_64 compile gate and ABI layout assertions, canonical volume-GUID/NTFS admission, handle-relative `NtCreateFile` traversal, `OBJ_DONT_REPARSE`, post-open reparse checks, handle-derived `FILE_ID_INFO`, restrictive sharing modes, one-link policy, bounded reads and before/after metadata equality. Tests include real junction and secondary NTFS volume fixtures, plus raw status probes. The unresolved function-specific documentation/contract concern around `OBJ_DONT_REPARSE` remains open; keep independent SDK/FFI review mandatory.
- No additional adapter escape was established in this source-level pass. This is not a security certification. Windows remains x64/NTFS only; macOS remains APFS only; Linux remains dependent on the required `openat2` semantics. Do not generalize runner evidence beyond the recorded OS/build/architecture/filesystem combinations.

### Workspace lifecycle, snapshot and patch-validation review

1. **High — pathname-based workspace reader remains TOCTOU-prone, but is explicitly prototype-only.** `workspace_fs.rs` calls `validate_workspace_path`, then `metadata`, then opens by pathname. The validation and open are separate operations, so a concurrent rename/symlink replacement can change the object between checks. Its module documentation explicitly disclaims race safety and the source is not wired into the authority v2 capture path. Keep it out of any privileged execution path; remove it or replace it with the retained-handle adapter before integration.
2. **Medium — patch hunk range parser does not validate numeric start coordinates.** `patch_validation.rs::range_count` strips the leading sign and parses only the optional count after the comma; it ignores the start coordinate. Malformed headers such as non-numeric start positions can therefore pass this validator when the line counts match. Parse the full unified-diff range grammar (including numeric start/count and legal zero-count forms) or use a vetted parser, and add malformed-start tests. This remains an envelope validator only, not an apply/write API.
3. **Medium — patch target path validation is weaker than the shared portable path contract.** `validate_patch_proposal` rejects empty/absolute/traversal/backslash/colon forms but does not call `is_safe_portable_relative_path`; Windows reserved device names, trailing dot/space and forbidden characters can pass this local target check. Reuse the shared portable-path validator and add cross-platform invalid-name tests before this validator is used by a future executor.
4. **Integration boundary confirmed:** `workspace_factory` delegates to the platform adapters and rejects unsupported platforms; `workspace_registry` owns adapters under random 256-bit process-local handles, caps registrations at 16, and supports explicit revocation. The code and comments correctly state that handles are lookup identifiers, not authentication or approval. `workspace_snapshot`/canonical snapshot digest bind path, workspace, length, digest and identity, but validation/digest calculation alone does not reacquire the target or prove freshness.
5. **Approval/operation gap remains:** no reviewed path consumes a verified human approval and then reopens/revalidates the target immediately before a write/command. `workspace_fs` remains an explicitly unsafe prototype; the v2 handler still discards captured bytes after acknowledgement. No write/command execution capability should be enabled on this basis.

### Disposition and next work

- Keep `build/authority-native-artifact-matrix` **pending** in the coding-review register. This continuation reviewed the adapter and workspace-stack files listed above, but does not cover all 83 changed files. Earlier findings (Cargo lock, duplicate JSON keys, incomplete workflow path filters, mutable action/toolchain refs, missing proposal-ID binding, no production resolver/integration, and Windows API contract) remain open.
- Next review section: inspect the remaining contract/schema and cross-language canonical digest test files, then the remaining documentation and C probe sources; reconcile every one of the 83 compare-file entries before any status promotion.
- Live branch census refreshed: 179 branch names (100 + 79), 179 unique. Existing coding-review backlog: 179 rows, 179 unique; no missing live names, stale names or duplicate rows.
- Current exact-head register remains **45 product branches reviewed; 133 product branches pending; 1 tracker branch** (179 total). **All branches reviewed: NO.** The 179-name inventory is reconciled, but 133 product branches remain pending exact-head code review.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed the Linux/macOS/Windows adapter and in-module adversarial tests, workspace factory/registry/snapshot contracts, shared portable-path validator and patch validator.
- Added findings for malformed unified-diff range coordinates and patch target path-validation drift; reaffirmed the path-based workspace reader is TOCTOU-prone and must remain disconnected from privileged operations.
- Corrected the current branch compare scope to 83 changed files (494 ahead/48 behind); exact branch head unchanged. Confirmed one exact-head artifact-build workflow succeeded, but no full exact-head native test matrix was returned by the workflow lookup.
- Kept the branch pending. Branch inventory remains 179; 45 product branches reviewed and 133 pending. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (build/authority-native-artifact-matrix: contract schemas and cross-language digest)

### Reviewed files

- `contracts/action-proposal.schema.json`, `contracts/security-decision.schema.json`, `contracts/audit-event.schema.json`, and `contracts/sidecar-stdio.schema.json`.
- Python JSON Schema tests for proposal, decision, audit-event and stdio contracts.
- TypeScript, Python and Rust canonical action-digest implementations and the TypeScript/Python/Rust shared-vector tests.
- `contracts/action-digest-v1.md`, `contracts/README.md`, the contract-validation workflow, and the v1 sidecar protocol documentation.

### Findings

1. **High — the machine-readable stdio schema is still protocol v1 only.** `contracts/sidecar-stdio.schema.json` constrains `protocolVersion` to `1.0` and describes only hello/evaluate/shutdown messages. The branch's actual TypeScript client and Rust v2 handler use protocol `2.0` and add registerWorkspace, captureWorkspaceFile, revokeWorkspace and their response shapes. No v2 schema or equivalent schema-validation suite is present in the 83-file diff. Add a separate v2 schema (or a carefully versioned schema supporting both) and validate every v2 request/response, including strict nested fields, against it in CI.
2. **High — TypeScript canonical u64 encoder does not enforce the v1 integer domain.** `contracts/examples/canonicalActionDigest.ts::u64` converts a JavaScript number with `BigInt(value)` and writes it with `setBigUint64` without checking safe-integer, non-negative or u64 upper-bound constraints. Negative and out-of-range values can wrap modulo 2^64; unsafe JS numbers may already have lost precision. Python explicitly rejects out-of-range optional u64 values and Rust's typed `u64` cannot represent negatives. Validate number inputs with `Number.isSafeInteger`, validate bigint inputs in `[0, 2^64-1]`, and add cross-language negative/fractional/unsafe/overflow tests.
3. **Medium — cross-language conformance tests do not meet their own published boundary requirements.** The digest spec requires each language to test Unicode UTF-8 byte lengths, absent versus present-empty optionals, empty versus one-empty argument, argument boundary/order changes, and field/variant changes. Rust covers some boundaries, but the TypeScript and Python suites currently assert only the three base vectors. Add the missing boundary vectors to every implementation so encoding drift is caught symmetrically.
4. **Medium — audit detail values and keys remain unbounded.** The audit schema caps `details` at 32 properties and restricts values to scalars, but does not bound property-name length or string-value length, nor constrain numeric magnitude. Add key/value length and number bounds, then test them. Keep details metadata-only and never put prompt/source content or secrets there.
5. **Previously recorded contract findings remain open:** `security-decision.schema.json` allows `allow` without a bounded `expiresAt`; the proposal path pattern does not reject every rooted-backslash/UNC form; and the decision/challenge semantics need decision-dependent requirements and runtime binding/freshness checks. The current schema tests validate only the example, unknown fields and challenge digest format, not these decision-dependent invariants.
6. **Protocol parser finding remains open:** v2 handlers parse JSON into `serde_json::Value` before typed DTO deserialization, so duplicate object keys can be collapsed before strict DTO validation. Reject duplicates at the raw frame parser boundary and test nested duplicate keys.

### CI and disposition

- Contract Validation workflow uses Node 24 with `--experimental-strip-types` for the TypeScript vector test, Python `jsonschema`/pytest, and Rust tests. The workflow references mutable action/toolchain tags and runs Cargo without `--locked`; those earlier supply-chain findings remain open.
- The schema and digest helpers are contract/prototype assets, not an approval signature or authorization primitive. No runtime integration or verified approval path is established by these vectors.
- Keep `build/authority-native-artifact-matrix` **pending**. This section adds coverage of the contract/schema/digest files, but remaining documentation and C probe files plus reconciliation of every changed file are still outstanding.
- Next review section: audit the four native C probe sources and remaining design/support documents, then reconcile the full 83-file compare list and record exactly which files have been reviewed.
- Current exact-head scope remains 494 commits ahead, 48 behind, 83 changed files; live branch head remains `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- Branch census remains 179 live unique names and 179 unique backlog rows, with no missing/stale/duplicate entries. Exact-head register remains **45 product branches reviewed; 133 product branches pending; 1 tracker branch** (179 total). **All branches reviewed: NO.**
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed contract JSON schemas/tests and TypeScript/Python/Rust canonical digest implementations and vectors.
- Added findings for missing v2 stdio schema, TypeScript u64 wrap/precision behavior, incomplete symmetric conformance tests, unbounded audit detail values, and outstanding decision/path/duplicate-key contract gaps.
- Kept the authority-artifact branch pending; repository-wide branch counts unchanged. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (build/authority-native-artifact-matrix: native C probes and design/support documentation)

### Exact-head and scope

- Reviewed the four native C probe sources at branch head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`: `scripts/macos-apfs-volume-identity-probe.c`, `scripts/macos-firmlink-record-probe.c`, `scripts/macos-openat-resolve-beneath-firmlink-probe.c`, and `scripts/windows-ffi-abi-probe.c`.
- Reviewed the remaining architecture, roadmap, protocol, project-status, and security design/support documents in the 83-file compare set, including the macOS firmlink/XNU evidence and support matrix, native filesystem API/CI/support matrices, Windows FFI and root-acquisition gates, v2 production-integration gap, approval/trust/snapshot-binding designs, Linux acquisition plan, local-storage/IPC boundary, polyglot threat model, and workspace-adapter research.
- The branch remains at the same exact head; current compare remains 494 commits ahead, 48 behind, 83 changed files. This continuation covers the probe sources and documentation subset only; it does not complete the full 83-file reconciliation.

### Findings

1. **Medium — macOS `O_RESOLVE_BENEATH` diagnostic probe does not assert the observed outcomes.** In `scripts/macos-openat-resolve-beneath-firmlink-probe.c`, `probe_openat_beneath` returns success when `openat` fails, without distinguishing ordinary control directories (`/System`, `/usr`) from expected firmlink mappings. It also prints the descriptor no-firmlink path but does not compare it with an expected path. Consequently, the probe can exit successfully if ordinary controls unexpectedly stop opening or if mapped-entry behavior changes; CI output is observational rather than a regression assertion for those cases. Make expected outcomes explicit per case and compare opened descriptor paths with expected controls/mappings; add negative/positive regression tests.
2. **Low — macOS firmlink probe's descriptor flags diagnostic reads a field without checking it was returned.** In `scripts/macos-firmlink-record-probe.c::print_path_api_flags`, the `fgetattrlist` success branch checks buffer length but does not require `returned.commonattr & ATTR_CMN_FLAGS` before copying/printing the flags word. If the requested attribute is omitted, the diagnostic can interpret absent/other bytes as flags. Check the returned-attribute bit before reading and report `NOT_RETURNED`/fail the probe. This is a diagnostic-probe correctness issue, not evidence of a production adapter bypass.
3. **Windows ABI probe scope is correctly limited:** `scripts/windows-ffi-abi-probe.c` checks x64 SDK structure sizes/alignments/offsets, `OBJ_DONT_REPARSE` definition/valid-mask inclusion, `FileIdInfo`, and the `NtCreateFile` function-pointer shape. These compile-time checks do not establish the runtime semantics or resolve the user-mode function documentation mismatch; keep the independent SDK/FFI gate open as already recorded.
4. **Documentation drift — Linux acquisition plan is stale against the implemented adapter.** `docs/security/LINUX_SNAPSHOT_ACQUISITION_PLAN.md` both describes descendant `RESOLVE_NO_XDEV` as required and later says `NO_XDEV` is not mandatory until tradeoffs are assessed; it also labels itself as having no implementation. The current adapter and later native CI records implement/test the strict descendant no-cross-mount policy. Mark the plan superseded or reconcile its status and remove contradictory policy statements.
5. **Documentation drift — project status snapshot is historical.** `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md` is explicitly dated 2026-11-23 and directs readers to recheck GitHub; its PR counts and several “still outstanding” platform tasks predate later implementation/evidence. Keep it clearly archival or refresh the snapshot and link to the canonical tracker so readers do not mistake it for current status.
6. **Protocol/architecture naming mismatch remains open:** `docs/architecture/POLYGLOT_ARCHITECTURE.md` describes JSON-RPC over stdio, while the implemented v1/v2 protocol is custom versioned NDJSON. Reconcile the architecture description with the actual wire contract or formally adopt JSON-RPC in a separately reviewed migration. This repeats the previously recorded documentation mismatch; it is not a newly discovered implementation change.

### Documentation conclusions and security boundary

- The macOS evidence documents a narrow, tested System/Data APFS boundary and correctly treats descriptor-derived `f_fsid` as the post-open boundary check; `SF_FIRMLINK`, `SF_NOUNLINK`, `sunlnk`, `O_RESOLVE_BENEATH`, and `st_dev` alone are not authorization signals. The support matrices explicitly limit claims to recorded OS/build/architecture/filesystem combinations and retain unverified configurations.
- The Windows FFI documents x64-only ABI evidence and the remaining `OBJ_DONT_REPARSE` contract caveat; SDK compile probes and Server 2022/2025 NTFS runtime observations do not create a universal API guarantee.
- The v2 protocol, approval, local-storage/IPC, and integration documents consistently state that registration/capture acknowledgements, digests, SQLite state, policy `allow`, and UI clicks are not authenticated approval or execution authority. Production extension integration, packaged executable resolution, Rust-owned task-content consumption, authenticator selection, controlled writes, and independent security review remain gates.
- The pathname-based workspace reader remains prototype-only; snapshot metadata/digests do not create atomic content snapshots or replace immediate pre-operation reacquisition.

### Disposition and next work

- Keep `build/authority-native-artifact-matrix` **pending**. The four C probe sources and remaining documentation/support subset have been reviewed, but the full 83-file compare set and 494-commit ancestry have not been reconciled file-by-file. Existing dependency, duplicate-key, schema, digest, adapter, workspace TOCTOU, patch validation, TypeScript integration, and Windows API findings remain open.
- Next work on this branch: reconcile the remaining non-document source/workflow/package files against the exact 83-file compare list, including all authority protocol/session/approval modules, binaries, CI workflows, package metadata, and sidecar client/tests. Confirm exact-head workflow evidence independently; do not infer full platform test success from the artifact-build workflow.
- Refreshed branch inventory: 179 live branch names across two pages (100 + 79), 179 unique. The coding-review backlog remains 179 unique rows, with no missing live names, stale names, or duplicate rows. Exact-head register remains **45 product branches reviewed; 133 product branches pending; 1 tracker branch** (179 total). **All branches reviewed: NO.** Inventory reconciliation is not code review of all exact branch heads.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed all four native C probe sources and the remaining design/support documentation in the active branch's compare scope.
- Added a medium probe-assertion finding, a low returned-attribute parsing finding, and documentation-drift findings for the Linux acquisition plan and historical project-status snapshot; reaffirmed the JSON-RPC/NDJSON mismatch.
- Kept the active branch pending and the repository-wide coding-review status at 45 reviewed / 133 pending. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (build/authority-native-artifact-matrix: Rust authority/session/approval and CI/package integration)

### Exact-head and files reviewed

- Reviewed at exact branch head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`: `core/loco-core/src/authority_protocol_v2.rs`, `authority_protocol_v2_session.rs`, `approval_binding.rs`, `approval_clock.rs`, `approval_store.rs`, `bin/loco-authority.rs`, `bin/loco_authority/authority_v2.rs`, `audit_event.rs`, `security_decision_contract.rs`, `snapshot_payload.rs`, `canonical_snapshot_digest.rs`, `workspace_factory.rs`, `workspace_registry.rs`, `lib.rs`, and `core/loco-core/Cargo.toml`.
- Reviewed `.github/workflows/authority-native-artifact-builds.yml`, `contract-validation.yml`, `rust-core-tests.yml`, `typescript-ci.yml`, and root `package.json`.
- Exact-head comparison remains identical to the recorded SHA. Against `main`: 494 commits ahead, 48 behind, 83 changed files.

### Findings and implementation assessment

1. **High — v2 protocol still loses duplicate-key evidence before typed DTO validation.** Both the v1/v2 binary handlers first parse each original frame into `serde_json::Value`, then deserialize that value into strict DTOs. Serde's map representation has already collapsed duplicate object keys at that point. `deny_unknown_fields` does not detect duplicate keys after this conversion. Reject duplicate keys while parsing the original frame bytes (including nested proposal/action objects), before constructing a generic value; retain raw-frame regression cases for repeated `protocolVersion`, `requestId`, `messageType`, and nested action fields. This confirms the previously recorded high-severity protocol finding in the actual v2 handler.
2. **High — v2 handler does not connect capture to approval or task-content consumption.** `authority_v2.rs` calls `capture_by_wire_handle`, reads only `byte_length`, then explicitly drops `CapturedWorkspaceSnapshot`; it returns only `captured: true` and the length. The handler does not call `ApprovalStore`, `approval_binding`, or any authenticated approval verifier, and exposes no challenge issue/consume operation. Therefore captured bytes cannot flow to the task/model consumer or to a Rust-owned approval/enforcement path. Keep this API as a capture smoke-test/prototype only; design an authenticated Rust-owned operation that retains and binds the exact bytes, reacquires/revalidates the target before enforcement, and does not return privileged authority to TypeScript/Python.
3. **High — approval implementation is a disconnected prototype, not a v2 authority gate.** The inspected approval modules implement action/snapshot digest binding, random challenge IDs, bounded TTL, process-local monotonic deadlines, SQLite single-use consumption, and immediate transaction serialization. However, no v2 handler or binary entry point invokes them. Their own module docs also state they are not authenticated human approval; local DB ACL/tamper protection, authenticator evidence, and target freshness at the actual write/command boundary remain unresolved. Do not infer that successful approval-store unit tests authorize writes or commands.
4. **Medium — native artifact workflow does not trigger on package-manifest/lockfile changes.** `authority-native-artifact-builds.yml` path filters include only `core/loco-core/**` and the workflow itself, but its package job consumes root `package.json`/lockfile, runs `npm ci`, compiles, and packages the VSIX. A change to package metadata or packaging scripts alone can therefore bypass the workflow that verifies native executable inclusion in the VSIX. Add relevant package/lockfile, TypeScript build configuration, ignore/packaging scripts and resource rules to both pull-request and main-push filters.
5. **Medium — Rust workflow main-push filter omits Windows C probe path.** `rust-core-tests.yml` includes `scripts/windows-*.c` for `pull_request` but omits it from `push`; a Windows ABI probe-only change merged to `main` will not trigger the post-merge native test workflow by path filter. Make PR and push path sets consistent.
6. **High — mutable workflow dependencies remain.** The four inspected workflows still reference action/toolchain tags such as `actions/checkout@v4`, `actions/setup-node@v4`, `actions/setup-python@v5`, `actions/upload-artifact@v4`, `actions/download-artifact@v4`, and `dtolnay/rust-toolchain@stable`. Pin verified immutable full commit SHAs and an explicit Rust toolchain version; preserve update automation and provenance review. This confirms the previously recorded supply-chain finding.
7. **High — Cargo dependency resolution remains uncommitted/unlocked.** `core/loco-core/Cargo.toml` specifies semver dependency ranges and the branch contains no committed Cargo.lock; workflows run Cargo without `--locked`/a lockfile-presence assertion. Commit the appropriate lockfile, enforce locked resolution in CI, and fail if dependency resolution mutates it. This confirms the previously recorded reproducibility finding.

### Positive controls and limits

- V2 DTOs deny unknown fields, bound request IDs/root/display-name/handle/path/byte-limit fields, require a canonical 64-character lowercase hex wire handle, and delegate selected-root opening to the platform factory. The session state enforces one hello, process-lifetime request-ID uniqueness, a 4,096-request budget, and terminal shutdown.
- The approval store uses cryptographically random 256-bit challenge IDs, Rust-owned wall/monotonic time, bounded TTL, fresh-snapshot age checks, process-epoch invalidation, SQLite immediate transactions, persistent and in-memory capacity bounds, and a two-connection single-consumer race test. These are prototype controls only and do not close the authentication/integration gap.
- The workflow run lookup for this exact SHA returned only **Authority Native Artifact Builds run #2, completed/successful**. It did not return an exact-head Rust Core Tests or Contract Validation run; therefore no full Rust/platform/contract matrix pass is claimed for this SHA.
- Root `package.json` confirms the package command uses VSCE and the current extension manifest; no packaged-executable resolver or production activation integration is established by this branch review. The earlier finding that the sidecar client remains unwired into the extension task path stands.

### Disposition and next task

- Keep `build/authority-native-artifact-matrix` **pending**. This review covers the Rust protocol/session/approval and entry-point files plus CI/package integration, but does not complete the full 83-file reconciliation. Existing adapter, workspace TOCTOU, patch parser/path, schema/digest, TypeScript bridge, C-probe and documentation findings remain open.
- Next review: reconcile the remaining core source files and all 83 changed paths into an explicit file-by-file checklist; inspect `path_validation.rs`, `portable_path.rs`, `workspace_snapshot.rs`, `patch_validation.rs`, and platform adapter code/tests for any unreviewed hunks; then validate branch ancestry and exact-head CI evidence. Do not mark reviewed until all unique changes and findings are dispositioned.
- Live branch census: 179 names across two pages (100 + 79), all unique. Existing coding-review backlog remains the 179-branch inventory; 45 product branches reviewed, 133 pending, plus the tracker branch. **All branches reviewed: NO.** All 133 pending product branches remain in the existing coding-review backlog for exact-head review; inventory reconciliation does not equal code review.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed v2 DTO/session handling, v1/v2 binary entry points, approval binding/clock/store, audit and snapshot contracts, workspace factory/registry, Cargo manifest, four workflows, and root package manifest.
- Confirmed the duplicate-key parsing gap and disconnected approval/capture path; added CI path-filter findings for package metadata and the Windows probe push path; reaffirmed mutable action/toolchain and missing-lockfile findings.
- Exact-head workflow evidence available in lookup: Authority Native Artifact Builds #2 success only; no Rust Core Tests or Contract Validation run surfaced for this SHA. Branch remains pending; repository-wide status remains 45 reviewed / 133 pending. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (portable paths, workspace snapshot contract, and patch validation)

### Exact-head verification and review scope

- Reconfirmed active branch head: `build/authority-native-artifact-matrix` at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8` (commit: https://github.com/Veeresh-11/Loco-Agent/commit/c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8).
- Reconfirmed comparison against `main`: 494 commits ahead, 48 behind, 83 changed files. The branch remains a large, divergent stack; this four-file segment does not complete the 83-file reconciliation.
- Reviewed at the exact head: `core/loco-core/src/path_validation.rs`, `portable_path.rs`, `workspace_snapshot.rs`, and `patch_validation.rs`, including their in-file unit tests.
- Reconciled the live branch census again: 179 branch names over two pages (100 + 79), 179 unique. This confirms inventory only, not exact-head review of all branches.

### Findings and disposition

1. **High — workspace path validation is not race-resistant and must not authorize file operations.** `path_validation.rs` itself documents that it is a validation helper, not a secure read/write operation. It uses path-based `exists()` and `canonicalize()` while resolving existing prefixes and missing suffixes; a later pathname-based open can race with namespace changes. Keep it out of any privileged operation path. Use the retained-handle platform adapters and revalidate object identity/freshness at the actual operation boundary. This is consistent with the existing TOCTOU finding for `workspace_fs.rs`, not evidence that the helper is safe because its symlink tests pass.
2. **Medium — patch hunk range parser ignores start coordinates.** `patch_validation.rs::range_count` strips the leading sign and, for comma ranges, parses only the count after the comma. It does not validate the start coordinate as an integer or validate the complete unified-diff range grammar. Malformed values such as a non-numeric start with a valid count can pass this part of validation. Parse the complete hunk range grammar or use a vetted parser; add malformed start, sign, overflow, zero-count, and boundary tests.
3. **Medium — patch target validation does not reuse the shared portable-path contract.** The patch validator rejects empty, slash-rooted, backslash, colon, empty-component, dot and parent components, but does not call `is_safe_portable_relative_path`. Consequently Windows-reserved device names, trailing dot/space and forbidden Windows filename characters can pass this validation layer even though `portable_path.rs` rejects them. Reuse the shared validator and add cross-platform regression cases.
4. **Low/Medium — snapshot metadata strings are not locally bounded.** `WorkspaceSnapshot::validate_contract` checks nonempty workspace ID and file identity, path validity, regular-file kind and a 64-character lowercase SHA-256 digest, but imposes no maximum lengths on `workspace_id` or opaque `file_identity`. Ensure the wire/schema boundary bounds these fields before allocation/storage, and align Rust validation with those limits. This is a resource-boundary hardening item; the contract correctly states it does not prove secure acquisition or snapshot freshness.

### Positive controls and limitations

- `portable_path.rs` rejects absolute/ambiguous separators, traversal and dot components, control/forbidden characters, trailing dot/space, and common Windows reserved device names (including superscript COM/LPT forms). It correctly documents that this is lexical validation only, not filesystem containment or race resistance.
- `workspace_snapshot.rs` requires contract version 1, a portable relative path, regular-file kind, a lowercase 64-hex content digest and a nonempty adapter identity; `same_binding` compares workspace, path, kind, byte length, digest and present identity. These checks are binding metadata only and do not reacquire the target.
- `path_validation.rs` has positive and negative lexical/symlink tests, but these do not close the later-open race. No code changes were made to the product branch during this review segment.

### Disposition and next task

- Keep `build/authority-native-artifact-matrix` **pending**. The four reviewed files are now reconciled; the complete 83-file diff, remaining adapter/test hunks and branch ancestry are not yet fully reconciled. Existing high-severity protocol, approval integration, supply-chain, TOCTOU and other contract findings remain open.
- Next review segment: inspect the remaining Linux/macOS/Windows adapter implementation and test hunks against the compare file list, then reconcile the TypeScript bridge, contract/schema/digest, C probes and documentation file-by-file. Do not mark this branch reviewed until all unique changes are inspected and findings are dispositioned.
- Repository-wide coding-review status remains **45 product branches reviewed / 133 pending / 1 tracker branch**. **All branches reviewed: NO.** All 133 pending product branches remain in the existing coding-review backlog. The 179-name census is not evidence of 179 code reviews.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed portable path validation, workspace path validation, workspace snapshot metadata contract and patch validation at the active branch's exact head, including their tests.
- Added findings for pathname TOCTOU limits, incomplete unified-diff range parsing, missing shared portable-path validation in patch targets, and unbounded snapshot metadata identifiers.
- Reconfirmed exact branch SHA and 494-ahead/48-behind/83-file comparison; branch remains pending. Reconciled 179 live branch names (179 unique); all-branches-reviewed remains NO, with 45 product branches reviewed and 133 pending. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (native Linux, macOS and Windows snapshot adapters)

### Exact-head verification and review scope

- Reviewed the active branch `build/authority-native-artifact-matrix` at exact head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`. Comparison with `main` remains 494 commits ahead, 48 behind, and 83 changed files.
- Inspected the native acquisition paths and in-file adversarial tests in `core/loco-core/src/linux_snapshot_adapter.rs`, `macos_snapshot_adapter.rs`, and `windows_root_handle.rs`. The review covered retained-root acquisition, component-relative opens, object/type/volume checks, bounded reads, metadata rechecks, symlink/reparse/hard-link rejection, race fixtures, and mount-boundary fixtures.
- The full 83-file diff is not complete; this is a source review segment, not independent platform security certification. Runtime behavior still depends on the exact supported OS/kernel/filesystem/SDK and CI runner evidence.

### Findings and disposition

1. **High — Windows `OBJ_DONT_REPARSE` API contract remains an unresolved security dependency.** The adapter uses the manually declared x64 `NtCreateFile` ABI and `OBJ_DONT_REPARSE` for handle-relative directory and file opens. Runtime tests demonstrate ordinary opens succeed and junction traversal fails on the exercised Windows runner, but the tests assert only a negative status for flagged junctions, not the documented/expected `STATUS_REPARSE_POINT_ENCOUNTERED` result. The source maps that exact status to `ReparsePointRejected` and maps other failures generically. Obtain authoritative SDK/WDK contract confirmation and independent FFI review; preserve exact raw NTSTATUS and OS-build evidence. Do not treat the current probe as complete API-contract proof.
2. **Medium — Windows FILE_ID_INFO all-zero identifier policy is not enforced in this branch.** `query_file_identity` accepts the returned 128-bit `file_id` without rejecting or explicitly classifying an all-zero value. Since this ID is incorporated into snapshot identity/binding, define the unsupported/sentinel policy explicitly and fail closed if zero denotes unavailable identity; add a regression test for the all-zero response. This remains an acceptance gate until reconciled with the Windows identity contract.
3. **Medium — macOS firmlink preflight is a bounded directory scan with an explicit availability ceiling.** `bulk_entry_path_no_firmlink` scans at most 16,384 entries and fails closed if the requested component is not found within that bound. This is safe-fail behavior, but it makes larger directories unsupported for capture and can cause availability failures. Keep the bound explicit in the support matrix and test the exact boundary (16,384/16,385) on supported macOS versions; do not silently increase it without parser/memory review.

### Positive controls and limitations

- **Linux:** retained root descriptor; root path opened without symlink resolution; target opens use `openat2` with `BENEATH | NO_SYMLINKS | NO_MAGICLINKS | NO_XDEV`; regular-file and single-hard-link checks; nonblocking open; bounded complete-length read; before/after descriptor metadata comparison; adversarial intermediate-directory replacement, root replacement, FIFO, hard-link, symlink, bind-mount, distinct-filesystem and tmpfs fixtures. Metadata comparison is best effort, not an atomic filesystem snapshot. Real mount fixtures are marked ignored in unit code and rely on the dedicated privileged CI setup.
- **macOS:** APFS-only admission; component-by-component descriptor-relative `openat` with `O_NOFOLLOW`; retained-handle device and `f_fsid` checks; no-firmlink descriptor and directory-entry path checks; bounded bulk-record parser with returned-attribute, entry-error, offset/overlap, terminator and absolute-path validation; bounded reads and before/after metadata comparison; System/Data firmlink, nested firmlink, symlink and directory-swap tests. The adapter is intentionally not general macOS filesystem support. The descriptor path is an observation, not itself a capability or atomic ancestry proof; volume identity checks provide an additional boundary.
- **Windows:** x86_64-only compile gate; canonical local volume-GUID root; NTFS-only admission; full x64 structure layout assertions; handle-relative `NtCreateFile`; reparse checks after open; FILE_ID_INFO identity; restrictive sharing modes; bounded reads and before/after identity/metadata comparison; symlink/junction, final/intermediate mutation, rename/share-conflict and secondary-volume fixtures. Share restrictions can cause fail-closed denial of service when incompatible existing handles are open. Runtime and SDK contract limitations remain as recorded above.
- No product source was changed in this review segment. Existing findings for protocol integration, approval, portable patch validation, and pathname-only workspace helper remain open.

### Disposition and next task

- Keep `build/authority-native-artifact-matrix` **pending**. The three platform adapter implementation/test files have now been reviewed at the recorded head, but the branch's full 83-file reconciliation and all finding dispositions are not complete. In particular, the Windows native API contract and FILE_ID_INFO zero-identity policy remain open.
- Next review segment: reconcile the remaining TypeScript bridge and contract/schema/digest implementation/tests file-by-file, then finish the C probes and architecture/security documentation against the complete compare list. Verify exact-head CI and ancestry before changing branch status.
- Repository-wide live branch census remains 179 names (100 + 79), 179 unique. Coding-review status remains **45 product branches reviewed / 133 pending / 1 tracker branch**. **All branches reviewed: NO.** All 133 pending product branches remain in the existing coding-review backlog; the name census is not code-review evidence.
- No PRs merged/closed and no branches deleted.

### Change log — 2026-12-04

- Reviewed Linux, macOS and Windows native snapshot adapter acquisition paths and adversarial tests at active head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- Reaffirmed the Windows `OBJ_DONT_REPARSE` SDK/FFI gate; added the missing all-zero FILE_ID_INFO policy check and macOS bounded directory-scan availability limit to the review findings.
- Reconfirmed 494-ahead/48-behind/83-file active-branch scope and 179 unique live branches. Branch remains pending; 45 product branches reviewed, 133 pending; all branches reviewed NO. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (TypeScript sidecar client and action/contract schemas)

### Exact-head verification and review scope

- Reviewed active branch `build/authority-native-artifact-matrix` at exact head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`. Compare against `main`: 494 commits ahead, 48 behind, 83 changed files.
- Inspected `src/core/rustSidecarClient.ts`, `src/__tests__/rustSidecarClient.test.ts`, TypeScript/Node/Python/Rust canonical action-digest implementations and tests, Rust snapshot-binding digest, digest v1 specification, action-proposal/audit-event/security-decision/sidecar-stdio schemas and their Python validators, contract README, and root package scripts.
- This segment is a source review only. No repository test command was executed in this review environment; no CI result is inferred from source inspection.

### Findings and disposition

1. **Medium/High — TypeScript sidecar client does not bind returned decision proposal ID to the submitted proposal.** `RustSidecarClient.evaluate` checks that the returned `proposalId` is non-empty and bounded, but never compares it to the request's `proposal.proposalId`. The fake-child tests always return `p-1` for `p-1`, so a cross-proposal decision is not covered. Require exact equality and terminate/fail closed on mismatch; add a mismatch regression test.
2. **Medium — TypeScript sidecar response parser accepts duplicate JSON object keys.** `onStdout` uses `JSON.parse` before exact-key and envelope validation. Duplicate keys are collapsed by the parser, so the subsequent checks cannot detect ambiguity. Use a duplicate-key-rejecting parser at the raw frame boundary or define and enforce an unambiguous canonical frame parser; test duplicate envelope and nested decision fields. This is the client-side counterpart to the raw-frame duplicate-key issue already recorded for Rust.
3. **High — TypeScript canonical u64 encoder does not enforce the v1 unsigned integer domain.** `canonicalActionDigest.ts` converts with `BigInt(value)` and writes via `setBigUint64` without checking safe integer precision, non-negativity, or the u64 maximum. Negative and out-of-range values wrap; unsafe JS numbers may already have lost precision. Add explicit number/bigint validation and boundary tests. The Python helper also accepts `bool` as an integer because `bool` subclasses `int`; reject booleans for numeric fields to keep the helper's accepted domain aligned with the JSON contract.
4. **Medium — required digest conformance vectors remain incomplete in TypeScript and Python.** Both implementations test only the three normative baseline vectors. The specification additionally requires Unicode byte-length checks, absent versus present-empty optional strings, empty argument list versus one empty argument, one argument with spaces versus multiple arguments, field/variant changes, and argument-order changes. Rust covers Unicode byte length, absent versus present numeric option, and argument boundaries, but the full required matrix is not symmetric across languages. Add shared vectors and execute them in all three languages.
5. **Medium — audit-event schema's scalar detail map is not quantitatively bounded.** It caps the number of detail properties at 32 and restricts values to scalar types, but does not bound property-name length, string value length, or numeric magnitude. Add explicit limits and tests; align Rust validation with the schema.
6. **Medium — action-proposal path schema permits rooted backslash/UNC paths.** The `workspaceRelativePath` pattern rejects forward-slash roots and drive prefixes and blocks parent segments, but does not reject a leading backslash or UNC-style root. Add platform-neutral rooted-path cases to the schema tests and tighten the shared portable-path policy.
7. **Medium — security-decision schema allows `decision: allow` without bounded expiry.** `expiresAt` is optional for every decision, and no conditional requirement ties it to `allow`. Make allow decisions require a bounded expiry and test absent, expired/invalid, and present expiry cases.
8. **High — published sidecar stdio schema is protocol v1 while the TypeScript client and Rust authority implement protocol v2.** The schema's version constants are `1.0`, it omits workspace registration/capture/revocation request and response variants, and advertises only `proposal_evaluation`; the runtime client requires `2.0` and four capabilities. The README also says the contract is not wired into runtime. Publish a v2 schema (or clearly version the v1 artifact as legacy), validate actual v2 examples and test both request/response directions in CI.
9. **Medium — JSON Schema validation tests do not cover the known path and semantic edge cases.** Proposal tests cover unknown fields and version, but not rooted-backslash/UNC paths, reserved platform names, empty/dot components, or all traversal spellings. Security-decision tests check only example, unknown field, and digest format; they do not test allow-expiry semantics. Audit tests check scalar-only and max property count, but not key/value/numeric bounds. Expand tests with the schema fixes.

### Positive controls and limitations

- The TypeScript client enforces v2 handshake, request-ID correlation, one in-flight request, bounded request count/frame/stderr, strict UTF-8 decode, timeout/cancellation termination, restart budget, exact outer response keys, capability validation, workspace handle/path/size checks, and bounded capture acknowledgements. The code explicitly documents that an `allow` policy result is not an execution capability and capture returns an acknowledgement only.
- Action digest encoding uses a domain-separated prefix, variant tags, big-endian u64 lengths, UTF-8 byte lengths, explicit optional markers, and stable normative SHA-256 vectors in TypeScript, Python, and Rust. Rust snapshot binding is separately domain-separated and binds contract/workspace/path/type/length/content digest/file identity.
- Schemas deny unknown properties and bound many IDs, fields, frame values, patch size, argument counts, and messages. Those positive constraints do not address the missing semantic relationships and cross-version drift listed above.
- Root package scripts expose compile, Jest, lint, and package commands. Source review does not prove they pass on this branch; no test execution is claimed.

### Disposition and next task

- Keep `build/authority-native-artifact-matrix` **pending**. This segment reviewed the TypeScript bridge, action-digest implementations/tests, and contract/schema files, but the 83-file diff still needs complete file-by-file reconciliation and open findings need fixes or an explicit accepted disposition.
- Next review segment: finish the remaining Rust portable-path/workspace-snapshot/patch-validation and authority protocol/approval code/tests, then reconcile all C probes and architecture/security documentation against the compare file list. After source reconciliation, inspect exact-head CI runs and ancestry before considering promotion.
- Live branch census: 179 names (100 + 79), 179 unique. Coding-review status remains **45 product branches reviewed / 133 pending / 1 tracker branch**. **All branches reviewed: NO.** Keep all 133 pending product branches in the existing coding-review backlog; a branch-name census is not evidence of code review.
- No product source changes, PR merges/closures, or branch deletions were made in this segment.

### Change log — 2026-12-04

- Reviewed TypeScript sidecar client/tests, cross-language action digest implementations/tests, snapshot digest, contract schemas/validators, contract README, and root package scripts at active head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- Recorded proposal-ID response binding, duplicate-key parsing, u64 input-domain, conformance-vector, audit detail bounds, portable path, allow-expiry, and protocol schema v1/v2 drift findings.
- Reconfirmed 494-ahead/48-behind/83-file active branch scope and 179 unique live branches. Branch remains pending; 45 product branches reviewed, 133 pending; all branches reviewed NO. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (Rust path/snapshot/patch contracts and v2 authority integration)

### Exact-head verification and review scope

- Active branch `build/authority-native-artifact-matrix` remains at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; comparison with `main` remains 494 commits ahead, 48 behind, 83 changed files.
- Reviewed `portable_path.rs`, `path_validation.rs`, `workspace_snapshot.rs`, `patch_validation.rs`, `snapshot_payload.rs`, `authority_protocol_v2.rs`, `authority_protocol_v2_session.rs`, `bin/loco_authority/authority_v2.rs`, `approval_binding.rs`, `approval_clock.rs`, `security_decision_contract.rs`, `workspace_registry.rs`, and the v1/v2 sidecar integration tests.
- Review is source-based. No Rust test suite was run in this environment, and no CI success is inferred from the test source.

### Findings and disposition

1. **High — raw JSON duplicate-key ambiguity remains in the v2 authority handler.** The handler parses each raw frame into `serde_json::Value` before deserializing strict DTOs. Duplicate object keys therefore collapse before `deny_unknown_fields` and typed validation can inspect them. The integration tests cover duplicate request IDs but not duplicate JSON keys. Reject duplicate keys directly from raw frame bytes, including nested proposal/action objects, and add raw-frame regression tests for duplicate `protocolVersion`, `messageType`, `requestId`, and action fields. This confirms the previously recorded protocol finding in the actual v2 entry path.
2. **High — v2 capture remains disconnected from any consumer or approval/operation path.** The handler captures a `CapturedWorkspaceSnapshot`, reads its byte length, explicitly drops the captured bytes and metadata, and responds only with `captured: true` and `byteLength`. This is a deliberate read-only acknowledgement today, not a usable task context, approval binding, or controlled operation. Do not advertise end-to-end workspace-aware authority until Rust retains/consumes the snapshot through a reviewed task boundary and the resulting operation is bound to the exact snapshot.
3. **High — approval binding/store remains a disconnected prototype, not a v2 authority gate.** The handler does not invoke `create_challenge`, `verify_approval_binding`, `ApprovalStore`, or an authenticated approval verifier. There are no v2 challenge issue/consume messages. The binding code itself correctly compares action and snapshot digests for supported file-scoped actions and rejects command actions, but that does not create authenticated human consent or gate an actual write/command. Keep privileged execution disabled until an authenticated approval proof, freshness/reacquisition, single-use consumption, and final operation boundary are integrated.
4. **Medium — patch hunk parser ignores range start coordinates and accepts malformed starts.** `range_count` strips only the leading sign and parses the value after the comma (or assumes one when no comma); it never parses the numeric start coordinate. A hunk such as `@@ -bogus,1 +also-bogus,1 @@` can satisfy the count check if body counts match. Parse the complete unified-diff hunk grammar or use a vetted parser, and add malformed-start, overflow, zero-count, and omitted-count cases.
5. **Medium — patch target validation does not use the shared portable path validator.** `validate_patch_proposal` rejects empty/absolute/traversal/backslash/colon forms but allows Windows reserved device names, trailing dot/space, forbidden characters, and other names rejected by `is_safe_portable_relative_path`. Reuse the shared validator for `relative_target` and add parity tests against the portable path corpus.
6. **High (existing prototype boundary) — pathname-based `path_validation.rs` remains race-prone and must not authorize file operations.** It checks/canonicalizes pathnames using `exists`, `canonicalize`, and later path construction; an attacker can replace path components between validation and use. The module comments correctly disclaim race safety and it is not the v2 native capture path. Keep it out of privileged reads/writes or replace it with retained-handle platform acquisition.
7. **Medium — snapshot contract identity and identifier fields have no explicit size ceilings.** `WorkspaceSnapshot::validate_contract` checks workspace ID is nonempty, identity is present/nonempty, path is portable, and content digest is lowercase SHA-256, but does not bound `workspace_id` or `file_identity` lengths. `build_snapshot_contract` accepts caller-provided strings. Define conservative contract limits aligned to adapter output and test boundary/oversized metadata before snapshots are serialized, hashed, or retained.

### Positive controls and limitations

- `portable_path.rs` is the shared lexical portability policy and rejects empty/rooted paths, slash ambiguity, traversal, colon/ADS forms, NUL/control characters, forbidden Windows characters, trailing dot/space, and Windows reserved device names including superscript COM/LPT forms. Its comments correctly state that lexical validation is not filesystem containment or race resistance. v2 capture DTO and `SnapshotCaptureRequest` use this validator.
- `WorkspaceSnapshot` requires contract version 1, nonempty workspace ID, portable relative path, regular-file kind, lowercase 64-hex content digest, and nonempty adapter identity. `CapturedWorkspaceSnapshot` verifies metadata byte length and content digest against the captured bytes and caps payload at 10 MiB. These checks validate consistency, not secure acquisition or freshness.
- `AuthorityProtocolV2Session` enforces one hello, process-lifetime unique request IDs, a 4096-request budget, and terminal shutdown. DTOs deny unknown fields, require protocol v2, bound IDs/paths/limits, and reject caller-supplied snapshot metadata. v2 integration tests cover registration/capture/revocation, pre-handshake rejection, capability advertisement, and post-revocation denial.
- `WorkspaceRegistry` owns process-local adapters, caps registrations at 16, mints random 256-bit opaque lookup handles, supports explicit revocation, and exposes only bounded capture. Handles are not authentication or authorization.
- Approval binding uses domain-separated action/snapshot digests, constant-time digest comparisons, snapshot validation, action/path/content binding, and rejects command actions absent a separate contract. The system clock rejects backward movement during one process lifetime; its own module documents that it cannot detect rollback across restart. These are prototype controls, not proof of human approval.

### Disposition and next task

- Keep `build/authority-native-artifact-matrix` **pending**. This segment completes review of the Rust path/snapshot/patch contracts and confirms the v2 protocol/approval integration gaps. The 83-file diff still requires complete reconciliation; open findings need remediation or explicit accepted disposition.
- Next review segment: reconcile the remaining four C probes and all architecture/security documents against the compare list, verify the CI workflow definitions and exact-head runs, then perform a final changed-file checklist. Do not promote the branch while duplicate-key parsing, capture/approval integration, patch validation, and the Windows native API gates remain unresolved.
- Live branch census: 179 names (100 + 79), 179 unique. Coding-review status remains **45 product branches reviewed / 133 pending / 1 tracker branch**. **All branches reviewed: NO.** All 133 pending product branches remain in the existing coding-review backlog; name inventory is not code review.
- No product source changes, PR merges/closures, or branch deletions were made in this segment.

### Change log — 2026-12-04

- Reviewed Rust portable path, path validation, snapshot contract/payload, patch validation, protocol v2 DTO/session/handler, approval binding/clock, security-decision DTO, workspace registry, and v1/v2 integration tests at active head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- Confirmed raw duplicate-key parsing, capture bytes discarded without task/approval integration, and approval prototype not wired into v2 authority. Reaffirmed malformed hunk-start parsing, weak patch-target path validation, and pathname helper TOCTOU boundary; added missing snapshot metadata length bounds.
- Reconfirmed 494-ahead/48-behind/83-file active branch scope and 179 unique live branches. Branch remains pending; 45 product branches reviewed, 133 pending; all branches reviewed NO. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (native C probes, architecture/security documentation, and CI evidence)

### Exact-head verification and scope

- Active branch `build/authority-native-artifact-matrix` remains at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; comparison with `main` remains 494 commits ahead, 48 behind, and 83 changed files.
- Reviewed all four changed native probes: `scripts/macos-apfs-volume-identity-probe.c`, `scripts/macos-firmlink-record-probe.c`, `scripts/macos-openat-resolve-beneath-firmlink-probe.c`, and `scripts/windows-ffi-abi-probe.c`.
- Reviewed the changed architecture/security documentation set: polyglot architecture and migration roadmap, Rust sidecar stdio protocol, development status/roadmap, approval snapshot/trust-boundary documents, v2 workspace protocol proposal, controlled-write and Linux acquisition plans, local storage/IPC boundary, macOS firmlink evidence/XNU audit/probe/adapter/support matrix, native filesystem API/CI/support matrices, threat model, v2 production integration gap, Rust snapshot integration design, Windows native-root/NT FFI/root-acquisition documents, and workspace adapter research.
- Reviewed all four changed workflow definitions: native artifact build/package, contract validation, Rust core tests, and TypeScript CI. Exact-head workflow-run lookup was performed for active SHA `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.

### Findings and disposition

1. **Medium — macOS `O_RESOLVE_BENEATH` probe does not assert expected outcomes for ordinary controls or firmlink mappings.** `probe_openat_beneath` returns success for either an opened child or any blocked child. The caller checks only that the function itself did not error; it does not assert that ordinary `/System` and `/usr` controls open, nor that mapped paths are blocked or resolve to the expected descriptor-derived no-firmlink path. The separate parent-escape control is asserted, but that does not validate firmlink behavior. Make each case's expected outcome explicit, compare the opened descriptor path against the expected mapping/control, and fail the probe on unexpected behavior.
2. **Medium — architecture protocol description conflicts with the implementation.** `docs/architecture/POLYGLOT_ARCHITECTURE.md` describes the preferred TypeScript↔Rust integration as JSON-RPC over stdio, while the implementation and protocol documents use a custom versioned NDJSON message protocol. Replace the JSON-RPC wording or formally adopt JSON-RPC with an explicit migration/version decision; do not leave two incompatible wire-contract descriptions.
3. **Medium — sidecar protocol document has stale v1-first status and mixed-version contract narrative.** `docs/architecture/RUST_SIDECAR_STDIO_PROTOCOL.md` opens as a v1 contract/prototype and its message table/schema references describe only v1, while later sections describe v2 registration/capture/revocation implementation. Clearly label v1 as legacy and v2 as the current separate protocol, list version-specific schemas and operations, and make the status/date reflect the checked-in binary/client state. The machine-readable schema v1/v2 mismatch remains separately tracked.
4. **Medium — Linux acquisition plan is obsolete and internally contradictory.** `docs/security/LINUX_SNAPSHOT_ACQUISITION_PLAN.md` says the document is only a plan and no acquisition implementation exists, and says other platforms remain unsupported, although Linux/macOS/Windows adapters are now implemented. It also states descendant opens require `RESOLVE_NO_XDEV` but later says `NO_XDEV` is not mandatory pending assessment. Mark the plan superseded and link the implemented adapter/support/CI evidence, or rewrite it to match current strict no-cross-mount behavior and remaining privileged-mount test limits.
5. **Medium — current implementation facts in the Rust snapshot integration design are stale.** `docs/security/RUST_AUTHORITY_SNAPSHOT_INTEGRATION_DESIGN.md` says the current stdio process accepts only hello/evaluate/shutdown and has no workspace registry/registration protocol, while the current v2 handler implements registration, bounded capture acknowledgement, revocation, and shutdown. Distinguish v1 behavior from v2 and retain the still-valid warning that captured content is not consumed by task/approval and approval is not integrated.
6. **Low/Medium — historical development status document is easy to mistake for current project state.** `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md` is explicitly a 2026-11-23 snapshot and contains stale PR counts, active branch, and CI status. Mark it prominently archival/superseded and point to this canonical tracker, or refresh the snapshot from current GitHub state. Do not use it as the live status source.
7. **Low — several research/gate documents retain pre-implementation status labels.** `WORKSPACE_SNAPSHOT_ADAPTER_RESEARCH.md` and `WINDOWS_ROOT_HANDLE_ACQUISITION_GATE.md` describe implementation as not yet selected/prerequisite although corresponding native adapter/root acquisition code is present. Mark them as historical design inputs and link the implemented adapter plus remaining Windows API gate. Keep `CONTROLLED_WRITE_DESIGN.md` explicitly research-only because no controlled-write implementation is present.
8. **Low — macOS firmlink-record probe's previously recorded missing-flags guard finding is not present at this head.** The current `print_path_api_flags` checks `returned.commonattr & ATTR_CMN_FLAGS` and reports `NOT_RETURNED` before reading the field; `dump_record` also reads flags only when returned. Treat the older unguarded-read note as superseded/resolved in the current source, not as an open defect.

### Probe and documentation controls confirmed

- The macOS bulk-record probe validates record framing, conditional `ATTR_CMN_ERROR`, name/path attribute references, NUL termination, and returned-attribute bits; it records raw flags and no-firmlink paths without treating `SF_NOUNLINK` as equivalent to `SF_FIRMLINK`.
- The macOS APFS identity probe is diagnostic output from descriptor-derived `fstat`/`fstatfs`; it does not itself assert a support policy. This is consistent with its evidence-gathering role.
- The Windows C probe checks x64 SDK structure size/alignment/offsets, `OBJ_DONT_REPARSE` constant and valid-mask inclusion, `FileIdInfo`, and the `NtCreateFile` function pointer signature. It cannot resolve the documented `OBJ_DONT_REPARSE` user-mode API contract discrepancy; the Windows gate remains open.
- The macOS evidence documents the observed `SF_FIRMLINK` discrepancy and narrow tested System/Data APFS boundary, and correctly keeps independent security review and broader OS/filesystem support unverified.
- The Windows documents correctly keep x64-only scope, NTFS admission, and the `OBJ_DONT_REPARSE` documentation discrepancy visible. The Linux/native CI documents distinguish hosted-runner evidence from universal support.
- The v2 production-integration gap document accurately states that the extension's ordinary task path is not wired to the Rust sidecar and that no privileged write/patch/command operation should be enabled.

### CI workflow and exact-head evidence

- Exact-head lookup for `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8` returned one completed successful run: **Authority Native Artifact Builds**, run #2 (`45569754321`). No exact-head Rust Core Tests, Contract Validation, or TypeScript CI run was returned; therefore no full test matrix is claimed for this head.
- `authority-native-artifact-builds.yml` pull-request and main-push path filters include only `core/loco-core/**` and the workflow file. The package job also consumes root package metadata/lockfile, VSIX packaging configuration, and extension resource inclusion rules. Changes to those inputs can bypass this package verification workflow. Expand path filters to include the relevant package/lock/config/resource paths.
- `rust-core-tests.yml` pull-request paths include `scripts/windows-*.c`, but main-push paths omit them. A Windows ABI probe-only change merged to main may therefore skip the post-merge native workflow. Add the Windows probe glob to the push filter.
- The workflows use mutable action tags (for example `actions/checkout@v4`, `actions/setup-node@v4`, `actions/setup-python@v5`, artifact actions, and `dtolnay/rust-toolchain@stable`) and the Rust jobs use stable without an explicit pinned toolchain. Pin reviewed action SHAs and the Rust toolchain; Cargo lockfile/locked-build concerns remain as previously recorded.
- Contract validation runs a single Ubuntu latest job; historical native matrix documents record exact older PR heads and must not be treated as validation of this active SHA. No current-head test success is inferred from those historical records.

### Disposition and next task

- Keep `build/authority-native-artifact-matrix` **pending**. This segment reconciles the four C probes, all changed architecture/security documents, and the four workflow definitions at source level. The open protocol, approval, patch, Windows API, macOS firmlink, dependency/toolchain, and documentation findings remain gates.
- Next task: reconcile every one of the 83 changed paths against the tracker findings, inspect the remaining core README/lib/bin entrypoint and package/contract examples for any unreviewed semantics, and obtain/fetch exact-head CI logs when available. Do not promote the branch or merge its dependent PR stack until all findings are fixed or explicitly accepted and the required independent review is recorded.
- Live branch census: 179 names (100 + 79), 179 unique. Coding-review status remains **45 product branches reviewed / 133 pending / 1 tracker branch**. **All branches reviewed: NO.** All 133 pending product branches remain in the existing coding-review backlog; name inventory is not code review.
- No product source changes, PR merges/closures, or branch deletions were made in this segment.

### Change log — 2026-12-04

- Reviewed the four C probes, all changed architecture/security documents, and all four workflow definitions at active head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- Recorded macOS probe assertion weakness, protocol/documentation drift, stale implementation-status documents, native artifact workflow path-filter gap, Windows probe push-filter gap, mutable CI action/toolchain references, and exact-head CI evidence limitations. Confirmed current firmlink-record probe guards returned flags, superseding the older low-severity finding.
- Reconfirmed 494-ahead/48-behind/83-file active branch scope and 179 unique live branches. Branch remains pending; 45 product branches reviewed, 133 pending; all branches reviewed NO. No PRs merged/closed and no branches deleted.


## Coding review continuation — 2026-12-04 (core entrypoint, package metadata, and contract examples)

### Exact-head scope

- Revalidated active branch `build/authority-native-artifact-matrix` at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`: comparison with `main` remains 494 commits ahead, 48 behind, and 83 changed files.
- Reviewed the remaining core crate README and library module header, Rust binary entrypoint/dispatch, root `package.json`, `core/loco-core/Cargo.toml`, contract README, v1 sidecar schema and hello example, action proposal/security decision examples, schema validation tests, and Rust sidecar integration tests.
- Repeated live branch census: 100 results on page one and 79 on page two, 179 unique branch names. This is inventory only, not evidence that each branch's code has been reviewed.

### Findings and disposition

1. **Medium — core crate README has stale implementation claims and does not describe the current native adapter/sidecar boundary.** `core/loco-core/README.md` still says no IPC/sidecar, no symlink or TOCTOU protection, and describes only an initial policy prototype, despite the checked-in v1/v2 sidecar binary and Linux/macOS/Windows acquisition adapters. Its later bounded-reader caveat correctly says the standalone pathname helper is race-prone and not wired to proposal execution. Rewrite the README to distinguish (a) implemented bounded platform adapters and sidecar protocol handling, (b) prototype policy evaluation, and (c) still-absent end-to-end task consumption, authenticated approval, and privileged write/command execution. Do not imply adapters make the ordinary extension task path secure or integrated.
2. **Medium — contract README mixes aspirational security architecture with current runtime behavior and misstates v1 wiring.** `contracts/README.md` describes Rust independently validating workspace scope, approval evidence and target state before a controlled execution primitive, while those enforcement/approval/execution integrations are not implemented. It also says the v1 design contract is not wired into runtime code, although the Rust binary accepts v1 hello/evaluate/shutdown and the v1 integration tests exercise that path. Separate normative contract intent from implemented behavior, label v1 proposal evaluation as a runtime prototype, identify v2 as the separate workspace registration/capture/revocation protocol, and state plainly that neither protocol currently authorizes privileged operations.
3. **Medium — v1 contract test coverage does not validate the runtime's v2 dispatch or v2 message contract.** The checked-in `contracts/sidecar-stdio.schema.json` and `test_sidecar_stdio_schema.py` validate only protocol 1.0 hello/evaluate/shutdown envelopes. The Rust integration tests separately exercise v2 registration/capture/revocation, including that capture response omits file bytes and snapshot digest. This corroborates the previously tracked v1-only schema gap; maintain distinct versioned schemas and validate v2 request/response fixtures against the actual v2 DTOs rather than treating the v1 schema as the whole sidecar contract.

### Controls confirmed

- The binary entrypoint reads a bounded newline-delimited frame, dispatches protocol 2.0 to the v2 handler and handles protocol 1.0 in its legacy handshake/evaluate/shutdown loop. Both paths are custom versioned NDJSON, not JSON-RPC. The initial version dispatch and both handlers deserialize through `serde_json::Value`, so duplicate-key collapse remains the previously recorded raw-frame parsing issue.
- The v1 integration tests exercise handshake/evaluation/shutdown correlation, handshake-before-evaluation, unknown nested proposal fields, duplicate request IDs, oversized frames, and v2 registration/capture/revocation/shutdown. The v2 capture test explicitly asserts that bytes and snapshot digest are not returned; this is a bounded capture acknowledgement, not task-content delivery.
- Root `package.json` exposes compile/test/lint/package scripts and has no explicit repository metadata; native artifact workflow packaging-input path-filter coverage remains as previously recorded. `Cargo.toml` has semver dependency requirements and no checked-in lockfile was found in the prior repository audit; locked reproducible dependency resolution remains open.
- No tests were executed in this review segment; source and test definitions were inspected only. No test-pass claim is made for this branch head.

### Status and next task

- This completes source-level review of the previously identified remaining README/library/binary/package/contract-example portion, but does not complete reconciliation of every one of the 83 changed paths or resolve the accumulated findings. Keep `build/authority-native-artifact-matrix` **pending**.
- The 133 pending product branches remain listed in the existing coding-review section; no branch names were removed or promoted. Status remains **45 product branches reviewed / 133 pending / 1 tracker branch**. **All branches reviewed: NO.** The 179-name census is not a substitute for branch-by-branch source review.
- Next task: reconcile the remaining changed-path inventory and review/resolve the open findings, then obtain exact-head CI evidence for Rust, contract, TypeScript, and native artifact workflows. Do not merge/close PRs or delete branches until the secondary branch audit and required review gates are complete.
- No product source changes, PR merges/closures, or branch deletions were made in this segment.

### Change log — 2026-12-04

- Reviewed core crate README/library entrypoint, v1/v2 Rust binary dispatch, package and Cargo metadata, contract documentation/examples/schema tests, and Rust sidecar integration tests at active head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- Recorded stale core README claims, contract README implementation-status overstatement, and v1-only contract schema/test coverage for the v2 runtime. Confirmed v2 capture integration test checks that payload bytes and snapshot digest are not returned.
- Reconfirmed 494-ahead/48-behind/83-file scope and 179 unique branches. Branch remains pending; 45 product branches reviewed, 133 pending; all branches reviewed NO. No tests executed, PRs merged/closed, or branches deleted.


## Coding review continuation — 2026-12-04 (TypeScript sidecar client and regression tests)

### Exact-head scope and branch inventory

- Revalidated active branch `build/authority-native-artifact-matrix` against `main`: 494 commits ahead, 48 behind, 83 changed files. The active head remains `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8` per the last exact-head verification.
- Reviewed `src/core/rustSidecarClient.ts` and `src/__tests__/rustSidecarClient.test.ts`, including request/response correlation, handshake, decision parsing, workspace registration/capture/revocation, cancellation, timeout, process termination, frame limits, and fake-child regression coverage.
- Repeated live branch census: 100 branches on page one and 79 on page two, cursor exhausted, 179 unique names. Census includes the tracker branch and is not branch-by-branch code review.

### Findings

1. **High — TypeScript client does not bind a decision to the submitted proposal ID.** `RustSidecarClient.evaluate(proposal)` validates that the returned `decision.proposalId` is a non-empty bounded string, but never compares it with the submitted `proposal.proposalId`. A syntactically valid response for a different proposal can therefore be returned to the caller as if it were the result for this request. Require the submitted ID to be a valid bounded string before sending and require exact equality in the response; terminate/fail closed on mismatch. Add a fake-sidecar test returning a different but valid proposal ID.
2. **High — TypeScript response framing accepts duplicate JSON keys.** `onStdout` decodes UTF-8 and calls `JSON.parse`; duplicate keys are silently collapsed before exact-key and value checks. This leaves ambiguity at the raw protocol boundary for envelope fields and nested decision/error/capture fields. Use a duplicate-key-rejecting JSON parser or equivalent raw-frame validation before object materialization, and add duplicate-key tests at the envelope and nested payload levels. This is the parent-side counterpart to the already tracked Rust raw-frame duplicate-key issue.
3. **Medium — regression tests do not cover the two identity/parser cases above.** The current fake-child modes cover wrong request IDs, legacy protocol, malformed capture length, oversized frames, cancellation and timeout, but the suite has no valid-but-mismatched proposal ID case and no duplicate-key JSON frames. Add both tests with the corresponding fixes; do not treat request-ID correlation as a substitute for proposal-ID correlation.

### Controls confirmed

- The client requires protocol v2 and all four expected baseline capabilities; it rejects downgrade/malformed handshake, maintains one in-flight request, correlates response request IDs, bounds frames/stderr/restarts/request counts, validates workspace handles/portable paths/capture lengths, and terminates on cancellation/timeouts and malformed response envelopes.
- The client explicitly documents that an `allow` is a policy result, not an execution capability, and that workspace capture is acknowledgement-only; this matches the current Rust v2 capture response and the documented production integration gap.
- Capability values are cleared on process failure/shutdown. Workspace registration accepts a bounded absolute path; capture requires a valid opaque handle, portable relative path, and bounded byte limit.
- No source edits or tests were executed in this segment; this is a source/test-definition review only. No CI/test success is claimed.

### Status and next task

- This completes source-level inspection of the final two TypeScript files in the active branch's changed-file list. The 83-path source review has now covered the core, contract, documentation, native probe, workflow and TypeScript client areas recorded in the preceding sections; the accumulated findings are not yet fixed or formally accepted, and exact-head CI evidence remains incomplete. Keep `build/authority-native-artifact-matrix` **pending**.
- The existing coding-review backlog remains intact: **45 product branches reviewed / 133 product branches pending / 1 tracker branch**. **All branches reviewed: NO.** All 133 pending product branch names remain in the existing coding-review section. The 179-branch census is inventory only; the remaining branches still require individual source review.
- Next task: fix or formally disposition the proposal-ID binding and duplicate-key parser issues, then continue branch-by-branch code review of the 133 pending product branches. Separately obtain exact-head Rust, contract, TypeScript and native artifact CI evidence before considering integration or merge.
- No product source changes, PR merges/closures, or branch deletions were made in this segment.

### Change log — 2026-12-04

- Reviewed TypeScript Rust sidecar client and its regression tests at active head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- Recorded missing response proposal-ID equality check, duplicate JSON-key acceptance in the TypeScript raw-frame parser, and absent regression tests for both cases.
- Reconfirmed 494-ahead/48-behind/83-file scope and 179 unique live branch names. Coding-review status remains 45 reviewed, 133 pending, 1 tracker branch; all branches reviewed NO. No tests executed, source edits, PR merges/closures, or branch deletions.


## Implementation follow-up — 2026-12-04 (TypeScript sidecar proposal binding and duplicate-key rejection)

### Work executed

- Created branch fix/typescript-sidecar-proposal-binding-and-json-duplicates from active review branch build/authority-native-artifact-matrix at base SHA c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8.
- Updated src/core/rustSidecarClient.ts:
  - Reject evaluation requests whose proposalId is missing, malformed, or outside the bounded protocol identifier syntax.
  - Require the returned decision proposalId to equal the exact submitted proposal ID; malformed or mismatched decisions terminate the sidecar and fail closed.
  - Replace direct JSON.parse response handling with a raw-frame duplicate-key scanner that checks every JSON object at every nesting level before native JSON parsing/materialization. Escaped property names are decoded before duplicate comparison.
- Updated src/__tests__/rustSidecarClient.test.ts with regression cases for a validly correlated but wrong proposal ID, duplicate envelope keys, and duplicate keys inside the nested decision object.
- Created PR #177 (https://github.com/Veeresh-11/Loco-Agent/pull/177), targeting build/authority-native-artifact-matrix. PR head: b2ab397d794f0a9b3c3e048ca2e923a9ea2e1357; base SHA: c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8. Three commits, two changed files. PR is open and unmerged.
- Exact-head TypeScript CI run #47352006953 (https://github.com/Veeresh-11/Loco-Agent/actions/runs/47352006953) was created for the PR head. At the time of this tracker update, Node 20 and Node 22 jobs were in progress at npm ci; compile, Jest and lint steps had not yet run. No passing test/CI claim is made. Recheck this exact SHA before promotion.

### Review and validation notes

- The strict frame scanner rejects duplicate keys recursively, including escaped spellings that decode to the same key. Native JSON.parse remains responsible for full JSON grammar and object construction after the duplicate scan.
- The tests deliberately exercise both the top-level envelope and nested decision payload; the proposal identity test keeps the transport request ID correctly correlated so it isolates the distinct proposal-binding invariant.
- This is a targeted remediation only. The Rust v1/v2 raw-frame duplicate-key finding remains open and is not fixed by the TypeScript parser change. The broader authority integration, capture-content consumption, authenticated human approval, freshness/reacquisition, and privileged write/command gates remain disabled/unimplemented.
- No local test command was executed; GitHub Actions is the validation source. PR #177 has no independent review recorded in this update. Do not merge until exact-head Node 20/22 compile, Jest and lint pass, the diff is reviewed, and required branch-level/security review is satisfied.

### Branch inventory and coding-review backlog

- Live branch census now returns 100 branches on page one and 80 on page two: **180 unique branch names**.
- Existing product-branch review count remains **45 reviewed**. The newly created implementation branch fix/typescript-sidecar-proposal-binding-and-json-duplicates is added to the existing pending coding-review backlog because its PR is open and has not received independent review. Product branches pending therefore increase from 133 to **134**. The canonical tracker branch remains 1.
- Current accounting: **45 product branches reviewed / 134 product branches pending / 1 tracker branch = 180 total branch names**. **All branches reviewed: NO.** Branch-name inventory is not a substitute for individual source review.
- Keep the existing 133 pending product branch names unchanged and add fix/typescript-sidecar-proposal-binding-and-json-duplicates as an additional pending branch. Do not remove any branch from the coding-review section based on PR creation or author-side inspection.
- Active base branch build/authority-native-artifact-matrix remains pending at c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8, 494 ahead / 48 behind main, 83 changed files. PR #177 is a dependent fix proposal against that branch, not an integration into main.

### Next task

- Recheck exact-head run #47352006953 for Node 20/22 completion and inspect compile/Jest/lint outcomes. Fix any failures on PR #177 and update this tracker with the exact resulting head and CI evidence.
- After the targeted TypeScript fix is validated and independently reviewed, continue the individual source review of the remaining 134 pending product branches. Keep all unresolved Rust raw-frame parsing, schema/version mismatch, approval, native API, dependency/toolchain, path/patch and integration findings open until independently resolved.
- No PRs were merged or closed and no branches were deleted in this segment.

### Change log — 2026-12-04

- Implemented TypeScript proposal-ID binding and recursive duplicate-JSON-key rejection; added three focused regression tests; opened PR #177 against the active authority artifact branch.
- Exact-head TypeScript CI run #47352006953 was observed in progress for Node 20 and Node 22 at dependency installation; no tests or lint success claimed.
- Updated live branch accounting to 180 unique names, 45 reviewed, 134 pending, 1 tracker branch. Added the new fix branch to the pending coding-review backlog. **All branches reviewed: NO.**


### CI progress update — 2026-12-04 (PR #177 exact head)

- Rechecked workflow run #47352006953 against PR head b2ab397d794f0a9b3c3e048ca2e923a9ea2e1357.
- Node 22 job completed successfully: npm ci, npm run compile, Jest, and npm run lint all completed with success.
- Node 20 job has completed npm ci and npm run compile successfully; Jest remains in progress and lint is pending. The overall TypeScript CI run remains in progress.
- PR #177 review submissions remain empty at the time of this check. Keep PR open and unmerged. Do not mark the TypeScript remediation fully validated until Node 20 Jest and lint also complete successfully and independent review is recorded.


### Final exact-head CI result — 2026-12-04 (PR #177)

- Exact PR-head workflow run #47352006953 completed with conclusion success for SHA b2ab397d794f0a9b3c3e048ca2e923a9ea2e1357.
- Both Node 20 and Node 22 jobs passed npm ci, TypeScript compilation, Jest, and ESLint. This is exact-head TypeScript CI evidence for PR #177; it is not Rust, contract-schema, native-platform, or full repository CI evidence.
- PR #177 still has no submitted review entries in the review list at this check. Status: **CI green; independent review pending; not merged**. Keep the PR open until independent review and parent-branch integration gates are satisfied.


## Coding review continuation — 2026-12-04 (ci/automated-quality-gates)

### Exact-head verification and reviewed scope

- Reviewed the next pending branch from the existing coding-review backlog: ci/automated-quality-gates.
- The tracker-listed SHA a86ab0488cda6d67fae63e6a3c881bbef4e97936 matches the live branch exactly (compare result identical, 0 ahead / 0 behind).
- Compared the branch with main: 5 commits ahead, 48 behind; changed files are .github/workflows/quality.yml and .eslintrc.json.
- Inspected the full quality workflow and ESLint configuration, including PR/push triggers, permissions, concurrency, Node matrix, npm ci, compile, Jest, lint, action references and rule overrides.
- Exact-head Quality Gates run #44119059326 completed successfully. Both Node 20 and Node 22 jobs passed locked install, TypeScript compilation, Jest and ESLint.

### Findings and disposition

1. **Medium — lint configuration permits important findings without failing the quality gate.** .eslintrc.json turns off no-explicit-any, disables the base no-unused-vars rule, and configures @typescript-eslint/no-unused-vars as warning rather than error. As a result, uses of any are not flagged by this rule and unused TypeScript variables can be reported without failing CI. Decide and document whether these are intentional transitional exceptions; otherwise enable no-explicit-any and make TypeScript unused-variable findings errors, then remediate existing violations before tightening the gate.
2. **Medium — action references are mutable tags, not immutable reviewed SHAs.** quality.yml uses actions/checkout@v4 and actions/setup-node@v4. The workflow has contents:read and no write permissions, which is a positive least-privilege control, but tags can move. Pin third-party actions to full verified commit SHAs and record the reviewed upstream release/version.
3. **Scope limitation — this workflow is a TypeScript quality gate, not the complete repository security gate.** It runs Node 20/22 install, compile, Jest and ESLint. It does not run Rust/native adapter tests, contract JSON Schema validation, dependency/security audit, packaging-boundary checks, or artifact provenance verification. These may be covered by separate workflows, but this workflow's success must not be represented as full repository validation.

### Controls confirmed

- Workflow triggers on PRs targeting main or the workflow branch, on pushes to main, and via workflow_dispatch; it does not depend on a broad path filter that could silently skip changed TypeScript source.
- Workflow and job permissions are read-only (contents:read). Concurrency cancels superseded runs; jobs have a 15-minute timeout; Node 20 and 22 are tested independently with fail-fast disabled.
- npm ci is used before compile, Jest and lint. Exact-head CI run #44119059326 passed all four steps on both Node versions.
- Branch remains 48 commits behind main. Its five-commit delta and two-file scope are reviewed at the exact recorded head, but the branch must be reconciled/rebased before any integration decision.

### Coding-review status update

- Mark ci/automated-quality-gates reviewed at exact SHA a86ab0488cda6d67fae63e6a3c881bbef4e97936 in the existing coding-review backlog.
- The newly created fix/typescript-sidecar-proposal-binding-and-json-duplicates branch remains pending independent review; PR #177 is CI green on Node 20/22 but has no review submission and is not merged.
- Current live census remains **180 unique branches**. Updated accounting: **46 product branches reviewed / 133 product branches pending / 1 tracker branch**. **All branches reviewed: NO.**
- The 133 remaining pending product branches stay in the existing coding-review section. Do not remove or merge any pending branch based only on CI success or name inventory.
- Next branch in the existing backlog to inspect: ci/enforce-immutable-authority-action-pins at recorded SHA bfcac60fac94875c3c369c585ecc6980ae3a4855. Reconfirm the live head before reviewing; if it advanced, review the unique diff first.

### Change log — 2026-12-04

- Reviewed ci/automated-quality-gates at exact SHA a86ab0488cda6d67fae63e6a3c881bbef4e97936; recorded lint-rule weaknesses, mutable action tags, and the workflow's TypeScript-only validation scope.
- Confirmed exact-head Quality Gates run #44119059326 passed Node 20 and Node 22 install, compile, Jest and lint.
- Updated coding-review accounting to 46 reviewed, 133 pending, 1 tracker branch across 180 unique branches. **All branches reviewed: NO.**


### Coding-review continuation — 2026-12-04 (Windows filesystem and immutable-action validation)

#### PR #67 — current-head Windows NTFS allowlist recheck
- Current head: `2ddfcaba9cea4a4210c141553c8b30b709c431f9`; branch `security/windows-ntfs-allowlist`, stacked on #66, draft/open.
- Re-read `core/loco-core/src/windows_root_handle.rs`. The code still calls `query_filesystem_name(volume_guid_root)` / `GetVolumeInformationW` before acquiring the retained root handle via `CreateFileW`. The filesystem allow decision is not cryptographically or structurally bound to the opened volume handle/volume instance.
- Exact-head Rust Core Tests [#47327250513](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47327250513) and Contract Validation [#47327250869](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47327250869) both succeeded. These do not resolve the handle-binding finding.
- Missing tests remain: query failure, malformed/empty filesystem output, non-NTFS rejection, and filesystem query/root-handle mismatch. Follow-up comment #7414845668 records that the blocker persists at the current head. Keep NTFS-only and fail closed; no merge.

#### PR #69 — macOS APFS mount cleanup re-review
- Current head `b9159e4f41f4338c0386022f293743e41b45c94a`; branch `test/macos-nested-apfs-mount-boundary`, draft/open.
- The detach cleanup still suppresses failures, does not fail when the image remains mounted, and attempts `rm -f "$image"` regardless. A failed detach can therefore be reported as success and can remove/attempt to remove the backing image while its volume remains mounted.
- Re-review follow-up comment #7414862612 posted. Required fix: track partial setup, check detach exit code, re-check mount state, preserve the backing image and fail nonzero if still mounted; only remove mountpoint/image after confirmed detach. Existing green exact-head CI does not exercise this failure path.

#### PR #70 — real Windows secondary NTFS mountpoint review
- Current head `f07175b81f7e6c0526f08c829adb18b6db22dc43`; branch `test/windows-real-volume-mountpoint`, draft/open.
- Reviewed VHDX creation/attachment, NTFS formatting, mounted-folder fixture, distinct volume-GUID assertion, independently admitted secondary NTFS root, and workspace-relative fail-closed capture.
- Exact-head Rust Core Tests [#45186946850](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946850) and Contract Validation [#45186946764](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946764) passed. Windows log confirms the dedicated mountpoint test and detach ran. This is NTFS/hosted-runner evidence only, not ReFS/FAT/exFAT or universal filter-driver coverage.
- Existing review comment #7410934595 records the scoped review. The duplicate follow-up comment #7414873109 does not represent a second independent reviewer or additional branch count.

#### PR #144 / #145 — immutable action validator
- PR #144 head `bfcac60fac94875c3c369c585ecc6980ae3a4855` has one unique commit over parent `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`, changing only `.github/workflows/authority-native-artifact-builds.yml`.
- Review found the validator job reads the workflow before checkout. Exact-head run [#45589370471](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45589370471) confirms `FileNotFoundError`; native builds, packaging and attestation jobs were skipped. Finding posted on PR #144 as comment #7414929493.
- PR #145 descendant head `e439dd86ae40aed01cf348bc32bc051bef7a74f6` adds pinned bootstrap checkout and `persist-credentials: false` to the validator/build/package checkout steps. Exact-head run [#45590338482](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45590338482) succeeded across validator, four native builds, packaging and archive checks. Its existing review comment #6075946519 identifies the remaining regex/YAML parsing weakness: quoted `uses` keys and flow-style YAML mappings may evade the line regex. This must be fixed with YAML parsing or canonical-syntax enforcement and regression fixtures before the validator can be treated as robust.
- PR #144/#145 remain draft/open. This validator is a regression check, not an independent trust boundary because the PR can modify both workflow and validator. Protected-main review and required checks remain necessary.

#### Branch inventory and review status
- Live repository census: 180 unique branch names (100 on page 1 and 80 on page 2). The detailed branch register continues to track exact branch SHAs; a name listing is not a code review.
- PR #70 was already marked reviewed at its exact head in the register, so this pass does not increment the branch-review counter for it.
- PR #144 is now reviewed at its exact head; PR #145's exact-head review was already recorded. The known accounting remains **46 product branches reviewed / 133 product branches pending / 1 tracker branch = 180 names**. **All branches reviewed: NO.**
- Independent security review remains outstanding. No PRs merged or closed and no branches deleted. Workspace writes, patch application, command execution and approval grants remain disabled.

#### Next review task
- Continue with the next pending exact-head branch in the register after `ci/enforce-immutable-authority-action-pins`, starting with `ci/lock-authority-cargo-dependencies` at its recorded SHA `33ca68877f087fded146f814c33dc56ded80a550`. Reconfirm the live SHA and inspect only the unique delta from its parent/base. Keep all stacked branches unmerged until the security acceptance and independent-review gates are satisfied.


### Coding-review continuation — 2026-12-04 (Cargo dependency lock)

- Reviewed `ci/lock-authority-cargo-dependencies` at exact head `33ca68877f087fded146f814c33dc56ded80a550`, branch PR #153. Unique delta from the Rust toolchain-pin base is five commits, two changed files: `.github/workflows/authority-native-artifact-builds.yml` and `core/loco-core/Cargo.lock`.
- Cargo.lock uses format v4, contains registry checksums, and includes the crate dependency graph including Windows target dependencies. Temporary bootstrap/base64 log capture is removed. The native release binary command uses `cargo build --locked`.
- Exact-head Contract Validation [#45595708190](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708190), Rust Core Tests [#45595708243](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708243) (all nine targets), and Authority Native Artifact Builds [#45595708957](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708957) (four native targets, VSIX package and archive assertions) all passed. Trusted-main attestation was skipped because the run was for a pull request.
- No new actionable defect was confirmed in this scoped lockfile/build change. Scope note: `--locked` is used for the native release build command; it does not establish that every Cargo invocation in all workflows uses a lockfile. Lockfile checksums pin the resolved crate graph, not runner images, SDKs/linkers or complete build provenance.
- Existing author-side first-pass review comment #7414973378 posted on PR #153. This is not independent security approval. Retain the inherited PR #145 action-validator parsing weakness as an open finding.
- PR #153 remains draft/open. No merges/closures/deletions.

#### Next review task
- Continue with the next pending code-bearing branch in the inventory: `ci/native-filesystem-platform-matrix` at recorded SHA `6411f55e71497e7484ca368a38f3781106ba024a`. Reconfirm current head and inspect its unique delta from its parent; do not review its whole inherited 500-commit stack as if it were branch-local.


### Coding-review continuation — 2026-12-04 (native filesystem platform matrix)
- Reviewed branch `ci/native-filesystem-platform-matrix` at exact head `6411f55e71497e7484ca368a38f3781106ba024a`. Its merge commit has two parents; first-parent review compared the Ubuntu-version matrix branch and reviewed the effective change: replace `ubuntu-latest` with explicit Ubuntu 22.04/24.04/26.04 in Rust Core Tests, plus update the evidence matrix document.
- Inspected `.github/workflows/rust-core-tests.yml`, `docs/security/NATIVE_FILESYSTEM_CI_MATRIX.md`, run #45354964372 and all nine jobs. The three Ubuntu jobs each successfully captured OS/kernel/filesystem, created and tested a real bind mount and ext4 loop mount, cleaned both fixtures, and ran core tests. Windows Server 2022/2025 jobs ran NTFS VHDX mount tests; macOS 15/26 arm64/Intel jobs ran native probes, sandbox capability checks and APFS mount tests.
- Exact-head Rust Core Tests [#45354964372](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354964372): all nine jobs succeeded. The runner evidence correctly records that Ubuntu 22.04's hosted runner used kernel 6.8.0 rather than the distribution GA 5.15 kernel and explicitly limits conclusions to the recorded images/filesystems.
- Documentation accuracy note: the matrix table header “Result in run #45353310385” is stale for the expanded Ubuntu rows, which cite #45354964372. Review comment #7414995379 asks to clarify the table heading.
- PR #113 is already merged into its feature-stack parent, not main. This review records branch correctness at the exact head; it does not accept the security adapter or satisfy independent native review. No new blocking workflow defect found in the matrix expansion.
- No branch review counter increase is claimed in this update until the existing total is reconciled against the exact-head inventory. Independent security review remains outstanding.


## Coding-review continuation — 2026-12-04 (PR #177 TypeScript sidecar identity and duplicate-key remediation)

### Exact-head and scope
- Reconfirmed PR #177 is open, non-draft, unmerged; base `build/authority-native-artifact-matrix` at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; head `b2ab397d794f0a9b3c3e048ca2e923a9ea2e1357`.
- The PR is a clean three-commit, two-file descendant of its base. It changes only `src/core/rustSidecarClient.ts` and `src/__tests__/rustSidecarClient.test.ts`.
- Exact-head TypeScript CI [#47352006953](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47352006953) completed successfully. Both Node 20 and Node 22 jobs passed `npm ci`, compile, Jest and lint.

### Review result
- The client validates the submitted `proposal.proposalId` using the existing bounded identifier validator before sending the request and compares the returned decision's proposal ID for exact equality. Mismatch terminates the sidecar and fails closed.
- `parseJsonRejectingDuplicateKeys` scans every JSON object recursively before native `JSON.parse`; it parses each property-name token with `JSON.parse` before Set comparison, so escaped spellings that decode to the same key are compared by their decoded value. The native parser then validates complete JSON grammar/materializes the object.
- Regression tests cover a valid-but-mismatched decision proposal ID, duplicate top-level protocol envelope key, and duplicate key in the nested decision object.
- No blocking defect was confirmed in the inspected two-file remediation. Review comment #7415109715 records the result and requests additional regression fixtures for an escaped-equivalent duplicate key and deeply nested frames. Those are coverage/hardening requests; the existing scanner's decoded-key comparison is correct by source inspection.
- This is implementation-author source review, not an independent security approval. It does not close the Rust-side duplicate-key finding, resolve protocol/schema v1/v2 drift, or complete the parent `build/authority-native-artifact-matrix` review. PR #177 remains open/unmerged; no merge, closure or deletion action taken.

### Reconciled live branch census and review status
- Refetched both pages of GitHub's branch API: **180 live branch names, 180 unique** (100 + 80).
- Compared every live branch name with the existing exact-head coding-review register: the only missing row was `fix/typescript-sidecar-proposal-binding-and-json-duplicates`; it is now added at exact head `b2ab397d794f0a9b3c3e048ca2e923a9ea2e1357`.
- Three existing register SHAs were stale and are refreshed to live heads: `docs/project-progress-tracker` = `a4364a48514b40450b1748594286aa8eebe98b7a`, `docs/tracker-mainline-reconciliation` = `fd767ba12f71cf102b71d584844704caaaff9ed1`, and `main` = `a9a77ea4d7c2323598684142037650d8b184e655`.
- Current exact-head register accounting: **50 reviewed entries / 130 pending entries / 180 total branch entries**. The tracker branch is documentation-only; main is the default-branch baseline, not a product feature review. **All branches reviewed: NO.** The 130 pending entries remain in the existing coding-review backlog; PR #177's author review does not satisfy independent review.
- Next code-review task remains the pending `build/authority-native-artifact-matrix` branch at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`: reconcile the 83 changed paths against the file-by-file review record, disposition accumulated findings, and obtain complete exact-head Rust, contract, TypeScript and native artifact evidence. Do not merge its dependent stack until the independent review and security gates pass.
- No product source was modified, no PRs were merged/closed, and no branches were deleted in this review pass.


## Coding-review continuation — 2026-12-04 (authority native artifact packaging workflow exact-head recheck)

### Exact-head and diff reconciliation
- Reconfirmed `build/authority-native-artifact-matrix` remains at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`. Its first-parent comparison is exactly one commit ahead / zero behind and changes only `.github/workflows/authority-native-artifact-builds.yml` (70 additions). The full comparison against `main` remains 494 commits ahead, 49 behind, and 83 changed files; this one-file review does not replace the full 83-file reconciliation.
- The branch-local workflow adds a four-target Rust binary build (Linux x86_64, Windows x86_64, macOS arm64, macOS Intel), same-run artifact collection, VSIX staging/packaging, archive-path assertions, and upload of the VSIX.
- Workflow permissions are explicitly `contents: read`; concurrency cancels superseded runs. No write permission, secret, deploy, publish, signing, or release action is present in this branch-local workflow.

### Exact-head CI and artifact evidence
- Exact-head Authority Native Artifact Builds run [#45569754321](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45569754321) completed successfully at SHA `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`.
- All five jobs succeeded: four native build jobs (Linux, Windows, macOS arm64, macOS Intel) and the dependent VSIX package job. Every listed step in those jobs completed successfully, including artifact staging/upload, VSIX compilation/packaging, archive path assertions, and VSIX upload.
- Run artifacts included four target-specific native executable archives and `loco-agent-vsix-with-authority`. GitHub reported artifact archive digests in run metadata; those digests identify uploaded artifact archives, not an independently verified executable digest or signed provenance statement.
- This is packaging/build CI evidence only. It does not establish native runtime correctness, trusted-main provenance, binary signing, installation integrity, or full Rust/contract/TypeScript CI at this exact SHA.

### Findings and disposition
1. **Medium — mutable build inputs remain.** The workflow uses version tags `actions/checkout@v4`, `actions/upload-artifact@v4`, `actions/download-artifact@v4`, `actions/setup-node@v4`, `dtolnay/rust-toolchain@stable`, and an unpinned stable Rust channel. These are not immutable reviewed action/toolchain references. Existing immutable-action and toolchain pinning follow-ups remain required.
2. **Medium — build is not lockfile-enforced at this exact branch head.** The Cargo command here is `cargo build --release ...` without `--locked`. The later `ci/lock-authority-cargo-dependencies` descendant records the addition of `--locked`; do not project that descendant change onto this base branch.
3. **Medium — package assertion proves presence, not binary identity or usability.** The VSIX check asserts that four expected archive paths exist. It does not compare executable hashes to the downloaded artifacts, inspect target architecture/format, verify executable mode, or validate a signed manifest. Treat the VSIX as a CI candidate artifact, not a trusted release package. Trusted provenance verification, executable digest binding, signing and protected installation remain separate release gates.
4. **Medium — workflow path filters do not cover all packaging inputs.** The triggers watch `core/loco-core/**` and this workflow file, but not package manifest/lockfile, VSCE configuration/ignore rules, extension TypeScript, or packaging scripts. A change limited to one of those inputs will not trigger this packaging workflow. Keep this finding open until the trigger scope or a separate required packaging gate covers those inputs.
5. **Scope limitation — artifact retention is 14 days and the run is not a release.** The run uploads build and VSIX artifacts with 14-day retention; no publishing/signing or attestation verification is performed here.

### Status
- The branch-local workflow/package delta has now been rechecked at its exact head and its exact-head packaging run inspected. Record this as a reviewed sub-scope only; the parent branch remains **pending** because the full 83-file cumulative diff, inherited findings and independent security acceptance have not been completed.
- The latest live branch census remains 180 unique branch names (100 + 80). Existing exact-head register accounting remains 50 reviewed entries / 130 pending entries / 180 total; **All branches reviewed: NO.** Keep all 130 pending entries in the existing coding-review backlog. Do not count the parent branch as fully reviewed based on this one-file delta.
- No product source was modified. No PRs were merged or closed, and no branches were deleted.

### Next review task
- Continue reconciling the remaining unreviewed files in the 83-file cumulative compare, with priority on the remaining protocol/approval/adapter integration and test evidence; then verify that every compare-file entry has an explicit reviewed/not-reviewed disposition. Keep the branch pending until that reconciliation and independent review are complete.

### Change log — 2026-12-04
- Rechecked the exact first-parent workflow delta and exact-head artifact-build run #45569754321; recorded all five successful jobs, four native artifacts, VSIX archive checks, and remaining mutable-input, lockfile, path-filter and provenance limitations.
- Preserved repository-wide review accounting at 50 reviewed / 130 pending across 180 live branches. **All branches reviewed: NO.**


## Coding-review continuation — 2026-12-04 (authority protocol integration tests and decision-schema parity)

### Exact-head and scope
- Reconfirmed `build/authority-native-artifact-matrix` at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; comparison with `main` is 494 commits ahead, 49 behind, 83 changed files. The review below covers the protocol integration-test and published decision-contract subset only; it does not complete the cumulative branch review.
- Inspected `core/loco-core/tests/sidecar_stdio.rs`, `core/loco-core/src/authority_protocol_v2.rs`, `authority_protocol_v2_session.rs`, `security_decision_contract.rs`, `contracts/sidecar-stdio.schema.json`, `contracts/security-decision.schema.json`, and the corresponding Python schema tests.
- Exact-head workflow lookup again returned only Authority Native Artifact Builds run [#45569754321](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45569754321). No exact-head Rust Core Tests, Contract Validation, or TypeScript CI run was returned. The packaging workflow's green result must not be treated as execution of these tests.

### Test and contract review
- The Rust v1 integration tests exercise handshake/evaluate/shutdown correlation, pre-handshake rejection, unknown proposal fields, duplicate request IDs and oversized frames.
- The v2 integration test exercises a successful hello/register/capture/revoke/shutdown lifecycle, verifies that capture response omits file bytes and snapshot digest, and checks that capture after revocation is denied. A separate v2 test checks pre-handshake operation rejection and the read-only capability list.
- The v2 DTO/session unit tests cover request-ID grammar and uniqueness, lifecycle ordering, request budget, absolute root bounds, handle/path/byte-limit validation, unknown fields on DTO deserialization, and caller-supplied snapshot metadata rejection.
- The published `sidecar-stdio.schema.json` and its Python validator remain protocol v1-only: `protocolVersion` is fixed to `1.0`, and its `oneOf` contains only hello/evaluate/shutdown v1 message shapes. It does not describe the v2 register/capture/revoke requests and responses exercised by the Rust binary. This confirms the previously recorded high-priority v1/v2 contract drift; a separately versioned v2 schema and raw-wire validation suite are still required.
- The v2 process integration tests do not exercise raw duplicate JSON object keys or nested duplicate keys. DTO tests built from `serde_json::Value` cannot preserve duplicate-key evidence. Keep the previously recorded raw-frame duplicate-key finding open and require raw byte fixtures at the actual stdio handler boundary.

### New finding
1. **Medium — security-decision JSON Schema is more permissive than the Rust wire DTO.** `SecurityDecisionContract` in `security_decision_contract.rs` has a mandatory `message: String` field, so Rust serialization always emits it and typed deserialization would require it. In `contracts/security-decision.schema.json`, `message` is declared as a string property but is omitted from the top-level `required` array. Consequently, a consumer validating only against the published schema can accept a decision object with no message even though it does not conform to the Rust DTO. The Python test checks the example, unknown fields and digest formatting, but does not test missing required fields such as `message`. Add `message` to `required` and a regression that removes it and expects validation failure; add a cross-language fixture generated from the Rust DTO to prevent future drift.
- This is a contract-conformance defect, not evidence of an authorization bypass. The schema description itself says consumers must bind the decision to the request; schema validation alone does not establish authorization.

### Status and next task
- This pass reviewed the named protocol-test and decision-schema subset. No repository source or schema was changed in this pass; this is a review finding and required remediation, not a claimed fix.
- Keep `build/authority-native-artifact-matrix` **pending**. The full 83-file cumulative diff and inherited findings remain unclosed; no independent security approval or complete exact-head test matrix is established.
- Refreshed live branch pagination: **180 unique live branch names** (100 + 80), no duplicates. Every live branch name is represented in the existing tracker coding-review backlog; this verifies inventory coverage only, not exact-head review. Current register accounting remains **50 reviewed entries / 130 pending entries / 180 total**. **All branches reviewed: NO.** Keep all pending branches in the existing coding-review section.
- No PRs were merged or closed, no branches were deleted, and no privileged write/execute/approval capability is accepted by this review.

### Next review task
- Continue with the remaining branch-local core and cross-language conformance files not yet explicitly reconciled, prioritizing the approval-store challenge/expiry invariants and their Rust/Python/TypeScript contract tests. For the parent branch, maintain an explicit 83-path reviewed/not-reviewed ledger and do not promote its status until every path and inherited finding is dispositioned.

### Change log — 2026-12-04
- Reviewed the Rust v1/v2 stdio integration-test coverage, v2 DTO/session tests, and Rust/Python security-decision contract definitions.
- Confirmed the v1-only sidecar schema drift and added a medium contract mismatch finding: the JSON Schema omits mandatory Rust `message` from its required list.
- Reconciled 180 live branch names against the existing backlog (all names present); maintained 50 reviewed / 130 pending and **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (approval-store post-lock clock freshness)

### Exact heads and scope
- Rechecked the approval-store stack's live PR heads: PR #83 `security/rust-owned-approval-clock` at `2b19247d975ba7800ec2a030d0d94366aeaf2665`; PR #86 `security/approval-monotonic-deadlines` at `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602`; PR #89 `security/persistent-approval-retention` at `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9`; and PR #90 `security/sqlite-storage-bounds` at `3a86a7337d48167970d340e082e2d8d065655d13`. All remain open and draft.
- Re-read the complete `issue()` and `consume()` implementations at PR #90's current head, plus the monotonic deadline registry, persistent cleanup/capacity code, and existing tests. PR #90's unique storage-bound diff was previously reviewed; this pass focuses on its inherited clock/expiry path.
- PR #91's documentation branch `docs/local-storage-ipc-security-boundary` was updated to current head `e0091fc6a0b644fb9e290edbbedf71dcf45073eb`. Its new documentation-only delta was reviewed and records the same acceptance criteria. PR #91 remains open/draft.

### Confirmed blocking finding — stale time sampled before SQLite lock wait
- Both `issue()` and `consume()` sample the Rust-owned Unix clock and monotonic clock before requesting an SQLite `IMMEDIATE` transaction. The connection has a 5-second busy timeout.
- In `consume()`, if a writer holds the database lock while a challenge reaches its expiry, the consumer can wait for that lock and then validate using the earlier wall and monotonic samples. The conditional SQL update also uses the stale wall-clock timestamp. If the lock is released before the busy timeout, an actually expired challenge can pass the stale checks. This is an expiry-enforcement security gap, not only an availability concern.
- In `issue()`, the same ordering can shorten the effective TTL and make bounded persistent cleanup use an outdated wall-clock cutoff.
- Existing expiry, monotonic-deadline, concurrent-consumer and storage-limit tests do not exercise expiry occurring during the SQLite busy wait.

### Review action and required remediation
- Posted the detailed follow-up and deterministic test acceptance criteria on [PR #90 comment #7415412260](https://github.com/Veeresh-11/Loco-Agent/pull/90#issuecomment-7415412260).
- Updated `docs/security/APPROVAL_TRUST_BOUNDARY.md` on PR #91 with the post-lock sampling requirement and test plan. Exact documentation head: `e0091fc6a0b644fb9e290edbbedf71dcf45073eb`.
- Required fix: acquire the IMMEDIATE transaction before sampling either clock in both paths; derive expiry/deadline and persistent cleanup from post-lock readings; preserve SQLite-transaction → deadline-cache-mutex ordering.
- Required deterministic regression: connection A holds an IMMEDIATE transaction; connection B attempts issue/consume and a synchronization signal proves it is waiting; advance injected wall and monotonic clocks beyond the deadline; release A. Consume must fail closed, issuance TTL must begin from its post-lock sample, and clock failures after lock acquisition must roll back without partial state. Do not rely only on arbitrary sleeps.
- No source-code fix was made in this pass. The stale-time finding remains blocking and inherited across PRs #83/#86/#89/#90. Their previously recorded green CI runs do not cover this scenario. No independent security approval is claimed.

### Live branch inventory and status
- Refreshed both pages of the GitHub branch list: **180 live branches** (100 + 80), all names unique and all 180 represented in the existing tracker backlog; no missing branch names.
- Exact-head register accounting remains **50 reviewed entries / 130 pending entries / 180 total**. This is register status, not a claim that all code-bearing branches were reviewed. **All branches reviewed: NO.**
- PR #91's documentation-only head was advanced and re-reviewed at the new exact SHA above. PR #90 remains at `3a86a7337d48167970d340e082e2d8d065655d13` and pending the blocking inherited freshness fix.
- No PRs were merged or closed, and no branches were deleted.

### Next review task
- Revalidate PR #176 at its current exact head for the previously recorded trailing-line-terminator request-ID validation and independent descriptor-diagnostic continuation findings; inspect the unique delta and exact-head TypeScript/Rust/contract CI. Keep the approval-store freshness finding open until the post-lock regression and implementation are present.

### Change log — 2026-12-04
- Re-reviewed approval-store clock/expiry paths across PRs #83/#86/#89/#90 and confirmed the pre-lock sampling defect remains at PR #90's current head.
- Posted deterministic remediation/test requirements in PR #90 comment #7415412260 and updated the approval trust-boundary document on PR #91.
- Reconciled 180 live branches to the tracker backlog; maintained 50 reviewed / 130 pending and **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (PR #176 exact-head follow-up: ID validation and descriptor diagnostic)

### Exact-head review and scope
- Revalidated PR #176 at code head `36bbc51c4c6934438c18e5400d265857efc5182e`, branch `test/macos-diagnostic-c-record-fixtures`, base `fix/macos-diagnostic-probe-record-bounds-v2`. Reviewed the current TypeScript ID validator, macOS path/descriptor diagnostic, synthetic C fixture harness, workflow invocation and prior review history.
- The subsequent tracker/documentation-only commit advanced the PR head to `43402287a16e6aaa5b7f0d16db91962266c2cea7`; it changes `docs/security/MACOS_FIRMLINK_EVIDENCE.md) to record this review. The code reviewed remains unchanged from `36bbc51c...`. The new documentation delta was fetched and verified. Exact-head CI has not been rerun on the documentation-only head.

### Confirmed finding 1 — trailing line terminator accepted by TypeScript ID validator
- `src/core/rustSidecarClient.ts:isValidId()` still uses `/^[A-Za-z0-9._:-]+$/`. JavaScript's `$` can match immediately before a final line terminator; trailing LF, CR, U+2028 or U+2029 may therefore pass the parent-side check although the Rust byte/ASCII validator rejects them.
- A malformed provider ID can cause the parent to start/send a request that the child rejects, consuming the bounded sidecar restart budget and causing avoidable availability loss.
- Required: exact ASCII character validation (or explicit rejection of all line terminators) and shared TypeScript/Rust acceptance vectors for LF, CR, U+2028, U+2029 and valid boundary IDs.

### Confirmed finding 2 — path API syscall error still suppresses descriptor observation
- In `scripts/macos-firmlink-record-probe.c:print_path_api_flags()`, a nonzero `getattrlistat()` result is logged and followed by immediate return. This suppresses the independent `openat()` + `fgetattrlist()` observation even when the descriptor-based query could still succeed.
- The new helper test checks only the pure returned-flags status policy for present/omitted/malformed data; it does not exercise the syscall-error branch or prove descriptor probing occurs after that error.
- Required: preserve the path API errno, continue to the descriptor query when the path can still be opened, keep malformed returned-buffer data as a distinct early-return condition, and add an observable test seam covering syscall failure, omitted attribute and malformed buffer.

### Exact-head CI evidence
- TypeScript CI [#46564420565](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46564420565) passed Node 20/22, with 3 suites and 34 tests per matrix run.
- Rust Core Tests [#46564420777](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46564420777) passed Ubuntu, macOS and Windows. The macOS job compiled and ran the synthetic C fixtures and completed APFS fixture cleanup.
- No Contract Validation run is associated/confirmed for the reviewed code head. Passing CI does not cover the two findings above.

### Review actions and disposition
- Posted the findings, required fixes and CI evidence in [PR #176 comment #7415459064](https://github.com/Veeresh-11/Loco-Agent/pull/176#issuecomment-7415459064).
- Updated `docs/security/MACOS_FIRMLINK_EVIDENCE.md` on the PR branch. Documentation commit: `43402287a16e6aaa5b7f0d16db91962266c2cea7`; new blob: `9123d60ac4a06206629c3c30b815a068c6500966`.
- PR #176 remains open/draft. Keep it pending until both findings are corrected and exact-head CI is rerun. These diagnostic/validation findings do not establish production authorization acceptance. Issue #74 and the approval-store post-lock freshness finding remain open.

### Live branch inventory and status
- Refreshed both live branch pages: **180 branches**, **180 unique names**, no duplicates. Every live branch name is represented in the tracker backlog; no missing names.
- Exact-head register accounting remains **50 reviewed entries / 130 pending entries / 180 total**. PR #176 was already included in the reviewed count; this follow-up does not double-count it. **All branches reviewed: NO.**
- The code head `36bbc51c...` has a dated review record; the current PR head `43402287...` is documentation-only and has not received a new CI run. No PRs were merged or closed, and no branches were deleted.

### Next review task
- Keep PR #176 pending for the two fixes above. Next, recheck the approval-store remediation in PRs #83/#86/#89/#90 for a new post-lock clock-sampling implementation and deterministic lock-wait regression. If no fix has been pushed, continue the next pending exact-head branch in the existing coding-review register; do not mark the inherited expiry finding resolved.

### Change log — 2026-12-04
- Re-reviewed PR #176's TypeScript ID validator and macOS diagnostic continuation at exact code head; both prior findings remain.
- Verified exact-head TypeScript and three-platform Rust CI, posted PR comment #7415459064, and updated the corresponding macOS evidence document.
- Reconciled all 180 live branches to the tracker backlog; maintained 50 reviewed / 130 pending and **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (PR #174 live firmlink-record request/parser parity)

### Approval-store gate recheck
- Rechecked live PR heads for #83, #86, #89 and #90. They remain at `2b19247d975ba7800ec2a030d0d94366aeaf2665`, `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602`, `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9` and `3a86a7337d48167970d340e082e2d8d065655d13`, respectively. No new post-lock clock-sampling implementation or deterministic lock-wait regression was present. Keep the inherited expiry finding open.

### Next pending branch reviewed — PR #174
- Selected the next pending branch in the tracker backlog: `fix/macos-diagnostic-probe-record-bounds`, exact head `8efafe468260b6a9edfa54132a2225b117cd3c57`, PR #174, base `262194542fba081285a1b2ffbdde209c14d2fd65`.
- Reviewed its complete one-file C parser diff and resulting `scripts/macos-firmlink-record-probe.c`, including `get_reference_range`, `dump_record`, the `getattrlistbulk` attribute request and the parser invocation/cursor logic.
- **Blocking functional finding:** `dump_record()` requires `returned.forkattr & ATTR_CMNEXT_NOFIRMLINKPATH` and parses that fork-attribute payload. But `main()` initializes only `attrs.commonattr` (`ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME | ATTR_CMN_FLAGS | ATTR_CMN_ERROR`) and never sets `attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH` before `getattrlistbulk()`. The live kernel request therefore does not ask for the required payload, so returned records cannot satisfy the parser's mandatory check and the diagnostic will reject its actual records rather than produce the intended evidence.
- Required: request `ATTR_CMNEXT_NOFIRMLINKPATH` through `attrs.forkattr`; add request-construction regression asserting both common/fork bitmaps; retain strict parser requirement; verify on macOS that the real syscall returns the requested fork attribute and the probe emits records. Synthetic parser fixtures alone do not prove request construction.
- Posted the finding and remediation criteria in [PR #174 comment #7415513042](https://github.com/Veeresh-11/Loco-Agent/pull/174#issuecomment-7415513042). The PR has no separate evidence document at the checked path; this finding is recorded in the canonical tracker and PR review comment.
- Exact-head workflow lookup for `8efafe468260b6a9edfa54132a2225b117cd3c57` returned no associated run. No CI pass is claimed. PR #174 remains open/draft; this is implementation-author scoped review, not independent security approval.

### Live branch inventory and coding-review status
- Refreshed both GitHub branch pages: **180 live branches**, **180 unique names**, no duplicates. All live branch names remain represented in the existing coding-review backlog.
- The exact-head backlog row for `fix/macos-diagnostic-probe-record-bounds` is changed from unreviewed to **reviewed at exact head / blocked pending remediation**. Register accounting is now **51 reviewed entries / 129 pending entries / 180 total**. **All branches reviewed: NO.**
- PR #174 was not merged or closed. No branches were deleted. The approval-store expiry finding, PR #176's two findings, and issue #74 remain open.

### Next review task
- Continue the pending backlog in dependency order. Recheck PR #175's current exact head and request/parser consistency after the #174 finding; verify any remediation and exact-head macOS CI. Do not count PR #175 as independently accepted based only on author comments. Keep the approval-store expiry finding open until its post-lock implementation and deterministic regression are present.

### Change log — 2026-12-04
- Rechecked approval-store PR heads #83/#86/#89/#90; no post-lock expiry remediation found.
- Reviewed PR #174 exact head, identified the missing fork-attribute request, posted comment #7415513042 and updated its exact-head backlog status.
- Reconciled 180 live branches; updated register accounting to 51 reviewed / 129 pending and **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (PR #175 exact-head request/parser parity follow-up)

### Exact-head review
- Reopened the tracker and selected its next task: recheck PR #175 at exact head `53d9285c7b1410431c095b786f9e1434473ef6c9`, branch `fix/macos-diagnostic-probe-record-bounds-v2`, base `c3f35dae2c628ff795869f7c62f26fb38913de2f`.
- Compared PR #175 with the prior PR #174 finding. PR #175 now sets `attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH` and passes `FSOPT_ATTR_CMN_EXTENDED` to `getattrlistbulk()`. The required `returned.forkattr` parser check is therefore consistent with the live request construction. The #174 finding remains valid at #174's own exact head; the descendant correction must not be projected onto #174.
- Rechecked the complete C parser/request call path and the `print_path_api_flags()` path/descriptor diagnostic. No new distinct parser/request mismatch was established. The path API still returns immediately on `getattrlistat()` syscall failure, suppressing independent `openat()` + `fgetattrlist()` observation; this inherited diagnostic continuation finding is already recorded against #176 and remains open there.

### Exact-head validation and disposition
- Rust Core Tests run [#46455375665](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46455375665) passed all three jobs: Ubuntu, macOS and Windows.
- This matrix does not establish native runtime execution of the standalone macOS probe, independent security approval, same-volume nested-firmlink evidence, or resolution of issue #74's `SF_FIRMLINK` / `SF_NOUNLINK` semantics.
- Posted exact-head follow-up in [PR #175 comment #7415549870](https://github.com/Veeresh-11/Loco-Agent/pull/175#issuecomment-7415549870). PR #175 remains open/draft; no merge or closure action taken.

### Live branch inventory and coding-review status
- Refreshed both GitHub branch pages: **180 live branches**, **180 unique names** (100 + 80), no duplicates. Every live branch name is represented in the existing coding-review backlog; no missing names.
- Updated the exact-head backlog row for `fix/macos-diagnostic-probe-record-bounds-v2` from pending to reviewed. Accounting is now **52 reviewed entries / 128 pending entries / 180 total**. **All branches reviewed: NO.** The remaining 128 pending branches remain listed in the coding-review register; branch inventory is not a substitute for code review.
- PR #175 and #174 remain open/draft; PR #176's ID-validation and descriptor-continuation findings remain open. No branches were deleted and no PRs were merged/closed.

### Next review task
- Continue with the next pending native filesystem branch, `test/macos-openat-resolve-beneath-firmlink` at recorded head `9786b155d7716fdf9699fd86fc593f4b90307d2e`. Reconfirm its live head and dependency/base, inspect the exact unique diff and whether `RESOLVE_BENEATH` is actually enforced on every relevant open path, then verify exact-head macOS CI. Keep issue #74 and independent native review open.

### Change log — 2026-12-04
- Revalidated PR #175 request/parser parity against the #174 finding and verified exact-head three-platform Rust CI.
- Posted follow-up comment #7415549870 and updated the exact-head backlog row.
- Reconciled 180 live branches and updated accounting to 52 reviewed / 128 pending; **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (PR #108 nested firmlink preflight exact-head review)

### Exact-head review
- Reopened the tracker and reviewed PR #108 at exact head `db225ce9e29b73d92afd095b7b028d2fa45f29d8`, branch `test/macos-nested-firmlink-preflight`, base `677e9bf2859102df37141d3aca4e734ef51a62d1`. Compared it with PR #173 exact head `9e36e45b46f4becf4e84fb18d3a465ce84a26257` and inspected the production adapter call order.
- Rust test enumerates OS-provided `/usr/share/firmlinks` entries below `/System/Library`, opens each parent and requires `preflight_entry_path()` to return `FirmlinkBoundary`. This is materially the same direct-helper assertion as PR #173, with the added native C probe and security-note update.
- In production `capture()`, `preflight_entry_path()` is called immediately before each descendant-directory `openat` and before the final-file `openat`. The test itself calls the helper directly, however; it does not execute `capture()` or instrument `openat`/content reads. Therefore the evidence supports direct preflight rejection and confirms the helper is in the pre-open production sequence, but is not an end-to-end no-open/no-read proof. The PR claim should remain scoped accordingly.
- The native C probe independently uses `getattrlistbulk` with `ATTR_CMNEXT_NOFIRMLINKPATH`, validates returned record/name/path-reference bounds and compares the returned no-firmlink path with the mapped Data-volume target. This is supplementary native metadata evidence, not a test of the Rust capture boundary.
- No new actionable defect was established in this scoped test/probe review. No same-volume synthetic-firmlink claim is made. Issue #74 and independent native security review remain unresolved.

### Exact-head validation and review action
- Rust Core Tests [#45347343947](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45347343947) passed Windows, Ubuntu and macOS jobs.
- Contract Validation [#45347343935](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45347343935) passed.
- The macOS job's native firmlink metadata probe and nested APFS fixture/boundary checks passed, per the exact-head validation record. This is hosted-runner evidence, not a general atomic confinement guarantee or independent security approval.
- Posted scoped review result and limitations in [PR #108 comment #7415632852](https://github.com/Veeresh-11/Loco-Agent/pull/108#issuecomment-7415632852). PR #108 remains draft/open and stacked; no merge/closure action taken.

### Live branch inventory and coding-review status
- Refreshed both GitHub branch pages: **180 live branches**, **180 unique names** (100 + 80), no duplicates.
- The exact-head backlog row for `test/macos-nested-firmlink-preflight` is now marked reviewed. Register accounting is **53 reviewed entries / 127 pending entries / 180 total**. **All branches reviewed: NO.** All live branch names remain represented in the coding-review backlog.
- No PRs were merged or closed and no branches were deleted. Issue #74, inherited dependency findings and independent native review remain open.

### Next review task
- Review `test/macos-openat-resolve-beneath-firmlink` at recorded head `9786b155d7716fdf9699fd86fc593f4b90307d2e`; reconfirm the live head/base and inspect whether `RESOLVE_BENEATH` is enforced on every relevant open path, then verify exact-head macOS CI.

### Change log — 2026-12-04
- Reviewed PR #108 exact head against PR #173, inspected production preflight/open ordering and native C probe, and recorded the limitation that the Rust regression does not instrument capture's no-open/no-read boundary.
- Verified exact-head Rust Core Tests and Contract Validation; posted PR comment #7415632852.
- Reconciled 180 live branches and updated accounting to 53 reviewed / 127 pending; **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (approval-store post-lock clock revalidation)

### Exact-head source review
- Reopened the canonical tracker on `docs/project-progress-tracker` and rechecked PRs #83, #86, #89 and #90. PR #90 is open/draft at head `3a86a7337d48167970d340e082e2d8d065655d13`, based on PR #89 head `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9`; PR #89 is based on PR #86 head `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602`. The source file reviewed is `core/loco-core/src/approval_store.rs` (blob `f025c6fe5d22aaaa3f19a5d388451b698445c381`).
- Confirmed both `issue()` and `consume()` call `now_unix_seconds()` and `monotonic_now()` before acquiring `TransactionBehavior::Immediate`. PR #90 configures a 5-second busy timeout. This preserves the known stale-time window while SQLite waits for a write reservation.
- In `consume()`, a lock holder can keep the operation waiting while the challenge expires; after the lock becomes available, the code checks the earlier wall/monotonic samples and supplies the earlier wall value to the conditional UPDATE. This can allow a challenge that is expired at the time of actual consumption to pass stale checks. In `issue()`, pre-lock samples similarly shorten the challenge TTL and make persistent-pruning cutoff stale.
- Existing concurrent-consumer tests prove single consumption, but not time passing during a lock wait. No explicit busy-handler/test handshake or post-lock clock sampling regression was found in the current stack.

### Review finding and remediation requirements
- Reconfirmed the blocking finding previously posted in [PR #90 comment #7415412260](https://github.com/Veeresh-11/Loco-Agent/pull/90#issuecomment-7415412260). No duplicate PR comment was posted.
- Required fix: begin the IMMEDIATE transaction first, then sample wall and monotonic clocks; calculate issue expiry/deadline and persistent-pruning cutoff after lock acquisition; consume using fresh post-lock values. Preserve the database-transaction → deadline-cache-mutex ordering.
- Required deterministic tests: connection A holds IMMEDIATE; connection B begins issue/consume and signals that its SQLite busy handler is waiting; advance injected clocks past the deadline; release A; assert consume rejects and leaves the challenge unconsumed, and issue starts its TTL only after the wait. Verify clock errors after lock acquisition roll back without a database row or deadline-cache entry. Avoid sleep-only synchronization.
- Historical exact-head runs for PR #90: Contract Validation #45327152699 and Rust Core Tests #45327152665 passed. These predate the missing regression and cannot satisfy this finding. PR #90 formal review submissions and inline review threads are empty; this author-side review is not independent security approval.

### Branch inventory and coding-review status
- Refreshed the live branch pagination: **180 unique branches** (100 + 80). The tracker currently says 52 reviewed / 128 pending, but a fully reconciled exact-head branch register was not independently reconstructed from the tracker body in this pass; preserve its conservative register count rather than incrementing based solely on this repeated review. **All branches reviewed: NO.**
- No PRs were merged or closed and no branches were deleted. PRs #83/#86/#89/#90 remain open/draft; issue #74 and independent native security review remain open.

### Next task
- Implement the post-lock time-sampling correction and deterministic two-connection regression on the approval-store stack, then run exact-head Rust Core Tests and Contract Validation. Do not advance privileged approval integration or merge the stack until this finding is fixed and independently reviewed.

### Change log — 2026-12-04
- Re-fetched current PR #90 source and verified the pre-lock sampling order remains unchanged; documented the stale expiry/cutoff consequences and required deterministic test design in the approval trust-boundary document.
- Reconciled the live branch count at 180; retained conservative review accounting (52 reviewed / 128 pending) and **All branches reviewed: NO**. No PRs or branches were cleaned up.


## Coding-review continuation — 2026-12-04 (approval-store post-lock implementation and CI feedback; PR #143 branch review)

### Approval-store implementation update
- Implemented on PR #90 branch `security/sqlite-storage-bounds`. The current exact head is `61330e6564e6067a56bfd0ff582dffefc72d6c9d` (two commits after the previously reviewed head `3a86a7337d48167970d340e082e2d8d065655d13`).
- `issue()` now acquires the SQLite IMMEDIATE transaction and validates the active process epoch before sampling Unix and monotonic clocks. Expiry, monotonic deadline and persistent-retention cutoff are derived from post-lock samples. `consume()` likewise acquires the IMMEDIATE transaction and validates the epoch before obtaining current wall/monotonic time and reading challenge state. The transaction → deadline-cache mutex ordering is retained.
- Added deterministic two-connection/file-backed regressions. They install a test busy-handler callback, signal when SQLite is blocked on the writer lock, advance both injected clocks while blocked, release the lock, then assert that consumption rejects an expired challenge and issuance's wall/monotonic TTL begins after the wait. Added an issuance clock-failure rollback/no-row regression.
- First CI attempt at intermediate head `584b19b55c859ddcd46ea0d329bf291526dd3bfb`: Contract Validation #47366175399 failed and Rust Core Tests #47366175453 was cancelled after compilation failed. Compiler findings were (1) rusqlite `busy_handler` accepts a function pointer, not a capturing closure; (2) the lock-holder store binding needed to be mutable. Corrected by using a static test-only callback with a synchronized global hook and making the lock-holder store mutable. These are test harness fixes, not product-code failures.
- New exact-head workflows are now running for `61330e6564e6067a56bfd0ff582dffefc72d6c9d`: Contract Validation #47366482266 and Rust Core Tests #47366482273. Their final results are pending at this tracker update; do not claim green CI or resolve the inherited finding until both finish and all platform jobs pass.
- PR #90 remains open/draft. No merge, branch deletion or PR closure was performed.

### Next pending branch reviewed — `ci/pin-authority-workflow-actions` / PR #143
- Confirmed live PR #143 head `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`, base `security/authority-build-provenance-attestations` at `171f3c3d4197b463135baf8fd0b018c39a2d3ec5`; this matches the branch-register SHA.
- Reviewed the complete unique workflow patch and current workflow. All six third-party action references (checkout, rust-toolchain, upload/download-artifact, setup-node, attest-build-provenance) are immutable 40-character commit SHAs. Exact-head workflow run #45589239943 passed the four native build jobs and VSIX packaging/archive membership checks; trusted-main attestation was skipped on the PR event as expected.
- Confirmed inherited limitations already recorded in PR #143 comment #6075911378: the pinned rust-toolchain action still defaults to moving `stable` (compiler version not pinned; tracked separately by #152), and this branch's checkout steps retain credentials by default. Descendant PR #145 adds `persist-credentials: false` to all three checkout steps and bootstraps the validator checkout. The descendant's regex-only `uses:` scan can miss valid YAML forms such as quoted keys and flow-style step mappings; this finding is already recorded in PR #145 comment #6075946519. This review adds no duplicate comment.
- Marked the exact #143 branch head reviewed; acceptance remains blocked by inherited workflow-hardening and independent source/dependency review requirements.

### Live branch inventory and coding-review status
- Refetched both branch pages: **180 live branches, 180 unique names** (100 + 80). Reconciled the names against the 180-row exact-head register: **0 missing names and 0 stale names**. The register's prior counts were 55 reviewed / 125 pending; marking #143 reviewed while moving PR #90's changed head back to pending exact-head review keeps the totals at **55 reviewed / 125 pending / 180 total**. **All branches reviewed: NO.**
- `build/authority-native-artifact-matrix` remains pending as a complete branch review despite multiple scoped reviews; do not promote it based on partial file coverage. The next pending branch in register order is `ci/pin-rust-toolchain-version` at recorded SHA `d2a574aaf3446a092c2106a082cbf166ea6c963a`.
- All branch names are represented, but 125 branch heads still lack a qualifying complete exact-head review entry. No PRs were merged/closed and no branches deleted.

### Next task
- Wait for both new PR #90 exact-head CI workflows; inspect full logs and fix any test failures. Re-run CI until Rust Core Tests and Contract Validation pass at the same head.
- Then continue the exact-head backlog with `ci/pin-rust-toolchain-version`, reconfirm its live PR/head/base, inspect toolchain action pin and compiler-version determinism, and record any inherited action-validator findings. Keep PR #90 blocked until post-lock tests pass and an independent review is obtained.

### Change log — 2026-12-04
- Implemented post-lock sampling and deterministic two-connection regressions; corrected the initial busy-handler callback compilation failure and recorded both failed intermediate CI and current pending exact-head CI.
- Completed exact-head review of PR #143 and reconciled 180 live branch names to the 180-row register; maintained 55 reviewed / 125 pending and **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (PR #90 matrix progress and PR #152 toolchain-pin review)

### PR #90 exact-head validation progress
- Current code head remains `61330e6564e6067a56bfd0ff582dffefc72d6c9d`.
- Contract Validation #47366482266 completed **successfully**, including schema/example validation, TypeScript digest vectors and `cargo test --manifest-path core/loco-core/Cargo.toml`.
- Rust Core Tests #47366482273: Ubuntu completed successfully (including core unit tests, Linux bind-mount and distinct-filesystem mount-boundary checks); Windows completed successfully (including core unit tests and real NTFS mounted-volume boundary); macOS remained queued at the time of this check. The workflow is not yet complete, so no full matrix pass is claimed.
- Keep the PR #90 register row at **implementation updated; exact-head review and CI pending** until macOS completes and the exact-head source/tests receive the final review. The original lock-wait expiry finding remains open pending full validation and independent review.

### Next pending branch reviewed — `ci/pin-rust-toolchain-version` / PR #152
- Confirmed PR #152 head `d2a574aaf3446a092c2106a082cbf166ea6c963a`, base PR #145 head `e439dd86ae40aed01cf348bc32bc051bef7a74f6`; one changed workflow file, three additions/two deletions.
- Reviewed the exact unique diff and current workflow. The action itself remains pinned to immutable commit `39008827e6b4319a349e9a42dfc90579dd25f1ca`; explicit `toolchain: 1.100.0` is passed to the action, so the Rust compiler is no longer selected from moving `stable`.
- Exact-head Authority Native Artifact Builds run #45592636656 passed immutable-action validation, all four native target build/stage/upload jobs, VSIX packaging and embedded executable archive-membership checks. Trusted-main attestation was skipped on the PR event as designed.
- No PR-local defect was established in this narrow compiler-pin change. Limitations: compiler pin does not pin hosted runner images, linker/SDK, crates.io resolution or all build inputs. Neither root `Cargo.lock` nor `core/loco-core/Cargo.lock` exists at this head; Cargo resolved dependencies dynamically. Descendant PR #153 is the lockfile/locked-build follow-up. The PR inherits the PR #145 regex-only action validator finding (quoted YAML keys and flow-style step mappings can evade its scan), which this PR does not resolve. Existing scoped review comment #6076069150 was verified; no duplicate comment posted.
- Marked PR #152 branch reviewed at its exact recorded head; keep PR #152 draft pending lockfile integration, inherited validator fix and independent review.

### Live branch inventory and review status
- The current live census remains **180 branches / 180 unique names**; exact-name reconciliation against the 180-row register remains **0 missing / 0 stale**.
- Exact-head accounting is now **56 reviewed / 124 pending / 180 total**: PR #143 and PR #152 are reviewed at their recorded heads; PR #90's changed code head remains pending exact-head review/complete CI. **All branches reviewed: NO.**
- `build/authority-native-artifact-matrix` remains the first pending register entry because its many existing reviews are scoped subsets, not a complete review of the 83-file unique branch delta. The next task order must not skip its remaining unreviewed paths merely because later branch-specific PRs have scoped review records.
- No PRs merged/closed and no branches deleted.

### Next task
- Recheck PR #90's macOS job and complete exact-head Rust Core Tests #47366482273. If macOS passes, perform a final exact-head diff/test review and update the trust-boundary document and tracker with the complete matrix result. If it fails, fix the specific failure and rerun the exact head.
- Then resume the large pending `build/authority-native-artifact-matrix` branch's explicit 83-path ledger, selecting only the next genuinely unreviewed paths and maintaining reviewed/not-reviewed coverage. Do not mark the branch complete until every unique path and inherited finding has a disposition.

### Change log — 2026-12-04
- Recorded successful PR #90 Contract Validation and Ubuntu/Windows Rust jobs; macOS remained queued.
- Completed exact-head PR #152 compiler-pin review and updated its branch-register status.
- Reconciled all 180 live branch names to the 180-row register; updated counts to 56 reviewed / 124 pending; **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (patch parser and workspace snapshot boundary)

### Exact-head and scope
- Reconfirmed PR #140 / branch `build/authority-native-artifact-matrix` at code head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`, base `docs/protocol-v2-production-integration-gap`. The full cumulative comparison against `main` remains 83 changed paths (494 commits ahead / 49 behind at the reviewed code head); the branch's documentation-only follow-up commit below does not close the 83-path review.
- Inspected previously unrecorded paths `core/loco-core/src/patch_validation.rs`, `workspace_fs.rs`, `workspace_snapshot.rs`, `approval_clock.rs`, and `contracts/action-proposal.schema.json`; also checked `lib.rs` module export and the relevant test coverage.
- The code files were reviewed at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`. Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` on the same branch to commit `a4ab5fd9517a1f1bbd3b8582d63ea8656f6ff897` to preserve the review result. That documentation-only head has not been given a new exact-head CI claim.

### Findings and disposition
1. **Medium — unified-diff hunk offsets are not parsed or validated.** In `patch_validation.rs`, `range_count()` strips either a '-' or '+' and parses only the count after a comma; it discards the start offset and does not enforce the old/new sign. A malformed header such as `@@ -not-a-number,1 +also-not-a-number,1 @@` can pass the range-count stage with a one-deletion/one-addition body. Existing tests cover count mismatch and invalid body lines, but not malformed/overflow offsets, wrong signs or malformed delimiters. Required follow-up: parse the complete bounded hunk grammar and add adversarial fixtures. This is a parser-correctness finding, **not a demonstrated authorization bypass**; this module explicitly provides no patch-application or write API.
2. **Medium — proposal schema and Rust validator disagree on the target digest.** `contracts/action-proposal.schema.json` does not list `expectedTargetSha256` as required for `proposePatch`, while `validate_patch_proposal()` returns `MissingExpectedDigest` when it is absent. Add a schema/test requirement or deliberately align the Rust contract if optional digest is intended. Current schema-only validation can accept a proposal the Rust validator rejects.
3. **Existing blocking production gap — workspace read uses a path-based validate/metadata/open sequence.** `workspace_fs.rs` calls path validation, then metadata, then opens by path. A concurrent namespace substitution can race these steps. The module explicitly documents this TOCTOU risk and says it is not wired into execution; do not treat it as a production-safe acquisition primitive.
4. **Scope/contract limitation — snapshot and clock helpers do not establish secure acquisition or cross-restart freshness.** `workspace_snapshot.rs` validates metadata shape and binding equality only and explicitly disclaims acquisition/freshness proof. `approval_clock.rs` detects backward wall time only within this process; its comments disclaim cross-process/machine rollback detection. These require the native adapter and persistent process-epoch controls already tracked elsewhere.

### Validation and status
- Source-level review only. No runtime source was changed; no local build/test execution was available in this review pass. Existing unit tests were inspected but are not claimed as newly run.
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` at commit `a4ab5fd9517a1f1bbd3b8582d63ea8656f6ff897` with the findings and guardrails.
- Keep `build/authority-native-artifact-matrix` **pending**. This is another scoped portion of the 83-path ledger, not a complete branch review or independent security approval. No privileged writes, patch application, command execution, or approval grant may be enabled.

### Live branch inventory and coding-review status
- Reconciled the two live branch-search pages: **180 unique live branch names** (100 + 80). The tracker retains one register entry for each live branch; name coverage is not equivalent to reviewing each exact head.
- Exact-head review accounting remains **56 reviewed / 124 pending / 180 total**. The parent `build/authority-native-artifact-matrix` remains pending because its 83-path ledger is incomplete. **All branches reviewed: NO.**
- No PRs were merged or closed, and no branches were deleted.

### Next task
- Continue the `build/authority-native-artifact-matrix` 83-path ledger from the remaining unreviewed core/native adapter and cross-language contract paths. Record an explicit disposition for each path, reconcile inherited findings and exact-head CI, and keep the parent pending until the full compare is reviewed. Separately, poll the retried PR #90 macOS Rust Core Tests job before closing its CI gate.

### Change log — 2026-12-04
- Reviewed patch-validation grammar, workspace path-read race boundary, snapshot contract and process-local approval clock; recorded two medium contract/parser findings and preserved existing TOCTOU/cross-restart limitations.
- Updated controlled-write security documentation; retained repository-wide review counts at 56 reviewed / 124 pending across 180 branches. **All branches reviewed: NO.**


## PR #90 exact-head CI retry update — 2026-12-04

- The original Rust Core Tests run #47366482273 had Ubuntu and Windows success but its macOS job was cancelled; no macOS failure log was available from the cancelled job. Contract Validation #47366482266 remains successful.
- Re-ran only the cancelled macOS job using GitHub Actions job retry. The new attempt is job **145180798203**; it is currently **queued**. The new Ubuntu job **145180799961** and Windows job **145180802023** are already successful. Overall Rust Core Tests run #47366482273 is queued pending macOS.
- PR #90 remains open/draft at code head `61330e6564e6067a56bfd0ff582dffefc72d6c9d`. Do not mark the post-lock remediation gate complete until the retried macOS job succeeds and the exact-head diff/test review is finished.
- This retry does not change the branch-review accounting: **56 reviewed / 124 pending / 180 total**; **All branches reviewed: NO.**


## Coding-review continuation — 2026-12-04 (workspace factory, registry and snapshot payload)

### Exact-head and scope
- Reconciled both live branch-search pages again: **180 live names / 180 unique**, with **180 register rows**, **0 missing** and **0 stale** branch names.
- Continued the first pending code-bearing branch, `build/authority-native-artifact-matrix`, at code head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`. The latest branch head is now `4f89d04a24e130f8990eacbb9e850f21720623b3` due only to the review-documentation commit; no runtime code changed in that commit. Compare against main still contains the same 83 changed paths (the commit count advanced by one documentation-only commit).
- Reviewed `workspace_factory.rs`, `workspace_registry.rs`, `snapshot_payload.rs`, `canonical_snapshot_digest.rs`, `portable_path.rs`, and `authority_protocol_v2.rs` capture/register validation. Blob SHAs and full dispositions are recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md`.

### Findings and disposition
1. **Medium — capture relative path lacks an explicit byte-length ceiling.** The v2 capture DTO validates lexical grammar but does not bound `relative_path.len()`; `SnapshotCaptureRequest::new()` clones it without a per-field cap. The overall stdio frame is bounded, so input is not unlimited, but a near-frame-limit path can still cause large parsing/validation/allocation work before OS rejection. Add a shared documented path-byte cap, enforce it before cloning/native calls, align schema/TypeScript semantics, and test max/max+1.
2. **Reviewed controls — no new bypass confirmed in factory/registry/payload/digest helpers.** The factory dispatches only to retained-handle platform adapters; the registry caps at 16, uses 256-bit random process-local handles, limits collision attempts, and supports revocation; payload validation enforces the 10 MiB capture cap and byte-length/digest agreement; canonical snapshot digest is domain-separated and covers the security-relevant fields; portable path validation rejects ambiguous and platform-reserved forms. These are not substitutes for OS acquisition guarantees or approval.
3. **Integration guardrail — registry synchronization assumes serial stdio processing.** The code explicitly documents no internal locking. Any future concurrent request handling must add synchronization and per-workspace capture serialization before sharing this registry.
4. **Existing limitations remain:** snapshot helper does not prove secure acquisition; handles are not authentication; workspace factory/registry do not authorize writes or commands; native adapter TOCTOU/freshness claims require their own evidence.

### Validation and status
- Source review only. No runtime source was changed and no test execution is newly claimed in this pass.
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` at commit `4f89d04a24e130f8990eacbb9e850f21720623b3`.
- Keep the parent branch **pending**; this is another scoped part of its 83-path ledger, not full review or independent security acceptance. No PRs were merged/closed and no branches deleted.

### Live branch review accounting
- Live branch inventory: **180 unique names**; exact-name register coverage: **180 rows, 0 missing, 0 stale**.
- Exact-head branch-review accounting remains **56 reviewed / 124 pending / 180 total**. The parent `build/authority-native-artifact-matrix` remains pending. **All branches reviewed: NO.**
- Inventory completeness is not equivalent to review completion; pending branch names remain in the existing coding-review backlog.

### Next task
- Continue the same 83-path ledger with the next unreviewed native acquisition implementation, prioritizing `linux_snapshot_adapter.rs` and its adversarial boundary tests, then reconcile platform-specific behavior against the recorded CI evidence. Keep the parent pending until every path and inherited finding has an explicit disposition.
- Separately, continue polling PR #90 macOS retry job `145180798203`; its Rust Core Tests run remains queued until macOS completes.

### Change log — 2026-12-04
- Reviewed workspace factory/registry/snapshot payload, canonical binding digest, portable path rules and v2 capture DTO; recorded the missing relative-path byte ceiling and confirmed key documented scope limitations.
- Updated controlled-write review document and tracker; retained **56 reviewed / 124 pending / 180 total**, with **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (Linux snapshot adapter and adversarial boundary tests)

### Exact-head, branch census and scope
- Re-fetched PR #140: still open/draft, base docs/protocol-v2-production-integration-gap, latest branch head before this documentation update 4f89d04a24e130f8990eacbb9e850f21720623b3. Reviewed Linux adapter source blob e3acc33691f9a7997e8228c2da4ed9b754f2ba8d plus snapshot payload, portable path and crate dependency declarations.
- Reviewed the adapter's retained-root acquisition, openat2 resolution flags, bounded read, file-type/link-count checks, before/after metadata comparison, captured-byte digest construction and in-file adversarial tests.
- Reconciled both live branch-search pages: **180 names / 180 unique** (100 + 80); the tracker still has **180 register rows**, with **0 missing / 0 stale** names. Exact-head review accounting remains **56 reviewed / 124 pending / 180 total**. **All branches reviewed: NO.** This source review does not convert the parent branch into a fully reviewed branch.
- The Linux adapter is a scoped review within the existing 83-path PR #140 ledger. No branch was newly counted as fully reviewed; no branch names were omitted from the pending backlog.

### Finding and disposition
1. **Medium — no filesystem-type admission for the retained Linux workspace root.** LinuxWorkspaceSnapshotAdapter::new() checks that the opened root is a directory and that its device/inode match the canonical diagnostic path, but does not inspect the filesystem type or enforce a tested support policy. RESOLVE_NO_XDEV in capture prevents crossing mount points below the root; it does not restrict the filesystem hosting the root itself. The adapter can therefore accept unverified root filesystems (for example network, FUSE or overlay implementations) whose identity, timestamp/cache-coherency and mutation semantics have not been validated for this design. Define a supported kernel/filesystem matrix, inspect the filesystem through the retained root handle, and fail closed or explicitly constrain callers to a documented allowlist; add positive/negative tests for each admitted/rejected type. This is a support-boundary/assurance gap, **not a demonstrated path escape or authorization bypass**.
2. **Reviewed controls:** root open uses NO_SYMLINKS | NO_MAGICLINKS; capture is retained-handle-relative with BENEATH | NO_SYMLINKS | NO_MAGICLINKS | NO_XDEV; non-regular files, hard links, oversized files, short/extra reads and detectable before/after metadata changes fail closed. Tests inspected cover symlinked/non-directory roots, retained-root path replacement, regular/empty files, symlink/traversal, missing targets, hard links, FIFO nonblocking rejection, size boundaries, atomic replacement stress, intermediate-directory symlink-swap stress and mount-boundary fixtures.
3. **Test caveat:** the direct in-process bind-mount test returns early when the runner lacks mount permission. The dedicated ignored CI fixtures must be explicitly invoked with their prepared environment; a permission-skipped test is not evidence that the mount assertion ran. Metadata-before/after comparison is best-effort and is not an atomic snapshot guarantee on every filesystem.
4. **Prior finding remains open:** SnapshotCaptureRequest::new() still has no explicit relative-path byte ceiling before cloning; align the shared protocol/schema/TypeScript boundary and add max/max+1 tests.

### Validation and status
- Exact-head Authority Native Artifact Builds run [#47373835017](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47373835017) completed successfully for Linux x86_64, Windows x86_64, macOS arm64 and macOS Intel release builds, artifact uploads, VSIX packaging and archive-membership assertions.
- This workflow did **not** execute Rust unit/adversarial tests or Contract Validation. Do not mark the Linux adapter test gate complete. Require Rust Core Tests and Contract Validation on the current PR head, including applicable Linux bind-mount and distinct-filesystem fixtures.
- Updated docs/security/CONTROLLED_WRITE_DESIGN.md in commits 4c4efbb3c2ad6277979cda253b1c0fc6de44d464 and 02eaf7bb88f94dbb275450612620379fd3ec2050 (the latter clarifies the review/commit sequence). Posted the scoped finding and CI limitation to PR #140 in comment #7417694601. The current PR #140 head is 02eaf7bb88f94dbb275450612620379fd3ec2050; these are documentation-only commits and no runtime source changed.
- PR #140 remains open/draft. No source fix was made in this review pass; no merge, closure, branch deletion, production filesystem claim or privileged capability activation.

### PR #90 retry reconciliation
- Rechecked the retried macOS job 145180798203: it had ended as cancelled. Requested another single-job retry; GitHub accepted the retry and the Rust Core Tests run #47366482273 is now **queued**. Contract Validation #47366482266 remains successful; Ubuntu and Windows jobs were successful in the preceding attempt. Do not mark PR #90's exact-head matrix complete until the current retry succeeds and the final source/test review is recorded.

### Live branch review status and next task
- **All branches reviewed: NO.** Exact-head review coverage remains **56 reviewed / 124 pending / 180 total**; all 180 live branch names are present in the register, but 124 branch heads still lack a qualifying complete review. The build/authority-native-artifact-matrix branch remains pending because the 83-path ledger and accumulated findings are not complete.
- Next: continue the parent 83-path ledger with the remaining cross-language capture/approval integration and exact-head test evidence; separately poll PR #90 run #47366482273's macOS retry. Do not merge/close PRs or delete branches until all implementation TODOs, independent review and secondary audit gates are complete.

### Change log — 2026-12-04
- Reviewed Linux snapshot adapter and adversarial tests; recorded the missing retained-root filesystem admission policy and clarified mount-test/metadata-race evidence limits.
- Updated the controlled-write security document and branch register; live census remains 180 unique names and review accounting remains 56 reviewed / 124 pending. **All branches reviewed: NO.**


## Coding-review continuation — 2026-12-04 (approval-store and capture-to-approval integration)

### Exact-head scope
- Reopened this tracker and continued the first pending code-bearing branch, build/authority-native-artifact-matrix. Reviewed approval_store.rs, approval_binding.rs, authority_protocol_v2.rs, the v2 binary handler, security_decision_contract.rs, sidecar_stdio.rs, the TypeScript sidecar client/tests and security-decision JSON Schema. Exact blob IDs and detailed findings are recorded in docs/security/CONTROLLED_WRITE_DESIGN.md.
- Current PR #140 remains open/draft. This review update advances its documentation-only head to a9b540bb7244bec518afaea20ed0f290958bd6a6; no runtime code changed. The parent 83-path source ledger remains incomplete.
- The current live branch census still returns 180 unique branch names across two pages (100 + 80). The register contains 180 unique rows, with 0 missing and 0 stale names. Exact-head review accounting remains 56 reviewed / 124 pending / 180 total. **All branches reviewed: NO.**

### Findings and dispositions
1. **High — parent branch approval expiry uses pre-lock clock samples.** Both issue() and consume() sample wall and monotonic clocks before acquiring SQLite's IMMEDIATE transaction. A lock wait can therefore make issue TTL/retention cutoff stale and allow consume to check expiry using pre-wait timestamps. PR #90 contains a separate post-lock correction, but that correction is not present in this parent branch blob. Require integration of the fix and deterministic two-connection lock-wait plus clock-failure rollback tests at the accepted parent head.
2. **High integration blocker — protocol v2 capture is not connected to approval.** The v2 handler captures through the workspace registry, reads byte length, and drops the trusted CapturedWorkspaceSnapshot. It never calls ApprovalStore::issue/consume, does not bind a policy proposal to the registered workspace/path, and has no fresh recapture-at-consume path. The TypeScript client keeps evaluate and capture separate. This is a documented read-only prototype boundary, not an authorization bypass, but it is not an approval enforcement path. Keep all write/patch/command execution and human-approval claims disabled.
3. **Medium — Rust decision DTO and JSON Schema drift.** Rust requires SecurityDecisionContract.message; the schema omits message from its required list. Add a missing-message negative schema test or version the contract consistently.
4. **High — raw duplicate JSON keys remain unhandled in Rust.** v1/v2 handlers deserialize frames into serde_json::Value before typed DTOs, which can collapse duplicate keys. Current integration tests build JSON values and do not exercise duplicate raw keys. Add raw-frame duplicate-key rejection before Value construction, including nested action/proposal objects. PR #177's TypeScript parser does not remediate the Rust boundary.
5. **Controls and limitations reviewed:** approval binding checks exact file path, patch target digest and action/snapshot digests; rejects RunCommand; store has random challenge IDs, bounded TTL, epoch checks, single-use transactional consume and DB/cache capacity limits. These do not authenticate a human or protect SQLite from same-user tampering.

### CI reconciliation — PR #90
- Rust Core Tests run #47366482273 now has Ubuntu and Windows jobs successful and macOS job 145197437364 queued. Ubuntu's real bind-mount and distinct-filesystem fixtures passed; Windows' real NTFS mountpoint fixture passed. Contract Validation #47366482266 is successful.
- Do not close PR #90's exact-head test gate until macOS succeeds and the overall run is green. This CI evidence belongs to PR #90's code head, not the parent authority-artifact branch.

### Status and next task
- Updated docs/security/CONTROLLED_WRITE_DESIGN.md at commit a9b540bb7244bec518afaea20ed0f290958bd6a6. No runtime code or tests were changed/executed in this review pass.
- Keep build/authority-native-artifact-matrix pending; approval-store freshness, Rust duplicate-key parsing, schema parity, capture-to-approval integration and complete 83-path disposition remain open.
- Exact-head branch review accounting remains **56 reviewed / 124 pending / 180 total**; 180 live names match 180 tracker rows, 0 missing / 0 stale. **All branches reviewed: NO.**
- Next: continue the remaining 83-path ledger with the Rust stdio raw-frame parser and protocol boundary tests, then inspect the matching schema/TypeScript parity. Separately poll PR #90 macOS job 145197437364. Do not merge/close PRs or delete branches before all TODOs, independent code review and secondary security audit are complete.

### Change log — 2026-12-04
- Reviewed the approval-store clock/expiry logic, snapshot/action binding, v2 capture handler, Rust decision DTO/schema, raw stdio integration tests and TypeScript client boundary.
- Recorded the pre-lock expiry issue, missing capture-to-approval call path, schema required-field mismatch and Rust duplicate-key parsing gap. Updated the controlled-write design and tracker; all branches reviewed remains NO.


## Coding-review continuation — 2026-12-04 (Rust stdio raw-frame parser and protocol contract)

### Scope and exact-head review
- Reopened this tracker and followed its next task. Reviewed the v1 and v2 Rust stdio entry points, process integration tests, crate dependencies, published stdio JSON Schema and schema tests, plus the TypeScript stdout parser and tests. Exact blob IDs and technical details are recorded in docs/security/CONTROLLED_WRITE_DESIGN.md.
- Current PR #140 remains open/draft. Updated its documentation-only head to 502d8c090259a9b9afe9b6a90fbe3bdb95bf11a8; no runtime source was changed and no tests were executed in this review pass.
- The live branch census remains 180 unique names across both pages. The tracker register contains 180 unique rows, 0 missing and 0 stale names. Exact-head review accounting remains **56 reviewed / 124 pending / 180 total**. **All branches reviewed: NO.**

### Findings and disposition
1. **High — duplicate JSON keys remain accepted/ambiguous at Rust raw-frame boundary.** Both v1 and v2 parse original frame bytes into serde_json::Value before typed deserialization. Duplicate members may be collapsed before deny_unknown_fields can help. Existing process tests serialize Value fixtures and cannot represent duplicate keys. Require duplicate-aware recursive parsing of raw bytes, with raw fixtures for envelope/client/proposal/action/nested keys, including escaped-equivalent key spellings, for both protocol versions.
2. **High — published stdio schema is v1-only while binary and TypeScript implement v2.** The schema defines only v1 hello/evaluate/shutdown and responses; it omits v2 hello, workspace registration/capture/revocation and responses. Add versioned v2 definitions/examples or separate versioned schemas with explicit index, and validate every implemented request/response without weakening v1.
3. **Medium — v2 frame-boundary tests are missing.** Both Rust handlers independently enforce 12 MiB bounded newline frames, but the inspected oversized-frame integration test exercises only v1. Add v2 oversized, unterminated, blank and boundary-size fixtures and centralize/document the cap.
4. **Medium — v2 process lifecycle coverage is incomplete.** Process-level tests cover happy-path lifecycle and pre-handshake operation, but not duplicate IDs, repeated hello, post-shutdown input, request budget, malformed UTF-8/JSON, unknown fields and cross-version message combinations through the actual binary loop.
5. **Client observation:** TypeScript JSON.parse also collapses duplicate keys in child output; current tests do not feed raw duplicate-key frames. Add duplicate-aware response parsing if this output is relied on as a validated trust boundary.
6. **Positive controls:** bounded frame reads, newline/blank-frame checks, request-ID uniqueness/budget, strict DTO unknown-field rejection, stdout/stderr separation. These do not resolve the findings above.

### PR #90 CI reconciliation
- Rust Core Tests run #47366482273 still has macOS job 145197437364 queued; Ubuntu and Windows are successful. Contract Validation #47366482266 is successful. Do not mark the PR #90 test gate complete until macOS succeeds and the overall run is green.

### Status and next task
- Updated docs/security/CONTROLLED_WRITE_DESIGN.md at commit 502d8c090259a9b9afe9b6a90fbe3bdb95bf11a8.
- Keep build/authority-native-artifact-matrix pending. The 83-path ledger, raw duplicate-key parser fix, v2 schema coverage, frame/lifecycle test expansion, pre-lock approval expiry, capture-to-approval integration and other inherited findings remain open.
- Review accounting: **56 reviewed / 124 pending / 180 total**; 180 live names match 180 register rows, 0 missing / 0 stale. **All branches reviewed: NO.**
- Next: review the v2 contract/TypeScript parity and the existing schema validation harness for exact versioned fixtures; then continue the remaining parent-branch path ledger. Separately poll PR #90 macOS job 145197437364. Do not merge/close PRs or delete branches before all TODOs, full exact-head reviews, independent code review and secondary security audit are complete.

### Change log — 2026-12-04
- Reviewed Rust v1/v2 frame parsing, integration tests, v1-only schema, schema tests and TypeScript response parsing. Recorded duplicate-key ambiguity, missing v2 schema, v2 frame/lifecycle test gaps and client duplicate-key observation.
- Updated controlled-write security document and tracker. All branches reviewed remains NO.


## Coding-review continuation — 2026-12-04 (protocol v2 DTO, TypeScript parity and schema harness)

### Exact-head scope and branch reconciliation
- Continued the tracker next task by reviewing Rust protocol-v2 DTO validation and session state, TypeScript sidecar request/response validation and tests, and the Python JSON Schema validation harness. Exact blob IDs and details are recorded in docs/security/CONTROLLED_WRITE_DESIGN.md.
- Updated the security design document at commit d2bd88247eaca90593a52a5062b6883588f6995c. PR #140 remains open/draft; the update is documentation-only, with no runtime changes and no tests executed.
- Reconciled both live branch pages: 180 unique branch names (100 + 80); 180 unique tracker register rows, 0 missing and 0 stale. Exact-head review accounting remains **56 reviewed / 124 pending / 180 total**. **All branches reviewed: NO.** The parent branch remains pending full review; scoped file review does not count as a completed branch review.

### Findings and disposition
1. **High — v2 JSON Schema and validation fixtures are absent.** The only sidecar schema at this branch head describes v1; likely separate v2 schema paths checked were not found. The Python harness validates only v1 fixtures. Add explicit versioned v2 request/response schemas and tests for all implemented messages.
2. **Medium — relative-path byte ceiling missing in both Rust and TypeScript.** The v2 capture DTO and client validate path grammar but do not impose a shared path-byte maximum. Add MAX_RELATIVE_PATH_BYTES with exact max/max+1 tests and mirror it in schema.
3. **Medium — error-message length mismatch.** v1 schema permits 1024 characters; TypeScript accepts 512. Align the contract and test the boundary.
4. **Medium — frame-length boundary needs explicit cross-language fixtures.** Rust and TypeScript both count the newline in their 12 MiB limit checks, but only v1 oversized-frame integration is tested. Add exact-limit, max+1 and CRLF raw-frame cases.
5. **Coverage gap — v2 DTO/session and TypeScript unit tests exist, but process integration does not exercise the complete negative-case matrix.** Add raw process-level cases and schema-backed response fixtures for hello, register, capture, revoke, shutdown and errors. Rust response DTOs are declared but handler output is built directly with JSON values.
6. **Positive parity:** both sides agree on protocol 2.0, 12 MiB frame cap, 10 MiB capture cap, 4096 request budget, 128-character IDs, 4096-byte selected root, 128-byte display name and 64-character lowercase-hex handles. Capture remains acknowledgement-only; policy allow is not execution authority.

### PR #90 CI status
- Run #47366482273: macOS job 145197437364 remains queued; Ubuntu and Windows are successful. Contract Validation #47366482266 remains successful. PR #90 remains open/draft; do not mark the exact-head matrix complete until macOS and the overall run finish successfully.

### Status and next task
- Security design document updated at d2bd88247eaca90593a52a5062b6883588f6995c; tracker updated in this commit. No runtime code or tests changed/executed.
- Keep build/authority-native-artifact-matrix pending. Outstanding issues include duplicate raw JSON keys, v2 schema/response contract, path-byte cap, error bound, frame-boundary and process-level test coverage, approval expiry integration, capture-to-approval integration and remaining 83-path review.
- Exact branch accounting: **56 reviewed / 124 pending / 180 total**; 180 live names match 180 register rows, 0 missing / 0 stale. **All branches reviewed: NO.**
- Next: continue the parent 83-path ledger with platform-specific snapshot adapter parity (macOS and Windows), and inspect native adapter tests against their recorded workflow fixtures. Separately poll PR #90 macOS job 145197437364. Do not merge/close PRs or delete branches before all implementation TODOs, full exact-head reviews and independent secondary audit are complete.

### Change log — 2026-12-04
- Reviewed v2 DTO/session validators, TypeScript client parity/tests and the schema harness. Recorded absent v2 schema fixtures, path-byte cap gap, error-length mismatch, frame-boundary and response-contract coverage gaps.
- Updated controlled-write security design and tracker. All branches reviewed remains NO.


## Coding-review continuation — 2026-12-04 (macOS and Windows native snapshot adapter parity)

### Exact-head scope and branch census
- Followed the next tracker task and reviewed `macos_snapshot_adapter.rs` and `windows_root_handle.rs`, including retained-handle acquisition, root filesystem admission, platform-specific path/reparse/firmlink controls, bounded capture, metadata checks and adversarial tests. Exact blob IDs and scoped dispositions are recorded in docs/security/CONTROLLED_WRITE_DESIGN.md.
- Updated that security document at commit c8ae00d4dde5b8851f20559c9a02997010de1d7b. PR #140 remains open/draft; this is documentation-only and no runtime source or tests were changed/executed.
- Reconciled both live branch pages: 180 unique branch names (100 + 80), 180 unique register rows, 0 missing and 0 stale. Exact-head branch review accounting remains **56 reviewed / 124 pending / 180 total**. **All branches reviewed: NO.** The current parent branch still has an incomplete 83-path ledger and remains pending; scoped adapter review does not count it as a fully reviewed branch.

### Findings and review results
1. **macOS controls:** APFS-only root admission through retained-handle fstatfs; descriptor-relative traversal; O_NOFOLLOW/O_NONBLOCK; no-firmlink path observations; st_dev + f_fsid descendant checks; bounded reads; non-regular/hard-link rejection; metadata-before/after comparison. Parser tests cover malformed attrreference bounds, required attributes, terminators, path containment, concurrent bulk enumeration, symlink aliases, firmlinks and path-swap races.
2. **Windows controls:** x86_64-only compile gate; canonical volume-GUID root; fixed-volume + NTFS allowlist; x64 ABI layout assertions; handle-relative NtCreateFile traversal; OBJ_DONT_REPARSE plus independent reparse-attribute checks; descendants pinned without delete sharing; final file opened with read-only sharing; full FILE_ID_INFO identity and bounded capture. Tests cover root grammar, reparse/symlink/junction rejection, hard links, mutation and junction replacement races, sharing conflicts and mountpoint behavior.
3. **Medium assurance limitation — no universal atomic snapshot guarantee.** Metadata-before/after comparisons detect many mutations but do not create a point-in-time immutable snapshot on every filesystem. Windows share-mode pinning narrows concurrent write/delete races under tested NTFS semantics but does not justify a universal filesystem guarantee. Preserve the bounded assurance statement.
4. **Medium support boundary:** macOS APFS only; Windows x86_64 + fixed NTFS only; Linux root-filesystem admission remains unresolved. Do not claim support for Windows arm64, network/FUSE/overlay or other untested filesystems.
5. **Fixture-dependent test evidence:** macOS nested APFS mount test is ignored unless workflow provides `LOCO_MACOS_MOUNT_WORKSPACE`; Windows real NTFS mountpoint fixture must actually execute. Symlink tests may return early if runner permissions are unavailable. Do not equate test source presence with executed assertions.
6. **No new path escape or authorization bypass was demonstrated in this scoped review.** Both adapters are read-only; this is not a full independent native-code audit. Existing findings on duplicate JSON keys, v2 schema, relative-path byte cap, approval freshness and missing capture-to-approval integration remain open.

### CI reconciliation
- PR #140 current run #47379748068 was in progress when checked; record the final result only after polling completes. Prior artifact run #47373835017 passed four platform artifact builds and packaging, but did not run Rust adversarial tests or Contract Validation.
- PR #90 Contract Validation #47366482266 succeeded; Rust Core Tests #47366482273 still has macOS job 145197437364 queued, with Ubuntu and Windows successful. This evidence belongs to PR #90, not PR #140.

### Status and next task
- Security document updated at c8ae00d4dde5b8851f20559c9a02997010de1d7b. No runtime source or tests changed/executed.
- Keep build/authority-native-artifact-matrix pending. Continue the 83-path ledger with remaining native acquisition call sites and test/workflow fixture wiring; separately poll PR #140 run #47379748068 and PR #90 macOS job 145197437364. Retain the existing open findings and do not merge/close PRs or delete branches until all TODOs, full exact-head reviews, independent review and secondary security audit are complete.
- Review accounting: **56 reviewed / 124 pending / 180 total**; 180 live names match 180 register rows, 0 missing / 0 stale. **All branches reviewed: NO.**

### Change log — 2026-12-04
- Reviewed macOS APFS and Windows x86_64/NTFS native snapshot adapters and adversarial test code. Recorded snapshot atomicity, support-matrix and fixture-execution limitations.
- Updated controlled-write security design and tracker. All branches reviewed remains NO.


## Coding-review continuation — 2026-12-04 (native acquisition call sites and CI fixture wiring)

### Exact-head scope and branch reconciliation
- Followed the recorded next task. Reviewed the native adapter factory, workspace registry, v2 registration/capture call sites, v1/v2 binary dispatch, Linux root admission, legacy path-based helper boundary and snapshot contract. Exact blob IDs and findings are recorded in docs/security/CONTROLLED_WRITE_DESIGN.md.
- Reviewed the current parent-branch authority artifact and Rust core test workflow YAML, including trigger filters, ignored-fixture setup/invocation and teardown. Updated docs/security/CONTROLLED_WRITE_DESIGN.md at commit de04f246d44564964314a306edfd6592cd7b97fc.
- Reconciled the two live branch pages: 180 unique branch names (100 + 80). The tracker register still contains 180 unique rows, with 0 missing and 0 stale names. Exact-head review accounting remains **56 reviewed / 124 pending / 180 total**. **All branches reviewed: NO.** The parent branch remains pending full 83-path review; scoped files reviewed here do not convert it to a fully reviewed branch.

### Findings and dispositions
1. **High — selected-root provenance is not authenticated at the host/sidecar boundary.** The v2 registration handler accepts a selected_root string and passes it through the factory to a native retained-handle adapter. The inspected call graph does not itself prove a genuine host UI selection gesture or authenticate the stdio peer. The process boundary may be relied upon only with an explicit, tested host/sidecar trust contract. Registration and opaque handles are not user authentication or OS capabilities. Keep privileged operations disabled until this is specified and tested.
2. **High integration blocker remains — capture is not bound to approval.** The handler captures through the registry, discards the trusted snapshot, and returns only an acknowledgement and byteLength. It does not issue/consume ApprovalStore challenges, bind a proposal to the registered workspace/path, or recapture at approval consumption.
3. **Medium — Linux root filesystem admission remains incomplete.** openat2 enforces no-symlink/no-magic-link root acquisition and descendant BENEATH/NO_XDEV constraints, but the retained root filesystem type is not allowlisted. NO_XDEV does not constrain the filesystem hosting the root itself. Define and enforce the supported root filesystem matrix.
4. **Positive lifecycle controls:** factory dispatches only to native adapters and fails closed on unsupported platforms; registry owns retained handles, caps 16 roots, mints random 256-bit process-local lookup handles, and supports explicit revoke. The legacy workspace_fs path helper explicitly documents TOCTOU and is not wired into execution. Snapshot contract validation is metadata validation, not acquisition proof.
5. **Workflow fixture wiring is present:** Rust Core Tests YAML sets up and explicitly invokes ignored Linux bind-mount, distinct ext4, tmpfs descendant/root and bind-mounted-root fixtures; Windows real NTFS mountpoint fixture; and macOS nested APFS volume fixture. Setup/teardown steps are present. Existing push trigger omits the Windows native C probe path while pull_request includes it; retain this workflow trigger gap.
6. **Executed fixture evidence is not uniform:** PR #90 Rust Core Tests run #47366482273 concluded failure because macOS job 145197437364 was cancelled. Ubuntu job 145197440724 succeeded and executed Linux bind-mount and distinct-filesystem fixtures; Windows job 145197439893 succeeded and executed the real NTFS mountpoint fixture. MacOS nested APFS fixture was not executed in this run. Contract Validation #47366482266 succeeded, but does not repair the cancelled platform matrix.
7. **PR #140 current-head artifact run:** run #47380193984 for head c8ae00d4dde5b8851f20559c9a02997010de1d7b had Linux x86_64, Windows x86_64 and macOS Intel build jobs successful; macOS arm64 was still queued at last poll. This workflow builds and packages artifacts only; it does not run Rust tests or fixture assertions. Do not mark it complete until the queued job finishes and do not treat it as security-test evidence.

### Status and next task
- Updated docs/security/CONTROLLED_WRITE_DESIGN.md at commit de04f246d44564964314a306edfd6592cd7b97fc. No runtime source was changed and no tests were executed in this review pass.
- Keep build/authority-native-artifact-matrix pending. Open issues include selected-root provenance/host IPC trust, Linux root filesystem allowlisting, capture-to-approval integration, duplicate raw JSON keys, v2 schema/response contract, path-byte limit, approval expiry freshness, and the remaining 83-path review.
- Exact-head branch accounting remains **56 reviewed / 124 pending / 180 total**; 180 live names match 180 tracker rows, 0 missing / 0 stale. **All branches reviewed: NO.**
- Next: continue the remaining parent 83-path ledger with the workspace path and patch-validation grammar/callers, then trace the approved action execution boundary to verify that no legacy path-based helper can be reached. Re-poll PR #140 run #47380193984 for its macOS arm64 conclusion and obtain a non-cancelled macOS Rust Core Tests run for the native fixture matrix. Do not merge/close PRs or delete branches before all TODOs, full exact-head reviews, independent code review and secondary security audit are complete.

### Change log — 2026-12-04
- Reviewed workspace factory/registry and v2 registration/capture call sites; verified Linux/Windows/macOS ignored-fixture setup and workflow invocations against executed PR #90 job steps.
- Recorded the unauthenticated selected-root provenance boundary, retained Linux root-filesystem admission gap, fixture evidence by platform, and artifact-only PR #140 run status in the security design and tracker. All branches reviewed remains NO.


### CI outcome correction — 2026-12-04
- Final poll supersedes the earlier queued statuses: PR #140 run #47380193984 ended with Linux x86_64, Windows x86_64 and macOS Intel artifact builds successful, macOS arm64 **cancelled**, and dependent VSIX packaging **cancelled**. The four-target artifact/package gate is incomplete. Current PR #140 head is documentation-only commit de04f246d44564964314a306edfd6592cd7b97fc; the workflow path filter did not trigger a new artifact run for that documentation-only change.
- PR #90 Rust Core Tests run #47366482273 ended **failure** because macOS job 145197437364 was cancelled; Ubuntu and Windows succeeded. A non-cancelled macOS run is still required.
- Branch accounting unchanged: 180 live branches / 180 tracker rows, 0 missing / 0 stale; **56 reviewed / 124 pending**; **All branches reviewed: NO**. No PR was merged or closed.


## Coding-review continuation — 2026-12-04 (workspace paths, patch grammar and execution boundary)

### Exact-head scope and branch census
- Reviewed path_validation.rs, portable_path.rs, patch_validation.rs, crate policy evaluation, workspace_fs.rs, the extension agent's merge/write method, extension command wiring, PowerShell runner and the v2 sidecar client/handlers. Exact blob IDs and dispositions are recorded in docs/security/CONTROLLED_WRITE_DESIGN.md.
- Updated the controlled-write security design at commit 0f4ececa4a8ce70c5080ae20a3313d222ebbf64e.
- Reconciled both live branch pages again: 180 branch names (100 + 80). The tracker register was last reconciled at 180 rows with 0 missing / 0 stale; no branch additions/removals were observed in the current two-page census. Keep exact-head review accounting at **56 reviewed / 124 pending / 180 total**; this scoped parent-branch file review does not count the parent branch as fully reviewed because its 83-path ledger is incomplete. **All branches reviewed: NO.**
- PR #140 remains open/draft; its head now includes the security-document review update. PR #90 remains open/draft. No merge, closure or branch deletion was performed.

### Findings and results
1. **Critical — direct extension write path bypasses Rust approval/native acquisition.** LOCOAgent.applyPatch reads and writes an arbitrary supplied filePath through vscode.workspace.fs, applies TypeScript three-way merge, and does not call RustSidecarClient, ApprovalStore, native workspace capture, expected target digest verification, validate_patch_proposal or an explicit approval gate. The inspected active extension command currently invokes runTask only; no call from extension.ts to applyPatch was found. Record this as an exposed callable direct-write method and integration blocker, not proof that provider output currently reaches it. Remove/disable it or route through a single authenticated approval + retained-handle executor before provider-controlled patching is wired.
2. **High — unified-diff range grammar is incomplete.** range_count parses only the count after a comma and ignores the start offset. Malformed/non-numeric starts and invalid ranges can pass this stage; no target line-range validation, strict hunk terminator grammar, or complete no-newline marker grammar is implemented. Current tests check count mismatch and invalid body lines but omit malformed range/start/overflow/boundary cases. The validator is not a strict unified-diff parser.
3. **High integration gap — validator is not called by policy.** Rust ProposePatch evaluation checks portable path syntax and patch size, then returns ApprovalRequired. It does not call validate_patch_proposal or bind expected_target_sha256 to freshly captured target bytes. A policy decision is not a validated patch.
4. **Medium — dangling symlink handling in path preflight.** canonicalize_with_missing_tail uses Path::exists(), which follows symlinks and returns false for dangling symlinks. A candidate beneath a dangling link can be reconstructed as a missing lexical suffix under the workspace root. This helper is not a secure write API and workspace_fs is explicitly isolated/read-only, but it must not be used for future write-target authorization. Reject symlink components with symlink_metadata and use component-wise retained-handle traversal.
5. **Path helper boundary:** workspace_fs separately validates/canonicalizes, queries metadata and then opens by pathname, retaining the documented TOCTOU. It is not wired into agent execution. portable_path is a strict shared lexical guard, not filesystem containment or race resistance.
6. **PowerShell runner boundary:** PowerShellRunner accepts arbitrary script text and relies on a modal confirmation before powershell.exe -Command. No active call from extension.ts was found in this inspected wiring. The modal is not a Rust approval challenge, authenticated policy decision or target binding; keep it disconnected from provider-controlled content.
7. **Rust v2 boundary:** protocol v2 exposes policy evaluation and native read-only capture/revoke, but no patch-apply or command-execution endpoint. Crate documentation states it does not execute commands or read/write workspace files. This does not neutralize the separate TypeScript direct-write method.

### Status and next task
- Updated docs/security/CONTROLLED_WRITE_DESIGN.md at commit 0f4ececa4a8ce70c5080ae20a3313d222ebbf64e. No runtime source was changed and no tests were executed in this review pass; no exploit was executed.
- Keep PR #140 and all security branches pending. Critical direct-write integration, strict diff parser, approval binding, selected-root provenance, Linux root filesystem allowlisting and the remainder of the 83-path review are unresolved.
- Review accounting remains **56 reviewed / 124 pending / 180 total**; live census 180, register 180, 0 missing / 0 stale. **All branches reviewed: NO.**
- Next: inspect all call sites and tests for LOCOAgent.applyPatch/PowerShellRunner and the webview/provider response path; verify whether any provider-controlled text can reach either sink. Then review the remaining Rust patch-validation/schema/approval call sites and add this sink-to-source trace to the threat model. Do not implement or enable writes until a single authenticated approval + native handle-relative execution path is established and independently reviewed.

### Change log — 2026-12-04
- Completed scoped review of path validation, unified-diff validation and extension execution sinks. Recorded direct TypeScript write bypass, incomplete hunk grammar, validator non-integration, dangling-symlink preflight weakness and PowerShell runner boundary. All branches reviewed remains NO.


## Coding-review continuation — 2026-12-04 (provider/webview to privileged sink reachability)

### Exact-head scope and result
- Reviewed PR #140 / branch `build/authority-native-artifact-matrix` at head `0f4ececa4a8ce70c5080ae20a3313d222ebbf64e`.
- Inspected current source blobs: `src/core/locoAgent.ts` `974f6f264af65d9c40fbbf53452bcf7342fac647`; `src/runners/powershellRunner.ts` `6dbe44d552bfe913e833d74b955f48ab2b717e51`; `src/ui/webview/index.ts` `6c97fdb93323594ccba4cf31fb1d6872676152ed`; `src/extension.ts` `4036c08451cf1cf20edae9f842df4ab2c44ddc1b`; `src/providers/providerManager.ts` `dfbb4f7d843e43fde9d669e04d5552343636526e`.
- Traced the active webview message handler and `loco.runAgent` command to `LOCOAgent.runTask`, through `ProviderManager.generate`, and back to text display/logging. Repository searches for `applyPatch`, `PowerShellRunner.run`, `new PowerShellRunner`, `PowerShellRunner`, `applyThreeWayMerge` and `runTask(` returned no caller for either privileged sink.

### Findings
1. The current webview accepts a prompt and calls `runTask`; it posts provider output as text. The extension command also calls `runTask`; no patch or shell-dispatch action is present in the inspected active paths.
2. **Critical integration hazard remains:** public `LOCOAgent.applyPatch` reads and writes an arbitrary caller-supplied path through `vscode.workspace.fs` and TypeScript three-way merge, without Rust sidecar, native retained handle, expected digest, approval store or target revalidation. No call site was found at this head. Record this as an exposed callable sink and future integration blocker, **not** a demonstrated provider-to-write path.
3. **High integration hazard remains:** `PowerShellRunner.run` accepts arbitrary script text and executes `powershell.exe -Command` after a modal prompt. No call site was found at this head. The modal is not an authenticated Rust approval challenge or command policy. No active provider-to-PowerShell path was observed.
4. `LOCOAgent.runTask` separately reads `job.filePath` using path-based `vscode.workspace.fs.readFile` before provider submission; this TypeScript read path is not the Rust retained-handle snapshot boundary.
5. Source review and text search do not constitute a formal whole-program call-graph proof; dynamically constructed references or unindexed/generated code are not ruled out.

### Disposition and validation
- Recommended: remove/disable both sinks until a single authenticated Rust-owned approval + retained-handle execution path exists; add static call-site regression gates and source-to-sink tests before any reintroduction.
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` at commit `ef2c3faa4a1c2e94f27203206dace1a351432fc1`.
- No runtime source changed and no tests were run in this review pass. No exploit was executed. This is implementation-author source review, not independent security approval.
- PR #140 remains open/draft; no PRs merged/closed and no branches deleted.

### Branch review register
- Reconciled live GitHub branch pages: **180 unique branches** (100 + 80). Existing tracker register: 180 unique rows, 0 missing, 0 stale names.
- Exact-head review accounting unchanged at **56 reviewed / 124 pending / 180 total**. The scoped file review does not complete the parent's 83-path ledger. **All branches reviewed: NO.**
- Next: continue the remaining Rust schema/approval call sites in the parent branch, then review the next pending exact-head branch in the existing register. Keep writes, patch application and command execution disabled until remediation and independent review pass.

### Change log — 2026-12-04
- Completed provider/webview-to-sink reachability review; clarified that direct write and PowerShell methods are exposed but currently unreferenced in the inspected active call paths.
- Updated controlled-write security design and project tracker; branch census remains 180, review count remains 56/124, all branches reviewed NO.


## Coding-review continuation — 2026-12-04 (Rust decision schema and approval lifecycle call sites)

### Next task executed from the prior tracker entry
- Continued the parent branch `build/authority-native-artifact-matrix` 83-path review ledger with the Rust protocol v2 DTO/session, approval binding/clock/store, decision contract, crate policy model, v2 handler and published decision JSON Schema.
- Exact source blob IDs and full findings are recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md` under the matching dated heading. Security document update commit: `25c58271d3223e0bc7de8dd45ad9b1c56e3c60e6`.

### Results
1. **Critical integration blocker confirmed:** ApprovalStore issue/consume and snapshot binding APIs are not called by the v2 stdio handler. The handler evaluates policy, registers/captures/revokes read-only workspaces, but does not implement capture-to-challenge-to-authenticated-approval-to-fresh-capture-to-consume. Captured bytes are dropped after capture and only acknowledgement/byteLength is returned. `ApprovalRequired` remains a policy result, not execution authority.
2. **High — stale time sampled before lock:** `ApprovalStore::consume` samples wall and monotonic clocks and checks snapshot age before acquiring the SQLite `IMMEDIATE` transaction. Lock wait can make the challenge expire or snapshot exceed the freshness window before the later checks, while the function reuses the earlier timestamps. Re-sample and re-check inside the acquired transaction; add deterministic lock-delay expiry/freshness tests.
3. **High — decision contract mismatch:** Rust `SecurityDecisionContract` and `contracts/security-decision.schema.json` allow `expiresAt` and `approvalChallenge` to be absent for all decision kinds, including `allow`. The wire challenge omits the internal challenge's snapshot digest. The schema does not encode the full binding.
4. **High — v2 response is not the published v1 contract:** v2 handler wraps raw `SecurityDecision` in a protocol envelope and does not construct `SecurityDecisionContract`; nested decision lacks request ID and issued/expiry/challenge metadata expected by the v1 schema. Define a distinct v2 response DTO/schema or an explicit versioned adapter and test actual handler output.
5. **Medium — duplicate JSON keys remain unguarded:** strict DTO deserialization happens after parsing into generic `serde_json::Value`; duplicate keys may be collapsed before `deny_unknown_fields` validation. Existing duplicate-key finding remains open.
6. Positive controls confirmed: 256-bit random challenge IDs, TTL cap 300 seconds, snapshot-age cap 30 seconds, process-epoch invalidation, action/snapshot digest binding, SQLite immediate single-use consumption, unique request IDs and 4096-request session budget. These do not establish authenticated human approval.
7. No runtime code or tests were changed/executed; no exploit was run. This was scoped implementation-source review, not independent security approval.

### Branch and PR review reconciliation
- Re-fetched both branch pages: **180 live names / 180 unique** (100 + 80). Compared them to the existing coding-review register: **180 register rows / 180 unique**, **0 missing live names / 0 stale register names**. No new branch-name rows need to be added; retain the existing backlog rather than duplicate entries.
- The branch-search API returns branch names but not branch head SHAs. Therefore this pass verifies complete name coverage, not that every stored SHA is still the current head. The exact-head register must be refreshed with per-branch head metadata before claiming a complete current-head audit.
- Preserve canonical exact-head review accounting: **56 reviewed / 124 pending / 180 total**. **All branches reviewed: NO.** All 124 pending branches remain in the existing coding-review section. The parent branch remains pending full review; this scoped file group does not close its 83-path ledger.
- Open PR inventory was refreshed (the search result is capped at 100); PR #140 remains open/draft and no merge, PR closure or branch deletion was performed.

### Status and next task
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` at `25c58271d3223e0bc7de8dd45ad9b1c56e3c60e6`.
- Tracker update records this review; no runtime changes or test results are claimed.
- Next: inspect the remaining cross-language approval DTO/client and schema test harness to establish exact v2 request/response parity; then review the raw stdio frame parser and duplicate-key rejection path. Continue reconciling each remaining path in the parent 83-path ledger. Keep all privileged writes and command execution disabled. After the parent ledger, resume the next pending exact-head branch in the repository-wide register.
- Do not merge/close PRs or delete branches until implementation TODOs, all exact-head reviews, independent code review and the scheduled secondary security audit are complete.

### Change log — 2026-12-04
- Completed scoped Rust approval/schema/handler review. Recorded missing approval lifecycle wiring, pre-lock freshness sampling, incomplete decision schema binding, v2/v1 response-shape mismatch and duplicate-key parser gap.
- Reconciled branch-name inventory to the existing 180-row register; review coverage remains 56/124 and **All branches reviewed: NO**.


## Coding-review continuation — 2026-12-04 (cross-language approval DTO/client and schema harness)

### Next task executed from previous tracker entry
- Reviewed Rust protocol v2 DTOs and handler, TypeScript `RustSidecarClient` and Jest mock-sidecar tests, Rust v1 security-decision DTO, published JSON Schema, and both Contract Validation and TypeScript CI workflows.
- Re-read the proposed `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md`: it remains proposed/not authorized. The proposed protocol 2.1 is explicitly additive; protocol 2.0 must remain unchanged.
- Detailed source blobs, findings and dispositions are recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md`, updated at commit `f7901866d99e53abd3db1f2b9acdf46f0d974788`.

### Results
1. **Critical — protocol 2.1 is not implemented.** Rust and TypeScript remain hard-coded to protocol 2.0. No strict issue/consume DTOs, handler branches, TypeScript client methods, challenge response types or 2.1 capability negotiation exist. The existing v2 handler supports policy evaluation and read-only workspace registration/capture/revoke only.
2. **High — no full cross-language approval fixture set in inspected client tests.** The TypeScript mock-sidecar suite covers 2.0 handshake, evaluation, workspace lifecycle, cancellation, limits and response correlation; it does not cover 2.1 challenge issue/consume, full action DTO round-trip or challenge metadata.
3. **High — contract CI workflows are separate.** Contract Validation covers `contracts/**` and `core/loco-core/**`; TypeScript CI covers `src/**/*.ts`. They run language-local tests but do not share a fixture corpus to prove Rust/TypeScript wire parity. Add common 2.1 fixtures consumed by both suites.
4. **High — v1 decision contract remains incomplete/distinct.** Rust challenge DTO omits snapshot digest; expiry and challenge fields are optional for all decision types; v2 handler emits raw policy decision in a v2 envelope, not the v1 SecurityDecisionContract. Keep the three contracts distinct and versioned.
5. **High — parent-head TypeScript response does not bind proposal ID to request.** `evaluate` checks response proposal ID shape but not equality with submitted proposal ID. Open PR #177 proposes exact equality and request ID validation; it is not merged into the reviewed parent.
6. **Medium — PR #177's new ASCII proposal-ID validator is stricter than schema/Rust.** The schema permits any non-empty string up to 128 characters and Rust policy rejects only blank IDs; TypeScript `isValidId` allows only ASCII alphanumeric plus `._:-`. Align all three and add parity vectors.
7. **Duplicate-key boundary:** PR #177 proposes duplicate-key rejection on TypeScript response frames, including nested objects. It does not resolve duplicate-key collapse on Rust inbound frames because the Rust handler still materializes `serde_json::Value` before DTO validation. PR #177 remains open/unmerged.
8. No runtime code was changed and no tests were executed in this source-review pass. No approval/authentication claim or privileged execution was enabled.

### Branch register reconciliation and correction
- Re-fetched both branch-search pages: **180 live unique branch names** (100 + 80). The existing Coding Review register has **180 unique branch rows**, **0 missing names**, and **0 stale names**. No new branch-name rows need adding.
- **Correction to the prior aggregate:** counting the auditable per-row status text yields **53 product branches marked reviewed** (49 explicit “reviewed at exact head” rows plus 4 “independently reviewed/reviewed exact head” rows), **126 pending**, and **1 documentation-only tracker branch**. This supersedes the older aggregate of 56 reviewed / 124 pending / 180 total, which does not match the row-level register. Product branch total is 179; 53 + 126 = 179.
- This is a row-status reconciliation, not proof that all stored SHAs still equal live branch heads. The branch-search API exposes names only; exact live head SHA verification remains outstanding.
- **All product branches reviewed: NO.** Keep all 126 pending branches in the existing Coding Review section. Parent `build/authority-native-artifact-matrix` remains pending full review; this scoped pass does not complete its 83-path ledger.
- PR #177 and PR #140 remain open; no PR merge/closure or branch deletion was performed.

### Status and next task
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` at `f7901866d99e53abd3db1f2b9acdf46f0d974788`.
- Tracker now records the cross-language DTO/client review, the workflow parity gap, the open proposal-ID mismatch and the remaining Rust inbound duplicate-key issue.
- Next: review raw Rust stdio frame parsing and PR #177's duplicate-key parser at exact heads; determine duplicate-key coverage on both directions and reconcile proposal-ID character rules. Then add shared Rust/TypeScript protocol 2.1 fixtures and explicit version/capability negotiation design before implementation.
- Keep protocol 2.0 unchanged and all privileged writes, patch application and command execution disabled until the approval boundary is authenticated, implemented and independently reviewed.

### Change log — 2026-12-04
- Completed cross-language approval DTO/client and schema-workflow review. Recorded absent 2.1 implementation, missing shared fixtures, v1/v2 schema divergence, proposal-ID correlation defect, proposal-ID character parity gap and incomplete Rust inbound duplicate-key protection.
- Reconciled branch register by row-level states: 53 product branches reviewed, 126 pending, 1 tracker-only; 180 live branch names match 180 register names. **All product branches reviewed: NO.**


## Coding-review continuation — 2026-12-04 (raw Rust stdio parser and PR #177)

### Task executed
- Re-opened the current tracker and followed its next task: inspect raw Rust stdio frame parsing, review PR #177's duplicate-key parser/tests at its exact head, check Rust handler adversarial-test coverage, and reconcile proposal-ID validation.
- Reviewed parent PR #140 head `f7901866d99e53abd3db1f2b9acdf46f0d974788` and source blobs documented in `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- Reviewed PR #177 head `b2ab397d794f0a9b3c3e048ca2e923a9ea2e1357`; exact-head TypeScript CI run #47352006953 completed successfully.
- Reviewed PR #137's actual-handler test patch at head `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f`.

### Results
1. **Critical — Rust still collapses duplicate JSON object keys.** The first hello and each subsequent stdio frame are parsed into `serde_json::Value` before strict DTO conversion. Duplicate members can be overwritten/collapsed before `deny_unknown_fields` validation. The issue affects envelope fields and nested proposal/action fields. Fix requires duplicate-aware parsing of raw bytes before constructing Value/DTOs.
2. **High — PR #137 handler tests do not cover duplicate keys within one JSON frame.** They cover duplicate request IDs across frames, unknown fields, cross-version requests, duplicate hello, EOF and oversized frames; they do not prove raw duplicate-member rejection.
3. **Positive — PR #177 TypeScript scanner checks decoded keys recursively.** It parses key tokens into decoded strings before per-object Set comparison, so escaped-equivalent keys are compared semantically; it descends through nested objects and arrays before native JSON.parse constructs the response value.
4. **Medium — PR #177 scanner tests need expansion.** Existing tests cover a duplicate protocolVersion in the envelope and duplicate proposalId in the nested decision. Add escaped-equivalent key spellings, duplicates in deeper nested structures/arrays, and near-limit nesting. Deep recursion is caught as a parse failure, but an explicit depth limit would make resource behavior deterministic.
5. **High — proposal ID grammar remains inconsistent.** PR #177's JS regex `^[A-Za-z0-9._:-]+$` can accept a final line terminator because JavaScript `$` matches before a trailing newline. Rust only rejects IDs that trim to empty; the v1 schema allows any non-empty string up to 128 characters. Define and enforce one rule in schema, Rust and TypeScript, including LF/CR/U+2028/U+2029, controls, Unicode, whitespace and length boundary vectors.
6. **Positive — PR #177 binds the response proposal ID to the submitted ID** and includes a mismatch regression. This is present on its open PR head, not the parent integration branch.
7. Rust's per-session duplicate request-ID protection and per-frame duplicate JSON member rejection are separate required controls.

### Status
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` at commit `470594de78c4271734e57d9e2ff886ea05ae4bdf`.
- No runtime code changed and no Rust tests were executed in this review pass. PR #177's recorded exact-head TypeScript CI succeeded; no new CI run is claimed.
- PR #177 remains open. PR #140 remains open/draft. No PR was merged or closed and no branch was deleted.
- Parent branch register row refreshed to PR #140's current head `f7901866d99e53abd3db1f2b9acdf46f0d974788`; parent branch remains pending full review.

### Branch census and review status
- Re-fetched both live branch pages: **180 live unique branch names**. Existing register: **180 unique rows**, **0 missing names**, **0 stale names**.
- Reconciled the current row text: **56 reviewed**, **123 pending**, **1 tracker-only documentation branch**. This is 179 product branches plus one tracker-only branch; 56 + 123 + 1 = 180.
- **All product branches reviewed: NO.** Keep all 123 pending product branches in the existing Coding Review section. The parent branch remains pending full review; its 83-path ledger is not complete.
- Important limitation: branch search returns names only, not live head SHAs. The census proves name coverage, not that every stored review SHA equals the live branch head. Per-branch live SHA refresh remains required before claiming a full exact-head audit.

### Next task
- Implement duplicate-aware Rust raw-frame parsing for both initial hello and subsequent frames, with actual-handler tests for duplicate envelope, proposal and nested action keys, including escaped-equivalent spellings; preserve protocol 2.0 and fail closed.
- Align proposal-ID grammar across JSON Schema, Rust and TypeScript with shared parity vectors.
- Run Rust Core Tests and TypeScript CI against exact resulting heads, then obtain independent review. After these parser/identifier gates, continue protocol 2.1 shared fixtures and explicit version/capability negotiation design.
- Keep approval grants, privileged writes, patch application and command execution disabled.

### Change log — 2026-12-04
- Completed raw Rust stdio parser and PR #177 duplicate-key scanner review. Confirmed the Rust duplicate-key parsing gap remains; recorded PR #177's positive response-side fix and missing escaped/deep-nesting test vectors; identified trailing-line-terminator and schema/Rust proposal-ID grammar mismatch.
- Branch census remains 180 names / 180 rows; status reconciled to 56 reviewed / 123 pending / 1 tracker-only. **All product branches reviewed: NO.**


### Register head refresh — 2026-12-04
- Refreshed `build/authority-native-artifact-matrix` to current PR #140 head `470594de78c4271734e57d9e2ff886ea05ae4bdf` after the security design review commit. Its review state remains **pending full review**; this is a head pointer refresh, not a completed branch review.


## Coding-review continuation — 2026-12-04 (Rust raw-frame duplicate-key remediation submitted)

### Task executed
- Followed the next task recorded in the tracker: implement duplicate-aware raw JSON parsing for the Rust authority's initial hello and all subsequent protocol v2 frames, preserving protocol 2.0.
- Created draft PR [#178](https://github.com/Veeresh-11/Loco-Agent/pull/178), branch `fix/rust-authority-duplicate-json-key-rejection`, based on `build/authority-native-artifact-matrix`.
- Exact PR head: `b1b6f5a973b90238ae04536e543389eb19b99fe2`; changed file: `core/loco-core/src/bin/loco_authority/authority_v2.rs`; blob `c45bacc0ab642ebab86875b76cdf1f26b9198304`.

### Implementation results
1. Added a raw-frame Serde visitor that checks each JSON object for duplicate decoded property names before constructing `serde_json::Value` or deserializing protocol DTOs. Escaped-equivalent key spellings are compared after JSON string decoding.
2. Applied the check to both the first hello frame and every subsequent request frame. Malformed/duplicate-key frames fail closed; the hello path emits no success response and subsequent invalid frames emit no success/decision response.
3. Added a deterministic maximum nesting depth of 128 to bound recursive parser work.
4. Added actual-handler regression tests for nested duplicate keys in hello metadata, escaped-equivalent hello envelope keys, duplicate follow-up request IDs, duplicate nested proposal/action keys, and excessive nesting.
5. Protocol 2.0 wire messages remain unchanged. The change does not implement authenticated approval or enable writes, patch application or command execution.

### Validation status
- Exact-head Contract Validation run [#47385982025](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385982025) completed **successfully**.
- Exact-head Rust Core Tests run [#47385982026](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385982026) was **in progress** at the time of this tracker update.
- Exact-head Authority Native Artifact Builds run [#47385981932](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385981932) was **in progress**.
- No local Rust test execution is claimed. PR #178 has no independent review submission or inline review thread at this check; it remains draft/open.
- Proposal-ID grammar parity remains unresolved: TypeScript regex anchoring, Rust policy validation and the published schema still do not implement one shared rule. This is explicitly the next protocol hardening task after parser CI/review.
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` with implementation details and exact-head evidence.

### Branch register and review status
- Re-fetched both live branch pages after creating the implementation branch: **181 unique live branch names** (100 + 81).
- Existing register before this change: 180 rows; added `fix/rust-authority-duplicate-json-key-rejection` at exact head `b1b6f5a973b90238ae04536e543389eb19b99fe2`, status **pending independent review and exact-head validation**.
- Reconciled current row-status tally: **56 reviewed / 124 pending / 1 tracker-only documentation row / 181 total**. Product branches: 180; reviewed + pending = 180.
- **All product branches reviewed: NO.** All 124 pending product branches remain in the existing Coding Review backlog. Branch search returns names only, not head SHAs, so this census does not prove that every stored review SHA is current. Exact-head refresh remains a separate requirement.
- PR #140 remains open/draft; PR #177 remains open/unmerged; PR #178 is open/draft. No PRs were merged or closed and no branches were deleted.

### Next task
- Poll exact-head Rust Core Tests run #47385982026 and Authority Native Artifact Builds run #47385981932; fix any failure on PR #178 and record the final outcomes.
- Obtain independent review of the raw-frame parser and its adversarial tests.
- Then define a single proposal-ID grammar across JSON Schema, Rust and TypeScript and add shared parity vectors for controls, Unicode, LF/CR/U+2028/U+2029, whitespace and length boundaries. Preserve protocol 2.0; continue to keep approval and all privileged execution disabled.

### Change log — 2026-12-04
- Submitted Rust raw-frame duplicate-key rejection and actual-handler regression tests in draft PR #178.
- Added the new branch to the existing pending coding-review register. Live inventory is 181; status is 56 reviewed / 124 pending / 1 tracker-only; **All product branches reviewed: NO.**
- Contract Validation passed; Rust Core Tests and native artifact matrix were still running. Independent review and proposal-ID parity remain pending.


### Register head refresh — 2026-12-04 (PR #140 documentation commit)
- Refreshed `build/authority-native-artifact-matrix` from `470594de78c4271734e57d9e2ff886ea05ae4bdf` to current PR #140 head `433865025d9f0825bfed71ee4748a33a7351b19d` after the controlled-write design update. Its row remains **pending full review**; this is a head-pointer refresh only.
- PR #178 remains based on the same parent branch; the parser change is isolated to `authority_v2.rs`. Exact-head CI remains pending as recorded above.


### Exact-head validation update — 2026-12-04 (PR #178 Rust matrix)
- Rust Core Tests run [#47385982026](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385982026) completed **successfully** across all nine targets: Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15 arm64/Intel and macOS 26 arm64/Intel.
- Inspected the Ubuntu 22.04 job log: core library tests reported **147 passed / 0 failed / 5 ignored**; the loco-authority binary target ran the five new duplicate-key handler tests and all five passed. All other eight matrix jobs also completed successfully.
- Contract Validation run [#47385982025](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385982025) completed **successfully**.
- Authority Native Artifact Builds run [#47385981932](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385981932): all four native binary build jobs succeeded; VSIX packaging remained **in progress** at this update.
- PR #178 exact-head Rust and contract CI are green. The PR remains draft/open and has no independent review submission or inline thread. Status: **CI green; independent review pending**. Do not mark complete or merge.
- Proposal-ID grammar parity remains the next implementation/review task after the parser's independent review; protocol 2.1 shared fixtures and capability negotiation follow that gate.


### Register head refresh — 2026-12-04 (post-validation security-document update)
- Refreshed parent branch `build/authority-native-artifact-matrix` to PR #140's latest head `e5783e853dc47c5d0c51517485c11e4c81643b41` after the exact-head CI result was added to `docs/security/CONTROLLED_WRITE_DESIGN.md`. Parent review remains pending full review.


## Coding-review continuation — 2026-12-04 (canonical proposal-ID parity)

### Task executed
- Implemented the next tracker task: define and enforce one proposal-ID grammar across the Rust policy, TypeScript sidecar client and published security-decision schema.
- Created draft PR [#179](https://github.com/Veeresh-11/Loco-Agent/pull/179), branch `fix/canonical-proposal-id-validation`, based on `build/authority-native-artifact-matrix`.
- Exact implementation head: `1f98dfb15a1382ea5234571ab9c13572303f2865`.
- Added shared fixture `contracts/proposal-id-vectors.json` (commit `9181d20e5be2af5b6ec9938385d4b29d32f96254`) with valid and invalid cases: 1 and 128 character boundaries, 129 characters, empty and whitespace values, LF, CR, U+2028, U+2029, non-ASCII letters and emoji, NUL, C0 control and DEL.
- Canonical grammar: **1–128 ASCII bytes**, each character from `[A-Za-z0-9._:-]`. No Unicode, whitespace, controls or line terminators.
- Rust exports `is_valid_proposal_id` and rejects nonconforming proposals during policy evaluation.
- TypeScript uses a dedicated `isValidProposalId` predicate based on explicit disallowed-character detection, avoiding JavaScript `$` end-anchor acceptance of a final line terminator. Existing request-ID validation is unchanged.
- JSON Schema now has the matching allowed-character pattern and a disallowed-character guard, alongside the 1–128 length bounds.
- Rust unit tests and TypeScript client tests both read the same JSON vector file.

### Validation status
- Exact-head TypeScript CI run [#47386954573](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47386954573): **in progress** at tracker update.
- Exact-head Rust Core Tests run [#47386954543](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47386954543): **queued/in progress** at tracker update.
- Exact-head Contract Validation run [#47386957570](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47386957570): **in progress** at tracker update.
- Authority Native Artifact Builds run [#47386954517](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47386954517): **queued** at tracker update.
- No test result is claimed until the exact-head jobs finish. Independent security review is pending; PR #179 remains draft/open.

### Branch inventory and coding-review register
- Re-fetched both live branch pages: **182 unique live branch names** (100 + 82).
- The prior register tally was 56 reviewed / 124 pending / 1 tracker-only row. Added `fix/canonical-proposal-id-validation` as a pending independent-review row: **56 reviewed / 125 pending / 1 tracker-only row / 182 total**. Product branches: 181; reviewed + pending = 181.
- **All product branches reviewed: NO.** All 125 pending product branches remain in the existing Coding Review backlog.
- Branch search provides branch names only, not exact current head SHAs. This is a live name census and row-status reconciliation, not a verified current-head audit of every branch.
- PR #178 remains open/draft, exact-head Rust and contract CI green; independent review pending. PR #177 remains open/unmerged. PR #179 is open/draft with validation pending. PR #140 remains open/draft.
- No PRs were merged or closed and no branches were deleted.

### Next task
- Poll all four exact-head CI workflows for PR #179, resolve any failure and record final outcomes.
- Obtain independent review for PR #178 duplicate-aware raw-frame parsing and PR #179 cross-language identifier parity. Do not merge either based solely on CI.
- After proposal-ID parity passes review, continue the protocol 2.1 shared fixture and explicit version/capability negotiation design. Keep privileged execution disabled.


### Register head refresh — 2026-12-04 (canonical proposal-ID design update)
- Refreshed `build/authority-native-artifact-matrix` to current PR #140 head `717b0b92a89020c4f0d80033e20bb529924fa888` after the security design document update. Parent branch remains pending full code review; this head refresh does not count as review.
- PR #179's base branch has advanced through documentation-only commits after PR creation. Recheck mergeability/base integration before any merge decision; do not treat the original PR base SHA as current.


### PR #179 CI poll — 2026-12-04
- Contract Validation #47386957570 has completed **successfully**.
- TypeScript CI #47386954573 remains **in progress** on Node 20 and Node 22.
- Rust Core Tests #47386954543 remains **in progress** across its platform matrix; Ubuntu 22.04, 24.04 and 26.04 jobs have completed successfully, with macOS and Windows jobs still running/queued.
- Authority Native Artifact Builds #47386954517 remains **in progress/queued**; Linux x86_64 binary build has passed, remaining platform builds are running/queued.
- PR #179 exact head remains `1f98dfb15a1382ea5234571ab9c13572303f2865`, draft/open. Independent review has not yet been submitted. Do not mark this task complete or merge until exact-head Rust and TypeScript CI and independent review pass.


### Register head refresh — 2026-12-04 (PR #140 CI-status documentation commit)
- Refreshed `build/authority-native-artifact-matrix` to current PR #140 head `5af091bb290ba45bbef46320fd932873aaaef24d` after recording the PR #179 CI poll in the security design. Parent branch remains pending full review.


## Coding-review continuation — 2026-12-04 (PR #179 proposal-ID decision correlation)

### Task executed
- Followed the tracker next task: poll PR #179 exact-head CI, inspect failures, review the TypeScript proposal-ID validation and response decision path, and update the relevant security design.
- Reviewed PR #179 original head `1f98dfb15a1382ea5234571ab9c13572303f2865`, exact TypeScript Node 20/22 job logs, Rust matrix and artifact job status, shared proposal-ID vectors, Rust policy validator, TypeScript client, tests and schema.
- Exact source findings and remediation are recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md`, updated at commit `8de81d5b316d5cc8600688039fee7a355105a2e4`.

### Results and remediation
1. **CI failure confirmed:** TypeScript CI run #47386954573 failed on both Node 20 and Node 22. Compilation passed. The shared-vector test failed because the fake sidecar returned a fixed `p-1` decision for every valid input, while the test expected all other valid IDs to reject. The client accepted the response because it did not bind the returned proposal ID to the submitted proposal ID.
2. **Security defect confirmed:** `RustSidecarClient.evaluate` did not validate the submitted proposal ID before transport and response validation did not enforce canonical grammar or exact proposal-ID equality. A well-formed but unrelated decision could be accepted for a different submitted proposal.
3. **Fixed on PR #179:** client now validates the submitted proposal ID before transport; returned decision IDs must satisfy the canonical grammar and equal the submitted ID. Invalid/mismatched responses fail closed and terminate the sidecar.
4. Updated the fake authority to echo the submitted proposal ID for shared valid vectors, and added a separate mismatched-proposal response regression that asserts rejection and termination.
5. PR #179 new exact head: `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`. Client fix commit `2d5b3040aee0adc1a527d8fc2a8c9bd1365026a2`; fixture test correction `5d8eedd763532f7fd405f2cff093dc490c35e78e`; explicit mismatch test commit `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`.

### Validation and review status
- Original-head Contract Validation #47386957570 passed.
- Original-head TypeScript CI #47386954573 failed on both Node versions: 38 tests passed and the shared-vector test failed. Rust Core Tests had eight of nine jobs successful with macOS 15 arm64 still queued at last poll; native artifact builds had three target jobs successful with aarch64 macOS queued. These are not final all-green results.
- Fresh exact-head workflows for `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`: Contract Validation #47387739935, Rust Core Tests #47387739901 and Authority Native Artifact Builds #47387740534 were pending at last poll. TypeScript CI was not yet present in the PR-event run list. Do not claim new-head CI green.
- PR #179 remains draft/open; independent review submissions and inline threads remain absent. Metadata reported mergeable=false immediately after the head update; recheck after GitHub recalculates. No merge or closure.
- PR #178 remains draft/open; its exact-head Rust Core Tests and Contract Validation passed, but no independent review submissions or inline threads were found. Keep independent review pending.
- No privileged approval, writes, patch application or command execution were enabled.

### Branch inventory and coding-review register
- Re-fetched both live branch pages: **182 unique branch names** (100 + 82). Compared each live name against the tracker content: **182/182 names are present**; no new branch-name entry is missing from the tracker text.
- Reconciled the current recorded row status: **56 reviewed / 125 pending / 1 tracker-only documentation row / 182 total**. Product branches: 181; reviewed + pending = 181.
- **All product branches reviewed: NO.** All 125 pending product branches remain in the existing Coding Review backlog. This name reconciliation does not verify current head SHAs: branch search returns names only. Exact-head refresh for every branch remains outstanding.
- Refreshed parent branch `build/authority-native-artifact-matrix` to security design commit `8de81d5b316d5cc8600688039fee7a355105a2e4`; parent branch remains pending full 83-path review.

### Next task
- Poll all fresh exact-head PR #179 workflows, inspect TypeScript and Rust failures if any, and re-review the updated client at the final CI head. Obtain independent reviews for PRs #178 and #179; do not merge solely on CI.
- Once proposal-ID grammar and exact response correlation pass independent review, continue the protocol 2.1 shared fixture and explicit version/capability negotiation design. Preserve protocol 2.0 and keep privileged operations disabled.

### Change log — 2026-12-04
- Found and fixed the PR #179 client decision-correlation gap exposed by the shared-vector CI failure; added a mismatched-decision regression and updated the fake authority to echo request IDs.
- Updated the security design with exact source findings, CI evidence, remediation commits and outstanding independent review.
- Reconciled live branch names to 182; status remains 56 reviewed / 125 pending / 1 tracker-only. **All product branches reviewed: NO.** Exact live head SHA verification across all branches remains outstanding.


## Coding-review continuation — 2026-12-04 (PR #179 exact-head validation poll and branch inventory refresh)

### Task executed
- Re-opened the canonical tracker on `docs/project-progress-tracker` and verified its next queue item: poll PR #179 exact-head workflows, re-check the updated proposal-ID client and shared parity tests, and refresh the full branch-name inventory.
- PR #179: `fix/canonical-proposal-id-validation`, head `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`, base `build/authority-native-artifact-matrix`; remains open/draft and GitHub reports mergeable at this check.
- Reviewed the complete PR #179 patch across `contracts/proposal-id-vectors.json`, `contracts/security-decision.schema.json`, Rust policy validation, TypeScript sidecar request/response validation and Jest tests. The patch defines the canonical proposal ID as 1–128 ASCII bytes in `[A-Za-z0-9._:-]`, rejects invalid input before transport, requires returned decision ID equality with the submitted ID, and uses common Rust/TypeScript vectors.

### Exact-head CI evidence
- TypeScript CI run [#47387740104](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47387740104): completed successfully on the current PR head.
- Contract Validation run [#47387739935](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47387739935): completed successfully on the current PR head.
- Rust Core Tests run [#47387739901](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47387739901): not complete at this poll. Seven of nine jobs had passed (Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 Intel and macOS 26 Intel); macOS 26 arm64 was in progress and macOS 15 arm64 queued.
- Authority Native Artifact Builds run [#47387740534](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47387740534): queued; no target/package result claimed.
- PR #179 review submissions: none. Inline review threads: none. Independent review remains pending. Status remains **partially validated; Rust matrix/artifact checks and independent review outstanding**. No approval, write, patch or command capability is enabled.

### Branch inventory and code-review status
- Re-fetched both branch-search pages: **182 unique live branch names** (100 + 82).
- The current tracker branch text has a prior exact-head review ledger of **56 reviewed / 125 pending / 1 tracker-only documentation row** (182 total). This is the last row-status accounting recorded by the canonical tracker; no branch-search SHA is provided by the connector, so this pass cannot refresh every live branch head SHA.
- **All product branches reviewed: NO.** Keep the 125 pending product branches in the existing coding-review backlog. The two latest fix branches (#178 and #179) are present in that tracker history as pending review entries; this pass does not count either as reviewed because independent review is absent and #179's full CI is unfinished.
- The repository currently has at least the 182 enumerated branches. Branch names matching the inventory do not establish current-head review. Full open-PR census and exact per-branch SHA refresh remain part of the secondary audit; do not close branches or PRs during this phase.

### Review disposition and next task
- No new defect was confirmed in the scoped PR #179 patch re-review. Positive checks: canonical ID validator is applied before request transport and to decision responses; returned ID equality is enforced; shared vectors cover ASCII boundaries and invalid Unicode/control/line-separator examples.
- Keep the parent branch `build/authority-native-artifact-matrix` pending its cumulative review ledger and inherited security findings. Keep PRs #178 and #179 open/draft pending independent review and exact-head CI.
- Next: finish PR #179 Rust Core Tests and native artifact workflow; if either fails, inspect job logs and fix on the same feature branch with a fresh exact-head run. Then obtain independent review for #178/#179. After those gates, continue the planned protocol 2.1 fixture and capability-negotiation design; protocol 2.0 remains unchanged.
- No PRs were merged/closed and no branches were deleted. The final secondary audit remains scheduled after implementation tasks are complete.

### Change log — 2026-12-04
- Revalidated PR #179's current exact-head TypeScript and Contract Validation success; Rust matrix remained 7/9 passed with two macOS jobs incomplete; native artifact workflow queued.
- Refreshed live branch inventory to 182 unique names. Preserved 56 reviewed / 125 pending / 1 tracker-only status and **All product branches reviewed: NO**; no false claim of complete code review was made.


## Coding-review continuation — 2026-12-04 (follow-up polling and protocol-v1/v2 integration review)

### Follow-up validation poll
- Rechecked PR #179 head `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8` after the prior tracker entry. TypeScript CI #47387740104 and Contract Validation #47387739935 remain successful. Rust Core Tests #47387739901 and Authority Native Artifact Builds #47387740534 remain queued/incomplete; no additional pass is claimed.
- PR #179 review submissions and inline review threads remain empty. PR #178 also has no review submissions/threads. Both remain open/draft and require independent review.

### Next source-review portion completed — PR #93 and PR #137
- Reviewed the complete PR #93 patch (bounded v1 stdio sidecar, strict DTOs, frame reader, request-ID/session limits, subprocess tests, protocol/roadmap documentation) and the complete PR #137 patch (protocol v2 actual-handler adversarial tests plus portable-path control additions).
- PR #93 head: `9b884836ee1b76aee60be0217d478edb124263db`; base `design/rust-sidecar-stdio-protocol`.
- PR #137 head: `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f`; base `impl/authority-protocol-v2-session-state`.

### Findings and dispositions
1. **PR #93 — critical protocol boundary remains legacy v1:** its binary advertises/accepts protocol `1.0`, and the source creates a standalone policy-evaluation sidecar separate from the current v2 Rust authority. It must not be treated as production authority or merged as if it were the v2 implementation. The PR's own documentation correctly says there is no TypeScript process launcher, no integrated activation, no parent lifecycle/deadline enforcement and no privileged capability.
2. **PR #93 — duplicate JSON members are not rejected:** every frame is first materialized as `serde_json::Value`, then DTO deserialization with `deny_unknown_fields` occurs. Duplicate members can be collapsed before strict DTO validation. The later PR #178 raw-frame duplicate-aware parser addresses the v2 handler path, but this v1 source remains separate and should be retired/superseded or receive equivalent parsing only if this v1 path is intentionally retained.
3. **PR #93 — frame reader should be checked for unread-buffer preservation:** `read_frame` calls `reader.take(...)` on a borrowed `BufRead` for each frame. The `Take` wrapper is dropped after one line. Verify with a multi-frame test that bytes buffered beyond the first newline remain available on the underlying reader; add a test containing hello, evaluate and shutdown in one write (the current integration test does this and is useful evidence), and retain the successful test result only for the exact head on which it ran.
4. **PR #93 — process request cap boundary:** the request counter increments for evaluate messages, while the post-loop `seen_ids.len() >= MAX_REQUESTS_PER_PROCESS` check also counts hello and may terminate before the documented 4,096 total-ID boundary. Define whether the limit includes handshake/shutdown and test N-1/N/N+1 explicitly. Keep this bounded, but make the contract exact.
5. **PR #137 — test coverage is valuable but scoped:** actual handler tests exercise duplicate request IDs across frames, unknown DTO fields before registry access, cross-version request rejection, duplicate hello, EOF cleanup, oversized follow-up frames, generic invalid workspace error/no path disclosure, and retained-root cleanup after EOF. These tests do not detect duplicate JSON object members within a single frame; the #178 parser is the dedicated fix for that separate condition.
6. **PR #137 — no confirmed patch defect in the added tests:** the invalid workspace test confirms a generic error and successful subsequent shutdown; the EOF test closes/removes the selected root after handler exit to verify retained descriptor cleanup. This is a scoped review, not independent security certification.
7. Do not treat any v1/v2 policy result as a human approval or execution token. Rust authority integration, authenticated user presence and the complete capture→approval→freshness→consume flow remain unimplemented/blocked in the inspected integration path.

### Repository branch and PR status
- The live branch-name census remains **182 unique branches** (100 + 82). The canonical tracker continues to record **56 reviewed / 125 pending / 1 tracker-only documentation row** as its latest exact-head register accounting; this pass did not complete a full branch or parent 83-path audit.
- **All product branches reviewed: NO.** Neither #93 nor #137 is being reclassified as a fully reviewed branch from this scoped patch review; the parent `build/authority-native-artifact-matrix` remains pending its cumulative ledger and inherited findings.
- PR #93 and #137 remain open/draft. PR #177 remains open; #178 and #179 remain open/draft. No PR was merged/closed and no branch was deleted.

### Next task
- Continue the parent branch ledger with the remaining source-level DTO/handler integration paths, prioritizing the exact v2 operation routing and client protocol negotiation. Reconcile the stale v1 sidecar path against the current v2 implementation and decide whether v1 is to be explicitly retired/superseded, rather than maintaining two competing authority protocol paths.
- Poll PR #179's Rust Core Tests and Native Artifact Builds until terminal; inspect failed job logs if applicable. Then obtain independent review for #178/#179. Keep protocol 2.0 wire shape stable and privileged writes/patch application/commands disabled.

### Change log — 2026-12-04
- Completed scoped review of PR #93 v1 stdio sidecar and PR #137 v2 adversarial handler tests. Recorded v1 protocol/duplicate-key/cap-boundary concerns and confirmed the #137 test scope does not replace raw-frame duplicate-member rejection.
- Reconfirmed branch inventory at 182 unique names; preserved 56 reviewed / 125 pending / 1 tracker-only accounting. **All product branches reviewed: NO.** PR #179's Rust/artifact workflows still incomplete; no merge or cleanup action taken.


## Coding-review continuation — 2026-12-04 (protocol-v2 DTO, handler routing and negotiation review)

### Task executed
- Followed the latest tracker task by continuing the parent `build/authority-native-artifact-matrix` source ledger through Rust v2 DTOs, v2 handler operation routing, Rust session budget, TypeScript sidecar client and current v1-only stdio schema.
- Parent PR #140 was refreshed before review. Its head before the security-document update was `8de81d5b316d5cc8600688039fee7a355105a2e4`; the updated security design is committed on the same branch at `82953692479ca20939cdb38f45dbdb28c7f140cf`.
- Exact source blobs and detailed findings are recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md`, now updated to blob `052f82ffd14ed7e84d28933c2918200d1aa69819`.

### Results
1. **High — no relative-path UTF-8 byte ceiling** in Rust `CaptureWorkspaceFileRequestV2::validate` or TypeScript `captureWorkspaceFile`. Frame limits do not replace a path-specific bound. Add a shared constant, enforce before native request construction/transport, and test max/max+1 including multibyte paths.
2. **High — handler bypasses declared response DTOs.** Registered/captured/revoked response structs exist, but success/error frames are built with ad-hoc `json!` values. Use typed response/error DTOs and validate serialized output against explicit versioned fixtures/schema.
3. **High — negotiation is not implemented.** Rust and TypeScript hard-code protocol 2.0; the server sends a fixed capability list and the client requires all four. No supported-version list, selected-version negotiation or optional 2.1 capability gate exists. Keep 2.0 stable; define additive 2.1 negotiation separately with explicit downgrade rejection.
4. **Medium — capability state is not operation-gated.** The client stores capabilities and exposes `hasCapability`, but operation methods do not check their individual capability. This is not currently exploitable under the all-required 2.0 handshake, but must be corrected before optional capability negotiation.
5. **Medium — request budget includes hello.** Rust session and TypeScript client both count hello toward the 4,096 per-process budget. This is consistent in code, but the protocol contract must explicitly state the accounting semantics and test the cross-language exact boundary.
6. Positive controls: typed request DTOs reject unknown fields; handler routes workspace operations through Rust-owned registry handles; captured bytes remain internal and only an acknowledgement is returned; shutdown drops the registry. No patch or command endpoint is present.
7. **Inherited integration blocker:** the parent branch still contains the generic-Value inbound parser and pre-PR #179 client decision validation. PRs #178/#179 remain separate child branches and their changes are not present in this parent head. Do not mark child fixes integrated.
8. No runtime code or tests were changed/executed in this review pass. This is a scoped implementation-source review, not independent security approval.

### Exact-head CI refresh
- PR #179 head `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`: TypeScript CI #47387740104 passed; Contract Validation #47387739935 passed; Rust Core Tests #47387739901 completed successfully.
- Authority Native Artifact Builds #47387740534: Linux x86_64, Windows x86_64 and macOS x86_64 builds passed; macOS arm64 remained queued at this poll. Do not report the artifact matrix fully green.
- PR #178 and #179 review submission lists currently contain no independent reviews. Both remain pending independent review; no merge decision is made.

### Branch inventory and review register
- Re-fetched all branch pages: **182 live unique branch names** (100 + 82). All 182 names are present in the tracker text; **0 live branch names are missing**. The existing Coding Review backlog remains the authoritative list; no duplicate branch rows were added.
- Current recorded register status remains **56 reviewed / 125 pending / 1 tracker-only documentation row / 182 total** (181 product branches). **All product branches reviewed: NO.**
- The branch API returns names only. This census verifies name coverage, not that every stored reviewed SHA still matches the current live head. Exact-head refresh of every branch remains outstanding.
- Parent branch remains pending its full 83-path unique-delta review and inherited findings. PR #140 remains open; PRs #178/#179 remain open. No PRs were merged/closed and no branches were deleted.

### Next task
- Implement the shared relative-path UTF-8 byte ceiling and typed response DTO serialization with cross-language/schema fixtures on a dedicated child branch; preserve protocol 2.0 wire compatibility.
- Then draft and review the additive protocol 2.1 supported-version/capability negotiation contract before implementation. Keep the approval-binding challenge capability disabled until independent design review and shared fixtures pass.
- Continue the parent 83-path ledger and then take the next pending exact-head product branch from the existing register. Do not mark the parent branch reviewed until every unique changed path, inherited finding, exact-head CI and independent review is reconciled.
- Keep privileged writes, patch application and command execution disabled. Run the scheduled repository-wide secondary audit only after implementation and primary review tasks are complete.

### Change log — 2026-12-04
- Added the protocol-v2 DTO/handler/client review findings to `docs/security/CONTROLLED_WRITE_DESIGN.md` and recorded the current PR #179 Rust/TypeScript/contract/artifact workflow status.
- Reconciled 182 live branch names to the existing tracker; no branch-name gaps. Preserved 56 reviewed / 125 pending / 1 tracker-only and **All product branches reviewed: NO**.


## Implementation continuation — 2026-12-04 (protocol-v2 path byte ceiling and typed response DTOs)

### Task executed
- Implemented the next tracker task on `fix/v2-relative-path-byte-limit`, draft PR [#180](https://github.com/Veeresh-11/Loco-Agent/pull/180), based on parent `build/authority-native-artifact-matrix`.
- Current exact PR head after adding shared cross-language boundary vectors and recording them in the security design: `2e5269b8d64f800c95bccea86e185a90ef09dbc4`.
- Added a 4,096-byte UTF-8 relative-path ceiling to Rust `CaptureWorkspaceFileRequestV2::validate` and TypeScript `captureWorkspaceFile`; validation precedes snapshot request construction/transport.
- Added a shared JSON fixture with 4,096/4,097-byte ASCII and multibyte vectors; Rust DTO tests and TypeScript client tests both consume the same fixture.
- Added `contracts/authority-protocol-v2-capture-request.schema.json`, documenting the normative UTF-8 byte limit and JSON Schema character-count caveat.
- Updated the v2 handler to serialize workspace registered/captured/revoked and error responses through typed DTOs; hello/shutdown response serialization also uses typed local structs. Added exact-shape Rust serialization tests for workspace success/error DTOs.
- Protocol 2.0 wire shapes are unchanged. No write, patch, or command capability was introduced.

### Validation status
- GitHub patch re-fetch confirms five implementation/contract/test files plus the security-design record (six changed files total) at the exact PR head.
- Rust unit tests and a dedicated TypeScript boundary test were added for exact-limit and over-limit ASCII/multibyte paths. Exact-head TypeScript CI #47390601194 passed on Node 20 and Node 22; Rust Core Tests #47390600940 and Authority Native Artifact Builds #47390600989 remain queued/in progress, and Contract Validation #47390601187 remains in progress at last poll.
- Latest exact-head workflow evidence: TypeScript CI #47390601194 passed both Node 20 and Node 22; Contract Validation #47390601187 is still running; Rust Core Tests #47390600940 and Authority Native Artifact Builds #47390600989 are still running/queued. No overall CI-green claim is made.
- PR #180 is draft/open with zero submitted reviews and zero inline review threads in the current result. Independent review remains required.
- The dedicated TypeScript boundary test and Rust boundary tests now consume the same shared cross-language fixture. Contract Validation passed on the prior implementation head; verify it again on the latest head.

### Live branch census and coding-review register
- Re-fetched all branch pages after creating the implementation branch: **183 live unique branch names** (100 + 82 + 1); the final page after cursor `MTgz` was empty.
- The 184 branches comprise 183 product branches plus the tracker-only documentation branch.
- Added `fix/v2-relative-path-byte-limit` to the existing Coding Review backlog as pending review. The other live branch names remain represented in the existing register.
- Current register accounting: **56 reviewed / 127 pending / 1 tracker-only / 184 total** (183 product branches).
- **All product branches reviewed: NO.** Branch-name coverage is not exact-head review; 127 product branches remain pending and exact-head refresh across all branches remains outstanding.
- PR #180 is a new draft implementation candidate; PR #140 parent remains pending the cumulative 83-path review and inherited integration findings. No PR was merged/closed and no branch was deleted.

### Next task
1. Complete Rust and TypeScript test execution at the exact #180 head and wire the focused v2 schema plus byte-boundary fixtures into contract CI.
2. Obtain independent review of #180; do not merge based only on source presence.
3. After the #180 Rust/native matrix reaches terminal status and independent review is requested, continue the next pending exact-head branch and the parent branch's remaining unique-path ledger.
4. Draft the additive protocol 2.1 supported-version/capability negotiation contract while keeping v2.0 strict.
5. Keep privileged writes, patch application and command execution disabled until all native filesystem, authority, approval and independent review gates pass.

### Change log — 2026-12-04
- Implemented v2 relative-path UTF-8 byte checks in Rust and TypeScript, added shared cross-language boundary vectors consumed by both test suites, added Rust DTO serialization tests and a focused request schema, and routed v2 handler responses through typed DTOs.
- Opened draft PR #180. Runtime tests and exact-head CI remain unverified; independent review pending.
- Refreshed branch census to 184 names and added the new implementation branch to the existing review backlog. Preserved **All product branches reviewed: NO**.


## Coding-review continuation — canonical digests and audit-event contract parity (2026-12-04)

### Exact-head scope
- Continued the parent branch `build/authority-native-artifact-matrix`; parent PR #140 is open/draft. Its review-document update advanced the branch head to `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`.
- Compared parent branch against `main`: **515 commits ahead / 49 behind / 83 changed files**. The 83-path unique-delta ledger remains open.
- Reviewed `core/loco-core/src/canonical_action_digest.rs`, `canonical_snapshot_digest.rs`, `audit_event.rs`, `workspace_snapshot.rs`, `portable_path.rs`, `lib.rs`, the canonical action digest specification, Rust/TypeScript/Python digest examples and audit-event schema/tests. Exact source blob IDs and findings are recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md` (commit `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`).

### Review results
1. **Medium — audit-event schema/Rust validator parity gap.** Rust rejects whitespace-only event/task/proposal identifiers, blank or over-128-byte detail keys, and detail strings over 2,000 bytes. The JSON Schema allows whitespace-only IDs, empty proposalId, and unbounded detail keys/strings. Conversely, the schema tests enable `FormatChecker` for `occurredAt`, but Rust `AuditEvent::validate` does not validate timestamp syntax or length. Add common positive/negative fixtures and align both validators; syntactic timestamp validation must not be described as timestamp authenticity.
2. **Low — canonical action digest required cross-language edge-case tests are incomplete.** The normative v1 specification requires Unicode UTF-8 byte lengths, absent-vs-present-empty optionals, empty args vs one empty arg, argument boundary/order, field changes and variant changes in all implementations. Rust has partial edge coverage; TypeScript and Python currently test only the three primary fixed vectors. Add the remaining edge cases to both languages and preferably share vectors.
3. **Positive control — canonical digest encoding is domain-separated and unambiguous for the documented fields.** Action/snapshot prefixes differ; strings are length-prefixed UTF-8; integer encoding is big-endian; optionals have explicit presence markers; action variants and argument order are preserved. The spec correctly says a digest is not an approval signature or authorization.
4. **Positive control — snapshot digest binds declared metadata, not acquisition trust.** The snapshot digest covers contract version, workspace ID, path, file kind, byte length, content digest and opaque identity. The snapshot contract correctly disclaims proof of secure acquisition/freshness. Retain the validate-before-digest caller precondition and never treat the digest as native filesystem attestation.
5. **Boundary confirmed — audit DTO is not redaction or trusted-time infrastructure.** The Rust module explicitly does not redact sensitive values or authenticate timestamps; a test shows sensitive scalar content can pass validation. Future storage integration needs a separate classification/redaction policy.

### Validation and branch review status
- This was source-level review only; no source behavior changed and no tests were run in this review segment.
- PR #180 exact head `2e5269b8d64f800c95bccea86e185a90ef09dbc4`: TypeScript CI #47391046930 passed (Node 20/22); Contract Validation #47391046925 passed; Authority Native Artifact Builds #47391047005 passed (four targets plus VSIX packaging). Rust Core Tests #47391046934 has eight successful jobs and one macOS 15 job still queued at latest poll.
- PR #180 remains draft/open; independent review submissions and inline review threads are both zero. It is not counted as independently reviewed or security accepted.
- Re-fetched branch inventory: **183 live unique names**, with **0 live names missing** from tracker text. Recorded row accounting remains **56 reviewed / 126 pending / 1 tracker-only / 183 total**. **All product branches reviewed: NO.** Branch-name coverage does not verify exact current head SHAs.
- Parent `build/authority-native-artifact-matrix` remains pending its complete 83-path ledger, inherited findings, exact-head CI and independent review. No PR was merged/closed and no branch was deleted.

### Next task
1. Poll the final PR #180 macOS 15 Rust job to terminal and obtain independent review before any promotion.
2. Align Rust audit-event validation with `contracts/audit-event.schema.json` and add shared schema/Rust regression fixtures.
3. Complete the required TypeScript/Python canonical-digest edge-case tests.
4. Continue reconciling the parent 83-path unique delta and inherited findings; then review the next pending exact-head product branch.
5. Keep protocol 2.0 stable and privileged writes, patch application and command execution disabled.

### Change log — 2026-12-04
- Reviewed canonical action/snapshot digest implementations and audit-event DTO/schema parity at the parent branch exact head.
- Recorded the audit-event validation/schema mismatch and missing TypeScript/Python digest edge-case coverage in the controlled-write security design.
- Reconciled 183 live branch names to the tracker (0 missing); preserved 56 reviewed / 126 pending / 1 tracker-only and **All product branches reviewed: NO**.


## Implementation continuation — audit-event contract parity (2026-12-04)

### Task executed
- Implemented the next finding from the canonical digest/audit-event review on branch `fix/audit-event-contract-parity`, draft PR [#181](https://github.com/Veeresh-11/Loco-Agent/pull/181), based on parent `build/authority-native-artifact-matrix`.
- Current PR #181 source head: `8b8273eb6672f33fefd83d7a795449a7e295ec55`; the security-design implementation record is included on the branch.
- Rust `AuditEvent::validate` now checks bounded RFC3339 syntax/calendar shape, non-whitespace identifiers, and detail key/string character bounds consistent with the schema.
- Updated `contracts/audit-event.schema.json` for matching identifier, timestamp, detail-key and detail-string bounds, and explicit null values accepted by Rust Option fields.
- Added Rust and Python regressions for invalid/valid timestamps, whitespace identifiers, oversized detail keys/strings, and explicit null optionals.
- Contract Validation initially failed at #47392412346 because the workflow environment did not register date-time in jsonschema's FormatChecker; the workflow now pins `rfc3339-validator==0.1.4` and the test asserts that the checker is active. The initial failure is recorded and not hidden. Contract Validation #47392855340 subsequently passed on latest exact head `8b8273eb6672f33fefd83d7a795449a7e295ec55`; Rust Core Tests #47392855298 and Authority Native Artifact Builds #47392855360 remain in progress/queued.

### Validation status
- PR #181's initial Contract Validation run #47392412346 failed: 21 passed / 1 failed because date-time FormatChecker was not registered. The workflow dependency and test were corrected.
- Follow-up runs #47392736768, #47392576900 and #47392412346 were cancelled or failed during rapid branch updates; no successful run on the latest exact head has yet been observed. Latest-head Rust Core Tests and Contract Validation remain **unverified**. Native artifact builds are not a substitute for Rust tests.
- PR #181 remains draft/open with zero review submissions and zero inline review threads. Independent review is pending.
- PR #180 exact head `2e5269b8d64f800c95bccea86e185a90ef09dbc4` now has all four workflows successful: TypeScript CI #47391046930, Contract Validation #47391046925, Rust Core Tests #47391046934 (9/9 jobs), and Authority Native Artifact Builds #47391047005 (four native targets plus VSIX packaging). PR #180 still has no independent review; CI success is not security acceptance.
- Live branch census now includes the new PR #181 branch: **184 unique live names**; the refreshed tracker contains every live branch name (0 missing). Exact-head review remains incomplete.

### Next task
1. Obtain fresh exact-head Contract Validation and Rust Core Tests for PR #181; investigate and fix any remaining failure.
2. Complete TypeScript/Python canonical action digest edge-case coverage from the normative v1 spec.
3. Continue the parent 83-path ledger and review the next pending exact-head product branch.
4. Obtain independent reviews for #180 and #181 before promotion. Keep v2.0 stable and privileged operations disabled.

### Change log — 2026-12-04
- Added Rust audit-event timestamp/identifier/detail bounds and aligned JSON Schema semantics, with Rust/Python regression coverage and a pinned RFC3339 checker in Contract Validation.
- Preserved explicit limitation: audit-event validation does not provide redaction, trusted time, storage or authorization.


## Implementation continuation — canonical action digest v1 edge vectors (2026-12-04)

### Task executed
- Completed the next tracker task on branch `test/canonical-action-digest-edge-vectors`, draft PR [#182](https://github.com/Veeresh-11/Loco-Agent/pull/182), based on `build/authority-native-artifact-matrix`.
- Exact PR head: `34f51ac1e165ff141e67f44d592aebbb2b72c383`.
- Added shared fixture `contracts/fixtures/canonical-action-digest-v1-edge-cases.json`, consumed by the TypeScript Jest test, Node 24 contract test, and Python unittest.
- Added normative fixed hashes for Unicode UTF-8 byte lengths; absent optional versus present-empty; empty argument list versus one empty argument; one argument containing spaces versus two arguments; argument order; changed field values; and action variant changes.
- Added six digest-inequality pair assertions. Production digest implementations and the v1 wire encoding were not changed.

### Validation and review status
- Exact-head Contract Validation [#47393977598](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47393977598) passed. Job steps confirm Python schema/example tests, Node 24 TypeScript digest runner, and Rust core tests all succeeded.
- The TypeScript Jest contract test also consumes the shared fixture, but the Contract Validation workflow executes the Node 24 test runner rather than the Jest file. Do not claim a separate Jest result from this run.
- PR #182 remains draft/open with zero review submissions and zero inline review threads. Independent review is pending; CI success is not security acceptance.

### Source-review continuation — security decision schema parity
- Continued the parent `build/authority-native-artifact-matrix` 83-path ledger and reviewed `contracts/README.md`, the action-proposal schema/examples/tests, Rust patch validation, the security-decision schema/example/tests and Rust `SecurityDecisionContract`.
- Found a **Low** schema/DTO mismatch: `SecurityDecisionContract.message` is a required Rust `String`, but `contracts/security-decision.schema.json` did not list `message` as required. A message-less response could pass the schema and then fail Rust deserialization.
- Implemented the correction in draft PR [#183](https://github.com/Veeresh-11/Loco-Agent/pull/183), branch `fix/security-decision-required-message`, exact head `9ea7747b10ccc4ce45ea555b21ca99e778fab9e0`: require `message` in the schema and add Python schema plus Rust serde negative regressions. Optional `expiresAt` and `approvalChallenge` remain optional.
- This is a wire-shape correction only. It does not authenticate, correlate or authorize a decision, and it adds no privileged capability.

### Live branch inventory and coding-review status
- Re-fetched the complete paginated branch census: **186 unique live branch names** (100 + 86); the next cursor page was empty. The two new implementation branches are both added to the existing exact-head Coding Review register.
- Current register accounting: **56 reviewed / 129 pending / 1 tracker-only / 186 total** (185 product branches).
- **All product branches reviewed: NO.** The census verifies name coverage, not exact current head review. All 129 pending product branches remain in the existing Coding Review backlog; exact-head refresh and full secondary audit remain outstanding.
- PR #181 remains draft/open: Contract Validation #47392855340 and Authority Native Artifact Builds #47392855360 passed; Rust Core Tests #47392855298 has 8/9 jobs passed and macOS 26 queued. Independent review remains pending.
- PR #183 exact-head Contract Validation #47394373901 is in progress; Rust Core Tests #47394374104 and Authority Native Artifact Builds #47394373912 are queued. PR #183 has no independent review submissions or inline threads.
- PRs #180–#183 remain open/draft as applicable; no PRs were merged/closed and no branches were deleted. Privileged writes, patch application and command execution remain disabled.

### Next task
1. Poll PR #183 exact-head Contract Validation, Rust Core Tests and native artifact builds; fix any failures before updating status.
2. Continue the parent 83-path ledger with the next unreviewed contract/runtime source group, then inspect the next pending exact-head product branch.
3. Obtain independent review for PRs #180–#183; do not treat self-review or CI as independent approval.
4. Preserve protocol 2.0 compatibility and keep privileged writes, patch application and command execution disabled.


## Exact-head branch census and scoped review — 2026-12-04

### Live SHA reconciliation
- Used the paginated GitHub REST branch endpoint, including commit SHAs: page 1 **100**, page 2 **86**, page 3 **0**; **186 unique live branches**.
- Compared live branch names and SHAs with the existing Coding Review register. Added the two missing rows: `fix/canonical-proposal-id-validation` and `fix/rust-authority-duplicate-json-key-rejection`.
- Refreshed stale product-head rows: `build/authority-native-artifact-matrix` to `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`, `docs/local-storage-ipc-security-boundary` to `867cad59ed6c0f2c85b315cf22b7bc72d8b10413`, and `test/macos-diagnostic-c-record-fixtures` to `43402287a16e6aaa5b7f0d16db91962266c2cea7`. The latter two advanced after their previous exact-head reviews and are therefore pending refreshed review.
- The tracker row records its pre-update tip `f566f407e2cae9a44673544d47149c8ae9a46459`; this commit itself advances the tracker branch. No other product branch SHA mismatch remains after this reconciliation.

### Next pending branch review completed — PR #178 and #179
- Reviewed PR #178 at exact branch head `b1b6f5a973b90238ae04536e543389eb19b99fe2` and source blob `c45bacc0ab642ebab86875b76cdf1f26b9198304`. The custom Serde visitor scans every raw frame before value/DTO construction, detects duplicate keys after JSON escape decoding, enforces the 128-level nesting limit, and is applied to both initial hello and follow-up frames. Handler tests cover duplicate hello keys, escaped-equivalent keys, duplicate envelope keys, nested proposal/action keys and excessive nesting. No additional source defect was established in this scoped review.
- PR #178 exact-head validation passed: Rust Core Tests #47385982026 (9/9), Contract Validation #47385982025, and Authority Native Artifact Builds #47385981932 (four native targets plus VSIX packaging). Zero independent review submissions and zero inline review threads; author review is not independent approval.
- Reconfirmed PR #179 at exact head `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`, including Rust, TypeScript and schema changes. The ASCII-only 1–128 byte grammar is consistent across Rust byte checks and TypeScript's allowed-character check; the decision response must match the submitted proposal ID. Exact-head TypeScript CI #47387740104, Rust Core Tests #47387739901 and Contract Validation #47387739935 passed. Native artifact run #47387740534 had three target builds pass, the arm64 macOS build cancelled, and VSIX packaging skipped; artifact validation is incomplete. No independent review submissions were found.
- These are scoped code reviews, not independent approvals. PRs #178 and #179 remain draft/open.

### Updated branch review status
- Exact-head register now contains **186 unique rows** matching **186 live branch names**. Product rows with a changed head after review remain pending until re-reviewed.
- Row-level accounting after reconciliation: **55 reviewed / 130 pending / 1 tracker-only / 186 total**. **All branches reviewed: NO.**
- The parent `build/authority-native-artifact-matrix` remains pending its cumulative 83-path ledger and inherited finding dispositions. The new PR #182 and #183 branches remain pending independent review; PR #181's macOS 26 Rust matrix job is still queued at this check.
- No PRs were merged/closed and no branches were deleted. Privileged writes, patch application and command execution remain disabled.



## Current execution — Windows root review, bounded-snapshot follow-up, and branch census (2026-12-05)

### Canonical tracker and branch census
- Canonical tracker remains `docs/PROJECT_PROGRESS_TRACKER.md` on branch `docs/project-progress-tracker`; this section is an append-only live reconciliation and does not rewrite historical evidence.
- Refreshed paginated branch search: **187 unique live branches** (100 on page 1, 87 on page 2, page 3 empty).
- The prior tracker census recorded 186. Exact quoted-name comparison found one live branch absent from the recorded name register: `fix/native-filesystem-fixture-cleanup`. Add it to the pending register; do not infer that the other branches have current reviewed SHAs merely because their names are present.
- **All branches reviewed: NO.** The census is complete for the current snapshot; exact-head source review is not complete. Historical row-accounting and stale-head counts must be refreshed against the full register before using them as completion metrics. Each branch remains pending until its current head SHA and unique code delta are recorded and reviewed.
- Do not equate a PR review, a branch-name match, a green workflow, or a documentation-only update with review of every commit on a branch.

### PR #52 — Windows native root prototype: exact code-head review and CI complete
- Source review performed against code head `a011062146f225b095d70f371c58d6fb30e47db4`, base branch `security/windows-root-handle-proof` at `07d4ab0415061f93d0be32cac8d0aeda0c364313`. The current PR head then advanced by documentation-only commit `e00dcde4605837d44be0ef7ea7a904792aac9b30`; no Rust source change was introduced by that doc update.
- Reviewed the five-file scope: Windows root-handle code, workflow, Cargo/module wiring, and prototype documentation. The branch now performs handle-bound NTFS-only admission, component-wise handle-relative traversal, reparse/identity checks, expected raw Win32 rename errors, visible symlink skip diagnostics, and a secondary NTFS VHDX selected-mounted-root test.
- Exact code-head Rust Core Tests [#47474130173](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474130173): Ubuntu, Windows and macOS jobs passed. The Windows job successfully prepared the secondary NTFS VHDX, ran `rejects_selected_workspace_that_is_itself_a_volume_mount_point_root`, and detached/verified cleanup. Non-Windows jobs correctly skipped those Windows-only fixture steps.
- Exact code-head Contract Validation [#47474130265](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474130265): passed. GitGuardian [#145529443212](https://github.com/Veeresh-11/Loco-Agent/runs/145529443212): success, no secrets detected across 28 commits.
- A scoped author-side COMMENT review was posted at `a011062...` (review #6201097643); CI reconciliation comment #7433415747 is also recorded on PR #52. This is not independent approval.
- Residual gates: hand-written `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, `NtCreateFile` ABI/calling convention, handle ownership, NTSTATUS and IOSB semantics still require independent Windows-native review and architecture-specific validation. The module at this PR stage remains a directory-root prototype, not a file-snapshot adapter. Keep PR #52 draft/open; do not merge or promote it solely on these tests.
- PR #52 link: https://github.com/Veeresh-11/Loco-Agent/pull/52

### PR #53 — bounded Windows file snapshots: scoped source review and finding
- Current exact code head: `f1e90e5a8f6fd2b0e7487248c1fb8d6ceabe60b8`; base `security/windows-native-root-prototype` at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc). PR remains draft/open and GitHub reports `mergeable=false`. Compare against the declared base is 21 commits ahead / 0 behind; GitHub mergeability remains false, so this compare alone is not proof that the PR can merge.
- Current diff has three files: workflow, Windows root/snapshot source, and Windows prototype security note. Source implements root/descendant handle-bound NTFS admission, x86_64-only compile gate, explicit x64 ABI layout assertions, full 128-bit `FILE_ID_INFO` identity, handle-relative final regular-file open, reparse/directory/hard-link rejection, request/global byte bounds, bounded read of at most limit+1, exact captured-length check, before/after metadata comparison and shared snapshot contract/digest construction.
- Workflow includes a real secondary NTFS VHDX mount, explicit selected-mounted-root and cross-volume traversal test invocations, and detach/cleanup in an `always()` step.
- Exact-head workflow verification returned **no Rust Core Tests and no Contract Validation runs/statuses** for `f1e90e5...`. The only exact-head check is GitGuardian #145563918105, success. Do not infer green CI from PR #52 or older #53 heads.
- Review finding posted on PR #53 comment #7433435988: `rejects_directories_and_pins_open_file_against_rename` still uses broad `.is_err()` assertions for final-file rename and write. These can pass for unrelated ACL/environment errors and do not prove the `FILE_SHARE_READ` policy. Require narrowly asserted raw Win32 status, verify original path remains and moved path is absent, reopen and compare 128-bit identity, and verify bytes remain unchanged after the denied write.
- No formal review submissions or inline review threads were present for PR #53 at the time of review. Independent native FFI/ABI/NTSTATUS/OBJ_DONT_REPARSE review remains required. Metadata before/after checks are best-effort mutation detection, not an atomic workspace snapshot.
- PR #53 link: https://github.com/Veeresh-11/Loco-Agent/pull/53

### Coding-review register and next queue
1. Keep `security/windows-native-root-prototype` registered as scoped self-reviewed at source head `a011062146f225b095d70f371c58d6fb30e47db4`; its current head `e00dcde4605837d44be0ef7ea7a904792aac9b30` is a documentation-only successor. Independent Windows-native approval remains pending.
2. Keep `security/windows-bounded-file-snapshot` pending acceptance. Its source was scoped reviewed at `f1e90e5a8f6fd2b0e7487248c1fb8d6ceabe60b8), but current exact-head Rust/Contract CI is absent and the final-file sharing assertion finding remains open.
3. Add `fix/native-filesystem-fixture-cleanup` as a pending branch row with current SHA to be refreshed from the branch API when the full SHA inventory is rebuilt.
4. Next execution: fix PR #53 final-file share test assertions, run Rust Core Tests on Ubuntu/Windows/macOS and Contract Validation on that exact code head, inspect Windows VHDX fixture setup/test/cleanup job steps, then reconcile the PR ancestry/mergeability via a git-enabled checkout and full resolved-tree diff audit.
5. After #53, continue independent review of Windows native FFI and the remaining branch backlog; do not enable Windows workspace capture until supported-platform, final-file acquisition and snapshot acceptance criteria are signed off.

### Repository disposition
- PRs #52 and #53 remain open/draft; no PR merged or closed and no branch deleted.
- No privileged writes, patch application, approval grants, command execution or sidecar launch enabled.
- Secondary audit, branch consolidation and unwanted-branch/PR cleanup remain deferred until the existing TODOs and reviews are complete.

### Branch register exact-head insertion — 2026-12-05
- New live branch row inserted: `fix/native-filesystem-fixture-cleanup` — head `453f29ea50e233c00aeb8baf18cebb1e55313c32`; status **pending review**. Its current commit message is documentation-only; this does not substitute for inspecting its tree/unique delta.
- Current live branch names: 187. Existing tracker names: 186 of 187. The inserted row closes the name-census gap; exact-head SHA and unique-delta audit remains pending for this branch and for every branch whose tip has advanced since its recorded review.


### Branch review completion — fixture teardown hardening (2026-12-05)
- Reviewed the full unique delta on branch `fix/native-filesystem-fixture-cleanup`, exact head `453f29ea50e233c00aeb8baf18cebb1e55313c32`, parent `6dc89c9e8709141026eb93ac036fb802dedd1a9a`. The delta is documentation-only in `docs/security/NATIVE_FILESYSTEM_CI_MATRIX.md`, recording a genuine cleanup acceptance gap: earlier Linux bind-mount and macOS APFS teardown steps used `set +e` / unconditional success and could report green when unmount/detach failed.
- Reviewed the parent workflow and security matrix. The follow-up commit `6dc89c9...` changes teardown to `set -euo pipefail`, explicitly checks mount state after unmount/detach, and only removes the workspace/image after the mount is confirmed gone. No production source code changed on this branch.
- Exact-head Rust Core Tests run [#47486432742](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47486432742) passed all nine jobs: Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel, and macOS 26 arm64/Intel. GitGuardian check passed. This is CI evidence for the tested jobs, not independent security approval or general platform certification.
- Register status: **scoped source review complete at exact head; independent security review pending**. This branch can be marked reviewed for its one-commit documentation delta only; any subsequent branch-head change requires refreshed review.
- Branch tally remains **187 unique live branches**; **All branches reviewed: NO**. The newly discovered missing branch name has been added and now has an exact SHA and review result. The other pending rows and stale exact-head entries still require refresh against the live SHA census.



## Latest execution and repository-wide coding-review reconciliation — 2026-12-05

### PR #53 — final-file sharing regression test remediation
- Executed test-only code change on `security/windows-bounded-file-snapshot`: commit `eb13f2bffc5bd6304a7f242ab2d80eb77175adc8`.
- In `rejects_directories_and_pins_open_file_against_rename`, replaced broad `.is_err()` checks with explicit Windows raw error-code assertions for `ERROR_ACCESS_DENIED` (5) or `ERROR_SHARING_VIOLATION` (32). Added assertions that the original path remains, rename destination is absent, handle-relative reopen has the same 128-bit identity, and original bytes remain unchanged.
- Security note updated on the same PR branch in documentation-only commit `27bc783019f4da570ff436426e2765e2fded8c3c`. Current PR head is `27bc783019f4da570ff436426e2765e2fded8c3c`; code under test remains `eb13f2b...`.
- Exact code-head GitGuardian check [#145579961040](https://github.com/Veeresh-11/Loco-Agent/runs/145579961040) passed. **No exact-head Rust Core Tests or Contract Validation runs are visible.** The Contents-API commits did not produce these workflow runs in the observed GitHub Actions state; do not claim tests passed. Trigger/re-run the Rust matrix and Contract Validation on the exact code head using a normal PR branch push/authorized workflow trigger, then inspect the Windows job and VHDX teardown.
- PR #53 remains draft/open, GitHub reports `mergeable=false`. The earlier test-quality finding is remediated in source but remains **validation-pending**. Independent native FFI/ABI/NTSTATUS/OBJ_DONT_REPARSE review and full ancestry/tree reconciliation remain required.
- PR #53 link: https://github.com/Veeresh-11/Loco-Agent/pull/53

### Full live branch census and exact-head review backlog
- Re-fetched both pages of the GitHub branches REST endpoint: **187 unique live branches**, no duplicate names; all 187 live branch names are present in the canonical tracker.
- Compared the live SHA of each branch against the SHA recorded nearest its branch entry in the tracker. **114 branch entries have a matching current SHA; 73 branch entries are stale or have no recorded SHA matching the live head.** This is a head-reconciliation metric only; it does not prove that the 114 matching entries have been fully reviewed.
- **All branches reviewed: NO.** The original 73-branch stale/missing exact-head backlog is tracked below; six entries now have scoped exact-head reviews, leaving 67 pending. Two fixture-teardown branches are also recorded here after this pass (one remediation branch and one duplicate branch). Each pending branch still requires current-head comparison, unique commit/diff review, inherited finding disposition and CI/security evidence as applicable. Do not delete branches before the final audit.
- The latest live census contains 188 unique branch names; all 188 names are represented in this tracker after adding the duplicate follow-up branch. The table below is the explicit coding-review queue plus the two fixture-teardown branch records; branch-name presence is not evidence of completed code review.

| Branch | Current live head SHA | Review status |
|---|---|---|
| `architecture/action-contracts` | `9ed6d8d4d5114d955c776cacf36edbd49334ebf0` | Scoped schema/source review complete; full schema/runtime validation and independent review pending |
| `architecture/polyglot-foundation` | `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8` | Scoped documentation review complete; independent review/architecture decision pending |
| `build/authority-native-artifact-matrix` | `d5133c1e58e54982173035c223a993d6eab8b09f` | Workflow-slice remediation CI green; full 83-path branch ledger remains open |
| `ci/automated-quality-gates` | `a86ab0488cda6d67fae63e6a3c881bbef4e97936` | Scoped exact-head review complete; PR #2 closed unmerged; integration/supersession pending |
| `ci/enforce-immutable-authority-action-pins` | `bfcac60fac94875c3c369c585ecc6980ae3a4855` | Scoped finding confirmed; parent exact-head CI fails until child checkout fix is incorporated |
| `ci/lock-authority-cargo-dependencies` | `6a21c60e367ad0951fed6fcea1fadf324a7ad8d2` | Scoped source review complete; stack diverged; reconcile and rerun exact-head CI pending |
| `ci/native-filesystem-platform-matrix` | `480ac803f27096606724b09a6cb49918a32ca53e` | Scoped full unique-delta review complete; cleanup finding remediated in PR #185; independent native review pending |
| `ci/pin-authority-workflow-actions` | `5385c688eb3abd14a39a61425b56d51de48bbc4d` | Scoped workflow review complete; checkout credentials disabled; exact code-head run #47491495866 cancelled by successor push; reconciled superset validation tracked in PR #187 |
| `ci/pin-rust-toolchain-version` | `650092221dce59a3012e6eb766573b6ad5d52e26` | Scoped compiler-pin review complete; old PR #152 base diverged; reconciled replacement PR #187 on current validator stack |
| `ci/pin-rust-toolchain-version-reconciled` | `4da1152b7d23b022f2e2755db31ec614e1830e57` | Reconciled on current PR #145 head; Rust 1.100.0 exact-head CI #47491620928 green; independent review and Cargo-lock stack follow-up pending |
| `ci/vsix-package-boundary` | `e55f4ccb47b6d9ec08816f28d8f455fd6ee8a19c` | Scoped package-boundary review complete; exact code-head CI green; stack reconciliation and independent dependency review pending |
| `consolidation/validated-feature-stack` | `d73d36c932f0a1956ab6b81b45b12bc6e3ec82f0` | Partial high-risk review: patch writer/streaming blockers confirmed; full 20-file review and exact-head CI pending |
| `contract/workspace-read-request-v1` | `22f1afa86f76e5eb57e2c3591b7b1c8244943c01` | Scoped schema/Rust/TypeScript review complete; exact code-head Contract/Rust/TypeScript CI green; independent review and stack acceptance pending |
| `design/approval-snapshot-binding-v1` | `b685ce55cbb59d6da3e215ab00f30af63ac5e703` | Scoped design review complete; implementation-safety addendum present; live base diverged 2 ahead/3 behind; independent review pending |
| `design/authenticated-approval-boundary` | `10102fa6bca5eedd92839f098e921dadd57ab210` | Scoped three-document design review complete; current base ancestry 5 ahead/0 behind; independent platform/authenticator review pending |
| `design/authority-approval-binding-v1` | `bd72f94cf00fea272e1df9987cf60849969e30e5` | Scoped protocol-design/source alignment review complete; current base diverged 2 ahead/13 behind; freshness/registration binding blockers documented |
| `design/rust-sidecar-stdio-protocol` | `2fa3e0c08b025c6b2b91be39c0676d7ea126c8d4` | Scoped protocol/schema review complete; exact-head Contract Validation #47492746655 green; live base diverged 10/4 |
| `docs/complete-typescript-operation-inventory` | `3416964f94bf021ff8295b82d05f21c12a045ed2` | Pending: refresh exact-head review |
| `docs/macos-volume-boundary-validation` | `3f62f2570cb70ec2eb333016fba62d84f06b8cf8` | Pending: refresh exact-head review |
| `docs/project-progress-tracker` | `0f801ec45f5efdc7604756aa7dff3ebead958bfb` | Tracker self-update; documentation-only maintenance branch; SHA will advance with this tracker commit |
| `docs/protocol-v2-production-integration-gap` | `4a2be06d7fcb408b2141c3af7b77882c78d4c720` | Pending: refresh exact-head review |
| `docs/tracker-mainline-reconciliation` | `68653695645854b1a04de12a4fdac4bbc15af8b5` | Pending: refresh exact-head review |
| `feat/macos-bulk-firmlink-preflight` | `ac29b004445a552099d3cdd0887f176af64ae003` | Pending: refresh exact-head review |
| `fix/audit-event-contract-parity` | `bd1872e59337cba2d62ffad54ace4b3d148945da` | Pending: refresh exact-head review |
| `fix/authority-action-pin-validation-checkout` | `bc774e6ccbc6bb9861e922486feb72972d80af18` | Scoped source review complete; exact-head CI green; independent review/stack integration pending |
| `fix/canonical-proposal-id-validation` | `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8` | Pending: refresh exact-head review |
| `fix/linux-snapshot-exact-read-length` | `ce6accc4ca83e1ee4b963da2a631a9d34feeebd6` | Pending: refresh exact-head review |
| `fix/native-filesystem-fixture-cleanup` | `6cff3677c0eaabf8d8c23890843feedd80734c5c` | Scoped workflow review complete; exact code-head Rust CI #47491258840 green on all nine jobs; independent native review pending |
| `fix/native-filesystem-fixture-teardown-verification` | `ae6fc708e1053f46edf1f4ebbc2c5ec2a03fb7c1` | Duplicate of PR #185 remediation; scoped diff reviewed; duplicate PR #186 closed, branch retained for final audit |
| `fix/macos-diagnostic-probe-record-bounds` | `8efafe468260b6a9edfa54132a2225b117cd3c57` | Pending: refresh exact-head review |
| `fix/macos-diagnostic-probe-record-bounds-v2` | `53d9285c7b1410431c095b786f9e1434473ef6c9` | Pending: refresh exact-head review |
| `fix/rust-authority-duplicate-json-key-rejection` | `baab265a19e8a916a5fd2a1dad019f77e5feee07` | Pending: refresh exact-head review |
| `fix/security-decision-required-message` | `311fd2d879d7afe32ce09261ab428b6be1bf223f` | Pending: refresh exact-head review |
| `fix/typescript-sidecar-proposal-binding-and-json-duplicates` | `6883630d7b5c0f9abcddd210a5cb7ef8f19fe2be` | Pending: refresh exact-head review |
| `fix/v2-relative-path-byte-limit` | `2e5269b8d64f800c95bccea86e185a90ef09dbc4` | Pending: refresh exact-head review |
| `impl/authority-protocol-v2-session-state` | `77d0c78b0e6a07685481ff47cba9a58c65ca427a` | Pending: refresh exact-head review |
| `investigate/macos-apfs-volume-identity` | `dc3de28df3b7e4ad19db5f01ddd7f4664cc862a5` | Pending: refresh exact-head review |
| `investigate/macos-fcntl-nofirmlink` | `cdaf70e0fa835f8df61ae13148721f782bcbe779` | Pending: refresh exact-head review |
| `investigate/macos-firmlink-native-records` | `09d9e66718589ae1e10fc36d8adcf001cc74873d` | Pending: refresh exact-head review |
| `investigate/macos-stat-firmlink-flags` | `52202489cb1deafe0cadf8e45b6c4a906a5ce7b2` | Pending: refresh exact-head review |
| `main` | `a9a77ea4d7c2323598684142037650d8b184e655` | Pending: refresh exact-head review |
| `security/approval-store-concurrent-consumption` | `a2cad679a5f9e8402c81c5848ff92450c5f19aa7` | Pending: refresh exact-head review |
| `security/approval-store-input-bounds` | `659b6c07e2331454a46a74576b48ac3993d95975` | Pending: refresh exact-head review |
| `security/bound-approval-challenge-cache` | `f5ea3aab794ecf752a4c107cfeb325d262fc1e92` | Pending: refresh exact-head review |
| `security/invalidate-approval-challenges-on-restart` | `4763e74c1e5c761e5e064d46340587188d0b3523` | Pending: refresh exact-head review |
| `security/linux-intermediate-directory-race-tests` | `c4371895e3d7e447aa05c5a694f2c6d76575c186` | Pending: refresh exact-head review |
| `security/macos-apfs-filesystem-admission` | `d8efb1841a141319317987746e2e9fbdbc2914ec` | Pending: refresh exact-head review |
| `security/macos-firmlink-volume-identity` | `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` | Pending: refresh exact-head review |
| `security/platform-authenticator-review` | `a53dc3190b7ef6c00243d997e432355f164e04aa` | Pending: refresh exact-head review |
| `security/random-approval-challenge-nonce` | `a89300917000fbc08d0fdfa50d48eef9320f6b62` | Pending: refresh exact-head review |
| `security/typescript-operation-regression-gate` | `488fe97d9276570239c29e7964aefa43cdfee5b9` | Pending: refresh exact-head review |
| `security/windows-bounded-file-snapshot` | `27bc783019f4da570ff436426e2765e2fded8c3c` | Pending: refresh exact-head review |
| `security/windows-ffi-x64-abi` | `87d97215e4a054f803ceeaef55d9bb32669566ee` | Pending: refresh exact-head review |
| `security/windows-file-id-info` | `e94279875c9899741dcb20b5f665bb3337e8143d` | Pending: refresh exact-head review |
| `security/windows-native-root-prototype` | `e00dcde4605837d44be0ef7ea7a904792aac9b30` | Pending: refresh exact-head review |
| `security/windows-ntfs-allowlist` | `bbbbe848903cbd26a457e13420df5b6a4a577607` | Pending: refresh exact-head review |
| `security/windows-path-validation-cases` | `4ca1bd706f37fcb03bb994c32af94acd487b2f5e` | Pending: refresh exact-head review |
| `security/windows-root-handle-acquisition-gate` | `a4479cdf55f4d1147c38e23d1cfdfade132e9519` | Pending: refresh exact-head review |
| `security/windows-snapshot-acquisition-design` | `94ce517b222be04dd331958f2135c7d681904dad` | Pending: refresh exact-head review |
| `security/windows-superscript-device-names` | `556b740df65b51841acb44c5cfe6bf7fd7f7744f` | Pending: refresh exact-head review |
| `test/canonical-action-digest-edge-vectors` | `5704ad9fe1847bebb1ee50a72dc06e2b94fe76c1` | Pending: refresh exact-head review |
| `test/linux-distinct-filesystem-mount-boundary` | `a816d32c01b9bc910d0345f7648b74e823299e69` | Pending: refresh exact-head review |
| `test/linux-real-bind-mount-boundary` | `dc5f51419261011d4971076693457bcec7562e17` | Pending: refresh exact-head review |
| `test/macos-15-firmlink-matrix` | `fac19f4c2aaef0bfd5e570dd3b93ff741760db61` | Pending: refresh exact-head review |
| `test/macos-diagnostic-c-record-fixtures` | `45f94636aa586fbfed38f4664b9b860bcb06d626` | Pending: refresh exact-head review |
| `test/macos-firmlink-volume-boundary` | `eb0928ff1519b6c3606823ff41433fbc8ecf2004` | Pending: refresh exact-head review |
| `test/macos-intermediate-directory-swap-race` | `147164f5e28359dc4a3cbb59bc43d8c38c57eb8a` | Pending: refresh exact-head review |
| `test/macos-nested-apfs-mount-boundary` | `b9159e4f41f4338c0386022f293743e41b45c94a` | Pending: refresh exact-head review |
| `test/macos-nested-firmlink-preflight` | `db225ce9e29b73d92afd095b7b028d2fa45f29d8` | Pending: refresh exact-head review |
| `test/macos-nested-system-data-mappings` | `9e36e45b46f4becf4e84fb18d3a465ce84a26257` | Pending: refresh exact-head review |
| `test/windows-intermediate-reparse-race` | `c73b14b31f4e344fc16e0be1e8d9d3cf7a96580d` | Pending: refresh exact-head review |
| `test/windows-obj-dont-reparse-runtime-probe` | `4eb313778707130ff30cfcda75f0a8c2f8d5dc2a` | Pending: refresh exact-head review |
| `test/windows-preexisting-share-conflict` | `94cf0ee88fb34b211b6ba373a0dd78dae854e880` | Pending: refresh exact-head review |
| `test/windows-real-volume-mountpoint` | `2da10facdd8bb2ccc786972e1a1a7b743cc47394` | Pending: refresh exact-head review |
| `test/windows-symlink-reparse-coverage` | `2a7df8bf2d89d95609e78791af262a0bb4b9d2a8` | Pending: refresh exact-head review |
| `test/windows-volume-mountpoint-coverage` | `9f28bfae42f70db1d2e93b23db718db5689ccbf8` | Pending: refresh exact-head review |

### Next execution order
1. Trigger exact-head Rust Core Tests and Contract Validation for PR #53 code head `eb13f2b...`; inspect Windows VHDX setup, both mount tests, and teardown. Treat the test finding as fixed in source but not accepted until these checks pass.
2. Reconcile PR #53's diverged/non-mergeable history using a git-enabled checkout and full graph plus resolved-tree diff; no blind rebase/cherry-pick/merge.
3. Complete independent Windows native FFI/ABI, `NtCreateFile`, `OBJ_DONT_REPARSE`, NTSTATUS and IOSB review.
4. Work through the 73 exact-head backlog rows in priority order, updating each row only after its current tip and unique delta are reviewed.
5. After all existing TODOs are completed, run the scheduled secondary audit, then consolidate branches and close only demonstrably unwanted PRs/branches.

### Disposition
- PR #52 and #53 remain open/draft. No merges, PR closures or branch deletions were performed.
- No production capability was enabled; no privileged writes, approval consumption, process execution or sidecar launch was enabled.



## Follow-up code review — PR #64 Windows x64 FFI gate (2026-12-05)

- Continued the native-filesystem review queue after the PR #53 test remediation. Re-fetched PR #64 at current head `87d97215e4a054f803ceeaef55d9bb32669566ee`, declared base `31f7bc93702ba393d87ce9650f339c92d327ba68`; latest head adds a documentation-only update to the security review note, while the Rust source gate remains unchanged.
- Re-reviewed the complete three-file PR delta. The Rust module rejects Windows targets other than x86_64 and asserts size/alignment/field offsets for `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, `IO_STATUS_BLOCK` and its union. No defect found in this scoped layout-gate diff.
- Exact-current-head Rust Core Tests [#47484483920](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47484483920) passed Ubuntu, Windows and macOS; Contract Validation [#47484483916](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47484483916) passed; GitGuardian [#145563169981](https://github.com/Veeresh-11/Loco-Agent/runs/145563169981) passed.
- Posted scoped review result as PR #64 comment #7433504055. No formal independent review submissions or inline threads were found. **Independent Windows SDK/FFI/security approval remains pending**; layout assertions do not validate `NtCreateFile` parameter semantics, IOSB interpretation, `OBJ_DONT_REPARSE` runtime behavior or all Windows SDK versions. x86/ARM64 remain unsupported. PR #64 stays draft/open.
- PR #64 link: https://github.com/Veeresh-11/Loco-Agent/pull/64

### Updated immediate queue
1. PR #53: trigger Rust Core Tests + Contract Validation on code head `eb13f2b...`; inspect Windows VHDX setup, mount tests and teardown. Its test-quality finding is fixed in source but remains validation-pending. Current docs-inclusive PR head is `27bc783019f4da570ff436426e2765e2fded8c3c`.
2. PR #53: reconcile the diverged/non-mergeable ancestry in a git-enabled checkout; no blind history rewrite.
3. PR #52/#53/#64: obtain independent Windows native FFI/SDK/NTSTATUS/IOSB/`OBJ_DONT_REPARSE` review before enabling the Windows adapter.
4. Continue the exact-head branch backlog already listed above (73 stale/missing head entries from the latest 187-branch census). Exact SHA matches are not automatically proof of completed code review.
5. After all planned TODOs and review gates are closed, run the secondary audit, then consolidate branches and close only confirmed unwanted PRs/branches.

### Current status summary
- Live branches in last complete census: 187 unique. Exact SHA reconciliation: 114 matching / 73 stale or missing. **All branches reviewed: NO.**
- PR #53: source test remediation committed; GitGuardian passed; Rust/Contract exact-head CI not present. Open/draft/non-mergeable.
- PR #64: scoped source review complete; exact-head Rust matrix + Contract Validation + GitGuardian passed; independent review still pending. Open/draft.
- No PRs merged/closed, no branches deleted, and no privileged capability enabled.


## Follow-up coding review — action contract v1 (2026-12-05)

### Branch `architecture/action-contracts` / PR #10
- Refreshed and reviewed the complete PR #10 diff at exact branch head `9ed6d8d4d5114d955c776cacf36edbd49334ebf0`, stacked on `architecture/polyglot-foundation` at `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`. The 7-file contract scope defines untrusted action proposals, security decisions, bounded audit events, and representative JSON examples. It explicitly says schema validation is not authorization and leaves actual path resolution, policy, action-digest binding, replay protection and execution to Rust.
- Found a path-filter defect: the original `workspaceRelativePath` regex rejected `..` segments but accepted `.` segments (`./file`, `foo/./bar`, `foo/.`), contrary to the README's stated behavior. Fixed the schema pattern to reject both one- and two-dot path segments, repeated separators and trailing separators; retained valid slash/backslash relative paths. Updated README wording.
- Targeted regex checks on the corrected pattern: accepted `src/file.ts` and `foo\\bar`; rejected `../secret`, `foo/../bar`, `./file`, `foo/./bar`, `foo/.`, repeated/trailing separators, UNC, drive-qualified and rooted paths. All seven JSON contract/example files were available in the reviewed PR diff; the schema source parsed as JSON. This is targeted pattern validation, **not** full Draft 2020-12 JSON Schema validation.
- Exact-head workflow lookup returned no Actions runs. Full schema validation with `format` assertion and TypeScript/Python/Rust consumer contract tests remain outstanding. GitHub reports PR #10 open/draft and `mergeable=false` (compare: 15 ahead / 0 behind); do not merge based on compare ancestry alone.
- Posted follow-up finding/remediation/validation note as PR #10 comment [#7433579038](https://github.com/Veeresh-11/Loco-Agent/pull/10#issuecomment-7433579038). This is author-side scoped review, not independent approval.
- Branch register: `architecture/action-contracts` updated to exact head `9ed6d8d4d5114d955c776cacf36edbd49334ebf0`; scoped source review complete, independent review and runtime/schema validation pending.

### Branch review tally and next queue
- The live inventory remains **187 unique branches** (100 + 87, no duplicates); all live branch names are represented in this tracker.
- Of the 73 exact-head backlog rows recorded in the preceding census, one (`architecture/action-contracts`) now has a scoped exact-head source review; **72 remain pending**. This is a task-review count, not a SHA-match count.
- **All branches reviewed: NO.** Independent review, exact-head refresh and unique-delta inspection remain pending for the remaining branches; a matching recorded SHA alone is not a completed review.
- Next branch in the ordered backlog: `architecture/polyglot-foundation` (PR #9). Continue with its current exact head and full unique documentation delta. PR #53's Windows matrix/Contract Validation gap also remains an active blocker and must be revisited; no green CI is inferred.
- PR #10 remains open/draft; no PRs merged/closed and no branches deleted. No production authority, privileged write, approval-consumption, process-execution or sidecar capability was enabled.


## Follow-up coding review — polyglot architecture proposal (2026-12-05)

### Branch `architecture/polyglot-foundation` / PR #9
- Refreshed and reviewed the current branch head `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8`. The substantive unique PR scope remains three documentation files: `docs/architecture/POLYGLOT_ARCHITECTURE.md`, `docs/architecture/POLYGLOT_MIGRATION_ROADMAP.md`, and `docs/security/POLYGLOT_THREAT_MODEL.md`. The latest successor commit only corrected stale PR-state evidence in the review note; no architecture behavior or production code changed.
- Scoped review confirms consistent trust boundaries: TypeScript is presentation/integration, Python produces untrusted proposals, and Rust is the authoritative policy/authorization and privileged-operation gate. The threat model covers prompt injection, workspace escape, approval tampering/replay, execution bypass, provider compromise, IPC/resource exhaustion, secret leakage, unsafe mutation, supply-chain risk, local-service misconfiguration and fail-open behavior. The roadmap stages migration behind contracts, adversarial tests, platform validation, rollback and packaging gates.
- No blocking contradiction or actionable defect was established in this documentation-only scope. Remaining decision gates include Python runtime packaging, IPC process ownership/authentication, contract compatibility, integration acceptance criteria and independent security review before privileged implementation. These are explicitly open design decisions; this proposal is not evidence of an implemented or certified boundary.
- Exact-head workflow lookup returned no Actions runs. Current PR #9 base `main` is `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`; compare is 5 ahead / 0 behind and GitHub reports mergeable=true. PR remains draft/open. Mergeability does not replace independent review or architecture approval.
- Updated the stale PR-state note in `POLYGLOT_THREAT_MODEL.md` and posted follow-up review/reconciliation comment [#7433587103](https://github.com/Veeresh-11/Loco-Agent/pull/9#issuecomment-7433587103). No independent review submission or inline thread was found.
- Branch register updated to exact head `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8`; scoped documentation review complete, independent review and explicit architecture decision pending.

### Branch review tally and next queue
- Live inventory remains **187 unique branches**; all live branch names are represented in the tracker.
- Two branches from the prior 73-row exact-head review backlog now have scoped exact-head reviews: `architecture/action-contracts` and `architecture/polyglot-foundation`. **71 remain pending** in that task-review queue. This is not an independent-approval count or SHA-match count.
- **All branches reviewed: NO.** Each remaining branch requires current-head/unique-delta review and applicable validation; exact SHA presence alone does not mean reviewed.
- Next backlog branch: `build/authority-native-artifact-matrix`. Continue reviewing its current exact head and associated PR/workflow evidence. PR #53 remains a separate active Windows snapshot validation blocker.
- PR #9 remains open/draft; no merges, PR closures or branch deletions were performed. No privileged production capability was enabled.


## Follow-up workflow review — native authority artifact matrix (2026-12-05)

### Branch `build/authority-native-artifact-matrix` / PR #140
- Reviewed the current workflow slice at pre-fix head `088f3b5df0efed65fdee2b45c38f78f4c0b790a3`. The exact-head Authority Native Artifact Builds run [#47485606463](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47485606463) passed all four native build jobs (Linux x86_64, Windows x86_64 MSVC, macOS arm64, macOS Intel) and the dependent VSIX packaging/contents-validation job.
- Found a medium workflow trigger gap: both `pull_request` and `push` path filters omitted Rust toolchain files, Cargo manifest/lock files outside `core/loco-core/**`, and `.cargo/**`. Such changes could alter target/compiler/linker configuration or build inputs without triggering native binary build and package verification.
- Remediated in workflow commit `f89b843aae16f877174f009ac50f75dd502f6732`: both filters now include `**/Cargo.toml`, `**/Cargo.lock`, `**/rust-toolchain*`, and `**/.cargo/**`. Recorded the finding and evidence in `docs/security/CONTROLLED_WRITE_DESIGN.md` and posted PR #140 comment [#7433597203](https://github.com/Veeresh-11/Loco-Agent/pull/140#issuecomment-7433597203).
- Current branch/PR head is `d5133c1e58e54982173035c223a993d6eab8b09f`. Exact-head Authority Native Artifact Builds run [#47490484126](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47490484126) completed successfully: all five jobs passed, including the four native build/stage/upload targets and VSIX packaging/contents validation. This validates the trigger-filter remediation.
- Remaining controls: action references are still mutable major tags and Rust still uses floating `stable`; coordinate immutable SHA pinning and a pinned compiler before trusted-main release use. The workflow builds/packages binaries only; it does not sign, attest provenance, verify runtime integrity or authorize launch. PR artifacts remain untrusted.
- PR #140 is open/draft and GitHub reports mergeable=true. This is a workflow-slice review only; the branch's broader cumulative unique-path/security review ledger remains open. No independent approval or merge readiness is claimed.

### Branch review tally and next queue
- Two branches (`architecture/action-contracts` and `architecture/polyglot-foundation`) have scoped exact-head branch reviews completed in this continuation. The native artifact matrix received a scoped workflow-slice review, but its remediation CI and wider branch ledger remain pending.
- **All branches reviewed: NO.** The original exact-head backlog now has 67 pending entries after this branch's scoped unique-delta review; partial reviews do not count as complete until their branch-specific delta and required evidence are reviewed.
- Next backlog row: `ci/automated-quality-gates`. Continue its exact-head workflow/security review while monitoring PR #140 run #47490484126 and the separate PR #53 Windows snapshot CI blocker.
- No PRs merged/closed, no branches deleted, and no privileged production capability enabled.


## Follow-up branch review — automated TypeScript quality gates (2026-12-05)

### Branch `ci/automated-quality-gates` / PR #2
- Re-fetched the exact current branch head `a86ab0488cda6d67fae63e6a3c881bbef4e97936` and reviewed its complete two-file unique PR delta: `.github/workflows/quality.yml` and `.eslintrc.json`. The latest commit only adds `edited` to the PR event types; it does not change build/test/lint behavior.
- Workflow behavior: contents read-only; Node 20/22 matrix; locked `npm ci`; TypeScript compile; Jest; ESLint; 15-minute job timeout; manual `workflow_dispatch`. ESLint config uses the installed TypeScript parser/plugin, but intentionally disables `no-undef`, base `no-unused-vars`, and `no-explicit-any`; TypeScript unused variables are warning-only. This is a useful baseline quality gate, not a strict security/static-analysis boundary.
- Exact-head Quality Gates run [#44119059326](https://github.com/Veeresh-11/Loco-Agent/actions/runs/44119059326) passed both Node 20 and Node 22 jobs. Compare against current recorded main base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0` is 5 ahead / 0 behind.
- PR #2 is **closed unmerged**; the branch remains live and the workflow/config are not present on main at those paths. Preserve the branch until final ancestry/supersession reconciliation; do not reopen, merge or delete it during this review. The Node 20 matrix entry is now past upstream support end-of-life; if this workflow is ever reactivated, refresh the matrix to currently supported Node LTS versions and re-run the complete gate.
- Existing scoped review comment [#6200896382](https://github.com/Veeresh-11/Loco-Agent/pull/2#pullrequestreview-6200896382) remains anchored to this exact head. No independent approval was found.
- Branch status: scoped exact-head review complete; CI green for its historical Node 20/22 matrix; integration/supersession and current-runtime matrix refresh pending.

### Branch review tally and next queue
- Three branches now have scoped exact-head reviews complete: `architecture/action-contracts`, `architecture/polyglot-foundation`, and `ci/automated-quality-gates`. The `build/authority-native-artifact-matrix` review remains partial pending exact-head workflow CI and the broader branch ledger.
- **All branches reviewed: NO.** 70 items remain in the exact-head backlog, in addition to independent-review, integration/supersession and PR #53 validation blockers.
- Next backlog row: `ci/enforce-immutable-authority-action-pins`. Continue with its current head and compare its validator/permissions against the native artifact workflow's outstanding mutable action references.
- No PRs merged/closed, no branches deleted, and no privileged production capability enabled in this continuation.


## Follow-up coding review — immutable action pin validator stack (2026-12-05)

### Parent branch `ci/enforce-immutable-authority-action-pins` / PR #144
- Reviewed the complete one-file unique PR delta at exact head `bfcac60fac94875c3c369c585ecc6980ae3a4855`. It adds a `validate-action-pins` job and makes the native build wait for it.
- **Blocking defect confirmed:** the validator job reads `.github/workflows/authority-native-artifact-builds.yml` but has no checkout step. Exact-head run [#45589370471](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45589370471) fails with the workflow file absent; build/package/attestation jobs are skipped. Its line-oriented regex also misses valid YAML forms such as quoted mapping keys and flow-style mappings.
- Parent PR #144 remains open/draft and non-mergeable. It must not be merged alone. The child PR #145 is the intended correction; parent status remains pending until the fix is incorporated and parent exact-head CI passes. Posted reconciliation comment [#7433620046](https://github.com/Veeresh-11/Loco-Agent/pull/144#issuecomment-7433620046).

### Child branch `fix/authority-action-pin-validation-checkout` / PR #145
- Reviewed the current child head `bc774e6ccbc6bb9861e922486feb72972d80af18`, including the full workflow correction and the accompanying security-review documentation. The validator now bootstraps from pinned `actions/checkout` with `persist-credentials: false`, disables credential persistence on all three checkout steps, and replaces the regex with Ruby's standard-library YAML parser that recursively inspects `uses` mapping values.
- Added validator regression fixtures for quoted mapping keys and flow-style YAML mappings. Local actions beginning `./` are allowed; external action references must have a lowercase 40-character SHA. This is syntax validation only; it does not prove action source/dependency safety or establish runtime trust.
- Exact-head Authority Native Artifact Builds run [#47486102461](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47486102461) passed: validator; Linux x86_64, Windows x86_64 MSVC, macOS arm64 and macOS Intel build/stage/upload jobs; VSIX packaging and four embedded executable path checks. Trusted-main attestation was skipped on the PR event as expected.
- Remaining gates: independent review; incorporate the child fix into the parent stack and rerun parent exact-head CI; pin the Rust compiler version rather than the floating `stable` channel; inspect pinned action source/dependencies; exercise trusted-main attestation under protected-main policy. Posted child review comment [#7433620437](https://github.com/Veeresh-11/Loco-Agent/pull/145#issuecomment-7433620437).
- PR #145 remains open/draft, based on PR #144; no merge or closure performed.

### Branch review tally and next queue
- Four branches now have scoped exact-head reviews complete: `architecture/action-contracts`, `architecture/polyglot-foundation`, `ci/automated-quality-gates`, and `fix/authority-action-pin-validation-checkout`. The artifact-matrix branch remains a partial workflow-slice review pending run #47490484126; parent `ci/enforce-immutable-authority-action-pins` remains blocked by the missing checkout.
- **All branches reviewed: NO.** 69 exact-head backlog items remain pending; this excludes independent review, stack integration and CI remediation gates.
- Next queue branch: `ci/lock-authority-cargo-dependencies`. Continue its exact-head source/lockfile/workflow review. Also poll PR #140 run #47490484126; do not mark its path-filter remediation validated until that run completes successfully.
- No PRs merged/closed, no branches deleted, and no privileged production capability enabled.


## Follow-up coding review — authority Cargo dependency lock (2026-12-05)

### Branch `ci/lock-authority-cargo-dependencies` / PR #153
- Reviewed the current PR/branch head `6a21c60e367ad0951fed6fcea1fadf324a7ad8d2` and its complete three-file unique delta. The substantive code change is `core/loco-core/Cargo.lock` (format v4, 59 package entries with registry checksums) and the native release workflow's `cargo build --locked --release --manifest-path core/loco-core/Cargo.toml` invocation; the latest branch successor only adds the review note in `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- Cross-checked the lockfile placement against `core/loco-core/Cargo.toml`: the lockfile is colocated with the manifest used by the build command. The manifest's declared runtime/dev/target-specific dependencies are represented in the lockfile graph. No concrete lockfile/build defect was confirmed in this scoped review.
- Exact code-head CI at `33ca68877f087fded146f814c33dc56ded80a550`: Contract Validation [#45595708190](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708190) passed; Rust Core Tests [#45595708243](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708243) passed all nine configured jobs; Authority Native Artifact Builds [#45595708957](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45595708957) passed the validator, all four locked native builds, VSIX packaging, four executable archive-membership checks and upload. Trusted-main attestation was skipped on the PR event as expected. No workflow runs are present for the newer docs-only head `6a21c60...`.
- Scope limitation: `--locked` is applied to the release executable build step only; it does not prove every Cargo invocation elsewhere is locked. The lockfile pins the crate graph/checksums, not hosted runner images, linkers/SDKs or external build inputs. PR artifacts remain untrusted release evidence.
- **Stack blocker re-confirmed:** current PR #152 head `650092221dce59a3012e6eb766573b6ad5d52e26` versus #153 head is diverged 6 ahead / 1 behind, merge base `d2a574aaf3446a092c2106a082cbf166ea6c963a`. Current PR #145 head `bc774e6ccbc6bb9861e922486feb72972d80af18` versus #152 is diverged 2 ahead / 2 behind, merge base `e439dd86ae40aed01cf348bc32bc051bef7a74f6`. Thus #152/#153 do not carry the current YAML-aware action-pin validator/checkout fix. Reconcile the full stack in a git-enabled checkout and rerun exact-head CI; do not blind-rebase or merge.
- Posted current stack review comment [#7433630071](https://github.com/Veeresh-11/Loco-Agent/pull/153#issuecomment-7433630071). PR #153 remains open/draft/non-mergeable; independent review and stack reconciliation remain pending.

### Branch review tally and next queue
- Five branches now have scoped exact-head source/documentation reviews complete: `architecture/action-contracts`, `architecture/polyglot-foundation`, `ci/automated-quality-gates`, `fix/authority-action-pin-validation-checkout`, and `ci/lock-authority-cargo-dependencies`. `build/authority-native-artifact-matrix` remains a partial workflow-slice review; `ci/enforce-immutable-authority-action-pins` remains blocked at its parent head until the child fix is incorporated.
- **All branches reviewed: NO.** 68 exact-head backlog items remain pending; independent approvals, ancestry reconciliation and current-head CI are separate gates.
- Next queue branch: `ci/native-filesystem-platform-matrix`. Continue its current-head workflow review. Keep polling PR #140 run #47490484126 until it reaches a terminal state; the Cargo lock stack must be reconciled before integration.
- No PRs merged/closed, no branches deleted, and no privileged production capability enabled.


## PR #140 exact-head CI progress update — 2026-12-05
- Re-polled Authority Native Artifact Builds run [#47490484126](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47490484126) at exact head `d5133c1e58e54982173035c223a993d6eab8b09f`. All four native build/stage/upload jobs completed successfully (Linux x86_64, Windows x86_64 MSVC, macOS arm64, macOS Intel). The dependent VSIX packaging job was still in progress; no final run conclusion is claimed.
- Trigger-filter remediation remains validation-pending until VSIX packaging/contents validation and the complete workflow reach a successful terminal state.
- Canonical tracker updated after this poll; the tracker branch's own head will be refreshed in the next full branch census.


## Follow-up branch review — native filesystem platform matrix and fixture teardown (2026-12-05)

### Branch `ci/native-filesystem-platform-matrix` / merged PR #113
- Refreshed current branch head `480ac803f27096606724b09a6cb49918a32ca53e`. Compare against its original base `test/macos-15-firmlink-matrix` (`2513c259b43c3d01dd31d704c8561bc21c28d8f6`) is 15 ahead / 0 behind and changes five paths: `.github/workflows/rust-core-tests.yml`, `NATIVE_FILESYSTEM_API_REVIEW.md`, `NATIVE_FILESYSTEM_CI_MATRIX.md`, `NATIVE_FILESYSTEM_SUPPORT_MATRIX.md`, and `WINDOWS_NT_FFI_SDK_AUDIT.md`. The later branch successor `480ac803...` adds only review documentation relative to merged PR #113 head `6411f55...`.
- Reviewed the workflow and all four unique evidence documents. The explicit nine-job platform matrix is supported by Rust Core Tests [#45354964372](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354964372); subsequent runs cover tmpfs rejection, tmpfs-root capture, bind-mounted-root capture and Windows SDK ABI compilation. These are exact hosted-runner observations, not universal platform support claims.
- **Finding:** Linux bind-mount teardown and macOS nested-APFS teardown used `set +e` and unconditional `exit 0`. A failed `umount`/`hdiutil detach` could leave a mount active while CI still reported cleanup success; the APFS step removed its sparse image without proving detach. The full finding and patch are recorded in PR #185. This branch's scoped unique-delta review is complete; independent native security review and the Windows `OBJ_DONT_REPARSE` contract resolution remain outstanding.
- **Documentation correction:** `NATIVE_FILESYSTEM_SUPPORT_MATRIX.md` still described the older six-job run and moving `ubuntu-latest`/`windows-latest` labels as latest. Refreshed it in PR #185 to point to the explicit nine-runner matrix and later tmpfs/root fixture evidence.
- Posted branch review summary to PR #113 comment [#7433713845](https://github.com/Veeresh-11/Loco-Agent/pull/113#issuecomment-7433713845). PR #113 is already merged into its feature-stack parent, not main.

### Branch `fix/native-filesystem-fixture-cleanup` / PR #185
- Current branch head is `784734cfd080ea11343ad67ba8af2bc580bc3a59`. It contains the two fail-closed teardown changes and the refreshed support matrix. PR #185 remains open/draft.
- Earlier exact-head Rust Core Tests [#47486432742](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47486432742) passed for the cleanup code before the support-matrix refresh. Current-head Rust Core Tests [#47491258840](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491258840) is in progress: six of nine platform jobs have passed (Ubuntu 22.04/24.04/26.04, Windows Server 2022, macOS 15 arm64 and macOS 26 arm64). All three Linux jobs passed the bind-mount fixture and the hardened cleanup step; both completed macOS arm64 jobs passed nested APFS verification and hardened detach; Windows Server 2022 passed the NTFS mount test and cleanup. Windows Server 2025 and both Intel macOS jobs remain in progress. No complete current-head pass is claimed.
- Posted current-head validation update [#7433712707](https://github.com/Veeresh-11/Loco-Agent/pull/185#issuecomment-7433712707).

### Duplicate branch / PR #186
- A duplicate branch `fix/native-filesystem-fixture-teardown-verification` was created during the follow-up before discovering existing PR #185. Its exact diff was reviewed and its support-matrix change was ported to PR #185. Duplicate PR #186 was closed unmerged as superseded; no code was merged from it. Its branch remains listed for final branch audit and is not deleted now.
- PR #186 closure is a duplicate cleanup only; it does not change the original PR #185 acceptance status.

### Branch inventory and review tally
- Live census: **188 unique branch names** across the two GitHub branch-list pages. All 188 names are represented in the tracker after adding the duplicate follow-up branch.
- Nine entries from the original 73-branch stale/missing exact-head backlog now have scoped exact-head reviews: `architecture/action-contracts`, `architecture/polyglot-foundation`, `ci/automated-quality-gates`, `fix/authority-action-pin-validation-checkout`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, and `ci/vsix-package-boundary`. **64 remain pending** in that original queue. The two fixture-teardown branch records are tracked separately.
- **All branches reviewed: NO.** Branch-name census is complete for this snapshot; the repository-wide exact-head review, independent security approvals, stack reconciliation and final secondary audit are not complete.
- PR #140 exact-head workflow run [#47490484126](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47490484126) is now fully successful, including all four native build jobs and VSIX packaging/contents validation.
- No PRs were merged in this pass. PR #186 was closed unmerged because it duplicated PR #185. No branches were deleted. No privileged production capability was enabled.
- Next: monitor PR #185 run #47491258840 to terminal success, then continue the explicit review queue at `ci/pin-authority-workflow-actions`. Revisit PR #53 exact-head Rust/Contract validation and the divergent Windows/Cargo stacks; do not merge based on partial CI or mergeability alone.


## PR #185 exact-head matrix progress — 2026-12-05
- Re-polled Rust Core Tests run [#47491258840](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491258840) at head `784734cfd080ea11343ad67ba8af2bc580bc3a59`. Six of nine jobs have completed successfully: Ubuntu 22.04/24.04/26.04, Windows Server 2022, macOS 15 arm64, and macOS 26 arm64.
- Step-level inspection confirms all three Ubuntu jobs passed the real bind-mount boundary test and the hardened Linux teardown step. Both completed macOS arm64 jobs passed the nested APFS mount test and hardened detach step. Windows Server 2022 passed its NTFS volume fixture and cleanup.
- Windows Server 2025, macOS 15 Intel, and macOS 26 Intel remain in progress. PR #185 stays open/draft; do not mark the remediation fully validated until all nine jobs and the run itself finish successfully.


## Follow-up branch review — immutable authority workflow action pins (2026-12-05)

### Branch `ci/pin-authority-workflow-actions` / PR #143
- Refreshed current branch head to `5385c688eb3abd14a39a61425b56d51de48bbc4d`. Compared with declared base #141 head `171f3c3d4197b463135baf8fd0b018c39a2d3ec5`, it is 5 commits ahead / 0 behind; its unique diff changes the authority native artifact workflow and its review record.
- Confirmed all six external action references remain full lowercase 40-character commit SHAs (checkout, Rust toolchain, upload/download artifact, setup-node, provenance attestation). The prior exact-head run [#47485984031](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47485984031) passed four native build/stage/upload jobs and VSIX packaging/archive checks; trusted-main attestation was skipped as expected for a PR event.
- **Finding/remediation:** both checkout steps had relied on default `persist-credentials: true`, leaving the read-only workflow token in local Git configuration for subsequent PR-controlled build/package scripts. Both now explicitly set `persist-credentials: false` in workflow code head `48f2271547afc422a8faccff7a2c46f3c1b7aa89`. Updated the security review note to remove the stale default-true statement. Posted PR #143 comment [#7433752602](https://github.com/Veeresh-11/Loco-Agent/pull/143#issuecomment-7433752602).
- Exact code-head Authority Native Artifact Builds run [#47491495866](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491495866) was in progress at the last poll; all four native build jobs were still running and package/attestation status was not yet terminal. The later head `5385c688...` changes documentation only; no exact-head run was returned for that docs-only successor.
- Remaining gates: the Rust toolchain action SHA is immutable but its omitted `toolchain` input still follows moving `stable`; explicit compiler pin is tracked separately. Exact action SHAs and manifest retrieval do not replace complete source/bundled-dependency review. Trusted-main attestation and verification policy remain unexercised. PR #143 stays open/draft and GitHub reports mergeable=false at this check.
- This is a scoped full unique-delta workflow/documentation review, not independent supply-chain approval or merge authorization.

### Updated branch-review tally
- **All branches reviewed: NO.** Seven of the original 73 stale/missing exact-head backlog entries now have scoped exact-head reviews; **66 remain pending**. The cleanup branch PR #185 and its duplicate branch record are tracked separately.
- Live census remains **188 unique branch names**, all represented in the tracker. Branch-name inventory is not code-review completion.
- PR #185 run #47491258840 remains in progress at its recorded six-of-nine successful jobs; wait for the three remaining Windows/macOS jobs before declaring cleanup validation complete.
- Next explicit backlog row: `ci/pin-rust-toolchain-version`. Continue with exact current head, compiler version selection and build reproducibility evidence. Keep PR #53's missing exact-head Rust/Contract validation and Windows/Cargo stack divergence as active blockers.


## Follow-up validation and stack reconciliation — PRs #185, #143 and #187 (2026-12-05)

### PR #185 — native fixture teardown
- Rust Core Tests [#47491258840](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491258840) completed successfully at workflow code head `784734cfd080ea11343ad67ba8af2bc580bc3a59`: all nine jobs passed. Step-level checks confirm all three Ubuntu bind-mount boundary/teardown steps passed; all four macOS nested APFS boundary/detach steps passed; both Windows Server NTFS VHDX fixture/cleanup jobs passed.
- Current PR branch head is documentation-only successor `6cff3677c0eaabf8d8c23890843feedd80734c5c`, recording the exact run in `docs/security/NATIVE_FILESYSTEM_CI_MATRIX.md`. PR #185 remains open/draft pending independent native security review and wider stack acceptance.

### PR #143 — immutable action pins / checkout credentials
- Re-reviewed the current branch head `5385c688eb3abd14a39a61425b56d51de48bbc4d`. Both pinned checkout steps now set `persist-credentials: false`; the review note was corrected to supersede the earlier default-true statement.
- Code-head run [#47491495866](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491495866) was cancelled when a documentation successor was pushed while the four build jobs were running. It is not a green CI result. The equivalent workflow changes are carried forward into the reconciled PR #187 stack below; keep PR #143 draft pending stack reconciliation and independent source/dependency review.

### PR #152 — Rust compiler version pin review and reconciled replacement PR #187
- Reviewed PR #152 branch `ci/pin-rust-toolchain-version` at current head `650092221dce59a3012e6eb766573b6ad5d52e26`. Its substantive change sets the pinned `dtolnay/rust-toolchain` action input to `toolchain: 1.100.0`; exact code-head run [#45592636656](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45592636656) passed the four native targets and VSIX package checks. No PR-local defect was confirmed in the compiler pin.
- **Stack blocker:** PR #152 was based on old PR #145 head `e439dd86ae40aed01cf348bc32bc051bef7a74f6`; current PR #145 head is `bc774e6ccbc6bb9861e922486feb72972d80af18`. The branches are diverged and #152/#153 do not inherit the current YAML-aware validator/checkout fix. No blind rebase/cherry-pick was performed.
- Created reconciled draft PR [#187](https://github.com/Veeresh-11/Loco-Agent/pull/187), branch `ci/pin-rust-toolchain-version-reconciled`, directly from current PR #145 head `bc774e6...`. It applies the Rust 1.100.0 pin while preserving the current validator and checkout credential hardening. This avoids replaying the old divergent history. The Cargo.lock/`--locked` follow-up remains separate.
- Exact-head Authority Native Artifact Builds run [#47491620928](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491620928) is in progress. Immutable-action validation passed; four native build jobs are running and VSIX packaging has not yet completed. No current-head success is claimed. PR #187 remains open/draft.
- PR #152 remains open/draft pending PR #187's exact-head result and later duplicate/supersession disposition; no branch is deleted.

### Branch inventory and next queue
- Live census: **189 unique branch names** across the two branch-list pages. All 189 names are represented in the tracker after adding `ci/pin-rust-toolchain-version-reconciled`.
- Eight entries from the original 73-branch exact-head backlog now have scoped reviews; **65 remain pending**. The two fixture-teardown branch records and the reconciled compiler-pin branch are tracked separately from that original stale/missing queue.
- **All branches reviewed: NO.** The census is complete for this snapshot; repository-wide exact-head review, independent approvals, stack reconciliation and final secondary audit remain incomplete.
- Next explicit backlog row: `ci/vsix-package-boundary`. Continue its current-head package-boundary review while monitoring PR #187's native build/package run. Do not merge/close the remaining feature stacks until their inherited validator, lockfile, compiler, artifact and independent-review gates are resolved.


## Follow-up branch review — VSIX package boundary (2026-12-05)

### Branch `ci/vsix-package-boundary` / PR #154
- Reviewed current branch head `e55f4ccb47b6d9ec08816f28d8f455fd6ee8a19c`. Compared with its declared base code head `33ca68877f087fded146f814c33dc56ded80a550`, the branch is 12 commits ahead / 0 behind and changes three paths: `.github/workflows/authority-native-artifact-builds.yml`, `.vscodeignore`, and `docs/security/CONTROLLED_WRITE_DESIGN.md`. The current head is a documentation-only successor to the code head tested below.
- The ignore rules exclude repository-owned source/build/test/map/config paths while preserving compiled `out/extension.js`, `package.json`, runtime `node_modules`, and four staged native executables. Current `package.json` declares `uuid` as the only production dependency. The workflow asserts its package metadata exists in the VSIX, resolves it from the unpacked extension root, and executes v4/validate/version APIs. Negative archive assertions are scoped to repository-owned paths rather than dependency-internal `src/` or `core/` directories.
- Exact code-head Authority Native Artifact Builds [#45848679359](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45848679359) passed immutable-action validation, all four native build/stage/upload jobs, VSIX creation, native executable membership, runtime entrypoint/manifest, UUID resolution/execution, negative archive assertions and VSIX upload. Trusted-main attestation was skipped on the PR event as expected. No new defect was confirmed in this scoped unique delta.
- **Stack blocker:** current PR #153 head `6a21c60e367ad0951fed6fcea1fadf324a7ad8d2` versus PR #154 head is 12 ahead / 1 behind, diverged at merge base `33ca68877f087fded146f814c33dc56ded80a550`. This branch does not inherit the current YAML-aware action-pin validator from PR #145. Reconcile #145 → #152 → #153 → #154 in a git-enabled checkout and rerun exact-head CI before integration.
- Independent package/dependency review, npm audit remediation (#155), trusted-main provenance verification, signing and release acceptance remain separate gates. Posted scoped review comment [#7433795607](https://github.com/Veeresh-11/Loco-Agent/pull/154#issuecomment-7433795607). PR #154 remains open/draft/non-mergeable.

### Updated branch-review tally
- **All branches reviewed: NO.** Nine of the original 73 stale/missing exact-head backlog entries now have scoped reviews; **64 remain pending**. The separate fixture-teardown and reconciled compiler-pin branches remain tracked outside the original queue.
- Live census remains **189 unique branch names**, all represented in the tracker.
- PR #187 exact-head Authority Native Artifact Builds run [#47491620928](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491620928) has passed immutable-action validation and all four native builds; VSIX packaging remains in progress. No terminal run success is claimed.
- Next explicit backlog row: `consolidation/validated-feature-stack`. Continue its current-head/unique-delta review after monitoring PR #187's package result. Do not merge the diverged #152/#153/#154 chain.


## Follow-up review — consolidated feature stack and compiler-pin CI (2026-12-05)

### Branch `consolidation/validated-feature-stack` / PR #6
- Refreshed current branch head `8f882fba2b9fcbc673a5f358cfb2fb4c2e56fc4a`; current compare against main `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0` is 49 ahead / 0 behind (main is merge base). The previous note claiming 48 ahead / 49 behind was stale and has been corrected in `docs/SAFE_PATCH_WORKFLOW.md`.
- Scoped high-risk review of `src/core/patchManager.ts`, `src/core/patchPath.ts`, `src/providers/streaming.ts`, `src/core/locoAgent.ts` and `src/extension.ts` confirmed existing blocking findings: path-based target replacement TOCTOU; unbounded target/backup reads; unbounded HTTP error bodies; unbounded SSE/NDJSON line/event/total buffering.
- Additional findings: the command handler reads the proposed file fully before the patch manager's size check; `LOCOAgent.askStream` concatenates the full provider response without a total-output cap; and `consumeModelStream` releases its reader lock but does not cancel the underlying body when parsing/callback errors occur. These are documented in the latest `SAFE_PATCH_WORKFLOW.md` and PR #6 comment [#7433819650](https://github.com/Veeresh-11/Loco-Agent/pull/6#issuecomment-7433819650).
- **Disposition:** do not enable or merge TypeScript patch writes as a security boundary. Final replacement must be Rust-owned, handle-relative and identity-checked; all reads/streams need explicit byte caps and cancellation. Existing inline review threads remain unresolved. No exact-head Actions runs were returned for the current branch head; the prior Node 20/22 streaming test result at `7ce37bb...` is historical, and the five-case retrieval evaluator is only a smoke seed.
- This is a partial high-risk review, not a full review of all 20 changed paths. PR #6 remains open, non-draft and unmerged; continue reviewing the remaining files and tests after the blockers are assigned.

### PR #187 — reconciled Rust compiler pin
- Exact-head Authority Native Artifact Builds [#47491620928](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491620928) passed immutable-action validation, all four native target builds/stage/uploads using Rust 1.100.0, and VSIX packaging/archive-membership checks. Trusted-main attestation was skipped as expected for the PR event.
- Current PR #187 branch head is documentation-only successor `4da1152b7d23b022f2e2755db31ec614e1830e57`; code head `33069ec8d127a0ecf71c1e634fc6198ace8bdf13` is the tested workflow change. PR #187 remains draft/open pending independent review and Cargo-lock/package-stack reconciliation. PR #152 remains open/draft because PR #153 still depends on its older branch and needs separate reconciliation.

### Branch review tally
- **All branches reviewed: NO.** Nine of the original 73 stale/missing exact-head backlog entries have scoped reviews; **64 remain pending**. The consolidation branch remains a partial review and does not reduce the pending count.
- Live branch census remains **189 unique names**, all represented in the tracker at the latest check.
- Next explicit backlog item remains `ci/vsix-package-boundary` completed in this pass; proceed to `consolidation/validated-feature-stack` remaining file/test review only after the high-risk blockers are recorded. For the next new branch task, continue with `contract/workspace-read-request-v1` after this partial review is expanded.


## Full branch SHA reconciliation — 2026-12-05
- Re-fetched both pages of the live branch API: **189 unique branch names**.
- Every live branch name is represented in this tracker.
- Exact SHA comparison against the tracker’s recorded branch references: **188 of 189 match**. The sole mismatch is `docs/project-progress-tracker` itself: this update records its current head `0f801ec45f5efdc7604756aa7dff3ebead958bfb`, and the tracker commit that records it necessarily advances the branch once more. Refresh that self-reference on the next census.
- This SHA match tally is not a code-review tally. **All branches reviewed: NO**; the original stale/missing exact-head code-review queue has 64 pending entries, and the consolidated feature branch remains a partial high-risk review.

## Follow-up branch review — workspace read request v1 contract (2026-12-05)

### Branch `contract/workspace-read-request-v1` / PR #96
- Reviewed the current 10-file unique delta at head `6e0212328c9ff4635fff51766f1a5213ecd2981c`: JSON Schema, shared example, Python schema tests, Rust DTO/validator, shared Rust portable-path helper tests, TypeScript validator/tests, lint inclusion and privileged-operation inventory documentation. Compare against declared base `docs/typescript-privileged-operation-inventory` head `c953b8ccc4cb729a70c2281b5de6324f7c8946dd` is 28 ahead / 0 behind.
- Confirmed cross-language constraints: exact v1.0 fields only; opaque ASCII workspace ID bounded to 128 bytes; portable relative path; 4,096 UTF-8-byte runtime limit; maxBytes 1–10 MiB; unknown fields and unsupported versions rejected. The schema pattern and targeted regex cases reject rooted/drive paths, backslashes, traversal/dot segments, repeated/trailing separators, reserved Windows device names, trailing dot/space, forbidden punctuation and C0/C1 controls.
- JSON Schema `maxLength` counts Unicode code points, not UTF-8 bytes. The schema documents `x-maxUtf8Bytes: 4096`; Rust and TypeScript runtime validators enforce the actual byte count. This limitation is explicit and not represented as standard-schema enforcement.
- Added Rust portable-path regression cases for DEL (`U+007F`) and NEL (`U+0085`) in addition to the TypeScript and Python/schema cases. Updated `docs/security/TYPESCRIPT_PRIVILEGED_OPERATION_INVENTORY.md` and posted PR #96 review comment [#7433865134](https://github.com/Veeresh-11/Loco-Agent/pull/96#issuecomment-7433865134).
- Prior exact-head CI at `5293604...` passed Contract Validation [#47487222186](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47487222186), Rust Core Tests [#47487222388](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47487222388) on Ubuntu/Windows/macOS, and TypeScript CI [#47487222217](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47487222217) on Node 20/22. New exact-head runs after the Rust DEL/C1 test addition are queued/in progress: Contract [#47492234431](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234431), Rust [#47492234436](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234436), TypeScript [#47492234473](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234473). Do not mark current head CI green until all three complete successfully.
- This is a shape/lexical contract only. It does not resolve workspace IDs, prove filesystem containment, open/read files, authenticate a caller or authorize a read. The live sidecar does not advertise this capability; `workspace_fs.rs` remains a TOCTOU-vulnerable prototype. PR #96 remains draft/open pending current-head CI, independent review and PR #95/#94 stack acceptance.

### Updated review tally
- **All branches reviewed: NO.** Eleven of the original 73 stale/missing exact-head backlog entries now have scoped reviews; **62 remain pending**. The consolidation branch remains a partial high-risk review.
- Live branch inventory remains **189 unique branches**, with all branch names represented. The most recent SHA reconciliation had 188/189 exact SHA matches; the one self-reference is the tracker branch, which advances whenever this file is committed.
- Next explicit backlog row: `design/approval-snapshot-binding-v1`. Continue the current-head review after the three PR #96 exact-head CI runs reach terminal status.

## Follow-up design review — snapshot-bound approval v1 (2026-12-05)

### Branch `design/approval-snapshot-binding-v1` / PR #124
- Reviewed the complete 130-line design document at head `b685ce55cbb59d6da3e215ab00f30af63ac5e703`. The design adds a separate domain-separated snapshot binding digest over version, workspace, exact relative path, file kind, byte length, content SHA-256 and adapter-derived identity; uses Rust-owned monotonic capture freshness; restricts v1 to file-scoped ReadFile/ProposePatch; denies RunCommand; and specifies one-time SQLite challenge migration/fail-closed behavior.
- The 2026-12-05 implementation-safety addendum correctly requires the digest input to be a Rust-owned `CapturedWorkspaceSnapshot` after payload validation and 10 MiB bounds, explicit adapter identity namespace/version, capture-start timestamp before adapter acquisition, exact validated path bytes, atomic fail-closed migration of legacy rows, and corresponding tests. It avoids promoting metadata-only `WorkspaceSnapshot::validate_contract` into proof that digest matches bytes.
- Confirmed this is a proposed design only: no implementation or CI is claimed. The document explicitly preserves platform authenticator, same-user tampering, credential lifecycle, IPC identity and independent security-review gates. No production authorization/write/command capability is enabled.
- **Ancestry blocker refreshed:** live base `security/sqlite-storage-bounds` is now `61330e6564e6067a56bfd0ff582dffefc72d6c9d`; PR head `b685ce55...` compares 2 ahead / 3 behind, diverged at merge base `3a86a7337d48167970d340e082e2d8d065655d13`. PR metadata reports mergeable=true against its old recorded base, but the live compare is diverged. Do not merge or rebase blindly; reconcile in a git-enabled checkout. Posted comment [#7433887913](https://github.com/Veeresh-11/Loco-Agent/pull/124#issuecomment-7433887913).
- PR #124 remains open/draft. No code was changed and no workflow run is expected for this docs-only branch.

### Updated review tally
- **All branches reviewed: NO.** Fourteen of the original 73 stale/missing exact-head backlog entries now have scoped reviews; **59 remain pending**. This does not count the consolidation branch's partial high-risk review.
- Live branch census remains 189 unique names; all are represented in the tracker. Exact SHA matching remains separate from review completion.
- Next explicit backlog row: `design/authenticated-approval-boundary`. Continue with the current-head threat model and authenticator trust boundary; preserve the no-production-authorization status.

## PR #96 exact-head CI completion — 2026-12-05
- Current branch head is documentation-only successor `22f1afa86f76e5eb57e2c3591b7b1c8244943c01`; exact code head `8b34cefd6d17a8f50ea85823d45bd76d12ecdd7d` / PR head `6e0212328c9ff4635fff51766f1a5213ecd2981c` passed all three workflows: Contract Validation [#47492234431](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234431), Rust Core Tests [#47492234436](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234436) on Ubuntu/Windows/macOS, and TypeScript CI [#47492234473](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234473) on Node 20/22.
- Updated `docs/security/TYPESCRIPT_PRIVILEGED_OPERATION_INVENTORY.md` and PR #96 body/comment with the final results. PR #96 remains draft/open pending independent review and PR #95/#94 stack acceptance. The contract remains shape/lexical-only, not a live read capability.
- **All branches reviewed: NO.** Eleven of the original 73 stale/missing exact-head backlog entries have scoped reviews; 62 remain pending. Live census remains 189 unique branch names.
- Next explicit backlog row: `design/authenticated-approval-boundary`.

## Follow-up design review — authenticated approval trust boundary (2026-12-05)

### Branch `design/authenticated-approval-boundary` / PR #81
- Reviewed the current three-document design delta at head `10102fa6bca5eedd92839f098e921dadd57ab210`: `APPROVAL_TRUST_BOUNDARY.md`, `POLYGLOT_MIGRATION_ROADMAP.md`, and `DEVELOPMENT_STATUS_AND_ROADMAP.md`. The design consistently keeps provider/Python proposals untrusted, TypeScript as presentation/transport, Rust as challenge/time/assertion-verification/consumption authority, and SQLite untrusted against same-user tampering.
- The transaction-display integrity gate is essential: an authenticator assertion bound to an action digest does not prove the person saw the exact action. The document requires either an integrity-protected display of the Rust-canonical action bound to the challenge digest or an explicitly narrower attacker model; if unavailable, fail closed. It adds adversarial substitution, truncation and stale-display tests.
- No platform authenticator is selected and no implementation/production approval is claimed. Same-user malware, enrollment/recovery/revocation, IPC identity, clock rollback, OS-owned user-presence semantics, trusted display and independent platform review remain open gates.
- Current base `security/approval-store-concurrent-consumption` is `a2cad679a5f9e8402c81c5848ff92450c5f19aa7`; current branch is 5 ahead / 0 behind. Ancestry is reconciled. Documentation-only; no runtime workflow is applicable. Posted PR comment [#7433911294](https://github.com/Veeresh-11/Loco-Agent/pull/81#issuecomment-7433911294).
- PR #81 remains open/draft and prototype-only. No privileged approval/write/command capability was enabled.

### Updated review tally
- **All branches reviewed: NO.** Twelve of the original 73 stale/missing exact-head backlog entries now have scoped reviews; **61 remain pending**. The consolidated feature stack remains a separate partial high-risk review.
- Live census remains 189 unique branch names, all represented in the tracker. Exact SHA matches remain distinct from completed code review.
- Next explicit backlog row: `design/authority-approval-binding-v1`. Continue its current-head review; preserve the no-production-authorization gate.

## Follow-up protocol design review — approval issue/consume v2.1 (2026-12-05)

### Branch `design/authority-approval-binding-v1` / PR #149
- Reviewed the complete 142-line proposed issue/consume protocol at head `bd72f94cf00fea272e1df9987cf60849969e30e5`. It correctly separates binding challenge issue, future independent authenticator ceremony, and binding consume; `bindingVerified` is explicitly not approval or execution authority. Protocol 2.0 remains unchanged; 2.1 must negotiate capability explicitly and fail closed on unknown/unsupported versions.
- Source-alignment review against `ApprovalStore`, `CapturedWorkspaceSnapshot`, native adapters, canonical digests and protocol v2 DTO/session code identified two implementation blockers: capture freshness is currently stamped after adapter reads complete (slow acquisition can appear fresh), and challenge storage lacks a Rust-owned workspace-registration identifier needed to revoke/invalidate challenges on handle revoke, EOF, session end or re-registration. Required pre-acquisition monotonic timestamp, registration binding, invalidation and delayed/revoke-race tests are documented in the design addendum.
- Additional wire constraints: normalize unknown/expired/consumed challenge errors; preserve mismatch-before-consume semantics; do not accept caller snapshot metadata/time; keep bounded frames and no file bytes; no writes, commands, patches, grants or execution tokens. No implementation changed and no runtime CI is expected for this docs-only PR.
- Current base `fix/typescript-portable-path-c1-controls` is `7477b4146be22b75d39c5096d22256018710b4a0`; compare is 2 ahead / 13 behind, diverged at merge base `25c15b442f1afa2994caed2039b7735a5cff9bfa`. GitHub PR metadata reports mergeable=true against its old base SHA; do not merge based on that flag. Reconcile ancestry in a git-enabled checkout and close the two implementation blockers before wiring handlers.
- PR #149 remains open/draft; prior scoped review comment records the detailed findings. No production approval capability is enabled.

### Updated review tally
- **All branches reviewed: NO.** Fourteen of the original 73 stale/missing exact-head backlog entries now have scoped reviews; **59 remain pending**. The consolidated feature stack remains a partial high-risk review.
- Live branch census remains 189 unique names, all represented in the tracker.
- Next explicit backlog row: `design/rust-sidecar-stdio-protocol`. Continue protocol contract review without enabling writes/commands or treating `bindingVerified` as authorization.

## Follow-up protocol review — Rust sidecar stdio contract v1 (2026-12-05)

### Branch `design/rust-sidecar-stdio-protocol` / PR #92
- Reviewed the five-file contract delta: NDJSON schema, hello example, Python schema tests, stdio protocol document, and project roadmap. V1 is deliberately limited to proposal evaluation; the Rust binary target and TypeScript spawn/pipe bridge do not yet exist. The design correctly keeps stdout protocol-only, bounds frames and stderr, serializes one outstanding request, requires handshake, owns child lifecycle in the parent, and treats `allow` as non-executable.
- **Finding/remediation:** `MALFORMED_MESSAGE` and other invalid-frame errors were defined, but `errorResponse.requestId` required a valid ID even when the frame could not be parsed or its ID was invalid/duplicated. Updated the schema to permit only a valid ID or explicit null for errors, added Python tests for null/valid/invalid/missing correlation IDs, and specified that null-ID errors are terminal uncorrelated protocol failures that cause parent close/reap. Updated `docs/architecture/RUST_SIDECAR_STDIO_PROTOCOL.md` and PR #92 body/comment [#7433947793](https://github.com/Veeresh-11/Loco-Agent/pull/92#issuecomment-7433947793).
- Current head is `4a016e8821f71f6dd1ca24283fcac754a65d1fb9`. Exact-head Contract Validation has not appeared yet; do not claim the new schema/tests passed until the run is present and successful.
- Current base `docs/local-storage-ipc-security-boundary` is `867cad59ed6c0f2c85b315cf22b7bc72d8b10413`; compare is 10 ahead / 4 behind, diverged at merge base `a9328a73b01c12b8827af62850fb89ec60e65abe`. Reconcile history before integration; PR metadata mergeability is not sufficient.
- PR #92 remains open/draft. No production sidecar, workspace read/write, patch, command, approval or execution capability is enabled.

### Updated review tally
- **All branches reviewed: NO.** Fourteen of the original 73 stale/missing exact-head backlog entries now have scoped reviews; **59 remain pending**. The consolidated feature stack remains a separate partial high-risk review.
- Live branch census remains 189 unique branch names, all represented in the tracker.
- Next explicit backlog row: `design/authority-approval-binding-v1` has been reviewed; continue to `docs/complete-typescript-operation-inventory` after PR #92's Contract Validation run is visible.

## PR #92 exact-head contract validation completion — 2026-12-05
- Contract Validation [#47492746655](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492746655) passed at code head `4a016e8821f71f6dd1ca24283fcac754a65d1fb9`, including null/valid/invalid/missing error-correlation ID tests. Current branch head `2fa3e0c08b025c6b2b91be39c0676d7ea126c8d4` adds only the validation record and PR description update.
- Updated `docs/architecture/RUST_SIDECAR_STDIO_PROTOCOL.md` and PR #92 body. The result validates the schema and Python tests only; it does not validate a Rust sidecar or TypeScript child-process bridge, which do not yet exist.
- PR #92 remains open/draft and base-diverged 10 ahead / 4 behind. Reconcile history before integration; no privileged capability is enabled.


## Follow-up coding review — TypeScript privileged-operation inventory (2026-12-05)

### Branch docs/complete-typescript-operation-inventory / PR #98
- Rechecked PR #98 at exact head 3416964f94bf021ff8295b82d05f21c12a045ed2, its documentation delta, existing discussion, and the inventory against the previously inspected source paths.
- The prior review finding is valid: the RAG 1,000,000-byte test checks metadata before a separate readFile; it is not a hard read bound, and a growth/replacement race can cause a larger unbounded read. Corrected docs/security/TYPESCRIPT_PRIVILEGED_OPERATION_INVENTORY.md on the PR branch in commit fc35da3f3942f052795918b6f7ca9309374ec9f6 (verified blob 8b4863d2c3680afe590b52c9da5014fc6dde4242). The appended correction records same-handle bounded reads, identity validation, aggregate budgets and cancellation as required remediation.
- The inventory correctly distinguishes direct reads, RAG indexing, fixed Git subprocess calls, agent patch writes, editor-context disclosure, explicit user-selected history export, extension state, secret storage and provider routing. It explicitly does not claim complete transitive provider/dependency coverage or Rust-authority cutover.
- PR #98 remains documentation-only, draft/open. No runtime CI is expected or claimed. Its existing review comment remains the review record; this pass corrects the document but does not create independent security approval.
- Stack comparison and subsequent integration still require ancestry reconciliation: PR #98 is stacked on PR #97/#96, while the current PR #96 branch and upstream inventory branch are separately evolving. Do not merge based only on GitHub's mergeable flag.

### Remaining inventory/implementation gaps
1. Finish the complete direct/transitive TypeScript and future Python filesystem/process API inventory.
2. Implement the static regression gate already planned in PR #99; the inventory itself confirms no such gate exists yet.
3. Bound editor-context disclosure and history serialization; document provider destination/fallback disclosure.
4. Replace RAG stat-then-read with Rust-owned, same-handle bounded capture, with aggregate byte/file/chunk/text budgets and cancellation.
5. Remove or disable direct TypeScript patch writes and other privileged bypasses only after reviewed Rust parity and rollback coverage exist; policy allow must never be treated as execution authorization.

### Repository review census and next item
- Current branch API snapshot: 189 unique branch names (two pages, 100 + 89); all names are represented in the tracker register as last reconciled. Exact SHA self-reference must be refreshed after this tracker commit.
- All branches reviewed: NO. The historical exact-head backlog and partial consolidation review remain incomplete; enumeration or a matching SHA is not a code review. Do not reuse the older 64/59 pending figures without recomputing the full register against this live snapshot.
- Next dependency-ordered review item: security/secure-workspace-read-acquisition / PR #97 current head, then PR #99 static direct-operation regression gate. Keep filesystem acceptance and independent native/security review blockers active.
- No PRs merged/closed and no branches deleted. No writes, patch application, command execution, authenticated approval, or execution tokens enabled.


## Follow-up coding review — TypeScript inventory and privileged-operation regression gate (2026-12-05)

### PR #98 — operation inventory correction
- Exact previously reviewed head: 3416964f94bf021ff8295b82d05f21c12a045ed2. The existing source review correctly identified that RAG's 1,000,000-byte stat check is only a pre-read filter; the subsequent workspace.fs.readFile is separate and unbounded, so growth/replacement can exceed the nominal threshold.
- Corrected docs/security/TYPESCRIPT_PRIVILEGED_OPERATION_INVENTORY.md on branch docs/complete-typescript-operation-inventory in commit fc35da3f3942f052795918b6f7ca9309374ec9f6 (verified blob 8b4863d2c3680afe590b52c9da5014fc6dde4242).
- PR #98 current head is fc35da3f3942f052795918b6f7ca9309374ec9f6; draft/open. Documentation-only; no runtime CI or security acceptance is claimed.
- Required engineering follow-up: same-handle bounded reads (cap + 1), identity/change validation, aggregate file/byte/chunk/text budgets, cancellation, and Rust-authority integration before retiring TypeScript bypasses.

### PR #99 — static direct-operation gate review and limited remediation
- Reviewed exact starting head 488fe97d9276570239c29e7964aefa43cdfee5b9, including the AST script, TypeScript workflow, package script and inventory claim. Confirmed the prior CI run #45334666975 failed at lint before the new security check could run.
- Confirmed findings: duplicate CI invocation; guard lacks a reviewed baseline for existing child-process and VS Code filesystem call sites; it does not machine-validate structured inventory entries; it handles only limited .ts import/property-call syntax and misses several alias/dynamic/CommonJS forms; import reporting is broader than call-site classification; current lint scope is not full-source lint.
- Removed the duplicate workflow step in commit 131c130bb3214e52cec478b6b99e305cd0941f6c.
- Corrected the inventory description of detector scope and added explicit baseline/fixture/coverage requirements in commit 68fd6852e8d8364f5daab319dee43f1d9dc6b2a8. Verified both modified files from the PR branch.
- Updated PR #99 description with changes and blockers. New PR head is 68fd6852e8d8364f5daab319dee43f1d9dc6b2a8; no workflow runs were returned for this head. Do not mark CI green: compile, tests, lint and the detector remain unverified on the updated head.
- PR #99 remains open/draft and not mergeable. No production operation was removed or changed. The AST gate is a regression detector, not a sandbox, taint analysis, or Rust authority boundary.

### PR #97 dependency review
- PR #97 is design-only and its prior review at head 4acbee29e26fc93896c9f74c6adffe89f4c555cc is recorded. The current PR #96 base has advanced to 22f1afa86f76e5eb57e2c3591b7b1c8244943c01; comparing PR #96 branch with PR #97 head shows 1 ahead / 11 behind and diverged at merge base 7ef0decbf53c90b75010a9238825155b633ac1df. GitHub reports PR #97 mergeable against its stored base, but this compare means the stack needs deliberate reconciliation before integration. No rebase performed.
- PR #97 remains open/draft, no submitted independent reviews, and no runtime CI is expected for its design-only delta.

### Repository branch and PR census
- Refreshed both branch API pages: 189 unique branch names (100 + 89).
- Refreshed both open-PR pages: 165 open PRs (100 + 65).
- All branches reviewed: NO. Branch enumeration and SHA reconciliation do not equal a code review. The tracker contains a historical exact-head backlog; do not present old pending counts as current until the entire register is recomputed against this snapshot. The docs/project-progress-tracker self-reference will move when this tracker commit lands.
- Next task: complete PR #99's reviewed baseline and positive/negative AST fixtures, broaden supported detection or accurately constrain CI, then obtain exact-head Node 20/22 validation. After that, continue the remaining inventory work (provider/transitive and future Python paths) and review branches in dependency order.
- No PRs merged or closed, no branches deleted, no writes/patch/command/approval/execution capability enabled.


### Live branch reconciliation addendum — 2026-12-05

Reconciled the complete paginated GitHub branch API snapshot (pages 1–3) against the explicit branch table above. The live snapshot contains 189 unique branches. The explicit table contained 76 parseable branch rows; 113 live names had no row, 3 recorded SHAs were stale, and 73 rows matched the current head. This is a register-coverage result, not a review-completion result.

**All branches reviewed: NO.** Every branch below is added as pending exact-head review; no branch is treated as reviewed merely because its name or SHA is present elsewhere in narrative history. Existing rows with stale SHAs remain pending refresh/review.

| Branch | Current live head SHA | Review status |
|---|---|---|
| `ci/rust-core-tests` | `3df285889d0cb4215c614fd13bf60d69314bac76` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `ci/ubuntu-version-matrix` | `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `design/authority-approval-issue-consume-contract` | `25c15b442f1afa2994caed2039b7735a5cff9bfa` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `design/authority-workspace-protocol-v1` | `a5e3cc4ffd3342bf71bb1ca9e8a1bfc4a2293a22` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `design/rust-authority-snapshot-integration` | `17ab28990bda36fd223cecf7e543ddd40bd1251b` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `design/secure-workspace-read-acquisition` | `4acbee29e26fc93896c9f74c6adffe89f4c555cc` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/accurate-capabilities-and-limitations` | `bd561a604a29aa52f5fca8c938419ba683c20d74` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/authority-attestation-verification-readiness` | `71523ae58a98a8faf168094b38ab98cd8fefee68` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/authority-runtime-verification-contract` | `71e64e8ce84da231c0222b20fca987d30b6543d1` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/local-storage-ipc-security-boundary` | `867cad59ed6c0f2c85b315cf22b7bc72d8b10413` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/macos-firmlink-xnu-security-audit` | `903f736a9f60b7cfef411b3c3d1a36b136e249e7` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/native-filesystem-roadmap-status-2026-11-24` | `c28d09b5671952889b1a376c5c1606b3379d4b34` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/reconcile-project-roadmap-2026-11-24` | `4a013692e3ddc4e8adb29ca3e6f425ef40c34610` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/release-status-readme-accuracy` | `459370a9f031b57919a283a5e9c2abbd1b7e4203` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/roadmap-snapshot-approval-status-2026-11-24` | `3374c1eeba68962f5413ef9039cfa5b494b23e7b` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/typescript-privileged-operation-inventory` | `c953b8ccc4cb729a70c2281b5de6324f7c8946dd` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/update-authority-roadmap-stages` | `ac326d40baacbab266dc5f06ca7c8da62862c7a9` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `docs/windows-nt-ffi-sdk-audit` | `2c878152d06301f5cd84ab0d14083bf04d3f3e09` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `feat/macos-bulk-firmlink-preflight-rebase` | `bf2d918a761f8b2ef5f93316674f293a63046e80` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `feat/macos-firmlink-runtime-capability` | `15e9a8ce6d7d1a974fc04e369e8fffb899119916` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `feat/real-streaming-provider-tests` | `7ce37bbc8ef3d46a57487f5c251be2ccb8f571aa` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `feat/retrieval-evaluation-baseline` | `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `feat/rust-sidecar-stdio-server` | `9b884836ee1b76aee60be0217d478edb124263db` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `feat/safe-patch-preview-rollback` | `d75ddc50268f24665106c99eb5390a5dee0a442c` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `feat/typescript-rust-sidecar-client` | `d30c70c5f485b2905aed78dd16bb593af3089d8b` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `fix/retrieval-evaluation-dedup` | `c9de1650dc383dceaf9288d119ba077b585067fc` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `fix/typescript-portable-path-c1-controls` | `7477b4146be22b75d39c5096d22256018710b4a0` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `fix/typescript-sidecar-ci-scope` | `590ba5c5462223b21e85e6484357f7fbbed32e81` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `hardening-path-boundary-tests` | `392cd82af24d9bb34fcaf8a992cfbc8e4a8dea09` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `impl/authority-approval-protocol-v21-rebased` | `8f5bdc351896962d052058353cdf33acf88e1aa5` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `impl/authority-approval-protocol-v21` | `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `impl/authority-approval-registration-binding` | `387ea67fc6bae0d8352e566890f0b7b195c6dbcf` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `impl/authority-protocol-v2-dtos` | `805c4fb3cbacfd8f79da87faa06c06342ff3a269` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `impl/typescript-authority-protocol-v2-client` | `328ad3d338f7da9cf31ec3aa72be531ad4a2e615` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `integration/snapshot-approval-native-stack` | `14ce4d420c401d3e5ddf4e1983e7816de8974444` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/action-approval-binding` | `28a0c286fd11a650ba6fd7bfa2a72385d9130b43` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/approval-monotonic-deadlines` | `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/approval-snapshot-binding` | `94f73c4163f2e9e3fa520e780b00f77cf4d65309` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/audit-event-contract-validation` | `f2317609132a3e6bc5e5e5f2df9b5e5003923ad5` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/authority-build-provenance-attestations` | `171f3c3d4197b463135baf8fd0b018c39a2d3ec5` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/azure-identity-4131-msal51-node20-candidate` | `96dda1f0ddb81dbc6b4f7ce56b023bef55cfdd47` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/azure-identity-4141-msal71-candidate` | `3e002b0d49383fd2515cc2389d4981753f8a1b4f` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/azure-msal-uuid-remediation` | `3350ef8c336efa11a37e81a21c65d3c141bb6f0d` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/azure-node20-compatible-candidate` | `6025b8ffed313db2828161687c5359a38bf2b814` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/bounded-filesystem-ops` | `cd4b1093d673851ea9cccafea06ed93399477f79` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/brace-expansion-node20-candidate` | `513f4a640c277a146f59c43da017512af233d52d` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/canonical-action-digest-v1` | `ac55ef066da67ac41bc67237b2533c5b99f3f15b` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/controlled-write-design` | `d160b4b414e3162ccd4dfe064b839028e409d661` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/cross-language-contract-verification` | `18706772f4c78c917a0db7870da512c44c66fd9c` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/fifo-snapshot-rejection-test` | `4e50bc372ba1c3ea27a525737da2712fe09e4118` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/glob-minimatch-node20-candidate` | `562bad242a10ce0dadddfa980441dd8572a4d943` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/isolate-vsce-node22-toolchain` | `a57073ec581cd15ff022c63429f7c760fe1ef709` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/linux-no-mount-crossing` | `31f7bc93702ba393d87ce9650f339c92d327ba68` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/linux-openat2-acquisition-design` | `fa98375916c77e4ac99dc71f65b38a4aac2e3e20` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/linux-openat2-snapshot-adapter` | `aed9b690a930168f70a2c9be9bc8ed3f71a524f6` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/linux-root-handle-acquisition` | `03c07d372193a38c5e40d34bb00da791fb52897b` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/linux-snapshot-adversarial-tests` | `10a0762ab93f9f6f9491b21e48429cf28efde0f2` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/macos-handle-snapshot-adapter` | `ef155b669cd82a1b502a3790efd282034adfc483` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/msal-uuid-11-node20-candidate` | `f718d30afa0d2571fdd5110ce9ed029cad59c80c` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/native-filesystem-api-review` | `e7dab6d7f39916b17253d79323fd498fbff9149e` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/native-workspace-adapter-factory-v1` | `2238a9786d44344c0bde64364a99dc8708b540e6` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/nonblocking-snapshot-open` | `c5c851a902f9514c8505492fc60edc2afefba7a5` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/npm-audit-report` | `96bf0598bb15fc0b9e76f92ad55ff97055f030e8` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/npm-lockfile-reconciliation` | `29f6d2a62608f9b57a15b97ba5f0e9fd8850f07c` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/npm-semver-remediation` | `30964e93f1e6523ef0c6466a9208df9e1e5c4aed` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/patch-proposal-validation` | `37ea33ffe9be17b1fdbd2bd3f4095556e376a0d7` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/persistent-approval-replay-store` | `4b8b7fe42c7ce2ab7398951dd77006d6772d0995` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/persistent-approval-retention` | `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/portable-invalid-character-tests` | `92870126190dbafab247cb05957e6f7e6e748f0d` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/portable-snapshot-path-hardening` | `7bbfb77e4068038eade910115db67621704d65ef` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/reject-hardlinked-snapshot-targets` | `4ff60bd3c0b4691aa8d3df27a5ff928819875045` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/remove-unused-uuid` | `62c46a0fab38dc40affc0eacff0040fda3bac835` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/rust-audit-event-dto` | `3848db1aa6989d36ec32e7b98a2ebce1ecdc2416` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/rust-core-policy-prototype` | `a69941d7bd540e5524e5d3750c55a6346225518b` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/rust-owned-approval-clock` | `2b19247d975ba7800ec2a030d0d94366aeaf2665` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/rust-workspace-path-validation` | `76e770b305a7433e493c037853c571f466e5006a` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/rust-workspace-registry-v1` | `4142b0dd89fab1dff745865104d4f4aefe9c9ee1` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/security-decision-contract-alignment` | `0be5e964591139f3ac6e1fda324aff337975932c` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/semver-safe-audit-remediation` | `61493bd36f945a7992979ffafc5862b606cd05fd` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/semver-safe-transitive-audit-remediation` | `c14f500eef2c05d62ea975a010c9ff05d87214f1` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/shared-portable-path-validator` | `93b42540956ff531d99c3c7a8abddbff425d401b` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-adapter-request-integration` | `35c56b8b3104dad6a7cb8f5e1ebe22f08603f826` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-bound-approval-store-v1` | `13e286f29d110e96fe80e2c87a3f75954ba20da3` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-capture-request` | `ae730c9c92e22d11780c77f095c9f4eec044bb3e` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-capture-trust-boundary-audit` | `fb2068ed28b2295045c037fcab747ce551b92efc` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-contract-builder` | `81a1593dff46d143948efe98da2ca59f2007b6f1` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-identity-captured-length` | `3394e0d515a109f3c920052a4f416b37e9ca410d` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-mutation-detection` | `450f2968af7294a8d8f2e8a92cd2779aede630db` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-mutation-detection-tests` | `1c57f24a236ef945076060dd440d7841abdf360c` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-payload-validation` | `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-rename-race-assert-success` | `8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/snapshot-rename-race-tests` | `12354f7e0cbc2a941f93fe3987f9276625b6712d` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/sqlite-storage-bounds` | `61330e6564e6067a56bfd0ff582dffefc72d6c9d` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/strict-unified-diff-validation` | `0f150641e8eba9b1e5b5bf7605c3533cf952dcf3` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/typescript-eslint-v7-remediation` | `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/typescript-eslint-v8-remediation` | `198645acb8639362c28032387044ff9ace5b930b` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/windows-root-handle-proof` | `07d4ab0415061f93d0be32cac8d0aeda0c364313` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/workspace-snapshot-adapter-contract` | `700bdbd6422c07baa6d2849c38493d5f002f16e6` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/workspace-snapshot-adapter-research` | `47b07b50526db530a96d7691fe05e934be932c94` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `security/workspace-snapshot-contract-v1` | `b073397fc0438d5913a71682aeb466104333c22e` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/authority-artifact-verification-contract` | `71bfe8cda54cc58f60f0028e970f70fa6819e428` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/authority-v2-adversarial-handler` | `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/linux-bind-mounted-workspace-root` | `ddee8b86b00debbf55912540df986b273ec832dd` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/linux-tmpfs-mount-boundary` | `143587fcd6394dea41f886d9a7957f147761711d` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/linux-tmpfs-workspace-root` | `27e565bd3da80b797766ad2cb27aad648e7416b3` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/macos-26-intel-firmlink-matrix` | `6f0979aa9a78030d8cc29d44c799a37bb3a6b5d1` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/macos-bulk-record-parser-hardening` | `e5aa965e1e994012a3d766c720acf541c533b387` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/macos-bulk-record-parser-hardening-v2` | `2d2a153c8775f075f69bd79a162be550bea11472` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/macos-firmlink-extended-bulk-evidence` | `bee16c6261bbe614010d407626f3b8b8292bd586` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/macos-openat-resolve-beneath-firmlink` | `9786b155d7716fdf9699fd86fc593f4b90307d2e` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/windows-final-file-mutation-race` | `f2e5c0a27ec6cad8a1039a7e4477615d61720718` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/windows-junction-race-retry` | `2471e6ea950c6ca24895e02982c936f0dff47d20` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
| `test/windows-sdk-abi-probe` | `34392a1594160fa616944d6e8aca5e64dd640471` | Pending: add to exact-head code review queue; inspect unique delta, inherited findings, CI and ancestry |
