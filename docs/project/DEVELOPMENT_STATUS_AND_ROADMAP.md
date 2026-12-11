# LOCO Agent — Development Status, Architecture, and Roadmap

**Status snapshot:** 2026-12-05  
**Repository:** https://github.com/Veeresh-11/Loco-Agent  
**Pull requests:** https://github.com/Veeresh-11/Loco-Agent/pulls  
**Actions:** https://github.com/Veeresh-11/Loco-Agent/actions  
**Latest validated implementation in this follow-up:** PR #77 exact-head Rust Core Tests (Ubuntu, macOS, Windows) and Contract Validation passed on 2026-11-24 at `cfe0510ea6deff4f74476b622ceffd9d5d6da82b`. PR #78 is a documentation-only follow-up. At the reviewed PR #78 head `03b2c21bb729049eadf05d14f3883dac0010b05f`, GitGuardian Security Checks succeeded; no Rust Core Tests or Contract Validation run was associated with this documentation-only PR. Recheck GitHub for the latest docs head. Do not attribute PR #77's CI to PR #78.  
**Current follow-up branch:** `docs/macos-volume-boundary-validation` (PR #78, stacked on PR #77)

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

**Live pull-request census (2026-12-05):** GitHub returned 186 pull requests across two pages: 166 open (161 drafts), 20 closed, of which 12 are merged. These are live PR-state counts, not branch-review completion metrics. The PR stack is dependent: later PRs use earlier branches as their base, so PR counts do not represent independent changes.

The current `main` branch remains the original TypeScript VS Code extension baseline. The branch under this document's review is PR #78, based on `security/macos-firmlink-volume-identity` (PR #77's head). No merge of this documentation branch is authorized by its clean base comparison or by PR #77's CI.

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

## 5. Current follow-up task: native API findings and Windows file identity hardening

