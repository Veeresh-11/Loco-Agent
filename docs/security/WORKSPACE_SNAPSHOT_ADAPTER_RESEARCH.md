# Secure Workspace Snapshot Adapter Research

Status: research/design only. No filesystem adapter or file-writing code is added.

## Objective

Implement a bounded, workspace-scoped read/snapshot capability in Rust that can produce a trustworthy snapshot for approval binding. It must use filesystem operations that are resistant to path traversal, symlink/reparse-point escapes, and check/use races. This document does not declare any dependency or platform approach approved for production.

## Security boundary

The Rust core must accept a trusted workspace directory capability established by the host and resolve user/agent-supplied relative paths only through that capability. A canonicalized path string alone is not a security boundary. The opened handle is authoritative for type, size, identity, and bytes.

Required snapshot fields:
- versioned workspace identity
- strict relative target path
- regular-file type established from opened handle
- bounded byte length
- SHA-256 computed over the bytes actually read
- stable, platform-derived file identity when available
- explicit outcome when the platform/filesystem cannot meet requirements

Read limits: default 10 MiB (align with current workspace-read prototype); allow lower caller limits but never higher than the global maximum. Reads must detect growth beyond the cap and return a limit error.

## Candidate library evaluation: cap-std

Candidate: `cap-std` capability-oriented filesystem API. Its `Dir` operations are scoped to an open directory handle rather than ambient path authority, and its documented behavior rejects paths that escape the directory through absolute paths or traversal. It supports Linux, macOS, Windows and several other platforms.

However, capability APIs do not eliminate the need for a security review. Do not adopt cap-std until its current release, dependency tree, security advisories, fallback path-resolution implementation, platform behavior, and required operations have been reviewed. A recently surfaced advisory alleges a symlink/trailing-slash issue affecting fallback/manual resolution paths; verify advisory status and affected/fixed versions directly before any dependency decision. This finding is a research blocker, not a claim about all versions or all usage.

## Alternatives to compare

- `cap-std`: portable capability-style `Dir` abstraction. Evaluate documented platform-specific resolution and fallback behavior, opened-handle metadata, Windows race handling, and whether its API supports required identity and no-follow semantics.
- `rustix`: lower-level Unix/Linux/Apple primitives, with platform-specific APIs. It is not a Windows adapter; use only for explicitly scoped platform implementations. Evaluate kernel support and safe fallback behavior.
- Direct platform adapter: Linux `openat2` resolution flags; Windows handle-relative `CreateFile`/NT APIs and reparse-point semantics; macOS descriptor-relative/no-follow operations. Higher maintenance and review burden, but may expose controls not abstracted by a portable crate.
- `std::fs`: not acceptable as sole security boundary because ordinary path checks and operations can race (TOCTOU); keep only for non-security-sensitive utilities or test scaffolding.

## API shape (proposal)

`WorkspaceRoot` is created only by the host after the user selects a workspace and securely opens its root directory. It owns a directory handle/capability and an opaque workspace identifier.

`snapshot_file(relative_path, max_bytes)`:
1. Enforce lexical path constraints before filesystem access.
2. Resolve/open target relative to the retained workspace root capability, using the chosen adapter's confinement/no-follow policy.
3. Reject symlink/reparse points and non-regular files based on opened-handle metadata.
4. Verify file size and caller/global limits.
5. Read no more than max_bytes + 1 and reject if over limit.
6. Compute digest over captured bytes, not a separate earlier read.
7. Capture stable platform identity from handle metadata, if supported.
8. Return bytes plus `WorkspaceSnapshot`; ensure snapshot length/digest match returned bytes.
9. Never convert a snapshot into authorization; policy/approval remains a separate gate.

## Required adapter tests

