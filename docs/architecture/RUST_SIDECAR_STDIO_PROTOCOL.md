# Rust Sidecar stdio Protocol

**Status:** Proposed v1 contract; implementation not yet present  
**Date:** 2026-11-24  
**Dependency:** PR #91 local storage and IPC security boundary

## Purpose and process topology

The first Rust integration should be a child process spawned and owned by the VS Code extension host. The parent launches a packaged Rust executable directly (never through a shell), supplies stdin/stdout pipes, and owns its lifetime. Python and model providers remain proposal producers; they do not connect to the Rust authority directly in v1.

This is a control-plane protocol for proposal evaluation only. The current Rust crate explicitly does not execute commands, read/write workspace files, or establish authorization for OS operations. A `decision: allow` is not an execution capability. No file bytes, patches, commands, credentials, or approval assertions are returned as executable authority.

## Framing and streams

- Use UTF-8 newline-delimited JSON (NDJSON): exactly one JSON object per line, terminated by LF. The receiver may accept CRLF by removing one trailing CR before parsing.
- Maximum encoded message size is 12 MiB including the newline. Reject an over-limit line before JSON parsing; do not buffer without a bound.
- A message must be a single JSON object. Reject blank lines, invalid UTF-8, duplicate/unknown fields (schema validation), malformed JSON, and trailing non-whitespace bytes.
- stdout is protocol-only. The Rust process must never print logs, compiler diagnostics, panic text, or progress output to stdout. Diagnostics go to stderr and must redact secrets and workspace content.
- Parent and child each maintain one reader and one serialized writer per pipe. Responses echo the requestId. No unsolicited messages are permitted.
- This is a single-parent/single-child, one-request-at-a-time v1 protocol. Do not pipeline or multiplex until bounded concurrency and cancellation semantics are designed and tested.

## Handshake and state machine

1. On launch, child waits for the first complete message and starts no work.
2. Parent sends `hello` with protocolVersion `1.0`, requestId, and fixed client name plus extension version.
3. Child responds with `hello` and supported capability list. V1 advertises only `proposal_evaluation`.
4. Parent must verify protocol version, expected server name, version presence, and requested capability before sending `evaluate`.
5. Child accepts evaluation only after successful handshake. It validates the envelope and nested ActionProposal schema, evaluates using Rust policy, and returns a `decision` with the same requestId.
6. Parent rejects mismatched/duplicate response IDs and unexpected response types. It never interprets a decision as permission to perform a privileged operation.
7. Parent sends `shutdown`; child replies `shutdown` with accepted=true, flushes stdout, and exits. EOF, broken pipe, malformed frame, handshake timeout, or parent termination initiates bounded shutdown and cleanup.

A protocol-version mismatch, malformed/oversized message, duplicate request ID, unknown message type, or request before handshake fails closed. No fallback to a local HTTP endpoint or direct TypeScript execution path is permitted.

## Message types

The machine-readable contract is `contracts/sidecar-stdio.schema.json`.

| Direction | Type | Purpose |
|---|---|---|
| Parent → child | `hello` | Negotiate protocol and identify the expected parent application/version |
| Child → parent | `hello` | Advertise implementation version and allowed v1 capability |
| Parent → child | `evaluate` | Submit one untrusted ActionProposal |
| Child → parent | `decision` | Return the Rust policy decision, correlated by requestId |
| Either direction | `error` | Bounded protocol/application error; no secrets or stack traces |
| Parent → child | `shutdown` | Request graceful process termination |
| Child → parent | `shutdown` | Acknowledge graceful termination |

## Resource and lifecycle limits

- Frame maximum: 12 MiB; nested action limits remain those in the ActionProposal schema (patch 1 MiB, command args bounded, read maxBytes 10 MiB).
- Request IDs: 1–128 ASCII characters from letters, digits, period, underscore, colon, and hyphen. IDs are correlation values, not secrets or authentication tokens.
- At most one outstanding request in v1. Parent applies a 5-second handshake timeout and a bounded per-request timeout; a timeout kills/reaps the child rather than assuming the operation succeeded.
- Parent owns child PID/handle, cancellation, restart budget, and disposal. Restart must create a new child and repeat handshake. Do not replay an in-flight request after crash unless a future idempotency contract explicitly permits it.
- Child exits nonzero on fatal protocol failure; parent treats any unexpected exit as unavailable and fails closed.
- stdout EOF, stderr growth, and child exit must all be handled without deadlock. Parent drains stderr with a strict bounded ring buffer and redacts before diagnostics.
- No secrets in command-line arguments or environment variables. Pass only required inherited pipe handles and minimal non-secret configuration.

