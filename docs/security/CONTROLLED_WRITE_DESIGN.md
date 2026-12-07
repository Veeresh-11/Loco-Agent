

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




## PR #29/#30 reconciled-stack exact-head CI completion — 2026-12-07

- Resolved source/tree head `4c2998a82e6417aa28f408c9d1e71e0fbf0f8b2c` combines PR #29's private wrapper/trait and builder size-limit regression with PR #30's validated request type/tests. The two-parent commit preserves live PR #29 history and all PR #27–#30 design-review addenda.
- Exact-head Contract Validation [#47783890540](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47783890540) passed.
- Exact-head Rust Core Tests [#47783890557](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47783890557) passed Ubuntu, macOS and Windows.
- PR #30 compares 5 ahead / 0 behind live PR #29 head `4076270...`; GitHub reports mergeable=true and open/draft.
- The request remains lexical validation only. It does not acquire filesystem bytes, authorize reads, bind a trusted root or establish filesystem containment. No independent review submissions/threads exist; no privileged capability is enabled.

## Current-head follow-up — PR #31 Windows reserved-name superscript aliases — 2026-12-06

Re-reviewed PR #31's portable path-component validator at prior source head 7bbfb77e4068038eade910115db67621704d65ef. The validator rejected ASCII COM1–COM9 and LPT1–LPT9 stems, including extensions, but omitted Windows-reserved ISO-8859-1 superscript aliases COM¹/²/³ and LPT¹/²/³. Microsoft documents these superscript forms as reserved names, including when followed by extensions: https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file.

### Remediation committed
- Added COM¹, COM², COM³, LPT¹, LPT² and LPT³ to the reserved device stem list.
- Added regression cases for bare and extension-suffixed superscript aliases.
- Fix commit: dc82390deda84e1c714a592e243ed2e9df8af6d1.
- The existing behavior for ASCII reserved names, trailing dot/space, control characters and lexical traversal checks is unchanged.
- This remains lexical portability validation only; it does not establish OS-level path confinement.

### Validation status
- Exact-head Contract Validation and Rust Core Tests were triggered for dc82390d... and are currently in progress. Do not mark this fix CI-green until both complete successfully.
- PR #31 remains draft/open. Parent PR #30 ancestry remains 1 commit ahead / 0 behind at the previously reviewed parent; refresh current head/mergeability after the CI result.
- No formal independent review approval is present.

Disposition: concrete cross-platform reserved-name omission fixed in the PR branch; keep acceptance pending exact-head Contract/Rust CI and independent review.





## PR #31 current-live-head review — Windows reserved-name superscript aliases — 2026-12-07

- Re-fetched PR #31 at current branch head `2c44f51dbd8e4e5f1db8552c4e3ff79d6ec9da28`. The source fix is `dc82390deda84e1c714a592e243ed2e9df8af6d1`; the current head is one documentation-only commit later.
- Reviewed `is_portable_component`: rejects empty components, trailing dot/space, control characters, dot and dot-dot components (by the trailing-dot rule), and Windows reserved device stems including ASCII COM/LPT names and the superscript aliases COM¹/²/³ and LPT¹/²/³, also when followed by extensions. The capture request constructor applies this per path component.
- The added regression cases cover bare and extension-suffixed superscript aliases. Existing lexical checks for absolute paths, slash ambiguity, backslash, colon and NUL remain in place.
- **Scoped result:** no blocking defect found in the reserved-name fix. This is portable lexical validation only; it is not filesystem containment, symlink resistance, root capability binding or authorization.
- Exact source-fix Contract Validation [#47622272782](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622272782) and Rust Core Tests [#47622272701](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622272701) passed. The later current docs head `2c44f51...` has Contract Validation #47622309396 passed; its Rust run #47622309333 was cancelled. No source/test change occurred after the green source-fix head.
- Declared PR #31 base `ae730c9c92e22d11780c77f095c9f4eec044bb3e`: 3 ahead / 0 behind. Live PR #30 head `09cc1b4d4d727985291d0d0d7a8f4483d69a04fa`: PR #31 is 3 ahead / 2 behind, diverged at `ae730c...`. The two parent-only commits update only `docs/security/CONTROLLED_WRITE_DESIGN.md`; preserve both review addenda during reconciliation. GitHub reports PR #31 open/draft and mergeable=false.
- No formal review submissions or inline threads exist. Keep PR #31 draft pending safe ancestry reconciliation with PR #30 and independent security review. No privileged capability is introduced.




## PR #30/#31 reconciled-stack exact-head CI completion — 2026-12-07

- Reconciled PR #31 source/tree head `aebb6bc1930ab86c5fdefa79cbd9afe1de19ce66` combines PR #30's validated request type and PR #28's builder-level over-limit regression with PR #31's portable component/reserved-name validator and tests.
- Exact-head Contract Validation [#47784249013](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47784249013) passed.
- Exact-head Rust Core Tests [#47784248798](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47784248798) passed; Ubuntu, macOS and Windows matrix jobs passed.
- PR #31 is 6 ahead / 0 behind live PR #30 head `341c043...`; GitHub reports mergeable=true and open/draft.
- Lexical validation remains distinct from filesystem containment, symlink resistance, trusted root binding, identity provenance and authorization. No independent review submissions or inline threads exist; no privileged operation is enabled.

## Current-head review — PR #32 validated snapshot request adapter interface — 2026-12-06

Reviewed PR #32 at exact head 35c56b8b3104dad6a7cb8f5e1ebe22f08603f826. The one-file diff changes WorkspaceSnapshotAdapter::capture from separate relative_path/max_bytes arguments to a borrowed SnapshotCaptureRequest.

### Source review
- SnapshotCaptureRequest keeps its path and max_bytes fields private and is constructed through the validated constructor. The adapter trait now receives the same validated request object rather than unconstrained raw arguments, reducing accidental bypass of lexical request checks.
- The request constructor rejects empty/absolute/traversal/ambiguous separators, backslashes, colons, NUL, control characters, trailing dot/space components and Windows reserved device-name stems; max_bytes must be nonzero and at most the global 10 MiB cap.
- No production filesystem acquisition or root binding is introduced by this interface change. SnapshotCaptureRequest is a validated lexical request, not a workspace capability, authorization token, descriptor or proof of containment.
- No blocking defect found in the narrow trait signature change. The implementation must still independently enforce root-relative handle-based acquisition and filesystem policy.

### Validation and ancestry
- Exact-head Contract Validation #44246960281 and Rust Core Tests #44246959513 completed successfully.
- PR #32 is one commit ahead / zero behind declared parent PR #31 head 7bbfb77e4068038eade910115db67621704d65ef; merge base equals base. PR #31 remains open/draft.
- No formal review submissions or inline threads were present. GitHub reports mergeable=true; independent security review remains pending.

### Disposition
Scoped interface review complete; no blocking defect found. Keep PR #32 draft/open pending independent review and full ancestry review. Preserve the distinction between lexical validation and filesystem confinement. No privileged capability is introduced.






## PR #32 current-live-head review — validated capture request trait boundary — 2026-12-07

- Re-fetched PR #32 at current branch head `8d474c910eae2227b6c0003aa32e1a177fd90a4e`; the source commit is `35c56b8b3104dad6a7cb8f5e1ebe22f08603f826`, with one documentation-only commit after it.
- Reviewed the unique source delta: `WorkspaceSnapshotAdapter::capture` now accepts `&SnapshotCaptureRequest` instead of separate `&str` path and `usize` byte-limit parameters. The request fields remain private and construction enforces lexical relative-path and 1..=10 MiB request-limit rules.
- This narrows the trait boundary so adapter implementations receive a request that has passed lexical validation. It does not establish filesystem containment, root-handle binding, trusted file identity, race resistance, authorization or a workspace capability. Those remain responsibilities of concrete adapters and higher-level policy.
- **Scoped result:** no blocking defect found in the trait signature change. Existing concrete adapters must continue to validate/acquire relative to retained root handles and enforce the global limit independently.
- Exact current-head Contract Validation [#47622200519](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622200519) and Rust Core Tests [#47622200487](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47622200487) passed on `8d474c...`.
- Declared PR #32 base `7bbfb77e4068038eade910115db67621704d65ef`: 2 ahead / 0 behind, clean base. The live PR #31 head is `2c44f51dbd8e4e5f1db8552c4e3ff79d6ec9da28`; comparing PR #32 current head to that parent gives 2 ahead / 2 behind, diverged at `7bbfb77...`. GitHub reports PR #32 open/draft and mergeable=false.
- No formal review submissions or inline threads exist. Keep PR #32 draft/open pending safe ancestry reconciliation with PR #31 and independent security review. No privileged capability is introduced.





## PR #30–#32 resolved request-boundary stack CI completion — 2026-12-07

- Resolved source/tree head: `7323e300a3925a38b974692dc641deda1fd0fe31`, with PR #32's validated-request trait signature and PR #31's portable component/superscript validation plus tests. The two-parent commit preserves PR #32's prior head and live PR #31 head; PR #30/#31/#32 review-document sections are retained.
- Exact-head Rust Core Tests [#47782180825](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47782180825) completed successfully; Ubuntu, macOS and Windows jobs all passed.
- Exact-head Contract Validation [#47782180750](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47782180750) completed successfully.
- Compare against live PR #31 head `2c12faba9eb78a187e5334e901821a34317f0bc7`: 4 ahead / 0 behind at the resolved source tree; GitHub reports PR #32 mergeable=true. The latest documentation update is after the tested tree and does not change source/tests.
- PR #32 remains open/draft. No formal review submissions or inline threads exist; independent security review remains mandatory. The request remains a lexical input constraint, not filesystem containment, authorization or execution authority. No privileged operation is enabled.





## PR #27–#32 reconciled request-boundary stack exact-head CI completion — 2026-12-07

- Resolved PR #32 source/tree head `6d9eb44d5636d78e3356952a137eebbfb62a6503` contains PR #28's builder-level size-limit regression, PR #30's validated request type, PR #31's portable component/reserved-name validator and tests, and PR #32's validated-request trait signature.
- Exact-head Rust Core Tests [#47784387542](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47784387542) passed Ubuntu, macOS and Windows.
- Exact-head Contract Validation [#47784387535](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47784387535) passed.
- The current PR #32 branch head `de4204baf2935841f579f75ccb25771a7e076545` is a documentation-only, two-parent commit after the tested source tree; it preserves PR #31's latest exact-head CI note and all PR #27–#32 review sections. No source/test changes occurred after the green runs.
- PR #32 remains open/draft and ancestry-aligned with live PR #31. No independent review submissions or inline threads exist. These lexical/request/payload contracts do not establish filesystem containment, trusted identity provenance, atomicity or authorization. No privileged capability is enabled.
