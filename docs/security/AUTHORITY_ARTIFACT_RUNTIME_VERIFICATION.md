# Authority artifact runtime verification contract

**Status:** design gate; no runtime verification or sidecar launch is enabled by this document  
**Assessment date:** 2026-11-25

## Purpose

The native artifact workflow can build and package the Rust authority executable for the declared desktop targets. A packaged path and a CI-generated digest are not, by themselves, proof that an executable selected at runtime is the artifact produced by a trusted build.

This document defines the minimum decision points that must be resolved before extension activation may launch the authority executable.

## Trust model

The extension must treat the executable as untrusted until all required checks succeed. Verification must bind the exact bytes about to be launched to an attestation whose identity is authorized by a narrowly scoped policy.

The policy must constrain, at minimum:

- Repository identity: `Veeresh-11/Loco-Agent`.
- Trusted source ref: the protected release source ref (currently intended to be `refs/heads/main`).
- Expected workflow identity: the repository's authority native artifact build workflow, at its reviewed path.
- Expected workflow source revision and builder identity, using the verifier's structured attestation claims rather than parsing human-readable output.
- Subject identity: the exact platform executable or VSIX subject expected by the packaging/release process.
- Digest: a cryptographic digest computed from the exact executable bytes that will be launched.
- Platform/architecture: the executable target must match the current VS Code extension host platform and architecture.

A PR workflow run is validation only. It must not satisfy the release trust policy. A build provenance attestation from an unexpected repository, ref, workflow, subject, or digest must be rejected.

## Verification architecture decision required

Before implementation, choose and document one supported verification architecture:

1. **Online verification:** use a maintained verifier and an explicitly defined trust root to verify the artifact's attestation at install/activation time. Specify network failure behavior, caching, revocation/update behavior, and privacy implications.
2. **Offline verification:** ship a verifier and authenticated attestation bundle with the extension, with a separately authenticated trust root and a clear update/revocation mechanism. The trust root must not be replaceable by the same untrusted package being checked.
3. **Platform-native signing plus provenance:** require OS-native code-signing verification for executable integrity and use build provenance as an additional source/build identity check. Specify certificate identity, timestamp, revocation, notarization, and per-platform parity.

Do not silently substitute one model for another. GitHub artifact attestation verification is not automatically available as a lightweight, offline runtime API on every supported OS. Do not invent a custom signature format or trust the executable's own self-reported version.

## Required runtime sequence

1. Determine the exact supported target from the extension host OS and architecture; reject unknown or unsupported targets.
2. Resolve only the expected executable under the installed extension's immutable package resources. Do not search PATH, workspace folders, user settings, temporary directories, or arbitrary environment overrides.
3. Reject symlinks/reparse points and unexpected file types where the platform permits safe inspection; apply restrictive permissions where applicable.
4. Read the executable bytes or use a platform mechanism that securely binds verification to the same file object later launched. Avoid a verify-then-replace race between path verification and process launch.
5. Verify the digest and attestation claims against the approved trust policy. Any missing verifier, unavailable trust data, malformed attestation, mismatch, unsupported platform, or verification timeout must fail closed.
6. Launch the exact verified file without a shell, with a minimal environment, bounded stdio, and no inherited secrets.
7. Do not fall back to a different executable if verification or launch fails. Surface a generic actionable error without logging absolute workspace paths, executable contents, secrets, or raw stderr.
8. Tie the process to one extension activation lifecycle; dispose it on deactivation and revoke registered workspace handles on folder removal/shutdown.

## Packaging and release requirements

- Build and attest release artifacts only from the trusted source ref and reviewed workflow identity.
- Pin third-party GitHub Actions to reviewed immutable commit SHAs before treating the workflow as a release supply-chain control; version tags alone are mutable references.
- Retain artifact digests and attestation verification evidence for release review.
- Verify the VSIX subject and the selected executable subject. Verifying only the VSIX does not prove the runtime-selected executable matches the intended target unless the package contents are independently bound and checked.
- Ensure release packaging does not silently include stale binaries from the checkout or a previous build.
- Keep pull-request packaging useful for tests, but never accept its artifacts as trusted release inputs.
- Test missing, replaced, truncated, wrong-architecture, unsigned/unattested, wrong-ref, wrong-workflow, wrong-repository, and expired/revoked trust material cases.

## Explicit non-goals

