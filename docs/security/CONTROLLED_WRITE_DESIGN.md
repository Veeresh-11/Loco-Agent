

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



## Current-head review — PR #40 Linux snapshot mutation detection — 2026-12-06

Reviewed PR #40 at exact head 450f2968af7294a8d8f2e8a92cd2779aede630db. The two-commit unique change modifies only core/loco-core/src/linux_snapshot_adapter.rs: retain the opened File after the bounded read and compare descriptor metadata before/after.

### Source review
- The adapter opens the target relative to the retained workspace root with openat2 and BENEATH | NO_SYMLINKS | NO_MAGICLINKS, requires a regular file, rejects link count other than one, enforces the minimum of request/global byte limits, and reads at most limit+1 bytes.
- After the bounded read it obtains metadata again from the same open file descriptor and fails closed if device, inode, length, link count, mtime seconds/nanoseconds or ctime seconds/nanoseconds differ.
- The change borrows the File mutably for take/read_to_end so the descriptor remains available for the post-read metadata query. This is a correct ownership/lifetime adjustment; no blocking defect was found in the scoped change.
- The implementation explicitly treats metadata comparison as best-effort and the captured-byte digest as authoritative. It does not provide an atomic snapshot: a same-length in-place mutation or metadata changes hidden by filesystem timestamp granularity/behavior may not be detected. Do not promote this predicate into a security proof of immutable content.
- Existing size/type/symlink/hard-link checks remain in place. No fallback path or write capability is added.

### Validation and ancestry
- Exact-head Contract Validation #44249187613 and Rust Core Tests #44249187547 completed successfully; Rust jobs for Ubuntu, macOS and Windows passed. The change is Linux-specific, and the test matrix still validates crate compilation/tests on all three OS runners.
- PR #40 is 2 commits ahead / 0 behind its declared parent PR #39 head 4e50bc372ba1c3ea27a525737da2712fe09e4118; merge base equals declared base. PR #39 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; no independent security approval is present.

### Disposition
Scoped production-source review complete; no blocking defect found. Keep PR #40 draft/open pending independent security review and full ancestry review. Preserve the explicit best-effort/non-atomic limitation. The later PR #41 adds unit tests for the metadata predicate; PRs #42/#43 add stress tests but their deterministic overlap proof remains outstanding. No privileged operation is enabled.



## PR #40 exact-live-head review correction — 2026-12-06

Revalidated PR #40 at live head `4273342bc1d4df70acd81b2b7384d14431ea9247`. Exact-head Contract Validation [#47621728976](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621728976) and Rust Core Tests [#47621728997](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621728997) both passed on this exact SHA.

The compare against the declared base `security/fifo-snapshot-rejection-test` at `4e50bc372ba1c3ea27a525737da2712fe09e4118` is **3 ahead / 0 behind**, not 2 ahead / 0 behind as stated in the earlier review paragraph. The merge base equals the declared base. GitHub PR metadata nevertheless currently reports `mergeable=false`; PR #40 remains draft/open and has no independent review submission.

Reconfirmed the source also rejects a pre-existing hard-link count other than one before reading, then compares device, inode, length, link count, mtime and ctime (including nanoseconds) after the bounded read. The earlier review's description of the one-line length change from PR #36 remains separate from this mutation-detection change.

The before/after metadata predicate is best-effort, not atomic. Same-length writes can escape detection if the filesystem does not expose a changed timestamp at the observed granularity, and a race can still occur around the observations. Captured-byte SHA-256 describes the bytes actually returned; it does not prove those bytes were one atomic filesystem version. No blocking defect was found in the scoped PR #40 change.




## PR #40 current-live-head review — Linux snapshot metadata mutation detection — 2026-12-07

