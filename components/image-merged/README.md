# image-merged — image + VP8 (KEYSTONE)

Merged image+vp8 crate, round 3; originals
(`components/image`, `components/vp8`) are shims
re-exporting this crate. PNG/JPEG (baseline +
progressive)/GIF/WebP (VP8L + VP8 lossy, ALPH,
animated) /SVG decode, DEFLATE inflate +
zlib/gzip/HTTP-deflate bodies. Caps: each
dimension <= 4096, <= 1,048,576 pixels;
animations <= 128 frames / 4,194,304 composited
pixels, truncated to fit. Pixels 0xAARRGGBB.

**UNVERIFIED — not compiled or proved with
Rattle.** Local prep only (no VM/push in round
36). Differential tests against contract-stripped
Rust: **60/60 passed 21 Dec 2026**
(overflow-checks on; recipe in test header).
LenaOS host regression:
`tests/rattle_round36_image_host_test.rs`
**60/60** against real `image.rs`+`vp8.rs`.
Preflight: 15 clauses, **0 errors, 0 warnings**
(after attempt-10 shaping below; attempt 1 on
the VM: 96 errors, attempt 6: 11, attempt 8: 1,
attempt 10: 1).
Seeded mutation fuzz (80,000 cases, truncations/
flips/field-extremes over PNG/JPEG/progressive/
GIF/WebP/SVG/zlib/gzip fixtures): 0 panics
post-fix (pre-fix: VP8 loop-filter + IDCT
overflow and WebP canvas OOB panicked within
the first ~1,200 cases).

## Round 36 KEYSTONE hardening (21 Dec 2026)

Priority slice: proving this unblocks pdf
(unzlib/inflate/decode_jpeg), ttf (unzlib),
video (VP8 inter frames via Vp8Decoder) and
html/layout (decode/decode_animation). All bugs
verified pre-fix by fuzz/audit, fixed identically
in `src/lib.rt` and LenaOS `image.rs`/`vp8.rs`:

- VP8: loop-filter horizontal index
  `(k-4) as usize * stride` overflowed;
  IDCT/WHT `mul1`/`mul2` and transform adds
  overflowed on crafted coefficients (now
  wrapping, preserving release output);
  `decode_alpha` w*h unchecked for direct
  callers (u32::MAX dims); avg2/avg3 saturating;
  log2_partitions masked.
- WebP: canvas could change mid-animation
  (VP8X after frames, or larger later frame with
  no VP8X) sizing writes past `anim_canvas`
  (OOB panic) — canvas locked at first frame;
  duplicate still chunk re-decoded unboundedly;
  chunk sizes checked (32-bit wrap); animation
  cap checked before push (was one frame over);
  VP8L pixel alloc explicitly capped.
- GIF: frame 65535x65535 drove a ~4GiB LZW
  `with_capacity` before any dimension check —
  canvas + frame pixels validated first;
  animation cap before push.
- JPEG: DC predictor accumulation and
  DC/AC x 16-bit quantiser (65535) overflowed
  i32, progressive `dc_pred << al` and
  refinement adds likewise (now saturating);
  duplicate SOF (coeff realloc/reset loop),
  duplicate scan components and >64 progressive
  scans (CPU amplification) rejected.
- PNG: duplicate IHDR rejected, dims checked at
  IHDR before IDAT copy, chunk length checked,
  palette/tRNS capped at 256, IDAT copy capped
  at 32MiB.
- SVG: `fill="#<unicode>"` sliced inside a
  multibyte char (panic) and `svg_attr` likewise;
  inf width/rect coords hit i32::MIN-1 /
  i32::MAX+1 in floor/ceil; huge digit strings
  parsed to inf intrinsic dims (now absent);
  NaN/inf viewBox, points and % dims filtered;
  shape loops intersected with the raster (was
  +-8192, ~268M iterations/shape), shapes capped
  at 8192, points at 8192.

Contracts: existing `is_svg`/`clamp128` clauses
unchanged (nothing weakened, no false clause
found); added arithmetic ensures on `scale`,
`clamp8`, `div_round_up`, `floor_i32`,
`ceil_i32` (8 clauses total). `specs/Lib.antt`
float vocabulary (pdf/tts idiom) for later
fin_le bounds; `proofs/Invariants.antt` records
for the plainly counted fixed-bound loops only,
parser/entropy loops left to top invariant for
the first VM attempt (graphics/desktop-apps
pattern). Given-name mangling
(`image-<fn>`/`vp8-<fn>`) follows ai-ask/ai-cmd
nested-module shape, unconfirmed until VM.

