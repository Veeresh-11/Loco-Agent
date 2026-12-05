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


## SQLite database and WAL resource bounds — 2026-11-24

The next storage-hardening checkpoint configures a 16 MiB maximum SQLite main-database size using `PRAGMA max_page_count`, calculated from the database's actual page size. Initialization fails closed if an existing database is already larger than the configured page ceiling or SQLite cannot apply the ceiling. This bounds the main database file's page allocation; writes that need more pages fail with SQLite's full-database error.

The connection also sets `PRAGMA journal_size_limit=1048576` (1 MiB) and `PRAGMA wal_autocheckpoint=128` pages. These are WAL-retention/checkpoint controls, not a hard bound on instantaneous WAL growth: SQLite documents that checkpoint completion/reset can be delayed by long-lived readers, and journal_size_limit truncates the WAL only when SQLite resets it after checkpointing. The 128-page auto-checkpoint threshold is per connection and is configured on each approval-store connection. A pinned reader, unavailable checkpoint, filesystem exhaustion, or WAL growth beyond the target remains possible; callers must handle SQLite I/O/full/busy errors as failures, never bypass the store or disable journaling to recover.

The configured main-database cap is a page-based ceiling, so the effective byte limit is rounded down to a whole page. This does not bound filesystem allocation metadata, WAL shared-memory sidecar size, temporary files, backup copies, or total application storage. A true hard quota for the complete database/WAL/SHM set requires an OS/filesystem quota or a dedicated storage boundary, and remains future work. No `journal_mode=OFF` or unsafe durability downgrade is used. The approval store remains a prototype and cannot authorize production writes or commands.

