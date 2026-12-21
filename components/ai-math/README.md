# ai-math

Round 24 follow-up (21 Dec 2026, VM proved
build): sub_one_le proved, ai-math proved
build exit 0. Positive fractional big case via
the whole-number template: round_mono between
round (suc m - 2^(k+1)) (2^(k+1)) and
round (suc m) (2^(k+1)), sub_is by grind_qf
only big, has_round by round_exact with
q = suc m, j = low - (k+1) (exact equation via
local pow_split/exact_split helpers; grind/
omega would not look into le_dest or exponent
congruence), le_round by grind_qf only
has_round, le_trans now returning fin_le
(T (le ..) vs fin_le defeq failed at explicit
call sites). The longer proof pushed the
negative-case grind over its lemma-distance
limit, so negative suc cases are proved the
same way with sign true (mono_neg via
with_sign-round + positive round_mono) and
zero cases merged. Downstream
floor_checked clause-3 grind needed
known.if-not-x-x named (splits limit).
Differential 39 passed, preflight PASS.
No clause weakened.

Round 24 (21 Dec 2026, VM proved builds): the
7 round-23 errors were all `unfolding usize_bits`
-- it is `unfoldable` at its declaration in
RattleSpecs.ThisTarget, but the
RattleGenerated.Prelude re-export drops the mark,
so proofs now import it from
RattleSpecs.ThisTarget directly (same fix
applies to sbc/pcm). Underneath, floor's
`x as i32 as f32` and exp's `n as i32` cast goals
were false abstractly (exact-conversion model:
fractional x, i32 above 2^24, n not stated
whole), so floor is bit-masking trunc plus a
floor_checked guard wrapper and exp extracts
its scale exponent from n's bits, both
bit-identical on reachable inputs. One clause
was FALSE as stated and is corrected with
counterexample: `x < result + 1.0f32` fails at
x = 2^24 (floor 2^24, f32 sum 2^24+1 rounds back
to 2^24; no result <= x satisfies it); restated
as `x - 1.0f32 <= result` (new specs sub32),
true at every magnitude and pinning the same
interval with result <= x. f16 preserved and
exp Horner product guards fixed along the way.
Remaining: 1 proved error, the sub_one_le lemma
(x - 1 <= x for fit x in range) positive
fractional case (fin false (suc m) (negsuc k),
suc m >= 2^(k+1)): grind splits/instance limits
on the round/sum terms; mono/sub_is/le_round
route proved for the whole-number case.
Differential 39 passed (seeded bit-mask floor
vs libm). No clause weakened apart from the
false-clause correction above.

Round 23 (21 Dec 2026, local, from round 22 proved
log: 8 errors): cast/returns answers carry the
with_powers ruleset (counterexamples abstracted
2 ^ are_powers.* terms plain grind did not look
into); depth-limited floor clauses and exp
cast-scale use grind only with named hypotheses;
fits/usize_bits on unfolding lines as the log
suggested; f16 subnormal step tests m < 1024
instead of the bit test (identical under the
m <= 2046 invariant; preserved goal is now
arithmetic, plus a bit_and_1023_le lemma for the
mantissa bound); sin_cos Horner products are
guarded lets (c2/c3/cos0 NotNan goals). Seeded
boundary samples added (2^24 floor edge, f16
subnormal seam, seeded f16 patterns); 38 passed.
No clause weakened.

Round 22 (21 Dec 2026, local, from round 21 proved
log: 22 errors): one `unfolding` line per proof
definition listing all names (11 syntax errors);
floor/returns/cast answers now full `grind` with
`fits` unfolded (grind_qf lemma distance);
exp/sin_cos/ln Horner polynomials decomposed into
bounded lets (nested NotNan goals past depth two
were open); sqrt m/y/result literal guards and
NaN-catching clamp; f16 shift count e is u32 with
e <= step invariant and saturating exponent;
explicit grind answers for loop init/preserved and
returns clauses. Seeded boundary differential
samples added; 37/37. No clause weakened.


