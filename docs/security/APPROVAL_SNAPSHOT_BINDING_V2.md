# Canonical Snapshot Binding v2 — Typed Identity Domains

Status: implementation branch prototype; not production authorization.

## Purpose

Snapshot binding v1 remains byte-for-byte unchanged for compatibility and its existing published digest vector remains a regression requirement. Approval challenge issue/consume now uses a separate v2 digest API that accepts a validated CapturedWorkspaceSnapshot rather than a bare WorkspaceSnapshot.

V2 parses the legacy fileIdentity string as a closed, versioned identity envelope:

    loco-id:<domain>:<format-version>:<opaque-identity>

Supported domains are exactly:

| Domain | Code | Adapter |
|---|---:|---|
| linux | 1 | Linux openat2-backed snapshot adapter |
| macos | 2 | macOS handle/firmlink-aware snapshot adapter |
| windows | 3 | Windows volume/file-ID adapter |

The current identity format version is 1. Unknown domains, missing envelopes, empty opaque identities and unsupported format versions are rejected by the v2 digest path.

## V2 canonical encoding

The digest uses SHA-256 over a domain-separated binary encoding beginning with:

    LOCO-SNAPSHOT-BINDING-V2\0

The encoding then includes, in order: snapshot contract version, workspace ID, relative path, file-kind tag, byte length, content SHA-256, identity-domain code, identity-format version (big-endian u16), and opaque adapter identity. Strings use an unsigned 64-bit big-endian byte length followed by UTF-8 bytes. Optional fields retain the v1 presence-byte convention.

The domain and format version are independent of the snapshot contract version. A future identity-format change must bump the identity format version and add explicit compatibility/migration tests; it must not silently reinterpret existing opaque identities.

## Adapter identity sources

- Linux: device and inode identity from the opened file metadata, plus captured length, under the Linux namespace.
- macOS: device and inode identity from the opened file metadata, plus captured length, under the macOS namespace. The namespace prevents same-shaped tuples from being interpreted as Linux identities.
- Windows: volume serial and full file ID from FILE_ID_INFO, plus captured length, under the Windows namespace.

V2 does not claim cross-machine portability for these identities. The namespace prevents cross-platform aliasing; the opaque identity remains scoped to the underlying OS/filesystem identity semantics.

## Compatibility and migration

- The v1 encoder and its published digest vector remain unchanged.
- New approval issue/consume operations use v2 and reject legacy unnamespaced identity strings.
- Existing persisted v1 challenge records are tagged with digest version 1 by the SQLite migration. New challenge records store version 2 explicitly; challenge serialization carries snapshot_digest_version, and verification rejects every version other than 2. Old v1 rows therefore fail closed instead of being silently reinterpreted.
- The current process epoch also invalidates outstanding challenges across restart. A deployment still needs an operational expiry/revocation policy and compatibility tests for mixed-version protocol clients. Do not deploy this branch against live approval records.
- The public v1 helper remains available for compatibility/testing, but it must not be used by new approval authorization flows.

## Validation required before merge

- Unit tests for all supported domains, unknown domains, missing envelope, empty identity and unsupported format version.
- SQLite migration test tags pre-existing challenge rows as digest version 1; challenge verification rejects unsupported versions. Snapshot wire round-trip test preserves the typed envelope in the legacy fileIdentity slot.
- Native adapters now construct their identity envelope through SnapshotFileIdentity and a typed platform domain; exact OS-specific adapter tests remain required.
- Cross-domain collision vector: same workspace/path/content and same opaque identity bytes must produce distinct v2 digests for Linux and Windows.
- Preserve the v1 golden vector exactly.
- Exact-head Rust Core Tests, Contract Validation, Linux/macOS/Windows CI and applicable TypeScript CI.
- Independent security review of the final resolved tree, including persisted challenge migration/version dispatch and caller/protocol serialization.


## Exact-head review checkpoint — PR #204 — 2026-12-14

Reviewed PR #204 at head `da4ca6c4fb60e4b6fe56d528e9e3169dbb202842` across all nine changed files. The closed parser, per-platform namespaces, v2 NUL-separated digest, captured-snapshot-only API, approval issue/consume switch and preserved v1 golden vector are present.

