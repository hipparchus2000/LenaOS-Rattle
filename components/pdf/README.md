# pdf — PDF viewer core (text extraction + page rasteriser)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 32/32 passed
20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`, on
hand-built PDFs (object-scan documents, content streams,
image/form XObjects, inline images, a stored-block zlib
stream), including a 3,480-run truncation/single-byte-flip
sweep over `render_page` whose only panics are the three
inline-image cases pinned below. The strip recipe builds the
image/vp8 and ai-math siblings as modules so
`crate::image::unzlib`/`inflate`/`decode_jpeg` and
`crate::ai_math::sqrt_f32` resolve to the real siblings.
The preflight checker (`tools/preflight/preflight.py pdf`)
passes clean for this component (1 clause, 0 errors/warnings) —
a contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding
pins below; it proves nothing about the Rattle contracts.

**Headline findings: a Contents array renders only its first
stream, and crafted input can panic despite the module doc's
"never panics".** The array-of-refs path chunks the numeric
tokens in threes expecting "id gen R" triples, but the `R`
tokens are filtered out before chunking, so `[2 0 R 3 0 R]`
becomes chunks `[2,0,3]` and `[0]` — object 2 renders, object
3 never does. An unterminated array value in an inline-image
dictionary (`BI /W [1 ID …` with no `]`) walks the reader one
byte past the end of the content and panics on the next slice;
deeply nested content arrays recurse in the tokeniser with no
depth cap (1,000 deep is fine, 50,000 aborts the stripped-Rust
process with a stack overflow). Also pinned: the xref is
logged, never used for parsing (object scan only, bogus
`startxref` still parses); `count_pages` is a substring count
(`/Type /PageX` counts as a page, `render_page` disagrees and
finds no page); stream `/Length` is ignored everywhere —
`endstream` search truncates a stream whose data contains that
word, and trailing CR/LF bytes are stripped from raw data (an
image whose last byte is `\n` fails to decode); duplicate
object ids are first-wins; text extraction needs no `BT`,
counts comment text as shown text, breaks a line on every
`Td` however horizontal, and uses TJ kern ≤ −250 as the
word-gap threshold; unsupported and lookalike filters
(`/FilterX`) silently drop streams; `sc`/`scn` colour is
chosen by operand arity with `cs` ignored, NaN colour paints
black, and the stroke brush clamps to 15px however wide the
line; Indexed colour space is read as RGB, 2/4/16
bits-per-component images are unsupported, and TIFF predictor
2 is ignored (PNG predictors ≥10 are undone); a ToUnicode
bfrange array destination is read as a contiguous range
(`[<0041> <005A> <0043>]` maps to A, B, C) and a range of
4096+ codes is dropped whole. Fixing any of this is a LenaOS
source change for Jeff to commission; the translation is
verbatim.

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
stated in the source: file ≤ 16 MiB, objects ≤ 4096, one
stream inflated ≤ 4 MiB, extracted text ≤ 256 KiB.

Tranche 4d slice 5 (20 Dec 2026), pdf.rs alone whole as its
own component — tranche 4d (other pure engines), after
sbc/pcm/hid-report, bidi/tts, mp3 and ttf; this slice
completes tranche 4d. A Rattle userspace library for LenaOS
in userspace within Unix/Linux (Hurd-style); no syscalls, no
I/O in the component itself.

## Provenance

- Source: `kernel/src/common/platform/pdf.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  2,348 lines, md5 `07a02e1324bd4608a632722daf4419f3`
  (inventory figure 2,348 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 2,300 of
  the 2,334 body lines (15–2,348) are byte-verbatim in
  `src/lib.rt`, the other 34 documented non-verbatim
  (13 D1, 17 D2, 1 D4, 3 D6), plus the appended D2/D3 boundary
  block. The module doc (1–13) is summarised in the header.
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

- Contents array renders only its first stream (numeric
  tokens chunked in threes after `R` is filtered out);
  duplicate object ids first-wins; page order is file order.
- Inline-image unterminated array value panics; nested
  content arrays recurse uncapped (50,000 deep aborts).
  The 3,480-run sweep's only panics are the inline-image
  walk (3 cases) — not a no-panic claim for arbitrary input.
- xref logged, never used; `count_pages` substring count
  (`/PageX` counts) disagrees with `render_page`; version is
  bytes 5..8 whatever they are; object cap 4096.
- Stream `/Length` ignored: `endstream` search truncates
  data containing that word, trailing CR/LF stripped from
  raw data; unsupported/lookalike filters drop streams
  silently; FlateDecode is a substring check on the dict.
- Extraction: no `BT` needed, comment text counted, every
  `Td` breaks a line, TJ kern ≤ −250 is a word gap, hex
  strings and escapes as pinned in the tests.
- Rendering: `sc`/`scn` by arity with `cs` ignored, NaN
  colour black, stroke brush clamped 1–15px, dash/cap/join
  ignored, alpha/`gs` ignored, Tm rotation/scale ignored
  beyond translation, form XObjects use page resources and
  ignore BBox, recursion caps at depth 4.
- Images: Indexed read as RGB, ICCBased/default 3
  components, 2/4/16 bpc unsupported, TIFF predictor
  ignored, Decode array honoured only as 1-bit invert,
  width/height capped 4096 and 1,048,576 pixels.
- Fonts: Base-14 classification by name substring
  (bold/italic/oblique/courier/cid), widths default
  500/600, ToUnicode bfrange array read as contiguous,
  4096+ ranges dropped, WinAnsi undefined slots are spaces.
- MediaBox: CropBox preferred, degenerate box renders at
  max size, NaN/inf collapse an axis, 0×0 request is 1×1.
- Deterministic output; boundary effects (no ink, no
  framebuffer) are the D3 stub, not source behaviour.

## Files

- `src/lib.rt` — the translation (2,574 lines).
- `tests/differential.rs` — 32 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