## Round 36 attempt 2 (21 Dec 2026)

Attempt-1 VM log: 96 errors -- 8x `>=` not in
scope (4 clause lines reported twice), 5
invariant records with wrong/missing loop
fields, `image-is_svg` goals unanswered, and
~82 functions whose tactic did not prove their
goals (1000 goals listed, apparently capped,
over 516 distinct lines; sibling sites in
goaled functions shaped too). Fixes, mirrored
in LenaOS `image.rs`/`vp8.rs`, nothing
weakened:

- Clauses: `>=` flipped to smaller-side-first
  `≤` form (`1 ≤ d`, `-8192 ≤ result`,
  `-128 ≤ result`); same clauses.
- Bodies shaped so goals hold by construction:
  `get()`/`get_mut()` indexing, saturating/
  wrapping arithmetic, masked shift amounts,
  mask-before-cast, counted loops in place of
  iterator/windows/position loops, divisor
  guards, float clamping with NaN guards
  (SVG geometry, IDCT, clamp8/floor/ceil/sqrt).
  No `#[unconfined]` anywhere: pure decoders,
  no host edge, and unconfined would not
  discharge tactic goals anyway.
- Invariants: crc32/add_argb/avg2_px/
  inverse_wht/add_residual now counted loops;
  records list exactly those fields
  (crc32 loop-i/k/j, add/avg loop-i,
  inverse_wht loop-i/loop-i-2, add_residual
  loop-i/loop-i-2/loop-x) with range bounds.
- `proofs/Lib.antt`: 6 grind answers for the
  small stable true goals the log named
  (clamp8 add, floor/ceil cast, IDCT cast,
  sqrt div, scale cast; `fits` unfolded for
  casts, ai-eval precedent). Goals eliminated
  by shaping have no answer (bundle1
  precedent); a renamed/eliminated goal would
  make its answer stale -- next VM log decides.
- Behaviour: identity on reachable inputs;
  where overflow/OOB previously panicked in
  debug, shaped code saturates/defaults
  (hardening). Deliberate extreme-input
  changes: IDCT coefficients clamped to
  +-2^24 before cast, SVG lengths over 1e9
  absent, sqrt(NaN) = 0.

Differential **52/52**, LenaOS host **52/52**,
preflight **8 clauses, 0 errors, 0 warnings**
after shaping. Still **UNVERIFIED** -- no VM
run in this task, not proved.

## Remaining proof risks

- Parser/entropy while loops (inflate, Huffman
  walks, LZW, VP8 macroblock raster, SVG walk)
  have caps and fail-closed errors but no
  machine-checked variants; closures and
  String formatting remain. Attempt-2 shaping
  is by construction, but tactic reach over
  the big parser bodies (decode_svg float
  goals especially) is untested until the VM.
- Float paths (JPEG IDCT, SVG geometry) have
  integer-bound clauses only; fin_le bounds not
  yet stated on the float helpers themselves.
- Grind goal names / invariant field names
  (`loop-j` bound uses `length now.data.now`)
  are inferred from the attempt-1 log shape,
  not confirmed by a successful run.
- Allocation is capped by dimension/pixel/frame
  caps, but Vec growth can transiently double
  past a cap; input-size-proportional copies
  (IDAT 32MiB cap aside) are bounded by input.

## Files

- `src/lib.rt` — merged translation (image + vp8
  modules, GUIDs preserved).
- `tests/differential.rs` — 52 checks.
- `proofs/Invariants.antt`, `proofs/Lib.antt`,
  `specs/Lib.antt`.

## Round 36 attempt 4 (21 Dec 2026)