Review ID: `6326563671` (COMMENT; no approval).

Required follow-ups before approval/merge:

1. **Implemented after review:** `ApprovalChallenge.snapshot_digest_version` now carries version 2; SQLite persists it; migration tags existing rows as v1; v2 verification rejects non-v2 records. A serialization test and legacy-row migration assertion were added. Operational expiry/revocation and mixed-version protocol compatibility still need release-level review.
2. **Partially implemented:** a typed envelope round-trips through the existing `fileIdentity` string slot and v2 digest rejects legacy values. The shared struct is not yet a strongly typed serde field; any non-approval consumer must not treat the legacy v1 string as an authorization-grade identity.
3. **Partially implemented:** native adapters now construct identities through `SnapshotFileIdentity::new` with explicit domain enum variants. Dedicated platform adapter emission/mismatch tests remain outstanding.
4. **Validation:** the first current-source CI run found E0597 in the new SQLite schema iterator; commit `e8181fba...` fixes the borrow lifetime. On corrected head `e8181fba...`, Contract Validation run `49240390919` completed SUCCESS. Rust Core Tests run `49240390520` has passed ubuntu-22.04, ubuntu-26.04 and macos-15 jobs so far; remaining matrix jobs are still in progress/queued.
5. Obtain independent security review of the final resolved tree.

The exact-head Contract Validation run `49239576833` was in progress and Rust Core Tests run `49239576919` was queued at review time; no pass is claimed. PR remains draft. Do not deploy this prototype against live approval records.


## Adapter identity emission review — 2026-12-14

Reviewed PR #204 at exact pre-documentation head `69b0237fc93235ff51cfb97665b7a540e616c8ca` and inspected the three changed adapter implementations plus their test modules.

- Linux capture constructs its envelope with `SnapshotIdentityDomain::Linux`.
- macOS capture constructs its envelope with `SnapshotIdentityDomain::MacOs`.
- Windows capture constructs its envelope with `SnapshotIdentityDomain::Windows`.
- The PR adds generic parser tests and a manually constructed Linux-vs-Windows digest-separation test, but it does **not** add adapter-level tests in the Linux, macOS or Windows adapter modules.
- The existing tests therefore do not assert that each platform's real `capture()` output carries the expected domain/version, nor test a relabelled supported-domain identity at the approval-validation boundary.

Required follow-up: platform-gated capture tests for each native adapter should parse the emitted `file_identity` and assert the exact domain and format version. Add a negative case for domain relabelling at the validation boundary, or establish through API visibility/ownership tests why relabelling cannot occur. Confirm the corresponding OS jobs execute these tests.

GitHub scoped COMMENT review: PR #204 review ID `6326724069` (not an approval and not independent security review).

Exact-head validation on `69b0237...`:
- Rust Core Tests run `49240546793`: SUCCESS.
- Contract Validation run `49240546989`: SUCCESS.

The tests and documentation do not yet satisfy the missing adapter-specific acceptance gate. PR #204 remains draft/open. Mixed-version protocol behavior, operational expiry/revocation for legacy v1 challenge rows, independent security review, and final resolved-tree validation remain open.


## Native adapter identity emission tests — 2026-12-14

Added platform-gated adapter capture tests on PR #204:
- Linux adapter: creates and captures a real temporary file, parses `file_identity`, and asserts `SnapshotIdentityDomain::Linux` plus `CURRENT_FORMAT_VERSION`.
- macOS adapter: performs the same capture assertion for `SnapshotIdentityDomain::MacOs`.
- Windows adapter: performs the same capture assertion for `SnapshotIdentityDomain::Windows`.

Source commits:
- Linux: `0dcb1e4469b29c094305fa3844319ccbab4ca294`
- macOS: `c7cae222f9161c55477ab6aac118a567daf6b797`
- Windows: `8316e41f89b07179c8a81887a3d1a232dae4a8eb`

The current PR head is `8316e41f89b07179c8a81887a3d1a232dae4a8eb`. Exact-head Rust Core Tests run `49242204527` is QUEUED; Contract Validation run `49242204562` is IN_PROGRESS. No pass is claimed for these new tests until both workflows finish successfully and the platform matrix jobs are inspected.

### Supported-domain relabelling limitation

