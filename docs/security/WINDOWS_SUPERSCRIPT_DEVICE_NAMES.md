# Windows superscript DOS device-name validation

## Policy

Windows reserves the following device-name components, including when followed by an extension:

- COM¹, COM², COM³
- LPT¹, LPT², LPT³

Microsoft explicitly notes that Windows recognizes the ISO/IEC 8859-1 superscript digits ¹, ² and ³ as digits in COM# and LPT# names. See Microsoft Learn: https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file

## Implementation and tests

The portable snapshot path component validator compares the component stem before the first dot against the reserved-name set. The ASCII letters are normalized with to_ascii_uppercase; the superscript digit itself remains unchanged and is matched explicitly.

The tests cover all six bare forms and extension forms using lower-case ASCII prefixes as well as superscript digits:
- COM¹, COM², COM³, LPT¹, LPT², LPT³
- com¹.txt and lpt².log

This prevents the path contract from accepting names that Windows resolves as device names while preserving the same rejection policy on non-Windows platforms.

## Scoped review — 2026-12-05

Reviewed PR #48's one-file implementation diff and the associated tests:

- All six superscript forms named by Microsoft are present in the reserved-name matcher.
- The test includes all six bare names and representative extension/case variants.
- Matching the stem before the first period applies the same reserved-device rule to extensions.
- The implementation is additive to the existing ASCII COM1–COM9/LPT1–LPT9 checks and does not change adapter acquisition or containment.

No defect was found in this scoped diff. PR #48 remains draft/open; full branch ancestry, exact-head revalidation after any follow-up commits, and independent security review remain pending.

## Scope limitation

This is lexical name validation only. It is not a filesystem containment boundary and does not replace retained-root/handle-relative adapter checks, reparse-point rejection, or mount-boundary validation.


## Exact-head validation — 2026-12-05

Current branch head at this validation: `1daa799d3366f79b50a057863baf12c1ab3b53fa`.

- Rust Core Tests [run #47471414918](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47471414918): Ubuntu, Windows and macOS passed.
- Contract Validation [run #47471414965](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47471414965): passed.

This validates the portable path tests on the hosted matrix, including Windows. It does not replace the native Windows filesystem containment tests or independent security review. PR #48 remains draft/open.


Documentation-inclusive head follow-up: `91f0d7eb872e73daca539adc8f119c5e27b1c325` passed Rust Core Tests [#47471877174](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47471877174) (Ubuntu, Windows, macOS) and Contract Validation [#47471877177](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47471877177).


## Current-head review — 2026-12-06

Scoped review of the unique PR #48 implementation at source head `556b740df65b51841acb44c5cfe6bf7fd7f7744f`:

- Reviewed the complete two-file PR delta, portable component validator, six superscript-name entries, bare-name regression cases and representative lowercase-prefix extension cases.
- No blocking defect was found in this scoped implementation. ASCII prefix normalization preserves the superscript code points for exact matching; the stem-before-extension check applies the reserved-name policy to extension forms.
- Exact-source-head Contract Validation [#47472183168](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47472183168) passed.
- Exact-source-head Rust Core Tests [#47472183234](https://github.com/Veeresh-11/Loco-Agent/actions/runs/47472183234) passed.
- The branch compares cleanly with its declared live base: 4 ahead / 0 behind, one common merge base. The PR remains draft/open pending independent security review and final repository-wide ancestry/cleanup audit.
- This is a scoped author-side review, not an independent approval. The rule remains a lexical portable-path guard and does not prove native filesystem containment, handle-relative safety, or mount/reparse resistance.
