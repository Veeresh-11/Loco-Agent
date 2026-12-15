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



## Follow-up diagnostic — BSD stat flag surfaces (2026-11-24)

The existing native probe established that `getattrlistbulk`, `getattrlistat`, and `fgetattrlist` returned `SF_NOUNLINK` rather than `SF_FIRMLINK` for the hosted macOS runner's mapped directories. A further diagnostic now records `st_flags` from:
- `fstatat(..., AT_SYMLINK_NOFOLLOW)` on the parent-relative entry;
- `fstatat(..., 0)` on the followed entry; and
- `fstat()` on the opened directory handle.

It records `st_dev` and `st_ino` alongside the flags so the results can be compared with the existing `getattrlist*` output. `AT_SYMLINK_NOFOLLOW` is diagnostic only: firmlinks are not POSIX symbolic links, and this option must not be treated as a firmlink denial primitive.

The Rust Core Tests workflow now runs when `scripts/macos-*.c` changes, so this probe is independently exercised by the macOS runner. This experiment does not change production adapter behavior. Until the exact-head macOS output establishes a reliable distinction, the adapter continues to enforce only the tested handle-derived volume identity boundary and must not claim universal firmlink detection.


### Exact-head BSD stat diagnostic result (PR #100, 2026-11-24)

Rust Core Tests run [45334961812](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45334961812) passed on Ubuntu, Windows, and macOS. On the macOS 26.7.2 (build 25G332, arm64) runner, the new probe compiled with `clang -Wall -Wextra -Werror` and executed successfully. For `/Users`, `/Applications`, and `/Library`, all six queried surfaces reported `0x00100000` (`SF_NOUNLINK`): `getattrlistbulk`, `getattrlistat` with `FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH`, `fgetattrlist`, `fstatat` with `AT_SYMLINK_NOFOLLOW`, followed `fstatat`, and `fstat` on the opened handle. None reported `SF_FIRMLINK` (`0x00800000`). The raw `getattrlistbulk` records showed the requested/returned attribute layout and the `ATTR_CMN_FLAGS` value at the parsed offset, so this result is not explained by a missing returned-attribute bit or an unparsed field.

This closes the current diagnostic comparison of the available BSD `stat` and getattrlist surfaces on this hosted image, but it does not explain the discrepancy with Apple's documented contract. Apple's `getattrlistbulk(2)` manual states that a firmlink directory entry has `SF_FIRMLINK` in `ATTR_CMN_FLAGS`, and Apple's public `FileFlags.firmlink` documentation identifies the corresponding C constant. See [XNU getattrlistbulk(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2) and [Apple FileFlags.firmlink](https://developer.apple.com/documentation/system/fileflags/firmlink).

**Next evidence gate:** obtain an authoritative Apple DTS / Developer Forums explanation for why the documented flag is absent on this live runner, or obtain a reproducible Apple-provided OS firmlink fixture. A user-created APFS volume image is not accepted as a substitute. Until then, keep issue #74 open and treat general firmlink containment as unsupported/unverified. The tested `f_fsid` distinct-volume boundary remains a narrower, independently validated control.


### Follow-up candidate — descriptor path without firmlink resolution (PR #102)

The BSD stat-surface probe did not expose `SF_FIRMLINK`, so a separate native diagnostic now compares `fcntl(F_GETPATH)` with `fcntl(F_GETPATH_NOFIRMLINK)` on the retained root descriptor and each opened mapped-directory descriptor. Apple's XNU public `sys/fcntl.h` defines `F_GETPATH_NOFIRMLINK` as command 102 with the comment “return the full path without firmlinks of the fd”: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/fcntl.h. An Apple Developer Forums discussion reports that, for an open descriptor reached via `/Users/<user>`, `F_GETPATH` returned `/Users/<user>` while `F_GETPATH_NOFIRMLINK` returned `/System/Volumes/Data/Users/<user>`: https://developer.apple.com/forums/thread/120665.

This is a promising handle-associated diagnostic surface and is being tested on the actual hosted runner. It is not yet accepted as a security boundary: the public behavioral guarantees, sandbox behavior, path-length handling, rename/concurrency semantics, and whether its output can safely establish descendant containment still require authoritative confirmation and adversarial tests. Do not use a path-string comparison as production authorization. PR #102 is stacked on PR #100 and remains draft pending exact-head native results.


### Exact-head descriptor-path result (PR #102, 2026-11-24)

The exact-head macOS job in Rust Core Tests run [45335594962](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45335594962) successfully compiled the probe with `clang -Wall -Wextra -Werror` and executed it on macOS 26.7.2 (build 25G332, arm64). For the retained descriptors opened at the root entries, the observed values were:

| Entry | `F_GETPATH` | `F_GETPATH_NOFIRMLINK` |
|---|---|---|
| `/` | `/` | `/` |
| `/Users` | `/Users` | `/System/Volumes/Data/Users` |
| `/Applications` | `/Applications` | `/System/Volumes/Data/Applications` |
| `/Library` | `/Library` | `/System/Volumes/Data/Library` |

