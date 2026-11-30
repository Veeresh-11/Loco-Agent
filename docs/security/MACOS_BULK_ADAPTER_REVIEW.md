# macOS bulk firmlink adapter — scoped coding review

**Review date:** 2026-11-30  
**PR:** [#104 — feat(macos): preflight firmlinks with bulk entry metadata](https://github.com/Veeresh-11/Loco-Agent/pull/104)  
**Branch:** feat/macos-bulk-firmlink-preflight  
**Reviewed head:** a52d5b64929c10c3596b45db38ca902ac8f88ecc  
**Review type:** implementation-author scoped review; not independent security approval.

## Scope inspected

- Complete PR #104 patch (Rust macOS snapshot adapter and security evidence changes).
- Current core/loco-core/src/macos_snapshot_adapter.rs at the PR head.
- attr_reference_range, parse_bulk_entry_record, bulk_entry_path_no_firmlink, and preflight_entry_path.
- Synthetic bulk-record fixture builder and malformed-record parser tests.
- PR description, prior review finding, current review submissions/comments, and validation claims.

## Previous finding reconciliation

The earlier finding recorded in the canonical tracker concerned a name payload that could overlap later fixed fields or the no-firmlink path payload. It is addressed in the current PR #104 head:

- minimum_name_start reserves the complete name reference, flags word, and path-reference structure.
- The name payload is rejected unless it lies after the path-reference structure.
- The name payload must end no later than the path payload start.
- The shared reference-range parser checks reference/payload alignment, checked bounds, own-reference separation, and payload-size limits.

## Current parser and scan checks

The reviewed implementation also:
- validates the declared record length against the actual slice and the 64 KiB cap;
- requires the name, flags, and no-firmlink path attributes;
- parses the optional per-entry error word only when returned and rejects nonzero errors;
- validates 4-byte alignment of attrreference offsets and payload starts;
- checks exact NUL termination and rejects embedded NULs;
- requires an absolute no-firmlink path without current/parent components;
- validates each bulk record boundary before parsing and caps a scan at 16,384 entries;
- opens a fresh directory file description for each scan, avoiding shared getattrlistbulk offsets under concurrent callers;
- compares the kernel-returned entry path with the retained parent descriptor path plus the requested child name before the subsequent open/read path.

## Synthetic Rust fixture coverage

Existing PR #104 tests exercise:
- valid records and preservation of raw flags as diagnostic metadata;
- maximum and oversized UTF-8 name payloads;
- records with and without optional ATTR_CMN_ERROR;
- truncated and oversized records;
- name payload overlap with later fixed fields;
- malformed name/path references;
- missing terminators, relative paths, and nonzero per-entry errors;
- missing required returned attributes;
- malformed attrreference ranges and concurrent preflight scans.

No new actionable parser defect was established in this scoped re-review.

## Residual risks and acceptance limits

1. This review is not independent security approval.
2. The adapter's path observation remains a fail-closed preflight check, not a standalone capability or an atomic ancestry proof.
3. The documented XNU SF_FIRMLINK contract and hosted macOS SF_NOUNLINK observations remain unreconciled. Do not equate the flags or infer authorization from path strings.
4. Issue #74 remains open. General firmlink confinement must not be described as production-verified until authoritative semantics, supported OS/filesystem boundaries, race behavior, and independent review are accepted.
5. The Rust synthetic fixtures in this adapter do not test the separate C diagnostic parser. That C probe still needs deterministic synthetic malformed-record fixtures (or an equivalent testable parser boundary) for its own validation branches.

## Disposition

**Scoped implementation-author review: no new actionable finding.** Prior fixed-field/name-path overlap finding is resolved in this head. Keep PR #104 and its dependent stack draft/open; do not merge or close based on this review. Continue with the C diagnostic parser's synthetic-fixture coverage, then obtain independent native security review and reconcile issue #74 before any production acceptance.
## PR #173 nested System/Data mapping regression — scoped coding review — 2026-11-30

**Reviewed head:** `262194542fba081285a1b2ffbdde209c14d2fd65`  
**Review type:** implementation-author scoped coding review; not independent security approval.

Reviewed the complete test-only change in `core/loco-core/src/macos_snapshot_adapter.rs` and the production `bulk_entry_path_no_firmlink` / `preflight_entry_path` functions it exercises.

The regression reads the OS-provided `/usr/share/firmlinks` map, selects nested `/System/Library/` mappings, opens each mapping's parent, queries the kernel no-firmlink path through the hardened bulk-record parser, compares it with the corresponding Data-volume target, and requires `preflight_entry_path` to return `FirmlinkBoundary`. The test itself does not open or read the mapped target, and it asserts at least one mapping was exercised.

**Result:** no new actionable defect was established in this scoped review.

Exact-head Rust Core Tests [#46003225466](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225466) passed Ubuntu, Windows, and macOS. The macOS job completed the native probe, nested APFS fixture, core tests, sandbox capability check, and cleanup. Contract Validation [#46003225480](https://github.com/Veeresh-11/Loco-Agent/actions/runs/46003225480) also passed at this exact head.

This regression is evidence for the OS-provided nested System/Data mappings on the tested macOS runner. It does not resolve issue #74's documented `SF_FIRMLINK` / hosted `SF_NOUNLINK` discrepancy, prove every supported OS/filesystem configuration, or replace independent native security review. PR #173 remains draft/open.
