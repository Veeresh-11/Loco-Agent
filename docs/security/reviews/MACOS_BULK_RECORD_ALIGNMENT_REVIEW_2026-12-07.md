# macOS bulk-record parser alignment review — 2026-12-07

## Scope and exact source

- Branch: `test/macos-bulk-record-parser-hardening-v2`
- Initially reviewed head: `3c059e741ce5b1b6c122af66320d17ff77e45c49`; correction commit: `f1d312c05bf94b083472864472eae0369f7636da`
- Reviewed alignment change [`3c059e7`](https://github.com/Veeresh-11/Loco-Agent/commit/3c059e741ce5b1b6c122af66320d17ff77e45c49), then implemented the fixture correction in [`f1d312c`](https://github.com/Veeresh-11/Loco-Agent/commit/f1d312c05bf94b083472864472eae0369f7636da), “test(macos): align synthetic bulk records to eight bytes”.
- Reviewed source: `core/loco-core/src/macos_snapshot_adapter.rs`, fetched at this branch; blob `612d37eec6e0eda8901d1574428e29998daa2c03`.
- The commit changes record-length validation, output-buffer alignment, synthetic no-firmlink record padding and alignment regression cases.

## Positive findings

- Requiring each `getattrlistbulk` record length to be a multiple of 8 matches the XNU man page: each entry's leading `uint32_t` length is always 8-byte aligned, and the next entry is located by adding that length.
- Backing the syscall output buffer with `Vec<u64>` provides an 8-byte-aligned base pointer; the byte slice remains bounded to 64 KiB.
- The parser continues to bound record size, check requested/returned attributes, validate entry errors, use checked attrreference ranges, enforce NUL termination and absolute no-firmlink paths, and avoid treating raw flags as firmlink authorization.
- The synthetic no-firmlink path record builder was updated to pad the declared record length to an 8-byte boundary.

## Finding resolution — synthetic bulk record padding

The original finding was confirmed and corrected on the branch in commit `f1d312c05bf94b083472864472eae0369f7636da`:

1. `synthetic_bulk_entry_record` now rounds `unaligned_record_len` up to the next 8-byte boundary.
2. The declared leading length equals the padded vector length.
3. Padding is appended after the name/path attrreference payloads, so it is not included in either payload.
4. The positive `Users` / Data-volume path parser test now asserts that the generated record length is divisible by 8.
5. The existing malformed unaligned-length negative test remains in place.

The code-level finding is **resolved in the current source**. This does not establish runtime test success: both `push` and `pull_request` workflow lookups for correction head `f1d312c...` returned no runs. Exact-head Rust Core Tests, especially macOS execution, remain pending.

## Ancestry, CI and disposition

- Comparing this branch with `test/macos-bulk-record-parser-hardening` shows 37 commits ahead / 4 behind, diverged; merge base is `87ddb5e136f104007d7192af5acab38144c8b97c`. This branch is not a clean fast-forward of that related branch and needs deliberate ancestry reconciliation before integration.
- Exact-head pull-request workflow lookup for `3c059e741ce5b1b6c122af66320d17ff77e45c49` returned no runs. No green CI is claimed.
- PR search did not identify a PR directly associated with this `-v2` branch. Do not attach this finding to a different parser PR.
- This review covers the latest unique alignment commit and the resulting parser/fixture interaction. It does not certify all inherited commits or the complete macOS adapter.
- Existing limitations remain: the firmlink path returned by the kernel is an observation, not a capability; raw `SF_NOUNLINK`/flags are not authorization; same-volume nested-firmlink evidence and independent native security review remain outstanding.
- Disposition: **finding open; branch review partially complete; do not merge or delete**. Obtain the fixture correction, exact-head CI, full inherited-delta/ancestry review and independent macOS security review before acceptance.

## Primary platform reference

Apple XNU `getattrlistbulk(2)` documents that each group begins with a `uint32_t` overall length that is always 8-byte aligned, and the next group is found by adding that length: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2
