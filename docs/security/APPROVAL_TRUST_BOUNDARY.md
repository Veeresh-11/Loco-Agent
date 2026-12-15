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



## Current-head source review — PR #90 approval-store post-lock expiry remediation (2026-12-05)

Reviewed PR #90 at exact head 61330e6564e6067a56bfd0ff582dffefc72d6c9d; review comment #6202247020. No blocking source defect found in the post-lock remediation. issue() and consume() acquire an IMMEDIATE transaction and verify the active process epoch before sampling wall and monotonic clocks. The tests use a synchronized two-connection busy-handler to prove lock wait before advancing clocks; they cover expired consume after lock wait, issuance TTL starting after lock wait and clock-failure rollback.

Exact-head Contract Validation #47366482266 passed. Rust Core Tests #47366482273 overall failed because the macOS job was cancelled; Ubuntu and Windows passed. This is incomplete platform validation, not a reported test assertion failure. Re-run macOS at this exact head. The 16 MiB max_page_count is a main-database page ceiling; the 1 MiB journal_size_limit is a WAL retention target and not a hard instantaneous cap; wal_autocheckpoint is 128 pages. No private directory/ACL, aggregate quota, custom VFS, backup/restore or authenticator is implemented. Keep draft/open and prototype-only pending macOS rerun and independent review.


## Windows junction-race test correction — 2026-12-05

PR #90's refreshed exact-head Rust Core Tests run #47507794504 passed Ubuntu and macOS but failed the Windows job in `windows_root_handle::tests::intermediate_junction_replacement_race_never_captures_outside_bytes`. The failing operation was a directory rename that returned Windows error 32 (sharing violation) while the adapter's retained descendant handle intentionally denies `FILE_SHARE_DELETE`. The test writer then panicked on an unguarded junction-removal/restore `unwrap()`. The Windows fixture's NTFS virtual-volume teardown completed successfully.

A test-only correction was committed to PR #90 branch `security/sqlite-storage-bounds` as `16518c56084cd09304c75ae4862d2bebb3ea29c2`. The race writer now counts only raw OS error 32 as an expected blocked rename, continues to fail on all other rename errors, and requires at least one completed directory replacement and at least one blocked rename. When a rename succeeds, junction removal and directory restoration remain mandatory assertions. The reader continues to reject any captured bytes other than the in-workspace sentinel and validates the snapshot payload.

**Validation status:** no workflow run had yet been returned for commit `16518c56084cd09304c75ae4862d2bebb3ea29c2` at the time of this update. Do not mark the Rust matrix green until the exact-head Windows, Ubuntu and macOS jobs and Contract Validation pass.

The PR remains draft/open and not mergeable at the last metadata refresh. This is author-associated remediation, not independent review. The approval store remains prototype-only; human authentication, protected per-user storage/ACLs, a hard aggregate DB/WAL/SHM quota, IPC peer identity, recovery/backup validation and independent security approval remain outstanding. No production write or command capability is enabled.


## PR #90 exact-head review refresh — 2026-12-05

Reviewed the live PR #90 branch `security/sqlite-storage-bounds` at head `cac6871256f8f108f02c10e5ff369f7c805822f3`. Its declared base remains `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9`; the branch is 10 commits ahead of that declared base. The live PR #89 base branch has advanced to `a92c56678eaa9dfb11826cb04b04c96c8b2c3252`; comparing against that current base shows PR #90 is 10 ahead / 2 behind with merge base still `5e2e28b1...`. GitHub reports PR #90 draft/open and not mergeable. Reconcile the stack with PR #89 before integration.

