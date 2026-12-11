# Approval Trust Boundary — Design Decision

**Status:** Proposed; implementation blocked on platform capability review  
**Date:** 2026-11-24  
**Scope:** Authenticated approval evidence, challenge freshness, and trusted-time ownership

## Decision summary

The existing approval challenge is a digest-binding and replay-store prototype, not proof that a human approved an action. A challenge ID, action digest, SQLite row, UI click, or signature produced by a key available to the same untrusted extension process is not sufficient authentication.

The Rust security authority must be the sole verifier and consumer of approval evidence. TypeScript may display the exact action and collect a user interaction, but it must not mint trusted evidence, choose the authoritative timestamp, or call a privileged executor directly. Python/provider output remains untrusted.

No production approval authenticator is selected in this decision. A cross-platform cryptographic scheme must not be implemented until each supported OS has a reviewed user-presence/authenticator mechanism and a defined same-user malware threat model.

## Assets and security goals

- Integrity of the exact action approved: action kind, normalized target, parameters, and relevant target-state digest.
- Authenticity and freshness of the approval assertion.
- Single-use challenge consumption under concurrent requests and process restarts.
- Integrity and confidentiality of approval/audit persistence.
- Clear binding between the displayed proposal, the user's deliberate approval, and the Rust-authorized operation.

## Trust boundaries and roles

| Component | Trust | Allowed responsibility |
|---|---|---|
| AI provider / Python service | Untrusted | Produce bounded proposals only |
| TypeScript extension / webview | Presentation boundary; not an authority | Display canonical proposal, request approval, relay opaque evidence |
| Rust authority process | Policy and verification authority | Create challenge, derive time, verify evidence, consume challenge, authorize operation |
| OS authenticator / protected credential service | Potential trust anchor, platform-specific | Provide reviewed user-presence or protected-key operation |
| SQLite approval store | Local persistence; not independently trusted against same-user tampering | Record challenge lifecycle and replay state |

The OS credential service is not automatically a human-approval proof. A key accessible to any process running as the same user can be invoked by malware in that user session. Platform-specific UI mediation and same-user threat assumptions must be explicit.

## Required protocol shape

1. Rust creates a cryptographically unpredictable challenge nonce and stores it with the canonical action digest, contract version, creation time, expiry, and a one-time state.
2. Rust sends the UI a display DTO derived from the exact canonical action and challenge. The UI must not be able to alter the action or expiry while returning approval evidence.
3. The user reviews the complete security-relevant action and deliberately approves or denies it.
4. A platform authenticator produces an assertion bound to the challenge nonce, action digest, relying-party/application identity, and user-presence/user-verification policy. The assertion format is opaque to TypeScript.
5. Rust validates authenticator identity, relying-party/application binding, nonce, digest, expiry, signature/counter semantics where applicable, and the required user-presence policy.
6. Rust atomically consumes the challenge using an immediate transaction. Any malformed, stale, replayed, mismatched, unsupported, or unverifiable assertion fails closed.
7. Immediately before a controlled write or process operation, Rust revalidates the target identity/content and policy. Approval does not freeze mutable filesystem state.

A denial is terminal for that challenge. Retries require a newly issued challenge. The UI cannot convert a denial into an allow result.

## Time ownership and freshness

- The timestamp passed by TypeScript, Python, or a provider is never authoritative.
- The Rust authority obtains the current time from its own clock interface. The interface exists to make clock behavior testable; callers cannot supply production time.
- Expiry is checked inside Rust at challenge verification and again at the authorization boundary.
- A monotonic clock is used for elapsed-time checks within one process lifetime. Persisted absolute expiry requires wall-clock time and therefore has a clock-rollback limitation across process or machine restart.
- Until a platform-backed rollback-resistant time source is selected, Rust must detect backward movement during its lifetime and fail closed. Across restart, wall-clock rollback remains a documented residual risk; short TTL alone does not solve it.
- Clock synchronization, suspend/resume, VM snapshots, and time changes require platform-specific tests and explicit policy.

## Authenticator selection gates

Before implementation, evaluate each supported platform separately (Windows, macOS, Linux):

- Can the platform produce a user-presence assertion through a trusted OS-owned prompt rather than a webview-supplied boolean?
- Is the private key inaccessible to arbitrary same-user processes, or is same-user malware explicitly outside the threat model?
- Can the assertion bind application identity, challenge nonce, and action digest?
- What are enrollment, recovery, device replacement, remote-desktop, headless, and locked-session behaviors?
- Can the Rust authority independently verify the assertion and revoke/re-enroll credentials?
- What happens when the platform facility is unavailable? Required behavior is deny/fail closed, not silently downgrade to a UI click or unsigned message.

