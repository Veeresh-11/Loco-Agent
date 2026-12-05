# TypeScript Privileged-Operation Inventory and Migration Contract

**Status:** Design inventory; no runtime behavior changed  
**Baseline:** `feat/typescript-rust-sidecar-client` at `d30c70c5f485b2905aed78dd16bb593af3089d8b`  
**Purpose:** Identify current TypeScript paths that access workspace data or mutate files, and define the conditions for moving those operations behind the Rust authority boundary.

## Boundary statement

The Rust sidecar currently evaluates a bounded `ActionProposal` and returns a policy decision. Its `allow` result is not an execution capability. The current TypeScript extension remains the active implementation and still performs some workspace operations itself. Therefore the sidecar is not yet the enforcement point for the live task path, and the project must not describe the migration as complete or secure-by-default.

This document is an inventory and migration contract, not a claim that the existing paths have been removed or secured.

## Current TypeScript operation inventory

| Location | Current operation | Current mechanism | Security significance | Migration target |
|---|---|---|---|---|
| `src/core/locoAgent.ts:readFile` | Read caller-selected file | `vscode.workspace.fs.readFile(Uri.file(filePath))` | Accepts a filesystem path; this method itself does not establish workspace containment, symlink policy, file-size bound, or descriptor identity | Rust-owned bounded workspace-read proposal and operation |
| `src/core/locoAgent.ts:runTask` / `src/core/ragEngine.ts:indexWorkspace` | Gather retrieval context | `workspace.findFiles(..., 300)`, then `workspace.fs.stat/readFile` for each file | TypeScript enumerates up to 300 matching files; each file is capped at 1 MB, but there is no aggregate-byte or total-chunk cap. Absolute filesystem paths are stored in chunk IDs and metadata. The 30-second cache is process-local and does not establish target identity. | Inventory RAG file acquisition and move trusted workspace traversal into Rust or a separately constrained read-only adapter with aggregate budgets and relative-path identifiers |
| `src/core/locoAgent.ts:executeShell` | Read Git repository status/root | `execFile('git', args, { cwd, ... })` with two exact allowlisted argument arrays | No shell interpolation, but TypeScript owns process creation and chooses workspace cwd; command output is untrusted input | Rust-owned fixed Git metadata capability, or remove the process dependency and use a non-process metadata source |
| `src/core/locoAgent.ts:applyPatch` | Write merged patch to a file | `vscode.workspace.fs.writeFile(Uri.file(filePath), ...)` | Direct write bypasses Rust; no Rust revalidation, atomic-write guarantee, or authorization binding | Rust-owned patch validation and controlled-write operation, bound to target identity and content digest |
| `src/ui/webview/index.ts` | Provide editor text to task | VS Code document APIs | Text is user/workspace data sent to the provider; not itself a privileged filesystem operation | Explicit context disclosure policy, size bounds, and user-visible scope; no authority implied |
| `src/utils/historyStore.ts` | Persist chat history | VS Code `globalState` | Extension-local state, not workspace file mutation; sensitive-data retention concern | Keep separate from workspace authority; define retention/redaction and storage policy |

This inventory is based on the current implementation inspected at the baseline commit. It is not exhaustive for transitive filesystem access: `RAGEngine`, provider adapters, and any future helper must be reviewed before the Rust boundary can be called complete.

## RAG-specific findings\n\nThe current `RAGEngine` excludes `node_modules`, `.git`, `out`, `dist`, and `coverage` by glob, and considers a fixed list of source/text extensions. The 300-result enumeration limit and 1 MB per-file limit are useful local bounds, but the combined read volume can still approach hundreds of megabytes; chunk count and aggregate retained text are not bounded. The code reads after a separate stat call, so the stat result is not a stable opened-handle identity. The chunk cache stores absolute `file.fsPath` values. These are implementation observations, not a claim that the glob or VS Code filesystem abstraction is itself a security boundary.\n\n## Required action classes

The first integration contract should distinguish these operations rather than treating all requests as a generic "tool":

1. **WorkspaceRead** — bounded read of one workspace-relative target. Inputs include canonical workspace identity, relative path, maximum bytes, and expected target identity/version where available. Rust resolves and opens the target under the workspace policy and returns bounded bytes or a structured denial.
2. **WorkspaceSnapshot** — bounded retrieval/index acquisition. Must specify traversal depth, entry count, aggregate bytes, ignored paths, symlink policy, mount/volume policy, and cancellation. No unrestricted recursive walk.
3. **GitMetadataRead** — fixed metadata query only. No arbitrary executable, arguments, environment, config injection, hooks, or caller-provided cwd. If a safe fixed implementation cannot be established, remove this capability rather than broadening it.
4. **PatchProposal** — untrusted patch bytes plus a target-relative path and expected base digest/version. Proposal evaluation does not write.
5. **ControlledWrite** — distinct privileged operation, available only after a future authenticated approval design and final target/content revalidation. The write must be atomic or explicitly report platform limitations; backup/recovery and audit semantics must be specified.