## Trust and security properties

- Inherited pipes reduce endpoint discovery and socket-squatting risks but do not authenticate a human. A compromised parent controls the pipe; a compromised child controls its responses.
- The client name/version fields are self-asserted metadata, not peer authentication.
- Every proposal and every field remains untrusted. Rust validates the protocol and proposal schema before policy evaluation.
- The child never trusts client-supplied PID, UID, executable path, approval state, timestamps, or policy configuration as authority.
- A TypeScript UI click is not authenticated approval. A future authenticator assertion must be independently verified and consumed by Rust under the separate approval trust-boundary design.
- No production privileged write or command execution is reachable through this v1 protocol.

## Required implementation tests

- Handshake success, unsupported version, wrong server name, missing capability, and evaluate-before-handshake.
- Valid proposal/decision correlation; mismatched and duplicate IDs; unknown message types and extra fields.
- Invalid UTF-8, malformed JSON, blank lines, multiple JSON values on one line, CRLF, EOF mid-frame, and exact frame boundary.
- Over-limit frame rejected before JSON allocation; oversized nested fields and arrays rejected by schema.
- stdout remains parseable while stderr receives diagnostics; panic/error never leaks onto stdout.
- Parent cancellation, child crash, timeout, broken pipe, restart, shutdown acknowledgement, and child reaping.
- Fuzz framing and JSON parser boundaries; test slowloris/partial writes and bounded stderr draining.

## Implementation exit criteria

1. Confirm minimum supported OS/version and packaged binary delivery for all three platforms.
2. Implement a Rust binary target and bounded NDJSON reader/writer with no stdout logging.
3. Implement parent spawn/pipe lifecycle in TypeScript and make handshake mandatory.
4. Validate both envelope and nested proposal against the shared contracts; add TS/Rust/Python contract vectors.
5. Demonstrate cancellation, crash recovery, restart budget, and fail-closed behavior in integration tests.
6. Keep privileged operations disabled until authenticated approval, IPC threat review, controlled-write implementation, and end-to-end security review are complete.

This contract deliberately exposes proposal evaluation only. It is not a stable public API or a production authorization boundary.


## Error correlation and fatal-frame behavior — 2026-12-05

An error response always contains the `requestId` field, but the value may be either a valid request ID or `null`:
- Echo the valid, unique request ID when the frame was parsed and correlation is safe.
- Use `requestId: null` only for fatal protocol-level errors that cannot be safely correlated: invalid UTF-8, malformed JSON, oversized frame, missing/invalid request ID, or duplicate request ID.
- A null-ID error is terminal and uncorrelated. The parent must not match it to an outstanding request; it closes/reaps the child and fails the current operation. The child must not continue processing later frames on that stream.
- If a bounded error cannot be emitted safely (for example, stdout is broken), terminate the child and let the parent observe EOF/exit. Never invent a request ID or treat an uncorrelated error as a decision.

This closes the schema ambiguity where `MALFORMED_MESSAGE` was defined but the error response required a valid request ID even when the frame could not be parsed. The JSON Schema and Python tests now allow only a valid ID or explicit null, and cover both correlated and uncorrelated errors.


## Exact-head schema validation — 2026-12-05

Contract Validation [run #47492746655](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492746655) passed at head `4a016e8821f71f6dd1ca24283fcac754a65d1fb9`, including the new null/valid/invalid/missing error-correlation ID cases. This validates the schema and Python contract tests only; no Rust sidecar framing implementation or TypeScript child-process bridge exists yet.



## Current-head contract review — PR #92 sidecar stdio schema (2026-12-05)

Reviewed PR #92 at exact head 2fa3e0c08b025c6b2b91be39c0676d7ea126c8d4; review comment #6202229559. The schema defines strict v1 request/response shapes, nested ActionProposal, capability uniqueness, bounded messages and valid-or-null fatal error correlation. Contract Validation #47492746655 passed at schema/test head 4a016e8821f71f6dd1ca24283fcac754a65d1fb9; current head is docs-only.

Blocking parity gaps: the request-ID regex dollar end-anchor can accept a final line terminator in JSON Schema/Python semantics while Rust rejects it; JSON Schema cannot detect duplicate object keys, so raw-frame duplicate-key scanning must be an explicit protocol requirement; the decision message maxLength is not enforced by the unconstrained Rust String and its count semantics need definition. Live base is 867cad59ed6c0f2c85b315cf22b7bc72d8b10413; PR #92 is 11 ahead / 4 behind and diverged at a9328a73b01c12b8827af62850fb89ec60e65abe. Keep draft/open pending parity and independent review.