The requested negative test for relabelling one *supported* domain to another cannot honestly be asserted against the current API. The v2 digest parses the domain from the `file_identity` envelope and includes it in the digest, but it does not independently receive or attest the native adapter's platform domain. A captured snapshot cannot be constructed or mutated by external callers through the public API, and each native adapter currently hardcodes its own enum variant; nevertheless, inside the crate a forged contract with a different supported domain can be wrapped as a captured snapshot and the digest has no second trusted domain value against which to compare it.

This is a residual trust-boundary/design limitation, not a completed mismatch-rejection test. Before approval, either bind the expected platform domain to a separate private capture-provenance field set only by the native adapter and compare it during v2 digest validation, or explicitly narrow the threat model and obtain independent security approval for that boundary. Do not describe supported-domain relabelling as rejected until one of those changes is implemented and tested.


## Independent native capture-domain provenance — 2026-12-14

The previous implementation derived the digest domain only by parsing the legacy `fileIdentity` envelope. The captured value now also retains a private `identity_domain_provenance` field, set by the native adapter capture wrapper from a separate platform constant:

- Linux adapter supplies `SnapshotIdentityDomain::Linux`.
- macOS adapter supplies `SnapshotIdentityDomain::MacOs`.
- Windows adapter supplies `SnapshotIdentityDomain::Windows`.

The shared capture constructor validates the envelope against this independently supplied domain before creating the captured object. A missing, malformed, unsupported, or mismatched envelope cannot acquire trusted provenance. The v2 digest then requires provenance and compares it with the parsed envelope again before encoding the domain into the digest. The older generic/test constructor produces a captured value without provenance; v2 digest rejects such a value with `MissingProvenance`.

Regression coverage now includes:
- Linux/macOS/Windows native adapter capture emits its expected domain and current identity-format version.
- A Windows envelope supplied with Linux capture provenance is rejected with `IdentityDomainMismatch`.
- A captured object without native provenance is rejected by the v2 digest with `MissingProvenance`.
- Legacy, unknown-domain and unsupported-version identities cannot be promoted into a provenance-bearing capture.

This is a crate-internal trust boundary: the provenance-bearing constructor and field accessor are `pub(crate)`, while the stored field itself is private and external consumers cannot mutate it. The platform adapters are the production callers and supply fixed compile-time domain constants. Reviewers should treat any future additional crate-internal caller of this constructor as security-sensitive and require it to be a trusted native capture path. This does not claim resistance to malicious code already executing inside the trusted crate boundary.

Exact-head CI is required on the resulting PR head, including all supported Linux, macOS and Windows matrix jobs. This implementation does not resolve the separate persisted challenge mixed-version/legacy-v1 expiry and revocation deployment gate, nor does it replace independent security review.


### Approval-path fixture alignment — 2026-12-14

The first Rust Core Tests run after provenance enforcement correctly exposed approval-store and approval-binding test fixtures that used the generic, provenance-free capture constructor. Those fixtures no longer represent a native adapter capture and must not be accepted by the v2 approval digest. Updated the Linux test fixtures to use the provenance-bearing constructor/wrapper with the independent Linux domain. Production v2 digest enforcement was not weakened.

The v2 digest now checks for private provenance before parsing the envelope. This makes generic/provenance-free captured values fail closed with `MissingProvenance` regardless of whether the legacy string is absent, malformed, or from an unsupported domain. A provenance-bearing capture still parses the envelope and requires the parsed domain to equal the independent native domain.

CI evidence at the time of this note:
- Rust Core Tests run `49243086413` exposed the fixture alignment gap (approval-store tests failed with `InvalidChallenge` after v2 digest rejection); this is treated as a failed run, not a pass.
- The fixtures were updated in commits `598210b22efbcfed70e04f41fda827d5c8a236b3`, `588b5b4f233a2e76e2974614024d6a5c0321c108`, and correction `930d9f2162c57282583d95f174a33075a71001e4`.
- Corrected exact-head candidate: `930d9f2162c57282583d95f174a33075a71001e4`; Rust Core Tests run `49243388091` and Contract Validation run `49243388065` are pending/running. Do not claim a pass until all nine Rust platform jobs and Contract Validation complete successfully.



## Canonical identity-version token hardening — 2026-12-14

