# Rust Authority Snapshot Integration — Design and Gate

**Status:** Design checkpoint; implementation is not authorized by this document  
**Base:** PR #128 native-platform + snapshot-approval integration  
**Scope:** Read-only, proposal-evaluation sidecar boundary  
**Security posture:** Fail closed; no workspace writes or command execution

## 1. Current implementation facts

The current `loco-authority` stdio process accepts a `hello`, `evaluate`, and `shutdown` message. The evaluate request contains an `ActionProposal`; the handler calls the pure `evaluate()` policy function and returns a decision. It does not open a workspace root, invoke a snapshot adapter, or call `ApprovalStore`.

The native snapshot adapters are separate Rust APIs. They acquire a retained root handle and expose `capture()` through `WorkspaceSnapshotAdapter`. The captured value carries private snapshot bytes and a Rust-process monotonic capture instant. The approval store accepts `ProposedAction` plus `CapturedWorkspaceSnapshot`, not an untrusted serialized snapshot DTO.

The current TypeScript sidecar client sends proposal-evaluation messages only. Its documentation correctly says an `allow` result is not an execution capability.

Consequently, the approval prototype is not yet in the production request path. This is an intentional gap, not a partially completed authorization path.

## 2. Trust-boundary gaps to close before wiring

1. **No workspace-root registration protocol exists.** A proposal path is not a workspace root and must never be used to infer one.
2. **No Rust-owned workspace registry exists.** The authority process needs to own the adapter and retained root handle for the lifetime of the registration.
3. **No capture-to-approval call path exists.** The authority handler currently does not call an adapter or `ApprovalStore::issue/consume`.
4. **Wire and internal action types differ by layer.** The request contains `ActionProposal`; approval binds its `ProposedAction`. The conversion must preserve the exact action and must not drop fields.
5. **The approval wire DTO is not yet aligned with snapshot binding.** The current `ApprovalChallengeContract` exposes action digest and expiry, but the snapshot-bound challenge also carries a snapshot digest. Any future DTO change needs a versioned contract decision; the TypeScript side must treat digests as opaque.
6. **A policy decision is not authority to perform I/O.** Existing `allow` for a basic read is a policy result only. It must not trigger a read, patch, or command in the extension or sidecar.
7. **Capture is not an atomic filesystem snapshot.** Adapter metadata checks and content hashing detect important changes but do not freeze a file against concurrent mutation. A future operation must reacquire immediately before use and compare the full binding.

## 3. Proposed staged architecture

### Stage A — Rust-owned workspace registration (design and tests first)

- Registration must be an explicit, separate protocol operation; never derive a root from `ProposedAction.path`.
- The caller supplies only a candidate root selected through the host's explicit workspace-selection/trust flow. That path is untrusted input, not proof of identity or authority.
- Rust validates the candidate and creates the platform-specific adapter, retaining its opened root handle in an in-process registry.
- Rust generates an unpredictable, process-local workspace handle identifier. Subsequent capture requests refer to that identifier, not a caller-supplied root path.
- Unknown, expired, revoked, or process-restarted handles fail closed. Handles are never serialized as filesystem paths or persisted as reusable capabilities.
- Registration must enforce an explicit maximum number of roots, identifier length limits, and deterministic cleanup on shutdown.
- A successful registration means only that Rust retained a root handle. It does not mean the caller is authenticated or that a proposal is approved.

**Important limitation:** This process-local handle is an object reference inside the sidecar protocol, not a defense against arbitrary same-user malware or a substitute for platform-authenticator evidence. The existing platform-authenticator research gate remains separate.

### Stage B — Rust-owned capture operation

- Capture requests contain a registered workspace handle, normalized relative path, and bounded byte limit.
- Rust resolves the handle from its registry and invokes the platform adapter; it never accepts caller-provided file identity, file kind, content digest, capture time, or serialized snapshot as trusted data.
- The adapter-created `CapturedWorkspaceSnapshot` remains inside Rust. Only bounded, explicitly necessary display data may be returned to the parent; raw snapshot metadata must not be accepted back as authority.
- The capture API is file-only for v1. Command actions remain unsupported.
- Any platform without a validated adapter or required primitive returns a hard denial. No portable pathname fallback is permitted.

