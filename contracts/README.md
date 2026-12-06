# LOCO Agent Contracts v1.0

These schemas define the first proposed cross-component message shapes for the TypeScript extension, Python AI service, and Rust security core.

## Contract files

- `action-proposal.schema.json`: AI-generated request for a possible action. **Untrusted input; never an authorization.**
- `security-decision.schema.json`: security-core response: `deny`, `approval_required`, or `allow`. The client must correlate it to the request and verify freshness. Example: `examples/security-decision.json`; Rust wire DTO: `core/loco-core/src/security_decision_contract.rs`.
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
- The `workspaceRelativePath` pattern is only an early syntactic filter. It does not protect against symlinks, alternate platform path semantics, or filesystem races.
- The decision message is not proof of authorization by itself. The implementation must correlate request IDs, validate the action digest, and use protected state to prevent replay.
- The `allow` decision must be narrowly scoped and time-limited; approval must not survive mutation of action parameters.
- Unknown action types must fail closed.
- This version is a design contract and is not yet wired into runtime code.
- Schema `format` fields require a validator configured to check formats, not merely accept the schema.

## Compatibility

`contractVersion` is required and currently fixed at `1.0`. Breaking changes should introduce a new version or documented compatibility policy. Do not silently ignore unknown security-relevant fields.

## Examples

See `examples/action-proposal.read-file.json` and `examples/action-proposal.patch.json`.


## Current-head review — PR #19 security-decision wire DTO alignment — 2026-12-06

Reviewed PR #19 at exact head 0be5e964591139f3ac6e1fda324aff337975932c. The five-file diff adds SecurityDecisionContract/ApprovalChallengeContract, an example, Python schema tests and module export.

### Source review
- The DTO maps DecisionKind to the published snake_case enum and serializes camelCase fields. from_evaluation copies the pure evaluation result and accepts caller-supplied request ID, issued_at, optional expiry and approval challenge; optional fields are omitted during serialization when None.
- Tests cover wire field names/values and omission of optional fields. The example and Python tests cover schema validity, unknown top-level field rejection and nested actionDigest format.
- The PR's stated security boundary is correct: caller-supplied request ID/timestamps are not authenticated or trusted; the DTO does not sign decisions, authorize execution or integrate with an executor.
- **Rust/schema validation gap:** the Rust DTO derives Deserialize but has no deny_unknown_fields, so unknown top-level and nested fields may be silently ignored even though the schema rejects them. String fields such as requestId, proposalId, reasonCode, message, issuedAt, expiresAt and challengeId/actionDigest are not validated by the DTO; no Rust validate method checks schema bounds, formats or digest pattern. Option fields accept explicit JSON null during deserialization while the schema declares string/object types rather than nullable unions. PR #183 makes message required in the schema (matching the non-optional Rust String) but does not resolve the other parity gaps.
- **Binding/authority gap (documented):** from_evaluation accepts arbitrary caller-supplied request ID/time/challenge and does not bind challenge actionDigest to the evaluated proposal/action. Consumers must correlate request/proposal IDs, verify freshness/expiry and bind the challenge to the exact canonical action independently.
- No blocking defect in the narrow serialization mapping itself, but this DTO must not be treated as a validated security-decision response until the Rust/schema parity and binding checks are resolved.

### Validation and ancestry
- Exact-head Contract Validation #44243254657 and Rust Core Tests #44243254684 completed successfully.
- PR #19 is 5 commits ahead / 0 behind parent PR #18 head 18706772f4c78c917a0db7870da512c44c66fd9c; merge base equals declared base. PR #18 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped wire-mapping review complete; acceptance remains blocked on Rust/schema strictness/validation parity, request/challenge binding and independent review. Keep PR #19 draft/open. Serialization is not authentication, trusted time, approval evidence or authorization.