Round 21 (21 Dec 2026, local, from round 20 proved log:
7 errors): f16 loop step is 0usize..10 (ℕ, was ℤ vs
the invariant's ℕ literal); literal branch guards
mirroring every specs-vocabulary bound the tactic
does not unfold (floor cast, exp/sin_cos floor calls,
polynomial operands in exp/sin_cos/ln, silu's exp
result); explicit grind_qf answers with `unfolding`
for the specs-stated floor goals in proofs/Lib.antt;
sqrt reshaped to normalised [1,4) Newton with a
[1,5] loop invariant (NaN now returns NaN instead of
falling through the loop; accuracy at least as good,
differential 36/36); sin_cos clamps the reduced angle
to [-4,4] (large-|x| reduction was already garbage
and the polynomial exploded -- output now bounded,
ensures |sin|,|cos| <= 2; |x| up to ~1e6 unchanged);
silu(-inf) is -0.0, was NaN (exact guards for
|x| > 80 on finite x); floor outside its requires
returns x instead of the saturating cast; exact-value
early returns (sqrt/ln/exp/silu/sin_cos at 0/1) for
the equality ensures. No clause weakened; several
ensures added (floor/sqrt/sin_cos/exp bounds). Real
LenaOS bugs to merge back: sin_cos large-|x| explosion
and silu(-inf) NaN (sqrt/ln bugs were round 17).

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Round 17 (21 Dec 2026, local): tactic-shaping (counted loops,
ln recursion removed, sin_cos requires, exp NaN guard) plus
three real bug fixes to merge back into LenaOS — sqrt(inf) was
NaN, subnormal sqrt up to ~67x off, ln(inf)/ln(NaN) were
88.72/89.13. Differential vs the original: 1,686,494
bit-identical/pass, 0 diff (exhaustive f16 and subnormal
sqrt; script in /tmp, not kept). Component vectors now run
against the stripped Rust: 36 passed (the strip recipe
previously omitted the #![targets] line, so they had never
run). Finding: sin_cos error near ±pi is up to 2.4e-2, not
the source doc's ~1e-6; polynomial left as-is for Jeff.

Next-tranche component (19 Dec 2026): the inference engine's
small float helpers (no libm in the kernel) as a Rattle
userspace library.

## Provenance

- Source: `kernel/src/common/ai/math.rs` in LenaOS
  (`~/workspace/lenaos-beta/repo`), 145 lines, zero
  dependencies, no allocation, pure functions.
- Converted: `floor_f32`, `sqrt_f32`, `f16_to_f32`, `exp_f32`,
  `sin_cos_f32`, `ln_f32`, `silu` — verbatim bodies/constants,
  whole file, including the M4/#87 subnormal-exponent fix.
- Stubbed/omitted: nothing.
- Quirks preserved: floor exact only for |x| < 2^31 (contract
  `requires` says so); sqrt(negative) = 0, ln(non-positive) =
  −inf (never NaN); exp clamps outside ±80. Float contracts
  are restricted to finite in-range claims — whether AnTT can
  state float bounds at all is a VM-session question; if it
  cannot, these clauses become vector-pinned properties, which
  is a finding to record, not paper over.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 36 vectors against libm/Python
  reference values (exp ~1e-4 rel, ln ~1e-7, sqrt ~1e-6 rel,
  sin/cos honest Taylor tolerances), f16 conversions exact
  incl. subnormal boundaries, inf/NaN/−0, clamp/quirk and
  round-17 bug-fix cases. Run 21 Dec 2026: 36 passed.

## Compile-later checklist (VM session)

1. Confirm AnTT float-clause support + syntax; adjust syntax,
   not semantics.
2. `rattle build --unproved`, then proved; record weakenings.
3. Run `tests/differential.rs` (strip recipe in its header).
