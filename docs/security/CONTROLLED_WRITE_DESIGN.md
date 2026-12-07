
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


## PR #177 scoped review remediation — 2026-12-05

- Reviewed PR #177's TypeScript sidecar proposal binding and duplicate-key parser. Two gaps were found in the initial unique diff: no explicit nesting limit in the recursive TypeScript JSON scanner (Rust PR #178 uses a 128-level ceiling), and proposal IDs still used the older end-anchored regex that can accept a final line terminator.
- Added an explicit 128-level JSON nesting guard with depth propagation, matching the Rust parser's limit. Added explicit per-code-unit ASCII allowlist validation for proposal IDs (1–128 chars, letters/digits/period/underscore/colon/hyphen), rejecting trailing LF, CR, U+2028 and U+2029.
- Added TypeScript tests for the four actual trailing line terminators, escaped-equivalent duplicate envelope keys, and a deeply nested response beyond the Rust authority limit. Existing tests continue to cover duplicate envelope and nested decision keys, proposal decision binding and request correlation.
- Commits: parser/validator `35f3192e93ae19fbf3b159f63078dfc27a52fde1`; test coverage `97df468019fdbb36638584570d932a97fa268907`; corrected line-terminator test literals `088b6e68c83c45b71c4c708843ece2182094c0fb`.
- Re-fetched the branch and confirmed the 128-level guard, explicit ASCII validator and actual LF/CR/U+2028/U+2029 test literals. Exact-head TypeScript CI has not yet appeared for the latest commit; do not mark the remediation validated until it passes.
- Review comment #7431889168 records the findings and fixes. PR #177 remains open pending exact-head CI, full ancestry reconciliation (declared base is 22 commits behind current parent), and independent review. No production write/patch/command capability is enabled.

### Exact-head validation of PR #177 TypeScript remediation — 2026-12-05

- Exact code head `088b6e68c83c45b71c4c708843ece2182094c0fb` passed TypeScript CI #47479024222.
- Node 20 and Node 22 both passed all three suites, 47 tests each. The RustSidecarClient suite includes the actual trailing LF/CR/U+2028/U+2029 proposal-ID cases, escaped-equivalent duplicate envelope keys, duplicate nested decision keys, and the over-128 nesting response case.
- Documentation follow-up commit `cfb7697218965101daa6203f768a1880f744599b` records the review findings/fixes; PR comment #7431904454 records the exact-head CI result.
- PR #177 remains open/non-draft. The declared base is 22 commits behind the current parent; full ancestry reconciliation and independent review remain pending. TypeScript CI success is not a complete branch review or security approval.


## Current-head scoped review — PR #177 TypeScript sidecar parser (2026-12-05)

Reviewed PR #177 at current head `6883630d7b5c0f9abcddd210a5cb7ef8f19fe2be`; review comment #6201858614. The current head is documentation-only after tested code head `088b6e68c83c45b71c4c708843ece2182094c0fb`. No blocking defect was found in the scoped TypeScript changes.

The client parser scans raw response frames before object materialization, decodes keys before duplicate comparison, rejects escaped-equivalent duplicates and trailing content, recursively checks nested arrays/objects and enforces the same 128-level nesting cap as Rust PR #178. Proposal IDs use an explicit 1–128 ASCII allowlist; the client validates outbound IDs and requires the returned decision ID to exactly equal the request ID. Tests cover LF/CR/U+2028/U+2029, escaped duplicate keys, nested duplicates, mismatched IDs and excessive nesting.

