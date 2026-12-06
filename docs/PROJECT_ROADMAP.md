# LOCO Agent — consolidated project roadmap

**Status date:** 2026-11-24  
**Source of truth:** The user-prioritized sequence confirmed in the project conversation, reconciled against the repository's open issues, PR descriptions, exact-head CI evidence, and the implementation limitations recorded in the security documentation.

This roadmap preserves the requested order. Work on a later priority may exist as a design, contract, or isolated prototype, but that does not make the priority complete. A task is complete only when its acceptance criteria, integration, tests, security review, and release gates are satisfied.

## Ordered priorities

| Priority | Task | Status | Exit condition |
|---:|---|---|---|
| 1 | Find and validate reliable macOS firmlink detection | **Partially complete — bulk preflight and descriptor-identity guard tested on macOS 15/26 arm64 + Intel; Apple flag discrepancy and independent review remain** | Authoritative supported firmlink-entry semantics; deterministic native denial on every claimed configuration; exact OS/API evidence; independent security review |
| 2 | Complete native filesystem API review | **Partially complete — Linux tmpfs and bind-mounted roots, descendant mount rejection, Windows SDK ABI and OBJ_DONT_REPARSE runtime behavior, and macOS 15/26 firmlink matrix tested on named hosted builds; API-contract caveats and independent review remain** | Finish Linux/macOS/Windows API and filesystem/version matrix, race semantics, unsupported cases, and documented fail-closed decisions |
| 3 | Integrate approval with snapshot identity and freshness | **Partially complete — snapshot-bound approval prototype implemented in draft PR #125; platform authenticator, same-user threat model, independent review, and end-to-end authorization gates remain** | Approval binds exact action + snapshot digest/identity/freshness; replay-safe authenticated approval; Rust independently verifies before use |
| 4 | Implement controlled Rust workspace writes | **Pending** | Handle-relative, race-resistant write/replace operations with bounded patch validation, authorization, authenticated approval, audit, rollback/recovery and adversarial tests |
| 5 | Complete Rust authorization and command execution controls | **Pending** | Rust is the enforcing authority for live operations; explicit command policy, executable identity/argument/environment/cwd bounds, cancellation/timeouts/output limits and no TS bypass |
| 6 | Extract Python AI service | **Pending** | Defined service boundary/protocol, isolated Python service, bounded IPC/lifecycle, tests and packaging; no implicit trust of model output |
| 7 | Build TypeScript-to-Python/Rust bridges | **Partially complete — Rust transport plus macOS runtime capability handshake** | Production-quality TS↔Rust and TS↔Python clients, versioned contracts, lifecycle/error/cancellation tests, packaged binaries/services |
| 8 | End-to-end security and integration tests | **Partially complete — component tests exist** | Full VS Code-to-TS-to-Rust/Python workflows, adversarial cross-platform tests, approval/write/command integration, regression and security review |
| 9 | Packaging and release | **Pending** | Reproducible per-platform builds, signed/verified artifacts, install/upgrade/uninstall tests, SBOM/provenance, release notes and marketplace/release gates |

## Priority 1 — macOS firmlink detection

