# pdf — PDF viewer core (text extraction + page rasteriser)

**UNVERIFIED — round 35 attempt 4 fix (21 Dec 2026),
not yet recompiled or proved with Rattle.** Attempt 3's
VM proved build (`/tmp/r35logs/pdf-c.log`) was down to
8 errors, all addressed here, pdf only, no VM, no
clause weakened: `◌*◌` was not imported in
`proofs/Invariants.antt` (the `k_hex_pair`/`k_hex`
counter bounds); `render_page`'s font-refs for-each
destructuring loop had no `loop-name` record field —
it is now a counted `idx_font_ref` index loop with its
counter bound, like every other loop in the record;
`selftest_check` does `println!` IO and is now
`#[unconfined]` (its only caller, `selftest`, already
was); and 6 tactic goals in 4 functions, all the same
shape — the prover cannot relate a re-read byte to the
check on the first read, nor see through
`is_ascii_digit`/`RangeInclusive::contains`/`clamp`
specs. `dict_length`, `decode_literal` and
`read_literal_string` now bind each digit/octal byte
once and guard it with explicit `>= b'0'`/`<= b'9'`
(or `b'7'`) comparisons on that same binding before
subtracting `b'0'`; `render_text_page` floors its
division denominator explicitly (`char_w` is 7 when
the raw product is below 7 — unreachable, scale is
clamped 1..=8 so the product is 7..=56) instead of
relying on `clamp`'s opaque spec for non-zero.
Semantics unchanged on every reachable input;
differential re-run 21 Dec 2026: **49/49 passed**
(overflow-checks on, 3,480-run sweep 0 panics),
preflight pdf: 9 clauses, 0 errors, 0 warnings.
Attempt 2
VM proved build failed with 53 functions carrying
tactic goals (447 goals in `/tmp/r35logs/pdf-b.log`:
overflow_add/mul/sub, slice/index `fits`, exact-
conversion cast `Defined`/`FitsUnsigned`, float
`NotNan`, and closure-precondition goals in
`find`/split/filter_map/find_map/selftest-px/
color_rgb). Attempt 3 applies the proved patterns
from tts/ttf/pcm/imdct/graphics, pdf only, no VM:

- **Counted loops + invariants**: every `while` is a
  counted `for` with a unique counter name and a
  bound the body plainly advances through;
  `proofs/Invariants.antt` carries complete counter-
  bound records for the counted-loop functions
  (for-each/i32-range functions — interpret, fill,
  stroke, draw_text, draw_image, selftest, parse —
  carry no record; their goals close by the
  saturating/get/mask/float-helper forms below).
- **Saturating + get()**: counters, offsets, stats
  and geometry saturate; all slice/index access goes
  through `get()`/`get_mut()` (`slice_range`/
  `slice_from`/`byte_at`), `windows(2)` became
  counted index loops.
- **Mask casts**: narrowing int casts mask first
  (`& 0xff`, `& 0xffff_ffff`, `& 0x7fff_ffff`);
  float->int reads the IEEE bits (`trunc_i64`, tts
  form — exact-conversion goals are false for
  fractional values); int->float splits into exact
  12-bit halves (`u32_f32`/`i32_f32`, pcm form) or
  clamps below 2^24 (`small_f32`).
- **Float helpers**: all float arithmetic goes
  through `fadd`/`fsub`/`fmul`/`fdiv`/`fneg` —
  bound-guarded single operations with
  `specs/Lib.antt` `fin_le` ensures (tts/ttf idiom).
  The input bound is 10^36, not tighter: the first
  cut at 10^18 broke huge-coordinate cancellation
  (`-1e30 + 2e30` in a rect, caught by the
  differential, now pinned); overflow of an
  operation is ±inf, clamped by `bound_f32` to the
  result bound, and finite inputs (non-zero
  denominator) never make NaN. `fdiv` by zero maps
  to the bound the old ±inf clamped to downstream.
- **Closures -> fns**: `find`, split/filter/all
  predicates (char cast masked in `is_delim_char`),
  cmap code/dst_units, tokeniser push, interpret
  nums/cubic (`cubic_point`), selftest check/px,
  colour channel, operand searches, append_stream,
  sort comparators — all named fns, no closures left.
