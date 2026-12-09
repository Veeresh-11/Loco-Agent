# Protocol v2 production integration gap assessment

**Assessment date:** 2026-11-25  
**Scope:** Rust authority protocol v2, its TypeScript client, and the current VS Code extension task path.

## Executive finding

The v2 protocol implementation and client are useful, separately tested prototypes, but they are not yet the enforcement boundary for normal LOCO tasks. The extension activation path does not construct a `RustSidecarClient`, the agent task path does not register a workspace with Rust, and current file/shell/patch operations do not flow through the Rust authority.

Do not describe the sidecar as production-integrated and do not enable privileged operations on the strength of the current protocol tests.

## Source inspection

The following repository paths were inspected on 2026-11-25:

| Area | Observed implementation | Integration consequence |
|---|---|---|
| Extension activation | `src/extension.ts` constructs `LOCOAgent` and the sidebar provider; it does not construct or own a Rust sidecar client | No activation-scoped sidecar lifecycle or workspace registration exists |
| TypeScript client | `src/core/rustSidecarClient.ts` (protocol v2 client branch) requires an injected `resolveExecutable` function | No default packaged-binary resolver is supplied by the extension |
| Extension package | `package.json` has compile/test/package scripts and no Rust binary packaging or platform artifact declaration | The inspected package configuration does not establish a distributable native authority executable |
| Rust sidecar | `core/loco-core/src/bin/loco-authority.rs` and v2 handler implement stdio protocol, registration, capture acknowledgement, revoke and shutdown | Native protocol behavior exists, but this does not prove the packaged extension launches it |
| Agent task path | `src/core/locoAgent.ts` performs file reads through `vscode.workspace.fs`, runs bounded Git status commands with `execFile`, and contains a direct patch-write method | The current task path bypasses the Rust authority for these operations |
| Capture response | The v2 client returns only `{ captured: true, byteLength }`; file bytes and trusted snapshot metadata are not exposed to TypeScript | The current capture API cannot replace the agent's text/file-context reads without a separately designed Rust-owned consumption path |

## Required integration sequence

### 1. Native executable delivery and launch contract

- Define supported OS/architecture targets and reproducible Rust build jobs.
- Package the correct `loco-authority` executable with the extension for each supported target.
- Resolve only the extension-packaged executable; never resolve from workspace content, PATH, or user-controlled settings.
- Verify executable presence, architecture, integrity/provenance, permissions, and startup failure behavior.
- Add package-level tests proving the selected artifact is the packaged one and that missing/invalid artifacts fail closed.

**Exit condition:** a cleanly packaged extension can launch the matching native executable on every claimed platform, with artifact provenance and integrity checks.

### 2. Activation-scoped authority lifecycle

- Construct one sidecar client under extension activation and register disposal under `ExtensionContext.subscriptions`.
- Define bounded startup, restart, shutdown, and error reporting behavior.
- Register workspace roots only from an explicit VS Code workspace selection event/state; never infer a root from a proposal path.
- Keep opaque handles in the authority owner, revoke them when folders are removed or the extension deactivates, and handle multi-root workspaces explicitly.
- Do not log selected absolute paths, captured file contents, opaque handles, or raw child stderr.

**Exit condition:** tests cover activation, multiple folders, folder removal, sidecar crash/restart, shutdown, and retained-handle release.

### 3. Rust-owned read consumption before task-path migration

The current v2 capture response is an acknowledgement, not a content transport. Do not add a TypeScript fallback that reads the same path after a Rust capture acknowledgement: that would create a second, raceable acquisition path and would not bind the bytes consumed by the agent to the Rust snapshot.

Before replacing `RAGEngine` or `LOCOAgent.readFile` access, design a Rust-owned consumption boundary. Options must preserve the invariant that the bytes used by the task are the bytes acquired and validated by Rust. Any IPC content delivery must be bounded, framed, authenticated to the live sidecar session, and covered by snapshot identity/freshness tests. Alternatively, keep sensitive content processing inside Rust and return only a deliberately minimized result.