Do not assume that a generic OS keychain, DPAPI, Keychain, Secret Service, or a software-held Ed25519 key alone proves user presence. Credential storage and user authorization are separate properties.

## Required Rust interfaces (design target)

- `ApprovalAuthenticator`: verifies a platform assertion against a Rust-issued challenge and returns a typed authenticated principal plus verified user-presence properties. No boolean `approved=true` from the UI.
- `ApprovalClock`: authority-owned time source with wall-clock and monotonic readings; no production method accepts a caller-supplied `now`.
- `ApprovalChallengeStore`: persists nonce, action digest, authenticator binding, expiry, terminal state, and replay/counter state as required by the selected authenticator.
- `ApprovalVerifier`: orchestrates exact-action binding, authenticator verification, freshness, and atomic consumption; returns a narrow authorization capability rather than a general-purpose allow flag.

These are design names, not implemented or stable public APIs. Do not expose private keys to TypeScript or Python. Do not store raw biometric, PIN, or authenticator secrets in LOCO.

## Failure and downgrade policy

Fail closed for unknown authenticator types, missing enrollment, unavailable platform APIs, invalid signatures, wrong application identity, missing user presence, expired challenges, replay/counter rollback, clock rollback, DB corruption/locking, and action/target mismatch. There is no fallback from authenticated approval to a plain UI click.

The prototype challenge format and SQLite store are not production approval evidence. Existing callers that provide timestamps remain test/prototype-only until migrated.

## Threats not solved by this design alone

- Malware with the same privileges as the logged-in user may control the extension, inject into the Rust process, invoke OS authentication APIs, or tamper with local state depending on platform protections.
- A compromised OS/kernel, malicious administrator, debugger, or physical attacker may bypass local controls.
- A trusted prompt that displays only a generic “approve” message does not prove the user reviewed the exact action.
- Authentication does not prevent stale target state; the writer must revalidate immediately before mutation.
- SQLite WAL/database files need restrictive OS ACLs and a defined corruption/recovery policy; replay correctness is not tamper resistance.

## Implementation exit criteria

1. Written same-user attacker model and platform-specific authenticator decision.
2. Rust-owned challenge generation and clock; no production caller-supplied time.
3. Signed/attested assertion binds application, nonce, exact action digest, and verified user presence.
4. Tests for wrong principal, wrong app, altered action, nonce replay, expired assertion, counter rollback, clock rollback, process restart, and concurrent consumption.
5. Fail-closed behavior when the platform authenticator is absent or unavailable.
6. Security review of credential enrollment, recovery, revocation, IPC peer identity, and DB ACLs.
7. End-to-end test proves UI display → OS-owned user interaction → Rust verification → atomic consumption → target freshness check.

Until these criteria are met, the feature must remain explicitly labeled a prototype and must not authorize production privileged writes or command execution.


## Initial platform API survey — 2026-11-24 (research, not a selection)

Public platform documentation supports investigating a FIDO2/WebAuthn assertion flow, but does not yet establish a common implementation:

