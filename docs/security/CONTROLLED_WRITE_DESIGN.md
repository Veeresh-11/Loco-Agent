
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


## Current-head review refresh — PR #40 Linux snapshot mutation detection — 2026-12-15

- Live PR #40 head: `6212b7509463dcd9d665667cb69b5b6ff97c62d4`. Compared with previously reviewed source head `4273342bc1d4df70acd81b2b7384d14431ea9247`, it is 3 commits ahead / 0 behind and changes only this documentation file; the Linux adapter source blob remains the reviewed source.
- Re-inspected the adapter: openat2 remains rooted at the retained directory handle with BENEATH/NO_SYMLINKS/NO_MAGICLINKS, NONBLOCK, regular-file and single-hard-link checks, request/global size cap, bounded read and same-descriptor before/after metadata comparison for device, inode, length, link count, mtime and ctime including nanoseconds.
- No new source defect was found in the documentation-only delta. The predicate is explicitly best-effort; it cannot guarantee an atomic snapshot or detect every same-length mutation/timestamp-restoration race.
- Exact current-head workflow lookup and combined status for `6212b75...` returned no runs/contexts. The unchanged source code head `4273342...` has historical exact-head Contract Validation #47621728976 and Rust Core Tests #47621728997 SUCCESS; do not describe the docs-inclusive head as freshly CI-tested.
- PR #39's live head is `c2463a09fca71234328affc363bb8f08130a09a7`. PR #40 versus the live parent branch is 6 ahead / 1 behind, diverged at `4e50bc372ba1c3ea27a525737da2712fe09e4118`; GitHub reports PR #40 open/draft/non-mergeable. No formal review submissions or inline threads were found.
- PR #41 is the test child, but it has diverged from this current #40 head; do not treat its tests as integrated into #40 without a Git-enabled resolved-tree audit.

**Disposition:** Source review remains scoped and unchanged; current docs-only delta reviewed. Exact docs-head CI, parent ancestry reconciliation, PR #41 test-stack reconciliation and independent Linux security review remain open. No atomic-snapshot claim or production capability is accepted.
