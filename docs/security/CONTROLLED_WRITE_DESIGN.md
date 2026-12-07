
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