- **Unconfined**: `render_text_page` and
  `render_page_to_framebuffer` join `parse`/
  `selftest` as `#[unconfined]` host edges.

No clause weakened: the single existing `find`
ensures is unchanged, helper bound clauses are
additions. Semantics mirror the LenaOS source on
every reachable input (caps far past the round-35
clamps; LenaOS untouched this attempt). The
differential tests have been run against the
contract-stripped Rust (recipe in the test header):
**49/49 passed** 21 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O
-C overflow-checks=on`, including the 3,480-run
truncation/single-byte-flip sweep over `render_page`
with **zero panics**, 3,000 seeded-random mutations
and 1,000 token-soup contents, also zero panics, and
the new attempt-3 cubic/huge-cancel/cmyk identity
check. Preflight (`tools/preflight/preflight.py
pdf`): 9 clauses, 0 errors, 0 warnings. That is a
contract-layer lint plus stripped-Rust behaviour —
it proves nothing about the Rattle contracts.
Expected remaining risks: invariant field shapes
for local String/&str lengths, `bound_f32` requires
on literal bounds, and iterator (split/chars/lines)
loop forms in the no-record functions.

## Round 35 fixes (both sides, LenaOS + Rattle)

Audit bugs fixed, each pinned in the differential
and/or host test:

- **Panics**: inline-image unterminated array value
  and ID-at-EOF walked past the content end; lone
  `[` sliced `[1..0]`; `stream` at EOF sliced past
  the end. All bounds-checked now.
- **Recursion**: nested content arrays recursed
  uncapped (50,000 deep aborted); depth cap 16 with
  a shared 200k token budget across nesting.
- **/Length**: ignored everywhere — `endstream`
  inside data truncated streams and trailing CR/LF
  data bytes were stripped. A valid direct integer
  `/Length` is now authoritative (indirect refs and
  past-EOF lengths fall back to the `endstream`
  search, stripping exactly one separator EOL);
  inline `/L` is checked finite/integral/in-range
  (1e999 previously became `usize::MAX` and the
  slice addition overflowed).
- **ToUnicode/CMap**: bfrange destination overflow
  (`dst + offset` near u32::MAX), array destinations
  read as contiguous ranges (`[<0041> <005A> <0043>]`
  mapped A,B,C — now A,Z,C), invalid/oversized hex
  silently became code 0, odd-length destinations
  shifted UTF-16 alignment, lone surrogates emitted
  replacement chars. Rewritten tokeniser; ranges
  capped at 4096 codes, map at 65,536 entries,
  last-unit increment checked.
- **PNG predictor**: Columns/Colors/BPC dict values
  overflowed the `row_bytes` product and could
  demand huge allocations from tiny streams.
  Checked arithmetic, bounded geometry,
  present-but-invalid values reject the image.
- **Raster**: `render_page` took caller dimensions
  unchecked (u32::MAX x u32::MAX overflowed
  width*height); capped at 8192/side and 8,388,608
  pixels. Framebuffer centring underflowed on a
  0-size framebuffer; saturating now. MediaBox
  NaN/inf/extreme coordinates reject the array and
  fall back to 612x792 instead of collapsing an
  axis / NaN-ing the CTM.
- **DoS budgets**: q cloned the whole clip mask per
  push uncapped (cap 64, excess counted and matched
  by Q); path points capped at 32,768; fill spans
  clamped to the raster with edge-row + area work
  charged; stroke segments endpoint-clamped and
  viewport-clipped before stepping (a segment to
  1e30/inf looped billions of times); text runs,
  image decode/paint, operators (200k), interpreted
  bytes (16 MiB) and painting work (64M units) all
  budgeted across form-XObject recursion, so form
  branching (100 self-Do's at depth 4) is bounded.
- **Aggregate memory**: retained decoded streams
  capped at 32 MiB total (was 4096 objects x 4 MiB
  inflated each; pinned at 7 vs 8 junk 4 MiB
  streams), page content capped at 8 MiB with
  contents refs capped at 1024 (repetition), one
  string can no longer blow through the 256 KiB
  MAX_TEXT cap (enforced in the literal decoder,
  hex scan and every append).
- **Contents array** rendered only its first stream
  (R tokens filtered before chunking numbers in
  threes); refs now parsed as `id gen R` triples.
- **Substring matching**: filter detection was
  substring-based (`/FilterX /FlateDecode` and
  `/Info (FlateDecode)` counted as FlateDecode, any
  dict containing "Filter" dropped its stream);
  exact key/name matching with PDF-delimiter token
  ends throughout (`/PageX` no longer counts as a
  page in `count_pages`, `/Subtype /ImageX` is not
  an image, `truex` is not `true`).
- **Non-finite numbers**: NaN/inf/1e999 rejected at
  the content tokeniser (unsupported operator) and
  in dict numbers/arrays (whole array rejected, so
  indices never shift); matrix concatenation that
  overflows to inf keeps the old CTM; colour/text/
  geometry arithmetic clamps finite.

Contracts: the single existing `find` ensures
(empty needle is never found) is retained and
enforced by the body's first check; no clause was
weakened and no new clause added — candidate
clauses were rejected with counterexamples:
`render_page` width <= max_w is false at max_w=0
(width is 1); `count_pages` <= rendered pages is
false (it counts `/Type /Page` tokens anywhere in
the raw bytes, including inside content streams,
while render walks objects); extracted-text length
<= 256 KiB is now enforced in the body and pinned
by test, but no AnTT String-length vocabulary is
established in this component, so it is not claimed
as a contract.

Boundary method (Jeff): limit-1/limit/limit+1 at
array depth 16/17, q stack 64/65, contents refs
1024/1025, raster pixels 8,388,608, CMap range
4095/4096 (hi-lo), image dimension 4096/4097,
aggregate streams 7/8 x 4 MiB, MediaBox coordinate
1,000,000/1,000,001; seeded-random mutation and
token soup; type extremes (u32::MAX raster request,
1e30 coordinates, 1e999 lengths).

PDF parsing and rasterisation: cross-reference sanity check
with an object-scan parser (xref offsets from untrusted files
are never trusted for slicing), FlateDecode stream decoding
via the image sibling's inflate, text extraction
(Tj/TJ/`'`/`"`), and page rasterisation — paths, fills,
strokes and clipping, gray/RGB/CMYK colour, text with Base-14
classification, WinAnsi and ToUnicode mapping and widths,
image XObjects (raw/Flate with PNG predictors, DCTDecode
JPEG, 1-bit masks, inline images) and form XObjects, plus
the framebuffer text/vector entry points and the in-source
selftest. Source-documented limits: no Type3/embedded-font
glyph rendering (text uses the desktop bitmap font, bold =
double-strike, oblique = shear), no transparency groups/soft
masks (alpha ignored), no shadings/patterns, no encryption,
page order is file order (Kids tree not walked), text
rotation beyond Tm translation/scale is approximated. Bounds
stated in the source: file <= 16 MiB, objects <= 4096, one
stream inflated <= 4 MiB, retained decoded streams
<= 32 MiB, page content <= 8 MiB, extracted text
<= 256 KiB, raster <= 8192/side and <= 8,388,608 pixels.

Tranche 4d slice 5 (20 Dec 2026), pdf.rs alone whole as its
own component; round 35 fixes merged back to LenaOS
`kernel/src/common/platform/pdf.rs` and this
translation in step. A Rattle userspace library for LenaOS
in userspace within Unix/Linux (Hurd-style); no syscalls, no
I/O in the component itself.

## Provenance

- Source: `kernel/src/common/platform/pdf.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  2,348 lines, md5 `07a02e1324bd4608a632722daf4419f3`
  (inventory figure 2,348 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 2,300 of
  the 2,334 body lines (15–2,348) were byte-verbatim in
  `src/lib.rt` at conversion, the other 34 documented
  non-verbatim (13 D1, 17 D2, 1 D4, 3 D6), plus the
  appended D2/D3 boundary block. Round 35 (21 Dec 2026)
  edited the LenaOS source and re-synced this
  translation mechanically (same D1/D2/D4/D6 transforms,
  header and boundary block preserved), so the two
  bodies remain in step modulo those deviations.
- Deviations: D1 `alloc::` → `std::` (format/String/Vec
  imports, ten `alloc::format!`/`alloc::vec!` sites). D2
  boundaries: `use crate::println;` becomes a comment (std
  `println!`, host logging edge);
  `crate::browser::image::{unzlib,inflate,decode_jpeg}` →
  `crate::image::…` (real image sibling);
  `crate::ai::math::sqrt_f32` → `crate::ai_math::sqrt_f32`
  (real ai-math sibling);
  `crate::drivers::vesa::{driver,get_char_bitmap,prop_advance}`
  and `super::{text_scale,high_contrast}` → `host::…` pointing
  at the boundary block. D3 stub boundary block appended:
  `host::driver()` is an uninitialised framebuffer
  (`is_initialized()` false, info 0×0, drawing methods no-ops),
  so `render_text_page` draws 0 lines and
  `render_page_to_framebuffer` returns
  `Err("pdf: framebuffer not initialized")` until the linking
  display server supplies a real framebuffer;
  `host::get_char_bitmap` returns an empty 8×8 bitmap for
  every character — the desktop glyph table lives in the
  unconverted VESA driver and is not duplicated — so rendered
  text runs advance and count in the stats but paint no ink,
  and the in-source selftest reports 10/11 under this stub
  (only "pdf text rendered" fails); `host::prop_advance`
  keeps the source's blank-glyph cell (space 3, else 8);
  `host::text_scale` is 1 and `host::high_contrast` is false.
  `unzlib`/`inflate`/`decode_jpeg`/`sqrt_f32` are not stubbed.
  D4 an `ensures` on `find` (empty needle is never found); no
  `#[total]` — parsing/rendering allocate and crafted input
  is not plainly non-panicking. D6 `count_pages`,
  `parse_cmap` and `winansi_char` widened to `pub` for the
  tests. (D5 unused: nothing duplicated.)

## Limits and bugs preserved (honest list)

Round 35 fixed the panic/DoS/correctness list above;
what remains is approximation, not unbounded work:

- Duplicate object ids first-wins; page order is file
  order (Kids tree not walked); xref logged, never
  used for parsing; `count_pages` counts exact
  `/Type /Page` tokens in raw bytes (a token inside a
  content stream still counts); version is bytes
  5..8 whatever they are; object cap 4096.
- Stream `/Length` honoured when a valid direct
  integer; indirect lengths fall back to `endstream`
  search (data containing that word then truncates);
  unsupported filters drop streams silently (counted
  unsupported in render stats); multiple filters
  unsupported.
- Extraction: no `BT` needed, comment text counted,
  every `Td` breaks a line, TJ kern <= -250 is a
  word gap, hex strings and escapes as pinned.
- Rendering: `sc`/`scn` by arity with `cs` ignored,
  stroke brush clamped 1-15px, dash/cap/join
  ignored, alpha/`gs` ignored, Tm rotation/scale
  ignored beyond translation, form XObjects use page
  resources and ignore BBox, recursion caps at
  depth 4; painting/operator/byte budgets truncate
  pathological pages (counted unsupported) rather
  than painting forever; huge-coordinate stroke
  geometry is approximate after endpoint clamping.
- Images: Indexed read as RGB, ICCBased/default 3
  components, 2/4/16 bpc unsupported, TIFF predictor
  ignored, Decode array honoured only as 1-bit
  invert, width/height capped 4096 and 1,048,576
  pixels.
- Fonts: Base-14 classification by name substring
  (bold/italic/oblique/courier/cid), widths default
  500/600, WinAnsi undefined slots are spaces;
  ToUnicode ranges over 4096 codes dropped whole.
- MediaBox: CropBox preferred, degenerate box renders
  at max size, invalid/extreme box falls back to
  612x792, 0x0 request is 1x1.
- Deterministic output; boundary effects (no ink, no
  framebuffer) are the D3 stub, not source behaviour.

## Files

- `src/lib.rt` — the translation (4,735 lines).
- `specs/Lib.antt` — fin_le float vocabulary (attempt 3).
- `proofs/Invariants.antt` — counted-loop counter bounds.
- `tests/differential.rs` — 49 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
- Host regression: `lenaos-bugfix/tests/
  rattle_round35_pdf_host_test.rs` — 17 checks.
