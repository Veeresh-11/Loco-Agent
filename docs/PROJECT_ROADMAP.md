# LOCO Agent — consolidated project roadmap

**Status date:** 2026-11-25  
**Source of truth:** The user-prioritized sequence confirmed in the project conversation, reconciled against the repository's open issues, PR descriptions, exact-head CI evidence, and the implementation limitations recorded in the security documentation.

This roadmap preserves the requested order. Work on a later priority may exist as a design, contract, or isolated prototype, but that does not make the priority complete. A task is complete only when its acceptance criteria, integration, tests, security review, and release gates are satisfied.

## Ordered priorities

| Priority | Task | Status | Exit condition |
|---:|---|---|---|
| 1 | Find and validate reliable macOS firmlink detection | **Partially complete — bulk preflight and descriptor-identity guard tested on macOS 15/26 arm64 + Intel; Apple flag discrepancy and independent review remain** | Authoritative supported firmlink-entry semantics; deterministic native denial on every claimed configuration; exact OS/API evidence; independent security review |
| 2 | Complete native filesystem API review | **Partially complete — Linux tmpfs and bind-mounted roots, descendant mount rejection, Windows SDK ABI and OBJ_DONT_REPARSE runtime behavior, and macOS 15/26 firmlink matrix tested on named hosted builds; API-contract caveats and independent review remain** | Finish Linux/macOS/Windows API and filesystem/version matrix, race semantics, unsupported cases, and documented fail-closed decisions |
| 3 | Integrate approval with snapshot identity and freshness | **Partially complete — snapshot-bound approval prototype carried on the native stack in draft PR #128; platform authenticator, same-user threat model, independent review, and end-to-end authorization gates remain** | Approval binds exact action + snapshot digest/identity/freshness; replay-safe authenticated approval; Rust independently verifies before use |
| 4 | Implement controlled Rust workspace writes | **Pending** | Handle-relative, race-resistant write/replace operations with bounded patch validation, authorization, authenticated approval, audit, rollback/recovery and adversarial tests |
| 5 | Complete Rust authorization and command execution controls | **Pending** | Rust is the enforcing authority for live operations; explicit command policy, executable identity/argument/environment/cwd bounds, cancellation/timeouts/output limits and no TS bypass |
| 6 | Extract Python AI service | **Pending** | Defined service boundary/protocol, isolated Python service, bounded IPC/lifecycle, tests and packaging; no implicit trust of model output |
| 7 | Build TypeScript-to-Python/Rust bridges | **Partially complete — protocol v2 Rust sidecar handlers and TypeScript client implemented in open draft PRs #135/#136; exact-head CI passed** | Production-path integration, versioned conformance fixtures, lifecycle/error/cancellation tests in the live agent flow, packaged binaries/services |
| 8 | End-to-end security and integration tests | **Partially complete — component and adversarial stdio lifecycle tests in draft PR #137; exact-head Rust matrix and contract validation passed** | Full VS Code-to-TS-to-Rust/Python workflows, approval/write/command integration, regression and independent security review |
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
- **Authority registration/capture sequence (user-prioritized staged plan, 2026-11-25):**

| Stage | Current status | Evidence / remaining gate |
|---|---|---|
| Snapshot-bound approval prototype | **PR #128 — draft** | Prototype ported to the native stack; not production approval and not merged |
| Authority trust-boundary design | **PR #129 — draft** | Design documents Rust-owned acquisition and approval boundaries; not production integration |
| Process-local workspace registry | **PR #130 — CI green; draft** | Registry owns native adapters behind unpredictable process-local handles; still unmerged |
| Native adapter factory and registration | **PR #131 — draft; previously validated** | Factory and registry entry point implemented; retain exact-platform scope and independent review as gates |
| Versioned authority registration/capture protocol | **PR #132 design, PR #133 DTOs, PR #135 Rust handlers, PR #136 TypeScript client — all current exact-head CI green** | PR #137 adds direct adversarial stdio lifecycle tests; its latest nine-platform Rust matrix and contract validation passed. All remain open draft; production workflow integration and independent review remain |
| Approval issue/consume integration | **Pending** | Wire only after v2 registration/capture is implemented and verified; recapture fresh snapshot inside Rust immediately before issue/consume |
| Adversarial lifecycle and replay tests | **Partially complete — PR #137 draft** | Direct handler tests cover duplicate IDs, strict DTOs, cross-version rejection, repeated hello, EOF cleanup, oversized frames, retained-handle release and path-free registration errors; approval replay/expiry/stale-snapshot tests remain pending |
| Independent security review | **Pending / required gate** | Independent review before any privileged executor capability is considered |

The staged sequence has reached the v2 Rust handler and TypeScript client prototypes, with direct adversarial stdio lifecycle coverage. Next, complete cross-layer contract and lifecycle review, integrate fresh snapshot-bound approval only after the native capture trust boundary is independently reviewed, and keep writes/patches/commands disabled. Keep file writes, patch application, and command execution disabled throughout this sequence. A registry, capture acknowledgement, or policy `allow` is not human authentication or execution authority.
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
- **All branches reviewed: NO.** This inventory is a branch/PR mapping, not completed code review. Each branch still requires review against its exact current SHA, including unique diff, ancestry, CI and existing review state. PR association, historical review, or green CI does not count as current-head review.
- Exact branch-head register (branch, current SHA, matching PR number(s); unmatched branches are explicitly marked):
- `architecture/action-contracts` — `9ed6d8d4d5114d955c776cacf36edbd49334ebf0` — PR #10
- `architecture/polyglot-foundation` — `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8` — PR #9
- `build/authority-native-artifact-matrix` — `d5133c1e58e54982173035c223a993d6eab8b09f` — PR #140
- `ci/automated-quality-gates` — `a86ab0488cda6d67fae63e6a3c881bbef4e97936` — PR #2
- `ci/enforce-immutable-authority-action-pins` — `bfcac60fac94875c3c369c585ecc6980ae3a4855` — PR #144
- `ci/lock-authority-cargo-dependencies` — `823fd21c1ca59579c847720b91e5fa4c00fc6f5f` — PR #153
- `ci/native-filesystem-platform-matrix` — `480ac803f27096606724b09a6cb49918a32ca53e` — PR #113
- `ci/pin-authority-workflow-actions` — `5385c688eb3abd14a39a61425b56d51de48bbc4d` — PR #143
- `ci/pin-rust-toolchain-version` — `650092221dce59a3012e6eb766573b6ad5d52e26` — PR #152
- `ci/pin-rust-toolchain-version-reconciled` — `7be871ccaf5995515ad3efbf071f43c33321f9f6` — PR #187
- `ci/rust-core-tests` — `3df285889d0cb4215c614fd13bf60d69314bac76` — PR #14
- `ci/ubuntu-version-matrix` — `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef` — PR #115
- `ci/vsix-package-boundary` — `e55f4ccb47b6d9ec08816f28d8f455fd6ee8a19c` — PR #154
- `consolidation/validated-feature-stack` — `f52649e2a0338193b69bb493fa4bd2fc0c5853c3` — PR #6
- `contract/workspace-read-request-v1` — `22f1afa86f76e5eb57e2c3591b7b1c8244943c01` — PR #96
- `design/approval-snapshot-binding-v1` — `b685ce55cbb59d6da3e215ab00f30af63ac5e703` — PR #124 (scoped documentation review refreshed 2026-12-10; exact-head docs-only, no CI; base compare 2 ahead/8 behind and main compare 286 ahead/143 behind, both diverged; ancestry, vectors, implementation tests and independent review pending)
- `design/authenticated-approval-boundary` — `10102fa6bca5eedd92839f098e921dadd57ab210` — PR #81
- `design/authority-approval-binding-v1` — `bd72f94cf00fea272e1df9987cf60849969e30e5` — PR #149
- `design/authority-approval-issue-consume-contract` — `25c15b442f1afa2994caed2039b7735a5cff9bfa` — no matching PR head
- `design/authority-workspace-protocol-v1` — `a5e3cc4ffd3342bf71bb1ca9e8a1bfc4a2293a22` — PR #132
- `design/rust-authority-snapshot-integration` — `17ab28990bda36fd223cecf7e543ddd40bd1251b` — PR #129
- `design/rust-handle-relative-write-commit-v1` — `2fa53fb7e11c0178262c806368882dbdc30a201b` — PR #188
- `design/rust-sidecar-stdio-protocol` — `4040958a9744d67799cceeacd12bd57ff410e0e6` — PR #92
- `design/secure-workspace-read-acquisition` — `4acbee29e26fc93896c9f74c6adffe89f4c555cc` — PR #97
- `docs/accurate-capabilities-and-limitations` — `bd561a604a29aa52f5fca8c938419ba683c20d74` — PR #1
- `docs/authority-attestation-verification-readiness` — `71523ae58a98a8faf168094b38ab98cd8fefee68` — PR #146
- `docs/authority-runtime-verification-contract` — `71e64e8ce84da231c0222b20fca987d30b6543d1` — PR #142
- `docs/complete-typescript-operation-inventory` — `54344f0bb7b9a18c91b26d87c5835ff7b5502ef3` — PR #98
- `docs/local-storage-ipc-security-boundary` — `621ebcdc346f77048a3c8a76a89738ec833006a1` — PR #91
- `docs/macos-firmlink-xnu-security-audit` — `eac0b15c7aec023f4240aaed18ca2f1ea194019a` — PR #109
- `docs/macos-volume-boundary-validation` — `f33e6bcf9a5f7bc17625afec2544b25c1e82ce73` — PR #78
- `docs/native-filesystem-roadmap-status-2026-11-24` — `c28d09b5671952889b1a376c5c1606b3379d4b34` — PR #123
- `docs/project-progress-tracker` — `ede69fbb2e3bb6b53ecdb7a98a4905da3d21fdbd` — PR #148
- `docs/protocol-v2-production-integration-gap` — `02148859b1310fd5c4da919032681c19fa9f87de` — PR #139
- `docs/reconcile-project-roadmap-2026-11-24` — `4a013692e3ddc4e8adb29ca3e6f425ef40c34610` — PR #122, #101
- `docs/release-status-readme-accuracy` — `459370a9f031b57919a283a5e9c2abbd1b7e4203` — PR #167
- `docs/roadmap-snapshot-approval-status-2026-11-24` — `3374c1eeba68962f5413ef9039cfa5b494b23e7b` — PR #126
- `docs/tracker-mainline-reconciliation` — `b1b2ebd8035fbed2e966db971c4fc5a751af5613` — PR #172
- `docs/typescript-privileged-operation-inventory` — `c953b8ccc4cb729a70c2281b5de6324f7c8946dd` — PR #95
- `docs/update-authority-roadmap-stages` — `ac326d40baacbab266dc5f06ca7c8da62862c7a9` — PR #134
- `docs/windows-nt-ffi-sdk-audit` — `2c878152d06301f5cd84ab0d14083bf04d3f3e09` — PR #114
- `feat/macos-bulk-firmlink-preflight` — `d4b5674c0f520fc0264fa8ca858ef038d7796820` — PR #104
- `feat/macos-bulk-firmlink-preflight-rebase` — `bf2d918a761f8b2ef5f93316674f293a63046e80` — no matching PR head
- `feat/macos-firmlink-runtime-capability` — `5d86763b7fad3c32b4f1682c2f328a1a8bb0c0cb` — PR #103
- `feat/real-streaming-provider-tests` — `7ce37bbc8ef3d46a57487f5c251be2ccb8f571aa` — PR #4
- `feat/retrieval-evaluation-baseline` — `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614` — PR #5
- `feat/rust-sidecar-stdio-server` — `4d70f8ee12c063347fbaa712c1c80d0371e00e4c` — PR #93
- `feat/safe-patch-preview-rollback` — `d75ddc50268f24665106c99eb5390a5dee0a442c` — PR #3
- `feat/typescript-rust-sidecar-client` — `a5a9744ab6c268a5b5ba02fe173592c6fcbbb0d8` — PR #94
- `fix/audit-event-contract-parity` — `1a15bd9e31ddb18856d7c6c4ed340fa94a6101c8` — PR #181
- `fix/authority-action-pin-validation-checkout` — `bc774e6ccbc6bb9861e922486feb72972d80af18` — PR #145
- `fix/canonical-proposal-id-validation` — `93804740750a37d364361691ff040afb49ab46cb` — PR #179
- `fix/linux-snapshot-exact-read-length` — `ce6accc4ca83e1ee4b963da2a631a9d34feeebd6` — PR #62
- `fix/macos-diagnostic-probe-record-bounds` — `14471ad8bdf5b0b4c84c6134398d621bb1e9fb08` — PR #174
- `fix/macos-diagnostic-probe-record-bounds-v2` — `8e27b53a034ff23e897b294ff888eef5a9330894` — PR #175
- `fix/native-filesystem-fixture-cleanup` — `ad5d077fc0b8827c55ea69a29dcb6a0da888e108` — PR #185
- `fix/native-filesystem-fixture-teardown-verification` — `ae6fc708e1053f46edf1f4ebbc2c5ec2a03fb7c1` — PR #186
- `fix/retrieval-evaluation-dedup` — `c9de1650dc383dceaf9288d119ba077b585067fc` — PR #7
- `fix/rust-authority-duplicate-json-key-rejection` — `7b2eafd2dd845b502957d99d95bee4caa0cdbfd0` — PR #178
- `fix/security-decision-required-message` — `b38d38a63c0e0afdb1ecaae6643309556a2b2985` — PR #183
- `fix/typescript-portable-path-c1-controls` — `7477b4146be22b75d39c5096d22256018710b4a0` — PR #138
- `fix/typescript-sidecar-ci-scope` — `590ba5c5462223b21e85e6484357f7fbbed32e81` — no matching PR head
- `fix/typescript-sidecar-proposal-binding-and-json-duplicates` — `6b753f7ca3db625dd31aeed5e0ecebc2980bcefd` — PR #177
- `fix/v2-relative-path-byte-limit` — `a877fa7e796a0ece1cf6d29406045afdf232f995` — PR #180
- `fix/windows-ffi-abi-push-trigger` — `e167e1395b5feb541c81f341a64c3b02b04bf799` — PR #191
- `hardening-path-boundary-tests` — `392cd82af24d9bb34fcaf8a992cfbc8e4a8dea09` — PR #8
- `impl/authority-approval-protocol-v21-rebased` — `8f5bdc351896962d052058353cdf33acf88e1aa5` — no matching PR head
- `impl/authority-approval-protocol-v21` — `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e` — PR #151
- `impl/authority-approval-registration-binding` — `387ea67fc6bae0d8352e566890f0b7b195c6dbcf` — PR #150
- `impl/authority-protocol-v2-dtos` — `805c4fb3cbacfd8f79da87faa06c06342ff3a269` — PR #133
- `impl/authority-protocol-v2-session-state` — `d75cdf81b8e6b372def6cde9a63830ddccc7e620` — PR #135
- `impl/typescript-authority-protocol-v2-client` — `328ad3d338f7da9cf31ec3aa72be531ad4a2e615` — PR #136
- `integration/approval-retention-reconciled` — `a28e8d2172774c1deb6d1ab559626a8c85c6c0d5` — PR #189
- `integration/approval-sqlite-bounds-reconciled` — `6b5b39cb38c1f29650fe762f2448e6568f2b7349` — PR #190
- `integration/snapshot-approval-native-stack` — `14ce4d420c401d3e5ddf4e1983e7816de8974444` — PR #128
- `investigate/macos-apfs-volume-identity` — `dc3de28df3b7e4ad19db5f01ddd7f4664cc862a5` — PR #76
- `investigate/macos-fcntl-nofirmlink` — `cdaf70e0fa835f8df61ae13148721f782bcbe779` — PR #102
- `investigate/macos-firmlink-native-records` — `09d9e66718589ae1e10fc36d8adcf001cc74873d` — PR #75
- `investigate/macos-stat-firmlink-flags` — `52202489cb1deafe0cadf8e45b6c4a906a5ce7b2` — PR #100
- `main` — `88ec7dffe2b7d9d92f3bfd03709a14c9112b1f10` — no matching PR head
- `security/action-approval-binding` — `28a0c286fd11a650ba6fd7bfa2a72385d9130b43` — PR #15
- `security/approval-monotonic-deadlines` — `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602` — PR #86
- `security/approval-snapshot-binding` — `94f73c4163f2e9e3fa520e780b00f77cf4d65309` — no matching PR head
- `security/approval-store-concurrent-consumption` — `d2aa4476c85337b64376b4b9eafae101c3173e0c` — PR #80
- `security/approval-store-input-bounds` — `a92416b43e1a4755c20ea3b264130848770c10c6` — PR #79
- `security/audit-event-contract-validation` — `f2317609132a3e6bc5e5e5f2df9b5e5003923ad5` — PR #20
- `security/authority-build-provenance-attestations` — `171f3c3d4197b463135baf8fd0b018c39a2d3ec5` — PR #141
- `security/azure-identity-4131-msal51-node20-candidate` — `96dda1f0ddb81dbc6b4f7ce56b023bef55cfdd47` — PR #170
- `security/azure-identity-4141-msal71-candidate` — `3e002b0d49383fd2515cc2389d4981753f8a1b4f` — PR #169
- `security/azure-msal-uuid-remediation` — `3350ef8c336efa11a37e81a21c65d3c141bb6f0d` — PR #159
- `security/azure-node20-compatible-candidate` — `6025b8ffed313db2828161687c5359a38bf2b814` — PR #166
- `security/bound-approval-challenge-cache` — `12fe399c5c59cda18a5bb41ee26c28c130970e4b` — PR #88
- `security/bounded-filesystem-ops` — `cd4b1093d673851ea9cccafea06ed93399477f79` — PR #13
- `security/brace-expansion-node20-candidate` — `513f4a640c277a146f59c43da017512af233d52d` — PR #164
- `security/canonical-action-digest-v1` — `ac55ef066da67ac41bc67237b2533c5b99f3f15b` — PR #17
- `security/controlled-write-design` — `d160b4b414e3162ccd4dfe064b839028e409d661` — PR #24
- `security/cross-language-contract-verification` — `18706772f4c78c917a0db7870da512c44c66fd9c` — PR #18
- `security/fifo-snapshot-rejection-test` — `4e50bc372ba1c3ea27a525737da2712fe09e4118` — PR #39
- `security/glob-minimatch-node20-candidate` — `562bad242a10ce0dadddfa980441dd8572a4d943` — PR #165
- `security/invalidate-approval-challenges-on-restart` — `055a36b0a6eb8a3696c549f821c3b02e819e82dd` — PR #85
- `security/isolate-vsce-node22-toolchain` — `a57073ec581cd15ff022c63429f7c760fe1ef709` — PR #171
- `security/linux-intermediate-directory-race-tests` — `c4371895e3d7e447aa05c5a694f2c6d76575c186` — PR #55
- `security/linux-no-mount-crossing` — `31f7bc93702ba393d87ce9650f339c92d327ba68` — PR #63
- `security/linux-openat2-acquisition-design` — `fa98375916c77e4ac99dc71f65b38a4aac2e3e20` — PR #33
- `security/linux-openat2-snapshot-adapter` — `aed9b690a930168f70a2c9be9bc8ed3f71a524f6` — PR #34
- `security/linux-root-handle-acquisition` — `03c07d372193a38c5e40d34bb00da791fb52897b` — PR #50
- `security/linux-snapshot-adversarial-tests` — `10a0762ab93f9f6f9491b21e48429cf28efde0f2` — PR #35
- `security/macos-apfs-filesystem-admission` — `d8efb1841a141319317987746e2e9fbdbc2914ec` — PR #68
- `security/macos-firmlink-volume-identity` — `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` — PR #77
- `security/macos-handle-snapshot-adapter` — `ef155b669cd82a1b502a3790efd282034adfc483` — PR #54
- `security/msal-uuid-11-node20-candidate` — `f718d30afa0d2571fdd5110ce9ed029cad59c80c` — PR #168
- `security/native-filesystem-api-review` — `e7dab6d7f39916b17253d79323fd498fbff9149e` — PR #61
- `security/native-workspace-adapter-factory-v1` — `f7693d3739db00de7784e7415d2e68ef71decfe1` — PR #131
- `security/nonblocking-snapshot-open` — `c5c851a902f9514c8505492fc60edc2afefba7a5` — PR #38
- `security/npm-audit-report` — `96bf0598bb15fc0b9e76f92ad55ff97055f030e8` — PR #155
- `security/npm-lockfile-reconciliation` — `29f6d2a62608f9b57a15b97ba5f0e9fd8850f07c` — PR #156
- `security/npm-semver-remediation` — `30964e93f1e6523ef0c6466a9208df9e1e5c4aed` — PR #157
- `security/patch-proposal-validation` — `37ea33ffe9be17b1fdbd2bd3f4095556e376a0d7` — PR #22
- `security/persistent-approval-replay-store` — `4b8b7fe42c7ce2ab7398951dd77006d6772d0995` — PR #16
- `security/persistent-approval-retention` — `a92c56678eaa9dfb11826cb04b04c96c8b2c3252` — PR #89
- `security/platform-authenticator-review` — `a53dc3190b7ef6c00243d997e432355f164e04aa` — PR #87
- `security/portable-invalid-character-tests` — `92870126190dbafab247cb05957e6f7e6e748f0d` — PR #46
- `security/portable-snapshot-path-hardening` — `7bbfb77e4068038eade910115db67621704d65ef` — PR #31
- `security/random-approval-challenge-nonce` — `f4cc7426cf7e7f2be06f87cb9249a00ccbd95a0f` — PR #84
- `security/reject-hardlinked-snapshot-targets` — `4ff60bd3c0b4691aa8d3df27a5ff928819875045` — PR #37
- `security/remove-unused-uuid` — `62c46a0fab38dc40affc0eacff0040fda3bac835` — PR #158
- `security/rust-audit-event-dto` — `3848db1aa6989d36ec32e7b98a2ebce1ecdc2416` — PR #21
- `security/rust-core-policy-prototype` — `a69941d7bd540e5524e5d3750c55a6346225518b` — PR #11
- `security/rust-owned-approval-clock` — `2b19247d975ba7800ec2a030d0d94366aeaf2665` — PR #83
- `security/rust-workspace-path-validation` — `76e770b305a7433e493c037853c571f466e5006a` — PR #12
- `security/rust-workspace-registry-v1` — `4142b0dd89fab1dff745865104d4f4aefe9c9ee1` — PR #130
- `security/security-decision-contract-alignment` — `0be5e964591139f3ac6e1fda324aff337975932c` — PR #19
- `security/semver-safe-audit-remediation` — `61493bd36f945a7992979ffafc5862b606cd05fd` — PR #160
- `security/semver-safe-transitive-audit-remediation` — `c14f500eef2c05d62ea975a010c9ff05d87214f1` — PR #163
- `security/shared-portable-path-validator` — `93b42540956ff531d99c3c7a8abddbff425d401b` — PR #49
- `security/snapshot-adapter-request-integration` — `35c56b8b3104dad6a7cb8f5e1ebe22f08603f826` — PR #32
- `security/snapshot-bound-approval-store-v1` — `13e286f29d110e96fe80e2c87a3f75954ba20da3` — PR #125
- `security/snapshot-capture-request` — `ae730c9c92e22d11780c77f095c9f4eec044bb3e` — PR #30
- `security/snapshot-capture-trust-boundary-audit` — `fb2068ed28b2295045c037fcab747ce551b92efc` — PR #127
- `security/snapshot-contract-builder` — `81a1593dff46d143948efe98da2ca59f2007b6f1` — PR #28
- `security/snapshot-identity-captured-length` — `3394e0d515a109f3c920052a4f416b37e9ca410d` — PR #36
- `security/snapshot-mutation-detection` — `450f2968af7294a8d8f2e8a92cd2779aede630db` — PR #40
- `security/snapshot-mutation-detection-tests` — `1c57f24a236ef945076060dd440d7841abdf360c` — PR #41
- `security/snapshot-payload-validation` — `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6` — PR #27
- `security/snapshot-rename-race-assert-success` — `8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca` — PR #43
- `security/snapshot-rename-race-tests` — `12354f7e0cbc2a941f93fe3987f9276625b6712d` — PR #42
- `security/sqlite-storage-bounds` — `28b6dedb25fc01037208891d717f6aead8bd07b0` — PR #90
- `security/strict-unified-diff-validation` — `0f150641e8eba9b1e5b5bf7605c3533cf952dcf3` — PR #23
- `security/typescript-eslint-v7-remediation` — `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0` — PR #161
- `security/typescript-eslint-v8-remediation` — `198645acb8639362c28032387044ff9ace5b930b` — PR #162
- `security/typescript-operation-regression-gate` — `c259f411f233d8ccdc915eb3feb94c8841daab3b` — PR #99
- `security/windows-bounded-file-snapshot` — `d9a0692ef8733891a7ad584c6cabf9459a32d8cc` — PR #53
- `security/windows-ffi-x64-abi` — `ec043f92a77f97f13397ae68798a2f0a2d8a1878` — PR #64
- `security/windows-file-id-info` — `20f4a792a407835d07bc76b093b4c3406e4d7598` — PR #66
- `security/windows-native-root-prototype` — `63f999c9143a9b4b817415a49ce67bec3554081e` — PR #52
- `security/windows-ntfs-allowlist` — `31f5db7455da188ef00997a4c37280049e01e826` — PR #67
- `security/windows-path-validation-cases` — `4ca1bd706f37fcb03bb994c32af94acd487b2f5e` — PR #45
- `security/windows-root-handle-acquisition-gate` — `a4479cdf55f4d1147c38e23d1cfdfade132e9519` — PR #47
- `security/windows-root-handle-proof` — `25fad5b61eea19113c4e2f11b216765024cf07ad` — PR #51
- `security/windows-snapshot-acquisition-design` — `94ce517b222be04dd331958f2135c7d681904dad` — PR #44
- `security/windows-superscript-device-names` — `556b740df65b51841acb44c5cfe6bf7fd7f7744f` — PR #48
- `security/workspace-snapshot-adapter-contract` — `700bdbd6422c07baa6d2849c38493d5f002f16e6` — PR #29
- `security/workspace-snapshot-adapter-research` — `47b07b50526db530a96d7691fe05e934be932c94` — PR #26
- `security/workspace-snapshot-contract-v1` — `b073397fc0438d5913a71682aeb466104333c22e` — PR #25
- `test/authority-artifact-verification-contract` — `71bfe8cda54cc58f60f0028e970f70fa6819e428` — PR #147
- `test/authority-v2-adversarial-handler` — `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f` — PR #137
- `test/canonical-action-digest-edge-vectors` — `6f15b760e88f10650844a82dbdabe1afe9f8a8fe` — PR #182
- `test/linux-bind-mounted-workspace-root` — `ddee8b86b00debbf55912540df986b273ec832dd` — PR #121
- `test/linux-distinct-filesystem-mount-boundary` — `a816d32c01b9bc910d0345f7648b74e823299e69` — PR #72
- `test/linux-real-bind-mount-boundary` — `dc5f51419261011d4971076693457bcec7562e17` — PR #71
- `test/linux-tmpfs-mount-boundary` — `143587fcd6394dea41f886d9a7957f147761711d` — PR #116
- `test/linux-tmpfs-workspace-root` — `27e565bd3da80b797766ad2cb27aad648e7416b3` — PR #118
- `test/macos-15-firmlink-matrix` — `fac19f4c2aaef0bfd5e570dd3b93ff741760db61` — PR #112
- `test/macos-26-intel-firmlink-matrix` — `6f0979aa9a78030d8cc29d44c799a37bb3a6b5d1` — PR #111
- `test/macos-bulk-record-parser-hardening` — `e5aa965e1e994012a3d766c720acf541c533b387` — PR #105
- `test/macos-bulk-record-parser-hardening-v2` — `3c059e741ce5b1b6c122af66320d17ff77e45c49` — PR #107
- `test/macos-diagnostic-c-record-fixtures` — `52742a9fc61144b6a5356a632a02292cad39a111` — PR #176
- `test/macos-firmlink-extended-bulk-evidence` — `bee16c6261bbe614010d407626f3b8b8292bd586` — PR #106
- `test/macos-firmlink-volume-boundary` — `eb0928ff1519b6c3606823ff41433fbc8ecf2004` — PR #73
- `test/macos-intermediate-directory-swap-race` — `147164f5e28359dc4a3cbb59bc43d8c38c57eb8a` — PR #56
- `test/macos-nested-apfs-mount-boundary` — `b9159e4f41f4338c0386022f293743e41b45c94a` — PR #69
- `test/macos-nested-firmlink-preflight` — `db225ce9e29b73d92afd095b7b028d2fa45f29d8` — PR #108
- `test/macos-nested-system-data-mappings` — `b432bb3b801863fa1801e034e5f5395eb5744347` — PR #173
- `test/macos-openat-resolve-beneath-firmlink` — `9786b155d7716fdf9699fd86fc593f4b90307d2e` — PR #110
- `test/windows-final-file-mutation-race` — `cb1abd47e7d64d59e2bf40784ed9e3d6e09daefc` — PR #59
- `test/windows-intermediate-reparse-race` — `83361a5232c890b5872a388b800973b47d5c41a2` — PR #57
- `test/windows-junction-race-retry` — `2471e6ea950c6ca24895e02982c936f0dff47d20` — PR #119
- `test/windows-obj-dont-reparse-runtime-probe` — `b755cda86acdd74b870f55391904fe3fe1d1487b` — PR #184, #120
- `test/windows-preexisting-share-conflict` — `94cf0ee88fb34b211b6ba373a0dd78dae854e880` — PR #65
- `test/windows-real-volume-mountpoint` — `cefa258e8255bd79d4ce0fdf583fb70db097c210` — PR #70
- `test/windows-sdk-abi-probe` — `e8ad9e7925d31c399d00e16d8d586fd27d176520` — PR #117
- `test/windows-symlink-reparse-coverage` — `2a7df8bf2d89d95609e78791af262a0bb4b9d2a8` — PR #58
- `test/windows-volume-mountpoint-coverage` — `9cdea67da8f5331254fec2141458a36c4c6a152b` — PR #60
- Unmatched branches: `design/authority-approval-issue-consume-contract`, `feat/macos-bulk-firmlink-preflight-rebase`, `fix/typescript-sidecar-ci-scope`, `impl/authority-approval-protocol-v21-rebased`, `main`, `security/approval-snapshot-binding`. These may be stacked bases, rebased/historical work, or unassociated branches; do not delete without ancestry and unique-delta review.
- Matching a PR head does not imply the PR is active, mergeable, reviewed or accepted. Refresh this census before branch cleanup or final secondary audit.

### PR #181 current-head scoped review — 2026-12-06

- Reviewed PR #181, `fix/audit-event-contract-parity`, at exact current head `1a15bd9e31ddb18856d7c6c4ed340fa94a6101c8`; current PR diff contains five files: Contract Validation workflow, audit-event JSON Schema, Python schema tests, Rust audit-event DTO/validator, and `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- Rechecked Serde strict unknown-field rejection, uppercase RFC3339 T/Z profile parity, calendar/date and timestamp-length checks, non-whitespace identifiers, Unicode character-count limits, detail property/value bounds, explicit-null optional fields, reason-code and digest constraints, and matching Rust/Python regression coverage. **No new confirmed defect found in this scoped diff.**
- Exact-head workflow lookup returned **no GitHub Actions runs** for `1a15bd9e31ddb18856d7c6c4ed340fa94a6101c8`. Older green runs predate the final code/schema changes and do not validate this head; exact-head Rust Core Tests and Contract Validation remain required.
- Compare against declared parent `build/authority-native-artifact-matrix`: **22 ahead / 4 behind**, merge base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`; live parent head is `d5133c1e58e54982173035c223a993d6eab8b09f`. GitHub reports `mergeable=false`; parent-stack ancestry must be reconciled before integration.
- Review comment: [PR #181 scoped current-head review](https://github.com/Veeresh-11/Loco-Agent/pull/181#issuecomment-7451981318). No independent review approval is present. Keep PR #181 draft/open pending exact-head CI, ancestry reconciliation and independent security review.
- Timestamp validation remains syntax/calendar validation only, not trusted time or chronology. The audit DTO/schema do not redact sensitive `details` values.

### Current-head security review — PR #179 canonical proposal-ID parity (2026-12-06)

- Reviewed PR #179 at exact current head `93804740750a37d364361691ff040afb49ab46cb`; six changed files cover shared proposal-ID vectors, security-decision schema, Rust policy crate, TypeScript sidecar client/tests and controlled-write design documentation.
- Confirmed the shared grammar is 1–128 ASCII bytes from `[A-Za-z0-9._:-]`. Rust byte validation and TypeScript validation reject whitespace, Unicode, line separators, NUL/C0 controls, DEL and overlength values. The client snapshots the caller's JSON proposal synchronously before the first await, sends that immutable snapshot and compares the returned decision ID to the captured ID. The mutation-window regression covers the previously identified race.
- **Follow-up contract gap recorded on PR:** `contracts/tests/test_security_decision_schema.py` does not consume the shared vectors or test invalid proposal IDs; it only validates the example, unknown-field rejection and approval-challenge digest format. In addition, Rust `evaluate()` returns a deny decision while preserving an invalid input ID, and `SecurityDecisionContract::from_evaluation()` copies that ID unchanged; a caller converting that denial can create a response that violates the newly tightened decision schema. Add schema-vector tests and make the producer conversion reject malformed IDs or otherwise prevent schema-invalid output. Review comment: [PR #179 current-head review](https://github.com/Veeresh-11/Loco-Agent/pull/179#issuecomment-7452020029).
- Exact-head GitHub Actions lookup for `93804740750a37d364361691ff040afb49ab46cb` found no Rust Core Tests, TypeScript CI or Contract Validation. The only exact-head check is GitGuardian Security Checks, successful with no secrets detected. Earlier green runs at `f6d6b901...` predate the snapshot remediation and do not validate this head.
- Compare with live parent `build/authority-native-artifact-matrix`: **16 ahead / 9 behind**, merge base `e5783e853dc47c5d0c51517485c11e4c81643b41`, live parent head `d5133c1e58e54982173035c223a993d6eab8b09f`; GitHub reports `mergeable=false`. The two existing review submissions are COMMENTED by the PR author; no independent approval is present.
- PR #179 remains draft/open pending schema/producer regression, exact-head Rust + TypeScript + Contract CI, parent ancestry reconciliation and independent security review. This is a scoped source review, not independent security acceptance.

### Updated coding-review queue

1. **PR #178** — duplicate JSON-key rejection in Rust authority frames; recheck current exact head, parser implementation, handler-level tests and CI.
2. PR #177 — sidecar decision binding and duplicate JSON handling.
3. PR #182 — canonical action digest edge vectors.
4. PR #183 — required security-decision message.
5. Continue remaining current-head branch reviews from the refreshed 193-branch register; prioritize unresolved native filesystem, approval and sidecar security boundaries.
6. Obtain independent native/security and dependency reviews separately; complete parent-stack integration and secondary audit before any cleanup.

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


## Current branch-head audit and PR #178 review — 2026-12-06

### PR #178 current-head review result

- Re-fetched the live PR and reviewed exact current head `7b2eafd2dd845b502957d99d95bee4caa0cdbfd0` on `fix/rust-authority-duplicate-json-key-rejection`. PR remains open and draft. Changed files: `core/loco-core/src/bin/loco_authority/authority_v2.rs` and `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- The parser implementation at the current head is unchanged from the previously tested parser-code head `b1b6f5a973b90238ae04536e543389eb19b99fe2`; the four commits after that code head only change the design document. The custom `DeserializeSeed`/`Visitor` scans the complete raw JSON frame before `serde_json::Value` or DTO construction; keys are decoded to `String` before per-object `HashSet` comparison; recursive traversal covers objects inside arrays; nesting is capped at 128; and `Deserializer::end()` rejects trailing non-whitespace content. Both the initial hello and subsequent frames use `parse_frame_value`.
- Actual-handler tests present at the reviewed head cover duplicate keys in hello, escaped-equivalent hello keys, duplicate follow-up envelope keys, duplicate nested proposal/action keys, and excessive nesting. Frame input remains bounded to 12 MiB. No protocol DTO or success-response shape changes.
- **No parser correctness defect was confirmed in this scoped review.** Resource-hardening follow-up remains open: there is no per-object or total object-member/key budget, so a key-dense frame can cause transient `HashSet<String>` allocation substantially above the raw frame size. Add a conservative member budget and exact-boundary tests. Also add positive controls proving identical key names in separate sibling objects are accepted and nested objects inside arrays are independently scoped.
- Exact current-head checks: GitHub Actions workflow-runs lookup for PR and push events returned no runs. The only check-run on `7b2eafd2dd845b502957d99d95bee4caa0cdbfd0` is GitGuardian Security Checks (success; 5 commits scanned, no secrets detected). The earlier parser-code-head CI recorded on PR #178 remains: Rust Core Tests #47385982026 (9/9 jobs), Contract Validation #47385982025, and Authority Native Artifact Builds #47385981932 (four native targets and VSIX packaging) passed on `b1b6f5a973b90238ae04536e543389eb19b99fe2`; these are not exact-current-head runs, although code is unchanged after that SHA.
- Declared base `build/authority-native-artifact-matrix` at `470594de78c4271734e57d9e2ff886ea05ae4bdf`: **5 ahead / 0 behind**, merge base equals declared base. Live parent head is `d5133c1e58e54982173035c223a993d6eab8b09f`: **5 ahead / 11 behind**, merge base `470594de78c4271734e57d9e2ff886ea05ae4bdf`; GitHub reports `mergeable=false`. Parent-stack reconciliation is required before integration.
- No independent review approval is present; the two review submissions are author-associated COMMENTED reviews, and there are no inline review threads. Existing scoped review/resource-hardening comment: [PR #178 review refresh](https://github.com/Veeresh-11/Loco-Agent/pull/178#issuecomment-7439043996).
- Disposition: scoped current-head review recorded; no blocking parser correctness defect confirmed, but resource-budget hardening, exact-current-head Rust/contract CI, live-parent reconciliation and independent security review remain gates. Keep PR #178 draft/open.

### Refreshed branch census (GitHub API snapshot, 2026-12-06)

- Enumerated both branch pages: **193 branches**. Enumerated both all-state PR pages: **189 PR records**.
- **184 branch heads** exactly match at least one PR head (same branch name and SHA).
- **9 branch heads** have no exact current PR-head match. This includes branches with a same-name PR whose recorded PR head is stale, and branches with no same-name PR at all.
- This is a branch/PR association census, not a source-code review. Exact PR-head matching does not establish that a branch was reviewed, accepted, mergeable, or integrated.
- **All branches reviewed: NO.** All 193 current branch heads are inventoried below; per-head code review remains incomplete. Prior review entries elsewhere in this tracker remain scoped to their recorded SHA and must be refreshed if the branch moves.

| Branch | Current branch head SHA | Exact matching PR or mismatch |
|---|---|---|
| `architecture/action-contracts` | `9ed6d8d4d5114d955c776cacf36edbd49334ebf0` | #10 |
| `architecture/polyglot-foundation` | `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8` | #9 |
| `build/authority-native-artifact-matrix` | `d5133c1e58e54982173035c223a993d6eab8b09f` | #140 |
| `ci/automated-quality-gates` | `a86ab0488cda6d67fae63e6a3c881bbef4e97936` | #2 |
| `ci/enforce-immutable-authority-action-pins` | `bfcac60fac94875c3c369c585ecc6980ae3a4855` | #144 |
| `ci/lock-authority-cargo-dependencies` | `823fd21c1ca59579c847720b91e5fa4c00fc6f5f` | #153 |
| `ci/native-filesystem-platform-matrix` | `480ac803f27096606724b09a6cb49918a32ca53e` | NO exact-head match; #113 (PR head 6411f55e7149, merged) |
| `ci/pin-authority-workflow-actions` | `5385c688eb3abd14a39a61425b56d51de48bbc4d` | #143 |
| `ci/pin-rust-toolchain-version` | `650092221dce59a3012e6eb766573b6ad5d52e26` | #152 |
| `ci/pin-rust-toolchain-version-reconciled` | `7be871ccaf5995515ad3efbf071f43c33321f9f6` | #187 |
| `ci/rust-core-tests` | `3df285889d0cb4215c614fd13bf60d69314bac76` | #14 |
| `ci/ubuntu-version-matrix` | `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef` | #115 |
| `ci/vsix-package-boundary` | `e55f4ccb47b6d9ec08816f28d8f455fd6ee8a19c` | #154 |
| `consolidation/validated-feature-stack` | `f52649e2a0338193b69bb493fa4bd2fc0c5853c3` | #6 |
| `contract/workspace-read-request-v1` | `22f1afa86f76e5eb57e2c3591b7b1c8244943c01` | #96 |
| `design/approval-snapshot-binding-v1` | `b685ce55cbb59d6da3e215ab00f30af63ac5e703` | #124 |
| `design/authenticated-approval-boundary` | `10102fa6bca5eedd92839f098e921dadd57ab210` | #81 |
| `design/authority-approval-binding-v1` | `bd72f94cf00fea272e1df9987cf60849969e30e5` | #149 |
| `design/authority-approval-issue-consume-contract` | `25c15b442f1afa2994caed2039b7735a5cff9bfa` | NO matching PR head |
| `design/authority-workspace-protocol-v1` | `a5e3cc4ffd3342bf71bb1ca9e8a1bfc4a2293a22` | #132 |
| `design/rust-authority-snapshot-integration` | `17ab28990bda36fd223cecf7e543ddd40bd1251b` | #129 |
| `design/rust-handle-relative-write-commit-v1` | `2fa53fb7e11c0178262c806368882dbdc30a201b` | #188 |
| `design/rust-sidecar-stdio-protocol` | `4040958a9744d67799cceeacd12bd57ff410e0e6` | #92 |
| `design/secure-workspace-read-acquisition` | `4acbee29e26fc93896c9f74c6adffe89f4c555cc` | #97 |
| `docs/accurate-capabilities-and-limitations` | `bd561a604a29aa52f5fca8c938419ba683c20d74` | #1 |
| `docs/authority-attestation-verification-readiness` | `71523ae58a98a8faf168094b38ab98cd8fefee68` | #146 |
| `docs/authority-runtime-verification-contract` | `71e64e8ce84da231c0222b20fca987d30b6543d1` | #142 |
| `docs/complete-typescript-operation-inventory` | `54344f0bb7b9a18c91b26d87c5835ff7b5502ef3` | #98 |
| `docs/local-storage-ipc-security-boundary` | `621ebcdc346f77048a3c8a76a89738ec833006a1` | #91 |
| `docs/macos-firmlink-xnu-security-audit` | `eac0b15c7aec023f4240aaed18ca2f1ea194019a` | #109 |
| `docs/macos-volume-boundary-validation` | `f33e6bcf9a5f7bc17625afec2544b25c1e82ce73` | #78 |
| `docs/native-filesystem-roadmap-status-2026-11-24` | `c28d09b5671952889b1a376c5c1606b3379d4b34` | #123 |
| `docs/project-progress-tracker` | `ede69fbb2e3bb6b53ecdb7a98a4905da3d21fdbd` | #148 |
| `docs/protocol-v2-production-integration-gap` | `02148859b1310fd5c4da919032681c19fa9f87de` | #139 |
| `docs/reconcile-project-roadmap-2026-11-24` | `4a013692e3ddc4e8adb29ca3e6f425ef40c34610` | #122 |
| `docs/release-status-readme-accuracy` | `459370a9f031b57919a283a5e9c2abbd1b7e4203` | #167 |
| `docs/roadmap-snapshot-approval-status-2026-11-24` | `3374c1eeba68962f5413ef9039cfa5b494b23e7b` | #126 |
| `docs/tracker-mainline-reconciliation` | `b1b2ebd8035fbed2e966db971c4fc5a751af5613` | #172 |
| `docs/typescript-privileged-operation-inventory` | `c953b8ccc4cb729a70c2281b5de6324f7c8946dd` | #95 |
| `docs/update-authority-roadmap-stages` | `ac326d40baacbab266dc5f06ca7c8da62862c7a9` | #134 |
| `docs/windows-nt-ffi-sdk-audit` | `2c878152d06301f5cd84ab0d14083bf04d3f3e09` | #114 |
| `feat/macos-bulk-firmlink-preflight` | `d4b5674c0f520fc0264fa8ca858ef038d7796820` | #104 |
| `feat/macos-bulk-firmlink-preflight-rebase` | `bf2d918a761f8b2ef5f93316674f293a63046e80` | NO matching PR head |
| `feat/macos-firmlink-runtime-capability` | `5d86763b7fad3c32b4f1682c2f328a1a8bb0c0cb` | #103 |
| `feat/real-streaming-provider-tests` | `7ce37bbc8ef3d46a57487f5c251be2ccb8f571aa` | #4 |
| `feat/retrieval-evaluation-baseline` | `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614` | #5 |
| `feat/rust-sidecar-stdio-server` | `4d70f8ee12c063347fbaa712c1c80d0371e00e4c` | #93 |
| `feat/safe-patch-preview-rollback` | `d75ddc50268f24665106c99eb5390a5dee0a442c` | #3 |
| `feat/typescript-rust-sidecar-client` | `a5a9744ab6c268a5b5ba02fe173592c6fcbbb0d8` | #94 |
| `fix/audit-event-contract-parity` | `1a15bd9e31ddb18856d7c6c4ed340fa94a6101c8` | #181 |
| `fix/authority-action-pin-validation-checkout` | `bc774e6ccbc6bb9861e922486feb72972d80af18` | #145 |
| `fix/canonical-proposal-id-validation` | `93804740750a37d364361691ff040afb49ab46cb` | #179 |
| `fix/linux-snapshot-exact-read-length` | `ce6accc4ca83e1ee4b963da2a631a9d34feeebd6` | #62 |
| `fix/macos-diagnostic-probe-record-bounds` | `14471ad8bdf5b0b4c84c6134398d621bb1e9fb08` | #174 |
| `fix/macos-diagnostic-probe-record-bounds-v2` | `8e27b53a034ff23e897b294ff888eef5a9330894` | #175 |
| `fix/native-filesystem-fixture-cleanup` | `ad5d077fc0b8827c55ea69a29dcb6a0da888e108` | #185 |
| `fix/native-filesystem-fixture-teardown-verification` | `ae6fc708e1053f46edf1f4ebbc2c5ec2a03fb7c1` | #186 |
| `fix/retrieval-evaluation-dedup` | `c9de1650dc383dceaf9288d119ba077b585067fc` | #7 |
| `fix/rust-authority-duplicate-json-key-rejection` | `7b2eafd2dd845b502957d99d95bee4caa0cdbfd0` | #178 |
| `fix/security-decision-required-message` | `b38d38a63c0e0afdb1ecaae6643309556a2b2985` | #183 |
| `fix/typescript-portable-path-c1-controls` | `7477b4146be22b75d39c5096d22256018710b4a0` | #138 |
| `fix/typescript-sidecar-ci-scope` | `590ba5c5462223b21e85e6484357f7fbbed32e81` | NO matching PR head |
| `fix/typescript-sidecar-proposal-binding-and-json-duplicates` | `6b753f7ca3db625dd31aeed5e0ecebc2980bcefd` | #177 |
| `fix/v2-relative-path-byte-limit` | `a877fa7e796a0ece1cf6d29406045afdf232f995` | #180 |
| `fix/windows-ffi-abi-push-trigger` | `e167e1395b5feb541c81f341a64c3b02b04bf799` | #191 |
| `hardening-path-boundary-tests` | `392cd82af24d9bb34fcaf8a992cfbc8e4a8dea09` | #8 |
| `impl/authority-approval-protocol-v21-rebased` | `8f5bdc351896962d052058353cdf33acf88e1aa5` | NO matching PR head |
| `impl/authority-approval-protocol-v21` | `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e` | #151 |
| `impl/authority-approval-registration-binding` | `387ea67fc6bae0d8352e566890f0b7b195c6dbcf` | #150 |
| `impl/authority-protocol-v2-dtos` | `805c4fb3cbacfd8f79da87faa06c06342ff3a269` | #133 |
| `impl/authority-protocol-v2-session-state` | `d75cdf81b8e6b372def6cde9a63830ddccc7e620` | #135 |
| `impl/typescript-authority-protocol-v2-client` | `328ad3d338f7da9cf31ec3aa72be531ad4a2e615` | #136 |
| `integration/approval-retention-reconciled` | `a28e8d2172774c1deb6d1ab559626a8c85c6c0d5` | #189 |
| `integration/approval-sqlite-bounds-reconciled` | `6b5b39cb38c1f29650fe762f2448e6568f2b7349` | #190 |
| `integration/snapshot-approval-native-stack` | `14ce4d420c401d3e5ddf4e1983e7816de8974444` | #128 |
| `investigate/macos-apfs-volume-identity` | `dc3de28df3b7e4ad19db5f01ddd7f4664cc862a5` | #76 |
| `investigate/macos-fcntl-nofirmlink` | `cdaf70e0fa835f8df61ae13148721f782bcbe779` | #102 |
| `investigate/macos-firmlink-native-records` | `09d9e66718589ae1e10fc36d8adcf001cc74873d` | #75 |
| `investigate/macos-stat-firmlink-flags` | `52202489cb1deafe0cadf8e45b6c4a906a5ce7b2` | #100 |
| `main` | `d32a5955e4ee57299370592603b5ac60085e347b` | NO matching PR head |
| `security/action-approval-binding` | `28a0c286fd11a650ba6fd7bfa2a72385d9130b43` | #15 |
| `security/approval-monotonic-deadlines` | `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602` | #86 |
| `security/approval-snapshot-binding` | `94f73c4163f2e9e3fa520e780b00f77cf4d65309` | NO matching PR head |
| `security/approval-store-concurrent-consumption` | `d2aa4476c85337b64376b4b9eafae101c3173e0c` | #80 |
| `security/approval-store-input-bounds` | `a92416b43e1a4755c20ea3b264130848770c10c6` | #79 |
| `security/audit-event-contract-validation` | `f2317609132a3e6bc5e5e5f2df9b5e5003923ad5` | #20 |
| `security/authority-build-provenance-attestations` | `171f3c3d4197b463135baf8fd0b018c39a2d3ec5` | #141 |
| `security/azure-identity-4131-msal51-node20-candidate` | `96dda1f0ddb81dbc6b4f7ce56b023bef55cfdd47` | #170 |
| `security/azure-identity-4141-msal71-candidate` | `3e002b0d49383fd2515cc2389d4981753f8a1b4f` | #169 |
| `security/azure-msal-uuid-remediation` | `3350ef8c336efa11a37e81a21c65d3c141bb6f0d` | #159 |
| `security/azure-node20-compatible-candidate` | `6025b8ffed313db2828161687c5359a38bf2b814` | #166 |
| `security/bound-approval-challenge-cache` | `12fe399c5c59cda18a5bb41ee26c28c130970e4b` | #88 |
| `security/bounded-filesystem-ops` | `cd4b1093d673851ea9cccafea06ed93399477f79` | #13 |
| `security/brace-expansion-node20-candidate` | `513f4a640c277a146f59c43da017512af233d52d` | #164 |
| `security/canonical-action-digest-v1` | `ac55ef066da67ac41bc67237b2533c5b99f3f15b` | #17 |
| `security/controlled-write-design` | `d160b4b414e3162ccd4dfe064b839028e409d661` | #24 |
| `security/cross-language-contract-verification` | `18706772f4c78c917a0db7870da512c44c66fd9c` | #18 |
| `security/fifo-snapshot-rejection-test` | `4e50bc372ba1c3ea27a525737da2712fe09e4118` | #39 |
| `security/glob-minimatch-node20-candidate` | `562bad242a10ce0dadddfa980441dd8572a4d943` | #165 |
| `security/invalidate-approval-challenges-on-restart` | `055a36b0a6eb8a3696c549f821c3b02e819e82dd` | #85 |
| `security/isolate-vsce-node22-toolchain` | `a57073ec581cd15ff022c63429f7c760fe1ef709` | #171 |
| `security/linux-intermediate-directory-race-tests` | `c4371895e3d7e447aa05c5a694f2c6d76575c186` | #55 |
| `security/linux-no-mount-crossing` | `31f7bc93702ba393d87ce9650f339c92d327ba68` | #63 |
| `security/linux-openat2-acquisition-design` | `fa98375916c77e4ac99dc71f65b38a4aac2e3e20` | #33 |
| `security/linux-openat2-snapshot-adapter` | `aed9b690a930168f70a2c9be9bc8ed3f71a524f6` | #34 |
| `security/linux-root-handle-acquisition` | `03c07d372193a38c5e40d34bb00da791fb52897b` | #50 |
| `security/linux-snapshot-adversarial-tests` | `10a0762ab93f9f6f9491b21e48429cf28efde0f2` | #35 |
| `security/macos-apfs-filesystem-admission` | `d8efb1841a141319317987746e2e9fbdbc2914ec` | #68 |
| `security/macos-firmlink-volume-identity` | `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` | #77 |
| `security/macos-handle-snapshot-adapter` | `ef155b669cd82a1b502a3790efd282034adfc483` | #54 |
| `security/msal-uuid-11-node20-candidate` | `f718d30afa0d2571fdd5110ce9ed029cad59c80c` | #168 |
| `security/native-filesystem-api-review` | `e7dab6d7f39916b17253d79323fd498fbff9149e` | #61 |
| `security/native-workspace-adapter-factory-v1` | `f7693d3739db00de7784e7415d2e68ef71decfe1` | #131 |
| `security/nonblocking-snapshot-open` | `c5c851a902f9514c8505492fc60edc2afefba7a5` | #38 |
| `security/npm-audit-report` | `96bf0598bb15fc0b9e76f92ad55ff97055f030e8` | #155 |
| `security/npm-lockfile-reconciliation` | `29f6d2a62608f9b57a15b97ba5f0e9fd8850f07c` | #156 |
| `security/npm-semver-remediation` | `30964e93f1e6523ef0c6466a9208df9e1e5c4aed` | #157 |
| `security/patch-proposal-validation` | `37ea33ffe9be17b1fdbd2bd3f4095556e376a0d7` | #22 |
| `security/persistent-approval-replay-store` | `4b8b7fe42c7ce2ab7398951dd77006d6772d0995` | #16 |
| `security/persistent-approval-retention` | `a92c56678eaa9dfb11826cb04b04c96c8b2c3252` | #89 |
| `security/platform-authenticator-review` | `a53dc3190b7ef6c00243d997e432355f164e04aa` | #87 |
| `security/portable-invalid-character-tests` | `92870126190dbafab247cb05957e6f7e6e748f0d` | #46 |
| `security/portable-snapshot-path-hardening` | `7bbfb77e4068038eade910115db67621704d65ef` | #31 |
| `security/random-approval-challenge-nonce` | `f4cc7426cf7e7f2be06f87cb9249a00ccbd95a0f` | #84 |
| `security/reject-hardlinked-snapshot-targets` | `4ff60bd3c0b4691aa8d3df27a5ff928819875045` | #37 |
| `security/remove-unused-uuid` | `62c46a0fab38dc40affc0eacff0040fda3bac835` | #158 |
| `security/rust-audit-event-dto` | `3848db1aa6989d36ec32e7b98a2ebce1ecdc2416` | #21 |
| `security/rust-core-policy-prototype` | `a69941d7bd540e5524e5d3750c55a6346225518b` | #11 |
| `security/rust-owned-approval-clock` | `2b19247d975ba7800ec2a030d0d94366aeaf2665` | #83 |
| `security/rust-workspace-path-validation` | `76e770b305a7433e493c037853c571f466e5006a` | #12 |
| `security/rust-workspace-registry-v1` | `4142b0dd89fab1dff745865104d4f4aefe9c9ee1` | #130 |
| `security/security-decision-contract-alignment` | `0be5e964591139f3ac6e1fda324aff337975932c` | #19 |
| `security/semver-safe-audit-remediation` | `61493bd36f945a7992979ffafc5862b606cd05fd` | #160 |
| `security/semver-safe-transitive-audit-remediation` | `c14f500eef2c05d62ea975a010c9ff05d87214f1` | #163 |
| `security/shared-portable-path-validator` | `93b42540956ff531d99c3c7a8abddbff425d401b` | #49 |
| `security/snapshot-adapter-request-integration` | `35c56b8b3104dad6a7cb8f5e1ebe22f08603f826` | #32 |
| `security/snapshot-bound-approval-store-v1` | `13e286f29d110e96fe80e2c87a3f75954ba20da3` | #125 |
| `security/snapshot-capture-request` | `ae730c9c92e22d11780c77f095c9f4eec044bb3e` | #30 |
| `security/snapshot-capture-trust-boundary-audit` | `fb2068ed28b2295045c037fcab747ce551b92efc` | #127 |
| `security/snapshot-contract-builder` | `81a1593dff46d143948efe98da2ca59f2007b6f1` | #28 |
| `security/snapshot-identity-captured-length` | `3394e0d515a109f3c920052a4f416b37e9ca410d` | #36 |
| `security/snapshot-mutation-detection` | `450f2968af7294a8d8f2e8a92cd2779aede630db` | #40 |
| `security/snapshot-mutation-detection-tests` | `1c57f24a236ef945076060dd440d7841abdf360c` | #41 |
| `security/snapshot-payload-validation` | `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6` | #27 |
| `security/snapshot-rename-race-assert-success` | `8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca` | #43 |
| `security/snapshot-rename-race-tests` | `12354f7e0cbc2a941f93fe3987f9276625b6712d` | #42 |
| `security/sqlite-storage-bounds` | `28b6dedb25fc01037208891d717f6aead8bd07b0` | #90 |
| `security/strict-unified-diff-validation` | `0f150641e8eba9b1e5b5bf7605c3533cf952dcf3` | #23 |
| `security/typescript-eslint-v7-remediation` | `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0` | #161 |
| `security/typescript-eslint-v8-remediation` | `198645acb8639362c28032387044ff9ace5b930b` | #162 |
| `security/typescript-operation-regression-gate` | `c259f411f233d8ccdc915eb3feb94c8841daab3b` | #99 |
| `security/windows-bounded-file-snapshot` | `d9a0692ef8733891a7ad584c6cabf9459a32d8cc` | #53 |
| `security/windows-ffi-x64-abi` | `ec043f92a77f97f13397ae68798a2f0a2d8a1878` | #64 |
| `security/windows-file-id-info` | `20f4a792a407835d07bc76b093b4c3406e4d7598` | #66 |
| `security/windows-native-root-prototype` | `63f999c9143a9b4b817415a49ce67bec3554081e` | #52 |
| `security/windows-ntfs-allowlist` | `31f5db7455da188ef00997a4c37280049e01e826` | #67 |
| `security/windows-path-validation-cases` | `4ca1bd706f37fcb03bb994c32af94acd487b2f5e` | #45 |
| `security/windows-root-handle-acquisition-gate` | `a4479cdf55f4d1147c38e23d1cfdfade132e9519` | #47 |
| `security/windows-root-handle-proof` | `25fad5b61eea19113c4e2f11b216765024cf07ad` | #51 |
| `security/windows-snapshot-acquisition-design` | `94ce517b222be04dd331958f2135c7d681904dad` | #44 |
| `security/windows-superscript-device-names` | `556b740df65b51841acb44c5cfe6bf7fd7f7744f` | #48 |
| `security/workspace-snapshot-adapter-contract` | `700bdbd6422c07baa6d2849c38493d5f002f16e6` | #29 |
| `security/workspace-snapshot-adapter-research` | `47b07b50526db530a96d7691fe05e934be932c94` | #26 |
| `security/workspace-snapshot-contract-v1` | `b073397fc0438d5913a71682aeb466104333c22e` | #25 |
| `test/authority-artifact-verification-contract` | `71bfe8cda54cc58f60f0028e970f70fa6819e428` | #147 |
| `test/authority-v2-adversarial-handler` | `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f` | #137 |
| `test/canonical-action-digest-edge-vectors` | `6f15b760e88f10650844a82dbdabe1afe9f8a8fe` | #182 |
| `test/linux-bind-mounted-workspace-root` | `ddee8b86b00debbf55912540df986b273ec832dd` | #121 |
| `test/linux-distinct-filesystem-mount-boundary` | `a816d32c01b9bc910d0345f7648b74e823299e69` | #72 |
| `test/linux-real-bind-mount-boundary` | `dc5f51419261011d4971076693457bcec7562e17` | #71 |
| `test/linux-tmpfs-mount-boundary` | `143587fcd6394dea41f886d9a7957f147761711d` | #116 |
| `test/linux-tmpfs-workspace-root` | `27e565bd3da80b797766ad2cb27aad648e7416b3` | NO exact-head match; #118 (PR head 10474957bcd2, merged) |
| `test/macos-15-firmlink-matrix` | `fac19f4c2aaef0bfd5e570dd3b93ff741760db61` | #112 |
| `test/macos-26-intel-firmlink-matrix` | `6f0979aa9a78030d8cc29d44c799a37bb3a6b5d1` | #111 |
| `test/macos-bulk-record-parser-hardening` | `e5aa965e1e994012a3d766c720acf541c533b387` | #105 |
| `test/macos-bulk-record-parser-hardening-v2` | `3c059e741ce5b1b6c122af66320d17ff77e45c49` | #107 |
| `test/macos-diagnostic-c-record-fixtures` | `52742a9fc61144b6a5356a632a02292cad39a111` | #176 |
| `test/macos-firmlink-extended-bulk-evidence` | `bee16c6261bbe614010d407626f3b8b8292bd586` | #106 |
| `test/macos-firmlink-volume-boundary` | `eb0928ff1519b6c3606823ff41433fbc8ecf2004` | #73 |
| `test/macos-intermediate-directory-swap-race` | `147164f5e28359dc4a3cbb59bc43d8c38c57eb8a` | #56 |
| `test/macos-nested-apfs-mount-boundary` | `b9159e4f41f4338c0386022f293743e41b45c94a` | #69 |
| `test/macos-nested-firmlink-preflight` | `db225ce9e29b73d92afd095b7b028d2fa45f29d8` | #108 |
| `test/macos-nested-system-data-mappings` | `b432bb3b801863fa1801e034e5f5395eb5744347` | #173 |
| `test/macos-openat-resolve-beneath-firmlink` | `9786b155d7716fdf9699fd86fc593f4b90307d2e` | #110 |
| `test/windows-final-file-mutation-race` | `cb1abd47e7d64d59e2bf40784ed9e3d6e09daefc` | #59 |
| `test/windows-intermediate-reparse-race` | `83361a5232c890b5872a388b800973b47d5c41a2` | #57 |
| `test/windows-junction-race-retry` | `2471e6ea950c6ca24895e02982c936f0dff47d20` | #119 |
| `test/windows-obj-dont-reparse-runtime-probe` | `b755cda86acdd74b870f55391904fe3fe1d1487b` | #184 |
| `test/windows-preexisting-share-conflict` | `94cf0ee88fb34b211b6ba373a0dd78dae854e880` | #65 |
| `test/windows-real-volume-mountpoint` | `cefa258e8255bd79d4ce0fdf583fb70db097c210` | #70 |
| `test/windows-sdk-abi-probe` | `e8ad9e7925d31c399d00e16d8d586fd27d176520` | NO exact-head match; #117 (PR head 34392a159416, merged) |
| `test/windows-symlink-reparse-coverage` | `2a7df8bf2d89d95609e78791af262a0bb4b9d2a8` | #58 |
| `test/windows-volume-mountpoint-coverage` | `9cdea67da8f5331254fec2141458a36c4c6a152b` | #60 |

### Updated coding-review queue

1. **PR #177** — TypeScript sidecar decision binding and duplicate JSON handling; review exact current head, decoded-key behavior, response/proposal binding, mutation races, tests and CI.
2. PR #182 — canonical action digest edge vectors; verify cross-language canonicalization, numeric/string edge cases and shared fixtures.
3. PR #183 — required security-decision message; verify Rust/schema/TypeScript parity and missing/empty/whitespace cases.
4. PR #178 follow-up — add bounded object-member accounting and positive sibling-scope/array-object tests; run Rust Core Tests and Contract Validation on the exact updated head.
5. Review unmatched/stale-head branches in the census above, then continue remaining current-head PR branches; prioritize approval, sidecar and native filesystem security boundaries.
6. Obtain independent native/security and dependency reviews separately; reconcile parent stacks and complete secondary audit before cleanup.

**Execution result:** PR #178 received a fresh exact-current-head scoped review and the branch census was refreshed. No PR was merged/closed, no branch was deleted, and no production capability was enabled. **All branches reviewed: NO.**


## Current-head scoped review — PR #177 TypeScript sidecar decision binding (2026-12-06)

- Reviewed PR #177 at exact current head `6b753f7ca3db625dd31aeed5e0ecebc2980bcefd`; branch `fix/typescript-sidecar-proposal-binding-and-json-duplicates`. Changed files: `src/core/rustSidecarClient.ts`, `src/__tests__/rustSidecarClient.test.ts`, and `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- **Blocking decision-binding finding:** `evaluate()` captures only the proposal ID synchronously, then passes the caller-owned mutable `proposal` object by reference to `request()`. `request()` awaits `ensureStarted()` before calling `exchange()`, and `exchange()` serializes the message with `JSON.stringify` only after that await. During cold start/handshake, the caller can mutate nested decision-relevant fields while preserving the same proposal ID. Rust can therefore evaluate a different action from the state supplied when `evaluate()` was invoked, while the client only checks the originally captured ID. Request a complete synchronous JSON snapshot before the first await; derive the expected proposal ID from that same snapshot; send only the snapshot. Add a cold-start regression that mutates a nested action field before handshake completion and verifies the original snapshot is sent (or the call safely rejects).
- Other checks passed at source-review level: raw response frames are scanned before `JSON.parse`; keys are decoded before Set comparison; nested arrays/objects are visited; trailing content and nesting over 128 are rejected; proposal IDs use a 1–128 ASCII allowlist that rejects LF, CR, U+2028 and U+2029. Tests cover duplicate envelope and nested decision keys, escaped-equivalent keys, excessive nesting, mismatched response/proposal IDs, and invalid proposal-ID line terminators.
- Non-blocking resource follow-up: the per-object `Set<string>` has no member-count budget. A key-dense frame can amplify transient allocation relative to the 12 MiB frame limit. Add a per-object or total-key budget and boundary tests; coordinate with Rust PR #178. Add positive controls for same-named keys in separate sibling objects.
- Exact current-head workflow lookup returned no PR/push workflow runs. The only exact-head check is GitGuardian Security Checks, success (10 commits scanned, no secrets detected). TypeScript CI #47479024222 passed Node 20 and Node 22, three suites and 47 tests each on earlier code head `088b6e68c83c45b71c4c708843ece2182094c0fb`; current head includes later documentation commits and has no new exact-current-head TypeScript run.
- Declared base `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`: **10 ahead / 0 behind**. Live parent `d5133c1e58e54982173035c223a993d6eab8b09f`: **10 ahead / 26 behind**, merge base `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; GitHub reports `mergeable=false`.
- No independent review approval is present; the two recorded review submissions are author-associated COMMENTs, and there are no inline review threads. Review comment: [PR #177 current-head review](https://github.com/Veeresh-11/Loco-Agent/pull/177#issuecomment-7452069305).
- Disposition: request the complete-proposal snapshot fix and regression before accepting decision binding. Keep PR #177 open pending fix, exact-head TypeScript CI, parent ancestry reconciliation and independent security review.

### Updated coding-review queue

1. **PR #182** — canonical action digest edge vectors; review canonicalization parity, numeric/string edge cases, shared fixtures and exact-head CI.
2. PR #183 — required security-decision message; verify Rust/schema/TypeScript parity and missing/empty/whitespace cases.
3. PR #177 follow-up — snapshot the complete proposal synchronously before the first await and add mutation-window regression; then rerun exact-head TypeScript CI.
4. PR #178 follow-up — bound object-member accounting and add positive sibling-scope/array-object tests; run Rust Core Tests and Contract Validation on the exact updated head.
5. Review unmatched/stale-head branches in the current census; prioritize approval, sidecar and native filesystem security boundaries.
6. Obtain independent native/security and dependency reviews separately; reconcile parent stacks and complete secondary audit before cleanup.

**Execution result:** PR #177 received an exact-current-head source/test review. A blocking mutable-proposal race was identified and documented in the PR; no code change was made in this review pass. Exact-current-head TypeScript CI is absent, and the branch diverges substantially from the live parent. The branch census remains 193 branches / 189 PR records / 184 exact head matches / 9 unmatched heads. **All branches reviewed: NO.** No PR was merged/closed and no branch was deleted.


## Current-head scoped review — PR #182 canonical action digest edge vectors (2026-12-06)

- Reviewed exact current head `6f15b760e88f10650844a82dbdabe1afe9f8a8fe` on `test/canonical-action-digest-edge-vectors`. Changed files include the normative shared fixture, TypeScript/Node/Python consumers, Rust fixture consumer, CI workflow/test discovery wiring, Jest roots and the security design record.
- No blocking defect was found in the shared vector set. It covers Unicode UTF-8 byte lengths; absent versus present-empty optional string; empty args versus one empty arg; one argument containing spaces versus multiple args; argument order; changed field values; and variant tags. TypeScript, Node 24, Python and Rust all consume the same JSON fixture. Rust checks fixture version 1, duplicate names, each digest and declared distinct-pair references. Production digest prefix, tags, field order, u64 encoding, option markers and string encoding are unchanged.
- **Cross-language API hardening follow-up:** TypeScript `u64(value: number | bigint)` calls `BigInt(value)` and `DataView.setBigUint64` without range/safe-integer validation. The latter wraps modulo 2^64; negative/out-of-range values can encode rather than reject, and unsafe JS numbers may lose integer precision. Python explicitly rejects outside 0..2^64-1 and Rust uses `u64`. Recommend accept bigint for full u64 with range checks, or restrict number inputs to safe nonnegative integers; add tests for 0, u64::MAX where representable, -1, 2^64 and unsafe JS numbers. Recorded in [PR #182 review comment](https://github.com/Veeresh-11/Loco-Agent/pull/182#issuecomment-7452103525).
- Exact current head has no PR/push workflow runs. Its only check-run is GitGuardian Security Checks (success; 16 commits scanned, no secrets detected). Earlier code head `fb93608d8282e620b51f78aa9fde7b9e3e3b19f9` passed Contract Validation #47479092819, Rust Core Tests #47479092891 (9/9) and Authority Native Artifact Builds #47479092923. Those runs predate the new Python example/Jest discovery and workflow path-filter wiring; they do not validate that these newly included test consumers are actually collected. Fresh Contract Validation and TypeScript Node 20/22 CI are required for that wiring.
- Declared base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`: **16 ahead / 0 behind**. Live parent `d5133c1e58e54982173035c223a993d6eab8b09f`: **16 ahead / 4 behind**, merge base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`; GitHub reports `mergeable=false`.
- One existing review submission is an author-associated COMMENT; no independent approval or inline review threads. Keep PR #182 draft/open pending exact-head workflow validation, parent ancestry reconciliation, u64-domain follow-up and independent review. Digest identifies canonical action bytes only, not approval, identity or authorization.
- No production digest encoding was modified in this review pass.

### Refreshed branch-head census — 2026-12-06

- Re-enumerated both GitHub branch pages and both all-state PR pages: **193 branches**, **189 PR records**, **184 exact branch-head/PR-head matches**, and **9 branches with no exact matching PR head**.
- Exact head match is an association only, not evidence of code review. Previous review findings apply only to their recorded SHAs; moved heads require refresh.
- **All branches reviewed: NO.** Full branch inventory follows.

| Branch | Current head SHA | Exact matching PR / mismatch |
|---|---|---|
| `architecture/action-contracts` | `9ed6d8d4d5114d955c776cacf36edbd49334ebf0` | #10 |
| `architecture/polyglot-foundation` | `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8` | #9 |
| `build/authority-native-artifact-matrix` | `d5133c1e58e54982173035c223a993d6eab8b09f` | #140 |
| `ci/automated-quality-gates` | `a86ab0488cda6d67fae63e6a3c881bbef4e97936` | #2 |
| `ci/enforce-immutable-authority-action-pins` | `bfcac60fac94875c3c369c585ecc6980ae3a4855` | #144 |
| `ci/lock-authority-cargo-dependencies` | `823fd21c1ca59579c847720b91e5fa4c00fc6f5f` | #153 |
| `ci/native-filesystem-platform-matrix` | `480ac803f27096606724b09a6cb49918a32ca53e` | NO exact-head match; #113 (stale 6411f55e7149, merged) |
| `ci/pin-authority-workflow-actions` | `5385c688eb3abd14a39a61425b56d51de48bbc4d` | #143 |
| `ci/pin-rust-toolchain-version` | `650092221dce59a3012e6eb766573b6ad5d52e26` | #152 |
| `ci/pin-rust-toolchain-version-reconciled` | `7be871ccaf5995515ad3efbf071f43c33321f9f6` | #187 |
| `ci/rust-core-tests` | `3df285889d0cb4215c614fd13bf60d69314bac76` | #14 |
| `ci/ubuntu-version-matrix` | `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef` | #115 |
| `ci/vsix-package-boundary` | `e55f4ccb47b6d9ec08816f28d8f455fd6ee8a19c` | #154 |
| `consolidation/validated-feature-stack` | `f52649e2a0338193b69bb493fa4bd2fc0c5853c3` | #6 |
| `contract/workspace-read-request-v1` | `22f1afa86f76e5eb57e2c3591b7b1c8244943c01` | #96 |
| `design/approval-snapshot-binding-v1` | `b685ce55cbb59d6da3e215ab00f30af63ac5e703` | #124 |
| `design/authenticated-approval-boundary` | `10102fa6bca5eedd92839f098e921dadd57ab210` | #81 |
| `design/authority-approval-binding-v1` | `bd72f94cf00fea272e1df9987cf60849969e30e5` | #149 |
| `design/authority-approval-issue-consume-contract` | `25c15b442f1afa2994caed2039b7735a5cff9bfa` | NO matching PR head |
| `design/authority-workspace-protocol-v1` | `a5e3cc4ffd3342bf71bb1ca9e8a1bfc4a2293a22` | #132 |
| `design/rust-authority-snapshot-integration` | `17ab28990bda36fd223cecf7e543ddd40bd1251b` | #129 |
| `design/rust-handle-relative-write-commit-v1` | `2fa53fb7e11c0178262c806368882dbdc30a201b` | #188 |
| `design/rust-sidecar-stdio-protocol` | `4040958a9744d67799cceeacd12bd57ff410e0e6` | #92 |
| `design/secure-workspace-read-acquisition` | `4acbee29e26fc93896c9f74c6adffe89f4c555cc` | #97 |
| `docs/accurate-capabilities-and-limitations` | `bd561a604a29aa52f5fca8c938419ba683c20d74` | #1 |
| `docs/authority-attestation-verification-readiness` | `71523ae58a98a8faf168094b38ab98cd8fefee68` | #146 |
| `docs/authority-runtime-verification-contract` | `71e64e8ce84da231c0222b20fca987d30b6543d1` | #142 |
| `docs/complete-typescript-operation-inventory` | `54344f0bb7b9a18c91b26d87c5835ff7b5502ef3` | #98 |
| `docs/local-storage-ipc-security-boundary` | `621ebcdc346f77048a3c8a76a89738ec833006a1` | #91 |
| `docs/macos-firmlink-xnu-security-audit` | `eac0b15c7aec023f4240aaed18ca2f1ea194019a` | #109 |
| `docs/macos-volume-boundary-validation` | `f33e6bcf9a5f7bc17625afec2544b25c1e82ce73` | #78 |
| `docs/native-filesystem-roadmap-status-2026-11-24` | `c28d09b5671952889b1a376c5c1606b3379d4b34` | #123 |
| `docs/project-progress-tracker` | `ede69fbb2e3bb6b53ecdb7a98a4905da3d21fdbd` | #148 |
| `docs/protocol-v2-production-integration-gap` | `02148859b1310fd5c4da919032681c19fa9f87de` | #139 |
| `docs/reconcile-project-roadmap-2026-11-24` | `4a013692e3ddc4e8adb29ca3e6f425ef40c34610` | #122 |
| `docs/release-status-readme-accuracy` | `459370a9f031b57919a283a5e9c2abbd1b7e4203` | #167 |
| `docs/roadmap-snapshot-approval-status-2026-11-24` | `3374c1eeba68962f5413ef9039cfa5b494b23e7b` | #126 |
| `docs/tracker-mainline-reconciliation` | `b1b2ebd8035fbed2e966db971c4fc5a751af5613` | #172 |
| `docs/typescript-privileged-operation-inventory` | `c953b8ccc4cb729a70c2281b5de6324f7c8946dd` | #95 |
| `docs/update-authority-roadmap-stages` | `ac326d40baacbab266dc5f06ca7c8da62862c7a9` | #134 |
| `docs/windows-nt-ffi-sdk-audit` | `2c878152d06301f5cd84ab0d14083bf04d3f3e09` | #114 |
| `feat/macos-bulk-firmlink-preflight` | `d4b5674c0f520fc0264fa8ca858ef038d7796820` | #104 |
| `feat/macos-bulk-firmlink-preflight-rebase` | `bf2d918a761f8b2ef5f93316674f293a63046e80` | NO matching PR head |
| `feat/macos-firmlink-runtime-capability` | `5d86763b7fad3c32b4f1682c2f328a1a8bb0c0cb` | #103 |
| `feat/real-streaming-provider-tests` | `7ce37bbc8ef3d46a57487f5c251be2ccb8f571aa` | #4 |
| `feat/retrieval-evaluation-baseline` | `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614` | #5 |
| `feat/rust-sidecar-stdio-server` | `4d70f8ee12c063347fbaa712c1c80d0371e00e4c` | #93 |
| `feat/safe-patch-preview-rollback` | `d75ddc50268f24665106c99eb5390a5dee0a442c` | #3 |
| `feat/typescript-rust-sidecar-client` | `a5a9744ab6c268a5b5ba02fe173592c6fcbbb0d8` | #94 |
| `fix/audit-event-contract-parity` | `1a15bd9e31ddb18856d7c6c4ed340fa94a6101c8` | #181 |
| `fix/authority-action-pin-validation-checkout` | `bc774e6ccbc6bb9861e922486feb72972d80af18` | #145 |
| `fix/canonical-proposal-id-validation` | `93804740750a37d364361691ff040afb49ab46cb` | #179 |
| `fix/linux-snapshot-exact-read-length` | `ce6accc4ca83e1ee4b963da2a631a9d34feeebd6` | #62 |
| `fix/macos-diagnostic-probe-record-bounds` | `14471ad8bdf5b0b4c84c6134398d621bb1e9fb08` | #174 |
| `fix/macos-diagnostic-probe-record-bounds-v2` | `8e27b53a034ff23e897b294ff888eef5a9330894` | #175 |
| `fix/native-filesystem-fixture-cleanup` | `ad5d077fc0b8827c55ea69a29dcb6a0da888e108` | #185 |
| `fix/native-filesystem-fixture-teardown-verification` | `ae6fc708e1053f46edf1f4ebbc2c5ec2a03fb7c1` | #186 |
| `fix/retrieval-evaluation-dedup` | `c9de1650dc383dceaf9288d119ba077b585067fc` | #7 |
| `fix/rust-authority-duplicate-json-key-rejection` | `7b2eafd2dd845b502957d99d95bee4caa0cdbfd0` | #178 |
| `fix/security-decision-required-message` | `b38d38a63c0e0afdb1ecaae6643309556a2b2985` | #183 |
| `fix/typescript-portable-path-c1-controls` | `7477b4146be22b75d39c5096d22256018710b4a0` | #138 |
| `fix/typescript-sidecar-ci-scope` | `590ba5c5462223b21e85e6484357f7fbbed32e81` | NO matching PR head |
| `fix/typescript-sidecar-proposal-binding-and-json-duplicates` | `6b753f7ca3db625dd31aeed5e0ecebc2980bcefd` | #177 |
| `fix/v2-relative-path-byte-limit` | `a877fa7e796a0ece1cf6d29406045afdf232f995` | #180 |
| `fix/windows-ffi-abi-push-trigger` | `e167e1395b5feb541c81f341a64c3b02b04bf799` | #191 |
| `hardening-path-boundary-tests` | `392cd82af24d9bb34fcaf8a992cfbc8e4a8dea09` | #8 |
| `impl/authority-approval-protocol-v21-rebased` | `8f5bdc351896962d052058353cdf33acf88e1aa5` | NO matching PR head |
| `impl/authority-approval-protocol-v21` | `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e` | #151 |
| `impl/authority-approval-registration-binding` | `387ea67fc6bae0d8352e566890f0b7b195c6dbcf` | #150 |
| `impl/authority-protocol-v2-dtos` | `805c4fb3cbacfd8f79da87faa06c06342ff3a269` | #133 |
| `impl/authority-protocol-v2-session-state` | `d75cdf81b8e6b372def6cde9a63830ddccc7e620` | #135 |
| `impl/typescript-authority-protocol-v2-client` | `328ad3d338f7da9cf31ec3aa72be531ad4a2e615` | #136 |
| `integration/approval-retention-reconciled` | `a28e8d2172774c1deb6d1ab559626a8c85c6c0d5` | #189 |
| `integration/approval-sqlite-bounds-reconciled` | `6b5b39cb38c1f29650fe762f2448e6568f2b7349` | #190 |
| `integration/snapshot-approval-native-stack` | `14ce4d420c401d3e5ddf4e1983e7816de8974444` | #128 |
| `investigate/macos-apfs-volume-identity` | `dc3de28df3b7e4ad19db5f01ddd7f4664cc862a5` | #76 |
| `investigate/macos-fcntl-nofirmlink` | `cdaf70e0fa835f8df61ae13148721f782bcbe779` | #102 |
| `investigate/macos-firmlink-native-records` | `09d9e66718589ae1e10fc36d8adcf001cc74873d` | #75 |
| `investigate/macos-stat-firmlink-flags` | `52202489cb1deafe0cadf8e45b6c4a906a5ce7b2` | #100 |
| `main` | `3f60ddc6a9d6ed5c0137be34540f317342e96046` | NO matching PR head |
| `security/action-approval-binding` | `28a0c286fd11a650ba6fd7bfa2a72385d9130b43` | #15 |
| `security/approval-monotonic-deadlines` | `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602` | #86 |
| `security/approval-snapshot-binding` | `94f73c4163f2e9e3fa520e780b00f77cf4d65309` | NO matching PR head |
| `security/approval-store-concurrent-consumption` | `d2aa4476c85337b64376b4b9eafae101c3173e0c` | #80 |
| `security/approval-store-input-bounds` | `a92416b43e1a4755c20ea3b264130848770c10c6` | #79 |
| `security/audit-event-contract-validation` | `f2317609132a3e6bc5e5e5f2df9b5e5003923ad5` | #20 |
| `security/authority-build-provenance-attestations` | `171f3c3d4197b463135baf8fd0b018c39a2d3ec5` | #141 |
| `security/azure-identity-4131-msal51-node20-candidate` | `96dda1f0ddb81dbc6b4f7ce56b023bef55cfdd47` | #170 |
| `security/azure-identity-4141-msal71-candidate` | `3e002b0d49383fd2515cc2389d4981753f8a1b4f` | #169 |
| `security/azure-msal-uuid-remediation` | `3350ef8c336efa11a37e81a21c65d3c141bb6f0d` | #159 |
| `security/azure-node20-compatible-candidate` | `6025b8ffed313db2828161687c5359a38bf2b814` | #166 |
| `security/bound-approval-challenge-cache` | `12fe399c5c59cda18a5bb41ee26c28c130970e4b` | #88 |
| `security/bounded-filesystem-ops` | `cd4b1093d673851ea9cccafea06ed93399477f79` | #13 |
| `security/brace-expansion-node20-candidate` | `513f4a640c277a146f59c43da017512af233d52d` | #164 |
| `security/canonical-action-digest-v1` | `ac55ef066da67ac41bc67237b2533c5b99f3f15b` | #17 |
| `security/controlled-write-design` | `d160b4b414e3162ccd4dfe064b839028e409d661` | #24 |
| `security/cross-language-contract-verification` | `18706772f4c78c917a0db7870da512c44c66fd9c` | #18 |
| `security/fifo-snapshot-rejection-test` | `4e50bc372ba1c3ea27a525737da2712fe09e4118` | #39 |
| `security/glob-minimatch-node20-candidate` | `562bad242a10ce0dadddfa980441dd8572a4d943` | #165 |
| `security/invalidate-approval-challenges-on-restart` | `055a36b0a6eb8a3696c549f821c3b02e819e82dd` | #85 |
| `security/isolate-vsce-node22-toolchain` | `a57073ec581cd15ff022c63429f7c760fe1ef709` | #171 |
| `security/linux-intermediate-directory-race-tests` | `c4371895e3d7e447aa05c5a694f2c6d76575c186` | #55 |
| `security/linux-no-mount-crossing` | `31f7bc93702ba393d87ce9650f339c92d327ba68` | #63 |
| `security/linux-openat2-acquisition-design` | `fa98375916c77e4ac99dc71f65b38a4aac2e3e20` | #33 |
| `security/linux-openat2-snapshot-adapter` | `aed9b690a930168f70a2c9be9bc8ed3f71a524f6` | #34 |
| `security/linux-root-handle-acquisition` | `03c07d372193a38c5e40d34bb00da791fb52897b` | #50 |
| `security/linux-snapshot-adversarial-tests` | `10a0762ab93f9f6f9491b21e48429cf28efde0f2` | #35 |
| `security/macos-apfs-filesystem-admission` | `d8efb1841a141319317987746e2e9fbdbc2914ec` | #68 |
| `security/macos-firmlink-volume-identity` | `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` | #77 |
| `security/macos-handle-snapshot-adapter` | `ef155b669cd82a1b502a3790efd282034adfc483` | #54 |
| `security/msal-uuid-11-node20-candidate` | `f718d30afa0d2571fdd5110ce9ed029cad59c80c` | #168 |
| `security/native-filesystem-api-review` | `e7dab6d7f39916b17253d79323fd498fbff9149e` | #61 |
| `security/native-workspace-adapter-factory-v1` | `f7693d3739db00de7784e7415d2e68ef71decfe1` | #131 |
| `security/nonblocking-snapshot-open` | `c5c851a902f9514c8505492fc60edc2afefba7a5` | #38 |
| `security/npm-audit-report` | `96bf0598bb15fc0b9e76f92ad55ff97055f030e8` | #155 |
| `security/npm-lockfile-reconciliation` | `29f6d2a62608f9b57a15b97ba5f0e9fd8850f07c` | #156 |
| `security/npm-semver-remediation` | `30964e93f1e6523ef0c6466a9208df9e1e5c4aed` | #157 |
| `security/patch-proposal-validation` | `37ea33ffe9be17b1fdbd2bd3f4095556e376a0d7` | #22 |
| `security/persistent-approval-replay-store` | `4b8b7fe42c7ce2ab7398951dd77006d6772d0995` | #16 |
| `security/persistent-approval-retention` | `a92c56678eaa9dfb11826cb04b04c96c8b2c3252` | #89 |
| `security/platform-authenticator-review` | `a53dc3190b7ef6c00243d997e432355f164e04aa` | #87 |
| `security/portable-invalid-character-tests` | `92870126190dbafab247cb05957e6f7e6e748f0d` | #46 |
| `security/portable-snapshot-path-hardening` | `7bbfb77e4068038eade910115db67621704d65ef` | #31 |
| `security/random-approval-challenge-nonce` | `f4cc7426cf7e7f2be06f87cb9249a00ccbd95a0f` | #84 |
| `security/reject-hardlinked-snapshot-targets` | `4ff60bd3c0b4691aa8d3df27a5ff928819875045` | #37 |
| `security/remove-unused-uuid` | `62c46a0fab38dc40affc0eacff0040fda3bac835` | #158 |
| `security/rust-audit-event-dto` | `3848db1aa6989d36ec32e7b98a2ebce1ecdc2416` | #21 |
| `security/rust-core-policy-prototype` | `a69941d7bd540e5524e5d3750c55a6346225518b` | #11 |
| `security/rust-owned-approval-clock` | `2b19247d975ba7800ec2a030d0d94366aeaf2665` | #83 |
| `security/rust-workspace-path-validation` | `76e770b305a7433e493c037853c571f466e5006a` | #12 |
| `security/rust-workspace-registry-v1` | `4142b0dd89fab1dff745865104d4f4aefe9c9ee1` | #130 |
| `security/security-decision-contract-alignment` | `0be5e964591139f3ac6e1fda324aff337975932c` | #19 |
| `security/semver-safe-audit-remediation` | `61493bd36f945a7992979ffafc5862b606cd05fd` | #160 |
| `security/semver-safe-transitive-audit-remediation` | `c14f500eef2c05d62ea975a010c9ff05d87214f1` | #163 |
| `security/shared-portable-path-validator` | `93b42540956ff531d99c3c7a8abddbff425d401b` | #49 |
| `security/snapshot-adapter-request-integration` | `35c56b8b3104dad6a7cb8f5e1ebe22f08603f826` | #32 |
| `security/snapshot-bound-approval-store-v1` | `13e286f29d110e96fe80e2c87a3f75954ba20da3` | #125 |
| `security/snapshot-capture-request` | `ae730c9c92e22d11780c77f095c9f4eec044bb3e` | #30 |
| `security/snapshot-capture-trust-boundary-audit` | `fb2068ed28b2295045c037fcab747ce551b92efc` | #127 |
| `security/snapshot-contract-builder` | `81a1593dff46d143948efe98da2ca59f2007b6f1` | #28 |
| `security/snapshot-identity-captured-length` | `3394e0d515a109f3c920052a4f416b37e9ca410d` | #36 |
| `security/snapshot-mutation-detection` | `450f2968af7294a8d8f2e8a92cd2779aede630db` | #40 |
| `security/snapshot-mutation-detection-tests` | `1c57f24a236ef945076060dd440d7841abdf360c` | #41 |
| `security/snapshot-payload-validation` | `2e69cfb959f8b9dd65a44f131e5f1aec3bdf63d6` | #27 |
| `security/snapshot-rename-race-assert-success` | `8d5d98f0e470f4d4dcd1fbb5c89061afcdf764ca` | #43 |
| `security/snapshot-rename-race-tests` | `12354f7e0cbc2a941f93fe3987f9276625b6712d` | #42 |
| `security/sqlite-storage-bounds` | `28b6dedb25fc01037208891d717f6aead8bd07b0` | #90 |
| `security/strict-unified-diff-validation` | `0f150641e8eba9b1e5b5bf7605c3533cf952dcf3` | #23 |
| `security/typescript-eslint-v7-remediation` | `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0` | #161 |
| `security/typescript-eslint-v8-remediation` | `198645acb8639362c28032387044ff9ace5b930b` | #162 |
| `security/typescript-operation-regression-gate` | `c259f411f233d8ccdc915eb3feb94c8841daab3b` | #99 |
| `security/windows-bounded-file-snapshot` | `d9a0692ef8733891a7ad584c6cabf9459a32d8cc` | #53 |
| `security/windows-ffi-x64-abi` | `ec043f92a77f97f13397ae68798a2f0a2d8a1878` | #64 |
| `security/windows-file-id-info` | `20f4a792a407835d07bc76b093b4c3406e4d7598` | #66 |
| `security/windows-native-root-prototype` | `63f999c9143a9b4b817415a49ce67bec3554081e` | #52 |
| `security/windows-ntfs-allowlist` | `31f5db7455da188ef00997a4c37280049e01e826` | #67 |
| `security/windows-path-validation-cases` | `4ca1bd706f37fcb03bb994c32af94acd487b2f5e` | #45 |
| `security/windows-root-handle-acquisition-gate` | `a4479cdf55f4d1147c38e23d1cfdfade132e9519` | #47 |
| `security/windows-root-handle-proof` | `25fad5b61eea19113c4e2f11b216765024cf07ad` | #51 |
| `security/windows-snapshot-acquisition-design` | `94ce517b222be04dd331958f2135c7d681904dad` | #44 |
| `security/windows-superscript-device-names` | `556b740df65b51841acb44c5cfe6bf7fd7f7744f` | #48 |
| `security/workspace-snapshot-adapter-contract` | `700bdbd6422c07baa6d2849c38493d5f002f16e6` | #29 |
| `security/workspace-snapshot-adapter-research` | `47b07b50526db530a96d7691fe05e934be932c94` | #26 |
| `security/workspace-snapshot-contract-v1` | `b073397fc0438d5913a71682aeb466104333c22e` | #25 |
| `test/authority-artifact-verification-contract` | `71bfe8cda54cc58f60f0028e970f70fa6819e428` | #147 |
| `test/authority-v2-adversarial-handler` | `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f` | #137 |
| `test/canonical-action-digest-edge-vectors` | `6f15b760e88f10650844a82dbdabe1afe9f8a8fe` | #182 |
| `test/linux-bind-mounted-workspace-root` | `ddee8b86b00debbf55912540df986b273ec832dd` | #121 |
| `test/linux-distinct-filesystem-mount-boundary` | `a816d32c01b9bc910d0345f7648b74e823299e69` | #72 |
| `test/linux-real-bind-mount-boundary` | `dc5f51419261011d4971076693457bcec7562e17` | #71 |
| `test/linux-tmpfs-mount-boundary` | `143587fcd6394dea41f886d9a7957f147761711d` | #116 |
| `test/linux-tmpfs-workspace-root` | `27e565bd3da80b797766ad2cb27aad648e7416b3` | NO exact-head match; #118 (stale 10474957bcd2, merged) |
| `test/macos-15-firmlink-matrix` | `fac19f4c2aaef0bfd5e570dd3b93ff741760db61` | #112 |
| `test/macos-26-intel-firmlink-matrix` | `6f0979aa9a78030d8cc29d44c799a37bb3a6b5d1` | #111 |
| `test/macos-bulk-record-parser-hardening` | `e5aa965e1e994012a3d766c720acf541c533b387` | #105 |
| `test/macos-bulk-record-parser-hardening-v2` | `3c059e741ce5b1b6c122af66320d17ff77e45c49` | #107 |
| `test/macos-diagnostic-c-record-fixtures` | `52742a9fc61144b6a5356a632a02292cad39a111` | #176 |
| `test/macos-firmlink-extended-bulk-evidence` | `bee16c6261bbe614010d407626f3b8b8292bd586` | #106 |
| `test/macos-firmlink-volume-boundary` | `eb0928ff1519b6c3606823ff41433fbc8ecf2004` | #73 |
| `test/macos-intermediate-directory-swap-race` | `147164f5e28359dc4a3cbb59bc43d8c38c57eb8a` | #56 |
| `test/macos-nested-apfs-mount-boundary` | `b9159e4f41f4338c0386022f293743e41b45c94a` | #69 |
| `test/macos-nested-firmlink-preflight` | `db225ce9e29b73d92afd095b7b028d2fa45f29d8` | #108 |
| `test/macos-nested-system-data-mappings` | `b432bb3b801863fa1801e034e5f5395eb5744347` | #173 |
| `test/macos-openat-resolve-beneath-firmlink` | `9786b155d7716fdf9699fd86fc593f4b90307d2e` | #110 |
| `test/windows-final-file-mutation-race` | `cb1abd47e7d64d59e2bf40784ed9e3d6e09daefc` | #59 |
| `test/windows-intermediate-reparse-race` | `83361a5232c890b5872a388b800973b47d5c41a2` | #57 |
| `test/windows-junction-race-retry` | `2471e6ea950c6ca24895e02982c936f0dff47d20` | #119 |
| `test/windows-obj-dont-reparse-runtime-probe` | `b755cda86acdd74b870f55391904fe3fe1d1487b` | #184 |
| `test/windows-preexisting-share-conflict` | `94cf0ee88fb34b211b6ba373a0dd78dae854e880` | #65 |
| `test/windows-real-volume-mountpoint` | `cefa258e8255bd79d4ce0fdf583fb70db097c210` | #70 |
| `test/windows-sdk-abi-probe` | `e8ad9e7925d31c399d00e16d8d586fd27d176520` | NO exact-head match; #117 (stale 34392a159416, merged) |
| `test/windows-symlink-reparse-coverage` | `2a7df8bf2d89d95609e78791af262a0bb4b9d2a8` | #58 |
| `test/windows-volume-mountpoint-coverage` | `9cdea67da8f5331254fec2141458a36c4c6a152b` | #60 |

### Updated coding-review queue

1. **PR #183** — required security-decision message; verify Rust/schema/TypeScript parity and missing, empty, whitespace, length and Unicode cases.
2. PR #177 follow-up — synchronously snapshot the complete proposal before the first await and add mutation-window regression; then run exact-head TypeScript CI.
3. PR #178 follow-up — bound object-member accounting and add positive sibling-scope/array-object tests; run Rust Core Tests and Contract Validation on the exact updated head.
4. PR #182 follow-up — clarify and enforce TypeScript u64 input domain consistently with Python/Rust; validate newly wired Python/Jest CI on the exact current head.
5. Review unmatched/stale-head branches in this census; prioritize approval, sidecar and native filesystem security boundaries.
6. Obtain independent native/security and dependency reviews separately; reconcile parent stacks and complete secondary audit before cleanup.

**Execution result:** PR #182 exact-current-head source, fixture, tests, CI wiring and ancestry were reviewed. No blocker in the vector set; a TypeScript u64-domain hardening follow-up and missing exact-head CI remain. Branch inventory refreshed. **All branches reviewed: NO.** No PR was merged/closed, no branch deleted, and no production capability was enabled.


## Current-head review and branch census refresh — 2026-12-06

### PR #183 — required security-decision message
- Reviewed exact current head `b38d38a63c0e0afdb1ecaae6643309556a2b2985` across all four changed files: JSON Schema, Python schema test, Rust `SecurityDecisionContract` DTO/test, and controlled-write design note.
- No blocker in the narrow required-field change: schema now requires `message`; Python schema validation and Rust serde both reject omission; optional `expiresAt` and `approvalChallenge` remain optional.
- The repository tree at this head contains no TypeScript security-decision validator/client, so no TS parity claim is made. Verified schema ↔ Python validator test ↔ Rust DTO only.
- Follow-up parity gap: schema allows `message` up to 2,000 characters; Rust accepts an unrestricted `String`; both accept empty. No explicit empty, whitespace-only, Unicode whitespace, 2,000/2,001, or non-BMP length-boundary tests. Decide whether non-empty bounded text is normative; if yes, align Rust/schema, define Unicode scalar-value vs UTF-8-byte length semantics, and add shared boundary vectors. If no, document presence/string-type-only semantics. This is outside the narrow required-field correction and is not a blocker to that correction.
- Exact current head has only GitGuardian Security Checks success, run #145700099805; no exact-head Contract Validation or Rust Core Tests run. Earlier Contract Validation #47474190868, Rust Core Tests #47474190863 (9/9 jobs), and Authority Native Artifact Builds #47474190938 ran on code head `311fd2d879d7afe32ce09261ab428b6be1bf223f`; subsequent commits are documentation-only, so these results remain relevant to unchanged source/tests but are not exact-current-head runs.
- Declared base comparison: 7 ahead / 0 behind. Live parent `build/authority-native-artifact-matrix` at `d5133c1e58e54982173035c223a993d6eab8b09f`: 7 ahead / 4 behind; merge base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`; GitHub reports mergeable=false/dirty. No independent review approval or inline review thread. Scoped review comment #7452178105. Keep PR #183 draft/open; no merge.
- This is an author-associated scoped review, not independent security acceptance; the change does not authenticate decisions or authorize privileged operations.

### Refreshed branch census
- Refetched both pages of branches and all-state PR records on 2026-12-06: **193 branches**, **189 PR records**, **184 exact branch-head/PR-head matches**, **9 branches without an exact current PR-head match**. Matching is inventory only; it does not establish code review. Prior review evidence applies only to the exact SHA recorded by that review.
- **All branches reviewed: NO.** The nine unmatched/stale-head branches are:
  1. `ci/native-filesystem-platform-matrix` — current SHA `480ac803f27096606724b09a6cb49918a32ca53e`; PR #113 is closed at stale SHA `6411f55e71497e7484ca368a38f3781106ba024a`.
  2. `design/authority-approval-issue-consume-contract` — SHA `25c15b442f1afa2994caed2039b7735a5cff9bfa`; no PR head match.
  3. `feat/macos-bulk-firmlink-preflight-rebase` — SHA `bf2d918a761f8b2ef5f93316674f293a63046e80`; no PR head match.
  4. `fix/typescript-sidecar-ci-scope` — SHA `590ba5c5462223b21e85e6484357f7fbbed32e81`; no PR head match.
  5. `impl/authority-approval-protocol-v21-rebased` — SHA `8f5bdc351896962d052058353cdf33acf88e1aa5`; no PR head match.
  6. `main` — SHA `c98d26655656cd516a83500c0dfc76cce395e835`; no PR head match (mainline baseline, not a feature PR).
  7. `security/approval-snapshot-binding` — SHA `94f73c4163f2e9e3fa520e780b00f77cf4d65309`; no PR head match.
  8. `test/linux-tmpfs-workspace-root` — current SHA `27e565bd3da80b797766ad2cb27aad648e7416b3`; PR #118 is closed at stale SHA `10474957bcd2d804757e7f7bd526c433a8a1b5c2`.
  9. `test/windows-sdk-abi-probe` — current SHA `e8ad9e7925d31c399d00e16d8d586fd27d176520`; PR #117 is closed at stale SHA `34392a1594160fa616944d6e8aca5e64dd640471`.
- Add the nine branches above to the outstanding coding-review ledger. Prioritize `security/approval-snapshot-binding`, `design/authority-approval-issue-consume-contract`, `impl/authority-approval-protocol-v21-rebased`, and `fix/typescript-sidecar-ci-scope`; then review the macOS firmlink rebase and native CI branch, followed by the Linux tmpfs and Windows SDK stale-head deltas. Review only the exact current SHA and compare with the appropriate parent/base before proposing any PR or cleanup. Do not create duplicate PRs for `main`.

### Updated coding-review queue
1. PR #177 follow-up — synchronously snapshot the complete proposal before the first await; add cold-start mutation-window regression; run TypeScript CI on exact updated head.
2. PR #178 follow-up — bound JSON object-member accounting; add positive sibling-scope and array-object tests; run Rust Core Tests and Contract Validation on exact updated head.
3. PR #182 follow-up — define/enforce TypeScript u64 input domain with Python/Rust parity; validate Python/Jest CI on exact current head.
4. PR #183 follow-up — decide normative empty/message length semantics; align Rust/schema and shared tests if bounded/non-empty is required; rerun Contract Validation and Rust Core Tests on exact current head.
5. Review unmatched/stale-head branches listed above, prioritizing approval, sidecar and native filesystem boundaries.
6. Obtain independent native/security and dependency reviews separately; reconcile parent stacks and complete secondary audit before cleanup.

**Execution result:** PR #183's current-head required-field correction reviewed; no blocker in that narrow change. Follow-up empty/length/Unicode parity issue recorded. Current-head CI, mergeability and independent-review gates remain open. Branch census refreshed; **all branches reviewed: NO**. No PR was merged/closed and no branch deleted.


## Follow-up review execution — PR #177 proposal snapshot race (2026-12-06)

- Refetched live PR #177 and reviewed exact current head `6b753f7ca3db625dd31aeed5e0ecebc2980bcefd`, including `src/core/rustSidecarClient.ts`, `src/__tests__/rustSidecarClient.test.ts`, `package.json`, and `.github/workflows/typescript-ci.yml`.
- **Blocking follow-up remains unfixed:** `evaluate()` validates and captures only the scalar proposal ID, then passes the caller-owned mutable proposal object into `request()`. `request()` awaits `ensureStarted()` (which can spawn and handshake) before `exchange()` serializes the object. A caller can mutate decision-relevant proposal fields during cold startup; unchanged proposal ID means the response correlation check will not detect altered contents.
- Required remediation recorded in PR comment #7452193999: synchronously capture a complete JSON wire snapshot before the first await; derive the expected proposal ID from that exact snapshot; send that snapshot; deterministically reject cyclic/non-JSON values; add a cold-start regression that holds the fake hello handshake, mutates proposal ID and a nested field, then proves only the original snapshot is sent and correlated. Include warm-start coverage if it represents a distinct window.
- Existing test suite does not include this mutation-window regression.
- Exact current head has no PR/push workflow runs; only GitGuardian check succeeds. TypeScript CI #47479024222 passed Node 20/22, 3 suites and 47 tests each on earlier code head `088b6e68c83c45b71c4c708843ece2182094c0fb`; the current head is later documentation-only, and the new regression remains untested.
- Declared base comparison: 10 ahead / 0 behind. Live parent `build/authority-native-artifact-matrix` at `d5133c1e58e54982173035c223a993d6eab8b09f`: 10 ahead / 26 behind; diverged at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; GitHub reports mergeable=false. PR remains open/non-draft. Two author-associated COMMENT reviews, no independent approval or inline review threads. Do not merge before fix, exact-head CI, ancestry reconciliation and independent security review.
- This is a scoped follow-up review; no approval was granted. No code changes were made in this review session.

### Branch census revalidation
- Re-enumerated both branch pages and all-state PR pages: still **193 branches**, **189 PR records**, **184 exact current branch-head/PR-head matches**, and the same **9 unmatched/stale-head branches** listed in the 2026-12-06 census above. No inventory delta.
- **All branches reviewed: NO.** The unmatched branches remain in the existing coding-review ledger; branch/PR matching is not itself a code review.

### Updated coding-review queue
1. **PR #177 required remediation** — synchronously snapshot full proposal before first await; add cold-start mutation-window regression (and warm-start coverage if distinct); run TypeScript CI on exact updated head. This is the immediate blocker.
2. PR #178 follow-up — bound JSON object-member accounting; add positive sibling-scope and array-object tests; run Rust Core Tests and Contract Validation on exact updated head.
3. PR #182 follow-up — define/enforce TypeScript u64 input domain with Python/Rust parity; validate Python/Jest CI on exact current head.
4. PR #183 follow-up — decide normative empty/message length semantics; align Rust/schema and shared tests if bounded/non-empty is required; rerun Contract Validation and Rust Core Tests on exact current head.
5. Review the nine unmatched/stale-head branches listed in the census, prioritizing approval, sidecar and native filesystem boundaries.
6. Obtain independent native/security and dependency reviews separately; reconcile parent stacks and complete secondary audit before cleanup.

**Execution result:** PR #177 follow-up reviewed at exact current head; proposal mutation window is confirmed still present and recorded as blocking. Branch census unchanged. **All branches reviewed: NO.** No PR was merged/closed, no branch deleted, and no production capability was enabled.


## Execution update — PR #177 proposal snapshot remediation and PR #178 follow-up review (2026-12-06)

### PR #177 — proposal snapshot race remediation implemented
- Implemented on branch `fix/typescript-sidecar-proposal-binding-and-json-duplicates`; final exact head: `01f5d1d8ae79f9bd481ead790fc0aa2d89b1ea5b`.
- `RustSidecarClient.evaluate()` now validates and snapshots the entire JSON-only proposal synchronously before entering the async request/startup path. The expected proposal ID is read from that same snapshot and only the snapshot is transmitted.
- Snapshot validation rejects cyclic and unsupported non-JSON values, non-finite numbers, sparse arrays, accessor properties, non-plain objects and other unsupported inputs before starting the sidecar.
- Added cold-start regression coverage: hold the fake hello handshake, invoke evaluation, mutate both proposal ID and a nested decision-relevant path, release the handshake, then assert that the original snapshot was transmitted and the returned decision is correlated to the original proposal ID.
- Added cyclic/non-JSON rejection coverage. Corrected the fake handshake to emit a real newline-delimited frame; fake request capture uses strict `unknown` typing.
- Re-fetched the final source and test files at exact head `01f5d1d8ae79f9bd481ead790fc0aa2d89b1ea5b`; verified the snapshot helper/call site, regression and handshake delimiter are present.
- PR comment #7452477480 records the implementation and validation limits.
- **Validation remains pending:** exact-head PR/push workflow lookup returned no runs; only GitGuardian Security Checks passed (13 commits scanned, no secrets detected). TypeScript compile, Jest and lint have not yet been demonstrated on this exact head. Earlier TypeScript CI #47479024222 is on older code head `088b6e68c83c45b71c4c708843ece2182094c0fb` and does not validate the new regression.
- Declared base comparison: 13 ahead / 0 behind. Live parent `build/authority-native-artifact-matrix` at `d5133c1e58e54982173035c223a993d6eab8b09f`: 13 ahead / 26 behind, merge base `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; GitHub reports mergeable=false. PR #177 remains open/non-draft. Existing review submissions are author-associated COMMENTs; no independent approval or inline threads. Keep open pending exact-head TypeScript CI, ancestry reconciliation and independent security review.
- **Disposition:** mutation-race remediation implemented; do not mark fully validated or merge until the remaining gates pass.

### PR #178 — next scoped review completed
- Re-fetched exact current head `7b2eafd2dd845b502957d99d95bee4caa0cdbfd0`; reviewed the complete changed Rust authority parser and design-document patch.
- No new blocking duplicate-key correctness defect found. The custom `DeserializeSeed`/`Visitor` scans before `serde_json::Value`/DTO construction, compares decoded keys, traverses nested objects and arrays, enforces depth 128, requires full input consumption, and is used for both initial hello and subsequent frames. Existing tests cover duplicate hello/envelope/nested action keys, escaped-equivalent keys and excessive nesting.
- **Remaining hardening:** the 12 MiB frame cap and nesting limit do not bound per-object member count; a key-dense object can amplify transient `HashSet<String>` allocations. Add a conservative per-object member budget with exact-boundary tests. Add positive sibling-object and array-object controls to prove duplicate-key scope is per object. Review comment #7452481910 records this.
- No PR/push workflow runs were returned for exact current head. Earlier Rust Core Tests #47385982026 (9/9), Contract Validation #47385982025 and Authority Native Artifact Builds #47385981932 passed on earlier parser code head `b1b6f5a973b90238ae04536e543389eb19b99fe2`; do not represent those as exact-current-head runs.
- Declared base comparison: 5 ahead / 0 behind. Live parent `d5133c1e58e54982173035c223a993d6eab8b09f`: 5 ahead / 11 behind, merge base `470594de78c4271734e57d9e2ff886ea05ae4bdf`; mergeable=false. Existing reviews are author-associated COMMENTs; no independent approval or inline threads. Keep PR #178 draft/open pending resource budget, exact-head Rust/Contract CI, ancestry reconciliation and independent review.

### Refreshed branch census
- Re-enumerated both pages of branches and all-state PRs after the PR #177 commits: **193 branches**, **189 PR records**, **184 exact current branch-head/PR-head matches**, and **9 branches without an exact current PR-head match**. PR #177's branch now matches its updated PR head. Matching remains inventory only, not code review.
- The nine unmatched/stale-head branches remain:
  1. `ci/native-filesystem-platform-matrix` — `480ac803f27096606724b09a6cb49918a32ca53e`; PR #113 closed at stale SHA `6411f55e71497e7484ca368a38f3781106ba024a`.
  2. `design/authority-approval-issue-consume-contract` — `25c15b442f1afa2994caed2039b7735a5cff9bfa`; no PR head match.
  3. `feat/macos-bulk-firmlink-preflight-rebase` — `bf2d918a761f8b2ef5f93316674f293a63046e80`; no PR head match.
  4. `fix/typescript-sidecar-ci-scope` — `590ba5c5462223b21e85e6484357f7fbbed32e81`; no PR head match.
  5. `impl/authority-approval-protocol-v21-rebased` — `8f5bdc351896962d052058353cdf33acf88e1aa5`; no PR head match.
  6. `main` — `b571545cc81b832b2ad7b75649d922ecf35edb29`; no PR head match (mainline baseline, not a feature PR).
  7. `security/approval-snapshot-binding` — `94f73c4163f2e9e3fa520e780b00f77cf4d65309`; no PR head match.
  8. `test/linux-tmpfs-workspace-root` — `27e565bd3da80b797766ad2cb27aad648e7416b3`; PR #118 closed at stale SHA `10474957bcd2d804757e7f7bd526c433a8a1b5c2`.
  9. `test/windows-sdk-abi-probe` — `e8ad9e7925d31c399d00e16d8d586fd27d176520`; PR #117 closed at stale SHA `34392a1594160fa616944d6e8aca5e64dd640471`.
- **All branches reviewed: NO.** These nine branches remain explicitly in the coding-review ledger; review each exact SHA and compare its appropriate parent/base before proposing PRs or cleanup. Do not create a duplicate PR for `main`.

### Updated coding-review queue
1. **PR #178 resource-budget remediation** — add per-object member cap and exact-boundary tests; add positive sibling-scope and array-object duplicate-key controls; run Rust Core Tests and Contract Validation on the exact updated head.
2. **PR #177 exact-head validation** — run TypeScript compile, Jest (Node 20/22) and lint on `01f5d1d8ae79f9bd481ead790fc0aa2d89b1ea5b`; then reconcile the 26-commit parent divergence and obtain independent security review.
3. PR #182 — define/enforce TypeScript u64 input domain with Python/Rust parity; validate Python/Jest CI on exact current head.
4. PR #183 — decide normative empty/message length semantics; align Rust/schema and shared tests if bounded/non-empty is required; rerun Contract Validation and Rust Core Tests on exact current head.
5. Review the nine unmatched/stale-head branches above, prioritizing approval snapshot binding, authority issue-consume contract, protocol v2.1 rebased implementation and TypeScript sidecar CI scope.
6. Obtain independent native/security and dependency reviews separately; reconcile parent stacks and complete secondary audit before cleanup.

**Execution result:** PR #177 mutation-race fix committed and regression added, but exact-head TypeScript CI is not yet present; remediation is implemented, not validated/approved. PR #178 reviewed; resource-budget and positive-scope tests remain the next code task. Branch census refreshed; **all branches reviewed: NO**. No PR was merged/closed, no branch deleted, and no production capability was enabled.


## Execution update — 2026-12-06 (PR #178 member-budget hardening and current branch census)

### Default-branch source of truth
- Revalidated repository default branch: `main`.
- `docs/PROJECT_PROGRESS_TRACKER.md` is **not present on main**. It remains on the open/draft tracker proposal branch associated with PR #148. The maintained default-branch roadmap/status record is this file: `docs/PROJECT_ROADMAP.md`. Continue updating this mainline roadmap until the tracker PR is properly reconciled and merged; do not cite the branch-only tracker as canonical on main.
- Current main head observed during this check: `29b5c0f83a6d33ebe55ef94dd88b09562f7c3ea6`.

### PR #178 — Rust duplicate-key parser resource budget
- Current PR head: `c8635b95ce55343e0e03b06c174db0ea336de8a1`, branch `fix/rust-authority-json-member-budgets`.
- The exact current source was re-fetched and reviewed. It now defines:
  - `MAX_JSON_OBJECT_MEMBERS = 4_096`;
  - `MAX_JSON_TOTAL_MEMBERS = 16_384`;
  - a per-object count local to each `visit_map`;
  - a shared `Rc<Cell<usize>>` total-member counter propagated through nested objects and arrays;
  - checked arithmetic and fail-closed errors before accepting member counts beyond either limit.
- Regression tests now cover exact per-object and total-member boundaries, each limit plus one, repeated names in distinct sibling objects, and repeated names in separate objects within arrays. Duplicate detection remains scoped to an individual JSON object.
- The pre-existing raw-frame scan still runs before `serde_json::Value` construction, decodes keys before comparison, checks nesting depth (128), rejects trailing content, and covers initial hello plus subsequent frames.
- **Implementation status: present in current branch source. Validation status: pending.** The exact-current-head workflow lookup returned no PR/push runs. Earlier Rust/Contract/Native Artifact runs #47385982026, #47385982025 and #47385981932 were on earlier code head `b1b6f5a973b90238ae04536e543389eb19b99fe2`; they are not exact-head evidence for the member-budget changes.
- Integration remains blocked: declared base SHA `470594de78c4271734e57d9e2ff886ea05ae4bdf`; live parent `build/authority-native-artifact-matrix` at `d5133c1e58e54982173035c223a993d6eab8b09f`. Current compare is 9 ahead / 11 behind, diverged, merge base `470594de78c4271734e57d9e2ff886ea05ae4bdf`; GitHub reports mergeable=false. No independent review approval is present; recorded reviews are author-associated COMMENTs.
- **Disposition:** member-budget and positive-control remediation implemented, but not validated or accepted. Keep PR #178 draft/open pending exact-head Rust Core Tests and Contract Validation, parent-stack reconciliation, independent security review, and final security audit.

### PR #182 — canonical action digest shared vectors: scoped next review
- Reviewed current PR metadata and complete patch. The PR adds a shared JSON fixture with normative SHA-256 vectors, consumed by TypeScript Jest, Node 24 contract test, Python unittest and Rust tests. It covers UTF-8 byte-length behavior, absent vs present-empty optional values, empty vs one-empty argument, argument order, field changes and action variants.
- The initial workflow gap was explicitly addressed in PR #182: Contract Validation invokes the Python test, Jest roots include `contracts/examples`, and TypeScript path filters include `contracts/examples/**` and `contracts/fixtures/**`.
- Scoped current-head finding: the TypeScript helper `u64(value: number | bigint)` calls `BigInt(value)` and `DataView.setBigUint64` without safe-integer or range validation. `setBigUint64` truncates modulo 2^64, so negative/out-of-range values may encode rather than reject and unsafe JavaScript numbers may already have lost integer precision. Python explicitly rejects values outside 0..2^64-1 and Rust uses `u64`. Define the TypeScript input domain (prefer checked `bigint` for full u64, or safe nonnegative integers only) and add boundary tests for 0, u64::MAX where representable, -1, 2^64 and an unsafe JS number. The action variant tags are not defective: TypeScript and Python use distinct tags 1/2/3, and the fixture's read_file/run_command expected digests are distinct.
- Latest exact head observed in PR metadata: `6f15b760e88f10650844a82dbdabe1afe9f8a8fe`; exact-head CI lookup has no run for this documentation successor. Earlier code-head results #47479092819 (Contract), #47479092891 (Rust 9/9), and #47479092923 (Native Artifact Builds) were reported for `fb93608d8282e620b51f78aa9fde7b9e3e3b19f9`; later workflow wiring head `9d31db13430df34207bbb298932af3dd8f496b32` had only GitGuardian success at its last recorded check. Fresh exact-head Contract Validation and TypeScript Node 20/22 remain required.
- PR #182 remains draft/open; branch ancestry is diverged against live parent `build/authority-native-artifact-matrix` (16 ahead / 4 behind from its declared base comparison; mergeable=false). Keep pending exact-head tests, ancestry reconciliation and independent security review.

### Refreshed repository inventory — 2026-12-06
- Re-fetched branches across pages 1–2: **194 branches** (100 + 94).
- Re-fetched all-state PR records across three pages: **190 PR records**. The three-page result includes 190 records (100 + 90); open PRs across two pages: **70 open**.
- **185 branch heads** match an exact PR head SHA. Nine branches do not have an exact PR-head match:
  1. `ci/native-filesystem-platform-matrix` — `480ac803f27096606724b09a6cb49918a32ca53e`; PR #113 is closed at a stale head.
  2. `design/authority-approval-issue-consume-contract` — `25c15b442f1afa2994caed2039b7735a5cff9bfa`; no exact PR head match.
  3. `feat/macos-bulk-firmlink-preflight-rebase` — `bf2d918a761f8b2ef5f93316674f293a63046e80`; no exact PR head match.
  4. `fix/typescript-sidecar-ci-scope` — `590ba5c5462223b21e85e6484357f7fbbed32e81`; no exact PR head match.
  5. `impl/authority-approval-protocol-v21-rebased` — `8f5bdc351896962d052058353cdf33acf88e1aa5`; no exact PR head match.
  6. `main` — `29b5c0f83a6d33ebe55ef94dd88b09562f7c3ea6`; expected baseline, not a feature branch.
  7. `security/approval-snapshot-binding` — `94f73c4163f2e9e3fa520e780b00f77cf4d65309`; no exact PR head match.
  8. `test/linux-tmpfs-workspace-root` — `27e565bd3da80b797766ad2cb27aad648e7416b3`; PR #118 is closed at a stale head.
  9. `test/windows-sdk-abi-probe` — `e8ad9e7925d31c399d00e16d8d586fd27d176520`; PR #117 is closed at a stale head.
- Branch/PR head matching is inventory only, not a code review. Existing exact-SHA review evidence applies only to the SHA it identifies.
- **All branches reviewed: NO.** Continue the exact-head review queue; do not delete unmatched branches until their unique commits, PR history, dependencies and preservation status have been checked. Do not create a PR for `main`.

### Updated next execution queue
1. **PR #178:** run exact-head Rust Core Tests and Contract Validation; verify member-budget tests; reconcile its 9-ahead/11-behind parent divergence; request independent review.
2. **PR #177:** exact-head TypeScript Node 20/22 compile/Jest/lint for proposal snapshot remediation at `01f5d1d8ae79f9bd481ead790fc0aa2d89b1ea5b`; then reconcile 26-commit parent divergence and obtain independent review.
3. **PR #182:** execute Python/Jest/Node 24/Rust shared-vector tests on exact current head; inspect distinct action-variant pair and enforce the normative tag/variant encoding consistently.
4. **PR #183:** decide and document empty/message-length/Unicode semantics; align schema/Rust and shared boundary tests if bounded/non-empty is required; rerun relevant exact-head checks.
5. Review the nine unmatched/stale-head branches listed above, prioritizing approval snapshot binding, issue/consume contract, protocol v2.1 rebase and sidecar CI scope.
6. Continue independent native/security/dependency review, reconcile stacked ancestry, and run the full secondary audit before merging or cleanup.

**Execution result:** PR #178 member-count budget and positive controls are implemented at current head but exact-head CI is not yet verified; integration remains diverged and independent review is pending. Branch census refreshed to 194; 185 exact branch-head/PR-head matches and nine unmatched/stale-head entries. **All branches reviewed: NO.** No PR was merged or closed, no branch was deleted, and no privileged write, patch, command, approval grant or execution-token capability was enabled.


### Review-note correction — PR #182 variant vector (2026-12-06)

The earlier execution note incorrectly described the `read_file_variant` / `run_command_variant` fixture digests as equal. Reinspection of `canonicalActionDigest.ts`, `canonical_action_digest.py`, and the fixture confirms separate variant tags (1/2/3) and distinct expected hashes. The variant vector is valid. The actual scoped follow-up is TypeScript u64 input-domain validation as described above; no fixture digest correction is required.

## Execution update — 2026-12-07 (live reconciliation and PR #182 coding review)

### Canonical status source and repository census
- Confirmed repository default branch is `main`.
- `docs/PROJECT_PROGRESS_TRACKER.md` is not present on `main`; it remains a proposal on the open/draft PR #148 branch. The maintained status source on the default branch is `docs/PROJECT_ROADMAP.md`. This file is therefore updated rather than writing to the branch-only tracker path.
- Re-enumerated branches through the GitHub branch search. Page 1 returned 100 branches and page 2 returned 100 branches, with a continuation cursor still present; the inventory is **not complete** because the search has more pages. Do not repeat the previous 194 count as current, and do not mark all branches reviewed.
- **All branches reviewed: NO.** Branch enumeration is only inventory. Exact current SHA, unique commits, PR association, parent/base comparison, review threads, workflow evidence and preservation disposition still need to be checked for every branch.
- Live open PR search returned the first 100 results (pagination remains to be exhausted for a full count). This is not a complete PR census.

### PR #177 — TypeScript proposal snapshot and raw-frame bounds
- Current PR head observed: `caea58d0f64c3b8bf96b37c8a29f979535fe6d90`; base `build/authority-native-artifact-matrix`; GitHub reports `mergeable=false`.
- Re-fetched current source confirms `evaluate()` synchronously snapshots and validates the full JSON proposal before entering the async request path; it derives the expected proposal ID from that same snapshot and sends only the snapshot.
- The cold-start fake-handshake regression mutates both proposal ID and a nested action path after invocation and asserts the original payload is transmitted. Cyclic/non-JSON values are rejected before startup.
- The raw TypeScript frame scanner rejects decoded duplicate keys before JSON.parse, caps nesting at 128, members per object at 4,096, total members at 16,384 and array elements at 16,384 per frame. Exact-boundary and limit-plus-one cases are included.
- No PR/push workflow run was returned for the current exact head. Earlier TypeScript results predate the snapshot and resource-budget changes; they do not validate this head. Keep open pending exact-head Node 20/22 compile/Jest/lint, parent-stack reconciliation and independent review.

### PR #178 — Rust duplicate-key parser resource budget
- Current PR head observed: `f6a912b9cd3eaba80a2b7bc8dd374e4f824f42ee`; GitHub reports `mergeable=false`.
- The currently returned PR changed-file list includes `authority_v2.rs` and `CONTROLLED_WRITE_DESIGN.md`; the fetched current patch still shows the parser scan, but the latest code content and tests must be checked against this head before accepting the member-budget change.
- No PR/push workflow run was returned for the exact current head. Previously cited Rust/Contract CI is on earlier parser code and does not prove the current member-budget implementation. Keep open pending exact-head Rust Core Tests, Contract Validation, exact source/test verification, ancestry reconciliation and independent review.

### PR #182 — shared canonical action digest v1 vectors: coding review finding
- Current head: `1683e9829def3b80d081a9c6d4a1d86c54aa1ade`; branch `test/canonical-action-digest-edge-vectors`; base `build/authority-native-artifact-matrix`.
- Re-fetched the TypeScript, Python, Rust helpers, normative specification, Node test and shared fixture from the live PR branch.
- Positive review findings: TypeScript accepts only nonnegative safe-integer numbers or in-range bigint for u64 values; Python rejects booleans/floats/out-of-range integers; Rust typed fields use u64. The TypeScript implementation rejects unpaired UTF-16 surrogates before TextEncoder replacement. The NUL-terminated v1 prefix, action tags, UTF-8 byte lengths, big-endian u64 encoding and option-presence markers match the written specification.
- **Finding posted to PR #182 comment #7473463772:** the fixture's `empty_argument_list` and `run_command_variant` entries are the same action (`run_command`, executable `tool`, empty args, absent optional values) and have the same digest, but the fixture claims distinct action variants. The current distinct-pair list does not truly exercise comparable read/patch/run variants. Requested a genuinely distinct run-command fixture and explicit pairwise tag-difference comparisons, with the recomputed normative digest consumed across all four languages.
- Current exact-head check runs contain only GitGuardian Security Checks (passed; 36 commits scanned). No TypeScript, Python Contract Validation or Rust workflow run is present for this head. Earlier workflow evidence predates later fixes and wiring and must not be attributed to this SHA.
- Compare against declared parent branch: 36 commits ahead / 10 behind; GitHub reports `mergeable=false`. One author-associated COMMENT review exists; no independent approval or inline threads.
- **Disposition:** keep draft/open pending fixture correction, exact-head cross-language CI, ancestry reconciliation and independent review. This scoped review is not independent approval.

### Updated coding-review queue
1. PR #182 — correct the misleading action-variant fixture and prove read_file/propose_patch/run_command tags differ with comparable fields; run TypeScript, Node, Python Contract Validation and Rust checks on exact head.
2. PR #178 — verify the current head includes the 4,096 per-object and 16,384 total member budget plus positive sibling/array controls; run Rust Core Tests and Contract Validation on exact head.
3. PR #177 — run TypeScript CI on exact current head `caea58d0f64c3b8bf96b37c8a29f979535fe6d90`; reconcile its divergent parent ancestry and obtain independent review.
4. PR #183 — validate required message/expiry schema and Rust custom serializer/deserializer on exact current head; reconcile ancestry and obtain independent review.
5. Continue the nine previously identified unmatched/stale-head branches and complete remaining branch-search pagination before publishing a final branch count.
6. Independently review native filesystem and dependency workstreams; finish full all-branch/all-PR exact-head audit before merging, closing or deleting anything.

**Execution result:** PR #182 scoped coding review completed; actionable fixture/coverage finding posted as comment #7473463772. PRs #177/#178 current source checked; exact-head CI and ancestry remain blockers. Branch pagination is incomplete; **All branches reviewed: NO.** No PR was merged/closed, no branch deleted, and no production write, patch, command, approval-grant or execution-token capability was enabled.

## Execution update — 2026-12-07 (continued coding review and complete branch inventory)

### Branch inventory and review completion status
- Re-enumerated the repository branch search to completion: page 1 = 100, page 2 = 100, page 3 = 0 and no further cursor. **200 branch refs total**, including `main`; **199 non-main branches** remain in the audit inventory below.
- **All branches reviewed: NO.** Some branches have scoped PR reviews recorded, but that does not equal a full branch review. Each non-main branch still needs its current SHA, unique commit/tree delta, PR association and current/stale status, exact-head CI, prior review applicability, dependency/stack relationship, and keep/close/delete recommendation checked. No branch is to be deleted merely because it lacks a current PR.
- The earlier 194-branch census in this file is superseded by this complete 200-ref census. Branch search returned exactly 200; no page-3 results remain.
- The complete non-main branch backlog is listed here so none are silently omitted:

### Unreviewed / not fully audited branch backlog (199 refs)
- `architecture/action-contracts` — full exact-head code review/classification pending
- `architecture/polyglot-foundation` — full exact-head code review/classification pending
- `build/authority-native-artifact-matrix` — full exact-head code review/classification pending
- `ci/automated-quality-gates` — full exact-head code review/classification pending
- `ci/enforce-immutable-authority-action-pins` — full exact-head code review/classification pending
- `ci/lock-authority-cargo-dependencies` — full exact-head code review/classification pending
- `ci/native-filesystem-platform-matrix` — full exact-head code review/classification pending
- `ci/pin-authority-workflow-actions` — full exact-head code review/classification pending
- `ci/pin-rust-toolchain-version` — full exact-head code review/classification pending
- `ci/pin-rust-toolchain-version-reconciled` — full exact-head code review/classification pending
- `ci/rust-core-tests` — full exact-head code review/classification pending
- `ci/ubuntu-version-matrix` — full exact-head code review/classification pending
- `ci/vsix-package-boundary` — full exact-head code review/classification pending
- `consolidation/validated-feature-stack` — full exact-head code review/classification pending
- `contract/workspace-read-request-v1` — full exact-head code review/classification pending
- `design/approval-snapshot-binding-v1` — full exact-head code review/classification pending
- `design/authenticated-approval-boundary` — full exact-head code review/classification pending
- `design/authority-approval-binding-v1` — full exact-head code review/classification pending
- `design/authority-approval-issue-consume-contract` — full exact-head code review/classification pending
- `design/authority-workspace-protocol-v1` — full exact-head code review/classification pending
- `design/runtime-security-decision-freshness-v1` — full exact-head code review/classification pending
- `design/rust-authority-snapshot-integration` — full exact-head code review/classification pending
- `design/rust-handle-relative-write-commit-v1` — full exact-head code review/classification pending
- `design/rust-sidecar-stdio-protocol` — full exact-head code review/classification pending
- `design/secure-workspace-read-acquisition` — full exact-head code review/classification pending
- `docs/accurate-capabilities-and-limitations` — full exact-head code review/classification pending
- `docs/authority-attestation-verification-readiness` — full exact-head code review/classification pending
- `docs/authority-runtime-verification-contract` — full exact-head code review/classification pending
- `docs/complete-typescript-operation-inventory` — full exact-head code review/classification pending
- `docs/local-storage-ipc-security-boundary` — full exact-head code review/classification pending
- `docs/macos-firmlink-xnu-security-audit` — full exact-head code review/classification pending
- `docs/macos-volume-boundary-validation` — full exact-head code review/classification pending
- `docs/native-filesystem-roadmap-status-2026-11-24` — full exact-head code review/classification pending
- `docs/project-progress-tracker` — full exact-head code review/classification pending
- `docs/protocol-v2-production-integration-gap` — full exact-head code review/classification pending
- `docs/reconcile-project-roadmap-2026-11-24` — full exact-head code review/classification pending
- `docs/release-status-readme-accuracy` — full exact-head code review/classification pending
- `docs/roadmap-snapshot-approval-status-2026-11-24` — full exact-head code review/classification pending
- `docs/tracker-mainline-reconciliation` — full exact-head code review/classification pending
- `docs/typescript-privileged-operation-inventory` — full exact-head code review/classification pending
- `docs/update-authority-roadmap-stages` — full exact-head code review/classification pending
- `docs/windows-nt-ffi-sdk-audit` — full exact-head code review/classification pending
- `feat/macos-bulk-firmlink-preflight` — full exact-head code review/classification pending
- `feat/macos-bulk-firmlink-preflight-rebase` — full exact-head code review/classification pending
- `feat/macos-firmlink-runtime-capability` — full exact-head code review/classification pending
- `feat/real-streaming-provider-tests` — full exact-head code review/classification pending
- `feat/retrieval-evaluation-baseline` — full exact-head code review/classification pending
- `feat/rust-sidecar-stdio-server` — full exact-head code review/classification pending
- `feat/safe-patch-preview-rollback` — full exact-head code review/classification pending
- `feat/typescript-rust-sidecar-client` — full exact-head code review/classification pending
- `fix/approval-registration-generation-lifecycle` — full exact-head code review/classification pending
- `fix/audit-event-contract-parity` — full exact-head code review/classification pending
- `fix/authority-action-pin-validation-checkout` — full exact-head code review/classification pending
- `fix/canonical-proposal-id-validation` — full exact-head code review/classification pending
- `fix/linux-snapshot-exact-read-length` — full exact-head code review/classification pending
- `fix/macos-diagnostic-probe-record-bounds` — full exact-head code review/classification pending
- `fix/macos-diagnostic-probe-record-bounds-v2` — full exact-head code review/classification pending
- `fix/native-filesystem-fixture-cleanup` — full exact-head code review/classification pending
- `fix/native-filesystem-fixture-teardown-verification` — full exact-head code review/classification pending
- `fix/protocol-v21-fail-stop-contract` — full exact-head code review/classification pending
- `fix/retrieval-evaluation-dedup` — full exact-head code review/classification pending
- `fix/rust-authority-duplicate-json-key-rejection` — full exact-head code review/classification pending
- `fix/rust-authority-json-member-budgets` — full exact-head code review/classification pending
- `fix/security-decision-required-message` — full exact-head code review/classification pending
- `fix/snapshot-pre-acquisition-freshness` — full exact-head code review/classification pending
- `fix/typescript-portable-path-c1-controls` — full exact-head code review/classification pending
- `fix/typescript-sidecar-ci-scope` — full exact-head code review/classification pending
- `fix/typescript-sidecar-proposal-binding-and-json-duplicates` — full exact-head code review/classification pending
- `fix/v2-relative-path-byte-limit` — full exact-head code review/classification pending
- `fix/v21-raw-json-parser-integration` — full exact-head code review/classification pending
- `fix/windows-ffi-abi-push-trigger` — full exact-head code review/classification pending
- `hardening-path-boundary-tests` — full exact-head code review/classification pending
- `impl/authority-approval-protocol-v21-rebased` — full exact-head code review/classification pending
- `impl/authority-approval-protocol-v21` — full exact-head code review/classification pending
- `impl/authority-approval-registration-binding` — full exact-head code review/classification pending
- `impl/authority-protocol-v2-dtos` — full exact-head code review/classification pending
- `impl/authority-protocol-v2-session-state` — full exact-head code review/classification pending
- `impl/typescript-authority-protocol-v2-client` — full exact-head code review/classification pending
- `integration/approval-retention-reconciled` — full exact-head code review/classification pending
- `integration/approval-sqlite-bounds-reconciled` — full exact-head code review/classification pending
- `integration/security-decision-contract-resolved` — full exact-head code review/classification pending
- `integration/snapshot-approval-native-stack` — full exact-head code review/classification pending
- `investigate/macos-apfs-volume-identity` — full exact-head code review/classification pending
- `investigate/macos-fcntl-nofirmlink` — full exact-head code review/classification pending
- `investigate/macos-firmlink-native-records` — full exact-head code review/classification pending
- `investigate/macos-stat-firmlink-flags` — full exact-head code review/classification pending
- `security/action-approval-binding` — full exact-head code review/classification pending
- `security/approval-monotonic-deadlines` — full exact-head code review/classification pending
- `security/approval-snapshot-binding` — full exact-head code review/classification pending
- `security/approval-store-concurrent-consumption` — full exact-head code review/classification pending
- `security/approval-store-input-bounds` — full exact-head code review/classification pending
- `security/audit-event-contract-validation` — full exact-head code review/classification pending
- `security/authority-build-provenance-attestations` — full exact-head code review/classification pending
- `security/azure-identity-4131-msal51-node20-candidate` — full exact-head code review/classification pending
- `security/azure-identity-4141-msal71-candidate` — full exact-head code review/classification pending
- `security/azure-msal-uuid-remediation` — full exact-head code review/classification pending
- `security/azure-node20-compatible-candidate` — full exact-head code review/classification pending
- `security/bound-approval-challenge-cache` — full exact-head code review/classification pending
- `security/bounded-filesystem-ops` — full exact-head code review/classification pending
- `security/brace-expansion-node20-candidate` — full exact-head code review/classification pending
- `security/canonical-action-digest-v1` — full exact-head code review/classification pending
- `security/controlled-write-design` — full exact-head code review/classification pending
- `security/cross-language-contract-verification` — full exact-head code review/classification pending
- `security/fifo-snapshot-rejection-test` — full exact-head code review/classification pending
- `security/glob-minimatch-node20-candidate` — full exact-head code review/classification pending
- `security/invalidate-approval-challenges-on-restart` — full exact-head code review/classification pending
- `security/isolate-vsce-node22-toolchain` — full exact-head code review/classification pending
- `security/linux-intermediate-directory-race-tests` — full exact-head code review/classification pending
- `security/linux-no-mount-crossing` — full exact-head code review/classification pending
- `security/linux-openat2-acquisition-design` — full exact-head code review/classification pending
- `security/linux-openat2-snapshot-adapter` — full exact-head code review/classification pending
- `security/linux-root-handle-acquisition` — full exact-head code review/classification pending
- `security/linux-snapshot-adversarial-tests` — full exact-head code review/classification pending
- `security/macos-apfs-filesystem-admission` — full exact-head code review/classification pending
- `security/macos-firmlink-volume-identity` — full exact-head code review/classification pending
- `security/macos-handle-snapshot-adapter` — full exact-head code review/classification pending
- `security/msal-uuid-11-node20-candidate` — full exact-head code review/classification pending
- `security/native-filesystem-api-review` — full exact-head code review/classification pending
- `security/native-workspace-adapter-factory-v1` — full exact-head code review/classification pending
- `security/nonblocking-snapshot-open` — full exact-head code review/classification pending
- `security/npm-audit-report` — full exact-head code review/classification pending
- `security/npm-lockfile-reconciliation` — full exact-head code review/classification pending
- `security/npm-semver-remediation` — full exact-head code review/classification pending
- `security/patch-proposal-validation` — full exact-head code review/classification pending
- `security/persistent-approval-replay-store` — full exact-head code review/classification pending
- `security/persistent-approval-retention` — full exact-head code review/classification pending
- `security/platform-authenticator-review` — full exact-head code review/classification pending
- `security/portable-invalid-character-tests` — full exact-head code review/classification pending
- `security/portable-snapshot-path-hardening` — full exact-head code review/classification pending
- `security/random-approval-challenge-nonce` — full exact-head code review/classification pending
- `security/reject-hardlinked-snapshot-targets` — full exact-head code review/classification pending
- `security/remove-unused-uuid` — full exact-head code review/classification pending
- `security/rust-audit-event-dto` — full exact-head code review/classification pending
- `security/rust-core-policy-prototype` — full exact-head code review/classification pending
- `security/rust-owned-approval-clock` — full exact-head code review/classification pending
- `security/rust-workspace-path-validation` — full exact-head code review/classification pending
- `security/rust-workspace-registry-v1` — full exact-head code review/classification pending
- `security/security-decision-contract-alignment` — full exact-head code review/classification pending
- `security/semver-safe-audit-remediation` — full exact-head code review/classification pending
- `security/semver-safe-transitive-audit-remediation` — full exact-head code review/classification pending
- `security/shared-portable-path-validator` — full exact-head code review/classification pending
- `security/snapshot-adapter-request-integration` — full exact-head code review/classification pending
- `security/snapshot-bound-approval-store-v1` — full exact-head code review/classification pending
- `security/snapshot-capture-request` — full exact-head code review/classification pending
- `security/snapshot-capture-trust-boundary-audit` — full exact-head code review/classification pending
- `security/snapshot-contract-builder` — full exact-head code review/classification pending
- `security/snapshot-identity-captured-length` — full exact-head code review/classification pending
- `security/snapshot-mutation-detection` — full exact-head code review/classification pending
- `security/snapshot-mutation-detection-tests` — full exact-head code review/classification pending
- `security/snapshot-payload-validation` — full exact-head code review/classification pending
- `security/snapshot-rename-race-assert-success` — full exact-head code review/classification pending
- `security/snapshot-rename-race-tests` — full exact-head code review/classification pending
- `security/sqlite-storage-bounds` — full exact-head code review/classification pending
- `security/strict-unified-diff-validation` — full exact-head code review/classification pending
- `security/typescript-eslint-v7-remediation` — full exact-head code review/classification pending
- `security/typescript-eslint-v8-remediation` — full exact-head code review/classification pending
- `security/typescript-operation-regression-gate` — full exact-head code review/classification pending
- `security/windows-bounded-file-snapshot` — full exact-head code review/classification pending
- `security/windows-ffi-x64-abi` — full exact-head code review/classification pending
- `security/windows-file-id-info` — full exact-head code review/classification pending
- `security/windows-native-root-prototype` — full exact-head code review/classification pending
- `security/windows-ntfs-allowlist` — full exact-head code review/classification pending
- `security/windows-path-validation-cases` — full exact-head code review/classification pending
- `security/windows-root-handle-acquisition-gate` — full exact-head code review/classification pending
- `security/windows-root-handle-proof` — full exact-head code review/classification pending
- `security/windows-snapshot-acquisition-design` — full exact-head code review/classification pending
- `security/windows-superscript-device-names` — full exact-head code review/classification pending
- `security/workspace-snapshot-adapter-contract` — full exact-head code review/classification pending
- `security/workspace-snapshot-adapter-research` — full exact-head code review/classification pending
- `security/workspace-snapshot-contract-v1` — full exact-head code review/classification pending
- `test/authority-artifact-verification-contract` — full exact-head code review/classification pending
- `test/authority-v2-adversarial-handler` — full exact-head code review/classification pending
- `test/canonical-action-digest-edge-vectors` — full exact-head code review/classification pending
- `test/linux-bind-mounted-workspace-root` — full exact-head code review/classification pending
- `test/linux-distinct-filesystem-mount-boundary` — full exact-head code review/classification pending
- `test/linux-real-bind-mount-boundary` — full exact-head code review/classification pending
- `test/linux-tmpfs-mount-boundary` — full exact-head code review/classification pending
- `test/linux-tmpfs-workspace-root` — full exact-head code review/classification pending
- `test/macos-15-firmlink-matrix` — full exact-head code review/classification pending
- `test/macos-26-intel-firmlink-matrix` — full exact-head code review/classification pending
- `test/macos-bulk-record-parser-hardening` — full exact-head code review/classification pending
- `test/macos-bulk-record-parser-hardening-v2` — full exact-head code review/classification pending
- `test/macos-diagnostic-c-record-fixtures` — full exact-head code review/classification pending
- `test/macos-firmlink-extended-bulk-evidence` — full exact-head code review/classification pending
- `test/macos-firmlink-volume-boundary` — full exact-head code review/classification pending
- `test/macos-intermediate-directory-swap-race` — full exact-head code review/classification pending
- `test/macos-nested-apfs-mount-boundary` — full exact-head code review/classification pending
- `test/macos-nested-firmlink-preflight` — full exact-head code review/classification pending
- `test/macos-nested-system-data-mappings` — full exact-head code review/classification pending
- `test/macos-openat-resolve-beneath-firmlink` — full exact-head code review/classification pending
- `test/windows-final-file-mutation-race` — full exact-head code review/classification pending
- `test/windows-intermediate-reparse-race` — full exact-head code review/classification pending
- `test/windows-junction-race-retry` — full exact-head code review/classification pending
- `test/windows-obj-dont-reparse-runtime-probe` — full exact-head code review/classification pending
- `test/windows-preexisting-share-conflict` — full exact-head code review/classification pending
- `test/windows-real-volume-mountpoint` — full exact-head code review/classification pending
- `test/windows-sdk-abi-probe` — full exact-head code review/classification pending
- `test/windows-symlink-reparse-coverage` — full exact-head code review/classification pending
- `test/windows-volume-mountpoint-coverage` — full exact-head code review/classification pending

### PR #182 — canonical digest fixture coverage follow-up
- PR head advanced to `76b6769c2eb6f24caf9bd0be1694402bccd3d7c6` by commit `76b6769c2eb6f24caf9bd0be1694402bccd3d7c6`.
- Removed the redundant `run_command_variant` fixture alias that duplicated `empty_argument_list`; expanded `distinctPairs` to explicitly compare all three action tags pairwise: read_file/propose_patch, read_file/run_command and propose_patch/run_command.
- This is a fixture-clarity and coverage-completeness improvement, not a defect in the digest algorithm or a collision in the original distinct read_file/run_command pair. The v1 encoding and all expected digests remain unchanged.
- Change and status were recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md` on the PR branch (commit `2f7b205be6a4ac48047651f38be835cdbf4de79c`) and PR comment #7473525349.
- Exact-head Contract Validation, TypeScript CI and Rust Core Tests are still pending/unverified for the new head. PR #182 remains draft/open, diverged 36 ahead / 10 behind its declared parent, non-mergeable, and without independent approval.

### PR #192 — Rust parser resource budgets: current status
- Current head: `bfe531021fa9f5b8ed942acff8263a9fdbdaf663`. Its two commits after the previously tested code head `32a9fc5a71a27746508255e61d3292f393bed4e9` are documentation-only; compare confirms no source files changed in those two commits.
- Re-fetched current Rust source confirms 4,096 per-object members, 16,384 total object members, 16,384 total array elements, checked increments, 128-level nesting, and the 12 MiB frame ceiling. Exact/over boundary tests and sibling/array positive controls are present.
- The implementation code head `ca35beaf5ca31972c13d1b06c74f2d1c34c9db19` was validated by Rust Core Tests #47632410388 (9/9), Contract Validation #47632410312 and Native Artifact Builds #47632410336; the documented source successor `32a9fc5a71a27746508255e61d3292f393bed4e9` includes those tests. The latest two commits are documentation-only. Do not mislabel the latest docs-only head as a separately rerun code CI.
- PR #192 is exactly 3 commits ahead / 0 behind its declared PR #178 parent head `c8635b95ce55343e0e03b06c174db0ea336de8a1`; however the PR remains draft/non-mergeable because its parent stack still requires reconciliation with the live authority parent and independent security review.

### PR #196 — protocol v2.1 shared parser integration review
- Reviewed exact current head `8d5b708fc705dda606571b08d8d978a5fd93d535` and recorded scoped review comment #7473525950.
- No new blocking defect found in the scoped parser integration. The initial frame is scanned before version dispatch, request-ID extraction, Value construction and DTO deserialization. All later v2.0 and v2.1 frames use the same strict scanner.
- Confirmed decoded duplicate-key checks, nested traversal, 128-level nesting, 4,096 per-object members, 16,384 total object members, 16,384 total array elements, checked arithmetic, trailing-input rejection and 12 MiB frame bound. Tests cover duplicate/escaped keys, nested action duplicates, sibling/array positive controls, exact/over budgets and v2.1 fail-stop subprocess behavior.
- Exact current-head Rust Core Tests passed all 9 platform jobs and Contract Validation passed. No TypeScript CI result is claimed for this Rust-only change.
- Current review record was added to `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md` on the PR branch (commit `fbe72fb23eda8c94a2f0e8ab0f62aeeca7759324`). PR #196 remains draft/open; no formal review submissions or independent security approval are present. Parent PR #195 stack and independent review remain open gates.

### Corrected coding-review order
1. **PR #182:** run exact-head Contract Validation, TypeScript Node 20/22 CI, Node 24 vector tests, Python tests and Rust Core Tests after the fixture change; then reconcile its 36-ahead/10-behind ancestry.
2. **PR #192 / #178:** preserve the member/array budget implementation from #192; independently reconcile the #178 parent stack and confirm exact tested source ancestry; request independent security review.
3. **PR #196 / #195:** review fail-stop semantics and combined v2.1 dispatcher tree independently; exact Rust/Contract checks are green, but parent-stack reconciliation and independent approval remain.
4. **PR #183:** next code review — required message/expiry schema and Rust serializer/deserializer behavior, including missing/empty/over-limit and Unicode boundary cases; verify exact-head CI.
5. Continue the 199-branch audit backlog above; mark individual refs reviewed only after exact-head review and evidence are recorded.
6. Finish independent native filesystem, dependency, approval and integration reviews. Run the secondary audit only after all task work and branch classification are complete. Merge/close/delete only after that audit.

**Execution result:** PR #182 fixture refinement committed and documented; PR #196 current-head scoped review completed and documented; PR #192 current source and prior exact-code CI reconciled. Full branch inventory is now 200 refs, with 199 non-main branches explicitly queued. **All branches reviewed: NO.** No PR was merged/closed, no branch was deleted, and no privileged write, patch, command, approval-grant or execution-token capability was enabled.

## Repository review continuation — PR #192 bounded parser review and PR #196 integration review — 2026-12-07

### PR #192 — Rust parser resource-budget child branch
- Reviewed current PR head `0bfa35054424d78a8663392815c73df83fea1541`, including the complete Rust parser diff, boundary tests and `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- No blocking defect was confirmed in the scoped resource-budget implementation. The pre-materialization `DeserializeSeed`/`Visitor` scan still compares decoded keys in an object-local `HashSet`, traverses nested arrays/objects, caps nesting at 128 and rejects trailing content before the second `serde_json::Value` parse.
- Limits are 4,096 members per object, 16,384 total object members per frame and 16,384 total array elements per frame. Checked increments fail closed. Tests cover exact/over boundaries for each budget and positive controls for repeated names in sibling objects and separate array objects.
- Current PR head is two commits ahead of implementation head `ca35beaf5ca31972c13d1b06c74f2d1c34c9db19`; compare confirms both later commits change only `docs/security/CONTROLLED_WRITE_DESIGN.md`. Source/tests are unchanged after the implementation commit.
- Implementation head passed Rust Core Tests #47632410388 (9/9), Contract Validation #47632410312, and Authority Native Artifact Builds #47632410336 (5/5). The docs-only successor has GitGuardian on its own SHA but no separate Rust/Contract run; no new run is claimed.
- Current compare against declared parent PR #178 head `f6a912b9cd3eaba80a2b7bc8dd374e4f824f42ee`: 6 ahead / 1 behind, merge base `c8635b95ce55343e0e03b06c174db0ea336de8a1`; GitHub reports `mergeable=false`. Parent PR #178 remains divergent from the live authority base.
- Scoped review comment #7473527247 and the corresponding security design document update record this result. No formal review submission/inline thread or independent security approval is present.
- **Disposition:** scoped review complete; no blocking defect confirmed. Keep PR #192 draft/open pending parent-stack reconciliation and independent security review. Preserve the limits and tests in the resolved v2.1 parser stack.

### PR #196 — bounded raw parser integrated into protocol v2.1
- Reviewed current PR metadata head `fbe72fb23eda8c94a2f0e8ab0f62aeeca7759324`, including the shared dispatcher, v2.0/v2.1 parser call paths, Rust unit tests, v2.1 subprocess tests and security design document.
- No blocking defect was confirmed in the scoped source review. The initial frame is scanned before protocol-version dispatch, request-ID extraction, Value materialization and DTO construction; subsequent v2.0 and v2.1 frames use the same scanner.
- The scanner compares decoded keys, traverses nested arrays/objects, rejects trailing input, and enforces 128 nesting levels, 4,096 per-object members, 16,384 total object members and 16,384 total array elements with checked increments. The 12 MiB frame bound remains.
- Tests cover escaped-equivalent and nested duplicate keys, sibling/array positive controls, exact/over budgets, and v2.1 subprocess fail-stop behavior without a correlated operational response.
- At review time, exact-head Rust Core Tests and Contract Validation were **in progress**, not passed. The current metadata compare is 11 ahead / 0 behind declared parent PR #195 head `7293cbf8f31137babd39ba4d9be76e8d406d1e28`; GitHub reports mergeable=true. Recheck workflows after completion.
- Review and design record update are recorded in PR comment #7473525950 and `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md`. No independent security approval or inline thread is present.
- **Disposition:** scoped review complete with no blocker confirmed; keep draft/open pending exact-head CI completion, independent security review and final parent-stack audit. No write/patch/command capability is enabled.

### Refreshed branch census — 2026-12-07
- Retrieved both pages of the GitHub branches API (`per_page=100`): **200 unique branches**; page 3 is empty. This is the complete branch-name/head-SHA inventory at this checkpoint.
- Compared branch names with the existing branch-head ledger: **7 newly added branches** need to be added to the ledger. Their current API head SHAs and associated PR branches are:
  1. `design/runtime-security-decision-freshness-v1` — `b2e719784470fc9c6c9876306cb0f3f195fe95c5` — PR #198; not reviewed at this exact SHA.
  2. `fix/approval-registration-generation-lifecycle` — `986869376713bebb748a95d693a01145d47529c5` — PR #194; not reviewed at this exact SHA.
  3. `fix/protocol-v21-fail-stop-contract` — `7293cbf8f31137babd39ba4d9be76e8d406d1e28` — PR #195; prior scoped review exists, but branch is retained in the independent/ancestry audit.
  4. `fix/rust-authority-json-member-budgets` — `bfe531021fa9f5b8ed942acff8263a9fdbdaf663` — PR #192; scoped review completed as recorded above.
  5. `fix/snapshot-pre-acquisition-freshness` — `013a10912977e646099fca3133e8a3328958c0e4` — PR #193; not reviewed at this exact SHA.
  6. `fix/v21-raw-json-parser-integration` — `8d5b708fc705dda606571b08d8d978a5fd93d535` — PR #196; PR metadata currently reports head `fbe72fb23eda8c94a2f0e8ab0f62aeeca7759324`. This branch-ref/PR-head mismatch must be reconciled before claiming exact-head review/CI coverage.
  7. `integration/security-decision-contract-resolved` — `5120d7de0354537ae329b0b4645160fdb18e9d9d` — PR #197; not reviewed at this exact SHA.
- The previously recorded nine unmatched/stale-head branches remain in the coding-review ledger; their exact current heads and PR ancestry still need revalidation. The seven new branches above are not additional unmatched branches by branch-name association, but branch-to-PR exact-SHA equality is not assumed.
- **All branches reviewed: NO.** The branch inventory is complete by name/SHA, but source review is incomplete. Prior review evidence applies only to the exact SHA it identifies; do not infer review completion from PR association or CI.
- The prior 194-branch count is superseded by this 200-branch census. The all-state PR inventory still needs a fresh complete pagination/association reconciliation; the open-PR search returned only its first 100 results.

### Updated coding-review queue
1. **PR #178 / #192 resolved parser stack:** reconcile the parent PR #178 ancestry with the live authority parent while preserving PR #192's resource limits and tests; then validate the combined exact head and obtain independent security review.
2. **PR #196:** recheck exact-head Rust Core Tests and Contract Validation completion; reconcile the branch-ref/PR-head mismatch and retain fail-stop/parser behavior in the integrated v2.1 stack.
3. PR #177 — exact-head TypeScript Node 20/22 compile/Jest/lint and parent ancestry reconciliation.
4. PR #182 — enforce TypeScript u64 domain parity and validate exact-head Python/Jest/Node/Rust workflows.
5. PR #183 — verify required message/expiry custom serialization/deserialization on exact current head; exact-head Rust/Contract CI and ancestry reconciliation.
6. Add the five not-yet-reviewed branch heads above (PRs #198, #194, #193, #197, and the #195 independent review/ancestry refresh) to the current-head code-review queue.
7. Revalidate the nine previously unmatched/stale-head branches, including the Windows SDK probe, Linux tmpfs root, macOS firmlink rebase, sidecar CI scope and approval-protocol rebase.
8. Complete independent native filesystem, approval-boundary and dependency reviews; perform the full secondary audit before merging, closing or deleting branches.

**Execution result:** PR #192 scoped source review completed with no blocker confirmed; its implementation CI evidence is valid for the code head, with documentation-only commits afterward. PR #196 scoped source review completed with no blocker confirmed; exact-head Rust/Contract CI was still running at review time. Current branch inventory is 200 unique branches with seven new ledger entries. **All branches reviewed: NO.** No PR was merged/closed, no branch deleted, and no privileged capability was enabled.

### Validation refresh — PR #196 exact current head and branch-ref reconciliation — 2026-12-07
- The PR #196 documentation review was committed on its branch as `b605d06b051d2472fe4996fce4b66e4c69fb3963`; the live branch ref now resolves to that same SHA and PR #196 metadata also reports that head. This resolves the earlier temporary mismatch between the branch API snapshot (`8d5b708...`) and PR metadata (`fbe72fb...`).
- The earlier exact-head attempt on `fbe72fb23eda8c94a2f0e8ab0f62aeeca7759324` did not complete cleanly: Contract Validation and several Rust matrix jobs were cancelled; some Linux/macOS jobs succeeded and one macOS Intel job was still in progress. Do not count that attempt as a complete matrix pass.
- Fresh workflows have started on the current head `b605d06b051d2472fe4996fce4b66e4c69fb3963`: Rust Core Tests is queued and Contract Validation is in progress. Nine Rust platform jobs are queued; the validator is in progress. GitGuardian passed. Exact-head functional CI remains pending.
- Updated branch ledger head for `fix/v21-raw-json-parser-integration` to `b605d06b051d2472fe4996fce4b66e4c69fb3963`. PR #196 remains draft/open; GitHub currently reports mergeable=true against its declared PR #195 parent.
- **Next action:** recheck both workflows on this exact SHA; if any platform job is cancelled, rerun the cancelled jobs and require all 9/9 Rust jobs plus Contract Validation to succeed before marking validation complete.

### PR #183 — required security-decision message/expiry: next scoped review finding
- Reviewed the schema, Python schema tests, Rust custom serializer/deserializer and current PR discussion at head `582fc90c20916801d9de7c2f6d2d1c8b0defd339`.
- **Blocking schema/Rust parity finding posted as PR comment #7473549760:** the schema requires `approvalChallenge` for `approval_required` and forbids it for `deny`/`allow`, but Rust `SecurityDecisionContract::validate()` only checks message length. Since both custom deserialization and serialization call this validator, Rust can accept and emit values rejected by the schema. Require the same conditional in the shared validator and test inbound/outbound behavior for all decisions.
- Additional decision needed: schema marks issued/expiry fields as `format: date-time`; Rust treats them as plain strings. The PR correctly disclaims trusted-time/freshness semantics, but must explicitly decide syntax-only RFC3339 validation or document consumer-side-only format validation. Syntax must not be represented as timestamp trust.
- Positive findings: required message/expiry fields are present; empty message is intentionally allowed; Rust message bounds use Unicode scalar count matching JSON Schema maxLength; custom serialization validates before emitting.
- Exact current-head Rust Core Tests and Contract Validation are not visible. PR #183 is 21 ahead / 10 behind its declared base, diverged/non-mergeable, with no independent approval.
- Review finding and status recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md` on the PR branch (commit `5511a60ccd4695e98952861152344a9fc7c0274c`). Keep draft/open pending conditional parity, date-time syntax decision, exact-head CI, ancestry reconciliation and independent review.

### PR #182 validation refresh
- Fixture refinement commit `76b6769c2eb6f24caf9bd0be1694402bccd3d7c6` is present on the PR head. The only check-run currently returned for that exact head is GitGuardian Security Checks (success); Contract Validation, TypeScript CI and Rust Core Tests are not yet present. Do not mark the fixture refinement CI-validated.
- The prior tracker text describing the duplicate alias as an invalid digest or an equal read_file/run_command pair was too strong. The original read_file/run_command pair had distinct tags/digests; the refinement removes a redundant duplicate vector and makes all three tag comparisons explicit. It is a coverage-quality improvement, not a demonstrated encoding defect.

**Next coding-review task:** remediate PR #183's Rust decision/challenge conditional parity and settle the date-time syntax contract, then run exact-head Contract Validation and Rust Core Tests. Continue the 199-branch exact-head audit backlog; **All branches reviewed: NO**.

### PR #183 — Rust decision/challenge parity remediation committed
- Implemented review finding #7473549760 in Rust `SecurityDecisionContract::validate()`: `approval_required` requires a challenge; `deny` and `allow` forbid one. Because custom deserialization and serialization both call the validator, the invariant is enforced inbound and outbound.
- Added inbound tests for approval_required missing/present challenge and deny/allow with forbidden challenge; added outbound serialization tests for valid/invalid combinations.
- Source commit: `dbcc168071e3e2eae45ddb565398a41d5b3dc023`; respective design-document update commit: `3edde31c91efdcd8a2c9fff9560aa435ee9f3743`; PR comment #7473562546.
- Timestamp format boundary is now explicitly documented: Rust DTO fields remain strings; consumers validating against the JSON Schema must enable `format: date-time`. This is syntax checking only, not trusted-time semantics, ordering or freshness.
- Exact-head Rust Core Tests and Contract Validation are pending for the new code head. PR #183 remains draft/open and non-mergeable (21 ahead / 10 behind declared parent); independent security review and ancestry reconciliation remain mandatory.

**Current next action:** run exact-head Rust Core Tests and Contract Validation on PR #183's new code head. If green, proceed to the next unreviewed feature branch/PR from the 199-ref backlog; do not merge or close anything before the final secondary audit.

### PR #183 post-remediation validation checkpoint
- Source implementation head: `dbcc168071e3e2eae45ddb565398a41d5b3dc023`; current PR head: `3edde31c91efdcd8a2c9fff9560aa435ee9f3743`.
- Compare confirms the one commit after the source head changes only `docs/security/CONTROLLED_WRITE_DESIGN.md`; the Rust source/test code is unchanged.
- Exact source-head workflow lookup shows only GitGuardian Security Checks succeeded. No Rust Core Tests or Contract Validation run is present for the remediation commit. The documentation-only successor also has no PR/push workflow run.
- **Status:** conditional validation fix committed, but uncompiled/unverified by CI. Do not mark PR #183 complete until Rust Core Tests and Contract Validation pass on `dbcc168...` or a later code-equivalent head. PR remains draft/non-mergeable; independent review and ancestry reconciliation remain open.

## PR #183 follow-up schema/Rust parity remediation — 2026-12-07

### Work executed
Continued the next coding-review task from the tracker: the security-decision contract parity review on PR #183. The earlier blocking conditional mismatch (approval_required must carry a challenge; deny/allow must not) was already implemented on the branch. I then expanded the review against the actual schema and found additional unimplemented constraints.

- Added `deny_unknown_fields` to the inbound top-level decision wire DTO and nested approval-challenge DTO, matching `additionalProperties: false`.
- Extended the shared `SecurityDecisionContract::validate()` (called by both custom Deserialize and Serialize) to enforce:
  - `contractVersion == "1.0"`
  - `requestId`, `proposalId`, and `approvalChallenge.challengeId`: 1–128 Unicode scalar values
  - `reasonCode`: ASCII pattern `^[A-Z0-9_]{1,64}$`
  - `approvalChallenge.actionDigest`: exactly 64 ASCII hexadecimal characters
  - Existing message limit of 2,000 Unicode scalar values and the decision/challenge conditional.
- Added Rust regressions for unknown top-level/nested properties, wrong version, empty/overlong IDs, invalid reason codes, malformed challenge IDs/digests, and outbound invalid-value rejection.
- Kept JSON Schema unchanged; Rust was brought into closer parity rather than weakening the schema.
- Timestamp decision: Rust retains timestamp strings. Consumers must enable JSON Schema `format: date-time` validation for syntax checking. This is not trusted-time, ordering, freshness or authorization validation.

### Commits and review record
- Source implementation: `8da99c0f94a499e60c41a1b148407b76ddd7069d`.
- Test-fixture correction: `5ce692cca772335d5192d55c08a1d7dcf0b1c40b`.
- Security design record: `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681`.
- PR review comment: #7473590000.
- Current PR #183 head: `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681`.

### Validation and remaining gates
- Exact-head Rust Core Tests and Contract Validation have not appeared for the current head. GitGuardian was in progress at the last check. **CI is pending; no test pass is claimed.**
- PR #183 is 27 ahead / 10 behind its declared live parent `build/authority-native-artifact-matrix`, diverged at merge base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`; GitHub reports `mergeable=false`.
- Keep PR #183 draft/open pending exact-head CI, parent ancestry reconciliation and independent security review.
- No authentication, trusted timestamp semantics, approval grant, write, patch or command capability is added.

**Task status:** implementation and scoped review executed; exact-head CI pending; ancestry and independent review pending. No merge or close performed.

### Updated coding-review queue
1. Recheck PR #196 exact-head Rust matrix and Contract Validation; only mark complete when all 9 platform jobs and the validator succeed on the same SHA.
2. PR #183: validate the new schema-parity implementation on exact head, then reconcile its 27-ahead/10-behind parent ancestry and obtain independent review.
3. PR #182: exact-head Python/Jest/Node/Rust validation after fixture refinement, then reconcile ancestry.
4. PR #177: TypeScript Node 20/22 compile/Jest/lint and ancestry.
5. PR #192/#178: reconcile parser-budget stack with live authority parent and independent review.
6. Continue current-head review of PRs #194, #193, #197 and #198; record evidence against exact branch SHAs.
7. Continue the 199 non-main branch review ledger; revalidate stale heads before treating old reviews as current.

**All branches reviewed: NO.** The latest complete branch inventory remains 200 refs (199 non-main). Individual code review remains incomplete; branch-to-PR association and CI status do not count as source review.

### Validation refresh — PR #196 exact-head CI completed — 2026-12-07
- Rechecked PR #196 current head `b605d06b051d2472fe4996fce4b66e4c69fb3963`.
- Rust Core Tests: **9/9 platform jobs succeeded** (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15, macOS 15 Intel, macOS 26, macOS 26 Intel).
- Contract Validation: **passed**.
- GitGuardian Security Checks: **passed**.
- All reported checks belong to the exact current PR head. The earlier cancelled attempt on the predecessor SHA remains historical and is superseded by this complete successful run.
- PR #196 remains draft/open and mergeable against its declared PR #195 parent. Independent security review and final parent-stack audit remain outstanding; CI success alone does not authorize merge.
- PR #183 schema-parity implementation remains on head `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681`. Its only check so far is GitGuardian success; Rust Core Tests and Contract Validation have not appeared. Keep its CI gate pending.
- Branch census rechecked page 3: zero entries; the complete branch inventory remains 200 refs (199 non-main). **All branches reviewed: NO.**

## PR #182 current-head cross-language digest review — 2026-12-07

### Review performed
Reviewed PR #182 exact current head `2f7b205be6a4ac48047651f38be835cdbf4de79c`: TypeScript/Python/Rust encoders, shared fixture, Node/Jest/Python/Rust consumers, and Contract Validation/TypeScript workflow changes.

- No new blocking defect was confirmed in the scoped implementation/test diff.
- TypeScript preserves the NUL-terminated v1 prefix, action tags, big-endian u64 encoding, UTF-8 byte lengths and optional markers. It rejects negative/fractional/unsafe/out-of-u64 number values, accepts full-u64 bigint, and rejects lone UTF-16 surrogates before TextEncoder replacement.
- Python rejects bool/float/negative/over-u64 values and rejects surrogate code points at UTF-8 encoding. Rust uses typed `Option<u64>`.
- Shared vectors are consumed by Jest, Node 24, Python and Rust. The fixture checks digest values and all listed distinct pairs; the matrix explicitly compares read_file/propose_patch/run_command action tags pairwise.
- Workflow path filters and test wiring include the contract examples/fixtures and Python/Node vectors. No normative v1 encoding or digest bytes were changed.

### Exact-head CI and integration
- Current head `2f7b205be6a4ac48047651f38be835cdbf4de79c`: GitGuardian passed; exact-head Contract Validation, TypeScript Node 20/22 and Rust Core Tests have not appeared. Older green results are not transferable.
- Parent compare: 27 ahead / 10 behind `build/authority-native-artifact-matrix`, merge base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`; GitHub reports non-mergeable.
- No independent approval or inline review thread is present.
- Scoped review comment: #7473603977.

**Disposition:** scoped review complete; no new blocker confirmed. Keep PR #182 draft/open pending exact-head Contract/TypeScript/Rust CI, ancestry reconciliation and independent review. Digest remains an identifier only, not approval or authorization.

### Coding-review queue refresh
1. PR #183: exact-head Rust Core Tests/Contract Validation for schema-parity remediation; then ancestry reconciliation and independent review.
2. PR #182: exact-head Contract Validation, TypeScript Node 20/22 and Rust Core Tests; then parent ancestry reconciliation and independent review.
3. PR #177: TypeScript Node 20/22 compile/Jest/lint and ancestry review.
4. PR #194, #193, #197 and #198: review exact current branch SHAs and update their respective design records.
5. PR #178/#192 and #195/#196: finish parent-stack reconciliation and independent security review.
6. Continue the non-main branch audit ledger; review status is per exact SHA, not per branch name alone.

**All branches reviewed: NO.** The complete inventory remains 200 refs (199 non-main); the outstanding branch-review backlog is not cleared by these scoped PR reviews.

## PR #177 current-head TypeScript sidecar review — 2026-12-07

- Reviewed exact current head `caea58d0f64c3b8bf96b37c8a29f979535fe6d90`: proposal snapshotting, duplicate-key scanner, nesting/member/array budgets, ID allowlist, response correlation, FakeChild tests and security design record.
- No new blocking defect was confirmed in the scoped source review. The caller-mutation cold-start test verifies the immutable snapshot is what is sent; the scanner rejects duplicate decoded keys before JSON.parse and applies 128-depth, 4,096 per-object, 16,384 total-member and 16,384 total-array-element limits, plus 12 MiB frame cap.
- Exact current-head checks: GitGuardian success only; no TypeScript Node 20/22 workflow run returned. Prior TypeScript CI #47479024222 predates the resource-budget changes and is not transferable.
- Parent compare: 20 ahead / 32 behind live `build/authority-native-artifact-matrix`, diverged at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; GitHub reports non-mergeable. No independent review approval/inline thread.
- Scoped review comment #7473612478; current findings recorded in `docs/security/CONTROLLED_WRITE_DESIGN.md` on the PR branch.
- **Disposition:** source review complete with no new blocker confirmed; keep PR #177 open pending exact-head TypeScript CI, parent ancestry reconciliation and independent security review.

### Coding-review queue — latest
1. PR #183: exact-head Rust Core Tests/Contract Validation for schema-parity hardening; then ancestry and independent review.
2. PR #182: exact-head Contract Validation, TypeScript Node 20/22 and Rust Core Tests; then ancestry and independent review.
3. PR #177: exact-head TypeScript Node 20/22 CI; then reconcile 20-ahead/32-behind ancestry and obtain independent review.
4. PR #194, #193, #197 and #198: current-head code review and respective design-record updates.
5. PR #178/#192 and #195/#196: parent-stack reconciliation and independent security review.
6. Continue the remaining non-main branch ledger and refresh stale SHAs before marking any branch reviewed.

**All branches reviewed: NO.** Complete branch inventory remains 200 refs (199 non-main). Exact-head code review is incomplete across the backlog.

## PR #194 current-head registration-generation lifecycle review — 2026-12-07

- Reviewed exact current head `986869376713bebb748a95d693a01145d47529c5`: WorkspaceRegistry generation identity, ApprovalStore registration-scoped challenge operations, v2.1 issue/consume/revoke/EOF/shutdown handlers, and lifecycle regression tests.
- No blocking defect was confirmed in the scoped review. The same-root re-registration test keeps both generations live, rejects the original challenge against the replacement handle, then proves it remains valid on the original handle before explicit revoke.
- Transactional revoke-failure tests verify rollback and preservation of the monotonic deadline. Session cleanup removes registration-bound challenges while preserving unrelated unscoped prototype challenges.
- Exact-head CI passed: Rust Core Tests 9/9 platform jobs, Contract Validation and GitGuardian.
- PR #194 is 17 ahead / 0 behind its declared `impl/authority-approval-protocol-v21` base; GitHub reports mergeable=true against that base. Full parent-stack reconciliation to main remains outstanding.
- Handler remains sequential; concurrent revoke/consume synchronization and durable-store lifecycle are not claimed. No independent security review is present.
- Scoped review comment #7473624256; result recorded in `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md`.

**Disposition:** scoped review complete and exact-head CI green; keep draft/open pending parent-stack audit and independent security review.

## PR #193 current-head pre-acquisition freshness review — 2026-12-07

- Reviewed exact current head `013a10912977e646099fca3133e8a3328958c0e4` across Linux, macOS and Windows snapshot adapters and the approval trust-boundary record.
- No blocking production-code defect was confirmed. All three adapters sample the shared monotonic clock at the start of capture, before native acquisition, and pass that timestamp to `CapturedWorkspaceSnapshot::new_at`.
- Exact-head CI passed: Rust Core Tests 9/9 platform jobs, Contract Validation and GitGuardian.
- Declared parent compare: 5 ahead / 0 behind; GitHub reports mergeable=true against the declared base.
- **Remaining test gap:** no deterministic adapter-level delayed-acquisition regression. Existing synthetic timestamp tests cover the age boundary but do not prove native acquisition latency is included by each adapter. No test files are changed by this PR.
- Registration/session identity binding, independent security review and atomic snapshot semantics remain separate gates. Review comment #7473633418; current result recorded in `docs/security/APPROVAL_TRUST_BOUNDARY.md`.
- **Disposition:** scoped source review complete, exact-head CI green, test-coverage gap remains. Keep PR #193 draft/open pending deterministic latency regression and independent review.

### Coding-review queue refresh
1. PR #183 exact-head Rust/Contract CI for schema parity; then ancestry reconciliation and independent review.
2. PR #182 exact-head Contract Validation, TypeScript Node 20/22 and Rust CI; then ancestry reconciliation and independent review.
3. PR #177 exact-head TypeScript Node 20/22 CI; then parent ancestry reconciliation and independent review.
4. PR #193 add deterministic native acquisition-latency regression; PR #194 already scoped-reviewed and exact-head CI green.
5. PR #197/#198 current-head review and design records.
6. PR #178/#192 and #195/#196 parent-stack reconciliation/independent review.
7. Continue the full non-main branch review ledger.

**All branches reviewed: NO.** Current branch census remains 200 refs (199 non-main); source-review backlog remains open.

## PR #198 runtime freshness design review — 2026-12-07

- Reviewed exact head `b2e719784470fc9c6c9876306cb0f3f195fe95c5`, the complete 142-line runtime freshness design.
- Positive: accurately distinguishes the unused v1 DTO from the live v2 response; preserves policy-only `allow`; rejects client timestamps as authority time; leaves TTL/trust model as explicit decisions; requires versioned negotiation and extensive adversarial/cross-language tests.
- Blocking design ambiguity: the process-epoch model says responses/challenges are bound to a random process epoch, but the proposed response contract does not specify an epoch/session identifier or handshake negotiation location. Parent cannot reliably reject a stale response from a prior child generation without this binding.
- Blocking semantic ambiguity: the doc says UTC timestamps may be informational under process-epoch freshness, but other sections require timestamp ordering/expiry checks and TypeScript timestamp validation. Specify exactly which component enforces TTL using monotonic time, whether the parent compares UTC fields, and what the UTC values mean. Align sections 3/4/6/7/9 before implementation.
- Review comment #7473646650; findings recorded in `docs/security/RUNTIME_SECURITY_DECISION_FRESHNESS_V1.md`.
- PR #198 is docs-only, one ahead / zero behind PR #197's declared base; mergeable=true against that base. GitGuardian passed; no functional CI is applicable to this documentation-only change.
- Parent PR #197 exact-head Contract Validation, TypeScript Node 20/22, Rust Core Tests 9/9 and native artifact builds passed. No independent review submission/thread exists.

**Disposition:** design review complete; keep PR #198 draft/open until epoch/session binding and monotonic-vs-wall-clock semantics are resolved. No runtime freshness boundary or privileged capability is implemented.

### Branch-review status checkpoint
- Branch inventory: 200 unique refs (199 non-main), with page 3 empty.
- Reviewed exact heads in this cycle: PR #182, #177, #194, #193, #197 (existing exact-head review and green CI revalidated), and #198 (design review).
- PR #196 exact-head CI is now green 9/9 plus Contract Validation; source review remains scoped and independent review pending.
- PR #183 schema parity remediation is committed, but only GitGuardian is visible on its latest head; Rust/Contract CI pending.
- **All branches reviewed: NO.** The inventory is complete, but the 199 non-main branch review ledger still contains unreviewed/stale-head refs. Do not infer branch review completion from associated PR or CI status.

## Consolidated execution status — 2026-12-07

### Current PR heads and review/validation status
| PR | Current head | Review status | Exact-head validation / blocker |
|---|---|---|---|
| #196 | `b605d06b051d2472fe4996fce4b66e4c69fb3963` | Scoped source review complete | Rust 9/9, Contract Validation and GitGuardian passed; independent security review/parent-stack audit pending |
| #194 | `3bfe868bdf31ba7f33df9342a24f6373dda007ba` | Scoped source review complete on code head `9868693...`; successor is docs-only | Rust 9/9, Contract Validation and GitGuardian passed on code head; parent-stack audit/independent review pending |
| #193 | `955af991fdd604d5d411721a508317848cf21c97` | Scoped source review complete on code head `013a109...`; successor is docs-only | Rust 9/9, Contract Validation and GitGuardian passed on code head; deterministic adapter acquisition-latency regression missing |
| #198 | `8d91d9b3ff9894af7a1fd70ccf9421028617b261` | Design review complete on design head `b2e7197...`; successor is docs-only | GitGuardian passed; blocking design ambiguity: epoch/session token location and monotonic-vs-wall-clock validity semantics |
| #197 | `5120d7de0354537ae329b0b4645160fdb18e9d9d` | Existing scoped integration review revalidated | Contract Validation, TypeScript Node 20/22, Rust 9/9 and native artifact builds passed; live v2 runtime still emits old five-field response, so no freshness enforcement |
| #183 | `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681` | Schema/Rust parity remediation committed and reviewed | GitGuardian passed only; Rust Core Tests/Contract Validation absent. PR remains 27 ahead / 10 behind and non-mergeable |
| #182 | `2f7b205be6a4ac48047651f38be835cdbf4de79c` | Scoped current-head review complete | GitGuardian passed only; exact-head Contract Validation, TypeScript Node 20/22 and Rust CI absent. PR remains 27 ahead / 10 behind and non-mergeable |
| #177 | `ec2eacd12c41e0678616e329c5ca3125dff43088` | Scoped source review on `caea58d...`; successor is docs-only | GitGuardian passed only on docs successor; exact-head TypeScript CI absent. Parent compare 20 ahead / 32 behind and non-mergeable |

### Branch census confirmation
- Re-fetched both GitHub branch API pages: 100 + 100 entries, **200 unique branches**.
- Re-fetched page 3: **0 entries**. This remains the complete branch inventory at this checkpoint.
- **All branches reviewed: NO.** The 199 non-main branch review ledger remains incomplete. Reviews are tied to exact code SHAs; documentation-only successor commits are separately noted above.
- PR #197 has an exact-head author-associated scoped review comment and successful exact-head CI, but no independent review approval. PR #198 design review has a documented blocker and no independent review.

### Next execution order
1. **PR #183:** get Rust Core Tests and Contract Validation on exact head `132c6eb...`; then reconcile 27-ahead/10-behind ancestry. Do not merge while checks are absent.
2. **PR #182:** trigger/obtain Contract Validation, TypeScript Node 20/22 and Rust Core Tests on exact head `2f7b205...`; then reconcile 27-ahead/10-behind ancestry.
3. **PR #177:** obtain TypeScript Node 20/22 CI for code head `caea58d...` (or current docs successor with code ancestry confirmed); reconcile 20-ahead/32-behind parent stack.
4. **PR #193:** add a deterministic adapter-latency regression for the pre-acquisition freshness timestamp; preserve the exact-head green CI evidence for the unchanged implementation.
5. **PR #198:** resolve epoch/session token wire placement and monotonic-vs-wall-clock semantics before implementation.
6. Complete independent security review and ancestry reconciliation for #194/#196/#197 and the #178/#192/#195 stacks.
7. Continue the 199 non-main branch code-review ledger; refresh each branch SHA before marking reviewed. Finish secondary audit before merge/close/delete actions.

**Execution result:** PR #196 CI confirmed green; PR #183 Rust/schema parity remediation committed and documented; PR #182 and #177 current-head reviews recorded; PR #194 source review and exact-head CI green; PR #193 review confirmed its deterministic latency-test gap; PR #198 design blocker recorded; PR #197 exact-head CI and existing scoped review revalidated. **All branches reviewed: NO.** No PR merged/closed, no branch deleted, and no privileged capability enabled.

### Final document-head reconciliation — PR #182 and PR #197 — 2026-12-07
- PR #182 current branch head is `3801d1da27f6b9bb40d98d9effede9127060822c`. It is one commit after reviewed code head `2f7b205be6a4ac48047651f38be835cdbf4de79c`; compare confirms the successor changes only `contracts/action-digest-v1.md`. The current code review remains applicable. Functional CI is still absent on the code head; GitGuardian success only.
- PR #197 current branch head is `605717709c163751231baf09cfb1a4a4a4c7bc70`. It is one commit after reviewed integration head `5120d7de0354537ae329b0b4645160fdb18e9d9d`; compare confirms the successor changes only `docs/security/CONTROLLED_WRITE_DESIGN.md`. Exact integration CI remains green on the unchanged code head: Contract Validation, TypeScript Node 20/22, Rust 9/9 and native artifact builds.
- Both respective documents now contain the scoped review/validation notes. No code change is hidden in either documentation successor.
- Branch census remains 200 unique refs; page 3 is empty. **All branches reviewed: NO.**

## Branch-audit continuation and protocol client remediations — 2026-12-07

### Branch inventory refresh
- Re-enumerated GitHub branch pages 1 and 2: 100 + 100 entries, 200 unique branch refs. Page 3 remains empty. The complete current inventory is **200 branches: main plus 199 non-main**.
- The all-state PR search result is capped at its first 100 results; exact branch-to-PR association for the entire repository is therefore not fully reconciled in this pass. The prior unmatched/stale-head list is used as a targeted queue, not asserted as the exhaustive current unmatched set.
- **All branches reviewed: NO.** A full 199-branch exact-head code audit has not been completed. Scoped review of a branch's unique delta does not certify its inherited tree, all dependencies, or integration ancestry.

### Previously unmatched branches — exact-head scoped review updates

1. `security/approval-snapshot-binding`
   - Current head: `809294f0f7616df2c1f5fa5f436d74f76a49217e`.
   - Its parent `94f73c4163f2e9e3fa520e780b00f77cf4d65309` contains the one-line source correction in `snapshot_binding_digest`: borrow `snapshot.file_kind` rather than moving a non-Copy enum from a borrowed snapshot. Reviewed that source delta and its existing repeated-digest regression; no defect in the unique source change was confirmed.
   - The current tip is one docs-only commit after the reviewed source head; compare confirms only `docs/security/APPROVAL_TRUST_BOUNDARY.md` changed. Current branch tip is therefore source-reviewed plus documentation-only successor, not a review of the inherited 288-ahead/79-behind mainline history.
   - No matching PR or exact-head CI exists. Keep as a scoped-reviewed unmatched branch; inherited native snapshot/approval trust boundary and ancestry remain open.

2. `design/authority-approval-issue-consume-contract`
   - Current head: `25c15b442f1afa2994caed2039b7735a5cff9bfa`; its unique commit is one test-only delta after parent `fd33d945d832b89e5954dee8358dda3b7718cae0`.
   - Reviewed the exact test change: adds U+009F C1-control rejection and updates the positive Unicode long-s path control. The production path validator rejects C1 controls and applies ASCII-only uppercase folding, so accepting U+017F long-s is intentional and avoids Unicode case-folding false positives for Windows reserved device names.
   - The fake child returns a fixed capture acknowledgement length; the assertion is not a UTF-8 path-byte-length test and is not evidence of file-content byte-length semantics. No production code changes in this commit.
   - No matching PR or exact-head CI. The branch label does not describe the current commit's test-only path-validation delta; its inherited 497-ahead/79-behind history is not certified by this scoped review.

3. `impl/authority-approval-protocol-v21-rebased`
   - Current head: `290ca4b136727381563169657f9823212468d530`; four commits ahead / zero behind reviewed base `8f5bdc351896962d052058353cdf33acf88e1aa5`.
   - Found a TOCTOU gap: TypeScript issue/consume binding methods validated a caller-owned mutable action object, then crossed an async startup/request boundary before JSON serialization. A caller could mutate path/patch/digest/limit after validation but before dispatch.
   - Fixed by synchronously creating a fresh frozen action snapshot after validating plain-object prototype, exact own keys, enumerable data properties, field types and bounds. Both issue and consume now send the snapshot, not the caller object.
   - Added a deterministic held-hello regression for mutation during cold-start issue and a warm-connection consume mutation regression. Fixed the fake held-hello response to emit a newline-terminated frame.
   - Updated `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md` with the finding, remediation and limits.
   - No exact-head CI checks or workflow runs exist. The branch has no matching PR; relative to `impl/authority-approval-protocol-v21` it is 3 ahead / 8 behind and diverged; relative to the artifact-matrix base it is 23 ahead / 36 behind and diverged. Keep unmerged pending TypeScript Node 20/22 compile/Jest/lint, ancestry reconciliation and independent review.

4. `fix/typescript-sidecar-ci-scope`
   - Current head: `fd04945b710be2a40bda9da079749ac5b6295534`; five commits ahead / zero behind parent `e13a19bf9374e879707d7824b119155697acc807`.
   - Reviewed the original cancellation propagation fix: `ensureStarted(signal)` forwards the AbortSignal to `start(signal)`, so a pending hello exchange can be cancelled and the child terminated.
   - Added a regression that stalls hello, aborts the evaluation, and asserts cancellation plus child termination.
   - Historical exact-head workflow on predecessor `590ba5c5462223b21e85e6484357f7fbbed32e81`: compile passed and Jest passed 30/30 on Node 20 and Node 22; lint failed on 11 unrelated legacy errors in provider, webview and history-store files. No error was reported in the sidecar client/test files.
   - Added `lint:sidecar` for the sidecar client/test pair and changed the workflow to run that focused lint step. Kept the broad developer `npm run lint` command unchanged.
   - Current head has no checks or workflow runs; the historical predecessor run does not validate the new cancellation test or scoped lint. No current matching PR. Relative to PR #94's current head this branch is 3 ahead / 2 behind and diverged.
   - Keep unmerged pending exact-head Node 20/22 compile/Jest/scoped lint, ancestry reconciliation and independent review.

### Remaining unmatched/stale-head branch queue
The previously recorded list still has these non-main refs requiring exact-head source review and ancestry reconciliation:
- `ci/native-filesystem-platform-matrix` — `480ac803f27096606724b09a6cb49918a32ca53e`; historical PR #113 is closed at a stale head.
- `feat/macos-bulk-firmlink-preflight-rebase` — `bf2d918a761f8b2ef5f93316674f293a63046e80`; no exact current PR-head match.
- `test/linux-tmpfs-workspace-root` — `27e565bd3da80b797766ad2cb27aad648e7416b3`; PR #118 is closed at a stale head.
- `test/windows-sdk-abi-probe` — `e8ad9e7925d31c399d00e16d8d586fd27d176520`; PR #117 is closed at a stale head.
- `main` is the baseline, not a feature branch to review or open a PR against.

These four remaining refs are the next targeted branch reviews. They are not the only unreviewed branches: the wider 199 non-main branch audit remains incomplete.

### PR #183 CI blocker recheck
- PR #183 remains at `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681`; only GitGuardian success is recorded. Both pull_request and push workflow-run lookups return no Rust Core Tests or Contract Validation runs.
- No workflow-dispatch action is available through the connected GitHub capability, so no exact-head CI run can be truthfully claimed or triggered from this session. Keep the gate pending; do not merge.

### Execution result and next order
- Completed scoped source/test review of the four unmatched branches above (security snapshot binding, the C1/Unicode test-only branch, rebased protocol 2.1 client, and sidecar cancellation/CI-scope branch).
- Fixed the protocol 2.1 mutable-action TOCTOU gap and added deterministic issue/consume mutation regressions.
- Added deterministic cancellation-during-handshake coverage and narrowed CI lint to the sidecar client/test scope while preserving the broad lint command.
- Updated the respective security/protocol design docs and this main tracker.
- Next: review the four remaining unmatched/stale branch refs in the order listed; continue exact-head CI/ancestry work for PR #183/#182/#177; then complete the independent audit for #178/#192/#195/#196/#194/#193/#197/#198.
- **All branches reviewed: NO.** Inventory is complete at 200 refs, but full code review of 199 non-main branches and exact branch-to-PR reconciliation are incomplete. No PR merged/closed, no branch deleted, and no privileged capability enabled.

## Further branch review and Windows workflow fix — 2026-12-07

### Additional branch reviews completed

**feat/macos-bulk-firmlink-preflight-rebase**
- Current head after review documentation: `2ce95f0227b65dfa18b14a6707bba472eafbf0ff`; code commit reviewed: `bf2d918a761f8b2ef5f93316674f293a63046e80`.
- Scoped review of the unique code commit found no blocker in the change from ATTR_CMN_ERROR to libc-supported ATTR_CMN_FLAGS. The record parser still validates returned name/flags/no-firmlink attributes, bounds, terminators and absolute path equality.
- No test file changed. Exact-head CI on code commit had GitGuardian success but macOS, Windows, Ubuntu and Contract Validation were cancelled. Add a macOS attribute-layout regression before acceptance.
- Current branch is 17 commits behind the related feat/macos-bulk-firmlink-preflight branch; keep as stale/unmerged pending reconciliation and independent native review. Review result is in `docs/security/MACOS_SNAPSHOT_ADAPTER.md`.

**ci/native-filesystem-platform-matrix**
- Current head `480ac803f27096606724b09a6cb49918a32ca53e` is one docs-only commit after `6411f55e71497e7484ca368a38f3781106ba024a`.
- PR #113 and PR #114 are both merged into feature-stack branches. The current unique delta only records the scoped PR #114 Windows SDK/FFI review. No unique source/workflow delta remains on this retained branch tip.
- PR #114's reviewed code head had the explicit seven-job Rust matrix pass; its doc records the remaining OBJ_DONT_REPARSE contract discrepancy and lack of independent Windows security approval.

**test/linux-tmpfs-workspace-root**
- Current head `27e565bd3da80b797766ad2cb27aad648e7416b3` is one docs-only correction after `10474957bcd2d804757e7f7bd526c433a8a1b5c2`; PR #118 is merged into the feature stack.
- Verified run #45358956133: all 9 Rust jobs succeeded; Ubuntu 22.04/24.04/26.04 each passed tmpfs workspace-root setup, exact-byte capture, payload validation and cleanup. Windows and macOS jobs also passed their applicable native/core checks. Contract Validation #45358956095 passed.
- The current branch's unique delta is documentation-only and corrects the evidence to the completed run. No source changes are introduced by this tip.

**test/windows-sdk-abi-probe**
- Current head `e8ad9e7925d31c399d00e16d8d586fd27d176520` is one docs-only commit after merged PR #117 head `34392a1594160fa616944d6e8aca5e64dd640471`. The current tip contains no unique C source or workflow change.
- PR #117's exact reviewed code run #45358492846 passed all 9 Rust matrix jobs; Windows Server 2022/2025 each passed the C11 ABI probe, secondary-NTFS mount-boundary test, core suite and cleanup.
- Reconfirmed the Windows C probe workflow gap: pull_request.paths includes scripts/windows-*.c but push.paths did not. The retained branch is 27 commits behind its declared parent and has no unique source delta; fix was applied to the active PR #112 parent branch instead.

### Windows workflow path-filter remediation on active PR #112
- Updated `.github/workflows/rust-core-tests.yml` on `test/macos-15-firmlink-matrix` to add `scripts/windows-*.c` to push.paths, matching pull_request.paths.
- Workflow commit: `a801ec27010d69bb09608963de8ceca2c8e34293`.
- Recorded the rationale in `docs/security/WINDOWS_NT_FFI_SDK_AUDIT.md`; documentation commit: `d53e8168d9b982c27a5c8f98021e8236258830b6`.
- PR #112 current head is `d53e8168d9b982c27a5c8f98021e8236258830b6`, draft/open and still non-mergeable against its declared base. No exact-head checks or workflow runs were visible at the last recheck; validation remains pending.

### Updated known stale/unmatched branch disposition
- Scoped delta review now recorded for `security/approval-snapshot-binding`, `design/authority-approval-issue-consume-contract`, `impl/authority-approval-protocol-v21-rebased`, `fix/typescript-sidecar-ci-scope`, `feat/macos-bulk-firmlink-preflight-rebase`, `ci/native-filesystem-platform-matrix`, `test/linux-tmpfs-workspace-root`, and `test/windows-sdk-abi-probe`.
- Some are docs-only retained tips after merged PRs; some have unvalidated source changes or diverged ancestry. A scoped tip review is not independent security approval and does not certify inherited branch history.
- Branch census rechecked after these updates: 200 unique refs, page 3 empty, 199 non-main branches.
- **All branches reviewed: NO.** The complete 199-branch source review and exhaustive branch-to-PR reconciliation are still incomplete. The PR search inventory remains capped at 100 results.

### Next coding-review queue
1. Reconcile PR #183 schema/Rust parity head and obtain exact-head Rust Core Tests + Contract Validation; current checks still only show GitGuardian. Workflow-dispatch capability is unavailable here; no run/pass is claimed.
2. Obtain exact-head CI and reconcile ancestry for PR #182 and PR #177.
3. Add deterministic native acquisition-latency regression for PR #193.
4. Resolve PR #198 epoch/session binding and monotonic-vs-wall-clock semantics before runtime implementation.
5. Complete independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197 and #178/#192.
6. Add macOS bulk attribute-layout regression; resolve Windows OBJ_DONT_REPARSE user-mode contract ambiguity.
7. Continue the remaining 199 non-main branch audit by exact SHA; branch inventory completion is not code-review completion.

**Execution status:** four additional unmatched branch deltas reviewed; PR #112 Windows push path filter corrected; respective macOS, Windows, protocol and architecture documents updated; main roadmap updated. No merge/close/delete action performed; privileged capabilities remain disabled.

## PR #193 current-head review and branch census refresh — 2026-12-07

### PR #193 — pre-acquisition snapshot freshness

- Latest live PR head after review-document updates: `8f7dd35ac0f38e0e18eaf3b3c8b0b3e18689c7a8` (draft/open; GitHub currently reports mergeable=true).
- The production-source review remains based on code head `013a10912977e646099fca3133e8a3328958c0e4`; later commits through `8f7dd35` changed only `docs/security/APPROVAL_TRUST_BOUNDARY.md`. The Linux, macOS and Windows adapter source is unchanged. The complete PR diff against declared base `7477b4146be22b75d39c5096d22256018710b4a0` is still the three native adapter files plus that trust-boundary document. No test file is changed.
- Source-head validation on `955af991fdd604d5d411721a508317848cf21c97`: Contract Validation [#47762505481](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47762505481) passed and Rust Core Tests [#47762505530](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47762505530) passed all 9/9 configured jobs.
- Documentation successor `aac4834bbd22d12961dde99b7179e2aeac5d624f`: Contract Validation run [#47764524065](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47764524065) passed; Rust Core Tests run [#47764523977](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47764523977) had 4 of 9 jobs completed successfully and 5 still in progress at last inspection. These are runs for `aac4834`, not the latest head.
- Latest documentation-only head `8f7dd35ac0f38e0e18eaf3b3c8b0b3e18689c7a8` has exact-SHA pull_request runs now queued/in progress: Contract Validation [#47764612628](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47764612628) and Rust Core Tests [#47764612570](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47764612570). No conclusion is available yet; do not claim CI green on this current head. The latest document-only change does not alter adapter code.
- Declared-base compare is 8 commits ahead / 0 behind with merge base equal to the declared base. This confirms linear ancestry against the declared parent only; it is not integration into main or parent-stack acceptance.
- No formal review submissions or inline review threads were returned. Independent security review remains outstanding.
- Scoped source review found no blocking production defect: all three native adapters capture the shared process-monotonic timestamp at the start of `capture()` and pass it to `CapturedWorkspaceSnapshot::new_at`.
- **Unresolved required regression:** no deterministic adapter-level test delays native acquisition and proves that the pre-acquisition timestamp is retained and consumes the 30-second freshness budget. Existing synthetic timestamp tests do not prove adapter handoff behavior. Add a controlled clock/acquisition seam or equivalent deterministic regression before marking this task complete.
- Updated `docs/security/APPROVAL_TRUST_BOUNDARY.md` with the current source-review findings, exact source-head CI, documentation-successor CI state, and explicit regression gap. Its review note is historical to the documented commit sequence; this roadmap is the current-head status record.
- **Disposition:** source review complete; exact source-head CI green; latest documentation-only head has Contract Validation and Rust Core Tests in progress; regression and independent/parent-stack gates remain open. Keep PR #193 draft/open; no merge or close action.

### Branch review census refresh

- GitHub branch search returned 100 refs on page 1, 100 on page 2, and 0 on page 3: **200 unique branches**, including `main`; therefore **199 non-main branches**.
- **All branches reviewed: NO.** The census confirms branch inventory only. Exact-head code review of all 199 non-main branches, complete branch-to-PR reconciliation and independent security review are not complete.
- The PR #193 source review is a scoped review of its current unique code delta and ancestry, not a certification of every historical commit on every branch.
- No PR merged/closed, no branch deleted, and no privileged capability enabled.

### Next coding-review queue (refreshed)

1. **PR #183:** reconcile exact-head Rust Core Tests and Contract Validation; no exact-head workflow run is visible and no dispatch action is available here.
2. **PR #182 and #177:** obtain exact-head CI and reconcile ancestry.
3. **PR #193:** add the deterministic native acquisition-latency regression; source-head code is reviewed and CI green on `955af991`, but latest docs-only head `8f7dd35` has Contract Validation and Rust Core Tests in progress, and no adapter timing regression exists.
4. **PR #198:** resolve process-epoch/session binding and monotonic-versus-wall-clock semantics before runtime implementation.
5. Complete independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197 and #178/#192.
6. Add the macOS bulk attribute-layout regression and resolve the Windows `OBJ_DONT_REPARSE` user-mode contract ambiguity.
7. Continue reviewing the remaining 199 non-main branches by exact current SHA; inventory completion must not be reported as review completion.

**Execution result:** PR #193 source/diff, latest head, ancestry, formal review state and all available exact-SHA CI evidence were rechecked; `docs/security/APPROVAL_TRUST_BOUNDARY.md` and this roadmap were updated. The deterministic regression remains unimplemented. No merge/close/delete action performed; privileged capabilities remain disabled.

## PR #183 exact-current-head review and branch audit refresh — 2026-12-07

### PR #183 — security-decision schema/Rust parity

- Rechecked live PR #183: head `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681`, declared base `012c6aafaf5aeb34d265565e6f3ec20352d2f7b3`, draft/open, GitHub reports `mergeable=false`.
- Reviewed the full four-file PR diff: `contracts/security-decision.schema.json`, Python schema tests, `core/loco-core/src/security_decision_contract.rs`, and `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- Scoped review found no blocking schema/Rust parity defect in the current diff. Schema requires message and expiry, closes unknown properties, constrains IDs/reason code/digest, and enforces approval-challenge conditionality. Rust custom inbound deserialization and outbound serialization share a validator enforcing the same constraints; tests cover inbound/outbound cases and Unicode scalar message limits.
- Empty message remains valid by design; the contract is presence + string type + maximum 2,000 Unicode scalar values, not non-empty prose.
- Timestamp fields remain strings in Rust. Schema `format: date-time` validation is consumer-side and requires a format checker; it is not trusted-time, ordering or freshness validation.
- Exact-head workflow lookup for `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681` returned no pull_request or push runs for Rust Core Tests or Contract Validation. Compilation/tests remain unverified. Older green CI on earlier source heads is not transferable.
- Declared-base comparison is 27 ahead / 0 behind with merge base equal to base. This does not reconcile the feature parent stack; PR metadata remains non-mergeable.
- One author-associated COMMENT review exists; no independent review submission or inline review thread was returned.
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` on the PR branch with this scoped current-head review. Documentation commit: `e4e9e719802cbc0d988b6c4f54333e419ad337be`.
- **Disposition:** scoped code/schema/test review complete; exact-head CI, parent-stack reconciliation and independent security review remain open. Keep PR #183 draft/open. No authentication or privileged capability is added.

### Branch inventory

- Rechecked branch search pagination: 100 refs on page 1, 100 on page 2, 0 on page 3 = 200 unique refs including main, 199 non-main refs.
- **All branches reviewed: NO.** This is a complete inventory count, not completion of source review for 199 non-main branches. Exact-head review and branch-to-PR reconciliation remain incomplete.
- Continue branch-by-branch source review and record each reviewed head SHA; do not infer review completion from branch census or PR search results.

### Next coding-review queue

1. **PR #183:** obtain exact-head Rust Core Tests and Contract Validation; current head has no runs returned. Investigate workflow triggering/access limits and do not mark green without exact-SHA success.
2. **PR #182 and #177:** exact-head CI and parent ancestry reconciliation.
3. **PR #193:** deterministic adapter-level delayed-acquisition regression proving the pre-acquisition monotonic timestamp consumes freshness budget; latest exact-head CI status remains separate.
4. **PR #198:** resolve process-epoch/session binding and monotonic-versus-wall-clock semantics before runtime implementation.
5. Independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197 and #178/#192.
6. Continue review of all remaining non-main branch heads, prioritizing branches with unique source/workflow deltas and stale/diverged ancestry.

**Execution result:** PR #183's current unique diff was reviewed; its security design document and this tracker were updated. No exact-head CI pass is claimed. No PR merged/closed, no branch deleted, and no privileged capability enabled.

### PR #183 documentation-successor head recheck

The review-note commit `e4e9e719802cbc0d988b6c4f54333e419ad337be` became the new PR #183 head. It changes only `docs/security/CONTROLLED_WRITE_DESIGN.md`; no production source, schema or test file changed after the scoped source review at `132c6eb03d8f1ba14a4170b5c4f451eb16d4c681`. Exact-SHA pull_request workflow lookup for the new head returned no runs. Current PR head is therefore `e4e9e719802cbc0d988b6c4f54333e419ad337be`, draft/open and non-mergeable; exact-head CI remains unverified. Do not transfer older CI results or claim green.


## PR #182 / #177 exact-current-head review refresh — 2026-12-07

### PR #182 — canonical action digest v1 shared vectors

- Rechecked current PR head after review-note update: `475efa74d9fff10dbb04e836eca667e3e26010ce`; underlying source/test review was performed on `3801d1da27f6b9bb40d98d9effede9127060822c`. The follow-up commit changes only `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- Reviewed all 12 changed files at the source head: shared fixture, TypeScript/Python/Rust digest consumers, u64 and Unicode input-domain validation, test runners, Jest roots and workflow path filters. No new blocking defect was confirmed.
- Exact source head `3801d1da...` has no pull_request or push workflow runs returned. Earlier green runs predate the later test-wiring/u64/Unicode changes and do not validate current source. The docs successor `475efa74...` is not claimed green either.
- Against live parent `build/authority-native-artifact-matrix`: 39 ahead / 10 behind, diverged at `012c6aaf...`; GitHub reports non-mergeable. One author-associated COMMENT review; no inline threads or independent approval. PR remains draft/open.
- Updated PR branch security design document; documentation commit `475efa74d9fff10dbb04e836eca667e3e26010ce`.

### PR #177 — TypeScript sidecar proposal binding and duplicate-key parser

- Rechecked current PR head after review-note update: `0dbdf565491cb003da9f183ed5c7a4da8c257594`; underlying source/test review was performed on `ec2eacd12c41e0678616e329c5ca3125dff43088`. The follow-up commit changes only `docs/security/CONTROLLED_WRITE_DESIGN.md`.
- Reviewed all three changed files at the source head. Confirmed synchronous JSON-only proposal snapshot before first await, request/response proposal-ID binding, fatal UTF-8 decoding, decoded duplicate-key rejection before JSON.parse, 128-level nesting limit, 4,096 members/object, 16,384 total object members, 16,384 total array elements and 12 MiB frame cap. Tests cover exact budgets and limit-plus-one, duplicate/escaped keys, cold-start mutation, wrong proposal ID and malformed values. No new blocking defect was confirmed in this scoped diff.
- Exact source head `ec2eacd...` has no pull_request or push workflow runs returned. Older TypeScript CI #47479024222 predates resource-budget changes and does not validate this source head. The docs successor `0dbdf565...` is not claimed green.
- Against live parent `build/authority-native-artifact-matrix`: 21 ahead / 32 behind, diverged at `c2c4051a...`; GitHub reports non-mergeable. Formal reviews are author-associated COMMENT only; no independent approval or inline threads. PR remains open/non-draft.
- Updated PR branch security design document; documentation commit `0dbdf565491cb003da9f183ed5c7a4da8c257594`.

### Branch audit status

- Repeated full branch search pagination: 100 + 100 + 0 = 200 refs including `main`, hence 199 non-main refs.
- **All branches reviewed: NO.** This execution added scoped exact-head review of PR #182 and PR #177; it does not mean all 199 non-main branches or their full histories have been reviewed. Branch-to-PR association and independent security review remain incomplete.
- No merge, close, delete or privileged-capability action was performed.

### Next coding-review queue

1. **PR #183:** exact-head Rust Core Tests and Contract Validation remain unavailable; investigate a supported trigger or maintain as blocked, with no green claim.
2. **PR #182 and #177:** scoped source review completed; obtain exact-head CI, reconcile live-parent divergence and independent review before integration.
3. **PR #193:** implement deterministic delayed-native-acquisition regression proving the original pre-acquisition monotonic timestamp consumes the freshness budget.
4. **PR #198:** settle process-epoch/session binding and monotonic-versus-wall-clock semantics before runtime implementation.
5. Independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197 and #178/#192; continue exact-head branch review.
6. Add macOS bulk attribute-layout regression and resolve Windows `OBJ_DONT_REPARSE` user-mode contract ambiguity.

**Execution result:** reviewed PR #182 and #177 current unique diffs, updated each branch's `docs/security/CONTROLLED_WRITE_DESIGN.md`, and updated this roadmap. Exact-head CI remains unverified for both. No PR merged/closed, no branch deleted, and no privileged capability enabled.


## PR #193 validation refresh and PR #198 design review — 2026-12-07

### PR #193 — native snapshot freshness

- Rechecked live PR #193 current head: 8f7dd35ac0f38e0e18eaf3b3c8b0b3e18689c7a8, draft/open, GitHub reports mergeable=true against its declared base.
- Exact-current-head Rust Core Tests run #47764612570 and Contract Validation run #47764612628 are now both completed successfully. This supersedes the previous tracker note that described those runs as in progress. Push-event lookup returned no runs; pull_request exact-SHA runs are the relevant successful evidence.
- Re-read the full PR patch: only Linux, macOS and Windows native adapters plus APPROVAL_TRUST_BOUNDARY.md changed. Each adapter samples process_monotonic_now() at capture entry and passes the timestamp to new_at. No test file is changed.
- The deterministic delayed-acquisition regression remains **not implemented**. Existing synthetic timestamp tests do not exercise an adapter's pre-acquisition timestamp across a controlled slow acquisition. Do not mark this acceptance criterion complete based on current green CI.
- PR #193 remains draft/open pending the regression, independent security review and separate workspace-registration/session identity binding. No atomic snapshot or privileged operation is implied.

### PR #198 — runtime decision freshness design

- Reviewed current PR head 8d91d9b3ff9894af7a1fd70ccf9421028617b261 and refreshed docs/security/RUNTIME_SECURITY_DECISION_FRESHNESS_V1.md. Review-note commit: a162a7ce4f28389ea205585585e1c15fa2b2861e.
- Reconfirmed blocking design gaps: process-epoch identifier has no exact negotiated wire location/parent pinning rule; UTC fields are simultaneously described as informational and used for ordering/skew/expiry checks; decision one-shot/replay ownership is deferred; challenge/decision deadlines need one monotonic calculation.
- Current PR #198 is documentation-only. Compare to live parent integration/security-decision-contract-resolved: 2 ahead / 1 behind, diverged at 5120d7de0354537ae329b0b4645160fdb18e9d9d. Formal review list and inline threads are empty. Keep draft/open; runtime implementation remains blocked until the policy owner and independent reviewer resolve the trust model and TTL.

### Branch inventory and review status

- Repeated branch search pagination returned 100 + 100 + 0 = 200 refs including main, or 199 non-main refs.
- **All branches reviewed: NO.** This execution reviewed PR #198's design diff and refreshed the PR #193 validation evidence; it does not certify all 199 non-main branch heads or full histories. Branch-to-PR reconciliation and independent review remain incomplete.
- No PR merged/closed, no branch deleted, and no privileged capability enabled.

### Next coding-review queue

1. **PR #193:** add the deterministic delayed-acquisition regression through a test seam that proves the adapters pass their pre-acquisition monotonic timestamp into the completed snapshot; cover the common contract for Linux/macOS/Windows and validate exact-head CI.
2. **PR #198:** obtain explicit policy-owner decisions for process-epoch versus persistent trusted time, TTL by decision kind, one-shot/cache semantics and UTC display/validation; resolve epoch wire binding and monotonic enforcement before runtime coding.
3. **PR #183:** exact-head Rust Core Tests and Contract Validation remain unavailable; investigate supported workflow triggering without claiming green.
4. **PR #182 and #177:** scoped source review completed; exact-head CI and parent ancestry/resolved-tree reconciliation remain open.
5. Independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197 and #178/#192; add macOS bulk attribute-layout regression; resolve Windows OBJ_DONT_REPARSE user-mode contract ambiguity.
6. Continue exact-current-head review of remaining non-main branches; keep the explicit all-branches-reviewed status NO until every branch is reviewed.

**Execution result:** PR #193 exact-head CI status was refreshed to success on both required workflows; the missing latency regression remains open. PR #198's current design diff was reviewed and its security design document updated. This roadmap was updated. No merge/close/delete action performed; privileged capabilities remain disabled.


### Documentation-successor head reconciliation — PR #193 and PR #198 — 2026-12-07

The review/status commits advanced the PR heads after the code/design review:
- PR #193 current head is now `8ed7cd0c46cbbe2a37fdda6136aaf20dfec61121`, a documentation-only successor to code head `8f7dd35ac0f38e0e18eaf3b3c8b0b3e18689c7a8`. Rust Core Tests #47764612570 and Contract Validation #47764612628 both passed on that code head. Exact-current docs-successor pull_request lookup returned no runs; do not claim those runs executed on `8ed7cd0`. The trust-boundary doc explicitly records that source-head success and the still-missing delayed-acquisition test.
- PR #198 current head is now `a162a7ce4f28389ea205585585e1c15fa2b2861e`, a documentation-only successor to reviewed design head `8d91d9b3ff9894af7a1fd70ccf9421028617b261`. The updated design note records the epoch wire-binding, UTC/monotonic, replay/one-shot and shared-deadline gaps. Functional CI is not expected for this docs-only change; no independent review exists.
- Both PRs remain draft/open. GitHub reports mergeable=true against their declared bases; this does not resolve broader parent-stack/security review gates.
- **All branches reviewed: NO** remains unchanged (199 non-main refs inventoried; not all reviewed).


### PR #193 next-task execution checkpoint — 2026-12-07

- Re-read the live tracker, PR #193 patch and full Linux/macOS/Windows adapter methods, `snapshot_payload.rs`, `approval_clock.rs` and the approval-store freshness check.
- Confirmed the code behavior under review: each platform adapter samples `process_monotonic_now()` at capture entry and supplies it to `CapturedWorkspaceSnapshot::new_at`; the freshness gate uses checked subtraction and rejects age strictly greater than 30 seconds.
- The next coding task was **not completed** in this execution. The required deterministic delayed-acquisition regression is still missing. A sufficient test must use a shared capture wrapper consumed by all three platform adapters, an injected deterministic clock, a controlled acquisition closure that advances simulated time, and assertions that the completed snapshot retains the pre-acquisition timestamp and fails the existing freshness gate after more than 30 seconds. Testing `new_at` alone or sleeping is insufficient.
- No source/test patch was published: this session did not provide a local Rust build/test environment to validate a coordinated three-platform adapter refactor. Do not report this as a completed implementation or green CI. PR #193 remains draft/open. The follow-up security note was added to `docs/security/APPROVAL_TRUST_BOUNDARY.md`, commit `a243a26c0bed169068dc53d9061959fa7bbc6c93`; PR head advanced to this documentation-only commit. Exact-head CI has not been established for this new docs head.
- Fresh branch pagination: 100 + 100 + 0 = 200 refs including `main`, or 199 non-main refs. **All branches reviewed: NO.** The branch census is not a review of each branch's code or full history; remaining branch-to-PR reconciliation and exact-head reviews continue.
- No PR was merged/closed, no branch deleted, and no privileged capability enabled.

**Next required action:** implement the shared injected-clock/acquisition seam and deterministic freshness regression across Linux/macOS/Windows; then run Rust Core Tests and Contract Validation on the exact resulting PR head. Keep registration/session identity binding and independent security review as separate gates.


## PR #194 current-head lifecycle review and PR #193 CI refresh — 2026-12-07

### PR #193 — deterministic native acquisition-latency regression

- Live PR #193 remains draft/open at documentation-only head `a243a26c0bed169068dc53d9061959fa7bbc6c93`. The production source predecessor remains the reviewed pre-acquisition timestamp implementation; no test file was added.
- Exact-current-head pull_request CI is now confirmed: Rust Core Tests [#47767052010](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052010) and Contract Validation [#47767052023](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052023) both completed successfully on `a243a26`. Push-event lookup returned no runs.
- **The requested deterministic regression is still not implemented.** A valid test must exercise one shared capture wrapper actually used by Linux/macOS/Windows adapters, inject a deterministic clock, advance it inside a controlled acquisition closure, and prove the returned snapshot retains the pre-acquisition timestamp and fails the existing freshness gate after simulated acquisition exceeds 30 seconds. A `new_at`-only test or wall-clock sleep is insufficient.
- No source/test change was published in this execution. The coordinated adapter refactor cannot responsibly be published without compiling and running its Rust tests; this session has GitHub source/CI access but no local Rust build/test runner. Exact-head CI green does not close the regression gap.

### PR #194 — Rust registration-generation lifecycle

- Rechecked current PR #194 head `3bfe868bdf31ba7f33df9342a24f6373dda007ba`, draft/open, GitHub mergeable=true. Reviewed its complete five-file diff across ApprovalStore, authority v2.1 handler, WorkspaceRegistry, stdio integration tests and the approval protocol design document.
- No blocking defect was confirmed in this scoped review. Rust mints a separate generation ID, keeps it internal, and binds registration-scoped issue/consume/revoke operations to it. Same-root re-registration coverage now keeps both generations live while proving old-challenge rejection on the new registration and successful consumption on the original registration. Revoke deletes challenges before adapter removal and retains the adapter on storage failure; EOF/shutdown cleanup is transactional.
- Caveat recorded: `invalidate_all_registrations` commits persisted row deletion before pruning the process-global deadline map. A poisoned deadline mutex can make cleanup return an error after challenge rows have already been removed. This fails closed for challenge use; EOF/shutdown then exits the process. No concurrent handler guarantee is claimed.
- Exact source-head Rust Core Tests [#47762438018](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47762438018) passed all nine configured Linux/macOS/Windows jobs; Contract Validation [#47762438013](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47762438013) passed. Push-event lookup returned no runs. Declared parent comparison is 18 ahead / 0 behind with matching merge base; this does not prove integration into main.
- No formal review submission or inline review thread exists. The security design document was updated with this scoped review at commit `a332acb49948e3cc6427df58c5007babfc80ef9e`. That documentation-only successor is the new PR #194 head; source-head CI above is not represented as CI on the documentation successor.
- Keep PR #194 draft/open pending independent security review and parent-stack reconciliation. Durable-store lifecycle, authenticated human approval, concurrent request semantics, authorization and privileged execution remain separate gates.

### Branch inventory and review status

- Branch search pagination returned 100 + 100 + 0 = **200 unique refs including main**, or **199 non-main refs**.
- **All branches reviewed: NO.** PR #194 received a scoped current-diff review; this is not a review of all 199 non-main branch heads or complete histories. Branch-to-PR reconciliation and independent review remain incomplete.
- No PR merged/closed, no branch deleted, and no privileged capability enabled.

### Next coding-review queue

1. **PR #193:** implement the shared deterministic clock/acquisition seam and adapter-level freshness regression across Linux/macOS/Windows; then run Rust Core Tests and Contract Validation on the exact resulting head.
2. **PR #198:** resolve epoch/session wire binding, UTC versus monotonic semantics, one-shot/replay ownership and shared deadline calculation before runtime implementation.
3. **PR #183:** exact-head CI and parent-stack reconciliation remain open.
4. **PR #182 and #177:** scoped source reviews completed; exact-head CI and ancestry reconciliation remain open.
5. Continue independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197 and #178/#192; continue exact-head review of remaining non-main branches.
6. Add macOS bulk attribute-layout regression and resolve Windows `OBJ_DONT_REPARSE` user-mode contract ambiguity.

**Execution result:** refreshed exact-current-head PR #193 CI, reviewed PR #194's full current diff and source-head CI, updated `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md` and this roadmap. The PR #193 deterministic latency regression remains unimplemented; no false completion claim is made. No merge/close/delete action performed; privileged capabilities remain disabled.


## PR #196 current-head parser review and branch-audit continuation — 2026-12-07

### PR #196 — bounded raw JSON parser integrated into protocol v2.1

- Rechecked live PR #196: current source head `b605d06b051d2472fe4996fce4b66e4c69fb3963`, draft/open, based on PR #195 head `7293cbf8f31137babd39ba4d9be76e8d406d1e28`. Compare is 12 ahead / 0 behind with matching merge base.
- Reviewed the complete three-file diff: shared Rust authority dispatcher, v2.1 stdio subprocess tests, and `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md`.
- No blocking defect was confirmed in the scoped diff. The initial hello is scanned before version dispatch, Value construction, request-ID extraction and DTO deserialization; subsequent v2.0/v2.1 frames use the same parser. Duplicate decoded keys, including escaped-equivalent spellings, are rejected; same keys in separate objects remain valid.
- Resource ceilings are checked: 128 nesting levels, 4,096 members/object, 16,384 object members/frame, 16,384 array elements/frame, and the 12 MiB frame bound. Full input consumption is required. Unit and subprocess tests exercise nested duplicates, escaped keys, sibling/array positive controls, exact/over budgets and fail-stop behavior.
- Array-element accounting increments after parsing each element, so the first over-budget element is traversed before rejection. Traversal remains bounded by frame, nesting and object/member limits, and the scanner does not construct a Value; this was recorded as a non-blocking implementation nuance.
- Exact-head Rust Core Tests [#47761873064](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47761873064) passed all nine Ubuntu/Windows/macOS jobs; Contract Validation [#47761873048](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47761873048) passed. No TypeScript CI result is claimed.
- No formal review submission, inline review thread or independent security approval exists. PR #196 remains draft/open pending independent security review and parent-stack reconciliation. PR #178/#192 ancestry gates remain separate; no parent PR was merged, closed or retargeted.
- Updated the respective security design document with this scoped review, commit `2ace5f3b63981e9f138d1547feb880ca88aecdda`. This docs-only successor is now PR #196's head; CI above is for source head `b605d06`, not the new docs successor.

### Branch inventory and review status

- Rechecked branch pagination: 100 + 100 + 0 = **200 unique refs including main**, or **199 non-main refs**.
- **All branches reviewed: NO.** This execution completed a scoped review of PR #196's current source diff, not all 199 non-main heads or full branch histories. Branch-to-PR reconciliation and independent review remain incomplete. The explicit coding-review queue below retains remaining branch work.
- No PR merged/closed, no branch deleted, and no privileged capability enabled.

### Next coding-review queue

1. **PR #193:** implement the shared injected-clock/acquisition seam and deterministic adapter-level freshness regression across Linux/macOS/Windows; then run exact-head Rust Core Tests and Contract Validation.
2. **PR #198:** resolve epoch/session wire binding, UTC versus monotonic semantics, one-shot/replay ownership and shared deadline calculation before runtime implementation.
3. **PR #195:** review current fail-stop lifecycle implementation and its exact-head CI independently; PR #196's successful child-stack CI does not replace parent PR #195's own review/validation record.
4. **PR #178/#192:** reconcile the bounded raw-parser parent stack with the integrated PR #196 implementation, review exact current heads and resolve live-parent divergence without merging/closing by assumption.
5. **PR #183, #182 and #177:** exact-head CI and ancestry reconciliation remain open as recorded above.
6. Continue independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197 and #178/#192; continue exact-head review of remaining non-main branches.
7. Add the macOS bulk attribute-layout regression and resolve Windows `OBJ_DONT_REPARSE` user-mode contract ambiguity.

**Execution result:** reviewed PR #196's current source diff and exact-head CI, updated `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md` and this tracker. The PR #193 deterministic latency regression remains the top implementation task and is not marked complete. All-branches-reviewed remains NO. No merge/close/delete action performed; privileged capabilities remain disabled.


## PR #195 current-head fail-stop lifecycle review and branch-audit continuation — 2026-12-07

### PR #195 — protocol v2.1 fail-stop lifecycle

- Rechecked live PR #195: draft/open, base `impl/authority-approval-protocol-v21`, source head reviewed `7293cbf8f31137babd39ba4d9be76e8d406d1e28`. Its complete two-file diff adds four Rust subprocess tests and the protocol security-design section; it does not change production handler or TypeScript client code.
- Reviewed the tests for unknown message type, malformed JSON, duplicate request ID (reusing the hello ID), and terminal shutdown with a queued later evaluate frame. Assertions require process failure/no correlated response for malformed/session-integrity input and exactly the hello + shutdown acknowledgements for terminal shutdown. Existing adjacent tests cover malformed known DTOs. No blocking defect was confirmed in these scoped additions.
- Cross-checked the v2.1 dispatcher on the PR branch: frame/JSON/DTO/unknown-type/session errors propagate as fatal handler errors; valid operational denials remain typed recoverable envelopes. The PR's own explicit duplicate-key/member-budget integration blocker is correct: its base does not provide the strict raw-frame scanner. PR #196 supplies the child-stack parser integration; its success must not be substituted for standalone PR #195 validation.
- Coverage limitation: this diff does not independently add tests for every documented fatal class, including invalid UTF-8, all framing boundary cases, duplicate hello and every handshake sequencing transition. Keep the broader contract dependent on the existing adjacent tests and combined parser stack; do not describe these four new tests as exhaustive proof.
- Exact-head Rust Core Tests [#47625903271](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47625903271) completed with mixed results: Ubuntu 22.04 and Ubuntu 26.04 succeeded; Windows 2022/2025 and macOS 15/26 jobs were cancelled. Contract Validation [#47625903393](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47625903393) succeeded, including schema validation, TypeScript digest vectors and Rust core tests. Push-event lookup returned no runs. Therefore required native matrix CI is **not green** on this exact PR head.
- Declared-base compare is 4 ahead / 0 behind with matching merge base; GitHub reports mergeable=true. This proves only ancestry to the declared base, not integration into main. Formal reviews and inline review threads are empty; independent security approval is outstanding.
- Updated `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md` on the PR branch with this scoped review, commit `d9ef8ce56c2127039af74a39af8621e83713c810`. This is a docs-only successor; the CI evidence above is for source head `7293cbf`, not the new docs head. Keep PR #195 draft/open.

### Branch inventory and review status

- Fresh branch pagination returned 100 + 100 + 0 = **200 refs including main**, or **199 non-main refs**.
- **All branches reviewed: NO.** This execution completed a scoped review of PR #195's current source diff, not all 199 non-main heads or full histories. Branch-to-PR reconciliation, exact-head review of remaining branches and independent security review remain incomplete.
- No PR merged/closed, no branch deleted, and no privileged capability enabled.

### Next coding-review queue

1. **PR #193:** still the top implementation task — implement the shared injected-clock/acquisition seam actually used by Linux/macOS/Windows adapters; deterministically advance time inside controlled acquisition and prove the snapshot retains the pre-acquisition timestamp and fails the existing freshness gate after >30 seconds. Then run exact-head Rust Core Tests and Contract Validation. No source patch was published because this session has no local Rust build/test runner to validate a coordinated adapter refactor.
2. **PR #198:** resolve epoch/session wire binding, UTC versus monotonic semantics, one-shot/replay ownership and shared deadline calculation before runtime implementation.
3. **PR #178/#192:** reconcile the bounded raw-parser parent stack with PR #196 and review exact current heads/ancestry without merging or closing by assumption.
4. **PR #183, #182 and #177:** exact-head CI and parent-stack ancestry/resolved-tree reconciliation remain open.
5. Continue independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197; add macOS bulk attribute-layout regression; resolve Windows `OBJ_DONT_REPARSE` user-mode contract ambiguity.
6. Continue exact-current-head review of remaining non-main branches; keep all-branches-reviewed NO until every branch is reviewed.

**Execution result:** completed the next queued scoped review (PR #195), recorded the precise mixed/cancelled exact-head CI state and coverage limitations in its security design document, and updated this tracker. PR #193 remains the next implementation task and is not marked complete. No merge/close/delete action performed; privileged capabilities remain disabled.


### PR #195 documentation-successor CI refresh — 2026-12-07

- Confirmed the review-note commit `d9ef8ce56c2127039af74a39af8621e83713c810` is now the live PR #195 head; PR remains draft/open and unmerged.
- Exact-current-head pull_request runs are now in progress: Rust Core Tests [#47769180135](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47769180135) and Contract Validation [#47769180145](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47769180145). These are not yet green; await completion before updating the validation status. Earlier completed runs #47625903271 (mixed/cancelled matrix) and #47625903393 (success) were on source head `7293cbf`, not this documentation successor.
- Branch census remains 200 refs including main (199 non-main); **All branches reviewed: NO**. No merge/close/delete or privileged-capability action.


## PR #178/#192 parser-stack review and PR #195 exact-head CI completion — 2026-12-07

### PR #178 — raw duplicate-key parser parent

- Reviewed the live source diff at pre-review head `f6a912b9cd3eaba80a2b7bc8dd374e4f824f42ee`; the review-note commit advanced the PR to documentation-successor head `2359efccbf66bbdd38d0d9406305b9e657fd8443`.
- No blocking duplicate-key correctness defect was confirmed in the scoped parser: raw-frame `DeserializeSeed`/`Visitor` scan before `Value`/DTO construction; decoded-key comparison catches escaped-equivalent keys; recursive arrays/objects; 128-depth cap; trailing-input rejection; parser applied to initial hello and subsequent frames. Tests cover duplicate hello, escaped hello, follow-up envelope, nested proposal/action and depth.
- Resource limitation: PR #178 itself does not contain the 4,096 per-object, 16,384 total-object-member and 16,384 total-array-element budgets. Those descendant controls are in PR #192 and must be preserved during stack reconciliation.
- Exact-head workflow lookup for pre-review source head `f6a912b9cd3eaba80a2b7bc8dd374e4f824f42ee` returned no runs. Earlier CI on older parser source heads is not current-head validation. No exact-head green claim.
- Against live `build/authority-native-artifact-matrix`, PR #178 is 7 ahead / 17 behind, diverged at `470594de78c4271734e57d9e2ff886ea05ae4bdf`; GitHub reports mergeable=false. No independent approval or inline threads; existing review records are author-associated comments.
- Updated `docs/security/CONTROLLED_WRITE_DESIGN.md` on PR #178 branch, commit `2359efccbf66bbdd38d0d9406305b9e657fd8443`. Docs-only successor; no source CI claimed for that head. Keep draft/open pending ancestry, exact-head CI and independent security review.

### PR #192 — bounded parser descendant

- Reviewed live source head `bfe531021fa9f5b8ed942acff8263a9fdbdaf663`. Compare against implementation commit `ca35beaf5ca31972c13d1b06c74f2d1c34c9db19` confirms the three later commits are documentation-only; source and tests are unchanged. Review-note commit advanced current PR head to `e16e5e0bf9b04bb38bbf06042b860cec4974484d`.
- No blocking defect was confirmed. The raw scan preserves duplicate decoded-key detection, recursive nested traversal, depth 128, trailing-input rejection, and checks before Value construction. Limits are 4,096 members/object, 16,384 total object members/frame, and 16,384 total array elements/frame. Positive controls and exact/over-boundary tests are present.
- Non-blocking accounting nuance: array element count increments after parsing the element. The first element that exceeds the shared budget is traversed by the scanner before rejection, but the second Value-materialization pass is not reached; traversal remains bounded by frame/depth/member budgets. Consider pre-accounting if supported cleanly.
- Successful source implementation workflows: Rust Core Tests [#47632410388](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47632410388) passed 9/9 platform jobs; Contract Validation [#47632410312](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47632410312) passed; Authority Native Artifact Builds [#47632410336](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47632410336) passed 5/5 including four native targets and VSIX. Duplicate attempt runs #47632378687/#47632378732/#47632378738 were cancelled; later successful runs above are the completed successful evidence for the implementation. Docs-only successors do not change source/tests; no separate CI claim on them.
- Parent compare remains divergent: PR #192 is 7 ahead / 1 behind current PR #178 head `f6a912b9cd3eaba80a2b7bc8dd374e4f824f42ee`, merge base `c8635b95ce55343e0e03b06c174db0ea336de8a1`, GitHub mergeable=false. No formal review submission/inline thread or independent security approval.
- Updated the same security design document on PR #192 branch, commit `e16e5e0bf9b04bb38bbf06042b860cec4974484d`. Keep draft/open pending parent-stack reconciliation and independent review.

### PR #195 — exact documentation-successor CI completion

- Rechecked live PR #195 head `d9ef8ce56c2127039af74a39af8621e83713c810`. Exact-head Rust Core Tests [#47769180135](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47769180135) and Contract Validation [#47769180145](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47769180145) both completed successfully. This supersedes the prior in-progress tracker note. Push-event lookup returned no runs.
- These runs validate the documentation-successor head for the workflows that triggered; they do not add new source coverage beyond the previously reviewed test changes. PR #195 remains draft/open; independent security review and parent integration gates remain outstanding.

### Branch inventory and review status

- Fresh first-page branch search returned 100 results and cursor `MTAw`; the two following pages previously returned 100 and 0. Total remains **200 refs including main**, or **199 non-main branches**.
- **All branches reviewed: NO.** This execution completed scoped PR #178 and PR #192 source reviews and refreshed PR #195 exact-head CI; it does not constitute review of all 199 non-main heads/full histories. Branch-to-PR reconciliation and remaining branch review remain open.
- No PR merged/closed, no branch deleted, and no privileged capability enabled.

### Next coding-review queue

1. **PR #193:** implement shared injected-clock/acquisition seam actually used by Linux/macOS/Windows adapters and deterministic delayed-acquisition freshness test; then exact-head Rust Core Tests and Contract Validation. Still not implemented; no uncompiled source refactor published.
2. **PR #198:** policy-owner decisions for epoch/session wire binding, UTC vs monotonic time, TTL, replay/one-shot ownership and shared deadline before runtime implementation.
3. **PR #178/#192:** parent-stack reconciliation remains blocked by divergence. Establish intended current parent and preserve PR #192 resource budgets before any rebase/integration; do not merge/close by assumption.
4. **PR #183, #182 and #177:** exact-head CI and parent-stack ancestry/resolved-tree reconciliation.
5. Continue independent native security review and parent-stack reconciliation for #112/#113/#114/#117/#118, #194/#195/#196/#197; add macOS bulk attribute-layout regression; resolve Windows `OBJ_DONT_REPARSE` user-mode contract ambiguity.
6. Continue exact-current-head review of remaining non-main branches; maintain all-branches-reviewed NO until every branch is reviewed.

**Execution result:** reviewed PR #178 and #192 current parser/resource-budget changes, updated each branch's `docs/security/CONTROLLED_WRITE_DESIGN.md`, confirmed PR #195's exact-current-head Rust/Contract workflows completed successfully, and updated this tracker. Parent ancestry remains unresolved; no merge/close/delete action performed and privileged capabilities remain disabled.


## PR #193 exact-head regression gate and PR #198 design review continuation — 2026-12-07

### PR #193 — pre-acquisition freshness regression

- Rechecked live PR #193: draft/open, unmerged, declared base `fix/typescript-portable-path-c1-controls`, current head `a243a26c0bed169068dc53d9061959fa7bbc6c93`. The complete changed-file list remains exactly the Linux snapshot adapter, macOS snapshot adapter, Windows root-handle adapter and `docs/security/APPROVAL_TRUST_BOUNDARY.md`; **no test file is included**.
- Confirmed each native adapter still samples `process_monotonic_now()` at entry to `capture()` and passes that timestamp to `CapturedWorkspaceSnapshot::new_at`. The shared payload module validates the bytes/contract but exposes no injected clock/acquisition seam that the three adapters use.
- Exact-current-head Rust Core Tests [#47767052010](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052010) and Contract Validation [#47767052023](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052023) both completed successfully on `a243a26`. This is the latest exact-head evidence; it does not satisfy the missing deterministic regression.
- Required test remains open: route the three adapters through one shared capture wrapper; inject a deterministic monotonic clock; advance fake time inside a controlled acquisition closure (no sleep); assert the returned snapshot retains the pre-acquisition timestamp and the existing 30-second freshness gate rejects it after >30 seconds, while preserving the documented exact-boundary behavior. Testing `new_at` alone is insufficient.
- No source/test refactor was published because this session has no local Rust build/test runner to compile and validate the coordinated cross-platform adapter refactor. This is an explicit execution limitation, not completion. The respective trust-boundary document was refreshed on the PR branch, commit `26eaa27694f17d5707cc8b38d72c6ee244829604`, recording exact-head CI and the still-open test requirement.
- Keep PR #193 draft/open pending the deterministic adapter regression, workspace-registration/session binding, parent-stack acceptance and independent security review. No atomic snapshot or privileged write/command authority is implied.

### PR #198 — runtime freshness design continuation

- Rechecked live PR #198 at head `a162a7ce4f28389ea205585585e1c15fa2b2861e`; the PR remains draft/open and documentation-only. The one-file diff does not change runtime protocol or capability.
- Re-read the full design and confirmed the four blockers remain: (1) no concrete epoch/session wire location, entropy/encoding, rotation, parent pinning or late-response rejection rule; (2) UTC is called informational in one section but used for ordering/expiry/skew in others; (3) decision one-shot/replay ownership and invalidation are deferred; (4) decision and challenge expiry are not explicitly derived from one Rust-owned monotonic instant/deadline.
- No formal review submissions or inline threads exist; no independent approval. Functional runtime CI is not expected for this docs-only PR. Updated `docs/security/RUNTIME_SECURITY_DECISION_FRESHNESS_V1.md` on its branch, commit `2171bd05c9909a6921ee8f1c2b54560cf65ee457`, with the exact-head continuation and explicit implementation blockers. Keep runtime implementation blocked until policy-owner decisions and independent review are recorded.

### Branch inventory and coding-review status

- Rechecked branch pagination: 100 + 100 + 0 = **200 refs including main**, or **199 non-main branches**.
- **All branches reviewed: NO.** This turn refreshed a scoped review of PR #193's current source/test gap and PR #198's design-only diff; it did not review all 199 non-main branch heads or full histories. Existing coding-review queue remains active, and branch-to-PR reconciliation is incomplete.
- No PR merged or closed; no branch deleted; no privileged capability enabled.

### Next coding-review queue

1. **PR #193:** implement and compile/test the shared injected-clock/acquisition seam and deterministic adapter regression across Linux/macOS/Windows. Do not mark complete until exact-head Rust Core Tests and Contract Validation pass.
2. **PR #198:** obtain policy-owner decisions for epoch/session wire binding, time trust/UTC semantics, TTL by decision kind, one-shot/replay ownership and restart/revocation before runtime work.
3. **PR #195:** independent fail-stop lifecycle review remains outstanding despite its exact-head Rust/Contract CI success.
4. **PR #178/#192/#196:** reconcile duplicate-key parser parent/child stack and resource budgets; resolve ancestry divergence without merging/closing by assumption.
5. **PR #183/#182/#177:** exact-head CI, ancestry and resolved-tree reconciliation remain open.
6. Continue exact-current-head code review of the remaining non-main branches and native security gaps (#112/#113/#114/#117/#118, #194/#195/#196/#197), including macOS bulk attribute-layout regression and Windows `OBJ_DONT_REPARSE` contract ambiguity.

**Execution result:** PR #193 was revalidated at its latest exact head and its deterministic adapter regression remains the top incomplete implementation task; its trust-boundary document was updated. PR #198's latest design was re-reviewed and its security design document updated. This tracker was refreshed with both results and a current branch census. No unsafe/uncompiled source change was published. All-branches-reviewed remains NO; no merge/close/delete or privileged-capability action performed.


## PR #194 exact-current-head lifecycle review and branch-audit continuation — 2026-12-07

### PR #194 — Rust registration-generation lifecycle

- Rechecked live PR #194: draft/open, unmerged, current head `a332acb49948e3cc6427df58c5007babfc80ef9e`, declared base `impl/authority-approval-protocol-v21` at `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`. Complete five-file diff is the two Rust modules, authority v2.1 handler, stdio integration tests and approval protocol security design.
- Re-reviewed the source delta and current design. No blocking defect was confirmed in this scoped review: each registration receives a Rust-minted 256-bit generation ID distinct from its IPC handle; issue/consume/revoke resolve and bind the internal generation; same-root integration coverage keeps both registrations live and proves an old challenge is rejected against the new generation but remains usable against the original; explicit revoke invalidates challenges before adapter removal and retains the adapter on store failure; EOF and graceful shutdown invoke registration-bound cleanup.
- Reconfirmed the limitation: `invalidate_all_registrations` commits deletion of registration-bound rows before pruning the process-global monotonic-deadline map. If the mutex is poisoned, cleanup can return an error after persisted challenge rows have already been deleted. This is fail-closed for challenge use; no availability guarantee is made. The stdio handler remains sequential; concurrent revoke/consume atomicity is not claimed.
- Exact-current-head Rust Core Tests [#47768130909](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47768130909) and Contract Validation [#47768130934](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47768130934) both completed successfully on `a332acb`.
- Declared-base compare: 19 ahead / 0 behind, merge base equal to declared base. This does not establish integration into main. Formal review submissions and inline review threads are empty; no independent security approval exists.
- Updated `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md` on the PR branch, commit `311c94ed3bf5f3c92e1ca87e73d5e1d2c4786647`, with this exact-head CI and scoped-review refresh. Keep PR #194 draft/open pending independent review and parent-stack reconciliation. Durable-store lifecycle, human approval, authorization and privileged execution remain separate gates.

### Branch inventory and review status

- Rechecked branch pagination: 100 + 100 + 0 = **200 refs including main**, or **199 non-main branches**.
- **All branches reviewed: NO.** This turn completed a scoped re-review of PR #194's source diff and exact-head validation; it did not review every one of the 199 non-main heads or full histories. Branch-to-PR association and exact-current-head review of the remaining branches remain incomplete.
- No PR merged or closed; no branch deleted; no privileged capability enabled.

### Next coding-review queue

1. **PR #193:** deterministic shared injected-clock/acquisition regression across Linux/macOS/Windows remains the highest incomplete implementation gate. Its latest source still has no test file; do not publish an uncompiled cross-platform refactor.
2. **PR #198:** policy-owner decisions and independent review remain required for epoch/session wire binding, UTC/monotonic semantics, TTL, one-shot/replay ownership and shared challenge/decision deadline before runtime implementation.
3. **PR #195:** independent fail-stop lifecycle review remains outstanding; exact-head CI is green but does not equal independent approval.
4. **PR #178/#192/#196:** reconcile duplicate-key parser parent/child stack and resource budgets; resolve divergence without merging/closing by assumption.
5. **PR #183/#182/#177:** exact-head CI and parent-stack ancestry/resolved-tree reconciliation remain open.
6. Continue exact-current-head review of remaining non-main branches and native security gaps (#112/#113/#114/#117/#118, #194/#195/#196/#197), including macOS bulk attribute-layout regression and Windows `OBJ_DONT_REPARSE` contract ambiguity.

**Execution result:** refreshed PR #194's complete source review, checked its current exact-head Rust/Contract CI and ancestry, updated its respective security design document, and updated this tracker. All-branches-reviewed remains NO. No merge/close/delete or privileged-capability action performed.


## PR #195 fail-stop lifecycle review and exact-head reconciliation — 2026-12-07

### PR #195 — scoped source/test review

- Re-fetched live PR metadata: draft/open, unmerged, current head `d9ef8ce56c2127039af74a39af8621e83713c810`, declared base `impl/authority-approval-protocol-v21` at `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`. The complete changed-file list is exactly `core/loco-core/tests/sidecar_stdio.rs` and `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md`; no production handler/client code is changed.
- Re-reviewed the four added subprocess tests and cross-checked the v2.1 dispatcher at the declared base. Unknown message type and malformed JSON terminate without a correlated error; duplicate use of the hello request ID is rejected by session state; shutdown acknowledges once and returns without processing the queued later frame. No blocking defect was confirmed in these additions.
- Coverage is scoped, not exhaustive: invalid UTF-8, framing boundaries, duplicate hello and all session transitions are not independently exercised by these four additions.
- Confirmed directly that the v2.1 dispatcher parses the frame into `serde_json::Value` before dispatch. PR #195 does not itself reject duplicate JSON keys or enforce member budgets. The PR description correctly identifies strict raw-frame parser integration from the #178/#192/#196 stack as a prerequisite; combined-stack escaped-key, nesting and budget tests remain mandatory.
- Exact-current-head Rust Core Tests [#47769180135](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47769180135) and Contract Validation [#47769180145](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47769180145) both completed successfully on `d9ef8ce`. These supersede the older mixed/cancelled CI evidence recorded in the prior review section. Push-event lookup returned no runs.
- Declared-base compare is 5 ahead / 0 behind with merge base equal to the declared base. GitHub reports mergeable=true. This is not main integration. Formal review submissions and inline threads are empty; independent security approval remains outstanding.
- Updated `docs/security/AUTHORITY_APPROVAL_ISSUE_CONSUME_PROTOCOL_DESIGN.md` on the PR branch with the exact-head reconciliation and scoped review; resulting documentation commit: `ceb19cc0af7aa5ddd21e30007c3e8f0654fe43a5`. Keep PR #195 draft/open pending independent review, parser integration and parent-stack reconciliation.

### PR #193 — exact-current-head CI refresh

- Live PR head remains `26eaa27694f17d5707cc8b38d72c6ee244829604`; changed files remain the three platform adapters plus `docs/security/APPROVAL_TRUST_BOUNDARY.md`, with no test file.
- Exact-head Rust Core Tests [#47772387016](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47772387016) and Contract Validation [#47772387655](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47772387655) both completed successfully. This supersedes the earlier tracker statement that `a243a26` was the latest PR head.
- The deterministic injected-clock/delayed-acquisition regression remains absent. The coordinated source/test seam cannot be safely published without compilation and tests; this session has no local Rust build/test runner. Keep the implementation gate open.

### Branch inventory and review status

- Rechecked all branch-search pages: 100 + 100 + 0 = **200 refs including main**, hence **199 non-main branches**.
- **All branches reviewed: NO.** This turn completed a scoped PR #195 review and refreshed PR #193 exact-head CI; it did not inspect every non-main branch's exact head and full relevant diff/history. Continue the existing coding-review queue and reconcile branch-to-PR associations before claiming completion.
- No PR merged or closed; no branch deleted; no privileged capability enabled.

### Next coding-review queue

1. **PR #193:** implement the shared injected-clock/acquisition seam and deterministic delayed-acquisition freshness regression across Linux/macOS/Windows; require exact-head Rust Core Tests and Contract Validation before completion.
2. **PR #198:** obtain policy-owner decisions for epoch/session wire binding, UTC/monotonic semantics, TTL, one-shot/replay ownership and restart/revocation before runtime work.
3. **PR #195:** independent security review and strict raw-frame parser integration with combined-stack escaped-key/nesting/member-budget regressions.
4. **PR #178/#192/#196:** reconcile parser parent/child ancestry and resolved tree without merging/closing by assumption.
5. **PR #183/#182/#177:** exact-head CI and parent-stack ancestry/resolved-tree reconciliation.
6. Continue exact-current-head review of the remaining non-main branches and native security gaps (#112/#113/#114/#117/#118, #194/#196/#197), including macOS bulk attribute-layout regression and Windows `OBJ_DONT_REPARSE` contract ambiguity.

**Execution result:** PR #195 scoped fail-stop test/source review completed with no blocking defect confirmed in the four additions; exact-head Rust and Contract workflows passed; the security design document and this tracker were updated. PR #193 exact-head CI was refreshed and passed, but its deterministic adapter regression remains unimplemented. All-branches-reviewed remains NO. No merge/close/delete or privileged-capability action performed.


## Current execution checkpoint — PR #193 and repository review inventory — 2026-12-07

### PR #193 — pre-acquisition snapshot freshness

- Rechecked current PR #193 on 2026-12-07: open/draft, unmerged; documentation refresh head `f3295ae69947dcccb39aeb7414b37d75864162d5`, code predecessor `a243a26c0bed169068dc53d9061959fa7bbc6c93`, declared base `fix/typescript-portable-path-c1-controls` at `7477b4146be22b75d39c5096d22256018710b4a0`.
- Current PR change list contains only the Linux, macOS and Windows snapshot adapters and `docs/security/APPROVAL_TRUST_BOUNDARY.md`; no test file is included. Each adapter samples `process_monotonic_now()` at `capture()` entry and passes the timestamp to `CapturedWorkspaceSnapshot::new_at`. No blocking defect was confirmed in this narrow source delta.
- Rust Core Tests [#47767052010](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052010) and Contract Validation [#47767052023](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052023) passed on code head `a243a26`. These runs predate the documentation-only successor `f3295ae`; no exact-head CI is claimed for that doc-only commit.
- Deterministic delayed-acquisition regression remains **not implemented**. It must use a shared wrapper actually called by all three adapters, an injected monotonic clock, and a controlled acquisition closure that advances fake time without sleeping; assert the snapshot retains the pre-acquisition instant and that freshness rejects >30 seconds while preserving exact-boundary behavior.
- No coordinated source/test refactor was published in this pass because local Rust compilation/testing is unavailable through the current GitHub connector-only environment. Publishing an uncompiled cross-platform refactor would be unsafe. Keep PR #193 draft/open pending this test, workspace-registration/session binding, parent-stack acceptance and independent security review.
- PR #193 declared-base compare is 11 ahead / 0 behind with matching merge base. This is not integration into `main`. No formal review submissions or inline threads were found; independent approval remains absent.

### Repository branch inventory and coding-review status

- GitHub branch API pagination returned 100 + 100 + 1 = **201 refs including `main`**, hence **200 non-main branches** at this snapshot.
- **All branches reviewed: NO.** Branch listing is inventory only. Only selected PR diffs have been reviewed against exact heads; the 200 non-main branch heads, unique commits, PR associations, CI applicability and resolved trees have not all been individually reviewed. Keep the existing coding-review backlog open and refresh exact head SHAs before reviewing or declaring any branch complete.
- Do not count merged branches (#113/#114/#117/#118) as open PRs; retain them as integrated history and review their resulting mainline code through the relevant merged commit/tree.
- No PR merged or closed and no branch deleted in this checkpoint. No workspace writes, patch application, command execution, authenticated approval or execution authority was enabled.

### Next execution order

1. PR #193: implement and test the shared injected-clock/acquisition seam; run exact-head Rust Core Tests and Contract Validation.
2. PR #198: obtain explicit policy-owner decisions and independent review for epoch/session wire location and rotation, UTC versus monotonic validity, decision TTL, one-shot/replay ownership, and challenge/decision deadline relationship before runtime implementation.
3. PR #195: independent fail-stop lifecycle review and combined raw-frame parser tests for duplicate/escaped keys, nesting and member budgets.
4. PRs #178/#192/#196: reconcile duplicate-key parser parent/child ancestry and resource budgets against the resolved tree before integration.
5. PRs #183/#182/#177: exact-head CI and parent-stack/resolved-tree reconciliation.
6. Continue native filesystem acceptance (#112 and the relevant current branches), including macOS bulk-attribute layout evidence and Windows `OBJ_DONT_REPARSE` contract scope.

**Execution result:** the current PR #193 source and exact-head code CI were revalidated; its required deterministic regression remains open. The security trust-boundary document and PR description were refreshed. Branch inventory is 201 refs / 200 non-main; all-branches-reviewed remains NO. No uncompiled code change or branch/PR cleanup was performed.


## PR #56 macOS swap-test and parent-stack checkpoint — 2026-12-07

- Reviewed the synchronized macOS symlink-swap test at source head `9698e7cb4d3f9f2a532c6978e3718ef6388541e5`. The two-channel handshake guarantees 200 reader capture attempts while the outside symlink is installed; every attempt requires `AcquisitionFailed`, and the test verifies the outside sentinel and restored in-workspace bytes/digest. No blocking defect was found within this narrow test scope.
- Exact source-head Rust Core Tests [#47786134103](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47786134103) passed Ubuntu/macOS/Windows and Contract Validation [#47786134222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47786134222) passed.
- Reconciled PR #55 into PR #56 with merge commit `a1be4271510e6870ecad0b98f90a619ce18ed420`, preserving the two histories and carrying PR #55's Linux deterministic test/security plan into PR #56. PR #56 current head after security-document update is `0ca05b785b5d1d9bf3d64e8e656cd2ac6cf592a7`; compare to PR #55 head `d7718ac5d874e0935c28774874835db4d32f25af` is 9 ahead / 0 behind, merge base equals parent.
- Current exact-head Contract Validation [#47795813937](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47795813937) passed. Rust Core Tests [#47795813968](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47795813968) remains in progress at the latest poll; do not claim exact-merge-head CI complete until all platform jobs pass.
- The test still does not address the PR #54 same-device retained-descriptor rename-out vulnerability. Keep the macOS adapter unavailable for security-sensitive workspace confinement until a race-resistant ancestry solution is demonstrated or the capability is disabled. No atomic snapshot semantics are claimed.
- PR #56 remains open/draft; no independent review submissions/threads exist. No PR merge/closure or branch deletion was performed.

### Branch-review status

- Current GitHub branch API census: 201 refs including `main`, i.e. 200 non-main branches.
- Reconciliation against the existing tracker branch tables found 0 missing names and 22 stale tracked SHAs (including `main`); all 22 live SHAs and their review dispositions were added to the tracker continuation on `docs/project-progress-tracker`.
- **All branches reviewed: NO.** The 200 non-main branches have not all received exact-head source, ancestry, applicable CI and disposition review. Continue the existing Coding Review register; do not treat branch inventory or CI success as code review.

**Next execution:** finish polling Rust Core Tests #47795813968 and inspect the macOS job. Then continue the next stale/pending branch in the tracker Coding Review register. Keep PR #54's confinement gate open; defer cleanup and final merge/closure until the final secondary audit.


## PR #56 exact-merge-head validation complete — 2026-12-07

- Current PR #56 head `0ca05b785b5d1d9bf3d64e8e656cd2ac6cf592a7` remains open/draft and mergeable. PR #55 parent reconciliation is complete: 9 ahead / 0 behind, merge base equals the parent head.
- Exact-current-head Contract Validation [#47795813937](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47795813937) passed.
- Exact-current-head Rust Core Tests [#47795813968](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47795813968) passed all three platform jobs. Inspected job steps confirm `Run core unit tests` succeeded on Ubuntu, macOS and Windows.
- The deterministic symlink-swap test is now source-reviewed and exact-head CI green. It does not resolve the separate retained-descriptor rename-out vulnerability in PR #54. Keep the macOS adapter unavailable for security-sensitive workspace confinement until race-resistant ancestry is proven or the capability is disabled. Independent native macOS security review remains required.
- Branch census: 201 refs including main / 200 non-main. The Coding Review register contains all 201 branch names; **All branches reviewed: NO** because exact-head source/ancestry/CI/disposition review is not complete for all non-main branches. No missing branch names were found. The tracker self-branch and main SHA move as their documentation commits are updated.
- No PR was merged/closed and no branch was deleted. Final secondary audit remains scheduled after all implementation tasks, code reviews and required CI are complete.

**Next task:** continue the next pending/stale exact-live-head branch from the existing Coding Review register. PR #56's symlink-test task is complete for its stated scope; PR #54's confinement issue remains a separate blocker. Do not promote the macOS adapter or merge this dependent stack to main yet.


## Next coding-review branch — macOS bulk attribute parser — 2026-12-07

- Reviewed `feat/macos-bulk-firmlink-preflight-rebase` at documentation head `fdd70d28c27bb982e7c76b09175e402c1c5592a8`; the unique documentation delta from source head `bf2d918a761f8b2ef5f93316674f293a63046e80` was checked and the macOS source blob is unchanged across the refs.
- Re-reviewed the source change: removes unsupported `ATTR_CMN_ERROR` from the `getattrlistbulk` request and removes its matching 4-byte record parse; retains `ATTR_CMN_FLAGS` and `ATTR_CMNEXT_NOFIRMLINKPATH`, with bounded record/attrreference parsing and NUL/path checks. No blocking defect was confirmed in this narrow delta.
- No dedicated regression validates the exact returned-attribute layout or missing/malformed attribute cases. Exact source-head Rust Core Tests #45343261011 and Contract Validation #45343261012 were cancelled; no CI pass is claimed. Branch is one ahead / zero behind immediate parent, but 17 behind and diverged from related `feat/macos-bulk-firmlink-preflight`; no matching PR or independent review. Keep unmerged pending test, exact-source CI, ancestry reconciliation and independent native review.
- This does not resolve PR #54's separate retained-descriptor rename-out confinement issue.
- Tracker branch `docs/project-progress-tracker` was updated with the exact-head review and backlog status. Current branch inventory remains 201 refs / 200 non-main; all branch names are represented, but **All branches reviewed: NO**.

**Next:** continue the next pending exact-live-head branch in the existing Coding Review register, prioritizing remaining macOS filesystem boundary and parser branches. Final secondary audit and PR/branch cleanup remain deferred until all implementation tasks and reviews are complete.


## PR #104 current-head review — embedded-NUL test defect (2026-12-07)

- Exact live head `d4b5674c0f520fc0264fa8ca858ef038d7796820` was reviewed. The new `bulk_entry_record_parser_rejects_embedded_nul_in_name_and_path` fixtures use double-escaped Rust byte-string sequences (`\\\\0`), which encode a literal backslash and ASCII `0`, not an embedded NUL. The test does not validate the advertised condition. Correct to single-backslash NUL escapes with a valid trailing terminator and a positive well-formed control.
- No exact-head PR/push workflow runs were found for this head. Prior successful Rust/Contract runs on `8eb89c3...` predate the test addition and do not count. PR #104 remains draft/open; latest metadata reports non-mergeable. It is 20 ahead / 7 behind its live base, diverged, and 17 ahead / 2 behind the related parser-layout rebase branch, also diverged.
- No independent review approval is recorded. Same-volume nested-firmlink coverage/support boundary, the `SF_NOUNLINK`/`SF_FIRMLINK` discrepancy, issue #74 and independent native macOS review remain blockers. Keep the adapter unavailable for security-sensitive confinement; do not merge/close or delete branches.
- Branch census remains 201 refs / 200 non-main; all names are represented in the tracker, but **All branches reviewed: NO**. The tracker records this exact-head defect and next actions.


## Branch-review register reconciliation — 2026-12-07

- Reconciled the canonical tracker against all three pages of the live GitHub branch endpoint: **201 unique branches** (including `main`, 200 non-main).
- A verification found that the previous Coding Review table actually contained 82 rows / 81 unique names and omitted 120 live branch names, despite earlier notes claiming full coverage. The tracker register has now been rebuilt with **201 unique rows**, 0 missing names and 0 stale names. Newly represented branches are marked pending exact-head review; changed heads require delta review and relevant CI refresh.
- **All branches reviewed: NO.** Register completeness is not code-review completion. Continue exact-live-head review of all pending branches and do not merge/close PRs or delete branches before the final secondary audit.
- PR #104 / `feat/macos-bulk-firmlink-preflight` current source review found the embedded-NUL regression fixtures are double-escaped and encode backslash + ASCII zero rather than NUL. Exact-head CI is absent; PR #104 remains draft/open and diverged from its live base and related rebase branch. The native filesystem review document and canonical tracker record the defect and required correction.


## PR #104 embedded-NUL test correction — 2026-12-07

- Corrected the double-escaped Rust byte-string fixtures in code commit `98bd7631b330d047d421cd09659ee43656162a1e`: both the embedded NUL and final terminator now use the actual Rust `\0` escape. Added a valid `System` / `/System` positive control, then negative name- and path-interior-NUL cases. Production parser code is unchanged.
- The immediate exact-head Actions lookup returned no push or pull-request runs yet. Rust Core Tests across Ubuntu/Windows/macOS and Contract Validation are still pending; no CI pass is claimed.
- PR #104 remains draft/open and non-mergeable. The native firmlink semantics/support-boundary, issue #74, ancestry and independent-review blockers remain. Keep the adapter unavailable for security-sensitive confinement.


## PR #50 Linux workspace-root acquisition — current-head review reconciliation (2026-12-09)

- Revalidated PR #50 at exact head `03c07d372193a38c5e40d34bb00da791fb52897b`; current branch `security/linux-root-handle-acquisition`, declared base `security/shared-portable-path-validator` at `93b42540956ff531d99c3c7a8abddbff425d401b`. Compare is 1 ahead / 0 behind with merge base equal to the base; GitHub reports mergeable.
- Reviewed its sole changed file, `core/loco-core/src/linux_snapshot_adapter.rs`. Root admission uses `openat2(CWD, ... O_DIRECTORY | O_CLOEXEC, RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS)`, validates the opened descriptor as a directory, and compares its device/inode with the canonical diagnostic path metadata. Later capture uses the retained root descriptor and does not reopen via the stored canonical path.
- Existing tests reject symlink and non-directory roots and verify that after constructor completion, renaming the workspace and replacing its former path with a symlink does not redirect reads from the retained descriptor. Bounded read, file-type, hard-link, FIFO, path traversal and metadata revalidation tests remain.
- Scoped review finding/follow-up: the constructor's secure descriptor open and subsequent `canonicalize`/path-metadata comparison are separate operations. The identity comparison detects a mismatched target at comparison time, but the diagnostic path can become stale immediately afterward. The retained descriptor remains the capture authority, so `canonical_root` must remain display-only and must never become an authorization/fallback path. Existing replacement test occurs after construction; it is not a deterministic constructor-time rename/swap race test. Add a controlled acquisition hook/race regression if the diagnostic path is retained as a requirement; otherwise explicitly make it display-only and avoid implying a race-free canonical path.
- Exact-head Rust Core Tests [#45165725994](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45165725994) and Contract Validation [#45165725952](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45165725952) passed on this exact head. This is historical exact-head evidence for this commit only.
- Existing PR discussion contains the scoped review and caveats. Formal review submissions and inline review threads are empty; no independent Linux-native security approval is recorded. Keep PR #50 draft/open pending independent review and downstream Linux mount-boundary/support acceptance. No merge/close/delete action taken.

### Branch inventory and coding-review status — 2026-12-09

- Live GitHub branch search pagination returned 100 + 100 = **200 refs including `main`**, hence **199 non-main branches** in this query snapshot. This differs from the roadmap's older 201-ref snapshot; the newest live result is authoritative for this update.
- PR #50 is one scoped PR/branch review; it does not establish review of every live branch head or all unique commits. The current default-branch roadmap still contains a 201-row historical Coding Review inventory from the earlier census; refresh that table's SHAs and reconcile its names against the 200 current refs before relying on row-level status.
- **All branches reviewed: NO.** Branch enumeration is not code review. Every non-main branch still requires exact-current-head source/delta inspection, PR association, parent/merge-base and resolved-tree comparison, relevant exact-head CI, review-thread status, and safe disposition. Branches with stale SHAs or no matched PR remain pending.
- The old `docs/PROJECT_PROGRESS_TRACKER.md` is not on `main`; it remains a branch/PR artifact. This `docs/PROJECT_ROADMAP.md` is the current default-branch status record and is the place future mainline progress must be updated unless the tracker is deliberately merged later.

### Next coding-review execution order

1. **PR #193:** implement the shared injected-clock/acquisition seam actually used by all three native adapters and a deterministic delayed-acquisition freshness regression. No test-file change exists in its current PR diff; earlier green CI does not cover this missing regression.
2. **PR #198:** obtain policy-owner decisions for epoch/session wire binding, UTC versus monotonic semantics, TTL, one-shot/replay ownership and deadline derivation before runtime implementation.
3. **PR #195/#196/#200:** reconcile exact live parent heads and verify current fail-stop/raw-frame parser integration in the resolved tree; preserve PR #190 post-lock and PR #193 pre-acquisition freshness behavior.
4. **PR #178/#192:** reconcile parser parent/child ancestry and preserve per-object/total-member/array budgets; do not merge or close branches based on stale parent SHA.
5. Continue native acceptance review for **PRs #50–#56** plus macOS firmlink and Windows FFI/OBJ_DONT_REPARSE blockers. PR #54's retained-descriptor same-volume rename-out issue remains unresolved and blocks macOS security-sensitive confinement.
6. Continue exact-current-head review of all other non-main refs and refresh the review register against live SHAs.

**Execution result:** PR #50 scoped source review and exact-head CI evidence were reconciled into this roadmap. No production code was changed in this pass; no uncompiled patch was published. All-branches-reviewed remains NO. No PR was merged/closed, no branch deleted, and no privileged capability was enabled.



## Coding Review register — live branch-head reconciliation (2026-12-09)

### Census and completion status
- Refreshed from all pages of the GitHub REST branch endpoint: **202 branches total**, including `main`; **201 non-main branches**. The search index independently returned 100 + 100 + 2 names, with no fourth page.
- Queried all 198 pull-request records returned by the three REST pages and matched PR heads to branch names/SHA where possible. A PR association is metadata only; it does not count as code review. Branches without a matching PR are explicitly marked.
- **All branches reviewed: NO.** Only `fix/snapshot-pre-acquisition-freshness` received the scoped exact-head coding review in this execution. `main` is a baseline, not a feature branch. The other 200 feature branches remain pending exact-current-head source/delta review, ancestry/resolved-tree review, relevant exact-head CI, review-thread/independent-review checks and safe disposition.
- This table supersedes older branch census counts and older head SHAs in the historical register below. Keep the historical review notes because they document prior findings, but do not treat them as proof that a branch's current head is reviewed.
- Do not merge/close PRs or delete branches based on inventory matching. Final secondary audit remains required after all implementation work and code reviews.

| Branch | Current live head SHA | PR association | Current coding-review status |
|---|---|---|---|
| `architecture/action-contracts` | `c0dc08949f75d055f48c2b68cf2e67d490123136` | #10 (open, head match) | SCOPED REVIEW COMPLETE — schema/contract findings and CI gaps tracked; independent review pending |
| `architecture/polyglot-foundation` | `e3f9ff1f8af34d33373d97da10d47a325efff16e` | #9 (open, head match) | SCOPED REVIEW COMPLETE — docs-only delta; independent architecture/security decision pending |
| `build/authority-native-artifact-matrix` | `937b0ba6b826db4049e2d23871734b701c1a11e9` | #140 (open, head match) | PARTIAL SCOPED REVIEW — four-path delta checked; cumulative 83-path ledger/inherited findings remain open |
| `ci/automated-quality-gates` | `a86ab0488cda6d67fae63e6a3c881bbef4e97936` | #2 (closed, head match) | SCOPED REVIEW COMPLETE — CI config reviewed; closed unmerged, ancestry reconciliation pending |
| `ci/enforce-immutable-authority-action-pins` | `bfcac60fac94875c3c369c585ecc6980ae3a4855` | #144 (open, head match) | REVIEWED — BLOCKED standalone: validator fails without checkout; child #145 carries fix; live-parent ancestry stale |
| `ci/harden-rust-core-tests-workflow` | `43ada36c32c014f14d5681274beea85b8bd47438` | #199 (open, head match) | SCOPED REVIEW COMPLETE — exact-head Rust/native CI green; artifact workflow trigger coverage gap remains |
| `ci/lock-authority-cargo-dependencies` | `1fbbf40d7f5d02f1c12543664bfda77067c3a44e` | #153 (open, head match) | REVIEWED — superseded; lockfile/locked-build delta already ported to #187; legacy validator/ancestry block standalone merge |
| `ci/native-filesystem-platform-matrix` | `480ac803f27096606724b09a6cb49918a32ca53e` | #113 (closed, PR head differs) | SCOPED REVIEW COMPLETE — nine-runner matrix verified; cleanup remediation #185 green; Windows contract gap remains |
| `ci/pin-authority-workflow-actions` | `b2f839cd8d3a27a324955797de896258f085b3a2` | #143 (open, head match) | SCOPED REVIEW COMPLETE — 14 action refs pinned; moving stable/path-trigger gaps and current-head cancellation remain |
| `ci/pin-rust-toolchain-version` | `b30294c31d0dbae5a81ae946ef3c0f956ed3b836` | #152 (open, head match) | REVIEWED — superseded; compiler pin preserved in #187; stale validator/lockfile ancestry blocks standalone integration |
| `ci/pin-rust-toolchain-version-reconciled` | `5c2c149e5f24d85842315ee63ce4bd36f1e8de94` | #187 (open, head match) | SCOPED REVIEW COMPLETE — lock/compiler stack CI green at prior code head; Rust workflow/path-filter gaps and live-parent ancestry remain |
| `ci/rust-core-tests` | `3df285889d0cb4215c614fd13bf60d69314bac76` | #14 (open, head match) | REVIEWED — superseded ancestor of nine-runner native-filesystem matrix; no unique diff remains |
| `ci/ubuntu-version-matrix` | `5b981fd4cd91c636dc8a8720ed593b5e2b6671f6` | #115 (closed, PR head differs) | SCOPED REVIEW COMPLETE — nine-runner matrix merged into #113; 13-line documentation-only addendum preserved in tracker |
| `ci/vsix-package-boundary` | `e55f4ccb47b6d9ec08816f28d8f455fd6ee8a19c` | #154 (open, head match) | SCOPED REVIEW COMPLETE — package CI green at code head; docs/contracts/scripts included and package path filters incomplete; stack diverged |
| `consolidation/validated-feature-stack` | `f52649e2a0338193b69bb493fa4bd2fc0c5853c3` | #6 (open, head match) | REVIEWED — BLOCKED: literal \\n syntax error, unused 2 MiB history cap, no exact-head CI; patch writes fail-closed |
| `contract/workspace-read-request-v1` | `22f1afa86f76e5eb57e2c3591b7b1c8244943c01` | #96 (open, head match) | SCOPED REVIEW COMPLETE — exact-head CI green; blocking raw JSON numeric-token parity finding; #95/#94 ancestry and independent security gates pending |
| `design/approval-snapshot-binding-v1` | `b685ce55cbb59d6da3e215ab00f30af63ac5e703` | #124 (open, head match) | PENDING — exact-current-head source/delta review |
| `design/authenticated-approval-boundary` | `10102fa6bca5eedd92839f098e921dadd57ab210` | #81 (open, head match) | PENDING — exact-current-head source/delta review |
| `design/authority-approval-binding-v1` | `b810895b2773b5abc33fb5badd8588702a24a49c` | #149 (open, head match) | PENDING — exact-current-head source/delta review |
| `design/authority-approval-issue-consume-contract` | `25c15b442f1afa2994caed2039b7735a5cff9bfa` | NO PR MATCH — preserve and inspect unique commits | SCOPED SOURCE REVIEW COMPLETE — test-only C1 control/Unicode parity regression; no exact-head CI, preserve pending integration |
| `design/authority-workspace-protocol-v1` | `b693065618e5f308c8f2c6d3dfcd7b22e546ecae` | #132 (open, head match) | SCOPED DESIGN REVIEW COMPLETE — four protocol mismatches plus missing explicit relative-path byte cap; no runtime CI |
| `design/runtime-security-decision-freshness-v1` | `76a4e512fb489b2e53abbe49ee6fb7fd3a985e00` | #198 (open, head match) | SCOPED DESIGN REVIEW REFRESHED — four policy/design blockers plus Rust DTO issuance-boundary guardrail; parent/main ancestry diverged; no functional CI claim |
| `design/rust-authority-snapshot-integration` | `f0066ed5043c013f40aca578026d3f83f460e6c7` | #129 (open, head match) | PENDING — exact-current-head source/delta review |
| `design/rust-handle-relative-write-commit-v1` | `2fa53fb7e11c0178262c806368882dbdc30a201b` | #188 (open, head match) | PENDING — exact-current-head source/delta review |
| `design/rust-sidecar-stdio-protocol` | `4040958a9744d67799cceeacd12bd57ff410e0e6` | #92 (open, head match) | PENDING — exact-current-head source/delta review |
| `design/secure-workspace-read-acquisition` | `4acbee29e26fc93896c9f74c6adffe89f4c555cc` | #97 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/accurate-capabilities-and-limitations` | `bd561a604a29aa52f5fca8c938419ba683c20d74` | #1 (closed, head match) | PENDING — exact-current-head source/delta review |
| `docs/authority-attestation-verification-readiness` | `71523ae58a98a8faf168094b38ab98cd8fefee68` | #146 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/authority-runtime-verification-contract` | `71e64e8ce84da231c0222b20fca987d30b6543d1` | #142 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/complete-typescript-operation-inventory` | `54344f0bb7b9a18c91b26d87c5835ff7b5502ef3` | #98 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/local-storage-ipc-security-boundary` | `621ebcdc346f77048a3c8a76a89738ec833006a1` | #91 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/macos-firmlink-xnu-security-audit` | `eac0b15c7aec023f4240aaed18ca2f1ea194019a` | #109 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/macos-volume-boundary-validation` | `f33e6bcf9a5f7bc17625afec2544b25c1e82ce73` | #78 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/native-filesystem-roadmap-status-2026-11-24` | `c28d09b5671952889b1a376c5c1606b3379d4b34` | #123 (closed, head match) | PENDING — exact-current-head source/delta review |
| `docs/project-progress-tracker` | `d3412c4a9cc8fc4fbf57cef4b3beb31a2d788560` | #148 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/protocol-v2-production-integration-gap` | `02148859b1310fd5c4da919032681c19fa9f87de` | #139 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/reconcile-project-roadmap-2026-11-24` | `4a013692e3ddc4e8adb29ca3e6f425ef40c34610` | #122 (closed, head match) | PENDING — exact-current-head source/delta review |
| `docs/release-status-readme-accuracy` | `459370a9f031b57919a283a5e9c2abbd1b7e4203` | #167 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/roadmap-snapshot-approval-status-2026-11-24` | `3374c1eeba68962f5413ef9039cfa5b494b23e7b` | #126 (closed, head match) | PENDING — exact-current-head source/delta review |
| `docs/tracker-mainline-reconciliation` | `d8b44702a1450fdef86c00e83db41886ed4a3bf7` | #172 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/typescript-privileged-operation-inventory` | `c953b8ccc4cb729a70c2281b5de6324f7c8946dd` | #95 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/update-authority-roadmap-stages` | `ac326d40baacbab266dc5f06ca7c8da62862c7a9` | #134 (open, head match) | PENDING — exact-current-head source/delta review |
| `docs/windows-nt-ffi-sdk-audit` | `2c878152d06301f5cd84ab0d14083bf04d3f3e09` | #114 (closed, head match) | PENDING — exact-current-head source/delta review |
| `feat/macos-bulk-firmlink-preflight` | `5f782bd942afd182fc13eb9f810008c366b72b62` | #104 (open, head match) | PENDING — exact-current-head source/delta review |
| `feat/macos-bulk-firmlink-preflight-rebase` | `fdd70d28c27bb982e7c76b09175e402c1c5592a8` | NO PR MATCH — preserve and inspect unique commits | PENDING — exact-current-head source/delta review |
| `feat/macos-firmlink-runtime-capability` | `5d86763b7fad3c32b4f1682c2f328a1a8bb0c0cb` | #103 (open, head match) | PENDING — exact-current-head source/delta review |
| `feat/real-streaming-provider-tests` | `7ce37bbc8ef3d46a57487f5c251be2ccb8f571aa` | #4 (closed, head match) | PENDING — exact-current-head source/delta review |
| `feat/retrieval-evaluation-baseline` | `b2fe9d203f7ee79c3c8e17af4e3e4c5c686f0614` | #5 (closed, head match) | PENDING — exact-current-head source/delta review |
| `feat/rust-sidecar-stdio-server` | `4d70f8ee12c063347fbaa712c1c80d0371e00e4c` | #93 (open, head match) | PENDING — exact-current-head source/delta review |
| `feat/safe-patch-preview-rollback` | `d75ddc50268f24665106c99eb5390a5dee0a442c` | #3 (closed, head match) | PENDING — exact-current-head source/delta review |
| `feat/typescript-rust-sidecar-client` | `a5a9744ab6c268a5b5ba02fe173592c6fcbbb0d8` | #94 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/approval-registration-generation-lifecycle` | `6bba39b2e726b67d3002f0d90ab11b96b481dbe1` | #194 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/audit-event-contract-parity` | `464ef26e124f660a4a6dfb476caf71cb5c32c709` | #181 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/authority-action-pin-validation-checkout` | `25b3f3c503a1c0cadd39fd034363ab8ae160cdcb` | #145 (open, head match) | SCOPED REVIEW COMPLETE — checkout/YAML validator fixed; path-trigger coverage gap and compiler pin remain |
| `fix/canonical-proposal-id-validation` | `93804740750a37d364361691ff040afb49ab46cb` | #179 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/linux-snapshot-exact-read-length` | `dd8233b72ccf156148f5fed140ae1b2dc20bd13b` | #62 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/macos-diagnostic-probe-record-bounds` | `14471ad8bdf5b0b4c84c6134398d621bb1e9fb08` | #174 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/macos-diagnostic-probe-record-bounds-v2` | `8e27b53a034ff23e897b294ff888eef5a9330894` | #175 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/native-filesystem-fixture-cleanup` | `ad5d077fc0b8827c55ea69a29dcb6a0da888e108` | #185 (open, head match) | SCOPED REVIEW COMPLETE — fail-closed cleanup/helper regression exact-head nine-platform CI green; independent review pending |
| `fix/native-filesystem-fixture-teardown-verification` | `ae6fc708e1053f46edf1f4ebbc2c5ec2a03fb7c1` | #186 (closed, head match) | PENDING — exact-current-head source/delta review |
| `fix/protocol-v21-fail-stop-contract` | `144def842ec0b6049d62fa86539b26fc97f3995f` | #195 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/retrieval-evaluation-dedup` | `c9de1650dc383dceaf9288d119ba077b585067fc` | #7 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/rust-authority-duplicate-json-key-rejection` | `8216b84eccb2c7ab6682c70282fe1615fa556a65` | #178 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/rust-authority-json-member-budgets` | `a1e653bb20f8cfdfa81bdfe53126450b5dc3c5ea` | #192 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/security-decision-required-message` | `e4e9e719802cbc0d988b6c4f54333e419ad337be` | #183 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/snapshot-pre-acquisition-freshness` | `6d9adcc0465c380b317fb1f4a917eab8dfb485a4` | #193 (open, head match) | SCOPED REVIEW COMPLETED — independent security review and integration gates pending |
| `fix/typescript-portable-path-c1-controls` | `7477b4146be22b75d39c5096d22256018710b4a0` | #138 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/typescript-sidecar-ci-scope` | `fd04945b710be2a40bda9da079749ac5b6295534` | NO PR MATCH — preserve and inspect unique commits | PENDING — exact-current-head source/delta review |
| `fix/typescript-sidecar-proposal-binding-and-json-duplicates` | `0dbdf565491cb003da9f183ed5c7a4da8c257594` | #177 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/v2-relative-path-byte-limit` | `8b4c6c38419f1a8ed9cad0597d0dd11a4ae86675` | #180 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/v21-raw-json-parser-integration` | `2e59c49950a4b375f01cb4de2e71d44c20296a14` | #196 (open, head match) | PENDING — exact-current-head source/delta review |
| `fix/windows-ffi-abi-push-trigger` | `219219c61bf2caf056d83c3782f4f494361170d5` | #191 (open, head match) | PENDING — exact-current-head source/delta review |
| `hardening-path-boundary-tests` | `238999e998ceb818b9457a4ac6d2d54d541dd482` | #8 (open, head match) | PENDING — exact-current-head source/delta review |
| `impl/authority-approval-protocol-v21-rebased` | `290ca4b136727381563169657f9823212468d530` | NO PR MATCH — preserve and inspect unique commits | PENDING — exact-current-head source/delta review |
| `impl/authority-approval-protocol-v21` | `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e` | #151 (open, head match) | PENDING — exact-current-head source/delta review |
| `impl/authority-approval-registration-binding` | `387ea67fc6bae0d8352e566890f0b7b195c6dbcf` | #150 (open, head match) | PENDING — exact-current-head source/delta review |
| `impl/authority-protocol-v2-dtos` | `805c4fb3cbacfd8f79da87faa06c06342ff3a269` | #133 (open, head match) | PENDING — exact-current-head source/delta review |
| `impl/authority-protocol-v2-session-state` | `d75cdf81b8e6b372def6cde9a63830ddccc7e620` | #135 (open, head match) | PENDING — exact-current-head source/delta review |
| `impl/typescript-authority-protocol-v2-client` | `328ad3d338f7da9cf31ec3aa72be531ad4a2e615` | #136 (open, head match) | PENDING — exact-current-head source/delta review |
| `integration/approval-retention-reconciled` | `fb7a24d0696b27d4643e4a227b77fdb1d29d2fc8` | #189 (open, head match) | PENDING — exact-current-head source/delta review |
| `integration/approval-sqlite-bounds-reconciled` | `035337853037ea786be4c6cb5a540f8d8053609b` | #190 (open, head match) | PENDING — exact-current-head source/delta review |
| `integration/security-decision-contract-resolved` | `1f59c981e6db79f1128f860338f1a4d0a8e6d434` | #197 (open, head match) | PENDING — exact-current-head source/delta review |
| `integration/snapshot-approval-native-stack` | `14ce4d420c401d3e5ddf4e1983e7816de8974444` | #128 (open, head match) | PENDING — exact-current-head source/delta review |
| `integration/v21-approval-snapshot-freshness` | `99e595db09383f78f131c5deb30b024036aa3cae` | #201 (open, head match) | SCOPED SOURCE REVIEW + EXACT-HEAD CI GREEN — 135 ahead/0 behind live base; independent security review pending |
| `integration/v21-parser-registration-lifecycle` | `8da3301325bb7617a3eda54773aa29610137fea7` | #200 (open, head match) | PENDING — exact-current-head source/delta review |
| `investigate/macos-apfs-volume-identity` | `dc3de28df3b7e4ad19db5f01ddd7f4664cc862a5` | #76 (open, head match) | PENDING — exact-current-head source/delta review |
| `investigate/macos-fcntl-nofirmlink` | `cdaf70e0fa835f8df61ae13148721f782bcbe779` | #102 (open, head match) | PENDING — exact-current-head source/delta review |
| `investigate/macos-firmlink-native-records` | `09d9e66718589ae1e10fc36d8adcf001cc74873d` | #75 (open, head match) | PENDING — exact-current-head source/delta review |
| `investigate/macos-stat-firmlink-flags` | `52202489cb1deafe0cadf8e45b6c4a906a5ce7b2` | #100 (open, head match) | PENDING — exact-current-head source/delta review |
| `main` | `09b4964a4056b326bdbfba19f0069a6c03c602f5` | NO PR MATCH — preserve and inspect unique commits | MAINLINE BASELINE — not counted as a feature-branch review |
| `security/action-approval-binding` | `73c59fe3141f568ae48144793e10a76f671541ba` | #15 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/approval-monotonic-deadlines` | `9a7c4f38ccb8bf5c067d741e386fcf87d6eb52bc` | #86 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/approval-snapshot-binding` | `809294f0f7616df2c1f5fa5f436d74f76a49217e` | NO PR MATCH — preserve and inspect unique commits | PENDING — exact-current-head source/delta review |
| `security/approval-store-concurrent-consumption` | `d2aa4476c85337b64376b4b9eafae101c3173e0c` | #80 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/approval-store-input-bounds` | `a92416b43e1a4755c20ea3b264130848770c10c6` | #79 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/audit-event-contract-validation` | `9acfc09f1da6cab86cce9a9701a8be24a7a79426` | #20 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/authority-build-provenance-attestations` | `171f3c3d4197b463135baf8fd0b018c39a2d3ec5` | #141 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/azure-identity-4131-msal51-node20-candidate` | `96dda1f0ddb81dbc6b4f7ce56b023bef55cfdd47` | #170 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/azure-identity-4141-msal71-candidate` | `3e002b0d49383fd2515cc2389d4981753f8a1b4f` | #169 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/azure-msal-uuid-remediation` | `3350ef8c336efa11a37e81a21c65d3c141bb6f0d` | #159 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/azure-node20-compatible-candidate` | `6025b8ffed313db2828161687c5359a38bf2b814` | #166 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/bound-approval-challenge-cache` | `12fe399c5c59cda18a5bb41ee26c28c130970e4b` | #88 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/bounded-filesystem-ops` | `cd4b1093d673851ea9cccafea06ed93399477f79` | #13 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/brace-expansion-node20-candidate` | `513f4a640c277a146f59c43da017512af233d52d` | #164 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/canonical-action-digest-v1` | `ac55ef066da67ac41bc67237b2533c5b99f3f15b` | #17 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/controlled-write-design` | `943ea8f04a806416e693facd647d5278b7cd098d` | #24 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/cross-language-contract-verification` | `5ef4882985f94fcbeaf683cf0115bbf027626227` | #18 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/fifo-snapshot-rejection-test` | `c2463a09fca71234328affc363bb8f08130a09a7` | #39 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/glob-minimatch-node20-candidate` | `562bad242a10ce0dadddfa980441dd8572a4d943` | #165 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/invalidate-approval-challenges-on-restart` | `055a36b0a6eb8a3696c549f821c3b02e819e82dd` | #85 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/isolate-vsce-node22-toolchain` | `a57073ec581cd15ff022c63429f7c760fe1ef709` | #171 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/linux-intermediate-directory-race-tests` | `48ae3085481e5b8e82302a00cf5d954346cc7d4a` | #55 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/linux-no-mount-crossing` | `e65ce2defce56328ac02446d67ad7b67d179b4b1` | #63 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/linux-openat2-acquisition-design` | `ec0d8041d68a451df3b33077579c74b69df0c533` | #33 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/linux-openat2-snapshot-adapter` | `42d76f27538fa0610b4762d0fbc15ccb945a3b83` | #34 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/linux-root-handle-acquisition` | `03c07d372193a38c5e40d34bb00da791fb52897b` | #50 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/linux-snapshot-adversarial-tests` | `114b769dc50875ce9cf798a16145bbe8cf27a818` | #35 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/macos-apfs-filesystem-admission` | `498cd49bfe8b1fb2b1fe42c380f11208f57260fd` | #68 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/macos-firmlink-volume-identity` | `cfe0510ea6deff4f74476b622ceffd9d5d6da82b` | #77 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/macos-handle-snapshot-adapter` | `8b9b6a6ca77d4739c01528bd701ea16a0ee8011d` | #54 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/msal-uuid-11-node20-candidate` | `f718d30afa0d2571fdd5110ce9ed029cad59c80c` | #168 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/native-filesystem-api-review` | `31a2619fdfe1b1abaf0b43ba9eab2b3f0997c06f` | #61 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/native-workspace-adapter-factory-v1` | `f7693d3739db00de7784e7415d2e68ef71decfe1` | #131 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/nonblocking-snapshot-open` | `696269c5d081c0ea2828e97cf0079abf2674995d` | #38 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/npm-audit-report` | `96bf0598bb15fc0b9e76f92ad55ff97055f030e8` | #155 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/npm-lockfile-reconciliation` | `29f6d2a62608f9b57a15b97ba5f0e9fd8850f07c` | #156 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/npm-semver-remediation` | `30964e93f1e6523ef0c6466a9208df9e1e5c4aed` | #157 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/patch-proposal-validation` | `a646eaaaa349a34e7742c4dff287f580aa4067e5` | #22 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/persistent-approval-replay-store` | `4b8b7fe42c7ce2ab7398951dd77006d6772d0995` | #16 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/persistent-approval-retention` | `a92c56678eaa9dfb11826cb04b04c96c8b2c3252` | #89 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/platform-authenticator-review` | `a53dc3190b7ef6c00243d997e432355f164e04aa` | #87 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/portable-invalid-character-tests` | `92870126190dbafab247cb05957e6f7e6e748f0d` | #46 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/portable-snapshot-path-hardening` | `8f39a0a618cd2af3b3bfbc780fe027deb6416321` | #31 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/random-approval-challenge-nonce` | `f4cc7426cf7e7f2be06f87cb9249a00ccbd95a0f` | #84 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/reject-hardlinked-snapshot-targets` | `8d5b5ef91b59704655b05632caf062d31dc9fa67` | #37 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/remove-unused-uuid` | `62c46a0fab38dc40affc0eacff0040fda3bac835` | #158 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/rust-audit-event-dto` | `d5e82fd5130671ea739a52519a1e0331efc3186d` | #21 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/rust-core-policy-prototype` | `a69941d7bd540e5524e5d3750c55a6346225518b` | #11 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/rust-owned-approval-clock` | `2b19247d975ba7800ec2a030d0d94366aeaf2665` | #83 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/rust-workspace-path-validation` | `76e770b305a7433e493c037853c571f466e5006a` | #12 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/rust-workspace-registry-v1` | `4142b0dd89fab1dff745865104d4f4aefe9c9ee1` | #130 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/security-decision-contract-alignment` | `b68b459c170d10d15aaf67051e8d30a4d482050c` | #19 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/semver-safe-audit-remediation` | `61493bd36f945a7992979ffafc5862b606cd05fd` | #160 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/semver-safe-transitive-audit-remediation` | `c14f500eef2c05d62ea975a010c9ff05d87214f1` | #163 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/shared-portable-path-validator` | `93b42540956ff531d99c3c7a8abddbff425d401b` | #49 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-adapter-request-integration` | `1983d07773d6d09b1c20abe11a799caa1669fd7c` | #32 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-bound-approval-store-v1` | `9730e5621b3219f5b84c3be992ed72fdd110f1f4` | #125 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-capture-request` | `341c0435d9482337f13ed11afc05e0903daa160b` | #30 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-capture-trust-boundary-audit` | `a969d583b2cbd831c1ca44c312d4cd14a399f8c3` | #127 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-contract-builder` | `2f8e10a5eb39f5150f1f3b61a75d1029eb37d2d6` | #28 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-identity-captured-length` | `7a0e9c90d009c36fa76dfb345ba1e1ad267bcfda` | #36 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-mutation-detection` | `6212b7509463dcd9d665667cb69b5b6ff97c62d4` | #40 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-mutation-detection-tests` | `3358b6d5c315efbb347ea62b62ea83945b399642` | #41 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-payload-validation` | `9e01a987b8677ba7904fff9900a43b84d1a49a8c` | #27 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-rename-race-assert-success` | `66112e485cc11a3bc1008306c45120432b62018c` | #43 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/snapshot-rename-race-tests` | `461fde34878570099e4d1016b59ae29b50475c24` | #42 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/sqlite-storage-bounds` | `28b6dedb25fc01037208891d717f6aead8bd07b0` | #90 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/strict-unified-diff-validation` | `91bd2980d5e0f2f0d47e2aa0ec3df6d19f6ee0cb` | #23 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/typescript-eslint-v7-remediation` | `8ad8004ca57bf1ac0bef86abd4f3d1f69a7561c0` | #161 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/typescript-eslint-v8-remediation` | `198645acb8639362c28032387044ff9ace5b930b` | #162 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/typescript-operation-regression-gate` | `c259f411f233d8ccdc915eb3feb94c8841daab3b` | #99 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-bounded-file-snapshot` | `551d571f649219604da61959e5b44c9a45485251` | #53 (open, head match) | SCOPED REVIEW COMPLETE — current-head adapter/workflow reviewed; fail-closed VHDX teardown and x64/NTFS bounded-read controls present; exact-head CI unavailable; independent Windows-native/support-contract and ancestry review pending |
| `security/windows-ffi-x64-abi` | `ed3044526d0cb3ca3008361080ed807ec771112f` | #64 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-file-id-info` | `ee7fde1054ba7a3d26216362801078fbb1b42a54` | #66 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-native-root-prototype` | `4147eddd19641e8bfa5843db61f22fd6ef9eecfa` | #52 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-ntfs-allowlist` | `2af0ee11de3c3ecacf948ccd0961b94e1f4cf93f` | #67 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-path-validation-cases` | `bcd3fc27c00bf2adc60cf4c6c2f323930750c5d9` | #45 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-root-handle-acquisition-gate` | `a4479cdf55f4d1147c38e23d1cfdfade132e9519` | #47 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-root-handle-proof` | `25fad5b61eea19113c4e2f11b216765024cf07ad` | #51 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-snapshot-acquisition-design` | `94ce517b222be04dd331958f2135c7d681904dad` | #44 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/windows-superscript-device-names` | `2339ed37f53022e183706cd8759414080ac709f6` | #48 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/workspace-snapshot-adapter-contract` | `4076270879db1d72ac4eed345fbc6a3ad0d7511c` | #29 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/workspace-snapshot-adapter-research` | `995642104207e7f67b1ceba1ac654430cb87c170` | #26 (open, head match) | PENDING — exact-current-head source/delta review |
| `security/workspace-snapshot-contract-v1` | `28bd2ed3d63fbc0b83e8b18bebf503d972b58709` | #25 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/authority-artifact-verification-contract` | `71bfe8cda54cc58f60f0028e970f70fa6819e428` | #147 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/authority-v2-adversarial-handler` | `d8d3c0fe7bd941eb64d89676b4f7fe0ca03f076f` | #137 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/canonical-action-digest-edge-vectors` | `475efa74d9fff10dbb04e836eca667e3e26010ce` | #182 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/linux-bind-mounted-workspace-root` | `ddee8b86b00debbf55912540df986b273ec832dd` | #121 (closed, head match) | PENDING — exact-current-head source/delta review |
| `test/linux-distinct-filesystem-mount-boundary` | `a816d32c01b9bc910d0345f7648b74e823299e69` | #72 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/linux-real-bind-mount-boundary` | `ac19c827db104bc7258c6be439bca90a18527d10` | #71 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/linux-tmpfs-mount-boundary` | `143587fcd6394dea41f886d9a7957f147761711d` | #116 (closed, head match) | PENDING — exact-current-head source/delta review |
| `test/linux-tmpfs-workspace-root` | `27e565bd3da80b797766ad2cb27aad648e7416b3` | #118 (closed, PR head differs) | PENDING — exact-current-head source/delta review |
| `test/macos-15-firmlink-matrix` | `d53e8168d9b982c27a5c8f98021e8236258830b6` | #112 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-26-intel-firmlink-matrix` | `6f0979aa9a78030d8cc29d44c799a37bb3a6b5d1` | #111 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-bulk-record-parser-hardening` | `e5aa965e1e994012a3d766c720acf541c533b387` | #105 (closed, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-bulk-record-parser-hardening-v2` | `f1d312c05bf94b083472864472eae0369f7636da` | #107 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-diagnostic-c-record-fixtures` | `52742a9fc61144b6a5356a632a02292cad39a111` | #176 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-firmlink-extended-bulk-evidence` | `bee16c6261bbe614010d407626f3b8b8292bd586` | #106 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-firmlink-volume-boundary` | `eb0928ff1519b6c3606823ff41433fbc8ecf2004` | #73 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-intermediate-directory-swap-race` | `2c3f8e1b4761080a586e0cf94e3f099d6c0e32bc` | #56 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-nested-apfs-mount-boundary` | `898dac526c047d330f0d17451ab940f491e9b865` | #69 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-nested-firmlink-preflight` | `db225ce9e29b73d92afd095b7b028d2fa45f29d8` | #108 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-nested-system-data-mappings` | `a464b84c21fba92fe4707281848392a4416ea105` | #173 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/macos-openat-resolve-beneath-firmlink` | `4a1b05c562adc066b4a6edd82e6c07991f34dd1a` | #110 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/windows-final-file-mutation-race` | `36f6ee94a76176da57b10453ae28218340b0344b` | #59 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/windows-intermediate-reparse-race` | `96d7a24dc342d32dfd78be81d88ca30bdeb2c7b4` | #57 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/windows-junction-race-retry` | `2471e6ea950c6ca24895e02982c936f0dff47d20` | #119 (closed, head match) | PENDING — exact-current-head source/delta review |
| `test/windows-obj-dont-reparse-runtime-probe` | `50f6843a20de31a7af6f9e5b0033affbde30c375` | #184 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/windows-preexisting-share-conflict` | `bbed8326c04f438280534c421712b7374b425bc0` | #65 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/windows-real-volume-mountpoint` | `a28bf48072b2cd7ae5598c1f2a64c81d6cfa176f` | #70 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/windows-sdk-abi-probe` | `e8ad9e7925d31c399d00e16d8d586fd27d176520` | #117 (closed, PR head differs) | PENDING — exact-current-head source/delta review |
| `test/windows-symlink-reparse-coverage` | `d2123b5182a62f982897b57b92937a6c5def2ef3` | #58 (open, head match) | PENDING — exact-current-head source/delta review |
| `test/windows-volume-mountpoint-coverage` | `2fd4b08019b35471916885ad223f7b2024c00c98` | #60 (open, head match) | PENDING — exact-current-head source/delta review |

## PR #193 deterministic freshness regression — execution result (2026-12-09)

- Current branch: `fix/snapshot-pre-acquisition-freshness`; current head: `6d9adcc0465c380b317fb1f4a917eab8dfb485a4`.
- Verified the shared pre-acquisition clock wrapper is called by Linux, macOS and Windows adapters. Deterministic tests advance a fake clock during acquisition, assert the pre-acquisition timestamp is retained, reject 30,001 ms age, and accept exactly 30,000 ms.
- Exact-head Rust Core Tests [#48235738563](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48235738563) and Contract Validation [#48235738415](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48235738415) passed.
- Scoped coding review found no blocking defect in this change. Review recorded in PR #193 discussion. Formal review submissions and inline threads were empty; independent security review remains outstanding.
- PR #193 remains draft/open pending independent security review and workspace-registration/session identity binding in the parent stack. No merge/close/delete action taken; no privileged capability enabled.
- **Next task:** PR #198 policy-owner decisions for the runtime security-decision freshness design, while continuing the 200 pending feature-branch exact-head review queue. Preserve the separate PR #54 macOS same-volume rename-out confinement blocker and Windows native FFI/OBJ_DONT_REPARSE acceptance gates.



## PR #198 runtime freshness design — exact-current-head review (2026-12-09)

- Reviewed exact head `76a4e512fb489b2e53abbe49ee6fb7fd3a985e00`; unique diff is the one design file `docs/security/RUNTIME_SECURITY_DECISION_FRESHNESS_V1.md` (291 added lines; no runtime/schema/DTO/handler/clock/TypeScript source changes).
- Positive: recognizes the live v2 handler/client still use the five-field response and the unused v1 timestamp DTO is not a runtime freshness boundary; keeps `allow` policy-only; rejects caller timestamps as authority time; leaves TTL/time trust unselected; requires version negotiation and fail-closed rollout.
- Four blocking design decisions remain: (1) exact process-epoch/session wire location, entropy/encoding, lifetime/rotation, parent pinning and late-response rejection; (2) coherent UTC-versus-monotonic semantics and which component enforces TTL; (3) Rust-owned one-shot consumption/replay prevention and invalidation on use/revoke/session end/restart; (4) decision/challenge expiry derived from one Rust-owned monotonic instant and approved policy duration.
- Live parent PR #197 head is `1f59c981e6db79f1128f860338f1a4d0a8e6d434`; PR #198 is 10 ahead / 15 behind and diverged at merge base `5120d7de0354537ae329b0b4645160fdb18e9d9d`. Reconcile ancestry before integration; do not blindly retarget or rebase.
- No formal review submissions or inline review threads are present. This is scoped design review, not independent policy-owner/security approval. Functional runtime CI is not applicable to this docs-only diff.
- Review findings posted to PR #198 discussion. Keep draft/open; do not connect timestamp DTOs to the live handler or begin runtime implementation until the four policy/design blockers are resolved and independently reviewed.

**Next coding-review task:** reconcile PR #195/#196/#200 against their current live parent heads and inspect the resolved v2.1 registration/parser tree, while preserving the separate PR #193 pre-acquisition freshness behavior. The 200 pending feature branches in the live register still require exact-current-head review.



## PR #200 exact-current-head integration review — 2026-12-09

- Reviewed live PR/branch head `8da3301325bb7617a3eda54773aa29610137fea7`, not the older validation heads mentioned in its PR body/comments.
- **Blocking regression 1 — PR #190 post-lock freshness missing:** `approval_store.rs` samples wall and monotonic time in `issue_inner` and `consume_inner` before acquiring SQLite `BEGIN IMMEDIATE`. A lock wait can make those timestamps stale. The PR #190 post-lock sampling and deterministic two-connection busy-handler tests are absent.
- **Blocking regression 2 — PR #193 pre-acquisition freshness missing:** `snapshot_payload.rs` lacks `capture_snapshot_with_start_time`; Linux, macOS and Windows adapters still call `CapturedWorkspaceSnapshot::new` after filesystem acquisition. PR #193's shared wrapper and deterministic 30,000/30,001 ms tests are absent.
- Confirmed TypeScript raw-frame duplicate-key/Unicode scanner and session-fatal `fail() -> terminate()` path are present; registration-generation scoping and invalidation paths are present in the reviewed tree.
- Exact current-head TypeScript CI [#48246367754] and Contract Validation [#48246367771] passed. Rust Core Tests [#48246367916] was cancelled; no Rust pass is claimed for this head. PR description's older source/documentation SHAs do not match current head.
- Findings posted in PR #200 discussion. Keep open/draft; reconcile PR #190 and PR #193 into this resolved tree, rerun all three workflows on exact integrated head, then repeat source and ancestry review. No merge/close/delete action taken; no privileged capability enabled.
- PR #200 has no formal review submissions or inline threads. Independent security review remains outstanding.

**Next action:** create a corrected integration successor/commit on a new branch based on the actual intended resolved parent graph, port the PR #190 post-lock changes and PR #193 pre-acquisition wrapper without dropping #194/#195/#196 behavior, then exact-head CI. Do not overwrite the current PR #200 branch or rebase blindly until its three-parent history and unique commit set are reconciled.


## PR #201 corrected integration successor — execution and review status (2026-12-09)

- Created draft PR [#201](https://github.com/Veeresh-11/Loco-Agent/pull/201), branch `integration/v21-approval-snapshot-freshness`, current head `22b725bca79175ab9ffbf9251aea28129704293f`.
- The integration commit retains the current PR #200 head `8da3301325bb7617a3eda54773aa29610137fea7`, PR #190 head `035337853037ea786be4c6cb5a540f8d8053609b`, and PR #193 head `6d9adcc0465c380b317fb1f4a917eab8dfb485a4` as ordered parents. It is a new successor; PR #200, #190 and #193 remain unchanged/open.
- Ported the PR #190 post-lock timing contract into the current snapshot- and registration-aware store: `BEGIN IMMEDIATE` and active-epoch validation precede wall/monotonic clock sampling in issue and consume; snapshot freshness is checked after the lock wait. The PR #200 storage/page/WAL bounds and registration digest/lifecycle code remain in place.
- Ported PR #193's shared `capture_snapshot_with_start_time` wrapper and used it from Linux, macOS and Windows capture adapters. Added deterministic wrapper and 30,000/30,001 ms approval freshness tests, plus two-connection SQLite busy-handler tests adapted to the current API.
- The first candidate head `05249eb695b9d85e224b2e42638225db4bb26b48` exposed a Rust test compile error: the `action` value was moved into the issue worker and then borrowed for the post-wait consume assertion (Contract Validation run [#48261303399](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48261303399)). Fixed by cloning the action for the worker; correction commit is `22b725bca79175ab9ffbf9251aea28129704293f`.
- Corrected-head workflows: Rust Core Tests [#48261493183](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48261493183), TypeScript CI [#48261493179](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48261493179), Contract Validation [#48261493705](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48261493705). At this tracker update, all are queued/in progress; no corrected-head pass is claimed. The first Contract Validation failure is not treated as a pass.
- Scoped source review confirms the five-file delta against PR #200 is limited to the approval-store ordering/tests, shared snapshot wrapper/test, and the three platform adapter call paths. The candidate preserves the PR #200 parser/client/registration source tree. Formal review submissions and inline review threads on PR #201 are empty; independent security review remains outstanding. The candidate was created through GitHub's Git object API; do not accept it until all exact-head workflows pass and the full resolved tree is independently reviewed.
- No merge/close action, branch deletion, or privileged capability activation was performed.

### Refreshed branch inventory and coding-review completion

- Refreshed all pages of the GitHub REST branch endpoint after creating the successor: **203 branches total**, including `main`; **202 non-main feature branches**. The new branch row is included in the existing Coding Review register.
- **All branches reviewed: NO.** Two feature branches have received scoped exact-head reviews in this continuation (`fix/snapshot-pre-acquisition-freshness` / PR #193 and `integration/v21-approval-snapshot-freshness` / PR #201). The other **200 non-main branches remain pending** exact-current-head source/delta, ancestry/resolved-tree, applicable CI and review-disposition checks. PR association and branch inventory do not count as code review.
- Keep the new row's status scoped/in-progress until corrected-head CI passes and independent security review is obtained. Do not merge/close/delete any component PR or branch before the secondary audit.


## Branch review continuation — PRs #9, #10, #140 and #201 (2026-12-09)

### Previously reviewed branch rows reconciled with the live register
- `architecture/polyglot-foundation` / PR #9: rechecked exact head `e3f9ff1f8af34d33373d97da10d47a325efff16e`. Relative to the prior reviewed head `1f0567f8ee88a1083ed1b3bd76e2af5b209566e8`, only `docs/security/POLYGLOT_THREAT_MODEL.md` changed (+9 lines). Architecture and migration-roadmap content is unchanged. No new actionable issue in the documentation-only delta. PR #9 remains draft/open; it is 6 ahead / 111 behind main and diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. Independent architecture/security decision remains outstanding. Current-head review note posted to PR discussion.
- `architecture/action-contracts` / PR #10: exact current head `c0dc08949f75d055f48c2b68cf2e67d490123136` was re-fetched. Its seven-file schema/example/README diff has an existing exact-head scoped review comment (2026-12-06). Findings remain: schema does not require `message` while the downstream Rust DTO expects it; schema `expiresAt` is stricter than the current optional Rust DTO serialization in the downstream stack; path regex is only an early lexical filter and does not handle all platform-specific names; Draft 2020-12 format assertion and cross-language consumer matrix are not proven on this head. Its parent branch has advanced, so the stack requires explicit ancestry and resolved-tree reconciliation. PR #10 remains draft/open; no independent approval. Register row corrected from PENDING to SCOPED REVIEW COMPLETE with findings still open.
- `build/authority-native-artifact-matrix` / PR #140: exact head `937b0ba6b826db4049e2d23871734b701c1a11e9` checked. The four-path PR delta is the native artifact workflow, portable-path/Windows regression additions, and controlled-write review record. Exact-head workflows all succeeded: Native Artifact Builds #48240682375 (four target builds plus VSIX archive checks), Rust Core Tests #48240682468, Contract Validation #48240682382. No new direct defect in this four-path delta. However, this is **partial**, not full branch review: cumulative 83-path unique-delta ledger and inherited security findings remain open (duplicate JSON-key loss before typed parsing; relative-path byte bound absent before clone; selected-root provenance not authenticated by the sidecar handler; Linux root filesystem admission policy; mutable workflow action refs/floating Rust stable; no signing/attestation/runtime integrity). PR #140 remains draft/open. Live parent branch comparison is 38 ahead / 3 behind and diverged at `e2758126ba567ec0eb4a7a0a818d949bfa83a15a`. Current-head scoped comment posted.
- PR #9/#10/#140 were not newly merged, closed or rebased. The register now distinguishes prior scoped review evidence from unreviewed branches instead of leaving already-reviewed rows marked PENDING.

### PR #201 corrected-head CI failure and remediation
- Failed corrected candidate SHA: `22b725bca79175ab9ffbf9251aea28129704293f`.
- Contract Validation #48261493705: success. TypeScript CI #48261493179: success.
- Rust Core Tests #48261493183: failed on Ubuntu 24.04 and Windows 2025 in `approval_store::tests::concurrent_connections_can_consume_a_challenge_only_once`; both observed zero successful consumers. Other completed Rust matrix jobs passed; macOS 15 was still running at the last inspection. The logs show the test uses a 1-second challenge while other parallel tests use independent fake clocks and the same process-global monotonic-deadline map; the freshness-boundary tests advance their own fake clocks by 30 seconds. This is the suspected cross-test clock-domain interference.
- Remediation commit: `99e595db09383f78f131c5deb30b024036aa3cae` changes that concurrency test's TTL to 120 seconds and documents why it must outlive the 30-second fake-clock advances. This is a test-isolation adjustment, not a production expiry-policy change.
- New exact-head runs: TypeScript CI #48262600504, Rust Core Tests #48262600500, Contract Validation #48262600599. At this update, they have been queued/in progress; no new-head pass is claimed. The failed old-head run remains recorded and is not overwritten.
- PR #201 remains draft/open. Do not merge until all new-head workflows pass, the test-isolation diagnosis is confirmed, the resolved tree is reviewed, and independent security review is obtained.

### Updated branch-review counts
- Live inventory remains **203 branches total** including `main`, or **202 non-main feature branches**.
- Exact-head scoped reviews now recorded for PR #9, #10, #193 and #201. PR #140 has a partial scoped review; its 83-path ledger is not complete.
- **All branches reviewed: NO.** **197 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); 4 branches have scoped exact-head reviews recorded. These are review-progress counts, not independent approvals or security acceptance.
- Do not close/delete PRs or branches and do not merge based only on successful CI, mergeability, or author-associated comments.


### Scoped branch review — PR #2 / `ci/automated-quality-gates` (2026-12-09)
- Re-fetched exact branch head `a86ab0488cda6d67fae63e6a3c881bbef4e97936`, PR #2 and both changed paths (`.eslintrc.json`, `.github/workflows/quality.yml`). The branch has an existing exact-head scoped review comment; no source changes since that review were identified.
- The workflow runs locked `npm ci`, TypeScript compilation, Jest and ESLint on Node 20/22, with `contents: read`, concurrency cancellation and a 15-minute timeout. Exact-head Actions run #44119059326: `completed/success` on SHA `a86ab0488cda6d67fae63e6a3c881bbef4e97936`.
- No blocking defect found in this scoped CI/config delta. ESLint remains deliberately permissive (`no-undef` and explicit-any disabled; unused vars warn-only), so this is not a security static-analysis boundary. Workflow action references are mutable major tags; immutable action pinning remains a separate follow-up.
- PR #2 is closed unmerged. Current main comparison is 5 ahead / 112 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`; its workflow/config are not integrated into main. Preserve for ancestry and unique-commit audit; do not merge/delete automatically.
- Register row updated from PENDING to SCOPED REVIEW COMPLETE. This is not independent security approval.


## Branch review continuation — PRs #144 and #145 immutable action-pin stack (2026-12-09)

- PR #144 exact head: `bfcac60fac94875c3c369c585ecc6980ae3a4855`. Reviewed the one-file validator delta. **Standalone blocker confirmed:** its validator job reads `.github/workflows/authority-native-artifact-builds.yml` without checking out the repository. Exact-head Authority Native Artifact Builds run #45589370471 failed with `FileNotFoundError`; native build, package and attestation jobs were skipped by dependency. Do not merge #144 alone.
- PR #145 exact head: `25b3f3c503a1c0cadd39fd034363ab8ae160cdcb`, 7 commits ahead / 0 behind its declared PR #144 base. It adds a full-SHA-pinned checkout before validator execution, disables credential persistence on all checkout steps, replaces regex scanning with Ruby YAML parsing and recursive `uses` mapping traversal, and adds quoted-key/flow-style fixtures. Exact-head run #48113732325 passed validator, four native builds, artifact uploads, VSIX packaging and embedded executable path checks. Trusted-main attestation was skipped on the PR event and is not claimed as tested.
- **Medium inherited CI trigger-coverage finding in PR #145:** the workflow still runs only for `core/loco-core/**` and the workflow file. It omits the broader input set previously added in PR #140: Cargo manifests/lockfiles, toolchain/`.cargo` inputs, `src/**`, `resources/**`, package manifests/lockfile, VSIX ignore/config, TypeScript config, README/changelog/licenses. Therefore package/build inputs can change without this native build/VSIX validation workflow running. Carry the expanded path filters into the immutable-action stack before integration.
- Validator limitation: the validator is PR-controlled and validates SHA syntax, not pinned action source/bundled dependencies. The Rust toolchain action is SHA-pinned but still selects moving `stable`; explicit compiler version pin remains outstanding.
- Ancestry: PR #144 historical base is `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`, while live PR #143 parent head is `b2f839cd8d3a27a324955797de896258f085b3a2`. PR #144 compares 1 ahead / 5 behind and diverged from the live parent. PR #145 is 7 ahead / 0 behind PR #144's historical head. Both remain open/draft; deliberate stack reconciliation is required. Current-head review comments were posted to both PRs.
- Register rows updated: #144 is marked reviewed-but-blocked as a standalone parent; #145 is marked scoped-review complete with its inherited path-filter/compiler/security gates. No merge/close/delete action performed.

### Updated branch-review totals after PR #2, #144 and #145 reviews
- Live inventory: **203 total branches**, including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **194 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **7 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `fix/authority-action-pin-validation-checkout`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). These counts describe review progress only, not independent approvals or security acceptance.


## PR #201 exact-head validation completion — 2026-12-09

- Current branch/PR #201 head: `99e595db09383f78f131c5deb30b024036aa3cae`.
- Exact-head Rust Core Tests [#48262600500](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48262600500): **success, all nine platform jobs passed** (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15 arm64/Intel and macOS 26 arm64/Intel).
- Exact-head TypeScript CI [#48262600504](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48262600504): **success**.
- Exact-head Contract Validation [#48262600599](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48262600599): **success**.
- Superseded SHA `22b725bca79175ab9ffbf9251aea28129704293f` had Rust failures on Ubuntu 24.04 and Windows 2025 in the concurrent approval-consumption test. The correction commit `99e595d` increases that test's TTL to 120 seconds and explains the synthetic-clock isolation rationale. The new exact-head nine-platform matrix passed, so the previous failure is retained as historical and not treated as a current-head failure.
- Current-head CI completion and review comment posted to PR #201. This closes the CI gate for the current candidate but **does not** constitute independent security approval, final resolved-tree approval or merge readiness. PR #201 remains draft/open.
- Branch review counts unchanged: **194 pending**, **1 partial**, **7 scoped exact-head reviews**; **All branches reviewed: NO**.


## Branch review continuation — PR #199 Rust Core Tests workflow hardening (2026-12-09)

- Re-fetched exact branch/PR head `43ada36c32c014f14d5681274beea85b8bd47438`. Compared with previously reviewed workflow code head `3b5425756305bf2408eaf1f93de77d3f3f9ec5d9`, the successor changes only `docs/architecture/POLYGLOT_MIGRATION_ROADMAP.md` (+9 lines); the two workflow files are unchanged.
- Reviewed `.github/workflows/rust-core-tests.yml`: checkout and Rust toolchain actions use full commit SHAs; checkout uses `persist-credentials: false`; Rust toolchain is fixed at 1.100.0; all nine Cargo test/build commands use `--locked`.
- Reviewed `.github/workflows/authority-native-artifact-builds.yml`: recursive Ruby YAML validator checks both workflows, with quoted-key and flow-style regression fixtures; all external action references are full lowercase 40-character SHAs.
- Exact-head Rust Core Tests [#48128584664](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48128584664): **success, all nine platform jobs passed**. Exact-head Authority Native Artifact Builds [#48128584830](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48128584830): **success**, validator, four native targets, and VSIX package/archive checks passed. Trusted-main attestation was skipped on the PR event; no release-attestation pass is claimed.
- **Medium inherited trigger-coverage gap:** the artifact workflow's pull-request and main-push filters still include only `core/loco-core/**` and the two workflow files. It omits Cargo/toolchain/`.cargo` inputs outside that directory and extension/package inputs (`src/**`, `resources/**`, package manifests/lockfile, `.vscodeignore`, TypeScript config, README/changelog/licenses) that the PR #140 branch had added. Changes to those inputs can bypass native build/VSIX validation. Reconcile the expanded path filters before integration.
- Declared base branch live head is `5c2c149e5f24d85842315ee63ce4bd36f1e8de94`; PR #199 historical base is `57e7c982fb6f7a192318cb84c3bee8d064cb2217`. Current comparison is 6 ahead / 1 behind and diverged. PR #199 remains draft/open; scoped review comment posted; independent review and deliberate stack ancestry audit remain pending.
- Register row updated from PENDING to SCOPED REVIEW COMPLETE with the trigger-filter finding retained.

### Updated branch-review totals after PR #199 review
- Live inventory remains **203 total branches** including `main`, or **202 non-main feature branches**.
- **All branches reviewed: NO.** **193 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **8 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `fix/authority-action-pin-validation-checkout`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #153 Cargo lockfile stack supersession (2026-12-09)

- Re-fetched exact PR/branch head `1fbbf40d7f5d02f1c12543664bfda77067c3a44e`. Compared with prior reviewed head `823fd21c1ca59579c847720b91e5fa4c00fc6f5f`, only `docs/security/CONTROLLED_WRITE_DESIGN.md` changed (+12 lines); lockfile and workflow source are unchanged.
- Revalidated the 520-line format-v4 `core/loco-core/Cargo.lock` (registry checksums, colocated with the crate manifest) and the native release command `cargo build --locked`. The lockfile blob is byte-identical on current PR #187; the same locked-build command is also present there.
- PR #153 retains the older line-oriented Python action-pin regex. The current PR #187 stack carries the YAML-aware Ruby validator, Rust 1.100.0 pin, full-SHA action references and `persist-credentials: false`. PR #153's exact historical code-head Contract Validation #45595708190, Rust Core Tests #45595708243 and Native Artifact Builds #45595708957 passed, but those runs validate the old source head and do not resolve its current ancestry.
- Current comparison against PR #187 head `5c2c149e5f24d85842315ee63ce4bd36f1e8de94` is 9 ahead / 13 behind, diverged at `e439dd86ae40aed01cf348bc32bc051bef7a74f6`. PR #153 is open/draft and mergeable=false. The lockfile/locked-build content is already present on the newer stack; PR #153 is superseded as an integration candidate. Current-head review comment posted. Do not close/delete until secondary audit confirms no unique content and cleanup is explicitly authorized.
- Register row updated from PENDING to REVIEWED — SUPERSEDED. No independent review approval is present.

### Updated branch-review totals after PR #153 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **192 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **9 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `fix/authority-action-pin-validation-checkout`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #113 platform matrix and PR #185 cleanup remediation (2026-12-09)

- `ci/native-filesystem-platform-matrix` current branch head `480ac803f27096606724b09a6cb49918a32ca53e` rechecked. Compared with code head `6411f55e71497e7484ca368a38f3781106ba024a`, only `docs/security/WINDOWS_NT_FFI_SDK_AUDIT.md` changes (+12 lines). The explicit Ubuntu 22.04/24.04/26.04, Windows 2022/2025 and macOS 15/26 arm64/Intel matrix is unchanged. Rust Core Tests #45354964372 passed all nine jobs; post-merge current source head run #45355382115 also passed. The current branch workflow still uses mutable `@v4` action tags and moving Rust `stable`; later PR #199 hardening is the intended newer stack, not yet reconciled here. The Windows user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` published-contract discrepancy remains unresolved. Current review refresh comment posted to closed/merged PR #113; the PR is merged into its feature parent, not main.
- Follow-up PR #185 (`fix/native-filesystem-fixture-cleanup`) reviewed at exact head `ad5d077fc0b8827c55ea69a29dcb6a0da888e108`. The current branch is two documentation-only commits ahead of workflow-code head `7d2d4e3c117afae0f537757b5c200efa9585fa4e`; current-head Rust Core Tests [#47526693077](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47526693077) passed all nine jobs. The Linux helper correctly distinguishes mountpoint status 0 (mounted), 32 (confirmed unmounted) and other query errors; macOS captures mount output through a checked command substitution; teardown verifies detach before deleting fixture paths/images. The mock regression covers Linux 0/32/1/127 and macOS success/failure. No blocking defect found in this scoped CI-fixture change. Prior inline findings about conditional-query ambiguity are superseded by the helper replacement. PR #185 remains draft/open pending independent native security review and stack integration.
- Ancestry: PR #185 is 9 ahead / 2 behind its declared `test/macos-15-firmlink-matrix` base and diverged at `fac19f4c2aaef0bfd5e570dd3b93ff741760db61`. Its cleanup fix is CI-fixture-only and does not resolve the Windows FFI documentation gap or production authorization boundaries.
- Register rows updated from PENDING to scoped-review statuses. No PR was merged/closed/deleted during this review continuation.

### Updated branch-review totals after PR #113 and PR #185 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **190 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **11 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #143 immutable authority workflow actions (2026-12-09)

- Reviewed exact branch head `b2f839cd8d3a27a324955797de896258f085b3a2`. Its workflow source is unchanged from code head `5385c688eb3abd14a39a61425b56d51de48bbc4d`; the only successor commit is a documentation-only update.
- All **14** external `uses:` references use lowercase 40-character commit SHAs. Both checkout steps set `persist-credentials: false`. Workflow/build/package permissions remain `contents: read`; only the attestation job receives `id-token: write` and `attestations: write`, guarded by a push to `refs/heads/main`.
- Exact workflow-code-head Authority Native Artifact Builds [#47491523164](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47491523164) passed all four native build/stage/upload jobs and VSIX package/archive checks. Trusted-main attestation was skipped on the PR event.
- Current branch head run [#48118319657](https://github.com/Veeresh-11/Loco-Agent/actions/runs/48118319657) ended failure because the macOS arm64 job was cancelled; three other native target jobs passed and package/attestation were skipped. Do not claim current-head CI is green.
- Findings: Rust toolchain action is SHA-pinned but follows moving `stable`; workflow path filters omit expanded Cargo/toolchain/script/extension/package inputs from PR #140; action source/bundled dependencies have not been independently audited; PR-event CI does not validate trusted-main attestation generation/consumer verification. The child #144 validator branch is based on an older PR #143 code head and is 1 ahead / 5 behind the live base; #145 fixes the missing checkout but still needs expanded path filters.
- PR #143 is 6 ahead / 0 behind live parent PR #141 head `171f3c3d4197b463135baf8fd0b018c39a2d3ec5`. Current-head review comment posted. PR remains draft/open, independent approval absent.
- Register row updated from PENDING to SCOPED REVIEW COMPLETE with the CI and supply-chain gates retained.

### Updated branch-review totals after PR #143 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **189 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **12 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #152 Rust compiler pin supersession (2026-12-09)

- Re-fetched PR #152 at exact branch head `b30294c31d0dbae5a81ae946ef3c0f956ed3b836`. Its workflow code head remains `d2a574aaf3446a092c2106a082cbf166ea6c963a`; later commit is documentation-only.
- Re-reviewed the unique workflow change: immutable `dtolnay/rust-toolchain` action receives explicit `toolchain: 1.100.0`. Exact code-head Authority Native Artifact Builds [#45592636656](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45592636656) passed all four native targets, VSIX packaging/archive membership and uploads. Trusted-main attestation was skipped on the PR event.
- No defect found in the isolated compiler-pin line. However, PR #152 is superseded: it is based on old PR #145 head `e439dd86ae40aed01cf348bc32bc051bef7a74f6`, retains the line-oriented action-pin regex instead of the current YAML-aware validator, and does not contain the Cargo.lock / `cargo build --locked` changes. These are preserved in newer PR #187.
- PR #152 current branch comparison against live PR #143 parent is 6 ahead / 5 behind and diverged at `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`. Keep open/draft until secondary audit; do not merge as-is. Current-head review comment posted. No independent approval or trusted-main provenance verification.
- Register row updated from PENDING to REVIEWED — SUPERSEDED.

### Updated branch-review totals after PR #152 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **188 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **13 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #187 reconciled compiler/lock stack (2026-12-09)

- Re-fetched exact branch/PR head `5c2c149e5f24d85842315ee63ce4bd36f1e8de94`. Relative to last validated code head `57e7c982fb6f7a192318cb84c3bee8d064cb2217`, current head is one documentation-only commit (+8 lines in `docs/security/CONTROLLED_WRITE_DESIGN.md`); Cargo.lock and workflow source are unchanged.
- At code head `57e7c98...`, exact-head Contract Validation [#47784625851](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47784625851), Rust Core Tests [#47784625760](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47784625760) (9/9), and Authority Native Artifact Builds [#47784625759](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47784625759) (validator, four native targets, VSIX archive checks) all passed. Trusted-main attestation was skipped on the PR event; no separate workflow run exists for the current documentation-only head.
- Rechecked the colocated 59-package format-v4 Cargo.lock, Rust 1.100.0 compiler pin, `cargo build --locked`, YAML-aware Ruby action validator and full-SHA action refs with `persist-credentials: false`.
- Inherited Rust Core Tests workflow gap remains on this branch: mutable checkout/toolchain tags, default checkout credential persistence, and no `--locked`. Child PR #199 addresses those specific changes and exact-head Rust/native CI passed on its current code head. The native artifact workflow path filters also remain narrower than the broader Cargo/toolchain/script/extension/package input list from PR #140; carry those filters into the current stack.
- Ancestry blocker: PR #187 was based on old PR #145 head `bc774e6ccbc6bb9861e922486feb72972d80af18`; live PR #145 head is `25b3f3c503a1c0cadd39fd034363ab8ae160cdcb`. Current comparison is 11 ahead / 3 behind and diverged; GitHub reports mergeable=false. Child PR #199 compares 6 ahead / 1 behind current #187 and is also diverged. Current-head scoped comment posted. Keep open/draft; no independent approval or trusted-main verification.
- Register row updated from PENDING to SCOPED REVIEW COMPLETE with inherited workflow and ancestry gates retained.

### Updated branch-review totals after PR #187 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **187 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **14 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #14 Rust Core Tests baseline supersession (2026-12-09)

- Re-fetched PR #14 and branch `ci/rust-core-tests` at exact head `3df285889d0cb4215c614fd13bf60d69314bac76`. The unique workflow is a 36-line three-runner Ubuntu/Windows/macOS matrix with read-only `contents`, PR/push path filters, and `cargo test --manifest-path core/loco-core/Cargo.toml`.
- Exact-head Rust Core Tests [#44241636431](https://github.com/Veeresh-11/Loco-Agent/actions/runs/44241636431) passed all three jobs. No defect was found in the narrow baseline workflow; its limitations are mutable `@v4` actions, moving `stable`, default checkout credential persistence, moving `*-latest` runner labels and no explicit native environment diagnostics.
- Supersession verified: compare `ci/native-filesystem-platform-matrix` against `ci/rust-core-tests` is 0 ahead / 394 behind, merge base equals the PR #14 head, and there are no unique changed files. The later nine-runner matrix is a strict descendant/superset. The same supply-chain/reproducibility concerns are addressed in the newer #199 workflow stack, subject to its own remaining trigger-filter and ancestry gates.
- Existing exact-head scoped review comment #6200953728 and COMMENTED review submission are recorded; no independent approval. PR #14 remains open/draft but has no unique active source diff. Do not merge or delete until final secondary audit/retirement decision.
- Register row updated from PENDING to REVIEWED — SUPERSEDED.

### Updated branch-review totals after PR #14 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **186 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **15 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `ci/rust-core-tests`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #115 explicit Ubuntu matrix (2026-12-09)

- Re-fetched branch `ci/ubuntu-version-matrix` at current head `5b981fd4cd91c636dc8a8720ed593b5e2b6671f6`. Compared with merged PR head `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef`, the successor adds only 13 documentation lines to `docs/security/NATIVE_FILESYSTEM_CI_MATRIX.md`; the workflow source is unchanged.
- Exact PR-head Rust Core Tests [#45355327677](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45355327677) passed all nine jobs: Ubuntu 22.04/24.04/26.04, Windows Server 2022/2025, and macOS 15/26 arm64/Intel. All nine job conclusions were success. The Ubuntu jobs passed core tests, real bind-mount boundary, distinct ext4 loop-mount boundary and cleanup.
- The Ubuntu 22.04 hosted runner used kernel 6.8 HWE/Azure, not the distribution's 5.15 GA kernel. The evidence is explicitly scoped to those hosted runner images and does not claim universal Linux kernel/filesystem support.
- PR #115's workflow change was merged into `ci/native-filesystem-platform-matrix`. Current branch comparison against that parent is 1 ahead / 2 behind, merge base `bb4b23e9f8f74e81eb1d89fff7520f1ebc6c49ef`; the only unique delta is the 13-line review addendum. This addendum is not byte-identical in the parent/newer stack, so its review result is preserved here before any future branch retirement.
- No new defect in the scoped runner-matrix/docs change. Current branch refresh comment posted to PR #115; PR #115 remains closed/merged into its feature parent, not main.

### Updated branch-review totals after PR #115 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **185 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **16 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `ci/rust-core-tests`, `ci/ubuntu-version-matrix`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #154 VSIX package boundary (2026-12-09)

- Re-fetched current PR/branch head `e55f4ccb47b6d9ec08816f28d8f455fd6ee8a19c`. Compared with validated workflow code head `dcb4993530424ee4c828cde7fd6bcf49eaa59643`, the two later commits are documentation-only.
- Exact code-head Authority Native Artifact Builds [#45848679359](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45848679359) passed immutable-action validation, all four native builds/uploads, VSIX packaging, native executable membership checks, compiled entrypoint/manifest checks, UUID package resolution/execution, negative source/test/map assertions and artifact upload. Trusted-main attestation was skipped on the PR event; no release provenance pass is claimed.
- **New medium package-boundary finding from the actual VSIX log:** the package includes `contracts/` (20 files), `docs/` (25 files, 265.83 KB), and `scripts/` (4 files). These are contract schemas/examples, security/architecture documentation and development/native probe scripts; they are not runtime extension code. Current `.vscodeignore` and archive negative assertions do not exclude/reject them. Unless this distribution is intentional, add root-scoped exclusions and archive assertions while preserving intentionally shipped root user documentation. This is package scope/bloat and internal-document distribution, not evidence of secret exposure.
- **Medium CI trigger gap:** native artifact workflow path filters cover only `core/loco-core/**` and the workflow itself. They omit `.vscodeignore`, `package.json`, package lock, `src/**`, `resources/**` and other extension package inputs. A package-boundary/runtime-only change can bypass the VSIX assertions. Carry forward the broader PR #140 path filters.
- Ancestry: PR #154 is 13 ahead / 3 behind live PR #153 head `1fbbf40d7f5d02f1c12543664bfda77067c3a44e`, diverged at `33ca68877f087fded146f814c33dc56ded80a550`; GitHub reports mergeable=false. The chain retains the older line-oriented action validator rather than current YAML-aware validator #145/#187. Keep draft/open pending package exclusions/assertions, path triggers, current-stack reconciliation, #155 dependency audit, independent package review and trusted-main provenance/signing.
- Current-head review comment #7545562220 posted. Register row updated from PENDING to SCOPED REVIEW COMPLETE with findings and ancestry gates retained.

### Updated branch-review totals after PR #154 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **184 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **17 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `ci/rust-core-tests`, `ci/ubuntu-version-matrix`, `ci/vsix-package-boundary`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — unmatched branch `design/authority-approval-issue-consume-contract` (2026-12-09)

- Exact branch head `25c15b442f1afa2994caed2039b7735a5cff9bfa` has no associated PR record. Its first-parent unique delta is one commit (`test(security): cover C1 controls and Unicode path parity`) changing only `src/__tests__/rustSidecarClient.test.ts` (+3/-1).
- The new test adds U+009F (a C1 control) to the rejected portable-path cases and corrects the accepted Unicode long-s filename fixture's fake acknowledgement expectation from 0 to 17 bytes. The fake child returns a fixed 17-byte acknowledgement; this expectation tests the client protocol result rather than computing the encoded path's byte length.
- Production client source is unchanged in this commit. Its existing `hasForbiddenPathCharacter` rejects code points U+0000–U+001F and U+007F–U+009F, so U+009F is rejected before the request is sent; the Unicode long-s character is not in the forbidden range and remains accepted. No production authorization or filesystem behavior changes.
- No Actions run was found for this branch/head, so the test-only delta has **no exact-head CI validation**. The current TypeScript workflow would run for the changed `src/**/*.ts` path if the commit were submitted through a PR; it is not a green test claim.
- The branch is 497 ahead / 124 behind main and diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`; its first parent is `fd33d945d832b89e5954dee8358dda3b7718cae0`. Preserve this unmatched commit for later stack mapping; do not create a PR against main or merge it without identifying the correct parent/consumer stack.
- Scoped source review complete for the unique test-only delta; no blocking defect found. CI and integration ancestry remain pending. Register row updated from PENDING; no PR created.

### Updated branch-review totals after unmatched branch review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **183 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **18 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `ci/rust-core-tests`, `ci/ubuntu-version-matrix`, `ci/vsix-package-boundary`, `design/authority-approval-issue-consume-contract`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #132 authority workspace protocol v2 design (2026-12-09)

- Re-fetched exact branch/PR head `b693065618e5f308c8f2c6d3dfcd7b22e546ecae`. Compared with previously reviewed head `a5e3cc4ffd3342bf71bb1ca9e8a1bfc4a2293a22`, the successor adds 20 documentation lines recording prior review findings; it does not resolve the contract blockers.
- Reopened downstream Rust v2 DTO/handler and TypeScript client. Four blocking mismatches remain: (1) malformed frame/UTF-8/JSON, strict DTO and some session errors terminate the sidecar while operation denials may emit correlated typed error frames; define terminal vs recoverable behavior and request-ID correlation after validation; (2) server advertises a static set of all four capabilities while the TypeScript client requires all four, so capability negotiation is all-or-nothing and not conditioned on platform primitive availability; (3) byte-level field constraints and terminal/recoverable version/message-type combinations are not fully specified; (4) capture acknowledgement is transport telemetry only and future approval must use a fresh Rust-owned capture bound internally to the exact action.
- Additional explicit resource-bound finding: current Rust `is_safe_portable_relative_path` and TypeScript `isSafePortableRelativePath` have no explicit UTF-8 byte-length cap for `relativePath`; only the 12 MiB frame cap indirectly limits it. Specify a smaller path-byte maximum and shared multibyte/C1 regression fixtures.
- The proposal correctly preserves untrusted root selection, unauthenticated parent, no writes/patches/commands, no human-approval claim and no execution token. Keep those restrictions.
- Ancestry: historical base `dc4bb925f8a0c86c3fb30c502144debc333bfc90`; live parent branch head `f7693d3739db00de7784e7415d2e68ef71decfe1`; current compare 3 ahead / 17 behind and diverged. Documentation-only branch; no workflow run or runtime CI pass. Current-head review comment #7545622187 posted.
- Register row updated from PENDING to SCOPED DESIGN REVIEW COMPLETE with blockers retained. PR #132 remains draft/open; no independent approval.

### Updated branch-review totals after PR #132 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **182 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **19 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `ci/rust-core-tests`, `ci/ubuntu-version-matrix`, `ci/vsix-package-boundary`, `design/authority-approval-issue-consume-contract`, `design/authority-workspace-protocol-v1`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #198 runtime security-decision freshness design (2026-12-09)

- Re-fetched exact branch/PR head `76a4e512fb489b2e53abbe49ee6fb7fd3a985e00` and the complete one-file design document (`docs/security/RUNTIME_SECURITY_DECISION_FRESHNESS_V1.md`, 291 added lines). Exact-head scoped review comment #7544934369 is already recorded.
- The four blocking design decisions remain unresolved:
  1. **Process epoch/session binding:** define the exact wire location (hello, response, or both), entropy/encoding, lifetime/rotation, parent pinning to the active child generation, and rejection of late responses from replaced children.
  2. **UTC vs monotonic semantics:** choose one coherent model. Under process-epoch freshness, Rust's monotonic deadline is authoritative and UTC is display/audit-only; otherwise a persistent rollback-resistant time source needs separate threat-model/recovery review. Do not use UTC string comparisons as authorization predicates.
  3. **One-shot/replay ownership:** freshness fields and duplicate request IDs do not make a decision single-use. Rust-owned state must define consumption/invalidation on use, revoke, session termination and restart before any privileged consumer exists.
  4. **Shared decision/challenge deadline:** derive both from one Rust-owned monotonic instant and approved policy duration; challenge expiry must not exceed decision expiry.
- Positive scope remains: the design identifies the live handler/client's five-field response and unused v1 timestamp DTO correctly; does not invent a TTL/time-trust model; keeps `allow` policy-only; rejects proposal timestamps as authority time; requires versioned fail-closed rollout; and introduces no human authentication or execution authority.
- Current live parent branch `integration/security-decision-contract-resolved` is `1f59c981e6db79f1128f860338f1a4d0a8e6d434`; PR #198 is 10 ahead / 15 behind and diverged at `5120d7de0354537ae329b0b4645160fdb18e9d9d`. GitHub's declared-base mergeable=true is not live-parent alignment. Documentation-only; no functional CI claimed. No formal review submissions, inline threads or independent policy-owner/security approval.
- Register row updated from PENDING to SCOPED DESIGN REVIEW COMPLETE. Keep PR #198 draft/open; do not choose TTL/time trust or wire timestamp DTOs into the live handler until policy-owner decisions and independent review close the blockers.

### Updated branch-review totals after PR #198 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **181 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **20 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `ci/rust-core-tests`, `ci/ubuntu-version-matrix`, `ci/vsix-package-boundary`, `design/authority-approval-issue-consume-contract`, `design/authority-workspace-protocol-v1`, `design/runtime-security-decision-freshness-v1`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


## Branch review continuation — PR #6 consolidated feature stack (2026-12-09)

- Re-fetched PR #6 exact head `f52649e2a0338193b69bb493fa4bd2fc0c5853c3`. Compared with prior reviewed head `8f882fba2b9fcbc673a5f358cfb2fb4c2e56fc4a`, 13 commits change six paths: `SAFE_PATCH_WORKFLOW.md`, streaming tests, `locoAgent.ts`, `patchManager.ts`, `extension.ts`, and `streaming.ts`.
- **New blocking compile defect:** `src/core/locoAgent.ts` contains literal backslash and `n` characters after `let response = '';` (`let response = '';\\n      let responseBytes = 0;`). These are actual source characters, not a newline, and make the TypeScript invalid. No exact-head Actions run exists to catch it.
- **Additional bounded-resource gap:** `MAX_STREAMED_HISTORY_BYTES = 2 MiB` and `responseBytes` are declared but unused. `askStream` still appends every chunk to a response string and stores the full output in history. The provider parser's 8 MiB cap does not enforce the documented 2 MiB history cap. Add enforcement before append/history storage and exact-boundary/one-over tests.
- Positive remediation retained: `streaming.ts` has 64 KiB line, 256 KiB event, 8 MiB total and 500-byte error-detail caps, cancelling the reader on parser/size/callback failures; `extension.ts` uses a retained file handle and 2 MiB + 1 bounded proposed-file read with metadata checks.
- **Patch-write fail-closed state is preserved:** `PatchManager` has `TYPESCRIPT_PATCH_WRITES_ENABLED = false` and returns before write/restore operations. Keep this disabled. The path-based TOCTOU and unbounded read implementation remains behind the gate and is not safe to enable until a Rust-authoritative handle-relative identity-checked commit API is independently reviewed.
- No exact-head Actions run found for `f52649e2...`; old Node 20/22 results on `7ce37bbc...` are historical. Retrieval evaluation remains a five-case smoke seed, and VS Code Extension Development Host smoke test remains pending.
- PR #6 is 62 ahead / 127 behind main, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`; GitHub reports mergeable=false. Current-head scoped review comment #7545677450 posted. Keep open/unmerged pending syntax fix, 2 MiB history enforcement, exact-head CI, independent review and final stack reconciliation.
- Register row updated from PENDING to REVIEWED — BLOCKED. No merge/close/delete action; no privileged write capability enabled.

### Updated branch-review totals after PR #6 review
- Live inventory: **203 total branches** including `main`; **202 non-main feature branches**.
- **All branches reviewed: NO.** **180 branches remain pending** exact-current-head branch review; **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`); **21 branches have scoped exact-head reviews recorded** (`architecture/polyglot-foundation`, `architecture/action-contracts`, `ci/automated-quality-gates`, `ci/enforce-immutable-authority-action-pins`, `ci/harden-rust-core-tests-workflow`, `ci/lock-authority-cargo-dependencies`, `ci/native-filesystem-platform-matrix`, `ci/pin-authority-workflow-actions`, `ci/pin-rust-toolchain-version`, `ci/pin-rust-toolchain-version-reconciled`, `ci/rust-core-tests`, `ci/ubuntu-version-matrix`, `ci/vsix-package-boundary`, `consolidation/validated-feature-stack`, `design/authority-approval-issue-consume-contract`, `design/authority-workspace-protocol-v1`, `design/runtime-security-decision-freshness-v1`, `fix/authority-action-pin-validation-checkout`, `fix/native-filesystem-fixture-cleanup`, `fix/snapshot-pre-acquisition-freshness`, `integration/v21-approval-snapshot-freshness`). Review progress is not independent approval or security acceptance.


### PR #201 live-base ancestry verification — 2026-12-09
- Re-fetched live base branch `impl/authority-approval-protocol-v21`: head remains `17a34db9cf961337f7c7a59a3aed9c637ea9aa6e`, matching PR #201's declared base SHA.
- Current PR #201 branch head `99e595db09383f78f131c5deb30b024036aa3cae` compares **135 ahead / 0 behind** with that live base; merge base equals the base SHA. The three-way integration commit retains the exact reviewed PR #200, PR #190 and PR #193 heads as parents. GitHub reports mergeable=true.
- This resolves the live-base ancestry drift for PR #201; it does not replace the independent security review, formal approval, or final resolved-tree audit. PR #201 remains draft/open and unmerged.

 
## Branch review continuation — PR #52 / #53 Windows snapshot path (2026-12-10)

### Live repository inventory
- Repository default branch: `main`.
- Live branch search returned at least 200 branches across the first two pages (100 + 100); the second page reports a further cursor `MjAw`, so the inventory is **not complete** in this pass. Do not reuse the historical 203-branch count as the current total.
- **All branches reviewed: NO.** A current total and pending count are deliberately not asserted until pagination is completed and each non-main branch is reconciled by exact head SHA.
- The existing branch-review register remains the correct place for the exhaustive census; enumerate all remaining pages before changing totals. Branch enumeration is not code review.

### PR #52 — Windows trusted-root/directory prototype
- Current PR head: `d77b48800b533928e0af8507341dcb25af907974`; its source and workflow blobs match the implementation previously reviewed at source head `4147eddd19641e8bfa5843db61f22fd6ef9eecfa` / source blob `8d25d5e3d398f6f5179ed56a92f08df5a173e3b7`.
- Current exact-head review refresh confirmed the root is opened and retained by volume-GUID handle; NTFS is checked from the handle; descendant components are opened relative to retained parent handles with `NtCreateFile`/`OBJ_DONT_REPARSE`, followed by reparse/directory/volume checks; descendant handles deny delete sharing.
- The current source still uses hand-written `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK` and `NtCreateFile` declarations without branch-local x64 layout assertions/architecture guard. It still does not inspect `IO_STATUS_BLOCK.Status` or `Information`; it still uses the legacy 64-bit file-index identity in this prototype. The module remains directory-only and is not a snapshot adapter.
- The PR body records exact-head Rust Core Tests run #48247971424 and Contract Validation #48247971362 as passed for the reviewed source head. The latest current PR head advanced later; the body does not establish that those CI workflows ran on the latest documentation head. No formal independent review submission or inline review thread is present.
- Live parent comparison is diverged: 35 ahead / 2 behind against the latest live PR #51 parent branch; the earlier compare against the prior parent is stale. Keep open/draft; require parent reconciliation and independent ABI/FFI review before integration.

### PR #53 — Windows bounded snapshot adapter (next review)
- Current PR head: `551d571f649219604da61959e5b44c9a45485251`; patch changes the Rust Windows adapter, Rust Core Tests workflow and Windows security documentation.
- The patch adds an x86_64 compile gate; compile-time size/alignment/offset assertions for handwritten Windows structures; `FILE_ID_INFO` 128-bit identity and invalid sentinel rejection; handle-bound NTFS checks; `NtCreateFile`/IOSB success validation requiring `FILE_OPENED`; bounded cap+1 reads; regular-file/reparse/hard-link checks; exact-length checks; before/after metadata checks; and secondary-NTFS VHDX mount-point tests.
- The latest workflow cleanup correction (commit `8bf1c0310ff2107787f821b4bc23023bd29cbf50`, review note `532427d14a08a486234c5a3fcac1488df980f80d`) classifies `mountvol` outcomes and preserves fixtures on nonzero exit, stderr, unknown output or failed absence verification. The previous cleanup logic had a fail-open inspection-failure path; the corrected branch must be exercised by exact-head Windows CI before acceptance.
- Exact-head workflow lookup for `551d571f649219604da61959e5b44c9a45485251` returned no runs; combined status returned no contexts. Do not claim CI green. Prior successful runs apply only to earlier heads.
- PR #53 has no formal submitted reviews or inline review threads. The previous review comments document the cleanup finding and static remediation; independent Windows-native review remains absent.
- Live parent comparison against PR #52's current head `4147eddd19641e8bfa5843db61f22fd6ef9eecfa` is **63 ahead / 23 behind**, diverged at `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`; compare against main is also diverged (**189 ahead / 129 behind**). GitHub reports the PR non-mergeable. A Git-enabled unique-commit and resolved-tree audit is required; do not rebase or merge from these counts alone.
- Remaining security gates: exact-head Rust Core Tests and Contract Validation (including the Windows VHDX cleanup path); support-policy decision for user-mode `NtCreateFile`/`OBJ_DONT_REPARSE`; independent native ABI/FFI review; review of before/after metadata limitations (not an atomic snapshot guarantee); parent/main ancestry reconciliation. Keep PR #53 draft/open and Windows capture disabled.

### Review progress and next action
- PR #52 exact-current-source review is refreshed; PR #53 current patch has been reviewed at metadata/diff/workflow level, with the previously reported fixture-cleanup fail-open issue checked against its remediation commit. Current-head CI is absent, so PR #53 remains **reviewed with validation blocked**, not accepted.
- **All branches reviewed: NO.** The live branch listing is still paginating; the tracker must not mark every branch complete based on PR-focused reviews.
- Next execution: finish branch pagination and add exact current-head records; then obtain exact-head validation for PR #53, review its full current Rust source and PowerShell workflow at SHA `551d571...`, and reconcile its diverged ancestry. Do not merge/close PRs or delete branches before the planned secondary audit.
- No PR state, branch ref, production code or privileged capability was changed in this pass.


### PR #53 exact-head review checkpoint — 2026-12-10
- Re-fetched the live PR #53 at head `551d571f649219604da61959e5b44c9a45485251`. Current Rust source blob: `8f2036c0ced772d4748ea3ab7869d301dd8364d5` (1,380 lines); workflow blob: `c2be67e7d5bfca73076071cfda4b4b96bbc875af`.
- Scoped source review confirms the x86_64-only gate and local ABI assertions; full 128-bit FILE_ID_INFO with sentinel rejection; handle-bound NTFS admission; handle-relative directory/final-file opens; NTSTATUS + IOSB disposition validation; regular-file/reparse/hard-link rejection; `take(limit + 1)` bounded capture; overflow/exact-length checks; before/after metadata comparison; and shared snapshot payload validation.
- Workflow review confirms secondary-NTFS VHDX preparation, selected-mounted-root and cross-volume tests, fail-closed mount-state classification, detach check, authoritative post-detach absence check and guarded deletion. This is static verification, not a hosted Windows run.
- Exact-head pull_request workflow lookup returned no runs and combined commit status has no contexts. Exact-head Rust Core Tests and Contract Validation are **unverified**; older CI is not attributed to this SHA.
- Formal review submissions: 0; inline threads: 0; independent Windows-native review absent. The user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` scope decision and before/after metadata atomicity limitation remain acceptance gates.
- PR #53 remains open/draft. Its live parent comparison is still diverged and GitHub reports non-mergeable; use a Git-enabled unique-commit/resolved-tree audit before any reconciliation. Windows capture remains disabled.
- No PR state, branch history or production code changed. The exhaustive branch census remains incomplete: current branch search returned 100 + 100 entries and a further cursor; **All branches reviewed: NO**. Do not assert a current total or pending count until remaining pagination is completed and exact-head review rows reconciled.


## Branch census and next code-review checkpoint — 2026-12-10

### Complete live branch inventory
- Completed branch-search pagination on the live repository: **203 branches total**, including `main`; **202 non-main branches**.
- Pagination returned 100 + 100 + 3 entries, followed by a null cursor. This is a complete name inventory at the time of this check.
- **All branches reviewed: NO.**
- Branch-review register reconciliation: **23 branches have scoped exact-head reviews recorded**, **1 branch is partially reviewed** (`build/authority-native-artifact-matrix`), and **178 non-main branches remain pending** exact-current-head review. Arithmetic: 202 = 23 + 1 + 178.
- The 23 reviewed set consists of the previously recorded 21 scoped-review branches plus `security/windows-bounded-file-snapshot` (PR #53 current-source review) and `test/macos-diagnostic-c-record-fixtures` (PR #176 current-head review). A scoped review with findings counts as reviewed, not accepted. No independent approval is implied.
- The inventory is complete by branch name; per-branch exact-head SHA reconciliation remains necessary before declaring a branch reviewed. The list of branch names is retained in the review inventory from this audit; do not mark the 178 pending branches complete merely because they have associated PRs.

### Next code review — PR #176 macOS diagnostic bulk-record parser fixtures
- Re-fetched PR #176 current head: `52742a9fc61144b6a5356a632a02292cad39a111`; source blob `ed64be79325578299dc1b6e391206c1ef4e3f21e`; synthetic fixture blob `1cd43765ef6f0595499111eaa51bfa2305b27601`; workflow blob `3d4def04b73176593fe191e3ee748119a91146fb`.
- Scoped review confirmed the diagnostic parser checks record/header bounds, checked reference arithmetic, negative/extreme offsets, four-byte attribute-reference/payload alignment, required returned attributes, per-entry errors, exact NUL termination, absolute no-firmlink path, name/path payload overlap, returned-flags semantics and cursor bounds. The TypeScript proposal-ID validator uses explicit ASCII code-unit validation and rejects trailing LF/CR/U+2028/U+2029. The workflow compiles and executes the C fixture harness with `clang -Wall -Wextra -Werror`.
- **Blocking finding 1 — outer bulk-record framing:** `dump_bulk_records()` checks minimum length and remaining-buffer bounds but does not enforce the XNU 8-byte outer record framing rule: record starts must be 8-byte aligned and non-final record lengths must be 8-byte aligned. Four-byte attrreference alignment does not satisfy this separate framing rule.
- **Blocking finding 2 — fixture builder mismatch:** `make_fixture()` aligns the path payload to four bytes but leaves `f.length` unrounded. Concatenated-record tests therefore treat unaligned non-final records as valid. Pad ordinary fixtures to 8-byte record boundaries, keeping padding outside referenced payloads; test invalid unaligned starts and non-final lengths, plus the permitted unpadded final-record case.
- The sibling PR #107 contains the corresponding boundary predicate and fixture approach (`cursor % 8 == 0 && (is_last || record_len % 8 == 0)`); port/adapt that behavior rather than inventing a divergent rule.
- Exact-head Actions lookup for `52742a9...` returned no pull_request runs; combined status returned no contexts. Historical successful Rust/TypeScript runs cited in the PR body apply to earlier heads and are not current-head validation.
- Current PR #176 is 28 ahead / 0 behind its declared base `53d9285c...`, but 28 ahead / 3 behind the live PR #175 head `8e27b53a...`, diverged at the declared base. GitHub reports mergeable=false. Do not merge/rebase/retarget until a Git-enabled unique-commit and resolved-tree audit reconciles the three parent commits.
- The current-head review findings are recorded in PR #176 inline comments #4871747504 and #4871747528. Both threads remain unresolved. PR #176 stays draft/open; diagnostic-only scope, issue #74 and independent native security review remain open.

### Status and next action
- PR #176: **SCOPED REVIEW COMPLETE — BLOCKED BY 8-BYTE RECORD-FRAMING FINDINGS AND CURRENT-HEAD CI**.
- Branch `test/macos-diagnostic-c-record-fixtures`: reviewed at exact current head, with two unresolved blocking findings; do not count as accepted.
- Next execution: correct the parser's outer framing validation and fixture padding/boundary cases; run the exact-head Rust Core Tests and TypeScript CI; inspect the macOS strict-compile/harness logs; then reconcile the branch against live PR #175 in a Git-enabled resolved-tree audit.
- Branch census: **203 total / 202 non-main; 23 scoped-reviewed / 1 partially reviewed / 178 pending; All branches reviewed: NO**.
- No code, branch ref, PR state or privileged capability was changed during this review pass.


### PR #176 — 8-byte bulk-record framing implementation checkpoint — 2026-12-10
- Re-fetched live PR #176 before editing. Starting head was `52742a9fc61144b6a5356a632a02292cad39a111`; both previously recorded blocking findings were still present.
- Implemented the parser guard in `scripts/macos-firmlink-record-probe.c`: `bulk_record_boundary_valid(cursor, record_len, is_last)` requires an 8-byte-aligned record start and an 8-byte-aligned length for every non-final record; the final record may omit trailing padding. `dump_bulk_records()` rejects invalid framing before calling `dump_record()`.
- Updated `scripts/macos-firmlink-record-probe-tests.c`: fixture payload offsets remain 4-byte aligned, but the declared/allocation length is rounded to 8 bytes so padding stays outside both attrreference payloads. Added predicate tests for aligned and unaligned starts/non-final lengths, a valid unpadded final-record case, and a malformed unaligned non-final-length case.
- Verified the changed source and test files on the live PR branch. Source blob: `1a55daa0aedda168955f4e4914cd816d10683a98`; test blob: `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`. Branch head after implementation: `6e652253ac6d90c788c547f953d2761e0893dc6e`; subsequent diagnostic-newline cleanup commit: `3f27bd0a2b6b0a68f20d45952f1777f8cfafc0c1` (source blob unchanged).
- PR #176 received follow-up implementation comment #7585267348. The two original inline threads remain unresolved pending CI and follow-up confirmation; PR remains draft/open and mergeable=false. No merge, rebase, retarget, close or branch deletion was performed.
- Exact-head Actions lookup for both `push` and `pull_request` events returned no workflow runs; combined commit status returned no contexts. Therefore Rust Core Tests, TypeScript CI and macOS strict C compile/fixture execution are **pending/unverified** for the new head. Historical successful runs in the PR body do not validate this head.
- **Disposition:** source-level remediation committed; acceptance remains blocked pending exact-head CI (including macOS `clang -Wall -Wextra -Werror` and all framing fixtures), review-thread confirmation, and independent native security review. Issue #74 and the broader firmlink evidence gates remain open.

### Branch review register — refreshed after PR #176 implementation
- Complete live branch-name pagination remains **203 total / 202 non-main** (100 + 100 + 3; final cursor exhausted).
- **All branches reviewed: NO.** Register remains **23 scoped-reviewed / 1 partially reviewed / 178 pending** exact-current-head review. The PR #176 branch remains one of the 23 scoped-reviewed branches; this code correction does not convert any of the 178 pending branches into reviewed branches.
- Branch names are fully inventoried, but exact-head SHA reconciliation and scoped review for the 178 pending branches remain outstanding. Do not merge or delete branches before the planned secondary audit.
- **Next execution:** obtain and inspect exact-head Rust Core Tests and TypeScript CI results for the new PR #176 head; if no runs are created, determine the repository's authorized CI trigger path before claiming validation. Then confirm the two framing findings are resolved and proceed to the next pending branch/PR review.


- Final branch-head verification after the implementation note: PR #176 head is now `e2c45cacebe44dc0537186aa281aeb4dd643d2e9`; source blob is `3a42111932ef917a0aac2c792c7d1d1cbc99bc45` and fixture-test blob remains `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`. The framing diagnostic newline escape was normalized in commit `e2c45cacebe44dc0537186aa281aeb4dd643d2e9`. Rechecked exact-head `push` and `pull_request` workflow runs and combined status: all returned empty, so CI remains unverified.


### Parent PR #175 — current-head review refresh — 2026-12-10
- Re-fetched PR #175 at head `8e27b53a034ff23e897b294ff888eef5a9330894`; it remains open/draft and GitHub reports mergeable=false.
- Reviewed the complete current PR patch and the current parser source. Its parser source blob `1a90803f6a5a0b4df6441f347d59a7c6bfa6a649` is byte-identical to the source blob at the previously validated code commit `53d9285c7b1410431c095b786f9e1434473ef6c9`. The later current-head difference is documentation-only in `docs/security/MACOS_FIRMLINK_EVIDENCE.md`; the PR's existing exact-code-head Rust Core Tests run #46455375665 remains applicable to that unchanged C source, but is not represented as a new workflow run for current PR head.
- Current-head workflow lookup and combined status for #175 returned no runs/contexts. No new source-level blocker was found in this refresh. Existing gates remain: independent native security review, issue #74/authoritative firmlink semantics, and ancestry reconciliation before integration.
- PR #175 and PR #176 are diverged; current compare from PR #176 branch to PR #175 branch reports PR #175's side 3 commits ahead and PR #176's side 33 commits ahead of their common base. Do not merge/rebase/retarget without Git-enabled unique-commit and resolved-tree review.
- **Next review queue:** after exact-head CI for PR #176 is available, continue with the next pending branch in the priority order; do not treat the current PR-focused review set as completion of the remaining 178 pending branches.


- CI trigger-path check: the PR #176 base branch contains `.github/workflows/rust-core-tests.yml` with a `pull_request` path filter that includes `scripts/macos-*.c`; PR #176 changes both matching C files and the workflow itself. The configured path filter therefore appears eligible, but GitHub returned no run for the exact head and this connector exposes no workflow-dispatch action for this workflow. Do not treat the missing run as a pass; CI remains a hard acceptance gate requiring an authorized trigger and exact-head log inspection.

## Continuation — PR #173, PR #176 and canonical tracker review — 2026-12-10

### PR #173 — nested System/Library mapping test
- Re-fetched PR #173 at current head `a464b84c21fba92fe4707281848392a4416ea105`. The current Rust source blob `35e77ebd55ba168b2d0b778423cecc9fac63d39c` is identical to reviewed code head `9e36e45b46f4becf4e84fb18d3a465ce84a26257`; the latest head change is documentation-only.
- Exact code-head Rust Core Tests #46566005736 passed Ubuntu/Windows/macOS; Contract Validation #46566005741 passed. No new workflow run/status exists for the docs-inclusive head; record the code-head distinction.
- Test claim remains narrow: OS-map-driven `/System/Library/` entries are compared to the no-firmlink Data-volume path and direct `preflight_entry_path` rejection. It does not exercise the later `capture()` open/read path and does not prove no-open/no-read.
- Live parent comparison is 7 ahead / 9 behind, diverged at `a52d5b64929c10c3596b45db38ca902ac8f88ecc`; GitHub reports mergeable=false. F-10, issue #74 and independent native security review remain blockers. PR stays draft/open.

### PR #176 — framing fix and validation status
- Branch head `e2c45cacebe44dc0537186aa281aeb4dd643d2e9`; source blob `3a42111932ef917a0aac2c792c7d1d1cbc99bc45`; fixture blob `f786bf487bcb69e961a3b5d2efb5d766e4fa561e`.
- Implemented 8-byte record-start alignment and non-final record-length alignment, while allowing an unpadded final record. Synthetic fixture lengths are padded to 8 bytes outside referenced payloads; tests cover unaligned starts/non-final lengths and the final-record exception.
- Exact-head Rust Core Tests and TypeScript CI lookups plus combined status are empty. The workflow path filter includes the changed C files, but no run was created; macOS strict clang compilation and fixture execution are unverified. Original inline review threads remain unresolved pending confirmation.
- Compared with live PR #175: 33 ahead / 3 behind, diverged at `53d9285c7b1410431c095b786f9e1434473ef6c9`; GitHub reports non-mergeable. PR #176 remains draft/open. PR #175 itself still lacks the framing correction; do not infer the fix is inherited across this diverged stack.

### PR #172 — tracker migration review
- Reviewed PR #172's README and new `docs/PROJECT_PROGRESS_TRACKER.md`. The README corrections are appropriate: remove the unsupported production-ready statement and state that automatic patch application remains gated.
- Main currently contains and actively updates `docs/PROJECT_ROADMAP.md`; PR #172 introduces a second file that declares itself canonical and changes the README link to that file. **Canonical tracker migration remains unresolved:** select one source of truth and explicitly deprecate/redirect/reconcile the other before integration.
- PR #172's latest branch head after the tracker refresh is `a9ef994b554098e924008d7ab9929ca0efbed164`. Compare against main at `04fcc9efd378e7af05bad4b696b3d4205af277ff` was 426 ahead / 130 behind, diverged at `b402ac9f9c846418112f25f26225f355c236354b`; GitHub reports mergeable=false. Exact-head Actions/status are empty; independent review is absent. A scoped documentation review comment #7585400860 records the migration/history blockers.
- PR #172 remains open; no merge, rebase or close until the tracker path decision and Git-enabled unique-commit/resolved-tree audit are complete.

### Branch inventory and coding-review register
- Fresh branch pagination: 100 + 100 + 3 + 0 = **203 unique live branch names**.
- The PR #172 tracker contains 275 branch-row occurrences representing **203 unique names**; compared with the live branch set, **0 names are missing and 0 are stale**. The 72 repeated occurrences are retained historical snapshots, not extra branches.
- Existing Coding Review rows were refreshed in place for `test/macos-nested-system-data-mappings` and `test/macos-diagnostic-c-record-fixtures`; no duplicate branch rows were added.
- **All branches reviewed: NO.** Inventory/register name coverage does not establish exact-current-head source review, unique-commit ancestry/resolved-tree review, exact-head CI applicability, independent security review or safe disposition for every branch.
- The older `23 scoped-reviewed / 1 partial / 178 pending` tally in the previous roadmap checkpoint is not reconciled with the newer 203-name Coding Review register and must not be repeated as a current review-progress count. Preserve the definitive status **All branches reviewed: NO** until the active register's per-branch review states are normalized by current SHA.

### Next execution
1. Obtain authorized exact-head Rust Core Tests for PR #176 and inspect macOS strict clang/harness output; confirm both framing findings and review threads are resolved.
2. Keep PR #175 blocked until its own source includes the framing guard or the resolved-tree audit proves the fix is inherited.
3. Resolve PR #172's canonical tracker-path migration and complete the Git-enabled 426/130 history/resolved-tree audit before any integration.
4. Continue the next pending branch in the 203-row Coding Review register, refreshing its exact head, unique diff, ancestry, applicable CI and review disposition. **All branches reviewed: NO.**
5. Do not merge/close PRs or delete branches before the final secondary audit.

## Continuation — PR #200 v2.1 registration lifecycle and fail-stop review — 2026-12-10

### PR #200 — Rust registration lifecycle review
- Reviewed the integrated v2.1 handler, workspace registry, approval store and subprocess tests on `integration/v21-parser-registration-lifecycle`.
- Confirmed Rust mints a process-local registration generation separately from the opaque wire handle; v2.1 issue/consume resolve the live generation from the registry and the store checks its digest. Revoke invalidates registration-bound challenges before removing the adapter and retains the adapter on storage failure. EOF and graceful shutdown invalidate registration-bound challenges before dropping the registry/store.
- Existing tests cover same-root re-registration, old-generation challenge rejection, revocation, legacy-consumer separation, EOF/shutdown cleanup and storage-delete rollback. No new defect was found in this scoped Rust lifecycle review.
- Separate known gate remains: `ApprovalStore::issue_inner` and `consume_inner` sample clocks before SQLite `BEGIN IMMEDIATE`; lock wait is not included in freshness/TTL sampling. PR #201's post-lock clock correction is not integrated in this candidate.

### PR #200 — TypeScript child termination/restart race
- Current-head review found that the unsolicited-frame fix could still spawn a replacement before the previous child had exited. `fail()` fire-and-forgot termination, `terminate()` cleared the child reference while awaiting exit, and `start()` did not wait for that termination.
- Source fix `a4ebc1b370e22b9685d2271692ff9b23b4b68227` adds a shared termination promise; `start()` awaits it and rechecks after restart backoff. If the previous child cannot be confirmed exited after SIGKILL, restart is permanently blocked. Lint fix `b2d70395ed214773c562471ecec026686ee01cfb` uses a `const` promise binding.
- Regression test commits: delayed-exit test `bdda73544adf9730668836276d50b033e155b1a0`; newline fixture correction `853e752d65153f76b51ccb3cac7abae57a59278c`; async termination assertion correction `598c082e90e2c3e799e92bd3ae9885fb823d70e6`.
- TypeScript CI #48543299096 on `598c082...`: compile and Jest passed 47/47 on Node 20/22, but lint failed on `prefer-const`. Fixed in `b2d7039...`; exact-head TypeScript CI for `b2d7039...` has not yet been returned. Earlier TypeScript runs #48543042727 and #48543127523 failed on superseded test revisions; do not claim a pass.
- Rust Core Tests #48242667210 (9/9) and Contract Validation #48242667031 passed on `e86fc8d...`; all six relevant Rust source/test blobs remain identical. Those results do not validate the later TypeScript changes.

### Tracker and branch review status
- Updated the canonical Coding Review row for `integration/v21-parser-registration-lifecycle` in `docs/PROJECT_PROGRESS_TRACKER.md` on the tracker branch; latest tracker commit `aff998e37fea313802e41df06ad586afc4c30926`, blob `2b016e047c1c1d93cdd032f4bd5e92f9a0deec83`.
- The tracker migration issue in PR #172 remains open: main's `docs/PROJECT_ROADMAP.md` and PR #172's `docs/PROJECT_PROGRESS_TRACKER.md` still compete as canonical paths. PR #172 remains diverged/non-mergeable pending path decision and Git-enabled history audit.
- **All branches reviewed: NO.** The live 203-name branch census and tracker-name reconciliation are complete, but per-branch exact-head source/ancestry/CI/independent-security reviews are not.
- PR #200 remains draft/open; no merge/close, rebase, branch deletion or privileged capability change. Independent three-parent resolved-tree review and PR #190/#193/#201 freshness integration remain required.

### Next execution
1. Obtain exact-head TypeScript CI for PR #200 head `b2d70395ed214773c562471ecec026686ee01cfb`; inspect Node 20/22 compile, all tests and lint.
2. Reconcile PR #201's lock-before-clock freshness fix into the v2.1 integration candidate and rerun applicable Rust/Contract/TypeScript workflows.
3. Complete independent three-parent resolved-tree and ancestry review; keep PR #200 open/draft until formal approval.
4. Continue the next pending branch in the 203-name Coding Review register. **All branches reviewed: NO.**

## Continuation — PR #200 all-green and PR #201 successor — 2026-12-10

### PR #200 — exact-head validation completed
- Current code/test head `b2d70395ed214773c562471ecec026686ee01cfb`.
- TypeScript CI #48543487072 passed Node 20 and 22: compile, 3 Jest suites / 47 tests, and ESLint.
- Contract Validation #48543487005 passed.
- Rust Core Tests #48543486991 passed all 9 platform jobs: Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15/15 Intel/26/26 Intel.
- The sidecar termination/restart race fix is exact-head CI-validated on PR #200. Its separate approval freshness gap remains: `issue_inner`/`consume_inner` sample clocks before SQLite `BEGIN IMMEDIATE`. PR #200 remains draft/open; prefer the PR #201 successor that carries post-lock sampling rather than merging #200 standalone.

### PR #201 — freshness successor with restart fix ported
- PR #201's earlier head `ae4dfb7a6cf91b5b53244a1eb029c844eed1a0f0` had exact-head Rust Core Tests #48274299148, Contract Validation #48274299232 and TypeScript CI #48274299126 all green.
- Ported the current PR #200 TypeScript client/test restart correction to PR #201: source commit `bd20c4d791ed58d802b43ae1a77a1a4627f2532c`, test commit `2496b2415fecc75315d00c907e382f343049ab1a`. Current PR #201 head is `2496b2415fecc75315d00c907e382f343049ab1a`.
- New exact-head TypeScript CI #48544003232 and Contract Validation #48544003180 were in progress at the last poll; Rust Core Tests #48544003121 was queued. The prior green runs apply to the older `ae4df...` head, not this TypeScript port.
- PR #201 remains draft/open and mergeable=true. Keep it pending exact-head CI, full three-parent resolved-tree/ordered-parent audit and independent security approval.

### Tracker update and branch status
- Updated the PR #172 branch's existing Coding Review rows for both v2.1 integration candidates; latest tracker commit `91f6712e5f2c60f1e53c055200a92e62068190c4`, blob `b9a272420e26e6e6b7d898a0c290c49c04f19a96`.
- Live inventory remains 203 unique branches; tracker register name reconciliation is 203 unique / 0 missing / 0 stale. **All branches reviewed: NO.** Name coverage is not exact-head source/ancestry/CI/security review.
- No PR merged/closed, no rebase or branch deletion; no privileged operation enabled.

### Next execution
1. Inspect exact-head PR #201 TypeScript/Contract/Rust run results for head `2496b2415fecc75315d00c907e382f343049ab1a`; resolve any failures.
2. Complete independent review of the three-parent resolved tree and ordered ancestry; preserve the PR #200 restart fix and PR #201 freshness correction together.
3. Resolve the canonical tracker-path migration issue in PR #172 before integrating either tracker file.
4. Continue the next pending branch in the 203-name Coding Review register. **All branches reviewed: NO.**

### PR #201 exact-head CI and ancestry update — 2026-12-10
- Current head `2496b2415fecc75315d00c907e382f343049ab1a`: TypeScript CI #48544003232 passed Node 20/22 compile, Jest and lint; Contract Validation #48544003180 passed.
- Rust Core Tests #48544003121 has 8/9 platform jobs completed successfully; macOS 15 remained queued at the latest poll. Do not claim the Rust matrix complete until that job passes.
- Compare PR #201 to current PR #200 head `b2d70395...`: diverged 54 ahead / 6 behind at common base `8da3301325bb7617a3eda54773aa29610137fea7`. PR #201 compares 366 ahead / 0 behind PR #190 and 125 ahead / 0 behind PR #193; it is 138 ahead / 0 behind its declared base. This is not a substitute for Git-enabled unique-commit, ordered-parent and resolved-tree review.
- Updated tracker branch commit: `41d1b23b435b75b35f3e3d60415044a8e6e8d288`, blob `f3049c5fdbebeef9c449316ba0d3d3fc6cc285f2`.
- PR #201 remains draft/open. Keep both PR #200 and #201 unmerged until the final Rust job, independent security review, and three-parent tree/ancestry audit are complete.

### PR #172 latest tracker-branch ancestry refresh — 2026-12-10
- Current PR #172 head `41d1b23b435b75b35f3e3d60415044a8e6e8d288`; current main `fe7538d2f877dd9cce22d559bf457fa8d3847f02`.
- Live compare: **430 ahead / 134 behind**, diverged at `b402ac9f9c846418112f25f26225f355c236354b`; GitHub reports mergeable=false. This supersedes the earlier 426/130 and 425/130 snapshots.
- Follow-up review comment #7585768932 records the current ancestry and reiterates the unresolved canonical tracker-path migration. PR #172 remains open/non-draft; do not merge or rebase before the single-source decision and Git-enabled unique-commit/resolved-tree audit.


## Continuation — PR #201 exact-head CI and PR #53 Windows snapshot review — 2026-12-10

### PR #201 — exact-head validation refresh
- Re-fetched current PR #201 metadata. Current head: `551d571f649219604da61959e5b44c9a45485251` (PR #201 details are tracked separately; see Actions below).
- Exact-head Actions for `2496b2415fecc75315d00c907e382f343049ab1a`: TypeScript CI #48544003232 passed (Node 20 and 22 compile, Jest and lint); Contract Validation #48544003180 passed; Rust Core Tests #48544003121 completed successfully across all nine configured platform jobs. This clears the prior queued macOS 15 validation item.
- PR #201 remains open/draft. Three-parent ordered-ancestry and resolved-tree audit, formal independent security review and integration acceptance remain pending. No merge or branch rewrite was performed.

### PR #53 — Windows bounded file snapshot adapter / VHDX test workflow
- Refreshed PR #53 at exact head `551d571f649219604da61959e5b44c9a45485251`; PR remains open/draft and GitHub reports `mergeable=false`. Its declared base is `security/windows-native-root-prototype`.
- Reviewed the current three-file patch: `.github/workflows/rust-core-tests.yml`, `core/loco-core/src/windows_root_handle.rs`, and `docs/security/WINDOWS_NATIVE_ROOT_PROTOTYPE.md`.
- Source controls present: x86_64-only compile gate and explicit ABI layout assertions; retained-handle NTFS admission; 128-bit `FILE_ID_INFO` with all-zero/all-0xFF sentinel rejection; handle-relative directory/final-file opens using `OBJ_DONT_REPARSE`; NTSTATUS + IOSB `FILE_OPENED` validation; regular-file/reparse/hard-link checks; bounded cap+1 reads and exact-length check; before/after identity/metadata comparison and snapshot digest validation.
- Workflow controls present: secondary NTFS VHDX fixture; selected-mounted-root and cross-volume tests; explicit mount-state classification; failures, stderr and unknown output reject; detach is checked; a successful post-detach query is required before workspace/VHDX deletion; cleanup verifies post-delete absence. This addresses the previously recorded fail-open teardown review finding at source level.
- Exact-head Actions lookup for SHA `551d571f649219604da61959e5b44c9a45485251` returned no pull_request runs; no exact-head CI pass is established. Older workflow runs cited in PR history do not validate this head. The PR's parent/main ancestry remains diverged and mergeability is false; a Git-enabled unique-commit/ordered-parent/resolved-tree audit is still needed.
- Security acceptance remains blocked by the documented user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` support/scope uncertainty and need for independent Windows-native ABI/FFI review. Before/after metadata checks are mutation detection, not an atomic filesystem snapshot. Keep Windows capture disabled and preserve fail-closed checks.
- No concrete new source defect was confirmed in this scoped review. The workflow remediation is statically present but unvalidated on this exact head.

### Coding Review register update
- Updated the existing row for `security/windows-bounded-file-snapshot` to current head `551d571f649219604da61959e5b44c9a45485251` and recorded scoped review completion plus its outstanding CI, ancestry and independent-review gates.
- Live branch pagination: 100 + 100 + 3 = **203 unique branches**, including `main`; **202 non-main branches**; cursor exhausted. **All branches reviewed: NO.** The live register's prior counts are historical snapshots and do not constitute an exact-current-head census of all other rows. Do not infer all remaining branches are reviewed from name coverage.
- PR #53 remains open/draft/non-mergeable. No PR was merged or closed, no branch was deleted, and no privileged operation was enabled.

### Next execution
1. Obtain authorized exact-head Rust Core Tests and Contract Validation for PR #53 SHA `551d571f649219604da61959e5b44c9a45485251`, inspect the Windows Server 2022/2025 VHDX setup/tests/teardown logs, and confirm the fixture lifecycle passes.
2. Complete the Git-enabled ancestry/resolved-tree audit for PR #53 against its live PR #52 base before any rebase or integration.
3. Obtain independent Windows-native review and resolve or formally bound the `NtCreateFile` / `OBJ_DONT_REPARSE` support contract.
4. Continue the next pending branch in this register after exact-head refresh. **All branches reviewed: NO.**
5. Do not merge/close PRs or delete branches before the final secondary audit.


## Continuation — PR #96 workspace-read request contract exact-head review — 2026-12-10

### PR #96 — current-head review
- Re-fetched PR #96. Current head `22f1afa86f76e5eb57e2c3591b7b1c8244943c01`; declared base `docs/typescript-privileged-operation-inventory`; open/draft; GitHub reports mergeable=true.
- Reviewed all 10 changed files and fetched the exact-head Rust DTO, TypeScript validator, JSON Schema and Python schema tests. Confirmed shape-only scope, unknown-field rejection, ASCII workspace-ID bounds, portable lexical path validation, C0/C1 rejection, 4,096 UTF-8-byte runtime bound and 1–10 MiB size bound.
- Exact-current-head CI is green: TypeScript CI #47492448277, Contract Validation #47492448265 and Rust Core Tests #47492448269 all completed successfully.
- **Blocking cross-language parity finding:** schema/Python JSON Schema treats mathematically integral numeric values such as raw JSON `1.0` as integer; TypeScript parses it as a JS number and `Number.isSafeInteger(1.0)` is true; Rust deserializes `maxBytes` as `u64` and may reject a floating-point token. Add raw JSON lexical-token vectors for `1`, `1.0`, `1e0`, `1.5`, zero and range boundaries; choose and enforce identical behavior in all validators. Existing object-level tests do not preserve lexical token representation.
- Inherited lint-scope gap remains: package lint covers the sidecar and new workspace-contract files, not the entire TypeScript source tree. Track at the shared CI gate.
- Compare to declared base: 29 ahead / 0 behind. Compare to live `main`: 348 ahead / 142 behind, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. PR #94 remains open/draft/non-mergeable and PR #95 remains open/draft. Git-enabled ordered-parent/resolved-tree review of #95/#94 is required before integration.
- Added review findings to PR #96 discussion comment #7586886310. GitHub does not permit this repository owner to submit REQUEST_CHANGES on their own PR, so the findings are recorded as a scoped review comment, not represented as a formal review submission.
- **Disposition:** SCOPED REVIEW COMPLETE — BLOCKED by raw JSON numeric-token parity, stacked ancestry/resolved-tree and independent security review. Keep draft/open; no merge, rebase, retarget or capability enablement.

### Branch census and Coding Review register
- Re-paginated live branches: 100 + 100 + 3 = **203 unique branches**, final cursor exhausted; **202 non-main branches**. The Coding Review table contains 203 rows including `main`.
- Updated the existing row for `contract/workspace-read-request-v1` to the current exact head and scoped-review disposition. Current register status after this update: **23 scoped-reviewed / 1 partially reviewed / 178 pending** non-main branches. **All branches reviewed: NO.** Name coverage is not a substitute for exact-head source, ancestry, CI and independent security review.
- PR #53 remains open/draft/non-mergeable at `551d571f649219604da61959e5b44c9a45485251`; pull_request, push and workflow_dispatch exact-head workflow lookups all returned no runs. Its VHDX teardown remediation is source-reviewed but not CI-validated. Windows-native/support-contract and ancestry gates remain.
- PR #201 remains open/draft with TypeScript CI #48544003232, Contract Validation #48544003180 and Rust Core Tests #48544003121 all green at `2496b2415fecc75315d00c907e382f343049ab1a`; independent security and three-parent resolved-tree review remain.
- No PR merged/closed, no branch deleted or rewritten, and no privileged capability enabled.

### Next code-review queue
1. Next pending Coding Review row: `design/approval-snapshot-binding-v1` / PR #124. Refresh exact head, changed-file set, ancestry, CI and review threads before recording a disposition.
2. Continue the policy-owner decisions for PR #198 runtime freshness design as a separate design-acceptance gate; do not infer those policy decisions from code review.
3. Keep PR #53 blocked until exact-head Windows validation and native support-contract/ancestry reviews are complete.
4. Preserve the final secondary audit of all PRs/branches after implementation and code review; only then close superseded PRs and remove unwanted branches.



## Continuation — PR #124 snapshot-binding design review refresh — 2026-12-10

- Refreshed PR #124 at exact head `b685ce55cbb59d6da3e215ab00f30af63ac5e703`; one documentation-only file, `docs/security/APPROVAL_SNAPSHOT_BINDING_V1.md`. Re-read the exact document and confirmed the existing safeguards remain: Rust-owned captured snapshot plus payload/10 MiB verification; namespaced/versioned adapter identity; capture-start monotonic timestamp before acquisition; exact validated UTF-8 path bytes; atomic fail-closed legacy-row migration; adversarial boundary tests. No additional documentation defect was identified. PR discussion refresh comment #7586951428.
- Exact-head `pull_request` workflow lookup returned no runs. No CI pass is claimed for this docs-only change.
- Live declared-base compare: **2 ahead / 8 behind**, diverged at `3a86a7337d48167970d340e082e2d8d065655d13`; base head `28b6dedb25fc01037208891d717f6aead8bd07b0`. Compare to `main`: **286 ahead / 143 behind**, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. GitHub reports mergeable=true, but this does not prove ordered ancestry or resolved-tree equivalence. Keep PR draft/open pending a Git-enabled unique-commit, ordered-parent and resolved-tree audit, fixed vectors, implementation tests and independent security review.
- Branch pagination to exhaustion: **203 live branch refs** (100 + 100 + 3 + 0), including `main`. The existing Coding Review register has 203 unique names; the PR #124 row was updated in place on the tracker branch. **All branches reviewed: NO.** Inventory coverage is not current-head source, ancestry, CI and independent-security review completion.
- PR #198 remains the next design-policy gate. Its latest exact head is `76a4e512fb489b2e53abbe49ee6fb7fd3a985e00`; the four previously recorded policy/design blockers remain unresolved (epoch/session binding, UTC-vs-monotonic semantics, Rust-owned one-shot/replay invalidation, and shared decision/challenge deadline). Policy-owner decisions are not inferred from this code review. Keep runtime implementation blocked until those decisions are explicitly made and independently reviewed.
- No PR merged/closed, no branch deleted or rewritten, and no privileged capability enabled.


## Continuation — PR #198 runtime decision freshness exact-head review — 2026-12-10

- Refetched PR #198 at exact head `76a4e512fb489b2e53abbe49ee6fb7fd3a985e00`; one changed file only, `docs/security/RUNTIME_SECURITY_DECISION_FRESHNESS_V1.md` (291 added lines). The complete design file was re-read. The four blockers remain unresolved: process-epoch wire/session binding and parent-generation pinning; coherent UTC-vs-monotonic validity semantics; Rust-owned one-shot/replay invalidation; and one shared monotonic decision/challenge deadline.
- Additional integration guardrail verified against live parent PR #197 source: `authority_v2.rs` still serializes the legacy `SecurityDecision` directly in evaluate; TypeScript `SidecarDecision` still validates the five-field shape. The versioned `SecurityDecisionContract` is not wired into the live handler. Its `from_evaluation` constructor is public and accepts caller-supplied `issued_at`/`expires_at`; fields are public; `validate()` explicitly does not parse RFC3339, establish trusted time, correlate outstanding requests or enforce expiry ordering. Before integration, put issuance behind a Rust authority-owned freshness-policy API, restrict raw construction/mutation and derive decision/challenge deadlines from one checked policy result. This is an integration guardrail, not a current runtime exploit because the DTO remains unwired.
- `SystemApprovalClock` rejects backward wall time only within the current process and separately exposes process-local monotonic elapsed time; its high-water mark does not survive restart. It is not currently used by the v2 evaluate handler to issue freshness timestamps.
- Exact-head `pull_request` and `push` workflow lookups returned no runs. The PR is documentation-only; no functional CI or runtime freshness validation is claimed. Review findings were posted in PR discussion comment #7587041869.
- Live parent branch `integration/security-decision-contract-resolved` is `1f59c981e6db79f1128f860338f1a4d0a8e6d434`; PR #198 compares **10 ahead / 15 behind**, diverged at `5120d7de0354537ae329b0b4645160fdb18e9d9d`. Against current `main` `34555a193fd00a3166baa334877cd8ab8c5003e1`, it is **576 ahead / 144 behind**, diverged at `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. GitHub mergeable metadata is not ordered-parent or resolved-tree proof.
- **Disposition:** scoped design review refreshed; keep PR #198 open/draft. Policy-owner choices and independent security review remain mandatory before runtime implementation. No runtime code changed and no TTL/time-trust decision was invented.

### Branch census and review completion
- Re-enumerated GitHub branch pages to exhaustion: **100 + 100 + 3 + 0 = 203 unique branch refs**, including `main`; the existing Coding Review register has 203 unique names. Updated the existing PR #198 row in place; no duplicate branch row added.
- **All branches reviewed: NO.** Name coverage is complete, but exact-current-head source review, unique-commit/ordered-parent/resolved-tree audit, applicable exact-head CI, PR/review-thread disposition and independent security review are not complete for every branch. Do not repeat stale aggregate review counts as current without reconciling all 203 heads.
- No PR merged/closed, no branch deleted or rewritten, and no privileged capability enabled.

### Next execution
1. Continue with PR #53 `security/windows-bounded-file-snapshot`: refresh exact head and inspect whether authorized exact-head Windows validation is now available; inspect all Windows fixture setup/test/teardown evidence if present. Keep capture disabled pending native `NtCreateFile`/`OBJ_DONT_REPARSE` support-contract resolution, ancestry audit and independent Windows-native review.
2. Keep PR #198's policy-owner decisions as a separate gate. Do not choose TTL, time trust, replay or restart semantics on the policy owner's behalf.
3. Continue the remaining current-head branch reviews and final secondary audit before any mass PR closure or branch deletion.

## Execution update — 2026-12-10: PR #53 exact-current-head Windows snapshot review refresh

- Re-fetched PR #53 at docs-inclusive head `1fdc3c26925e151b8ed8b7d3aa827b2a1ddad0cd`. Its source blob `8f2036c0ced772d4748ea3ab7869d301dd8364d5` is unchanged from the prior scoped review. Reconfirmed x86_64-only ABI assertions, handle-bound NTFS admission, handle-relative directory/file opens, 128-bit FILE_ID_INFO sentinel rejection, reparse/type/hard-link checks, NTSTATUS + IOSB `FILE_OPENED` checks, bounded reads, exact-length and before/after metadata comparison, and snapshot payload validation. No new direct source defect was confirmed in this scoped refresh.
- Rechecked the workflow patch: real secondary-NTFS VHDX setup; selected-mounted-root and cross-volume traversal tests; fail-closed mount-state classification; detach verification; post-detach absence check; guarded cleanup; negative classifier fixtures. Static source review only; workflow has not been shown executing on the current SHA.
- Exact-current-head pull_request/push workflow lookups returned no runs; no formal review submissions or inline threads. **Exact-head Rust Core Tests and Contract Validation remain UNVERIFIED.** Do not infer hosted Windows fixture execution from older commits.
- Compare from live PR #52 parent head `d77b48800b533928e0af8507341dcb25af907974` to #53: **64 ahead / 25 behind**, merge base `52cc705ed21a65d039c96ddfda3e3f01cf75f6bc`. Compare with main: **190 ahead / 145 behind**, merge base `270ff96dfb500bcd0e2629c0d43f3317f72ba0f0`. PR #53 is reported non-mergeable; a Git-enabled ordered-parent/resolved-tree audit is still required.
- The user-mode `NtCreateFile` / `OBJ_DONT_REPARSE` supported-contract and `RootDirectory` scope remains unresolved. Before/after metadata is mutation detection, not an atomic snapshot guarantee. Independent Windows-native review is absent.
- Review discussion: https://github.com/Veeresh-11/Loco-Agent/pull/53#issuecomment-7587135340. Existing `docs/security/WINDOWS_NATIVE_ROOT_PROTOTYPE.md` already contains the prior detailed source/workflow review; this refresh is recorded here rather than creating a duplicate review document.
- **Disposition:** keep #53 open/draft, test-only/fail-closed; do not enable Windows capture. No PR merge/closure, branch deletion, rebase or force-update.

### Branch census and coding-review completion
- Refreshed live branch pagination to exhaustion: **203 unique branches** (100 + 100 + 3), including `main`.
- The canonical Coding Review register on `docs/tracker-mainline-reconciliation` remains reconciled to 203 unique branch names; no missing branch row was identified in this pass.
- **All branches reviewed: NO.** Name inventory coverage does not prove current-head source, ancestry/resolved-tree, applicable CI, PR discussions or independent security review for every branch. Continue maintaining the existing per-branch register and do not count old-head reviews as current.

### Next review task
- Next queued review: PR #64 / `security/windows-ffi-x64-abi`. Refresh its exact current head, source blob, exact-head CI and live PR #63 ancestry before recording the disposition. ABI assertions in a separate branch do not protect another branch unless present in its resolved implementation tree.
- PR #53 remains blocked pending exact-head Rust/Contract validation, Git-enabled resolved-tree review, accepted Windows native API support scope and independent Windows-native security review.
- Keep the final secondary all-branch/all-PR audit after implementation/review completion; close superseded PRs/delete branches only once every unique commit is preserved or intentionally rejected with a recorded reason.
