# LOCO Agent Polyglot Threat Model (Proposal)

**Status:** Proposed  
**Version:** 0.1  
**Scope:** Threats and controls for the proposed TypeScript/Python/Rust architecture.

## Assets

- Workspace source files and metadata.
- User credentials, API keys, local model endpoints, and tokens.
- User approval decisions.
- Security policy and capability configuration.
- Task state, history, and retrieval index.
- Patch content and backups.
- Integrity of the LOCO Agent executable components.
- Availability and correctness of the extension.

## Trust boundaries

1. **User ↔ VS Code UI:** UI events and settings may be malformed or stale.
2. **Extension ↔ AI layer:** AI service may fail, be compromised, or return maliciously crafted output.
3. **AI ↔ workspace data:** Source files, READMEs, comments, issues, retrieved documents, and instructions are untrusted and may contain prompt injection.
4. **Extension/AI ↔ Rust core:** Requests are untrusted even when they originate from sibling components.
5. **Rust core ↔ OS/filesystem/processes:** OS behavior, filesystem races, symlinks, permissions, and process outcomes must be considered.
6. **LOCO ↔ external providers:** Remote services, network responses, and endpoint configuration may be untrusted.

## Threats and required controls

### T1 — Prompt injection causes unauthorized action
**Threat:** Workspace content or provider output instructs the agent to exfiltrate data, execute commands, or change unrelated files.  
**Controls:** Treat model output as proposals; tool allowlists/capabilities; Rust authorization; explicit approvals; no secrets in prompt context by default.  
**Tests:** Prompt-injection fixtures attempting outside-workspace reads, secret discovery, command execution, and approval bypass.

### T2 — Path traversal or workspace escape
**Threat:** Malicious or malformed paths use parent traversal, sibling-prefix tricks, absolute paths, alternate separators, dot segments, or symlinks to escape the workspace.  
**Controls:** Canonicalize and validate at the point of use; handle symlinks; reject ambiguous/empty paths; validate the final resolved target; use safe write primitives and minimize validation-to-use races.  
**Tests:** Traversal variants, sibling-prefix paths, root itself, relative paths, empty inputs, symlink escape, and race-oriented integration tests. Lexical containment alone is not sufficient.

### T3 — Approval tampering or stale approval
**Threat:** An approved action is changed after review, approval is replayed, or approval for one target is reused for another.  
**Controls:** Bind approval to canonical action parameters, target, content digest, identity, scope, and expiry; Rust verifies binding and freshness; approval is single-use where appropriate.  
**Tests:** Mutate command, path, patch content, target, and expiry after approval; replay approval; concurrent approval use.

### T4 — Execution bypass
**Threat:** TypeScript or Python invokes a shell/file-write route that bypasses the security core.  
**Controls:** Centralize privileged operations; inventory and remove bypass paths; Rust owns execution authorization; static checks and integration tests enforce the boundary.  
**Tests:** Attempt direct execution from each component; assert denial or absence of capability.

### T5 — Compromised or malicious provider
**Threat:** Provider returns malformed data, oversized responses, misleading tool calls, unsafe patches, or credential-leak instructions.  
**Controls:** Validate schema, limit response size, timeout/cancel, redact logs, and pass all actions through Rust policy.  
**Tests:** Malformed JSON, oversized payload, partial streams, error responses, malicious tool proposals, and timeout.

### T6 — IPC spoofing, injection, or resource exhaustion
**Threat:** Local IPC messages are forged, malformed, replayed, oversized, or flood services.  
**Controls:** Prefer stdio IPC for the Rust sidecar where practical; versioned schemas, bounded messages, request correlation, timeouts, cancellation, process ownership, and no unauthenticated exposed listener.  
**Tests:** Wrong protocol version, malformed framing, unexpected IDs, oversized messages, request flooding, service crash/restart.

### T7 — Secret leakage
**Threat:** Credentials or sensitive workspace content leak into logs, telemetry, prompts, crash dumps, or persistent history.  
**Controls:** VS Code SecretStorage/OS credential store, redaction, data minimization, opt-in diagnostics, retention controls, and secrets scanning.  
**Tests:** Known sentinel secrets must not appear in logs, error messages, telemetry, or persisted output.

### T8 — Unsafe patch or filesystem mutation
**Threat:** File is modified unexpectedly, patch conflicts, target changes during review, write partially completes, or rollback is unsafe.  
**Controls:** Preview diffs; approval; reread and compare target state; bounded files; atomic writes where supported; backups; reject conflicts; Rust-controlled write path. Consider filesystem race limitations explicitly.  
**Tests:** Dirty target, stale target, patch conflict, interrupted write, permission error, backup corruption, symlink swap, rollback.

