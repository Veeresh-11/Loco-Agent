# macOS workspace snapshot adapter prototype

The macOS adapter pins an absolute, resolved workspace root by walking from `/` with descriptor-relative `openat` calls. Callers must provide the resolved path (for example, the workspace folder's canonical filesystem path); symlink components in that resolved path are rejected. Every path component is opened with `O_NOFOLLOW`; the final directory descriptor is retained as the workspace capability.

Capture walks each requested parent component relative to the retained workspace handle, rejecting symlinks and descendant mount/device crossings. The final file is opened with `O_NOFOLLOW | O_NONBLOCK`, checked as a regular file, rejected when its link count is not one, and read under both request and global byte limits. Device, inode, length, link count, mtime, and ctime are compared before and after the read. The shared snapshot helper creates and validates the content digest.

This is a read-only prototype. Metadata comparisons are best-effort mutation detection, not an atomic snapshot guarantee. It does not implement writes, approvals, authorization, or process execution. Runtime validation on supported macOS versions and filesystems remains required, including mount behavior, concurrent mutation, and filesystem-specific semantics.

## Follow-up — APFS volume identity boundary (2026-11-24)

The adapter now records the filesystem identity returned by `fstatfs` on the retained workspace-root descriptor. After each descriptor-relative intermediate-directory open and final-file open, it queries `f_fsid` on that opened descriptor and requires the value to match the root identity. The existing `st_dev` check remains in place. The filesystem identity is handled as an opaque fixed-width Darwin `fsid_t` representation; the code does not inspect libc's private fields.

### Native evidence

PR #77 exact-head commit `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` passed:
- Rust Core Tests run [45322641807](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641807): Ubuntu, Windows, and macOS.
- Contract Validation run [45322641628](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641628).
- GitGuardian Security Checks on the exact commit.

The macOS 26.7.2 (build 25G332, arm64) job successfully ran the native firmlink metadata diagnostic, core unit tests, and nested APFS volume fixture. The nested-volume test asserted distinct handle-derived `f_fsid` values as well as distinct `st_dev`, then verified capture failed closed. Ubuntu's real bind-mount and distinct ext4 mount tests passed; Windows' real secondary NTFS mountpoint test passed.

The separate System/Data diagnostic previously observed the harder case: `/` and `/Users` shared `st_dev` but returned distinct `f_fsid` values. PR #77's test-only adapter rooted at `/` verifies capture through the actual `/Users` mapping fails before content acquisition.

### Security scope and limitations

This is a handle-derived **volume identity boundary**, not a universal firmlink detector. It rejects traversal when an opened descendant resolves to a different filesystem identity than the retained root, including the observed System-to-Data mapping on the tested runner. It does not prove that every firmlink crosses a distinct `f_fsid`, and it cannot distinguish a hypothetical same-volume firmlink from an ordinary directory by volume identity alone.

The hosted macOS runner returned `SF_NOUNLINK`, not `SF_FIRMLINK`, for mapped entries through the tested metadata APIs. The implementation does not reinterpret `SF_NOUNLINK`, `sunlnk`, or pathname maps as firmlink evidence. The native firmlink-specific signal remains unresolved for general cases. Do not expand the claim to other macOS releases, APFS arrangements, HFS+, network/removable filesystems, or untested storage configurations.

This remains a read-only snapshot prototype. Metadata checks are not an atomic snapshot guarantee and do not implement approvals, controlled writes, or process execution. PR #77 remains draft pending the broader independent security review and completion of the approval/write/integration gates.



## Documentation review — PR #78 (2026-12-05)

PR #78 updates this document to record the handle-derived APFS volume-identity evidence. The underlying implementation is PR #77 head `cfe0510ea6deff4f74476b622ceffd9d5d6da82b`, not the documentation branch. PR #77's Rust Core Tests run [45322641807](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641807) passed its Ubuntu, macOS, and Windows jobs, and Contract Validation run [45322641628](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45322641628) passed on that exact code SHA.

The implementation compares the opaque eight-byte Darwin `fsid_t` representation obtained from `fstatfs` on retained/opened descriptors. It enforces equality with the retained root identity for every opened intermediate directory and final file, while retaining the existing `st_dev` checks. The native macOS test verifies the nested APFS volume has distinct `f_fsid` and `st_dev`, and the System-root test verifies the hosted `/` to `/Users` System/Data crossing has equal `st_dev` but distinct `f_fsid` and is rejected before content acquisition. Production root admission is not changed by the test-only root construction.

**Scope remains narrow:** this is a handle-derived cross-volume boundary, not a general firmlink detector. It cannot distinguish a same-volume firmlink from an ordinary directory using volume identity alone. The observed `SF_NOUNLINK` value is not treated as `SF_FIRMLINK`; same-volume firmlink behavior, other APFS layouts, other macOS releases, and non-APFS filesystems remain unverified.

PR #78's earlier head `3f62f2570cb70ec2eb333016fba62d84f06b8cf8` had GitGuardian success only. At the reviewed PR #78 head `03b2c21bb729049eadf05d14f3883dac0010b05f`, GitGuardian Security Checks succeeded; no Rust Core Tests or Contract Validation run was associated with this documentation-only PR. Recheck GitHub for the latest docs head. PR #77's CI must not be represented as CI for PR #78. No runtime behavior is changed by this documentation follow-up.


## PR #78 documentation-head review refresh — 2026-12-11

- Current docs head reviewed: `f33e6bcf9a5f7bc17625afec2544b25c1e82ce73`. The adapter description correctly limits `f_fsid` checks to descriptor-derived cross-volume confinement and does not claim same-volume firmlink detection.
- PR #77 implementation evidence: source head `cfe0510ea6deff4f74476b622ceffd9d5d6da82b`; Rust Core Tests #45322641807 (Ubuntu/Windows/macOS) and Contract Validation #45322641628 passed; GitGuardian check #138204577101 passed. PR #78 is documentation-only and has no Rust Core Tests or Contract Validation run at its reviewed head.
- PR #78 head `f33e6bcf9a5f7bc17625afec2544b25c1e82ce73` has GitGuardian check #145644539925 successful. Declared base is stale at `cfe0510...`; live PR #77 base head is `dffc43b7f592c68ed3299a0ba91c7cf7ceaabccd`. Compare: 17 ahead / 2 behind, diverged; non-mergeable. Git-enabled resolved-tree reconciliation and independent macOS review remain outstanding.
- Review comment ID `6301646409`. No blocking documentation inconsistency found; keep PR #78 open/draft. No runtime behavior changed.