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
- Existing persisted v1 challenge records must not be silently reinterpreted as v2. A deployment migration must expire/revoke old challenges or version persisted records and dispatch verification by an authenticated, explicit digest-version field.
- The current prototype has not yet implemented a persisted challenge digest-version migration. Do not deploy this branch against live approval records.
- The public v1 helper remains available for compatibility/testing, but it must not be used by new approval authorization flows.

## Validation required before merge

- Unit tests for all supported domains, unknown domains, missing envelope, empty identity and unsupported format version.
- Cross-domain collision vector: same workspace/path/content and same opaque identity bytes must produce distinct v2 digests for Linux and Windows.
- Preserve the v1 golden vector exactly.
- Exact-head Rust Core Tests, Contract Validation, Linux/macOS/Windows CI and applicable TypeScript CI.
- Independent security review of the final resolved tree, including persisted challenge migration/version dispatch and caller/protocol serialization.