- **Windows:** Microsoft's native Win32 WebAuthn API documents Windows Hello platform authentication and external FIDO2 security keys, with a minimum of Windows 10 version 1903. This is a viable candidate for a Rust-native adapter, subject to API version, RP identity, user-verification flags, assertion parsing, and packaging review. Sources: [Microsoft WebAuthn API](https://learn.microsoft.com/en-us/windows/win32/webauthn/-webauthn-portal), [WebAuthn API reference](https://learn.microsoft.com/en-us/windows/win32/api/_webauthn/).
- **macOS:** Apple's LocalAuthentication framework provides OS-mediated biometric/passcode evaluation and can gate Keychain item access. The documented API's high-level result is a pass/fail authentication result; that alone is not a portable, signed assertion binding an exact LOCO action digest. A keychain item protected by user presence may be a building block, but a separate cryptographic operation and application/action binding must be demonstrated. Sources: [Local Authentication](https://developer.apple.com/documentation/localauthentication), [Accessing Keychain items with Face ID or Touch ID](https://developer.apple.com/documentation/localauthentication/accessing-keychain-items-with-face-id-or-touch-id).
- **Linux:** The Credentials for Linux `libwebauthn` project describes WebAuthn/FIDO2 support over pluggable transports and a D-Bus portal direction, but its published feature table marks TPM 2.0 platform authentication as planned. This is not evidence of a universally installed OS-owned platform authenticator. Availability, portal support, distribution packaging, and user-presence semantics need independent validation. Source: [Credentials for Linux libwebauthn](https://github.com/linux-credentials/libwebauthn).

**Research conclusion:** WebAuthn/FIDO2 is a promising protocol candidate because it can bind a fresh challenge to a relying-party identity and return a verifiable assertion. It is not yet approved as LOCO's cross-platform authenticator. Native platform API parity, origin/RP identity strategy for a local desktop application, user-verification policy, transaction-display limitations, and Linux availability remain open. A generic FIDO assertion generally proves authenticator participation for an RP challenge; it does not necessarily display or cryptographically attest the full human-readable command/file diff. LOCO must display the exact action in its own trusted UI boundary and must not overstate what the authenticator attests.

No dependency, native API, key enrollment flow, or production code is selected by this survey.


## Transaction-display integrity gate — 2026-12-05

A platform-authenticator assertion bound to the action digest proves, at most, that the selected authenticator participated in a challenge for those bytes under its reported user-presence/user-verification policy. It does **not** prove that the person saw, understood, or deliberately approved the corresponding human-readable action.

This distinction is material because TypeScript/webview is currently classified as a presentation boundary, not an authority. If the renderer or its IPC path is compromised, it may display a harmless proposal while requesting an authenticator assertion for a different, more dangerous action digest. Preventing the UI from changing the action fields in the returned DTO does not prevent this display substitution.

Before production approval can claim that a person approved the exact action:

- Define and review the trusted display boundary separately from the authorization boundary. If compromised TypeScript/webview or same-user process injection is in scope, a renderer controlled by that attacker cannot be the sole trusted transaction display.
- Either provide a reviewed integrity-protected confirmation surface that renders the canonical Rust-owned action (including all security-relevant parameters, target path, command arguments/environment where applicable, and patch content/summary) and binds the confirmation to the exact challenge digest, or explicitly narrow the attacker model to exclude compromise of that display process and document the protections supporting that assumption.
- Do not describe WebAuthn user presence, Windows Hello, LocalAuthentication success, a touch, or a generic OS “approve” prompt as proof that the user reviewed the full transaction unless the selected platform mechanism actually displays and binds those transaction details.
- If no trusted transaction display can be established on a platform, the platform may provide only an authenticator/user-presence signal; that is insufficient for a production claim of informed approval of the exact action. Fail closed for privileged operations.

Add adversarial acceptance tests in which the displayed action differs from the challenge digest, the display omits or truncates a security-relevant argument/path/diff, the display is stale while the challenge changes, and a compromised renderer attempts to substitute the action. The test must demonstrate that the user-facing confirmation and Rust-consumed digest cannot diverge.

This is an additional exit gate, not a selected UI or authenticator implementation. The feature remains prototype-only until the trusted-display threat model and platform-specific implementation are independently reviewed.


## Current-head scoped review — 2026-12-05

Reviewed the current branch head `494cd5af0b46bd39918c3b92f01bd6dab83cfc35` across the three documentation paths in PR #81. The trust roles and fail-closed protocol remain consistent, and the transaction-display integrity gate above is a necessary additional condition: an authenticator assertion bound to a digest does not prove the user saw that transaction. No authenticator or production protocol is selected.

Current base `security/approval-store-concurrent-consumption` is `a2cad679a5f9e8402c81c5848ff92450c5f19aa7`; the branch is 5 ahead / 0 behind. This is documentation-only, so runtime CI is not applicable. Independent platform-specific authenticator, same-user threat-model and trusted-display review remain mandatory. PR #81 stays draft and prototype-only.


## Current dependency and review status — 2026-12-11

- PR #81 documentation head reviewed: `10102fa6bca5eedd92839f098e921dadd57ab210`. GitGuardian check #145588311218 succeeded; no Rust Core Tests or Contract Validation runs exist for this docs-only PR.
- The trust-boundary design remains proposed, not implemented. No platform authenticator or signing protocol is selected. Rust-owned clock, verified user-presence assertion, application/action binding, trusted transaction display, same-user threat model, enrollment/recovery, replay persistence, IPC identity and target freshness remain exit criteria.
- PR #81 declares PR #80 base `a2cad679a5f9e8402c81c5848ff92450c5f19aa7`; live PR #80 branch head is `4d3593f40fa68dd15782126687ee7cbec579b546`. Compare live base -> PR #81: 6 ahead / 2 behind, diverged. PR #81 is non-mergeable pending Git-enabled ancestry/resolved-tree reconciliation.
- PR #80 is stale relative to PR #79 and lacks the newer challenge-ID 128-byte printable-ASCII policy; PR #79's current review also found `ApprovalStore::is_consumed()` bypasses that validator. The dependent approval-store stack must not be treated as complete.
- PR #79 source/docs head `a92416b...` has successful Rust Core Tests #47543275406 and Contract Validation #47543275453; PR #80 source head `d2aa447...` has successful Rust #47523034767 and Contract #47523034844. These exact-head results do not validate PR #81.
- Formal documentation review comment: `6301741677`. Keep this design proposed and prototype-only; no production privileged write or command execution may rely on the current unsigned challenge DTO or caller-supplied timestamp.