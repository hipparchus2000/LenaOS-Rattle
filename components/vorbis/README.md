# vorbis — Vorbis I audio decoder

**UNVERIFIED — proved build attempt 2 failed (2 errors,
3 goals: sin_series not_nan_mul-term/not_nan_add-s,
cos_series not_nan_add-c); fix iteration 2 below, not
yet re-proved.**
Never present this slice as verified until a proved build
passes. The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header; the
imdct-fft sibling built as a module): 39/39 passed 21 Dec 2026
after the attempt-2 fixes, with `~/.cargo/bin/rustc
--edition 2021 -O -C overflow-checks=on`, on hand-built
Vorbis headers, with the direct and FFT IMDCT tails checked
against the spec formula computed in f64 in the test
(clipped to [-1, 1]). LenaOS host regression 12/12 and the
existing vorbis host test 16/16, both overflow-checks on.
Preflight (`tools/preflight/preflight.py vorbis`) passes
clean (15 clauses, 0 errors/warnings) — a contract-layer
lint, not proof.

## Round 34 attempt 2 fix iteration (21 Dec 2026)

Attempt 2: down to 2 functions / 3 goals, all NotNan
in the Taylor loops despite every operand being
literal-guarded to [-16, 16] at the site — the goals
sit deep in the loop context behind the denominator/
ratio facts (exp_series, whose ratio is one division
with no denominator computation ahead of it, closed).
Fix, both sides in step, no clause weakened: the
multiply and accumulate move into mul_small_f64 /
add_small_f64, each operation alone behind its own
[-16, 16] entry guard (mp3 mul_big/add_big shape at
small f64 bounds), so the NotNan goal sits in a fresh
context. Else branches unreachable at the call sites
(term/ratio checked before the multiply, s/c at the
loop top and term rechecked before the add), so
results are bit-identical. exp_series left inline —
it already closed. Differential 39/39, LenaOS host
12/12 + existing 16/16 (overflow-checks on), preflight
clean (15 clauses). Residual risk: tactic reach on
the new helper contexts themselves; nothing else
remains open from attempt 2.

## Round 34 attempt 1 fix iteration (21 Dec 2026)

Attempt 1 (VM log): 14 functions, 29 open goals —
sin_cos_f64 (1), exp_f64 (2), floor1_inverse_db (1),
ilog (2), float32_unpack (1), decode_vq (1),
parse_codebook (4), parse_floor (7), render_point (1),
decode_floor1 (2), parse_residue (1), cos_table (1),
window_slope (4), imdct (1). Fixes, both sides in step,
no clause weakened, behaviour identical on decodable
streams (every guard/clamp identity reachable, stated at
the site):

- **Deep-context NotNan** (sin_cos second loop `c += term`,
  exp post-loop `e * SQRT_2`): Taylor/exp series extracted
  to sin_series/cos_series/exp_series helper functions
  (mp3 sin_f32 single-loop-in-fresh-context form), same
  operations/order; exp also guards e before the multiply.
- **f64->f32 cast goals are exact-conversion, false for
  kernel values** (floor1_inverse_db, float32_unpack,
  cos_table, window_slope): casts by bits —
  f64_to_f32_2 (bounded [-2, 2], opus-silk-synth proved
  form, with its ensures) and new f64_to_f32_wide (full
  range, overflow to inf so parse_codebook still rejects
  huge exponents by name; verified bit-identical to
  `as f32` on 2,020,494 cases: 2M seeded-random bit
  patterns, every exponent × mantissa edges × sign, and
  storage extremes).
- **ilog returns goals** needed a relational loop
  invariant; now `32 - leading_zeros` saturating/min,
  identical for every u32, ensures branch-local.
- **read() has no ensures**, so `read(5)? + 1` overflow
  and `read(..) as i32` cast goals were open
  (parse_codebook/parse_floor/decode_floor1/
  parse_residue): results min-clamped to their field
  width before +1/cast (identity: read returns < 2^bits).
- **decode_vq nonzero_div**: divisor starts at 1 and only
  saturating-multiplies, but no invariant states it;
  in-loop zero guard, identity reachable.