Exact code-head TypeScript CI [run #47479024222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47479024222) passed Node 20 and 22, three suites and 47 tests on each. The current head adds documentation only.

The live parent branch is at `d5133c1e58e54982173035c223a993d6eab8b09f`; PR #177 is 8 ahead / 26 behind and diverged from that parent, and GitHub reports `mergeable=false`. Keep PR #177 open pending ancestry reconciliation, independent security review and final cross-language audit.


## Current-head review refresh — PR #177 TypeScript sidecar parser (2026-12-05)

Reviewed PR #177 at current head `fe4116d47ea80f5faa685c0fffde6c4df143cebd`; review comment #6202120192. This head is documentation-only after tested code head `088b6e68c83c45b71c4c708843ece2182094c0fb`. No blocking correctness defect found. The TypeScript raw-frame scanner rejects decoded/escaped duplicate keys before JSON.parse, recursively checks arrays/objects, rejects trailing content and enforces depth 128. Proposal IDs use an explicit 1–128 ASCII allowlist; outbound IDs and returned decision IDs are bound exactly.

TypeScript CI [#47479024222](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47479024222) passed Node 20 and 22, three suites and 47 tests each on the code head. A non-blocking resource-hardening recommendation is to cap per-object or total visited keys to limit transient Set memory amplification from a key-dense 12 MiB frame; coordinate with PR #178's Rust parser budget recommendation.

The live parent is `d5133c1e58e54982173035c223a993d6eab8b09f`; PR #177 is 9 ahead / 26 behind, diverged at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`, and GitHub reports `mergeable=false`. Keep open pending ancestry reconciliation and independent review.


## Follow-up hardening — TypeScript sidecar JSON resource budgets — 2026-12-06

A cross-language resource review found that the TypeScript raw-frame duplicate-key scanner enforced the 128-level nesting and 12 MiB frame bounds but did not cap object member counts or array element counts. The scanner retained every decoded key in a per-object `Set<string>`, then performed a second `JSON.parse` that materializes arrays/objects. A key-dense or array-dense frame could therefore amplify transient memory use.

Added limits aligned with the Rust authority parser:
- 4,096 members per object.
- 16,384 total object members per frame.
- 16,384 total array elements per frame, shared across nested arrays.
- Existing 128-level nesting and 12 MiB frame bounds remain.

Added FakeChild response tests that prove exact per-object and array-element limits are accepted, exact total object-member limit across nested objects is accepted, and limit-plus-one for per-object members, total members and nested array elements is rejected before JSON materialization. The array tests deliberately distribute elements across nested arrays to prove the counter is frame-wide, not per-array.

Implementation commit: `3de297a754f74c056f12dd5f11c8935485eacab5`; tests and boundary refinement commits: `00a0666e31ef2ca60af4f7c0f3d47d5584967096` and `65034bb0605246af6993e5e6983ee7994e7f0cd4`. Exact-head TypeScript CI is pending; prior PR #177 Node 20/22 success predates these resource-budget changes and does not validate them. PR #177 remains open/non-draft and diverged 17 ahead / 26 behind its live parent at this check. Keep it unmerged pending exact-head CI, ancestry reconciliation and independent review.


## Exact-current-head source review — PR #177 TypeScript raw-frame resource budgets — 2026-12-06

Reviewed PR #177 at current head `8af059bc871c73b3253c6e0a32086e584ce0d848`, including the current `src/core/rustSidecarClient.ts`, FakeChild tests, TypeScript CI workflow and current review discussion.

### Source review result
- Confirmed `evaluate()` deep-snapshots and validates the JSON-only proposal synchronously before the first asynchronous transport/startup yield. The expected proposal ID is taken from that same immutable snapshot and the snapshot is the value sent to the sidecar; this closes the previously recorded caller-mutation window.
- Confirmed raw UTF-8 frame decoding is fatal and duplicate-key scanning runs before `JSON.parse`. The scanner compares decoded key strings, rejects duplicate keys at every object depth, enforces 128-level nesting, 4,096 members per object, 16,384 total object members and 16,384 total array elements per frame, then requires full input consumption before native JSON materialization.
- Confirmed object/array counters are frame-wide, array budget is shared across nested arrays, and boundary tests cover exact acceptance and limit-plus-one rejection. Proposal-ID validation uses an explicit ASCII allowlist; response proposal ID and request ID are correlated before accepting a decision.
- No new blocking source defect was confirmed in this scoped current-head review. This is not a review of the full sidecar lifecycle, filesystem containment, Rust authority implementation, or overall product authorization model.

### CI and integration gates
- The latest code head `8af059bc871c73b3253c6e0a32086e584ce0d848` has no TypeScript CI or Contract Validation runs returned for either pull_request or push events. Earlier TypeScript CI #47479024222 passed Node 20/22 (47 tests each) before the object-member and array-element budgets were added; it does not validate this current code.
- The TypeScript workflow is configured for pull_request changes under `src/**/*.ts`, so the current source change is in its declared path filter. A supported workflow dispatch capability was not available through the connected GitHub actions; do not claim a rerun or green status.
- Against live parent `build/authority-native-artifact-matrix` at `d5133c1e58e54982173035c223a993d6eab8b09f`, PR #177 is 19 ahead / 26 behind, diverged at merge base `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; GitHub reports `mergeable=false`. A git-enabled resolved-tree/unique-commit review is still required.
- Formal review list contains only author-associated COMMENT reviews; no independent approval or inline review threads are present. Keep PR #177 open/non-draft pending exact-head TypeScript CI, ancestry reconciliation and independent security review.

## Current-head review refresh — PR #177 TypeScript sidecar parser — 2026-12-07

Reviewed current PR head `caea58d0f64c3b8bf96b37c8a29f979535fe6d90`, including the client parser, proposal snapshotting, resource budgets and FakeChild tests.

- No new blocking defect was confirmed in the scoped source review.
- The client captures a validated JSON-only snapshot before the first asynchronous transport/hello wait, derives the expected proposal ID from that snapshot and sends the same snapshot. The cold-start mutation regression covers both proposal ID and a nested action path.
- Raw response scanning occurs before `JSON.parse`, compares decoded keys, rejects escaped-equivalent/nested duplicates and trailing content, and enforces 128-level nesting.
- Frame resource bounds match the Rust parser: 4,096 members/object, 16,384 total object members and 16,384 total array elements, plus 12 MiB maximum frame size. Boundary and over-limit regressions are present.
- Proposal ID ASCII allowlist and response/request correlation remain enforced.
- Exact current-head check-runs contain GitGuardian success only. No TypeScript Node 20/22 run was returned. Earlier TypeScript CI #47479024222 predates the object-member/array-element budget changes and does not validate this head.
- Parent compare against live `build/authority-native-artifact-matrix`: 20 ahead / 32 behind, diverged at `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; GitHub reports non-mergeable. Independent review is absent.

Scoped review comment #7473612478. Keep PR #177 open pending exact-head TypeScript CI, parent ancestry reconciliation and independent security review. No privileged capability is enabled.



## Exact-current-head source review refresh — PR #177 TypeScript sidecar — 2026-12-07

Reviewed current PR head `ec2eacd12c41e0678616e329c5ca3125dff43088` and all three changed files: sidecar client, FakeChild tests and this security design record.

- Confirmed proposal snapshot/validation is synchronous before the first await; expected proposal ID is derived from that snapshot and the same snapshot is sent. The cold-start test mutates the caller-owned proposal while hello is stalled and asserts the original proposal ID and nested action path reach the child.
- Confirmed raw UTF-8 frame decoding is fatal and the scanner rejects decoded duplicate keys before `JSON.parse`, including escaped-equivalent keys; it traverses nested objects/arrays, enforces 128-level nesting, rejects trailing content and applies 4,096 members/object, 16,384 total object members and 16,384 total array elements per frame, alongside the 12 MiB frame limit.
- Confirmed tests cover exact budget acceptance, per-object/total-member/array limit-plus-one rejection, duplicate envelope and nested keys, escaped-equivalent keys, wrong proposal binding, proposal snapshot mutation, invalid JSON values, trailing line terminators and excessive nesting.
- No new blocking source defect was confirmed in this scoped diff. This does not constitute review of the complete Rust parser/authority or end-to-end authorization model.
- Exact current head `ec2eacd12c41e0678616e329c5ca3125dff43088`: no pull_request or push workflow runs were returned. Earlier TypeScript CI #47479024222 predates the resource-budget changes and cannot validate this head. No exact-head CI pass is claimed.
- Against live parent `build/authority-native-artifact-matrix`, comparison is 21 ahead / 32 behind, diverged at merge base `c2c4051a0c1602c9ac4ac76e8a195c1d93be1ba8`; GitHub reports `mergeable=false`.
- Formal reviews are author-associated COMMENT submissions only; no independent approval or inline review threads are present.

**Disposition:** scoped source review complete with no confirmed blocking defect; exact-head TypeScript CI, ancestry/resolved-tree reconciliation and independent security review remain open. Keep PR #177 open. No privileged capability is enabled.
