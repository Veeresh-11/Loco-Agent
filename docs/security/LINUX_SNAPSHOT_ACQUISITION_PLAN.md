# Linux Workspace Snapshot Acquisition Prototype Plan

Status: implementation plan only. This document does not claim secure acquisition exists.

## Scope
First concrete adapter will be Linux-only and fail closed on unsupported kernels/syscalls. Other platforms return explicit unsupported until separately reviewed implementations exist.

## Proposed mechanism
Use a workspace directory descriptor as trust anchor. Acquire files relative to that descriptor with Linux openat2 and strict resolution:
- RESOLVE_BENEATH: prohibit resolution escaping the supplied directory descriptor.
- RESOLVE_NO_SYMLINKS: reject symlink components.
- RESOLVE_NO_MAGICLINKS: reject proc-style magic links.
- Consider RESOLVE_NO_XDEV as an explicit policy choice; it rejects mount crossings (including bind mounts) and may break legitimate workspace layouts.

Open read-only and close-on-exec. Never fall back to path-based std::fs::File::open if openat2 is unavailable. Treat ENOSYS, unsupported flags, EAGAIN, and resolution failures as explicit errors; retries must be bounded.

## Post-open validation
1. Query metadata from the opened descriptor, not a separate path.
2. Require a regular file; reject directories, devices, sockets, FIFOs.
3. Enforce the 10 MiB hard ceiling and request limit.
4. Read at most limit + 1 to detect oversize/growth; fail if exceeded.
5. Derive identity from descriptor metadata (device/inode plus relevant fields); document that it is a snapshot identifier, not cryptographic identity.
6. Hash captured bytes and construct metadata using existing builder.
7. Validate metadata and bytes before returning.

## Threat-oriented test matrix
- Normal/empty file, exact cap, cap + 1.
- Absolute path, parent traversal, repeated separators, reserved names.
- Symlink at leaf/intermediate component; magic-link attempt.
- Directory, FIFO, socket, device where safely testable.
- Rename/unlink after open; replacement before open.
- Concurrent path swap stress test.
- Hard-link policy documented and tested.
- Kernel lacking openat2 or syscall blocked: fail closed.
- Mount-crossing behavior if NO_XDEV selected.
- Identity from opened descriptor; digest from captured bytes.

## Implementation gate
Pin the exact rustix version and API, review signatures, and compile/test on Linux before claiming implementation. API research indicates rustix exposes openat2, OpenHow, ResolveFlags, fstat, and descriptor-oriented I/O. Confirm against the chosen version.

## References
- rustix filesystem API: https://docs.rs/rustix/latest/rustix/fs/index.html
- ResolveFlags: https://docs.rs/rustix/latest/rustix/fs/struct.ResolveFlags.html
- Linux openat2 manual: https://man7.org/linux/man-pages/man2/openat2.2.html

## Caveats
- Lexical validation is defense-in-depth, not the boundary.
- No acquisition implementation is included here.
- Open-handle metadata does not make file contents immutable; digest describes captured bytes, and consistency guarantees need testing.
- Hard links are not path escapes but may expose content linked from elsewhere; define provenance policy if required.
- NO_XDEV is not mandatory until compatibility tradeoffs are assessed.


## Review follow-up — 2026-12-02 (PR #55)

PR #55 (`security/linux-intermediate-directory-race-tests`) adds an adversarial intermediate-directory rename/symlink stress test in `core/loco-core/src/linux_snapshot_adapter.rs`. Reviewed exact PR head `16c95dea3a40cf2463c8cac35f30ca99c69b5920`; the production adapter implementation is unchanged by this test-only PR. The adapter resolves the requested path in one `openat2` call relative to the retained root descriptor with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS`, and opens the final object read-only/nonblocking.

**Review finding — test does not prove the race window was exercised.** The test uses a two-party barrier to release the writer and reader, then runs 200 pathname swaps and 400 captures. It does not synchronize capture attempts with the writer's rename/symlink-installed phase, record that any capture overlapped that phase, or assert that an acquisition failure occurred. The writer can finish before the reader is scheduled and the test can still pass. Thus the test is useful stress coverage but is not deterministic evidence that the race window was exercised. Keep the claim bounded; do not treat the passing test as proof of race resistance.

**Required follow-up:** add deterministic coordination that holds the outside symlink in place while capture is attempted and asserts fail-closed behavior; additionally make the stress phase prove reader/writer overlap (for example with explicit phase signaling and an observed-overlap assertion). Preserve the outside sentinel assertion and validate successful captures/digests. A deterministic test must not depend only on scheduler luck.

**Validation evidence:** exact-head Rust Core Tests run #45173309705 passed on Ubuntu, macOS, and Windows; Contract Validation run #45173309746 passed. The Linux-only test executes on the Linux runner; the other platform jobs provide target compile/test coverage. No independent review submissions or inline review threads were present when inspected. CI success does not resolve the test determinism finding. PR #55 remains draft/open and is not accepted for merge.



## Deterministic overlap review — PR #55 — 2026-12-07

The earlier two-party Barrier stress test did not prove that a capture attempt occurred while the outside symlink was installed. A fast writer or delayed reader could let all 200 swaps finish before the first capture, so the test could pass without exercising the intended pathname state.