### Source review
- Re-read the complete current `core/loco-core/src/approval_store.rs`. Both `issue()` and `consume()` acquire the SQLite IMMEDIATE transaction and verify the active process epoch before sampling wall and monotonic clocks. The issue cleanup cutoff and both deadlines use post-lock samples. The two-connection busy-handler handshake tests explicitly signal lock wait before advancing injected clocks; tests cover expiry rejection after consume wait, issuance TTL starting after issue wait, and clock-failure rollback. The database-transaction → deadline-cache-mutex order remains consistent, and failed commit removes the inserted cache entry.
- Verified `configure_storage_limits`: page-size-aware `max_page_count` sets a 16 MiB main-database page ceiling and initialization rejects an existing store whose page count or configured maximum exceeds that ceiling. `journal_size_limit=1 MiB` and `wal_autocheckpoint=128` are configured and read back. These are not a hard aggregate DB/WAL/SHM quota: a pinned reader may prevent WAL reset/truncation; no filesystem quota, private directory/ACL enforcement, custom VFS or backup/restore implementation is included.
- Reviewed the Windows junction-race test adjustment in `core/loco-core/src/windows_root_handle.rs`. Only raw Windows error 32 (sharing violation) is counted as an expected blocked rename; all other rename errors still panic. A successful rename still requires junction removal and directory restoration; the test requires both at least one successful replacement and one blocked mutation. This is a test correction, not a production adapter change.
- No new blocking source defect was found in the scoped PR #90 delta. This is an author-associated review, not independent security approval.

### Validation and residual gates
- The earlier code head `61330e6564e6067a56bfd0ff582dffefc72d6c9d` had Contract Validation #47366482266 pass; Rust Core Tests #47366482273 failed overall because macOS was cancelled (Ubuntu and Windows passed). A later Rust Core Tests run #47507794504 on the intermediate head passed Ubuntu and macOS but failed Windows in the junction-replacement race test. The current branch includes the test-only correction commit `16518c56084cd09304c75ae4862d2bebb3ea29c2` and a subsequent documentation-only commit `cac6871256f8f108f02c10e5ff369f7c805822f3`. No workflow run or status check was returned for either the corrected code head `16518c5...` or the current exact head `cac6871...`; therefore the current branch is **not CI-green** and the corrected Windows test remains unvalidated.
- PR #90 has one author-associated COMMENTED review submission (at `61330e6...`) and zero inline review threads. It is not an independent approval and predates the current head. Re-run Rust Core Tests and Contract Validation at the corrected code head (or current head if docs are the only later delta), inspect all three platform jobs, and obtain independent security review.
- Approval remains a prototype, not production authorization: platform authenticator/user presence, executable and IPC peer identity, target freshness, protected per-user storage, aggregate DB/WAL/SHM quota, same-user tamper/rollback resistance, recovery/backup validation and independent approval remain outstanding. Keep writes, patch apply/restore and command execution disabled.

**Disposition:** scoped source review of the post-lock clock fix and storage-bound design is complete with no new blocking defect found; CI, Windows regression confirmation, PR #89 ancestry reconciliation, independent review and broader storage/authentication acceptance remain blocking. Keep PR #90 draft/open; do not merge.



## Exact-head approval-stack reconciliation — PRs #88–#90 (2026-12-05)

Re-opened the live approval-store stack and reviewed the current source and ancestry after the previous #84/#85 reviews.

### Live refs and ancestry
- PR #88, `security/bound-approval-challenge-cache`: head `12fe399c5c59cda18a5bb41ee26c28c130970e4b`, declared base `b1a4e14ed48bd54a4bd0a3dd6f9b232d52ce6602`. Compared with its previously reviewed head `5d079655e852fc4144845cc5cf1f63260d347904`, the only new commit changes this document; the Rust source delta is unchanged. Exact-head Rust Core Tests run #47525250843 and Contract Validation run #47525250834 both passed.
- PR #89, `security/persistent-approval-retention`: head `a92c56678eaa9dfb11826cb04b04c96c8b2c3252`, declared base `f5ea3aab794ecf752a4c107cfeb325d262fc1e92`. Compared with current PR #88 head `12fe399...`, PR #89 is 6 ahead / 1 behind, with merge base still `f5ea3a...`. GitHub reports draft/open and not mergeable. No workflow runs were returned for the current exact head.
- PR #90, `security/sqlite-storage-bounds`: head `334053ad55ef676c2aab15fb3337cdd1c34a3b5e`, declared base `5e2e28b1a09a1a421bb62bba64ee5f084b32f1f9`. It is 11 commits ahead of its declared base. Compared with current PR #89 head `a92c566...`, it is 11 ahead / 2 behind, with merge base still `5e2e28b...`. GitHub reports draft/open and not mergeable. No workflow runs were returned for the current exact head or corrected code commit `16518c56084cd09304c75ae4862d2bebb3ea29c2`.