**Tracking issue:** [#74](https://github.com/Veeresh-11/Loco-Agent/issues/74)

Relevant PRs: #73, #75, #76, #77, #78, #100, #102, #103, #104. PR #102's exact-head macOS run #45335594962 confirmed distinct descriptor paths for `/Users`, `/Applications`, and `/Library`: `F_GETPATH` returned the visible firmlink path while `F_GETPATH_NOFIRMLINK` returned `/System/Volumes/Data/...`. The probe now adds a temporary-directory rename/replacement assertion to test whether both path forms follow the retained descriptor rather than a replacement at the old name; the assertion-bearing head passed all three platforms in run #45336024346. Its macOS log confirmed the retained descriptor reports the renamed `/after` path while a new descriptor at the old `/before` path resolves to the distinct replacement object. The concurrent rename stress also passed in run #45336267947: 2,000 rename cycles and 4,000 paired path observations produced zero API errors, zero unexpected paths, zero writer errors, and stable descriptor identity. PR #103's initial implementation integrated `ATTR_CMNEXT_NOFIRMLINKPATH` as a parent-handle-relative pre-open check using `getattrlistat`. Before opening each descendant component, Rust queries `getattrlistat` with `FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH | FSOPT_ATTR_CMN_EXTENDED`, compares the returned firmlink-free path to the exact expected direct-child path, and returns `FirmlinkBoundary` before `openat` on mismatch. After opening, it cross-checks the descriptor with `F_GETPATH_NOFIRMLINK` and retains `f_fsid`, `O_NOFOLLOW`, and metadata revalidation. The native C probe verified four mappings — `/Users`, `/Applications`, `/Library`, and `/private` — resolve to `/System/Volumes/Data/...`, while ordinary `/System` and `/usr` remain unchanged (run #45341558203). `/private` is a firmlink directory, not a POSIX symlink; the nofollow extended attribute still identifies its firmlink-free path. The XNU source now reviewed shows `ATTR_CMNEXT_NOFIRMLINKPATH` routes through `attrlist_build_path` and `build_path(..., BUILDPATH_NO_FIRMLINK)`, which explicitly avoids firmlink redirection while reconstructing the vnode path. This is a pre-open metadata/path query before the userland target descriptor is opened or content is read; the kernel still resolves the directory entry and builds its vnode path, so we do not claim zero kernel traversal. PR #103 exact head `15e9a8ce6d7d1a974fc04e369e8fffb899119916` passed Rust, TypeScript Node 20/22, and contract validation (runs #45342908867, #45342908783, #45342908797); macOS reported 118 passed, 0 failed, 1 ignored. Tests cover pre-open denial of `/Users`, `/Applications`, `/Library`, and `/private`; ordinary-directory acceptance; a workspace rooted under `/Users`; malformed/truncated attribute records; and concurrent preflight queries without shared directory offsets. Follow-on PR #104 replaces the `getattrlistat` preflight with a bounded `getattrlistbulk` directory-entry scan requesting the same extended attribute. Each scan opens a fresh directory file description, parses bounded variable-length records, and compares the returned entry path with the retained parent path plus the child name before `openat`. The native C probe distinguishes firmlink entries from ordinary directories and symbolic-link aliases: four mapped directories return Data-volume no-firmlink paths, ordinary `/System` and `/usr` remain unchanged, and a real symlink retains its alias path. PR #104 exact head `5b78582e99230302ee2936f87c60b5ff7a0d1988` passed Rust Core Tests on Ubuntu, Windows, and macOS and contract validation (runs #45344512869 and #45344512880); macOS reported 121 passed, 0 failed, 1 ignored. The bulk-record parser now validates attribute-reference ranges, bounds names and paths, and fails closed on malformed records. New tests cover symlink alias preservation, `O_NOFOLLOW` rejection, concurrent independent directory offsets, and early `FirmlinkBoundary` denial during a directory-swap race. The bulk path remains a deny-only native observation, not a standalone authorization grant; nested System/Data firmlink coverage and independent review remain open. The sidecar advertises the extended-attribute and fcntl capabilities independently; under the restrictive Seatbelt profile, the extended attribute remains available while command 102 is denied, and the adapter fails closed without both capabilities. Earlier common metadata probes did not expose `SF_FIRMLINK` (run #45339440539), and deprecated `getdirentriesattr` returned `ENOTSUP` on APFS (run #45339809143). Remaining gates are independent security review, supported macOS/filesystem/version matrix, sandboxed host variants, long-path coverage, and broader nested System/Data firmlink coverage across supported macOS releases. XNU source confirms command 102 selects `VN_GETPATH_NO_FIRMLINK`, maps to `BUILDPATH_NO_FIRMLINK`, and uses name-cache-only path reconstruction; a public WebKit sandbox profile allows `F_GETPATH` but does not list `F_GETPATH_NOFIRMLINK`, so a custom Seatbelt test now proves command 102 can be denied while command 50 remains allowed (run #45337196884). The custom Seatbelt denial test passed and is recorded in run #45337375932. The initial host scope is the official Microsoft VS Code desktop distribution; a current upstream VS Code issue states its macOS app is not App Sandbox-enabled. Forks, remote hosts, App Store/enterprise-wrapped distributions remain unverified. The sidecar now probes command 102 at runtime and omits the optional capability if the actual host blocks it; the adapter repeats the query on each descriptor and fails closed.

### Established evidence
- The macOS 26.7.2 hosted runner (build 25G332, arm64) lists mappings such as `/Users`, `/Applications`, and `/Library` in the system firmlink map.
- The original native `getattrlistbulk` probe returned `0x00100000` (`SF_NOUNLINK`), not `SF_FIRMLINK = 0x00800000`.
- Follow-up probes of `getattrlistat(FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH)` and `fgetattrlist` returned the same `SF_NOUNLINK` value.
- PR #77 added a descriptor-derived `f_fsid` comparison. Its exact-head run #45322641807 passed Ubuntu, Windows, and macOS; the observed System/Data crossing is rejected even when `st_dev` is shared. This is a distinct-volume boundary, not a universal same-volume firmlink detector.
- PR #100's initial diagnostic run #45334961812 passed Ubuntu, Windows, and macOS; after the newline-format and evidence-documentation updates, the exact updated head `c212b45a15053482473fb8c2e34e6dc5ecb3b3b6` also passed all three platforms in run #45335436957. On the macOS runner, `getattrlistbulk`, `getattrlistat`, `fgetattrlist`, `fstatat(AT_SYMLINK_NOFOLLOW)`, followed `fstatat`, and opened-handle `fstat` all returned `0x00100000` for the three mapped entries. Raw bulk records showed the returned attribute mask and parsed flags field at the expected offset.
- Apple's public `getattrlistbulk(2)` manual documents `SF_FIRMLINK` in `ATTR_CMN_FLAGS` for a firmlink entry; Apple's `FileFlags.firmlink` documentation identifies the corresponding C constant. The hosted runner's behavior therefore remains unexplained. The `ATTR_CMNEXT_NOFIRMLINKPATH` bulk probe matches `/System/Volumes/Data/...` for four mapped entries (including `/private`) and unchanged paths for ordinary controls, but it is a path observation, not a documented firmlink-entry bit.
- PR #110 adds a direct opened-handle regression that deliberately bypasses bulk preflight, opens the real root and nested System/Data mappings relative to retained parent descriptors, and verifies the opened handle's descriptor-derived `f_fsid` differs from the System root before any content read. On the tested macOS 26.7.2 arm64 runner, System and Data shared `st_dev` but had distinct `f_fsid`; the test passed in Rust Core Tests #45350706796 and Contract Validation #45350706807. The same regression passed in the macOS 26 arm64/Intel matrix #45351453924 and the macOS 15 arm64/Intel matrix #45352149826.
- PR #110 also tested `O_RESOLVE_BENEATH`: it blocked the parent-escape control but still opened all four root firmlink mappings and all seven nested mappings. It is therefore not a firmlink authorization primitive. On macOS 15.8.2 arm64 (build 24H232) and 15.7.9 Intel (build 24G830), the parent-escape denial was `EACCES`; the probe verifies the unflagged baseline open succeeds before accepting that errno. The macOS 26.7.2 arm64 run reported `ENOTCAPABLE`.
- The six-job Rust Core Tests run #45352149826 passed Ubuntu, Windows, macOS 26 arm64/Intel, and macOS 15 arm64/Intel. Exact macOS runner builds recorded: macOS 26.7.2 arm64 (25G332), macOS 26.6.1 Intel (25G76), macOS 15.8.2 arm64 (24H232), and macOS 15.7.9 Intel (24G830). The macOS 15 jobs each passed 130 Rust tests, 0 failed, 1 ignored, plus native bulk metadata, seven nested firmlink checks, APFS fixture, sandbox capability, and opened-handle identity tests. The support matrix is recorded in PR #112 and `docs/security/MACOS_SNAPSHOT_SUPPORT_MATRIX.md`.

### Remaining work
1. Get authoritative Apple DTS / Developer Forums clarification on whether bulk `ATTR_CMNEXT_NOFIRMLINKPATH` describes the firmlink entry without resolving its target, and an explanation for the missing `SF_FIRMLINK` flag; otherwise obtain an Apple-provided reproducible OS firmlink fixture.
2. Do not treat `SF_NOUNLINK`, `sunlnk`, `/usr/share/firmlinks`, or pathname heuristics as an equivalent authorization signal.
3. Add a deterministic test proving the native signal describes the parent entry without traversing the target, and denies before content acquisition.
4. Retain the concurrency-safe fresh-directory-file-description design and malformed/truncated-record fail-closed tests; expand adversarial coverage if the supported configuration changes.
5. Extend the support matrix only with exact native CI evidence for additional OS/architecture/filesystem combinations; macOS 15 and 26 are validated only on the recorded hosted builds.
6. Keep issue #74 open and the dependent PR stack draft until authoritative entry semantics and independent security review satisfy the acceptance criteria.

**Current conclusion:** Descriptor-derived `f_fsid` comparison is validated for the tested System/Data cross-volume firmlink model on the recorded macOS 15 and 26 arm64/Intel runners, including a regression that bypasses preflight and checks opened handles before reading. Bulk no-firmlink paths remain early-denial observations; the documented `SF_FIRMLINK` discrepancy is unresolved, and `O_RESOLVE_BENEATH` does not block firmlink traversal. This is not a general same-volume or all-APFS firmlink guarantee. Keep priority 1 partially complete, issue #74 open, and the PR stack unmerged pending independent review.

## Priority 2 — native filesystem API review

Relevant work: PRs #44–#72, especially #49–#61 and #62–#72.

- #61 records the native filesystem snapshot API review.
- #49 defines shared portable path validation; #50–#54 cover Linux/Windows/macOS root acquisition and snapshot prototypes.
- #55–#60 add race, mutation, symlink/reparse-point, and mounted-folder test coverage.
- #62 addresses short reads; #63 covers Linux descendant mount crossings.
- #64–#68 cover Windows FFI layout, file identity, sharing conflicts, NTFS root admission, and macOS APFS root admission.
- #69–#72 add real APFS, NTFS, Linux bind-mount, and distinct-filesystem mount fixtures.

### Implemented controls and hosted native evidence (2026-11-24)

- **macOS firmlink follow-up (PR #104):** bulk `getattrlistbulk` preflight is implemented on top of PR #103. Exact-head Rust matrix #45344512869 passed Ubuntu, Windows, and macOS; Contract Validation #45344512880 passed. macOS reported 121 passed, 0 failed, 1 ignored; it exercised the four mapped-entry checks, ordinary controls, symlink alias behavior, concurrent independent directory offsets, namespace-swap race, sandbox capability probe, nested APFS fixture, and malformed attrreference-range cases. The implementation remains draft: the runner's `ATTR_CMN_FLAGS` values still conflict with XNU's documented `SF_FIRMLINK` entry behavior; complete synthetic malformed bulk-record coverage and independent security review remain open. Issue #74 remains open; no production acceptance or merge claim is made.

- **Bulk parser hardening (PR #107, stacked on #106 and #104):** a pure record parser validates per-record length, required returned attributes, optional per-entry error, NUL termination, absolute path, checked offsets, and non-overlapping name/path payloads; raw flags are retained for diagnostic assertions. Exact-head Rust matrix #45346723420 passed Ubuntu, Windows, and macOS; Contract Validation #45346723355 passed. macOS reported 128 passed, 0 failed, 1 ignored, including optional-error-field, malformed-record, fixed-field-overlap, and 4-byte attrreference-alignment tests. The earlier PR #105 duplicate draft was closed as superseded by #107. These parser tests do not resolve issue #74's SF_FIRMLINK discrepancy; #104/#106/#107 remain draft pending authoritative reconciliation and independent security review.
- **Nested System/Data firmlink preflight (PR #108, stacked on #107):** replace the incorrect same-volume fixture requirement with Apple's documented System-to-Data volume-group model. The test reads the installed `/usr/share/firmlinks` map, selects all mappings beneath `/System/Library`, including deeper `/System/Library/CoreServices/CoreTypes.bundle/Contents/Library`, and requires the Rust bulk preflight to return `FirmlinkBoundary` before `openat`; the native C probe independently asserts the `ATTR_CMNEXT_NOFIRMLINKPATH` target path for each mapping. Apple WWDC19 describes one-to-one System-to-Data firmlink traversal within a volume group and says mappings cannot cross volume-group boundaries; Apple Developer Forums states end users cannot create firmlinks. PR #108 is draft and exact-head CI is pending.


- Linux: PR #62 requires exact captured byte length; PR #63 applies `RESOLVE_NO_XDEV` to descendant `openat2` resolution while allowing the workspace root itself to reside on another mount. PR #71's same-device bind-mount rejection passed on Ubuntu (Rust #45187459253, contract #45187459247). PR #72's distinct ext4 loop-mount rejection passed (Rust #45188239997, contract #45188239539).
- Windows: PR #64 adds x64 ABI layout assertions and explicitly excludes x86/ARM64. PR #65's incompatible pre-existing writer-handle test passed in Windows run #45181874421. PR #66 uses `FileIdInfo` (64-bit volume serial plus 128-bit file ID) with no legacy fallback; its Windows test passed in #45182566472. PR #67 admits NTFS only; #45182767243 passed. PR #70's real secondary NTFS VHDX mountpoint test passed in #45186946850 and reran in #45188239997.
- macOS: PR #68 admits APFS only through `fstatfs`; PR #69's nested APFS sparse-image mount test passed in #45185300723 and reran in #45188239997.
- Windows symlink/reparse coverage from PR #58 was exercised in the PR #65 Windows run; the directory-symlink, final-file-symlink, junction and post-open checks passed.
- PR #72's latest code/workflow head `6acb108a3a6342a3e3c64b1e39a699ede48dbc1e` passed the full Rust matrix #45342704201 and contract validation #45342704159. The follow-up CI now records runner versions: Ubuntu 26.04.1/kernel 7.0.0-1020-azure with ext4 temp storage; macOS 26.7.2 build 25G332; Windows Server 2025 Datacenter build 26100 x64 with NTFS temp storage. The subsequent PR #72 commit `a816d32c01b9bc910d0345f7648b74e823299e69` only adds those observed version details to the review document.
- **Explicit OS/filesystem matrix expansion (PRs #113–#115):** PR #114's Windows x64 source audit found no size/offset mismatch in the manually asserted `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, or `FILE_ID_INFO` layouts, and the `NtCreateFile` parameter order/widths match Microsoft's published signature. It also records an unresolved documentation-contract mismatch: the general `OBJECT_ATTRIBUTES` reference defines `OBJ_DONT_REPARSE`, while the user-mode `NtCreateFile` page describes `Attributes` more narrowly. Passing native tests on two Windows Server builds does not reconcile that documentation gap; independent Windows security review remains required.
- The explicit Windows matrix [run #45354176701](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354176701) passed all seven jobs. Windows Server 2022 Datacenter (10.0.20348, build 20348, x64) and Windows Server 2025 Datacenter (10.0.26100, build 26100, x64) each passed 121 tests (0 failed, 1 ignored) plus the separate NTFS VHDX volume-mount test (1 passed); symlink, junction, intermediate-junction, junction-replacement race, and share-conflict tests passed on both.
- The expanded Linux matrix [run #45354964372](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45354964372) passed all nine jobs. Linux runners observed: Ubuntu 22.04.5 / kernel 6.8.0-1070-azure / x86_64; Ubuntu 24.04.5 / kernel 7.0.0-1014-aws / x86_64; Ubuntu 26.04.1 / kernel 7.0.0-1020-azure / x86_64. All reported ext4 workspace mounts and passed real bind-mount plus separate 128 MiB ext4 loop-mount boundary fixtures. The Ubuntu 22.04 hosted runner used a 6.8 HWE kernel, not the 5.15 GA kernel; no 5.15 evidence is claimed.
- PR #116 adds a nested 16 MiB tmpfs mount beneath the ext4 workspace and a regression that verifies `RESOLVE_NO_XDEV` rejects reading its sentinel, followed by explicit unmount cleanup. All three Ubuntu jobs passed setup, the tmpfs boundary test, and cleanup in Rust Core Tests #45356798536; Contract Validation #45356798521 passed. Eight of nine platform jobs were green and macOS 15 arm64 remained queued at this update. PR #116 was merged into PR #112's feature branch only; it does not declare tmpfs workspace roots or all Linux filesystems supported.
- **Native Windows SDK ABI probe (PR #117):** added `scripts/windows-ffi-abi-probe.c`, compiled with the installed Windows SDK headers and MSVC on both Windows Server 2022 and 2025. The C11 static assertions verify x64 sizes, alignments, offsets, `OBJ_DONT_REPARSE` validity, `FileIdInfo == 18`, and the `NtCreateFile` function-pointer signature. Run #45358148067 passed all nine jobs; both Windows compiles succeeded with SDK 10.0.26100.0 and MSVC 19.44.35230.0 (Server 2022) / 19.52.37029.0 (Server 2025). This verifies the exact SDK/toolchain declarations, not the universal user-mode API contract. PR #117 was merged into PR #112's feature branch only; the separate `OBJ_DONT_REPARSE` documentation caveat and independent review remain.
- **Positive tmpfs workspace-root capture (PR #118):** the new Linux-only fixture mounts tmpfs as the workspace root and checks retained-root admission, exact-byte child capture, snapshot-payload validation, and cleanup on Ubuntu 22.04/24.04/26.04. All three Linux jobs passed in run #45358956133; Contract Validation #45358956095 passed. The full nine-job matrix passed, including macOS 15 arm64. PR #118 was merged into PR #112's feature branch only; it does not broaden claims to all Linux filesystems or kernel/mount namespace combinations.
- PR #117 adds `scripts/windows-ffi-abi-probe.c`, compiled against the installed SDK `windows.h` and `winternl.h` with MSVC on both Windows Server runner generations. All x64 size/alignment/offset assertions, `OBJ_DONT_REPARSE` membership in `OBJ_VALID_ATTRIBUTES`, `FileIdInfo == 18`, and the `NtCreateFile` function-pointer type check passed in Rust Core Tests #45358148067. The SDK was 10.0.26100.0 on both; compiler versions were 19.44.35230.0 (Server 2022) and 19.52.37029.0 (Server 2025). PR #117 was merged into PR #112's feature branch. This compile-time evidence does not settle the separate version-stability/documentation scope of `OBJ_DONT_REPARSE`.
- PR #119 hardens the Windows intermediate-junction replacement race test after PR #112's documentation-refresh run #45359964156 hit a transient Win32 sharing violation (error 32) while the writer removed a junction held briefly by the concurrent reader. The test now retries only error 32 for a bounded 250 × 2 ms window; all other errors and persistent sharing violations still fail. Both Windows Server 2022 and 2025 passed the race test (121 passed, 0 failed, 1 ignored each) in full matrix run #45360363372; Contract Validation #45360363393 passed. PR #119 was merged into PR #112's feature branch only. The resulting PR #112 head is being revalidated in run #45360741093 (eight jobs green, macOS 15 arm64 queued at this update) with Contract Validation #45360740944 passed.
- PR #118 tests positive tmpfs workspace-root admission/capture (distinct from nested mount rejection). On Ubuntu 22.04/24.04/26.04, the adapter accepted and retained the tmpfs root, captured the exact direct-child sentinel, validated the snapshot payload, and unmounted cleanly. The three Linux jobs passed in Rust Core Tests #45358956133; Contract Validation #45358956095 passed. The final combined PR #112 head then passed all nine jobs, including macOS 15 arm64/Intel, in Rust Core Tests #45359453083; Contract Validation #45359454019 passed. PR #118 was merged into PR #112's feature branch only. This demonstrates only tmpfs root capture on those exact hosted builds, not general Linux filesystem support.
- PR #113 captures Linux/Windows runner metadata and integrates the Windows and Ubuntu matrix changes from PRs #114 and #115. PRs #114 and #115 were merged into PR #113's feature branch; PR #113 was then merged into PR #112's feature branch. PR #116 (nested tmpfs boundary test), PR #117 (Windows SDK ABI compile probe), and PR #118 (positive tmpfs workspace-root capture) were merged into PR #112's feature branch. None of these CI/documentation/test changes has been merged to the default branch. PR #112 remains draft. Its latest head, including PR #118, passed all nine jobs in Rust Core Tests #45359453083 and Contract Validation #45359454019. The matrix evidence is recorded in `docs/security/NATIVE_FILESYSTEM_CI_MATRIX.md`; the Windows FFI findings are in `docs/security/WINDOWS_NT_FFI_SDK_AUDIT.md`.

### Follow-up native evidence and integration (2026-11-24)

- **Linux bind-mounted workspace root (PR #121):** added a real bind mount directly as the workspace root on Ubuntu 22.04/24.04/26.04. The adapter retained the mounted root, captured the direct-child sentinel bytes, validated the snapshot payload, and unmounted cleanly. Rust Core Tests [run #45363679116](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45363679116) passed all nine jobs; Contract Validation [run #45363679156](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45363679156) passed. PR #121 was merged into PR #112's feature branch only. This is positive root-admission evidence and does not relax descendant `RESOLVE_NO_XDEV`.
- **Windows `OBJ_DONT_REPARSE` runtime status (PR #120):** the direct handle-relative `NtCreateFile` probe succeeded for ordinary directories/files with the flag; unflagged final and intermediate junction opens succeeded; flagged final and intermediate junction opens both returned `0xC000050B` (`STATUS_REPARSE_POINT_ENCOUNTERED`) on Windows Server 2022 build 20348 and Server 2025 build 26100, x64/NTFS. The ordinary Win32 control read the outside sentinel through the junction. The probe passed on both Windows jobs in Rust Core Tests [run #45365335615](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45365335615); the integrated nine-job run passed and Contract Validation [run #45365335173](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45365335173) passed. PR #120 was merged into PR #112's feature branch only. This is exact-build runtime evidence, not a universal Microsoft contract; the documentation mismatch and independent review remain.
- **Integrated feature-branch validation:** PRs #117 (SDK ABI probe), #118 (positive tmpfs root), #119 (bounded retry for transient junction sharing violation), #120 (raw `OBJ_DONT_REPARSE` statuses), and #121 (positive bind-mounted root) are merged into PR #112's feature branch. The resulting head `f0357859b298ee1ea40564deab351d03b1b2fc40` passed all nine Rust Core Tests jobs in run #45365335615 and Contract Validation in run #45365335173. PR #112 remains draft; no security stack changes have been merged to the default branch. Independent cross-platform security review remains a release gate.

### Narrow prototype support baseline

| Platform | Admitted baseline | Enforced descendant boundary | Explicitly unsupported or unverified |
|---|---|---|---|
| Linux | Linux 5.6+ with `openat2`; hosted Ubuntu tests use ext4; tmpfs and a bind-mounted directory have positive workspace-root capture tests on Ubuntu 22.04/24.04/26.04 | `RESOLVE_NO_XDEV` rejects descendant bind mounts and distinct ext4/tmpfs mounts; no pathname fallback | Other kernel versions/filesystems/mount namespaces, including Ubuntu 22.04 GA 5.15 kernel |
| macOS | APFS roots only | Component-wise `openat(O_NOFOLLOW)` and descendant device identity | HFS+, network/removable filesystems, other APFS arrangements; firmlink entry detection remains issue #74 |
| Windows | x64; Windows Server 2022/2025 hosted builds; NTFS; `FileIdInfo`; canonical fixed NTFS volume-GUID roots | `NtCreateFile` relative to retained handles; raw probe confirms `OBJ_DONT_REPARSE` rejects final/intermediate junctions on both tested builds; post-open reparse checks, strict sharing and handle-derived identity | Other Windows builds/architectures, ReFS, FAT/exFAT, network/removable filesystems; broader authoritative API contract and independent review |

Remaining: resolve the documented `OBJ_DONT_REPARSE` versus user-mode `NtCreateFile` contract ambiguity with authoritative Windows SDK/API clarification; obtain independent Windows FFI/security review; decide whether additional Linux filesystems, older kernels (including 5.15), architectures, or mount namespaces are supported; add exact native evidence for any newly claimed configuration; preserve fail-closed behavior for unsupported cases; and complete independent cross-platform security review. The current matrix validates only the named hosted builds and fixtures, not every filesystem or release. Priority 2 is materially advanced but remains partially complete until these gates are met.

## Priority 3 — approval bound to snapshot identity and freshness

Relevant work: PRs #15–#21, #25–#43, and #79–#90; issue #82.

- #15–#21 cover action digest binding, persistent single-use challenges, canonical digest and wire-contract alignment, and audit DTO/contract work.
- #25–#43 cover snapshot contracts, validation, Linux openat2 acquisition, metadata/content identity, hard-link provenance, special-file rejection, mutation/replacement stress, and related tests.
- #79–#90 harden approval bounds, atomic consumption, clock ownership, cryptographic nonces, restart invalidation, monotonic deadlines, platform capability research, in-memory/persistent retention, and SQLite resource bounds.
- #81 records the authenticated approval trust-boundary design.
- #82 tracks platform authenticator research. Windows WebAuthn, macOS LocalAuthentication/Keychain, and Linux FIDO2 options are research directions, not an implemented cross-platform authenticated approval system.

- **Snapshot-bound approval prototype (PRs #124–#125):** PR #124 specifies a domain-separated Snapshot Binding Digest v1 over workspace, relative path, file kind, byte length, content digest, and adapter-derived file identity, plus a Rust-owned monotonic freshness gate. PR #125 implements the digest, crate-private monotonic capture timestamp, 30-second freshness checks at issue and consume, SQLite snapshot-digest storage, constant-time action/snapshot comparisons, exact ReadFile path binding, ProposePatch target-digest binding, and fail-closed rejection of RunCommand until a workspace/command-context snapshot exists. Rust Core Tests [run #45367727222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45367727222) passed Ubuntu, Windows, and macOS; Contract Validation [run #45367727547](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45367727547) passed. Both PRs remain draft and are not merged to main or the approval base branch. The implementation is unsigned prototype data binding, not authenticated human approval; issue #82 and independent security review remain open.

Remaining: integrate the independently validated snapshot identity/digest/freshness into the exact approval challenge; define the same-user malware and credential lifecycle model; prototype supported OS authenticators; have Rust verify the signed/attested evidence, nonce, relying-party/application identity, and exact action digest; fail closed when unavailable. Storage limits and replay protection alone do not authenticate a human approval.

## Priority 4 — controlled Rust workspace writes

Relevant work: PRs #22–#24 and the workspace/snapshot work above.

- #22 and #23 validate bounded patch proposals and unified diffs.
- #24 defines the controlled workspace write boundary.
- These are proposal validation/design components, not a production write capability.

Remaining: implement writes through retained handles and platform-specific race-resistant primitives; bind the write target to the approved snapshot and exact patch digest; prevent symlink, reparse-point, hard-link, mount and replacement races; bound bytes/files; define atomicity, rollback/recovery, audit, cancellation and crash behavior. Do not enable writes until priority 3 approval is integrated.

## Priority 5 — Rust authorization and command execution controls

Relevant work: PRs #9–#14 and #91–#99.

- #9 establishes the polyglot architecture proposal; #10–#14 establish the action protocol, Rust policy-core scaffold, path/read prototypes and cross-platform CI.
- #91 documents local storage and IPC security boundaries; #92 defines the sidecar stdio protocol; #93 implements a bounded Rust sidecar that evaluates proposals; #94 adds a TypeScript parent client.
- The sidecar currently evaluates proposals only. Its `allow` decision is not an execution capability and it does not yet authorize production filesystem writes or execute commands.
- #95–#99 inventory TypeScript privileged operations, define the bounded workspace-read request contract, design Rust-owned read acquisition, complete the TS operation inventory, and add a TypeScript direct-API regression gate.

Remaining: make Rust the actual enforcement point for the live operation path, integrate approval and snapshot checks, define command allow/deny policy and executable identity, argument/environment/cwd/output/time bounds, process-tree cancellation and audit, and remove or explicitly constrain TypeScript bypasses. No command execution should be enabled by a policy-only response.

## Priority 6 — Python AI service extraction

No completed extraction is evidenced by the reviewed open PR inventory. This remains pending.

Remaining: inventory Python AI functionality and dependencies; define a versioned, bounded service protocol; isolate model/provider execution; handle secrets, network access, resource limits, timeouts, cancellation, model-output validation, service restart and error propagation; add tests and platform packaging.

## Priority 7 — TypeScript-to-Python/Rust bridges

- PR #94 is a TypeScript-to-Rust stdio transport prototype with handshake, framing, request correlation, deadlines, cancellation and bounded stderr.
- PR #103 extends that handshake with validated optional macOS `F_GETPATH_NOFIRMLINK` and `ATTR_CMNEXT_NOFIRMLINKPATH` capabilities; the TypeScript client exposes them without treating them as authorization grants.
- It is not evidence of complete production integration into the live agent task path.
- No completed TypeScript-to-Python bridge is evidenced in the reviewed PR list.

Remaining: finish Rust bridge integration, design and implement Python service transport, share versioned schemas/conformance fixtures, test startup/restart/timeout/cancellation/crash/backpressure, and package the service/binary for each supported platform.

## Priority 8 — end-to-end security and integration tests

Existing component tests and cross-platform CI are valuable but do not satisfy full integration.

Remaining: test the actual VS Code extension workflow across TS, Rust and Python; exercise approved reads/writes and command decisions with exact snapshot identity; test malicious paths, mount/firmlink boundaries, concurrent replacement, stale approvals, replay, IPC spoofing, malformed/oversized frames, service crashes, cancellation, data disclosure, and upgrade behavior on each supported OS. Add independent security review and record residual risks.

## Priority 9 — packaging and release

Remaining: reproducible builds for supported OS/architectures; Rust and Python runtime packaging; code signing/notarization where required; binary integrity verification; SBOM and provenance; dependency/license review; clean install, upgrade, downgrade and uninstall tests; VS Code extension package validation; release notes, migration guidance, support matrix, and rollback plan.

## Earlier LOCO feature and quality backlog

These items predate the nine security/migration priorities and remain visible in GitHub:
- PR #6 is the open, non-draft consolidation PR for the earlier validated feature stack (quality gates, safe patch preview/approval/rollback, streaming/provider integration, retrieval evaluation). Its description says retrieval-evaluator CI was not confirmed and a manual VS Code Extension Development Host smoke test remained pending.
- PR #7 is the retrieval-evaluation deduplication fix; PR #8 is the workspace path-boundary regression test stack. Both remain open.
- PRs #1–#5 are closed but unmerged. Their work must not be represented as merged into `main` solely because the PRs are closed; PR #6 is the consolidated review path for the feature stack.
- Earlier work includes documentation alignment, TypeScript CI, patch preview/rollback, incremental streaming/provider integration, retrieval evaluation, path-boundary tests, and architecture/security foundations (#1–#14).

These legacy feature items should be reviewed as a separate release/consolidation gate. Do not mix their status with the nine ordered priorities.

## PR and merge policy

- All reviewed security/migration PRs remain open and draft until their stated dependencies, exact-head CI, acceptance criteria, and independent review are complete.
- PR #100's updated exact head `c212b45a15053482473fb8c2e34e6dc5ecb3b3b6` passed all three platforms in run #45335436957.
- PR #102's pinned sandbox test head passed all three platforms in run #45337375932.
- PR #102's no-follow parent-entry metadata probe passed all three platforms but found no distinct pre-open firmlink signal in run #45339440539.
- PR #102's extended bulk no-firmlink path probe, four mapped entries (including `/private`), no-follow symlink semantics, and ordinary-directory controls passed all three platforms in run #45341558203; the result is documented as a candidate observation, not an accepted authorization signal.
- PR #102's deprecated `getdirentriesattr` probe returned `ENOTSUP` on APFS in run #45339809143; the documented `SF_FIRMLINK` path is unavailable on the hosted volume.
- PR #103's exact head passed Ubuntu, Windows, macOS, TypeScript Node 20/22, and contract validation in runs #45338568485, #45338568571, and #45338568507. PR #102's first exact-head run #45335594962 passed all three platforms and its macOS log confirmed the firmlink-path distinction. The rename/replacement regression fixture passed on all three platforms in run #45336024346; macOS logs confirmed the original descriptor tracks the moved name and a new descriptor at the old name identifies the replacement. Concurrent rename stress and sandbox/API compatibility remain open.
- Do not close a PR because a later PR supersedes it unless the code, tests, and dependency relationship have been reviewed and the superseding PR is confirmed to contain the required changes.
- Do not merge a stacked PR out of dependency order. Merge only after the complete stack is validated and reviewed.
- Keep issue #74 and issue #82 open until their acceptance criteria are satisfied.
- Update this roadmap when evidence changes; a design document, prototype, or passing isolated CI job must not be marked as production-complete.

## Latest execution update (2026-11-26)

### Dependency remediation candidate reconciliation

- Live repository check: default branch is `main`. The maintained roadmap on `main` is `docs/PROJECT_ROADMAP.md`; the historical `docs/PROJECT_PROGRESS_TRACKER.md` path is not present on `main`. PR #148 remains an open draft whose branch contains the tracker proposal and README link; do not treat that branch-only file as the current default-branch source of truth.
- PR #171 (`build: isolate VSCE 4.1 packaging toolchain on Node 22`) is open, draft, and mergeable at head `6c10d33d8967428eb1882708d4041e5ee16d824f`. Its description records successful candidate validation, separately audited root and packaging-tool graphs with zero findings, committed generated lockfiles, passing Node 20/22 application compile/Jest/lint checks, VSIX packaging, standard TypeScript CI, and standard npm audit. PR #171 also explicitly records that independent API/dependency review remains outstanding for cross-major glob/minimatch overrides and for the VSCE minimatch override (outside the declared `^10.2.6` range); Node 22-only packaging requires maintainer acceptance. The evidence in the PR description has not been independently reviewed in this execution.
- PR #170's candidate description reports three high Azure/MSAL findings remain in its graph; PR #171 isolates the packaging CLI and is the current strongest candidate. Older PRs #164–#170 remain open/draft candidate experiments unless individually reconciled; do not merge or close them merely because #171 is newer.
- Review query for PR #171 returned no submitted review and no inline review threads. The native filesystem stack PR #112 remains open/draft; review query returned no submitted reviews or inline threads. Thus neither the dependency candidate nor native security stack has independent review approval.
- The historical progress tracker path was not found on `main`; this roadmap is updated as the default-branch status record. The tracker should be consolidated into this file or PR #148 should be reconciled before the project uses a single canonical tracker URL.

### Current queue and decision

1. **Dependency remediation:** PR #171 candidate is validation-positive but not accepted. Next task is independent review of the exact root/tool lockfile diff and each cross-major override, plus explicit decision on Node 22-only packaging. Only after that should the candidate be promoted into production manifests/lockfiles and run through exact-head CI.
2. **Native filesystem security:** Priority 1 and 2 remain partially complete. macOS firmlink entry semantics and the Windows `OBJ_DONT_REPARSE` API-contract caveat remain documented; independent cross-platform security review is outstanding. Do not advance privileged operations or close issue #74 on CI evidence alone.
3. **Approval/security core:** Approval binding and protocol prototypes remain separate from authenticated human approval. Writes, patch application, command execution, sidecar launch as a privileged authority, approval grants, and execution tokens remain disabled until the relevant independent reviews and end-to-end gates pass.
4. **Tracker hygiene:** reconcile PR #148 with this main-branch roadmap, update README to link to the canonical default-branch document, and ensure future status changes are written to this single file. Until the PR is reconciled, use `docs/PROJECT_ROADMAP.md` on `main` as the accessible live roadmap.

**Execution result:** This pass verified the PR #171 state and review gap and updated the main-branch roadmap. No production dependency files were modified, no PRs were merged or closed, and no privileged capability was enabled. The next actionable task is independent dependency/API review; that review cannot be self-assigned or represented as completed by the implementation author.


## Latest execution update (2026-11-30)

### macOS nested System/Data and diagnostic bulk-probe review

- **PR #173 — nested System/Data regression:** exact head `262194542fba081285a1b2ffbdde209c14d2fd65`. Rust Core Tests [#46003225466](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225466) passed on Ubuntu, Windows, and macOS; Contract Validation [#46003225480](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225480) passed. The macOS job ran the native metadata/probe check, prepared the nested APFS fixture, executed the nested APFS boundary test, and cleaned up the fixture. PR #173 remains open/draft and has no submitted review or inline thread.
- **PR #106 — diagnostic C probe review:** reviewed the current branch head `c3f35dae2c628ff795869f7c62f26fb38913de2f`. Earlier fixes already covered exact NUL termination, embedded-NUL rejection, absolute path validation, payload overlap, and the Darwin filename limit. Remaining findings were attrreference/payload alignment, unchecked offset arithmetic, continuing with missing requested returned attributes, and unchecked bulk-record cursor advancement.
- **PR #175 — corrected parser hardening:** applied the correction directly on top of PR #106's current head, preserving its extended evidence output and earlier parser fixes. New head `53d9285c7b1410431c095b786f9e1434473ef6c9`. Rust Core Tests [#46455375665](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46455375665) passed on Ubuntu, macOS, and Windows. The macOS job compiled and executed the C probe with warnings-as-errors, passed the sandbox capability test, and completed the nested APFS fixture and cleanup. Linux bind-mount/distinct-filesystem checks and the Windows NTFS fixture also passed. No Contract Validation run was returned for this C-probe-only diff; it is not marked passed. PR #175 remains open/draft and has no independent review.
- **PR #174 — superseded draft:** an initial correction was created from PR #173's older source snapshot. It did not preserve the latest PR #106 diagnostic parser. The change was reapplied correctly on PR #106 in #175. PR #174 was updated to identify it as superseded; it remains open/draft for the final secondary PR/branch audit and must not be merged.
- The review record is now in [`docs/security/MACOS_DIAGNOSTIC_BULK_PROBE_REVIEW.md`](security/MACOS_DIAGNOSTIC_BULK_PROBE_REVIEW.md). It distinguishes the author's first-pass review from independent security approval and records the exact CI results and residual test gap.

### Live branch and review status

- The live GitHub branch search returned **178 branches** (100 on page one and 78 on page two; a final page check returned zero additional branches, including `main`). This updates the prior 175-branch snapshot.
- **All branches reviewed: NO.** The census is complete for this snapshot, but every branch head, unique commit set, review thread, CI evidence, and final disposition has not been audited. A review of a related PR or a green CI run does not mark a branch fully reviewed. Keep all remaining branches in the existing branch-review backlog.
- PR review checks found no independent review for #173, #106, #107, #110, or #175. PR #112 has a self-authored COMMENTED review/thread only; it is not independent approval. Do not represent the native security stack as independently reviewed.
- The canonical status record on the default branch remains this `docs/PROJECT_ROADMAP.md`. The historical `docs/PROJECT_PROGRESS_TRACKER.md` is still only on the open/draft PR #148 branch, not on `main`; do not direct future work to that branch-only path as if it were the default-branch tracker.

### Remaining acceptance gates and next queue

1. Add a host-independent synthetic C record-fixture harness for the diagnostic parser, covering truncated records, missing required attributes, unaligned attrreferences/payloads, invalid lengths/offsets, overlapping payloads, embedded NULs, and optional/nonzero per-entry errors. The current native workflow compiles/runs against a real macOS host but does not exercise every malformed-record branch deterministically.
2. Keep issue #74 open until the documented Apple `SF_FIRMLINK` behavior and hosted APFS observations are authoritatively reconciled. Do not infer a firmlink authorization signal from `SF_NOUNLINK`, pathname differences, or the system map alone.
3. Obtain an independent native security review of the full #104/#106/#107/#108/#110/#112 dependency stack and the new #175 change. The implementation author's self-review and passing CI do not satisfy this gate.
4. Continue the exact-head review of remaining code-bearing branches using the 178-branch inventory. Mark a branch reviewed only after its unique diff and disposition are verified. Defer branch deletion and superseded-PR closure until the secondary audit confirms all unique work is preserved.

**Execution result:** PR #173's exact-head CI is green; PR #175's corrected diagnostic parser is green on the three-runner Rust Core Tests workflow; the diagnostic review record and this roadmap were updated. PRs remain open/draft. No PR was merged or closed, no branch was deleted, issue #74 remains open, and privileged writes, patch application, command execution, approval grants, and execution tokens remain disabled.


## Native adapter coding-review continuation — 2026-11-30

- Re-read the canonical detailed tracker branch `docs/project-progress-tracker`. Its next ordered adapter review target was PR #104 following the #106 diagnostic probe review.
- Re-reviewed PR #104's exact current head `a52d5b64929c10c3596b45db38ca902ac8f88ecc`, including the complete macOS adapter parser, bulk directory scan, preflight comparison, and synthetic Rust record fixtures.
- The prior cross-field/name-path overlap finding recorded in the tracker is fixed at this head: the name payload is constrained after the complete fixed-field area and before the path payload. Existing checks cover record bounds, required attributes, optional/nonzero per-entry errors, 4-byte attrreference/payload alignment, NUL termination, absolute path form, scan cap, fresh directory file descriptions, and bounded parsing.
- Existing Rust synthetic fixtures cover malformed records for the adapter parser. No new actionable defect was established in this scoped implementation-author re-review. This is not independent security approval.
- Posted the review disposition to [PR #104](https://github.com/Veeresh-11/Loco-Agent/pull/104) and added [`docs/security/MACOS_BULK_ADAPTER_REVIEW.md`](security/MACOS_BULK_ADAPTER_REVIEW.md) to main.
- **Next task:** add deterministic synthetic malformed-record fixtures for the separate C diagnostic parser `scripts/macos-firmlink-record-probe.c`. The Rust adapter's fixture suite does not test the C parser. Target cases include truncation, missing requested attributes, unaligned references/payloads, invalid offsets/lengths, overlap, embedded NULs, and optional/nonzero entry errors. Estimate: 1–2 focused working days. Keep the C probe diagnostic-only and do not treat this test work as resolution of issue #74.
- Tracker branch `docs/project-progress-tracker` was updated in commit `23b05aa342de169ca3f7b60063b37fc6d8d676aa`; PR #148 remains draft/open and the tracker has not been merged into main.
- No PRs were merged or closed and no branches were deleted. Issue #74 and independent native security review remain open gates.


## Synthetic C diagnostic parser fixture implementation — 2026-11-30

- Submitted [PR #176](https://github.com/Veeresh-11/Loco-Agent/pull/176), stacked on PR #175's exact head `53d9285c7b1410431c095b786f9e1434473ef6c9`.
- Added `scripts/macos-firmlink-record-probe-tests.c`, which constructs synthetic attrlist record byte buffers and invokes the actual C diagnostic parser in child processes to assert valid exit and fail-closed exit codes.
- Fixture cases include valid records with and without optional `ATTR_CMN_ERROR`, truncation/declared-length mismatch, missing attributes, nonzero per-entry errors, unaligned references/payloads, negative/oversized references, fixed-field overlap, name/path payload overlap, embedded NULs, relative paths, and missing terminators.
- Updated the Rust Core Tests macOS workflow to compile the harness with `clang -Wall -Wextra -Werror` and execute it before the real-host probe.
- Exact head `0db2f9997ea1741e25cc22c6c5b99911cf9f5600`; no exact-head run was returned at the last poll. macOS compilation and fixture execution are **pending**; no pass is claimed.
- The harness is diagnostic/test-only and does not alter the production Rust adapter or authorization behavior. Issue #74 and the `SF_FIRMLINK` / `SF_NOUNLINK` discrepancy remain unresolved.
- Detailed findings and pending validation are recorded in [`docs/security/MACOS_DIAGNOSTIC_BULK_PROBE_REVIEW.md`](security/MACOS_DIAGNOSTIC_BULK_PROBE_REVIEW.md). The PR #104 adapter re-review is in [`docs/security/MACOS_BULK_ADAPTER_REVIEW.md`](security/MACOS_BULK_ADAPTER_REVIEW.md).
- The detailed tracker branch `docs/project-progress-tracker` was updated in commit `cd642c67e624e3523ff3074ee83449c3f2e68f91`; PR #148 remains open/draft and not merged into main.
- Next: inspect PR #176's exact-head macOS CI and fix any compile/test failures. No PRs were merged or closed; no branches were deleted; independent native security review and issue #74 remain open gates.


### PR #176 fixture correction and exact-head rerun — 2026-11-30

- Initial PR #176 head `0db2f9997ea1741e25cc22c6c5b99911cf9f5600` passed Rust Core Tests [#46463334752](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463334752) across Ubuntu, macOS and Windows. The macOS native step compiled/executed the C fixture harness; the macOS core tests, sandbox check, nested APFS boundary and cleanup also passed.
- Harness source review found that the original negative-offset fixture only produced a positive but unaligned computed address. Corrected it to produce a truly negative computed offset and added an INT32_MAX offset case.
- Current PR #176 head: `8aa16d8ccbeb77c60647c5f6047203536cde6d43`. Exact-head Rust Core Tests [#46463734660](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463734660) is queued; the prior run is not treated as validation for this new head. Contract Validation is not confirmed.
- Tracker branch `docs/project-progress-tracker` updated in commit `2568afd2362072cd9eec911f114560138ac56e44`; PR #148 remains draft/open and not merged.


### PR #176 synthetic fixture review — 2026-11-30

- Reviewed the full fixture harness and workflow change at exact head `8aa16d8ccbeb77c60647c5f6047203536cde6d43`. No false-positive fixture expectation or new diagnostic-parser defect was established in the existing cases.
- The corrected negative computed name offset, `INT32_MAX` name offset, required-attribute omissions, optional/nonzero entry error handling, alignment, payload bounds, overlap, NUL, absolute-path, and terminator fixtures were checked against `dump_record`.
- Follow-up coverage gaps: negative/extreme path references; internally consistent truncation of the optional error/fixed-field area; and the outer multi-record bulk cursor loop, which is not exercised because the harness calls `dump_record` directly. These are test-coverage gaps, not established production defects.
- Exact-head Rust Core Tests [#46463734660](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463734660): Ubuntu and Windows passed; macOS remains queued. No Contract Validation run is confirmed. The earlier green run on the prior head does not validate this corrected head.
- PR #176 remains open/draft. This scoped implementation-author review is not independent security approval. Issue #74 and the full independent review gate remain open; no merge/closure or branch deletion is authorized by this update.


### PR #176 follow-up fixture coverage and cursor review — 2026-11-30

- Expanded the synthetic C fixture suite at PR #176 head `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd` to cover negative/extreme path-reference offsets and oversized path payload length; internally consistent truncation of optional `ATTR_CMN_ERROR` and name-reference fixed fields; and the outer bulk-record cursor path.
- Extracted the existing bounded multi-record loop into `dump_bulk_records`, used by the real `getattrlistbulk` path, and added fixtures for two concatenated valid records, excess count, zero count, undersized record header, and declared record length exceeding remaining bytes.
- Scoped source review found the helper extraction preserves the existing checked header, record-bound, and cursor-advance checks; no new defect was established. Review comment 7285109670 was posted on PR #176.
- Exact-head Rust Core Tests [#46464968337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46464968337) is pending. Previous exact-head run #46463734660 was cancelled after the branch advanced. Contract Validation is not confirmed.
- PR #176 remains open/draft pending exact-head validation and independent native security review. This diagnostic test work does not resolve issue #74 or authorize interpreting `SF_NOUNLINK` as a firmlink signal. No merge/closure or branch deletion is part of this task.


### PR #176 exact-head CI progress — 2026-11-30

Run [#46464968337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46464968337) targets exact head `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd`. Ubuntu has passed core tests and both Linux mount-boundary checks with cleanup. Windows has prepared its NTFS fixture and is running core tests. macOS remains queued, so the native C compile and expanded synthetic harness are not yet validated. Keep the task pending until all three jobs complete; Contract Validation remains unconfirmed.


### PR #176 retry and PR #175 coding review — 2026-11-30

- PR #176 exact-head Rust Core Tests run #46464968337 attempt 1 concluded failure because the macOS job was cancelled; Ubuntu and Windows passed. The cancelled macOS job yielded no logs/step summaries, so this is not a confirmed code failure or a passing native validation. The macOS job was re-run; attempt 2 is queued on the same exact head. Exact-head validation remains pending.
- Reviewed PR #175 C diagnostic parser at head 53d9285c7b1410431c095b786f9e1434473ef6c9. Scoped review covered checked arithmetic, attrreference alignment/ranges, fixed-field layout, required attrs, optional entry errors, NUL/path rules, payload overlap, and bulk cursor handling. No new actionable defect was established; this is implementation-author review, not independent approval. Review comment posted on PR #175.
- PRs #175 and #176 remain draft/open. No merge, close, or branch deletion. Issue #74 and independent native security review remain blockers.

### PR #173 nested System/Data regression coding review — 2026-11-30

- Reviewed PR #173 exact head 262194542fba081285a1b2ffbdde209c14d2fd65, including the test-only nested mapping regression and the production bulk-parser/preflight functions it invokes. No new actionable defect was established in this scoped implementation-author review.
- Exact-head Rust Core Tests #46003225466 passed Ubuntu, Windows, and macOS; Contract Validation #46003225480 passed. The macOS job completed the native probe and nested APFS fixture.
- Review comment #7285719618 and `docs/security/MACOS_BULK_ADAPTER_REVIEW.md` record the result. PR #173 remains draft/open; independent native security review and issue #74 remain blockers.
- PR #176 exact-head run #46464968337 attempt 1 had its macOS job cancelled; attempt 2 was queued, with Ubuntu and Windows passed at the latest poll. Do not mark #176 validated until the macOS retry completes.

### PR #176 exact-head green and PR #106 probe review finding — 2026-12-01

- PR #176 exact-head Rust Core Tests #46464968337 attempt 2 passed Ubuntu, Windows, and macOS. The macOS log confirms strict-warning compilation of the probe and fixture harness, all synthetic fixtures passing, 121 Rust tests passing (1 ignored), sandbox capability check, nested APFS fixture, and cleanup. Contract Validation is not confirmed for this commit.
- PR #106 path-API diagnostic review found the `fgetattrlist` result path reads flags without verifying `ATTR_CMN_FLAGS` in the returned bitmap; posted finding #7298334650. This is diagnostic evidence integrity, not authorization. Fix and regression check required in the descendant probe branch.
- Updated the tracker, bulk adapter review, and firmlink evidence note. Keep PRs draft/open; issue #74 and independent native security review remain blockers.


### PR #176 returned-flags fix and PR #104 scoped review — 2026-12-01

- Fixed the reviewed diagnostic `fgetattrlist` omission in commit `309f46b1551695e2b5b056f26e688818d22e885e`: shared result decoding validates `ATTR_CMN_FLAGS` in the returned bitmap before reading flags and reports `NOT_RETURNED` when absent.
- Added synthetic present/omitted/truncated returned-flags regression cases. Exact-head Rust Core Tests #46560033604 was queued/in progress at update time; do not claim validation until all jobs pass and macOS logs are inspected. Contract Validation is unconfirmed.
- PR #104 scoped review covered the parser's bounds/bitmap/error handling, entry path payload validation, independent directory scan offsets, bounded enumeration, and fail-closed pre-open comparison. No new actionable defect established; comment #7298468572. This is not independent security approval.
- Same-volume nested-firmlink evidence and issue #74's `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy remain unresolved. Keep stack draft/open.


### PR #176 returned-flags fixture CI correction — 2026-12-01

- Run #46560033604 failed at macOS strict compilation of the synthetic C harness due to a literal escaped newline in the test invocation. The diagnostic probe compiled and ran; the fixture harness did not. Ubuntu core tests passed and Windows was cancelled. This is a source compile failure, not an environmental cancellation.
- Corrected the harness entrypoint in commit `a75d3f53b9d580ccebc9ea8528915fcf0f6b573b`. Exact-head CI for this corrected commit was not yet visible; validation remains pending. Do not claim the regression fixtures passed.


### PR #176 returned-bitmap fix exact-head CI green; PR #175 scoped review — 2026-12-01

- Current PR #176 head `c9208be56bc38db2123f8a819391bfbbe310bcc1` passed exact-head Rust Core Tests [#46560402409](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46560402409) on Ubuntu, Windows, and macOS. The macOS strict C compile succeeded; synthetic cases passed for returned flags present, omitted, and truncated; all bulk parser fixtures passed; the native probe ran on macOS 26.7.2 (25G332); nested APFS fixture cleanup completed. Contract Validation is not confirmed for this head.
- PR #175 scoped review at `53d9285c7b1410431c095b786f9e1434473ef6c9` found no new actionable defect across checked reference arithmetic/bounds, returned attrs, per-entry errors, alignment, fixed-field layout, NUL/path rules, payload overlap, and bulk cursor checks. Comment #7298664028 records the review. Implementation-author review only; not independent security approval.
- Issue #74's documented `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy and same-volume nested-firmlink fixture gap remain unresolved. Keep the stack draft/open.


## Continuation checkpoint — 2026-12-04 (Windows filesystem and CI action-pin review)

This checkpoint is synchronized with the detailed tracker on branch `docs/project-progress-tracker` (tracker commit `0bac48c95e210b5cb4acd1ea9e6dfee7799e9c92`). Main remains unchanged by this work; no implementation branch has been merged.

### Windows filesystem admission — PR #67
- Current head: `2ddfcaba9cea4a4210c141553c8b30b709c431f9`; PR remains open/draft.
- Exact-head Rust Core Tests [#47327250513](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47327250513) and Contract Validation [#47327250869](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47327250869) passed.
- The security finding remains open: `GetVolumeInformationW` queries the volume-GUID path before `CreateFileW` obtains the retained root handle. The NTFS allowlist decision therefore is not bound to the actual opened volume handle/instance. Query-failure, malformed-output, unsupported-filesystem and identity-mismatch tests are missing. Follow-up comment #7414845668 records this at the current head.
- Keep NTFS as the only admitted Windows filesystem and keep PR #67 draft/open until the identity binding is corrected and tested.

### macOS APFS nested mount cleanup — PR #69
- Current head `b9159e4f41f4338c0386022f293743e41b45c94a`, draft/open.
- Re-review confirms the cleanup step can mask a failed detach, remove/attempt to remove the backing image while still mounted, and exit successfully. Follow-up comment #7414862612 records the issue.
- Required: track partial setup, fail on detach errors, re-check mount state, preserve the image and fail nonzero if still mounted, and remove files only after confirmed detach.

### Windows real secondary-volume test — PR #70
- Head `f07175b81f7e6c0526f08c829adb18b6db22dc43`; exact-head Rust Core Tests [#45186946850](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946850) and Contract Validation [#45186946764](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45186946764) passed.
- Windows CI created a secondary NTFS VHDX mounted below the workspace, executed the dedicated test, verified that capture fails closed across the volume boundary, and detached the fixture. This is evidence for the tested hosted NTFS runner only; it does not expand the filesystem allowlist.
- The scoped review was already recorded in comment #7410934595. PR remains draft/open pending independent security review and integration gates.

### Immutable action-pin validator — PRs #144 and #145
- PR #144 head `bfcac60fac94875c3c369c585ecc6980ae3a4855` adds a pre-build action-pin validator but fails exact-head run [#45589370471](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45589370471): the validator reads the workflow file before repository checkout, causing `FileNotFoundError`. Review comment #7414929493 records the failure and a separate parser robustness issue.
- PR #145 descendant head `e439dd86ae40aed01cf348bc32bc051bef7a74f6` adds pinned bootstrap checkout with `persist-credentials: false` and disables credential persistence in build/package checkouts. Exact-head run [#45590338482](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45590338482) passed the validator, all four native builds, packaging and archive checks.
- The validator's line-oriented regex is not a YAML parser and may miss quoted `uses` keys or flow-style step mappings. Harden with YAML-aware validation or reject noncanonical syntax and add regression fixtures. The validator is a regression control, not an independent trust boundary, because the same PR can alter its implementation.

### Repository-wide review status
- Live branch census: **180 unique branch names** (100 + 80 across two API pages).
- Detailed tracker accounting: **46 product branches reviewed / 133 product branches pending / 1 tracker branch**. **All branches reviewed: NO.**
- Independent native/security review is still outstanding. No PRs were merged/closed and no branches deleted. Workspace writes, patch application, command execution and approval grants remain disabled.

### Next review task
Reconfirm and review the next pending branch `ci/lock-authority-cargo-dependencies` at recorded head `33ca68877f087fded146f814c33dc56ded80a550`; inspect the current head and its unique delta before recording review status. Continue the secondary branch audit and final dependency-order integration only after security findings and independent review are complete.


## Repository review continuation — 2026-12-06 (current branch census and Cargo lock review)

### Canonical tracker and repository state
- Reconfirmed the repository default branch is `main`. The current canonical status document is `docs/PROJECT_ROADMAP.md` on `main`; `docs/PROJECT_PROGRESS_TRACKER.md` remains on the historical open/draft PR #148 branch and is not the live default-branch tracker. Use this roadmap for current status until PR #148's unique material and README changes are reconciled.
- Refreshed the GitHub branch listing: **193 unique branches** (100 on page 1 and 93 on page 2). This replaces the prior 180-branch census.
- **All branches reviewed: NO.** The existing detailed register last accounted for 46 product branches reviewed, 133 product branches pending, and one tracker branch at the 180-branch census. The six additional branches must be enumerated into the pending queue and reviewed at their exact current SHAs; the full 193-head audit has not been completed. Branch enumeration, PR coverage, and green CI are not equivalent to current-head code review.
- The canonical branch listing has no extra page beyond page 2 for this snapshot. The 193 count is a point-in-time census and must be refreshed before any branch deletion or final cleanup.

### Next ordered branch review — PR #153 Cargo lockfile
- Reviewed PR #153 branch `ci/lock-authority-cargo-dependencies` at current head `823fd21c1ca59579c847720b91e5fa4c00fc6f5f`; PR remains open/draft.
- Scoped diff: adds `core/loco-core/Cargo.lock` (Cargo lockfile format v4, 59 package records with registry checksums and target-specific dependencies), and changes the native release executable build to `cargo build --locked` using Rust 1.100.0 inherited from its base.
- No concrete lockfile placement/checksum defect was identified. The lockfile is adjacent to `core/loco-core/Cargo.toml`; the manifest-path build resolves it. Scope limitation: the `--locked` flag is applied to this release build command only; this does not prove every Cargo command elsewhere in CI uses locked resolution.
- Historical exact-head CI cited on PR #153 passed: Contract Validation #45595708190; Rust Core Tests #45595708243 (nine configured targets); Authority Native Artifact Builds #45595708957 (four native targets, VSIX packaging and archive-member checks). PR-event trusted-main attestation was skipped as expected. These runs validate the historical code head, not the now-current reconciled stack.
- **Blocking ancestry/action-validator finding:** current compare of `ci/pin-rust-toolchain-version` to `ci/lock-authority-cargo-dependencies` is diverged **7 ahead / 1 behind**, merge base `d2a574aaf3446a092c2106a082cbf166ea6c963a`. PR #153 still carries the older line-oriented action-reference validator and does not include the current YAML-aware recursive validator and fixtures present in PR #187. Therefore its old CI cannot be treated as validation of the current action-validator stack. Do not merge #153 as-is.
- Required next work: create a clean descendant of current PR #187, port only the Cargo.lock and `cargo build --locked` change, preserve immutable action SHAs, YAML-aware validation, `persist-credentials: false`, and the Rust 1.100.0 pin; then rerun exact-head Contract Validation, all four native builds, VSIX packaging/archive checks, and the nine-target Rust Core Tests. Keep PR #153 open/draft until reconciled and independently reviewed.
- This is an implementation-author first-pass review, not independent security approval. Trusted-main attestations, verifier/consumer validation, pinned runner/SDK inputs and full build hermeticity remain separate gates.

### Updated execution queue
1. Reconcile Cargo lockfile work onto the current YAML-aware action-validator/compiler-pin stack (new clean descendant of #187); require exact-head CI before accepting.
2. Review the remaining current-head branches in dependency order, prioritizing unreviewed code-bearing security branches over documentation-only branches. Add the six net-new branches to the existing pending inventory after mapping their PRs and unique commit deltas.
3. Obtain independent native/security and dependency review; self-review and CI are not substitutes.
4. Keep privileged sidecar launch, workspace writes, patch application, command execution, approval grants and execution tokens disabled until their independent acceptance gates pass.
5. After implementation and reviews finish, perform the planned secondary audit across all open PRs and 193+ branch heads; only then merge in dependency order, close superseded PRs and delete branches whose unique work is proven preserved.

**Execution result:** The branch census and PR #153 review were completed and recorded. No source files or production dependencies were changed; no PRs were merged or closed; no branches were deleted; no privileged capabilities were enabled.


## Repository-wide coding review continuation — 2026-12-06 (PR #153 reconciliation, PR #191 and PR #184)

### Corrected execution status — Cargo lockfile reconciliation
- The prior checkpoint said the next task was to port PR #153's Cargo.lock and `cargo build --locked` change onto PR #187. Rechecked live PR #187 and found that this reconciliation has **already been implemented** on PR #187's current branch `ci/pin-rust-toolchain-version-reconciled`, head `7be871ccaf5995515ad3efbf071f43c33321f9f6`.
- At that exact head, `core/loco-core/Cargo.lock` exists (Cargo format v4, 59 package entries) and the authority workflow uses `cargo build --locked --release`, Rust 1.100.0, the YAML-aware Ruby validator, regression fixtures, immutable action SHAs, and `persist-credentials: false` on all three checkout steps.
- Exact-head CI for PR #187 head `7be871ccaf5995515ad3efbf071f43c33321f9f6`: Contract Validation [#47500729564](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47500729564) passed; Rust Core Tests [#47500729500](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47500729500) passed; Authority Native Artifact Builds [#47500729541](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47500729541) passed. These are PR validation results; trusted-main attestation is not established by a PR event.
- **Disposition:** do not create another Cargo-lock implementation branch. PR #153 is now a superseded source of the lockfile change; PR #187 is the reconciled integration candidate. Keep #153 open/draft until the final secondary audit confirms all unique changes are represented, then close it as superseded if no unique delta remains. PR #187 remains draft pending independent review and release/provenance gates.

### Current-head code review — PR #191 Windows SDK probe push trigger
- Reviewed PR #191 at head `e167e1395b5feb541c81f341a64c3b02b04bf799`, base `test/macos-15-firmlink-matrix` at `fac19f4c2aaef0bfd5e570dd3b93ff741760db61`; compare is 2 ahead / 0 behind with merge base equal to declared base.
- The workflow diff adds `scripts/windows-*.c` to `.github/workflows/rust-core-tests.yml` under `push.paths`, matching the existing `pull_request.paths` entry. The audit document records the missed push trigger. No production code or ABI behavior changes.
- Exact-head Rust Core Tests [#47603965534](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47603965534) passed all 9 jobs: Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, macOS 15 arm64/Intel, and macOS 26 arm64/Intel.
- **Important validation limit:** a pull-request event does not exercise the `push` event filter. The push-only trigger must still be verified after integration by pushing a change limited to `scripts/windows-*.c` to `main`. No formal review submissions or inline threads existed before this author-associated review; comment #7451861508 records the scoped review. Keep PR #191 draft pending post-integration trigger verification and independent review.

### Current-head code review — PR #184 Windows OBJ_DONT_REPARSE positive controls
- Reviewed current code head `b755cda86acdd74b870f55391904fe3fe1d1487b`, including the 47-line source delta in `core/loco-core/src/windows_root_handle.rs` and the associated audit-document update.
- The test now requires unflagged final and intermediate junction opens to succeed; the intermediate open must read the outside sentinel. Flagged final/intermediate opens must return exactly `STATUS_REPARSE_POINT_ENCOUNTERED` and no handle. Ordinary directory/file positive controls remain, and the fixture validates the junction through the Win32 path API before interpreting NTSTATUS.
- No blocking defect found in this scoped test-only change. Production acquisition/authorization behavior is unchanged. Review comment #7451865259 records the disposition.
- No workflow runs were returned for the current code head. Earlier nine-job Rust Core Tests and Contract Validation belong to older source heads and are not current-head validation. Current branch comparison is 10 ahead / 1 behind, merge base `5c4de73f0e7aac4150025e9a6f1b0dfd343f97d0`; ancestry and mergeability must be reconciled. No independent approval is present.
- **Disposition:** scoped code review completed; exact-head CI, ancestry reconciliation and independent Windows-native security review remain pending. Keep PR #184 draft/open.

### Current branch inventory and coding-review register — refreshed 2026-12-06

- Fresh GitHub REST census: **193 unique branch heads** (page 1: 100; page 2: 93; page 3: empty).
- Refreshed pull-request census: **189 PR records** across open and closed states. **187 branch heads** match at least one PR head; **6 branches** have no matching PR head in this census.
- Unmatched branches (including `main`): `design/authority-approval-issue-consume-contract`, `feat/macos-bulk-firmlink-preflight-rebase`, `fix/typescript-sidecar-ci-scope`, `impl/authority-approval-protocol-v21-rebased`, `main`, `security/approval-snapshot-binding`. These may be stacked bases, rebased/historical work, or unassociated branches; do not delete without ancestry and unique-delta review.
- **All branches reviewed: NO.** The census is inventory/mapping, not code review. PR association, a historical review, or green CI does not count as review of the exact current branch SHA. The branch heads still require per-head diff/ancestry/CI/review reconciliation. The 193-branch inventory is not a completed review count.
- Branches with a PR-head match (187): `architecture/action-contracts`, `architecture/polyglot-foundation`, `build/authority-native-artifact-matrix`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `ci/rust-core-tests`, `ci/ubuntu-version-matrix`, `ci/vsix-package-boundary`, `consolidation/validated-feature-stack`, `contract/workspace-read-request-v1`, `design/approval-snapshot-binding-v1`, `design/authenticated-approval-boundary`, `design/authority-approval-binding-v1`, `design/authority-workspace-protocol-v1`, `design/rust-authority-snapshot-integration`, `design/rust-handle-relative-write-commit-v1`, `design/rust-sidecar-stdio-protocol`, `design/secure-workspace-read-acquisition`, `docs/accurate-capabilities-and-limitations`, `docs/authority-attestation-verification-readiness`, `docs/authority-runtime-verification-contract`, `docs/complete-typescript-operation-inventory`, `docs/local-storage-ipc-security-boundary`, `docs/macos-firmlink-xnu-security-audit`, `docs/macos-volume-boundary-validation`, `docs/native-filesystem-roadmap-status-2026-11-24`, `docs/project-progress-tracker`, `docs/protocol-v2-production-integration-gap`, `docs/reconcile-project-roadmap-2026-11-24`, `docs/release-status-readme-accuracy`, `docs/roadmap-snapshot-approval-status-2026-11-24`, `docs/tracker-mainline-reconciliation`, `docs/typescript-privileged-operation-inventory`, `docs/update-authority-roadmap-stages`, `docs/windows-nt-ffi-sdk-audit`, `feat/macos-bulk-firmlink-preflight`, `feat/macos-firmlink-runtime-capability`, `feat/real-streaming-provider-tests`, `feat/retrieval-evaluation-baseline`, `feat/rust-sidecar-stdio-server`, `feat/safe-patch-preview-rollback`, `feat/typescript-rust-sidecar-client`, `fix/audit-event-contract-parity`, `fix/authority-action-pin-validation-checkout`, `fix/canonical-proposal-id-validation`, `fix/linux-snapshot-exact-read-length`, `fix/macos-diagnostic-probe-record-bounds`, `fix/macos-diagnostic-probe-record-bounds-v2`, `fix/native-filesystem-fixture-cleanup`, `fix/native-filesystem-fixture-teardown-verification`, `fix/retrieval-evaluation-dedup`, `fix/rust-authority-duplicate-json-key-rejection`, `fix/security-decision-required-message`, `fix/typescript-portable-path-c1-controls`, `fix/typescript-sidecar-proposal-binding-and-json-duplicates`, `fix/v2-relative-path-byte-limit`, `fix/windows-ffi-abi-push-trigger`, `hardening-path-boundary-tests`, `impl/authority-approval-protocol-v21`, `impl/authority-approval-registration-binding`, `impl/authority-protocol-v2-dtos`, `impl/authority-protocol-v2-session-state`, `impl/typescript-authority-protocol-v2-client`, `integration/approval-retention-reconciled`, `integration/approval-sqlite-bounds-reconciled`, `integration/snapshot-approval-native-stack`, `investigate/macos-apfs-volume-identity`, `investigate/macos-fcntl-nofirmlink`, `investigate/macos-firmlink-native-records`, `investigate/macos-stat-firmlink-flags`, `security/action-approval-binding`, `security/approval-monotonic-deadlines`, `security/approval-store-concurrent-consumption`, `security/approval-store-input-bounds`, `security/audit-event-contract-validation`, `security/authority-build-provenance-attestations`, `security/azure-identity-4131-msal51-node20-candidate`, `security/azure-identity-4141-msal71-candidate`, `security/azure-msal-uuid-remediation`, `security/azure-node20-compatible-candidate`, `security/bound-approval-challenge-cache`, `security/bounded-filesystem-ops`, `security/brace-expansion-node20-candidate`, `security/canonical-action-digest-v1`, `security/controlled-write-design`, `security/cross-language-contract-verification`, `security/fifo-snapshot-rejection-test`, `security/glob-minimatch-node20-candidate`, `security/invalidate-approval-challenges-on-restart`, `security/isolate-vsce-node22-toolchain`, `security/linux-intermediate-directory-race-tests`, `security/linux-no-mount-crossing`, `security/linux-openat2-acquisition-design`, `security/linux-openat2-snapshot-adapter`, `security/linux-root-handle-acquisition`, `security/linux-snapshot-adversarial-tests`, `security/macos-apfs-filesystem-admission`, `security/macos-firmlink-volume-identity`, `security/macos-handle-snapshot-adapter`, `security/msal-uuid-11-node20-candidate`, `security/native-filesystem-api-review`, `security/native-workspace-adapter-factory-v1`, `security/nonblocking-snapshot-open`, `security/npm-audit-report`, `security/npm-lockfile-reconciliation`, `security/npm-semver-remediation`, `security/patch-proposal-validation`, `security/persistent-approval-replay-store`, `security/persistent-approval-retention`, `security/platform-authenticator-review`, `security/portable-invalid-character-tests`, `security/portable-snapshot-path-hardening`, `security/random-approval-challenge-nonce`, `security/reject-hardlinked-snapshot-targets`, `security/remove-unused-uuid`, `security/rust-audit-event-dto`, `security/rust-core-policy-prototype`, `security/rust-owned-approval-clock`, `security/rust-workspace-path-validation`, `security/rust-workspace-registry-v1`, `security/security-decision-contract-alignment`, `security/semver-safe-audit-remediation`, `security/semver-safe-transitive-audit-remediation`, `security/shared-portable-path-validator`, `security/snapshot-adapter-request-integration`, `security/snapshot-bound-approval-store-v1`, `security/snapshot-capture-request`, `security/snapshot-capture-trust-boundary-audit`, `security/snapshot-contract-builder`, `security/snapshot-identity-captured-length`, `security/snapshot-mutation-detection`, `security/snapshot-mutation-detection-tests`, `security/snapshot-payload-validation`, `security/snapshot-rename-race-assert-success`, `security/snapshot-rename-race-tests`, `security/sqlite-storage-bounds`, `security/strict-unified-diff-validation`, `security/typescript-eslint-v7-remediation`, `security/typescript-eslint-v8-remediation`, `security/typescript-operation-regression-gate`, `security/windows-bounded-file-snapshot`, `security/windows-ffi-x64-abi`, `security/windows-file-id-info`, `security/windows-native-root-prototype`, `security/windows-ntfs-allowlist`, `security/windows-path-validation-cases`, `security/windows-root-handle-acquisition-gate`, `security/windows-root-handle-proof`, `security/windows-snapshot-acquisition-design`, `security/windows-superscript-device-names`, `security/workspace-snapshot-adapter-contract`, `security/workspace-snapshot-adapter-research`, `security/workspace-snapshot-contract-v1`, `test/authority-artifact-verification-contract`, `test/authority-v2-adversarial-handler`, `test/canonical-action-digest-edge-vectors`, `test/linux-bind-mounted-workspace-root`, `test/linux-distinct-filesystem-mount-boundary`, `test/linux-real-bind-mount-boundary`, `test/linux-tmpfs-mount-boundary`, `test/linux-tmpfs-workspace-root`, `test/macos-15-firmlink-matrix`, `test/macos-26-intel-firmlink-matrix`, `test/macos-bulk-record-parser-hardening`, `test/macos-bulk-record-parser-hardening-v2`, `test/macos-diagnostic-c-record-fixtures`, `test/macos-firmlink-extended-bulk-evidence`, `test/macos-firmlink-volume-boundary`, `test/macos-intermediate-directory-swap-race`, `test/macos-nested-apfs-mount-boundary`, `test/macos-nested-firmlink-preflight`, `test/macos-nested-system-data-mappings`, `test/macos-openat-resolve-beneath-firmlink`, `test/windows-final-file-mutation-race`, `test/windows-intermediate-reparse-race`, `test/windows-junction-race-retry`, `test/windows-obj-dont-reparse-runtime-probe`, `test/windows-preexisting-share-conflict`, `test/windows-real-volume-mountpoint`, `test/windows-sdk-abi-probe`, `test/windows-symlink-reparse-coverage`, `test/windows-volume-mountpoint-coverage`.
- The census records the branch names and exact current head SHAs from GitHub at the time of refresh; refresh again before branch cleanup or final secondary audit.
- Branch inventory mapping includes branches associated with closed PRs and branches that are PR bases; matching does not imply a PR is active or that its unique diff is accepted.

### PR #181 current-head scoped review — 2026-12-06

- Reviewed PR #181, `fix/audit-event-contract-parity`, at exact current head `1a15bd9e31ddb18856d7c6c4ed340fa94a6101c8`; current PR diff contains five files: Contract Validation workflow, audit-event JSON Schema, Python schema tests, Rust audit-event DTO/validator, and `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- Rechecked Serde strict unknown-field rejection, uppercase RFC3339 T/Z profile parity, calendar/date and timestamp-length checks, non-whitespace identifiers, Unicode character-count limits, detail property/value bounds, explicit-null optional fields, reason-code and digest constraints, and matching Rust/Python regression coverage. **No new confirmed defect found in this scoped diff.**
- Exact-head workflow lookup returned **no GitHub Actions runs** for `1a15bd9e31ddb18856d7c6c4ed340fa94a6101c8`. Older green runs predate the final code/schema changes and do not validate this head; exact-head Rust Core Tests and Contract Validation remain required.
- Compare against declared parent `build/authority-native-artifact-matrix`: **22 ahead / 4 behind**, merge base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`; live parent head is `d5133c1e58e54982173035c223a993d6eab8b09f`. GitHub reports `mergeable=false`; parent-stack ancestry must be reconciled before integration.
- Review comment: [PR #181 scoped current-head review](https://github.com/Veeresh-11/Loco-Agent/pull/181#issuecomment-7451981318). No independent review approval is present. Keep PR #181 draft/open pending exact-head CI, ancestry reconciliation and independent security review.
- Timestamp validation remains syntax/calendar validation only, not trusted time or chronology. The audit DTO/schema do not redact sensitive `details` values.

### Updated coding-review queue

1. **PR #179** — canonical proposal-ID validation parity across Rust and TypeScript.
2. PR #178 — duplicate JSON-key rejection in Rust authority frames.
3. PR #177 — sidecar decision binding and duplicate JSON handling.
4. PR #182 — canonical action digest edge vectors.
5. PR #183 — required security-decision message.
6. Continue remaining current-head branch reviews from the refreshed 193-branch inventory; prioritize unresolved native filesystem, approval and sidecar security boundaries.
7. Obtain independent native/security and dependency reviews separately; complete parent-stack integration and secondary audit before any cleanup.

**Execution result:** PR #181 received a scoped current-head source/schema/workflow review and no new confirmed defect was found. Exact-head CI is absent, mergeability is false due to a 22-ahead/4-behind parent divergence, and independent review remains outstanding. The branch inventory has been refreshed from GitHub: 193 branches, 187 PR-head matches and 6 unmatched branches. **All branches reviewed: NO.** No PR was merged/closed, no branch was deleted, and no privileged capability was enabled.

## Next coding review completed — PR #185 fixture teardown hardening (2026-12-06)

- Reviewed PR #185 at exact head `ad5d077fc0b8827c55ea69a29dcb6a0da888e108`, including `.github/workflows/rust-core-tests.yml`, `scripts/mount-state-query.sh`, `scripts/test-mount-state-query.sh`, and the support/CI evidence documents.
- Linux helper semantics: `mountpoint -q` status 0 means mounted; util-linux status 32 means confirmed not-mounted; other statuses propagate as errors. Cleanup rechecks after unmount and refuses to remove fixture paths unless the second query confirms unmounted.
- macOS helper captures `mount` output through a checked command substitution; a failed query aborts before workspace or sparse-image deletion. Cleanup rechecks the mount table after detach.
- Regression harness covers Linux statuses 0, 32, 1 and 127, and macOS successful mount output plus failure statuses 1 and 127. The Rust Core Tests workflow runs this harness on Linux.
- Exact-head Rust Core Tests [#47526693077](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47526693077) passed all 9 jobs. Step-level evidence: query regression and Linux bind/tmpfs/distinct-filesystem fixture teardown passed on Ubuntu 22.04/24.04/26.04; APFS detach checks passed on macOS 15/26 arm64/Intel; NTFS cleanup passed on Windows Server 2022/2025.
- Compare against declared base `test/macos-15-firmlink-matrix` is 9 ahead / 0 behind, merge base equals base; GitHub reports mergeable=true. Review comment #7451873613 records the scoped result.
- No blocking defect found in this CI-fixture-only diff. The two earlier inline findings are outdated because the conditional query logic was replaced by the checked helper. They are not current code defects, though the threads remain marked unresolved/outdated in GitHub.
- This is author-associated first-pass review, not independent native security approval. PR #185 remains draft/open pending independent review and integration; no production filesystem authorization behavior changed.

### Updated coding-review queue
1. PR #181 — audit-event Rust/schema parity and validation bounds.
2. PR #179 — canonical proposal-ID validation parity across Rust and TypeScript.
3. PR #178 — duplicate JSON-key rejection in Rust authority frames.
4. PR #177 — sidecar decision binding and duplicate JSON handling.
5. PR #182 — canonical action digest edge vectors.
6. PR #183 — required security-decision message.
7. Continue the 193-branch current-head review register; obtain independent reviews separately; perform secondary audit before cleanup.

**Execution result:** PR #185 received an exact-head source/workflow review and its nine-job CI was verified green. Review result and next queue were added to this roadmap. No PR was merged/closed, no branch deleted, and no production capability was enabled.