Addressed the scoped review finding from PR #204 comment #7703449665.

The identity envelope parser now requires the version token to be the exact canonical decimal spelling emitted by the encoder. Parsing must produce the current supported numeric version **and** the original token must equal `CURRENT_FORMAT_VERSION.to_string()`. This rejects numerically equivalent but noncanonical tokens, including `01`, `+1`, leading/trailing whitespace, and values outside the u16 range. Opaque identity bytes remain opaque and are not trimmed or normalized; the existing all-whitespace rejection remains only an empty-identity guard.

Regression cases added in `snapshot_identity.rs`:
- `loco-id:linux:01:id`
- `loco-id:linux:+1:id`
- `loco-id:linux: 1:id`
- `loco-id:linux:1 :id`
- `loco-id:linux:65536:id`

Source commit: `f9b402b53ecfbd5d914996c2350d1cae229748a5`.

Exact-head validation lookup for this commit returned no `pull_request` workflow runs, no `push` workflow runs and no combined status contexts at the time of this update. CI is **PENDING / NOT VERIFIED**. Do not infer success from the parent head's successful runs. PR #204 remains draft/open; mixed-version serialized challenge compatibility, legacy-row operational expiry/revocation, independent security review and final parent-stack ancestry/resolved-tree reconciliation remain acceptance gates.


## Canonical identity-version token hardening — exact-head review — 2026-12-14

Reviewed current PR #204 head `3af1c3ede866ecb8bfc5bece8d0baf4fc084382a`.

- Compared with the previously reviewed source checkpoint `690e0ab4fef79d6b4572bd741c00f20edbf5ae23`: 2 commits ahead, 0 behind. The delta is limited to `core/loco-core/src/snapshot_identity.rs` and this document.
- The parser requires both numeric version 1 and exact canonical token spelling `1`; it rejects `01`, `+1`, leading/trailing whitespace, and values outside u16. Opaque identity material is retained without normalization.
- Regression cases cover all listed noncanonical spellings. The v2 digest continues to require private capture provenance and compare it against the parsed domain. The v1 encoder/golden vector is unchanged.
- Review submitted as COMMENT, ID `6336812777`; this is repository-owner scoped review, not independent security approval.
- Exact-head Contract Validation run `49317174191`: SUCCESS.
- Exact-head Rust Core Tests run `49317174278`: seven configured jobs SUCCESS; macOS 15 job `151750636187` was CANCELLED. A targeted retry was requested for that cancelled job; no full matrix pass is claimed until the retry completes successfully.
- Remaining gates: mixed-version challenge protocol compatibility; operational expiry/revocation for migrated v1 rows; the legacy string `fileIdentity` wire slot must not be treated as authorization-grade outside the validated v2 approval path; Git-enabled ordered-parent/resolved-tree integration audit; independent security review.

Disposition: scoped source review complete for the two-commit delta; PR remains draft/open and not approved for merge or production use.


## Current-head scoped review and CI retry — 2026-12-15

Reviewed the live PR #204 implementation branch at docs-inclusive head `344dbda9ee498d0001953287e2318d10bf04d67c`. The source files were re-fetched from that exact branch head; the most recent commit is documentation-only, and the source tree includes the current identity parser, capture provenance, v2 digest, adapter wiring and SQLite digest-version migration.

### Source review result

- `SnapshotFileIdentity::parse` uses a closed three-domain allowlist, canonical decimal version spelling and a bounded split that preserves colons in the opaque identity. Unknown domains, unsupported/noncanonical versions and empty identities fail closed.
- The v2 digest accepts only `CapturedWorkspaceSnapshot`, requires private native-domain provenance, parses the identity envelope and checks that the parsed domain equals the retained provenance before hashing. The generic capture constructor leaves provenance absent, so it cannot be used by v2 approval binding.
- Linux, macOS and Windows adapters pass fixed compile-time domain constants through the shared capture wrapper and construct identities from their platform-specific opened-handle metadata.
- Approval issue/consume use the v2 digest; the challenge stores an explicit digest version; SQLite migration tags pre-existing rows as version 1; verification rejects any version other than 2. The v1 encoder remains available for compatibility and its existing golden vector is retained.
- No new direct source defect was confirmed in this scoped review. This is not independent security approval and does not establish the complete inherited native filesystem or approval trust boundary.

