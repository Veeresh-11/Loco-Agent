# macOS bulk-record parser alignment review — 2026-12-07

## Scope and exact source

- Branch: `test/macos-bulk-record-parser-hardening-v2`
- Exact branch head from the Coding Review register: `3c059e741ce5b1b6c122af66320d17ff77e45c49`
- Reviewed latest unique commit: [`3c059e7`](https://github.com/Veeresh-11/Loco-Agent/commit/3c059e741ce5b1b6c122af66320d17ff77e45c49), “fix(macos): enforce bulk record alignment”.
- Reviewed source: `core/loco-core/src/macos_snapshot_adapter.rs`, fetched at this branch; blob `612d37eec6e0eda8901d1574428e29998daa2c03`.
- The commit changes record-length validation, output-buffer alignment, synthetic no-firmlink record padding and alignment regression cases.

## Positive findings

- Requiring each `getattrlistbulk` record length to be a multiple of 8 matches the XNU man page: each entry's leading `uint32_t` length is always 8-byte aligned, and the next entry is located by adding that length.
- Backing the syscall output buffer with `Vec<u64>` provides an 8-byte-aligned base pointer; the byte slice remains bounded to 64 KiB.
- The parser continues to bound record size, check requested/returned attributes, validate entry errors, use checked attrreference ranges, enforce NUL termination and absolute no-firmlink paths, and avoid treating raw flags as firmlink authorization.
- The synthetic no-firmlink path record builder was updated to pad the declared record length to an 8-byte boundary.

## Finding — bulk-entry test fixture was not padded with the new record rule

The production parser now rejects any record whose declared length is not divisible by 8. However, `synthetic_bulk_entry_record` still computes:

```rust
let record_len = path_offset + path.len();
```

and does not round that value up to 8 or append padding. The latest commit updated `synthetic_nofirmlink_record`, but did not update this separate bulk-entry fixture builder. Several existing positive parser tests use lengths that are not 8-byte multiples (for example the `Users\0` / `/System/Volumes/Data/Users\0` fixture), so the fixture's own declared length violates the newly enforced kernel record contract and the parser rejects the supposed valid record. The max-name positive fixture is also not guaranteed to be 8-byte aligned.

Required correction:
1. Round `synthetic_bulk_entry_record`'s total record length up to the next 8-byte boundary.
2. Keep the declared length equal to the padded buffer length and leave the trailing padding outside both attrreference payload ranges.
3. Retain the unaligned-length negative test and add an explicit assertion that every valid synthetic bulk record is 8-byte aligned.
4. Run the Rust Core Tests on macOS as well as the other configured platforms; no exact-head workflow run was returned for this head.

## Ancestry, CI and disposition

- Comparing this branch with `test/macos-bulk-record-parser-hardening` shows 37 commits ahead / 4 behind, diverged; merge base is `87ddb5e136f104007d7192af5acab38144c8b97c`. This branch is not a clean fast-forward of that related branch and needs deliberate ancestry reconciliation before integration.
- Exact-head pull-request workflow lookup for `3c059e741ce5b1b6c122af66320d17ff77e45c49` returned no runs. No green CI is claimed.
- PR search did not identify a PR directly associated with this `-v2` branch. Do not attach this finding to a different parser PR.
- This review covers the latest unique alignment commit and the resulting parser/fixture interaction. It does not certify all inherited commits or the complete macOS adapter.
- Existing limitations remain: the firmlink path returned by the kernel is an observation, not a capability; raw `SF_NOUNLINK`/flags are not authorization; same-volume nested-firmlink evidence and independent native security review remain outstanding.
- Disposition: **finding open; branch review partially complete; do not merge or delete**. Obtain the fixture correction, exact-head CI, full inherited-delta/ancestry review and independent macOS security review before acceptance.

## Primary platform reference

Apple XNU `getattrlistbulk(2)` documents that each group begins with a `uint32_t` overall length that is always 8-byte aligned, and the next group is found by adding that length: https://github.com/apple-oss-distributions/xnu/blob/main/bsd/man/man2/getattrlistbulk.2
