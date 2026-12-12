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
