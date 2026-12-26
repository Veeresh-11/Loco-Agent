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


## CI workflow Linux mount teardown hardening — 2026-12-22

- Follow-up review found Linux cleanup blocks treated `mountpoint -q` as a boolean. Under shell conditionals, every nonzero exit (including query/tool errors) was treated as not-mounted, allowing fixture deletion without proving mount absence. The real bind cleanup also used `set +e` and unconditionally exited zero.
- Hardened all five Linux cleanup steps (real bind mount, tmpfs child, tmpfs workspace root, bind-mounted workspace root, loop-mounted ext4) with `set -euo pipefail` and explicit exit classification: 0 = mounted, 1 = not mounted, any other status = unknown/error and preserve fixture. After `umount`, each step rechecks and deletes only when state is explicitly not-mounted.
- Helper preserves the command status safely under errexit using `mountpoint -q "$1" || status=$?`. Re-fetched current workflow blob `549454b1a7682024df40ace57afddaebb1d0093f` and confirmed all five cleanup blocks contain the strict helper and post-detach recheck.
- Commit `8a1515b4a048184050dfe56fc218db71e330bae3`. Exact-head push workflow lookup returned no run yet; CI remains pending.

**Disposition:** Linux unknown-state cleanup gap corrected at source across all five fixture teardown steps. Source verified; CI not yet run/verified.


## PR #199 CI concurrency cancellation guard — 2026-12-26

- Reviewed workflow concurrency after repeated macOS jobs were cancelled. Prior configuration used `cancel-in-progress: true` for the per-ref Rust Core Tests group, so a newer run on the same ref could cancel an active nine-platform matrix. This is a real cancellation mechanism and risk; it is not proof that it caused any specific earlier macOS cancellation.
- Changed `cancel-in-progress` to `false` and documented intent. Active native matrix jobs will no longer be cancelled by a newer same-ref run; newer runs may wait/replace pending work according to GitHub concurrency semantics.
- Commit/current PR #199 head `6935edd887e6e1b97ca0afda1e2fedf4e3549d38`; workflow blob `ff52e06b19e0f43b56bf465f81d5e6bd94dced15`. Re-fetched current PR metadata and workflow, confirming exact head and setting.
- Exact-head `pull_request` and `push` workflow lookups returned no runs yet. No CI pass claimed. PR #199 remains open/draft. Its declared base `57e7c982fb6f7a192318cb84c3bee8d064cb2217` compare is 22 ahead / 0 behind (status ahead, merge base equals declared base); this is not a mainline resolved-tree audit. Review threads endpoint returned no threads; prior review evidence is author-associated only, independent review pending.
