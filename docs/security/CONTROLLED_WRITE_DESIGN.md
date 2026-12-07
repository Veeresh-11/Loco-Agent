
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
