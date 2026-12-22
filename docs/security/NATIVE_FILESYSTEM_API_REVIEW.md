# Native Filesystem API Review — Snapshot Adapters

**Review date:** 2026-11-23  
**Reviewed branch:** `security/native-filesystem-api-review`  
**Review base:** PR #60, commit `92d9d75f3cb886da4849f3213f8465292fbab6cf`  
**Scope:** Static review of the current Linux, macOS, and Windows read-only snapshot adapters and their native API assumptions.

This is a source-level review, not a certification. No native VM/filesystem testing was performed as part of this document. Findings below are review conclusions and follow-up requirements; do not interpret them as proof of runtime behavior on every supported OS/filesystem.

## Executive summary

The adapters use the right general direction: retain a root directory handle, resolve each descendant relative to a held parent, reject symlinks/reparse points, bound reads, and validate a digest over the returned bytes. The current prototypes still have platform-policy differences and unresolved native compatibility requirements.

**Merge gate: not ready.** Keep the snapshot stack draft until the high-priority decisions and tests below are completed.

## Findings

### F-01 — Linux descendant mount crossings are rejected [Implementation added; native test gate remains]

Linux descendant capture now sets `RESOLVE_NO_XDEV` in addition to `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`. The policy is intentionally strict: **all descendant mount crossings are denied, including bind mounts**, even when the mounted subtree resides on the same underlying filesystem. This aligns the Linux adapter with the macOS device-boundary and Windows volume-boundary intent and avoids silently treating a mounted subtree as ordinary workspace content.

The workspace root itself is acquired without `NO_XDEV`, so a workspace whose root directory resides on a separate mounted filesystem can still be admitted. The restriction applies to resolution below the retained root handle.

Compatibility cost: workspaces that intentionally include nested mounts or bind-mounted dependency/source directories will receive fail-closed acquisition errors for paths beneath those mounts. Users must choose a workspace root that contains the desired files on one mount, or a future separately reviewed trusted-mount admission design must replace this strict policy. No path-based fallback is permitted.

A Linux test now attempts to create a real bind mount beneath the workspace and verifies capture fails closed. It runs the assertion when the runner has mount privileges; hosted unprivileged runners report a permission-based skip. **A privileged Linux VM test remains required before claiming the real bind-mount behavior has been exercised.** A real distinct-filesystem mount test is also still required.

The openat2 API remains Linux 5.6+; unsupported syscall/flag behavior continues to fail closed. Do not add a fallback.

### F-02 — Linux captured byte count must equal the initial file size [Implemented by PR #62]

The Linux adapter now requires the captured byte count to equal the initial opened-handle metadata length before constructing the snapshot. Deterministic helper tests cover exact, short, and over-length results. This is consistency validation only: metadata comparison remains best-effort and does not create an atomic content snapshot.

### F-03 — Windows native FFI declarations have an x64 ABI/layout gate [Partially implemented]

