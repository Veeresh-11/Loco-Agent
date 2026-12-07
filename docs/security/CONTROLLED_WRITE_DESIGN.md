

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


## Current-head review — PR #28 snapshot contract builder — 2026-12-06

Reviewed PR #28 at exact head 81a1593dff46d143948efe98da2ca59f2007b6f1. The one-file diff adds build_snapshot_contract and its positive/negative tests.

### Source review
- The builder rejects payloads over the 10 MiB hard ceiling, computes SHA-256 from the supplied byte slice, derives byte_length from bytes.len(), sets the regular-file contract fields, and runs WorkspaceSnapshot::validate_contract before returning.
- It requires workspace_id, relative_path and file_identity as caller-supplied inputs; contract validation rejects invalid workspace/path/empty identity. The tests cover consistent construction, empty identity and invalid path.
- No blocking defect found in the scoped builder.
- Security boundary is explicit: this function does not acquire bytes, bind a file descriptor, establish that file_identity is authentic or adapter-derived, prevent concurrent mutation, or authorize access. The caller-supplied identity is only as trustworthy as the adapter that supplies it. Later PRs introduce CapturedWorkspaceSnapshot validation and concrete platform adapters.
- The builder's digest and length identify the byte slice provided to it; they do not prove that the slice is an atomic or immutable view of a filesystem object.

### Validation and ancestry
- Exact-head Contract Validation #44246037787 and Rust Core Tests #44246037902 completed successfully.
- PR #28 is one commit ahead / zero behind parent PR #27 head 2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6; merge base equals declared base. PR #27 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped builder review complete; no blocking defect found. Keep PR #28 draft/open pending independent review and full ancestry review. Preserve caller-supplied identity and non-atomic acquisition limitations. No privileged capability is added.



## PR #28 exact-live-head revalidation — 2026-12-06

Re-fetched PR #28 and reviewed the live branch at `fcb4847e4046f2dd0503d00e7516220b0d2c807a`. The source change remains the previously reviewed `build_snapshot_contract` helper and its tests; the latest commit only refreshes this review record.