### T9 — Denial of service / resource exhaustion
**Threat:** Unbounded queue, huge files, excessive concurrency, model loops, or provider stream consumes memory/CPU.  
**Controls:** Bounded queues, concurrency limits, file/message limits, timeouts, cancellation, retry budgets, and per-task resource ceilings.  
**Tests:** Queue saturation, oversized files/messages, stalled stream, runaway task, repeated provider failures.

### T10 — Dependency or supply-chain compromise
**Threat:** Malicious, vulnerable, or compromised packages/build artifacts enter the extension or sidecar.  
**Controls:** Lockfiles; reproducible installs; dependency audit; minimized dependency sets; provenance where feasible; pinned toolchain; CI scanning; review of updates.  
**Tests:** CI dependency checks, build provenance checks where available, license and vulnerability policy.

### T11 — Local service misconfiguration
**Threat:** AI service or local model endpoint points to unintended remote host, or service is impersonated.  
**Controls:** Explicit endpoint settings, safe defaults, loopback restrictions for local service modes, endpoint validation, visible connection status, and careful handling of redirects.  
**Tests:** Unexpected remote host, redirects, invalid schemes, unavailable endpoints, and spoofed service responses.

### T12 — Policy downgrade or fail-open behavior
**Threat:** Policy/core unavailable, version mismatch, or error causes operation to proceed with weaker checks.  
**Controls:** Fail closed for privileged actions; compatibility/version negotiation; deny on unknown action types; no silent downgrade.  
**Tests:** Core offline, malformed policy, unknown action, incompatible protocol, timeout, and unexpected exception.

## Security invariants

- No model-generated action executes without security-core authorization.
- No privileged action can be performed through a bypass path.
- Unknown action types are denied.
- Failed security checks never fall back to permissive behavior.
- Approval is specific, fresh, and verifiable.
- Workspace boundaries account for filesystem resolution and symlinks.
- Sensitive data is not logged by default.
- Limits and cancellation apply to every untrusted input path.
- The system can explain why an action was denied without leaking secrets.

## Residual risks

Rust does not automatically provide sandboxing. A Rust process can still contain logic flaws, use unsafe code, call dangerous OS APIs, or suffer TOCTOU races. Security claims must be based on tested controls, architecture, OS enforcement, and review—not language choice alone.

## Validation strategy

- Unit tests for each policy rule and validator.
- Integration tests across TypeScript, Python, and Rust boundaries.
- Adversarial tests for all threats above.
- Platform-specific filesystem tests (Windows, macOS, Linux).
- Dependency and supply-chain checks.
- Manual VS Code Extension Development Host smoke test.
- Security review of privileged interfaces before release.


## Scoped PR #9 architecture/threat-model review — 2026-12-05

Reviewed PR #9 at head `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`, including all three changed documents: `POLYGLOT_ARCHITECTURE.md`, `POLYGLOT_MIGRATION_ROADMAP.md`, and this threat model.

The documents consistently establish the intended trust boundary: TypeScript owns presentation/integration, Python produces untrusted proposals, and Rust is the authoritative policy/authorization and privileged-operation gate. The threat model explicitly covers prompt injection, workspace escape, stale/tampered approval, execution bypass, provider compromise, IPC spoofing/resource exhaustion, secret leakage, unsafe mutation, supply-chain risk, local-service misconfiguration, and policy downgrade/fail-open behavior. The roadmap stages migration behind contracts, adversarial tests, platform validation, rollback and packaging gates. No implementation or security-certification claim is made.

No blocking contradiction or actionable defect was established in this documentation-only scoped review. Residual design work is correctly left open: Python runtime packaging, detailed IPC authentication/process ownership, contract compatibility policy, integration acceptance criteria, and independent security review before privileged implementation. These are roadmap/decision gates, not evidence that the proposed architecture is already implemented.

No formal independent review submissions or inline review threads were found. No workflow runs were returned for exact PR head `e5baf884...`; the change is documentation-only. Follow-up current-head check (2026-12-05): PR #9 head is `c68f4ee63da774220e373772a613cf2bfe46d3f0`, base `main` is `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`, compare is 4 ahead / 0 behind, and GitHub reports mergeable=true. The newer head adds only this review-note documentation; the three architecture documents reviewed above are unchanged. No exact-head Actions runs are present. Keep PR #9 draft/open until an independent review and explicit architecture decision; mergeability and a scoped author review are not approval.


## Current-head reconciliation — PR #9 / `architecture/polyglot-foundation` — 2026-12-09

