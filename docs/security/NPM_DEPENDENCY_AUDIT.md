# npm dependency audit workflow and remediation status

**Scope:** read-only audit of the committed npm dependency graph in `package.json` and `package-lock.json`. This workflow reports vulnerabilities; it does not update dependencies or authorize a release.

## Workflow controls

- Runs on pull requests and pushes to `main` when `package.json`, `package-lock.json`, or the audit workflow changes.
- Uses `ubuntu-24.04`, Node.js 20, workflow/job permission `contents: read`, an immutable checkout action SHA, and `persist-credentials: false`.
- Runs `npm audit --json` against the manifest/lockfile and uploads the machine-readable report as a 14-day artifact.
- The report is also rendered in the GitHub step summary. Advisory/package strings are escaped as Markdown table cells to prevent registry-provided text from altering the summary.

## PR #155 review and lifecycle-script hardening

The original workflow at source head `96bf0598bb15fc0b9e76f92ad55ff97055f030e8` ran `npm ci` before the audit. That unnecessarily executed package lifecycle scripts from a PR-controlled dependency graph on a hosted runner, even though the task only needed the lockfile audit. The workflow was changed to run `npm audit --json` directly against the committed manifest and lockfile; no dependency installation or lifecycle scripts are required for this report.

The current source includes this hardening and the summary-cell escaping. Exact-head CI is required to prove that `npm audit` still produces a complete report without an install step. Until that run passes, the source fix is reviewed but not CI-validated.

## Historical audit evidence

The original exact-head run **#45602428334** completed successfully and reported 32 vulnerable package records in that then-current lockfile: 1 low, 9 moderate, 21 high and 1 critical. This is a historical snapshot for the old source head, not a current-main or current-candidate vulnerability count. The lockfile at the reviewed branch is format v3 with 789 package entries; current dependency advisories must be re-fetched from a successful current-head report.

## Enforcement semantics and limitations

- The workflow captures and logs the non-zero `npm audit` exit code, writes the JSON report and uploads it. It intentionally does **not** fail the job solely because vulnerabilities are present; a successful workflow run means the report was generated, not that the dependency graph is vulnerability-free.
- This is a reporting workflow, not dependency remediation. It does not run `npm audit fix`, update package versions, or establish compatibility/security of a proposed remediation.
- The workflow has no secrets and uses read-only repository permissions. The audit client contacts the npm registry; the JSON artifact contains advisory and package metadata.
- The audit does not independently verify package publisher identity, provenance, integrity beyond the lockfile's npm integrity data, or runtime behavior.
- Dependency changes still require explicit remediation decisions, compatibility tests, lockfile review and independent supply-chain/security review. Critical/high findings must not be treated as cleared merely because this report workflow succeeds.

## Stack and acceptance status

PR #155 is open/draft and based on an older PR #154 head. Current PR #154 has advanced beyond that declared base; reconcile the stack before integration. The report workflow is also separate from the VSIX package-boundary checks and does not fix their missing package-input path filters or old line-oriented action-pin validator.

**Disposition:** retain the report-only audit workflow after exact-head validation without `npm ci`; keep dependency remediation and release acceptance as separate gates. No claim of a clean dependency graph is made here.


## Current-head audit artifact and follow-up review — 2026-12-12

Reviewed PR #155 at source head `5db0677eb0491646be8dea9ca4ff93855d7785c9`. Exact-head run [#48951129811](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48951129811) completed successfully. Its only job performed checkout, Node setup, `npm audit --json`, and artifact upload; there was no `npm ci` or dependency lifecycle-script execution. This validates the report-only workflow path on this head, not the package install/build/test path.

### Current report evidence