SQLite references: [PRAGMA max_page_count and journal_size_limit](https://www.sqlite.org/pragma.html), [WAL checkpointing and checkpoint starvation](https://www.sqlite.org/wal.html), and [SQLite database page-count limits](https://www.sqlite.org/limits.html).


## Approval expiry must be sampled after SQLite lock acquisition — 2026-12-04

The approval-store review of PRs #83, #86, #89 and #90 identified an unresolved expiry-enforcement gap. The current `issue()` and `consume()` paths sample both the Rust-owned Unix clock and monotonic clock before acquiring an SQLite `IMMEDIATE` write transaction. Each connection has a 5-second SQLite busy timeout. A caller can therefore wait for a writer lock after its time sample has been taken.

For `consume()`, a challenge may expire while the caller is waiting, but the post-lock checks and conditional SQL update still use the earlier wall-clock value; the monotonic comparison likewise uses the earlier monotonic reading. If the lock is released before the busy timeout, an expired challenge can pass the stale checks. This is a security-relevant expiry enforcement gap. For `issue()`, the same ordering can shorten the effective TTL and make persistent cleanup use a stale expiry cutoff.

**Required acceptance criteria:**

1. Acquire the SQLite `IMMEDIATE` transaction before sampling either clock in both `issue()` and `consume()`.
2. Derive the Unix expiry and monotonic deadline, and run persistent cleanup, from post-lock clock readings. Preserve the consistent SQLite-transaction → deadline-cache-mutex lock order.
3. Add deterministic two-connection tests that hold a write transaction, prove the second operation is waiting for the lock, advance both injected clocks beyond a challenge deadline, then release the lock. Consumption must fail closed; issuance TTL must begin from the post-lock sample.
4. Do not rely only on arbitrary sleeps for the lock-wait proof; use explicit test synchronization such as a SQLite busy-handler signal or equivalent.
5. Verify clock failures after transaction acquisition roll back without consuming or partially inserting a challenge.

Existing expiry and concurrency tests do not cover expiry during the SQLite busy wait. Exact-head green Rust/contract CI for PRs #83, #86, #89 and #90 does not close this finding. The follow-up is recorded in [PR #90 review comment #7415412260](https://github.com/Veeresh-11/Loco-Agent/pull/90#issuecomment-7415412260).

This remains an author-side review checkpoint, not independent security approval. The approval store is still a prototype and must not authorize production writes or commands until the expiry, authenticator, IPC identity, storage protection and target-freshness gates are independently satisfied.


## Approval-store clock sampling review — 2026-12-04

A follow-up source review of the current PR #90 stack head `3a86a7337d48167970d340e082e2d8d065655d13` reconfirmed that `ApprovalStore::issue()` and `ApprovalStore::consume()` sample both the wall clock and monotonic clock before calling `transaction_with_behavior(TransactionBehavior::Immediate)`. The connection is configured with a 5-second SQLite busy timeout. If an operation waits for a writer lock and the challenge deadline passes during that wait, `consume()` can compare expiry against pre-wait timestamps and the SQL conditional update also receives the stale wall-clock value. Issuance similarly computes expiry and pruning cutoffs before the lock is acquired.

Required remediation remains: acquire the IMMEDIATE transaction before sampling both clocks; derive issuance expiry, monotonic deadline and persistent cleanup cutoff from post-lock readings; retain the SQLite-transaction then monotonic-deadline-mutex ordering. Add deterministic two-connection tests with an explicit lock-wait handshake (not only sleeps), advance injected wall and monotonic clocks while blocked, release the writer, and prove expired consumption is rejected and issuance TTL starts after lock acquisition. Test that clock failures roll back without partial rows/cache state.

This review reconfirms a blocking freshness defect; no source fix was made in this pass. PR #90 remains open/draft and has no independent review submissions or inline threads. Historical Contract Validation run #45327152699 and Rust Core Tests run #45327152665 passed on the then-tested head, but do not cover lock-wait expiry. Do not treat these results as satisfying the missing regression. Human-authenticator verification and privileged operations remain disabled.


## Approval-store post-lock remediation — implementation status 2026-12-04

The implementation has now been committed on PR #90 branch `security/sqlite-storage-bounds`, current head `61330e6564e6067a56bfd0ff582dffefc72d6c9d`.

- `issue()` acquires the SQLite IMMEDIATE transaction and validates the active process epoch before sampling wall and monotonic time. It calculates Unix expiry, monotonic deadline and persistent cleanup cutoff from those post-lock readings.
- `consume()` acquires the IMMEDIATE transaction and validates the active process epoch before sampling time or reading challenge state. It therefore no longer evaluates a challenge using timestamps taken before a SQLite busy wait.
- The database-transaction → deadline-cache-mutex ordering is preserved.
- Added file-backed, two-connection regressions using a synchronized test-only SQLite busy-handler callback. The tests explicitly signal that the second connection is blocked, advance injected clocks while blocked, release the lock, and verify expired consumption fails closed and issuance TTL starts from the post-lock readings. Added issuance clock-failure rollback/no-row coverage.
- Initial CI on intermediate commit `584b19b55c859ddcd46ea0d329bf291526dd3bfb` exposed two test harness compile issues: rusqlite's busy-handler API requires a function pointer rather than a capturing closure, and the blocker store needed a mutable binding. Both were corrected in current head `61330e6`.
- Current exact-head Contract Validation run #47366482266 and Rust Core Tests run #47366482273 are pending. Do not consider this gate closed until both complete successfully across the configured platform matrix and the final source is reviewed independently.

**Disposition:** implementation committed; validation pending; inherited finding remains open; PR #90 remains draft/open. This does not enable human-authenticated approval or privileged operations.


### PR #90 exact-head CI update — 2026-12-04
- Contract Validation #47366482266 passed, including the Rust core test command.
- Rust Core Tests #47366482273: Ubuntu passed core tests and Linux mount-boundary checks; Windows passed core tests and real NTFS mount-boundary checks; macOS was still queued at the latest status check.
- Full platform-matrix validation remains pending until macOS completes successfully. Keep the post-lock freshness gate open and do not promote the approval store to production authority.



## PR #90 CI status correction — 2026-12-05

The earlier status note said the macOS job was still queued. The exact-head Rust Core Tests run #47366482273 is now completed with overall conclusion failure because its macOS job was cancelled; Ubuntu and Windows jobs passed. Contract Validation #47366482266 passed. The full platform matrix is therefore incomplete, not green. A new macOS run is required before the post-lock approval-store implementation can be considered fully validated. This does not change the source-level post-lock remediation description or enable approval authority.


## PR #90 Windows junction-race correction — exact validation status (2026-12-05)

The test-only Windows race correction was committed on PR #90 as code commit `16518c56084cd09304c75ae4862d2bebb3ea29c2`. The current PR #90 branch head subsequently advanced to documentation commit `cac6871256f8f108f02c10e5ff369f7c805822f3`. The code correction distinguishes Windows raw OS error 32 (sharing violation) as an expected blocked rename while preserving failure for other OS errors; it requires both a successful junction replacement and a blocked rename, and still asserts that capture never returns the outside sentinel.

**Exact validation evidence:** the corrected code commit has one reported check run, GitGuardian Security Checks #145639915625, which passed secret scanning. The commit's combined status is pending with zero CI statuses. No Rust Core Tests or Contract Validation run was returned for the corrected code commit or the subsequent documentation-only head. Therefore the Windows correction is **not CI-validated**. The earlier Rust Core Tests run #47507794504 on the pre-correction code head failed on Windows in this test; Ubuntu and macOS passed. The earlier Contract Validation #47507794534 passed on that pre-correction head. Do not carry those results forward as validation of `16518c5`.

The corrected race test itself also needs a deterministic scheduling check: the start barrier does not by itself guarantee that the writer observes at least one sharing violation while the reader holds a descendant handle. If a hosted Windows run exposes flakiness, add an explicit synchronization point that proves a capture has acquired/retained the directory handle before asserting the blocked rename. Keep PR #90 draft/open until the exact corrected code is validated on all configured Rust platforms and Contract Validation passes.

The approval store remains a prototype. No human authenticator, private storage ACL, aggregate DB/WAL/SHM quota, protected recovery/backup path, IPC peer-identity enforcement, or production privileged-write authorization is implemented by these changes.
