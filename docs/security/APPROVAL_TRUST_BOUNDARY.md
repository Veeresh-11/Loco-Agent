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


## Rust-owned clock implementation checkpoint — 2026-11-24

PR #83 introduces a process-wide Rust wall-clock guard and changes the SQLite store API so challenge issuance and consumption obtain time internally. Challenge issuance accepts a bounded TTL (1–300 seconds) and computes absolute expiry inside the store; consumption no longer accepts a caller-supplied timestamp. Backward wall-clock movement during the running process returns an error and fails closed.

This does **not** solve wall-clock rollback across process or machine restart. The persisted expiry is still Unix wall time. It also does not make challenge IDs unpredictable, authenticate a user, or protect the SQLite file from same-user tampering. The caller currently supplies the challenge ID; cryptographically random nonce generation and platform-authenticator assertions remain separate work.

The clock abstraction has deterministic tests for backward movement, expiry, range overflow, and clock failure. Exact-head cross-platform CI is required before treating this checkpoint as validated.


## Cryptographic challenge nonce checkpoint — 2026-11-24

PR #84 changes the store to generate a fresh 256-bit challenge identifier from the operating system random source using `getrandom`. Callers no longer choose the challenge ID. The returned identifier is 64 lowercase hexadecimal characters and remains bound in SQLite to the canonical action digest and store-owned expiry.

This improves unpredictability and prevents caller-selected ID collisions, but is not itself authenticated approval. The nonce is not a signature, the UI must treat it as opaque, and a future platform authenticator must bind its signed assertion to this nonce, the relying-party/application identity, and the action digest. Entropy-source failure fails closed. The database is still not protected from same-user tampering by this change.


## Process-restart invalidation checkpoint — 2026-11-24

PR #85 adds a random process epoch to the approval database. On authority startup, Rust rotates the active epoch. Challenges are stored with the epoch that issued them; consumption requires both the issuing store handle and persisted singleton runtime epoch to match. Starting a new authority process therefore invalidates all outstanding challenges from the previous process, even if the wall clock moved backward while the application was stopped. A stale still-running store handle also fails closed after another authority process takes over.

This is a single-active-authority design: opening a second authority against the same database intentionally revokes the first authority's outstanding challenges. It does not protect against an attacker who can rewrite the SQLite database, forge its epoch rows, or compromise the authority process. OS ACLs, IPC peer identity, and a reviewed authenticator remain required.


## Monotonic in-process challenge deadlines — 2026-11-24

The follow-on approval-store change keeps a process-local monotonic deadline for each challenge issued by the current authority. Issuance records both the existing Unix expiry (for the persisted record and diagnostics) and a deadline derived from a monotonic elapsed-time source. Consumption requires both checks to pass. The monotonic deadline is held only in memory; a challenge without a matching in-memory deadline is rejected. The process epoch from PR #85 continues to invalidate all challenges across restart, so no monotonic clock value is persisted or compared across processes.

This narrows reliance on wall-clock time during a process lifetime, but does not make the wall clock trusted against reboot/OS-level manipulation, does not protect SQLite against same-user tampering, and does not authenticate user approval. The challenge store remains a prototype and cannot authorize production writes or commands.


## Persistent challenge retention and capacity — 2026-11-24

The approval-store follow-up adds bounded persistent cleanup during challenge issuance. Each issuance uses an SQLite immediate write transaction to serialize cleanup, total-row accounting, and insertion across connections. A cleanup pass deletes at most 256 rows that are consumed, wall-clock-expired, or belong to a prior process epoch. The store caps the total persisted challenge-row count at 4,096; if the ceiling remains reached after one bounded cleanup pass, issuance fails closed with a persistent-capacity error. Later issuance attempts can continue draining stale rows in bounded batches.

The in-memory monotonic deadline registry remains separately capped at 1,024 outstanding entries and prunes expired deadlines. The issuance lock order is SQLite write transaction followed by the shared deadline mutex, matching consumption's database-before-cache ordering to avoid lock inversion. A cache entry is inserted before transaction commit and removed if commit fails, so another connection cannot observe a committed row before its in-process deadline is available.

These are row-count and per-operation cleanup bounds, not a byte-level SQLite/WAL quota or a full audit-retention policy. SQLite page reuse/checkpoint behavior, filesystem quota, database ACLs, same-user tampering, and audit-log retention remain separate work. The challenge store is still a prototype and cannot authorize production writes or commands.



