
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


## Current-head review — PR #27 snapshot payload validation — 2026-12-06

Reviewed PR #27 at exact head 2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6. The two-file diff exports snapshot_payload and adds validate_snapshot_payload with five tests.

### Source review
- Validation first checks the WorkspaceSnapshot contract, then enforces the 10 MiB hard ceiling, exact equality between byte_length and bytes.len(), and SHA-256 equality between content_sha256 and the captured byte slice.
- Missing file_identity is rejected through the existing contract validator. Invalid contract errors are preserved as InvalidContract; oversized payload, length mismatch and digest mismatch have distinct errors.
- Tests cover valid payload, incorrect length, incorrect digest, oversized payload and missing identity.
- No blocking defect found in the scoped validator.
- Security boundary: this validates consistency between metadata and a supplied byte slice only. It does not acquire the file, bind an OS handle, authenticate caller-supplied identity, establish provenance, make bytes immutable or prevent TOCTOU races. Later adapter types and platform implementations remain separate.
- The 10 MiB limit is a payload validation cap; it does not bound every upstream allocation if a caller has already materialized a larger Vec before invoking this validator. Acquisition adapters must enforce the bound while reading, as later Linux code does with metadata checks and limit+1 reads.

### Validation and ancestry
- Exact-head Contract Validation #44245824211 and Rust Core Tests #44245824069 completed successfully.
- PR #27 is 2 commits ahead / 0 behind parent PR #26 head 47b07b50526db530a96d7691fe05e934be932c94; merge base equals declared base. PR #26 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped payload-validation review complete; no blocking defect found. Keep PR #27 draft/open pending independent review and full ancestry review. Preserve the distinction between byte-payload consistency and secure filesystem acquisition. No privileged operation is enabled.


## PR #27 exact-head validation and ancestry refresh — 2026-12-06

- Refreshed the live branch head for `security/snapshot-payload-validation`: `f87d95a60345e7d10baefdd50ec0acb161bbbeeb`. This is the exact head used for the current workflow and ancestry checks.
- Rust Core Tests [#47622716698](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622716698) and Contract Validation [#47622716708](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622716708) completed successfully on that exact SHA.
- Compare against declared parent PR #26 base `47b07b50526db530a96d7691fe05e934be932c94`: 3 ahead / 0 behind; merge base equals declared base. GitHub reports PR #27 open/draft and mergeable=true. No formal review submissions or inline review threads were found.
- The source review conclusion remains scoped: the validator correctly checks contract validity, the 10 MiB limit, exact byte length and SHA-256. It validates an already supplied byte slice and does not provide bounded acquisition, identity provenance, OS-handle binding or atomic snapshot guarantees. Acquisition code must enforce read bounds before allocation.
- **Disposition:** source review, exact-head CI and declared-base ancestry checks are complete for this scoped PR. Keep PR #27 draft/open pending independent security review and integration with trusted acquisition. No privileged capability is enabled.


## Current-live-head review refresh — PR #27 snapshot payload validator — 2026-12-15

- Re-fetched PR #27 at exact source head `9e01a987b8677ba7904fff9900a43b84d1a49a8c`; it remains open/draft, targets `security/workspace-snapshot-adapter-research` at `47b07b50526db530a96d7691fe05e934be932c94`, and GitHub reports mergeable=true.
- Re-reviewed the complete current three-file patch and source. `validate_snapshot_payload` first validates the snapshot contract, rejects payloads above 10 MiB, requires exact `byte_length == bytes.len()`, and compares the declared lowercase SHA-256 with the digest of the supplied byte slice. The module export is present. No new direct defect was confirmed in this scoped validator.
- The five unit tests cover matching payload, length mismatch, digest mismatch, over-limit payload and missing identity through contract validation. The implementation checks the size limit before hashing within the validator; the test fixture helper itself computes a digest for its input before calling the validator, so the test should not be cited as proof that no earlier caller allocation/hash occurs.
- Important boundary remains: the validator receives an already-materialized byte slice. Its 10 MiB check cannot undo or bound an allocation performed by the caller before invocation. It does not open files, bind an OS handle, authenticate the supplied identity, establish byte provenance, prevent TOCTOU races, or provide atomic snapshot semantics. Native acquisition adapters must enforce bounds during read and supply trusted identity/bytes.
- Exact source-head Contract Validation **47669971417: SUCCESS** and Rust Core Tests **47669971532: SUCCESS** on `9e01a987...`. The PR's later review-note commit below is documentation-only; no new source/test code followed the tested source head. Formal review submissions: 0; inline threads: 0; independent security review absent.
- Compared with declared base `47b07b50526db530a96d7691fe05e934be932c94`: **4 ahead / 0 behind**, clean merge base. PR #27 remains open/draft. Its declared-base ancestry is clean, but the later adapter descendants and wider snapshot stack still require ordered-tree reconciliation.

**Disposition:** scoped exact-source review, declared-base ancestry and exact-source CI are complete; no new direct defect confirmed. Keep PR #27 draft/open pending independent review and trusted native acquisition integration. Do not treat payload consistency as filesystem security or authorization.
