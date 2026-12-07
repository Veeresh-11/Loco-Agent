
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


## Code-review continuation — workspace factory, registry and snapshot payload boundary (2026-12-04)

Reviewed at code head `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`:

- `core/loco-core/src/workspace_factory.rs` (blob `ebf3bd24f0f2a7f61409e9955a52293d874ee507`)
- `core/loco-core/src/workspace_registry.rs` (blob `7f6a621710c9a182d45e01d65dcd07313a0ccab2`)
- `core/loco-core/src/snapshot_payload.rs` (blob `2820ecf6998ac70fff2cfde90e1d619eba68bd00`)
- `core/loco-core/src/canonical_snapshot_digest.rs` (blob `d6504938a04ccf7cdb6f363dd4ae4e78156d953f`)
- `core/loco-core/src/portable_path.rs` (blob `251415ac450c7f43bd1c0c1c525e9867aea26f1a`)
- `core/loco-core/src/authority_protocol_v2.rs` (blob `cb1e7d8e6de59eac369cff29c6e13eb81b2dc498`)

### Finding — medium: capture relative-path field has no explicit byte-length bound

`CaptureWorkspaceFileRequestV2::validate()` validates the workspace handle, portable path grammar and byte limit, but does not cap `relative_path.len()`. `SnapshotCaptureRequest::new()` repeats the lexical path validation and clones the entire string into owned storage without a path-length ceiling. The stdio frame has an overall bound, so this is not unbounded input; however, a single near-frame-limit path can still incur large parsing, validation and allocation work before the native adapter rejects it at an OS path boundary. The tests cover malformed path forms but not a maximum-length path.

Required follow-up: define a documented `MAX_RELATIVE_PATH_BYTES` at the protocol/capture-request boundary (aligned with supported OS path/component limits), reject over-limit paths before cloning or native calls, and add boundary tests at max and max+1. Ensure the v2 schema and TypeScript client enforce the same byte/character semantics. This is a resource/input-bound finding, not an established path escape or authorization bypass.

### Reviewed controls and limitations

- The workspace factory dispatches to platform-specific retained-handle adapters and does not fall back to pathname-based capture. On Windows it converts the selected drive path to a volume-GUID root plus validated relative components, rejects UNC/traversal forms, and uses fixed-size output buffers. Windows path normalization has unit coverage; Unix factory tests exercise retained capture and symlink-root rejection. No factory-local authorization or approval is implied.
- The registry caps concurrent workspaces at 16, mints 256-bit random process-local handles, bounds collision attempts, supports explicit revocation, and does not expose root paths. Its lack of internal locking is explicitly tied to the current serial stdio request model; concurrency must not be added without synchronization/per-workspace serialization.
- The registry's wire handle is only an opaque lookup identifier, not a user-authentication factor or OS capability. Registration's direct adapter API relies on trusted in-process callers; the factory-selected path is the intended UI selection route.
- Snapshot payload construction and validation enforce a 10 MiB byte ceiling, length/digest agreement, portable relative paths and required metadata fields. The helpers explicitly disclaim secure acquisition and race prevention; those guarantees belong to the native adapters.
- Canonical snapshot binding bytes use a domain-separated v1 prefix and length-prefixed strings, include file kind, byte length, digest and opaque identity, and have a fixed-vector test. Callers must validate the snapshot before computing/using the digest.
- Portable path validation rejects absolute/traversal/ambiguous separators, Windows ADS syntax, control/forbidden characters, trailing dot/space and reserved device names. It is lexical validation only and is not filesystem containment.

### Status

No additional confirmed authorization bypass was found in these scoped modules. The relative-path field bound is a medium hardening requirement. The parent branch remains pending: this pass is another subset of its 83 changed paths, not a complete branch or independent security review. No source behavior was changed and no test run is newly claimed here.


## Linux snapshot adapter review — 2026-12-04

Reviewed the Linux retained-root snapshot adapter and its adversarial tests at the code content currently present on PR #140 / branch `build/authority-native-artifact-matrix`:

- `core/loco-core/src/linux_snapshot_adapter.rs` (blob `e3acc33691f9a7997e8228c2da4ed9b754f2ba8d`)
- Cross-checked `snapshot_payload.rs` (blob `2820ecf6998ac70fff2cfde90e1d619eba68bd00`), `portable_path.rs` (blob `251415ac450c7f43bd1c0c1c525e9867aea26f1a`), and `core/loco-core/Cargo.toml` (blob `1e0667cf002bd274836894b1cbb754f0181030fa`).

### Finding — medium: workspace-root filesystem type is not admitted or constrained

`LinuxWorkspaceSnapshotAdapter::new()` opens and retains a directory handle with `openat2`, rejects symlink components, and checks that the opened directory identity matches the canonical diagnostic path. However, it does not inspect the filesystem type associated with the retained root handle or enforce a tested filesystem support policy. `capture()` uses `RESOLVE_NO_XDEV`, which prevents traversal across mount points *below* the root; it does not constrain the filesystem on which the root itself resides. As written, the adapter can accept a root hosted on an unverified network, FUSE, overlay, or other filesystem whose identity, timestamp, cache-coherency, and mutation semantics have not been established for this design.

Required remediation before broad Linux support claims: define the supported filesystem/kernel matrix; identify the filesystem from the retained root handle (not by re-resolving a pathname); fail closed for unverified filesystem types or explicitly scope the adapter to a documented caller-enforced allowlist; and add positive/negative tests for each admitted and rejected type. Do not infer that `RESOLVE_NO_XDEV` provides filesystem-type admission.

This is a **support-boundary / assurance gap**, not a demonstrated path escape or authorization bypass. The openat2 resolution flags still provide the documented lexical/namespace protections within the tested environment; the unverified-root-filesystem question remains unresolved.

### Reviewed controls and adversarial coverage

- Root acquisition uses `openat2` with `NO_SYMLINKS | NO_MAGICLINKS`, checks the opened handle is a directory, and compares device/inode identity against the canonical diagnostic path. Capture is rooted at the retained handle and uses `BENEATH | NO_SYMLINKS | NO_MAGICLINKS | NO_XDEV`.
- Capture rejects non-regular files, hard-linked files under the strict provenance policy, files exceeding the request/global byte ceiling, and short/extra reads. It uses `O_NONBLOCK` to avoid blocking on FIFO opens, and compares device, inode, length, link count, mtime and ctime before/after the bounded read.
- Inspected tests cover symlinked/non-directory roots, retained-root survival after pathname replacement, regular and empty files, symlink/traversal and intermediate-symlink rejection, missing targets, hard links, FIFO rejection, exact/over byte limits, atomic replacement stress, intermediate-directory symlink swap stress, bind-mount crossing, and CI-prepared bind/tmpfs/distinct-filesystem root and crossing fixtures.
- The in-process bind-mount test intentionally returns early when the runner lacks mount permission; the dedicated ignored CI fixtures are needed to provide actual mount-boundary evidence. Do not count a permission-skipped local test as a passing mount assertion.
- Metadata-before/after comparison is explicitly best-effort, not an atomic filesystem snapshot guarantee. The captured-byte digest establishes the bytes returned, not a guarantee that a concurrent writer could not mutate the file during the read and restore observable metadata on every filesystem.

### Exact-head validation and status

