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