Exact-current-head Contract Validation [#47622623935](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622623935) and Rust Core Tests [#47622623930](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622623930) both completed successfully on `fcb4847...`.

Compare against PR #28's declared base SHA `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6`: 2 ahead / 0 behind with a clean common base. GitHub PR metadata currently reports `mergeable=false`; preserve that reported status. PR #28 remains draft/open with no independent review submission.

The source conclusion is unchanged: the helper enforces the 10 MiB byte ceiling, derives length and SHA-256 from the supplied bytes, fixes file kind to regular file, and validates the resulting contract. The supplied workspace ID, relative path and file identity remain caller-provided values; this helper does not prove their provenance, bind an OS handle, acquire bytes atomically or authorize filesystem access. No blocking defect was found in this scoped helper. No production capability is added.



## PR #28 current-head review — builder size-limit regression — 2026-12-07

- Re-fetched PR #28 and reviewed its current unique source/test delta. Current branch head before this note: `7e605f7dbfc07638dd4b0bbbab49cd3242c26f19`; source blob `77ec4fb5dec8aa0d9cf4dff15a4e40ff6b9f9c95`.
- The existing `build_snapshot_contract` implementation checks `bytes.len()` against `MAX_SNAPSHOT_BYTES` before SHA-256 calculation, derives `byte_length` and digest from the supplied byte slice, constructs the regular-file metadata contract, and calls `WorkspaceSnapshot::validate_contract()` before returning. It continues to accept caller-supplied workspace ID, relative path and file identity; it does not acquire bytes, authenticate identity provenance, bind a native handle, prove atomicity or authorize filesystem access.
- Review identified a focused regression-test gap: the builder's own 10 MiB rejection branch had no direct test. Added `builder_rejects_oversized_payload_before_digest`, which supplies `MAX_SNAPSHOT_BYTES + 1` bytes and requires `SnapshotPayloadError::LimitExceeded`. This tests the builder path directly; it does not prove bounded upstream allocation because the test and API receive an already allocated slice.
- Code commit: `7e605f7dbfc07638dd4b0bbbab49cd3242c26f19`; source blob: `77ec4fb5dec8aa0d9cf4dff15a4e40ff6b9f9c95`.
- Exact-head workflow/status lookup currently returns no push or pull-request runs and no combined status for this code commit. **Rust Core Tests and Contract Validation are pending/unverified on the new head.** Earlier green runs at `fcb4847...` predate the new test and must not be carried forward.
- PR #28 remains open/draft and GitHub reports `mergeable=false`. No formal review submissions or inline threads exist; prior review comments are author-associated, not independent approval.
- Declared PR base SHA `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6`: current head is 2 ahead / 0 behind with that merge base. However, current parent PR #27 head is `9e01a987b8677ba7904fff9900a43b84d1a49a8c`; comparing child #28 to that live parent gives 3 ahead / 2 behind, diverged at `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6`. This is material stack drift; do not merge or retarget until a resolved tree preserves both PRs' code and security-document updates.
- Disposition: scoped builder source review and the missing size-limit regression are complete. Integration acceptance remains blocked on exact-head CI, live-parent ancestry reconciliation, independent security review, and trusted adapter/identity provenance. No production filesystem capability is enabled.



## PR #27/#28 reconciled-stack exact-head CI completion — 2026-12-07

- Resolved PR #28 source/tree head: `53b0ac3e2666cd6a71c89f53f3c6b0c885fcb8f8`, with the previous PR #28 head as first parent and live PR #27 head `9e01a987b8677ba7904fff9900a43b84d1a49a8c` as second parent.
- Exact-head Rust Core Tests [#47782946046](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47782946046) passed all Ubuntu, macOS and Windows jobs.
- Exact-head Contract Validation [#47782945995](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47782945995) passed.
- The tested tree includes the builder-level `MAX_SNAPSHOT_BYTES + 1` regression. The direct test confirms the builder returns `LimitExceeded` for an oversized already-allocated slice; it does not prove bounded upstream acquisition/allocation.
- PR #28 remains open/draft, compare 6 ahead / 0 behind live PR #27, GitHub mergeable=true. No independent review submissions or inline threads exist.
- Caller-supplied workspace/path/file identity, trusted identity provenance, native acquisition, atomicity and authorization remain outside this builder. No privileged operation is enabled.

## Current-head review — PR #29 validated snapshot adapter boundary — 2026-12-06

Reviewed PR #29 at exact head 700bdbd6422c07baa6d2849c38493d5f002f16e6. The one-file diff adds CapturedWorkspaceSnapshot and WorkspaceSnapshotAdapter to snapshot_payload.rs.

### Source review
- CapturedWorkspaceSnapshot keeps WorkspaceSnapshot and the byte vector private. Its constructor calls validate_snapshot_payload before returning; read-only accessors expose references to metadata and bytes.
- validate_snapshot_payload checks contract validity, the global byte ceiling, exact byte_length equality and SHA-256 equality. This prevents callers from constructing this wrapper with internally inconsistent metadata and payload bytes.
- WorkspaceSnapshotAdapter defines a capture boundary and returns the validated wrapper. Its documentation correctly requires platform-safe root-relative acquisition and adapter-derived identity while explicitly saying the trait alone is not secure.
- No blocking defect found in the narrow type/trait addition.
- The trait's raw path/limit arguments are later replaced by SnapshotCaptureRequest in PR #32. The wrapper itself is not an authorization token, a write capability, a trusted root handle, an immutable filesystem snapshot or proof of provenance. The builder's file_identity remains caller-supplied and must come from a separately reviewed adapter.
- No production filesystem acquisition is implemented in this PR.

### Validation and ancestry
- Exact-head Rust Core Tests #44246313012 and Contract Validation #44246312995 completed successfully.
- PR #29 is one commit ahead / zero behind parent PR #28 head 81a1593dff46d143948efe98da2ca59f2007b6f1; merge base equals declared base. PR #28 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped type/trait review complete; no blocking defect found. Keep PR #29 draft/open pending independent review and full ancestry review. Preserve the separation between payload consistency validation and secure OS acquisition/authorization. No privileged operation is enabled.






## PR #29 current-live-head review — validated snapshot wrapper and adapter trait — 2026-12-07

- Re-fetched PR #29 at current head `56688b3a72a53b8fe1e394d2c94d06ae6767f098`. Reviewed the unique source additions in `snapshot_payload.rs`.
- `CapturedWorkspaceSnapshot` keeps the validated `WorkspaceSnapshot` and byte vector private. Its constructor calls `validate_snapshot_payload` before construction; accessors return immutable references. The constructor therefore prevents the wrapper from representing mismatched length/digest/contract data.
- `WorkspaceSnapshotAdapter` is documented as a read-only boundary and explicitly requires platform-safe root-relative acquisition and handle-derived identity; the trait itself is not described as secure. No concrete filesystem acquisition or authorization is added.
- **Scoped result:** no blocking defect found. The wrapper is not an authorization token, trusted root handle, immutable filesystem snapshot or proof of identity provenance. The builder's `file_identity` remains caller-supplied and requires a separately reviewed adapter source.
- Exact-head Rust Core Tests [#44246313012](https://github.com/Veeresh-11/Loco-Agent/actions/runs/44246313012) and Contract Validation [#44246312995](https://github.com/Veeresh-11/Loco-Agent/actions/runs/44246312995) passed.
- PR #29's declared base `81a1593dff46d143948efe98da2ca59f2007b6f1`: 2 ahead / 0 behind. Live PR #28 head `170dbcfa973d8ed96772c105e11ac0d067d42878`: PR #29 is 2 ahead / 4 behind, diverged at `81a1593...`. Parent-only changes include the direct builder size-limit regression and review-document updates; preserve them when reconciling. GitHub reports PR #29 open/draft and mergeable=false.
- No formal review submissions or inline threads exist. Keep PR #29 draft pending safe stack reconciliation and independent security review.




## PR #27–#29 reconciled adapter-boundary stack exact-head CI completion — 2026-12-07

- Reconciled source/tree head `2fe9337534e93c4e0722fbf247fc462b9aed6002` includes the live PR #28 history, PR #28's direct builder size-limit regression, and PR #29's validated wrapper/adapter trait/tests. The current branch head is documentation-only after that tree.
- Exact-head Rust Core Tests [#47783118588](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47783118588) passed Ubuntu, macOS and Windows.
- Exact-head Contract Validation [#47783118821](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47783118821) passed.
- PR #29 is 6 ahead / 0 behind live PR #28 head `2f8e10a5eb39f5150f1f3b61a75d1029eb37d2d6`; GitHub reports mergeable=true and open/draft.
- The wrapper validates metadata/bytes consistency only. It is not a capability, authorization token, trusted identity provenance or immutable filesystem snapshot. No concrete OS acquisition is implemented. No independent security review submissions or inline threads exist.
