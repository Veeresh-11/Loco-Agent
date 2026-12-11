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


## Coding review correction — RAG pre-read size check is not a hard read bound (2026-12-05)

The previous inventory wording that files are “capped at 1 MB” was inaccurate. `RAGEngine.indexWorkspace` stats a candidate, skips it only when the observed size exceeds 1,000,000 bytes, and then calls a separate `readFile` operation. The read is not limited to 1 MB and is not bound to the object observed by the stat. A replacement or growth race can therefore cause the full, larger content to be allocated and indexed.

Required remediation remains:
- Perform bounded acquisition from one retained file handle, reading no more than the configured cap plus one byte.
- Bind metadata/identity checks to that same opened object and reject mutation/replacement.
- Add aggregate workspace byte, file-count, chunk-count and retained-text budgets with cancellation.
- Keep the direct TypeScript path out of the trusted authority boundary until parity and adversarial tests are complete.

This correction updates the security interpretation only. It does not change runtime behavior or claim that the Rust read path is already production-ready.


## Exact-head coding review — PR #98 documentation correction (2026-12-05)

Reviewed the complete PR #98 delta at head `fc35da3f3942f052795918b6f7ca9309374ec9f6`, against its declared base `4acbee29e26fc93896c9f74c6adffe89f4c555cc` (2 commits ahead, 0 behind; one changed file, 42 insertions).

### Source verification
- Re-fetched `src/core/ragEngine.ts` at the PR base. It performs `workspace.fs.stat(file)`, skips when the observed size exceeds `maxFileBytes = 1_000_000`, and then separately calls `workspace.fs.readFile(file)`. The read call has no byte limit and does not consume a retained handle bound to the stat result. The correction above accurately describes this as a pre-read filter, not a hard read cap.
- Re-fetched `src/core/locoAgent.ts` at the same base. `readFile` reads the complete URI content and maps failures to an empty string; `applyPatch` reads then writes through `workspace.fs`; `executeShell` maps only two exact Git command strings to fixed argument arrays and invokes `execFile` without a shell. The inventory's corresponding descriptions are consistent with this source.
- The 300-result enumeration cap, 30-second cache, absolute `fsPath` chunk IDs/metadata, and lack of aggregate byte/chunk/retained-text budgets are present in the inspected RAG implementation.
- The PR delta is documentation-only. No runtime source or test file is changed.

### Review disposition
- No additional actionable documentation defect was established in the 42-line correction. The key correction is valid and materially important: the existing 1 MB stat check is not a read bound and does not prevent a stat/read replacement or growth race.
- This is a scoped implementation-author-associated review, not independent security approval. It does not complete the transitive dependency audit or prove the Rust read path is production-ready.
- Exact-head PR workflow lookup returned no runs and the commit has no status checks. No compile, test, lint or CI pass is claimed. PR #98 remains draft/open pending the broader inventory, static regression gate and secure Rust read acquisition gates.

### Required follow-up
1. Implement retained-handle bounded reads with a cap-plus-one byte check and same-object metadata/identity validation.
2. Enforce aggregate file, byte, chunk and retained-text budgets with cancellation for RAG indexing.
3. Add a static regression gate covering direct and transitive filesystem/process APIs, then run exact-head CI.
4. Keep direct TypeScript reads and patch writes outside the trusted Rust-authority boundary until parity and adversarial tests are accepted.


## Supplemental exact-head operation review — 2026-12-11

