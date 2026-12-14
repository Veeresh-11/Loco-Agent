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


### Workspace read request schema parity review — 2026-12-05

Review found that the JSON Schema described `relativePath` as portable but did not apply the portable lexical grammar. It therefore accepted absolute, drive-qualified, backslash, traversal, empty-component, trailing-dot/space, reserved Windows device-name, and control-character paths that Rust/TypeScript reject. The schema now carries the same lexical rejection pattern and Python tests exercise those cases.

The Rust helper uses Unicode `char::is_control()`, while the TypeScript validator previously rejected only C0 control bytes. TypeScript now also rejects DEL/C1 controls (`U+007F–U+009F`), with regression cases for DEL and U+0085.

The path byte limit also has a representation caveat: JSON Schema `maxLength` counts Unicode code points, while Rust and TypeScript enforce 4,096 UTF-8 bytes. The schema now documents this explicitly and exposes `x-maxUtf8Bytes: 4096`; runtime validators remain authoritative for the byte limit. The Python schema test documents the distinction rather than claiming standard JSON Schema can enforce UTF-8 byte length.


### Rust portable-path control regression parity — 2026-12-05

The DEL/C1 negative cases are now also explicit in the Rust `portable_path.rs` regression list (`U+007F` and `U+0085`), matching the TypeScript and JSON Schema/Python cases. Rust already rejects these through `char::is_control()`; this adds direct test evidence rather than relying only on the implementation predicate. Exact-head Rust Core Tests and Contract Validation are required for the new regression commit.


### Exact-head conformance validation — 2026-12-05

The DEL/C1 Rust regression addition at code head `8b34cefd6d17a8f50ea85823d45bd76d12ecdd7d` (PR head `6e0212328c9ff4635fff51766f1a5213ecd2981c), followed by a documentation-only successor, passed all exact-head checks:
- Contract Validation [#47492234431](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234431): passed.
- Rust Core Tests [#47492234436](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234436): passed Ubuntu, Windows and macOS.
- TypeScript CI [#47492234473](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492234473): passed Node 20 and Node 22.

The schema/runtime path parity and DEL/C1 test cases are green at this code head. This remains shape/lexical validation only; no workspace acquisition, containment proof, read capability, or authorization is implemented.


## Exact-current-head review — PR #96 workspace read request contract — 2026-12-14

Reviewed PR #96 at exact head `22f1afa86f76e5eb57e2c3591b7b1c8244943c01`, branch `contract/workspace-read-request-v1`, against declared parent `docs/typescript-privileged-operation-inventory` at `c953b8ccc4cb729a70c2281b5de6324f7c8946dd`.

### Source review

- Reviewed all 10 changed paths: shared JSON fixture/schema, Python schema tests, Rust DTO and portable-path validator, TypeScript validator/tests, Cargo module export, package lint scope and this security inventory.
- Rust and TypeScript both reject unknown/missing fields, unsupported contract version, invalid opaque workspace IDs, unsafe/ambiguous portable paths, and maxBytes outside 1 byte–10 MiB. Rust counts relative-path UTF-8 bytes using `String::len()`; TypeScript uses `Buffer.byteLength`; both enforce 4,096 bytes.
- Portable path rules align across Rust/TypeScript/schema for absolute/drive paths, backslashes, empty components, dot/traversal components, reserved Windows device names (including superscript ¹²³ forms), trailing dot/space and C0/DEL/C1 controls. Rust uses `char::is_control()`; TypeScript and schema include U+007F–U+009F explicitly.
- JSON Schema `maxLength` counts Unicode code points, not UTF-8 bytes. The schema documents `x-maxUtf8Bytes: 4096`; Python tests demonstrate the distinction. Runtime Rust/TypeScript byte checks remain authoritative for this limit.
- No blocking defect found in the scoped request-shape/lexical validator. No filesystem access, workspace registry lookup, containment proof, handle acquisition, authorization or read capability is implemented. The DTO is explicitly shape-only; syntactic validity must not be treated as permission to read.
- Rust `deny_unknown_fields` and the TypeScript exact-key check reject extra properties. Byte limit is inclusive at 1 and 10 MiB and rejects 0/over-limit/non-integer values in TypeScript.

### Exact-head CI and ancestry

- Exact-head TypeScript CI [#47492448277](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492448277) passed Node 20 and Node 22: clean install, compile, Jest and lint.
- Exact-head Contract Validation [#47492448265](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492448265) passed schema validation, TypeScript digest vectors and Rust core tests.
- Exact-head Rust Core Tests [#47492448269](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47492448269) passed Linux, Windows and macOS jobs, including platform-specific mount fixtures where applicable.
- GitHub compare against declared parent is clean **29 ahead / 0 behind**, merge base equals the parent head `c953b8ccc4cb729a70c2281b5de6324f7c8946dd`. No inline review threads exist. One author-associated COMMENTED review exists; no independent review is recorded.
- PR #96 remains open. It is a contract-only step, not permission to implement or expose workspace reads. Independent contract/security review and later host-owned registry + secure acquisition design remain gates before any read capability.

**Disposition:** scoped shape/lexical contract review complete at exact head; exact-head CI passed. Keep capability unadvertised/unimplemented until workspace ID binding, containment and handle-relative bounded acquisition are separately designed and reviewed.
