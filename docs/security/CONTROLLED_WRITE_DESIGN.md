
## Platform research notes (initial, documentation-backed)

These notes are an initial evidence pass, not a finalized implementation decision. The research must be validated against the actual Rust crate/platform support matrix and filesystem behavior before implementation.


### Linux — candidate approach, not yet selected

- Linux `openat2()` offers path-resolution controls including `RESOLVE_BENEATH`, `RESOLVE_IN_ROOT`, `RESOLVE_NO_MAGICLINKS`, and `RESOLVE_NO_SYMLINKS`. These are designed for restricting untrusted path resolution; no single flag should be treated as the complete workspace boundary.
- `RESOLVE_NO_SYMLINKS` rejects symlink traversal across path components and implies `RESOLVE_NO_MAGICLINKS`; the implementation should still explicitly consider magic-link behavior and supported kernel versions.
- Directory-fd-relative operations should be considered to reduce dependence on ambient current-directory state.
- `rename()` replacement semantics are documented as atomic with respect to the destination name on Linux, but atomic namespace replacement is not equivalent to durable data or race-free authorization. Durability requires separate flush policy and filesystem consideration.
- Candidate Linux primitives: `openat2`, `O_NOFOLLOW`, `fstat` identity/type checks, and `renameat2` where its flags are appropriate. Kernel/filesystem support and safe fallback policy remain to be decided.

References:
- https://man7.org/linux/man-pages/man2/openat2.2.html
- https://man7.org/linux/man-pages/man2/rename.2.html

### Windows — candidate approach, not yet selected

- Windows reparse points include symbolic links and other filesystem redirection mechanisms; a safe path policy must inspect reparse-point attributes and handle behavior rather than just normalize strings.
- Microsoft documents `FILE_FLAG_OPEN_REPARSE_POINT` / `FILE_FLAG_OPEN_REPARSE_POINT` behavior through `CreateFile`, allowing the caller to open the reparse point itself rather than following normal processing. This is a building block, not a complete traversal defense.
- `ReplaceFile` is a candidate replacement primitive and Microsoft documents preservation of original-file attributes such as creation time, ACLs, and encryption attributes. The desired metadata policy must be explicit; blindly preserving metadata may also preserve unwanted properties.
- File identity, sharing modes, directory-handle traversal, and race behavior require additional research and dedicated Windows tests before a design decision.

References:
- https://learn.microsoft.com/windows/win32/fileio/reparse-point-operations
- https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew
- https://learn.microsoft.com/windows/win32/fileio/moving-and-replacing-files

### macOS — candidate approach, not yet selected

- Apple's Secure Coding guidance recommends exclusive temporary-file creation using `O_CREAT` and `O_EXCL`, followed by descriptor-based operations.
- The guidance also describes using `O_NOFOLLOW` when opening existing files and checking descriptor-based metadata such as ownership, type, and permissions.
- These references provide useful building blocks, but they do not establish a complete directory-relative, atomic replace, durability, or TOCTOU strategy for LOCO Agent. Those details require focused research and tests.

References:
- https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html
- https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/open.2.html

### Research status and guardrails

Linux has a stronger initial candidate set of path-resolution controls documented in the sources above. Windows and macOS references identify useful reparse/no-follow and exclusive-creation primitives but do not yet justify choosing an end-to-end write design. Do not claim identical guarantees across platforms. Next research should compare exact handle-relative traversal, file identity, atomic create/replace, flush/durability, filesystem support, and failure semantics before implementation.


## Current-head review — PR #42 atomic replacement snapshot stress test — 2026-12-06

Reviewed PR #42 at exact head 12354f7e0cbc2a941f93fe3987f9276625b6712d. Its one-file diff adds a Linux snapshot-adapter test that writes two complete payload variants to a replacement path and atomically renames each over target.txt while the test thread attempts captures.

### Findings
- Each successful capture is checked against exactly one of the two complete payloads, its declared byte length is compared with the returned bytes, and validate_snapshot_payload verifies the snapshot digest/contract. These are useful integrity assertions for successful captures.
- Acquisition failures are ignored under contention, and this PR has no assertion that any capture succeeds. PR #43 adds a successful_captures > 0 assertion to close that all-fail test-oracle gap.
- **Remaining synchronization gap inherited by PR #43:** the shared-start Barrier only releases the writer and reader together. It does not prove a capture invocation (or a successful capture) overlaps the writer's 100 rename operations. The writer may complete before the reader is scheduled; then captures can inspect only the final stable file. PR #43's success counter does not solve this overlap gap.
- No production snapshot defect is established by this test review. The issue is that the test name/description overstates the race condition it guarantees to exercise.
- Required correction: deterministic phase coordination or a test-only seam that holds a capture in flight while the writer performs a replacement, then asserts the overlap and complete-payload result. A sleep, longer loop or start barrier alone is not deterministic.