- absolute path, traversal, empty and ambiguous path components
- symlink/reparse escape at every path component
- in-workspace symlink policy (reject by default)
- target swapped to symlink between checks/open
- parent directory replaced or renamed concurrently
- file replaced after open (handle identity remains tied to opened object)
- special files, directories, sockets, FIFOs/devices
- file growth beyond limit while reading
- truncation/modification during read; document whether detected, and where guarantees are unavailable
- file identity and digest consistency
- platform-specific fallback behavior
- permission denied, unsupported primitive, filesystem limitations

## Initial decision

No implementation dependency is selected yet. A portable capability abstraction is attractive only if its current code and security advisories are independently reviewed and its documented guarantees match our threat model. For the first implementation, prefer a small read-only adapter API and no mutation methods. If a platform cannot meet the required confinement, return a typed unsupported/security error rather than falling back to plain `std::fs` path operations.

## Implementation gate

Before merging any adapter:
- pin/review dependency version and advisory status;
- inspect the actual platform code paths used by the supported OS/kernel/filesystems;
- prove the opened handle is confined to workspace root;
- capture type, size, identity and digest from the same opened handle/bytes;
- run adversarial tests in Windows, Linux and macOS CI;
- document any guarantees that are platform-dependent;
- keep all file writes disabled.


## Current-head research review and descendant reconciliation — 2026-12-06

Reviewed PR #26 at exact head 47b07b50526db530a96d7691fe05e934be932c94. This is research/design only and does not add dependencies, filesystem access or write operations.

### Research review
- The threat model correctly requires a trusted workspace-root capability, handle-relative resolution, opened-handle metadata, regular-file checks, bounded reads, captured-byte digest and explicit unsupported/error outcomes. It correctly states canonicalized path strings and lexical validation alone are not security boundaries.
- The alternatives are appropriately separated: cap-std requires current dependency/advisory/fallback review; rustix is platform-specific and not a Windows adapter; direct platform adapters add maintenance/review cost; std::fs path operations alone are not a security boundary.
- The API proposal keeps workspace-root capability creation host-owned and separates snapshot evidence from authorization. No library is selected by this research PR.
- The implementation/test matrix is directionally complete for path traversal, symlink/reparse, replacement, special files, growth/truncation, identity/digest, unsupported kernels and platform-specific fallback. These remain acceptance tests, not evidence that the prototype already satisfies them.
- No blocking defect found in the research document. The advisory statement about cap-std is explicitly unverified and remains a research gate, not a factual claim that every version is vulnerable.

### Descendant implementation reconciliation
- PRs #27–#29 implemented payload consistency and a typed capture boundary, but neither proves secure acquisition or trusted identity.
- PRs #30–#32 add lexical request validation and pass the typed request through the adapter trait; this is still not a filesystem capability.
- PR #34 implements a Linux openat2 prototype; its initial FIFO blocking issue is fixed by #38/#39, stale identity length by #36, hard-link policy by #37, and best-effort post-read metadata comparison by #40.
- Mount/bind-mount isolation remains unresolved because the current Linux adapter does not use RESOLVE_NO_XDEV. The rename stress tests #42/#43 still lack deterministic proof that a successful capture overlaps active replacement.
- Windows and macOS adapter work is separate and cannot inherit Linux guarantees. The current Windows test work has documented SDK/OBJ_DONT_REPARSE contract limitations.

### Open design gates
1. Verify the current cap-std advisory status, affected versions, fallback/manual resolution code and dependency tree before any adoption.
2. Decide the mount-crossing/RESOLVE_NO_XDEV policy and test supported workspace layouts.
3. Add deterministic rename/capture overlap proof; retain best-effort metadata caveats.
4. Complete platform-specific Windows/macOS root-handle, reparse/symlink, identity, sharing, replacement and durability design.
5. Require independent security review, integrated exact-head CI and ancestry reconciliation before production acceptance.
6. Keep writes, patch application and command execution disabled until their separate authorization and commit protocols are reviewed.

### Disposition
The research document is reviewed and remains a design gate only. No dependency is approved and no platform implementation is certified by PR #26. Keep draft/open pending independent review and the open design gates. No privileged operation is enabled.