### Current-source review
- PR #89 still acquires its wall-clock and monotonic samples before the SQLite IMMEDIATE transaction in both `issue()` and `consume()`. Lock contention can therefore cross expiry while the code later evaluates stale timestamps. Its 4,096-row persistent cap, 256-row cleanup batch and database-before-cache lock order are present, but do not close this inherited freshness defect.
- PR #90's current `approval_store.rs` source acquires the IMMEDIATE transaction and validates the active process epoch before sampling wall and monotonic clocks in both `issue()` and `consume()`. The issuance cleanup cutoff and both deadlines use post-lock readings. The synchronized two-connection busy-handler tests signal lock wait before advancing the test clock; they cover expiry rejection after consume wait, TTL beginning after issue wait, and clock-failure rollback.
- PR #90 preserves the consistent SQLite-transaction → deadline-cache-mutex order and removes a newly inserted cache entry if transaction commit fails. Its Windows junction-race fixture counts only raw OS error 32 as an expected blocked rename; other rename errors fail, and successful replacement still requires cleanup and directory restoration.
- Storage remains only partially bounded: `max_page_count` caps the main database at a page-size-adjusted 16 MiB; `journal_size_limit=1 MiB` and `wal_autocheckpoint=128` are WAL retention/checkpoint controls, not a hard aggregate DB/WAL/SHM quota. No private directory ACL/DACL, filesystem quota, custom VFS, backup/restore or same-user tamper/rollback defense is implemented.

### Validation and disposition
- PR #88 current-head Rust Core Tests and Contract Validation passed, but this does not validate descendant source changes.
- PR #89 and #90 current exact heads have no returned workflow runs. The earlier #90 intermediate Rust run #47507794504 passed Ubuntu/macOS but failed Windows in the junction-replacement race; the test-only correction is present in the current source, but has not been revalidated on its corrected code head.
- PRs #88, #89 and #90 each have only an author-associated COMMENTED review submission and no inline review threads; none has independent security approval.
- PRs #84 and #85 current documentation-review heads `f4cc742...` and `055a36b...` have exact-head Contract Validation and Rust Core Tests runs #47530903737/#47530903729 and #47530844697/#47530844671 respectively, all successful. This does not close their inherited source findings or independent-review gates.
- **Disposition:** the post-lock freshness remediation is present in PR #90 source, but the dependency stack is not reconciled and the corrected head is not CI-verified. Keep #84/#85/#88/#89/#90 draft/open. Do not merge, close or delete any branch. Approval remains prototype-only; privileged writes, patch apply/restore and command execution stay disabled. Require a deliberate rebase/reconciliation in dependency order, exact-head Ubuntu/Windows/macOS and contract CI, subprocess/single-authority lifecycle coverage, independent security review and the outstanding authentication/storage gates before acceptance.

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


## Reconciled approval-stack integration and exact-head validation — PRs #189–#190 (2026-12-05)

### Dependency reconciliation
- PR #189 branch `integration/approval-retention-reconciled` was created from the current PR #88 head `12fe399c5c59cda18a5bb41ee26c28c130970e4b`. It reapplies the PR #89 persistent-retention `approval_store.rs` source snapshot and carries forward the latest PR #88 exact-head review evidence. Compare: 2 commits ahead / 0 behind; merge base equals base.
- PR #190 branch `integration/approval-sqlite-bounds-reconciled` was created from PR #189 head `a28e8d2172774c1deb6d1ab559626a8c85c6c0d5`. It reapplies PR #90's current `approval_store.rs` and `windows_root_handle.rs` source snapshots and preserves the PR #88/#89 review sections. Compare: 4 commits ahead / 0 behind; merge base equals base.
- This is a snapshot-based reconciliation onto new draft branches, not a Git rebase or merge of the original PR branches. Original PRs #88, #89 and #90 remain open and unchanged. The integration PRs are the linear candidate stack for subsequent review.

