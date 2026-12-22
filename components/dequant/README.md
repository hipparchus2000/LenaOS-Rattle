# dequant — GGML block dequantisation

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 32/32 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts.

AI tranche (20 Dec 2026): GGML quantised-block dequantisation
(Q4_K/Q6_K/Q4_0/Q4_1/Q5_0/Q5_1/Q8_0/F16/F32) and the fused
dequantise-and-dot paths, as a Rattle userspace library.

## Provenance

- Source: `kernel/src/common/ai/dequant.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 747 lines.
  No unsafe in the source.
- Converted: the whole file — `row_bytes`, `scale_min_k4`,
  `dequant_q4k_block`, `dequant_q6k_block`,
  `dequant_q4_0_block`, `dequant_q8_0_block`, `dequant_row`,
  `dequant_dot_scalar`, `dequant_dot`, `dequant_dot_xsums`,
  `dequant_dot_multiacc` — verbatim bodies/constants apart
  from the deviations below (extraction was mechanical,
  substitutions asserted in the generator).
- Mutual dependence: dequant calls `matmul::{dot, sum_f32}`;
  matmul calls `dequant::{dequant_dot_xsums, dequant_row,
  row_bytes}`. Split: **this component is canonical for
  dequantisation** and duplicates `dot`/`sum_f32` (safe lane
  versions) at the end of `src/lib.rt`;
  `components/matmul` is canonical for dot/sum/axpy/gemv and
  duplicates this whole dequant body. Both compile
  standalone when contract-stripped. Duplication is marked
  `duplicated-from` at each copy; keep in sync by
  re-translation, not by hand-editing one copy.
- Duplicated dependency helpers (minimum called, marked):
  `ggml_block` (gguf.rs — no gguf component yet),
  `f16_to_f32` (math.rs, canonical in `components/ai-math`),
  `dot_scalar`/`dot`/`sum_f32` + lane helpers (matmul.rs,
  canonical in `components/matmul`).
- Stubbed/omitted: nothing from dequant.rs. `axpy` is not
  duplicated here (dequant does not call it).
- Deviations: D1 `alloc::vec::Vec` → `std::vec::Vec` (one
  site). D2 duplicated helpers above. D3 single-line
  contract clauses on key pub fns (18 clauses): exact-length
  `requires` on the four block fns, an `xsums`-length
  `requires` on `dequant_dot_xsums`/`dequant_dot_multiacc`,
  length/zero bounds elsewhere. Float values are pinned by
  tests, not contract (the ai-math open question: whether
  AnTT can state float bounds at all).

## Numeric exactness

- Block dequantisers and `dequant_row`: per-element
  arithmetic verbatim, bit-exact vs the source. Tests pin
  exact f32 values for crafted Q4_0/Q4_1/Q5_0/Q5_1/Q8_0
  blocks, a crafted Q4_K block (Python-packed
  `get_scale_min_k4` scales, spot values + exact sum
  38656.0), Q6_K zero/max/lane-mapping blocks, F32/F16 rows
  (incl. subnormal/inf/NaN/−0), and random rows of every
  implemented type against an independent per-element
  reference (bitwise, NaNs included).
- `dequant_dot`/`dequant_dot_scalar`/`dequant_dot_xsums`/
  `dequant_dot_multiacc`: verbatim, so each keeps its own
  summation order exactly as in the source (they differ
  from each other and from `dequant_row` + dot by float
  rounding, by design — the source's Stage 67/72/74 bench
  dispatch). Basis-vector tests pin exact equality with the
  dequantised element on every path; random-activation
  tests pin agreement with reference-row + naive dot to
  1e-3 + 1e-5·|expected|.
- The duplicated `dot`/`sum_f32` are the safe lane rewrites
  from `components/matmul` (bit-identical to the unsafe
  SSE2/NEON originals on their arches; see that README).

## Findings pinned, not fixed (for Jeff)

- **Known-but-unimplemented types**: `ggml_block` knows
  Q8_1/Q2_K/Q3_K/Q5_K/Q8_K/IQ*/I8/I16/I32/I64/F64, so
  `row_bytes` returns `Some(..)` for them, but every
  dequantiser returns `Err("ggml type known but no
  dequantiser implemented")`. A model using e.g. Q5_K fails
  at first use, not at load.
- **BF16 (30) has three error messages** depending on entry
  point: `dequant_row` → "BF16 weights not supported";
  `dequant_dot`/`dequant_dot_scalar`/`dequant_dot_xsums` →
  "ggml type known but no dequantiser implemented";
  `dequant_dot_multiacc` → "multiacc: type not implemented".
- **Too-short `xsums` panics** (index out of bounds) in
  `dequant_dot_xsums`/`dequant_dot_multiacc` for types with
  a min/base term, instead of returning `Err`. Wrong `xsums`
  values are used as given, silently (caller contract).
  `xsums` is ignored for Q8_0/Q6_K/F32/F16, as documented.
- **Block fns trust their lengths**: exact length is only
  `debug_assert`ed; in release a short block/out panics on
  indexing and an over-long block/out is silently truncated
  to the first block (extra `out` untouched).
- **Dead code preserved verbatim**: the `3|6|7|8|12|14`
  arms inside `dequant_dot_xsums` are unreachable (the
  dispatch above them always returns first for those
  types). Harmless, but ~150 lines that look live.
- Empty rows are `Ok` everywhere (`dequant_dot` of an empty
  row is `Ok(0.0)` even for K-quants); `row_bytes(ty, 0)`
  is `Some(0)` for known types.

## Files

- `src/lib.rt` — the translation (1198 lines), findings and
  deviations in its header.
- `tests/differential.rs` — 32 checks: exact crafted-block
  values (hand/Python-computed), random rows vs an
  independent per-element reference, basis-vector exactness
  and cross-path consistency for all four dot paths, error
  strings, panic-vs-error pins. Run against stripped Rust,
  32/32 passed. `tests/lib.rs` is generated by the recipe
  and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax, incl. the `specs.is_ok` /
   `length x.now` shapes and whether float bounds are
   statable at all; adjust syntax, not semantics.
2. Decide with Jeff whether the findings above (unimplemented
   known types, BF16 messages, xsums panic, dead arms) get
   fixed in the LenaOS source first — then re-translate both
   this component and matmul's duplicated copy, and invert
   the finding pins — or proved as-is.
3. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle build;
   fuzz random blocks/activations differentially against
   the Rust original, and against llama.cpp's
   `dequantize_row_*` as an external oracle if available.

## Round 30 prove-prep (21 Dec 2026, local only)

Counted loops with unique names, `proofs/Invariants.antt`,
checked/saturating length arithmetic, `MAX_COLS` =
1,048,576 cap, dead `dequant_dot_xsums` arms and dead
NEON/multiacc lane helpers removed, `dot`/`sum_f32` now
SSE2-lane (x86_64-linux target; the old multiacc dispatch
failed the differential's summation-order pin). Bugs
fixed both sides (LenaOS `dequant.rs` + `matmul.rs` dot
prefix guard, host regression
`tests/rattle_round30_exfat_dequant_host_test.rs`):
short xsums Err not panic, BF16 one message, short
block/out no-op, length products checked, dot mismatch
prefix. Differential 36/36 stripped, overflow-checks on
(Jeff boundary + seeded random + type extremes).
Preflight clean, 14 clauses (4 length `requires` removed
because bodies now check — stronger, not weaker).
Not yet proved; VM was busy with another stream.

## Round 30 proved attempt (21 Dec 2026, VM) — NOT proved

Attempt 1 exit 1, 6 errors (`charCount []` form,
`∧` → `×` in 5 clauses). Attempt 2 exit 1, 16 errors /
391 goals: 224 NotNan float goals, 112 in-bounds,
23 cast, 20 index, 8 returns, plus invariants `-`
import. Attempt 3 (experiment) exit 1, 14 errors /
387 goals: bounding the Q8_0 scale to the f16 finite
range + i8-by-arithmetic closed that block's goals
and a `row_bytes` guard closed its returns goal, so
the bounded-guard pattern works — but the scale
clamp was reverted pending Jeff's call, because it
changes non-finite semantics (crafted NaN/inf scale
currently propagates NaN/inf weights; clamping
silently zeroes them, Err is impossible from the
block fns' `()` signature, NaN-fill preserves NaN
but not inf signs). The dot paths additionally need
bounded x elements and accumulators at ~40 sites.
Kept from the attempt: `∧`/`[]` shapes, invariants
imports, i8 arithmetic in Q8_0, `row_bytes` guard,
and a false-clause correction — the empty-x ensures
claimed Ok 0 even with non-empty data (actually
Err); it now also requires empty data. Differential
36/36 stripped, overflow-checks on. Decision for
Jeff: non-finite scale/x policy (clamp-to-zero /
Err where the API allows + NaN-fill in block fns /
leave dequant in the float hard tail with matmul
and transformer).

## Round 31 non-finite decision (21 Dec 2026, Jeff)

Jeff chose the loud-failure option: reject non-finite
weights at load/dequant, no silent clamp-to-zero
(silent wrong inference is worse than loud failure).
Implemented both sides (this component + LenaOS
`dequant.rs`, GUID preserved; matmul/stream callers
propagate `StreamError::NonFiniteWeight`,
`read_f32_tensor` rejects non-finite norm/bias
weights at load):

- Every entry point returns `Err("non-finite weight")`
  for a NaN/+-inf F32/F16 element or quant block
  scale/min. Finite f16 scale bound is the literal
  [-65504, 65504] guard (NaN fails both comparisons).
- Block fns now return `Result` — their only LenaOS
  caller was `dequant_row`, so the Err path is
  feasible everywhere and no NaN-fill fallback is
  needed. Short block/out is `Err("block too short")`
  (round-30 no-op inverted).
- `dequant_row` validates all scales/elements before
  writing: Err leaves `out` untouched.
- Dot paths: scale/element guards per block, plus a
  finite-total check — non-finite x/xsums (including
  the 0 * inf case) or finite-input overflow is
  `Err("non-finite dot result")`. No extra pass over
  x per row (gemv calls this per row; the total check
  catches every non-finite activation that reaches
  the result).
- Guarded intermediates in Q4_K/Q6_K/Q4_0 block fns
  (unreachable Err bounds 65504*63 etc., never clamp).
- New ensures: Ok dot results lie within +-f32::MAX
  (`specs.fin_max`/`fin_neg_max`). No clause weakened.
  The implicit false NotNan assumption is corrected
  to this Err contract; counterexample recorded:
  Q8_0 scale bits 0x7E00 (NaN), qs[0]=1 gave
  out[0]=NaN with Ok, and an F32 NaN weight gave
  Ok(NaN) from `dequant_dot` (reproduced pre-fix).

Differential 41/41 stripped, overflow-checks on
(inf/NaN Ok pins inverted; all-types/all-paths Err,
second-block-bad out-untouched, x/xsums/overflow,
boundary +-65504/subnormal/-0, seeded random).
Host regression
`tests/rattle_round31_dequant_host_test.rs` 6/6
(Jeff boundary + seeded random 3 good/2 above/2
below + type extremes/midpoints + NaN/+-inf/-0/
subnormal). Kernel `cargo check` passes. Preflight
PASS, 18 clauses.

VM proved attempts (sync only this component +
`lena-build/dequant{,/proved}`; logs
`~/dequant-r31-decision.log`, `-b.log` on VM):
attempt 1 exit 1, 14 errors, NotNan goals 223
(r30c baseline) -> 198, and `dequant_q8_0_block`
now proves outright. Attempt 2 (guarded block
intermediates) exit 1, 14 errors, NotNan 196.
Remaining, by function (attempt 2): multiacc 100
NotNan + 44 in-bounds, scalar 51 + 38, dot_sse2 15,
sum_sse2 11, xsums 5, q6k 7 + 8 cast, row 2 + 31
in-bounds (validate-first loops added ~10 in-bounds
goals vs r30c), q4k 2, q4_0 1, dot_scalar 2,
f16_to_f32 1 loop-preserved; plus pre-existing
cast/index/returns goals. Dequant is NOT proved:
the dot paths still need bounded x elements and
accumulator invariants (~40 sites) — that is the
remaining float hard tail, now with the Err
contract in place to shape it against. Duplicated
dequant copies in components/matmul and
components/whisper still carry the old () block
signature and non-finite semantics; re-translate
when those components are next touched.

## Round 37 slice B (float tail)

Whisper round-36 proved shaping synced (counted
loops, get/saturating, bounded casts, literal float
guards, sat_act). Jeff round-31 policy: non-finite
weights/scales/activations are loud Err, never
clamped. Quant dot paths ACT_B=2^60-bound raw
activations/xsums/intermediates (Err past bound),
TOT_B=2^100 total bound; F32/F16 arms keep exact
f32::MAX semantics. No-Err helpers (dot/sum)
saturate at +-2^60, identity on real activations.
Differential 43/43, preflight clean. Not yet
VM-proved; F32/F16 MAX arms are the expected
remaining NotNan risk. Whisper's copy saturates
NaN x to -2^60 in quant arms (flagged, out of
scope, not copied).

## Round 37 proved attempt 1 — 8 errors, shaped (local only)

VM attempt (`/tmp/r37-dequant.log`): 8 errors —
f16 measure field, dequant_row (3 block-length
requires + 1 NotNan), dequant_dot_scalar (empty
returns x2 + dd_b3/dd_b4 preserved), dequant_dot
(empty returns), dequant_dot_multiacc (46 goals:
NotNan at guard_act/guard_tot sites, ma_s2/ma_b12/
ma_b14 preserved), dot_scalar/dot/sum_f32 (empty
returns). Fixes, no clause weakened, Jeff round-31
non-finite Err policy unchanged (every added check
is an unreachable Err on values already bounded
by the preceding guard, or an identity early
return):

- `f16_to_f32` gains `#[total]` (whisper form), so
  the `loop-f16_step-measure` invariant field exists.
- dequant_row: exact blk/dst length guard before
  each block call (Err "block too short", as the
  block fn itself returns; never fires on a whole
  row) and a literal |base_v| <= 1048064 guard so
  plo/phi + base_v needs no ty==6 branch join.
- Empty rows: `len() == 0` early Ok(0.0) in
  dequant_dot_scalar/dequant_dot for ty 0/2/12 and
  0.0 in dot_scalar/dot/sum_f32 (identity on the
  old paths); ggml_block gains ty 0/2 ensures
  (strengthening, true by the match); dd_i/dd_b/
  dd_b3/ds_i invariants gain counter-0/end-0 =>
  total/s = fin0 clauses (gguf/sbc pattern).
- Inner loops that move `total` (dd_chunk, dd_h,
  dd_l4, dd_g, ma_chunk12, ma_half14, ma_l14,
  ma_g14) carry the 2^100 total bound in their
  invariants, plus a literal TOT_B recheck at the
  end of each dd_b3/dd_b4/ma_b12/ma_b14 iteration.
- Multiacc: literal ACT_B/TOT_B rechecks of
  guard_act/guard_tot results before every
  mul/add/sub the log flagged (the scalar arm's
  proved pattern; the tactic does not unfold
  guard_act's fin_le ensures in that context),
  including s0..s3 after the ma_s2 updates for
  its preserved goal.

Preflight clean (30 clauses), differential 43/43
stripped, overflow-checks on. Not yet re-proved
on the VM; no VM/push in this slice.

## Round 37 proved attempt 3 — 2 errors, shaped (local only)

VM attempt (`/tmp/r37-dequant-3.log`): 2 errors, both
loop-preserved goals — `dequant_dot_multiacc`
loop-ma_chunk12-preserved and `f16_to_f32`
loop-f16_step-preserved. Fixes, no clause or invariant
weakened, semantics unchanged:

- f16: subnormal shift test `m & 0x400 == 0` -> `m <
  1024` (ai-math round-23 proved shaping; identical
  while invariant m <= 2046 holds, exhaustive over all
  65536 h values) plus ai-math's explicit grind answer
  (`bit_and_1023_le` lemma, with_powers, unfolding
  usize_bits) in proofs/Lib.antt.
- multiacc chunk12: literal TOT_B recheck after the
  last of the four guard_tot updates (as between the
  earlier ones; never fires) plus an explicit
  `grind only` answer over the counter/guard
  hypotheses (full multiacc context defeats the
  default tactic; sibling ma_g14/dd_chunk preserved
  goals close from the same guard ensures in smaller
  contexts), unfolding fin_le/fin_neg_2pow100/
  fin_2pow100/usize_bits.

Preflight clean (30 clauses), differential 43/43
stripped, overflow-checks on. Not yet re-proved on
the VM; no VM/push in this slice.