Source/test commit `91c473257506bba847bbeffb1a27c2460bfae4f5` replaces that scheduler-dependent sequence with an explicit two-channel handshake for each of 200 swaps:
- The writer renames the real intermediate directory, installs the outside symlink, and signals the iteration.
- The writer keeps the symlink installed while waiting for the reader acknowledgement.
- The reader captures only after receiving the installed-phase signal and requires `AcquisitionFailed`; any successful capture while the symlink is present fails the test.
- The writer removes the symlink and restores the original directory only after the reader acknowledges.
- After all iterations, the test verifies the original in-workspace bytes and snapshot digest are still readable.

This gives 200 observed capture attempts while the outside symlink is definitely installed, rather than relying on scheduling. It is still a bounded adversarial test of the existing `openat2(BENEATH | NO_SYMLINKS | NO_MAGICLINKS)` path-resolution boundary, not proof of atomic content snapshots or universal race resistance. Production adapter code is unchanged.

Exact-head Rust Core Tests and Contract Validation for `91c4732...` are pending. Keep PR #55 draft until both workflows pass and the adversarial test is independently reviewed. No production write/approval/command capability is added.



## PR #55 deterministic overlap test — exact-head CI completion — 2026-12-07

- Tested source head: `a0708810ab32463aeb0b134b18fc463f0cd3d728`. The test holds the outside symlink installed until each of 200 reader capture attempts acknowledges; every attempt must fail with `AcquisitionFailed`, then the original directory is restored. The final in-workspace capture/digest and untouched outside sentinel are verified.
- Exact-head Rust Core Tests [#47785180533](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47785180533) passed all Ubuntu, macOS and Windows jobs.
- Exact-head Contract Validation [#47785180601](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47785180601) passed.
- No production adapter code changed. This test demonstrates the coordinated intermediate-symlink rejection case; it does not establish atomic file contents or universal race resistance.
- PR #55 remains open/draft and stacked on PR #54. No independent security review submissions or inline threads exist.


## Current-head review — PR #55 Linux intermediate symlink-swap test — 2026-12-07

- PR #55 current head `d7718ac5d874e0935c28774874835db4d32f25af`; Linux adapter source blob `fafb85c6dd02cf658bbe2279ee9afb5194659ef9`.
- Reviewed the deterministic two-channel handshake. For each of 200 iterations, the writer renames the real intermediate directory, installs an outside symlink and signals the reader; it keeps the symlink installed until the reader attempts capture and acknowledges. Every attempt must return `AcquisitionFailed`. The test checks the outside sentinel and restored in-workspace capture/digest afterward.
- Exact-head Rust Core Tests [#47785660880](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47785660880) passed Ubuntu/macOS/Windows; Contract Validation [#47785661306](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47785661306) passed.
- Production Linux adapter code is unchanged. No formal reviews or inline threads exist. The test validates rejection of an intermediate symlink while installed; it does not prove atomic content snapshots or resolve the separate macOS retained-descriptor rename-out issue.
- PR #55 is open/draft. Compare to PR #54 head shows 6 ahead / 3 behind and divergence at `a208428764504626de5abd02cf5658aaea172b0d`; perform a git-enabled resolved-tree audit before integration.


## Current-head review refresh — PR #55 — 2026-12-10

- Re-fetched PR #55 at head `48ae3085481e5b8e82302a00cf5d954346cc7d4a`. The only source change is the deterministic test in `core/loco-core/src/linux_snapshot_adapter.rs`; source blob `fafb85c6dd02cf658bbe2279ee9afb5194659ef9`. The production Linux adapter implementation is unchanged.
- Re-reviewed the full test: the writer renames the real `nested` directory, installs an outside symlink, signals the reader and holds that symlink until the reader attempts capture and acknowledges. Each of 200 attempts must return `AcquisitionFailed`; any successful capture panics. The writer then removes the symlink and restores the original directory. Final assertions verify all 200 fail-closed attempts, the outside sentinel remains unchanged, and the restored in-workspace file and snapshot digest are valid.
- This corrects the prior scheduler-dependent Barrier test: capture attempts now occur while the symlink is definitely installed. It validates the Linux `openat2(BENEATH | NO_SYMLINKS | NO_MAGICLINKS)` intermediate-symlink rejection path; it does not establish atomic file contents or universal filesystem race resistance.
- Exact-head Rust Core Tests [#47826979801](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47826979801) and Contract Validation [#47826980012](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47826980012) both completed successfully on exact PR head `48ae3085481e5b8e82302a00cf5d954346cc7d4a` (the run metadata names PR #55 and the exact head SHA).
- Formal review submissions: 0; inline review threads: 0. Existing PR conversation findings are owner-authored; independent Linux security approval is not present.
- Current declared base is PR #54 branch `security/macos-handle-snapshot-adapter`, live head `69b93b6d799cc3b7b25a45b47322dfb8eca96c08`. Compare reports 7 ahead / 19 behind, diverged at `a208428764504626de5abd02cf5658aaea172b0d`. This reflects parent branch advancement after PR #55's stored base; do not rebase/retarget/merge from REST counts alone. Git-enabled ordered-parent and resolved-tree audit remains required.
- Disposition: scoped test review complete, exact-head CI green, no new direct defect confirmed. Keep PR #55 draft/open until independent adversarial review and stack ancestry reconciliation complete. No production code, PR state or branch history changed.
