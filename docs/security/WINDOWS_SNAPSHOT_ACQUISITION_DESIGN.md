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