- Re-fetched PR #40 and reviewed its current source head `72311f33204c9059c166547505c9cab12b39c867`. The current unique production change retains the opened `File` across the bounded read, then compares metadata from that same descriptor before accepting the captured bytes.
- The adapter continues to use the retained root handle and `openat2` with `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`; it rejects non-regular files and hard-linked targets, applies the request/global minimum byte cap, and reads at most limit+1 bytes.
- The post-read comparison rejects changes to device, inode, file length, link count, mtime seconds/nanoseconds and ctime seconds/nanoseconds. The mutable borrow used for `take(...).read_to_end(...)` preserves the `File` for the second metadata query.
- **Scoped result:** no new blocking defect found in this narrow implementation. The comparison is best-effort only. Same-length writes, timestamp granularity/semantics, metadata restoration by privileged actors, or a race around the observations mean it is not an atomic/immutable snapshot proof. The SHA-256 identifies the returned byte slice only.
- The source delta has no direct deterministic mutation regression test in this PR; PR #41 is the dedicated test child. Do not treat PR #41's tests as validation of this parent until its exact head, CI and ancestry are reviewed.
- The source/code head `4273342bc1d4df70acd81b2b7384d14431ea9247` passed exact-head Contract Validation [#47621728976](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621728976) and Rust Core Tests [#47621728997](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621728997) (Ubuntu/macOS/Windows). The current PR head `72311f33204c9059c166547505c9cab12b39c867` is one documentation-only commit ahead of that tested source head (`compare`: 1 ahead / 0 behind; only `docs/security/CONTROLLED_WRITE_DESIGN.md` changed). Thus the source change is CI-validated; the latest documentation commit itself has no separate run, and no source/test change occurred after the green code head.
- Compare against PR #40's declared base `4e50bc372ba1c3ea27a525737da2712fe09e4118`: 4 ahead / 0 behind, clean common base. Compared with PR #36's live head `7a0e9c90d009c36fa76dfb345ba1e1ad267bcfda`, this branch is 7 ahead / 2 behind and diverged at `3394e0d...`; the PR #36 ancestry/doc updates must be reconciled before integration. GitHub reports PR #40 open/draft, mergeable=false.
- No formal review submissions or inline threads exist. This is an implementation-author scoped review, not independent security approval. Keep PR #40 draft/open; no privileged operation is enabled.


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


## Current-head review — PR #43 snapshot replacement stress success assertion — 2026-12-06

Reviewed PR #43 at exact head 8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca. Its one-file diff adds a successful_captures counter and requires at least one successful capture after the 100-iteration capture loop.

### Result and finding
- The added assertion closes one narrow hole in parent PR #42: the stress test can no longer pass if every capture attempt fails under contention.
- Remaining test-coverage gap: the shared Barrier only releases the writer and reader at approximately the same start point. It does not prove the capture loop executes while the writer is still replacing the target. The writer can complete all 100 write/rename iterations before the reader is scheduled; the reader can then capture the final stable file, increment successful_captures and satisfy the new assertion. Therefore the test still does not establish that a successful capture occurred during active replacement.
- This is a test-oracle gap, not evidence of a production snapshot defect. The payload assertions still reject bytes other than the two complete known payloads, verify byte_length, and call validate_snapshot_payload for each successful capture.
- Recommended correction: introduce deterministic phase coordination (ideally a test-only capture seam around descriptor acquisition/read) so the test can prove the writer is actively replacing the path while a capture is in flight, then assert at least one successful capture in that overlap window. A longer loop, sleep or shared-start barrier alone is not sufficient proof.

### Exact-head validation and ancestry
- Exact PR head 8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca has Contract Validation #44249713422 and Rust Core Tests #44249713472 completed successfully. The Linux job #134617113898 reports the stress test passed; macOS and Windows matrix jobs also passed. Green CI proves the test passes, not that its synchronization guarantees actual overlap.
- PR #43 is one commit ahead / zero behind its declared parent PR #42 head 12354f7e0cbc2a941f93fe3987f9276625b6712d; merge base equals declared base. Parent PR #42 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports PR #43 mergeable=true, but this does not close the test-coverage finding or constitute independent security approval.

### Disposition
Keep PR #43 open/draft pending deterministic overlap proof and independent review. Do not treat successful_captures > 0 as proof of capture-during-replacement. No production adapter behavior changed and no privileged capability is enabled.



## Exact-head follow-up — PR #43 deterministic replacement overlap and PR #42 parent review — 2026-12-06

### PR #43 — \`security/snapshot-rename-race-assert-success\`

Reviewed the updated source at commit \`f63d7ee33a45a0f2d811b48e19e09ed8268bbcee\` (source blob \`0f932e371562fec149bd62521d4165947b0ae8d4\`).

- Added a private \`capture_with_after_open\` seam. The production \`WorkspaceSnapshotAdapter::capture\` delegates through it with a no-op callback; the callback is not public and does not alter production sequencing.
- Added \`capture_fails_closed_when_path_is_replaced_during_in_flight_read\`. Two channels explicitly sequence the test: the capture opens the descriptor and records initial metadata, signals the writer, blocks before the bounded read, and resumes only after the writer atomically renames the replacement over the target.
- The test asserts the target path contains the replacement, the in-flight capture returns \`AcquisitionFailed\` when the opened inode's metadata changes (including link count), and a subsequent capture of the stable replacement succeeds with the expected byte length and validated digest. This establishes an actual rename during an in-flight capture rather than merely concurrent thread starts.

- Follow-up source sanity check: the replacement fixture is cloned into the writer thread so the test can still assert against the expected payload after the thread joins; the code commit above includes this ownership correction.
- The original stress test and its \`successful_captures > 0\` assertion remain as supplementary coverage. The deterministic test specifically proves fail-closed behavior for the coordinated rename window; it does not prove all possible filesystem races or convert the metadata check into an atomic snapshot primitive.
- GitHub reports PR #43 open/draft and \`mergeable=false\`. No formal review submissions or inline threads were present.
- Exact-head workflow lookup for \`f63d7ee33a45a0f2d811b48e19e09ed8268bbcee\` returned no push or pull-request workflow runs. Earlier green runs on prior commits do not validate this changed source. Rust Core Tests and Contract Validation are therefore **pending on the new head**.
- Against PR #43's declared base \`12354f7e0cbc2a941f93fe3987f9276625b6712d\`, the branch is 7 ahead / 0 behind with that commit as merge base. Against PR #42's live tip \`461fde34878570099e4d1016b59ae29b50475c24\`, it is 7 ahead / 1 behind; the parent has a later documentation-only commit. The stack is not yet reconciled and GitHub reports not mergeable.

### PR #42 — \`security/snapshot-rename-race-tests\` parent review refresh

Reviewed the current PR #42 diff and live branch head \`461fde34878570099e4d1016b59ae29b50475c24\`; the current source blob is \`35ddc5706d40c581d2360e85327df820cdf7b8d5\`.

- The source test still uses a shared-start \`Barrier\`, loops writer renames and reader captures, and validates any successful payload's complete bytes, byte length and digest. It still permits all capture attempts to fail and does not deterministically establish that a capture is in flight during a rename.
- PR #43's success counter closes the all-fail gap; its new channel-coordinated test now addresses the actual overlap/fail-closed oracle gap on the child branch. Do not mark the parent test independently fixed by child-only code.
- PR #42's previously recorded Contract Validation #44249633300 and Rust Core Tests #44249633226 ran on source commit \`12354f7e0cbc2a941f93fe3987f9276625b6712d\`; the current PR head is a later documentation descendant, and no workflow runs were found for current head \`461fde34878570099e4d1016b59ae29b50475c24\`. Do not claim current-head CI.
- Compare PR #42 current head against PR #41's live head \`a99de41cb20fc3ff0b9478476649d2d36d11deef\`: 2 ahead / 2 behind, common ancestor \`1c57f24a236ef945076060dd440d7841abdf360c\`. GitHub reports PR #42 open/draft and \`mergeable=false\`; no formal review submissions or inline threads were present.
- Disposition: scoped source review complete; test-oracle gap is addressed by the deterministic child-branch test, but parent PR #42 remains a distinct stacked branch with ancestry/mergeability and exact-head CI outstanding. Keep both PRs draft/open pending CI, stack reconciliation and independent review.

No production privileged capability was enabled. Metadata comparison remains best-effort and non-atomic.




## PR #43 current-live-head review — deterministic replacement overlap — 2026-12-07

- Re-fetched PR #43 at current branch head `4f66f31bec7994becd21b213da75b5136cedd69c`. Its source/test head is `f63d7ee33a45a0f2d811b48e19e09ed8268bbcee`; two commits after that code head modify only this design document.
- Reviewed the current unique source delta. The private `capture_with_after_open` seam invokes a callback only after the descriptor is opened and initial metadata checks pass, but before the bounded read. Production `capture` supplies a no-op closure; no public trait/API is added.
- The deterministic test uses two channels: capture signals after descriptor acquisition and blocks; the writer then creates and atomically renames the replacement over the target; capture resumes and must fail closed when post-read metadata (including link count) differs. The test then verifies the replacement path and a subsequent stable capture with matching byte length and validated digest.
- The original stress test retains the `successful_captures > 0` assertion. Together, these tests close the earlier all-fail and scheduling/overlap test-oracle gaps for the coordinated rename scenario. They do not establish atomicity for all filesystems/races; the production metadata predicate remains best-effort.
- **Scoped result:** no new defect found in the private test seam or deterministic test. The fixture is moved safely into the writer thread and the expected payload remains available for post-join assertions.
- Exact-head workflow lookup for code commit `f63d7ee...` and current docs head `4f66f31...` returned no Rust Core Tests, Contract Validation or combined status. Prior green CI from earlier source heads does not validate this changed code. Exact-head CI is pending.
- Declared base `12354f7e0cbc2a941f93fe3987f9276625b6712d`: current branch is 8 ahead / 0 behind with a clean common base. Against PR #42's live head `461fde34878570099e4d1016b59ae29b50475c24`, this branch is 8 ahead / 1 behind and diverged at `12354f7...`. Against PR #41's current head `3358b6d5c315efbb347ea62b62ea83945b399642`, it is 5 ahead / 3 behind, diverged at `1c57f24...`. GitHub reports PR #43 open/draft and mergeable=false.
- No formal review submissions or inline threads exist. Keep PR #43 draft/open pending exact-head CI, resolved-tree stack reconciliation and independent security review. No production privileged capability is enabled.



## PR #40–#43 resolved-stack exact-head CI completion — 2026-12-07

- The reconciled branch head was `e40433d2546fa80a1d18315a475c609f538308fc`, a four-parent merge commit preserving the prior PR #43 head and the live PR #40, #41 and #42 heads. The resolved design document retains the distinct review sections from all four branches.
- Exact-head Rust Core Tests [#47780672086](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47780672086) completed successfully on `e40433d...`; all three matrix jobs passed: Ubuntu, macOS and Windows.
- Exact-head Contract Validation [#47780671992](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47780671992) completed successfully on the same SHA.
- The deterministic replacement test is included in the tested tree. The test coordinates descriptor acquisition, path replacement before the bounded read, fail-closed detection for the in-flight capture, and a successful subsequent capture of the stable replacement. The original stress loop and successful-capture assertion are also retained.
- Compare against live PR #42 base `461fde34878570099e4d1016b59ae29b50475c24`: 17 ahead / 0 behind, clean merge base. GitHub reports PR #43 mergeable=true and open/draft. This is stack reconciliation and CI evidence only; it is not a merge into main.
- No independent review submissions or inline review threads exist. Independent security review remains mandatory. Metadata-based mutation detection remains best-effort/non-atomic and must not be represented as proof of an immutable snapshot. No write or command capability is enabled.


## Current-head review refresh — PR #43 deterministic in-flight replacement test — 2026-12-15

- Re-fetched PR #43 at current docs-inclusive head `66112e485cc11a3bc1008306c45120432b62018c`; the source blob remains `0f932e371562fec149bd62521d4165947b0ae8d4`. The source/test tree `e40433d2546fa80a1d18315a475c609f538308fc` is unchanged by the current docs-only head.
- Re-reviewed the private `capture_with_after_open` seam and channel-coordinated regression. The capture opens the target and records initial descriptor metadata, signals the writer, blocks before the bounded read, and resumes only after the writer has atomically renamed a replacement over the target. The old descriptor's post-read metadata changes (including link count), so the in-flight capture must fail closed; the test then verifies a fresh capture of the stable replacement succeeds with matching bytes, length and digest.
- The production trait implementation delegates through the seam with a no-op callback; the seam is private. The original stress loop remains and requires at least one successful capture, while the deterministic test independently proves a replacement occurred during an in-flight capture.
- No new direct defect was found in the test seam or assertions. The test proves this coordinated rename scenario only; metadata comparison remains best-effort and does not establish an atomic snapshot for all filesystem races.
- Exact current-head Contract Validation run **47780909117: SUCCESS**; Rust Core Tests run **47780909220: SUCCESS**, all three jobs (Windows, Ubuntu, macOS) successful. The earlier resolved source-tree runs #47780671992/#47780672086 also passed.
- Compared with PR #42 live head `461fde34878570099e4d1016b59ae29b50475c24`: **18 ahead / 0 behind**, clean merge base. This candidate preserves the child source/test work, but it is still not integrated into main.
- Compared with current PR #40 head `6413aa0fdac384d5a921947d3d6979cf4f6e7926` and PR #41 head `899c1fda352d3e478c064b9fc357449cd82293a5`, the branch is 17 ahead / 1 behind in each comparison. The one-behind commits are their later documentation-only review addenda; the current #43 tree therefore still needs those review-document updates carried into the final resolved tree.
- GitHub reports PR #43 open/draft/mergeable=true. Formal review submissions and inline threads are empty; no independent security approval exists.

**Disposition:** Scoped current-head test/source review and exact-head CI are complete. The deterministic test closes the earlier overlap-oracle gap for the specific coordinated rename scenario, not the broader atomicity problem. Keep draft/open pending final #40/#41 documentation ancestry reconciliation and independent Linux security review.


## PR #43 current-live-head review refresh — deterministic replacement coordination — 2026-12-15

- Re-fetched PR #43: live head `c36d9e1d3083250e5792a26b143027d075cf1db5`, open/draft, GitHub reports mergeable=false. Current source blob for `core/loco-core/src/linux_snapshot_adapter.rs` is `0f932e371562fec149bd62521d4165947b0ae8d4`.
- Re-reviewed the private `capture_with_after_open` seam. Production `WorkspaceSnapshotAdapter::capture` delegates with a no-op callback; the test callback executes only after `openat2` has acquired the file descriptor and initial metadata, and before the bounded read.
- The deterministic test uses channels: the capture signals after descriptor acquisition and waits; the writer atomically renames a complete replacement over the target and acknowledges completion; capture then resumes. Replacing the target unlinks the old inode's last path, so its descriptor-derived link count changes from one to zero; the existing before/after `metadata_matches` predicate therefore rejects the in-flight capture. The test then verifies a fresh capture of the replacement returns the expected complete bytes, length and valid snapshot digest.
- The original stress test also now requires at least one successful capture and validates every successful result against one of the complete known payloads. The deterministic test, not the start-barrier stress loop, is the evidence that a rename occurs during an in-flight capture.
- No new direct defect was confirmed in this scoped test seam and assertion. This proves the coordinated rename/unlink case only. It does not make metadata comparison an atomic snapshot primitive or prove correctness for every concurrent in-place mutation, timestamp-restoration, filesystem, or kernel interleaving.
- Exact-head workflow lookup and combined status for current docs-inclusive head `c36d9e1d3083250e5792a26b143027d075cf1db5` returned no runs/status contexts. The existing design record reports Rust Core Tests `47780909220` and Contract Validation `47780909117` SUCCESS on the preceding resolved source tree `e40433d2546fa80a1d18315a475c609f538308fc`; current source blob remains present, but those runs must not be relabeled as runs on the current docs-inclusive head.
- Compared with PR #42 live head `461fde34878570099e4d1016b59ae29b50475c24`: 19 ahead / 0 behind, clean merge base. Compared with live PR #40 head `6413aa0fdac384d5a921947d3d6979cf4f6e7926` and PR #41 head `899c1fda352d3e478c064b9fc357449cd82293a5`: 18 ahead / 1 behind in each comparison, diverged at their latest docs-only review heads. The distinct #40/#41 documentation commits still require inclusion in a final Git-enabled resolved-tree reconciliation.
- Formal review submissions: 0; inline review threads: 0; independent Linux security review absent. No PR or branch state was changed.

**Disposition:** deterministic in-flight replacement test reviewed; no new direct defect confirmed. Keep PR #43 open/draft pending exact current-head CI (or verified tree-equivalence evidence), Git-enabled ancestry/resolved-tree reconciliation preserving #40/#41 review addenda, and independent Linux security review. Preserve the best-effort/non-atomic snapshot limitation.

## PR #40–#43 Git Data API ancestry/tree audit — 2026-12-15

### Current refs and ordered parents
- Re-fetched live PR heads: #40 `6413aa0fdac384d5a921947d3d6979cf4f6e7926`; #41 `4c7e5f1c17a9168ce22db925819a715f759a52d6`; #42 `aa677448f6230be2819d7a2578079b619667c143`; #43 `2c078e4947a57b96b94d66a813cedef92518e32a`. All four remain open/draft/non-mergeable.
- Git Data API parent inspection: #40 current docs head parent `6212b750...`; #41 current docs head parent `899c1fda...`; #42 current docs head parent `d5295736...`; #43 current docs head parent `c36d9e1d...`. The #43 chain continues `c36d9e1d...` → `66112e485...` → four-parent merge commit `e40433d2546fa80a1d18315a475c609f538308fc`.
- The four-parent merge commit `e40433d...` has ordered parents: prior #43 head `0832dead...`, PR #40 head `6212b750...`, PR #41 head `3358b6d5...`, and PR #42 source/docs head `461fde348...`. It therefore preserves those historical stack tips, not the later current review-document descendants.

### Recursive tree comparison
- Retrieved non-truncated recursive Git trees for `e40433d...` and current #43 head `2c078e4...`: 170 entries each. The complete tree comparison found one changed file path: `docs/security/CONTROLLED_WRITE_DESIGN.md` (the parent directory tree object IDs change as a consequence). The Linux adapter source blob is identical at both trees: `0f932e371562fec149bd62521d4165947b0ae8d4`.
- Thus #43's current source/test tree is unchanged from the four-parent validated source tree. Exact source-tree Rust Core Tests `47780909220` and Contract Validation `47780909117` passed on `e40433d...`; no current docs-inclusive head run was returned. Do not label the docs head as freshly CI-tested.
- Current branch source blobs: #40 `2958083de5d8c72a618e6b77f9880b97ad6f259f`; #41 `0716ac6b3b113f0bc95f96ba139a28cb23d99eab`; #42 `35ddc5706d40c581d2360e85327df820cdf7b8d5`; #43 `0f932e371562fec149bd62521d4165947b0ae8d4`. These are cumulative source snapshots; #43 contains the #40–#42 code changes plus the deterministic after-open replacement test.

### Outstanding documentation ancestry drift
- Current #40/#41/#42 heads each contain later documentation-only commits not ancestral to #43: #40 is 1 commit beyond the #40 parent included in `e40433d...`; #41 is 2 commits beyond its included parent; #42 is 2 commits beyond its included parent. REST compares confirm divergence; current #43 compares 1 behind #40, 2 behind #41 and 2 behind #42. Their unique changed path is the shared security design document.
- The #43 document tree does not contain all latest #40/#41/#42 review addenda. The source tree is consistent, but the review record is incomplete on #43. The shared document has overlapping edits, so do not cherry-pick or merge these documentation commits by ahead/behind counts alone.

### Audit limitation and disposition
- This was a GitHub Git Data API commit-parent and complete recursive-tree audit, not a local Git-enabled checkout. No full commit walk with `git merge-base`, `git log --graph`, merge conflict resolution, staged resolved-tree review or reproducible local test run was available in this execution environment. The API evidence is sufficient to establish the recorded parent graph and that #43's post-merge unique tree delta is docs-only; it is **not** a substitute for the required Git-enabled ordered-parent/unique-commit/resolved-tree audit across all current branch tips.
- Keep #40–#43 open/draft. Preserve all distinct review notes, perform the final document merge in a Git-enabled checkout, inspect the resolved file and entire tree, rerun source CI on the resulting source tree, and obtain independent Linux security review. Do not rebase, merge, close or delete any PR based on this partial audit.


## PR #42/#43 exact-current-head review refresh — 2026-12-15

### PR #42 — shared-start rename stress test
Current docs-inclusive head: `aa677448f6230be2819d7a2578079b619667c143`; source test remains on the reviewed `Barrier`-based writer/reader stress implementation.
- Checks each successful capture for a complete A/B payload, declared byte length and snapshot contract/digest.
- Does not require at least one successful capture; all 100 attempts may fail without failing the test.
- The two-party `Barrier` releases both workers but does not prove an in-flight capture overlaps any rename. A fast writer may finish before the reader is scheduled.
- Source-head Contract Validation `47621617408` and Rust Core Tests `47621617445` passed on Windows, macOS and Ubuntu. No pull-request workflow run was returned for current docs-inclusive head `aa677448...`.
- Review conclusion: test-oracle/synchronization gap, not a confirmed production defect. Do not attribute PR #43's child-only successful-capture count or deterministic seam to #42.

### PR #43 — deterministic in-flight replacement test
Current docs-inclusive head: `e5627a4006982780f613a662bcb81d29ae071f7e`; source blob `0f932e371562fec149bd62521d4165947b0ae8d4`.
- `capture_with_after_open` is private; production trait `capture` supplies a no-op callback. In the test the callback executes after the descriptor is open and initial metadata has been recorded, before bounded reading begins.
- Channel coordination ensures the writer replaces the target name while this capture is paused. Resuming the read then exercises the descriptor metadata check; replacing the path removes the old inode's last link, so changed link count causes fail-closed `AcquisitionFailed`. The follow-up capture verifies stable replacement bytes, length and digest.
- The stress loop additionally fails when no capture succeeds. These changes close the specific start-barrier/all-fail test-oracle gaps; they do not establish atomic snapshots for all mutation or filesystem races.
- Existing Rust Core Tests `47780909220` and Contract Validation `47780909117` passed on reconciled source tree `e40433d2546fa80a1d18315a475c609f538308fc`. There is no exact-head run returned for current docs-inclusive `e5627a4...`.
- Formal review submissions: 0; inline review threads: 0; independent Linux security review absent.

### Ancestry / release disposition
- PR #43 base SHA remains `461fde34878570099e4d1016b59ae29b50475c24`, the earlier #42 source head, while #42 currently points to `aa677448f6230be2819d7a2578079b619667c143`. GitHub compare shows divergence (2 ahead / 21 behind) and the only reverse-direction file diff is this shared security document. This is not a complete local Git merge/resolved-tree verification.
- Preserve the separate #40/#41/#42 review-document addenda. Keep #40–#43 open/draft until a Git-enabled ordered-parent, unique-commit and resolved-tree audit is complete, current resolved-tree CI is green, and an independent Linux security review is recorded.
- No production adapter behavior changed in these test-only branches. Metadata comparison remains best-effort, not atomic snapshot authorization.
