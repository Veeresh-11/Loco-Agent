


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
