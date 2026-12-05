# Safe Patch Preview and Recovery

<escape>**Current security status: patch application and backup restoration are disabled.**</escape> The TypeScript path-based writer is not a security boundary. The steps below describe the intended user workflow only; commands currently return a fail-closed disabled result until Rust handle-relative, identity-checked writes are implemented and reviewed.

## Preview a proposed file

1. Open the existing target file in VS Code.
2. If the target has unsaved edits, save it when prompted. Cancelling leaves the patch unapplied.
3. Run **LOCO: Preview Patch from File** from the Command Palette.
4. Select a text/source file containing the proposed complete replacement contents.
5. Review the VS Code diff. The target is shown against the proposed content.
6. Confirm **Apply Patch** in the modal prompt to write the change. Dismissing the prompt or choosing another action cancels.

This command expects a complete proposed file, not a unified diff. It applies to the active editor's file.

## Safety checks

- The target must already exist, be a regular file, and resolve inside an open workspace folder. Symlinks are resolved before the workspace-boundary check.
- Binary files, invalid UTF-8, and files larger than 2 MiB are rejected.
- Three-way merge conflicts are rejected; conflict markers are never written automatically.
- The file is re-read after the preview and approval. If its bytes changed, the operation aborts and asks for a fresh preview.
- A backup is written before replacement. The replacement is written to a temporary file in the same directory and renamed into place.
- Patch application is never automatic. A modal confirmation is required every time.

## Restore a backup

1. Run **LOCO: Restore Patch Backup**.
2. Select the backup by target file and timestamp.
3. Review the restore diff.
4. Confirm **Restore Backup** in the modal prompt.

Restoring also creates a backup of the current file first, so the restore itself can be reversed. LOCO retains up to 20 backup records in VS Code extension global storage. Backup files are written with owner-only permissions where supported.

## Current limitations

- One existing file per operation; this is not a multi-file transaction.
- The proposed file must contain the complete desired file contents. Unified-diff parsing is not implemented.
- New-file creation, deletion, binary edits, and files over 2 MiB are not supported.
- The assistant chat does not yet convert generated code blocks into patch proposals automatically. The Command Palette workflow is the explicit entry point.
- Backups live in the local VS Code extension storage and are not synchronized as a repository-level backup. Keep normal source control and backup practices.



## PR #6 security review update — 2026-12-05

A scoped review of the current TypeScript patch manager and streaming reader identified blockers that must be resolved before this feature stack can be treated as safe for privileged writes or untrusted provider responses.

1. **Path-based write TOCTOU:** `PatchManager` resolves and checks a path, previews bytes, re-reads the target, creates a backup, re-reads again, and finally performs a path-based rename. A target or ancestor directory can change after the last comparison and before rename. The repeated path-based read does not make the final replacement atomic with respect to identity. A handle-relative/identity-checked commit primitive in the Rust authority is required; do not treat the TypeScript path writer as a security boundary.
2. **Unbounded file reads:** the 2 MiB limit is checked using metadata before `readFile`, but the later path-based reads are not bounded. A replacement between stat and read can cause an arbitrarily large allocation. Backup restore reads the backup completely before checking its size. Reads must be from retained handles, bounded to limit + 1, with identity/metadata checks.
3. **Unbounded provider error bodies:** the streaming error path uses `response.text()` and only then slices 500 characters, which still buffers the entire response. It must consume only a bounded prefix and cancel the reader.
4. **Unbounded stream framing:** the SSE/NDJSON parser has no maximum buffer, event or total response size. A provider that omits newlines/event delimiters or sends a huge event can grow the extension-host buffer without limit. Add explicit caps and cancel/fail closed when exceeded.

Inline review findings were submitted on PR #6 in review #6200968053. The exact-head check at that time found no workflow runs for `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614`.


## Exact-head review follow-up — 2026-12-05

Current branch head: `8f882fba2b9fcbc673a5f358cfb2fb4c2e56fc4a`. The current compare against `main` (`270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`) is **49 ahead / 0 behind**, with main as merge base. The previous 48-ahead/49-behind divergent-graph statement above was stale and is superseded by this current comparison. GitHub reports PR #6 mergeable, but mergeability does not resolve the code findings.

Additional bounded-resource findings confirmed at the current head:
- The command handler reads the selected proposed file completely through `vscode.workspace.fs.readFile` before `PatchManager` checks the 2 MiB patch limit. The size check therefore does not bound the initial allocation.
- `LOCOAgent.askStream` concatenates every emitted chunk into one `response` string and later stores the complete result without a total-output cap.
- `consumeModelStream` releases its reader lock in `finally`, but does not cancel the underlying response body when JSON parsing or the consumer callback throws. A provider can continue sending after the consumer has failed.

These are in addition to the existing four inline blocking threads: unbounded target/backup reads, path-based write TOCTOU, unbounded HTTP error bodies, and unbounded SSE/NDJSON framing. Fixes require bounded file/stream reads, total response caps, reader cancellation, and a Rust handle-relative identity-checked commit primitive. The TypeScript patch writer must not be treated as a security boundary or enabled for privileged writes before those controls exist.

No exact-head Actions runs were returned for `8f882fba...`. The earlier Node 20/22 streaming compile/test result on `7ce37bbc...` is historical and does not validate this consolidated head; the retrieval benchmark's five cases remain a smoke-test seed only. Keep PR #6 unmerged pending remediation, exact-head CI, independent review and full feature-stack acceptance.


## Fail-closed status — 2026-12-05

The TypeScript patch-apply and backup-restore entry points are disabled until a Rust-authoritative, handle-relative and identity-checked commit primitive is implemented and reviewed. Modal user approval and path-based re-reads do not close the final target/ancestor replacement race. The UI commands remain registered but return an explicit disabled result; no TypeScript path-based rename is accepted as a security boundary.

The proposed-file read now uses a retained file handle, rejects non-regular files and files larger than 2 MiB, reads at most 2 MiB + 1, and compares handle metadata before and after the read. Provider streams now have 64 KiB line, 256 KiB event, 8 MiB total-response and 500-byte error-detail caps; parse/consumer/limit failures cancel the underlying response reader. Streamed history accumulation is capped at 2 MiB.

These are bounded-resource mitigations, not a substitute for the native write-authority implementation. Exact-head CI and independent security review remain required.


## Consolidated-stack remediation update — 2026-12-05

The current consolidation/validated-feature-stack branch has bounded streaming and a fail-closed patch-write gate:
- Provider error details are read to at most 500 bytes and the response reader is cancelled at the cap.
- SSE/NDJSON framing enforces 64 KiB line, 256 KiB event and 8 MiB total-response limits.
- Parsing, consumer callback and size-limit failures cancel the provider response reader.
- LOCOAgent.askStream stops accumulating/storing output after 2 MiB.
- The user-selected proposed file is read through one retained file handle, with a 2 MiB + 1 read cap and before/after handle metadata checks (including device/inode, size, mtime and ctime).
- TypeScript patch apply and backup restore now fail closed. They remain disabled until a Rust handle-relative, identity-checked commit primitive exists.

Added regression cases for oversized lines/events/total response, bounded error detail and reader cancellation. These source/test changes are committed, but exact-head CI has not yet been observed. The outstanding path-based write TOCTOU is mitigated by disabling the TypeScript write entry points; this does not implement the missing native write authority. Keep PR #6 unmerged pending exact-head CI, remaining bounded target/backup-read review, native write-authority implementation, independent security approval and stack reconciliation.
