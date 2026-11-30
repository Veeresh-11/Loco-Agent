# macOS diagnostic bulk-probe review

**Review date:** 2026-11-30  
**Review type:** First-pass implementation-author review; not independent security approval  
**Scope:** Diagnostic-only `scripts/macos-firmlink-record-probe.c` on PR #106, followed by the parser-hardening correction in PR #175.

## Review baseline

- PR #106: `test/macos-firmlink-extended-bulk-evidence`
- Reviewed head before correction: `c3f35dae2c628ff795869f7c62f26fb38913de2f`
- Corrective PR: [#175](https://github.com/Veeresh-11/Loco-Agent/pull/175)
- Corrective commit: `53d9285c7b1410431c095b786f9e1434473ef6c9`
- PR #175 is stacked directly on the exact PR #106 head so its patch retains the latest evidence and parser changes.

## Findings on the reviewed parser

The existing probe already contained important defensive checks: record-length equality, minimum record size, bounds on name/path attribute references, an absolute no-firmlink path, embedded-NUL rejection, a name/path payload-overlap check, and a maximum filename buffer sized for Darwin's 255-byte `NAME_MAX` in UTF-8.

The review found additional gaps:

1. **Attribute-reference alignment:** neither the attrreference structure offsets nor the referenced payload starts were required to be 4-byte aligned.
2. **Unchecked offset arithmetic:** several fixed-field and payload calculations used direct addition before comparing with the record boundary. The record is size-bounded, but checked arithmetic makes the parser's safety argument explicit and robust to future changes.
3. **Incomplete returned-attribute validation:** name, flags, and the no-firmlink path could be absent from the returned attribute mask even though the diagnostic probe requests them. Continuing with a partial layout risks interpreting later fields at the wrong offset or emitting incomplete evidence.
4. **Bulk-record cursor arithmetic:** the outer loop used unchecked cursor additions when reading a record header and advancing to the next record.

The prior embedded-NUL, absolute-path, minimum-payload, and payload-overlap checks were already present in the reviewed PR #106 head; they were retained rather than reported as new findings. The 766-byte name buffer was also confirmed correct for Darwin's 255-byte filename limit and is not a defect.

## Correction in PR #175

The correction is confined to the C diagnostic probe; it does not change the Rust production adapter or any authorization decision.

- Added checked `add_size` arithmetic.
- Added a shared attrreference range validator that checks reference bounds, 4-byte reference/payload alignment, minimum fixed-field separation, payload length, and record bounds.
- Requires `ATTR_CMN_NAME`, `ATTR_CMN_FLAGS`, and `ATTR_CMNEXT_NOFIRMLINKPATH` before interpreting this requested diagnostic record.
- Preserves exact NUL termination, embedded-NUL rejection, absolute-path validation, and non-overlap checks.
- Parses optional `ATTR_CMN_ERROR` only when the returned mask includes it, and fails on a non-zero per-entry error.
- Uses checked arithmetic for the outer record header and cursor advance.

The API returns an entry count, not the number of bytes written. Accordingly, the implementation validates each of the reported records against the fixed buffer capacity and advances by a checked record length; it does not incorrectly compare the cursor to the entry count as though that count were a byte length.

## Exact-head validation

PR #175 head: `53d9285c7b1410431c095b786f9e1434473ef6c9`.

- Rust Core Tests run [#46455375665](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46455375665): **passed** on Ubuntu, macOS, and Windows.
- The macOS job compiled the probe with `clang -Wall -Wextra -Werror`, executed it, passed the sandbox-capability check, prepared and verified the nested APFS fixture, and detached the fixture successfully.
- The Windows job prepared and verified the real NTFS mountpoint fixture; the Linux job passed real bind-mount and distinct-filesystem mount-boundary checks.
- No Contract Validation run was returned for this C-probe-only head. That separate gate is **not claimed**.
- The probe's native execution is specifically exercised in the macOS job by compiling with `clang -Wall -Wextra -Werror` and running the binary before the Rust tests.

PR #173's separate nested System/Data regression remains validated at head `262194542fba081285a1b2ffbdde209c14d2fd65`: Rust Core Tests [#46003225466](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225466) and Contract Validation [#46003225480](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225480) both succeeded. That PR remains a draft and has no review submissions or review threads.

## Residual gaps and acceptance limits

- This C file is a diagnostic probe, not a production authorization primitive.
- This patch does not establish that `SF_NOUNLINK` is equivalent to `SF_FIRMLINK`, nor that a path string is an authorization signal.
- Issue #74 remains open. The documented Apple `SF_FIRMLINK` behavior and the hosted APFS observations remain unreconciled.
- The workflow executes the probe against the hosted macOS filesystem, but it does not yet provide a host-independent synthetic C record-fixture suite that deliberately exercises every malformed-record branch. Add such a harness if this parser becomes reusable or security-critical.
- No independent reviewer has approved PR #106 or PR #175. This self-review is not independent security approval.

## Branch-review census

The current GitHub branch inventory contains **178 branches** (100 on the first page and 78 on the second, with an empty final page; includes `main`). The inventory is complete for this snapshot; source review is not.

**All branches reviewed: NO.**

A branch is only considered reviewed after its exact head SHA, unique commits versus its base/main, associated PR and review threads, CI evidence, and disposition have been inspected. A branch name, green CI run, or review of a related PR is not sufficient. Remaining branches stay in the repository-wide review backlog. No branches were deleted during this pass.

## PR disposition

- PR #173: open/draft; exact-head Rust and contract checks passed; review submissions/threads: none.
- PR #175: open/draft; corrective diagnostic parser; exact-head Rust Core Tests passed on all three runners in #46455375665; Contract Validation was not triggered/reported for this diff.
- PR #174: open/draft but superseded because it was based on PR #173's older probe snapshot. Its correction was reapplied on PR #106 in #175. Keep #174 for the final secondary PR/branch audit; do not merge it.
- No PRs were merged or closed. No privileged workspace writes, patch application, command execution, approval grants, or execution tokens were enabled.


## Synthetic C fixture follow-up — 2026-11-30

- Submitted [PR #176](https://github.com/Veeresh-11/Loco-Agent/pull/176) on top of PR #175's exact head `53d9285c7b1410431c095b786f9e1434473ef6c9`.
- Added `scripts/macos-firmlink-record-probe-tests.c`, a byte-buffer fixture harness that includes the production diagnostic parser translation unit and invokes the actual `dump_record` parser in child processes so malformed cases can assert the fail-closed exit code without terminating the test runner.
- Added fixtures for valid records with and without optional `ATTR_CMN_ERROR`; truncated and declared-length mismatch records; missing requested attributes; nonzero per-entry errors; unaligned name/path payloads; negative and oversized name references; name overlap with later fixed fields; name/path payload overlap; embedded NULs; relative paths; and unterminated names/paths.
- Updated the macOS Rust Core Tests workflow to compile the harness with `clang -Wall -Wextra -Werror` and execute it before the real-host probe. Synthetic fixtures are independent of host filesystem layout; compilation/execution is still macOS-runner-specific because the probe uses Darwin's attrlist ABI.
- PR #176 head: `0db2f9997ea1741e25cc22c6c5b99911cf9f5600`. No exact-head workflow run was returned at the last poll; compile/test validation remains **pending**. The harness has not been claimed as compiled or passed locally.
- Scope is diagnostic/test-only. No production adapter or authorization behavior changed. Issue #74 and the `SF_FIRMLINK` / `SF_NOUNLINK` discrepancy remain unresolved.
- Next: inspect the exact-head macOS CI result and any compiler/test failure, then review the harness for false-positive fixtures and update this record. Independent native security review remains outstanding.


### PR #176 initial CI observation — 2026-11-30

Rust Core Tests run [#46463334752](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463334752) is running on exact head `0db2f9997ea1741e25cc22c6c5b99911cf9f5600`. Ubuntu completed successfully. The macOS native metadata/probe step completed successfully; it includes compiling and executing the new synthetic fixture harness with `clang -Wall -Wextra -Werror`. macOS and Windows core-test jobs remained in progress at the last poll. The full matrix is not yet green and no Contract Validation result is confirmed for this head.


### PR #176 fixture test-quality correction — 2026-11-30

The initial head `0db2f9997ea1741e25cc22c6c5b99911cf9f5600` passed Rust Core Tests [#46463334752](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463334752) on all three runners. The macOS native probe/synthetic harness step, core tests, sandbox capability check, nested APFS boundary test, and cleanup all passed.

Reviewing the fixture source found that its negative-offset case computed a positive but unaligned address. Corrected it so the computed payload offset is truly negative and added an `INT32_MAX` positive-offset case. New head `8aa16d8ccbeb77c60647c5f6047203536cde6d43`; exact-head rerun is pending. The previous green run does not validate this corrected head.


### PR #176 corrected-head CI queued — 2026-11-30

Rust Core Tests [#46463734660](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463734660) is queued for corrected head `8aa16d8ccbeb77c60647c5f6047203536cde6d43`. The previous head passed all three runners, but the negative-offset fixture was corrected afterward; the prior pass does not validate this head. Exact-head status remains pending.


### PR #176 fixture harness coding review — 2026-11-30

Reviewed the complete `scripts/macos-firmlink-record-probe-tests.c` source and the workflow integration at head `8aa16d8ccbeb77c60647c5f6047203536cde6d43`.

**Review result:** no false-positive expectation or new defect in the diagnostic parser was established in the submitted fixture cases. The test builder's record layout matches the parser's current field order; valid records with/without optional `ATTR_CMN_ERROR` are consistent; the corrected negative computed name offset is truly negative; the `INT32_MAX` name offset is out of range; and fixed-field overlap is distinct from name/path payload overlap. The failure cases exercise the corresponding `dump_record` guards rather than merely checking a hard-coded fixture property.

**Coverage gaps (follow-up, not confirmed parser defects):**
- No negative or extreme computed path-reference offset fixture (only name-reference offset extremes are covered).
- No fixture truncates the optional error/fixed-field region while adjusting the declared record length to match the shortened buffer; the current truncated-record case primarily verifies declared/available-length mismatch.
- The harness invokes `dump_record` directly and does not exercise the outer multi-record `getattrlistbulk` cursor/header loop.

The review disposition was posted on PR #176 (comment 7285028844). Exact-head Rust Core Tests [#46463734660](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46463734660) remains queued for macOS; Ubuntu and Windows have passed. Contract Validation is not confirmed. Keep the PR draft pending exact-head macOS validation and a decision on the coverage follow-ups. This is implementation-author review, not independent security approval. Issue #74 remains open and no `SF_NOUNLINK` authorization inference is permitted.


### PR #176 path-reference and bulk-cursor fixture follow-up — 2026-11-30

Current PR #176 head: `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd`.

The three previously recorded coverage gaps were addressed:

1. **Path attrreference extremes:** synthetic cases now exercise a negative computed path payload address, `INT32_MAX` positive offset, and `UINT32_MAX` payload length.
2. **Fixed-field truncation:** new buffers have internally consistent declared/available lengths but truncate the optional `ATTR_CMN_ERROR` value, or provide a name attrreference one byte shorter than its fixed structure.
3. **Outer bulk cursor:** the existing record loop was extracted into `dump_bulk_records(buffer, buffer_len, count)`, called by the actual diagnostic `getattrlistbulk` path. Synthetic tests exercise two concatenated valid records, excess count, zero count, a too-short record header, and a record length larger than the remaining buffer.

**Coding review:** the extraction preserves the original checked header-end, minimum record length, remaining-buffer, checked cursor advance, and record dispatch ordering. The new fixtures reach the corresponding parser/cursor fail-closed branches. No new defect was established in this scoped review. Review comment 7285109670 is recorded on PR #176.

**Validation:** Rust Core Tests [#46464968337](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46464968337) is pending on exact head `3e4018f6fa8b305557fc005b2c03cbbe13bec4cd`. The preceding run #46463734660 was cancelled after the branch advanced. No pass is claimed for the current head; Contract Validation is not confirmed. Keep PR #176 draft until exact-head CI completes. This review is not independent security approval; issue #74 remains open.


## PR #175 scoped parser review — 2026-11-30

**Reviewed head:** `53d9285c7b1410431c095b786f9e1434473ef6c9`  
**Review type:** implementation-author scoped coding review; not independent security approval.

Reviewed the complete corrective diff and resulting C parser. The checks inspected were:

- checked `add_size` arithmetic for fixed fields, attribute payloads, and outer bulk cursor progression;
- attrreference structure bounds, 4-byte alignment, signed relative offsets, payload alignment, minimum fixed-field separation, payload length limits, and record bounds;
- required returned `ATTR_CMN_NAME`, `ATTR_CMN_FLAGS`, and `ATTR_CMNEXT_NOFIRMLINKPATH` bits;
- optional `ATTR_CMN_ERROR` framing and rejection of nonzero per-entry errors;
- exact NUL termination, embedded-NUL rejection, absolute no-firmlink path, and name/path payload non-overlap;
- bounded copies and the bulk count/header/remaining-buffer/cursor checks used by the actual `getattrlistbulk` path.

**Result:** no new actionable defect was established in this scoped review. The PR's diagnostic parser does not turn flags or path strings into authorization. PR #175 has no independent review submission or inline review thread at this check. The review comment was posted to the PR; it is not independent approval.

Exact-head Rust Core Tests [#46455375665](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46455375665) passed Ubuntu, macOS, and Windows. Contract Validation was not reported for this C-only change. Keep PR #175 draft/open pending independent native security review and resolution of issue #74's documented `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy.
