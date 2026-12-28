# Main branch baseline security review

**Review date:** 2026-12-11  
**Repository:** `Veeresh-11/Loco-Agent`  
**Branch:** `main`  
**Exact head:** `51b3ad3848eb89c40a4c41a94eb5cc7a0fdd69bd`  
**Parent:** `10170c07f54866c6e2763551bc68b975617591de`  
**Disposition:** scoped baseline source review completed; branch-wide ancestry/resolved-tree and independent review remain pending.

## Scope and evidence

The current `main` head is a single-parent documentation-only commit. Its only changed path is `docs/PROJECT_ROADMAP.md` (+20 lines). The review also inspected the active legacy TypeScript runtime at this exact tree: `package.json`, `src/extension.ts`, `src/core/locoAgent.ts`, `src/core/routingPolicy.ts`, `src/core/ragEngine.ts`, `src/providers/providerManager.ts`, `src/providers/providerFallback.ts`, `src/providers/cloudProvider.ts`, `src/providers/azureProvider.ts`, `src/providers/localProvider.ts`, `src/providers/localEndpoint.ts`, `src/utils/historyStore.ts`, `src/utils/secrets.ts`, and `src/ui/webview/index.ts`. Also inspected `src/runners/powershellRunner.ts`, `src/core/threeWayMerge.apply.ts`, and `tsconfig.json`.

The tree contains 105 blob entries / 126 total tree entries, including checked-in compiled `out/` JavaScript and source maps. The recursive tree contains no `.github/workflows/*` paths. Exact-head Actions lookup returned zero workflow runs and the combined commit status has zero contexts. The branch endpoint reports `protected=false`, with required status checks enforcement off. The tip commit is unsigned (`verification.reason=unsigned`). No PR is associated with the `main` branch itself.

## Findings

1. **Local-first is not local-only (high priority).** `ProviderManager.generate()` sets `preferLocal: true`, but `RoutingPolicy.selectProvider()` selects cloud for complex/high-token tasks. In addition, `ProviderManager` always configures OpenAI as fallback for local, Ollama and GPT4All routes. Thus a local preference does not prevent prompt/workspace context from being sent to a cloud provider after routing or local failure. No explicit per-request cloud disclosure/consent gate is present in the inspected active path.

2. **Cloud credentials are forwarded to configuration-controlled endpoints (high priority).** `CloudProvider.ask()` sends the OpenAI bearer key to `locoAgent.endpoint` without validating HTTPS, host/origin or an allowlist. `AzureProvider.ask()` similarly sends the Azure API key to the configured `azureEndpoint` without enforcing an HTTPS/origin policy. A misconfigured or malicious endpoint can receive both credentials and prompt data.

3. **Configured “local” endpoint is not constrained to loopback (high priority).** `loco.setLocalEndpoint` accepts any HTTP(S) URL; `LocalProvider` posts prompts to that URL. Automatic discovery uses localhost/127.0.0.1, but an explicitly configured endpoint can be remote. A local provider label therefore does not establish a local-only data boundary.

4. **Workspace retrieval can disclose sensitive project content (high priority).** `RAGEngine.indexWorkspace()` searches up to 300 files across broad source/config/document extensions, with a per-file 1 MB cap and exclusions limited to common generated/dependency directories. There is no explicit sensitive-file or secret-content denylist in this implementation. Retrieved chunks are inserted into the prompt and passed through the provider routing/fallback path. Per-file bounds do not provide an aggregate memory or disclosure bound.

5. **History and output retention are not byte-bounded (medium priority).** History is limited by entry count and age, not per-entry or aggregate serialized bytes. Export serializes the entire retained history. The active command also writes user prompts and full model responses to the OutputChannel. This creates avoidable local retention and potentially large export/log payloads.

6. **Workspace write helper exists outside the active command flow (latent capability).** `LOCOAgent.applyPatch()` writes to a caller-supplied filesystem path with `workspace.fs.writeFile`, without a workspace-root containment check or separate approval gate. Repository-wide code search found no internal call site beyond the method definition; this review therefore records a latent public method boundary, not proof of an exposed active command.

7. **Arbitrary PowerShell helper is dormant in the inspected tree (latent capability).** `PowerShellRunner.run()` executes caller-supplied PowerShell after a modal confirmation, but the confirmation does not display the script. Repository-wide code search found only the class definition and documentation references, with no active import/registration in `src/extension.ts`. Treat as dormant, not as an active execution path; remove or harden before wiring it into commands.

## Positive controls observed

- Cloud API keys are stored through VS Code `SecretStorage` (with environment-variable fallback for provider use).
- The active shell helper uses `execFile` with a fixed allowlist of two read-only Git commands, a timeout, hidden Windows console and bounded output buffer.
- Webview replies are inserted with `textContent`, not HTML parsing; the webview resource root is restricted to the extension URI.
- History has count/age pruning, and the local RAG index has per-file size and file-count limits. These controls are useful but do not address the findings above.

## Required follow-up

- Implement explicit local-only routing mode that disables cloud selection and cloud fallback; disclose cloud transfer before any cloud route.
- Enforce HTTPS and approved endpoint/origin policy before sending credentials; validate Azure endpoint separately.
- Restrict local endpoints to loopback by default, with an explicit, clearly disclosed remote-endpoint opt-in if remote endpoints are intended.
- Add sensitive-path exclusions, secret scanning/redaction, aggregate indexing byte/token caps and user-visible included-file controls.
- Add per-entry/aggregate history byte limits, export bounds and privacy-safe logging controls.
- Keep `applyPatch` unexposed until workspace containment, authorization, preview and safe-write semantics are implemented; remove or harden the PowerShell helper before activation.
- Add CI workflows and require checks/reviews on `main`; independently review the legacy TypeScript trust boundaries.

## Review limitations

This is a static source review of the exact current `main` tree and its tip commit, not a full audit of every historical commit or a Git-enabled unique-commit/ordered-parent/resolved-tree analysis across the 203 branch graph. No tests were executed in this environment. Exact-head CI is unverified because no workflow runs/status contexts were returned and no workflow files exist in the inspected tree. No independent security approval is recorded. Do not mark `main` fully reviewed or merge any security-sensitive work on the strength of this scoped review alone.
