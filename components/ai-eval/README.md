# ai-eval — knowledge/entropy evaluation harness

Round 24 (21 Dec 2026, VM proved build
exit 0 -- PROVED): fits/usize_bits unfolding
(usize_bits from RattleSpecs.ThisTarget, whose
declaration is unfoldable; the Prelude
re-export drops the mark), with_powers + steps
took 9 errors to 7, then src extraction --
guarded ratio cast lets, capped_div, f1_score
and sweep_better helpers with literal-bound
entry guards (identity on reachable inputs) --
so the div/mul/sub NotNan goals sit in small
contexts; explicit answers for the old labels
removed, ratio cast answers renamed cast-a/b.
Differential PASS 56 FAIL 0 (seeded thresholds
added). No clause weakened.

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **16/16 passed 21 Dec 2026**.
Preflight (`tools/preflight/preflight.py ai-eval`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/ai/eval.rs`, 295 lines, md5
`ddf59846741d7bbedf94716d6f4df478`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
Leading module doc (29 lines) summarised here/in the
lib.rt header, not carried. 247 of 266 body lines
byte-verbatim; deviations D1 alloc→std, D2
crate/super/spin/lazy_static→host boundaries, D3 appended
host block (scripted knowledge threshold/online/hits/calls, simplified query_terms without the stopword list (boundary simplification), incrementing timer; the 37-case eval_cases.tsv is embedded verbatim in place of include_str! (48 lines)),
D4 ensures on grounding (result <= 1.0).

## Round-20 proved-log fixes (21 Dec 2026, local, unproved)

First proved build reported 5 errors, all in
`proofs/Invariants.antt`: Vec fields take no `.now`
(`length now.lines`, not `now.lines.now`; same fix
applied to `calib`, hidden behind the first error in
its record), and `split_list`'s `0..=b.len()` is a
RangeInclusive iterator with no `i` field in the loop
record. `split_list` and the calibration sweep
(`0..=12`) are counted loops now (`0..b.len() + 1`,
`0..13`, same sequences); `split_list` takes parts
from the byte view via `from_utf8_lossy` (identity:
cuts are at `|` or the ends, always char boundaries).
Invariants strengthened (start ≤ i, calib length =
ci). No contract weakened; differential unchanged.

## Findings pinned, not fixed

- `cmd_eval()` returns (); caller cannot tell PASS/FAIL except by parsing printed output.
- Candidate answers/entropies are scripted in the case file by design: this evaluates retrieval/branch/scoring/calibration mechanics, not model entropy.
- Calibration sweep precision is defined as 1.0 when tp+fp=0 at high thresholds. Gate constants: retrieval 0.95, branch 0.85, answer 0.95, hallucination 1.00, citation 1.00, grounding 0.50.
- Online lookup is disabled during every case lookup and restored afterwards; threshold extremes do not change lookup count (37 lookups per run).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 16 checks, strip recipe in header.
