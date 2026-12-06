# loco-core — Rust security-core prototype

This is the initial Rust policy-evaluation prototype for LOCO Agent.

## Scope (prototype only)

- Deserialize typed action proposals.
- Reject unsupported contract versions and missing IDs.
- Apply a basic relative-path syntax guard.
- Allow basic read proposals only when the prototype read policy is enabled.
- Require approval for patch and command proposals.
- Reject invalid limits and empty executable strings.

## Explicitly not implemented

- No filesystem reads or writes.
- No command/process execution.
- No canonical workspace containment.
- No symlink or TOCTOU protection.
- No cryptographic approval binding or replay prevention.
- No persistent policy, capabilities, or audit ledger.
- No IPC/sidecar.
- The read `allow` decision is only a policy prototype result and must not be wired to actual file I/O until filesystem enforcement is implemented.

## Tests

Unit tests cover the prototype decision logic and basic path syntax. Run locally from this crate:

```sh
cargo test
```

Do not treat these tests as a security certification. This is groundwork for the next milestone: filesystem-aware workspace boundary validation and approval binding.


## Bounded workspace read prototype

`workspace_fs::read_workspace_file` provides a bounded read helper with path validation, regular-file checks, metadata size precheck, and a capped read to detect growth. It is not wired into proposal execution or authorization. Path validation/open remain separate and can race; production use requires handle-relative/race-resistant OS primitives, action authorization, and approval enforcement. No write or command executor is implemented in this PR.

## Action approval binding prototype

The approval binding module hashes a Rust-serialized action and checks that a supplied challenge digest matches the action currently being evaluated, plus an expiry timestamp. Digest comparison uses constant-time equality.

Important limitations:
- Challenge IDs are caller-supplied and not guaranteed unique.
- No signature/MAC authenticates challenge or approval data.
- No replay/one-time consumption store exists.
- Caller-provided time is trusted input; a trusted clock must be provided.
- The Rust serde JSON representation is not a cross-language canonical JSON format. Python/TypeScript must not independently compute this digest until canonical serialization is standardized.
- This is not yet connected to action execution.

This provides a binding-validation prototype, not a complete approval system.


### Current-head review note — 2026-12-06

A scoped review of the approval-binding prototype found that the original digest decoder sliced an attacker-controlled UTF-8 string at fixed byte offsets. A malformed 64-byte digest with a multibyte character crossing a slice boundary could panic the verifier instead of returning a validation error. The decoder now parses ASCII hex nibbles from bytes and returns `InvalidDigestFormat` for non-ASCII input; a regression test covers the panic-shaped input.

Fix commit: `3d24b780d34a9d10f22619117d1f3731f17c5762`.

This correction only hardens malformed digest parsing. It does not resolve the documented prototype limitations: challenges remain unauthenticated, replay/one-time consumption is not enforced, time is caller-supplied, challenge identifiers/payload bounds are not fully governed here, and Rust serde JSON is not a cross-language canonical encoding. Do not use this module as production approval authorization or connect it to execution based on this review.

Follow-up regressions verify that the byte decoder accepts mixed-case ASCII hexadecimal input and rejects 63-byte/65-byte digest values. Test commits: `b0840bbc8e4f9082ee202ee55112c8ee5558c90e` and `e4693e15c8a2b799b5e0f8e1cc54f004e5046bcd`. Exact source/test-head Rust Core Tests [#47648769807](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47648769807) passed on Ubuntu, macOS and Windows.
