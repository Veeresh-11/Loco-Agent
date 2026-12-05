
## Platform research notes (initial, documentation-backed)

These notes are an initial evidence pass, not a finalized implementation decision. The research must be validated against the actual Rust crate/platform support matrix and filesystem behavior before implementation.


### Linux — candidate approach, not yet selected

- Linux `openat2()` offers path-resolution controls including `RESOLVE_BENEATH`, `RESOLVE_IN_ROOT`, `RESOLVE_NO_MAGICLINKS`, and `RESOLVE_NO_SYMLINKS`. These are designed for restricting untrusted path resolution; no single flag should be treated as the complete workspace boundary.
- `RESOLVE_NO_SYMLINKS` rejects symlink traversal across path components and implies `RESOLVE_NO_MAGICLINKS`; the implementation should still explicitly consider magic-link behavior and supported kernel versions.
- Directory-fd-relative operations should be considered to reduce dependence on ambient current-directory state.
- `rename()` replacement semantics are documented as atomic with respect to the destination name on Linux, but atomic namespace replacement is not equivalent to durable data or race-free authorization. Durability requires separate flush policy and filesystem consideration.
- Candidate Linux primitives: `openat2`, `O_NOFOLLOW`, `fstat` identity/type checks, and `renameat2` where its flags are appropriate. Kernel/filesystem support and safe fallback policy remain to be decided.

References:
- https://man7.org/linux/man-pages/man2/openat2.2.html
- https://man7.org/linux/man-pages/man2/rename.2.html

### Windows — candidate approach, not yet selected

- Windows reparse points include symbolic links and other filesystem redirection mechanisms; a safe path policy must inspect reparse-point attributes and handle behavior rather than just normalize strings.
- Microsoft documents `FILE_FLAG_OPEN_REPARSE_POINT` / `FILE_FLAG_OPEN_REPARSE_POINT` behavior through `CreateFile`, allowing the caller to open the reparse point itself rather than following normal processing. This is a building block, not a complete traversal defense.
- `ReplaceFile` is a candidate replacement primitive and Microsoft documents preservation of original-file attributes such as creation time, ACLs, and encryption attributes. The desired metadata policy must be explicit; blindly preserving metadata may also preserve unwanted properties.
- File identity, sharing modes, directory-handle traversal, and race behavior require additional research and dedicated Windows tests before a design decision.

References:
- https://learn.microsoft.com/windows/win32/fileio/reparse-point-operations
- https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew
- https://learn.microsoft.com/windows/win32/fileio/moving-and-replacing-files

### macOS — candidate approach, not yet selected

- Apple's Secure Coding guidance recommends exclusive temporary-file creation using `O_CREAT` and `O_EXCL`, followed by descriptor-based operations.
- The guidance also describes using `O_NOFOLLOW` when opening existing files and checking descriptor-based metadata such as ownership, type, and permissions.
- These references provide useful building blocks, but they do not establish a complete directory-relative, atomic replace, durability, or TOCTOU strategy for LOCO Agent. Those details require focused research and tests.

References:
- https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html
- https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/open.2.html

### Research status and guardrails

Linux has a stronger initial candidate set of path-resolution controls documented in the sources above. Windows and macOS references identify useful reparse/no-follow and exclusive-creation primitives but do not yet justify choosing an end-to-end write design. Do not claim identical guarantees across platforms. Next research should compare exact handle-relative traversal, file identity, atomic create/replace, flush/durability, filesystem support, and failure semantics before implementation.


## PR #143 scoped immutable action pin review — 2026-12-05

Re-reviewed PR #143 at workflow code head `ec744f4ca9a7ea4dad6c72b15b702c9eb7d08206`. Its only unique path is `.github/workflows/authority-native-artifact-builds.yml`; the six external action references (checkout, Rust toolchain, artifact upload/download, Node setup, provenance attestation) use full lowercase 40-character commit SHAs. Retrieved each upstream `action.yml` at its exact pinned SHA successfully; this confirms the refs resolve, not that their full source/bundled dependencies are safe.

Exact-head Authority Native Artifact Builds [run #45589239943](https://github.com/Veeresh-11/Loco-Agent/actions/runs/45589239943) passed all four native build/stage/upload jobs and the dependent VSIX packaging/archive-membership validation. The trusted-main attestation job was skipped as expected on a pull-request event; no claim is made that trusted-main attestation generation was exercised by this run.

Remaining gates:
- At the time of the initial manifest review, both checkout steps relied on the default `persist-credentials: true`. The follow-up below now explicitly sets `persist-credentials: false` on both pinned checkout steps in this PR branch.
- The Rust toolchain action is pinned, but its `toolchain` input is omitted and therefore follows moving `stable`; explicit compiler-version pinning is tracked separately in #152.
- Action manifest/ref inspection is not a complete source or transitive-dependency audit, and provenance attestation on main still needs trusted policy/verification review.

No defect found in the scoped immutable-reference replacement itself. PR #143 is one commit ahead / zero behind its declared base #141, with the PR head as merge base. This is a scoped workflow review, not independent supply-chain approval or merge authorization. Review comment #6200911461 records the re-review.


## PR #143 checkout credential follow-up — 2026-12-05

Re-review of the pinned native-artifact workflow found that its two `actions/checkout` steps still relied on the action's default `persist-credentials: true`. The workflow token is read-only, but leaving it in local Git configuration unnecessarily exposes that credential to subsequent PR-controlled build/package scripts.

Both pinned checkout steps now explicitly set `persist-credentials: false` in workflow commit `89b8fb9ae78b7b8832532b546e698e3be4d366e0`. This retains immutable action references while preventing checkout from persisting the token in Git configuration. Exact-head Authority Native Artifact Builds CI must pass after this change; the prior successful run is pre-fix and does not validate this correction.

Separate gates remain: the Rust toolchain action is pinned but defaults to moving `stable`; immutable action SHAs do not replace source/bundled-dependency review; and trusted-main provenance attestation has not yet been exercised under a protected-main trust policy.