Unknown action classes and unknown fields must fail closed. A policy decision for one action class must not be reused as authority for another.

## Mandatory request/response properties

- Versioned schema with strict unknown-field rejection.
- Bounded UTF-8 framing and payload sizes at every layer.
- Workspace identity is established by the trusted host, not supplied as an arbitrary path by a provider.
- Relative paths are normalized and validated by Rust at point of use; lexical prefix checks are insufficient.
- Rust derives the target identity from opened handles and revalidates immediately before any write.
- Request IDs correlate transport only; they are not authorization tokens.
- Cancellation, timeout, process crash, protocol mismatch, and missing sidecar all fail closed for any future privileged operation.
- No automatic replay after timeout or crash.
- No silent fallback from an explicitly enabled Rust-authority path to direct TypeScript filesystem or process APIs.
- Provider/model output remains untrusted proposal content.
- Logs contain bounded metadata and reason codes, not file contents, secrets, or raw patch payloads by default.

## Migration sequence and exit gates

### Gate A — complete the inventory
- Trace all direct and transitive filesystem and process APIs across TypeScript and Python.
- Include RAG indexing, workspace search, patch helpers, extension commands, and dependencies.
- Add static checks or tests that detect newly introduced direct privileged paths.

### Gate B — define and validate contracts
- Add typed action schemas and shared cross-language test vectors.
- Validate size limits, path forms, unknown fields, cancellation, and error mapping.
- Keep `proposal_evaluation` explicitly separate from execution capabilities.

### Gate C — implement Rust-owned read capabilities
- Start with a narrowly bounded read-only workspace API.
- Add platform adversarial tests for symlinks, mount boundaries, races, oversized files, and outside-workspace paths.
- Integrate only behind an explicit experimental setting; do not change the default path.

### Gate D — controlled writes
- Do not implement or enable production writes until the authenticator and human-approval trust boundary has been selected and independently reviewed.
- Bind approval to the exact canonical action and content digest.
- Revalidate target identity/content and policy immediately before the write.
- Add atomicity, backup, recovery, audit, and failure-injection tests.

### Gate E — retire bypasses
- Demonstrate that every active read/write/process route is either removed or constrained by the approved boundary.
- Run static and integration bypass tests.
- Prove parity and rollback before retiring legacy code.

## Explicit non-goals

This checkpoint does not:
- wire the current sidecar client into `LOCOAgent`;
- grant `allow` the meaning of authorization to read, write, or execute;
- implement Rust workspace reads, Git process execution, or controlled writes;
- claim that VS Code filesystem APIs are inherently unsafe;
- select a cross-platform user authenticator;
- change the active extension behavior or default settings.

## Current residual risks

- `readFile`, RAG acquisition, and `applyPatch` are still TypeScript-owned.
- `executeShell` is an allowlisted, shell-free Git subprocess, but remains outside Rust enforcement.
- The current sidecar only evaluates proposals and is not integrated into the task path.
- No packaged per-platform Rust executable or trusted executable resolver exists.
- Approval evidence remains a prototype and does not prove user presence.
- The legacy implementation remains active until parity, adversarial tests, and rollback are demonstrated.


## Workspace read request contract checkpoint — 2026-11-24

The first narrow request DTO is now defined in:
- `contracts/workspace-read-request-v1.schema.json`
- `core/loco-core/src/workspace_read_contract.rs`
- `src/core/workspaceReadContract.ts`

Version 1.0 contains only an opaque host-issued `workspaceId`, portable workspace-relative `relativePath`, and `maxBytes` (1 byte through 10 MiB). The request rejects unknown fields, unsupported versions, malformed workspace IDs, ambiguous/escaping path forms, and paths over 4,096 UTF-8 bytes. TypeScript and Rust validators share the same limits and portable path rules.

**This is a shape/lexical contract only.** A workspace ID must later be resolved through a host-owned registry; a syntactically valid relative path is not proof of containment. The contract does not open or read files, and the Rust sidecar does not advertise this capability. The existing `workspace_fs.rs` helper remains explicitly a TOCTOU-vulnerable prototype and is not used as a production implementation.

