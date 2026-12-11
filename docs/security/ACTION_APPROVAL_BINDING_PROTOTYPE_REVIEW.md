# Action approval binding prototype — scoped security review

**Review date:** 2026-12-11  
**Repository:** `Veeresh-11/Loco-Agent`  
**Branch / PR:** `security/action-approval-binding` / PR #15 (open, draft)  
**Exact branch head:** `73c59fe3141f568ae48144793e10a76f671541ba`  
**Declared base:** `ci/rust-core-tests` at `3df285889d0cb4215c614fd13bf60d69314bac76`  
**Disposition:** scoped source review complete; prototype is not production authorization and PR remains blocked from merge.

## Scope and ancestry

PR #15 changes four paths: `core/loco-core/Cargo.toml`, `core/loco-core/README.md`, `core/loco-core/src/approval_binding.rs`, and `core/loco-core/src/lib.rs`. The declared base is still at the recorded SHA. GitHub compare reports 10 commits ahead / 0 behind with the declared base as merge base. The PR commit list shows a linear single-parent sequence from the base through the dependency, module, documentation, parser-fix, mixed-case and length-bound regression commits, ending at the current docs-only head. The latest head changes only the README; the source/test code is present in its ancestors.

## Source review

The module hashes `serde_json::to_vec(ProposedAction)` with SHA-256 and compares decoded 32-byte digests using `subtle::ConstantTimeEq`. Hex decoding now parses ASCII bytes rather than slicing attacker-controlled UTF-8 at string offsets. It rejects non-hex bytes and lengths other than exactly 64 bytes, accepts upper/lowercase ASCII hex, and avoids the previously identified malformed-UTF-8 panic. The tests cover stable digest, matching action, modified action, expiry boundary, blank ID, malformed digest, 63/65-byte values, mixed case and non-ASCII panic-shaped input.

No new direct defect was confirmed in the narrow digest parser and comparison implementation at this head. The following are material, explicitly documented prototype limitations and remain hard blockers:

1. **No authenticated challenge:** challenge fields are caller-deserializable and there is no signature or MAC binding the issuer/approver to the challenge.
2. **No replay protection or one-time consumption:** the same still-fresh challenge can be accepted repeatedly; there is no persistent consume/replay store.
3. **Untrusted time input:** `verify_approval_binding` accepts caller-supplied `now_unix`; no trusted monotonic/authoritative clock is established.
4. **No cross-language canonical serialization:** the digest covers Rust serde JSON bytes for `ProposedAction`; this is not a standardized canonical JSON encoding for TypeScript/Python. Other languages must not independently recompute it.
5. **Caller-controlled challenge IDs and missing bounds:** `create_challenge` accepts caller-provided IDs/expiry without uniqueness, format, length or TTL policy. `verify_approval_binding` checks only that the ID is nonblank. The digest API also accepts a `ProposedAction` directly and does not itself enforce action payload bounds; future callers must validate/bound the action before serialization.
6. **Not wired into enforcement:** the module is exported from the crate, but this PR describes it as a prototype and does not connect it to action execution. A successful function result is not production authorization.

## CI and PR governance

- Exact-head Rust Core Tests run [#47648893186](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47648893186) completed successfully on Ubuntu, macOS and Windows; all three `Cargo test` jobs and test steps passed.
- Exact-head combined commit status has zero status contexts. No exact-head Contract Validation run was returned in this check.
- PR #15 remains open/draft; GitHub reports mergeable=true against its declared base. Formal review submissions: 0. Inline review threads: 0. No independent security approval.
- The PR description's older statement that tests had not been run is superseded by the exact-head successful Rust workflow above; update the PR description before any readiness claim.

## Required follow-up before production use

- Replace caller-authored challenges with an authenticated issue/consume protocol, trusted identity and protected replay-resistant persistence.
- Bind the complete versioned proposal/action and exact snapshot identity/digest; standardize canonical cross-language bytes and publish shared vectors.
- Generate unique challenge identifiers inside the authority, enforce strict ID/payload/TTL bounds, and use a trusted clock sampled at the correct lock/transaction boundary.
- Make consumption one-time and atomic with the authorization decision; define restart, revocation, registration-generation and failure semantics.
- Integrate the verifier into the Rust-enforced operation path only after independent security review and end-to-end cross-language tests.
- Run exact-head contract validation and obtain independent review; preserve stack ancestry and all unique commits before any merge.

## Review limitations

This is a scoped review of the PR's four-path diff and its current head, not an independent cryptographic/security approval or a complete audit of the surrounding stacked PRs. REST compare plus the linear PR commit list is useful ancestry evidence but does not prove a final multi-PR resolved tree. Do not mark the branch fully reviewed for repository-wide completion until all required review criteria, CI and independent approval are satisfied.