### Validation and ancestry
- Exact-head Contract Validation #44249633300 and Rust Core Tests #44249633226 passed. Rust Core Tests passed macOS, Windows and Ubuntu. The Ubuntu job #134616847501 reports the stress test passed and the suite result was 90 passed, 0 failed, 0 ignored. Passing CI does not prove that writer/capture overlap occurred.
- PR #42 is one commit ahead / zero behind its declared parent PR #41 head 1c57f24a236ef945076060dd440d7841abdf360c; merge base equals declared base. PR #41 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; this does not close the test-oracle gap or constitute independent security approval.

### Disposition
Keep PR #42 open/draft pending deterministic overlap proof and independent review. PR #43 improves the no-success case but inherits the same overlap gap. No production adapter behavior changed and no privileged capability is enabled.


## Current-head review refresh — PR #42 atomic replacement stress test — 2026-12-15

- Re-fetched PR #42 at current head `461fde34878570099e4d1016b59ae29b50475c24`; the source blob is `35ddc5706d40c581d2360e85327df820cdf7b8d5`.
- Re-reviewed the stress test: a shared-start `Barrier` releases a writer performing 100 temp-file/rename replacements and a reader performing 100 captures. Every successful capture must equal one of the two complete known payloads and pass length/digest validation.
- The test still permits all capture attempts to fail, and the barrier does not prove that any capture invocation overlaps an active rename. The writer may finish before the reader is scheduled. This is a test-oracle limitation, not a demonstrated production defect. PR #43's child adds the success assertion and a separate deterministic in-flight replacement test; do not attribute child-only assertions to PR #42 itself.
- Exact current-head Contract Validation run **47621617408: SUCCESS**; Rust Core Tests run **47621617445: SUCCESS**, all three jobs (Windows, macOS, Ubuntu) successful.
- PR #42 compared with live PR #41 head `899c1fda352d3e478c064b9fc357449cd82293a5` is **2 ahead / 4 behind**, diverged at `1c57f24a236ef945076060dd440d7841abdf360c`. GitHub reports PR #42 open/draft/non-mergeable; no formal reviews or inline threads exist.
- No production code changes in this test-only PR. Keep the stress test's scheduling limitation explicit.

**Disposition:** Current source/test head and CI reviewed; no new production defect identified. The parent test alone does not prove deterministic overlap and remains unreconciled with current PR #41. Keep draft/open pending resolved-tree and independent review.


## Current-live-head review refresh — PR #42 atomic replacement stress test — 2026-12-15

- Re-fetched PR #42 at docs-inclusive head `d52957368f31ba132ac173b3b683c119aaf38710`. The Linux adapter source blob remains `35ddc5706d40c581d2360e85327df820cdf7b8d5`; the latest commit is documentation-only. The source test reviewed below is unchanged from source head `461fde34878570099e4d1016b59ae29b50475c24`.
- Re-reviewed `captures_consistent_payload_during_atomic_path_replacement_stress`: a shared-start `Barrier` releases the writer's 100 temp-file/rename replacements and the reader's 100 capture attempts. Every successful capture is constrained to one of the two complete payloads, checks byte length, and validates the snapshot digest.
- **The test still has two oracle gaps:** it allows every capture attempt to fail without failing the test, and the barrier does not establish that a capture is in flight while a rename occurs. The writer may finish before the reader is scheduled. This is a test-coverage/synchronization limitation, not evidence of a production snapshot defect. PR #43's child-only success counter and channel-coordinated test must not be attributed to PR #42.
- Exact source-head Contract Validation `47621617408` and Rust Core Tests `47621617445` passed on Windows, macOS and Ubuntu. The current docs-inclusive head `d529573...` has no pull_request workflow runs or combined status contexts; do not claim fresh exact-head CI for that documentation commit.
- Compare with declared base `1c57f24a236ef945076060dd440d7841abdf360c`: **3 ahead / 0 behind**, clean base. Compare with current PR #41 head `899c1fda352d3e478c064b9fc357449cd82293a5`: **3 ahead / 4 behind**, diverged at `1c57f24...`. PR #42 remains open/draft/non-mergeable; formal review submissions and inline threads are empty.
- PR #43 currently declares base `461fde34878570099e4d1016b59ae29b50475c24`, not PR #42's latest docs-inclusive head `d529573...`. Its compare against that older base is 20 ahead / 0 behind; comparing its head with current PR #42 shows 20 ahead / 1 behind and a merge base at `461fde3...`. Therefore the PR #40–#43 stack is not a clean ordered parent chain at the current live heads. The #42 documentation-only commit is not inherited by #43, and #40/#41 review-document commits are also divergent. Preserve these documents during any later Git-enabled reconciliation.
- **Disposition:** no new direct production defect confirmed. Keep #42 draft/open. The shared-start stress test is supplemental only; it does not prove a rename overlaps capture. Require deterministic overlap proof (the child #43 currently contains a stronger test), exact-head CI for docs-inclusive heads or verified source-tree equivalence, Git-enabled unique-commit/ordered-parent/resolved-tree audit, and independent Linux security review before integration. No branch/PR state or production capability was changed.
