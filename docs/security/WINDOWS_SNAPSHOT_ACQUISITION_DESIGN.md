# Windows Workspace Snapshot Acquisition — Security Design

Status: design proposal; implementation is not yet enabled.

## Goal
Create a Windows-only, fail-closed adapter for the read-only WorkspaceSnapshotAdapter contract. It must remain workspace-root bound and reject reparse points during traversal.

## Threats
- Traversal, drive/UNC/NT namespace path confusion
- Symlinks, junctions, mount points and other reparse points
- Component replacement / TOCTOU races
- Mutation while reading, special targets, size abuse, hard-link aliases
- Case/normalization, reserved names, alternate data streams

## Proposed approach
1. Apply portable lexical path validation: reject absolute, drive-qualified, UNC, ADS colon, empty, dot/dot-dot, trailing dot/space, control characters, and reserved device stems.
2. Pin root with a directory handle from CreateFileW + FILE_FLAG_BACKUP_SEMANTICS; keep it for adapter lifetime. Canonical path is diagnostic only.
3. Avoid opening the entire relative path in one ordinary CreateFileW call. Prototype handle-relative traversal using native NtCreateFile and OBJECT_ATTRIBUTES.RootDirectory, one component at a time.
4. Open components without following reparse points (FILE_OPEN_REPARSE_POINT / FILE_FLAG_OPEN_REPARSE_POINT semantics), inspect opened handle attributes/tag, reject FILE_ATTRIBUTE_REPARSE_POINT; intermediate components must be directories.
5. Define explicit share modes; prototype read-only sharing and deny write/delete sharing to reduce mutation while held. Fail closed on sharing violations and review deadlock implications.
6. Final target must be a regular file; reject directory/device/pipe-like objects. Consider hard-link rejection with handle-based information; document filesystem limitations.
7. Enforce byte cap before and during bounded reads; read only from final handle.
8. Compare handle metadata before/after read (file ID, volume identity, size, link count where available, timestamps). Reject mismatch. This is best-effort detection, not atomic snapshot guarantee.
9. SHA-256 captured bytes and length remain authoritative; validate existing snapshot contract.
10. No path-based fallback or weaker adapter fallback. Unsupported native behavior returns acquisition failure.

## Implementation gates
- Validate native NtCreateFile interface/structures for supported Windows targets and keep FFI minimal.
- Review FileAttributeTagInfo, FileIdInfo and compatibility fallback options.
- Validate sharing behavior and link-count policy.
- Test on Windows CI and NTFS; treat other filesystems separately until verified.

## Adversarial tests
Root/nested directories; empty and cap-boundary files; absolute/drive/UNC/ADS/traversal/reserved names; symlink/junction/mount-point reparse in every path component; rename/replacement races; concurrent mutation; directory and special-object attempts; hard links; case collisions; file ID and metadata stability; request parser fuzz/property tests.

## Open questions
- Native handle-relative traversal compatibility and FFI review
- Reliable handle metadata classes across supported Windows versions
- Fail-closed sharing violation behavior
- Hard-link policy and filesystem support
- CI matrix and unsupported filesystem behavior

## References (Microsoft Learn)
- CreateFileW: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
- GetFinalPathNameByHandleW: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew
- Creating and Opening Files: https://learn.microsoft.com/en-us/windows/desktop/FileIO/creating-and-opening-files

This document is a design gate, not an implementation claim or proof of Windows security parity.

## Additional native API review (2026-11-18)

### Handle-relative component opens
Microsoft documents that `NtCreateFile` can receive an `OBJECT_ATTRIBUTES.RootDirectory` handle and a relative `ObjectName`, so a traversal prototype should open one component at a time from a trusted parent handle. Use a single component per operation; do not pass user-supplied multi-component strings to the native call.

### Reparse-point gate
`FILE_OPEN_REPARSE_POINT` opens a reparse point itself rather than following normal reparse processing for the final target. The `OBJ_DONT_REPARSE` object attribute is documented to fail parsing when reparse points are encountered. These controls must be tested and combined with post-open handle inspection; a flag alone is not a security proof.

### Critical root-handle acquisition caveat
The relative-open API documents how a preexisting directory handle anchors subsequent opens. It does not, by itself, prove that the initial workspace root was reached without following an attacker-controlled reparse point. Root acquisition must therefore be separately specified and tested. If root acquisition cannot establish the intended boundary, the adapter must reject initialization rather than proceed.

