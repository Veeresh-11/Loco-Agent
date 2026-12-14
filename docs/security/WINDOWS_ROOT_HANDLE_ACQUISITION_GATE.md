# Windows Trusted Workspace Root Acquisition Gate

Status: implementation prerequisite / design refinement. This document adds a concrete root-acquisition boundary to the Windows snapshot design. It does not implement an adapter or claim Windows security parity.

## Why this gate is separate

A retained directory handle only protects later operations if the handle was acquired from the intended workspace without traversing an attacker-controlled reparse point. A later component-wise `NtCreateFile` walk cannot repair an unsafe initial open. The Windows adapter must establish and retain a trusted volume-root handle first, then derive the selected workspace root by walking components relative to pinned handles.

The selected workspace path is user-controlled input. It is never itself an authority token.

A selected workspace directory that is itself a volume mount-point root is **rejected** in the initial prototype; it is not silently reinterpreted as an independent root on the mounted volume. The resolver must preserve the containing volume and the mount-point component so that the adapter's handle-relative walk encounters and rejects the mount-point reparse point. If the resolver cannot provide that representation or prove the selected path is not a mount-point root, initialization fails closed. It must not replace the selected path with the mounted target's volume-GUID root and thereby omit the mount-point boundary.

## Initial supported scope

The first native prototype should deliberately support only:
- Local fixed volumes addressed through a canonical volume GUID path (`\\?\Volume{GUID}\`).
- A trusted volume-root directory handle opened directly from that volume GUID path.
- Workspace paths represented as validated individual components relative to that volume root.
- Read-only directory traversal and regular-file capture.

The first prototype should reject UNC/network shares, mapped network drives, device namespace paths, volume mount-point crossings, alternate data streams, and any path form it cannot unambiguously map to a single local volume. Support for removable media and non-NTFS filesystems remains disabled until separately tested.

The host may resolve a user-selected path to a volume GUID plus component list, but Rust must independently validate the representation and must not trust a host-supplied canonical path string as proof of containment. The adapter must verify the final opened directory handle and retain it for its lifetime.

## Root acquisition sequence

1. Parse the selected workspace path into a volume GUID root and individual components before opening anything. Reject drive-relative forms (for example `C:folder`), UNC paths, NT object-manager paths, device paths, empty components, dot components, dot-dot components, ADS syntax, trailing dots/spaces, control characters, and non-portable names.
2. Require a syntactically valid volume GUID root. Do not use the selected workspace path as the initial `CreateFileW` target.
3. Open only the volume GUID root with `CreateFileW`, requesting directory/list/traverse/read-attributes rights needed by the prototype, using `FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT`, and explicit share flags. Keep the returned handle open.
4. Query the opened volume-root handle for `FileAttributeTagInfo`, `FileIdInfo`, and `FileStandardInfo`. Require a directory and reject any reparse-point attribute/tag. Record volume identity from the handle.
5. Query filesystem identity using `GetVolumeInformationByHandleW` with this same retained root handle. The initial allowlist is exactly `NTFS`; compare the returned filesystem name case-insensitively and fail closed on any other name, empty/invalid result, or API failure. A path-based `GetVolumeInformationW` query is not acceptable evidence because it is not bound to the retained handle. Keep the handle-derived volume identity as the expected identity for every descendant.
6. Walk the workspace components one at a time using native `NtCreateFile` with `OBJECT_ATTRIBUTES.RootDirectory` set to the currently pinned parent handle. Pass exactly one validated component per call; never pass a multi-component user string. Use directory-only options for intermediate components and open-reparse-point semantics. Apply `OBJ_DONT_REPARSE` where supported, then inspect every returned handle and reject reparse points regardless of the flag.
7. After each successful component open, verify from that handle that it is a directory, not a reparse point, and on the expected volume. Query filesystem information from the opened handle and require the same NTFS-only allowlist. Retain the new handle before releasing the previous parent handle. Do not reopen a component by path.
8. The final retained handle is the workspace root capability. Its volume/file identity is recorded from the handle. Diagnostic path strings may be retained for display only and must never be used to authorize later access.

If any required native operation, information class, flag, filesystem behavior, or identity check is unsupported or ambiguous, initialization fails closed. There is no fallback to `std::fs`, `canonicalize`, ordinary full-path `CreateFileW`, or a weaker path-based open.

## File capture after root acquisition

The eventual adapter should use the same component-wise handle-relative walk from the retained workspace root:
- Validate the portable relative path and split it into components.
- Open each intermediate component relative to its pinned parent handle; require directory and no reparse point.
- Open the final component read-only with no-follow/reparse-point controls; require a regular data file, not a directory, device, pipe, or other special object.
- Query final-handle volume/file ID, size, link count (where supported), and timestamps.
- Enforce the request cap and global 10 MiB ceiling before and during reading.
- Read only from the final handle, hash the captured bytes, and compare handle metadata before/after the read.
- Build and validate the existing `WorkspaceSnapshot` contract from the opened-handle identity and captured bytes.

Share modes must be explicit. The initial prototype should prefer denying concurrent write/delete sharing while the read handle is held, but this must be tested for compatibility and deadlock behavior. Sharing violations fail closed. Metadata comparison is mutation detection, not a guarantee of an atomic snapshot.

## Required native API proof

Before adding a production adapter module, record and test the exact supported API surface:
- `CreateFileW` volume-GUID-root open flags, access mask, and share-mode behavior.
- `NtCreateFile` and `OBJECT_ATTRIBUTES.RootDirectory` layout and calling convention for supported Windows targets.
- `OBJ_DONT_REPARSE` and `FILE_OPEN_REPARSE_POINT` behavior for intermediate and final components.
- `FileAttributeTagInfo`, `FileIdInfo`, `FileStandardInfo`, and `FileBasicInfo` structure layouts and availability.
- Volume identity consistency between the retained root and every descendant handle.
- File identity and link-count behavior on NTFS; other filesystems remain unsupported until validated.
- Error mapping for reparse encounters, unsupported information classes, access denial, sharing violations, and rename races.

Native FFI must be isolated in one Windows-only module, with documented safety invariants and minimal unsafe code. No unsafe handle ownership conversion is allowed without a single, explicit owner and close path.

## Adversarial acceptance matrix

| Case | Required outcome |
|---|---|
| Valid local volume GUID root and ordinary workspace | Open and retain the selected directory handle |
| Workspace path includes a symlink, junction, mount point, or other reparse point | Reject during component traversal |
| Selected workspace directory is itself a mounted-folder root | Reject; do not canonicalize directly to the mounted target volume root |
| Intermediate directory is renamed/replaced during traversal | Continue only through the already-opened parent handle; never escape to replacement path |
| Final target is replaced after open | Read from the opened file handle; identity describes that handle |
| UNC, mapped network drive, device namespace, drive-relative path | Reject before filesystem access |
| ADS or ambiguous separator/component form | Reject before filesystem access |
| Directory, device, pipe, socket-like or other non-regular target | Reject based on opened-handle metadata |
| File exceeds the request cap or grows beyond it | Reject without returning a snapshot |
| Concurrent write/delete sharing cannot be denied | Fail closed for the initial prototype |
| Required information class or no-reparse behavior is unavailable | Return an explicit acquisition failure; no fallback |
| Unsupported filesystem or volume identity mismatch | Reject initialization/capture |

Tests must run on Windows CI and on a supported NTFS test environment. CI success alone is not evidence for behavior on ReFS, SMB, FAT/exFAT, removable media, or third-party filesystem filters.

## Exit criteria

This gate is complete only when a Windows-only prototype demonstrates:
1. Trusted volume-root handle acquisition.
2. Component-wise relative traversal with pinned parent handles.
3. Reparse-point rejection both during parsing and by post-open handle inspection.
4. Stable volume/file identity from opened handles.
5. Bounded read and digest/length consistency using the shared snapshot contract.
6. Adversarial Windows tests for root and nested reparse points, path replacement, sharing violations, and unsupported filesystems.
7. No path-based fallback and no write or command execution capability.

Until all exit criteria pass, Windows snapshot capture remains unavailable. Linux support does not imply Windows support.

## References

- Microsoft Learn: [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)
- Microsoft Learn: [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile)
- Microsoft Learn: [OBJECT_ATTRIBUTES](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes)
- Microsoft Learn: [GetFileInformationByHandleEx](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfileinformationbyhandleex)
- Microsoft Learn: [FILE_ATTRIBUTE_TAG_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_attribute_tag_info)
- Microsoft Learn: [FILE_ID_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info)

This document is a security gate and implementation specification, not a claim that the native sequence has already been implemented or independently verified.

## Coding review follow-up — 2026-12-04 (PR #51)

Reviewed exact PR code/design head `555ad8763fac5b6ac580898240940acf87a9829b`.

### Finding 1 — filesystem admission must be handle-bound and explicit

The specification states that non-NTFS filesystems are unsupported, but does not define an executable check that proves the opened root is on an admitted filesystem. A drive-type check is not a filesystem-type check. Require a query against the opened volume/root handle (for example, `GetVolumeInformationByHandleW`), compare the returned filesystem name against an explicit allowlist (initially NTFS only if that is the declared scope), and fail closed if the query fails or the name is not allowlisted. Confirm volume identity and filesystem consistency for every descendant handle. Add tests for allowed NTFS, a non-NTFS volume where available, and query failure. Microsoft documents that the handle-based API retrieves filesystem and volume information for the supplied file handle: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew

### Finding 2 — selected mounted-folder root policy is ambiguous

The host may resolve a selected workspace path to a volume-GUID root plus components. If the selected directory is itself a mounted-folder root, this mapping can start at the target volume root and omit traversal of the mount-point component. The existing nested mount-point rejection requirement does not define whether this selected-root case is rejected or intentionally accepted as an independent root. Specify the policy and add an adversarial test for selecting a mounted-folder root, separately from a nested mount-point crossing test. Ensure host path-to-volume mapping cannot silently broaden the allowed root.

### Review evidence and disposition

- PR #51 is design-only and changes `docs/security/WINDOWS_ROOT_HANDLE_ACQUISITION_GATE.md`; no workflow runs or commit statuses were returned for exact head `555ad8763fac5b6ac580898240940acf87a9829b`.
- No review submissions, inline review threads, or prior discussion comments existed at review time. Detailed findings were posted as top-level PR comment https://github.com/Veeresh-11/Loco-Agent/pull/51#issuecomment-7410244791.
- Keep PR #51 draft/open. Windows snapshot capture remains unavailable until the spec is made explicit and the later native implementation proves the requirements on the declared Windows/filesystem matrix. This is not independent security approval. No merge, close, or branch deletion was performed.


## Coding review resolution — 2026-12-05

The two PR #51 design-review findings are now resolved at specification level:

1. Filesystem admission is explicitly handle-bound. The retained root handle is queried with `GetVolumeInformationByHandleW`; the initial filesystem allowlist is exactly NTFS, and query failure, malformed/empty result, or any other filesystem fails closed. Path-based `GetVolumeInformationW` is not accepted. Descendant handles must retain the expected volume identity and pass the same filesystem policy.
2. The initial policy for a selected workspace that is itself a mounted-folder root is explicit: reject it. The resolver must preserve the containing volume and mount-point component so the adapter can reject the reparse point during handle-relative traversal; it may not silently substitute the mounted target volume root. If this cannot be proven, initialization fails closed.

This closes the design ambiguity only. It does not implement the resolver or native adapter, and it does not replace the required mounted-folder-root adversarial test in the implementation branch. PR #51 remains draft/open until the later implementation proves both gates on Windows.


## Current-head documentation review — PR #51 trusted Windows root gate (2026-12-05)

- Reviewed current PR #51 head `07d4ab0415061f93d0be32cac8d0aeda0c364313` and the complete `docs/security/WINDOWS_ROOT_HANDLE_ACQUISITION_GATE.md` specification. This is a design-only PR; it does not implement a native adapter. No exact-head workflow runs are expected evidence of implementation correctness, and none were returned for this head.
- The current specification explicitly requires a retained volume-GUID root handle, handle-bound NTFS-only filesystem admission, validated one-component handle-relative traversal, post-open reparse/volume checks, rejection of a selected workspace that is itself a mount-point root, bounded final-file capture requirements, and no path-based fallback. The two previous design findings (filesystem query binding and selected-mounted-root ambiguity) are resolved at specification level only.
- **Documentation defect fixed:** the adversarial acceptance matrix contained a literal escaped newline between the reparse-point row and selected-mounted-root row, corrupting the Markdown table. Replaced it with a real row break; no security policy or implementation behavior changed.
- PR #51's live ancestry against `security/linux-root-handle-acquisition` is diverged 11 ahead / 3 behind, merge base `8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca`; GitHub reports mergeable=true. Reconcile the dependent stack before integration; do not infer conflict-free resolved-tree review from the mergeability flag alone.
- PR #51 remains draft/open. Independent Windows-native FFI/security review and implementation evidence remain separate acceptance gates. No merge, close, or branch deletion was performed.


## Current-head design review refresh — PR #51 — 2026-12-09

- Re-fetched PR #51 at current head `25fad5b61eea19113c4e2f11b216765024cf07ad`. The current PR patch remains a single documentation file; comparing the live branch to its declared/live parent `security/linux-root-handle-acquisition` at `03c07d372193a38c5e40d34bb00da791fb52897b` reports 5 ahead / 0 behind. The latest one-commit difference from the previously reviewed documentation head `07d4ab0415061f93d0be32cac8d0aeda0c364313` only repairs the adversarial-table line break and appends a review note; no runtime code is changed.
- The specification continues to require a retained volume-GUID root, handle-bound NTFS-only admission via `GetVolumeInformationByHandleW`, component-wise handle-relative traversal, post-open reparse and volume checks, explicit rejection of a selected mounted-folder root, bounded final-file capture, and no path fallback.
- No exact-head workflow run is expected for this documentation-only PR; none was returned. No formal review submission or inline thread is present. Existing comments/review records are author-associated, not independent approval.
- Disposition: the two previous design ambiguities are resolved at specification level only. PR #51 remains draft/open; the implementation proof and independent Windows-native review remain in descendant PRs #52/#53. No merge, close, or branch deletion.


## Exact-current-head refresh — PR #51 trusted Windows root gate — 2026-12-10

- Re-fetched PR #51 at current head `b9f203a8377d8842848edb5df855af40e6d273b7`. Compared with prior reviewed head `25fad5b61eea19113c4e2f11b216765024cf07ad`, the only unique delta is this eight-line documentation review note; no design requirement, source, workflow or build file changed.
- Re-reviewed the full 150-line gate. It explicitly requires a retained volume-GUID root handle; handle-bound NTFS-only admission via `GetVolumeInformationByHandleW`; one-component handle-relative traversal with pinned parent handles; post-open reparse and volume identity checks; rejection of a selected workspace that is itself a mounted-folder root; bounded read/capture requirements; and no path-based fallback.
- The two previously identified specification gaps remain resolved at the design level: filesystem admission is bound to the retained handle and the selected-mounted-root policy is reject/fail-closed. The resolver and native implementation still need to demonstrate these requirements; the design document is not proof that they work.
- Exact-head `pull_request`, `push`, and `workflow_dispatch` lookups returned no runs; combined status has no contexts. This is documentation-only; no runtime CI claim is made.
- Live base `security/linux-root-handle-acquisition` is `03c07d372193a38c5e40d34bb00da791fb52897b`; compare is **6 ahead / 0 behind**, merge base equals the base. GitHub PR metadata currently reports mergeable=true, but the PR remains draft/open. This REST result does not replace a Git-enabled resolved-tree audit.
- Formal reviews: 0; inline review threads: 0. Author-associated discussion comments exist; independent Windows-native review is still absent.

**Disposition:** exact-current-head design review complete; no new defect in this documentation-only delta. Keep PR #51 design-only and draft/open. Descendant implementation proof, selected-mounted-root adversarial test, native SDK/FFI validation and independent security review remain required. No merge, close, rebase, retarget, force update or branch deletion.


## Current-head review refresh — PR #51 trusted Windows root gate — 2026-12-15

- Re-fetched PR #51 at current head `74f128024ee678501b01b817dda31d8706f32d86`; its sole changed path remains this design document. The specification requires a retained volume-GUID root handle, handle-bound NTFS-only admission, one-component traversal from pinned parent handles, post-open reparse/volume checks, rejection of selected mounted-folder roots, bounded file capture, explicit sharing and no path fallback.
- Re-reviewed the detailed sequence and adversarial matrix. The earlier two specification ambiguities remain resolved at design level: filesystem type is queried through the retained root handle, and a selected workspace that is itself a mounted-folder root is rejected rather than silently re-rooted on the target volume.
- The document explicitly requires exact native API/FFI proof for `CreateFileW`, `NtCreateFile`, `OBJECT_ATTRIBUTES.RootDirectory`, `OBJ_DONT_REPARSE`, `FILE_OPEN_REPARSE_POINT`, handle information classes and ownership/close paths. This is appropriate as an implementation gate; the design itself is not proof those APIs behave as assumed on the supported target matrix.
- Current PR #51 compare against declared base `security/linux-root-handle-acquisition` at `03c07d372193a38c5e40d34bb00da791fb52897b` is **7 ahead / 0 behind**, clean merge base. It is open/draft/mergeable=true; this is documentation ancestry metadata, not implementation acceptance.
- Exact-head workflow lookup and combined status for `74f1280...` returned no runs/contexts; no code CI is claimed for this design-only branch. Formal review list is empty; author-associated discussion history is not independent security approval.
- The dependent implementation branches #52 and #53 exist, but their separate source, tests, CI, filesystem behavior and FFI gates must be reviewed independently. Do not mark this gate complete from the presence of those PRs.

**Disposition:** Design review complete; no new documentation defect confirmed. Keep PR #51 draft/open until the native prototype demonstrates all exit criteria on the supported Windows/NTFS matrix and an independent Windows-native security review is recorded.