### Scoped source review
- The reconciled PR #189 delta preserves the 4,096-row persistent challenge cap, 256-row bounded cleanup, 1,024-entry monotonic cache cap, SQLite-transaction → cache-mutex lock order and cache rollback on commit failure. Its own source still samples clocks before the write lock; this is intentionally an intermediate dependency and must not be accepted alone.
- The reconciled PR #190 source samples wall and monotonic clocks only after acquiring SQLite's IMMEDIATE transaction and validating the active process epoch in both `issue()` and `consume()`. Its file-backed two-connection tests use a busy-handler handshake to prove lock wait before advancing injected clocks; it also tests clock-failure rollback.
- The 16 MiB page-aware main-database ceiling is enforced through `max_page_count`. The 1 MiB `journal_size_limit` and 128-page autocheckpoint are WAL retention/checkpoint controls, not an instantaneous aggregate DB/WAL/SHM quota; pinned readers can delay WAL reset.
- The Windows junction-race test counts a rename blocked by `ERROR_SHARING_VIOLATION` (32) as an expected outcome, while unexpected OS errors and failed cleanup/restore remain test failures.

### Exact code-head validation
- PR #189 code/document integration head `a28e8d2172774c1deb6d1ab559626a8c85c6c0d5`: Rust Core Tests [#47543574398](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47543574398) passed Ubuntu, macOS and Windows; Contract Validation [#47543574371](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47543574371) passed.
- PR #190 source integration head `d93a92681597ce6b9c0810666b342905da2610d0`: Rust Core Tests [#47543633359](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47543633359) passed Ubuntu, macOS and Windows; Contract Validation [#47543633327](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47543633327) passed.
- The current PR #190 branch may receive a later documentation-only update; CI claims remain specifically tied to the exact source integration heads above.

### Disposition and residual gates
- The post-lock freshness remediation and Windows test correction are now present together with the persistent retention and cache-capacity changes on a linear candidate stack, with both integration heads cross-platform green.
- Neither integration PR has independent security approval. Keep PRs #189 and #190 draft/open; do not merge or enable production approval.
- Remaining: independent security review; real subprocess restart test and single-authority lifecycle; authenticated platform user presence and IPC identity; private storage ACL/DACL and same-user tamper/rollback model; hard aggregate DB/WAL/SHM quota or explicitly accepted operational limit; backup/recovery and audit retention; target freshness and atomic approval-to-filesystem-commit coupling.
- Keep privileged writes, patch apply/restore and command execution disabled until these gates are implemented and independently accepted.


## Subprocess restart regression — PR #190 (2026-12-05)

Added `subprocess_restart_invalidates_previous_process_challenge` to `approval_store.rs`. The parent test issues a challenge through public `ApprovalStore::open()`, re-executes the exact Rust test binary in a separate process with the file-backed database and challenge ID, and the child opens the same store through the public API. The child process rotates the persisted process epoch and must reject the parent's challenge as `AlreadyConsumedOrExpired`. The parent then verifies its old store handle fails with `StaleRuntime`. The test also asserts the child test harness actually ran one test (rather than allowing an unmatched `--exact` filter to return success with zero tests).