Attempt-3/4 VM log: 22 errors -- 6x negative
numerals in clauses (3 lines x2), 1 stale grind
label (`image-idct_block-cast-sum-goal`), 4 grind
answers with no proof, 11 functions with tactic
goals (~110 goals, mostly float NotNan/cast in
decode_svg). All grind failures were false goals:
float->int exact conversion needs a whole value,
`bit_and`/sign-reinterpretation casts are opaque
or false, sqrt's loop y was abstract NaN, and
`.clamp()`'s spec does not bound NaN. Shaping,
mirrored in LenaOS `image.rs`/`vp8.rs`, nothing
weakened: clauses `neg_of_nat 8192`/`neg_of_nat
128` (same clauses); float->int via `trunc_i64`
(IEEE bits, sbc/pcm idiom) + `has_frac` for
floor/ceil; `.clamp` -> `.min().max()` with
identity caps, one op per let, closures cap
captures in-body; `as i8`/`as i16` wraps by
arithmetic; branch-fact divisors (tile size,
hdiv/vdiv, `size.clamp(1,16)`, polygon den_d);
scale masks -> `% 256`. Proofs: only clamp8
(grind-proved in attempt 4) and sqrt (goal
unchanged, operands now capped) answers kept;
floor/ceil/idct/scale answers dropped as their
goals were eliminated. Behaviour identity on
reachable inputs except extreme SVG ratios
(capped 1e9 vs inf resetting the raster fit) and
sqrt_f32 below 1e-20. Differential **52/52**,
LenaOS host **52/52**, helper identity sweep
(trunc/floor/ceil/clamp8/delta/i16-wrap vs the
original casts) 0 mismatches, preflight **8
clauses, 0 errors, 0 warnings**. Still
**UNVERIFIED** -- no VM run in this task.

## Round 36 attempt 6 (21 Dec 2026)

Attempt-6 VM log (`/tmp/r36d/image-merged.log`):
11 errors -- 6x `neg_of_nat` not in scope (3
clause lines x2), 1 stale grind label
(`image-sqrt_f32-not_nan_div-y-goal`, renamed
`-q` by attempt-4 shaping), 4 functions with
tactic goals (13 goals: idct_block/clamp8 cast,
svg_color closure cast x3, decode_svg cast-width/
height, fill-closure cast, map_x/map_y NotNan
add/sub closure preconditions, x+w/y+h NotNan).
Fixes, mirrored in LenaOS `image.rs` (vp8.rs
body unchanged), nothing weakened:

- Clauses: signed bounds restated through
  `specs.z_le` against `specs.z_neg8192`/
  `z_8192`/`z_neg128`/`z_127` (ℤ constructor
  cases, opus-celt-merged specs idiom); exactly
  -8192..8192 and -128..127 as before.
- Casts: `trunc_i64(...) % 256` / `% 8193`
  before `as u8/u32` (FitsUnsigned goal on
  `%ℤ` unproved; trunc_i64 has no ensures
  linking it to the capped input) ->
  `.clamp(0, 255)` / `.clamp(0, 8192)` before
  the cast (ttf/pdf idiom). Identity: every
  site caps its float input first, so trunc
  already lands in the clamp range and the
  `%` was the identity there.
- NotNan: map_x/map_y closure bodies and the
  rect x+w/y+h adds go through new
  `bound_f32`/`add_1e9`/`sub_1e9`/`mul_1e9`
  helpers (tts/ttf/pdf idiom, fin_le ensures,
  same +-1e9 caps; +5 clauses, 13 total).
  Identity on finite values; NaN (unreachable:
  dim() finite-guards, captures capped) would
  go to -1e9 where min/max gave +1e9.
- Proofs: sqrt answer renamed -y -> -q (log's
  suggestion), grind retried; clamp8 answer
  kept (not stale in attempt 6). No new grind
  answers: cast/NotNan goals shaped away.

Differential **52/52**, LenaOS host **52/52**,
preflight **13 clauses, 0 errors, 0 warnings**.
Still **UNVERIFIED** -- no VM run in this task,
not proved. Remaining risks unchanged from
attempt 4, plus: z_le ensures on floor/ceil/
clamp128 and bound_f32 ensures are first
checked by the next VM run (their clause forms
are copied from components whose logs show no
scope/type error for them).

## Round 36 attempt-8 log follow-up (21 Dec 2026)