### Prototype acceptance criteria
- Trusted root handle acquisition documented for supported Windows versions/filesystems.
- Component-wise relative opens from each pinned parent handle.
- Reparse-point rejection during parse and post-open inspection.
- Intermediate handle must be verified as a directory.
- Final handle must be verified as a regular file.
- Byte cap enforced; metadata before/after read compared.
- No fallback to ordinary path-based opening.
- Adversarial tests for root and nested reparse paths, rename races, and unsupported filesystems.

### Microsoft sources
- `NtCreateFile`: https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntcreatefile
- `OBJECT_ATTRIBUTES`: https://learn.microsoft.com/windows/win32/api/ntdef/ns-ntdef-_object_attributes
- `OBJ_DONT_REPARSE` is documented as a reparse parsing guard in `OBJECT_ATTRIBUTES`; validate actual behavior on the supported user-mode target matrix before relying on it.


## Root-acquisition dependency and review disposition — 2026-12-05

This document defines the overall Windows snapshot acquisition approach, but it does not itself specify the trusted initial-root procedure. That requirement is a separate blocking gate and is detailed in [Windows Trusted Workspace Root Acquisition Gate](https://github.com/Veeresh-11/Loco-Agent/blob/security/windows-root-handle-proof/docs/security/WINDOWS_ROOT_HANDLE_ACQUISITION_GATE.md).

The detailed gate currently requires:
- Open a canonical local volume-GUID root and retain the handle.
- Query filesystem type from that same handle using GetVolumeInformationByHandleW; initially admit NTFS only and fail closed otherwise.
- Traverse one component at a time from pinned parent handles and inspect every opened handle.
- Reject a selected workspace directory that is itself a mounted-folder root; the resolver must preserve the containing-volume path and mount-point component or fail closed.
- No path-based fallback.

These are prerequisites, not proof that this design branch or a production adapter implements them. The native prototype PR #52 remains blocked by its outstanding filesystem admission, real mounted-folder test, rename assertion, symlink-skip, and FFI review findings.

### Scoped review result

Reviewed PR #47's 26-line design refinement. It correctly separates root acquisition from subsequent relative traversal, requires single-component opens, combines reparse controls with post-open inspection, and keeps implementation/security parity explicitly unclaimed. No source-code changes are present in this PR. The root-acquisition dependency above is the required follow-on, not an implementation approval.


## Exact-current-head review — PR #47 / trusted Windows root acquisition dependency — 2026-12-10

- Reviewed branch `security/windows-root-handle-acquisition-gate` at exact head `a4479cdf55f4d1147c38e23d1cfdfade132e9519`, PR #47 complete diff, and the complete current `WINDOWS_SNAPSHOT_ACQUISITION_DESIGN.md` document (blob `18becb15f722255ff2f3a7da507cd412bd03606b`). The exact unique delta is documentation-only: 44 additions in one design document; no Rust, workflow, build or test source changed.
- The added section correctly distinguishes the trusted initial-root acquisition problem from later handle-relative traversal; specifies one validated component per `NtCreateFile` operation from a pinned parent; treats `FILE_OPEN_REPARSE_POINT` and `OBJ_DONT_REPARSE` as controls that still require post-open inspection; requires explicit sharing, final regular-file checks, bounded reads, before/after metadata checks and no path-based fallback.
- The root-acquisition dependency is clearly linked to the separate gate on `security/windows-root-handle-proof`, including handle-bound NTFS-only admission and rejection of a selected workspace that is itself a mounted-folder root. The text explicitly says this design branch does not implement an adapter or prove Windows security parity. No direct defect was confirmed in this documentation-only delta. Native API semantics and the supported Windows target matrix still require independent Windows SDK/FFI validation; this review is not that approval.
- Exact PR #47 head `a4479cdf...`: pull-request and push workflow lookups returned no runs; combined commit status returned zero contexts. Since the unique delta is docs-only and does not touch workflow paths, no code CI result is claimed or required solely by this documentation change; source/adapter acceptance remains governed by dependent PR #52/#53 gates.
- Live declared base branch `security/windows-snapshot-acquisition-design` is `94ce517b222be04dd331958f2135c7d681904dad`. Compare against PR #47 head is 2 ahead / 6 behind, diverged at merge base `5df9f48048005a15234e18dc2dd6ded35c2e8ac5`. Git-enabled unique-commit/ordered-parent/resolved-tree reconciliation remains required before integration; do not infer a safe merge from compare counts.
- PR #47 remains open/draft/non-mergeable; formal reviews = 0 and inline threads = 0. No PR/branch state changes were made.

**Disposition:** exact-current-head documentation review complete; no direct defect confirmed in the docs delta. Design-only status preserved. Dependent Windows root implementation, mounted-folder proof, native FFI/API validation, exact-head CI and live-base ancestry remain open. No merge, close, rebase, force update or branch deletion.


## Exact-current-head refresh — PR #47 Windows root-acquisition design — 2026-12-10

- Re-fetched PR #47 at docs-inclusive head `43896f8af58805d012664ceefac3be8e0bb314e2`. Compared with prior reviewed head `a4479cdf55f4d1147c38e23d1cfdfade132e9519`, the only new commit changes this document (+12 lines); no source, workflow, build or test file changed.
- Re-reviewed the current document and complete PR diff. It remains a design-only refinement: one-component `NtCreateFile` opens relative to a trusted parent; reparse controls combined with post-open inspection; explicit sharing and file-type checks; bounded reads and metadata comparison; no path-based fallback. It correctly treats initial trusted-root acquisition as a separate dependency rather than claiming that relative opens alone prove root provenance.
- The document's separate root-acquisition dependency calls for a canonical local volume-GUID root, handle-bound NTFS-only admission, component-by-component handle traversal, rejection of a selected workspace that is itself a mounted-folder root, and fail-closed behavior. These remain design requirements, not implementation evidence. The native prototype and independent SDK/FFI/runtime validation are separate acceptance gates.
- No direct defect was confirmed in this docs-only successor. `OBJ_DONT_REPARSE` and native user-mode `NtCreateFile` semantics still require independent Windows SDK/runtime validation; this document cannot prove those semantics.
- Exact-head `pull_request`, `push`, and `workflow_dispatch` lookups for `43896f8...` returned no runs; combined status has no contexts. Because the unique delta is documentation-only and does not alter workflow paths, no code CI pass is claimed or required solely for this documentation update. Dependent implementation CI remains separate.
- Live base `security/windows-snapshot-acquisition-design` is `94ce517b222be04dd331958f2135c7d681904dad`; compare is **3 ahead / 6 behind**, diverged at `5df9f48048005a15234e18dc2dd6ded35c2e8ac5`. Compare to main is 107 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. PR #47 remains open/draft/non-mergeable.
- Formal review submissions: 0; inline review threads: 0. One author-associated discussion review comment exists; it is not independent approval.

**Disposition:** exact-current-head documentation review complete; no direct defect in this design-only delta. Keep PR #47 open/draft. Trusted-root implementation, mounted-folder proof, independent native API/FFI validation and Git-enabled ordered-parent/resolved-tree reconciliation remain outstanding. No merge, close, rebase, retarget, force update or branch deletion.


## Current-head review refresh — PR #47 Windows root-acquisition dependency — 2026-12-15

- Re-fetched PR #47 at exact head `2210f29dff2626e39fe43c0acdfe1db8669065cd`. Its unique delta remains documentation-only in `docs/security/WINDOWS_SNAPSHOT_ACQUISITION_DESIGN.md`; no runtime source, workflow or test file changed.
- Re-reviewed the root-acquisition clarification: it correctly distinguishes a trusted initial volume-root handle from later component-wise traversal; requires a retained volume-GUID root, handle-bound NTFS-only admission, pinned parent handles, one-component `NtCreateFile` opens, post-open reparse/volume checks, rejection of a selected workspace that is itself a mounted-folder root, bounded capture and no path fallback.
- The referenced detailed gate is on PR #51 / `security/windows-root-handle-proof`, not implemented by this PR. PR #51 remains a separate design-only branch; neither document proves native behavior or Windows security parity.
- Exact-head pull_request workflows and combined status for `2210f29...` are empty. This docs-only change has no code CI result to claim. Formal review list is empty.
- Current PR #44 head is `8c89e857e678ae02dce073ff5948791dea50a028`; PR #47 compare is **4 ahead / 7 behind**, diverged at `5df9f48048005a15234e18dc2dd6ded35c2e8ac5`. GitHub reports PR #47 open/draft/non-mergeable. Do not infer resolved-tree safety from branch metadata.
- PR #51's current gate branch head is `74f128024ee678501b01b817dda31d8706f32d86`, compare 7 ahead / 0 behind its declared base `03c07d372193a38c5e40d34bb00da791fb52897b`; it is still design-only and its exact-head workflow lookup returned no runs.

**Disposition:** No new defect in the PR #47 documentation delta. Keep draft/open; trusted-root implementation, mounted-folder-root adversarial proof, exact native API/FFI validation, Windows filesystem support and independent security review remain open.
