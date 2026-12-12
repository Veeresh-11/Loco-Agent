# LOCO Agent Contracts v1.0

These schemas define the first proposed cross-component message shapes for the TypeScript extension, Python AI service, and Rust security core.

## Contract files

- `action-proposal.schema.json`: AI-generated request for a possible action. **Untrusted input; never an authorization.**
- `security-decision.schema.json`: security-core response: `deny`, `approval_required`, or `allow`. The client must correlate it to the request and verify freshness.
- `audit-event.schema.json`: minimized security and execution metadata. Do not put credentials, full prompts, or full file contents in audit details.

## Flow

1. Python creates an action proposal and sends it to the extension.
2. The extension displays it and obtains user confirmation where required by the policy.
3. Rust independently validates proposal, workspace scope, policy, approval evidence, and current target state.
4. Rust returns a security decision.
5. Only an allowed, validated action reaches the controlled execution primitive.
6. Result is reported and a minimized audit event is recorded.

## Action types in v1

- `read_file`: scoped read request; Rust still enforces workspace policy and size limits.
- `propose_patch`: proposed content change; Rust validates target, current-state digest (when supplied/required), patch size, and approval binding before applying through controlled write logic.
- `run_command`: process proposal. Policy should default to approval-required or deny; no schema-valid command is automatically trusted.

## Important security notes

- JSON Schema validation is necessary but not sufficient. Paths must be resolved and validated against the actual filesystem by Rust at the point of use.
- The `workspaceRelativePath` pattern rejects leading slash/backslash (including UNC and root-relative forms), drive-qualified paths, `.`/`..` path segments, repeated separators, and trailing separators as an early syntactic filter. It does not protect against symlinks, alternate platform path semantics, device namespaces, or filesystem races; Rust must still resolve and validate the actual filesystem object.
- The decision message is not proof of authorization by itself. The implementation must correlate request IDs, validate the action digest, and use protected state to prevent replay.
- Every security decision requires `expiresAt`. An `approval_required` decision must include `approvalChallenge`; `deny` and `allow` decisions must not include one. Consumers must enforce `issuedAt < expiresAt`, ensure the challenge expires no later than the enclosing decision, bind its digest to the canonical action, and reject expired/replayed decisions. The `allow` decision must be narrowly scoped and time-limited; approval must not survive mutation of action parameters.
- Audit `details` is limited to 32 entries, 64-character keys matching `[A-Za-z0-9_.-]+`, and string values up to 256 characters. These schema limits complement, but do not replace, an overall serialized event byte limit in the audit writer.
- Unknown action types must fail closed.
- This version is a design contract and is not yet wired into runtime code.
- Schema `format` fields require a validator configured to check formats, not merely accept the schema.

## Compatibility

`contractVersion` is required and currently fixed at `1.0`. Breaking changes should introduce a new version or documented compatibility policy. Do not silently ignore unknown security-relevant fields.

## Examples

See `examples/action-proposal.read-file.json`, `examples/action-proposal.patch.json`, and `examples/security-decision.approval-required.json`.

## Scoped review checkpoint — 2026-12-06

The current review confirms that the path pattern is only an early syntactic filter. It rejects rooted paths, drive prefixes, dot segments, repeated separators and trailing separators, but it does not reject every platform-specific path form (for example, a colon in a non-leading path segment). Rust must reject Windows alternate data streams/device namespaces as appropriate and validate the actual filesystem object at the point of use; schema acceptance is never authorization.

The security-decision schema on this branch currently does not require `message`, while the Rust `SecurityDecisionContract` DTO defines `message: String` as non-optional. This wire-shape mismatch must be corrected in this stack before integration. A later fix exists on a separate branch/PR, but it is not present in this branch's current schema.

The examples parse as JSON and targeted path-pattern checks were run during review. Full Draft 2020-12 schema validation with format assertion and TypeScript/Python/Rust consumer contract tests have not been run on this exact head. Keep the contract PR draft until those validations, parent-stack reconciliation and independent review are complete.


## Exact-current-head review refresh — 2026-12-12

Reviewed PR #10 at source head `c0dc08949f75d055f48c2b68cf2e67d490123136`. Compared with the previously reviewed source head `5fc0cfe614a3f51388046019ebd718f5d68d7e8f`, the four-commit delta changes only this README (+9/-1) and one character in the action-proposal path pattern. The schemas and examples were parsed as JSON during this refresh.

### Confirmed contract properties

- The action proposal is explicitly untrusted and does not grant authorization. The path expression is only lexical filtering; Rust must still resolve the actual filesystem object and reject platform-specific path forms, symlink escapes and races.
- The decision schema rejects unknown top-level and nested challenge fields, requires expiry, requires a challenge for `approval_required`, and forbids a challenge for `deny`/`allow`.
- The audit schema bounds details to 32 entries, constrains keys to 64 characters and limits string values to 256 characters. The audit writer still needs its separately documented serialized-event byte ceiling.
- Schema `format: date-time` checking must be enabled by consumers. Schema syntax, expiry ordering, trusted time, freshness, request correlation, replay prevention and authorization are distinct runtime checks.

### Outstanding wire-parity finding

The current `security-decision.schema.json` still does **not** include `message` in its top-level `required` list, although the Rust `SecurityDecisionContract` DTO defines `message: String` as mandatory. PR #183 proposes the matching required field and Rust bounded serialization/deserialization, but it is a separate, open/draft, diverged branch and is not integrated into this PR #10 tree. Do not treat that separate fix as present here. Reconcile the schema and DTO in one resolved integration tree before contract acceptance.

### Validation and ancestry

- Current source head: `c0dc08949f75d055f48c2b68cf2e67d490123136`.
- Declared base PR #9 SHA: `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`; compare: 16 ahead / 0 behind.
- Live PR #9 head: `e3f9ff1f8af34d33373d97da10d47a325efff16e`; compare: 16 ahead / 3 behind, diverged at `e5baf8849ecff39fbcd8f52a760c19cb0d8bd1f8`. GitHub's PR mergeability flag is not a substitute for this ancestry/resolved-tree audit.
- Exact-head pull_request and push workflow lookups returned no runs; combined commit status is empty. Full Draft 2020-12 validation with `FormatChecker`, and same-tree TypeScript/Python/Rust consumer contract tests, remain unverified.
- One existing COMMENT review is author-associated; no independent approval is recorded.

**Disposition:** scoped source/schema review refreshed; no new defect was found in the four-commit delta. The existing `message` required-field mismatch remains an integration blocker. Keep PR #10 open/draft pending same-tree schema/DTO parity, exact validation, live-parent ancestry reconciliation and independent contract/security review. No runtime capability or authorization is created by these schemas.