This is direct evidence that the API exposes a non-firmlinked path for these opened firmlink directory descriptors on this runner, unlike the tested `st_flags` and getattrlist flag surfaces. Apple's macOS `fcntl(2)` manual describes `F_GETPATH_NOFIRMLINK` as returning the non-firmlinked path and requires a buffer of at least `MAXPATHLEN`: https://man.freebsd.org/cgi/man.cgi?manpath=macOS+26.7&query=fcntl&sektion=2. The XNU header defines command 102: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/fcntl.h.

The Apple Developer Forums discussion that identified this command also notes that it only works on open files and that paths longer than `MAXPATHLEN` are a limitation; the author explicitly asks whether it works in a sandbox, without a confirmed answer in that discussion: https://developer.apple.com/forums/thread/120665. Therefore sandbox availability and error behavior remain open compatibility questions.

**Security interpretation:** the descriptor-associated output is materially stronger diagnostic evidence than a path-based lookup, but the result is still a pathname string. It is not an atomic ancestry proof and must not replace handle-relative operations or mount identity checks. A string prefix comparison alone is not accepted for authorization.

### Rename and replacement experiment

The probe now also opens a temporary directory, records both descriptor paths, renames that directory while keeping the descriptor open, creates a replacement directory at the original name, and queries the original and replacement descriptors independently. It records whether the original descriptor retains its device/inode identity and whether the replacement has a distinct identity. This experiment is intended to establish whether the path strings track the opened vnode across rename/replacement; it does not claim concurrent-race safety.

The rename experiment was added after run #45335594962, so it still requires a fresh exact-head macOS run. Keep PR #102 and issue #74 open until that evidence is reviewed and sandbox/compatibility and security semantics are resolved.


### Descriptor-path rename/replacement fixture (PR #102 follow-up)

A new native CI experiment now opens a temporary directory by descriptor, captures both path forms, renames the directory while retaining the original descriptor, creates a different directory at the old pathname, and then queries both descriptors. The probe asserts:
- the original descriptor's device/inode identity remains unchanged across the rename;
- both path APIs report the moved name for the retained descriptor;
- both path APIs report the original name for the replacement descriptor; and
- the replacement descriptor has a distinct device/inode identity.

The assertions deliberately require a NUL-terminated result in a `MAXPATHLEN`-sized buffer. This follows the macOS `fcntl(2)` manual's documented buffer requirement. This fixture is a sequential rename/replacement test, not a concurrent-race proof. The latest assertion-bearing source commit is `b63b8ca309850ffb615704ccfde728e0f2dd09d3`; exact-head macOS CI is still required before recording its outcome.


### Exact-head rename/replacement result (run #45336024346)

The assertion-bearing head `81dc3e6eba2e0ff8d7f097f3f85935e0819390bc` passed the full Rust Core Tests matrix on Ubuntu, Windows, and macOS. The macOS native diagnostic step completed successfully on macOS 26.7.2 (build 25G332, arm64). Its logs show:
- Before rename, both path APIs returned the temporary directory's `.../before` path.
- After renaming the opened directory to `.../after` and creating a replacement at the old `.../before` path, the retained descriptor returned `/private/tmp/.../after` through `F_GETPATH` and `/System/Volumes/Data/private/tmp/.../after` through `F_GETPATH_NOFIRMLINK`.
- A separately opened descriptor for the replacement returned the `.../before` path through both APIs.
- The original descriptor's device/inode identity remained unchanged; the replacement descriptor had a distinct identity.

This demonstrates sequential rename/replacement tracking for this runner and fixture. It does not establish behavior under concurrent rename races, sandbox restrictions, or all filesystem implementations. Continue to treat path output as diagnostic evidence, not as an atomic authorization check.


### Concurrent rename stress result (PR #102, run #45336267947)

The bounded stress experiment ran on the macOS 26.7.2 (build 25G332, arm64) hosted runner. One writer thread alternated a retained directory between `left` and `right` for 2,000 rename cycles while the main thread made 4,000 paired `F_GETPATH` / `F_GETPATH_NOFIRMLINK` observations on the same open descriptor. The exact log result was:

```
rename_race iterations=4000 path_errors=0 unexpected_paths=0 writer_error=0 writer_errno=0 join_error=0 identity_same=yes
```