- **exp overflow_sub-i**: trunc clamped to [-1000, 1000]
  before the subtract (y already guarded there).
- **render_point overflow_div**: i64::MIN / -1 saturates
  to i64::MAX instead of panicking (reachable via the
  saturating err); identical elsewhere.
- **window_slope not_nan arg**: div_f64 has no ensures
  and phase is abstract, so a/b/off/phase are
  literal-guarded and prod/arg0/arg are single guarded
  operations (ai-math Horner form).
- **imdct dct4_via_fft-requires**: the sibling requires
  length plan.tw == 4·plan.m, stated only by
  FftPlan::new's ensures; a cached plan's twiddle length
  is unobservable through size(), so the goal was false
  as stated for the cached form. The plan is now built
  per imdct call (cached plan_short/plan_long fields
  removed; selection unchanged — FFT only at a power-of-
  two block size >= 128 with buffers to hold it, inline
  guards), so new's ensures discharge the requires.
  Values identical to the cached plan's; cost is
  rebuilding the 4n-entry twiddle table per packet per
  channel — a real perf regression against slice 17's
  caching, accepted for provability; restoring the cache
  needs a twiddle-length accessor/ensures in imdct-fft
  (out of scope here, flagged for Jeff).

Residual risks for attempt 2, honestly: tactic reach on
the new helper contexts (series loops, f64_to_f32_wide's
wider exponent range vs the proved _2 form), the
min-clamp cast/overflow goals connecting through
Option/ok_or, and imdct's requires connecting
FftPlan::new ensures + inline guards in one context.
No proofs/Invariants.antt added; no explicit proof
answers — every fix is in src shape.

## Round 34 prep (21 Dec 2026)

Prepared for proof (not yet proved). Differential 39/39 with
overflow-checks on (was 28; the new checks failed 10/39
against the pre-fix body, proving the bugs below), preflight
14 clauses clean (was 1 clause, 1 warning), new
`specs/Lib.antt` float vocabulary (mp3 pattern) with bounded
ensures on bound_f32/bound_f64/clip_pcm/bound_big/mul_big/
add_big/sub_big/sin_cos_f64/exp_f64/floor1_inverse_db and
ilog (zero and ≤ 32), `#[total]` on clip_pcm/bound_big/ilog/
lookup1_values/render_point. LenaOS host regression
`tests/rattle_round34_vorbis_host_test.rs` 12/12; the
existing `tests/vorbis_host_test.rs` still passes 16/16.
LenaOS `kernel/src/common/browser/vorbis.rs` synced
identical body (imports/Drop/contracts/format prefix aside).

Bugs fixed both sides:

- **Short setup header panicked**: a setup packet of 1–6
  bytes starting 0x05 hit the `data[1..7]` signature slice.
  Now length-checked first, like id/comment, and errors by
  name.
- **PCM never clipped**: max floor over a unit residue
  peaked at 15.29, a large codebook minimum at ~1957, huge
  exponents non-finite. Decision: clip to [-1, 1] (NaN to 0)
  at overlap-add and flush only, so the stored overlap
  block is unclipped; the player sink is a [-1, 1] float
  queue and legitimate slight overshoot clips like any
  sink would.
- **Non-finite codebook lookup values accepted**:
  float32_unpack of a huge exponent is inf in f32; min/delta
  now rejected by name at setup (2^127 finite accepted,
  2^128 rejected). The unpack itself is computed in f64
  (rounding may differ by 1 ulp from the old double-rounded
  f32 product; more accurate, inside fixture tolerance).
- **Floor-1 y at/above the multiplier range accepted**
  (127 at range 86, clamped only in the inverse-dB curve):
  now rejected by name, counters/overlap untouched.
- **Neighbour-prediction i32 overflow**: a crafted subclass
  value near 262143 with x near 32768 overflowed
  `ady * (x - x0)` (~7.9e9) and panicked under overflow
  checks; render_point is i64 saturating (identical where
  the i32 form did not overflow), render_line saturating
  and counted.
