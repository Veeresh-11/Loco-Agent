# Safe Patch Preview and Recovery

LOCO's patch writer now uses an explicit review-and-approval flow.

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

Inline review findings were submitted on PR #6 in review #6200968053. Exact-head workflow runs were not returned for current head `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614`. Current branch comparison against `main` is 48 ahead / 49 behind with merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`; GitHub reports mergeable=true, but the graph is divergent. Keep PR #6 unmerged until the path/handle, bounded-read, streaming-cap, and Rust-authority issues are addressed and the full stack is reconciled.
