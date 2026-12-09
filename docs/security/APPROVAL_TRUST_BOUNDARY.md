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

## Snapshot freshness begins before native acquisition — 2026-12-06

The Linux, macOS and Windows native snapshot adapters now sample the Rust process-monotonic clock at entry to the capture method, before opening or traversing the selected workspace path. They pass that timestamp to CapturedWorkspaceSnapshot::new_at after bounded acquisition and payload validation. The existing 30-second approval snapshot-age check therefore includes adapter open/read/validation latency instead of starting when the completed byte buffer is wrapped.

This change corrects the late-timestamp gap only. It does not establish atomic filesystem snapshot semantics, registration/session identity, authenticated user presence, approval authorization, or write/command authority. Approval challenges are still not bound to a Rust-owned workspace-registration ID; revoke, EOF/session termination and same-root re-registration invalidation remain unimplemented. Exact-head cross-platform CI and independent security review are pending. No privileged operation is enabled.


## Current-head source review — PR #193 pre-acquisition snapshot freshness — 2026-12-06

Reviewed PR #193 at exact head `8371341ef006d70c11a9baa7e093c34730bbc65c`. The complete unique diff changes only the Linux, macOS and Windows native snapshot adapters plus this trust-boundary record.

### Findings
- All three adapters sample `process_monotonic_now()` as the first operation in `capture()`, before path parsing/open/traversal/read/metadata/payload work, then pass the same timestamp to `CapturedWorkspaceSnapshot::new_at`.
- `process_monotonic_now()` is based on a process-wide `OnceLock<Instant>`, so the timestamp and the production `SystemApprovalClock::monotonic_now()` use the same monotonic origin.
- `ensure_snapshot_fresh()` uses checked subtraction and fails closed if the capture timestamp is later than the current clock; it rejects age strictly greater than the 30-second maximum. Exact 30-second age remains accepted by the existing contract.
- No production-code defect was confirmed in this scoped review.
- **Test coverage gap:** PR #193 changes no test files. Existing approval-store tests cover the 30-second freshness boundary using synthetic timestamps, but there is no adapter regression proving that a deliberately delayed native acquisition consumes the freshness budget on Linux/macOS/Windows, nor a test proving the adapters pass their pre-acquisition timestamp through after a failed/slow acquisition. Add a deterministic clock/acquisition seam or an equivalent controlled regression before treating this timing property as fully regression-protected. This is a test gap, not a confirmed runtime defect.