- Degenerate-helper traps found in proof prep:
  lookup1_values looped forever at dimensions 0,
  decode_scalar looped forever on a cyclic trie (now a
  counted 64-step walk; codewords are ≤ 32 bits),
  decode_residue divided by zero at partition_size/
  classifications 0, decode_vq divided by zero at
  lookup_values 0, parse_mapping underflowed at
  channels 0. All guarded with named errors / total
  helpers; none reachable from a parsed setup before.

Proof shaping (mp3/opus-silk-synth form, behaviour
identical on decodable streams): bound_big/mul_big/add_big/
sub_big guarded DSP arithmetic (clamp 1e18, NaN to 0 —
real residue/spectrum/IMDCT values stay far below it)
through VQ/residue/coupling/dot-product/IMDCT/window/
overlap; div_f64 small-context division and trunc_i64_f64
IEEE-bits truncation in sin_cos_f64/exp_f64 (finite-input
guards; callers pass |x| < 7 and [-547, 163]); u32_to_f32
12-bit halves for multiplicands; counted loops everywhere
(ordered codebook lengths, Xiph chain, partition walk,
insertion sort for floor x order, pair check for duplicate
x); saturating positions/arithmetic and get()-based
indexing throughout, so no `proofs/Invariants.antt` is
added — mp3 proved without one, and the generated
invariant field names are not guessed. The differential
strip recipe in the test header was also stale (Drop/
targets/use path) and is fixed.

Residual proof risks as assessed at prep (attempt 1
confirmed the imdct one; see fix iteration above):
tactic reach on the float ensures and on build_trie's
recursive find_path, format!-based setup_summary.

Identification/comment/setup headers in both the Ogg
three-packet form and the WebM `A_VORBIS` Xiph-laced
CodecPrivate form; codebooks (ordered/sparse lengths, lookup
types 0/1/2), floor 1 synthesis (floor 0 parsed, named
unsupported at decode), residues 0/1/2, mappings with submaps
and coupling, modes, IMDCT (FFT form via imdct-fft at block
>= 128, direct form below), Vorbis window and overlap-add to
interleaved f32 PCM at the native sample rate, clipped to
[-1, 1]. Up to 8 channels; block sizes 64..=8192.

Browser tranche 4c slice 6 (20 Dec 2026), vorbis.rs alone —
the other audio codec, next to the finished Opus chain. A
Rattle userspace library for LenaOS in userspace within
Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/vorbis.rs` in LenaOS,
  originally 1,763 lines (md5
  `d39657743dde3cacd98790a832234bc8`, read from
  `~/workspace/lenaos-beta101/slice6-docs`); round 34 prep
  rewrote both sides in step; attempt-1/2 fixes bring it
  to 2,950 lines LenaOS, 3,045 lines Rattle including
  header/contracts. No `unsafe`
  (grep); none added.
- Deviations: D1 `alloc::` → `std::` on the imports and the
  setup_summary format/String lines. D2 `super::imdct_fft`
  → `imdct_fft`, the real sibling component from 4c slice 1,
  not a stub. D4 contract clauses (see round 34 above).
  (D3/D5/D6 unused: nothing stubbed — floor 0 erroring by
  name is the source's own behaviour.)

## Limits kept pinned (honest list, with justification)

- Trailing bytes ignored in headers and packets alike:
  tolerant-decoder pin — rejecting them risks real streams
  with container padding, and the bytes carry no meaning.
- A codebook with every entry sparse-unused parses; silent
  packets decode, the first nonzero floor fails by name at
  the residue classbook. Rejecting at setup would only move
  the same named error earlier.
- Residue ranges clamp to the half-block and a partition
  larger than the range silently decodes no residue: that
  is the spec's partition arithmetic
  ((end-begin)/partition_size), not a deviation.
- Floor 0 packets error by name; more than 8 channels
  rejected at the id header; comment bodies counted, not
  kept (vendor is lossy UTF-8).
- Failed packets advance neither the counters nor the
  overlap state; `reset()` drops overlap, keeps counters.
  First packet yields no output (overlap), as in the
  reference decoder.

## Files

- `src/lib.rt` — the translation (3,016 lines).
- `specs/Lib.antt` — float contract vocabulary (round 34).
- `proofs/Lib.antt` — default tactic only; no
  Invariants.antt (see round 34 note above).
- `tests/differential.rs` — 39 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