The next gate is cross-language conformance testing against shared JSON fixtures, then a platform-specific handle-relative acquisition design. No live task path or default behavior changes in this checkpoint.


## Follow-up source audit — 2026-11-24

The following additional paths were inspected after the original inventory. They clarify data flow and user-selected writes; they do not make the original inventory a complete transitive dependency audit.

| Location | Operation | Classification | Boundary / follow-up |
|---|---|---|---|
| `src/extension.ts:activate / loco.runAgent` | Reads active editor document/selection through VS Code document APIs and passes its filesystem path plus selected/full document text into `runTask` | Workspace data disclosure and path handoff | The path is subsequently read again by `LOCOAgent.readFile`; editor text is also supplied as task data. Define explicit context-disclosure and size policy. Do not treat editor URI as a Rust workspace capability. |
| `src/ui/webview/index.ts:resolveWebviewView` | Reads active editor selection/full document and passes path/text to `runTask` on chat submission | Workspace data disclosure and path handoff | Webview message supplies prompt only; extension host chooses editor context. Bound the text and make disclosure scope visible. |
| `src/extension.ts:loco.exportHistory` | Serializes history and writes to a URI selected through VS Code save dialog using `workspace.fs.writeFile` | Explicit user-directed export, not an agent patch write | Keep separate from the privileged workspace write API. Validate export size and report errors; do not silently route this user-selected destination through an agent-controlled target. |
| `src/utils/historyStore.ts` | Persists chat content in VS Code `globalState` | Extension-state persistence, not workspace filesystem access | Separate privacy/retention concern. The current entry-count cap is configurable; define a serialized-byte cap and redaction/retention policy. |
| `src/utils/secrets.ts` | Stores provider API keys through VS Code `context.secrets` | Secret-storage API, not workspace filesystem access | Retain VS Code secret storage; never copy keys into task context, logs, or the approval database. |
| `src/providers/providerManager.ts` and provider adapters | Sends composed prompt/context to selected local/cloud provider and may fall back to another provider | Network/process boundary and data disclosure | Provider routing/fallback is not a filesystem authority. Explicitly disclose which context can be sent to each provider; provider output remains untrusted. |

### Confirmed TypeScript operation details

- `LOCOAgent.runTask` performs retrieval, optional `readFile(filePath)`, and fixed Git metadata query before invoking the provider. The caller-supplied filePath is currently an absolute editor path, not the v1 opaque workspace ID/relative path.
- `LOCOAgent.readFile` has no method-level byte cap, workspace containment check, symlink/reparse policy, or stable opened-handle identity. It converts all errors to an empty string, which hides denial/error distinctions.
- `RAGEngine.indexWorkspace` enumerates at most 300 files, stats each candidate, skips files above 1,000,000 bytes, then performs a separate read. There is no aggregate byte, chunk-count, or retained-text budget. Chunk IDs and metadata contain absolute `file.fsPath`. A 30-second in-memory cache does not bind content to a stable file identity.
- `LOCOAgent.executeShell` permits only two exact Git argument arrays and calls `execFile` (not a shell) with a five-second timeout and 1 MiB output buffer. TypeScript still selects cwd and launches the process; repository config, hooks, environment, and Git's own behavior require separate review before moving this to Rust.
- `LOCOAgent.applyPatch` reads a caller-supplied absolute path, computes a three-way merge, and writes directly through VS Code filesystem APIs. This remains a direct agent-controlled write bypass; it must stay unavailable in any future Rust-authority mode until the authenticated approval/write gate is complete.
- `loco.exportHistory` is distinct: its destination is selected by the user through a save dialog. It is a deliberate export operation, not an AI-selected patch target, but still writes a file and needs bounded serialization/error handling.

### Audit limitations

This source audit covers the inspected TypeScript extension entry point, agent, RAG engine, webview host, provider manager, history store, and secret helper. It does not establish a complete dependency-level audit of every provider implementation, VS Code internals, native modules, or any future Python service. Any new direct filesystem/process API must be reviewed and added to this inventory. No static regression gate has been added yet.

The live implementation is unchanged. In particular, this document does not claim that the Rust sidecar controls editor-context reads, RAG indexing, Git process creation, patch writes, or history export.


## Static regression gate — 2026-11-24