Attempt-8 VM log (`/tmp/r36e/image-merged.log`):
**1 error** -- `image-decode_svg` tactic goals,
10 goals, all NotNan on raw float arithmetic in
the huge decode_svg context (meet offset ox
sub/div; ellipse ryp mul, dxn/dyn_ sub; polygon
dy sub; line t div, fx add, fy mul/add), while
their symmetric partners proved. Shaped, not
answered, mirrored in LenaOS `image.rs`,
nothing weakened: those sites and their exact
symmetric partners (oy, rxp, ellipse loop
bounds and dx/dy, polygon den/dx, line
ddx/ddy) go through the fin_le helpers --
existing `add_1e9`/`sub_1e9`/`mul_1e9` plus new
`half_1e9` (ox/oy `/ 2.0`) and `div_1e9`
(denominator clamped to [1e-6, 1e9], ttf
div_scale shape; the ellipse sites' former
`.max(1.0e-6)` under their 1e9 caps, stroker
steps >= 1). Same +-1e9 caps throughout
(floor/ceil clamp to +-8192, so the helpers'
result cap is the identity on loop bounds);
identity on finite reachable values (every
operand already capped at the call site),
verified by an old-vs-new expression sweep
over capped extremes/inf (2,441 checks, 0
diffs; NaN unreachable as before). +2 clauses,
15 total. Proofs: no new grind answers (goals
shaped away; a blind answer risks staleness);
clamp8/sqrt grind answers kept -- neither was
stale or failing in attempt 8, whose only
error was decode_svg.

Differential **52/52**, LenaOS host **52/52**,
preflight **15 clauses, 0 errors, 0 warnings**.
Still **UNVERIFIED** -- no VM run in this task,
not proved. Remaining risk: half_1e9/div_1e9
internal division goals and decode_svg's
remaining raw float ops (scale s, circle
diagonal, dx2+dy2, polygon cross, rect
px+0.5, fill alpha -- all proved in attempt 8)
could migrate; next VM log decides.

## Round 36 attempt-10 log follow-up (21 Dec 2026)

Attempt-10 VM log (`/tmp/r36f/home/rattle/
image-merged-r36f.log`): **1 error** --
`image-decode_svg`, 1 goal:
`not_nan_add-cross` at the polygon scanline
intersection, `NotNan (capped_quotient + xi)`
where both operands are already
`.min(1e9).max(-1e9)`-capped (the quotient cap
is `max-then-eq-10`, xi's is `max-xi` in the
log context), so the goal was true -- the
attempt-8 note's predicted migration of a
remaining raw float op in the huge context,
not a bug: the old expression is never NaN
(min/max caps map NaN/inf quotients and xi to
finite +-1e9, sum within +-2e9). Shaped, not
answered, mirrored in LenaOS `image.rs`,
nothing weakened: the cross add and its outer
cap go through the existing `add_1e9` fin_le
helper (same +-1e9 caps; the raw `dx * dy` and
`num / den_d` proved in attempt 10 and are
untouched -- `div_1e9` would be wrong here,
it clamps the denominator to [1e-6, 1e9] and
`den_d` is legitimately negative/tiny).
Identity verified before/after: old-vs-new
expression sweep over boundary values
(+-1e9 and one ulp beyond, +-0, subnormal,
+-1e18, f32::MAX/MIN, +-inf, NaN payloads)
plus 2,000,000 seeded random-bit triples --
2,022,707 checks, 0 diffs, old expression
never NaN. Regression pins added to both
differential and LenaOS host tests (filled
counts pinned pre-fix: triangle 45, +-1e9-cap
100, tiny-den 45, negative-tiny-den 55, xi at
cap 50, beyond-cap 3e38 coords 100, den=0
edge 50; 500 seeded random polygons, exact
filled total 42,199). Proofs: no new grind
answer (goal shaped away; a blind answer
risks staleness); clamp8/sqrt grind answers
kept -- neither stale nor failing in attempt
10, whose only error was decode_svg.

Differential **60/60**, LenaOS host **60/60**,
preflight **15 clauses, 0 errors, 0 warnings**.
Still **UNVERIFIED** -- no VM run in this task,
not proved. Remaining risk: decode_svg's
other raw float ops that proved in attempt 10
(polygon `dx * dy`, `num / den_d`, scale s,
circle diagonal, dx2+dy2, rect px+0.5, fill
alpha) could migrate next, as cross did from
attempt 8; next VM log decides.
