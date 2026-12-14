# Portable snapshot path validation

## Contract

SnapshotCaptureRequest::new applies lexical validation before a platform adapter receives a relative snapshot path. The request contract accepts slash-separated relative components only and rejects absolute paths, traversal/empty components, backslashes, colons (including Windows alternate data streams), NUL/control characters, trailing dot/space, and the common ASCII Windows DOS device names even when followed by an extension.

This is a portable lexical guard, not a filesystem containment proof. The platform adapter remains responsible for binding resolution to its retained workspace root and rejecting symlink/reparse/mount traversal. In particular, these path tests do not replace native Windows root acquisition or the Windows handle-relative reparse checks.

## Review update — 2026-12-05

Scoped review of PR #45 found two test-quality gaps:

1. The Linux atomic-replacement stress test used only a shared start barrier. The writer could complete all renames before the reader began capturing, so the test did not guarantee captures occurred after any replacement.
2. The tab/newline cases used the two-character sequences backslash-plus-t and backslash-plus-n; those inputs were rejected by the backslash rule and did not exercise the control-character predicate.

Both gaps were corrected on security/windows-path-validation-cases:

- The replacement test now has a deterministic phase: after each atomic rename, the writer signals readiness and waits while the reader captures the stable replacement; the reader releases the writer only after the capture attempt. It then retains a concurrent stress phase. Failed deterministic captures are recorded and asserted after the writer joins, so an assertion does not strand the writer at a barrier.
- The control-character test now uses actual Rust tab and newline escapes, in addition to DEL, so it exercises char::is_control rather than only the backslash rejection.

Review commits:
- 0c961f44be238ea2136433313545483af6d0472d — deterministic replacement/capture handshake.
- bffa6ef1a9b1ca32b2e0a21df5560e1585beaae6 — actual tab/newline inputs.

The original PR-head Rust Core Tests run #44250104415 and Contract Validation #44250104395 predate these corrections and are not used as validation. Exact-head validation for code head `42036dd7965060c61293867b8d2b0478b8182272` passed: Rust Core Tests [run #47471336406](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47471336406) passed Ubuntu, Windows and macOS; Contract Validation [run #47471336315](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47471336315) passed. The Windows job passed, so the deterministic replacement/capture test and actual tab/newline test executed on the hosted Windows runner.

## Scope and remaining review

- This PR adds validation tests and Linux test coordination; it does not change production path policy.
- The ASCII device-name set is not the whole Windows naming surface: superscript device digits are covered by the separate security/windows-superscript-device-names branch/PR #48 and must be reviewed in that dependency chain.
- No claim is made here that lexical path checks prevent filesystem races or substitute for native adapter containment.
- PR #45 remains draft/open pending exact-head CI and independent security review.

## Follow-up review — deterministic replacement expectation — 2026-12-06

A further test-quality gap was found in the deterministic Linux replacement/capture phase. The test previously accepted either the A payload or the B payload on every iteration. That proved each capture was internally consistent, but it could also pass if the adapter repeatedly observed a stale prior inode instead of the exact file installed by the just-completed rename.

Corrected the reader loop to derive the expected payload from the iteration parity used by the writer (even iterations install B; odd iterations install A) and record a failure unless that exact generation is captured. The metadata/payload consistency check and concurrent stress phase remain. This strengthens the regression's claim from "one of the complete payloads" to "the exact replacement published before this capture".

- Source commit: `6f6208f98a54dd6cdd6876980fcf8fd7600f31ca`.
- Current branch head: `6f6208f98a54dd6cdd6876980fcf8fd7600f31ca` at review time.
- Previous exact-head CI runs #47471336406 / #47471336315 and #47471492740 / #47471492782 predate this source change and do not validate it. No new run was returned for this head at the time of this update.
- PR #45 remains draft/open. Its base branch has advanced to `cc65add2c8c72990281c015666368f8a2cbaaefa`; the branch is 7 commits ahead / 1 behind that live base and diverged at `1c57f24a236ef945076060dd440d7841abdf360c`. Independent review remains absent.