The Node-based AST guard at \`scripts/check-privileged-operations.js\` scans every non-declaration TypeScript source file under \`src/\` for direct imports of Node filesystem/process modules, direct calls to common filesystem APIs, VS Code workspace filesystem calls, and child-process launch calls. The TypeScript CI workflow runs it on Node 20 and Node 22.

The current explicitly reviewed exception is \`src/extension.ts\` calling \`vscode.workspace.fs.writeFile\` after the user selects a destination in the history-export save dialog. This is a user-directed export, not an agent-selected patch target. Keep this exception narrow; any other direct filesystem or process operation fails CI until reviewed and documented.

This first guard is intentionally a direct-source regression check, not a complete taint analysis or dependency audit. Aliased/dynamically loaded APIs, reflective calls, APIs in dependencies, VS Code internals, and non-TypeScript code remain outside its proof. A passing check must not be interpreted as proof that the live task path is enforced by Rust.


## Coding review correction — AST regression gate scope (2026-12-05)

The first static gate is an initial source-level regression detector, not a complete privilege-boundary proof. Its current implementation walks .ts files below src/ only; recognizes a limited set of import declarations, namespace/named imports and direct property/call patterns; uses a hard-coded one-call exception for user-selected history export; and checks only that the inventory file exists. It does not parse inventory entries or prove that each allowed call has a corresponding structured record.

It does not currently prove coverage for .tsx, .mts, .cts, CommonJS require, dynamic import, createRequire, reflective access, arbitrary alias/indirection, dynamically constructed API names, dependency code, VS Code internals, or non-TypeScript sources. It may report imports even when the imported binding is unused. Do not describe this first iteration as exhaustive or as a sandbox.

The duplicate invocation of the security check in TypeScript CI was removed in commit 131c130bb3214e52cec478b6b99e305cd0941f6c. The workflow now invokes the check once after compile, tests and lint. The earlier run #45334666975 failed at lint before reaching this guard, so this change does not imply a successful gate run.

Required follow-up before relying on this gate:
1. Add fixtures proving detection of supported direct-call forms and negative fixtures for benign text/comments.
2. Add explicit reviewed baseline records for current legacy operations, with path, operation, symbol/context and rationale; fail on newly added call sites not represented in the baseline.
3. Extend AST coverage for additional source extensions and loading/alias forms, or clearly constrain the CI claim to the syntax actually recognized.
4. Make the gate's Node filesystem imports explicit as scanner implementation code, not scanned extension runtime privilege.
5. Keep full-source lint and independent security review as separate requirements.

This change removes duplicated CI work and corrects scope documentation only. It does not remove existing TypeScript reads, writes or process operations, and it does not make those operations safe or Rust-authorized.


## Exact-count TypeScript baseline — 2026-12-05

The regression gate now reads `scripts/privileged-operations-baseline.json`. Each reviewed entry records source path, detection kind (`import` or `call`), exact API/module expression, expected occurrence count and a human-readable rationale. The scanner compares observed AST findings against this baseline and fails on new groups, changed counts, and stale entries. This is a machine-checkable record of the current known direct-operation set; it does not mean those legacy operations are safe or approved for new use.

The baseline explicitly retains the legacy `LOCOAgent` workspace reads and direct patch write, RAG stat/read pair, Git child-process import, Rust sidecar spawn, and user-selected history export. Their rationales preserve the outstanding security boundary and migration requirements. New call sites that increase a recorded count fail until the source change and baseline are reviewed together.

The scanner now walks `.ts`, `.tsx`, `.mts` and `.cts` files. Remaining limitations include CommonJS `require`, dynamic import/createRequire, reflective/dynamically constructed access, multi-hop aliasing and arbitrary indirection, dependency code, VS Code internals and non-TypeScript sources. The baseline currently has no dedicated scanner fixture suite and exact-head CI has not been observed; do not mark the gate accepted until positive/negative fixtures and Node 20/22 CI pass. This remains a regression detector, not a sandbox or complete taint analysis.


## Scanner fixture coverage — 2026-12-05

Added Jest fixtures in `scripts/__tests__/check-privileged-operations.test.js`. The scanner accepts an exact reviewed import/call baseline and rejects a new API group, an increased occurrence count, a stale baseline entry and malformed baseline entries. A negative fixture confirms API-like text in comments and string literals is not counted. The scanner accepts isolated scan-root and baseline paths through test-only environment overrides; normal CI continues to default to the repository root and checked-in baseline.

These fixtures cover the baseline comparison contract and a small set of supported AST forms. They do not close the documented CommonJS/dynamic import, reflective, multi-hop alias, arbitrary indirection, dependency, VS Code internals or non-TypeScript gaps. The fixture suite and scanner still require exact-head execution on Node 20 and 22 before acceptance.
