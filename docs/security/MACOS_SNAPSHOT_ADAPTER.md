# macOS workspace snapshot adapter prototype

The macOS adapter pins an absolute, resolved workspace root by walking from `/` with descriptor-relative `openat` calls. Callers must provide the resolved path (for example, the workspace folder's canonical filesystem path); symlink components in that resolved path are rejected. Every path component is opened with `O_NOFOLLOW`; the final directory descriptor is retained as the workspace capability.

Capture walks each requested parent component relative to the retained workspace handle, rejecting symlinks and descendant mount/device crossings. The final file is opened with `O_NOFOLLOW | O_NONBLOCK`, checked as a regular file, rejected when its link count is not one, and read under both request and global byte limits. Device, inode, length, link count, mtime, and ctime are compared before and after the read. The shared snapshot helper creates and validates the content digest.

This is a read-only prototype. Metadata comparisons are best-effort mutation detection, not an atomic snapshot guarantee. It does not implement writes, approvals, authorization, or process execution. Runtime validation on supported macOS versions and filesystems remains required, including mount behavior, concurrent mutation, and filesystem-specific semantics.


## Scoped security review follow-up — 2026-12-02

Reviewed PR #54 at exact code head `a208428764504626de5abd02cf5658aaea172b0d`.

**Disposition: not accepted for security-sensitive workspace confinement pending remediation.** The review identified a descendant-directory rename-out race. During `capture()`, the adapter opens each intermediate directory with descriptor-relative `openat(O_DIRECTORY | O_NOFOLLOW)`, checks only directory type and `st_dev`, then retains that descriptor for subsequent traversal. If a concurrent actor renames that opened directory outside the workspace before the final component is opened, the descriptor remains usable and the subsequent `openat` can read a file from the moved-out directory. `O_NOFOLLOW` prevents symlink traversal; it does not constrain directory rename/move. `st_dev` equality does not prove that the opened directory remains beneath the retained root.

**Required follow-up:** add a deterministic adversarial test that pauses after an intermediate directory is opened, renames that directory outside the workspace, resumes capture, and proves that no outside bytes are returned. The implementation must establish race-resistant ancestry/confinement. If the supported macOS APIs cannot provide this guarantee, keep the adapter unavailable for security-sensitive use and narrow its security claim rather than treating descriptor-relative `openat` as a beneath-root guarantee.

Existing tests cover symlinks, hard links, file type, size, missing paths and metadata changes, but not the rename-out race. The existing before/after metadata comparison remains best-effort mutation detection, not atomic snapshot semantics. The `st_dev` check is a device/mount boundary check only; it is not proof of firmlink exclusion or an authorization signal.

Exact-head Rust Core Tests [#45171448779](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45171448779) and Contract Validation [#45171448758](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45171448758) passed on the reviewed head. These runs do not exercise the rename-out race. PR #54 remains draft/open; no production acceptance or independent security approval is claimed. PR discussion comment [#7332369497](https://github.com/Veeresh-11/Loco-Agent/pull/54#issuecomment-7332369497) records the finding.