### Stage C — Approval challenge lifecycle

- Convert `ActionProposal.action` to the exact internal `ProposedAction` without changing any field.
- For file-scoped actions, require a fresh adapter capture and call `ApprovalStore::issue(action, capture, ttl)`.
- The challenge binds the canonical action digest and snapshot-binding digest. The store owns freshness, expiry, one-time consumption, and process-epoch checks.
- Any user-confirmation/authenticator ceremony must be designed as a separate authenticated protocol. A UI click or a returned challenge is not human approval.
- At consumption, Rust must obtain a fresh capture from the registered root and require the complete snapshot binding to match. A caller-supplied digest is never evidence.
- A changed path, workspace, file kind, byte length, content digest, file identity, stale capture, missing identity, or unsupported action denies.
- Challenge consumption does not authorize execution. It only records successful verification of this prototype binding.

### Stage D — Policy and protocol semantics

- Keep policy evaluation pure and separate from acquisition and approval verification.
- Preserve the existing `decision` semantics. In particular, `allow` remains a policy result and must not imply that a read was performed or that an executor may run.
- Introduce explicit response fields or message types for capture and approval lifecycle only after the versioned protocol contract is reviewed.
- If the wire approval DTO changes, publish a new contract version or a documented backward-compatible extension. Include `snapshotDigest` only as opaque display/transport data; never accept it back as proof.
- Keep stdout exclusively for bounded protocol frames and stderr for diagnostics. Continue rejecting unknown fields, duplicate request IDs, oversized frames, and invalid state transitions.

## 4. Required negative and lifecycle tests

### Registration
- Reject empty, relative, symlinked, unsupported, or otherwise invalid roots.
- Reject unregistered and fabricated workspace handles.
- Verify handles are process-local, bounded, revoked on shutdown, and invalid after restart.
- Verify the root handle remains bound to the originally opened object if the display pathname is renamed or replaced.
- Verify platform-specific fail-closed behavior when required kernel primitives are unavailable.

### Capture
- Reject traversal, absolute paths, symlinks/reparse points, hard links where the platform policy forbids them, directories, special files, oversized files, and mount/volume boundary escapes.
- Reject a capture whose content length or digest does not match the captured bytes.
- Reject stale captures and monotonic-clock failures.
- Verify no TypeScript-supplied metadata can enter the trusted capture object.

### Approval
- Issue and consume with the same action and full snapshot binding exactly once.
- Reject changed workspace ID, relative path, file kind, byte length, content digest, file identity, and contract version.
- Reject read path mismatch and patch target digest absence/mismatch.
- Reject `RunCommand` under the file-only contract.
- Reject replay, concurrent double-consumption, expired challenges, restart-epoch mismatch, storage errors, and capacity exhaustion.
- Verify a fresh identical recapture can match only when all binding fields are identical; changed recapture denies.

### Protocol / authority
- Reject capture or approval messages before handshake, after shutdown, with duplicate request IDs, unknown fields, invalid handles, and oversized frames.
- Verify a policy `allow` never causes a filesystem read, write, patch, or command.
- Verify no response or client-side API exposes an execution-capability token.
- Verify unsupported platforms and missing adapters deny without fallback.

## 5. Explicit non-goals and release gates

- No workspace write, patch application, process launch, or command execution.
- No claim of authenticated human approval.
- No claim that the parent extension's self-reported name/version authenticates its process.
- No claim that local SQLite is protected against same-user tampering.
- No generic software key, UI click, or policy `allow` may authorize privileged operations.
- No cross-platform fallback from native handle-relative acquisition to pathname-based access.
- Independent security review and the platform-authenticator decision remain mandatory before any privileged executor is considered.

## 6. Implementation order

1. Review and accept this trust-boundary design.
2. Add Rust-only registry types and unit tests without changing the stdio protocol.
3. Add a narrowly scoped registration/capture protocol proposal and contract tests.
4. Integrate adapters into the authority process behind explicit protocol states; keep the registry and captures Rust-owned.
5. Integrate approval issuance/consumption using fresh adapter captures; do not return execution authority.
6. Add cross-platform CI and adversarial lifecycle tests.
7. Obtain independent security review before considering any executor.

