# LOCO Agent — Development Status, Architecture, and Roadmap

**Status snapshot:** 2026-11-23  
**Repository:** https://github.com/Veeresh-11/Loco-Agent  
**Pull requests:** https://github.com/Veeresh-11/Loco-Agent/pulls  
**Actions:** https://github.com/Veeresh-11/Loco-Agent/actions  
**Latest completed stack PR at snapshot:** #56  
**Current follow-up branch:** `test/windows-intermediate-reparse-race` (stacked on #56)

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

At the snapshot date, the repository has 56 pull requests:

| PR range | State | Summary |
|---|---|---|
| #1–#5 | Closed, not merged | Early baseline, CI, patch review, streaming, retrieval evaluation work |
| #6–#8 | Open, not draft | Consolidation, retrieval metric correction, workspace path-boundary tests |
| #9–#56 | Open drafts | Architecture/contracts and the incremental Rust security/snapshot work |

There are **51 open PRs (#6–#56)**. The stack is dependent: later PRs use earlier branches as their base. These are not 50 independent changes. No PR in this stack has been merged to `main`.

The current `main` branch remains the original TypeScript VS Code extension baseline. It does not yet contain the polyglot security stack described below. The top of the current development stack is #56, based on #55.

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

## 5. Current follow-up task: Windows intermediate junction replacement race

Pull request: [#57 — test(windows): cover intermediate junction replacement races](https://github.com/Veeresh-11/Loco-Agent/pull/57) (open, draft)  
Branch: `test/windows-intermediate-reparse-race`  
Base: PR #56 branch `test/macos-intermediate-directory-swap-race`  
Base commit at branch creation: `459c3f723a88da3fd34f858233ef50bff50f44d7`

This follow-up adds two Windows-only adversarial tests to `windows_root_handle.rs`:
1. Verify the snapshot adapter rejects an intermediate NTFS mount-point junction rather than following it to an outside target.
2. Race repeated attempts to rename an intermediate workspace directory and replace its pathname with an NTFS junction while bounded snapshots are captured.
3. Require successful captures to contain only the original in-workspace bytes and validate the shared snapshot digest. Acquisition failures are accepted during contention; outside sentinel bytes are never acceptable.
4. Require the writer to complete at least one directory replacement and verify the original target is readable after the race ends.

The test is deliberately test-only. It does not change Windows adapter behavior or add writes, approvals, or execution. It exercises the existing retained-handle and no-reparse boundary. It does not prove universal Windows/filesystem behavior or an atomic content snapshot. CI must execute the new tests on a Windows runner; Linux/macOS jobs provide only their platform's existing coverage.

### Deterministic attack-window follow-up — 2026-12-05

The race test now includes a mandatory synchronized attack phase in addition to the bounded stress loop:
1. The writer renames the original `nested` directory to a held name and installs a real NTFS junction at the original path.
2. Only after junction creation succeeds does the writer reach the ready barrier.
3. The reader proceeds only after that ready barrier, attempts `nested/target.txt` capture while the junction is still installed, and records the result.
4. The reader then releases the writer through a second barrier; only then does the writer remove the junction and restore the original directory.
5. The test asserts the in-window capture returns `AcquisitionFailed`. The assertion occurs after the writer is released and joined, avoiding a stranded worker if the expectation fails. The existing stress loop and outside-sentinel invariant remain.

Implementation commit: `679138d2b69cf1ec6dbd67577226c08af6d7bbc9`. Exact head at this update: `679138d2b69cf1ec6dbd67577226c08af6d7bbc9`.

Exact-head validation started:
- Rust Core Tests run [#47470254174](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47470254174): Ubuntu, Windows and macOS jobs in progress at last check.
- Contract Validation run [#47470254182](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47470254182): validation job in progress at last check.
- GitGuardian secret scan passed; this is not build/test evidence.

The deterministic synchronization closes the previously identified test-coordination gap at source level; Windows runtime execution and exact-head CI are still required before accepting the test. PR #57 remains open/draft. No production adapter behavior changed.

## 6. Roadmap and remaining work

Recommended order; keep each item in a coherent, reviewable PR.

### A. Complete platform snapshot adversarial coverage

- Linux: review mount-crossing behavior, kernel/openat2 availability, final/intermediate replacement and concurrent mutation boundaries.
- Windows: test junctions/mount points/reparse tags, component replacement, sharing violations, final-file mutation, and unsupported filesystems.
- macOS: add intermediate-component replacement coverage; test symlink swaps, mount boundaries, FIFO/non-regular targets, hard links, and concurrent writes on supported filesystems.
- Keep race tests bounded, synchronized, deterministic where possible, and explicit about accepted fail-closed outcomes.

### B. Native API and filesystem review

- Review Linux openat2 kernel requirements and rustix API assumptions.
- Review Windows native FFI layout, calling convention, handle-relative semantics, reparse controls, share modes, and volume/filesystem admission.
- Review macOS openat/O_NOFOLLOW behavior, root path semantics, mount handling, and filesystem-specific behavior.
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


## Current-head validation refresh — PR #57 Windows intermediate junction race (2026-12-05)

- Current PR #57 head: `c73b14b31f4e344fc16e0be1e8d9d3cf7a96580d`. Compared with reviewed deterministic source head `679138d2b69cf1ec6dbd67577226c08af6d7bbc9`, the only new commit changes this roadmap document (19 insertions, 0 deletions); no source/workflow delta.
- Exact-head Rust Core Tests [#47470314309](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47470314309) passed Ubuntu, Windows and macOS; Contract Validation [#47470314314](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47470314314) passed. Inspected Windows job `145517057057` logs: both `snapshot_adapter_rejects_intermediate_ntfs_junction` and `intermediate_junction_replacement_race_never_captures_outside_bytes` executed and passed; Windows test result was 99 passed, 0 failed, 0 ignored.
- The deterministic two-barrier attack window requires the writer to install a real NTFS junction before the reader attempts capture, holds the junction in place until the capture returns, then restores the original directory. The bounded stress phase additionally requires at least one replacement and validates every successful snapshot against the in-workspace bytes and digest. The scoped source review found no new blocking defect in this test-only delta.
- Compare against the live base branch `test/macos-intermediate-directory-swap-race`: 4 ahead / 2 behind, merge base `459c3f723a88da3fd34f858233ef50bff50f44d7`; GitHub reports mergeable=true. The base has advanced beyond the PR's recorded base SHA, so reconcile the 2 base-side commits in the full dependency graph before integration.
- The Windows job executes the platform-gated tests on the hosted Windows runner, but this remains test evidence for that runner/configuration, not universal Windows/filesystem assurance or independent native API review. Metadata checks do not establish an atomic content snapshot. PR #57 remains draft/open; no merge, close or branch deletion.


## Current-head scoped review — PR #57 Windows intermediate junction race — 2026-12-07

- Reviewed PR #57 at exact source head 83361a5232c890b5872a388b800973b47d5c41a2; source blob f1b693a47cf6610c1ee3bfaa86e00f84e3c64a9b.
- Test-only additions cover direct NTFS junction rejection and a deterministic attack window with a real junction held in place until capture returns. The bounded stress phase checks only in-workspace bytes, digest validity, at least one completed replacement, and successful final capture. The helper builds the mount-point reparse buffer and applies it with FSCTL_SET_REPARSE_POINT.
- Finding: the writer calls expect on directory rename and junction creation before reaching writer_ready.wait(); the reader blocks indefinitely at attack_ready.wait(). If setup fails, the worker panics and the main test can hang. Replace the barrier-only setup handoff with a result channel/bounded timeout and cleanup on partial setup failure.
- Exact-head Rust Core Tests and Contract Validation lookups returned no runs. No exact-head CI is claimed.
- Compare with latest PR #56 branch head 2c3f8e1b4761080a586e0cf94e3f099d6c0e32bc: 5 ahead / 11 behind, diverged at 459c3f723a88da3fd34f858233ef50bff50f44d7. No formal reviews/threads exist.
- Disposition: changes required; keep PR #57 draft/open until deterministic setup failure propagation, exact-head CI and independent Windows-native review are complete.


## PR #57 deterministic junction attack-window setup hardening — 2026-12-07

- Implementation commit/current branch head: `f9a61759ce4344782cfb9e3b72fc9f7bd40c72b1`; source blob `e5749a3a6b0826bb490487727bc72b762a673765`.
- Replaced setup/release barriers with mpsc setup-result, release and cleanup channels. Setup and release waits use 10-second timeouts. A failed directory rename is reported to the reader; a panic during junction creation is caught and partial setup cleanup/restoration is attempted. The reader releases and joins the writer before asserting the capture result, then checks cleanup completion.
- Re-fetched the branch source and verified the new channels/timeouts and removal of the old setup barriers. This is source-level evidence only.
- Exact-head Rust Core Tests and Contract Validation runs were not found for this commit. Windows runtime validation remains pending. PR #57 remains draft/open and non-mergeable; compare with PR #56 head is 7 ahead/11 behind, diverged at `459c3f723a88da3fd34f858233ef50bff50f44d7`.
- Independent Windows-native review is outstanding. Do not accept the test until exact-head Windows CI passes and a reviewer validates junction creation/cleanup semantics.


## Exact-current-head PR #57 review refresh — Windows intermediate junction race — 2026-12-08

Re-fetched PR #57 / branch `test/windows-intermediate-reparse-race` at current head `4f1aab2c01b05f34fa5f8c5bea0ba8bff0eead01`. The latest commit is documentation-only; the current source fix is `f9a61759ce4344782cfb9e3b72fc9f7bd40c72b1` (file blob `e5749a3a6b0826bb490487727bc72b762a673765`).

### Review result

- The prior deadlock/test-hang finding on head `83361a5...` is addressed at source level: the deterministic setup handoff now uses a setup-result channel, release channel and cleanup-result channel with 10-second receive timeouts. The writer reports directory-rename errors; junction creation is wrapped in `catch_unwind`; partial setup cleanup and original-directory restoration are attempted.
- The reader waits for successful junction installation before capture, attempts capture while the junction is held, then releases and joins the writer before asserting `AcquisitionFailed`. It also requires cleanup/restoration to succeed. This is stronger than the prior barrier-only test and closes the previously identified setup-failure deadlock path for the ordinary rename/junction-creation errors.
- The bounded stress phase remains: 200 replacement attempts and 600 capture attempts; successful snapshots must contain only the in-workspace bytes and pass digest validation; at least one replacement and a final successful capture are required.
- The change is test-only; no production Windows adapter behavior changed. The helper creates a real NTFS mount-point reparse point with `IO_REPARSE_TAG_MOUNT_POINT` using `FSCTL_SET_REPARSE_POINT`.
- Residual test limitation: the 10-second receive timeouts do not bound a subsequent synchronous `JoinHandle::join()` if the writer thread itself were stuck inside a native call. No such hang is evidenced in the reviewed code or prior CI, but the test should not be described as providing a hard upper bound on all OS-level stalls.

### Validation and ancestry

- Current branch source head `f9a6175...` and docs head `4f1aab2...` have no exact-head Rust Core Tests or Contract Validation runs. Historical green runs #47470314309/#47470314314 apply to the earlier source head `679138d...` / docs head `c73b14b...`, before the setup failure-path correction. Do not treat those runs as validation of the fix.
- Live parent PR #56 branch `test/macos-intermediate-directory-swap-race` is `2c3f8e1b4761080a586e0cf94e3f099d6c0e32bc`. PR #57 declares base `459c3f723a88da3fd34f858233ef50bff50f44d7`; comparison to live parent is **8 ahead /11 behind**, diverged at the declared base. GitHub reports PR #57 mergeable=false.
- No formal review submissions or inline review threads exist. Existing discussion comments are author-associated source reviews, not independent Windows-native approval.

**Disposition:** the previously identified test-hang issue is source-remediated, but acceptance remains blocked by missing exact-head Windows/full-matrix CI, 8/11 parent divergence and independent Windows-native review. Keep PR #57 draft/open. Do not merge or retarget until a Git-enabled resolved-tree audit preserves current parent changes and exact-head CI executes the new setup-failure handling.


### Junction stress-loop cleanup retry — 2026-12-08

The Windows intermediate-junction stress loop now retries only Win32 ERROR_SHARING_VIOLATION (32) from RemoveDirectoryW when a concurrent reader briefly retains the junction handle. The retry is bounded to 250 attempts with 2 ms sleeps; any other error fails immediately. Successful removal is asserted before the original directory is restored. The deterministic attack-window setup/result/release/cleanup channel logic is unchanged.

Source commit: b166518a5938458b12216d1737dbfda0cb27c03c.

This is test-only reliability hardening. It does not change production adapter behavior or weaken the fail-closed reparse checks. Exact-head Rust Core Tests and Contract Validation have not yet appeared for the updated PR head; previous passing runs apply to earlier source. PR #57 remains draft/open pending fresh exact-head CI, parent-stack ancestry reconciliation and independent Windows-native review.

## Current-head scoped review — PR #57 Windows intermediate junction race — 2026-12-10

### Exact scope

- PR #57 current docs-inclusive head: `96d7a24dc342d32dfd78be81d88ca30bdeb2c7b4`.
- The tip commit `96d7a24...` is documentation-only relative to source commit `b166518a5938458b12216d1737dbfda0cb27c03c` (compare: 1 ahead / 0 behind; only `docs/project/DEVELOPMENT_STATUS_AND_ROADMAP.md`, +9 lines).
- Current Windows source blob: `2d0a2854e7b1803bb5c39a3dd75e793f0b99bb86`. The source history since the previously reviewed setup-hardening commit `f9a61759ce4344782cfb9e3b72fc9f7bd40c72b1` has three commits; the source delta is the bounded junction-removal retry in `b166518...` (+21/-1). Production Windows adapter behavior is unchanged; this PR changes tests and roadmap documentation only.

### Review findings and disposition

- The test creates a real NTFS mount-point junction (`IO_REPARSE_TAG_MOUNT_POINT`) using `FSCTL_SET_REPARSE_POINT`, not merely a directory symlink. The reparse buffer contains the substitute-name and print-name offsets/lengths and null separators.
- Direct coverage: `snapshot_adapter_rejects_intermediate_ntfs_junction` writes an outside sentinel and requires capture of `junction/target.txt` to fail with `AcquisitionFailed`. A lower-level root/child test also rejects opening a junction directory.
- Deterministic attack window: writer renames the original intermediate directory, installs the junction, and reports setup through a result channel. The reader cannot capture until setup succeeds; the writer holds the junction until the capture returns and the reader releases it. The capture must fail closed. Setup/release/cleanup waits are bounded at 10 seconds; junction-creation panic is caught and partial directory removal/restoration is attempted.
- Stress phase: 200 replacement attempts and 600 captures; successful captures must contain only the original in-workspace bytes and pass digest validation; acquisition failures are allowed; at least one replacement and a final successful capture are required.
- Cleanup hardening: removal retries only Win32 error 32 (`ERROR_SHARING_VIOLATION`) up to 250 attempts with 2 ms delay; other errors fail immediately. Successful junction removal is required before restoring the original directory.
- Existing `retained_directory_handle_blocks_workspace_rename` test verifies that retained directory handles deny delete-sharing needed for workspace and child-directory rename/replacement. This supports the Windows handle-pinning strategy, but is still bounded to the hosted Windows test environment.
- No new direct source defect was confirmed in this scoped test-only review. The mandatory attack-window assertion is deterministic; the stress loop itself remains scheduler-dependent, but it supplements rather than replaces the deterministic phase.
- Residual limitation: 10-second channel timeouts do not bound a synchronous `JoinHandle::join()` if a worker were indefinitely blocked in an OS/native call. Do not claim a hard wall-clock bound for all failure modes. Native junction behavior and `NtCreateFile`/`OBJ_DONT_REPARSE` compatibility still require independent Windows-native review.
- This test exercises an intermediate junction present before the capture path opens it. It does not establish universal Windows filesystem/reparse semantics, atomic file-content snapshots, or production security acceptance.

### Exact-head CI and ancestry

- Exact PR-head `96d7a24...`: no `pull_request`, `push`, or `workflow_dispatch` runs; combined status has no contexts.
- Source commit `b166518...`: no `pull_request`, `push`, or `workflow_dispatch` runs; combined status has no contexts. Historical passing runs #47470314309/#47470314314 are attached to earlier source/docs heads and do not validate the setup-failure or cleanup-retry changes.
- Compare to live parent branch `test/macos-intermediate-directory-swap-race`: **11 ahead / 12 behind**, diverged at `459c3f723a88da3fd34f858233ef50bff50f44d7`. PR #57 metadata reports `mergeable=false`.
- Compare to `main`: **156 ahead / 146 behind**, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. These REST counts are not a resolved-tree or ordered-parent audit.
- Formal review submissions: 0; inline review threads: 0. Owner-authored comments are not independent Windows-native approval.

**Disposition:** scoped current-head source review complete; exact-head CI is **UNVERIFIED**; independent Windows-native review and Git-enabled parent/resolved-tree reconciliation remain blocking. Keep PR #57 open/draft and non-mergeable. Do not merge, retarget, rebase, force-update, close or delete branches based on this review.
