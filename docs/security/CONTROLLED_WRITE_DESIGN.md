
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


## Approval-store concurrency review — PR #80 (2026-12-05)

Reviewed `core/loco-core/src/approval_store.rs` at exact PR #80 head `a2cad679a5f9e8402c81c5848ff92450c5f19aa7`, against base `659b6c07e2331454a46a74576b48ac3993d95975` (1 commit ahead / 0 behind; one Rust source file changed).

### Implemented concurrency property

- Each connection configures a five-second SQLite busy timeout.
- `consume` starts a `TransactionBehavior::Immediate` transaction before reading challenge state, serializing competing writers before the read/conditional update sequence.
- The update retains the `consumed_at IS NULL` and `expires_at > now` predicates and requires exactly one changed row before commit.
- The new file-backed, two-connection barrier test starts two consumers against the same challenge, accepts only one successful consume, requires the loser to observe `AlreadyConsumedOrExpired`, and verifies the issuer connection observes the consumed state.

### Review and exact-head validation

- The full one-file diff and current source were reviewed. No defect was found in the scoped single-use concurrency change. The test exercises two independent SQLite connections in concurrent threads; it does not claim cross-host or power-loss validation.
- Exact-head Rust Core Tests run [45323460406](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45323460406) passed all three platform jobs. Ubuntu executed the bind-mount and distinct-filesystem checks; macOS executed the native metadata and nested APFS checks; Windows executed the NTFS mountpoint check. Contract Validation run [45323460133](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45323460133) passed. These are exact-head checks for PR #80.
- No independent review submissions or inline threads were present. This is an author-associated scoped code review, not independent security approval.

### Explicit remaining limitations — not approval to enable writes

This store remains a local prototype. It does not authenticate approver identity or user presence, establish a trusted clock (the caller still supplies `now_unix`), protect database ACLs against same-user tampering/rollback, pin and verify SQLite/VFS flush durability, or bind challenge consumption and filesystem replacement into one atomic operation. A successful single-use challenge consume is not itself a write authorization capability. The durable operation state machine and platform conditional-replacement requirements in `RUST_HANDLE_RELATIVE_WRITE_COMMIT_DESIGN.md` remain separate mandatory gates. Keep workspace writes, patch apply/restore and command execution disabled.


## PR #80 exact-current-head review refresh — 2026-12-11

- Reviewed PR #80 head `d2aa4476c85337b64376b4b9eafae101c3173e0c`. The unique concurrency delta uses a five-second SQLite busy timeout and `TransactionBehavior::Immediate` before the challenge read; the conditional update still requires unconsumed/unexpired state and exactly one changed row. The two-connection barrier test verifies exactly one successful consumer. Exact-head Rust Core Tests #47523034767 and Contract Validation #47523034844 passed. The test does not measure the timeout wait path or prove crash/power-loss durability.
- **Inherited dependency blocker:** PR #80 declares PR #79 base `659b6c07e2331454a46a74576b48ac3993d95975`, while the live PR #79 branch is `a01cfbf9bbac42ef03348f0d216920d00e19a7ec`. Compare live PR #79 -> PR #80: 2 ahead / 8 behind, diverged. PR #80's current source still uses `trim().is_empty()` for IDs in `issue()` and `consume()` and does not include PR #79's 128-byte printable-ASCII validation. `is_consumed()` also remains unvalidated. The latest PR #79 finding therefore remains open in this stale PR #80 tree.
- Review comment posted: `6301709013`. Keep PR #80 open/draft until reconciled with current PR #79, including the `is_consumed()` validation fix, then rerun exact-head CI and complete Git-enabled resolved-tree review.
- The store remains a prototype: caller-supplied time, unauthenticated approval, unprotected SQLite ACL/restart semantics, no target freshness revalidation, and no atomic coupling of challenge consumption to filesystem commit.