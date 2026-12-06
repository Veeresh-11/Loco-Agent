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


## Current-head review — PR #18 cross-language action contract verification — 2026-12-06

Reviewed PR #18 at current head d784371de96739cb6e88c2bee12c84fcf4576cd5. The original contract/digest changes and current optional-field parity follow-up were re-read.

### Source review
- Rust ProposedAction now serializes enum variant fields with camelCase; ActionProposal carries createdAt and optional reason. The digest parser checks ASCII before byte slicing, preventing non-ASCII UTF-8 panic.
- The Contract Validation workflow runs Python JSON Schema tests, Node 24 TypeScript digest vectors and Rust core tests with read-only repository permissions and path filters for contracts/core changes.
- Found a concrete serialization/schema mismatch: Rust Option fields previously serialized None as JSON null, while the schema described those optional properties as non-nullable and omitted. Fixed by adding skip_serializing_if=Option::is_none to max_bytes, expected_target_sha256, working_directory, timeout_ms and reason.
- Aligned the schema with Rust deserialization semantics by allowing explicit null for those optional fields; added Python regressions for null across read_file, propose_patch and run_command. Added a Rust regression requiring absent Option fields to be omitted on serialization.
- The schema format checker is constructed with FormatChecker but this PR does not pin/assert that the optional date-time checker is registered or test impossible dates. The later audit-event work discovered this runner-level weakness and added a pinned RFC3339 checker there; proposal createdAt still needs an explicit checker-availability/invalid-date regression.
- The security-decision DTO remains a separate incomplete contract, as the PR body states; PR #19 adds its wire DTO but still has strictness/validation/binding gaps.
- No execution integration or authorization behavior is added.

### CI and ancestry
- Original exact-head Contract Validation #44242772515 and Rust Core Tests #44242772489 passed on head 18706772f4c78c917a0db7870da512c44c66fd9c, before the optional-null serialization/schema changes.
- No PR/push workflow runs or combined status checks were found for current head d784371de96739cb6e88c2bee12c84fcf4576cd5. Current optional-field parity fix is therefore not yet CI-validated.
- PR #18 is 13 commits ahead / 0 behind parent PR #17 head ac55ef066da67ac41bc67237b2533c5b99f3f15b; merge base equals base. No formal reviews or inline threads; GitHub reports mergeable=true. Independent review pending.

### Disposition
The Option null/omission mismatch is fixed in source/schema/tests, but acceptance remains pending fresh exact-head Contract/Rust CI, date-time checker assertion for createdAt, independent review and full ancestry review. Keep PR #18 draft/open. Digest equality and schema validity are not user approval, identity authentication or authorization.