- Re-fetched the live branch and PR #9. Current head is `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8`; PR #9 remains open/draft, targets `main`, and GitHub currently reports mergeable=true.
- Compared the current head with its immediately preceding reviewed head `c68f4ee63da774220e373772a613cf2bfe46d3f0`: 1 commit ahead / 0 behind. The only changed path is this threat-model document (one-line review-state refresh); the architecture proposal and migration roadmap are unchanged. The original three-document proposal was reviewed at `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`; the subsequent `c68f4ee...` documentation-only successor and current one-line documentation successor do not alter its architecture content.
- Compared with current `main`, the branch is 5 commits ahead / 106 behind and diverged. This is a documentation proposal branch, not an implementation candidate. No Actions runs or commit statuses were returned for the current head; no test execution is claimed for documentation-only changes.
- PR #9 has one author-associated COMMENTED review submission and no inline review threads; no independent approval exists. Keep draft/open pending independent architecture/security review, explicit architecture decision, and deliberate mainline ancestry reconciliation. Do not treat mergeability or this scoped review as approval.
- Scoped current-head documentation review: no new actionable defect found in the one-line documentation-only delta. Open architecture decisions remain Python runtime packaging, detailed IPC authentication/process ownership, contract compatibility policy, integration acceptance criteria, and independent security review before privileged implementation.


## Exact-current-head review refresh — 2026-12-12

Rechecked PR #9 at live head `e3f9ff1f8af34d33373d97da10d47a325efff16e`. Compared with previously reviewed head `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8`, the successor is one commit ahead and changes only this threat-model document (+9 lines). The architecture proposal and migration roadmap are unchanged from the original three-document review at `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`.

### Scoped result

- The documentation-only delta updates review/ancestry status; no new architecture or threat-model defect was found in that delta.
- The proposal continues to define Python/provider/workspace content as untrusted, TypeScript as presentation/integration, and Rust as the intended authoritative privileged-operation gate. The threat model covers prompt injection, path escape, approval tampering/replay, execution bypass, IPC/provider threats, secret exposure, unsafe mutation, supply chain, resource exhaustion and fail-open behavior.
- This is still a proposed architecture, not an implemented or certified security boundary. Detailed IPC peer/process authentication, Python runtime packaging, contract compatibility, end-to-end enforcement and supported-platform acceptance remain open design/integration gates.
- PR #10's current contract schema still has a required-field mismatch with the Rust decision DTO; that dependent contract stack must be reconciled before treating this architecture's cross-component contract gate as satisfied.

### Exact-head validation and ancestry

- Current head: `e3f9ff1f8af34d33373d97da10d47a325efff16e`.
- Compared with live `main` at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`: 6 ahead / 0 behind; merge base is main. This is a documentation proposal branch.
- Exact-head pull_request/push workflow lookups returned no runs; combined commit status is empty. No tests are claimed for the documentation-only change.
- One author-associated COMMENTED review exists; no independent architecture/security approval is recorded.
- PR #9 remains open/draft. Keep it pending independent architecture/security review, explicit architecture decision and deliberate mainline integration. Do not infer approval from its current mergeability flag.

**Disposition:** scoped current-head documentation review refreshed; no new defect in the one-commit delta. This review does not certify the architecture or authorize privileged operations.


## PR #9 current-head review reconciliation — 2026-12-12

- PR #9 live head refreshed to `5ff6fe79eb8197aaf04b73956649ce6ad404b0b7`. The exact-head COMMENT review #6311773307 records that the successor changes only this threat-model document; the architecture proposal and migration roadmap remain unchanged from the original three-document review at `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`.
- The proposal continues to treat AI/provider/workspace content as untrusted, TypeScript as presentation/integration, and Rust as the intended authoritative privileged-operation gate. Threat coverage includes prompt injection, workspace/path escape, approval tampering/replay, execution bypass, provider/IPC threats, secret leakage, unsafe mutation, resource exhaustion, supply-chain compromise and fail-open behavior.
- The proposal is not an implemented or certified security boundary. Detailed IPC peer/process authentication, Python runtime packaging, contract compatibility, end-to-end enforcement and supported-platform acceptance remain open.
- Exact-head pull_request workflow lookup returned no runs; combined status is empty. No tests are claimed for this documentation-only head.
- Compared with live `main` `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`, current branch is 7 ahead / 146 behind, diverged at main. GitHub reports PR #9 open/draft and mergeable=true; this does not remove the behind-main ancestry gap.
- PR #10 / `architecture/action-contracts` remains a dependent contract proposal. Current PR #10 head `0ae33786827f72dd39af21c8a1e2a9ec266e9784` compares with PR #9 head as diverged 17 ahead / 4 behind at `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`. Its schema/Rust DTO `message` required-field mismatch and missing full same-tree validation remain unresolved.

**Disposition:** scoped documentation review at current head is recorded; no new defect found in the documentation-only successor. Keep PR #9 open/draft pending independent architecture/security review, explicit architecture decision and mainline ancestry reconciliation. Do not treat mergeability or the author-side COMMENT review as independent approval.