Code head: `774fb6b0393e59646dfa139e21b26e14e2d4ff6e`.
- Rust Core Tests [#47544058938](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47544058938) passed Ubuntu, macOS and Windows, including the Windows real NTFS volume fixture.
- Contract Validation [#47544058940](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47544058940) passed.

**Scope limitation:** this proves cross-process epoch rotation invalidates the previous process's challenge and stale handle. It does not implement an OS-level exclusive process lock or prevent a second process from opening the store and superseding the first. Single-authority ownership/supervision, crash recovery and stale-client lifecycle enforcement remain separate blockers. Do not interpret this test as production single-instance enforcement or authenticated approval.


## Current-head review — reconciled approval SQLite bounds stack PR #190 (2026-12-06)

Reviewed PR #190 branch `integration/approval-sqlite-bounds-reconciled` at exact current head `6b5b39cb38c1f29650fe762f2448e6568f2b7349`, including the complete current `approval_store.rs`, Windows junction-race test, PR diff, and exact-head workflow results.

### Source findings
- Both `issue()` and `consume()` acquire an SQLite `IMMEDIATE` transaction and validate the active process epoch before sampling wall and monotonic clocks. The configured five-second busy wait therefore does not consume TTL or make the cleanup cutoff stale.
- The database-transaction → deadline-cache-mutex lock order is consistent. Issuance inserts the in-memory deadline before commit and removes it if commit fails.
- The two-connection busy-handler handshake tests deterministically signal lock wait before advancing injected clocks. Tests cover expiry after consume lock wait, TTL beginning after issue lock wait, and clock-failure rollback.
- Persistent retention remains capped at 4,096 rows with cleanup batches of at most 256; the in-memory deadline cache remains capped at 1,024 entries.
- `max_page_count` applies a page-aware 16 MiB main-database ceiling. `journal_size_limit=1 MiB` and `wal_autocheckpoint=128` are checkpoint/retention controls, **not** a hard instantaneous aggregate database/WAL/SHM quota. Pinned readers may delay WAL reset/truncation.
- The Windows junction-race test counts only raw OS error 32 (sharing violation) as a blocked rename; unexpected OS errors and failed junction cleanup/restoration still fail. It requires both successful competing replacements and blocked mutations.
- The subprocess restart regression reopens the same file-backed store in a child test process, rotates the process epoch, rejects the parent's challenge, and makes the old parent handle fail as stale. This demonstrates epoch invalidation across processes, **not** exclusive single-authority ownership or prevention of a second process superseding the first.

### Exact-head validation
- Rust Core Tests [#47544189608](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47544189608): all three configured OS jobs (Ubuntu, Windows, macOS) passed.
- Contract Validation [#47544189533](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47544189533): validation job passed.
- These runs are associated with the exact current PR head `6b5b39cb38c1f29650fe762f2448e6568f2b7349`; no failure was reported.

### Ancestry and disposition
- PR #189 is 2 commits ahead / 0 behind its declared current base `security/bound-approval-challenge-cache`; merge base equals base.
- PR #190 is 8 commits ahead / 0 behind PR #189; merge base equals base. This is a linear candidate stack, not an integration into `main`.
- No formal review submissions or inline review threads are present on PR #190. This is a scoped author-associated source review, **not independent security approval**.
- Remaining blockers: independent security review; authenticated platform user presence and IPC peer identity; private per-user storage ACL/DACL; same-user tamper/rollback defense; hard aggregate DB/WAL/SHM quota or an explicitly accepted operational limit; backup/recovery and audit retention; OS-level single-authority ownership/supervision; target freshness and atomic approval-to-filesystem-commit coupling.
- Keep PRs #189/#190 draft/open and prototype-only. Do not enable production approval, writes, patch apply/restore or command execution.

**Disposition:** PR #190's post-lock expiry, bounded retention and tested restart-epoch changes are source-reviewed and exact-head Rust/Contract CI green. This does not close the listed storage, authentication, ownership, recovery, independent-review or filesystem-commit gates.


## Exact-current-head review refresh — PR #190 — 2026-12-09

Reviewed PR #190 at source/head 63f2fe2ecf424bb23951cbdd0cca677991a61c7c, including the full current approval_store.rs, the unique Windows junction-race test delta, the three-file PR patch, exact-head workflow runs, and the declared/live parent relationship.

### Approval-store source review

- Both issue() and consume() open an IMMEDIATE SQLite transaction and verify the persisted process epoch before sampling wall and monotonic time. The five-second busy wait therefore occurs before either expiry clock is sampled. The two-connection busy-handler tests explicitly signal lock wait, advance both clocks while blocked, release the lock, and assert the resulting expiry behavior.
- issue() computes the action digest before the transaction, but calculates expires_at and the monotonic deadline only after acquiring the write reservation. It performs bounded persistent cleanup, checks the 4,096-row cap, then acquires the process-global monotonic-cache mutex. The transaction -> cache lock order is consistent with the consume path. Commit failure removes the inserted cache deadline.
- consume() obtains both clocks after acquiring the transaction, verifies the process epoch, loads the persisted row, requires the registration/process epoch to match, checks the monotonic deadline and wall expiry, verifies the exact action binding, and atomically marks the row consumed. The cache entry is removed only after commit. Exact-boundary checks use now >= expiry and monotonic_now >= deadline.
- Persistent retention is capped at 4,096 rows with deletion batches of at most 256; the in-memory deadline cache is capped at 1,024. The tests cover bounded cleanup, persistent capacity, monotonic-only expiry, clock failure rollback, post-lock issue/consume expiry and a child-process restart epoch rotation.
- The page-aware 16 MiB max_page_count ceiling limits the main database for this configured connection. journal_size_limit=1 MiB and wal_autocheckpoint=128 are WAL checkpoint/retention controls, not a hard instantaneous aggregate database/WAL/SHM quota; pinned readers can delay reset. Other processes or connections outside this store can also bypass a per-connection max_page_count policy. The PR body correctly records that this is not an aggregate quota or a same-user tamper boundary.
- No blocking defect was found in the reviewed issue/consume clock ordering or transaction/cache lock order.

### Windows junction-race test evidence limitation

- The revised writer counts raw OS error 32 (ERROR_SHARING_VIOLATION) as a blocked rename and fails on other errors; successful replacements must also occur. The adapter's retained descendant directory opens omit FILE_SHARE_DELETE, so this is a plausible expected outcome.
- However, the test's start barrier only starts reader and writer concurrently. It does not provide a per-attempt handshake proving that a specific ERROR_SHARING_VIOLATION occurred while the adapter held the relevant descendant handle; the error is classified by code alone. Treat this as concurrent stress evidence, not a deterministic proof of the handle's share-mode cause. A test-only synchronization/observation hook or another direct assertion is needed before upgrading that claim to deterministic race evidence.

### Exact-head validation

- Contract Validation run #47619088094 passed on exact head 63f2fe2ecf424bb23951cbdd0cca677991a61c7c.
- Rust Core Tests run #47619088111 passed on that exact head on Ubuntu, macOS and Windows; the platform-specific Linux mount, macOS APFS and Windows NTFS fixtures ran on their corresponding runners.
- No formal review submissions or inline review threads exist. Passing CI is not independent security approval.

### Parent ancestry and remaining gates

- PR #189 live head is fb7a24d0696b27d4643e4a227b77fdb1d29d2fc8; PR #190 still declares base a28e8d2172774c1deb6d1ab559626a8c85c6c0d5. Comparing #190 to the live parent is 9 ahead / 1 behind and diverged at the declared base; GitHub reports mergeable=false. Reconcile the parent documentation commit and review the resolved tree before merge-readiness.
- PR #190 remains draft/open. Keep independent security review, private storage ACL/DACL, same-user tamper/rollback defense, hard aggregate DB/WAL/SHM quota or explicit operational acceptance, backup/recovery, OS-level single-authority ownership, authenticated user presence/IPC identity, and atomic approval-to-filesystem-commit coupling as open gates.
- Do not infer that the separate PR #194 generation-binding lifecycle or PR #193 pre-acquisition snapshot freshness is integrated into this PR #190 branch. Those branches require a resolved-tree integration review.

**Disposition:** scoped approval-store source review complete at the recorded head and exact-head Rust/Contract CI green; Windows rename-blocking causality is not deterministically proven; branch ancestry is stale/divergent; no independent security approval. Keep PR #190 draft/open and all privileged capabilities disabled.


## PR #190 current-head source review refresh — SQLite bounds and approval lifecycle — 2026-12-15

Reviewed current PR #190 head `035337853037ea786be4c6cb5a540f8d8053609b` against the declared base `a28e8d2172774c1deb6d1ab559626a8c85c6c0d5`. The PR changes `core/loco-core/src/approval_store.rs`, `core/loco-core/src/windows_root_handle.rs`, and this security note.

### Approval-store review
- `issue()` and `consume()` start `TransactionBehavior::Immediate` and verify the persisted process epoch before sampling wall-clock or monotonic time. This keeps the five-second SQLite busy wait outside the TTL/expiry sample. Tests synchronize two connections through a busy-handler signal, advance test clocks during lock wait, and assert post-lock expiry and TTL semantics.
- `issue()` validates TTL, generates the nonce and action digest, begins the write transaction, samples both clocks after acquisition, performs one bounded cleanup batch, checks the 4,096-row persistent cap, locks the process-global monotonic cache, checks its 1,024-entry cap, inserts the row and cache deadline, and removes that cache entry if commit fails.
- `consume()` begins the write transaction before sampling, checks persisted epoch, row epoch, monotonic deadline and wall expiry, validates action binding, marks the challenge consumed with a conditional update, commits, and only then removes the in-memory deadline. Exact expiry boundaries reject when current time is equal to the deadline.
- New subprocess test exercises the public `open()` path in a child test-harness process. It confirms the child rotates the stored epoch, cannot consume the old process's challenge, and the parent's stale handle is rejected. No source defect was confirmed in these reviewed ordering paths.

### Storage-bound interpretation and residual finding
- `PRAGMA max_page_count` is page-size-aware and limits main DB page allocation to at most 16 MiB (rounded down to a whole page). It is set on each `ApprovalStore` connection and checked at initialization.
- `journal_size_limit=1 MiB` only truncates the WAL when SQLite resets it after checkpointing. Long-lived readers can delay a reset/checkpoint, so instantaneous WAL size may exceed this target. `wal_autocheckpoint=128` is a per-connection checkpoint trigger, not an absolute byte cap.
- These connection-scoped PRAGMAs do not enforce a quota against other processes/unconfigured connections opening the same DB file. The SHM sidecar and aggregate store-directory usage are also not bounded. No OS quota, private per-user ACL/DACL or custom VFS is present. The PR body correctly calls this out as not a hard aggregate DB/WAL/SHM quota; product docs and release criteria must maintain that limitation.

### Windows junction test review
- The test counts raw OS error 32 as an expected blocked rename, fails on other errors, requires both completed replacements and blocked attempts, and verifies successful captures return only the in-workspace sentinel with a valid snapshot payload.
- The shared-start barrier does not by itself prove that each observed error 32 occurs while the adapter holds the relevant descendant directory handle. Retain this as stress evidence of observed outcomes, not deterministic proof of causal share-mode enforcement. Existing adapter behavior is not modified in this PR.

### Current validation and ancestry
- PR #190 current head `0353378...`: no pull-request or push workflow runs were returned. Do not claim exact-head CI green. Prior PR #90 runs also do not validate this reconciled PR #190 head.
- Compared with declared base `a28e8d2...`: 10 ahead / 0 behind, clean merge base. Compared with PR #90 current head `28b6ded...`: 14 ahead / 16 behind, diverged at `f5ea3aa...`; this is a different branch ancestry, not a safe instruction to retarget or merge. GitHub reports PR #190 mergeable=false.
- Formal review submissions: 0; inline review threads: 0; requested reviewers: none. Independent security review remains absent.

**Disposition:** scoped current-source review completed; no blocking defect confirmed in the post-lock clock / single-use consume ordering. The storage protection is partial (main DB page ceiling only; WAL/SHM/other connections not hard bounded). Exact-head CI, Git-enabled stack reconciliation, Windows test-causality evidence, independent security review and authentication/storage gates remain outstanding. Keep PR #190 draft/open; approval store remains prototype-only and cannot authorize production writes or commands.
