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


## PR #44 scoped review follow-up — 2026-12-05

Reviewed the exact PR head `5df9f48048005a15234e18dc2dd6ded35c2e8ac5`. The design remains explicitly a proposal and does not claim that a Windows adapter is implemented or enabled. The added Linux snapshot stress test verifies that successful captures contain one of the two complete payloads and that the snapshot length/digest validates.

**Review finding:** the test's two-party start barrier does not guarantee that the writer and capture loop overlap. The scheduler may allow the writer to complete all 100 atomic replacements before the reader begins capturing, so the test can pass without exercising replacement during capture. The `successful_captures > 0` assertion does not prove overlap. A deterministic handshake/iteration protocol or a test hook around handle acquisition is needed before this is accepted as race coverage.

PR #44 exact-head compare is 3 commits ahead / 0 behind its declared base, with merge base equal to the base. Contract Validation [run #44249931834](https://github.com/Veeresh-11/Loco-Agent/actions/runs/44249931834) and Rust Core Tests [run #44249931953](https://github.com/Veeresh-11/Loco-Agent/actions/runs/44249931953) passed; Rust jobs passed Ubuntu, Windows and macOS. CI success does not remove the test-quality finding. No formal reviews or inline threads existed before this scoped review; review submission 6200848125 adds the finding.

The later Windows implementation chain (#51–#53) supersedes this proposal's open implementation questions in part: it uses an x86_64-only native FFI gate, handle-bound NTFS admission, handle-relative opens, 128-bit `FILE_ID_INFO`, and bounded snapshot capture. Those later branches still have their own independent review and ancestry/CI gates; this document remains historical design context, not a substitute for their implementation review.


## PR #44 race-test finding resolution — 2026-12-05

The prior probabilistic 100-iteration stress test was replaced with deterministic synchronization. The first implementation (commit `c05dba3b3d3c0da2490cfbbc0b20316a3f072b8f`) exposed an important existing policy: after an atomic rename removes the original inode's last directory link, the adapter's link-count policy rejects it as `HardLinkNotAllowed`. That first test incorrectly expected a successful capture and failed on Ubuntu (89 passed / 1 failed). It was corrected rather than weakening the hard-link policy.

The current implementation at code commit `32bd557a422103e84cd3ae38e79fa1973a831282` uses a private `capture_with_before_read` synchronization seam. Production `WorkspaceSnapshotAdapter::capture` calls it with a no-op callback; the test supplies a channel handshake. The test opens the target through `openat2`, validates its initial metadata/link count, pauses immediately before reading, atomically renames a prepared replacement over the target path, and then resumes capture. The opened descriptor still refers to the original inode, but the after-read metadata comparison detects its changed link count and returns `AcquisitionFailed`. The test asserts the path now contains the replacement bytes and the capture fails closed.

This deterministic sequence directly establishes that replacement occurred after descriptor acquisition and before reading, and that the adapter rejects the changed file identity/link metadata. It resolves the original test-quality finding without weakening the existing hard-link/mutation policy. It does not claim an atomic snapshot of arbitrary in-place writes.

Validation status: corrected docs-inclusive PR head `e721995a20c33aa115feef18558c5b6a6465b98d` passed Rust Core Tests [run #47485169870](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47485169870) on Ubuntu, Windows and macOS, and Contract Validation [run #47485169854](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47485169854). The Ubuntu log confirms `rejects_path_replacement_after_open_before_read` passed and reports 90 passed / 0 failed. The first attempt at `c05dba3b...` failed (89 passed / 1 failed) because it incorrectly expected success despite the existing link-count policy; corrected code head `32bd557a...` now tests the intended fail-closed behavior. The race-test review finding is resolved and validated on the current PR head.


## Current-head review refresh — PR #44 Windows snapshot design and deterministic Linux rename test — 2026-12-15

- Re-fetched PR #44 at exact head `94ce517b222be04dd331958f2135c7d681904dad`. The PR changes `docs/security/WINDOWS_SNAPSHOT_ACQUISITION_DESIGN.md` and `core/loco-core/src/linux_snapshot_adapter.rs`.
- The Windows design remains explicitly proposal-only. It correctly identifies path/namespace confusion, reparse traversal, component replacement, mutation, special targets, hard links, byte limits and reserved names. It proposes one-component handle-relative `NtCreateFile` opens, post-open reparse inspection, explicit share modes, bounded reads, metadata comparison and no path fallback. It does not implement or prove Windows security parity.
- Important inherited design gate: the document's `CreateFileW + FILE_FLAG_BACKUP_SEMANTICS` root-open sketch is not by itself proof that the initial root was acquired without following an attacker-controlled reparse/mount point. Treat trusted root acquisition as a separate prerequisite. PR #47's child design adds a volume-GUID/handle-bound NTFS admission and mounted-folder-root rejection proposal, but PR #47 itself is not reconciled into this branch and is not implementation evidence.
- The Linux source delta adds a private `capture_with_before_read` test seam and a channel-coordinated path-replacement test. Production capture supplies a no-op callback. The test opens and validates the descriptor, pauses before reading, replaces the path, then asserts the opened descriptor capture fails closed. This is a deterministic replacement test; it does not alter Windows runtime behavior.
- This Linux test is functionally overlapping with PR #43's newer deterministic after-open replacement test. PR #43 additionally verifies a subsequent stable replacement capture and includes the stress-loop success assertion. PR #44's test therefore appears redundant/weaker relative to #43; preserve the Windows design document as distinct value, but do not treat the Linux seam/test as an additional production fix or merge both blindly.
- Exact current-head Contract Validation run **47485328771: SUCCESS**; Rust Core Tests run **47485328760: SUCCESS**, all macOS/Ubuntu/Windows jobs.
- Compare PR #44 with current PR #41 head `899c1fda352d3e478c064b9fc357449cd82293a5`: **9 ahead / 4 behind**, diverged at `1c57f24a236ef945076060dd440d7841abdf360c`. Compare with current PR #43 head `c36d9e1d3083250e5792a26b143027d075cf1db5`: **7 ahead / 19 behind**, diverged at `8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca`. GitHub currently reports PR #44 open/draft/mergeable=true; this flag does not resolve the divergent ancestry.
- Formal review list contains only the repository-owner COMMENT review `6200848125`, anchored to older head `5df9f480...`; no independent review or inline thread is recorded for the current head.

**Disposition:** Current PR #44 source/docs and exact-head CI reviewed. No new production defect was confirmed. Keep it draft/open: Windows trusted-root acquisition, exact native API/FFI semantics, filesystem support and independent Windows security review remain open; the Linux test seam is overlapping with the stronger #43 test. No Windows adapter is implemented or enabled by this PR.
