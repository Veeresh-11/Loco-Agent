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

### F-01 — Linux mount crossing is currently permitted [High: policy decision required]

The Linux root acquisition uses `NO_SYMLINKS | NO_MAGICLINKS`; descendant capture uses `BENEATH | NO_SYMLINKS | NO_MAGICLINKS`. Neither call sets `RESOLVE_NO_XDEV`. Therefore the current code does not reject mount-point or bind-mount crossings during resolution.

The macOS adapter rejects descendant objects whose `st_dev` differs from the workspace root; the Windows adapter checks the volume serial against the retained volume root. This makes the current cross-platform policy inconsistent.

**Required decision:** explicitly choose one of:
1. Reject all descendant mount crossings on Linux by adding `RESOLVE_NO_XDEV`, with tests and documented bind-mount compatibility impact; or
2. Permit selected mounted subtrees and define a trusted mount-admission policy that is equivalent across platforms.

Do not add `NO_XDEV` blindly: Linux documentation notes it rejects bind mounts too, which are common in containerized and developer environments. Add tests for a real mount and bind mount on a privileged Linux runner/VM before claiming coverage.

The `openat2` API was introduced in Linux 5.6. The current adapter intentionally has no path-based fallback; keep that fail-closed behavior and document the minimum kernel requirement clearly.

### F-02 — Linux captured byte count is not explicitly compared with the initial file size [Medium]

The Linux adapter bounds the read and compares handle metadata before and after, but unlike the macOS and Windows adapters it does not explicitly require `bytes.len() == metadata.len()` after reading.

Add the exact-length check before constructing the snapshot. This is a low-risk consistency hardening change and should have tests for short reads and concurrent truncation. Metadata comparison remains best-effort and must not be described as an atomic content snapshot.

### F-03 — Windows native FFI declarations need an ABI/layout gate [High]