The native diagnostic step and full Rust Core Tests matrix passed on Ubuntu, Windows, and macOS in [run #45336267947](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45336267947). The concurrent test observed no API errors, paths outside the two expected names, writer errors, join errors, or descriptor identity changes.

**Scope:** this is bounded empirical coverage on one hosted macOS image. It does not prove all scheduler interleavings, all filesystems/OS versions, sandbox compatibility, or an atomic ancestry guarantee. A pair of path queries is not itself atomic; each result may reflect a different instant during concurrent renames. Keep the signal diagnostic until the adapter can preserve handle-relative authority and fail closed without relying on string-prefix checks.


### Kernel implementation and sandbox compatibility review (2026-11-24)

A source trace of Apple's public XNU tree clarifies what the fcntl command actually asks the kernel to do:

1. `bsd/kern/kern_descrip.c` handles both `F_GETPATH` and `F_GETPATH_NOFIRMLINK` in the same vnode-descriptor branch. For the latter it calls `vn_getpath_ext(..., VN_GETPATH_NO_FIRMLINK)`, with a `MAXPATHLEN` buffer. Source: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/kern_descrip.c
2. `bsd/vfs/vfs_subr.c` maps `VN_GETPATH_NO_FIRMLINK` to `BUILDPATH_NO_FIRMLINK`. Because the fcntl caller does not pass `VN_GETPATH_FSENTER`, the path builder also uses `BUILDPATH_NO_FS_ENTER`; it reconstructs from the kernel's name cache rather than entering the filesystem. Source: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_subr.c
3. `bsd/vfs/vfs_cache.c` shows the path reconstruction running under the shared name-cache lock, which stabilizes vnode parent and mount-covered chains during that reconstruction. The same file documents `BUILDPATH_CHECK_MOVED` as returning `EAGAIN` for a parent-move condition, but the fcntl call's flags do **not** request `VN_GETPATH_CHECK_MOVED`. Sources: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_cache.c

This source trace supports the observed behavior: the command asks for a name-cache-derived descriptor path with firmlink redirection disabled. It does **not** turn the returned string into a retained ancestry capability. The kernel lock protects reconstruction while the syscall runs; it does not hold the namespace stable for a later filesystem operation after the syscall returns. The bounded stress test is empirical support for expected behavior, not a proof of every race or interleaving.

#### Sandbox caveat

A public WebKit WebProcess sandbox profile has a command allowlist for `system-fcntl` that includes `F_GETPATH` but does not list `F_GETPATH_NOFIRMLINK`: https://github.com/WebKit/WebKit/blob/main/Source/WebKit/WebProcess/com.apple.WebProcess.sb.in. This is not proof that every App Sandbox profile denies command 102, but it is concrete evidence that sandbox policy may be command-specific and that success in an unsandboxed GitHub Actions runner cannot establish availability in LOCO's eventual process sandbox. Apple's App Sandbox documentation also explains that operations outside granted capabilities are prohibited: https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox.

**Required before production use:** run a signed, representative sandboxed LOCO helper under the actual intended entitlements/profile; record whether command 102 is allowed, and fail closed if unavailable. Do not add a broad sandbox exception solely to make the diagnostic pass without a security review. Keep path-length handling fail-closed because the documented buffer is `MAXPATHLEN`.


### Command-specific Seatbelt policy experiment (PR #102, run #45337196884)

A second native helper runs under a deliberately restrictive Seatbelt profile. The profile explicitly denies the `system-fcntl` operation class and then allows only `F_GETPATH`. It opens a temporary directory descriptor and verifies:
- `F_GETPATH` succeeds under the profile;
- `F_GETPATH_NOFIRMLINK` fails with `EPERM` or `EACCES`.

The exact macOS runner output was:

```
sandbox_probe getpath=success nofirmlink_result=denied_or_failed nofirmlink_errno=1
```

The first profile iteration omitted the explicit `(deny system-fcntl)` rule; both commands then succeeded. The test was corrected to deny the operation class before allowing the one command. The corrected profile passed on the next exact head.

The latest CI uses the absolute system binary `/usr/bin/sandbox-exec` rather than resolving it through `PATH`. This is a CI-only diagnostic harness; LOCO does not depend on `sandbox-exec` at runtime.

**Interpretation:** Seatbelt can distinguish the two fcntl commands, and a profile that permits `F_GETPATH` may still deny `F_GETPATH_NOFIRMLINK`. This confirms the sandbox compatibility concern is real.

**Deployment gap:** review of the current extension package plus PR #93 (Rust child process) and PR #94 (TypeScript parent client) found no LOCO-owned `.entitlements` file or declared App Sandbox profile. The sidecar is designed to be spawned by the VS Code extension host and inherits the host process's sandbox context. Until the supported VS Code distribution/deployment model and its signing/entitlements are selected, there is no representative LOCO sandbox profile to test. The custom Seatbelt test must not be presented as proof of behavior under every VS Code host.

Before using command 102 in production, test the packaged sidecar inside each supported host/deployment configuration. If the command is denied, fail closed or retain only the already-validated distinct-volume guard; do not weaken the host sandbox to force success.


### Official VS Code host scope and actual sandbox decision

The current LOCO package targets a VS Code extension (`engines.vscode`) and PRs #93/#94 design the Rust authority as a child process spawned directly by the extension host. There is no LOCO-owned macOS app bundle or entitlements file in the reviewed package/sidecar changes.

A current Microsoft VS Code upstream issue states that the official VS Code macOS app is not App Sandbox-enabled (`com.apple.security.app-sandbox` is absent): https://github.com/microsoft/vscode/issues/307364. This is consistent with Apple's guidance that App Sandbox is an explicit code-signing entitlement and that embedded child tools inherit a sandbox only when launched from a sandboxed app with the appropriate helper configuration: https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app.

**Initial support boundary:** treat the official Microsoft VS Code desktop distribution as the baseline host. Do not assume the same result for VSCodium, Cursor, other VS Code forks, App Store distributions, remote extension hosts, or enterprise-wrapped builds. The runtime capability must still be probed and failures must be explicit. If a supported host imposes a sandbox that denies command 102, the adapter must fail closed for any operation that requires firmlink detection; it must not weaken the host sandbox.

The custom Seatbelt CI helper is only a negative test of command-specific denial, not a substitute for inspecting the actual host's code-signing entitlements and exercising the packaged sidecar in that host. Apple documents `codesign -dvvv --entitlements - <app>` as a way to inspect whether App Sandbox is enabled: https://developer.apple.com/documentation/security/protecting-user-data-with-app-sandbox.

### Pinned sandbox test exact-head result

The workflow now invokes `/usr/bin/sandbox-exec` by absolute path. Latest head `dcc7495ee0c954758130412a2c782e6b62e4bfe3` passed Ubuntu, Windows, and macOS in [run #45337375932](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45337375932). The sandbox helper verifies that command 50 succeeds and command 102 is denied with `EPERM` under the explicit command allowlist. The test uses no production runtime dependency on `sandbox-exec`.


### Parent-entry metadata probe — no pre-open signal found (run #45339440539)

A follow-up probe requested `ATTR_CMN_FSID`, `ATTR_CMN_FILEID`, `ATTR_CMN_PARENTID`, and `ATTR_CMN_FLAGS` through both `getattrlistbulk` and `getattrlistat(FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH)` for `/Users`, `/Applications`, and `/Library`. It compared those returned values with the root directory and a separately opened target descriptor.

On macOS 26.7.2 (build 25G332, arm64), both APIs returned the target's FSID and file ID, not a distinct parent-volume entry identity. The parent ID was `2`, which also matched the root inode value and did not distinguish the firmlink. The flags remained `0x00100000` (`SF_NOUNLINK`), not `SF_FIRMLINK`.

Representative `/Users` output:

```
getattrlistat_entry_metadata path=Users root_ino=2 entry_fileid=18483 entry_parentid=2 flags=0x00100000 root_fsid=16777232:26 entry_fsid=16777226:26 parent_matches_root=yes
getattrlistat_target_metadata path=Users target_ino=18483 target_fsid=16777226:26 entry_fsid_matches_target=yes
bulk_identity name=Users root_ino=2 entry_fileid=18483 entry_parentid=2 target_ino=18483 flags=0x00100000 root_fsid=16777232:26 entry_fsid=16777226:26 target_fsid=16777226:26 parent_matches_root=yes entry_fsid_matches_root=no entry_fsid_matches_target=yes
```

The exact-head Rust Core Tests run [#45339440539](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45339440539) passed Ubuntu, Windows, and macOS. The probe therefore confirms that these two metadata APIs, with these attributes and no-follow options, do not expose a distinct pre-open firmlink entry identity on this runner.

**Decision:** do not use `ATTR_CMN_FSID`, `ATTR_CMN_FILEID`, or `ATTR_CMN_PARENTID` from these calls as a pre-open firmlink signal. The `F_GETPATH_NOFIRMLINK` adapter check remains a post-open, pre-content supplementary containment signal only. Issue #74's requirement for a reliable signal read without traversing the target remains unresolved; seek authoritative Apple DTS guidance or another native entry-level API/fixture.


### Legacy `getdirentriesattr` candidate — unsupported on hosted APFS (run #45339809143)

The documented legacy directory enumeration API `getdirentriesattr(2)` is described by its manual as returning `SF_FIRMLINK` for a firmlink entry and entry attributes rather than target attributes. It is deprecated since macOS 10.10 and only supported by some volume implementations. Manual: https://keith.github.io/xcode-man-pages/getdirentriesattr.2.html

The native probe attempted it on the hosted macOS root volume with `ATTR_CMN_NAME | ATTR_CMN_FLAGS`. It returned:

```
getdirentriesattr error=45 unsupported_on_volume
```

The exact-head Rust Core Tests run [#45339809143](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45339809143) passed on Ubuntu, Windows, and macOS. The API is therefore unavailable on the APFS runner used for the macOS acceptance tests and cannot be used as the supported APFS pre-open signal. The probe records the unsupported result without failing the build.

**Decision:** do not use `getdirentriesattr` in the adapter. The pre-open firmlink-entry signal remains unresolved on the tested APFS environment.


### Extended common no-firmlink path attribute probe (run #45340410986)

XNU defines `ATTR_CMNEXT_NOFIRMLINKPATH` in the extended common-attribute bitmap (`attrlist.forkattr` with `FSOPT_ATTR_CMN_EXTENDED`). The XNU implementation computes it from the vnode with `attrlist_build_path(..., BUILDPATH_NO_FIRMLINK)`; the manual describes it as the path of the filesystem object with firmlinks removed. It is not a boolean firmlink-entry flag.

The native probe requested this attribute through both `getattrlistat` and `getattrlistbulk`. On macOS 26.7.2 (build 25G332, arm64), both returned the Data-volume target path for all three root entries:

```
bulk_extended name=Library flags=0x00100000 nofirmlink_path=/System/Volumes/Data/Library
bulk_extended name=Users flags=0x00100000 nofirmlink_path=/System/Volumes/Data/Users
bulk_extended name=Applications flags=0x00100000 nofirmlink_path=/System/Volumes/Data/Applications
extended_nofirmlink path=Users flags=0x00100000 resolved_path=/System/Volumes/Data/Users
extended_nofirmlink path=Applications flags=0x00100000 resolved_path=/System/Volumes/Data/Applications
extended_nofirmlink path=Library flags=0x00100000 resolved_path=/System/Volumes/Data/Library
```

The same bulk records still report `SF_NOUNLINK`, not `SF_FIRMLINK`; the separate identity probe shows their FSID/file ID match the opened Data-volume targets. The extended path therefore confirms the canonical no-firmlink path of the returned vnode, but does not expose a distinct entry identity or a documented pre-traversal signal. It must not be treated as proof that APFS returned the firmlink placeholder rather than the target vnode.

The XNU `getattrlistbulk(2)` manual says a firmlink directory entry should have `SF_FIRMLINK` and that bulk attributes should describe the firmlink rather than its target. The hosted runner's observed target identity/path remains inconsistent with that documented behavior. `getdirentriesattr(2)` is not a fallback: the volume returns `ENOTSUP` (45), which the manual explicitly documents for unsupported volumes.

**Decision:** keep `ATTR_CMNEXT_NOFIRMLINKPATH` as diagnostic evidence only. It is a path of the vnode returned by the API, not a pre-open entry-level firmlink bit. The acceptance requirement for a reliable signal read without traversing the target remains unresolved. Exact-head Rust Core Tests [#45340410986](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45340410986) passed Ubuntu, Windows, and macOS.


### Bulk extended-path controls and exact-head result (run #45340686612)

The native bulk probe now checks three mapped entries and two stable ordinary-directory controls. On macOS 26.7.2 (build 25G332, arm64), `ATTR_CMNEXT_NOFIRMLINKPATH` returned:

```
bulk_extended name=usr flags=0x00088000 nofirmlink_path=/usr expected=/usr match=yes
bulk_extended name=Library flags=0x00100000 nofirmlink_path=/System/Volumes/Data/Library expected=/System/Volumes/Data/Library match=yes
bulk_extended name=System flags=0x00080000 nofirmlink_path=/System expected=/System match=yes
bulk_extended name=private flags=0x00108000 nofirmlink_path=/System/Volumes/Data/private expected=/System/Volumes/Data/private match=yes
bulk_extended name=Users flags=0x00100000 nofirmlink_path=/System/Volumes/Data/Users expected=/System/Volumes/Data/Users match=yes
bulk_extended name=Applications flags=0x00100000 nofirmlink_path=/System/Volumes/Data/Applications expected=/System/Volumes/Data/Applications match=yes
bulk_extended mapped_entries_found=4 normal_entries_found=2
```

The `/private` entry is itself listed in `/usr/share/firmlinks` as `/private\tprivate`; it is a directory, not a POSIX symlink (`fstatat(AT_SYMLINK_NOFOLLOW)` reports mode `040755` and `S_ISLNK=no`). A follow-up `getattrlistat` request with `FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH` still returns the firmlink directory, and `ATTR_CMNEXT_NOFIRMLINKPATH` reports `/System/Volumes/Data/private`. This confirms that `FSOPT_NOFOLLOW_ANY` prevents symbolic-link traversal but does not block firmlinks. The `/System` and `/usr` controls return their expected unchanged paths; all four mapped entries return their Data-volume no-firmlink paths.

This gives a reproducible *pre-application-open path observation* during directory enumeration, but the returned value remains a path for the vnode produced by the filesystem's bulk operation. Public XNU source documents the intended `SF_FIRMLINK` entry flag and firmlink-entry metadata behavior, while the hosted APFS runner still reports target FSIDs/file IDs and `SF_NOUNLINK`. Without APFS implementation source or an Apple-provided same-volume fixture, we cannot prove that the bulk call observes the firmlink entry without internally traversing to its target. Do not promote the path comparison to the authorization boundary.

The exact head [5c56d25](https://github.com/Veeresh-11/Loco-Agent/commit/5c56d25557c0c0ddf160a4466e4554191a46741c) passed Ubuntu, Windows, and macOS in [run #45341558203](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45341558203). macOS recorded 96 unit tests passed and one ignored nested-volume fixture.


### Extended common attribute — pre-open firmlink path signal validated (PR #103)

A native probe now requests `ATTR_CMNEXT_NOFIRMLINKPATH` in the extended common-attribute namespace using `FSOPT_ATTR_CMN_EXTENDED`. For the parent-relative `getattrlistat` query it also uses `FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH`. The query is performed before opening the child descriptor.

On macOS 26.7.2 (build 25G332, arm64), both `getattrlistbulk` and `getattrlistat` returned the following exact paths:

| Entry | Firmlink-free path |
|---|---|
| `/Users` | `/System/Volumes/Data/Users` |
| `/Applications` | `/System/Volumes/Data/Applications` |
| `/Library` | `/System/Volumes/Data/Library` |
| `/private` | `/System/Volumes/Data/private` |
| `/System` | `/System` |
| `/usr` | `/usr` |

The probe asserts all six values, so it distinguishes the four actual firmlink mappings from two ordinary directory controls. The `SF_FIRMLINK` bit remains absent; this path attribute is a separate native signal and does not treat `SF_NOUNLINK` as equivalent.

XNU's `attrlist_build_path` routes this attribute through `build_path(..., BUILDPATH_NO_FIRMLINK)`. The vnode path builder explicitly avoids firmlink redirection while reconstructing the path:
- https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_attrlist.c
- https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_cache.c
- https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/attr.h

PR #103 consumes the attribute before each descendant `openat`, compares the returned path to the parent's firmlink-free path plus the child name, and returns `FirmlinkBoundary` on mismatch. It then cross-checks the opened descriptor with `F_GETPATH_NOFIRMLINK` and retains the `f_fsid`/handle-relative checks. The macOS regression tests verify pre-open denial, ordinary-directory acceptance, a workspace rooted beneath `/Users`, malformed-record rejection, and concurrent queries without shared directory offsets.

This is a pre-open metadata/path query: it does not acquire the target file descriptor or read target content. The kernel still resolves the requested directory entry and reconstructs its vnode path; the claim is not that the kernel performs zero namei/vnode traversal.


### Current-head branch review — PR #102 / `investigate/macos-fcntl-nofirmlink` — 2026-12-10

#### Reviewed scope and ancestry

- Current branch/PR head: `cdaf70e0fa835f8df61ae13148721f782bcbe779`; PR #102 remains open/draft. Changed files: `.github/workflows/rust-core-tests.yml`, this security document, `scripts/macos-fcntl-sandbox-probe.c`, and `scripts/macos-firmlink-record-probe.c`.
- The current head is one documentation-only commit beyond `e099f047cc37bdcbe19475c5358aef55d12fc737`; the PR contains 42 commits relative to its recorded base/merge base `c212b45a15053482473fb8c2e34e6dc5ecb3b3b6`.
- Live base branch `investigate/macos-stat-firmlink-flags` has advanced to `52202489cb1deafe0cadf8e45b6c4a906a5ce7b2`. Comparing the live base to this PR head is 42 ahead / 41 behind, diverged at the recorded merge base. The PR's base SHA is stale; Git-enabled resolved-tree reconciliation remains required.

#### Static review findings

- Reviewed the command-specific Seatbelt probe, the `F_GETPATH`/`F_GETPATH_NOFIRMLINK` descriptor-path and rename/concurrency experiments, and the extended `ATTR_CMNEXT_NOFIRMLINKPATH`/`getattrlistat` record parsing and workflow invocation.
- The diagnostic correctly distinguishes command 102 from `F_GETPATH`: the sandbox profile denies `system-fcntl` then allows only `F_GETPATH`; the helper treats `EPERM`/`EACCES` for command 102 as the expected restricted-profile outcome. This proves the test profile can deny the command; it does not establish the policy of every VS Code host or production deployment.
- The extended-path probes validate returned-attribute masks, record lengths, attribute-reference bounds, maximum path length and NUL termination, and compare mapped firmlink entries with ordinary-directory controls. The evidence supports a pre-open metadata/path observation on the tested macOS runner, not a retained ancestry capability or atomic authorization primitive.
- **Test-harness hardening finding:** in `probe_extended_nofirmlink_path_at` (and the corresponding bulk-record path parser), the `attrreference_t` target is checked for nonnegative/in-record bounds and NUL termination, but the parser does not require the payload start to be at or after the end of the `attrreference_t` itself. A malformed offset could point back into the record header/metadata and still pass if the selected bytes happen to be NUL-terminated. Add an explicit lower bound (`path_start >= offset + sizeof(path_ref)`) before accepting the record; apply the equivalent bound to the bulk parser. This is a diagnostic parser robustness issue, not a finding in the production Rust adapter.
- **Diagnostic assertion limitation:** the concurrent rename test accepts any returned path ending in `/left` or `/right`; it does not assert the expected temporary parent path. Strengthen it to compare the complete expected parent plus leaf so an unrelated path with the same suffix cannot satisfy the test. The two fcntl calls are separate observations and must not be described as an atomic pair.
- The PR is diagnostic-only: it does not itself wire the path attribute into the production snapshot adapter. PR #103/#104 are separate implementation work and must be reviewed independently. Do not promote path-string prefix checks to the authorization boundary; retain handle-relative opens and post-open volume/identity checks.

#### Exact-head validation and review state

- Rust Core Tests run [#45343331492](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45343331492) checked out exact head `cdaf70e0fa835f8df61ae13148721f782bcbe779` and passed Ubuntu, Windows and macOS jobs. The macOS job compiled and ran the native probes, passed the explicit command-specific Seatbelt test, and completed the nested APFS mount fixture and cleanup.
- No exact-head TypeScript CI or Contract Validation run was returned for this documentation-inclusive head. Earlier successful runs in the PR body are historical and do not replace missing current-head checks.
- Formal PR reviews: 0; inline review threads: 0. One PR conversation comment exists, but it is not an independent approval.

**Disposition:** scoped static review is complete with two diagnostic-harness hardening recommendations. PR #102 remains draft/open and not security acceptance. Before integration, fix the malformed-attribute offset lower-bound check, tighten the concurrent-path assertion, reconcile the advanced base with a Git-enabled resolved-tree audit, run all applicable exact-head workflows, and obtain independent macOS-native security review. Keep firmlink-sensitive capture disabled unless the separate production adapter enforces the pre-open signal and retains fail-closed handle-relative checks.




### PR #102 current-head review refresh — 2026-12-14

Reviewed PR #102 at live head `32717a4d68f6e4ec19c7d57bf5eaa35d50744927`, including the current workflow, descriptor-path probe, extended attribute parser, sandbox probe and existing review history.

#### Findings
1. **APFS teardown is not fail-closed.** The nested APFS cleanup still uses `set +e`, ignores the result of `hdiutil detach -force`, removes the sparse-image file regardless of detach success, and exits zero unconditionally. A failed detach can therefore leave the volume mounted while the workflow reports success and removes the backing image. Cleanup must verify the mount is absent before removing the image and return nonzero if detach or verification fails.
2. **Attribute payloads can overlap other fixed fields.** `attrref_payload_bounds()` ensures a payload begins after its own reference and stays inside the record. The callers do not consistently reserve the complete fixed-field region or reject payload intersections with later fields. In `dump_record()`, the name payload lower bound does not reserve the optional flags word. In bulk extended parsing, the name payload is not checked against the flags and no-firmlink-path reference region. Extend every parser to compute the checked fixed-field end first, reject every payload/fixed-field intersection and reject sibling payload overlap; add malformed synthetic fixtures.
3. **Concurrent rename test does not prove reader/writer overlap.** The current test starts the writer with `pthread_create` and relies on `sched_yield`, but it has no synchronization proving at least one path observation happened while the writer was active. Add a deterministic start/active handshake and assert observed overlap, while retaining the exact absolute-path assertions.

#### Validation and disposition
- Exact-head Rust Core Tests lookup for `32717a4d68f6e4ec19c7d57bf5eaa35d50744927`: no `pull_request` run and no combined status context returned. Historical run #45343331492 is for older head `cdaf70e0...` and does not validate this current head. Exact-head CI is **UNVERIFIED**.
- PR #102 remains draft/open and non-mergeable; the declared base has advanced. Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation is required.
- No formal review submissions or inline review threads were present. The current findings were posted as PR conversation comment #7703316204. This self-review is not independent macOS security approval.
- The Seatbelt probe establishes that a profile can deny command 102 while allowing `F_GETPATH`; it does not establish policies for all VS Code hosts/deployments. The returned path remains a diagnostic string, not an atomic ancestry capability. Issue #74 remains unresolved.

**Disposition:** keep #102 draft/open and diagnostic-only until teardown safety, parser overlap validation, deterministic race-test synchronization, exact-head CI and independent native review are complete. Do not merge, close, rebase, retarget, force-update or delete the branch.

### PR #102 diagnostic parser and rename-oracle hardening — 2026-12-12

- Addressed the two scoped test-harness findings recorded above in `scripts/macos-firmlink-record-probe.c`.
- Added a shared `attrref_payload_bounds` validator and applied it to the diagnostic `attrreference_t` name/path payloads. It now requires the signed relative offset to begin after the reference structure itself, rejects negative/overlapping offsets, checks payload length against the record boundary and caller limit, and rejects empty payloads before any pointer arithmetic or copy.
- Added a small synthetic bounds self-check executed before the native probe. It covers a valid reference and rejects header overlap, negative offsets, record overrun and zero-length payloads.
- Tightened the concurrent rename stress oracle: it now compares both descriptor path outputs against the exact two expected absolute paths, not merely a `/left` or `/right` suffix. Expected paths are built from `realpath()` of the created temporary root so the `/tmp` to `/private/tmp` alias on macOS does not create a false mismatch.
- Source commit: `971c38bebd33df98067c5b8e6d06a34f68ded18e`.
- Exact-head Rust Core Tests / combined status lookup for this source commit: **0 runs / 0 status contexts**. A previous workflow run observed on the prior docs-inclusive head had Linux and Windows success but the macOS job was cancelled; it is not accepted as a successful matrix. No macOS compile/runtime validation is claimed for this change yet.
- PR #102 remains open/draft/non-mergeable, has no formal review submissions or inline review threads, and retains a stale/diverged base. The change hardens diagnostic parsing and test assertions only; it does not make path strings an authorization boundary or establish universal firmlink containment. Independent macOS security review and Git-enabled ancestry/resolved-tree audit remain required.

**Disposition:** both previously recorded test-harness findings are addressed in source; exact-head macOS CI and independent review remain pending. Keep PR #102 draft/open.


### PR #102 — exact-current-head remediation pass — 2026-12-15

The current diagnostic branch has been updated in response to the three findings recorded in PR conversation comment #7703316204.

#### APFS fixture teardown
- The Detach nested APFS volume fixture step now uses set -euo pipefail; it no longer masks hdiutil detach failures or exits successfully unconditionally.
- If the expected mount remains after detach, the step exits nonzero and preserves the sparse-image backing file.
- Before removing the backing image, it checks hdiutil info and fails closed if the image remains attached. The mountpoint/workspace are removed only after the mount is absent.

#### Diagnostic record parser layout validation
- attrref_payload_bounds now receives the final fixed-field end for the record variant. It rejects payloads that begin before that boundary, in addition to negative/backward offsets, empty payloads, record overruns and caller-limit overruns.
- Every diagnostic attrreference_t consumer now reserves its complete fixed metadata layout before accepting a payload:
  - root dump_record: optional entry error, name reference and optional flags;
  - bulk identity: name reference, FSID, flags, file ID and parent ID;
  - bulk alias and extended no-firmlink records: name reference, flags and path reference;
  - single-entry extended-path query: flags and path reference;
  - deprecated getdirentriesattr: name reference and flags.
- Bulk alias/extended records additionally reject overlap between the name and path payload ranges. The range-overlap helper treats arithmetic overflow as overlap/failure.
- The synthetic self-check now covers payload overlap with flags, later path-reference metadata, the bulk identity metadata region, sibling name/path payload overlap, negative offsets, record overrun and empty payloads. It runs before the native probe.

#### Deterministic rename reader/writer coordination
- The writer and reader now use a mutex/condition-variable start handshake.
- The writer completes its first rename before marking the mutation phase active, then waits for a reader observation while active. The reader waits for that active signal, performs the descriptor-path observation under the synchronization lock, increments overlap_observations and wakes the writer.
- The remaining bounded rename loop and path observations continue concurrently. The test fails unless at least one observation was recorded while the writer-active phase was set, and still requires exact expected absolute paths, zero path errors, zero unexpected paths, successful writer/join and stable descriptor identity.

#### Commits and validation
- Source hardening commits: d4a63165b02275acdc05efa975960ed699098bf7 and d2b3518b7f9b1ad8794d9293594953337a4961a4.
- APFS teardown workflow commit: 628a1fbd25d3e3c1b520fc3a6ac561a87e77516b.
- These are diagnostic/test-harness changes only. They do not establish a pathname authorization boundary, universal firmlink containment or an atomic ancestry proof.
- Exact-head Actions lookup for the implementation commits returned no pull-request workflow runs at the time of this record. A docs-inclusive follow-up commit is being used to request fresh validation. No macOS native compile/runtime success is claimed until the exact current head's macOS job completes and its logs are inspected.
- PR #102 remains draft/open. Independent macOS security review, supported macOS/filesystem/sandbox matrix, same-volume firmlink evidence, issue #74 disposition and Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation remain outstanding.

**Disposition:** the three requested source/workflow remediations are implemented in the branch. Acceptance remains pending exact-head Rust/Contract CI and independent native review; keep PR #102 draft/open.


### PR #102 current-head review — 2026-12-15

- Re-fetched PR #102 at head `fb8fcd948a3a97e2bd13c9e33060fc1267d8a8dd`; reviewed the complete current patch and re-read the C diagnostic parser, descriptor-path probes and macOS workflow. Current source blob for `scripts/macos-firmlink-record-probe.c`: `ee6e39932d225c652d5aa08961ea8a5f6d4ed34f`; workflow blob before this pass: `aa513aa7456cb5131b2d0ee9d46c718030c78cf2`.
- Confirmed the three previously recorded findings are addressed in source: fixed-field ends are reserved by the shared attrreference validator across record variants; sibling name/path payload overlap is rejected; the synthetic self-check covers fixed metadata and sibling overlap; the concurrent rename test uses a condition-variable handshake and requires a reader observation during the writer-active phase; exact absolute paths are checked.
- **New teardown finding:** the current APFS cleanup used `if [[ -e "$image" ]] && hdiutil info | grep -Fq "$image"; then`. Because this is an `if` condition, a failed `hdiutil info`/pipeline is treated as “not attached”; `set -e` does not make that unknown state fatal. The image could therefore be removed without proving attachment absence. It also matches a textual path rather than validating backing-image identity.
- **Remediation applied:** replaced the cleanup step with the plist-backed fail-closed procedure used by the Windows mount-boundary workflow. It checks `hdiutil info -plist` exit/parse/schema, canonicalizes and matches the backing image path, validates system-entity/device records, detaches all matching devices (including attached-but-unmounted images), re-queries and requires zero matching devices, independently checks mount-table absence, then verifies fixture deletion. Unknown state preserves the image and fails the job.
- Workflow commit: `6cd9784037f1bc3efe05fb0decc1d341952045d7`; workflow blob: `7d2b0be10915465de1d3b43b6194b4663481a5f7`. This is a CI cleanup hardening change; the native C source blob was unchanged in this commit.
- Exact-head Rust Core Tests and Contract Validation lookup for prior head `fb8fcd948a3a97e2bd13c9e33060fc1267d8a8dd` returned no workflow runs. The new workflow commit has not yet been validated by hosted macOS execution. **Exact-head CI/runtime validation remains pending; no success is claimed.**
- Formal PR review submissions: 0; inline review threads: 0; independent macOS-native security review absent. PR #102 remains open/draft/non-mergeable; base ancestry is stale/diverged. Issue #74, same-volume firmlink evidence, supported macOS/filesystem/sandbox matrix, and Git-enabled ordered-parent/unique-commit/resolved-tree reconciliation remain open.

**Disposition:** the prior parser/race-test remediations are source-reviewed; the newly found APFS teardown unknown-state defect is source-remediated with plist-backed attachment verification. Keep PR #102 diagnostic-only and draft/open pending exact-head CI, native runtime evidence, ancestry reconciliation and independent review. Do not infer firmlink authorization or atomic ancestry from pathname strings.
