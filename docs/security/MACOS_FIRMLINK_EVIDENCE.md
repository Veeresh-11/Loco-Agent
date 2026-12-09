# macOS firmlink native evidence reconciliation

**Status:** investigation only; no production authorization guarantee is added by this document.

## Documented API contract

The public XNU `getattrlistbulk(2)` manual says:

- the call returns attributes for directory entries;
- a firmlink directory entry has `SF_FIRMLINK` in `ATTR_CMN_FLAGS`; and
- the attributes returned for that entry describe the firmlink, not its target.

Source: [Apple XNU getattrlistbulk(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2).

Apple's `FileFlags.firmlink` documentation identifies the corresponding C constant as `SF_FIRMLINK`: [Apple Developer Documentation](https://developer.apple.com/documentation/system/fileflags/firmlink).

## What the hosted runner has actually shown

The issue #74 investigation records exact-head runs on macOS 26.7.2 (build 25G332, arm64). For the known root mappings `/Users`, `/Applications`, and `/Library`, the BSD metadata surfaces returned `0x00100000` (`SF_NOUNLINK`), not `0x00800000` (`SF_FIRMLINK`). The diagnostic compared bulk attributes, `getattrlistat`, `fgetattrlist`, no-follow/follow `fstatat`, and `fstat` on opened handles. The recorded probe also reported the returned attribute bitset and raw record bytes, so the recorded result was not explained by the flag bit being omitted from the returned set.

Sources and exact runner records:
- [Issue #74 native investigation](https://github.com/Veeresh-11/Loco-Agent/issues/74)
- [PR #100 BSD stat diagnostic](https://github.com/Veeresh-11/Loco-Agent/pull/100)
- [Run 45334961812](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45334961812)

The separate `ATTR_CMNEXT_NOFIRMLINKPATH` experiment recorded these bulk results on the same hosted macOS image:

| Entry | `ATTR_CMN_FLAGS` | no-firmlink path |
|---|---:|---|
| `Users` | `0x00100000` | `/System/Volumes/Data/Users` |
| `Applications` | `0x00100000` | `/System/Volumes/Data/Applications` |
| `Library` | `0x00100000` | `/System/Volumes/Data/Library` |
| `private` | `0x00108000` | `/System/Volumes/Data/private` |
| `System` | `0x00080000` | `/System` |
| `usr` | `0x00088000` | `/usr` |

Source: [Issue #74 bulk extended-path result](https://github.com/Veeresh-11/Loco-Agent/issues/74#issuecomment-7124124696).

These observations distinguish the mapped entries from the ordinary controls by their no-firmlink path values, but they do not explain why `SF_FIRMLINK` is absent or prove the complete kernel traversal/race property required for a general authorization guarantee.

## Fixture limitation

Apple's Filesystems lab answer states that firmlinks cannot be created by end users and are currently reserved to the system. A user-created APFS image or an ordinary symlink is therefore not a valid substitute for an OS-provided firmlink fixture.

Source: [Apple Developer Forums — Filesystems lab Q&A](https://developer.apple.com/forums/thread/117521).

Apple's WWDC19 explanation describes firmlinks as one-to-one mappings used to connect the system and data volumes, and says they cannot cross a volume-group boundary: [What's New in Apple File Systems](https://developer.apple.com/videos/play/wwdc2019/710/).

## Probe and CI changes in this PR

The native C probe now requests `ATTR_CMNEXT_NOFIRMLINKPATH` through the extended common-attribute mode of `getattrlistbulk`, reports both the raw common flags and returned no-firmlink path, and includes `/private` and ordinary `/System` and `/usr` controls. It remains diagnostic: it does not turn `SF_NOUNLINK`, a path string, or any other marker into `SF_FIRMLINK`.

The Rust Core Tests workflow now triggers when `scripts/macos-*.c` changes. Previously the workflow's path filters omitted the probe directory, so a probe-only edit could fail to schedule the native macOS job.

## Acceptance decision

- Do not infer `SF_FIRMLINK` from `SF_NOUNLINK`, `sunlnk`, or a path difference.
- Do not create a fake firmlink fixture or treat a user-created APFS image as equivalent.
- Keep issue #74 open until the documented flag discrepancy is explained by authoritative Apple guidance or a supported OS-provided fixture is available.
- Keep the workspace-read capability unsupported/unverified for the unresolved property. Preserve existing fail-closed behavior and the separately tested distinct-volume boundary.
- Require independent security review before merging the workspace-read stack.


## Review follow-up — 2026-11-27

A scoped review of the complete PR #106 patch found that the diagnostic C record parser checked that the no-firmlink path payload was inside the record and NUL-terminated, but did not require its start to follow the attrreference_t itself. It also did not require an absolute path or prevent the name payload from overlapping the path payload. These checks matter even in a diagnostic probe: malformed offsets could otherwise be interpreted as plausible path evidence.

The probe is hardened in commit `fbf79969c4a2ad73eef9fbc371e6602d70534d4e`:

- require the name payload to start after the name reference and the subsequent fixed fields;
- require the no-firmlink path payload to start after its own reference;
- require an absolute, exactly NUL-terminated path with no embedded NUL;
- reject overlap between the name and no-firmlink path payloads.

This changes only diagnostic record validation; it does not alter adapter authorization or reinterpret any filesystem flag. Exact-head CI for the new commit must complete before the probe change is considered validated. The previous run #45344892209 applies to the earlier head only.


### CI finding and correction

The first exact-head run after the parser hardening exposed a compile error in the diagnostic C probe: the name-range variables were scoped inside the optional name-attribute block but referenced later during the path-overlap check. The macOS job failed at the clang compile step before running the native probe. Corrected in code commit `e4fa7d51a0ab56040d7caa3d13fd4afe3820d306` by retaining the name start/length in the enclosing record scope and applying the absolute-path check. The failed run is [#45984098897](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45984098897); its failure is a real compile regression in the review fix, not a runner issue. A new exact-head run is required.


## Diagnostic parser follow-up — 2026-11-27

A subsequent source review found that the name payload lower bound reserved the flags word and extended-path reference unconditionally, although the parser has branches for records where those attributes are omitted. It also accepted an embedded NUL before the final name terminator. Both conditions are now handled in commit `b9361b2e1c4303e6b9f8bf9edfac98e4dca0776f`: the fixed-field reservation follows the returned-attribute bitmap, and the name must be exactly NUL terminated. This is parser robustness only; it does not change the diagnostic meaning of flags or paths. Exact-head CI is pending.


## Exact-head CI and dependency refresh — 2026-11-27

PR #106 updated head `ba088e03e610e5c835f6b131b90a22ac75334877` passed Rust Core Tests run [#45997726375](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45997726375) on Ubuntu, Windows and macOS. The parser robustness fixes are validated by that matrix; the flag semantics discrepancy remains unresolved.

PR #107 has been reconciled onto the validated #106 head in merge commit `e013d8e0fa5be7e14e0a4ed38a50bfe5cdeda5bb`. Exact-head Contract Validation [#45998186236](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45998186236) was in progress and Rust Core Tests [#45998186291](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45998186291) queued at the last poll. These workflows must complete on the reconciled commit before #107 is considered CI-green.


## Closed candidate audit — PR #105 bulk parser hardening (2026-12-05)

Audited the complete unique diff of closed PR #105 at head `e5aa965e1e994012a3d766c720acf541c533b387`. It is not safe to resurrect or merge. The parser requires `ATTR_CMN_ERROR` in every returned record, while the XNU `getattrlistbulk(2)` sample conditionally checks the returned bit before consuming the error field. It limits the UTF-8 name payload to 256 bytes, while XNU `getattrlist(2)` specifies up to `NAME_MAX * 3 + 1` bytes (766 on Darwin). It also omits 4-byte attribute-reference/payload alignment checks.

PR #107 is not an ancestry descendant of #105 (35 ahead / 4 behind from common base `87ddb5e136f104007d7192af5acab38144c8b97c`), but independently replaces the parser with optional error handling, the 766-byte name bound and alignment validation. Thus #105 is semantically superseded, not commit-integrated. Keep the closed branch in the register until final secondary unique-diff/ancestry audit; do not delete it yet.

Reference contracts: [XNU getattrlistbulk(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2) and [XNU getattrlist(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlist.2).


## PR #107 bulk-record final-alignment correction — 2026-12-09

At code head `ce5d417f9dc9a332b3dc911aaf8193366e71eb70`, corrected an over-restrictive record-length check in the live macOS bulk parser.

The prior parser required every record length to be divisible by eight. XNU's public `getattrlistbulk(2)` contract says each record's leading length word begins at an 8-byte-aligned address; it does not say every record length is always a multiple of eight. The XNU implementation rounds a bulk record's allocated length up to eight bytes only when the caller's remaining buffer can fit the padding; otherwise it retains the unrounded length and copies the record. Therefore a valid final record in a returned batch can be unpadded. References: [XNU getattrlistbulk(2)](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2) and [XNU vfs_attrlist.c](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_attrlist.c).

Correction:
- Parser now validates record length equality, fixed header, bounds and payload alignment without requiring the final record length to be 8-byte divisible.
- The batch loop validates that every record starts at an 8-byte boundary and that every non-final record length preserves alignment for the next record. Only the final record may omit trailing 8-byte padding.
- Added a synthetic unpadded final-record positive regression and explicit boundary tests rejecting unaligned starts/non-final lengths. Existing malformed-record and overflow checks remain.

Exact-head Rust Core Tests and Contract Validation were queried for `ce5d417f9dc9a332b3dc911aaf8193366e71eb70`; no workflow runs or status contexts were returned. The code change is implemented but **not CI-validated**. PR #107 remains draft/open and its live comparison with the advanced #106 base is 23 ahead / 2 behind, diverged; no ancestry reconciliation was performed.

Inherited diagnostic issue remains: this branch's C `fgetattrlist` success path still needs to verify returned `ATTR_CMN_FLAGS` before decoding the flags word. The tested correction exists downstream in PR #176 but is not yet integrated into this branch. Do not treat this diagnostic output as authoritative until reconciled.