**Exit condition:** an end-to-end test proves that task context is derived from the exact Rust-acquired content and cannot be substituted by a post-capture TypeScript path read.

### 4. Remove or constrain legacy bypasses

- Inventory every direct filesystem read/write and process-launch path in the extension, including RAG indexing, file context, patch application, and command execution.
- Route each supported operation through an explicit Rust-authorized contract before claiming Rust is the enforcing authority.
- Until the corresponding Rust operation and approval gate exist, keep writes, patch application, and command execution disabled in the production task path; do not treat policy `allow` as permission to execute.
- Add regression tests that fail if TypeScript directly reaches a privileged API outside an explicitly documented, non-privileged adapter.

**Exit condition:** a source-level operation inventory and tests demonstrate there is no unreviewed TypeScript bypass for each operation claimed to be Rust-enforced.

### 5. Cross-layer conformance and release gate

- Share protocol fixtures between Rust and TypeScript for valid/invalid frames, DTOs, errors, limits, request IDs, and lifecycle transitions.
- Test the real extension activation-to-sidecar path on each supported OS, not only fake-child client tests and isolated Rust handler tests.
- Verify cancellation, timeouts, malformed UTF-8/JSON, oversized frames, duplicate IDs, sidecar crash, workspace revocation, and shutdown cleanup end to end.
- Require independent security review before enabling approval, writes, patch application, or command execution.

**Exit condition:** exact-head cross-platform CI and an independent review cover the integrated packaged workflow.

## Current status snapshot

- Rust v2 handler/session implementation: draft PR #135; recorded exact-head Rust and contract CI passed.
- TypeScript v2 client: draft PR #136; recorded exact-head TypeScript CI passed.
- Direct adversarial Rust handler tests: draft PR #137; recorded exact-head nine-platform Rust matrix and contract validation passed.
- TypeScript/Rust portable-path parity: draft PR #138; recorded exact-head TypeScript CI passed.
- Production extension integration, packaged native executable, Rust-owned task-content consumption, legacy bypass removal, authenticated approval, and independent review: **not complete**.

## Security invariants retained

- Fail closed when native authority is unavailable or the protocol is invalid.
- Rust owns native adapters and retained workspace-root handles.
- A workspace handle is process-local and opaque; it is not a durable authorization token.
- Capture acknowledgement and snapshot digest are not proof of human approval.
- Policy `allow` is not execution authority.
- Snapshot acquisition and the bytes consumed by a task must be the same trusted acquisition, not two independent path reads.
- No workspace writes, patch application, or command execution until their Rust enforcement and approval gates are complete.
- Same-user tampering of local SQLite state remains a documented limitation; independent security review is required.


## Exact-current-head contract/runtime review — PR #197 — 2026-12-09

Reviewed current branch/PR head f13df4a95dc9d89b51d507ca48f691969af6186a, the 14-file unique diff against its declared base, the security-decision schema/DTO, TypeScript consumer, stdio schema, exact-head workflow jobs, and PR review metadata.

### Contract and consumer findings