### Validation status at current head

- Rust Core Tests run `49357853881`, attempt 2: seven platform jobs SUCCESS; macOS 26 and macOS 15 jobs CANCELLED. The run was re-requested; attempt 3 is now active. Latest attempt-3 poll: macOS 15 Intel SUCCESS, macOS 26 Intel SUCCESS, macOS 26 QUEUED, macOS 15 CANCELLED. The full nine-platform matrix is **NOT GREEN** until every required job succeeds.
- Contract Validation run `49357854094`: SUCCESS.
- No TypeScript CI is required/claimed for this Rust/schema-focused PR.
- PR #204 remains open/draft. The exact current head is `344dbda9...`; prior successful Rust runs at earlier source heads are historical and are not substituted for this current-head matrix.

### Remaining acceptance gates

1. Complete the current Rust retry; obtain successful conclusions for both remaining macOS jobs.
2. Define and test mixed protocol-version behavior and operational expiry/revocation for persisted v1 challenge rows before deployment.
3. Review non-approval consumers of the legacy `fileIdentity` wire string; they must not treat it as authorization-grade identity without the v2 validated-capture provenance boundary.
4. Complete Git-enabled ordered-parent, unique-commit and resolved-tree reconciliation with PR #201/#202.
5. Obtain independent protocol/security review of the final resolved tree.

**Disposition:** keep PR #204 draft/open. No merge, retarget, rebase, force update, branch deletion or production authority activation is authorized by this scoped review.


## Exact-current-head refresh — PR #204 — 2026-12-15

- Re-fetched PR #204 at docs-inclusive head `de93c65087573b506f80c0c240d03bec323c906a`. Compared with the previously reviewed head `3af1c3ede866ecb8bfc5bece8d0baf4fc084382a`, the branch is 2 commits ahead / 0 behind and the only changed path is this security document. The `snapshot_identity.rs` source blob is byte-identical at both heads (`998ccc182196b8ebc9289223e1fd1a14517210a5`); no source delta was introduced by this documentation refresh.
- Re-read the exact current identity parser and the approval-binding/store implementation. The parser retains the closed Linux/macOS/Windows domain allowlist, exact canonical decimal version token, bounded split preserving colons in opaque identity, and fail-closed unknown/empty/unsupported cases. The v2 digest requires a provenance-bearing `CapturedWorkspaceSnapshot`, compares parsed envelope domain to private retained provenance, and leaves the v1 encoder/golden vector unchanged. Approval issue/consume persist an explicit digest version; legacy rows migrate as v1 and are rejected by v2 verification.
- Exact-head Rust Core Tests run [#49363125932](https://github.com/Veeresh-11/Loco-Agent/actions/runs/49363125932): **SUCCESS, all 9/9 jobs** (Ubuntu 22.04/24.04/26.04, Windows 2022/2025, macOS 15/26 and Intel variants). Exact-head Contract Validation run [#49363125949](https://github.com/Veeresh-11/Loco-Agent/actions/runs/49363125949): **SUCCESS**. Both run metadata records identify head `de93c650...`.
- No inline review threads are open. Existing submitted reviews are COMMENTED and author-associated; there is no independent protocol/security approval. This scoped refresh is not independent approval.
- The declared base is `integration/v21-approval-snapshot-freshness`, currently at `913035a3fcfef12f9b78acb1ff7f317c6af8bf1d`. GitHub compare reports 45 ahead / 1 behind, merge base `aedf20b9783079b511929dd4a2ede7c175fb854c`. This counter is not a Git-enabled ordered-parent, unique-commit or resolved-tree audit. PR #201 remains an open parent stack; preserve all parent-side commits during later reconciliation.
- Release gates remain: define/test mixed protocol-version behavior; operational expiry/revocation for persisted v1 rows; ensure non-approval consumers never treat the legacy `fileIdentity` string as authorization-grade without v2 provenance; independent protocol/security review; and Git-enabled #201/#202/#204 ancestry/resolved-tree reconciliation.

**Disposition:** current source review is refreshed and the exact docs-inclusive head is CI-green. PR #204 remains open/draft and is not approved for merge or production authority activation.