**Acceptance criterion for this milestone:** the sidecar can register a selected workspace root, retain it in Rust, capture a file through the platform adapter, and bind an approval challenge to that capture — while still performing no file read on behalf of a proposal, no writes, and no command execution.

## 7. Implementation checkpoint — native adapter factory

The process-local registry and platform adapter factory are now implemented as separate Rust APIs:

- `workspace_factory::create_workspace_adapter(selected_root, workspace_id)` dispatches to the native adapter for the current platform.
- `WorkspaceRegistry::register_selected_workspace(selected_root, workspace_id)` constructs the adapter first, then transfers ownership to the bounded registry and returns an opaque process-local handle.
- Linux and macOS use their existing native root acquisition constructors. macOS remains restricted to APFS.
- Windows resolves a selected drive path through Win32 volume APIs to a volume-GUID root and a relative workspace path, then opens components through retained handles. UNC/network paths and unsupported path forms fail closed.
- The factory and registry do not add stdio messages. The authority process still accepts only handshake, proposal evaluation, and shutdown.
- The factory's selected-root argument must be supplied by an explicit host workspace-selection flow. This API does not itself authenticate the host process or prove that a user selected the path.

The factory milestone remains unvalidated until its new cross-platform CI matrix passes. It does not close the independent security-review or platform-authenticator gates, and it does not authorize file writes, patch application, or command execution.


## 8. First-pass review — PR #131 (2026-11-26)

Reviewed exact head `dc4bb925f8a0c86c3fb30c502144debc333bfc90`, including the platform factory, registry integration, and this design checkpoint.

### Exact-head validation

