# ttf — TrueType/OpenType rasteriser

**Round 33 (21 Dec 2026, local only, NOT proved):**
attempt 4 left 1 error (log not held locally;
hardening audit of the attempt-3 goal sites).
curve_to: bound_f32 after .max(1.0) on unit_step
(max loses bound ensures, so dist/unit_step was
0/0 abstractly) + guarded division; rasterise
scanline: y0/y1 bounded +/-20000 before denom/t
(as x0/x1 already were; inf-inf abstractly) and
crossings x restated bounded at the read. All
identity on reachable values, both sides, no
clause weakened/added. Differential 21/21 (new
check 21: Jeff px limit-1/limit/limit+1, seeded
random in/above/below, type extremes, midpoints),
LenaOS host 5/5, preflight PASS 20 clauses.
Awaiting coordinator VM proved build.
**UNVERIFIED — round 32 (21 Dec 2026), not proved
with Rattle yet.** First VM attempt failed at the
contracts stage: `specs/Lib.antt` used `false`
without importing it (7 errors, all that root
cause); fixed locally to `from std.Bool use Bool,
false, true`. Attempt 3 log: 10 tactic errors
(39 goals) — floor/ceil exact cast, be16s/be32
range casts, compose closure requires, rasterise/
parse_dict/curve_to/exec NotNan, is_cff returns,
b64 shift/cast. Fixed locally both sides (LenaOS
ttf.rs in step, no clause weakened, 5 ensures
added): i32_f32-halves comparison, branch
reinterpret casts (be16s/be32s), compose_entry and
dict_pair helpers with ensures, small_f32/
i32_small_f32/i32_f32 ensures, cur/cell/min-max
operands bounded at use, coord_f32 loop cast,
curve_to dist sequential bounded lets, is_cff
empty guard, b64 bits %32 / byte %256 (identity
on reachable values). Preflight PASS (19 clauses),
differential 20/20, LenaOS host 5/5 re-run after
the fix. Attempt 4 log (`/tmp/r32logs3/ttf.log`):
2 tactic errors, 4 goals -- rasterise
`not_nan_div-t` (line 1262) plus scanline
`not_nan_sub-x`/`not_nan_add-x` (line 1378), and
curve_to `not_nan_div-t` (line 1885). All false
abstractly (loop invariants are top, so
small_f32(0)/small_f32(0) is reachable to the
tactic; edge x0/x1 from the Vec are unbounded,
inf-inf), so fixed in code both sides, no clause
weakened (1 ensures added): new `step_ratio(i,
steps)` helper, denominator bounded [1, 2^24],
div_scale shape, identity for steps 2..=24 /
2..=32 with 1 <= i <= steps; scanline x0/x1
bounded to +/-20000 (identity: w/h/left/top cap
puts edge x in [left, left+512], |left| <= 16384)
with sequential dx/xoff lets. Preflight PASS
(20 clauses), differential 20/20, LenaOS host
5/5 re-run after the fix. Awaiting VM re-run.
Never present this slice as verified until
`bazel build //ttf/proved:ttf` (or the session's
equivalent target) exits 0 on the VM.

Differential tests against contract-stripped Rust
with overflow-checks on (recipe in the test header):
**20/20 passed 21 Dec 2026**, including Jeff-method
boundary/seeded-random/type-extreme vectors (check
20), a 3,000+-run truncation/single-byte-flip sweep,
and 500 seeded mutated-font runs. Preflight:
`python3 tools/preflight/preflight.py ttf` PASS,
19 clauses, 0 errors/warnings — a contract lint,
not proof. LenaOS host regression
`tests/rattle_round32_ttf_host_test.rs`: **5/5**.
Real fonts still parse/render after the new
validation (`tests/fonts_rtl_host_test.rs`, ALL
PASS): Noto Sans CJK TTC (CID CFF, 19 MB, 65,535
glyphs), Noto Arabic/Hebrew, DejaVu Sans,
Liberation Serif, Noto Sans, URW C059/NimbusSans
OTF (plain CFF). `cargo check -p kernel` exit 0.

## Round 32 bug fixes (both sides, GUID 5e967284)

Verified pre-fix (overflow-checks on: the old
differential panicked in rasterise's width
subtraction on the units-0/NaN-px path), fixed in
this component and in LenaOS
`kernel/src/common/drivers/vesa/ttf.rs` in step:

1. **Parse trusted the table directory.** No sfnt
   magic check (a `JUNK` version parsed), missing
   maxp/hhea read num_glyphs/num_h from header/record
   bytes, unitsPerEm 0 gave an infinite advance,
   table offsets unchecked, any nonzero loca format
   treated as long. Now: magic (`00 01 00 00`, OTTO,
   `true`, `typ1`, TTC first face), required
   head/hhea/maxp/cmap/hmtx with minimum sizes,
   known-table offsets in-file, units > 0,
   num_glyphs > 0, 1 ≤ num_h ≤ num_glyphs, loca
   format 0/1, hmtx/loca sized for the glyph count,
   cmap subtable header in-file.
2. **cmap ids past num_glyphs reported coverage**
   (gid 99 of 2 glyphs: has_glyph + clamped advance
   + empty bitmap) and cmap-12 `base_gid + (cp -
   start)` could overflow u32. Now saturating, and
   gid ≥ num_glyphs is uncovered.
3. **Composite scale skipped, point matching
   ignored.** Uniform/x-y/2x2 F2DOT14 transforms are
   now applied (composed through nesting) and
   point-matching arguments align the component
   point to the accumulated parent point. A
   half-scale component previously rendered
   full-size.
