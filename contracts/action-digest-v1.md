# Canonical Action Digest v1

This specification defines the byte encoding used to calculate action digests across TypeScript, Python, and Rust. It replaces language-specific JSON serialization for approval-binding digest calculation.

**Security scope:** A matching digest identifies the same encoded action bytes. It is not an approval signature, proof of identity, or authorization by itself.

## Hash

SHA-256 of the exact canonical byte sequence. Render the digest as 64 lowercase hexadecimal characters.

## Encoding

All action encodings start with the 22-byte ASCII/UTF-8 prefix:

`LOCO-ACTION-DIGEST-V1` followed by one NUL byte.

Strings are encoded as:
- 8-byte unsigned length in big-endian order (length is UTF-8 byte count, not character count)
- raw UTF-8 bytes, with no normalization or Unicode escaping

Unsigned integers are encoded as 8-byte big-endian values and must be in the inclusive range 0..2^64-1. Invalid values are rejected before encoding; they must never be truncated or wrapped.

### Numeric input domain by implementation

- **TypeScript:** `max_bytes` and `timeout_ms` accept either a nonnegative safe integer `number` or a `bigint` in the full u64 range. Use `bigint` for values above `Number.MAX_SAFE_INTEGER`. Reject negative numbers, fractional numbers, unsafe integer numbers, negative bigints and bigints greater than `2^64-1` with a range error.
- **Python:** accept only `int` values in 0..2^64-1; reject `bool` (despite its `int` subclass relationship), floats, negative values and values above the u64 maximum.
- **Rust:** the public action fields use `Option<u64>`, so negative and out-of-range values cannot be represented by the typed API. Deserialization/input conversion must reject values that do not fit `u64`.

These rules constrain accepted input values only; the v1 canonical byte encoding is unchanged.

Optional values use:
- `0x00` for absent
- `0x01` followed by the encoded value for present

Variant tags:
- `0x01` read_file
- `0x02` propose_patch
- `0x03` run_command

### Action fields (strict order)

**read_file**: tag, path string, max_bytes optional u64.

**propose_patch**: tag, path string, patch string, expected_target_sha256 optional string.

**run_command**: tag, executable string, argument count u64, each argument string in array order, working_directory optional string, timeout_ms optional u64.

The order is mandatory. Absent optional values are encoded with the absent marker; they are not omitted from the byte stream. Empty strings are distinct from absent. No additional fields are allowed in this v1 encoding.

## Test vectors

These vectors are normative. All three implementations must reproduce the hashes exactly.

| Action | Values | SHA-256 |
|---|---|---|
| read_file | path=`src/main.rs`, max_bytes=1024 | `87cc9be51307092dd5c6d9203de172422cabdc506f78bcb224b07f39d15022a7` |
| propose_patch | path=`src/lib.rs`, patch=`diff --git a b`, expected_target_sha256=`a` repeated 64 times | `d8ae37db445a5bf6b34239e8032fa0abb239e130c026ace019ecdaaf232de192` |
| run_command | executable=`cargo`, args=[`test`,`--lib`], working_directory=`core`, timeout_ms=30000 | `eb0ff76a3f5dd4cc6f1e9966d03140ab49e08700fc0a179505f0ae46c1b74292` |

## Implementation notes

- Python: encode strings as `value.encode("utf-8")`; use `struct.pack(">Q", length)` for lengths and integers; append explicit option markers.
- TypeScript: use `TextEncoder().encode(value)`; construct 8-byte big-endian lengths using `DataView.setBigUint64(0, value, false)`; do not use JavaScript string length for encoded length.
- Rust: the implementation is `core/loco-core/src/canonical_action_digest.rs`.
- Digest output is lowercase hexadecimal.
- Do not trim, case-fold, normalize, or otherwise transform string content before encoding.

## Required cross-language tests

Each language must test the three vectors above and at least these boundaries:
- Unicode strings whose character count differs from UTF-8 byte length
- Missing optional value versus present empty string
- Empty argument list versus one empty argument
- One argument containing spaces versus multiple arguments
- Field changes, reordered arguments, and variant changes must produce different digests

## Versioning

Any change to prefix, tags, field order, integer encoding, optional markers, or string encoding requires a new digest version (e.g. v2). Never silently change v1. Contract versioning and digest-format versioning are related but independent.


### Unicode scalar input validity

All string fields must contain well-formed Unicode scalar values before UTF-8 encoding. TypeScript must reject unpaired UTF-16 high or low surrogates rather than allowing `TextEncoder` to replace them with U+FFFD. Python UTF-8 encoding rejects surrogate code points, and Rust `str` cannot represent invalid UTF-8. Valid supplementary-plane characters such as emoji remain accepted and encode as their ordinary UTF-8 byte sequence.

## Current-head scoped review — PR #182 shared digest vectors — 2026-12-07

Reviewed PR #182 code head 2f7b205be6a4ac48047651f38be835cdbf4de79c. No new blocking defect was confirmed in the scoped TypeScript/Python/Rust implementation and shared fixture.

- TypeScript enforces safe-number/full-u64-bigint input, rejects invalid u64 values and rejects unpaired UTF-16 surrogates before TextEncoder replacement.
- Python rejects bool/float/negative/over-u64 numeric inputs and UTF-8 rejects surrogate code points. Rust uses typed Option<u64>.
- Shared fixture consumers cover UTF-8 byte lengths, optional absent/present-empty, argument boundaries/order, changed fields and all three action-tag pairwise comparisons.
- Contract Validation and TypeScript workflow path filters include the fixture/example changes; Jest, Node 24, Python and Rust consume the shared vectors.
- Current code head has GitGuardian success only; no exact-head Contract Validation, TypeScript Node 20/22 or Rust Core Tests. Prior green runs are from older source heads and are not transferable.
- Parent compare is 27 ahead / 10 behind build/authority-native-artifact-matrix, diverged; GitHub reports non-mergeable. Independent approval is absent.

Scoped review comment #7473603977. Keep PR #182 draft/open pending exact-head CI, ancestry reconciliation and independent review. Digest remains a canonical action-byte identifier, not an approval signature or authorization decision.