- Rust Core Tests run [#45437420180](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45437420180): all nine configured jobs passed (Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel, macOS 26 arm64/Intel).
- Contract Validation [#45437420337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45437420337): passed.
- GitHub review submissions and inline threads were empty when checked. This is a first-pass review, not independent approval.

### Finding requiring remediation

The Windows path bridge in `workspace_factory.rs::windows_selection_to_volume_root` passes a caller-provided UTF-16 path to `GetVolumePathNameW` without rejecting embedded NUL code units or explicitly bounding input length. It then performs prefix and relative-component checks on `to_string_lossy()`, while the Win32 API resolved the original UTF-16 sequence. Lossy conversion can alter non-Unicode Windows path components; therefore the relative components later opened beneath the volume-GUID root are not proven to correspond exactly to the path resolved by Win32. Embedded NUL can also cause the API to observe a truncated path. PR review comment [#7194545156](https://github.com/Veeresh-11/Loco-Agent/pull/131#issuecomment-7194545156) records the finding.

Required remediation:
1. Reject embedded NUL and overlong selected-root input before any Win32 API call.
2. Perform mount-prefix and component extraction on the exact UTF-16 data returned by Win32, or explicitly reject non-Unicode selections before the API call; do not use lossy conversion for a security decision.
3. Add Windows regression tests for embedded NUL, non-Unicode UTF-16, extended-length paths, mount-prefix boundaries, and root-of-volume selections.
4. Keep UNC/network and unsupported forms fail-closed; document whether selecting a volume root itself is intentionally unsupported.

### Other acceptance limits

- The factory API does not authenticate the host UI or prove that a path came from an actual user-selection event; this must remain an integration contract, not an implied trust guarantee.
- The Windows native adapter has an x86_64-only compile-time guard. The support matrix must not imply ARM64 Windows support.
- macOS firmlink semantics and the Windows `OBJ_DONT_REPARSE` user-mode support contract remain independent Order 2 blockers.
- The Unix factory tests use `tempdir_in(current_dir())`; CI runners must provide a writable working directory, or the fixture should use a dedicated writable temp parent.

**Disposition:** PR #131 is exact-head CI-green but remains open/draft and not accepted. Fix the Windows conversion finding, rerun full exact-head CI, reconcile the platform-support matrix, and obtain independent security review before merge or protocol integration. No writes, patch execution, command execution, or production authority activation are authorized.


## 9. Windows path remediation and exact-head validation — 2026-11-26

The Windows selected-root conversion finding recorded in the PR #131 first-pass review has been addressed in `workspace_factory.rs` at commit `9dbb8179695fe2b2913d93e16af35382ce8452dd`:

- The selected path is converted strictly with `Path::to_str()`; ill-formed UTF-16 is rejected rather than lossily replaced.
- Embedded NUL and paths exceeding 32,767 UTF-16 code units are rejected before Win32 FFI.
- Win32 mount and volume outputs are decoded with strict UTF-16 conversion. Security-sensitive path checks no longer use `to_string_lossy()`.
- Windows-only regression tests cover embedded NUL, overlong input, and unpaired surrogate rejection; normalization tests cover drive paths, extended prefixes, UNC rejection, and traversal.

Exact-head CI is terminal and green:
- Rust Core Tests [#45837716656](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45837716656): all nine configured jobs passed (Ubuntu 22.04/24.04/26.04; Windows Server 2022/2025; macOS 15 arm64/Intel; macOS 26 arm64/Intel).
- Contract Validation [#45837716481](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45837716481): passed.

**Disposition:** the original conversion finding is remediated at source level and exact-head CI is green. PR #131 is still open/draft and is not accepted. No independent review submission or inline review thread exists at this checkpoint. An independent security review has been requested in [PR comment](https://github.com/Veeresh-11/Loco-Agent/pull/131#issuecomment-7194690989). The reviewer should specifically assess the Windows path/volume correspondence, extended-length and mount boundaries, UNC fail-closed behavior, root-volume rejection, and x86_64-only support. macOS firmlink and Windows `OBJ_DONT_REPARSE` contract blockers remain separate. No writes, patch execution, command execution, or production authority activation are authorized.


## Windows selected-mounted-root factory integration test — 2026-12-06

The Windows workspace-factory follow-up now adds an ignored, CI-fixture-backed integration test, `factory_rejects_selected_secondary_volume_mountpoint_root`, in `core/loco-core/src/workspace_factory.rs`.

- The test reads the `LOCO_WINDOWS_MOUNT_WORKSPACE` path established by the existing Windows CI VHDX fixture, selects its `mounted` child (the actual secondary NTFS volume mount root), verifies that the selected directory exists, and calls the public `create_workspace_adapter` factory.
- The expected result is `WorkspaceFactoryError::InvalidSelection`. The factory must not treat the mounted target's volume-GUID root as the trusted root and thereby omit the selected mount-boundary context. This test asserts the existing fail-closed policy that a selected root which is itself a mount-point root is rejected; it does not authorize traversing or capturing across the mount.
- The workflow now explicitly invokes this ignored test after the existing real secondary-volume boundary test. The Windows teardown step now uses stop-on-error behavior and verifies removal of the mount, workspace directory, VHDX file and DiskPart detach script after cleanup.
- Code/workflow commits: `66c7872fc3290fb970a07c316d5a2c46ca559541` (test and invocation), followed by `8a315cd6f72fec938a9eac3df97fec102fd0bc1b` (verified teardown assertions). PR #131 remains draft/open.
- Exact-head Rust Core Tests and Contract Validation lookup for `8a315cd6f72fec938a9eac3df97fec102fd0bc1b` returned no runs. The test has been committed but **has not yet been executed on Windows CI**; no test pass is claimed. The earlier nine-job PR #131 validation at `9dbb817...` predates this test and is not applicable to it.
- Acceptance still requires exact-head Rust Core Tests, inspection of the Windows job showing this test executed and passed, and verification that detach/mount/workspace/VHDX/script cleanup assertions passed. Independent Windows-native review and the `NtCreateFile` / `OBJ_DONT_REPARSE` contract caveat remain separate blockers.


## First exact-head Windows integration run and teardown correction — 2026-12-06

Rust Core Tests run [#47606128322](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47606128322) executed the new `factory_rejects_selected_secondary_volume_mountpoint_root` test successfully on both Windows Server 2022 and Windows Server 2025. Each Windows job also passed the existing real secondary-volume boundary test and the full core unit-test step. Contract Validation [#47606128400](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47606128400) passed. The Linux/macOS matrix jobs observed in this run passed their applicable tests.

The overall Rust workflow failed on both Windows jobs during the fixture teardown step, after DiskPart had reported that the VHDX was successfully detached. The logs show the step exited immediately after the subsequent unconditional `mountvol <mountpoint> /D` call; they do not include a more specific PowerShell exception. The likely cause is that DiskPart had already removed the mount-point association, making the unconditional `mountvol /D` return a nonzero result. Treat this as a log-supported diagnosis, not a confirmed Windows API guarantee.

Workflow correction committed at `0ba0a77cc3a1514bbf982c88bbbaa8166dd5c5d8`: cleanup now queries the mount association first, calls `mountvol /D` only if a volume association remains, then queries again and refuses workspace deletion if the mount remains. It still verifies workspace, VHDX and detach-script absence. This avoids treating an already-detached mount point as a cleanup failure while retaining fail-closed residual-mount checks.

No exact-head workflow runs are visible yet for `0ba0a77...`. The integration test itself has passed on both Windows versions, but the overall acceptance gate remains **pending** until the corrected cleanup passes on both runners and the full Rust matrix is green. Do not close the fixture teardown gate based only on the earlier test pass.


## Native PowerShell status handling in Windows fixture cleanup — 2026-12-06

The corrected-teardown rerun [#47606328845](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47606328845) completed with the selected-mounted-root factory test and the existing real NTFS boundary test passing on both Windows Server 2022 and 2025. The two Windows jobs still failed in the detach step. The job logs show DiskPart successfully detached the VHDX, then the PowerShell step exited immediately after invoking `mountvol <mountpoint> /L`; neither the first nor second mount query produced logged output, and the workflow did not reach its residual-mount or filesystem cleanup assertions.

The previous diagnosis that an unconditional `mountvol /D` was the cause was therefore incomplete: the revised workflow no longer unconditionally invokes `/D`, but it still failed at the query. A likely PowerShell-specific cause is native-command nonzero exit handling when `mountvol /L` is used to query a now-unmounted path. This is an evidence-based hypothesis from the last visible command boundary, not yet confirmed by a runner trace.

Workflow follow-up commit enables `$PSNativeCommandUseErrorActionPreference = $false` for this cleanup step. This makes native command exit status available for explicit `$LASTEXITCODE` inspection, so an expected no-association result does not terminate the script before the residual-mount check. The script continues to fail closed if a query positively reports a volume association after detach, and it retains post-cleanup absence assertions for the workspace, VHDX and DiskPart script.

**Validation status:** this follow-up is not validated until exact-head Rust Core Tests pass on both Windows runners and all nine matrix jobs pass, with the cleanup step reaching and passing the residual-mount and deletion assertions. Contract Validation is tracked separately. The selected-root test is already proven to pass on both Windows runners in run #47606328845; the full task remains pending.


### Native mountvol invocation follow-up — 2026-12-06

The next exact-head run #47607029089 still failed on both Windows runners at the first mountvol /L query even after setting $PSNativeCommandUseErrorActionPreference = $false. Logs show DiskPart detached successfully and then the PowerShell step exited immediately after the query; the residual check was not reached. This disproves the prior hypothesis that native-command error preference alone was sufficient.

The cleanup now invokes mountvol.exe with Start-Process, redirects stdout/stderr to temporary files, waits for process completion, and inspects the process exit code/output as data. It detects a remaining volume association by the returned Volume{ text, conditionally runs /D, checks that command's exit code, repeats the query, and refuses workspace deletion if the association remains. Temporary output files are removed in a finally block. This avoids PowerShell's direct native-command stream/error semantics for the query. Exact-head Windows CI is still required; no pass is claimed.


### mountvol argument preservation correction — 2026-12-06

Rust Core Tests #47607319212 reached the residual-mount guard on Windows Server 2022: DiskPart detached successfully, the first mountvol query reported an association, the /D process returned success, but the second query still reported the association. The cleanup correctly refused to delete the workspace. The prior Start-Process implementation built a joined argument string and manually quoted a mountpoint ending in a backslash; this can be ambiguous under Windows command-line quoting rules and is the likely reason /D did not act on the intended path. The helper now uses .NET ProcessStartInfo.ArgumentList to pass each argument as a distinct argument without manual quoting. It logs query/detach exit codes and captured output, checks /D success, and still refuses deletion if the second query reports any Volume{ association. Exact-head Windows CI is pending; no cleanup pass is claimed.


### Exact-head Windows cleanup validation completed — 2026-12-06

The ProcessStartInfo.ArgumentList correction at tested head 5eb884a8029b9d1a99c0289f011e482054ca62a9 passed exact-head validation:

- Rust Core Tests [run #47607488492](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47607488492): all nine matrix jobs passed (Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15/26 arm64/Intel).
- Contract Validation [run #47607488432](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47607488432): passed.
- Both Windows jobs passed the real secondary NTFS fixture setup, selected-mounted-root factory rejection test, existing cross-volume boundary test (included in the test sequence), and teardown step. The teardown reached the final cleanup assertions and succeeded on both Windows Server generations.
- The factory-level selected-mounted-root test therefore has positive exact-head proof on both hosted Windows versions, and the fixture no longer fails during teardown on this run.

Scope remains bounded to the hosted Windows Server 2022/2025 x64 NTFS runners and the tested workflow. This does not replace independent Windows SDK/FFI/NTSTATUS/OBJ_DONT_REPARSE review or a git-enabled resolved-tree ancestry audit. PR #131 remains draft/open; do not merge or enable capabilities based solely on these CI results.


## 10. Current-head source review — PR #131 / 2026-12-11

Reviewed current branch/PR head `f7693d3739db00de7784e7415d2e68ef71decfe1`, including all five changed paths, the complete factory and registry source, the inherited Windows handle adapter paths used by the factory, the updated Rust Core Tests workflow, PR discussion, formal reviews/threads, exact-head CI, and declared-base comparison.

### Current-head and integration evidence

- PR #131 remains open and draft. Head branch: `security/native-workspace-adapter-factory-v1`; head SHA: `f7693d3739db00de7784e7415d2e68ef71decfe1`. Declared base: `security/rust-workspace-registry-v1` at `4142b0dd89fab1dff745865104d4f4aefe9c9ee1`.
- Compare against the declared base: **27 ahead / 0 behind**, merge base equals the declared base. The latest head commit `f7693d3` is a documentation-only successor to `5eb884a8029b9d1a99c0289f011e482054ca62a9`; its one-commit compare contains only this design document. This does not replace a Git-enabled ordered-parent/unique-commit/resolved-tree audit.
- Exact-head Rust Core Tests run [#47607655444](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47607655444) passed all nine configured jobs. Windows Server 2022 and 2025 both passed the Windows SDK ABI probe, real secondary NTFS fixture setup, core tests, real volume-mount boundary test, selected-mounted-root factory rejection test, and teardown assertions. Linux jobs passed their bind/distinct-filesystem/tmpfs fixture tests; macOS jobs passed the nested APFS fixture and applicable checks.
- Exact-head Contract Validation [#47607655393](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47607655393) passed.
- Formal PR review submissions: **0**. Inline review threads: **0**. A top-level review finding was recorded in the PR conversation; it is not an independent approval.

### Scoped source findings

- The earlier Windows path-conversion finding is remediated in the current factory source: selected paths are rejected if non-Unicode, contain NUL, or exceed 32,767 UTF-16 code units; Win32 output is decoded with strict UTF-16 conversion; the factory no longer makes security decisions on lossy strings. The factory's selected-secondary-volume-mount-root regression is now executed by the Windows workflow and passed on both Windows Server versions at this head.
- The factory dispatches only to the platform-native adapters and does not introduce a pathname fallback. The registry constructs the adapter before registration, retains ownership, enforces its 16-workspace cap, uses random opaque process-local handles, and exposes capture/revoke rather than path or write operations. These APIs do not authenticate the host UI or prove a human selected the path; the integration contract remains explicit.
- **Blocking inherited Windows open-result validation gap:** `windows_root_handle.rs::open_relative_directory` and `open_relative_file` pass an `IoStatusBlock` to `NtCreateFile`, but accept an open after checking only the function NTSTATUS and a non-null handle. They do not validate `IO_STATUS_BLOCK.Status == STATUS_SUCCESS` and `IO_STATUS_BLOCK.Information == FILE_OPENED`. Require both native status surfaces and the expected open disposition before adopting the handle, and close any non-null handle on every rejected result. Apply the check to both directory and final-file opens. This is inherited by the factory's Windows adapter path; it is not introduced by the factory diff. Reconcile with the newer Windows bounded-snapshot implementation instead of maintaining divergent implementations.
- Windows `OBJ_DONT_REPARSE` remains a requested fail-closed behavior whose user-mode support contract and runtime semantics still require independent native validation. The current passing runtime probe and ABI compile do not prove every relevant reparse class or OS/filesystem behavior.
- The tests prove the selected mounted-volume root is rejected and exercise the configured hosted fixtures. They do not establish a universal Windows filesystem/architecture support guarantee; the native adapter remains x86_64-only. macOS firmlink semantics and independent native review remain separate blockers.

### Disposition and required next steps

**Scoped current-head review complete; PR #131 is not fully reviewed, not security-accepted and not merge-ready.** Exact-head CI is green, but the inherited IOSB/open-disposition gap, `OBJ_DONT_REPARSE` contract, platform-specific acceptance, independent security review and final resolved-tree ancestry audit remain open. Keep the PR draft/open. Do not enable authority activation, file writes, patch application or command execution.

1. Fix and test both `NtCreateFile` call sites so the returned NTSTATUS, IOSB status and IOSB information all match the expected open result; close rejected handles.
2. Reconcile the fix with the newer Windows bounded-snapshot branch and run exact-head Rust Core Tests plus Contract Validation across all configured targets.
3. Obtain independent Windows-native ABI/FFI/security review and complete the Git-enabled ordered-parent/unique-commit/resolved-tree audit before merge consideration.

## PR #131 Windows NtCreateFile IOSB/open-disposition remediation — 2026-12-11

- Reconciled the inherited Windows open-result finding against the already-hardened implementation on `security/windows-bounded-file-snapshot` (source blob `8f2036c0ced772d4748ea3ab7869d301dd8364d5`). The two branches have substantially diverged (61 ahead / 347 behind, common merge base `4f5fa29eb301acaf6c982a80723d785c964ffd52`), so only the narrow, reviewed open-result validation pattern was ported; no branch merge or bulk cherry-pick was attempted.
- Updated `core/loco-core/src/windows_root_handle.rs` on the PR #131 branch. Both `open_relative_directory` and `open_relative_file` now take ownership of any non-null handle immediately, then require the function NTSTATUS to equal `STATUS_SUCCESS`, `IO_STATUS_BLOCK.Status` to equal `STATUS_SUCCESS`, and `IO_STATUS_BLOCK.Information` to equal `FILE_OPENED_INFORMATION` before metadata inspection or handle adoption. Returning an error drops the owned handle, including when the native call reports a reparse status alongside a non-null handle.
- Added a shared `validate_ntcreatefile_open_result` helper and a regression test covering the fully successful tuple, failed IOSB completion, unexpected `FILE_CREATED` disposition, and failed function NTSTATUS.
- Source update commit: `ddb0b406cd1e0760fda6ac1034ed07664cf9454f`; source blob: `6c14ff86a61763f75612c69e8067df4df973cb17`.
- **Validation pending:** this is a new current-head code change. Do not attribute the prior passing Rust Core Tests / Contract Validation to it. Require fresh exact-head Rust Core Tests across all configured targets and Contract Validation, including Windows Server 2022/2025. Re-review the exact head and inspect the workflow logs before considering this finding resolved.
- Remaining gates are unchanged: independent Windows-native ABI/FFI/security review, runtime acceptance of `OBJ_DONT_REPARSE`, macOS firmlink acceptance, and Git-enabled ordered-parent/unique-commit/resolved-tree audit. PR #131 remains draft/open; no privileged operations are enabled.