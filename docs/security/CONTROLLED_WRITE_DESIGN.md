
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


## Current-head review — PR #41 Linux snapshot metadata comparison tests — 2026-12-06

Reviewed PR #41 at exact head 1c57f24a236ef945076060dd440d7841abdf360c. The one-file diff extracts the existing before/after metadata predicate into metadata_matches and adds two unit tests.

### Source review
- The helper compares device, inode, file length, link count, mtime seconds/nanoseconds and ctime seconds/nanoseconds. The production capture path calls it after the bounded descriptor read and fails with AcquisitionFailed when any compared field differs.
- The changed-content test writes a longer payload and confirms metadata_matches returns false. The unchanged-file test obtains metadata twice without mutation and confirms true.
- No production behavior change is intended beyond extracting the existing predicate; no defect was found in the narrow refactor.
- Coverage limitation: the mutation test deterministically exercises the length mismatch, but does not independently prove the mtime/ctime-only branches or same-length in-place mutation detection. This is non-blocking for this refactor because the predicate includes those timestamp fields and the code explicitly documents metadata checks as best-effort, not an atomic snapshot guarantee. A follow-up may add a same-length write test with a filesystem-supported timestamp-resolution assumption or a test seam for synthetic metadata.
- The metadata comparison is not an atomic snapshot primitive and must not be represented as one. Captured-byte digest/contract validation remains the content-integrity check for the bytes actually read.

### Validation and ancestry
- Exact-head Contract Validation #44249401474 and Rust Core Tests #44249401424 passed. Rust matrix jobs for Ubuntu, macOS and Windows all completed successfully. Ubuntu job #134616096635 logs both metadata_comparison_detects_content_change and metadata_comparison_accepts_unchanged_file as passing; suite result 89 passed, 0 failed, 0 ignored.
- PR #41 is one commit ahead / zero behind declared parent PR #40 head 450f2968af7294a8d8f2e8a92cd2779aede630db; merge base equals declared base. PR #40 remains open/draft.
- No formal review submissions or inline review threads were present. GitHub reports mergeable=true; this is not independent security approval.

### Disposition
Scoped source review complete; no blocking defect found. Keep PR #41 open/draft pending independent review and full branch ancestry review. Preserve the best-effort/non-atomic metadata limitation. No production privilege is added.


## PR #41 exact-live-head revalidation — 2026-12-06

Re-fetched PR #41 at current head `cc65add2c8c72990281c015666368f8a2cbaaefa`. Exact-current-head Contract Validation [#47621672736](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621672736) and Rust Core Tests [#47621672742](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621672742) both completed successfully on this exact SHA.

Compare against PR #41's declared base SHA `450f2968af7294a8d8f2e8a92cd2779aede630db`: 2 ahead / 0 behind with a clean common base. The current PR #40 branch has a documentation-only descendant, so comparing PR #41 to that newer head shows divergence; the declared base remains the correct ancestry reference. GitHub PR metadata currently reports `mergeable=false`; PR #41 remains draft/open, with no independent review submission.

The test refactor preserves the production metadata predicate and adds deterministic unchanged-file and changed-length tests. The mutation test exercises the length mismatch, not each timestamp-only comparison or a same-length write. This is a coverage limitation, not a defect in the refactor; the production predicate still compares device/inode/length/link count and mtime/ctime at second and nanosecond precision. Metadata checks remain best-effort and do not provide an atomic snapshot.



## PR #41 current-live-head review — metadata comparison test refactor — 2026-12-07

