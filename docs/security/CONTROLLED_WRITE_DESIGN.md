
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


## Current-head review — PR #36 snapshot identity captured-length alignment — 2026-12-06

Reviewed PR #36 at exact head 3394e0d515a109f3c920052a4f416b37e9ca410d. The one-line change updates the Linux adapter's file_identity string from pre-read metadata.len() to bytes.len() after the bounded read.

### Source review
- The snapshot contract builder already derives byte_length and content_sha256 from the captured byte buffer. Using bytes.len() in the identity string makes that identity metadata consistent with the payload actually returned, rather than describing a potentially stale pre-read length.
- Device and inode remain descriptor-derived. This change does not alter the opened object, path resolution, byte acquisition, limits, digest algorithm or authorization semantics.
- No blocking defect found in the narrow consistency correction.
- Security boundary: using captured length in the identity string does not prove the file was immutable during capture, does not authenticate inode provenance and does not make the read atomic. Those remain separate concerns handled only best-effort by later metadata checks and policy restrictions.

### Validation and ancestry
- Exact-head Contract Validation #44248665711 and Rust Core Tests #44248665753 completed successfully.
- PR #36 is one commit ahead / zero behind parent PR #35 head 10a0762ab93f9f6f9491b21e48429cf28efde0f2; merge base equals declared base. PR #35 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped source review complete; no blocking defect found. Keep PR #36 draft/open pending independent review and full ancestry review. Do not treat captured-length identity as atomic snapshot or provenance proof. No privileged operation is enabled.


## PR #36 exact-live-head revalidation — 2026-12-06

Re-fetched PR #36 at current head `188a6879883a32a5ba366e13c0a7e82b24aa1557`. Its source delta remains the single Linux identity-string change from pre-read `metadata.len()` to post-read `bytes.len()`; the current commit records the review in documentation.

Exact-current-head Contract Validation [#47621962165](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621962165) and Rust Core Tests [#47621962255](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47621962255) both completed successfully on `188a687...`.

Compare against PR #36's declared base SHA `10a0762ab93f9f6f9491b21e48429cf28efde0f2`: 2 ahead / 0 behind with a clean common base. GitHub PR metadata currently reports `mergeable=false`; PR #36 remains draft/open and no independent review submission is present.

### Inherited Linux capture limitation retained

Re-inspection of `linux_snapshot_adapter.rs` shows the adapter obtains descriptor metadata before reading, reads the bounded byte buffer, then uses the earlier `metadata.dev()` / `metadata.ino()` together with `bytes.len()` to construct the identity. This PR's one-line correction makes the encoded length match the returned buffer, but the adapter does not take and compare a second descriptor metadata snapshot after the read in this source head. Therefore concurrent in-place mutation during the read is not ruled out by this change; digest/length consistency only describes the returned byte buffer. Treat post-read mutation detection as a separate inherited capture-integrity gate (tracked in the snapshot mutation-detection workstream), not as solved by captured-length identity.

Scoped conclusion: the one-line change is internally consistent and has no blocking defect within its narrow intent. It does not establish atomic capture, immutable content, identity provenance or authorization.