4. **px unvalidated.** NaN px gave a 1×1 bitmap at
   (i32::MAX, i32::MAX) and overflowed the width
   subtraction under overflow-checks; negative px
   mirrored. Now px must be finite, 0..=8192
   (`advance_px`/`rasterise` return None otherwise);
   width/height/left/top arithmetic saturates and
   left/top cap at ±16384.
5. **Uncapped allocation from crafted fonts.**
   Composite branching, Type2 curve expansion and
   contour/point counts could allocate without
   bound. Now: 32,768 outline points, 4,096
   contours, 1,024 components per composite level,
   32,768 raster edges, Type2 total-point cap.
6. **CFF DICT offsets unvalidated.** A real-number
   operand such as 1e999 parsed to inf, cast to
   usize::MAX, and overflowed the offset addition.
   Now DICT operands are bounded to ±2^24 and every
   offset/size is checked finite and in-file; INDEX
   structure is validated (`index_end` returns
   Option); FDArray capped at 1,024.
7. **Boot pack search stopped at the first file**
   even when rejected, hiding a good later pack.
   Now it tries the next path. (LenaOS side is the
   live one; the component's boot disk is a host
   stub, so this is pinned by code shape, not by a
   differential vector.)

Proof shaping in the same pass: saturating offset
arithmetic everywhere, `get()`-based indexing,
counted while loops with unique counter names,
float state bounded through `bound_f32` and
coord/scale helpers with `specs.fin_le` ensures
(`specs/Lib.antt`, tts/touch idiom), bit-truncation
for float→int casts, exact-cast helpers for
int→float. Embedded/pack/statics/host-data
functions are `#[unconfined]`; the generated Noto
subsets and the image sibling's `unzlib` are an
explicit host boundary (empty/erroring stubs), so
ttf no longer waits on the unproved image
component — embedded faces answer only from an
installed pack until the linking server supplies
them, which was already the effective state.

## What it is

TrueType/OpenType parsing and rasterisation for both
outline flavours — glyf (quadratic, simple and
composite with transforms) and CFF/Type2 (cubic,
incl. CID-keyed FDArray/FDSelect) — cmap formats 4
and 12, hmtx advances, adaptive quadratic
flattening, scanline coverage with 4× vertical
supersampling and analytic horizontal overlap under
nonzero winding, embedded-face lookup (pack first,
then Latin/CJK/Arabic/Hebrew subsets), font-pack
install/status/generation, boot font-pack paths,
and the use_vector atlas/vector choice. Hinting is
ignored; CFF2/variable and colour fonts are not
parsed; Type2 seac is skipped; TTC uses the first
face only.

## Provenance

- Source: `kernel/src/common/drivers/vesa/ttf.rs`
  in LenaOS (`~/workspace/lenaos-bugfix`), kept in
  step both sides round 32. GUID
  `5e967284-b37a-51a5-842b-be69b3e3b871` in both
  file headers.
- Deviations: D1 `alloc::` → `std::`. D2 host edges
  (font_data subsets, `image::unzlib`, boot disk,
  `spin::Mutex`) → `host` boundary block with
  empty/erroring/None stubs. D3 embedded/pack
  caches hold `Box<[u8]>` and clone on lookup
  instead of leaking `&'static` slices; LenaOS
  keeps the leak + parsed-face cache. D4 contract
  clauses (is_cff, float bound helpers). D6
  `b64_decode` widened to `pub` for the tests. No
  `#[total]` (allocates).

## Limits kept (pinned in tests)

- TTC first face only; CFF ignored when glyf+loca
  are present; CFF2/empty CharStrings rejected;
  Type2 unknown operators clear the stack, seac
  ends the glyph, out-of-range subrs are no-ops;
  FDSelect unknown format is FD 0, FD indices clamp.
- Duplicate table tags last-wins; cmap 12 preferred
  over 4, last subtable of a format wins; .notdef
  (gid 0) never renders; composite nesting caps at
  4 levels; raster over the 512px cap empties the
  bitmap but keeps left/top.
- b64_decode ignores padding/invalid bytes, output
  capped at 16 MiB. Pack install caps at 64 MiB,
  generation bumps only on success; replacing a
  pack drops the old one here (leaks in LenaOS).
- Deterministic output; truncation/flip sweep and
  seeded mutated-font runs show no panics — not a
  no-panic claim for arbitrary tables until proved.

## Proof risks (honest list for the VM attempt)

- Float-heavy core (rasterise, Type2 curves):
  NotNan/cast goals are the expected first-attempt
  failures, as with transformer/dequant; operands
  are bounded by construction here (coords from
  integers, px sanitised, stack operands bounded),
  which is the tts/touch pattern that proved.
- Recursion (`outline` depth ≤ 4, Type2 `exec`
  depth ≤ 10, ops ≤ 200,000), closures, `sort_by`
  with `partial_cmp`, slice-pattern matches on
  table tags, and `String::parse::<f32>` in DICT
  real numbers are all first uses in this component.
- No `proofs/Invariants.antt` yet: counted loops
  are in the code, but if the tactic asks for loop
  invariant records they will need writing per
  function (complete records, touch pattern).
- `#[unconfined]` covers the embedded/pack/host
  section only; if the proved target instead wants
  the real image sibling linked, the host `unzlib`
  stub is the one place to swap.

## Files

- `src/lib.rt` — translation + round 32 fixes.
- `specs/Lib.antt` — fin_le float vocabulary.
- `proofs/Lib.antt` — default tactic stub.
- `tests/differential.rs` — 20 checks; strip recipe
  in its header. Generated `tests/lib.rs` deleted
  after each run.
