# macOS workspace snapshot adapter prototype

The adapter opens an absolute, resolved workspace root from `/` using descriptor-relative `openat` calls and retains the final root descriptor. Symlink components in the selected root are rejected.

Capture validates the request's relative components, then opens the **complete relative path in one `openat(root_fd, path, ...)` operation** using Darwin `O_RESOLVE_BENEATH | O_NOFOLLOW_ANY`. It does not open and retain intermediate directory descriptors. The flags require the kernel to reject path resolution that escapes the retained root and any symlink component. Construction performs a capability probe by attempting to open `..` beneath the root and requires Darwin `ENOTCAPABLE` (107); if the flags are unsupported or ignored, construction fails. There is no weaker component-walk fallback. The final object must be a regular file on the root device with one link; reads remain request/global bounded and before/after file metadata is compared.

The one-call beneath-root resolution addresses the previously identified same-device rename-out gap between separate intermediate and final `openat` calls. It is **not** an atomic filesystem snapshot guarantee. The final-file device check does not prove that no intermediate mount point was traversed, and same-device mount behavior remains a separate validation limitation. Metadata comparisons remain best-effort mutation detection. This is a read-only prototype; it does not implement writes, approvals, authorization, or process execution.



## Scoped security review follow-up — 2026-12-02

Reviewed PR #54 at exact code head `a208428764504626de5abd02cf5658aaea172b0d`.

**Disposition: not accepted for security-sensitive workspace confinement pending remediation.** The review identified a descendant-directory rename-out race. During `capture()`, the adapter opens each intermediate directory with descriptor-relative `openat(O_DIRECTORY | O_NOFOLLOW)`, checks only directory type and `st_dev`, then retains that descriptor for subsequent traversal. If a concurrent actor renames that opened directory outside the workspace before the final component is opened, the descriptor remains usable and the subsequent `openat` can read a file from the moved-out directory. `O_NOFOLLOW` prevents symlink traversal; it does not constrain directory rename/move. `st_dev` equality does not prove that the opened directory remains beneath the retained root.

**Required follow-up:** add a deterministic adversarial test that pauses after an intermediate directory is opened, renames that directory outside the workspace, resumes capture, and proves that no outside bytes are returned. The implementation must establish race-resistant ancestry/confinement. If the supported macOS APIs cannot provide this guarantee, keep the adapter unavailable for security-sensitive use and narrow its security claim rather than treating descriptor-relative `openat` as a beneath-root guarantee.

Existing tests cover symlinks, hard links, file type, size, missing paths and metadata changes, but not the rename-out race. The existing before/after metadata comparison remains best-effort mutation detection, not atomic snapshot semantics. The `st_dev` check is a device/mount boundary check only; it is not proof of firmlink exclusion or an authorization signal.

