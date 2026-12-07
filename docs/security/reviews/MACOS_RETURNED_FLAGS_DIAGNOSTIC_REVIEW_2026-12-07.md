# macOS returned-flags diagnostic review — 2026-12-07

## Scope and exact source

- Reviewed PR #176: https://github.com/Veeresh-11/Loco-Agent/pull/176
- Branch: `test/macos-diagnostic-c-record-fixtures`
- Current branch head: `52742a9fc61144b6a5356a632a02292cad39a111`.
- The current head is one documentation-only commit after code/CI head `8d828b37d1c951611276fdd1e7d7d6385c141c20`; comparison is 1 ahead / 0 behind, with only `docs/security/MACOS_FIRMLINK_EVIDENCE.md` changed.
- Current source blob `scripts/macos-firmlink-record-probe.c`: `ed64be79325578299dc1b6e391206c1ef4e3f21e`.
- Current test blob `scripts/macos-firmlink-record-probe-tests.c`: `1cd43765ef6f0595499111eaa51bfa2305b27601`.
- The returned-flags helper was introduced in commit `309f46b1551695e2b5b056f26e688818d22e885e`.

## Finding from PR #106 and downstream correction

The PR #106 branch `test/macos-firmlink-extended-bulk-evidence` at head `bee16c6261bbe614010d407626f3b8b8292bd586` still has the original defect in its `fgetattrlist` path: after checking only the buffer length, it copies the next 4 bytes into `flags` without checking whether `returned.commonattr` includes `ATTR_CMN_FLAGS`.

The descendant diagnostic chain in PR #176 contains the correction:
- `read_returned_flags` validates non-null arguments, minimum header size, declared length within capacity, and the returned bitmap before reading the flags word.
- Return states distinguish safe flags present (1), attribute omitted (0), and malformed/truncated data (-1).
- Both `getattrlistat` and `fgetattrlist` use the same helper. The descriptor-based query reports `flags=NOT_RETURNED` when the bit is absent rather than interpreting following bytes as flags.
- `should_probe_descriptor_after_path_result` continues to the descriptor query after a path-API syscall error or omitted attribute, while a malformed successful result remains a stop.
- Synthetic tests cover present flags, omitted flags with a sentinel proving the output value is not overwritten/read as flags, truncated flags, and the continuation decision matrix.

**Disposition:** the original finding is fixed in the PR #176 descendant source, but it is **not fixed on PR #106's own branch head**. Preserve this distinction in the stack register until the descendant is integrated through deliberate ancestry reconciliation.

## Exact-head validation and residual limitation

- Rust Core Tests [#47501765259](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47501765259) passed on Ubuntu, macOS and Windows for code head `8d828b37d1c951611276fdd1e7d7d6385c141c20`.
- TypeScript CI [#47501765254](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47501765254) passed on Node 20 and Node 22 for the same code head.
- The macOS workflow compiled the C probe and synthetic harness with strict clang flags, ran the returned-flags and bulk-parser fixtures, executed the native metadata probe, and completed nested APFS fixture setup, boundary test and cleanup (as recorded in the PR #176 exact-head validation comment).
- Current head `52742a9...` adds documentation only; no source/test change followed the tested code head.
- PR #176 remains open/draft and GitHub reports mergeable=false. Comparing against its declared base `fix/macos-diagnostic-probe-record-bounds-v2` is 28 ahead / 3 behind, diverged; merge base `53d9285c7b1410431c095b786f9e1434473ef6c9`. Reconcile before integration.
- Residual test limitation: the path-API syscall-error continuation is tested through the extracted decision helper, not by injecting a real `getattrlistat()` failure and observing the subsequent `openat()+fgetattrlist()` call. Keep this as a diagnostic coverage limitation.
- The probe remains diagnostic-only. Returned paths and raw flags do not establish firmlink authorization; issue #74, same-volume firmlink evidence and independent native security review remain open.

## Review result

The returned-flags correctness finding is resolved in PR #176's descendant source and validated at its tested code head. It is not resolved in PR #106's branch snapshot. PR #176 is not merge-ready because of base divergence and independent security gates. Do not merge, close or delete branches during this review pass.