**Reviewed source head:** `54344f0bb7b9a18c91b26d87c5835ff7b5502ef3` (PR #98, `docs/complete-typescript-operation-inventory`; declared base `4acbee29e26fc93896c9f74c6adffe89f4c555cc`). The review covered the existing inventory and the extension entry point, agent, RAG engine, provider manager/routing policy, local/cloud/Azure provider adapters, endpoint helpers, history/secrets, webview host, PowerShell runner, inline provider, sidecar client, package manifest and related support modules.

### Additional operation inventory and findings

| Location | Operation / reachability | Security significance | Required boundary |
|---|---|---|---|
| `src/providers/cloudProvider.ts` | Sends task prompt/context to `locoAgent.endpoint`; attaches the stored/environment OpenAI key as a Bearer token | Endpoint is configuration-controlled and is not validated here for an approved origin or HTTPS. A modified/mistyped endpoint can receive both prompt content and the credential. | Validate URL scheme and trusted origin before attaching credentials; separate custom-compatible endpoints from credential-bearing official endpoints; never forward the key to an untrusted host. |
| `src/providers/azureProvider.ts` | Sends prompt/context and Azure key to configured `azureEndpoint` | The endpoint is concatenated into the request URL without local validation or an enforced HTTPS/trust policy. | Validate canonical HTTPS endpoint and resource identity before sending the API key; redact endpoint/credential data from errors and logs. |
| `src/extension.ts:loco.setLocalEndpoint` and `src/providers/localProvider.ts` | Stores an explicit HTTP(S) endpoint; probes it and sends prompt content to it | The input accepts any HTTP(S) host, not only loopback. The setting called “local” can therefore route workspace-derived prompts to a remote endpoint. | Either enforce loopback for a local-only mode or explicitly label and confirm remote endpoint disclosure; reject credentials in URL and define redirect/origin policy. |
| `src/providers/providerManager.ts`, `src/core/routingPolicy.ts`, `src/providers/providerFallback.ts` | Routes local-first tasks and retries with a fallback provider | The fallback for local/Ollama/GPT4All is OpenAI. Thus selecting/defaulting to local does not guarantee local-only processing; provider failure can disclose the composed prompt to OpenAI. Complex/high-token tasks may be routed to cloud before fallback. | Add an explicit local-only/no-cloud-fallback policy and user-visible disclosure/consent before sending workspace context to a cloud provider. Record actual destination for each request. |
| `src/runners/powershellRunner.ts` | Defines arbitrary PowerShell script execution using `execFile('powershell.exe', ['-Command', script])`; modal confirmation precedes execution | Script is executable with the user's privileges. The 20,000-character limit and timeout are resource limits, not a command safety policy. The confirmation dialog text asks the user to review the script but does not display the script itself. No import/registration was found in the inspected active extension entry point; reachability is therefore unverified/unwired, not an active contributed command. | Keep unavailable from model/provider input. If retained, render the exact script and working directory for review, require explicit user action, and add tests for the invocation path. Prefer removal if not needed. |
| `src/core/rustSidecarClient.ts` | Defines a child-process spawn path through injected executable resolver | The class starts a child process without an artifact-verification gate in `start()`. The inspected active activation path does not import or instantiate it. | Do not wire into production activation until packaged-artifact provenance and exact executable digest verification are implemented and independently reviewed. |
| `src/inlineProvider.ts` | Sends the complete document text to `LOCOAgent.ask()` for inline completion | Full-document disclosure to whichever provider routing selects. The inspected `extension.ts` does not register this provider, so current activation reachability is not established. | If enabled, use explicit context scope/size controls and the same provider disclosure policy as chat. |
| `src/core/locoAgent.ts` / `src/extension.ts` | Writes user prompt and full model response to the VS Code OutputChannel | Workspace-derived or sensitive prompt/response content may be retained in output logs beyond chat-history retention. | Log bounded operational metadata by default; make content logging opt-in and redact secrets. |
| `src/utils/historyStore.ts` / `src/extension.ts:loco.exportHistory` | Persists chat entries and exports serialized history to user-selected URI | Existing entry-count and age limits do not impose a serialized-byte/per-entry limit; export can materialize the entire retained history before writing. | Add per-entry and total serialized-byte budgets; show export size and preserve user-selected destination semantics. |

### Active-path and dormant-helper distinctions

- The active extension entry point constructs `LOCOAgent` and registers `loco.runAgent`, the sidebar chat provider, settings, API-key, history and endpoint commands. The active task path calls RAG retrieval, optional absolute-path `readFile`, fixed Git status/root subprocess, provider routing, and history persistence.
- `LOCOAgent.applyPatch()` is a direct VS Code filesystem write method on the active agent class, but no call from the inspected extension command/webview path was established in this review. It remains a callable write surface and must not be described as removed or protected by Rust.
- `PowerShellRunner`, `RustSidecarClient`, `InlineCompletionProvider`, `HomePage`, and `WebviewHost` are present in source but are not imported/registered by the inspected `src/extension.ts`. Their presence alone does not prove production reachability. A repository-wide reference/build graph check is still required before classifying them as unreachable.
- The active sidebar webview enables scripts, but its message handler accepts only a string prompt; the extension host, not the webview, selects active-editor path/text. The HTML appends message content using `textContent`, not HTML injection. This is a limited source observation, not a complete webview/CSP audit.
- The active Git invocation is limited to two exact argument arrays and uses `execFile` without a shell, but process creation/cwd/environment remain TypeScript-controlled. Repository-controlled Git configuration and helper behavior require separate adversarial review.
- `package.json`'s default `lint` script targets a small subset of sidecar/workspace-read files; `lint:legacy` exists separately. No static regression gate for newly introduced filesystem/process/network APIs is established by this review.

### Review disposition and limits

- **New actionable findings:** configurable provider endpoints can receive prompts and credential headers; local-first routing can silently fall back to cloud; PowerShell confirmation does not show the script being approved; output-channel content logging and history export need byte/privacy controls.
- The existing RAG correction remains valid: the 1 MB stat check is only a pre-read filter, not a hard read bound. Direct file reads and patch writes remain TypeScript-owned.
- This review is a scoped source/inventory review, not a full transitive dependency audit, dynamic reachability proof, independent security approval, or proof of CI. PR #98 remains draft/open; formal reviews and inline review threads are zero. The PR has existing conversation comments, but no exact-head pull_request workflow run was returned for the reviewed head.
- No runtime code, provider routing, process execution, workspace write, verifier, signing, or authority capability was changed or enabled.

### Required follow-up

1. Enforce local-only routing as a real policy option; do not silently fall back to cloud when local-only is selected.
2. Validate OpenAI/Azure endpoint origins and HTTPS before attaching credentials; separate custom endpoints from credential-bearing endpoints.
3. Decide whether explicit remote local-model endpoints are supported; if so, present a clear disclosure and origin validation.
4. Fix or remove `PowerShellRunner`; the current confirmation does not display the script and the helper is not part of the inspected active extension registration.
5. Add privacy-safe output logging and history per-entry/aggregate byte limits, including export-size controls.
6. Prove active/dormant reachability across the full source graph and dependencies; include Python/native code if present in the complete repository and package graph.
7. Add static regression checks covering filesystem, process, network, secret and workspace APIs, then run exact-head CI.
8. Keep `applyPatch`, direct reads, RAG acquisition, Git process creation and provider disclosure outside the trusted Rust authority boundary until parity, authorization and adversarial tests are independently accepted.