## Current-head source review — PR #89 persistent approval retention (2026-12-05)

Reviewed PR #89 at exact head 5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9; review comment #6202254240. The 4,096-row persistent cap, 256-row bounded cleanup, IMMEDIATE transaction serialization, 1,024-entry monotonic cache cap and transaction→cache lock order are present. Rust Core Tests #45326697672 and Contract Validation #45326697669 passed.

Blocking inherited issue: issue() and consume() sample wall/monotonic clocks before acquiring the SQLite IMMEDIATE transaction. A five-second busy wait can make expiry/cleanup checks stale. Descendant PR #90 moves both samples after lock acquisition and adds deterministic busy-handler synchronization tests; its macOS CI job is cancelled, so full validation remains incomplete. Keep PR #89 draft/open and do not accept independently of #90 and independent security review.


## Exact-head review refresh — PR #89 persistent approval retention (2026-12-05)

Re-fetched the live PR #89 source and compared its current branch head `b44fd8e83133d5b90fcd4fbcf87068a43554b3f7` with its declared base head `f5ea3aab794ecf752a4c107cfeb325d262fc1e92`. The branch contains five commits after its merge base and is one commit behind the newly advanced live PR #88 branch head `5d079655e852fc4144845cc5cf1f63260d347904`; do not describe it as cleanly based on the current PR #88 head. PR #89 remains draft/open.

Current source re-verification:
- `MAX_PERSISTED_APPROVAL_CHALLENGES = 4096` and `APPROVAL_RETENTION_BATCH_SIZE = 256`.
- `prune_persistent_challenges` deletes at most one batch of consumed, wall-clock-expired, or prior-process-epoch rows; persistent count and admission happen inside an IMMEDIATE transaction.
- In-memory deadlines remain capped at 1,024. Both issue and consume acquire the SQLite transaction before the deadline mutex, and issue removes the cache entry if commit fails.
- Tests verify a single bounded deletion batch and the row-count helper boundary. The test does not exercise the complete public `issue()` capacity-rejection path.

**Blocking inherited freshness defect remains in the current head.** In `issue()`, both `now_unix_seconds()` and `monotonic_now()` are sampled before `transaction_with_behavior(IMMEDIATE)`. In `consume()`, both clocks are likewise sampled before acquiring the IMMEDIATE transaction. With the configured five-second busy timeout, lock contention can outlast the challenge lifetime; the operation then evaluates expiry and cleanup using stale pre-lock values. The existing tests do not establish expiry during lock wait. The current-head review submission at the earlier head `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9` correctly identified this, and this refreshed source still contains it.

Exact-head workflow runs for current source head `b44fd8e83133d5b90fcd4fbcf87068a43554b3f7`: Rust Core Tests run #47507940914 and Contract Validation run #47507940918 both completed successfully. These green runs do not resolve the stale-clock defect. PR #89's only review submission is author-associated COMMENTED feedback; no independent approval or inline threads exist. GitHub currently reports mergeable=false; keep draft/open and unmerged.

PR #90 is the proposed descendant remediation: sample both clocks only after acquiring the SQLite write reservation and add deterministic two-connection busy-handler synchronization tests. Treat #90 as a separate exact-head review/validation gate; do not infer its fix is present in #89. The 4,096-row/256-row limits are row/work bounds, not a hard byte-level SQLite/WAL quota. Database ACLs, same-user tamper/rollback defense, WAL/SHM growth and audit retention remain unresolved.

**Disposition:** scoped retention/capacity implementation review refreshed at `b44fd8e83133d5b90fcd4fbcf87068a43554b3f7`; inherited stale-clock issue remains blocking; independent review, current-base ancestry reconciliation and full acceptance remain pending.

## PR #88 exact-head review refresh — 2026-12-05

Re-reviewed PR #88 at live head `5d079655e852fc4144845cc5cf1f63260d347904`. Its unique source delta from the previous reviewed head `f5ea3aab794ecf752a4c107cfeb325d262fc1e92` is documentation-only (`docs/security/APPROVAL_TRUST_BOUNDARY.md`); the Rust implementation remains unchanged. Against declared base `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602`, the branch is 4 commits ahead / 0 behind. The current PR #88 head is now the base head used by the live PR #89 branch; no integration is authorized by this fact alone.