This design does not authorize workspace writes, patch application, command execution, or approval grants. A valid artifact attestation establishes a build-provenance claim under a trust policy; it does not establish that the program is bug-free, that a workspace is safe, or that a user approved an operation.

The Rust protocol's capture acknowledgement still does not deliver task-consumable file content. The separate Rust-owned content-consumption design remains required before task-path migration.

## Exit criteria

Do not instantiate `RustSidecarClient` in production activation until:

- The verification architecture and trust policy are approved.
- The exact launched file is cryptographically bound to the verified digest.
- Per-platform verification behavior and failure modes are tested on supported OS/architectures.
- Package-level tests prove there is no PATH/workspace/user-setting fallback.
- Independent security review accepts the trust root, verifier, update/revocation, and TOCTOU design.


## Current-head review update — 2026-12-11

### Implementation alignment
- Reviewed this branch's `src/extension.ts`, `src/core/locoAgent.ts`, `src/core/rustSidecarClient.ts`, `package.json`, and authority build workflow. The current activation path constructs `LOCOAgent`; the reviewed activation/agent files do not import or instantiate `RustSidecarClient`. The client class itself still has a direct `spawn(executable, [], { shell: false, ... })` path and only accepts a resolver callback; it contains no artifact verifier or attestation-policy gate. This class must remain unused by production activation until a verifier is implemented and its result is cryptographically bound to the launched file.
- **Scope clarification:** this authority-sidecar launch gate does not mean all legacy TypeScript workspace mutation is disabled. `LOCOAgent.applyPatch()` currently reads and writes a workspace file through `vscode.workspace.fs.writeFile`. It is separate from the Rust authority client and is not made safe by artifact provenance. The product-level patch/write disablement claim must be tracked and enforced separately; do not represent this runtime-verification document as disabling that existing method.
- The current `LOCOAgent.executeShell()` permits only two fixed read-only Git commands. This is not arbitrary command execution, but it is an existing child-process path distinct from the authority sidecar. Keep the threat-model boundary explicit.
- The authority sidecar's workspace capture API returns an acknowledgement/byte length only; it does not deliver file content to the TypeScript agent. Provenance verification cannot close that separate task-content integration gap.

### Workflow and source freshness
- PR #142 head `71e64e8ce84da231c0222b20fca987d30b6543d1` is based on stale PR #141 base `0e61e1e4f4dab3a23940ba5c4f0f7efad563df2d`. The workflow file present in this branch is that older snapshot: it uses mutable action tags and grants `id-token: write` / `attestations: write` at workflow scope.
- The later PR #145 workflow source at `98ec0274c3ef40c42f08013b6e7370409b4a2b9d` uses full-SHA action pins, workflow-level `contents: read`, and scopes OIDC/attestation write permissions to the dedicated trusted-main attestation job. Do not infer those newer workflow protections are present in PR #142's resolved tree until its base/stack is reconciled.
- PR #145 exact-head run #48113732325 has six successful validation/build/package jobs and one expected skipped trusted-main attestation job on the pull-request event. It provides no trusted-main attestation evidence. The earlier run ID `45571797788` recorded in this branch's decision text is stale for the current PR #145 head.
- The newer workflow does not implement Authenticode or Developer ID/notarization signing. The platform-signing requirements in the decision remain unmet.

### Review disposition
- PR #142 is open/draft; exact head `71e64e8ce84da231c0222b20fca987d30b6543d1`; two commits ahead of its declared base, and no exact-head PR or push workflow runs were returned.
- Formal PR reviews: 0; inline review threads: 0; PR conversation comments: 0. No independent security approval.
- Compare with current PR #141 head `171f3c3d4197b463135baf8fd0b018c39a2d3ec5`: diverged, 2 ahead / 1 behind at merge base `0e61e1e4f4dab3a23940ba5c4f0f7efad563df2d`. Compare with current PR #145 head `25b3f3c503a1c0cadd39fd034363ab8ae160cdcb`: diverged, 2 ahead / 10 behind at the same old base. REST comparisons are not an ordered-parent or resolved-tree audit.
- No direct contradiction was found in the core exact-artifact trust-policy and fail-closed requirements. The above scope/freshness corrections are required before this document is treated as a current implementation status.
- This is a scoped documentation/source-alignment review, not independent security approval. No code, signing, verifier, runtime launch, or authority capability was changed or enabled.