- The TypeScript decision-message limit now correctly counts Unicode scalar values and rejects lone UTF-16 surrogates. The implementation advances over a valid surrogate pair once and rejects unmatched high/low surrogates. Tests accept 2,000 supplementary-plane characters, reject 2,001, and reject an unpaired high surrogate. Rust uses str::chars().count(), which counts Unicode scalar values. This narrow cross-language message-length parity is sound.
- SecurityDecisionContract enforces required non-empty issuedAt/expiresAt strings, conditional approvalChallenge presence, identifier/reason-code bounds, digest shape and message scalar length. Its own comments correctly state that validate() does not parse RFC3339, establish trusted time, check expiry ordering, correlate the outstanding request, or authorize the result.
- This means DTO/schema parity is **structural only** for timestamps: security-decision.schema.json declares format=date-time, while Rust currently accepts any non-empty timestamp string. Python validation must use FormatChecker; no equivalent Rust timestamp-format parser exists here. Keep this as an explicit contract gap until the chosen runtime time model is implemented. Do not claim that required timestamp fields enforce freshness.
- The Rust SecurityDecisionContract is not wired into the live v2 handler. authority_v2.rs still serializes the existing five-field SecurityDecision, and src/core/rustSidecarClient.ts still exposes the matching five-field SidecarDecision. The live response has no decision-level issuedAt/expiresAt/approvalChallenge or requestId/proposalId contract envelope; requestId correlation currently occurs at the outer transport envelope. No authority-owned decision TTL or challenge is issued by the evaluate handler.
- contracts/sidecar-stdio.schema.json is explicitly protocolVersion 1.0 and contains only seven message variants: hello/evaluate/shutdown request and hello/decision/error/shutdown response. It does not describe the live v2.0 workspace register/capture/revoke messages or v2.1 challenge issue/consume messages. PR #196 adds separate v2.0/v2.1 schemas on a divergent branch; those schemas are not present in this PR #197 tree. Keep the legacy 1.0 schema distinct and integrate versioned v2 schemas from the raw-parser branch rather than treating this file as the current protocol contract.
- The v1 decision schema's conditional approval challenge and required expiry are structurally represented, but schema format validation is not trusted-time validation. DTO construction receives timestamp strings from its caller and does not create trusted metadata itself.

### Exact-head CI and review state

- Contract Validation #48124888639 passed on exact head f13df4a95dc9d89b51d507ca48f691969af6186a.
- TypeScript CI #48124888566 passed on Node 20 and Node 22.
- Authority Native Artifact Builds #48124888710 passed four native targets and final VSIX packaging.
- Rust Core Tests #48124888709 initially reported failure because the macOS 15 and macOS 26 matrix jobs were cancelled; the other seven platform jobs succeeded. A rerun of the failed/cancelled jobs was requested successfully and the workflow was in progress at the last check. Do not record the Rust matrix as green until both cancelled macOS jobs finish successfully.
- PR #197 has no formal review submissions or inline review threads. Independent security review is absent.

### Ancestry and integration boundary

- PR #197 is 53 commits ahead / 0 behind its declared base build/authority-native-artifact-matrix at ed974bbd73d3a3725883bda62fef6e06ee722db8; GitHub currently reports mergeable=false. Its own body preserves multiple parent histories, but that does not make it the combined approval lifecycle tree.
- Comparisons against PR #194, #190, #193 and #196 are all divergent. The contract stack does not contain the PR #190 post-lock SQLite clock semantics, PR #193 shared pre-acquisition snapshot freshness helper, PR #194 registration-generation lifecycle, or PR #196 raw-frame duplicate parser and v2.0/v2.1 schema set. These remain separate branches and require a resolved-tree integration review.
- PR #198 is a design-only downstream proposal. Its process-epoch wire binding, UTC/monotonic semantics, one-shot/replay ownership and shared decision/challenge deadline remain explicit policy/design blockers. No TTL or trusted-time model is selected here.

**Disposition:** scoped contract/consumer review complete. Unicode scalar message-length parity is correct; runtime freshness remains absent; timestamp format parity and v2 schema coverage remain incomplete; exact-head Rust matrix is not yet green because two macOS jobs were cancelled and rerun is in progress. Keep PR #197 draft/open and do not wire the v1 timestamp DTO into the live handler until the PR #198 design decisions and resolved-stack review are complete.


### Rust matrix rerun completion — 2026-12-09

The rerun of Rust Core Tests workflow #48124888709 completed successfully on exact code head f13df4a95dc9d89b51d507ca48f691969af6186a (run attempt 2). All nine platform jobs passed, including the previously cancelled macOS 15 and macOS 26 jobs. Together with exact-head Contract Validation #48124888639, TypeScript CI #48124888566 (Node 20/22), and Authority Native Artifact Builds #48124888710 (four native targets plus VSIX), the four required workflow categories are now green on the current code candidate. The later commit 47113041eb11d075e12cd2794cf5b0e0ef65a892 changes only this documentation record; it does not change the validated source tree.

This closes the CI-pending item only. It does not close the live v2 decision-freshness gap, schema coverage gap, timestamp-format DTO mismatch, divergent approval lifecycle stacks, independent security review, or PR mergeability=false.