### Current source findings
- The in-memory monotonic deadline cache remains capped at 1,024 entries and prunes expired entries before admission; capacity rejection is fail-closed.
- **Blocking lock-order inversion remains in this branch's source:** `issue()` acquires and holds the global deadline-cache mutex before opening/committing its SQLite transaction, while `consume()` obtains an IMMEDIATE SQLite transaction before acquiring that mutex. Concurrent issue/consume can wait in opposite lock order and stall until SQLite's busy timeout breaks one side with an error. The capacity helper test does not cover concurrent issue/consume lock ordering.
- **Inherited stale-clock issue also remains in this branch's source:** both `issue()` and `consume()` sample wall and monotonic clocks before acquiring their SQLite write lock. A busy wait can cross expiry while subsequent checks use stale readings.
- Descendant PR #89 changes issuance to SQLite transaction → cache mutex ordering and adds commit-failure cache cleanup. Descendant PR #90 moves clock sampling after IMMEDIATE transaction acquisition and adds deterministic busy-handler lock-wait tests. Those fixes must be validated on their own exact heads and integrated through a reconciled stack; they do not make this PR #88 head independently safe.

### Exact-head validation and disposition
- Exact-head Rust Core Tests #47508077732 passed all three platform jobs: Ubuntu Linux bind/distinct-filesystem fixtures, macOS nested APFS/firmlink metadata fixtures, and Windows NTFS mountpoint fixture. Contract Validation #47508077733 passed schema validation, TypeScript digest vectors and Rust core tests. These runs validate the PR #88 head, but green CI does not close the two source findings above.
- One author-associated COMMENTED review submission exists at prior head `f5ea3a...`; no inline review threads. No independent security approval is established.
- PR #88 remains draft/open. GitHub reports mergeable=true against its declared base, but the branch still contains the lock-order and stale-clock defects. **Disposition: exact-head refresh complete; do not accept or merge PR #88 independently.** Keep it dependent on the corrected PR #89/#90 descendants, reconciled ancestry, their exact-head cross-platform CI, and independent security review. Approval remains prototype-only; no production writes or commands.


## Standalone exact-head review — PR #189 retention reconciliation — 2026-12-06

Re-reviewed PR #189 at exact head a28e8d2172774c1deb6d1ab559626a8c85c6c0d5, including the complete unique diff in approval_store.rs and this trust-boundary document.

- Persistent challenge rows are capped at 4,096; each issue() attempt deletes at most 256 consumed, expired, or prior-process-epoch rows before checking persistent capacity.
- The deadline map remains capped at 1,024. The SQLite IMMEDIATE transaction is acquired before the deadline-cache mutex, matching the consume() lock order and avoiding the earlier lock inversion. A newly inserted cache entry is removed if the transaction commit fails.
- The persistent row count and cleanup are serialized in the SQLite write transaction. The helper-level tests cover one bounded deletion batch and the 4,096-row boundary.
- **Blocking inherited freshness defect remains:** issue() samples wall and monotonic time before acquiring the IMMEDIATE transaction; consume() also samples both clocks before the transaction. A busy wait can therefore make expiry and cleanup decisions using stale pre-lock time. PR #190 is the descendant that moves both samples after lock acquisition and adds deterministic two-connection busy-handler tests. Do not accept PR #189 independently of that remediation.
- The current PR #189 body states exact-head Rust Core Tests and Contract Validation are pending. No workflow runs were returned for exact head a28e8d2172774c1deb6d1ab559626a8c85c6c0d5; descendant PR #190 passing CI is not a substitute for #189 exact-head validation.
- No formal review submissions or inline threads were present. This is a scoped first-pass review, not independent security approval.
- PR #189 is 2 commits ahead / 0 behind its declared base security/bound-approval-challenge-cache at 12fe399c5c59cda18a5bb41ee26c28c130970e4b; merge base equals the declared base.

### Disposition
The bounded retention and lock-order changes are source-reviewed, but PR #189 remains blocked by pre-lock time sampling, missing exact-head CI, and independent security review. Keep draft/open. PR #190's post-lock fix is the required descendant reconciliation; do not merge PR #189 alone. Database ACL/private storage, same-user tampering/rollback, aggregate WAL/SHM limits, process ownership and authenticated user presence remain unresolved. No production approval or privileged operation is enabled.