The Windows adapter manually declares `UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, `BY_HANDLE_FILE_INFORMATION`, and `NtCreateFile`. The declarations use `repr(C)` and `extern "system"`, which are directionally appropriate, but current CI evidence is the hosted Windows runner's target architecture only.

Before relying on these declarations:
- Prefer SDK-backed definitions where practical; otherwise add compile-time size/alignment/offset assertions for every supported target architecture.
- Add a Windows x64 and any intended x86/ARM64 compile/test matrix. If an architecture is not supported, explicitly exclude it from the support matrix.
- Keep the exact native return status and raw NTSTATUS in diagnostic/test context; continue to fail closed for unknown failures.
- Verify desired-access, share-access, create-options, and synchronous-I/O flags against the SDK headers used by the supported Windows SDK.

### F-04 — `OBJ_DONT_REPARSE` is documented, but the adapter must retain post-open verification [High]

Microsoft's `OBJECT_ATTRIBUTES` documentation defines `OBJ_DONT_REPARSE` as preventing reparse traversal and specifies `STATUS_REPARSE_POINT_ENCOUNTERED` when reparses are encountered. The adapter also checks the opened handle's reparse attribute, which is the correct defense-in-depth pattern.

Keep both checks. Do not treat the flag alone as a complete security proof. Preserve a native Windows test for intermediate junctions, directory symlinks, final-file symlinks, and real volume mount points. PR #60 does not yet create a real secondary-volume mount point.

### F-05 — Windows sharing modes intentionally trade compatibility for pinning [Medium]

The directory opens omit delete sharing, and final-file opens share read only. Windows sharing rules make subsequent conflicting write/delete/rename opens fail while the handle remains open; an existing incompatible handle can also make acquisition fail.

This is a defensible fail-closed strategy, but document that editors, indexers, antivirus/filter drivers, sync clients, and other open handles can cause acquisition failures. Add native tests for pre-existing incompatible handles and record the supported failure behavior. Do not add a fallback that reopens by pathname.

### F-06 — Windows file/volume identity should not be treated as globally unique [Medium]

The current adapter builds identity from the 32-bit volume serial and 64-bit file index exposed by `BY_HANDLE_FILE_INFORMATION`. Treat this only as an identity scoped to the currently held volume/handle context, not as a globally unique or durable identifier for approval records.

Before approval integration, evaluate `GetFileInformationByHandleEx(FileIdInfo)` and its volume/file identifier fields, and define how identity is invalidated across volume reformat, restore, clone, or filesystem changes. Bind approvals to a fresh handle-derived identity and content digest at enforcement time.

### F-07 — Windows volume type is not the same as a supported-filesystem allowlist [Medium]

The root gate admits `DRIVE_FIXED` volumes. That is not, by itself, a declared filesystem support matrix. The adapter must query and record the actual filesystem type, then explicitly allow only filesystems whose reparse, hard-link, sharing, rename, and metadata semantics have been tested.

Until that allowlist and native tests exist, unsupported or unknown filesystems must fail closed. Keep network/removable/unverified volume types out of scope as already documented.

### F-08 — macOS descriptor-relative traversal is appropriately component-wise, but native filesystem validation remains [Medium]

The adapter opens each directory component relative to a retained descriptor with `O_DIRECTORY | O_NOFOLLOW`, then opens the final file with `O_NOFOLLOW | O_NONBLOCK`. Apple's `open(2)` documentation defines `O_NOFOLLOW` as refusing to follow a final-component symlink; opening one component per `openat` call is therefore important and must be preserved.

The adapter checks `st_dev` for descendants, which rejects different-device mount crossings. Validate this behavior on the supported APFS/HFS+ configurations and explicitly document APFS firmlinks, network filesystems, removable volumes, and other filesystems as supported or unsupported based on native tests—not assumptions.

### F-09 — Snapshot metadata comparisons are not atomic snapshots [Informational, applies to all]

The adapters compare identity/size/link/timestamps before and after bounded reads. This can detect many concurrent modifications but does not freeze content or prove that every intermediate byte came from one atomic version under all filesystem semantics.

Continue to treat the digest as binding the returned bytes to the returned snapshot record only. Approval enforcement must reacquire/revalidate the target immediately before writing or execution; it must not rely on an old snapshot as a lock.

## Platform API notes

| Platform | Current primitive | Required support baseline / caveat |
|---|---|---|
| Linux | `openat2` with `BENEATH`, `NO_SYMLINKS`, `NO_MAGICLINKS` | Linux 5.6+; no fallback; mount-crossing policy is unresolved |
| macOS | component-wise `openat` with `O_NOFOLLOW` | native APFS/HFS+ and mount behavior still require testing |
| Windows | `CreateFileW` for volume root; `NtCreateFile` with `RootDirectory` and `OBJ_DONT_REPARSE` for descendants | manually declared FFI requires ABI gates; fixed-volume admission is not yet a filesystem allowlist |

## Required implementation/review order

1. Resolve F-01 mount policy and implement real mount/bind-mount tests on a privileged Linux VM.
2. Add F-02 exact Linux byte-count validation.
3. Add F-03 Windows ABI/layout assertions and define supported architectures.
4. Complete F-04/F-05 native Windows reparse and sharing tests, including a real second-volume mount point.
5. Decide F-06 identity format before binding snapshots to approvals.
6. Define and test F-07 filesystem allowlist.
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


## PR #62 exact-live-head source review refresh — 2026-12-06

Reviewed the live PR #62 branch `fix/linux-snapshot-exact-read-length` at commit `ce6accc4ca83e1ee4b963da2a631a9d34feeebd6`; the Linux adapter source blob is `618be90fd003c1c7c89d306330ff089e784148e2`.

### Source result

- The helper `captured_length_matches(expected: u64, actual: usize)` uses checked `usize`-to-`u64` conversion and exact equality. Conversion failure fails closed.
- In `capture`, the adapter first checks the initial handle metadata length against the configured/request limit, performs the bounded read, rejects over-limit bytes, then requires the actual byte count to equal the initial opened-handle `metadata.len()`. This occurs before the post-read metadata comparison and snapshot contract construction.
- The pure helper tests cover empty and exact lengths, one-byte-short, and one-byte-over values. They validate the predicate, not an injected short-read I/O implementation; a deterministic reader-level truncation test would provide stronger end-to-end coverage. The production path nevertheless fails closed on a short result.
- The retained handle is used for the read and metadata comparison. The exact-length check does not make the read atomic, does not eliminate all concurrent mutation races, and does not resolve F-01 mount/bind-mount policy. The source still omits `RESOLVE_NO_XDEV`; this remains an explicit policy decision, not a finding silently resolved by PR #62.

### Exact-head validation and stack status

- Exact code head `ce6accc4ca83e1ee4b963da2a631a9d34feeebd6`: Rust Core Tests [#47486604976](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47486604976) passed Ubuntu, macOS and Windows; Contract Validation [#47486605136](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47486605136) passed.
- No inline review threads were present. The only review submission is a COMMENTED scoped review from the branch author; it is not independent approval.
- PR #62 remains open/draft. GitHub currently reports mergeable=true. Against its recorded base commit `8ece642a250a38dee91cef1b2b73c9b53c6c0a44`, the branch is 7 ahead / 0 behind. The live PR #61 head has advanced to `e7dab6d7f39916b17253d79323fd498fbff9149e`; comparing against that current base gives 7 ahead / 22 behind, diverged, with merge base `8ece642a250a38dee91cef1b2b73c9b53c6c0a44`. Reconcile the stack against the live base before acceptance; do not infer merge safety from the GitHub mergeable flag alone.

### Disposition

Scoped exact-live-head source review complete; no blocking defect found in the 16-line Linux exact-length code delta. Exact-head CI is green on all three Rust platform jobs plus contract validation. Keep PR #62 draft/open pending stack ancestry reconciliation, the stronger optional reader-level short-read test, F-01 mount policy, broader platform gates, and independent security review. This is not an atomic snapshot guarantee and does not approve the snapshot stack for merge.



## PR #62 reader-level short-read regression — 2026-12-06

The Linux exact-length check now exercises the bounded-read operation itself, not only the pure length predicate.

- Added private generic helper `read_bounded_exact<R: Read>`, used by the production capture path for the bounded read, over-limit rejection, and exact comparison with the initial opened-handle length.
- Added a deterministic `Cursor` reader test where the initial metadata length is six bytes but the reader reaches EOF after five. The helper returns `AcquisitionFailed`; exact-length input succeeds; an over-limit read returns `LimitExceeded`.
- The production adapter still uses the retained file handle and preserves the same ordering: initial metadata/type/hard-link/size gates, bounded read, exact-length check, post-read metadata comparison, then snapshot contract construction.
- Source commit: `908c049ae17fa28a0f540b03abfc49763fe4dfa8`; source blob: `893481974ba161ccebac648b740ee8f88ff43ea8`.
- Exact-head push and pull-request workflow lookups returned no runs for this commit. Rust Core Tests and Contract Validation are therefore **pending/unverified** for this added test. Earlier green runs validate the prior code head only and are not transferable.
- This test simulates a read ending at EOF before the length observed initially; it does not prove every concurrent truncate/extend/race behavior or an atomic snapshot guarantee. F-01 Linux mount/bind-mount policy remains unresolved.

**Disposition:** the reader-level regression is implemented and the previous predicate-only coverage remains. Keep PR #62 draft/open pending exact-head CI, independent review, live-base stack reconciliation, and the broader native filesystem/authorization gates.



## PR #62 current-live-head review — reader-level exact-length enforcement — 2026-12-07

- Re-fetched PR #62 at branch head `1a3ba73c6959e5699bb903c2359096bb37d180f9`; production source/test commit is `908c049ae17fa28a0f540b03abfc49763fe4dfa8`, followed by two documentation-only commits.
- Reviewed `read_bounded_exact<R: Read>`: it rejects an initially observed length above the request/global limit, allocates only for that bounded length, reads at most limit+1, rejects over-limit results, and then requires the actual byte count to equal the initial opened-handle length using checked `usize`→`u64` conversion. The Linux capture path calls it before post-read metadata comparison and snapshot construction.
- The `Cursor` test supplies fewer bytes than the initial length and requires `AcquisitionFailed`; exact-length input succeeds and over-limit input returns `LimitExceeded`. This tests the actual helper used by production, not only the pure predicate. It remains a deterministic early-EOF simulation rather than a real concurrent truncation test.
- **Scoped result:** no blocking defect found in the helper or call ordering. Exact-length enforcement rejects short/long byte results but does not make file reads atomic, prove content immutability, or resolve Linux mount/bind-mount policy (F-01). The adapter still does not set `RESOLVE_NO_XDEV`; that remains an explicit policy decision.
- Exact workflow lookup for current head `1a3ba73...` and source commit `908c049...` returned no Rust Core Tests or Contract Validation runs. Earlier green runs #47486604976/#47486605136 apply to the previous source head `ce6accc...` and do not validate the new reader helper.
- Declared base `8ece642a250a38dee91cef1b2b73c9b53c6c0a44`: 13 ahead / 0 behind. Live PR #61 head `e7dab6d7f39916b17253d79323fd498fbff9149e`: 13 ahead / 22 behind, diverged at `8ece642...`. The parent-only commits update this same native API review document; preserve both sets of sections in the resolved tree. PR #62 remains open/draft, mergeable=false; no independent review submissions or inline threads exist.
- Keep PR #62 draft pending safe ancestry reconciliation, exact-head Rust/Contract CI, F-01 decision, broader native-platform gates and independent security review. No privileged operation is enabled.