- At the time of the source review, PR #140 was open/draft at head `4f89d04a24e130f8990eacbb9e850f21720623b3`; the subsequent documentation-only review update was committed as `4c4efbb3c2ad6277979cda253b1c0fc6de44d464`. The adapter code blob reviewed above was unchanged by that documentation update.
- Exact-head Authority Native Artifact Builds run [#47373835017](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47373835017) completed successfully: Linux x86_64, Windows x86_64, macOS arm64 and macOS Intel release builds, artifact uploads, VSIX packaging and executable archive-membership assertions all passed.
- This workflow did **not** run the Rust unit/adversarial test suite or Contract Validation. No exact-head test execution for the adapter's race/mount fixtures is claimed by this run. Require the Rust Core Tests and Contract Validation workflows on the current PR head, including applicable Linux bind-mount and distinct-filesystem fixtures, before treating test validation as complete.
- Keep the parent branch pending. This review covers the Linux adapter and its in-file tests, not all 83 changed paths, the inherited findings, or independent native security acceptance. No production filesystem support claim, write capability, merge or branch cleanup is authorized by this review.


## Approval-store and capture-to-approval integration review — 2026-12-04

### Reviewed source at the current parent branch code lineage

- core/loco-core/src/approval_store.rs (blob 1e704c8078cf48871789223341c0c16f887ab6c0)
- core/loco-core/src/approval_binding.rs (blob ae1da2f222d7a64daa52e8b805b8c481d309e6b9)
- core/loco-core/src/authority_protocol_v2.rs (blob cb1e7d8e6de59eac369cff29c6e13eb81b2dc498)
- core/loco-core/src/bin/loco_authority/authority_v2.rs (blob 22b01355cbe8931764883ecee037f1f0bdf03c29)
- core/loco-core/src/security_decision_contract.rs (blob 39b3060984c73eb56686d3ffcad427393db9bc06)
- core/loco-core/tests/sidecar_stdio.rs (blob 62164497a38fc4b1edc3c0802906b42726f515cb)
- src/core/rustSidecarClient.ts and src/__tests__/rustSidecarClient.test.ts (client blob c0a4f8a971017ae51230128c491f79eab2ebbde1)
- contracts/security-decision.schema.json (blob 95a9a84c5c8a89a08965a2fb112208e6b1cbe217)

### Findings and dispositions

1. **High — approval expiry is sampled before SQLite lock acquisition on this parent branch.** ApprovalStore::issue() samples Unix and monotonic time, computes expiry/deadline and performs snapshot freshness checks before acquiring TransactionBehavior::Immediate. consume() likewise samples both clocks and checks freshness before waiting for the immediate transaction. If a connection blocks on SQLite's busy handler, the stored TTL can be shortened and a consume can validate against timestamps sampled before the actual expiry. Persistent pruning also uses the pre-lock wall-clock cutoff. This is the same concrete post-lock freshness defect fixed in the separate PR #90 descendant; that fix is not present in this parent branch blob. Required: acquire the IMMEDIATE transaction, validate epoch, then sample both clocks and derive/check expiry and cleanup cutoffs; add deterministic two-connection lock-wait tests and clock-error rollback tests. Do not treat PR #90's separate fix as remediation of this branch until the fix is integrated and retested at the accepted parent head.
2. **High integration blocker — protocol v2 capture discards the trusted snapshot and never invokes ApprovalStore.** In authority_v2.rs, captureWorkspaceFile calls registry.capture_by_wire_handle, reads captured.bytes().len(), then explicitly drops captured; the response contains only captured and byteLength. There is no call to ApprovalStore::issue or consume, no binding from the evaluated proposal to a registered workspace/path, and no fresh recapture at consumption. The TypeScript API exposes policy evaluation and capture as separate operations, but capture returns no bytes or trusted binding and evaluation is not coupled to the capture. This is consistent with the documented read-only protocol milestone, but it means the current sidecar is not an approval-enforcement path. Keep it explicitly prototype-only; do not interpret policy allow, a capture acknowledgement, or a challenge object as approval or execution authority.
3. **Approval-binding controls reviewed:** validate_action_snapshot_binding rejects path mismatch, patch target digest absence/mismatch, and RunCommand; verify_approval_binding validates expiry, action digest and snapshot digest with constant-time byte comparison. The store generates random 256-bit challenge IDs, limits TTL, checks process epoch, persists single-use consumption transactionally, bounds database/page/WAL settings and persistent/in-memory challenge counts. These controls do not authenticate a human or protect SQLite against same-user tampering; the source explicitly requires platform ACLs and separate authenticator evidence.
4. **Medium contract mismatch remains — message required in Rust, optional in JSON Schema.** SecurityDecisionContract.message is a required String, while contracts/security-decision.schema.json omits message from its top-level required array. A schema-only consumer can accept a wire object that does not deserialize to the Rust DTO. Add message to required and a missing-field negative fixture, or deliberately change/version both contracts together.
5. **Raw-frame duplicate-key limitation remains.** Both v1 and v2 handlers parse incoming bytes into serde_json::Value before typed deserialization. Duplicate object keys can be collapsed before deny_unknown_fields and DTO validation. The inspected stdio tests serialize serde_json::Value fixtures and do not test raw duplicate-key frames. Reject duplicate keys during deserialization from the original frame bytes (including nested proposal/action objects) and add raw byte fixtures. The TypeScript recursive duplicate-key scanner on PR #177 does not fix this Rust-side parser boundary.

### Test and validation disposition

- The approval-store unit tests cover normal issue/consume, expiry, monotonic-only expiry, bounded retention/capacity, storage limits and legacy-row migration. The inspected parent-branch tests do not exercise time advancing while waiting for SQLite's IMMEDIATE lock; this is why the post-lock finding remains valid on this code lineage.
- The v2 stdio integration test confirms registration/capture/revocation and that capture responses omit bytes and snapshot digests. It does not test any approval issuance/consumption integration because no such handler path exists.
- No new test run is claimed for this source review. The exact-head native-artifact workflow previously recorded for this branch is packaging/build evidence only, not Rust protocol or approval test evidence.
- Separate PR #90 exact code head 61330e6564e6067a56bfd0ff582dffefc72d6c9d contains a post-lock correction and deterministic file-backed lock-wait tests, but its Rust Core Tests run #47366482273 is still queued pending macOS job 145197437364. Ubuntu and Windows jobs are successful; Ubuntu's real bind-mount and distinct-filesystem fixtures passed, and Windows' real NTFS mountpoint fixture passed. This evidence is specific to PR #90's head and must not be attributed to this parent branch.

### Status

This review adds no runtime source changes. Keep build/authority-native-artifact-matrix pending: the approval-store defect is unresolved on this branch, capture-to-approval integration is intentionally absent, raw Rust duplicate-key rejection remains open, the schema mismatch remains open, and the complete 83-path ledger plus independent review are not complete.


## Rust stdio raw-frame parser and contract review — 2026-12-04

### Exact source scope
- core/loco-core/src/bin/loco-authority.rs — blob 2bb2d19c91ac24363b52e1afffd6a6c84f251abe
- core/loco-core/src/bin/loco_authority/authority_v2.rs — blob 22b01355cbe8931764883ecee037f1f0bdf03c29
- core/loco-core/tests/sidecar_stdio.rs — blob 62164497a38fc4b1edc3c0802906b42726f515cb
- core/loco-core/Cargo.toml — blob 1e0667cf002bd274836894b1cbb754f0181030fa
- contracts/sidecar-stdio.schema.json — blob 533375e7a633958cd5143eb4d95b27c7c5ab4116
- contracts/tests/test_sidecar_stdio_schema.py — blob 43e5eb537803c8a12c534815468a82adf84bafb7
- src/core/rustSidecarClient.ts and src/__tests__/rustSidecarClient.test.ts — client/test blob c0a4f8a971017ae51230128c491f79eab2ebbde1

### Findings

1. **High — duplicate JSON object keys are not rejected on either Rust protocol version.** The v1 dispatcher parses each frame into serde_json::Value, then selects message type and converts with from_value. The v2 handler follows the same Value-first pattern for the hello and every subsequent frame. serde_json::Value map construction does not preserve duplicate members as a representation that the typed DTO can later reject; a malicious raw frame can therefore exploit parser differentials such as repeated protocolVersion, messageType, requestId, proposal/action members, or nested fields. deny_unknown_fields does not address duplicate names after this conversion. The stdio integration tests construct frames by serializing Value objects, so they cannot represent duplicates. Required: parse the original byte slice with a duplicate-aware deserializer that rejects repeated keys recursively at every object depth before routing or DTO construction; add raw byte fixtures for duplicates at envelope, client, proposal, action, and nested objects for both v1 and v2. Include escaped-equivalent keys (for example "requestId" and "\u0072equestId") to ensure comparison occurs on decoded key strings.
2. **High — the published sidecar stdio JSON Schema describes only v1 while the shipped binary negotiates and implements v2.** The schema's oneOf contains v1 hello/evaluate/shutdown and response definitions only. It does not describe v2 hello, registerWorkspace, captureWorkspaceFile, revokeWorkspace, or their responses, although the binary dispatches protocol 2.0 and the TypeScript client requires v2 and the v2 capability set. A schema consumer therefore cannot validate the current production wire path using this contract; it may reject legitimate v2 frames or validate only legacy v1 behavior. Add versioned v2 definitions and examples or split versioned schemas with an explicit index, then test every implemented request/response against the matching version. Do not silently broaden v1 definitions.
3. **Medium — v2 frame limit is not represented by a single shared contract/test constant.** Both binary entry points independently declare a 12 MiB frame cap and read at most cap+1, rejecting oversized and unterminated frames. The inspected integration test exercises only the v1 oversized-frame path. Add a v2 oversized, unterminated, blank-frame and boundary-size set, and centralize/document the shared limit to prevent version drift.
4. **Medium — v2 request-id/session boundary coverage is incomplete in process-level tests.** The v2 session type has state-machine unit coverage elsewhere, but sidecar_stdio.rs process integration tests cover a successful lifecycle and a pre-handshake operation; they do not exercise duplicate IDs, repeated hello, post-shutdown requests, request-count ceiling, raw malformed UTF-8/JSON, unknown fields, or all cross-version message combinations through the actual v2 binary loop. Add process-level raw-frame cases to prove the state machine is wired into both protocol handlers.
5. **Client parser observation:** the TypeScript client uses JSON.parse on child stdout and validates the resulting object envelope, exact response fields and request correlation. JSON.parse also collapses duplicate object keys; the reviewed client tests do not supply raw duplicate-key output frames. A recursive duplicate-aware parser is needed if the parent treats child output as an independently validated trust boundary. This does not substitute for the Rust request-side fix.
6. **Positive controls:** read_frame uses BufRead::take(cap+1), requires a newline terminator and rejects empty frames; the process has request-ID uniqueness and request budgets; v1 DTOs deny unknown fields; v2 DTOs deny unknown fields; stdout is reserved for protocol frames and diagnostics go to stderr. These controls do not cure duplicate-key ambiguity or missing v2 schema coverage.

### Test disposition
- Existing Rust integration tests exercise v1 handshake/evaluate/shutdown, evaluation-before-handshake, unknown nested proposal fields, duplicate request IDs, v1 oversized frames, and v2 register/capture/revoke/shutdown plus a v2 pre-handshake operation.
- The schema test suite exercises v1 only, including nested proposal and unknown-field rejection. It has no v2 schema fixtures because the published schema contains no v2 definitions.
- No tests were executed in this source-review pass; no green test status is claimed. The branch's artifact-build workflow is not evidence of these parser or contract tests.

### Status
Keep build/authority-native-artifact-matrix pending. Duplicate-key rejection is a high-severity parser-boundary defect; the v1-only schema is a high-severity contract coverage gap for the implemented v2 protocol; v2 framing and process lifecycle tests need expansion. This pass changes documentation only, not runtime code. Do not enable writes, commands, or approval claims.


## Protocol v2 DTO, TypeScript parity and schema-harness review — 2026-12-04

### Exact source scope
- core/loco-core/src/authority_protocol_v2.rs — blob cb1e7d8e6de59eac369cff29c6e13eb81b2dc498
- core/loco-core/src/authority_protocol_v2_session.rs — blob a71e3e4cae1e9cca863c4cfad5dc5453ad3628f4
- src/core/rustSidecarClient.ts — blob 7c5c96408fee7d94d3d891b02fcab8fe5abe7e4d
- src/__tests__/rustSidecarClient.test.ts — blob c0a4f8a971017ae51230128c491f79eab2ebbde1
- contracts/sidecar-stdio.schema.json — blob 533375e7a633958cd5143eb4d95b27c7c5ab4116
- contracts/tests/test_sidecar_stdio_schema.py — blob 43e5eb537803c8a12c534815468a82adf84bafb7

### Findings and parity notes

1. **High — no v2 schema or schema validation fixtures exist in the repository path reviewed.** The only contracts/sidecar-stdio.schema.json is v1-only. Attempts to retrieve likely standalone v2 schema paths (contracts/authority-protocol-v2.schema.json and contracts/workspace-capture.schema.json) returned not found at this exact branch head. The Python harness loads only the v1 sidecar schema and action-proposal schema, and every test fixture is v1. This confirms the prior v2 contract coverage gap rather than a naming-only discrepancy.
2. **Medium — relative-path byte limit remains absent across Rust and TypeScript.** CaptureWorkspaceFileRequestV2::validate() applies portable lexical validation but no explicit byte-length ceiling. RustSidecarClient.captureWorkspaceFile() checks handle, path grammar and maxBytes but likewise has no path byte cap. The overall frame cap bounds the total request, but a long path can still incur DTO/string allocation and validation before native filesystem rejection. Add a shared documented MAX_RELATIVE_PATH_BYTES, enforce it before native calls/cloning, and test exact max/max+1 in Rust and TS; mirror the rule in v2 schema.
3. **Medium — error-message maximum differs between published v1 schema and TypeScript response validation.** contracts/sidecar-stdio.schema.json allows error.message up to 1024 characters, while the TypeScript client accepts at most 512. This may cause the schema to accept an error response the client rejects. Align the contract and client on one explicit bound and add max/max+1 fixtures. Current Rust handlers emit fixed short error strings, but the wire contract should still be consistent.
4. **Medium — frame byte boundary convention needs an explicit cross-language test.** Rust read_frame counts the newline in read_until and rejects count greater than MAX_FRAME_BYTES; TypeScript checks newline + 1 greater than MAX_FRAME_BYTES. These appear aligned for complete frames, but the published schema cannot express framing and current process tests only assert a v1 over-limit case. Add cross-implementation exact-boundary and max+1 raw byte tests, including CRLF, and centralize/document whether the cap includes the line terminator.
5. **Low/coverage — v2 DTO/session unit tests are stronger than v2 process integration tests.** DTO tests cover selected-root, display-name, handle, portable path, byte limit, version and unknown-field behavior; session tests cover handshake, duplicate IDs, terminal shutdown and request budget. TypeScript tests cover v2 handshake, operation acknowledgements, path/handle/capture bounds, response IDs, timeouts, cancellation and serialization. However, response schemas are handwritten hasExactKeys checks, and process integration tests do not cover the full set of those invalid cases. Preserve these as separate unit/client/process gates.
6. **Positive parity:** Rust and TypeScript both use protocol 2.0, a 12 MiB frame ceiling, a 10 MiB capture ceiling, 4096 request budget, 128-character request IDs, 4096-byte selected-root limit, 128-byte display-name limit, 64-character lowercase-hex handles, and portable relative-path lexical checks. Both keep captures acknowledgement-only; client comments explicitly state that policy allow is not execution authority.
7. **Response contract caveat:** Rust declares serializable v2 response DTOs but the reviewed handler emits serde_json::json! values directly. The schema harness does not instantiate/validate these response shapes. Add response fixtures generated from the same field contract and validate exact key sets and field constraints for hello, registration, capture, revocation, shutdown and error responses.

### Test disposition
- Inspected existing Rust DTO/session unit tests, TypeScript client tests and Python schema harness; no tests were executed in this review pass.
- No v2 JSON Schema was found at the likely contract paths. Do not describe the existing v1 schema tests as validating v2.
- No runtime code was changed; no CI or test-green claim is made.

### Status
Keep the parent branch pending. The v2 schema/response contract gap, duplicate raw JSON key handling, relative-path byte ceiling, error-message bound mismatch and exact frame-boundary coverage remain open. Details are scoped findings, not authorization bypasses or evidence that the read-only capture prototype provides approval.


## macOS and Windows native snapshot adapter parity review — 2026-12-04

### Exact source scope
- core/loco-core/src/macos_snapshot_adapter.rs — blob a9bc99a60e6776419c1757d5c9d53a3ef0ae8c54
- core/loco-core/src/windows_root_handle.rs — blob d0c2a52fc4ffab7375f8dfb57a530d8e1ae3211f
- core/loco-core/src/snapshot_payload.rs — blob 2820ecf6998ac70fff2cfde90e1d619eba68bd00
- core/loco-core/src/portable_path.rs — blob 251415ac450c7f43bd1c0c1c525e9867aea26f1a
- Exact PR #140 head before this documentation update: d2bd88247eaca90593a52a5062b6883588f6995c.

### macOS adapter review
- Root admission is descriptor-relative from `/`, rejects symlink components, and admits only APFS using fstatfs on the retained root handle. It retains both st_dev and opaque f_fsid identity; descendant directory and file handles are checked against both. The root's no-firmlink descriptor path is diagnostic/containment evidence, not treated as a capability.
- Capture uses openat relative to retained directory descriptors with O_NOFOLLOW; final files use O_NONBLOCK; rejects non-regular files, hard links, over-limit/short reads and detectable metadata changes. Snapshot construction remains bounded and validates shared payload shape.
- Firmlink handling uses F_GETPATH_NOFIRMLINK and getattrlistbulk ATTR_CMNEXT_NOFIRMLINKPATH observations, followed by retained-handle filesystem identity checks. Parser helpers use checked offsets, record and payload bounds, NUL termination and required-attribute checks. Tests include malformed attrreference records, missing attrs, path containment, symlink aliases, independent directory scan offsets under concurrency, root/descendant capture, hard links, metadata mutation, intermediate-directory symlink swap, System/Data firmlink identity and an ignored real nested-APFS mount fixture.
- **Medium assurance limitation — metadata checks are not an atomic snapshot.** Before/after identity, size, link-count, mtime and ctime checks detect many concurrent changes but cannot prove a point-in-time immutable view against all filesystem/cache semantics. Keep the documented best-effort boundary and require a filesystem snapshot or stronger consistency contract if atomic content is a requirement.
- **Test-fixture limitation:** `rejects_nested_apfs_volume_mount` is ignored and requires `LOCO_MACOS_MOUNT_WORKSPACE`; its assertion is only covered when the workflow provisions and explicitly runs the fixture. Do not count the test source alone as executed evidence.

### Windows adapter review
- Explicit support gate is Windows x86_64 only (compile_error on other Windows architectures); volume admission requires a canonical Volume GUID root, fixed drive type and NTFS filesystem. It uses FILE_ID_INFO 128-bit file IDs plus volume serial and compile-time x64 ABI layout assertions for manual NT declarations.
- Workspace descendants are opened one component at a time relative to retained directory handles via NtCreateFile, OBJ_DONT_REPARSE and FILE_DIRECTORY_FILE. Reparse attributes are independently checked; descendant directory handles omit FILE_SHARE_DELETE to pin directory names. Final file handles share read only, denying write/delete sharing during capture. Reads are bounded, require exact initial size and compare identity, size, link count, attributes, creation time and last-write time before/after.
- Adversarial tests inspected include NTFS allowlist, canonical volume-root grammar, DOS/UNC/mounted-folder rejection, unsafe components, retained directory rename blocking, directory symlink/reparse rejection, real NTFS junctions, final symlink rejection, hardlinks, directories, oversize, file mutation, junction replacement race, stable full file IDs, incompatible sharing and real NTFS mountpoint fixture.
- **Medium portability limitation — native ABI and filesystem support are intentionally narrow.** The manual NT structures/calling convention are gated to x64 and NTFS only. This is a defensible fail-closed support boundary, but arm64 Windows and non-NTFS volumes are unsupported and must remain explicitly unavailable until separately validated. The four-platform artifact workflow's Windows x86_64 build does not establish Windows arm64 support.
- **Test-fixture limitation:** real mountpoint behavior is tested only by the Windows NTFS mountpoint CI fixture; local or generic unit tests do not replace that fixture. Symlink creation tests can return early if the runner lacks permission, so the dedicated successful CI evidence must be checked rather than inferred from the test declaration.

### Cross-platform findings and disposition
1. **No newly demonstrated path escape or authorization bypass in the reviewed macOS/Windows code.** Both adapters are read-only, handle-relative and fail closed on unsupported roots/reparse or symlink boundaries. This is a scoped source review, not an independent native-code audit.
2. **Medium — content snapshot atomicity remains unproven on both platforms.** Metadata-before/after checks and Windows share-mode pinning are strong race controls, but they do not create a universal filesystem snapshot primitive. The macOS adapter explicitly documents this limitation; Windows denies concurrent write/delete sharing for the opened file, but the exact guarantees still depend on supported NTFS/Windows semantics. Keep the assurance claim bounded to tested environments.
3. **Medium — support matrix must stay explicit.** macOS APFS only; Windows x86_64 + fixed NTFS only; Linux root filesystem admission remains unresolved from the earlier review. Do not generalize these adapters to arbitrary filesystems, network/FUSE/overlay volumes, Windows arm64 or untested platforms.
4. **Medium — test evidence is fixture-dependent.** macOS nested APFS mount test is ignored absent workflow fixture; Windows real NTFS mountpoint fixture must be run. Record actual job steps/results, not just test presence. Also distinguish platform release-artifact builds from Rust adversarial test execution.

### CI reconciliation
- PR #140 exact-head run discovered for the reviewed code/doc head d2bd88247eaca90593a52a5062b6883588f6995c: Authority Native Artifact Builds run #47379748068 was **in progress** at review time. Prior completed run #47373835017 passed Linux x86_64, Windows x86_64, macOS arm64 and macOS Intel builds and VSIX package checks, but did not run Rust tests or Contract Validation. No new Rust test run is claimed here.
- PR #90 remains separate: Contract Validation #47366482266 succeeded; Rust Core Tests #47366482273 remains queued with macOS job 145197437364 queued, Ubuntu and Windows successful. Do not attribute PR #90 results to PR #140.

### Status
- Scoped macOS and Windows source/test review completed; no runtime source changed and no tests were executed in this review pass.
- Keep build/authority-native-artifact-matrix pending full 83-path review and open findings. The macOS/Windows platform scope is recorded with support and test caveats; Linux filesystem admission, duplicate JSON keys, v2 schema, path byte ceiling, approval freshness and capture-to-approval integration remain open.


## Native acquisition call-site and CI fixture-wiring review — 2026-12-04

### Exact source scope
- core/loco-core/src/workspace_factory.rs — blob ebf3bd24f0f2a7f61409e9955a52293d874ee507
- core/loco-core/src/workspace_registry.rs — blob 7f6a621710c9a182d45e01d65dcd07313a0ccab2
- core/loco-core/src/bin/loco_authority/authority_v2.rs — blob 22b01355cbe8931764883ecee037f1f0bdf03c29
- core/loco-core/src/bin/loco-authority.rs — blob 2bb2d19c91ac24363b52e1afffd6a6c84f251abe
- core/loco-core/src/linux_snapshot_adapter.rs — blob e3acc33691f9a7997e8228c2da4ed9b754f2ba8d
- core/loco-core/src/workspace_fs.rs — blob f6ea20dfeef3186246231ddcaeb9ea0a53bdc12c
- core/loco-core/src/workspace_snapshot.rs — blob 5d79ca5c9d41e2c9578d8db6d22662c1d23a2806
- .github/workflows/authority-native-artifact-builds.yml — blob ed1fb8546d73587857f3d55587f0543fe8e2aa3d
- .github/workflows/rust-core-tests.yml — blob ce52334e43ef88ebc649714fcebbb4f84b1f49ff

### Native acquisition call graph and findings
1. **Factory dispatch:** create_workspace_adapter() accepts an explicit selected root and delegates to Linux openat2, macOS retained-descriptor/APFS, or Windows volume-GUID/NTFS adapter. Unsupported OSes fail closed. Windows conversion rejects UNC/traversal and derives a volume GUID plus relative path using bounded Win32 buffers. Factory comments and tests correctly distinguish a retained root handle from approval or execution permission.
2. **Registry lifecycle:** WorkspaceRegistry owns adapters and their retained root handles until revocation/drop, caps registrations at 16, mints 256-bit random process-local handles with bounded collision retries, and exposes only bounded capture/revoke. It deliberately has no lock because current stdio handling is serial. If request concurrency is added, explicit synchronization and capture serialization are required. Handles are lookup identifiers, not OS capabilities or authentication.
3. **v2 call site:** registerWorkspace validates the request then calls register_selected_workspace(selected_root); captureWorkspaceFile validates the relative path/limit, captures through the wire handle and immediately drops the CapturedWorkspaceSnapshot, returning only captured=true and byteLength. No file bytes or trusted metadata cross the protocol. This confirms the read-only boundary, but also confirms the previously recorded integration gap: the handler does not bind capture to ApprovalStore issue/consume, a policy proposal, or fresh recapture at approval consumption.
4. **High trust-boundary gap — selected-root provenance is not authenticated by this call graph.** The sidecar validates the selected_root string and acquires a native handle, but this code does not itself prove that the string came from a genuine host UI selection gesture or authenticate the stdio peer. Treat the selection as trusted only under an explicitly documented and tested host/sidecar process boundary. Do not describe registration or the opaque handle as user authentication. Add a host-to-sidecar trust contract and negative process tests before any privilege-bearing operation is enabled.
5. **Linux root filesystem limitation remains:** openat2 root admission uses NO_SYMLINKS and NO_MAGICLINKS, verifies the retained directory against canonical-path metadata, and descendant capture uses BENEATH, NO_SYMLINKS, NO_MAGICLINKS and NO_XDEV. Root admission does not inspect/allowlist the filesystem type of the retained root itself. NO_XDEV constrains descendants, not the root's hosting filesystem. Keep the prior medium finding: define and enforce a tested root filesystem support matrix or fail closed for unsupported filesystem semantics.
6. **Legacy path-based helper remains isolated:** workspace_fs.rs explicitly documents the path-validation-to-open TOCTOU and says it is not wired into agent execution. Do not route privileged reads/writes through it; use only the native retained-handle adapters. workspace_snapshot.rs validates contract fields only and is not acquisition evidence.

### Workflow fixture wiring and executed evidence
1. **Authority Native Artifact Builds workflow:** trigger filters cover core/loco-core and the workflow file. Its jobs compile four release targets and package/inspect the VSIX. It contains no Rust unit tests, adversarial fixture setup, or Contract Validation. Successful artifact build/package jobs must not be reported as native security-test evidence.
2. **Rust Core Tests workflow wiring:** the workflow provisions and explicitly invokes ignored Linux real bind-mount, distinct ext4 filesystem, tmpfs descendant, tmpfs root and bind-mounted root fixtures; it provisions and invokes a real Windows NTFS volume-mountpoint fixture; and it provisions and invokes the ignored nested APFS volume fixture on macOS. Setup and teardown steps are present. The workflow path filters include Rust source and native C probes for pull requests; the push filter does not include the Windows C probe path, a previously recorded workflow-trigger coverage gap.
3. **PR #90 run #47366482273 exact code head:** overall conclusion is failure because the macOS job 145197437364 was cancelled. Ubuntu job 145197440724 succeeded and executed the real Linux bind-mount and distinct-filesystem fixtures; Windows job 145197439893 succeeded and executed the real NTFS mountpoint fixture. These are positive platform-specific results, not a green cross-platform matrix. The macOS nested APFS fixture was not run in this run.
4. **PR #140 run #47380193984 exact current head c8ae00d4dde5b8851f20559c9a02997010de1d7b:** Linux x86_64, Windows x86_64 and macOS Intel release-build jobs succeeded when polled; macOS arm64 remained queued. This run is artifact-only and does not execute the Rust fixture workflow. Do not claim it is complete or use it as a security test result until the final job concludes.

### Review disposition
- No new native path escape was demonstrated in this scoped call-site review. The principal unresolved issue is provenance/authentication of selected-root registration at the host/sidecar boundary, in addition to the previously documented Linux root filesystem support and capture-to-approval integration gaps.
- The workflow YAML contains explicit setup and invocation for the ignored platform fixtures; however, execution evidence is platform/run-specific. Linux and Windows fixture steps passed on PR #90's run; macOS was cancelled. PR #140's artifact build does not substitute for these tests.
- No runtime source was changed and no tests were executed in this review pass. This is a scoped source/workflow review, not a full independent native security audit.
- Keep the parent branch pending full 83-path review. Keep writes, patch application, commands and human-approval claims disabled until the host selection trust boundary, native support matrix, authenticated approval, fresh snapshot binding and independent review are accepted.


### CI status correction — 2026-12-04
- Final poll of PR #140 run #47380193984: Linux x86_64, Windows x86_64 and macOS Intel artifact builds succeeded; macOS arm64 was **cancelled**, and the dependent VSIX packaging job was also **cancelled**. Therefore the run is not green and the four-target artifact/package gate is incomplete. The documentation-only update moved PR #140 to head de04f246d44564964314a306edfd6592cd7b97fc; the workflow path filter covers core/loco-core and its own YAML, so this docs-only head did not itself trigger another artifact run.
- Final poll of PR #90 run #47366482273: overall failure due to the macOS Rust Core Tests job being cancelled; Ubuntu and Windows passed as recorded above. Obtain a fresh, non-cancelled macOS run before treating the platform matrix as complete.


## Workspace path, unified-diff grammar and execution-boundary review — 2026-12-04

### Exact source scope
- core/loco-core/src/path_validation.rs — blob e17faa6418160679c419328c7b7eb86afdeb1659
- core/loco-core/src/portable_path.rs — blob 251415ac450c7f43bd1c0c1c525e9867aea26f1a
- core/loco-core/src/patch_validation.rs — blob 2612e797112b8b7a60ae6ab520fe18ce1491c26d
- core/loco-core/src/lib.rs — blob 8ac42d57be1d4bb0a56b5ee61ed35dd40331c327
- core/loco-core/src/workspace_fs.rs — blob f6ea20dfeef3186246231ddcaeb9ea0a53bdc12c
- src/core/locoAgent.ts — blob 974f6f264af65d9c40fbbf53452bcf7342fac647
- src/core/threeWayMerge.apply.ts — blob 152827812825531db60202806d3469624ea6b8cf
- src/threeWayMerge.ts — blob 144af2afbe10b9f73cda926fb6b5f67b8bd3623c
- src/runners/powershellRunner.ts — blob 6dbe44d552bfe913e833d74b955f48ab2b717e51
- src/extension.ts — blob 4036c08451cf1cf20edae9f842df4ab2c44ddc1b
- core/loco-core/src/bin/loco_authority/authority_v2.rs — blob 22b01355cbe8931764883ecee037f1f0bdf03c29
- src/core/rustSidecarClient.ts — blob 7c5c96408fee7d94d3d891b02fcab8fe5abe7e4d

### Path validation findings
1. **Path validator is lexical/canonical-path preflight, not a retained-handle capability.** validate_workspace_path canonicalizes the root and existing prefixes, then appends a missing suffix. It explicitly documents that later operations must revalidate and use race-resistant primitives. workspace_fs then separately performs metadata(path) and File::open(path), leaving the documented TOCTOU. Keep this helper out of privileged execution.
2. **Medium — dangling-symlink/missing-tail ambiguity.** canonicalize_with_missing_tail uses Path::exists(), which follows symlinks and reports false for a dangling symlink. A candidate beneath a dangling symlink can therefore be treated as a missing lexical suffix and returned as if it were beneath the root. A later create/open through that path may follow the link if its target becomes available. Current workspace_fs is read-only and explicitly not wired to execution, so this is not demonstrated as an active production escape; nevertheless the helper is unsafe as a future write-target validator. Use symlink_metadata/component-wise handle-relative traversal and reject symlink components, including dangling links.
3. **Positive:** portable_path.rs is the stricter shared cross-platform lexical validator used by policy and TypeScript sidecar client. It rejects traversal, absolute/ambiguous separators, Windows ADS/reserved names, controls and invalid portable components. This remains lexical validation only; it does not establish workspace containment or race resistance.

### Unified-diff validation findings
1. **High — hunk range grammar and offsets are not validated.** range_count strips only the leading '-' or '+' and parses the count after a comma, defaulting to one when there is no comma. It never parses or validates the range start, permits malformed starts such as non-numeric values and zero/otherwise invalid starts, and does not verify that hunk offsets are consistent with target line count. The single-hunk test suite covers count mismatch and invalid body lines but not malformed range tokens, start offsets, overflow/boundary cases or range/header grammar. Treat validate_patch_proposal as incomplete envelope validation, not a strict unified-diff parser.
2. **Medium — hunk body structure is only partially checked.** It counts context/deletion/addition lines and ignores any line beginning with backslash; it does not fully validate the exact no-newline marker grammar or ensure the closing @@ delimiter and trailing syntax are well formed. It rejects additional hunk headers and multiple files, which is a useful fail-closed restriction.
3. **Digest and target binding:** expected digest is required by this Rust function and compared to target bytes case-insensitively; the schema previously recorded has optional expectedTargetSha256, so schema and runtime contract remain mismatched. Digest validation accepts uppercase hex. The path header is checked against the caller-provided relative_target, but this is not filesystem containment or authorization.
4. **Not wired into policy or application:** lib.rs evaluates ProposePatch by portable path syntax, patch nonempty/1 MiB size, then returns ApprovalRequired; it does not call validate_patch_proposal or bind the expected target digest. This is a policy decision only, not a verified patch.
5. **No Rust patch application exists in this crate.** threeWayMerge.apply.ts is a separate TypeScript text merge implementation, not a unified-diff parser and not connected to validate_patch_proposal. Its output is written by LOCOAgent.applyPatch directly through vscode.workspace.fs.writeFile.

### Execution-boundary review
1. **Critical integration finding — a direct extension write path bypasses the Rust approval/native acquisition boundary.** LOCOAgent.applyPatch(filePath, patch, baseSnapshot) reads the supplied absolute file path using vscode.workspace.fs.readFile, runs applyThreeWayMerge, then writes merged content to the same URI using vscode.workspace.fs.writeFile. This method does not call RustSidecarClient, native workspace registration/capture, ApprovalStore, validate_patch_proposal, expected-target digest verification, or an explicit approval gate. The active extension command currently shown calls runTask and not applyPatch, so the review establishes an exposed callable method and direct write capability in the agent class, not proof that an untrusted provider response currently invokes it. Remove/disable this method or route it through a single authenticated approval + retained-handle executor before any provider-controlled patch can reach it.
2. **High — arbitrary shell command surface is wider than the Rust policy boundary.** LOCOAgent.executeShell maps two exact command strings to read-only Git argument arrays, which is appropriately constrained for its current call sites. PowerShellRunner.run accepts arbitrary script text and displays a modal confirmation before executing powershell.exe -Command. No call site from extension.ts was found in the inspected extension wiring. The modal is a user confirmation prompt, not a Rust approval challenge, target binding, or command allowlist. Keep it disconnected from provider-controlled content and do not treat the modal as the controlled-write approval system.
3. **Current active extension command:** extension.ts constructs LOCOAgent and calls runTask; runTask reads through VS Code workspace.fs, invokes only the exact read-only Git status command, and asks the provider for text. The current path inspected does not invoke applyPatch or PowerShellRunner. This narrows exposure but does not make the direct write method safe for future wiring.
4. **v2 authority remains separate:** protocol v2 evaluate returns a policy decision; register/capture/revoke expose native read-only workspace capture. No patch apply or command execution endpoint is present. The Rust crate-level documentation explicitly states it does not execute commands or read/write workspace files. Do not conflate prototype policy decisions with execution authorization.

### Review disposition and required remediation
- **Critical:** eliminate or hard-gate LOCOAgent.applyPatch direct vscode.workspace.fs.writeFile path before connecting provider output to it.
- **High:** replace incomplete unified-diff range parsing with a strict parser that validates signed start/count grammar, bounds/overflow, old/new line accounting, target line ranges, hunk terminators and no-newline markers; add adversarial regression tests.
- **Medium:** make path validation reject dangling symlinks using symlink_metadata and component-wise handle-relative resolution; never use pathname validation followed by a separate privileged open/write.
- **High:** ensure provider-controlled commands cannot reach PowerShellRunner; its modal prompt is not a substitute for the approval protocol.
- No runtime source was changed and no tests were executed in this review pass. The findings are source-review results only; no exploit was executed. Parent branch remains pending full 83-path review and independent secondary audit.


## Coding-review continuation — 2026-12-04 (provider/webview to privileged sink reachability)

### Exact-head scope
- Reviewed current code at branch `build/authority-native-artifact-matrix`, exact PR #140 head `0f4ececa4a8ce70c5080ae20a3313d222ebbf64e`.
- Reviewed `src/core/locoAgent.ts` (blob `974f6f264af65d9c40fbbf53452bcf7342fac647`), `src/runners/powershellRunner.ts` (blob `6dbe44d552bfe913e833d74b955f48ab2b717e51`), `src/ui/webview/index.ts` (blob `6c97fdb93323594ccba4cf31fb1d6872676152ed`), `src/extension.ts` (blob `4036c08451cf1cf20edae9f842df4ab2c44ddc1b`), and `src/providers/providerManager.ts` (blob `dfbb4f7d843e43fde9d669e04d5552343636526e`).
- Repeated repository code searches for `applyPatch`, `PowerShellRunner.run`, `new PowerShellRunner`, `PowerShellRunner`, `applyThreeWayMerge` and `runTask(`; results showed the implementation/declaration sites and the two active `runTask` call sites, but no call site for either privileged sink.

### Data-flow findings and accurate reachability statement
1. **Active UI -> provider path:** `src/ui/webview/index.ts` accepts a webview message when `message.prompt` is a string, trims it, gathers the active editor context and calls `agent.runTask(...)`. Its generated webview posts only `{ type: 'prompt', prompt: value }`. The webview listener does not dispatch a returned provider string into a patch or command method.
2. **Command -> provider path:** `src/extension.ts` registers `loco.runAgent`, obtains a prompt through an input box (or command argument), and calls `agent.runTask(...)`. It also registers settings/history commands. No call to `applyPatch` or `PowerShellRunner.run` was found in this active entry point.
3. **Provider boundary:** `LOCOAgent.runTask` builds context and calls `ProviderManager.generate`; provider output is stored in history and returned to the caller as text. `ProviderManager.generate` selects a provider and returns its string. In the inspected wiring, the result is displayed/logged as text; there is no provider-output-to-write/command dispatch.
4. **Direct write sink remains exposed:** `LOCOAgent.applyPatch(filePath, patch, baseSnapshot)` still performs path-based `vscode.workspace.fs.readFile`, a TypeScript three-way merge, then `vscode.workspace.fs.writeFile`. It is a public class method, accepts a caller-selected path and patch, and has no Rust-sidecar, native retained-handle, digest, approval-store or target-revalidation call. Repository-wide search found no caller in the indexed source at this head. Therefore this is an exposed callable direct-write method / future integration hazard, **not evidence that the active provider/webview flow currently reaches it**.
5. **Command sink remains exposed:** `PowerShellRunner.run(script)` accepts arbitrary script text and executes `powershell.exe -Command` after a modal confirmation. Repository-wide search found no call site in the inspected source. The modal is not a Rust approval challenge, command allowlist, execution-token check or target binding. There is no observed active provider-to-PowerShell call path at this head.
6. **Recommended disposition:** remove/disable `LOCOAgent.applyPatch` and the unused `PowerShellRunner` until the single approved Rust-owned execution boundary exists; at minimum, enforce that neither is callable from provider output, add static regression gates that fail if new call sites appear, and test the source-to-sink graph. Do not connect the provider response handler to either sink as a convenience feature.

### Residual risks and limits
- This was a source-level inspection of the listed files plus repository-indexed code-search results, not an exhaustive language-aware whole-program call-graph analysis. Dynamically constructed references, generated code, unindexed files or reflection could evade text search; no claim of formal non-reachability is made.
- `runTask` separately reads `job.filePath` through `vscode.workspace.fs.readFile` and supplies the resulting text to the provider. This is a read path with no retained-handle confinement in this TypeScript method; it must not be confused with the Rust native snapshot/capture boundary.
- Previously recorded incomplete Rust unified-diff grammar, schema/expected-digest mismatch, missing policy-to-validator wiring, capture-to-approval integration, selected-root provenance and Linux root-filesystem admission findings remain open.
- No runtime source was changed and no tests were run in this review pass. No exploit was executed. This is implementation-author source review, not independent security approval.

### Branch/PR status
- Live branch inventory: **180 unique branch names** (100 on page 1 and 80 on page 2). The existing tracker register contains 180 unique rows with 0 missing and 0 stale branch names.
- Exact-head register accounting remains **56 reviewed / 124 pending / 180 total**; this scoped review does not complete the parent branch's 83-path ledger. **All branches reviewed: NO.**
- PR #140 remains open/draft at the reviewed head. No PR was merged/closed and no branch was deleted.
- Next: continue with the remaining parent-branch Rust schema/approval call sites and then take the next pending exact-head branch from the register. Keep write/patch/command execution disabled pending remediation and independent review.


## Coding-review continuation — 2026-12-04 (Rust decision schema and approval lifecycle call sites)

### Exact-head scope
- Reviewed PR #140 parent branch `build/authority-native-artifact-matrix`; current PR head at review start: `ef2c3faa4a1c2e94f27203206dace1a351432fc1`.
- Inspected:
  - `core/loco-core/src/authority_protocol_v2.rs` — blob `cb1e7d8e6de59eac369cff29c6e13eb81b2dc498`
  - `core/loco-core/src/authority_protocol_v2_session.rs` — blob `a71e3e4cae1e9cca863c4cfad5dc5453ad3628f4`
  - `core/loco-core/src/approval_binding.rs` — blob `ae1da2f222d7a64daa52e8b805b8c481d309e6b9`
  - `core/loco-core/src/approval_clock.rs` — blob `2233ea4b892caab3a83d07ab39885788135db588`
  - `core/loco-core/src/approval_store.rs` — blob `1e704c8078cf48871789223341c0c16f887ab6c0`
  - `core/loco-core/src/security_decision_contract.rs` — blob `39b3060984c73eb56686d3ffcad427393db9bc06`
  - `core/loco-core/src/lib.rs` — blob `8ac42d57be1d4bb0a56b5ee61ed35dd40331c327`
  - `core/loco-core/src/bin/loco_authority/authority_v2.rs` — blob `22b01355cbe8931764883ecee037f1f0bdf03c29`
  - `contracts/security-decision.schema.json` — blob `95a9a84c5c8a89a08965a2fb112208e6b1cbe217`

### Findings and dispositions
1. **Critical integration blocker — approval store is not wired to the protocol execution path.** `ApprovalStore::issue` and `ApprovalStore::consume` exist as Rust APIs and have unit coverage, but the inspected v2 stdio handler imports neither ApprovalStore nor approval binding. Its `evaluate` arm calls only `evaluate(&request.proposal, PolicyConfig::default())` and serializes that policy decision. The register/capture/revoke arms do not issue or consume approval challenges, and capture drops the trusted bytes before returning only `captured` and `byteLength`. Therefore no end-to-end capture -> proposal -> challenge -> authenticated user approval -> fresh capture -> consume sequence exists in this handler. A policy `ApprovalRequired` result is not an approval grant and must not be treated as executable authority.
2. **High — approval freshness clocks are sampled before the SQLite write lock.** `ApprovalStore::consume` obtains wall-clock and monotonic timestamps and validates snapshot age before opening its `IMMEDIATE` transaction. It can then wait for SQLite's busy timeout before reading the challenge and consuming it, while reusing the pre-lock timestamps. A delay can make the snapshot older than `MAX_APPROVAL_SNAPSHOT_AGE` or the challenge expired after the pre-lock sample yet still pass the later checks against stale time. Re-sample both clocks and re-check snapshot freshness and expiry after acquiring the write reservation, before binding verification/update. Add a deterministic test that blocks transaction acquisition across the freshness/expiry boundary.
3. **High — published decision schema and Rust DTO are not a single enforced wire contract.** `SecurityDecisionContract` makes `expiresAt` and `approvalChallenge` optional for every decision kind. The JSON Schema also makes them optional and does not conditionally require expiry for `allow`; it permits an allow decision with no expiry. More importantly, the Rust `ApprovalChallengeContract` contains `challengeId`, `actionDigest`, and `expiresAt`, but omits the snapshot digest retained in `ApprovalChallenge`. This published wire DTO cannot independently express the full action + snapshot binding that the internal store verifies. Define decision-specific schema constraints and version the full challenge contract before any consumer can rely on it.
4. **High — v2 handler response shape bypasses the published SecurityDecisionContract.** The handler emits an outer v2 `decision` envelope containing requestId and a nested raw `SecurityDecision` from `lib.rs`. It does not construct `SecurityDecisionContract`, so the nested object has no `requestId`, `issuedAt`, `expiresAt`, or `approvalChallenge` fields required/defined by the published v1 decision schema. The v2 protocol envelope and v1 decision contract are distinct shapes; do not validate one as the other or claim schema parity. Publish and test an explicit v2 decision-response schema/DTO or deliberately adapt the handler through a versioned contract.
5. **Medium — Rust v2 DTO strictness is local, not raw-frame duplicate-key protection.** The DTOs use `deny_unknown_fields`, and session state enforces one hello, unique request IDs, a 4096-request budget and terminal shutdown. However, handler parsing first converts each JSON frame into `serde_json::Value`, then deserializes that value into strict DTOs. Duplicate object keys can be collapsed by the generic Value parser before DTO validation. This review does not re-test the previously recorded duplicate-key issue; it remains open and requires a duplicate-aware raw JSON parser or equivalent pre-deserialization rejection.
6. **Positive controls retained:** approval IDs are generated from 256-bit random values in the store; TTL is capped at 300 seconds; snapshot freshness is capped at 30 seconds; process epoch invalidates prior-process challenges; action and snapshot digests are compared; SQLite uses immediate transactions for single-use consumption; the v2 session bounds request count and request IDs. These controls do not provide authenticated human approval or solve the missing handler integration.
7. **No production execution path is enabled:** crate documentation explicitly says the security core evaluates proposals only and does not execute commands or read/write workspace files. No approval endpoint, patch executor or command executor was added in this review.

### Required next implementation/review work
- Add a protocol-level approval lifecycle design and endpoint only after defining the authenticated host/sidecar trust boundary; bind challenge to workspace registration, canonical action, snapshot identity/content digest, expiry and user-approval evidence.
- Move freshness/expiry sampling and checks inside the locked consume transaction; add deterministic lock-delay tests.
- Define a versioned decision DTO/schema pair with conditional requirements (especially expiry and snapshot-bound challenge fields), and validate actual handler output against that schema in cross-language tests.
- Parse raw JSON with duplicate-key rejection before conversion to generic values.
- Keep all writes, patch application and command execution disabled until the end-to-end approval path and native retained-handle executor are implemented and independently reviewed.

### Validation and branch status
- This was source review only. No runtime source or tests were changed/executed; no exploit was run. The findings are not independent security approval.
- Parent branch remains **pending full review**; this scoped group of Rust files does not complete its 83-path ledger.
- Live branch census was refreshed: 180 unique names across two pages. The existing tracker coding-review register contains 180 unique branch-name rows; 0 live names are missing and 0 register names are stale. The branch-search endpoint returned names only, not current head SHAs, so this census does **not** revalidate all 180 exact heads.
- Exact-head review accounting remains the tracker's **56 reviewed / 124 pending / 180 total**. **All branches reviewed: NO.** Preserve all 124 pending rows; do not promote a branch based on this scoped parent review.
- No PRs were merged/closed and no branches were deleted.


## Coding-review continuation — 2026-12-04 (cross-language approval DTO, TypeScript client and contract CI)

### Exact-head scope
- Reviewed parent branch `build/authority-native-artifact-matrix`, PR #140 current head `25c58271d3223e0bc7de8dd45ad9b1c56e3c60e6`.
- Inspected:
  - `src/core/rustSidecarClient.ts` — blob `7c5c96408fee7d94d3d891b02fcab8fe5abe7e4d`
  - `src/__tests__/rustSidecarClient.test.ts` — blob `c0a4f8a971017ae51230128c491f79eab2ebbde1`
  - `core/loco-core/src/authority_protocol_v2.rs` — blob `cb1e7d8e6de59eac369cff29c6e13eb81b2dc498`
  - `core/loco-core/src/bin/loco_authority/authority_v2.rs` — blob `22b01355cbe8931764883ecee037f1f0bdf03c29`
  - `core/loco-core/src/security_decision_contract.rs` — blob `39b3060984c73eb56686d3ffcad427393db9bc06`
  - `contracts/security-decision.schema.json` — blob `95a9a84c5c8a89a08965a2fb112208e6b1cbe217`
  - `.github/workflows/contract-validation.yml` — blob `31db026aae6eb4aa7ba54d588cc68aa684ea7221`
  - `.github/workflows/typescript-ci.yml` — blob `3011e96109b406476589d539ca5de266e8622e4b`
- Re-read the proposed contract in `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md` (default branch blob `1e1a1b8132301c25743ceba5ded7603203403ea0)); its status remains Proposed wire-contract design; implementation not yet authorized.

### Findings
1. **Critical integration gap remains — no 2.1 DTO or client lifecycle.** Rust `AUTHORITY_PROTOCOL_V2` and the TypeScript client hard-code protocol `2.0`. The Rust handler implements hello/evaluate/registerWorkspace/captureWorkspaceFile/revokeWorkspace/shutdown only. TypeScript exposes `evaluate`, registration, capture acknowledgement and revoke; its public response types are only `SidecarDecision` and `WorkspaceCaptureAcknowledgement`. There are no strict 2.1 issue/consume request/response DTOs, no `issueBindingChallenge` / `consumeBindingChallenge` client methods, and no explicit supported-version negotiation for 2.1. The proposed design requires additive 2.1 negotiation and an advertised `approval_binding_challenge` capability; do not silently add messages to the 2.0 contract.
2. **High — no cross-language full-action/approval fixture coverage found in the inspected harness.** Existing TypeScript fake-sidecar tests hard-code 2.0 responses and cover handshake, evaluate, register/capture/revoke, malformed acknowledgements, cancellation, limits and request correlation. They do not cover challenge issue/consume, full action DTO round-trip, opaque challenge metadata or capability-gated 2.1 negotiation. The proposed design's shared Rust/TypeScript action fixtures and adversarial issue/consume cases are not present in this inspected client test file.
3. **High — contract CI is split and does not itself enforce end-to-end parity.** Contract Validation triggers on `contracts/**` and `core/loco-core/**`, runs `contracts/tests`, canonical action digest Node vectors and Rust tests. TypeScript CI triggers on `src/**/*.ts` and runs compile/Jest/lint on Node 20 and 22. The workflows are separate; neither workflow invokes a shared fixture suite that deserializes the same 2.1 messages in both Rust and TypeScript. A schema/DTO change can therefore pass its language-local workflow without proving wire parity. Add a shared fixture directory and a validation job that runs both Rust and TypeScript against the exact same request/response corpus.
4. **High — v1 decision DTO/schema remains incomplete and distinct from protocol 2.1.** Rust `ApprovalChallengeContract` includes only challenge ID, action digest and expiry; it omits the canonical snapshot digest present in the internal challenge. `expiresAt` and `approvalChallenge` are optional in the Rust DTO and JSON Schema for every decision kind. The v2 handler emits raw `SecurityDecision` inside a v2 envelope rather than the v1 `SecurityDecisionContract`. Do not conflate the v1 decision schema, v2 policy envelope and proposed 2.1 binding-challenge messages; define and test each versioned contract separately.
5. **High — proposal response correlation is missing on the reviewed parent head.** `RustSidecarClient.evaluate` verifies the response proposal ID is a bounded string but does not compare it with the proposal ID sent in the request. A validly shaped decision for another proposal can therefore be returned as the current proposal's result if request IDs still correlate. Open PR #177 proposes request-ID validation plus exact proposal-ID equality; it is not merged into this parent branch. Treat that mitigation as pending until reviewed/merged and verified at the resulting exact head.
6. **Medium — proposal-ID character constraints may diverge in PR #177's proposed fix.** PR #177 validates proposal IDs using the generic `isValidId` ASCII pattern `[A-Za-z0-9._:-]`, while the published v1 schema constrains only non-empty length up to 128 and Rust policy evaluation rejects blank IDs but does not enforce that ASCII pattern. Align the schema, Rust and TypeScript semantics before relying on the new request validation; add parity vectors for boundary length, whitespace and non-ASCII identifiers.
7. **Duplicate-key scope:** PR #177 adds a TypeScript response parser that rejects duplicate keys at nested object depths and tests duplicates in the response envelope and nested decision. This protects sidecar-to-TypeScript response frames only. The Rust handler still parses inbound frames into `serde_json::Value` before strict DTO deserialization, so duplicate keys in client-to-Rust request frames can still be collapsed. The PR's parser is open/unmerged and does not resolve the Rust inbound parser gap.
8. **Security boundary retained:** the proposed 2.1 design separates binding challenge issue, user-authenticator ceremony and binding consume. No authenticated human approval is currently verified; successful binding must never be called approval/authorization and grants no write/patch/command permission.

### Disposition
- This was a source and contract-workflow review. No runtime code was changed and no tests were executed in this pass. No approval protocol implementation is authorized by this review.
- Keep protocol 2.0 unchanged. Before implementing 2.1, approve the proposed version/capability negotiation, extend internal challenge binding to workspace registration identity and revocation, add strict Rust DTOs/handler branches, add TypeScript DTO/client methods, and add shared cross-language fixtures.
- Keep the v1 decision schema separate from 2.1 challenge DTOs. Make decision-specific expiry rules explicit and include the full snapshot binding where the contract requires it.
- Review PR #177's TypeScript duplicate-key parser as a candidate fix, but separately implement duplicate-aware raw JSON parsing in Rust. Keep the PR pending until exact-head CI and review are complete.

### Branch and PR reconciliation
- Fresh branch census: 100 + 80 = **180 live unique branch names**. Existing coding-review register: **180 unique rows**, **0 missing names**, **0 stale names**.
- Row-level status text currently resolves to **53 product branches marked reviewed** (49 explicitly marked reviewed at exact head plus 4 marked independently/reviewed exact head), **126 pending**, and **1 documentation-only tracker branch**. This differs from the prior aggregate 56/124/180 summary; the per-row states are the auditable basis and the aggregate should be corrected. These are recorded review states, not a fresh verification of all 180 live branch head SHAs; branch search exposes names only.
- **All product branches reviewed: NO.** Preserve all 126 pending rows in the existing Coding Review section. No new branch names need adding because the live-name/register comparison has zero gaps.
- PR #177 remains open; PR #140 remains open/draft. No PR was merged/closed and no branch was deleted.

### Next task
- Review the raw Rust stdio frame parser and the PR #177 duplicate-key parser/test implementation at exact heads; determine whether duplicate rejection is complete on both directions, and whether the proposed proposal-ID character contract matches Rust/schema.
- Then add shared Rust/TypeScript 2.1 fixtures and the capability/version negotiation DTO design before implementation. Keep privileged writes, patch application and command execution disabled.


## Coding-review continuation — 2026-12-04 (raw Rust stdio JSON parser and PR #177 duplicate-key scanner)

### Exact-head review scope
- Parent integration branch / PR #140 head: `f7901866d99e53abd3db1f2b9acdf46f0d974788`.
- Rust handler `core/loco-core/src/bin/loco_authority/authority_v2.rs`, blob `22b01355cbe8931764883ecee037f1f0bdf03c29`.
- Rust protocol DTOs `core/loco-core/src/authority_protocol_v2.rs`, blob `cb1e7d8e6de59eac369cff29c6e13eb81b2dc498`.
- Rust proposal model/evaluator `core/loco-core/src/lib.rs`, blob `8ac42d57be1d4bb0a56b5ee61ed35dd40331c327`.
- TypeScript PR #177 head `b2ab397d794f0a9b3c3e048ca2e923a9ea2e1357`:
  - `src/core/rustSidecarClient.ts`, blob `fec7cad3c5d22402200fa0cc0e250c7d344a5d62`.
  - `src/__tests__/rustSidecarClient.test.ts`, blob `50b4b84db5a418db5b45fd27c6cff5bad07def95`.
- Rust adversarial handler-test PR #137 head `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f`; changed-file patch inspected for `core/loco-core/src/bin/loco_authority/authority_v2.rs` and `core/loco-core/src/portable_path.rs`.
- PR #177 exact-head TypeScript CI run `47352006953` completed successfully. PR #177 remains open. No local test execution is claimed.

### Findings
1. **Critical — duplicate-key JSON remains accepted on Rust inbound frames.** Both the initial hello (`serde_json::from_str::<Value>`) and every subsequent request (`serde_json::from_str::<Value>`) are materialized as generic `serde_json::Value` before strict `deny_unknown_fields` DTO deserialization. Duplicate object keys are therefore collapsed by Value construction before DTO validation. A duplicate `requestId`, `messageType`, `protocolVersion`, proposal field or nested action field can be interpreted using the surviving value rather than rejected. The later `serde_json::from_value` calls cannot recover evidence that a duplicate key existed. The first hello and all later frames need a duplicate-aware raw parser/deserializer before any Value or typed DTO is constructed.
2. **High — existing actual-handler adversarial tests do not cover duplicate JSON keys.** PR #137 adds handler-level coverage for duplicate request IDs across messages, unknown DTO fields, version mismatch, duplicate hello, EOF and oversized frames. It does not submit a single JSON frame containing duplicate keys at the envelope, proposal or nested action level. A duplicate request ID across separate frames is a different invariant and does not cover duplicate JSON object members.
3. **Positive finding — TypeScript PR #177's scanner rejects semantic duplicate keys recursively.** It decodes each key token through `JSON.parse` before inserting it into a per-object `Set`, so escaped-equivalent keys (for example literal `proposalId` and an escaped Unicode spelling of the same key) compare as the same decoded string. It recursively visits nested objects and arrays, then delegates full JSON grammar/value construction to native `JSON.parse`. The scanner runs before the client trusts response envelope fields. This closes the earlier TypeScript response-side duplicate-key collapse path.
4. **Medium — PR #177 regression tests are narrower than scanner behavior.** Tests cover duplicate `protocolVersion` at envelope level and duplicate `proposalId` in nested decision object. They do not explicitly test escaped-equivalent key spellings, duplicate keys in nested arrays/objects several levels down, duplicate request IDs, or near-frame-limit nesting. Add those regression vectors. The scanner is recursive; deeply nested hostile frames may exhaust the JS call stack, but the call is inside a catch boundary and fails the frame closed. Consider an explicit nesting-depth limit to make resource behavior deterministic.
5. **High — proposal-ID validation is not yet a cross-language contract.** PR #177's `isValidId` uses `^[A-Za-z0-9._:-]+$`; JavaScript's `$` can match before a final line terminator, so a trailing newline can pass this expression. Rust `evaluate` only rejects IDs whose trimmed value is empty; it does not impose the ASCII character set or a 128-byte/character maximum. The published decision schema allows any non-empty string up to 128 characters. The proposed check is therefore both inconsistent and not a complete implementation of its intended ASCII grammar. Define one explicit identifier rule and enforce the same rule in JSON Schema, Rust DTO/policy validation, TypeScript request and response validation, and shared fixtures. Test LF/CR/U+2028/U+2029 suffixes, control characters, Unicode, whitespace-only values and length boundaries.
6. **Positive finding — TypeScript response proposal correlation is fixed on PR #177 head.** The client validates the submitted proposal ID before transport and requires the decision's proposal ID to equal it exactly. The test suite includes a mismatched-proposal response regression. This is a PR-head change only; it is not present in parent PR #140 until integrated.
7. **Protocol/session distinction:** Rust's request-ID replay protection in `AuthorityProtocolV2Session` remains separate from duplicate-key parsing. Both controls are required: reject duplicate JSON members within each frame, then validate unique request IDs across the session.

### Disposition
- Treat Rust inbound duplicate-key handling as a blocking parser defect. Do not rely on `deny_unknown_fields` or post-parse DTO validation to detect duplicate keys.
- Before merge, add one shared Rust raw-frame parser that rejects duplicate decoded keys in the initial hello and every later request, with tests proving the handler performs no operation and emits no success response for duplicate-key frames at all relevant nesting levels.
- Keep PR #177 open pending independent review, escaped-equivalent/deep nesting tests, and canonical proposal-ID grammar parity. Its TypeScript CI success is positive exact-head evidence, not independent security approval.
- Do not modify protocol 2.0 wire behavior beyond rejecting malformed duplicate-key frames. Do not enable approval, writes, patch application or command execution.

### Next task
- Implement the duplicate-aware Rust inbound parser and actual-handler adversarial tests on a dedicated child branch/PR, preserving the v2 wire contract; run Rust Core Tests on the exact new head and review the parser independently.
- In parallel after that remediation, finalize the canonical proposal-ID grammar and shared Rust/TypeScript vectors. Then return to the protocol 2.1 shared fixture and version/capability negotiation design.


## Coding-review implementation update — 2026-12-04 (Rust raw-frame duplicate-key rejection)

### Implementation submitted
- Added PR [#178](https://github.com/Veeresh-11/Loco-Agent/pull/178), branch `fix/rust-authority-duplicate-json-key-rejection`, against `build/authority-native-artifact-matrix`.
- Exact implementation head: `b1b6f5a973b90238ae04536e543389eb19b99fe2`; changed source blob: `c45bacc0ab642ebab86875b76cdf1f26b9198304`.
- `authority_v2.rs` now walks each raw UTF-8 JSON frame with a recursive Serde `DeserializeSeed` before materializing `serde_json::Value` or any typed DTO. Every object has a decoded-key set; duplicate members (including escape-equivalent spellings) are rejected.
- The same helper is used for the initial hello and every subsequent request. JSON nesting is capped at 128 levels; excessive nesting and malformed JSON fail closed.
- Added actual-handler tests for a duplicate nested hello member, escaped-equivalent hello keys, duplicate follow-up envelope request IDs, duplicate nested proposal/action members, and excessive nesting. Invalid hello emits no handshake success; invalid later frames emit no success/decision response.
- Protocol 2.0 message shapes and capabilities are unchanged. No approval, privileged write, patch application or command execution was enabled.

### Validation and remaining gates
- Exact-head Contract Validation run [#47385982025](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385982025) completed successfully.
- Exact-head Rust Core Tests run [#47385982026](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385982026) was **in progress** at this update. Authority Native Artifact Builds run [#47385981932](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385981932) was also in progress. Do not claim Rust matrix or artifact validation green until those exact-head runs finish.
- No local cargo test was run in this environment. PR #178 has no independent review submissions or inline review threads at this check; it remains draft/open.
- The proposal-ID grammar mismatch is not fixed by this PR: TypeScript's trailing-line-terminator edge case, Rust's permissive validation and the schema's broader string rule remain a separate next task. Shared Rust/TypeScript identifier vectors are still required.
- This is an implementation submission and source-level review, not independent security approval. Keep the parent branch and PR #178 unmerged until exact-head CI, independent parser review, proposal-ID parity and parent integration gates pass.


### Exact-head validation result — 2026-12-04 (PR #178)
- Rust Core Tests run [#47385982026](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385982026) completed **successfully** on all nine configured targets: Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel and macOS 26 arm64/Intel.
- Inspected the Ubuntu 22.04 job log: the core library suite passed 147 tests (5 ignored), and the loco-authority binary test target passed all five new duplicate-key handler tests. The handler suite also passed on the other eight matrix targets as part of the successful Cargo test jobs.
- Contract Validation run [#47385982025](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385982025) completed **successfully**.
- Authority Native Artifact Builds run [#47385981932](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47385981932): all four target-specific binary build jobs succeeded; the dependent VSIX packaging job remained **in progress** at this check. This packaging workflow is supplementary to the parser test gate.
- PR #178 exact-head Rust and contract CI gates are green. PR #178 remains draft/open with no independent review submissions or inline threads. It is therefore **CI green; independent review pending**, not complete or merge-approved.
- The parser implementation has now passed exact-head compilation and adversarial tests across all nine Rust CI targets. Proposal-ID grammar parity and shared identifier vectors remain open follow-up work.


## Coding-review implementation update — 2026-12-04 (canonical proposal-ID parity)

### Implementation submitted
- Draft PR [#179](https://github.com/Veeresh-11/Loco-Agent/pull/179), branch `fix/canonical-proposal-id-validation`, exact head `1f98dfb15a1382ea5234571ab9c13572303f2865`.
- Canonical rule: proposal IDs are 1–128 ASCII bytes using only `[A-Za-z0-9._:-]`. Whitespace, Unicode, control characters and line terminators are rejected.
- Shared parity vectors are stored in `contracts/proposal-id-vectors.json` and consumed by Rust and TypeScript tests. Cases include LF/CR/U+2028/U+2029, Unicode, NUL/C0/DEL and the 128/129 length boundary.
- Rust policy evaluation now calls `is_valid_proposal_id`. TypeScript uses `isValidProposalId` with explicit disallowed-character detection, rather than a JavaScript end-anchored regex vulnerable to final line terminators. The schema combines a permitted-character pattern with a disallowed-character guard.
- Request-ID validation is intentionally unchanged. Protocol 2.0 wire shape and capabilities remain unchanged; no privileged execution was enabled.

### Validation and review gates
- TypeScript CI #47386954573: in progress.
- Rust Core Tests #47386954543: queued/in progress.
- Contract Validation #47386957570: in progress.
- Authority Native Artifact Builds #47386954517: queued.
- Exact-head CI and independent security review remain required. PR #179 remains draft/open.


### PR #179 exact-head CI poll — 2026-12-04
- Contract Validation #47386957570: **passed**.
- TypeScript CI #47386954573: Node 20 and Node 22 jobs still **in progress**.
- Rust Core Tests #47386954543: Ubuntu 22.04/24.04/26.04 jobs **passed**; remaining macOS and Windows matrix jobs still running or queued.
- Authority Native Artifact Builds #47386954517: Linux x86_64 binary build **passed**; remaining platform builds running or queued.
- Independent review remains pending. PR #179 stays draft/open; no merge approval is implied by the partial CI results.


## Coding-review continuation — 2026-12-04 (proposal-ID parity PR #179 and decision correlation)

### Exact-head review and CI findings
- Reviewed PR #179, branch `fix/canonical-proposal-id-validation`, initial implementation head `1f98dfb15a1382ea5234571ab9c13572303f2865`, including the shared fixture, Rust policy validator, TypeScript client and tests, and published JSON Schema.
- Exact-head TypeScript CI run #47386954573 failed on both Node 20 and Node 22. The failing shared-vector test assumed that a fake authority response with proposal ID `p-1` would be rejected for every other valid input. The client did not bind the response proposal ID to the submitted proposal ID, so a valid but unrelated decision was accepted.
- Source review confirmed a second gap: `evaluate` did not validate the proposal ID before sending the request, and response validation checked only that the returned ID was a bounded string. It did not enforce the canonical grammar or equality with the submitted ID.

### Remediation committed to PR #179
- Updated `RustSidecarClient.evaluate` to reject a missing/noncanonical submitted proposal ID before transport.
- Updated decision validation to require the returned proposal ID to satisfy the canonical grammar and equal the submitted proposal ID exactly. Invalid/mismatched decisions terminate the sidecar path fail-closed.
- Updated the fake authority to echo the submitted proposal ID for valid vectors, allowing every shared valid vector to assert a successful matching response.
- Added a dedicated mismatched-proposal response regression; it asserts rejection and sidecar termination.
- New PR #179 head: `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`. Commits include client fix `2d5b3040aee0adc1a527d8fc2a8c9bd1365026a2`, vector test correction `5d8eedd763532f7fd405f2cff093dc490c35e78e`, and explicit mismatch regression `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`.
- Fresh exact-head workflows for the new head were created: Contract Validation #47387739935, Rust Core Tests #47387739901 and Authority Native Artifact Builds #47387740534 were pending at the latest poll. TypeScript CI had not yet appeared in the pull-request event run list. No passing result is claimed for the new head.

### Additional source-review notes
- The original PR #179 TypeScript CI failure is confirmed from both Node job logs: compilation passed; the shared-vector test failed because the fake sidecar returned a fixed `p-1` decision for all valid inputs. The same test failed on both Node versions; remaining tests passed (38 passed, 1 failed).
- The original PR #179 Contract Validation run #47386957570 passed. Rust Core Tests had nine matrix jobs, eight completed successfully and macOS 15 arm64 remained queued at the last poll; artifact builds had three targets successful and aarch64 macOS queued. These partial results do not substitute for fresh exact-head CI.
- PR #179 remains draft/open. No independent review submissions or inline review threads were found. The current PR metadata reported mergeable=false after the head update; recheck after GitHub recalculates mergeability and do not merge while CI/review gates are incomplete.
- PR #178 remains draft/open with exact-head Rust Core Tests and Contract Validation green, no independent review submissions or inline review threads. It remains pending independent review.
- This remains an implementation-author source review, not independent security approval. Protocol 2.0 wire shape is unchanged. No approval grant, workspace write, patch application or command execution is enabled.

### Disposition and next review scope
- Keep PR #179 pending fresh exact-head TypeScript, Rust and contract CI plus independent review. Review the updated client and regression tests again at the new exact head after CI completes.
- After proposal-ID grammar and correlation are independently reviewed, proceed to the protocol 2.1 shared fixture and explicit version/capability negotiation design recorded in the tracker. Preserve protocol 2.0 compatibility and disabled privileged operations.


## Coding-review continuation — 2026-12-04 (protocol-v2 DTO/handler routing and TypeScript negotiation boundary)

### Exact source scope
- Parent PR #140 / branch `build/authority-native-artifact-matrix`, live PR head `8de81d5b316d5cc8600688039fee7a355105a2e4` (PR base `docs/protocol-v2-production-integration-gap`).
- Rust protocol DTOs `core/loco-core/src/authority_protocol_v2.rs`, blob `cb1e7d8e6de59eac369cff29c6e13eb81b2dc498`.
- Rust v2 handler `core/loco-core/src/bin/loco_authority/authority_v2.rs`, blob `22b01355cbe8931764883ecee037f1f0bdf03c29`.
- Rust session state `core/loco-core/src/authority_protocol_v2_session.rs` reviewed in the current parent branch.
- TypeScript parent client `src/core/rustSidecarClient.ts`, blob `7c5c96408fee7d94d3d891b02fcab8fe5abe7e4d`.
- Published stdio schema `contracts/sidecar-stdio.schema.json`, blob `533375e7a633958cd5143eb4d95b27c7c5ab4116`; decision schema blob `95a9a84c5c8a89a08965a2fb112208e6b1cbe217`.

### Findings
1. **High — v2 relative-path byte limit is missing on both sides.** Rust `CaptureWorkspaceFileRequestV2::validate` applies portable lexical validation but does not bound `relative_path.len()`; TypeScript `captureWorkspaceFile` applies lexical validation but no `Buffer.byteLength(relativePath, 'utf8')` ceiling. The 12 MiB frame bound limits total input but still permits very large path strings to be allocated and processed before native acquisition rejects them. Define one shared `MAX_RELATIVE_PATH_BYTES` constant in the contract, enforce UTF-8 byte length in Rust and TypeScript before snapshot request construction/transport, add JSON Schema maxLength/byte-aware fixture handling (schema character limits alone are not equivalent to UTF-8 bytes), and test exact max/max+1 including multibyte Unicode.
2. **High — v2 handlers bypass the declared response DTO types.** `WorkspaceRegisteredResponseV2`, `WorkspaceFileCapturedResponseV2` and `WorkspaceRevokedResponseV2` are declared/serializable, but the handler constructs success and error frames using ad-hoc `json!` objects. This duplicates field names and makes the DTO definitions non-authoritative; no Rust compile-time guarantee ties emitted response fields to those declarations. Build responses through the DTO structs (and a typed error DTO) or remove unused declarations and make a single explicit contract source. Add tests serializing each DTO and validating exact response keys/constraints against versioned fixtures/schema.
3. **High — protocol version negotiation is absent, not merely incomplete.** Rust exports only `AUTHORITY_PROTOCOL_V2 = "2.0"`; the v2 hello response advertises a fixed capability list, and TypeScript hard-codes `PROTOCOL_VERSION = "2.0"` and requires all four capabilities. There is no supported-version list, selected-version negotiation, optional capability negotiation, or additive 2.1 feature gate. This is acceptable only as a strict v2.0-only contract today. For 2.1, design a separate explicit negotiation shape and `approval_binding_challenge` capability; do not add 2.1 message types to 2.0 or infer support from server version strings.
4. **Medium — the client does not use negotiated capability state to gate individual methods.** It stores server capabilities and exposes `hasCapability`, but the current hello requires all four capabilities up front and operation methods do not individually check their required capability before transport. If capabilities become optional in a future version, each operation must check its capability before sending; the 2.0 all-required handshake currently prevents partial feature servers.
5. **Medium — Rust session request budget counts the handshake.** `accept_hello` calls `accept_unique_id`, which increments `accepted_requests`; the constant is named requests-per-process and the tests fill the budget including hello. This is internally consistent but the contract/docs must explicitly say whether 4,096 includes hello and shutdown. The TypeScript client independently increments its budget for hello and all operations. Keep both sides identical and test the exact boundary across client and server.
6. **Positive control — operation dispatch is fail-closed and handle-based.** Registration/capture/revoke route through typed DTO validation, session uniqueness and the Rust-owned registry. Captured bytes remain internal and only an acknowledgement is returned. Shutdown drops the registry. The handler does not expose patch application or command execution.
7. **Inherited blocker — parent source does not contain the later child-PR remediations.** The parent branch blobs inspected here still parse inbound v2 frames through `serde_json::Value` before typed DTOs, and the parent TypeScript client still uses native `JSON.parse` plus the pre-parity decision validator. PRs #178/#179 are separate open child branches, not integrated into this parent head. Do not describe their fixes as already present on PR #140.

### CI and independent-review state observed during this pass
- PR #179 exact head `f6d6b90144d4e494d9bf9fcf31a976d29cf4a7f8`: TypeScript CI #47387740104 and Contract Validation #47387739935 passed; Rust Core Tests #47387739901 completed successfully. Authority Native Artifact Builds #47387740534 had Linux x86_64, Windows x86_64 and macOS x86_64 jobs successful, while macOS arm64 remained queued at this poll.
- PR #178 and #179 have no independent review submissions in the current review-list results. Keep both pending independent review.
- PR #140 remains the parent integration branch and its full 83-path unique delta is not yet closed by the coding-review ledger. This source slice adds findings but does not change its branch status.

### Disposition and next work
- Add and enforce the shared relative-path UTF-8 byte ceiling before native operations; test Rust/TypeScript/schema parity.
- Make response DTOs the actual serialized response source and add cross-language response fixtures.
- Keep protocol 2.0 strict and stable. Draft the 2.1 version/capability negotiation contract before implementation, including explicit supported versions, selected version, required/optional capabilities and downgrade rejection.
- Reconcile #178/#179 child changes into the parent only after independent review and exact-head CI; re-run parent integration CI after rebasing/merging.
- No runtime code or tests were changed/executed in this review pass. This is a scoped source review, not independent security approval. Privileged writes, patch application and command execution remain disabled.


## Coding-review continuation — canonical digests and audit-event contract parity (2026-12-04)

### Exact-head scope
- Parent branch: `build/authority-native-artifact-matrix`, head `82953692479ca20939cdb38f45dbdb28c7f140cf`.
- Reviewed canonical action digest implementation `core/loco-core/src/canonical_action_digest.rs` (blob `a4fd6199a48f3446f5e2f4c33bc577b78464cf11`) and cross-language v1 specification `contracts/action-digest-v1.md` (blob `05649cb3666708c25fdb1b987a5a418b06f9d22b`).
- Reviewed snapshot binding digest `core/loco-core/src/canonical_snapshot_digest.rs` (blob `d6504938a04ccf7cdb6f363dd4ae4e78156d953f`) and its input contract `core/loco-core/src/workspace_snapshot.rs` (blob `5d79ca5c9d41e2c9578d8db6d22662c1d23a2806`).
- Reviewed audit DTO `core/loco-core/src/audit_event.rs` (blob `2459f6ec4a7c57c898e2b79c2205822f05a9e603`), schema `contracts/audit-event.schema.json` (blob `a8ae82a331e121d4994b61dcc14966b297a200f3`), and schema tests `contracts/tests/test_audit_event_schema.py` (blob `a11b7308507d47c148b0a5d4f9dd277e8aef4775`). Cross-checked Rust proposal policy/portable path validation and TypeScript/Python digest examples.

### Findings and disposition

1. **Medium — audit-event Rust validation and JSON Schema are not equivalent.** Rust rejects whitespace-only event/task/proposal IDs, blank or over-128-byte detail keys, and detail strings over 2,000 bytes. The schema accepts whitespace-only IDs, permits an empty proposalId, and places no maximum on detail key length or detail string length. In the other direction, the schema test enables `FormatChecker` for `occurredAt`, but `AuditEvent::validate` does not validate that field at all. A Rust-produced event can therefore pass Rust validation with a malformed or arbitrarily long timestamp that the schema checker rejects. Add shared positive/negative vectors and align both implementations on identifier presence, timestamp syntax/length, detail key bounds and detail string bounds. Preserve the documented distinction that timestamp syntax validation does not make the timestamp trusted.
2. **Low — canonical action digest v1's required edge-case matrix is not implemented across all languages.** The normative spec requires each language to test Unicode byte lengths, absent optional versus present-empty, empty args versus one empty arg, one argument with spaces versus multiple arguments, field/argument ordering and variant changes. Rust has some local tests for Unicode, optional presence and argument boundaries, but the TypeScript and Python test files currently exercise only the three primary fixed vectors. Add the same required edge cases in TypeScript and Python and preferably share their fixtures, so a future language-specific encoder change cannot silently diverge while the three base vectors continue to pass.
3. **Positive control — digest encoding is structurally domain-separated and unambiguous for the documented v1 fields.** Action and snapshot prefixes differ; strings use UTF-8 byte lengths, integers are big-endian, optionals have explicit presence markers, action variants have tags, and argument order is preserved. The action-digest specification explicitly says a matching digest is not an approval signature or authorization.
4. **Positive control / limitation — snapshot digest binds the declared snapshot fields but does not prove acquisition.** The digest includes contract version, workspace ID, relative path, file kind, byte length, content digest and optional opaque identity. `WorkspaceSnapshot::validate_contract` correctly states that it validates metadata only and cannot prove secure acquisition or freshness. The digest function documents a caller precondition to validate first; keep that precondition visible and do not interpret the digest as a trusted filesystem attestation.
5. **Boundary confirmed — audit DTO is not a redaction or trusted-time subsystem.** The module explicitly says it does not redact secrets or authenticate timestamps, and a test demonstrates sensitive scalar text can pass validation. No storage or redaction guarantee is inferred from this DTO. Any future producer/storage integration must apply an explicit data-classification/redaction policy before persistence.

### Status
- This is a scoped review of canonical digest and audit contract parity; no runtime source was changed and no test execution is claimed in this review segment.
- The parent branch still has an 83-file unique delta and remains pending. This source slice does not close its cumulative ledger or provide independent security approval.
- Keep all privileged writes, patch application and command execution disabled.

### Next work
- Align Rust audit-event validation and JSON Schema constraints with shared fixtures; test the timestamp format/length and detail bounds in both paths.
- Complete the normative canonical digest edge-case tests in TypeScript and Python, ideally from common vectors.
- Continue the parent branch's remaining unique-path ledger and inherited findings; then take the next pending exact-head product branch.


## Security-decision schema required-field parity — 2026-12-04

### Review finding and correction
- Reviewed the parent branch's security-decision JSON Schema, example, Python schema tests, Rust `SecurityDecisionContract` DTO and its serialization/deserialization contract.
- **Low — schema accepted a response that the Rust DTO cannot deserialize.** Rust's `SecurityDecisionContract.message` is a non-optional `String`, but `contracts/security-decision.schema.json` omitted `message` from its top-level `required` list. A message-less response could therefore pass the published schema and fail at the Rust DTO boundary.
- The follow-up change adds `message` to the schema's required list and adds negative tests in Python schema validation and Rust serde deserialization. Existing optional `expiresAt` and `approvalChallenge` fields remain optional and omitted when absent.
- This is wire-shape parity only. It does not authenticate the decision, correlate it to a request, validate timestamps, grant authorization, or enable any privileged operation.

### Validation and review status
- Exact-head Contract Validation and Rust Core Tests are pending for the implementation PR.
- Independent review remains required; no merge or security acceptance is implied.


## Scoped source review — PR #183 security-decision required message (2026-12-05)

- Reviewed the exact PR diff across `contracts/security-decision.schema.json`, Python schema regression, Rust `SecurityDecisionContract` deserialization regression, and this design note. The schema now requires `message`, matching the Rust non-optional `String` field. Negative tests verify omission is rejected by both schema validation and Rust serde; optional `expiresAt` and `approvalChallenge` remain optional.
- No defect found in this narrow wire-shape correction. It does not authenticate the sender, bind the decision to a request/proposal, validate timestamp trust, or grant authorization. Those remain separate protocol and policy gates.
- Exact-head Contract Validation `47394373901` passed. Rust Core Tests `47394374104` had Ubuntu, Windows Server 2022/2025 and macOS Intel jobs pass; macOS 15 arm64 and macOS 26 arm64 jobs were cancelled, not failed. Authority Native Artifact Builds `47394373912` passed Windows/Linux/macOS Intel; macOS arm64 was cancelled and VSIX packaging was skipped. Requested reruns of the failed/cancelled jobs for both workflows; requests succeeded, results pending.
- No formal review submissions or inline threads were present. PR #183 remains draft/open pending rerun completion, independent review, and full branch ancestry review. This is a scoped PR-diff review, not independent security approval.


## Current-head review — PR #183 required security-decision message (2026-12-05)

Reviewed PR #183 at exact head `311fd2d879d7afe32ce09261ab428b6be1bf223f`; review comment #6201812158. No blocking defect was found in the narrow required-field correction. The schema now requires `message`, matching the Rust non-optional `String` field; the Python schema test and Rust serde test both reject omission. Optional `expiresAt` and `approvalChallenge` remain optional.

Exact-head Contract Validation [run #47474190868](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474190868), Rust Core Tests [run #47474190863](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474190863) (9/9 platform jobs), and Authority Native Artifact Builds [run #47474190938](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47474190938) (four native targets and VSIX packaging) all completed successfully on this commit.

Follow-up parity issue, not introduced by this change: JSON Schema caps `message` at 2000 characters, but Rust accepts an unconstrained `String`; both allow an empty string. If non-empty bounded messages are intended, enforce the same bound in Rust and schema, specify Unicode scalar vs UTF-8 byte semantics, and add shared boundary tests. Otherwise document that only field presence and string type are guaranteed.

The branch is 5 ahead / 0 behind its declared base, with merge base equal to base, but GitHub PR metadata reports `mergeable=false`; reconcile before merging. No independent approval is present. This scoped author-associated review is not security acceptance and does not authenticate decisions or enable writes/commands. Keep PR #183 draft/open pending mergeability reconciliation, independent review and full ancestry review.


## Current-head recheck — PR #183 security-decision required message (2026-12-05)

- Live PR head `bfaebe51b62a48b397aa36d22d02bb2640af8647`; compared with tested code head `311fd2d879d7afe32ce09261ab428b6be1bf223f`, the sole subsequent commit changes only this security design document. Schema/Python/Rust source and tests are unchanged.
- Reconfirmed Contract Validation #47474190868 passed, Rust Core Tests #47474190863 passed 9/9 platform jobs, and Authority Native Artifact Builds #47474190938 passed four native targets and VSIX packaging on the code head. These results remain applicable to unchanged code; no new workflow run is claimed for the docs-only successor.
- No blocking defect found in the narrow required-field correction. The schema and Rust DTO both reject a missing `message`; optional `expiresAt` and `approvalChallenge` remain optional.
- Separate known contract parity follow-up remains: schema allows maxLength 2000 for `message`, whereas Rust DTO currently accepts arbitrary-length `String`; both accept empty. Decide whether non-empty/bounded message is normative, then align Rust/schema and define Unicode character vs UTF-8 byte length before closing this item.
- Current parent branch `build/authority-native-artifact-matrix` is `d5133c1e58e54982173035c223a993d6eab8b09f`; PR #183 is 6 ahead / 4 behind and diverged at historical base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`. GitHub reports `mergeable=false`. Do not merge pending ancestry reconciliation.
- No independent review approval. The review is author-associated COMMENT only; keep PR #183 draft/open pending the message length/empty-value decision, mergeability reconciliation and independent security review.


## Exact-current-head review refresh — PR #183 security-decision message parity — 2026-12-06

Refreshed PR #183 at live head b38d38a63c0e0afdb1ecaae6643309556a2b2985. Compared with previously validated source head 311fd2d879d7afe32ce09261ab428b6be1bf223f, the two intervening commits change only this security design document (21 added lines); the schema, Python regression, Rust DTO and serde test are unchanged.

- Re-read the complete four-file PR diff and current source. JSON Schema requires message; Rust SecurityDecisionContract has a non-optional String; Python schema regression deletes message and expects rejection; Rust serde regression omits message and expects deserialization failure. Optional expiresAt and approvalChallenge remain optional and are omitted when absent.
- No defect found in the narrow required-field correction. This wire-shape change does not authenticate the sender, bind the decision to the request/proposal, validate trusted timestamp semantics or grant authorization.
- Existing contract parity follow-up remains unresolved: JSON Schema sets message.maxLength=2000, while Rust String has no matching length validation. Both currently accept an empty string. Do not silently impose non-empty semantics; decide whether the intended contract is presence/type only or non-empty bounded explanation. If bounded parity is required, use Rust Unicode scalar count to match JSON Schema maxLength and add tests at 0, 1, 2000 and 2001 characters, including multibyte text.
- Exact-head workflow lookup for current docs head b38d38a... returned no PR-event runs. The comparison from source head 311fd2d... to current head is two commits ahead, zero behind, and changes only this document. Prior source-head Contract Validation #47474190868, Rust Core Tests #47474190863 (9/9) and Authority Native Artifact Builds #47474190938 passed and remain applicable to unchanged implementation source; no new CI pass is claimed for the docs-only successor.
- Current live parent build/authority-native-artifact-matrix is d5133c1e58e54982173035c223a993d6eab8b09f. PR #183 is 7 ahead / 4 behind, diverged at merge base 012c6aafaf5aeb34d265565e6f3ec20352d2f7b3; GitHub reports mergeable=false.
- One author-associated COMMENT review exists; no independent approval or inline review threads are present.

Disposition: current-head scoped review refreshed; the required-message correction is source-reviewed and its prior source-head CI is green. Keep PR #183 draft/open pending explicit message length/empty-value contract decision, parent ancestry/mergeability reconciliation and independent security review. No authorization or privileged capability is added.


## Security-decision message length parity — 2026-12-06

### Contract decision
- The published JSON Schema already makes `message` required and sets `maxLength: 2000`, but does not set `minLength`. The contract therefore requires the field to be a string, permits an empty string, and caps it at 2,000 Unicode scalar values. No non-empty prose requirement is inferred.
- JSON Schema `maxLength` is a character/code-point bound, not a UTF-8 byte bound. Rust `str::chars().count()` counts Unicode scalar values and is used to match that schema behavior. Multi-byte UTF-8 text and supplementary-plane characters count as one scalar per Unicode character.

### Implementation and tests
- Rust `SecurityDecisionContract` now uses a validating custom deserializer. Inbound messages over 2,000 Unicode scalar values are rejected before the DTO is returned; `validate()` exposes the same constraint for outbound DTOs, and serialization callers are required to validate before emitting.
- Python schema tests cover empty, one-character, exactly 2,000 and 2,001 scalar messages, including multibyte CJK and supplementary-plane emoji.
- Rust tests cover missing field, empty and one-scalar values, exact/over 2,000 multibyte boundaries, supplementary-plane counting and outbound validation.
- JSON Schema documents the same rule while retaining `maxLength: 2000` and intentionally omitting `minLength`.

### Security boundary and status
- This is wire-format length validation only. It does not authenticate the decision, bind it to a request/proposal, validate timestamp trust, prove user presence, grant authorization, or enable write/patch/command operations.
- Exact-current-head CI and independent review are pending. The PR remains draft/open; parent ancestry is diverged and GitHub reports it non-mergeable. Do not merge until exact-head CI, ancestry reconciliation and independent review are complete.


### Outbound serialization enforcement — 2026-12-06 follow-up
- Tightened the Rust DTO boundary after reviewing the public serialization path: a public `validate()` method alone would leave callers able to serialize a mutated over-limit DTO without invoking it.
- Replaced derived `Serialize` on `SecurityDecisionContract` with a custom implementation that calls `validate()` before emitting the unchanged camelCase wire shape. Added a regression asserting serialization rejects a 2,001-scalar message.
- The inbound custom deserializer and outbound serializer now enforce the same 2,000 Unicode-scalar ceiling. The validation remains limited to message length and is not authentication, request binding, or authorization.
- Exact-current-head Rust/Contract CI has not yet run for this follow-up commit. Do not treat prior green workflow runs on older source heads as validation of this implementation.


## Current-head review finding and remediation — PR #183 orphaned Serde helper attributes — 2026-12-06

A re-review of `core/loco-core/src/security_decision_contract.rs` at pre-fix head `8213d4e3df3a14e054a26ef29ee9f1e19baa1aed` found two `#[serde(skip_serializing_if = "Option::is_none")]` field helper attributes left on `SecurityDecisionContract` after its Serde derives were removed for manual serialization/deserialization. These helper attributes are registered by Serde derive macros; on the non-derived DTO they are orphaned and can cause compilation failure.

Removed the two redundant attributes from `SecurityDecisionContract` in commit `3be754b4de097a017150484198c5d78ec461d3af`. Kept the attributes on `SecurityDecisionContractRef`, which derives `Serialize` and is the struct actually used by the custom serializer. No wire behavior changes: absent `expiresAt` and `approvalChallenge` continue to be omitted by the reference DTO.

The new current PR head is `3be754b4de097a017150484198c5d78ec461d3af`. Exact-head Rust Core Tests and Contract Validation lookups for pull_request and push returned no runs. Compilation and tests therefore remain unverified; do not rely on older green runs from before the custom serializer change. PR #183 remains diverged 15 ahead / 4 behind live parent `d5133c1e58e54982173035c223a993d6eab8b09f`, merge base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`, GitHub `mergeable=false`. Independent review is still required.

This remains wire-contract validation only; it does not authenticate a sender, bind a decision to a request/proposal, establish trusted timestamps, or grant authorization.



## Exact-current-head review — PR #183 message length parity and outbound enforcement — 2026-12-06

Reviewed the complete four-file PR #183 diff at source head `6ea7b0eb318f6dbf4a4b9d392b097824cfa2dd1d`.

- The JSON Schema requires `message`, keeps `maxLength: 2000`, and intentionally permits empty text. The contract is presence + string type + a maximum of 2,000 Unicode scalar values; it does not imply non-empty prose.
- Python schema validation uses Draft 2020-12 and `FormatChecker`; tests reject a missing message and cover empty, one-scalar, exact 2,000 and 2,001 scalar boundaries, including CJK and supplementary-plane characters.
- Rust custom deserialization rejects inbound messages over 2,000 Unicode scalar values. Custom serialization calls `validate()` before emitting the unchanged camelCase representation, preventing mutated outbound DTOs from bypassing the bound. Rust tests cover missing/empty/one-scalar values, inbound boundaries, supplementary-plane counting and over-limit serialization.
- The earlier orphaned Serde helper attributes were removed from the non-derived DTO; optional-field skip attributes remain on the derived serialization reference DTO.
- No new blocking defect was confirmed in this scoped wire-contract review. This does not authenticate the decision, bind it to a request/proposal, establish timestamp trust or authorize privileged operations.
- Exact-current-head workflow lookup for `6ea7b0e...` returned no pull_request runs. Older green runs predate the custom serializer/deserializer and do not validate this implementation. Exact-head Rust Core Tests and Contract Validation remain required.
- Against the live declared parent `build/authority-native-artifact-matrix` (`d5133c1e58e54982173035c223a993d6eab8b09f`), PR #183 is 16 ahead / 4 behind, diverged at `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`; GitHub reports mergeable=false. Unique commits and parent changes must be reconciled before integration.
- One author-associated COMMENT review exists; no independent approval or inline review threads are present. Scoped review comment: [#7456730708](https://github.com/Veeresh-11/Loco-Agent/pull/183#issuecomment-7456730708).

Disposition: source review complete for this exact code head; CI, ancestry reconciliation and independent security review remain pending. PR #183 stays draft/open. No authentication or privileged capability is added.


## Required decision expiry parity — PR #183 follow-up — 2026-12-06

The resolved v1 security-decision contract retains PR #10's documented rule that every decision requires `expiresAt`. This supersedes earlier notes in this document that described `expiresAt` as optional.

- The schema now requires both `message` and `expiresAt`; it retains the 2,000 Unicode-scalar message ceiling and the conditional approval-challenge rules from PR #10.
- Rust `SecurityDecisionContract.expires_at` and its deserialization wire DTO are now non-optional `String` fields. The constructor requires a caller-supplied expiry. The custom serializer always emits `expiresAt`; the optional `approvalChallenge` field remains omitted when absent.
- Rust regression coverage now rejects inbound wire values missing `expiresAt` and verifies outbound serialization always includes it. Python schema tests cover required expiry, challenge-required for `approval_required`, and challenge-forbidden for `deny` / `allow`.
- A source-tree scan found no production call sites of `SecurityDecisionContract::from_evaluation` outside this module's tests, so no external in-repository constructor callers required migration in this branch. Re-scan downstream consumers during resolved-tree integration.
- This aligns field presence and challenge shape only. It does not authenticate timestamps, prove `issuedAt < expiresAt`, ensure a challenge expires no later than its enclosing decision, or grant authorization. Callers/consumers must continue enforcing trusted time and expiry semantics.

The source/schema/test update is committed together as a single branch commit. Exact-head Rust Core Tests and Contract Validation must pass before this parity item is accepted; no prior CI result is carried forward.


### Required-expiry source follow-up and exact-head status — 2026-12-06

- The resolved schema now combines PR #10's required `expiresAt` and approval-challenge conditional rules with PR #183's required `message` and 2,000 Unicode-scalar limit.
- Rust's DTO, deserialization wire struct, serializer reference and `from_evaluation` constructor now all require expiry as a `String`. The optional-expiry omission test was replaced with required-field deserialization and outbound-presence regressions; optional challenge omission remains covered.
- The combined schema, Python tests, Rust DTO and this design note were committed in `8deefa58d48c527e55aec7ee10e230fc4134b805`. A subsequent source-only test-fixture correction at `3441ce5bd32408fbdf030698b61f7f20080e291a` supplies the required expiry to the final outbound validation test. All four in-module `from_evaluation` calls now pass a required expiry; a scan of the current Rust source tree found no other in-repository call sites.
- The PR description was updated to state the required-expiry contract and the exact-head CI/independent-review gates.
- Exact-head workflow lookup for `3441ce5...` returned no Rust Core Tests or Contract Validation runs for push or pull_request. The source is updated, but compilation/schema test execution remains unverified. Do not mark the implementation green until exact-head workflows actually complete.
- This is field-presence and shape parity only. It does not authenticate timestamps, enforce temporal ordering/freshness, or authorize actions. PR #183 remains draft/open and non-mergeable pending parent ancestry reconciliation and independent review.


### Exact-head CI trigger diagnosis — 2026-12-06

- The `Rust Core Tests` and `Contract Validation` workflow definitions are enabled (`state: active`) on the repository.
- Their `pull_request` path filters include `core/loco-core/**`; Contract Validation also includes `contracts/**`. PR #183 changes both paths, so the configured path filters should match its diff.
- GitHub's workflow-run lookup for PR #183 head `ffcffcc328240f31fb8a5315df027b0a10a0a3e0` returned no runs for either `pull_request` or `push`. This is not evidence of a passing check.
- A separate Contents-API update on the artifact-matrix PR branch caused the matching PR workflows to appear, confirming the workflows and path filters can execute in this repository. Those runs belong to PR #140, not PR #183, and are not transferable validation.
- The accessible integration cannot inspect repository-level Actions event/permission settings or dispatch a workflow. The precise reason PR #183's earlier Git-data ref updates did not produce a run is therefore unresolved. Keep exact-head CI pending until GitHub records runs against the PR #183 head.

## Scoped current-head review finding — PR #183 Rust decision-condition parity (2026-12-07)

Reviewed the current PR #183 schema/Python/Rust contract patch at head `582fc90c20916801d9de7c2f6d2d1c8b0defd339`.

### Finding
The JSON Schema requires `approvalChallenge` when `decision=approval_required` and forbids it for `deny` and `allow`. Rust `SecurityDecisionContract::validate()` currently checks only the 2,000-Unicode-scalar message bound. Both custom deserialization and serialization call this validator, but neither enforces the decision/challenge relationship. Rust can therefore accept or emit values rejected by the published schema.

Required fix: add the conditional invariant to the shared Rust validator and test inbound/outbound behavior for all three decision values.

### Additional contract note
The schema marks `issuedAt`, `expiresAt` and challenge `expiresAt` as `format: date-time`, while Rust currently treats them as strings. The PR correctly avoids trusted-time, expiry ordering and freshness semantics. Decide whether Rust should perform syntax-only RFC3339 validation, or explicitly document that format checking is consumer-side and not guaranteed by the DTO. Syntax validation must not be described as timestamp trust.

### Status and gates
- Review finding posted as PR comment #7473549760.
- Required `message` and `expiresAt` fields, empty-message allowance, Unicode-scalar message bound, and custom outbound serializer guard are present in the inspected diff.
- Exact current-head Rust Core Tests and Contract Validation are not visible for head `582fc90c20916801d9de7c2f6d2d1c8b0defd339`.
- PR #183 is 21 ahead / 10 behind its declared parent, diverged and non-mergeable. No independent review approval is present.
- Keep draft/open pending conditional parity, date-time syntax decision, exact-head CI, ancestry reconciliation and independent security review. No authorization capability is added.

## Remediation — Rust decision/challenge conditional parity (2026-12-07)

Implemented the finding from PR #183 review comment #7473549760.

- `SecurityDecisionContract::validate()` now requires a challenge for `ApprovalRequired` and rejects challenges for `Deny` and `Allow`.
- Both custom deserialization and custom serialization already call this shared validator, so the same conditional applies inbound and outbound.
- Added deserialization tests for approval_required with/without challenge and deny/allow with a challenge.
- Added serialization tests for valid approval_required and invalid missing/forbidden challenge combinations.
- Source commit: `dbcc168071e3e2eae45ddb565398a41d5b3dc023`; PR follow-up comment #7473562546.

### Date-time syntax scope
The Rust DTO intentionally continues to treat `issuedAt`, `expiresAt`, and challenge expiry as strings. The JSON Schema declares `format: date-time`; consumers performing schema validation must enable a format checker. This is a syntax-level schema check only and does not establish trusted time, expiry ordering, freshness or authorization. Keep this limitation explicit in the contract.

### Validation and integration
Exact-head Rust Core Tests and Contract Validation are pending for the new implementation head. PR #183 remains draft/open, diverged 21 ahead / 10 behind its declared parent, and non-mergeable. Independent security review and parent ancestry reconciliation remain required. No authentication or privileged operation is added.

## Follow-up schema/Rust parity hardening — PR #183 — 2026-12-07

A broader review after the decision/challenge conditional fix found additional JSON Schema constraints that the Rust DTO did not enforce. The schema has `additionalProperties: false` at both the top-level decision object and nested approval challenge, a fixed `contractVersion`, bounded non-empty request/proposal/challenge IDs, a restricted reason-code pattern, and a 64-character hexadecimal action digest.

Implemented on the PR #183 branch:

- Added Serde `deny_unknown_fields` to the inbound decision wire DTO and nested approval challenge DTO, matching the schema's closed-object rule.
- Extended the shared `SecurityDecisionContract::validate()` path (used by both custom deserialization and serialization) to enforce contract version `1.0`, requestId/proposalId/challengeId lengths of 1–128 Unicode scalar values, reasonCode pattern `^[A-Z0-9_]{1,64}$`, and exactly 64 ASCII hexadecimal action-digest characters.
- Retained required message and expiry fields, 2,000-Unicode-scalar message maximum, and the decision/challenge conditional: approval_required requires a challenge; deny/allow forbid one.
- Added Rust inbound regressions for unknown top-level and nested properties, wrong contract version, empty/overlong identifiers, invalid reason code, and malformed challenge identifier/digest. Added outbound validation regressions for invalid scalar constraints.
- No JSON Schema relaxation was made.

### Timestamp syntax boundary

The JSON Schema marks `issuedAt`, decision `expiresAt`, and approval-challenge `expiresAt` as `format: date-time`. Rust continues to store these as strings. Consumers must enable a JSON Schema format checker to obtain that syntax validation. This is deliberately not represented as trusted-time validation: the DTO does not establish clock trust, temporal ordering, freshness, or authorization.

### Validation and integration status

- Source commit: `8da99c0f94a499e60c41a1b148407b76ddd7069d`; test-fixture follow-up: `5ce692cca772335d5192d55c08a1d7dcf0b1c40b`.
- Exact-head Rust Core Tests and Contract Validation are pending for the combined implementation. Prior CI runs on older PR #183 heads do not validate these changes.
- PR #183 remains draft/open and diverged from its declared parent: 24 ahead / 10 behind the live artifact-matrix branch at the time of review. Do not merge until ancestry is reconciled.
- No independent security approval is present. This is wire-schema parity only; no sender authentication, trusted-time semantics, request authorization, or privileged operation is introduced.

## Exact-current-head scoped review — PR #183 — 2026-12-07

Reviewed the complete PR #183 diff at current head `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681`, declared base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`.

### Review result

No blocking schema/Rust parity defect was confirmed in the inspected unique diff.

- The Draft 2020-12 schema requires `contractVersion`, request/proposal identifiers, decision, reason code, message, issuedAt and expiresAt; it rejects unknown top-level properties.
- The schema requires a challenge for `approval_required` and forbids it for `deny` and `allow`.
- Rust's custom deserializer uses a closed wire DTO and calls the shared validator; custom serialization calls the same validator before emitting the camelCase representation. The shared validator enforces version `1.0`, 1–128 Unicode scalar values for request/proposal/challenge IDs, the ASCII reason-code pattern, 64 ASCII hexadecimal digest characters, the 2,000-scalar message bound, and the decision/challenge relationship.
- Nested `ApprovalChallengeContract` denies unknown fields. Its challenge identifier and digest are checked by the shared validator.
- Python tests use Draft 2020-12 validation with `FormatChecker`; Rust tests exercise inbound/outbound shape and constraint enforcement. The changed test patch covers message and expiry presence, message scalar boundaries, decision/challenge combinations and the expanded validation constraints.
- Empty message remains intentionally valid: the schema and Rust enforce required presence and maximum length, not non-empty prose.
- Timestamp values remain strings in Rust. JSON Schema format checking is consumer-side and requires a format checker; it is syntax validation only, not trusted-time semantics, ordering, freshness or authorization.

### Remaining gates

- Exact-head workflow lookups for `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681` returned no pull_request or push runs for Rust Core Tests or Contract Validation. Compilation and tests are therefore unverified at this head. Earlier green runs on older commits do not transfer.
- The branch is 27 commits ahead / 0 behind its declared base, with merge base equal to the declared base. This does not reconcile the parent stack against the live feature history or prove integration into main. PR metadata reports `mergeable=false`.
- One author-associated COMMENT review exists; no independent review submission or inline review thread was returned.
- The PR's own security boundary remains wire-contract parity only. It does not authenticate senders, establish trusted time, correlate decisions with requests/proposals, or authorize privileged operations.

### Disposition

Scoped source/schema/test review completed for the current PR diff; no blocker confirmed in that narrow scope. Exact-head CI, parent-stack reconciliation and independent security review remain pending. Keep PR #183 draft/open. Do not merge or close it. No privileged capability is enabled.
