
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


## Approval-store input-bounds review refresh — PR #79 (2026-12-05)

Revalidated the live pull request at exact head `659b6c07e2331454a46a74576b48ac3993d95975`, against base `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` (1 commit ahead, 0 behind; one changed Rust file). The unique delta adds ASCII hexadecimal digest validation and signed-64-bit bounds for expiry/consume timestamps, with regression tests. The earlier challenge-ID finding remains **open and reproducible in source**:

- `issue()` and `consume()` reject only IDs whose trimmed value is empty; neither enforces a byte-length ceiling nor rejects embedded NUL/control characters.
- `ApprovalChallenge.challenge_id` remains an unrestricted `String`; `verify_approval_binding()` also checks only `trim().is_empty()`. The same identifier can therefore cross the binding and persistence boundaries without a consistent protocol-level bound.
- The exact-head tests cover digest format and timestamp overflow, but do not cover maximum ID length, one-byte-over, multibyte UTF-8, embedded NUL, or control characters.
- Required remediation remains a shared validation rule applied before transaction/SQL work in `issue()` and `consume()`, and in the binding verifier (or a clearly enforced upstream invariant), with boundary/control-character tests. Prefer a fixed protocol format/length if IDs are generated internally; otherwise define and document a conservative byte limit.

Exact-head CI evidence remains Rust Core Tests run [#45323227325](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45323227325) and Contract Validation run [#45323227338](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45323227338), both successful. The Rust matrix ran Linux, Windows and macOS jobs; Linux bind/distinct-filesystem, Windows NTFS mountpoint, and macOS nested APFS checks ran on their respective hosts. This validates the existing exact head only; it does not cover the missing identifier-bound cases. No subsequent exact-head run exists.

PR #79 remains draft/open, mergeable=true, with no independent review submissions or inline review threads. **Disposition: scoped review refreshed; blocking challenge-ID input-bound finding still open.** Keep the PR unmerged and do not treat the approval store as production authorization. Trusted time, authenticated approval, protected durable storage/restart semantics, and coupling to filesystem commit remain separate gates.


## Challenge identifier input-bound remediation — PR #79 (2026-12-05)

Implemented the previously open challenge-ID bound on the PR #79 branch. The shared `is_valid_challenge_id()` rule now requires a non-empty printable ASCII token of at most 128 bytes. This rejects overlong identifiers, all multibyte UTF-8, whitespace, NUL and other ASCII control characters.

The same validator is enforced in:
- `ApprovalStore::issue()`, before SQLite insertion;
- `ApprovalStore::consume()`, before transaction creation or lookup; and
- `verify_approval_binding()`, so the standalone binding API cannot bypass the store boundary.

Added tests for the maximum accepted length, one byte over the limit, Unicode/multibyte identifiers, NUL/line-feed/DEL controls, and invalid IDs rejected by both store entry points before lookup. Existing digest ASCII/hex and signed-64-bit timestamp validation remains unchanged.

**Code head:** `26cc29fb683e4ccad24f9e6d16c195d4efdea8be` (4 commits ahead / 0 behind declared base `cfe0510ea6deff4f74476b622ceffd9d5d6da82b`). Exact-head Rust Core Tests run #47542985827 is pending and Contract Validation run #47542985885 is queued. Do not mark CI green until both complete successfully and the Rust matrix's Linux, Windows and macOS jobs are inspected.

This closes the previously documented unbounded-ID finding at source level, subject to exact-head CI and independent review. It does not establish trusted time, authenticated approval, protected durable storage/restart semantics, immediate target freshness, or coupling between approval consumption and filesystem commit. PR #79 remains draft/open and prototype-only pending CI and independent review.


### Validation correction and exact-head results — PR #79 (2026-12-05)

The first run after the implementation found three failing regression fixtures because they used literal backslash sequences rather than actual control characters. The validator itself rejected the intended byte class; the fixtures were corrected to contain Rust NUL, line-feed and DEL escapes. The correction commits are `22f5b819188c066ed22a2ced85651bef638f705c` and `51ce7f3ae756e6b0cdfbcd6441ae296c9dcdc51a`.

At exact code head `51ce7f3ae756e6b0cdfbcd6441ae296c9dcdc51a`:
- Rust Core Tests run [#47543153466](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47543153466) passed Ubuntu, Windows and macOS.
- Contract Validation run [#47543153510](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47543153510) passed.
- The prior failing Rust run #47543019275 is superseded by the corrected exact-head run; it is retained as a record of the fixture correction, not treated as a current failure.

**Status:** challenge-ID input-bound finding is remediated and the corrected code head is CI-green on all three platforms plus contract validation. PR #79 still requires independent security review and does not resolve trusted time, authenticated approval, protected durable storage/restart semantics, immediate target freshness or approval-to-filesystem-commit coupling. Keep draft/open and prototype-only until those separate gates are met.


## Exact-current-head review refresh — PR #79 — 2026-12-11

- Reviewed live PR #79 head `a92416b43e1a4755c20ea3b264130848770c10c6`, `approval_binding.rs`, `approval_store.rs`, and this design note.
- The 128-byte printable-ASCII challenge-ID validator is shared by binding verification, `ApprovalStore::issue()` and `ApprovalStore::consume()`. `issue()` validates 64-character ASCII hex digests and rejects expiry values above `i64::MAX`; `consume()` rejects timestamps above `i64::MAX` before opening a transaction. Exact-head Rust Core Tests #47543275406 passed Ubuntu/Windows/macOS and Contract Validation #47543275453 passed. Inspected Ubuntu job logs: 117 tests passed, including the new ID/digest/timestamp cases.
- **Remaining finding:** `ApprovalStore::is_consumed()` still binds its caller-provided challenge ID directly into SQLite without applying `is_valid_challenge_id()`. It is a public read-only helper, but this bypasses the store's 128-byte/protocol token bound and leaves an unbounded SQL parameter path. Apply the same validation before SQL and return `StoreError::InvalidChallenge`; add tests for overlong, multibyte and control/NUL identifiers. Keep `is_consumed()` documented as a non-authoritative status helper.
- Review comment posted on PR #79: review ID `6301686665`. No code changes were made during this review.
- The documented limitations remain: no trusted clock, authenticated approval origin, protected SQLite ACL/restart semantics, immediate target freshness, or atomic coupling between approval consumption and filesystem commit. PR #79 remains open/draft and prototype-only pending the `is_consumed()` fix, exact-head reruns and independent security review.