### Validation and ancestry
- Contract Validation [#47619694278](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47619694278): passed on exact PR head.
- Rust Core Tests [#47619694293](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47619694293): all nine configured Linux/Windows/macOS jobs passed on exact PR head.
- PR #193 is 4 commits ahead / 0 behind its declared parent `fix/typescript-portable-path-c1-controls` at `7477b4146be22b75d39c5096d22256018710b4a0`; merge base equals the declared base. This confirms linear declared-base ancestry only, not integration into main.
- No formal review submissions or inline review threads were present. The review is a scoped first-pass review, not independent security approval.

### Disposition
The pre-acquisition timestamp implementation is source-reviewed and exact-head Rust/Contract CI green. Keep PR #193 draft/open pending the deterministic adapter-latency regression, independent security review, and completion of the workspace-registration/session identity binding. This does not establish atomic snapshot semantics, authenticated user presence, or write/command authority. No privileged operation is enabled.

## Current-head review refresh — PR #193 pre-acquisition freshness — 2026-12-07

Reviewed exact head `013a10912977e646099fca3133e8a3328958c0e4`.

- Linux, macOS and Windows adapters sample the process-monotonic clock at the start of `capture()`, before native path acquisition/traversal/read and payload construction, then pass the timestamp to `CapturedWorkspaceSnapshot::new_at`.
- No blocking production-code defect was confirmed in the scoped diff.
- Exact-head Rust Core Tests passed all 9/9 configured Linux/macOS/Windows jobs; Contract Validation and GitGuardian passed.
- The declared parent compare is 5 ahead / 0 behind with a clean merge base; GitHub reports mergeable=true against that parent.
- Regression gap remains: no test file is changed. Existing synthetic timestamp tests cover freshness boundaries, but there is no deterministic adapter-level delayed-acquisition test proving the pre-acquisition timestamp is retained and consumes the freshness budget across native adapters.
- Registration/session identity binding, independent security review and atomic snapshot semantics remain separate gates; no privileged write/command authority is implied.

Scoped review comment #7473633418. Keep PR #193 draft/open pending deterministic acquisition-latency regression, parent-stack acceptance and independent review.

## Current-head review refresh — PR #193 — 2026-12-07

The production-source review is against code head `013a10912977e646099fca3133e8a3328958c0e4`. The subsequent documentation-only refresh at `955af991fdd604d5d411721a508317848cf21c97` did not change any adapter source or tests. Exact code-head CI for `955af991` passed: Contract Validation [#47762505481](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47762505481) and Rust Core Tests [#47762505530](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47762505530), all 9/9 configured Linux/Windows/macOS jobs. The declared base `7477b4146be22b75d39c5096d22256018710b4a0` was 6 commits behind with a matching merge base. No formal review submissions or inline threads were present; this is not independent security approval.

The documentation refresh itself changed only `docs/security/APPROVAL_TRUST_BOUNDARY.md`. It created commit `aac4834bbd22d12961dde99b7179e2aeac5d624f`, which became the PR head and triggered a fresh Contract Validation run [#47764524065](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47764524065) and Rust Core Tests run [#47764523977](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47764523977). Both were still in progress at the time of this note. Therefore the previous 9/9 and Contract Validation success are evidence for source head `955af991`, not a claimed pass for the documentation successor.

### Outstanding test requirement

The deterministic native acquisition-latency regression is **not implemented**. No test file is included in the PR diff. Synthetic stale-timestamp tests validate the 30-second check but do not prove that an adapter preserves a timestamp sampled before a deliberately delayed native open/read/validation sequence. Add a controlled clock/acquisition seam or an equivalent deterministic adapter regression, covering the common timing contract on all three platform adapters, before marking this item complete.

### Disposition

The production source delta remains scoped-reviewed with no blocking defect confirmed. Source-head CI is green; the documentation successor's exact-head CI was still running at the last observation. The coding-review task is **partially complete**: source review and source-head CI are refreshed; the required deterministic regression remains open. Keep PR #193 draft/open pending that test, workspace-registration/session identity binding in the parent stack, independent security review and parent-stack acceptance. No atomic snapshot, authenticated user-presence, write or command authority is implied.


## Exact-current-head CI refresh — PR #193 — 2026-12-07

Rechecked current PR head 8f7dd35ac0f38e0e18eaf3b3c8b0b3e18689c7a8. Rust Core Tests [#47764612570](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47764612570) and Contract Validation [#47764612628](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47764612628) are now both completed successfully on this exact head. This supersedes the earlier note above that these runs were still in progress. Push-event lookup returned no runs; no additional CI claim is made.

The PR diff still contains no test file. The deterministic delayed-native-acquisition regression remains not implemented: existing synthetic timestamp tests do not prove that a deliberately delayed adapter acquisition retains and passes its pre-acquisition monotonic timestamp to CapturedWorkspaceSnapshot::new_at. Keep PR #193 draft/open pending this regression, independent security review and the separate workspace-registration/session identity binding gate. Green exact-head CI does not close the test-coverage gap or establish atomic snapshot semantics/privileged authority.


## Follow-up regression design review — 2026-12-07

Re-read the complete PR #193 adapter implementations and the shared snapshot payload/approval freshness boundary at current PR head `8ed7cd0c46cbbe2a37fdda6136aaf20dfec61121` (source predecessor `8f7dd35ac0f38e0e18eaf3b3c8b0b3e18689c7a8`). Confirmed that Linux, macOS and Windows each sample `process_monotonic_now()` at capture entry and pass it to `CapturedWorkspaceSnapshot::new_at`; `ensure_snapshot_fresh` rejects age greater than 30 seconds using checked monotonic subtraction.

The requested regression is still **not implemented**. A valid regression must exercise a shared capture wrapper actually used by all three adapters: inject a deterministic clock, begin acquisition only after the start timestamp is sampled, advance a fake clock during a controlled acquisition closure (no wall-clock sleep), and assert that the returned `CapturedWorkspaceSnapshot` retains the pre-acquisition timestamp and is rejected by the existing 30-second freshness check when the simulated acquisition exceeds that budget. A test of `new_at` alone, or a test that sleeps without controlling time, is insufficient. The adapter bodies currently perform platform-specific acquisition inline, so introducing this seam requires a coordinated multi-file source/test change and cross-platform compilation.

No source or test change was pushed in this follow-up: the available session did not provide a local Rust build/test execution environment to validate the coordinated Linux/macOS/Windows refactor before publishing it. This is an execution limitation, not evidence that the acceptance criterion is satisfied. Keep PR #193 draft/open; next implementation must add the shared seam, deterministic stale/fresh boundary assertions, and exact-head Rust Core Tests plus Contract Validation. Independent review and workspace-registration/session identity binding remain separate gates. No privileged authority is enabled.


## Exact-current-head refresh — PR #193 — 2026-12-07

Rechecked live PR #193 head `a243a26c0bed169068dc53d9061959fa7bbc6c93`. The complete PR file list remains limited to the Linux, macOS and Windows snapshot adapters plus this document; **no test file is changed**. The adapter implementation continues to sample the process-monotonic timestamp at capture entry and pass it to `CapturedWorkspaceSnapshot::new_at`. The shared snapshot payload constructor validates payload consistency, but the current adapter code has no injected clock/acquisition seam.

Exact-current-head Rust Core Tests [#47767052010](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052010) and Contract Validation [#47767052023](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052023) both completed successfully on `a243a26`. This is the latest exact-head CI evidence; it does not close the regression gap.

The deterministic acceptance test remains outstanding: invoke the same capture wrapper used by all three adapters with an injected monotonic clock; advance fake time during a controlled acquisition closure; prove the resulting snapshot retains the pre-acquisition instant and is rejected by the existing freshness check after more than 30 seconds (and accepted at the exact boundary if that remains the contract). No sleep-based test and no isolated `new_at` test is sufficient. The required refactor spans platform adapter code and shared testable logic. No source patch was published because this session has no local Rust build/test runner to compile and validate that coordinated cross-platform change. Keep PR #193 draft/open pending this regression, workspace-registration/session binding, parent-stack acceptance and independent security review. No atomic snapshot, authenticated user presence or privileged write/command authority is implied.


## Exact-current-head execution review — PR #193 — 2026-12-07

- Re-fetched PR #193: open/draft, unmerged; head `26eaa27694f17d5707cc8b38d72c6ee244829604`, declared base `fix/typescript-portable-path-c1-controls` at `7477b4146be22b75d39c5096d22256018710b4a0`.
- Re-fetched the complete changed-file list: `core/loco-core/src/linux_snapshot_adapter.rs`, `core/loco-core/src/macos_snapshot_adapter.rs`, `core/loco-core/src/windows_root_handle.rs`, and this trust-boundary document. No test file is included. Re-reviewed the three adapter hunks: each samples `process_monotonic_now()` at the beginning of `capture()` and passes that timestamp to `CapturedWorkspaceSnapshot::new_at`; no blocking defect was confirmed in this narrow production-source delta.
- Exact-current-head Rust Core Tests [#47767052010](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052010) and Contract Validation [#47767052023](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47767052023) both completed successfully. The PR description still contains stale CI wording referring to #47619694293 as running; update it before any promotion. These CI results do not close the missing regression.
- Deterministic adapter-latency regression remains **not implemented**. Existing synthetic freshness-boundary tests and source inspection do not prove a slow acquisition preserves the pre-acquisition timestamp through the common adapter path. Required test: a shared capture wrapper actually called by Linux/macOS/Windows adapters, injected monotonic clock, controlled acquisition closure that advances fake time without sleeping, assertion that the returned snapshot retains the pre-acquisition instant, and freshness rejection after >30 seconds plus exact-boundary behavior.
- No source/test patch is published in this pass. The available toolchain can inspect and edit GitHub files but cannot run a local Rust compiler/test suite; a coordinated three-platform refactor without compilation would be unsafe. This is a blocker disclosure, not a completion claim.
- Exact declared-base compare is 11 ahead / 0 behind, merge base equals the declared base, and GitHub reports mergeable=true for that base. This says nothing about integration into `main`. Formal review submissions and inline review threads are empty; independent approval is absent.
- Next implementation must add and compile/test the shared deterministic seam; then rerun exact-head Rust Core Tests and Contract Validation. Keep PR #193 draft/open until the regression, workspace-registration/session binding, parent-stack acceptance and independent security review are complete. No atomic snapshot, authenticated human approval, write, patch or command authority is implied.

### Repository branch census and review register — 2026-12-07

- Branch search pagination returned 100 + 100 + 1 = **201 refs including `main`**, hence **200 non-main branches** at this snapshot. The prior 199-branch inventory is superseded.
- **All branches reviewed: NO.** Branch enumeration is not code review. This execution reviewed PR #193's current four-file diff and exact-head evidence only; it did not inspect all 200 non-main heads, their unique commits, PR associations, test evidence or resolved trees.
- Keep every branch without a review tied to its exact current SHA in the existing coding-review backlog. Refresh the branch names/SHAs before each review cycle; do not mark a branch reviewed based on historical PR review after its head changes.
- No PR merged or closed, no branch deleted, and no privileged capability enabled.

### Next coding-review queue

1. PR #193 — implement the shared injected-clock/acquisition seam and deterministic delayed-acquisition regression; exact-head Rust and Contract CI required.
2. PR #198 — obtain policy-owner decisions and independent review for the epoch/session wire binding, wall-clock versus monotonic semantics, decision TTL, one-shot/replay ownership, and challenge/decision deadline relationship before runtime implementation.
3. PR #195 — independent fail-stop lifecycle review and strict raw-frame parser integration with combined-stack escaped-key/nesting/member-budget tests.
4. PR #178/#192/#196 — reconcile duplicate-key parser parent/child ancestry and resource budgets; review the resolved tree before any branch integration.
5. PR #183/#182/#177 — reconcile exact heads, CI and parent-stack ancestry/resolved trees.
6. Continue the remaining native filesystem gates (#112/#113/#114/#117/#118, #194/#195/#196/#197), including macOS bulk attribute layout and Windows `OBJ_DONT_REPARSE` contract; note #113/#114/#117/#118 are already merged and should be tracked as integrated history, not open PRs.

**Execution result:** revalidated PR #193 exact-head CI and source diff; confirmed the required deterministic regression is still absent; refreshed the current branch census to 201 refs (200 non-main); recorded that repository-wide branch review remains incomplete. No uncompiled code change, merge, close, branch deletion or privileged activation was performed.

## Deterministic pre-acquisition freshness regression — PR #193 — 2026-12-09

### Source defect found and corrected

- Re-reviewed all three native adapter implementations. Linux and Windows passed the entry timestamp to CapturedWorkspaceSnapshot::new_at. The macOS adapter sampled capture_started_at at method entry but still called CapturedWorkspaceSnapshot::new at the end, which sampled a second timestamp after acquisition and discarded the earlier value. The macOS implementation therefore did not actually include acquisition latency in the freshness budget. This was a source defect, not merely a missing test.
- Added shared capture_snapshot_with_start_time(clock, acquire) in snapshot_payload.rs. It samples the monotonic clock before invoking the acquisition closure, then constructs the validated snapshot with that saved timestamp. Linux, macOS and Windows adapter capture methods now all use this same wrapper; platform-specific open/traverse/read/metadata work runs inside the closure. This also removes the divergent timestamp plumbing that allowed the macOS omission.
- Added a deterministic shared-wrapper test using an atomic fake clock advanced inside the acquisition closure. It asserts the resulting snapshot retains the pre-acquisition instant.
- Added ApprovalStore regressions that use the same wrapper and injected TestClock: a simulated 30,001 ms acquisition must be rejected as SnapshotStale; exactly 30,000 ms remains accepted, preserving the existing strict-greater-than-30-second boundary.
- Relevant code commits include helper/test commit fca39cea881c78fd224058167ffc7051e22f8d2f, Linux wrapper commit c7b614eb2fef3879812f2fbc448a3ce76d28d463, macOS correction commit 9a4984b23ce888e3972ec39ea97f0f4a2f7200c8, Windows wrapper commit b894074d40d7ec1c5ef37e927e0516a96b728e17, and freshness regression commit 4f7ada2cdb67853a0b2347e6d9230852541e3fa1. Latest code head is 7fa25ca141d4abe755d318e5b24f095a5b62fd65.

### Validation and review status

- Exact-head Rust Core Tests #48235227071 and Contract Validation #48235227089 were in progress on code head 7fa25ca141d4abe755d318e5b24f095a5b62fd65 at the time of this update. No pass is claimed until both complete successfully.
- The PR now changes the three adapters, shared snapshot payload helper, approval-store tests and this design record. The deterministic regression covers the shared helper and the actual ApprovalStore freshness check; all three adapters use the helper by source inspection.
- PR #193 is 19 commits ahead / 0 behind its declared parent fix/typescript-portable-path-c1-controls at 7477b4146be22b75d39c5096d22256018710b4a0; merge base equals base and GitHub reports mergeable=true. This is declared-base ancestry, not integration into main. No formal review submissions or inline threads are present.
- This fixes the timestamp ordering and regression gap only. It does not prove atomic filesystem snapshots, bind capture to a registration generation, authenticate human approval, or authorize writes/patches/commands. The PR #194 registration-generation lifecycle and PR #190 post-lock SQLite semantics are separate branches and remain uncombined.

**Disposition:** the shared pre-acquisition timestamp seam and deterministic stale/exact-boundary tests are now implemented. Exact-head Rust/Contract CI is still running at the last check; keep PR #193 draft/open pending those results, independent security review, and integration with the approval-store/registration-generation stack.


### CI completion update — 2026-12-09

The exact-current-head PR #193 workflows on docs/source head eaeeb489c29fa21cb02cc56f3a11eeda2e5f448d have now completed successfully: Rust Core Tests #48235305399 and Contract Validation #48235305403 both report success. The code source head for the shared capture wrapper and deterministic regression is 7fa25ca141d4abe755d318e5b24f095a5b62fd65; the current PR head is a documentation-only successor. This closes the immediate CI-pending status for the submitted PR #193 change, but not independent review or integration with #190/#194/#196.