The manual `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `FILETIME`, `BY_HANDLE_FILE_INFORMATION`, `IO_STATUS_BLOCK`, and `NtCreateFile` declarations now have compile-time x64 size, alignment, and field-offset assertions. The module explicitly emits a compile error for non-x86_64 Windows targets. The declared support scope is therefore **Windows x64 only**; x86 and ARM64 are unsupported until their ABI/calling-convention declarations and native tests are separately added.

These assertions reduce silent layout drift but do not replace an independent comparison against the exact Windows SDK headers or runtime validation of desired-access/share/create flags and NTSTATUS handling. Prefer SDK-backed definitions for public structures where practical. The FFI gate remains open for independent review before approval integration.

### F-04 — `OBJ_DONT_REPARSE` is documented, but the adapter must retain post-open verification [High]

Microsoft's `OBJECT_ATTRIBUTES` documentation defines `OBJ_DONT_REPARSE` as preventing reparse traversal and specifies `STATUS_REPARSE_POINT_ENCOUNTERED` when reparses are encountered. The adapter also checks the opened handle's reparse attribute, which is the correct defense-in-depth pattern.

Keep both checks. Do not treat the flag alone as a complete security proof. Preserve a native Windows test for intermediate junctions, directory symlinks, final-file symlinks, and real volume mount points. PR #60 does not yet create a real secondary-volume mount point.

### F-05 — Windows sharing modes intentionally trade compatibility for pinning [Partially implemented]

Directory opens omit delete sharing and final-file opens share read only. This prevents conflicting writes/renames while the snapshot handle is held; an already-open incompatible handle must make acquisition fail closed. The adapter does not retry with weaker sharing or reopen by pathname.

PR #65 adds a native Windows test that holds a pre-existing writer handle with no sharing and verifies snapshot capture returns `AcquisitionFailed`. Existing tests cover the inverse direction: an acquired snapshot handle blocks subsequent writes and renames. The test still needs exact-head Windows CI execution. Compatibility failures from editors, indexers, antivirus/filter drivers, sync clients, and other handles remain expected behavior and should be surfaced as acquisition failures.

### F-06 — Windows uses handle-derived 128-bit file identity [Implementation added; approval semantics remain open]

The adapter now calls `GetFileInformationByHandleEx` with `FileIdInfo` (class 18) for every opened root/directory/final-file handle. Its identity value contains the 64-bit volume serial and full 128-bit file identifier. The manually declared `FILE_ID_INFO` layout has compile-time x64 size/alignment/offset assertions. There is **no fallback** to the legacy 32-bit volume serial + 64-bit file index: if the filesystem or OS cannot provide `FileIdInfo`, acquisition fails closed. Microsoft documents the `FileIdInfo` information class as unsupported before Windows 8 / Windows Server 2012, so older Windows versions are outside the adapter's supported baseline.

A Windows-native test checks that repeated opens of the same file return the same identity and distinct files on the same volume have distinct 128-bit IDs. The exact-head Windows job must execute this test.

This improves per-computer handle identity but does **not** make an approval identifier globally unique, permanent, or safe across volume reformat, restore, clone, file-ID reuse, or filesystem migration. Approval records must bind a fresh handle-derived identity to workspace/policy/action and content digest, and enforcement must reacquire the target and compare identity plus digest immediately before the operation. Never trust a serialized old file ID as authorization by itself.

### F-07 — Windows root admission uses an explicit NTFS allowlist [Implementation added; broader matrix remains open]

The Windows root gate now queries the filesystem name with `GetVolumeInformationW` after confirming the volume is fixed and the root path is a canonical volume-GUID path. Only `NTFS` is admitted. ReFS, FAT/exFAT, unknown filesystems, and query failures are rejected; there is no compatibility fallback. The allowlist is intentionally narrow because this adapter's handle-relative traversal, reparse, sharing, file-ID, and hard-link behavior has not yet been validated across other filesystems.

A Windows-native test checks that the CI temporary workspace volume reports NTFS and is admitted. This establishes coverage only for the Windows CI runner's NTFS volume. It does not validate ReFS or other filesystems. Before expanding the allowlist, add dedicated native tests for each filesystem's file IDs, reparse semantics, hard links, sharing behavior, rename/mount semantics, and metadata behavior.

### F-08 — macOS descriptor-relative traversal is appropriately component-wise, but native filesystem validation remains [Medium]

The adapter opens each directory component relative to a retained descriptor with `O_DIRECTORY | O_NOFOLLOW`, then opens the final file with `O_NOFOLLOW | O_NONBLOCK`. Apple's `open(2)` documentation defines `O_NOFOLLOW` as refusing to follow a final-component symlink; opening one component per `openat` call is therefore important and must be preserved.

The adapter checks `st_dev` for descendants, which rejects different-device mount crossings. Validate this behavior on the supported APFS/HFS+ configurations and explicitly document APFS firmlinks, network filesystems, removable volumes, and other filesystems as supported or unsupported based on native tests—not assumptions.

### F-09 — Snapshot metadata comparisons are not atomic snapshots [Informational, applies to all]

The adapters compare identity/size/link/timestamps before and after bounded reads. This can detect many concurrent modifications but does not freeze content or prove that every intermediate byte came from one atomic version under all filesystem semantics.

Continue to treat the digest as binding the returned bytes to the returned snapshot record only. Approval enforcement must reacquire/revalidate the target immediately before writing or execution; it must not rely on an old snapshot as a lock.

## Platform API notes

| Platform | Current primitive | Required support baseline / caveat |
|---|---|---|
| Linux | `openat2` with `BENEATH`, `NO_SYMLINKS`, `NO_MAGICLINKS`, `NO_XDEV` for descendants | Linux 5.6+; no fallback; descendant mount and bind-mount crossings are rejected |
| macOS | component-wise `openat` with `O_NOFOLLOW` | native APFS/HFS+ and mount behavior still require testing |
| Windows | `CreateFileW` for volume root; `NtCreateFile` with `RootDirectory` and `OBJ_DONT_REPARSE` for descendants | manually declared FFI requires ABI gates; fixed-volume admission is not yet a filesystem allowlist |

## Required implementation/review order

1. Run PR #63 bind-mount and distinct-filesystem mount tests on a privileged Linux VM; hosted CI may lack mount privileges.
2. F-02 exact Linux byte-count validation is implemented by PR #62.
3. F-03 Windows ABI/layout assertions and the x64-only target gate are implemented by PR #64; independent SDK-header review remains.
4. Complete F-04/F-05 native Windows reparse and sharing tests, including a real second-volume mount point; PR #65 adds pre-existing sharing-conflict coverage.
5. F-06 now uses `FILE_ID_INFO`; define approval freshness/digest semantics and test supported filesystems.
6. F-07 now admits NTFS only; add native tests before considering ReFS or other filesystems.
7. Complete F-08 native macOS filesystem/mount matrix.
8. Re-run the complete CI matrix and update the roadmap with exact run IDs and platforms actually tested.

## References

- Linux `openat2(2)`: https://man7.org/linux/man-pages/man2/openat2.2.html
- Linux `RESOLVE_NO_XDEV` semantics and bind-mount caveat: https://manpages.ubuntu.com/manpages/noble/man2/openat2.2.html
- Microsoft `OBJECT_ATTRIBUTES` and `OBJ_DONT_REPARSE`: https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes
- Microsoft `CreateFileW`, reparse-point opening: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
- Microsoft file sharing semantics: https://learn.microsoft.com/en-us/windows/desktop/FileIO/creating-and-opening-files
- Apple `open(2)`, `O_NOFOLLOW`: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/open.2.html
- Apple `stat(2)`, device and inode metadata: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/stat.2.html

## Review disposition

**Do not approve the snapshot stack for merge yet.** The review found actionable hardening work and policy decisions, but no claim is made here that the adapters are exploitable or that the native APIs fail. Resolve the findings, add the native tests, and obtain an independent review of the Windows FFI and cross-platform mount policy before changing PR readiness.


## Follow-up finding — macOS filesystem admission (2026-11-23)

The macOS adapter now queries the filesystem type from the retained workspace-root descriptor with `fstatfs`. Only the exact filesystem name `apfs` is admitted. A failed query, invalid filesystem-name encoding, or any other filesystem name fails closed. This avoids treating the existing `st_dev` descendant check as proof that every filesystem has been reviewed.

The native macOS test asserts that the hosted CI temporary workspace reports APFS and that the adapter admits that root. The result is limited to the filesystem actually used by that runner. It does not validate HFS+, network or removable filesystems, APFS firmlinks, or mount arrangements not exercised by the test. Descendant directory and final-file device checks remain the mount-boundary control; native tests are still required to establish their behavior for supported APFS mount configurations.

**Disposition:** APFS is the only admitted macOS filesystem baseline in this prototype. Do not expand the allowlist without filesystem-specific native tests and review. This change remains a read-only snapshot prototype and does not provide atomic file-content snapshots.


## Follow-up test — nested APFS volume boundary (2026-11-23)

PR #69 adds a macOS CI fixture that creates a sparse APFS disk image and mounts it beneath a temporary workspace root. The dedicated native test confirms the workspace and nested volume both report `apfs`, confirms their `st_dev` values differ, creates a file on the mounted volume, and requires capture through the workspace-relative path to fail with `AcquisitionFailed`.

This directly exercises the adapter's existing same-device descendant rule against a distinct mounted APFS volume. The test is explicitly invoked by the macOS workflow and is not part of the normal test run unless the fixture is prepared. The job must fail if fixture setup or the dedicated assertion fails.

Scope remains narrow: this does not validate APFS firmlinks, HFS+, network/removable volumes, or every APFS mount arrangement. It also does not establish atomic file-content snapshots. Record the exact-head macOS job result before treating this test as executed evidence.


## Follow-up test — real Windows secondary NTFS volume mountpoint (2026-11-23)

PR #70 adds a Windows CI fixture that creates and attaches a VHDX, formats its partition as NTFS, and assigns it to a directory mounted beneath the workspace. The dedicated test verifies that the workspace and mounted directory resolve to distinct volume-GUID roots, confirms the mounted volume is admitted as NTFS on its own, and requires the workspace-relative directory traversal to fail closed with a reparse, relative-open, or volume-identity error.

This is distinct from the existing junction test: it uses a real secondary volume mountpoint rather than a junction to another directory on the same volume. The workflow explicitly invokes the ignored test and detaches the VHDX in an always-run cleanup step. Treat this as executed native evidence only after the exact-head Windows CI job passes.

The test covers the hosted runner's NTFS behavior only. It does not expand the allowlist or validate ReFS, FAT/exFAT, removable/network filesystems, or all Windows storage/filter-driver combinations.


## Follow-up native mount evidence (2026-11-23)

- **Windows secondary NTFS volume:** PR #70 implementation head `f07175b81f7e6c0526f08c829adb18b6db22dc43`; Rust matrix run `45186946850` and Contract Validation `45186946764` passed. The Windows runner created a separate NTFS VHDX mounted beneath the workspace; the capture traversal test and cleanup passed.
- **Linux same-device bind mount:** PR #71 implementation head `dc5f51419261011d4971076693457bcec7562e17`; Rust matrix run `45187459253` and Contract Validation `45187459247` passed. Ubuntu created a real bind mount whose device identity matched the workspace; the explicit `RESOLVE_NO_XDEV` rejection test passed.
- **Linux distinct ext4 mount:** PR #72 implementation head `b6d17385bedc767dd940f5a4347b62151a29f7b9`; Rust matrix run `45187940996` and Contract Validation `45187941018` passed. Ubuntu created and mounted an ext4 loop image with a distinct device identity; capture failed closed as required.
- **macOS nested APFS volume:** rerun in PR #72's matrix; the APFS sparse-image fixture and dedicated mount-boundary test passed.

These are exact hosted CI environment results, not universal platform guarantees. Linux's bind-mount test proves a case that `st_dev` alone cannot distinguish; `RESOLVE_NO_XDEV` is the enforcement tested. The ext4 loop mount tests a different-device crossing. The Windows result is limited to NTFS and the macOS result to APFS. Firmlinks, HFS+, ReFS, FAT/exFAT, network/removable filesystems, and broader native OS/storage combinations remain outside this evidence.


## Follow-up test — macOS /Users firmlink boundary (2026-11-23)

PR #73 adds a native macOS test that uses the hosted runner's `/Users` firmlink into the APFS Data volume. The first run showed `/` and `$HOME` share the same `st_dev`, and `fstat` on the opened `/Users` handle did not expose the firmlink flag. The adapter now uses `getattrlistbulk` on the retained parent directory to inspect the `ATTR_CMN_FLAGS` field for `SF_FIRMLINK` before opening each descendant component. The test requires descriptor-relative capture through a discovered firmlink entry to fail closed.

The test constructs an adapter directly from the root handle only inside the test module; this is not a production constructor change, and normal workspace admission continues to reject `/`. The exact-head macOS job must confirm that `getattrlistbulk` returns `SF_FIRMLINK` in the parent directory's entry metadata and that the adapter rejects the entry. Apple's XNU header defines `SF_FIRMLINK` as `0x00800000`; Apple's FileFlags documentation describes firmlinks as transparent links between the read-only System and writable Data volumes. Apple's `getattrlistbulk` documentation specifically identifies firmlink entries by this flag in `ATTR_CMN_FLAGS`. This does not cover all firmlink paths, OS releases, or APFS layouts.

## PR #75 exact-current-head review — raw firmlink attribute probe — 2026-12-10

- Reviewed PR #75 head `09d9e66718589ae1e10fc36d8adcf001cc74873d`, C probe blob `cc0f5cee0b3a3d16f09a1644901d9dee9a489a09` and workflow blob `5ecd05823cc92a6492c576402b874201ab83f6aa`.
- Exact-head Rust Core Tests run `45321068097` passed all three OS jobs. macOS job `138199466878` explicitly compiled and ran the native C probe, APFS fixture/test and cleanup. Inspected log output on macOS 26.7.2/build 25G332: returned mask `0x80040001`; `/Users`, `/Applications`, `/Library` flags `0x00100000`; `/System` flags `0x00080000`; entry errors zero. This does not establish SF_FIRMLINK on the hosted runner. The probe does not treat unrelated flags as firmlink identity.
- ATTR_CMN_ERROR parsing immediately after returned-attributes and before name matches Apple's getattrlistbulk sample.
- **Finding 1:** the probe checks record bounds but omits the documented 8-byte outer-record framing invariant. Require each record start to be 8-byte aligned and each non-final record length to preserve alignment; add checked cursor arithmetic and malformed framing tests. Apple XNU reference: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2.
- **Finding 2:** the fgetattrlist branch in `print_path_api_flags` checks length but does not verify `returned.commonattr & ATTR_CMN_FLAGS` before reading the next uint32 as flags. Check the returned bit and required length, otherwise print NOT_RETURNED; do not mislabel unrelated bytes as flags.
- These are diagnostic-output parser defects; the PR is diagnostic-only and does not alter production capture or establish firmlink confinement.
- Compare with declared PR #73 base `eb0928ff1519b6c3606823ff41433fbc8ecf2004`: 4 ahead / 0 behind. Live PR #73 is open/draft/non-mergeable; PR #75 is mergeable against its declared base. Git-enabled ordered-parent/resolved-tree audit and independent macOS review remain required. Formal reviews: 0; inline threads: 0.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/75#issuecomment-7587737028.
- **Disposition:** keep PR #75 open/draft; fix the two diagnostic parser findings before relying on it as a robust probe. No production firmlink signal is established.

## PR #75 diagnostic parser remediation — 2026-12-10

- Addressed the two parser findings in source commit `2efe04fcb87a7af6dd93e7e614cae29a912cb8dd`.
- Added checked 8-byte bulk-record framing: record starts must be aligned; every non-final record length must preserve alignment for the next record; cursor/length overflow is rejected. Added deterministic self-tests for aligned framing, unaligned cursor, non-final unaligned length, final-record exception and overflow.
- The fgetattrlist path now verifies ATTR_CMN_FLAGS is in the returned mask and that the buffer contains its value before reading; otherwise it prints NOT_RETURNED.
- Re-fetched source blob `fd900343b305d96716af7bedb563706eafa9299d` and statically verified the guards. Exact-head Rust/Contract CI for the remediation commit is not yet available; prior run #45321068097 predates the change. **Source remediation verified; CI pending.**
- Review follow-up comment: https://github.com/Veeresh-11/Loco-Agent/pull/75#issuecomment-7587789199.
- Diagnostic-only scope remains unchanged: no supported production firmlink signal or containment guarantee is established.

## PR #75 diagnostic CI path-filter correction — 2026-12-10

- The Rust Core Tests workflow previously filtered only `core/loco-core/**` and the workflow file; changes limited to the native C probe under `scripts/` would not trigger its compile/run step.
- Workflow commit `40553d7e550e574c17641bf43050d0a31509eaa1` adds `scripts/macos-*.c` to both pull_request and main push path filters. Re-fetched workflow blob `5b206a4c66cc8e2c0099db543ee75f2b544be679`; both filters verified.
- Exact-head Rust/Contract CI is pending for the parser and workflow changes. Source/path-filter correction verified; no current-head CI pass claimed.
- PR comment: https://github.com/Veeresh-11/Loco-Agent/pull/75#issuecomment-7587800665.
- Issue #74 investigation update: https://github.com/Veeresh-11/Loco-Agent/issues/74#issuecomment-7587801822.

## PR #75 parent-entry ATTR_CMN_FSID diagnostic experiment — 2026-12-10

- Added ATTR_CMN_FSID to the getattrlistbulk request on the retained parent directory, alongside ATTR_CMN_NAME and ATTR_CMN_FLAGS, in source commit `636a40ce178561121e066def3a47a81ac02f8d03`.
- The probe now prints parent-root f_fsid and each entry's returned ATTR_CMN_FSID. The getattrlistat/fgetattrlist comparisons also request FSID and FLAGS and check returned masks and lengths before reading.
- Purpose: test whether the parent-entry record exposes a distinct filesystem ID for the firmlink object rather than its resolved Data target. Apple documents ATTR_CMN_FSID as the filesystem ID for the volume on which the object resides; getattrlistbulk documents that a firmlink's returned attributes are those of the firmlink, not its target. This is a hypothesis to test, not a confirmed signal.
- References: XNU getattrlistbulk(2) https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2; getattrlist(2) https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlist.2; sys/attr.h https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/attr.h.
- Exact-head macOS CI has not yet run for this diagnostic commit. No security decision or production authorization is based on this field.
- PR #75 follow-up comment: https://github.com/Veeresh-11/Loco-Agent/pull/75#issuecomment-7587868470; issue #74 update: https://github.com/Veeresh-11/Loco-Agent/issues/74#issuecomment-7587869292.


## PR #75 exact-current-head parser review — 2026-12-11

- Reviewed live head `592ceae4cf23554bb90499f2d3b1b630ea44416c`, the complete C probe, workflow, prior parser remediation, and current PR #73 base.
- The 8-byte record framing and returned-mask/length guards from the prior review are present. The bulk parser validates minimum record header, remaining buffer bounds, name attrreference bounds/NUL termination, optional FSID/FLAGS lengths, and uses memcpy for record fields. Attribute order for ATTR_CMN_ERROR immediately after ATTR_CMN_RETURNED_ATTRS matches Apple's XNU getattrlistbulk(2) sample.
- Apple's XNU manual states each group begins with a uint32 length at an 8-byte-aligned address, and the next group is reached by adding that length. It also specifies ATTR_CMN_ERROR follows ATTR_CMN_RETURNED_ATTRS and that a firmlink directory's ATTR_CMN_FLAGS entry should contain SF_FIRMLINK. References: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2 and https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/getattrlist.2.html.
- No new direct out-of-bounds read or incorrect field-offset defect confirmed in the scoped diagnostic parser. However, self-tests cover only outer framing; they do not exercise malformed payload cases (truncated returned-attrs/error/name ref/FSID/FLAGS, invalid attr_dataoffset, missing NUL, or omitted returned bits). Add synthetic record-buffer tests before claiming comprehensive parser validation.
- Probe success does not require expected `/Users`, `/Applications`, `/Library` records or a returned FLAGS bit; this is acceptable for exploratory diagnostics only. Do not treat exit success as evidence of a firmlink signal.
- Exact-head Actions/status lookup for `592ceae...`: no pull_request/push runs and no status contexts. **Exact-head CI UNVERIFIED.** Prior macOS logs on older head showed `ATTR_CMN_FLAGS=0x00100000` for `/Users`, `/Applications`, `/Library`, not `SF_FIRMLINK=0x00800000`.
- Workflow retains inherited fail-open teardown for Windows VHDX, Linux bind-mount and macOS APFS fixtures (best-effort paths/unconditional success exits); reconcile against current PR #72 parent before integration.
- PR #73 live base head `446b61a76094ee6c0a9394a20fe88ac5b58a5fa0`; compare base -> #75: 12 ahead / 3 behind, diverged at `eb0928ff1519b6c3606823ff41433fbc8ecf2004`; PR #75 non-mergeable. Formal reviews: 0; inline threads: 0; independent macOS-native review absent.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/75#issuecomment-7625452348.
- Disposition: keep PR #75 open/draft and diagnostic-only. No production firmlink enforcement or security signal established. Require synthetic malformed-payload tests, hardened inherited teardown, exact-head CI, Git-enabled resolved-tree review and independent macOS-native review. No merge/close/rebase/retarget/cherry-pick/force update/branch deletion.

## PR #75 exact-current-head Coding Review — 2026-12-12 (head 837006ed)

- Reviewed PR #75 head `837006ed28a6c68c9780ef2928d85fb37a2c8839`, all four changed paths, complete C probe, Rust Core Tests workflow and prior parser findings/remediations. Current C probe blob `f98c3b8ba2591a6efb11a74898960992b751537d`; workflow blob `5b206a4c66cc8e2c0099db543ee75f2b544be679`.
- Existing parser protections remain: 8-byte record-start alignment, non-final record-length alignment, checked cursor/buffer bounds, returned-attribute masks, attrreference bounds/NUL termination, optional FSID/FLAGS lengths, and `memcpy` for scalar fields. `ATTR_CMN_ERROR` is parsed immediately after `ATTR_CMN_RETURNED_ATTRS`. The fgetattrlist/getattrlistat comparison validates returned bits before reading. No new direct out-of-bounds or field-offset defect confirmed in the reviewed code.
- **Parser coverage remains incomplete:** deterministic self-test only covers outer framing. It does not drive malformed records through `dump_record` / `print_identity_result`: truncated returned mask/error/name reference/FSID/FLAGS, negative or out-of-range `attr_dataoffset`, missing NUL, and omitted returned bits are not covered. Refactor parsing into testable functions that return structured errors rather than terminating the process, then add synthetic record fixtures for these cases.
- Diagnostic-only: a successful probe does not require expected path entries or `SF_FIRMLINK`; prior hosted runner evidence showed `ATTR_CMN_FLAGS=0x00100000`, not `SF_FIRMLINK=0x00800000`. `ATTR_CMN_FSID` output is exploratory and does not establish a supported pre-open production confinement signal.
- Workflow path filters include `scripts/macos-*.c` for PR and main push; the C probe is compiled with `clang -Wall -Wextra -Werror` and executed on macOS. However, inherited teardown remains fail-open: Windows cleanup has best-effort state handling/unconditional `exit 0`; Linux bind teardown uses `set +e` and unconditional `exit 0`; macOS APFS teardown uses `set +e`, textual mount detection, best-effort detach/removal and unconditional `exit 0`. Reconcile these with the hardened PR #72 parent before integration; preserve fixtures and fail nonzero on unknown state or failed detach/unmount.
- Exact-head Rust Core Tests for `837006ed28a6c68c9780ef2928d85fb37a2c8839`: no pull_request or push runs. Exact-head Contract Validation not evidenced. **Exact-head CI UNVERIFIED.**
- Live PR #73 head `446b61a76094ee6c0a9394a20fe88ac5b58a5fa0`; compare #73 -> #75: **14 ahead / 3 behind**, diverged at `eb0928ff1519b6c3606823ff41433fbc8ecf2004`; PR #75 non-mergeable. Formal reviews: 0; inline threads: 0; independent macOS-native review absent.
- Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/75#issuecomment-7650441919.

**Disposition:** keep PR #75 open/draft and diagnostic-only. No production firmlink signal or containment guarantee is established. Require malformed-payload parser tests, hardened inherited teardown, exact-head Rust/Contract CI, Git-enabled ordered-parent/unique-commit/resolved-tree review and independent macOS-native review. No merge, close, rebase, retarget, cherry-pick, force update or branch deletion.


## PR #75 exact-current-head parser and workflow review refresh — 2026-12-22

- Re-fetched PR #75 at current head `f9f60251fedbc06b5281c0a2cd04219607e18e5c`; C probe blob `f98c3b8ba2591a6efb11a74898960992b751537d`; workflow blob `5b206a4c66cc8e2c0099db543ee75f2b544be679`. The latest commit since `837006ed28a6c68c9780ef2928d85fb37a2c8839` changes only this review document.
- Rechecked bulk record parsing. The parser validates 8-byte outer framing, record bounds, returned-attribute masks, optional error field, name attrreference range/NUL termination, and optional FSID/FLAGS lengths. **Finding:** `dump_record` computes `name_start` from `attr_dataoffset` and checks only negative/out-of-record range and maximum length; it does not require the name payload to start after the fixed fields that follow the name reference (`ATTR_CMN_FSID` and `ATTR_CMN_FLAGS` when returned). A malformed record can therefore overlap the name payload with fixed FSID/FLAGS bytes and yield internally inconsistent diagnostic output. Compute the fixed-field end with checked arithmetic and reject payload overlap; add synthetic tests for overlap, negative/out-of-range offsets, truncation, missing NUL and missing returned bits.
- The C probe is diagnostic-only. Prior observed `/Users`, `/Applications` and `/Library` `ATTR_CMN_FLAGS=0x00100000` remains `SF_NOUNLINK`, not `SF_FIRMLINK=0x00800000`; the probe does not establish a production firmlink signal.
- The current workflow still contains fail-open inherited cleanup: Windows uses `$ErrorActionPreference = 'Continue'`, unchecked mountvol state handling and unconditional `exit 0`; Linux bind cleanup uses `set +e`, best-effort unmount and unconditional `exit 0`; macOS APFS cleanup uses `set +e`, unchecked `hdiutil detach`, best-effort removal and unconditional `exit 0`. Reconcile with the latest hardened PR #72 workflow before integration.
- Exact-head Rust Core Tests lookup for `f9f60251...` returned no pull_request runs; exact-head CI is **UNVERIFIED**. Current live PR #73 head `3531d94a58b69ebc3b691ee44371f446ec603351`; compare #73 -> #75 is diverged 15 ahead / 4 behind at `eb0928ff1519b6c3606823ff41433fbc8ecf2004`. PR #75 remains open/draft/non-mergeable. Formal reviews: 0; inline threads: 0; independent macOS-native review absent.
- **Disposition:** keep PR #75 diagnostic-only and open/draft. No production firmlink enforcement signal or confinement guarantee is established. Require parser overlap/malformed-record tests, current-parent cleanup reconciliation, exact-head Rust/Contract CI, Git-enabled ordered-parent/resolved-tree review and independent macOS-native security review.

## PR #75 fail-visible native fixture cleanup remediation — 2026-12-22

- Reconciled all four native fixture cleanup steps in `.github/workflows/rust-core-tests.yml` with the fail-visible PR #72 workflow. Commit `ab002f8aef5abaca695fb975a0a84bcc2e091b85`; workflow blob `13e1a783712a0138ae9566bbb59c69d249e6e843`.
- Windows cleanup now rejects unknown VHD attachment state, checks DiskPart detach and independently queries image attachment, classifies mountvol exit/stdout/stderr and verifies absence before fixture deletion. Linux bind/ext4 cleanup classify mountpoint status 0/32/other, check unmount and absence, preserve fixtures on unknown/failure and verify removal. macOS APFS cleanup identifies devices by backing-image identity, checks detach and re-queries attachment, independently checks mount table and guards workspace/image deletion.
- Only the four teardown step bodies were changed; the C probe and fixture setup/test invocations were preserved. Committed workflow was re-fetched. Exact-head Rust Core Tests lookup for `ab002f8...` returned no runs; **exact-head CI UNVERIFIED**.
- PR #75 remains open/draft/non-mergeable. The previously recorded C parser finding (name payload must not overlap subsequent fixed FSID/FLAGS fields) remains open on this branch; this workflow-only change does not resolve it. Issue #74 remains open, and no production firmlink signal or containment guarantee is established. Independent macOS-native review and Git-enabled ancestry/resolved-tree audit remain outstanding.
- Review comment: PR #75 cleanup remediation posted 2026-12-22.


## PR #75 parser fixed-field overlap remediation — 2026-12-22

- Updated `scripts/macos-firmlink-record-probe.c` on the PR #75 branch. Implementation commits: `ece1f553ffc31bafcaeb3277b9ba1c0ac1ff40aa` (checked name-payload validation and synthetic tests) and `262c49dd0d0694b1956b495543f9eba5ccef9344` (corrected the synthetic NUL-terminated name fixture).
- Extracted name-reference validation into `validate_name_payload`. It uses subtraction-based record bounds checks, rejects negative offsets and checked-add overflow, requires the payload to begin after the complete fixed FSID/FLAGS region, bounds the payload length, and requires a trailing NUL before copying.
- Added self-test cases for a valid name, overlap into the fixed fields, negative offset, extreme positive offset, truncated payload and missing NUL. The test is invoked alongside the existing outer-frame self-test.
- Exact current PR head is `262c49dd0d0694b1956b495543f9eba5ccef9344`; source blob `9c651767f51ba7c5c68d8f7e997387c27cb573da`. Exact-head pull_request workflow lookup returned no runs. **macOS CI UNVERIFIED**; no local macOS compiler/runtime execution was available in this workflow.
- Scope limitation: this change validates the name payload boundary but does not yet add an explicit missing-returned-attribute-bit fixture or refactor all parser error paths into structured return values. The malformed fixture coverage is therefore improved, not comprehensive. Independent macOS-native review and issue #74's authoritative signal remain outstanding. Keep diagnostic-only; no production firmlink signal or containment claim.


## PR #75 required-attribute fixture follow-up — 2026-12-22

- Added `has_required_record_attributes` and `required_attributes_self_test` to `scripts/macos-firmlink-record-probe.c`. The record parser now rejects a bulk record when any of `ATTR_CMN_NAME`, `ATTR_CMN_FSID` or `ATTR_CMN_FLAGS` is absent from the returned common-attribute mask. Self-tests cover the complete required mask and omission of each required bit.
- Implementation commit: `630656f8c95ec20bb9d74db3dbaae37e10698c9a`; source blob `de7f749c6727763d71198f360e528acbd1b978c2`.
- Exact-head pull_request workflow lookup returned no runs. **macOS CI UNVERIFIED**; no macOS-native compile/run result is claimed. This parser remains diagnostic-only; it does not establish a production firmlink signal or containment guarantee. Independent macOS-native review remains outstanding.
