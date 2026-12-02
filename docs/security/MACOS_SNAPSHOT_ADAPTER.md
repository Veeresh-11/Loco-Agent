# macOS workspace snapshot adapter prototype

The macOS adapter pins an absolute, resolved workspace root by walking from `/` with descriptor-relative `openat` calls. Callers must provide the resolved path (for example, the workspace folder's canonical filesystem path); symlink components in that resolved path are rejected. Every path component is opened with `O_NOFOLLOW`; the final directory descriptor is retained as the workspace capability.

Capture walks each requested parent component relative to the retained workspace handle, rejecting symlinks and descendant mount/device crossings. The final file is opened with `O_NOFOLLOW | O_NONBLOCK`, checked as a regular file, rejected when its link count is not one, and read under both request and global byte limits. Device, inode, length, link count, mtime, and ctime are compared before and after the read. The shared snapshot helper creates and validates the content digest.

This is a read-only prototype. Metadata comparisons are best-effort mutation detection, not an atomic snapshot guarantee. It does not implement writes, approvals, authorization, or process execution. Runtime validation on supported macOS versions and filesystems remains required, including mount behavior, concurrent mutation, and filesystem-specific semantics.


## Security review follow-up — 2026-12-02 (PR #56)

PR #56 adds a test-only intermediate-directory symlink-swap stress case. Review of exact head `459c3f723a88da3fd34f858233ef50bff50f44d7` found that the test does **not** exercise the critical retained-descriptor rename-out case. Its writer renames `workspace/nested` to `workspace/nested-held-{index}`, which remains inside the workspace, then installs an outside symlink at the original pathname. That checks rejection of a symlink replacement, but does not move an already-open directory descriptor outside the workspace.

The adapter's capture path opens each intermediate directory with descriptor-relative `openat(O_DIRECTORY | O_NOFOLLOW)`, retains that descriptor as `parent`, and later opens the final component relative to it. It checks that the opened directory is on the root device, but device equality is not an ancestry proof. If an attacker can rename the already-opened directory to a location outside the workspace on the same filesystem between the intermediate `openat` and final `openat`, the retained descriptor still refers to that directory and the final open may read its outside file. The current test's same-workspace rename cannot detect this.

**High-priority unresolved confinement issue:** add a deterministic adversarial test that pauses after intermediate-directory acquisition, moves that directory outside the workspace (same filesystem/device), resumes capture, and asserts no outside sentinel bytes are returned. The implementation must provide a race-resistant ancestry/confinement guarantee. If macOS APIs/filesystem semantics cannot provide that guarantee, narrow the security claim and keep this adapter unavailable for security-sensitive confinement. Do not substitute a racy path-string ancestry check. The separate symlink-swap stress test also needs explicit reader/writer overlap or phase synchronization; its barrier alone does not guarantee the capture loop runs during the swap.

Metadata comparisons remain best-effort mutation detection, not atomic snapshot semantics. Exact-head Rust Core Tests run #45174757146 and Contract Validation run #45174756537 both passed; these results do not resolve the confinement finding. PR #56 remains draft/open and is not accepted for merge.