- Re-fetched PR #41 at current branch head `a99de41cb20fc3ff0b9478476649d2d36d11deef`. Its source/test head is `cc65add2c8c72990281c015666368f8a2cbaaefa`; the current head is one documentation-only commit ahead (only this design document changed).
- Reviewed the unique code delta: `metadata_matches` extracts the existing descriptor metadata comparison (device, inode, length, link count, mtime seconds/nanoseconds and ctime seconds/nanoseconds) and the production capture path fails closed when the predicate returns false.
- The new changed-content test writes a different-length payload and deterministically exercises the length mismatch; the unchanged-file test verifies the positive predicate path. No production semantics are intentionally changed by the refactor.
- **Scoped result:** no blocking defect found. Coverage remains limited: these tests do not independently exercise timestamp-only mismatches or same-length in-place mutation. This is a test-coverage limitation, not evidence that metadata checks are atomic. Keep the explicit best-effort/non-atomic boundary.
- Exact source/test-head Contract Validation [#47621672736](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621672736) and Rust Core Tests [#47621672742](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621672742) passed; the Rust matrix passed Ubuntu, macOS and Windows. The current `a99de41...` head is a documentation-only commit after the tested code head.
- Compared with PR #41's declared base `450f2968af7294a8d8f2e8a92cd2779aede630db`: 3 ahead / 0 behind, clean merge base. Compared with current PR #40 head `6212b7509463dcd9d665667cb69b5b6ff97c62d4`: 3 ahead / 4 behind, diverged at `450f296...`. The latter is material stack drift because PR #40 has advanced with documentation commits; preserve both branches' review records when reconciling.
- PR #41 remains open/draft and GitHub reports mergeable=false. No formal review submissions or inline threads exist. Keep it draft/open pending safe stack reconciliation and independent review; no privileged capability is enabled.


## Current-head review refresh — PR #41 Linux snapshot metadata predicate tests — 2026-12-15

- Live PR #41 head: `3358b6d5c315efbb347ea62b62ea83945b399642`. Compared with previously reviewed source/test head `cc65add2c8c72990281c015666368f8a2cbaaefa`, it is 2 commits ahead / 0 behind and changes only this documentation file; the source/test blob remains unchanged.
- Re-reviewed `metadata_matches`: it compares device, inode, length, link count, mtime seconds/nanoseconds and ctime seconds/nanoseconds. The production path calls it after the bounded read and fails closed on mismatch.
- The changed-content regression deterministically exercises a length mismatch; the unchanged-file regression exercises the positive path. The tests do not independently exercise timestamp-only differences or same-length in-place mutation. This remains a documented coverage limitation, not proof that the predicate is atomic.
- Exact source/test-head Contract Validation #47621672736 and Rust Core Tests #47621672742 passed on `cc65add...`; current docs-inclusive head `3358b6d...` has no separate pull_request workflow run or combined status contexts. No new source/test change followed the tested code head.
- Current PR #40 head is `6212b7509463dcd9d665667cb69b5b6ff97c62d4`; PR #41 versus that live parent is **4 ahead / 4 behind**, diverged at `450f2968af7294a8d8f2e8a92cd2779aede630db`. GitHub reports PR #41 open/draft/non-mergeable. No formal review submissions or inline threads exist.
- Keep the best-effort/non-atomic limitation explicit. The PR #41 test branch is not a proven resolved descendant of the current PR #40 head; preserve both unique changes in a Git-enabled ordered-parent/resolved-tree audit before integration.

**Disposition:** Scoped source/test review remains valid, with no new direct defect found. Current docs-only delta reviewed; exact docs-head CI and parent-stack reconciliation remain outstanding. No privileged filesystem operation is enabled.


## Current-head review — PR #41 metadata predicate test refactor — 2026-12-15

- Re-fetched PR #41 at docs-inclusive head `899c1fda352d3e478c064b9fc357449cd82293a5`; the source/test implementation remains the previously reviewed `cc65add2c8c72990281c015666368f8a2cbaaefa` (the current head's additional changes are documentation-only).
- Reviewed the complete current PR patch. The production refactor extracts `metadata_matches`, comparing device, inode, length, link count, mtime seconds/nanoseconds and ctime seconds/nanoseconds, then rejects capture when the same opened descriptor's before/after metadata differs. The helper is Linux-gated and is used by the Linux adapter.
- The changed-content test writes a longer payload and deterministically exercises the length mismatch; the unchanged-file test covers the positive predicate path. They do not separately exercise timestamp-only mismatches or same-length in-place writes. This is a coverage limitation; do not claim the tests prove detection of every mutation.
- The metadata predicate remains best-effort and non-atomic. A captured-byte digest identifies the returned bytes but does not prove those bytes were one atomic filesystem version. This PR adds no write or privileged capability.
- Exact source/test-head Contract Validation **47621672736: SUCCESS** and Rust Core Tests **47621672742: SUCCESS**. The Rust test jobs all passed: Ubuntu, Windows and macOS. Current docs-inclusive head `899c1fda...` has no separate workflow runs; no source/test code changed after the tested source head.
- Compared with declared base `450f2968af7294a8d8f2e8a92cd2779aede630db`: **5 ahead / 0 behind**, clean merge base. Compared with live PR #40 head `6413aa0fdac384d5a921947d3d6979cf4f6e7926`: **5 ahead / 5 behind**, diverged at `450f296...`. Compared with live PR #42 head `aa677448f6230be2819d7a2578079b619667c143`: **4 ahead / 4 behind**, diverged at `1c57f24...`. These REST comparisons do not prove an ordered resolved tree.
- Formal review submissions: 0; inline review threads: 0. GitHub reports PR #41 open/draft/non-mergeable. No independent Linux security review is recorded.

**Disposition:** scoped source/test review complete; no new direct defect confirmed. Keep PR #41 open/draft. Preserve the test-coverage limitation and best-effort/non-atomic boundary. The PR #40–#43 stack still requires a Git-enabled ordered-parent, unique-commit and resolved-tree audit that preserves all distinct review-document addenda, followed by independent Linux security review. No merge, rebase, close or branch deletion is authorized by this review.