Native review: [PR #61 — native filesystem API review](https://github.com/Veeresh-11/Loco-Agent/pull/61) (open, draft)  
Linux hardening: [PR #62 — reject short snapshot reads](https://github.com/Veeresh-11/Loco-Agent/pull/62) (open, draft)  
Current top branch: `fix/linux-snapshot-exact-read-length`, stacked on PR #61.

PR #61 records the source-level review findings in [NATIVE_FILESYSTEM_API_REVIEW.md](../security/NATIVE_FILESYSTEM_API_REVIEW.md). PR #62 implements exact Linux captured-length equality with deterministic exact, short, and over-length tests. PR #63 implements strict descendant mount rejection with `RESOLVE_NO_XDEV`. PR #64 adds the Windows x64 ABI gate; PR #65 adds pre-existing sharing-conflict coverage; PR #66 upgrades handle-derived Windows identity to `FILE_ID_INFO`; PR #67 adds an NTFS-only Windows filesystem allowlist. These checks do not provide atomic content snapshots or durable approval identity by themselves.

**Still open:** privileged Linux mount/bind-mount execution, Windows real secondary-volume mount-point tests, independent Windows SDK/FFI review, approval freshness/digest binding, native macOS filesystem/mount validation, and additional Windows filesystem validation before any allowlist expansion beyond NTFS. No production approval/write/execution path is added.

PR #60 Contract Validation passed (run `45178926525`); its Rust run `45178926550` had Ubuntu and Windows success while macOS remained queued at the last check. PR #61 and #62 are documentation/code follow-ups respectively; #62 CI is pending for its exact head.

### PR #67 — Windows NTFS-only filesystem admission (in progress)

PR #67 is stacked on #66. Trusted-root acquisition now queries the actual filesystem name with `GetVolumeInformationW` and admits only NTFS, in addition to the existing fixed-volume and canonical volume-GUID checks. ReFS, FAT/exFAT, unknown filesystems, and query failures fail closed. A Windows-native test asserts the CI temp volume is NTFS and admitted. This is not validation of other filesystem types; the allowlist must remain NTFS until each additional filesystem has its own native adversarial test matrix.

### PR #66 — Windows 128-bit handle-derived file identity (in progress; exact-head CI pending)

PR #66 is stacked on #65. It uses `GetFileInformationByHandleEx(FileIdInfo)` to obtain a 64-bit volume serial and 128-bit file ID from each opened handle, with compile-time x64 layout assertions. There is no fallback to the legacy 32-bit serial/64-bit index; filesystems that cannot provide `FileIdInfo` fail closed. A Windows-native test checks identity stability for repeated opens and distinction between separate files. Microsoft documents the FileIdInfo class as unsupported before Windows 8 / Windows Server 2012; older Windows versions and filesystems without this capability fail closed. This is not a globally durable approval identifier: approvals still need fresh handle reacquisition and content-digest verification at enforcement time.

### PR #65 — Windows pre-existing share-conflict test (Contract Validation passed; Rust matrix pending)

PR #65 is stacked on #64. It adds a Windows-native contention test that opens a target file first with write access and no share permissions, then verifies snapshot acquisition fails closed. This complements the existing tests proving that an acquired snapshot handle blocks later writes and renames. The test does not introduce a retry or weaker sharing fallback.

### PR #64 — Windows x64 native FFI ABI gate (exact-head CI passed: Ubuntu, Windows, macOS; Contract Validation passed)

PR #64 is stacked on #63. It adds compile-time size/alignment/offset assertions for the manually declared Windows native structures and makes the supported Windows target explicit: x86_64 only. This prevents accidental compilation on unreviewed x86/ARM64 targets. The assertions do not replace independent SDK-header review or runtime testing; Windows FFI remains a merge gate.

### PR #63 — Linux strict descendant mount boundary (exact-head CI passed: Ubuntu, Windows, macOS; Contract Validation passed)

PR #63 is stacked on #62 and chooses the strict F-01 policy: descendant `openat2` resolution sets `RESOLVE_NO_XDEV`, rejecting mount and bind-mount crossings below the retained workspace root. Root acquisition does not set this flag, so a workspace rooted on a separate mounted filesystem remains admissible. This intentionally disallows nested bind-mounted dependency/source trees. A Linux test attempts a real bind mount and asserts fail-closed capture when privileges are available; hosted unprivileged CI may skip that privileged assertion. A privileged Linux VM must still execute bind-mount and distinct-filesystem mount tests before native coverage is claimed.

CI status at this update: PR #62 exact-head Rust Core Tests and Contract Validation passed; PR #63 exact-head Rust matrix and Contract Validation passed; PR #64 exact-head Rust matrix and Contract Validation passed. PR #65 Contract Validation passed and Ubuntu/Windows Rust jobs passed, while macOS was queued. PR #66 checks are pending/being created for its latest head; recheck the exact SHA before claiming success.

## 6. Roadmap and remaining work

Recommended order; keep each item in a coherent, reviewable PR.

### A. Complete platform snapshot adversarial coverage

- Linux: PR #62 adds an exact captured-byte-length check; PR #63 rejects all descendant mount and bind-mount crossings with `RESOLVE_NO_XDEV`. A privileged Linux VM must still execute real bind-mount and distinct-filesystem mount tests. Keep openat2 no-fallback behavior.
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


## Follow-up update — 2026-11-23: macOS filesystem admission

PR #67 exact-head commit `468a248f26b3a4c8c989739caa570db1ba7bf285` has now completed successfully: Rust Core Tests run `45182767243` passed on Ubuntu, Windows, and macOS; Contract Validation run `45182767334` passed. The Windows runner executed the NTFS admission test. This validates only the hosted Windows NTFS environment, not ReFS or other filesystems.

The next macOS hardening change is being developed on `security/macos-apfs-filesystem-admission`, stacked on #67. The adapter queries filesystem type from the retained workspace-root descriptor using `fstatfs` and admits only `apfs`. A macOS-native test asserts that the CI temporary workspace is APFS and that the adapter admits it. Unsupported filesystem names and query errors fail closed. Descendant `st_dev` checks remain in place to reject cross-device traversal.

This is an explicit APFS-only baseline, not a claim that HFS+, firmlinks, network/removable volumes, or every APFS mount arrangement has been validated. The exact-head macOS CI result must be checked before describing this change as tested. Next native validation remains: APFS volume/mount fixtures, firmlink behavior, and a supported/unsupported filesystem matrix where runners are available.


## Follow-up update — 2026-11-23: nested APFS mount-boundary test

PR #68 exact-head commit `b15e48ec836b7713e90d461f00d2010544265d44` passed Rust Core Tests on Ubuntu, Windows, and macOS (run `45184396095`) and Contract Validation (run `45184396003`).

PR #69 adds a macOS-only CI fixture that creates and mounts a separate APFS sparse disk image beneath a temporary workspace. A dedicated ignored native test verifies that both workspace and mounted volume report APFS, that their device identities differ, and that the macOS adapter rejects capture through the nested mount. The test is invoked explicitly by the macOS workflow after the ordinary cross-platform unit-test step. It is not silently skipped when the fixture is unavailable: fixture setup or the dedicated test fails the macOS job.

This exercises a distinct nested APFS volume on the hosted macOS runner. It does not prove firmlink semantics, HFS+ behavior, network/removable filesystem behavior, or all APFS mount configurations. The workflow's detach step is best-effort cleanup on the ephemeral runner; native results must be recorded from the exact PR head before claiming the mount assertion passed.


## Follow-up update — 2026-11-23: real Windows secondary-volume mountpoint

PR #69 exact-head commit `b9159e4f41f4338c0386022f293743e41b45c94a` passed Rust Core Tests (run `45185300748`) on Ubuntu, Windows, and macOS. On macOS, the APFS sparse-image fixture mounted successfully, the ordinary test suite passed, the dedicated nested-volume boundary test passed, and the detach step completed. Contract Validation run `45185300723` passed.

PR #70 adds a Windows-only CI fixture using DiskPart to create, attach, format as NTFS, and mount a secondary VHDX volume into an existing directory below the temporary workspace. The dedicated ignored native test verifies that the workspace and mounted path resolve to different volume-GUID roots, confirms the secondary volume is NTFS and independently admitted as a root, then requires the workspace adapter to reject traversal through the nested volume mountpoint. The test is explicitly invoked on Windows and must not be silently skipped.

This closes the gap between existing junction/reparse tests and a real secondary-volume directory mount fixture on the hosted Windows runner, if exact-head CI passes. It does not prove behavior for ReFS/FAT/exFAT, removable/network volumes, or every third-party filesystem/filter driver. The NTFS-only allowlist remains unchanged.


## Follow-up update — 2026-11-23: real mount-boundary CI evidence

PR #70 implementation head `f07175b81f7e6c0526f08c829adb18b6db22dc43` passed Rust Core Tests run `45186946850` on all three platforms and Contract Validation run `45186946764`. The Windows runner created a secondary NTFS VHDX, mounted it beneath the workspace, executed the dedicated traversal-rejection test successfully, detached the VHDX, and removed the mountpoint.

PR #71 implementation head `dc5f51419261011d4971076693457bcec7562e17` passed Rust Core Tests run `45187459253` on Ubuntu, Windows, and macOS and Contract Validation run `45187459247`. The Ubuntu runner created a real same-device bind mount; the explicit non-skipping test passed and cleanup detached it.

PR #72 implementation head `b6d17385bedc767dd940f5a4347b62151a29f7b9` passed Rust Core Tests run `45187940996` on Ubuntu, Windows, and macOS and Contract Validation run `45187941018`. The Ubuntu runner created both a same-device bind mount and a distinct-device ext4 loop mount. Both dedicated boundary tests passed and both fixtures were detached. The matrix also reran the Windows NTFS and macOS APFS mount tests successfully.

These results establish hosted-runner coverage for the specific NTFS, APFS, Linux bind-mount, and Linux ext4 loop-mount fixtures. They do not generalize to every filesystem, OS release, mount namespace, storage driver, firmlink, or network/removable volume.


## Follow-up update — 2026-11-23: macOS firmlink boundary investigation

PR #73 explored detecting the hosted runner's `/Users` System-to-Data mapping through parent-entry metadata. The intended `SF_FIRMLINK` check did **not** pass its native acceptance test. On the hosted macOS runner, `getattrlistbulk` returned `ATTR_CMN_FLAGS = 0x00100000` (`SF_NOUNLINK`) for the mapped entries, rather than the documented `SF_FIRMLINK = 0x00800000`. Do not reinterpret `SF_NOUNLINK`, the `sunlnk` display marker, or a pathname map as equivalent authorization evidence.

The current PR #73 head `eb0928ff1519b6c3606823ff41433fbc8ecf2004` does **not** implement a parent-entry `SF_FIRMLINK` check and does not contain a firmlink-specific rejection test. It adds native diagnostics and explicitly disclaims firmlink containment. Its successful exact-head CI (Rust Core Tests #45320296367; Contract Validation #45320296469) exercises the nested APFS volume-mount test, not firmlink rejection. Consequently, PR #73 must be described as diagnostic/research work, not an enforced firmlink security control. Issue #74 remains open; a documented supported signal or an explicitly unsupported/fail-closed platform boundary is still required.

## Follow-up status — 2026-11-24: macOS volume identity and exact-head CI

### PR #77 validation

PR #77 (`security/macos-firmlink-volume-identity`, based on PR #76) exact head `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` completed successfully:

- Rust Core Tests run [45322641807](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641807): Ubuntu, Windows, macOS all passed.
- Contract Validation run [45322641628](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641628): passed.
- GitGuardian Security Checks: passed on the exact head.
- macOS executed native firmlink metadata diagnostics, core tests, and the nested APFS mount-boundary test.
- Windows executed the real secondary NTFS volume mountpoint test.
- Ubuntu executed real same-device bind-mount and distinct ext4 mount-boundary tests.

The macOS adapter compares the handle-derived `f_fsid` of each opened descendant with the retained workspace-root identity, in addition to the existing `st_dev` checks. This is scoped to cross-volume traversal. The hosted runner's metadata APIs still return `SF_NOUNLINK`, not `SF_FIRMLINK`, for the mapped paths; same-volume firmlink detection remains unresolved. Do not describe this as universal firmlink protection.

### Current PR stack and next milestones

At this historical snapshot, development had reached PR #77; note that #74 is an issue, not a pull request, and this range is not an open-PR count. Consult the live GitHub inventory for current PR states. PR #77's CI success does not complete the overall security milestone or authorize merging the stack. Keep the PRs open/draft while the following work remains:

1. Obtain independent review of cross-platform filesystem acquisition and native FFI assumptions.
2. Complete authenticated approval evidence, trusted-time handling, atomic single-use consumption, and immediate target freshness revalidation.
3. Implement controlled Rust writes and recovery semantics; do not let TypeScript/Python bypass Rust.
4. Extract the Python AI service as proposal-only and add mock-provider, timeout, cancellation, and bounded-payload tests.
5. Implement the TypeScript bridge, lifecycle/error handling, structured proposal/approval UX, and end-to-end integration tests.
6. Complete adversarial integration, packaging, clean-machine installation, rollback, and release review.
7. Resolve or explicitly retain the limitation for same-volume firmlink identification; do not close issue #74 merely because cross-volume identity checks pass.

PR #78 (`docs/macos-volume-boundary-validation`) is open and draft, based on the validated PR #77 head. At the reviewed PR #78 head `03b2c21bb729049eadf05d14f3883dac0010b05f`, GitGuardian Security Checks succeeded; no Rust Core Tests or Contract Validation run was associated with this documentation-only PR. Recheck GitHub for the latest docs head. PR #77's successful exact-head validation is inherited context for the documented implementation, not CI evidence for PR #78. The working TypeScript extension on `main` remains the product baseline; no stacked security PR has been merged into `main`.



## Documentation review — PR #78 (2026-12-05)

PR #78 is a documentation-only follow-up with three changed files: this roadmap, `docs/security/MACOS_SNAPSHOT_ADAPTER.md`, and `docs/security/NATIVE_FILESYSTEM_API_REVIEW.md`. The review checked the claims against PR #77's implementation diff and exact-head workflow/check metadata.

- PR #77 implementation head `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` is the actual code-validation head. Rust Core Tests run [45322641807](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641807) completed successfully with Ubuntu, macOS, and Windows Cargo test jobs; Contract Validation run [45322641628](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641628) passed; GitGuardian passed on that same SHA.
- The PR #77 code uses an opaque fixed-width copy of Darwin's `f_fsid` from `fstatfs`, captures the retained root's identity, and checks each opened descendant directory and final file against it in addition to `st_dev`. Its macOS tests assert distinct identities for a nested APFS volume and for the hosted System/Data `/` versus `/Users` case, while preserving production root admission rules.
- This is a **cross-volume identity boundary**, not a universal firmlink detector. The hosted runner's `ATTR_CMN_FLAGS` observation remains `SF_NOUNLINK`, not documented `SF_FIRMLINK`; same-volume firmlink detection and other OS/filesystem layouts remain unresolved. Do not elevate path maps, `sunlnk`, or `SF_NOUNLINK` into authorization signals.
- At the reviewed PR #78 head `03b2c21bb729049eadf05d14f3883dac0010b05f`, GitGuardian Security Checks succeeded; no Rust Core Tests or Contract Validation run was associated with this documentation-only PR. PR #77's earlier CI is evidence for its code head only, not a validation run for this docs branch. Recheck GitHub for the latest docs head.
- PR #78 is open/draft, eight commits ahead and zero behind its declared base `security/macos-firmlink-volume-identity`; the merge base equals PR #77 head `cfe0510ea6deff4f74476b622ceffd9d5d6da82b`. GitHub's mergeability field is currently unknown after the latest documentation commits. Keep draft/open pending review of the complete dependent stack; no runtime code changed here.

The review confirms the narrow volume-identity claim and exact-head evidence, while preserving the explicit same-volume firmlink limitation and broader production-readiness gates.


## PR #78 exact-current-head documentation review refresh — 2026-12-11

- Reviewed current documentation head `f33e6bcf9a5f7bc17625afec2544b25c1e82ce73` and all three changed documentation files against PR #77's source and exact-head checks.
- The documentation accurately describes PR #77's handle-derived `f_fsid` cross-volume boundary and its limitations. It does not claim universal or same-volume firmlink detection, and it does not treat `SF_NOUNLINK`, `sunlnk`, or pathname maps as authorization evidence.
- PR #77 code evidence remains attached to source head `cfe0510ea6deff4f74476b622ceffd9d5d6da82b`: Rust Core Tests #45322641807 passed Ubuntu, Windows and macOS; Contract Validation #45322641628 passed; GitGuardian check #138204577101 passed. These are implementation checks for PR #77, not CI for this documentation branch.
- PR #78 current head `f33e6bcf9a5f7bc17625afec2544b25c1e82ce73` has GitGuardian check #145644539925 successful. Exact-head workflow lookup has no Rust Core Tests or Contract Validation runs; do not carry the PR #77 runtime CI over to PR #78.
- PR #78 declares base `security/macos-firmlink-volume-identity` at `cfe0510ea6deff4f74476b622ceffd9d5d6da82b`; live base head is `dffc43b7f592c68ed3299a0ba91c7cf7ceaabccd`. Compare live base -> PR #78: 17 ahead / 2 behind, diverged at `cfe0510...`; GitHub reports non-mergeable. Git-enabled ordered-parent/resolved-tree reconciliation remains required.
- Formal review comment ID `6301646409`. No blocking factual inconsistency found in the documentation-only change. This is not independent security approval of PR #77 or the wider adapter stack. Keep PR #78 open/draft; no runtime code changes or merge/close/history operations.