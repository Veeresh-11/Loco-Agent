# PR #49 — Shared portable path validator review

Date: 2026-12-07  
PR: https://github.com/Veeresh-11/Loco-Agent/pull/49  
Branch: `security/shared-portable-path-validator`  
Reviewed head: `93b42540956ff531d99c3c7a8abddbff425d401b`  
Source blob: `251415ac450c7f43bd1c0c1c525e9867aea26f1a`

## Scope

Reviewed all four changed files: `lib.rs`, `portable_path.rs`, `snapshot_payload.rs`, and `workspace_snapshot.rs`.

## Positive findings

- Shared lexical path validation is used by capture requests, snapshot contract validation, and policy path checks.
- Rejects absolute/ambiguous paths, traversal components, NUL, ADS syntax, invalid punctuation/control characters, trailing spaces/dots, and documented COM/LPT/legacy DOS device names.
- Correctly states that lexical validation does not prove filesystem containment, object identity, secure handle acquisition, or race resistance.

## Finding

The reserved-name list omits Windows console device aliases `CONIN$` and `CONOUT$`. Microsoft documents these as DOS device names in [RtlIsDosDeviceName_U](https://learn.microsoft.com/en-us/windows/win32/devnotes/rtlisdosdevicename_u). The validator currently accepts these components.

Required follow-up: reject case-insensitive exact components `CONIN$` and `CONOUT$`; add mixed-case and nested-path regressions and explicit positive controls for similar names/extension behavior; validate on Windows.

Review comment: https://github.com/Veeresh-11/Loco-Agent/pull/49#issuecomment-7479954560

## Validation and ancestry

- Rust Core Tests #45165489628: passed at reviewed head.
- Contract Validation #45165489676: passed at reviewed head.
- 3 commits ahead / 0 behind declared base `security/windows-superscript-device-names` at `63c3c56d7a62eb885994c2fdeaff89c19e97c7f5`; merge base equals base.
- Initial ancestry refresh returned `mergeable=false`; a later live PR re-fetch reports `mergeable=true`. The current state is mergeable, but the security finding still blocks acceptance.
- No formal review submissions or inline threads were present.
- PR remains draft/open pending fix, exact-head CI rerun, and independent review.

This is a scoped author-side review, not independent security approval. No merge, closure, or branch deletion was performed.
