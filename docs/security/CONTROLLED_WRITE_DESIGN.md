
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


## Code-review continuation — patch validation and workspace snapshot boundary (2026-12-04)

Reviewed at the exact `build/authority-native-artifact-matrix` head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`:

- `core/loco-core/src/patch_validation.rs` (blob `2612e797112b8b7a60ae6ab520fe18ce1491c26d`)
- `core/loco-core/src/workspace_fs.rs` (blob `f6ea20dfeef3186246231ddcaeb9ea0a53bdc12c`)
- `core/loco-core/src/workspace_snapshot.rs` (blob `5d79ca5c9d41e2c9578d8db6d22662c1d23a2806`)
- `core/loco-core/src/approval_clock.rs` (blob `2233ea4b892caab3a83d07ab39885788135db588`)
- `core/loco-core/src/lib.rs` (module export only for `patch_validation` in the inspected root)
- `contracts/action-proposal.schema.json`

### Finding — medium: unified-diff hunk offsets are not validated

`range_count()` strips either leading sign and, for a comma range, parses only the count after the comma. It discards the start offset without validating that it is a decimal integer; it also does not enforce '-' for the old range and '+' for the new range. Consequently a malformed hunk header such as `@@ -not-a-number,1 +also-not-a-number,1 @@` can pass the range-count stage when the body has one removed and one added line. The existing tests cover count mismatch and invalid body lines but not malformed offsets or wrong range signs.

Required remediation before treating this as a strict unified-diff parser: parse the full hunk grammar (old/new sign, decimal start, optional decimal count, and closing marker), reject overflow and malformed offsets, and add adversarial fixtures for nonnumeric/overflow offsets, wrong signs, malformed delimiters and multiple hunks. Keep the validator bounded by the existing byte limit.

This is a parser-correctness finding, **not a demonstrated authorization bypass**. The module explicitly states it is validation-only and provides no patch-application or write API. No resulting-content digest is computed here. Do not use an `Ok(())` result as permission to write or as proof that a separate patch engine will interpret the patch identically.

### Workspace/snapshot disposition

- `workspace_fs.rs` performs path validation, then path-based metadata lookup, then a separate path-based open/read. A concurrent rename/symlink/reparse substitution can race those operations. The module itself explicitly documents this TOCTOU limitation and says it is not wired into execution. This remains a **blocking production-integration gap**, not an accepted safe read/write primitive.
- `workspace_snapshot.rs` validates metadata shape and binding equality only. Its comments correctly disclaim proof of secure acquisition or freshness; the opaque identity is only required to be present/non-empty and is not interpreted by this contract.
- `approval_clock.rs` detects backward wall-clock movement within the process and supplies process-local monotonic elapsed time. Its own documentation correctly states that it cannot detect rollback across process/machine restart; persistent process-epoch invalidation is a separate store concern.
- The inspected action-proposal schema requires the patch target path and patch string, but `expectedTargetSha256` is optional at schema level while `validate_patch_proposal()` requires it. Add a contract regression or make the schema require the digest if this validator is the intended contract boundary. The current schema validator may otherwise accept a proposal that the Rust validator rejects.

### Status

This is a scoped source review of four Rust files and the proposal schema, not completion of the parent branch's 83-path ledger. No source behavior was changed and no CI result is claimed by this review. Keep all write/patch/command execution capabilities disabled. Independent security review, race-resistant handle-relative acquisition, immediate target identity/freshness revalidation, and a fully specified patch parser/application contract remain required.
