# LOCO Agent — Development Status, Architecture, and Roadmap

**Status snapshot:** 2026-11-23  
**Repository:** https://github.com/Veeresh-11/Loco-Agent  
**Pull requests:** https://github.com/Veeresh-11/Loco-Agent/pulls  
**Actions:** https://github.com/Veeresh-11/Loco-Agent/actions  
**Latest fully validated stack PR at snapshot:** #59 (CI passed; draft). PR #60 contract validation passed; Ubuntu/Windows Rust jobs passed and macOS was queued at the last check.  
**Current follow-up branch:** `security/native-filesystem-api-review` (stacked on #60)

This document consolidates the project history, current implementation state, security boundaries, validation evidence, and remaining work. It is a status record, not a production-readiness or security-certification claim. Re-check GitHub before relying on any status after the date above.

---



## 1. Product goal and authority model

LOCO Agent is a local-first AI coding assistant for VS Code. The planned migration is incremental and polyglot:

- **TypeScript:** VS Code extension, chat/webview, editor integration, proposal presentation, and user approvals.
- **Python:** model/provider clients, routing, orchestration, retrieval, evaluation, and proposal generation.
- **Rust:** security authority for policy, workspace/filesystem boundaries, approval verification, patch validation/application, execution controls, and audit.
- **SQLite:** local persistence for metadata and approval/audit state where appropriate.

The governing invariant is:

> **Python proposes. Rust authorizes. TypeScript presents. The user approves. Rust enforces.**

Neither Python nor TypeScript may independently perform privileged filesystem or process operations. AI-generated content is untrusted input. Unknown actions and unsupported contract versions must fail closed.

Migration policy:
- Preserve the working TypeScript extension while replacements are developed.
- Keep new functionality behind explicit, testable boundaries.
- Do not remove legacy code until feature parity, security review, and rollback requirements are met.
- Do not merge the dependent PR stack into `main` until the planned implementation, review, and validation gates are complete.



## 2. Current repository and PR state

At the snapshot date, the repository has 62 pull requests:

| PR range | State | Summary |
|---|---|---|
| #1–#5 | Closed, not merged | Early baseline, CI, patch review, streaming, retrieval evaluation work |
| #6–#8 | Open, not draft | Consolidation, retrieval metric correction, workspace path-boundary tests |
| #9–#62 | Open drafts | Architecture/contracts and the incremental Rust security/snapshot work |

There are **57 open PRs (#6–#62)**. The stack is dependent: later PRs use earlier branches as their base. These are not 50 independent changes. No PR in this stack has been merged to `main`.

The current `main` branch remains the original TypeScript VS Code extension baseline. It does not yet contain the polyglot security stack described below. The top of the current development stack is #62, based on #61.

### PR history and delivered scope

#### Initial extension and feature baseline

- **#1 — Documentation accuracy:** corrected README/docs to describe the actual extension behavior and limitations rather than claiming unimplemented semantic/vector RAG, autonomous multi-agent behavior, measured optimization, or production readiness. Documented existing retrieval, routing, provider, patch, and concurrency behavior accurately.
- **#2 — TypeScript CI baseline:** Node 20/22 checks, locked dependency installation, TypeScript compilation, Jest, and ESLint.
- **#3 — Review-first patch flow:** patch preview and explicit modal approval; rejects conflicts, binary/invalid UTF-8/oversized/out-of-workspace/symlink-escape targets; rechecks target bytes; protected backup and same-directory atomic replacement; restore preview/approval. Scope remains one existing text file up to 2 MiB, complete replacement rather than a general multi-file unified-diff engine.
- **#4 — Provider streaming:** incremental OpenAI-compatible SSE and Ollama NDJSON handling, OpenAI/Azure/local providers, bounded HTTP errors, malformed-frame handling, and fallback only before content has been emitted.
- **#5 — Retrieval evaluation baseline:** deterministic Recall@K, Precision@K, and MRR evaluation over a small seeded query set; not an embeddings/vector database implementation.
- **#6 — Feature-stack consolidation:** brings the early feature work together in the active development line.
- **#7 — Retrieval deduplication metrics:** fixes duplicate accounting by normalizing paths and slash/case differences.
- **#8 — Workspace path-boundary tests:** rejects blank roots/candidates and tests lexical workspace path boundaries; lexical checks alone do not prevent filesystem races.

#### Architecture and contracts

- **#9 — Polyglot architecture and threat model:** records component ownership, security assumptions, and migration direction.
- **#10 — Action Protocol v1:** shared JSON schemas and examples for action proposals, security decisions, and audit events.
- **#17 — Canonical action digest v1:** defines a cross-language binary encoding for action digest calculation.
- **#18 — Cross-language contract validation:** aligns DTO camelCase fields, validates schemas/examples, and covers digest parser edge cases.
- **#19 — Security-decision DTO:** adds a typed Rust wire representation.
- **#20 — Audit-event schema validation:** validates event structure and bounded metadata rules.

#### Rust security-core prototypes

- **#11 — Policy prototype:** initial Rust action evaluation.
- **#12 — Workspace path validation:** canonical-path and prospective-target checks with symlink-aware prefix resolution; still subject to TOCTOU limitations.
- **#13 — Bounded read prototype:** regular-file and size checks with a 10 MiB ceiling; path/open races remain.
- **#14 — Rust CI matrix:** Ubuntu, macOS, and Windows test jobs.
- **#15 — Approval digest binding:** binds a supplied challenge digest to an action; at this stage timestamps are caller supplied and not authenticated.
- **#16 — SQLite approval challenge store:** atomic single-use challenge consumption prototype; trusted time and authenticated approval records are not yet established.
- **#21 — Typed audit DTO:** typed audit metadata; not a secret-redaction engine or durable tamper-evident ledger.
- **#22 — Bounded patch proposal validation:** 1 MiB limit, SHA-256 target binding, and narrow unified-diff envelope validation.
- **#23 — Strict patch envelope validation:** one file/one hunk and hunk-count validation; not a general patch-application engine.
- **#24 — Controlled-write design:** threat model and design groundwork, not an implemented secure writer.

#### Snapshot contracts and adapters

- **#25 — Workspace snapshot contract:** metadata contract for a captured workspace file.
- **#26 — Adapter research/design:** platform acquisition research and design.
- **#27 — Snapshot payload validation:** checks byte length, digest, and identity fields.
- **#28 — Snapshot contract constructor:** builds validated snapshot metadata from already-captured bytes.
- **#29 — Adapter interface:** introduces `CapturedWorkspaceSnapshot` and `WorkspaceSnapshotAdapter`.
- **#30 — Validated capture request:** validates relative path and byte limit before adapter calls.
- **#31 — Portable path hardening:** strengthens lexical path rules.
- **#32 — Validated request at adapter boundary:** makes adapters consume validated capture requests.
- **#33 — Linux openat2 design:** defines descriptor-anchored Linux acquisition.
- **#34 — Linux snapshot adapter:** adds the Linux openat2-based read-only capture prototype.
- **#35–#43 — Linux adapter hardening/tests:** incremental tests and controls for limits, symlinks, FIFO/non-regular files, hard links, concurrent mutation, and atomic pathname replacement.
- **#44 — Windows acquisition design:** defines a trusted-root and handle-relative Windows acquisition gate.
- **#45–#48 — Windows portability tests:** progressively harden portable filename validation, including invalid characters and reserved device names (including superscript variants), and review root API constraints.
- **#49 — Shared portable path validator:** centralizes lexical cross-platform path validation. This is not a filesystem containment or race-resistance proof.
- **#50 — Linux root-handle hardening:** acquires and retains the workspace root using openat2 with no-symlink/no-magic-link resolution and checks opened directory identity against canonical path metadata.
- **#51 — Windows trusted-root design gate:** specifies volume-GUID root acquisition, handle-relative traversal, reparse rejection, and unsupported volume behavior.
- **#52 — Windows native root/directory prototype:** adds fixed-volume root acquisition and component-by-component handle-relative directory opens using native Windows APIs. Manual `NtCreateFile` FFI and runtime compatibility require further review.
- **#53 — Windows bounded final-file snapshot adapter:** adds handle-relative final-file acquisition, reparse/type/hard-link checks, bounded reads, pre/post metadata comparison, and shared snapshot digest validation.
- **#54 — macOS handle-relative snapshot adapter:** adds root acquisition from `/` and descendant traversal with descriptor-relative `openat`, `O_NOFOLLOW`, device checks, regular-file/hard-link/size checks, bounded reads, and best-effort metadata comparison.
- **#55 — Linux intermediate-directory swap race test:** repeatedly renames an intermediate directory and replaces its pathname with an outside symlink. Capture must fail closed or return only the in-workspace bytes; the outside sentinel must never be captured. This is test-only and does not change adapter behavior.
- **#56 — macOS intermediate-directory swap race test:** exercises descriptor-relative `openat(O_NOFOLLOW)` acquisition while an intermediate directory is repeatedly replaced with an outside symlink. Successful captures must contain only in-workspace bytes; fail-closed acquisition errors are accepted. Test-only, with no adapter behavior change.
- **#57 — Windows intermediate junction replacement race tests:** verifies the snapshot adapter rejects an intermediate NTFS mount-point junction and races directory replacement with captures. Windows CI passed; the PR remains draft and is not merged.
- **#58 — Windows symlink reparse-point coverage:** adds snapshot-adapter tests for intermediate directory symlinks and final-file symlinks. The tests require symlink creation to succeed rather than silently skipping; the Windows test job passed with the tests executed.
- **#59 — Windows final-file mutation race:** races complete-content writes against snapshot capture. Successful captures must match one of the complete known payloads and validate the shared digest; fail-closed acquisition errors are accepted. The full Ubuntu/macOS/Windows Rust matrix and contract validation passed.
- **#60 — Windows mounted-folder root admission coverage:** verifies that a DOS path to a mounted folder is not accepted as the trusted volume root; only canonical volume-GUID roots are admitted. This is lexical/root-admission coverage, not a test that creates or traverses a real secondary-volume mount point.
- **#61 — Native filesystem API review:** records source-level findings for Linux `openat2`, macOS `openat/O_NOFOLLOW`, and Windows `CreateFileW/NtCreateFile`. Identifies mount-policy inconsistency, Linux exact-read-length hardening, Windows FFI/identity/filesystem admission gates, and native macOS/Windows validation still required. Documentation only; no adapter behavior changed.
- **#62 — Linux exact snapshot read length:** requires captured byte length to equal the initial opened-file size before snapshot construction; adds deterministic helper tests for exact, short, and over-length cases. Does not make the read atomic or resolve mount-crossing policy.


### Review of older open PRs (#6–#8)

These PRs are retained as historical feature work, not approved for merge based on branch cleanliness alone.

- **#6 — Feature-stack consolidation:** useful feature baseline, but its current head's check-runs show only GitGuardian success; the PR body cites earlier Node 20/22 evidence for a different streaming feature head, not the current consolidated head. Manual VS Code Extension Development Host smoke testing is still recorded as pending. Static patch review also shows the extension's TypeScript layer still performs patch application and invokes shell operations. The streaming error path calls `response.text()` before slicing to 500 characters, so the displayed error is truncated but the response body is still fully buffered; add a true bounded reader before treating provider error handling as resource-bounded. These direct TypeScript privileged paths are incompatible with the final authority invariant until the Rust gate is integrated; keep this legacy behavior preserved but do not merge it as the completed migration.
- **#7 — Retrieval metric deduplication:** current head likewise has only GitGuardian check evidence, not a recorded Node/Jest/ESLint run. The deduplication correction is useful, but the path normalization behavior must be specified for case-sensitive versus case-insensitive filesystems. Leading `..` segments are collapsed by the current normalizer instead of being rejected (for example, an initial parent segment can be popped from an empty segment list); reject escaping paths or define an explicit root-aware canonicalization policy. This is a metric/evaluation correctness concern, not a filesystem authorization primitive.
- **#8 — Workspace path-boundary tests:** current head likewise has only GitGuardian check evidence. The helper uses lexical `path.resolve/path.relative` containment and its own comment says symlinks must be resolved by callers. It is a regression guard, not a secure filesystem boundary; the filesystem operation must use the Rust handle-relative authority and race-resistant checks.

**Disposition:** keep #6–#8 open while the migration stack is completed. Before merge, rerun the current heads through Node 20/22 compile, Jest, ESLint and perform the VS Code smoke test. Reassess #6's direct TypeScript privileged paths and reconcile #7's platform-specific path identity semantics. Do not close these PRs as obsolete until their changes are either incorporated into the eventual reviewed stack or deliberately superseded with a documented replacement.



## 3. Current implementation maturity

### What exists

- Original TypeScript VS Code extension and feature baseline.
- Versioned JSON contracts and cross-language digest groundwork.
- Rust policy, approval, audit, and patch-validation prototypes.
- Shared snapshot request/payload contracts and portable lexical path validation.
- Linux read-only workspace snapshot adapter based on `openat2`.
- Windows root/directory and bounded final-file snapshot prototypes.
- macOS descriptor-relative workspace snapshot adapter.
- CI workflows for contracts and Rust core tests, including platform matrix coverage.
- Adversarial tests for several path, symlink, hard-link, file-type, limit, mutation, and replacement scenarios.

### What does not yet exist as an integrated production path

The current Rust core README explicitly describes the policy, approval, audit, and patch modules as prototypes. The repository does not yet have:
- A complete Rust-authorized filesystem read/write execution pipeline.
- A production approval lifecycle with authenticated evidence, trusted time, replay protection, freshness binding, and concurrency-safe enforcement integrated with execution.
- A complete secure controlled-write implementation with backup/restore/recovery and durability semantics.
- A command/process executor that cannot be bypassed by TypeScript or Python.
- A durable tamper-evident audit ledger and separate sensitive-data redaction layer.
- A production IPC/sidecar connecting TypeScript, Python, and Rust.
- The extracted Python AI service and full provider/retrieval/planning implementation.
- End-to-end tests proving proposal → user approval → Rust enforcement → result across all components.
- Production packaging, clean-machine installation, upgrade, rollback, and release-signing workflows.

Snapshot adapters are **read-only prototypes**. Their metadata comparisons are best-effort mutation detection; they do not promise an atomic snapshot of a file being concurrently modified. CI success demonstrates the tests/builds run on those CI environments, not universal OS/filesystem security guarantees.



## 4. Snapshot adapter security boundaries

### Linux

- Workspace root is opened with `openat2` and `NO_SYMLINKS | NO_MAGICLINKS`; the descriptor is retained.
- Capture resolves relative to that descriptor with `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`.
- Opened-handle metadata must describe a regular file with one hard link.
- Reads are bounded by request and global limits.
- Metadata before/after the read is compared; bytes are hashed into the shared snapshot contract.
- Tests cover root replacement, leaf/intermediate symlinks, FIFO, hard links, size limits, metadata mutation, atomic final-path replacement, and intermediate-directory symlink swaps.
- Mount-crossing policy (including whether to use `NO_XDEV`) remains a compatibility/security decision to assess explicitly.

### Windows

- Root acquisition begins from a strict volume-GUID root and admits fixed local volumes only.
- Descendant directories are opened relative to retained handles using native `NtCreateFile` semantics and no-reparse controls.
- Final-file capture is handle-relative and bounded; reparse points, directories/non-regular files, and multiple hard links are rejected.
- Identity and metadata are checked before and after reading.
- Manual FFI structure/calling-convention correctness, `RootDirectory` and `OBJ_DONT_REPARSE` runtime behavior, reparse/mount-point coverage, filesystem support, and broader Windows compatibility still require native review and testing.

### macOS

- Absolute workspace roots are traversed from `/` one component at a time; symlink components are rejected and the final directory handle is retained.
- Descendant directories and final files are opened relative to retained handles with `O_NOFOLLOW`.
- Files must be regular, single-link, within the root device, and within configured byte limits.
- Metadata is compared before/after reading; the shared digest contract is validated.
- Runtime behavior needs validation on supported macOS releases and filesystems, including APFS/HFS+ where supported, mount behavior, and concurrent path mutation.

### Cross-platform caveats

- A descriptor/handle anchors object identity; it does not freeze file contents.
- Digest validation proves consistency between returned bytes and returned metadata, not that the file remained unchanged after capture.
- Pathname races, rename semantics, mount boundaries, filesystem-specific behavior, and API availability must be tested on native platforms.
- No path-based fallback may silently replace a failed secure handle-relative operation.
- A successful CI matrix is necessary but not sufficient for security acceptance.



## 5. Current follow-up task: native API findings and Linux read-length hardening

Native review: [PR #61 — native filesystem API review](https://github.com/Veeresh-11/Loco-Agent/pull/61) (open, draft)  
Linux hardening: [PR #62 — reject short snapshot reads](https://github.com/Veeresh-11/Loco-Agent/pull/62) (open, draft)  
Current top branch: `fix/linux-snapshot-exact-read-length`, stacked on PR #61.

PR #61 records the source-level review findings in [NATIVE_FILESYSTEM_API_REVIEW.md](../security/NATIVE_FILESYSTEM_API_REVIEW.md). PR #62 implements the low-risk Linux finding: the captured byte count must exactly equal the initial opened-handle size before a snapshot is built. It adds deterministic tests for exact, short, and over-length results. This check is additional consistency validation; it does not provide atomic content snapshots.

**Still open:** Linux mount/bind-mount policy (F-01), Windows FFI ABI and supported-architecture gates, Windows real volume-mount-point and filesystem allowlist tests, and native macOS filesystem/mount validation. No production approval/write/execution path is added.

PR #60 Contract Validation passed (run `45178926525`); its Rust run `45178926550` had Ubuntu and Windows success while macOS remained queued at the last check. PR #61 and #62 are documentation/code follow-ups respectively; #62 CI is pending for its exact head.



## 6. Roadmap and remaining work

Recommended order; keep each item in a coherent, reviewable PR.

### A. Complete platform snapshot adversarial coverage

- Linux: PR #62 adds an exact captured-byte-length check. Still review mount-crossing behavior, kernel/openat2 availability, final/intermediate replacement and concurrent mutation boundaries.
- Windows: test junctions/reparse tags, component replacement, sharing violations, and final-file mutation. Root admission now rejects DOS/mounted-folder paths; a real second-volume mount-point traversal fixture remains outstanding, along with unsupported-filesystem coverage.
- macOS: add intermediate-component replacement coverage; test symlink swaps, mount boundaries, FIFO/non-regular targets, hard links, and concurrent writes on supported filesystems.
- Keep race tests bounded, synchronized, deterministic where possible, and explicit about accepted fail-closed outcomes.

### B. Native API and filesystem review

- Source-level review is recorded in [NATIVE_FILESYSTEM_API_REVIEW.md](../security/NATIVE_FILESYSTEM_API_REVIEW.md) via PR #61.
- Resolve Linux mount/bind-mount policy and add privileged mount tests; add the exact Linux byte-count check.
- Add Windows ABI/layout assertions and architecture gates; complete real mount-point, sharing, identity, and filesystem allowlist tests.
- Validate macOS APFS/HFS+ and mount/firmlink behavior on native supported systems.
- Publish a supported OS/filesystem matrix and list unsupported cases.

### C. Complete approval and authorization

- Bind approvals to exact action, target identity, content digest, workspace, and policy version.
- Use authenticated approval evidence and trusted time.
- Enforce single-use consumption/replay prevention atomically.
- Revalidate target freshness immediately before enforcement.
- Add concurrency, stale-target, tampering, expiry, and crash/recovery tests.

### D. Implement controlled Rust writes

- Acquire target handles safely and revalidate approved identity/digest.
- Create safe temporary files relative to trusted directory handles.
- Define atomic replacement, fsync/durability, permissions/metadata, backup, restore, and crash recovery behavior.
- Ensure every write passes policy and approval enforcement.
- Add adversarial path replacement, symlink/reparse, hard-link, mount, and concurrent mutation tests.
- Do not expose a TypeScript/Python path that writes around Rust.

### E. Complete policy and command execution gates

- Unknown actions deny by default.
- Policy decisions are enforced by Rust, not merely displayed by the UI.
- Add a controlled process lifecycle, argument/environment/working-directory policy, timeouts, cancellation, output limits, and audit.
- Prove that a compromised or malicious proposal cannot bypass enforcement.

### F. Extract the Python AI service

- Move provider clients, streaming, error normalization, context construction, retrieval/ranking, routing, planning, and evaluation into Python.
- AI service output is proposal-only; it cannot authorize or execute privileged actions.
- Add mock-provider contract tests, bounded payloads/timeouts, cancellation, and measured latency/token/cost evaluation.

### G. Build the TypeScript bridge and preserve UX

- Add versioned IPC clients and sidecar/service lifecycle management.
- Handle health, startup/shutdown, timeouts, cancellation, crashes, protocol mismatch, and streaming.
- Preserve VS Code UX and add structured proposal, approval, and result presentation.
- Test proposal → approval → Rust validation/enforcement → result end-to-end.

### H. Adversarial integration, packaging, and release

- Cover prompt injection, path escape, approval tampering/replay, execution bypass, malicious providers, IPC attacks, secret leakage, unsafe writes, resource exhaustion, supply chain, local service misconfiguration, and policy downgrade.
- Package Rust binaries per supported OS/architecture and decide Python runtime distribution.
- Validate install/upgrade/uninstall, permissions, cleanup, rollback, and clean-machine behavior.
- Complete final PR review, close obsolete/superseded branches, and merge the dependency stack in order only after all gates pass.



## 7. Validation and reporting rules

For every follow-up PR, record:
- Branch, base branch, exact commit SHA, and PR URL.
- Files changed and narrowly defined scope.
- Tests actually run and exact CI result (queued/in progress/success/failure).
- Platforms on which tests actually executed.
- Security properties exercised and properties not proven.
- Known limitations and manual/native validation still required.
- Whether the PR is draft/open/merged. Do not describe a draft as accepted or production-ready.

Keep CI claims precise: compilation on a platform is not equivalent to execution of platform-gated tests. Tests gated to Linux, Windows, or macOS only execute on the corresponding runner.



## 8. Merge and release gate

**Do not merge the stacked PRs into `main` yet.** Merge only after:
1. The platform acquisition designs and native implementations have been reviewed.
2. Required CI and native adversarial tests pass on every supported platform/filesystem.
3. Approval, controlled writes, audit, and execution gates are integrated and independently reviewed.
4. Python and TypeScript integration is complete without privileged bypasses.
5. End-to-end and threat-model test suites pass.
6. Packaging, clean-machine installation, rollback, and documentation are complete.
7. The full dependency stack is reviewed and obsolete/superseded PRs are reconciled.

Until then, preserve the existing TypeScript implementation and keep the new stack unmerged.




## PR #62 exact-read-length review update — 2026-12-05

Reviewed PR #62 at code head `03a315d836b26aab043a26e849410664778defe9`. The Linux adapter now requires the bounded bytes read from the retained file handle to equal the initial `metadata.len()` before constructing a snapshot. The helper uses checked `usize` → `u64` conversion and equality; the tests cover exact, short and over-length values. The check is correctly placed after the request/global byte-cap check and before after-read metadata comparison and snapshot construction.

Exact-head Contract Validation [run #45180875545](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45180875545) passed. Rust Core Tests [run #45180875554](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45180875554) passed Ubuntu, macOS and Windows jobs. No defect found in the scoped implementation.

Limitations: this is a consistency check, not an atomic snapshot guarantee; metadata comparisons remain best-effort. It does not resolve Linux mount/bind-mount policy (F-01). The PR is stacked on #61; current base branch has advanced, and live compare is 6 ahead / 22 behind with merge base `8ece642a250a38dee91cef1b2b73c9b53c6c0a44`. Keep draft/open until stack ancestry is reconciled and the broader platform/security gates are complete.




## PR #62 exact-live-head review refresh — 2026-12-06

Re-reviewed the Linux exact-read change at current PR #62 code head `ce6accc4ca83e1ee4b963da2a631a9d34feeebd6` (adapter source blob `618be90fd003c1c7c89d306330ff089e784148e2`). The checked conversion and exact `bytes.len() == metadata.len()` predicate are correctly applied after the bounded read/over-limit check and before post-read metadata validation and snapshot construction. Tests cover zero, exact, short and over-length predicate cases. No blocking defect was found in the scoped source delta.

Exact-head Rust Core Tests [#47486604976](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47486604976) passed Ubuntu, macOS and Windows; Contract Validation [#47486605136](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47486605136) passed. The tests exercise the length predicate directly rather than injecting an actual short-read I/O result; reader-level truncation coverage remains a useful follow-up.

The PR remains open/draft. GitHub reports mergeable=true, but current PR #61 base head `e7dab6d7f39916b17253d79323fd498fbff9149e` is 22 commits ahead of PR #62's recorded base; compare is 7 ahead / 22 behind, diverged at merge base `8ece642a250a38dee91cef1b2b73c9b53c6c0a44`. Reconcile ancestry before acceptance. F-01 Linux mount/bind-mount policy, Windows/macOS native gates and independent review remain open. Exact-length validation is not an atomic snapshot guarantee.


### PR #62 reader-level short-read regression — 2026-12-06

The Linux capture path now calls a shared private `read_bounded_exact<R: Read>` helper for the bounded read and exact-length check. Its deterministic reader test supplies five bytes while declaring an initial length of six and requires `AcquisitionFailed`; exact input succeeds and over-limit input remains `LimitExceeded`. This upgrades the prior predicate-only short-length coverage to exercise the actual bounded-read helper used by production.

Source commit `908c049ae17fa28a0f540b03abfc49763fe4dfa8` (source blob `893481974ba161ccebac648b740ee8f88ff43ea8`). Exact-head Rust Core Tests and Contract Validation were not returned for this commit; both remain pending/unverified. The test is a deterministic EOF-short-read simulation, not a proof of atomic snapshots or every filesystem race. PR #62 remains draft/open and non-mergeable; its 10-ahead/22-behind divergence with live PR #61 remains unresolved. F-01, independent review and broader platform gates remain open.





## PR #62 current-live-head review refresh — 2026-12-07

The current PR #62 branch head is `1a3ba73c6959e5699bb903c2359096bb37d180f9`; the reader-level production/test change is `908c049ae17fa28a0f540b03abfc49763fe4dfa8`. The latest commits after the code change are documentation-only.

The source review confirms that `read_bounded_exact` applies the request/global limit before allocation, reads no more than limit+1, rejects over-limit data, and fails closed unless bytes read equal the initial opened-handle length. The deterministic `Cursor` test exercises early EOF through the same helper used by production. No blocking defect was found in this scoped change.

Exact-head Rust Core Tests and Contract Validation have not produced runs for `908c049...` or `1a3ba73...`; earlier green CI on `ce6accc...` predates this helper and is not transferable. PR #62 remains stacked on PR #61: compare with live parent `e7dab6d...` is 13 ahead / 22 behind, diverged at `8ece642...`. The parent-only commits update the same native API review document; preserve both review histories when reconciling.

F-01 Linux mount/bind-mount policy, Windows/macOS native validation, exact-head CI and independent security review remain open. Keep draft; do not merge.





## PR #61/#62 resolved-stack validation completion — 2026-12-07

The two-parent reconciliation commit `316dbf5304f1267c2c0faf86cef4fd8bdab9d80f` preserves the live PR #61 review-document history and PR #62's Linux exact-read source/tests. Exact-head validation completed successfully:

- Rust Core Tests [#47781530584](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47781530584): Ubuntu, macOS and Windows passed.
- Contract Validation [#47781530689](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47781530689): passed.

PR #62 is 16 ahead / 0 behind its live PR #61 base and GitHub reports mergeable=true. It remains draft/open. F-01 Linux mount/bind-mount policy, broader Windows/macOS native validation and independent security review remain acceptance gates. Exact-length checking is not an atomic snapshot guarantee; no production write or command authority is enabled.



## 5. Current follow-up task: cross-platform native filesystem API review

Pull request: [#61 — docs(security): review native filesystem snapshot APIs](https://github.com/Veeresh-11/Loco-Agent/pull/61) (open, draft)  
Branch: `security/native-filesystem-api-review`  
Base: PR #60 branch `test/windows-volume-mountpoint-coverage`  
Base head at branch creation: `92d9d75f3cb886da4849f3213f8465292fbab6cf`  
Review: [NATIVE_FILESYSTEM_API_REVIEW.md](../security/NATIVE_FILESYSTEM_API_REVIEW.md)

The review is source-level and makes no claim of native VM validation. Key findings:

- **Linux:** descendant opens do not currently set `RESOLVE_NO_XDEV`, so mount and bind-mount traversal is allowed. This differs from the macOS device check and Windows volume-serial check. Choose a consistent explicit policy; do not add `NO_XDEV` without accounting for bind mounts. Linux also needs an explicit `bytes.len() == metadata.len()` check after bounded read. `openat2` requires Linux 5.6+; the no-fallback behavior should remain fail-closed.
- **Windows:** manually declared native FFI needs ABI/layout assertions and an explicit supported-architecture matrix. Keep `OBJ_DONT_REPARSE` and post-open reparse-attribute checks together. Sharing modes intentionally block conflicting rename/write opens and can fail when pre-existing handles are incompatible. Legacy volume serial/file index values must not be treated as globally unique approval identities. `DRIVE_FIXED` is not a filesystem allowlist.
- **macOS:** component-wise `openat` with `O_NOFOLLOW` is the intended defense; native APFS/HFS+ and mount behavior, including firmlink/network/removable-volume policy, still need explicit tests and support decisions.
- **All platforms:** before/after metadata comparisons are best-effort mutation detection, not atomic snapshots. Approval enforcement must reacquire and revalidate the target at use time.

PR #61 is documentation-only and does not change production adapter behavior. The detailed findings and authoritative API references are in the review document. Keep draft until the findings are addressed and native testing/independent review are complete.



## PR #61 source review refresh — 2026-12-07

PR #61's exact-live-head review confirmed the source-level findings against the Linux, macOS and Windows adapter implementations. F-01 Linux mount/bind-mount policy remains unresolved. F-03 Windows ABI/layout and architecture assertions, F-06 durable identity semantics, F-07 filesystem allowlist, F-08 native macOS filesystem/mount validation, and F-09 non-atomic metadata semantics remain open. The existing Windows reparse/share-mode behavior is present but still needs broader native validation.

F-02's exact byte-count requirement is implemented by downstream PR #62's read_bounded_exact helper and passed its reconciled source-tree Rust Core Tests on Ubuntu/macOS/Windows plus Contract Validation. This is not part of PR #61's own source tree. PR #61 itself is documentation-only; its exact head has no new workflow runs, so do not transfer source CI evidence to the docs-only commit.

PR #61 remains draft/open and mergeable, but no independent review is recorded. Keep all native policy and validation gates open; no production capability or security certification is implied.


## 5. Current follow-up task: Windows volume mount-point boundary

Pull request: [#60 — test(windows): reject mounted-folder paths as trusted roots](https://github.com/Veeresh-11/Loco-Agent/pull/60) (open, draft)  
Branch: `test/windows-volume-mountpoint-coverage`  
Base: PR #59 branch `test/windows-final-file-mutation-race`  
Base head at branch creation: `f2e5c0a27ec6cad8a1039a7e4477615d61720718`

PR #60 adds a Windows-only test that passes a DOS path to a temporary directory (the same path form used to address a directory mounted beneath a volume) to `WindowsWorkspaceRoot::open` and requires `InvalidVolumeGuidRoot`. It also rejects drive-letter extended-namespace and UNC paths in the canonical volume-root parser. This protects the trust boundary from treating a caller-supplied mounted-folder path as the volume authority; callers must resolve and supply the canonical volume-GUID root.

**Important limitation:** this does not create a real volume mount point backed by a second volume, nor does it prove traversal across such a mount point is rejected on every Windows filesystem. The hosted Windows runner does not provide a dependable second writable volume plus the mount-manager privilege needed for a deterministic real mount-point fixture. Existing intermediate NTFS junction tests exercise the mount-point reparse tag used by junctions, but a junction is not equivalent to a mounted volume. A privileged native Windows test on a dedicated VM with two test volumes remains required before claiming real volume-mount-point traversal coverage.

Validation is pending for this PR's exact head. Keep the PR open/draft; no production adapter behavior is changed.



## Coding review follow-up — 2026-12-04 (PR #60 Windows mounted-folder root admission)

Reviewed PR #60 exact code head `92d9d75f3cb886da4849f3213f8465292fbab6cf`.

### Reviewed scope

- `core/loco-core/src/windows_root_handle.rs`: the new Windows-gated test passes a normal `tempfile::tempdir()` DOS path to `WindowsWorkspaceRoot::open` and requires `InvalidVolumeGuidRoot`; it also rejects extended drive-letter namespace and UNC strings in the volume-GUID parser.
- This is useful lexical/root-admission coverage: the API refuses a caller-supplied DOS path before attempting a native volume-root open.
- The PR's existing limitation statement is correct: this test does not create a real volume mount point backed by a second volume and does not prove traversal across one is rejected.

### Review disposition and remaining evidence

- No confirmed defect in the narrow lexical/root-admission behavior tested.
- **Acceptance gap remains:** the fixture is an ordinary temporary directory, not an actual mounted-folder root. It does not exercise the upstream resolver that converts a selected workspace path into a volume-GUID root plus relative components. Therefore it does not settle whether a selected mounted-folder root is rejected or accepted as an independent root, and does not prove the resolver cannot broaden the trusted root.
- Required follow-up: on a privileged native Windows VM with two test volumes, create a real mounted-folder volume mount point; select that mounted-folder path as the workspace; exercise the actual resolver and adapter entry point; assert the declared root policy and that no traversal/capture escapes the selected boundary. Keep this separate from junction and lexical parser tests.
- PR review comment: https://github.com/Veeresh-11/Loco-Agent/pull/60#issuecomment-7410293358
- Earlier Rust Core Tests run #45178926550 concluded failure at workflow level (macOS cancelled), with Contract Validation #45178926525 passed. A later exact-head rerun for code head `43b4397877885a8c5277bb83d642051468ab9a32` completed successfully: Rust Core Tests run [#47326588781](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47326588781) passed Ubuntu, Windows and macOS; Contract Validation run [#47326588783](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47326588783) passed. This closes the CI gap but does not prove real secondary-volume mount-point behavior.
- PR #60 remains draft/open. Do not claim full real-volume-mount coverage or close the PR #51 design gate on this evidence. No merge/close/delete action taken.


### Validation refresh — 2026-12-05
- Exact PR #60 head at validation: `43b4397877885a8c5277bb83d642051468ab9a32`.
- Rust Core Tests run #47326588781: Ubuntu, Windows and macOS passed.
- Contract Validation run #47326588783: passed.
- The Windows job passing validates the lexical root-admission test on the hosted runner. It does not close the distinct real mounted-folder-root resolver/traversal evidence gap described above.




## Current-head review refresh — PR #60 Windows mounted-folder root lexical gate (2026-12-05)

- Current PR #60 head: `9f28bfae42f70db1d2e93b23db718db5689ccbf8`. Compared with previously reviewed code head `43b4397877885a8c5277bb83d642051468ab9a32`, the only new commit changes this roadmap document (9 lines); no source-code or workflow delta.
- The current source test remains narrow and correctly asserts that a normal DOS workspace path is rejected by `WindowsWorkspaceRoot::open` as `InvalidVolumeGuidRoot`; it also rejects extended drive-letter namespace and UNC strings in the volume-GUID parser. This is lexical/root-admission coverage only, not a real mounted-folder root resolver test.
- Exact current-head Rust Core Tests [#47470691278](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47470691278) passed Ubuntu, Windows and macOS; Windows job `145518295925` completed the core unit-test step. Exact-head Contract Validation [#47470691113](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47470691113) passed.
- Compare against declared base `test/windows-final-file-mutation-race` at `f2e5c0a27ec6cad8a1039a7e4477615d61720718`: 5 ahead / 0 behind, merge base equals declared base; GitHub reports mergeable=true.
- **Residual acceptance gap:** the test uses an ordinary temporary DOS directory, not a true selected mounted-folder root. It does not exercise the host resolver mapping selected path to volume-GUID plus components, nor prove the actual resolver/adapter rejects a selected mounted-folder root. PR #70's separate secondary-volume traversal test covers a nested mountpoint but does not automatically close this selected-root resolver case. A privileged Windows VM test through the real resolver remains required.
- No formal independent review approval found. PR #60 remains draft/open; no merge, close or branch deletion.




## Current-head review refresh — PR #60 Windows mounted-folder root admission — 2026-12-06

- Re-fetched PR #60 at head `1eabf5938b0a56528754b0ee19d942cb42b381ca`. Its changed files remain `core/loco-core/src/windows_root_handle.rs` and this roadmap. The source delta is the 19-line `rejects_volume_mount_paths_as_trusted_volume_roots` test; no production resolver or adapter implementation is added by this PR.
- The test supplies an ordinary `tempfile::tempdir()` DOS path to `WindowsWorkspaceRoot::open` and expects `InvalidVolumeGuidRoot`; it also checks extended drive-letter and UNC strings are not canonical volume-GUID roots. This correctly validates lexical API admission, but the fixture is not an actual volume mount point.
- Exact-head Rust Core Tests run [#47554115422](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47554115422) passed Ubuntu, Windows and macOS; Contract Validation [#47554115347](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47554115347) passed. Windows job `145780297322` completed the core unit-test step; its log records `rejects_volume_mount_paths_as_trusted_volume_roots ... ok` and `103 passed; 0 failed`. The workflow did not provision a secondary-volume VHDX fixture on this PR, so these runs do not establish real mount-point behavior.
- The current PR comparison against declared base `test/windows-final-file-mutation-race` is **6 ahead / 4 behind**, status `diverged`, merge base `f2e5c0a27ec6cad8a1039a7e4477615d61720718`; GitHub reports `mergeable=false`. This supersedes the older 5-ahead/0-behind snapshot. A git-enabled ancestry/conflict and resolved-tree audit is required before any integration.
- No formal review submissions or inline review threads were found. The previous scoped review comment remains, but no independent approval is claimed.
- **Acceptance gap remains:** the PR does not exercise a real mounted-folder path through the host/product path-to-volume resolver and adapter entry point. The repository's documented native prototype test in #52 exercises selected-root rejection in that prototype; it does not prove the product resolver/integration path. Required follow-up: use a privileged Windows VM with two volumes, create a real mounted-folder volume mount point, select it as the workspace, call the actual product resolver and adapter entry point, and assert the intended root policy plus no capture outside the selected boundary. Keep this distinct from junction and lexical parser coverage.
- PR #60 remains draft/open and unaccepted. No merge, close, rebase, branch deletion or production behavior change was performed.




## Product resolver integration review — PR #60 follow-up — 2026-12-06

### Current branch and test evidence
- Re-fetched PR #60 current documentation head `5d8f119d55e82bcf56b37432e783157ea67cef20`; current source test head remains `1eabf5938b0a56528754b0ee19d942cb42b381ca`. PR remains draft/open and GitHub reports `mergeable=false`.
- Exact source-head Rust Core Tests [#47554115422](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47554115422) passed Ubuntu, Windows and macOS; Contract Validation [#47554115347](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47554115347) passed. Windows job `145780297322` ran the lexical root-admission test and reported 103 passed, 0 failed. This validates the ordinary DOS/extended-drive/UNC input rejection only; this PR workflow does not provision a second-volume VHDX fixture.
- Current live compare against `test/windows-final-file-mutation-race` is **7 ahead / 6 behind**, diverged, merge base `f2e5c0a27ec6cad8a1039a7e4477615d61720718`. This supersedes the previous 6/4 note. GitHub reports non-mergeable; git-enabled ancestry and resolved-tree review remains required.

### Additional product-path inspection
- Inspected `core/loco-core/src/workspace_fs.rs`, `workspace_snapshot.rs`, `lib.rs`, and `windows_root_handle.rs` on this branch.
- `workspace_fs.rs` explicitly describes itself as a prototype not wired into agent execution. Its `read_workspace_file` path validates a path, calls path-based `fs::metadata`, then `File::open`; the module itself documents the validation/open TOCTOU risk. Its `resolve_workspace_target` returns a validated path only.
- `workspace_snapshot.rs` defines metadata/contract validation only and explicitly does not open or read files. `WindowsWorkspaceSnapshotAdapter` is a separate native prototype that accepts a caller-supplied volume-GUID root and workspace-relative path.
- No host/product resolver was found in the inspected product modules that takes a selected workspace DOS path, resolves the containing volume-GUID root plus mount-point-relative components, and passes that result into the Windows adapter. Therefore a test of the actual product resolver cannot be added against a nonexistent integration path without first designing/implementing that resolver. Do not claim the current lexical test exercises it.
- **Acceptance gap refined:** this is not merely a missing fixture; the product path-to-volume resolver/adapter wiring is absent in the inspected code. The generic path-based prototype remains explicitly not wired and TOCTOU-prone. Keep production filesystem capture unavailable until that integration is designed with a clear selected-mounted-root policy, handle-relative implementation, and privileged two-volume Windows test.
- Required follow-up: define whether a selected mounted-folder root is rejected or treated as a selected root; implement the host resolver to preserve the containing-volume mount-point component; pass only a verified volume-GUID root and validated relative components to the handle-based adapter; add a privileged two-volume VM test that selects a real mounted folder through that exact resolver and proves no capture crosses the selected boundary. Keep separate from junction and lexical parser tests.
- No production code was changed in this review. PR #60 remains draft/open and unaccepted; no merge, rebase, branch deletion or privileged capability enablement was performed.


## PR #62 propagation of native API review blocker — 2026-12-07

- The latest PR #61 native API review addendum introduces F-10 for the macOS retained-intermediate-descriptor same-volume rename-out vulnerability. PR #62's inherited `NATIVE_FILESYSTEM_API_REVIEW.md` did not yet contain F-10.
- Propagated F-10 into this branch's review document while preserving PR #62's Linux F-02 exact-read helper/tests and the prior review/addenda. This is documentation-only; Linux source behavior is unchanged.
- PR #62 exact source head `0bad9e70a7fb82fb606b7ba3269da87bc9622e0f` includes `read_bounded_exact<R: Read>` and reader-level short-read regression. Rust Core Tests [#47783679109](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47783679109) passed Ubuntu/macOS/Windows; Contract Validation [#47783679228](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47783679228) passed. The source fix is validated on that head; do not attribute those runs to this documentation propagation commit.
- Compared with latest PR #61 head `31a2619fdfe1b1abaf0b43ba9eab2b3f0997c06f`, PR #62 is 20 ahead / 2 behind and diverged at `edd19cce5eb441900d6348f5ee1daa3072a24c4d`. The F-10 documentation has been copied selectively; unique commits and final resolved tree still require git-enabled audit.
- F-01 Linux mount/bind-mount policy remains unresolved. Independent security review is absent. Keep PR #62 draft/open.
