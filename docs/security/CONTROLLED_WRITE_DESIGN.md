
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


## Current-head review — PR #30 snapshot capture request constructor — 2026-12-06

Reviewed PR #30 at exact head ae730c9c92e22d11780c77f095c9f4eec044bb3e. The one-file diff introduces SnapshotCaptureRequest with private relative_path/max_bytes fields, a fallible constructor and read-only accessors.

### Source review
- The constructor rejects empty paths, leading slash, backslash, colon, NUL, empty components, "." and ".." components. This blocks common absolute, drive, UNC/backslash, repeated-separator and traversal spellings at the lexical API boundary.
- max_bytes must be between 1 and MAX_SNAPSHOT_BYTES (10 MiB); fields are private so external callers must use the constructor rather than struct literals.
- No blocking defect found in the initial lexical request abstraction.
- Known portability gaps on this historical branch: control characters, trailing dot/space components and Windows reserved device-name stems were not rejected here. Descendant PR #31 adds those checks and regression tests; the current PR #31 follow-up further adds the Windows-reserved superscript COM/LPT aliases.
- The type is only a validated lexical request. It does not bind a trusted root, hold a directory/file descriptor, authorize a read, prevent symlink/mount traversal or provide race resistance. PR #32 later changes the adapter trait to accept this request type but does not turn it into a capability.

### Validation and ancestry
- Exact-head Contract Validation #44246578682 and Rust Core Tests #44246578657 completed successfully.
- PR #30 is one commit ahead / zero behind parent PR #29 head 700bdbd6422c07baa6d2849c38493d5f002f16e6; merge base equals declared base. PR #29 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped source review complete; no blocking defect in the initial lexical constructor. Keep PR #30 draft/open pending independent review and full ancestry review. Treat descendant PR #31's portability additions as required before claiming the broader cross-platform lexical policy. Filesystem confinement and authorization remain separate.


## PR #30 exact-live-head revalidation — 2026-12-06

Re-fetched the live branch and PR after the snapshot-bound approval review. Current branch head is `879a71ef368878664a8ae2732628966ea9837244`; the source constructor remains the previously reviewed one-file delta in `snapshot_payload.rs`, and the additional current-head commit only records this review in documentation.

Exact-current-head Contract Validation [#47622450780](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622450780) and Rust Core Tests [#47622450840](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622450840) both completed successfully on `879a71e...`.

Ancestry against PR #30's declared base SHA `700bdbd6422c07baa6d2849c38493d5f002f16e6` is 2 ahead / 0 behind with the merge base equal to the declared base. GitHub PR metadata currently reports `mergeable=false`; do not override that status based only on the compare result. PR #30 remains draft/open and has no independent approval.

The scoped conclusion remains unchanged: the initial request type rejects common lexical traversal/absolute forms and enforces the 1–10 MiB request limit. Its limitations are deliberate and documented. Descendant PR #31 supplies additional portability checks for control characters, trailing dot/space and reserved Windows device names, including superscript aliases; those checks are not present in PR #30's own source tree. The request remains lexical input validation, not a filesystem capability or secure acquisition proof. Keep the broader cross-platform snapshot path contract dependent on the descendant hardening and independent review.



## PR #30 current-live-head review — validated snapshot capture request — 2026-12-07

- Re-fetched PR #30 at current head `09cc1b4d4d727985291d0d0d7a8f4483d69a04fa`; source review remains scoped to the request type and constructor.
- `SnapshotCaptureRequest` keeps the path and byte limit private and exposes read-only accessors. Construction rejects empty/absolute paths, slash ambiguity, backslash, colon, NUL, empty/dot/dot-dot components, and limits outside 1..=10 MiB.
- **Scoped result:** no blocking defect found in the current request constructor. It is lexical validation only; PR #31 adds broader cross-platform component rules. It does not prove filesystem containment, symlink resistance, root-handle binding, identity provenance or authorization.
- Exact-head Contract Validation [#47622450780](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622450780) and Rust Core Tests [#47622450840](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622450840) passed on the source/doc head recorded for this implementation. The later branch head is documentation-only.
- PR #30's declared base is PR #29's older head `700bdbd...`; current PR #29 head `4076270...` is 14 commits ahead of the common base. PR #30's live branch is 3 ahead / 14 behind PR #29 and diverged at `700bdbd...`. The parent-only source delta includes the direct builder over-limit regression; preserve it while reconciling. GitHub reports PR #30 open/draft and mergeable=false.
- No formal review submissions or inline threads exist. Keep draft pending stack reconciliation and independent security review. No filesystem authority is introduced.