- Artifact: `npm-dependency-audit-json`, ID `16606787365`, ZIP SHA-256 `8ff0bc82ecdadf60ab1ef3a6822579c39a6f7fdb058eb6e6d316247556ae3447`.
- Extracted `npm-audit.json` SHA-256: `cf1c44c5eaa3c29ab717ed62bcf9dc12c1e9a848abce30d7ab422bbea0cad318`.
- Current artifact reports **59 vulnerable package records: 2 critical, 21 high, 35 moderate, 1 low**. It classifies 7 as direct and 52 as transitive, across 788 dependencies (2 production, 787 development, 53 optional, 11 peer; npm's categories overlap, so do not sum them).
- Critical records: `cross-spawn` (locked `7.0.6`, vulnerable range includes `7.0.0–7.1.0`) and `handlebars` (vulnerable through `4.7.9`). Both report a fix available. The ESLint parent range `cross-spawn ^7.0.2` permits a patched 7.1.x release; the current lock has not applied it.
- High direct records include `@typescript-eslint/eslint-plugin` and `@typescript-eslint/parser`; high transitive records include `axios`, `brace-expansion`, `browserslist`, `fast-uri`, `flatted`, `form-data`, `js-yaml`, `linkify-it`, `lodash`, `markdown-it`, `minimatch`, `picomatch`, `tmp`, `underscore`, and `undici`. Moderate direct records include `@vscode/vsce`, `eslint`, `jest`, `ts-jest`, and `uuid`. The report's fix metadata often proposes major upgrades (for example ESLint/Jest/ts-jest/uuid); do not apply them blindly.
- The checked-in lockfile is v3 with 789 package entries. Its root metadata still lists `axios ^1.6.0` and `jest-util ^30.2.0`, neither of which appears in the current `package.json`; `axios` is reported as transitive, not direct. The manifest's only production dependency is `uuid ^9.0.0`. This confirms a manifest/lockfile reconciliation issue remains separate from the report-only workflow.

The current 59-record report is a fresh advisory snapshot for this PR head. The older 32-record report from run #45602428334 is historical and should not be compared as a like-for-like trend without controlling for both source lockfile and advisory-database time.

### Current-head code review finding

The workflow correctly removes `npm ci`, uses read-only permissions, full-SHA-pinned actions, `persist-credentials: false`, and escapes untrusted package/advisory values before rendering the summary. One report-integrity gap remains: the Node renderer defaults missing `report.metadata.vulnerabilities` and `report.vulnerabilities` to empty objects. If `npm audit --json` returns a valid JSON error payload (for example, a registry/network failure) without those fields, the step can render zero findings, upload the error payload, and still complete successfully. The current artifact contains valid metadata and this failure was **not** observed in run #48951129811. Before accepting the workflow, require the expected report shape, reject `report.error`/missing vulnerability metadata, and include the captured npm audit exit code in the step summary while continuing to allow exit code 1 for a valid report containing advisories.

### Stack, review and disposition

- Current PR #154 head: `a124d491da0c49c6d2cdc6284a9d5ad226729165`. PR #155 is 4 ahead / 5 behind, diverged at merge base `f27303dd28d4635b7115d616cb57c7d2acf4b084`. GitHub's mergeable flag is not a resolved-tree reconciliation.
- PR #155 has one author-associated COMMENT review and zero inline review threads in the retrieved review-thread list. No independent supply-chain/security approval is recorded.
- **Disposition: report workflow exact-head validation PASSED; dependency graph remains NOT ACCEPTED.** Keep PR #155 open/draft. Fix the report-shape false-zero condition, preserve the report-only/no-install boundary, reconcile stale lock metadata and branch ancestry, and use separate reviewed compatibility work for the critical/high advisories. A green report-generation job is not a clean audit or release approval.

## Next steps

1. Add strict schema/error validation for the npm audit JSON and surface the captured exit code in the summary; rerun on the resulting exact head.
2. Reconcile `package.json` and `package-lock.json` root metadata without introducing unreviewed dependencies.
3. Reconcile PR #155 with current PR #154 ancestry and rerun relevant package-boundary checks on the resolved tree.
4. Triage the two critical and 21 high records through bounded semver-compatible candidates, then test each selected candidate on supported Node/package workflows and obtain independent review.


## Report-integrity hardening and exact-head rerun — 2026-12-12

The missing-schema false-zero condition identified above was fixed in workflow commit `1688d1fa5689f7939b843b3a5dad987a3b0fe085`:
- The renderer now rejects non-object JSON, `report.error`, missing/non-object `metadata.vulnerabilities`, and missing/non-object `report.vulnerabilities`.
- It validates that `metadata.vulnerabilities.total` is an integer equal to the number of package records.
- It validates the captured npm audit exit code, permits exit code 1 for a valid report containing advisories, and rejects operational exit codes above 1.
- The captured exit code is included in the step summary.

A focused local Node check accepted the real 59-record report with audit exit code 1 and rejected an error-shaped registry response, a report missing vulnerability metadata, and an operational exit code of 2. This focused check is not a substitute for a committed automated unit test, but it exercises the new guards.

Exact-head npm Dependency Security Audit run [#48951558385](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48951558385) on workflow-fix commit `1688d1f...` completed successfully. The job performed checkout, Node setup, audit report generation, and artifact upload; it still does not run `npm ci` or lifecycle scripts. Artifact ID `16607535584`, ZIP SHA-256 `02b24b6c3ab9f91262bec94e08287658cb06aa739d881cb147b2bc764781158c`; extracted JSON SHA-256 `ce9984c8d2d3d9f9a77c1f903e078046a91e95ad4c0dd339ee91ba95b6f6e85d`. The rerun report remains **59 records: 2 critical, 21 high, 35 moderate, 1 low** (7 direct / 52 transitive). The workflow now reports the findings without treating the audit's expected exit code 1 as a workflow failure.

**Updated disposition:** the report-integrity finding is remediated in source and the exact-head reporting workflow passes. The dependency graph remains NOT ACCEPTED: the 2 critical and 21 high records remain; the manifest/lock root mismatch and PR #155/#154 ancestry divergence remain. Independent supply-chain review is still absent. Keep PR #155 open/draft and do not treat the successful report workflow as dependency remediation or release acceptance.


## Current PR #155 audit result — 2026-12-12

### Execution evidence
- PR branch source head: `ce09d1a3fc239faf4d1a6ebefd52b70095d5f6b3`; workflow run **#48951621581** executed the PR merge tree `f0302bfb2e8e435ea711787a34fdde495a61e31c` (base `a124d491...` + PR source).
- `npm ci --ignore-scripts --no-audit --no-fund` succeeded and installed 776 packages without running lifecycle scripts. This also checks the lockfile install graph. The subsequent `npm audit --json` generated and uploaded the report; the summary sanitizer completed successfully.
- `npm audit` returned exit code **1** due to reported vulnerabilities. The workflow job completed **successfully** because it is report-only and deliberately captures/logs that exit code rather than failing on vulnerabilities.
- Artifact: `npm-dependency-audit-json.zip`, ID **16607048777**, SHA-256 `aa2af517aef3d6891d4e96c13d9394ee6a83a780d769595ee0cf88dc6b8c0c5d`, 14-day retention.

### Current severity snapshot
| Severity | Vulnerable package records |
|---|---:|
| Critical | 2 |
| High | 21 |
| Moderate | 35 |
| Low | 1 |

- 59 vulnerable package records: **2 critical, 21 high, 35 moderate, 1 low**.
- Seven direct vulnerable packages: high — `@typescript-eslint/eslint-plugin`, `@typescript-eslint/parser`; moderate — `@vscode/vsce`, `eslint`, `jest`, `ts-jest`, `uuid`. `uuid` is the only production dependency; the others are development/build dependencies.
- Critical transitive packages: `cross-spawn` (dependency path through direct dev dependency `eslint`) and `handlebars` (path through direct dev dependency `ts-jest`).
- Other notable high transitive packages include `axios`, `undici`, `fast-uri`, and `js-yaml`. The shortest lockfile paths observed were: `@vscode/vsce → cheerio → undici`; `@vscode/vsce → @secretlint/node → @secretlint/config-loader → ajv → fast-uri`; `eslint → js-yaml`.
- The report marks all 59 records as having a fix path, but 22 fixes are major-version changes. Direct fix suggestions include `eslint@10.17.0`, `jest@19.0.2`, `ts-jest@19.0.14`, and `uuid@14.0.3`; verify the registry metadata and compatibility before changing these, especially major suggestions that appear non-monotonic relative to the currently declared package version. Do not run `npm audit fix --force` blindly.

### Lockfile consistency observation
- In the PR merge tree used by run #48951621581, `package.json` declares only `uuid` as a production dependency, while the `package-lock.json` root `dependencies` also contains `axios@^1.6.0`. The audit classifies `axios` as non-direct, and `npm ci --ignore-scripts` succeeded, but this unexplained root lock entry should be reconciled or explained. It may account for an otherwise unnecessary vulnerable package in the graph.
- The lockfile is v3 with 789 package entries. The report counts are a snapshot of the npm registry advisory data at run time; they can change as advisories are updated.

### Remediation priority (separate work, not performed by this report PR)
1. Trace and update the parent packages introducing critical `cross-spawn` and `handlebars`; add regression tests and verify the exact resolved versions.
2. Update the high direct `@typescript-eslint` parser/plugin and assess high transitive chains from `eslint` and `@vscode/vsce`.
3. Review the moderate direct `uuid` production dependency and `@vscode/vsce`, `eslint`, `jest`, `ts-jest` build dependencies; treat major-version suggestions as migration work.
4. Reconcile the lockfile-root `axios` entry; rerun `npm ci --ignore-scripts`, audit, TypeScript build, Jest and VSIX package/runtime smoke tests after any changes.

**Disposition:** current PR #155 report workflow is validated on the PR merge tree without lifecycle scripts; it correctly surfaces a non-clean dependency graph. It is not a remediation PR and is not a vulnerability-free gate. Keep dependency remediation separate and independently reviewed.