Exact-head Rust Core Tests [#45171448779](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45171448779) and Contract Validation [#45171448758](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45171448758) passed on the reviewed head. These runs do not exercise the rename-out race. PR #54 remains draft/open; no production acceptance or independent security approval is claimed. PR discussion comment [#7332369497](https://github.com/Veeresh-11/Loco-Agent/pull/54#issuecomment-7332369497) records the finding.



## Current-live-head security review — PR #54 — 2026-12-07

- Re-fetched PR #54 at branch head `ef155b669cd82a1b502a3790efd282034adfc483`; the macOS adapter source tree is at `a208428764504626de5abd02cf5658aaea172b0d`, followed by one documentation-only commit.
- The retained-root walk and descriptor-relative `openat(O_NOFOLLOW)` prevent symlink traversal but do not guarantee that an already-open intermediate directory remains beneath the workspace. If an attacker renames that directory outside the workspace on the same filesystem after it is opened, the descriptor remains valid and the later `openat(parent, leaf)` can read from the moved-out directory. Comparing `st_dev` to the root device is not an ancestry check; before/after file metadata checks do not detect the parent directory's move.
- Existing PR #56's symlink-swap test moves the directory to another name still inside the workspace before placing a symlink at the original path. It does not exercise moving the already-open directory outside the workspace. Its Barrier also does not prove a capture occurred during the symlink-installed phase.
- **Blocking disposition:** do not accept this adapter for security-sensitive workspace confinement. A deterministic test must pause after intermediate descriptor acquisition, move that opened directory outside the workspace on the same device, resume capture, and prove no outside sentinel bytes can be returned. Implement a genuinely race-resistant ancestry/confinement primitive or keep the adapter unavailable for security-sensitive use. Do not substitute a racy path-string prefix/F_GETPATH check as a proof.
- Exact-head Rust Core Tests [#46791862404](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46791862404) and Contract Validation [#46791862469](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46791862469) passed on the current branch head; these workflows do not exercise the rename-out race.
- Against live PR #53 head `d9a0692ef8733891a7ad584c6cabf9459a32d8cc`, PR #54 is 7 ahead / 29 behind, diverged at `4f5fa29...`. This is substantial parent drift; do not rebase/retarget or merge blindly. PR #54 remains open/draft. No formal independent review submissions or inline threads exist.
- Keep the macOS adapter unavailable for security-sensitive use until the blocking confinement issue is solved and independently reviewed. No write, approval or command capability is enabled.


## Current-head review refresh — 2026-12-07

- Re-reviewed PR #54 at current branch head `1c084e559f82338ed0809de27e63636a28e45888`, including the complete four-file change set and `macos_snapshot_adapter.rs`.
- **Blocking issue remains:** capture opens intermediate directories with descriptor-relative `openat(O_DIRECTORY | O_NOFOLLOW)`, checks directory type and `st_dev == root_device`, and retains the descriptor for the next open. An attacker can move the already-open directory outside the workspace on the same filesystem between that open and the final leaf open. The descriptor remains usable, so the subsequent relative open can access content outside the selected workspace.
- `O_NOFOLLOW` rejects symlinks but does not prohibit directory moves; `st_dev` proves only device equality, not continued ancestry. Before/after file metadata checks do not detect a parent-directory rename.
- PR #56's deterministic handshake test covers an outside symlink held at the original component path, not moving an already-open directory descriptor outside the workspace. It is not a regression test for this finding.
- Posted a current-head review comment on PR #54: [#7481252069](https://github.com/Veeresh-11/Loco-Agent/pull/54#issuecomment-7481252069).
- Required remediation: pause after intermediate descriptor acquisition, move that directory outside the workspace on the same filesystem, then resume and prove capture fails closed without returning outside sentinel bytes. Establish an actually race-resistant ancestry/confinement primitive, or keep this adapter unavailable for security-sensitive use. Do not rely on a racy path-prefix or `F_GETPATH` check.
- Existing exact-head Rust Core Tests #46791862404 and Contract Validation #46791862469 remain useful general validation but do not exercise this rename-out case. Current PR source head is unchanged; no new CI is claimed.
- PR #54 remains draft/open, with significant base divergence (7 ahead / 29 behind at the last comparison) and no independent security review. Keep it unaccepted and do not merge until remediation, exact-head CI, ancestry reconciliation and independent review are complete.


## Current-head review refresh — PR #54 — 2026-12-07

- Current PR head: `89ec2cc3d6aec7ec2115c990af8b29c3682529d5`; adapter source blob: `0b794d1e73ad0bea84af9a9e087e254a124e114d`.
- Re-reviewed `macos_snapshot_adapter.rs` and the full four-file PR diff. The code still opens intermediate directories with descriptor-relative `openat(O_DIRECTORY | O_NOFOLLOW)`, checks type and device equality, and uses the retained descriptor for the next component.
- **Blocking rename-out race remains:** a same-volume rename of an already-open intermediate directory outside the workspace does not invalidate its descriptor. The later relative open can still read an outside file. `O_NOFOLLOW` and `st_dev` do not prove continued ancestry; final-file metadata checks do not detect parent-directory movement. Existing tests do not exercise this race.
- Required: deterministic pause after descriptor acquisition, move the opened directory outside the workspace on the same filesystem, resume capture, and prove no outside sentinel bytes/snapshot are returned. Implement genuine race-resistant confinement or keep the adapter unavailable for security-sensitive capture. Do not rely on path-prefix or `F_GETPATH` reconstruction.
- Rust Core Tests [#47815098674](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47815098674): Ubuntu and macOS passed; Windows failed during `cargo test`. VHDX setup and detach/cleanup passed, but selected-root and cross-volume boundary steps were skipped after the failure.
- Contract Validation [#47815098694](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47815098694) passed. It does not test the rename-out race.
- Compared with live base branch head `b05884bff25675f553fcdf9aa3be6e85598ee69b`, PR #54 is 9 ahead / 31 behind, diverged at `4f5fa29eb301acaf6c982a80723d785c964ffd52`. A git-enabled unique-commit/resolved-tree audit remains required. No formal reviews or inline threads exist; independent macOS-native review remains absent.
- **Disposition:** scoped current-head review complete; security acceptance blocked. Keep PR #54 draft/open and the adapter unavailable for security-sensitive confinement. No source code was changed.


## Current-head review and validation reconciliation — PR #54 — 2026-12-07

- Current PR head: `db003e4e700daf03f1fddf68bed9ed767371f9b5`; macOS adapter source blob: `0b794d1e73ad0bea84af9a9e087e254a124e114d`; Windows root source blob: `c7e4d69d09286e49c5f1af8002141029cc9ba0be`.
- Re-reviewed the four-file change set. The macOS implementation opens intermediate components using descriptor-relative `openat(O_DIRECTORY | O_NOFOLLOW)`, checks directory type and `st_dev == root_device`, then retains the descriptor for the next component. This does not prevent an already-open directory from being renamed outside the workspace on the same filesystem. The descriptor remains usable, so the next relative open can still access an outside sentinel. `O_NOFOLLOW` blocks symlinks, `st_dev` establishes device equality, and before/after file metadata checks detect some file mutation; none proves that the retained intermediate descriptor remains beneath the workspace.
- Existing tests do not pause after intermediate descriptor acquisition and move that opened directory outside the workspace. **Required blocker:** add that deterministic same-device rename-out test and prove no outside bytes/snapshot are returned. Implement a genuine race-resistant ancestry/confinement primitive, or keep this adapter unavailable for security-sensitive workspace capture. Do not substitute path-prefix or `F_GETPATH` reconstruction as proof.
- Exact-head Rust Core Tests run [#47826624703](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47826624703) failed on Windows; Ubuntu and macOS jobs passed. Windows VHDX fixture setup and detach/cleanup passed, but selected-root and cross-volume tests were skipped because the test binary failed to compile. The Windows log reports two E0277 errors at lines 804 and 846: test assertions format `Result<WindowsDirectoryHandle, WindowsRootError>` with `{:?}`, but `WindowsDirectoryHandle` does not implement `Debug`.
- The current PR head's fetched `windows_root_handle.rs` at blob `c7e4d69...` does not match the reported source lines in the failing log (the current line locations contain unrelated assertions). Treat the failing run as evidence of a Windows compile failure in the run's checked-out source, but do not assume the same defect remains in the current branch source until the run's merge-ref/checkout SHA is reconciled. A new exact-current-head Windows run is required.
- Contract Validation [#47826624752](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47826624752) passed; it does not test the macOS rename-out race or substitute for Windows compilation.
- PR #54 compares against live base `security/windows-bounded-file-snapshot` as **10 ahead / 31 behind**, diverged at merge base `4f5fa29eb301acaf6c982a80723d785c964ffd52`. A Git-enabled unique-commit/resolved-tree audit remains required. No formal review submissions or inline review threads exist; independent macOS-native review is outstanding.
- **Disposition:** scoped current-head review complete; security acceptance blocked. Keep PR #54 draft/open and the macOS adapter unavailable for security-sensitive confinement. No source code changed in this review.


## Rename-out remediation implementation — 2026-12-07

- Replaced the per-component descendant walk in `MacOsWorkspaceSnapshotAdapter::capture` with one `openat` from the retained root descriptor using Darwin `O_RESOLVE_BENEATH` (`0x00001000`) and `O_NOFOLLOW_ANY` (`0x20000000`). This removes the intermediate-directory descriptor that remained usable after a same-volume rename outside the workspace.
- Added a constructor capability probe: `openat(root_fd, "..", ...)` must fail with Darwin `ENOTCAPABLE` (107). Any success or different error rejects adapter construction. No fallback to the previous multi-call walk is permitted.
- Added deterministic regression `rejects_same_device_rename_out_before_single_rooted_open`: it first verifies the required flags work on the test kernel, then moves the requested intermediate directory to a sibling outside the workspace on the same device immediately before the one-shot root-relative open; capture must fail with `AcquisitionFailed` and no snapshot bytes are returned.
- Source commits: `aa16a6f1e7d50abf6d6bda9a0b5dbd00b94016d5` (single-rooted open + regression) and `6054045f3cc5f416c7cac2a92eb8feba103afb7e` (mandatory kernel capability probe). Latest adapter source blob: `6b54dd59f487d89913edc3d83466f05899974f66`.
- Validation for the intermediate source commit triggered Rust Core Tests #47857492433 and Contract Validation #47857492545. Those runs do not validate the later capability-probe commit. New exact-head runs for `6054045...` are required; no green status is claimed here.
- The macOS rename-out issue is remediated at the source-design level, but not accepted yet. Require exact-head macOS tests to prove the Darwin flags and regression on the supported runner, exact-head Windows/Ubuntu matrix, exact-head Contract Validation, independent macOS-native review, and resolved-tree ancestry audit. The descendant mount-boundary limitation remains open. PR #54 stays draft/open and the adapter remains unavailable for production/security-sensitive use until these gates pass.



## Exact-head compile follow-up — 2026-12-07

- Fixed the new macOS regression test's missing std::os::unix::fs::MetadataExt import at source commit d7980c650e3f0e28863f734d8154b923e29fb7da (source blob 521353798606485359ed7eff53b8da0a2963b40f). The implementation and security assertions are unchanged.
- The first exact-head run #47858026734 found that missing trait import on macOS. It also exposed two Windows E0277 diagnostics in the merge-ref's base-branch Windows tests. Those Windows assertion messages were corrected separately on PR #53 at commit e78c1adda11b941a18b53d6fdb89bde6e3994751; that run's merge ref predated the base fix.
- New Rust Core Tests #47858593679 and Contract Validation #47858593710 were triggered for source head d7980c...; both were still running when this note was written. Their merge ref must be checked against the updated PR #53 base before interpreting Windows results.
- Keep PR #54 draft/open and the adapter unaccepted until exact-head macOS regression execution, refreshed merged-tree Windows/Ubuntu CI, independent macOS-native review, mount-boundary validation and resolved-tree ancestry review are complete.



## Exact-current-code-head validation — PR #54 — 2026-12-07

The latest source head is `7a873148d99dbd42c39876487f5b81a3306d7aa2` (adapter source blob `a40d34aa80e71d0560776d7f0ae58f2810a2acd5`). It includes both the same-device rename-out regression and the intermediate-symlink rejection regression.

- Rust Core Tests run [#47859106129](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47859106129) passed on the exact source head across Ubuntu, macOS and Windows.
- The macOS job log explicitly reports `rejects_same_device_rename_out_before_single_rooted_open ... ok` and `rejects_symlinked_intermediate_component ... ok`; its suite result is 95 passed, 0 failed.
- The Windows job passed 102 tests with 2 ignored and exercised the merged base branch's corrected assertion source. Ubuntu also passed.
- Contract Validation [#47859106223](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47859106223) passed on the same source head.
- The Windows E0277 issue from the prior merged tree was fixed on PR #53 at source commit `e78c1adda11b941a18b53d6fdb89bde6e3994751`; this run's merged tree contains corrected source blob `5bddfddb65b5c981582c1677e4e1d56e8f1eba99`.

The same-device rename-out inter-call gap is now covered by a deterministic regression and passes on the hosted macOS runner. This does not constitute independent macOS-native review, does not pin a minimum supported macOS release, and does not establish a no-descendant-mount guarantee. The capability probe fails closed when the Darwin flags are unavailable; the adapter remains a prototype and is not accepted for security-sensitive production use until those remaining gates and resolved-tree ancestry audit pass. PR #54 stays draft/open.



## Exact-current-head security review — PR #54 root-acquisition race — 2026-12-09

### Reviewed code and validation
- PR #54 latest docs head `7120c491be33375aad2525f0e1bf97e0d3dea11b`; code head `7a873148d99dbd42c39876487f5b81a3306d7aa2`; adapter source blob `a40d34aa80e71d0560776d7f0ae58f2810a2acd5`.
- Confirmed capture resolves the complete requested relative path in one `openat` from the retained root with `O_RESOLVE_BENEATH | O_NOFOLLOW_ANY`, rather than retaining intermediate descriptors during capture. The same-device rename-out and intermediate-symlink regressions passed in Rust Core Tests [#47859106129](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47859106129); Contract Validation [#47859106223](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47859106223) passed.

### Blocking finding: root acquisition still uses a multi-open walk
`MacOsWorkspaceSnapshotAdapter::new` opens `/`, then iterates the absolute `root_path` components using `open_dir(&current, name)`. `open_dir` uses `openat(parent, name, O_DIRECTORY | O_NOFOLLOW | ...)`, but does not apply `O_RESOLVE_BENEATH`; each intermediate descriptor is retained and used for the next component. A concurrent rename can move an already-open ancestor outside its parent after acquisition and before the next component is opened. The walk then continues from the moved descriptor and can produce a final root handle outside the intended lexical root. The later `..` capability probe and capture-time beneath-root open do not repair a root handle that was acquired from the wrong directory tree.

**Required remediation:** add a deterministic constructor test that synchronizes after an ancestor descriptor is opened, moves that ancestor outside the intended parent on the same device, resumes root acquisition, and proves construction fails closed or resolves only beneath the original trusted root. Replace the multi-open walk with one kernel-enforced beneath-root resolution from `/` (using a carefully validated relative path) or another primitive with equivalent race-resistant ancestry semantics. Preserve symlink rejection and no-fallback behavior. Do not substitute canonical-path prefix checks or post-open pathname reconstruction.

### Separate boundary and review gates
- `capture()` checks the final file's `st_dev` against `root_device`; this does not prove that no intermediate mount point was traversed. Descendant mount/firmlink behavior needs its own adversarial evidence or an explicit unsupported scope.
- Verify the raw Darwin flag values and minimum supported SDK/runtime contract. Apple XNU's current `vfs_vnops.c` documents `O_RESOLVE_BENEATH` as returning `ENOTCAPABLE` when resolution escapes the starting directory; XNU `fcntl.h` documents `O_NOFOLLOW_ANY` as rejecting symlink components. These source references support the intended semantics but do not establish the project's minimum OS support matrix.
- Independent macOS-native review and Git-enabled unique-commit/resolved-tree ancestry review are absent. PR #54 remains draft/open and not accepted for security-sensitive confinement.

**Disposition:** the capture-time rename-out remediation is supported by passing source-head CI, but root acquisition has a new blocking race. Keep the adapter unavailable for security-sensitive workspace capture until constructor-time confinement, mount/firmlink scope, exact-head validation and independent review are complete.


## Constructor-time root acquisition remediation — 2026-12-09

- Replaced the absolute workspace-root component-by-component `open_dir` walk with one `openat` from the filesystem root descriptor. The complete relative path is submitted in one operation with `MACOS_CONFINED_OPEN_FLAGS` (`O_RESOLVE_BENEATH | O_NOFOLLOW_ANY`) and `O_DIRECTORY`; no intermediate directory descriptor is retained.
- Preserved strict absolute-path/component validation, retained-root metadata/device capture, the `..`/`ENOTCAPABLE` capability probe, and fail-closed behavior when the flags are unsupported.
- Added `rejects_root_acquisition_if_selected_root_is_renamed_before_confined_open`, which moves the selected root to a same-device sibling immediately before the single root-relative open and requires constructor failure. The fixture passes a canonical absolute path so the test exercises the actual selected directory rather than a `/var` alias.
- Implementation commit `5d7d7f3f851df7b298c571e1f374cd4224dc334a`; fixture canonicalization commit `4c11035a3467656fd9c1d7b21a97dcde56e93201` (current source blob `7729e76bfd1d7e05a8aa0c4299cff4dd93f5a138`).
- **Validation pending:** exact-head Rust Core Tests and Contract Validation have not yet appeared for the latest source commit. The previous green run #47859106129 validates the earlier source head only; it does not validate this constructor change. The adapter remains unavailable for security-sensitive use until exact-head macOS execution confirms the flags, rename-out test and existing capture tests; Windows/Ubuntu regressions and Contract Validation also pass.
- The descendant mount/firmlink boundary, minimum supported macOS SDK/runtime, independent macOS-native review and Git-enabled resolved-tree ancestry remain separate acceptance gates.


## Exact-head validation result — constructor-time root confinement — 2026-12-09

Latest source head `50ebc3b15d3492f59843fcb567107e52fae6127a` (source blob `305a89b74916627dcb98a9584a9b14f5a457cb44`) passed both exact-head workflows:

- Rust Core Tests [#48248730613](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48248730613): Ubuntu, macOS and Windows jobs all succeeded. The macOS core-test step passed with the one-call root acquisition and constructor-time rename regression. Windows VHDX setup, core tests, selected-mounted-root rejection, real secondary-volume crossing rejection and detach/cleanup all succeeded.
- Contract Validation [#48248730506](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48248730506): schema/example validation, TypeScript digest vectors and Rust core tests succeeded.

This validates the tested hosted runner matrix and the new constructor path. It does not close the separate descendant mount/firmlink boundary, establish the minimum supported macOS release, replace independent macOS-native review, or resolve the Git-enabled ancestry/resolved-tree audit. PR #54 remains draft/open and is not accepted for security-sensitive production use until those gates are resolved.


## Current-head review refresh — PR #54 — 2026-12-10

### Exact scope reviewed

- PR #54 branch head at review start: `8b9b6a6ca77d4739c01528bd701ea16a0ee8011d`.
- Adapter source blob: `305a89b74916627dcb98a9584a9b14f5a457cb44`; crate module blob: `920f9d5e795d88f49f088dcc6a768602f89f7da1`; review document blob before this entry: `e0cf70a77243ab181c7bea0b92a4d454b976a245`.
- Re-read all four changed files: `core/loco-core/src/lib.rs`, `core/loco-core/src/macos_snapshot_adapter.rs`, `core/loco-core/src/windows_root_handle.rs`, and `docs/security/MACOS_SNAPSHOT_ADAPTER.md`.

### Current source review

- Root acquisition now validates an absolute path and submits its normalized relative components in one `openat` from the filesystem-root descriptor using `O_RESOLVE_BENEATH | O_NOFOLLOW_ANY | O_DIRECTORY`; no intermediate root-acquisition descriptor walk remains.
- A fail-closed capability probe requires opening `..` from the retained workspace root to fail with `ENOTCAPABLE` (107).
- Capture resolves the complete requested relative path in one root-relative constrained `openat`; no intermediate descendant descriptor is retained.
- Final-file checks include regular-file type, same-device check, single-link requirement, request/global bounded `take(limit + 1)` read, exact byte length, before/after metadata equality and shared snapshot contract/digest validation.
- Tests include constructor-time same-device root rename-out, capture-time same-device descendant rename-out, symlink root/descendant rejection, hard links, directories, oversized files, invalid roots and metadata mutation.
- The one-line Windows module registration change is target-gated to macOS and does not alter Windows source behavior.

### Exact-head validation evidence

The PR #54 current head `8b9b6a6ca77d4739c01528bd701ea16a0ee8011d` has two successful `pull_request` Actions runs:

- Rust Core Tests [#48248965423](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48248965423): Ubuntu, macOS and Windows jobs passed. Windows fixture setup, both selected-mounted-root and secondary-volume crossing tests, and detach/cleanup steps all completed successfully.
- Contract Validation [#48248965327](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48248965327): schema/examples, TypeScript digest vectors and Rust core tests all passed.
- The run metadata confirms both workflows checked out PR head `8b9b6a6...`; this is exact-head evidence, not merely an older source-head result.

### Remaining security and integration gates

1. **Descendant mount/firmlink boundary remains unproven.** The final-file `st_dev == root_device` check detects a final target on another device, but it does not by itself prove that no intermediate mount/firmlink traversal occurred. Add an adversarial APFS mount/firmlink test or explicitly narrow and document the supported filesystem/root scope before acceptance.
2. Confirm the raw Darwin `O_RESOLVE_BENEATH` / `O_NOFOLLOW_ANY` flag values and semantics against the project's minimum supported macOS SDK/runtime matrix. Current hosted macOS CI proves behavior only on that runner.
3. Independent macOS-native security review is still absent (formal reviews: 0; inline review threads: 0). Owner-authored review notes are not independent approval.
4. Parent comparison from live PR #53 branch to PR #54 is 24 ahead / 57 behind, diverged at `4f5fa29eb301acaf6c982a80723d785c964ffd52`. Main comparison is 158 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. REST compare counts do not establish ordered-parent or resolved-tree correctness; a Git-enabled audit remains mandatory.

### Disposition

No new direct source defect was confirmed in this scoped current-head review. Historical capture-time and constructor-time rename-out findings are addressed by the single-rooted constrained-open design and deterministic regressions, with exact-head CI green. **Do not treat this as full security acceptance:** keep PR #54 draft/open and the adapter unavailable for security-sensitive production use until descendant mount/firmlink scope, minimum OS support, independent macOS-native review and resolved-tree ancestry are closed.


## Live base reconciliation audit — PR #54 — 2026-12-10

- PR #54 head at audit: `69b93b6d799cc3b7b25a45b47322dfb8eca96c08`; live base branch `security/windows-bounded-file-snapshot` head: `e9fbbf167839d7aea823a5c012b81967e3886624`. PR metadata still reports recorded `base_sha=dd286e0f7efc71ae2f4478ba6a1fd34ce115967c` and its merge preview `c9bdc0e8cb3685c12c1e58c6c3df72922bf9c1d1`.
- GitHub compare from the common ancestor `4f5fa29eb301acaf6c982a80723d785c964ffd52` shows 25 unique PR #54 commits and 60 unique live-base commits (diverged). The 25 PR commits are a linear first-parent sequence; the live base has its own 60-commit sequence. This establishes the unique commit sets/counts but does not replace a local Git rebase/conflict/resolved-tree review.
- The current base contains workflow blob `df2785a8418d7cd76a2091d9d842309339701f4c`, including the exact detached-mount classifier correction. The stored PR merge-preview commit has parents `7d8cd90f045dc744c7b5692a3aa48d524df56ced` and `69b93b6d799cc3b7b25a45b47322dfb8eca96c08`; its workflow blob is `c2be67e7d5bfca73076071cfda4b4b96bbc875af`, which does **not** contain the new exact detached-response classifier. Therefore that merge preview is stale and cannot be used as evidence that the updated teardown fix is included.
- The PR head tree and live base tree also differ in `core/loco-core/src/lib.rs` (`920f9d5e795d88f49f088dcc6a768602f89f7da1` vs `260ab1fb16179fd41162a531a2c3eed196adc197`) and `core/loco-core/src/windows_root_handle.rs` (`c7e4d69d09286e49c5f1af8002141029cc9ba0be` vs `8f2036c0ced772d4748ea3ab7869d301dd8364d5`). The stored merge preview selects the base-side Windows adapter blob and the PR-side module registration; these choices still require a Git-enabled resolved-tree review against the current base.
- Exact-head workflow lookup for PR #54 head `69b93b6d799cc3b7b25a45b47322dfb8eca96c08` still returns only historical run #48561026733 (Contract Validation success) and #48561026625 (Rust Core Tests failure). No exact-head run is present for the updated base/merge tree, and no successful Windows teardown or completed macOS job is claimed.
- The available GitHub integration can inspect commit ancestry, compare metadata and trees, but does not expose a safe local Git merge/rebase/conflict-resolution operation. No branch ref was changed. Do not merge, rebase, force-push, retarget or close PR #54 on this evidence. Keep it draft/open; reconcile the current base with a Git-enabled worktree, then run exact-head Rust Core Tests and Contract Validation on the resolved PR merge tree.

**Disposition:** base/merge-preview reconciliation is **blocked**, not complete. The stale merge preview omits the Windows teardown classifier correction; PR #54 requires a fresh resolved merge tree and exact-head CI before the prior teardown failure can be reconsidered. Descendant mount/firmlink scope, minimum supported macOS SDK/runtime, and independent macOS-native review remain separate acceptance gates.


## Current-head review and parent-drift refresh — PR #54 — 2026-12-10

- Re-fetched PR #54 at current head `1f7c40b99ae9769b8575150e198674b138387bc6`; reviewed all four changed paths. The current macOS adapter source blob is `305a89b74916627dcb98a9584a9b14f5a457cb44` (326 lines).
- The prior intermediate-directory rename-out weakness is addressed in the current source by resolving the complete selected root in one `openat` from `/` with Darwin `O_RESOLVE_BENEATH | O_NOFOLLOW_ANY`, and resolving the complete requested file path in one root-relative constrained `openat`; no intermediate directory descriptor is retained. The capability probe requires `..` to fail with `ENOTCAPABLE` (107). Deterministic tests cover constructor-time root rename-out, capture-time same-device descendant rename-out, symlink traversal, hard links, directories and over-limit files.
- Capture enforces regular-file type, final-file device equality, one link, request/global bounded `take(limit + 1)` read, exact length, before/after metadata equality and shared snapshot digest construction. No new direct source defect was confirmed in this scoped current-head review.
- Remaining platform boundary: final-file `st_dev == root_device` does not prove that no intermediate mount/firmlink traversal occurred, particularly where same-device mount semantics apply. This requires adversarial APFS mount/firmlink evidence or an explicitly narrowed support policy. Raw Darwin `O_RESOLVE_BENEATH` / `O_NOFOLLOW_ANY` values and behavior also require validation against the minimum supported SDK/runtime matrix. Before/after metadata comparison is not an atomic snapshot guarantee.
- Exact-head Rust Core Tests run [#48573718813](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48573718813) is associated with PR head `1f7c40b99ae9769b8575150e198674b138387bc6`: Ubuntu, Windows and macOS jobs all passed. Windows VHDX setup, selected-mounted-root rejection, real secondary-volume crossing rejection and detach/cleanup steps passed. Exact-head Contract Validation [#48573718888](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48573718888) passed. These are PR-head workflow results; they do not establish that the current, diverged parent/merge tree is validated.
- The live parent branch `security/windows-bounded-file-snapshot` has advanced to `5da9c9191cf139cf1125faba151e0ef66f199a1d`, while PR #54 metadata still records `base_sha=dd286e0f7efc71ae2f4478ba6a1fd34ce115967c`. Compare from the current live parent branch to PR #54 is **26 ahead / 61 behind**, diverged at `4f5fa29eb301acaf6c982a80723d785c964ffd52`. PR #54 remains open/draft and reports non-mergeable. A Git-enabled ordered-parent, unique-commit and complete resolved-tree audit is mandatory before changing the base or accepting the existing run as validation of a newly resolved merge tree.
- Formal review submissions: **0**; inline review threads: **0**; independent macOS-native review absent. No safe Git worktree/merge-rebase capability is available in this execution environment; no rebase, merge, retarget, force-update or branch deletion was attempted.

**Disposition:** the source-level rename-out remediation is present and the recorded PR-head Rust/Contract workflows passed. Parent reconciliation remains blocked; descendant mount/firmlink scope, minimum SDK/runtime support and independent macOS-native review remain acceptance gates. Keep PR #54 draft/open and the macOS adapter unavailable for security-sensitive production use.

## Current-head review refresh — PR #54 — 2026-12-11

### Exact source and branch state
- PR #54 current head: `0332d509533451dcb674ed4910973e6d51fc5735`; declared base branch `security/windows-bounded-file-snapshot`, stored base SHA `dd286e0f7efc71ae2f4478ba6a1fd34ce115967c`.
- Reviewed all four current changed paths: `core/loco-core/src/lib.rs`, `core/loco-core/src/macos_snapshot_adapter.rs`, `core/loco-core/src/windows_root_handle.rs`, and this security note.
- macOS source blob `305a89b74916627dcb98a9584a9b14f5a457cb44` is unchanged from the previously reviewed source. This latest PR head is a documentation-only successor relative to the previously reviewed code head.
- Reconfirmed complete-root acquisition from `/` using one constrained `openat`, whole-relative-path capture from the retained root using one constrained `openat`, no retained intermediate directory descriptor, symlink rejection, fail-closed `ENOTCAPABLE` capability probe, regular-file/same-device/single-link checks, bounded `limit+1` read, exact byte-length validation, before/after metadata comparison and shared digest contract construction.
- Deterministic tests cover selected-root rename-out before acquisition and same-device descendant rename-out before the single root-relative open, plus symlink, hard-link, directory, oversized-file, invalid-root and mutation cases. No new direct source defect was confirmed in this scoped review.

### Exact-head CI — mixed result; not green
- Exact-head Rust Core Tests run [#48578728534](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48578728534): Ubuntu passed; Windows passed, including real NTFS VHDX setup, selected-mounted-root rejection, real secondary-volume crossing rejection, and detach/cleanup. The macOS job was **cancelled**, not passed.
- Exact-head Contract Validation run [#48578728458](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48578728458): passed.
- Therefore the Rust matrix is **incomplete**; do not label the full cross-platform workflow green. The Windows steps did execute and succeeded in this run.

### Current ancestry and approval gates
- Live parent branch head: `5da9c9191cf139cf1125faba151e0ef66f199a1d`; PR metadata still stores base SHA `dd286e0f7efc71ae2f4478ba6a1fd34ce115967c`.
- Compare against live parent: 27 ahead / 61 behind, diverged at `4f5fa29eb301acaf6c982a80723d785c964ffd52`. Compare against `main`: 161 ahead / 146 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`.
- These compare results identify drift, not a safe resolved tree. The GitHub connector in this execution can inspect commits, diffs and compare metadata but does not provide a local Git worktree/merge/rebase/conflict-resolution operation. No base change or history mutation was attempted.
- Formal review submissions: 0; inline review threads: 0; independent macOS-native review absent.
- Remaining security gates: validate raw Darwin `O_RESOLVE_BENEATH` / `O_NOFOLLOW_ANY` flag values and behavior on the minimum supported SDK/runtime; prove or explicitly narrow descendant mount/firmlink scope (final-file `st_dev` alone is not an ancestry or no-mount-crossing proof); retain the non-atomic snapshot caveat; obtain independent macOS-native review; reconcile ordered parents, unique commits and resolved tree in a Git-enabled worktree.

### Disposition
Scoped source review refreshed; no new direct defect confirmed. Exact-head Contract Validation passed, Rust Core Tests partially passed with macOS cancelled. PR #54 remains draft/open and the adapter remains unavailable for security-sensitive production capture. Do not merge, rebase, retarget or close pending the listed gates.


## Current-head review refresh — PR #54 macOS snapshot adapter — 2026-12-15

### Exact source and CI
- Re-fetched PR #54 at head `51674c5d030c490049be131a67ba385f3d63b855`. Compared with prior head `0332d509533451dcb674ed4910973e6d51fc5735`, the only new commit changes this document (+24 lines); macOS source blob remains `305a89b74916627dcb98a9584a9b14f5a457cb44`.
- Re-reviewed the current 326-line adapter: whole selected-root path is resolved in one `openat` from `/` with Darwin `O_RESOLVE_BENEATH | O_NOFOLLOW_ANY | O_DIRECTORY`; root `..` capability probe fails closed on `ENOTCAPABLE`; whole requested relative file path is opened in one constrained root-relative `openat`; no intermediate directory descriptor is retained.
- Capture rejects non-regular files, final-file device mismatch and hard links; reads at most request/global limit + 1; enforces exact byte length and before/after device/inode/size/link/mtime/ctime equality; then builds the shared digest/contract. The test hook is private and production calls use a no-op.
- Exact current-head Rust Core Tests **48722304171: SUCCESS**, all Ubuntu/macOS/Windows jobs; Contract Validation **48722303067: SUCCESS**. These are exact PR-head runs for `51674c5...`.

### Residual review findings / limits
- The rename-out tests invoke the hook immediately before the single constrained `openat`; they prove fail-closed behavior when the selected path/component has already moved and that the implementation retains no intermediate descriptor. They do not independently exercise a replacement directory being installed at the original path or every concurrent kernel path-resolution interleaving.
- Final-file `st_dev == root_device` is not a proof that no intermediate mount/firmlink was traversed, particularly for same-device mount semantics. Add adversarial APFS mount/firmlink evidence or explicitly narrow the supported root/filesystem policy. Metadata equality remains best-effort, not atomic snapshot proof.
- Raw Darwin `O_RESOLVE_BENEATH` / `O_NOFOLLOW_ANY` values and semantics require an explicit minimum macOS SDK/runtime support matrix. Current CI proves the hosted macOS runner only.
- The adapter still emits legacy free-form `dev:ino:captured_len` identity and uses generic `CapturedWorkspaceSnapshot`; typed snapshot identity v2/provenance and approval binding (#204) are not integrated. Host path selection/resolution and extension activation are separate gates.
- Current live parent PR #53 head is `867ace9da8466cf4f95440970b0d0fe0efd5679c`; compare #54 is **28 ahead / 63 behind**, diverged at `4f5fa29eb301acaf6c982a80723d785c964ffd52`. GitHub currently reports PR #54 mergeable=true, but this diverged compare and stale base metadata require Git-enabled ordered-parent/resolved-tree review.
- The PR #54 Windows source blob is `c7e4d69d09286e49c5f1af8002141029cc9ba0be`, different from current PR #53 Windows source blob `8f2036c0ced772d4748ea3ab7869d301dd8364d5`. PR #54 therefore does not carry the current #53 Windows implementation; preserve and reconcile those source changes before any integration.
- Formal review submissions and inline review threads: **0**. Independent macOS-native review absent.

**Disposition:** Current source and exact-head CI reviewed; no new direct defect confirmed. Keep PR #54 draft/open and macOS capture unavailable for security-sensitive use pending mount/firmlink policy, minimum OS support, typed identity integration, independent macOS-native review and resolved-tree ancestry.
