# ttf — TrueType/OpenType rasteriser

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 19/19 passed
20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`, on
hand-built glyf and CFF/Type2 fonts (table directory, cmap
4/12, simple/composite outlines, CFF INDEX/DICT/CharStrings,
CID FDArray/FDSelect, TTC), including a 3,000+-run truncation
and single-byte-flip sweep with no panics. The strip recipe
builds the image/vp8 siblings as modules so
`crate::image::unzlib` resolves to the real sibling.
The preflight checker (`tools/preflight/preflight.py ttf`)
passes clean for this component (1 clause, 0 errors/warnings) —
a contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding
pins below; it proves nothing about the Rattle contracts.

**Headline findings: parse trusts the table directory, and
composite scale is skipped, not applied.** There is no sfnt
version/magic check (a `JUNK` version parses and renders), a
table at offset 0 counts as missing, duplicate tags are
last-wins, and missing maxp/hhea are not rejected —
num_glyphs is then read at offset 4 (the table count) and
num_h from table-record bytes. A half-scale composite
component renders full-size (scale bytes are skipped over;
x/y and 2x2 likewise), point-matching arguments are a zero
offset, and nesting caps at 4 composite levels. Also pinned:
cmap 12 preferred over 4 and last subtable wins; .notdef
(gid 0) never renders but a gid past num_glyphs still
has_glyph/advances (hmtx-clamped) with an empty bitmap;
unitsPerEm 0 gives inf advance, negative px mirrors and
renders, NaN px gives a 1×1 transparent bitmap at
(i32::MAX, i32::MAX), and over the 512px raster cap the
bitmap empties but left/top stay set; CFF is ignored when
glyf+loca are present, Type2 unknown operators clear the
stack, seac ends the glyph, unknown FDSelect format is FD 0
and FD indices clamp; b64_decode ignores padding/invalid
bytes. Fixing any of this is a LenaOS source change for Jeff
to commission; the translation is verbatim.

TrueType/OpenType parsing and rasterisation for both outline
flavours — glyf (quadratic, simple and composite) and
CFF/Type2 (cubic, incl. CID-keyed FDArray/FDSelect) — cmap
formats 4 and 12, hmtx advances, adaptive quadratic
flattening, scanline coverage with 4× vertical supersampling
and analytic horizontal overlap under nonzero winding,
embedded-face lookup (pack first, then Latin/CJK/Arabic/
Hebrew subsets), font-pack install/status/generation, boot
font-pack paths, and the use_vector atlas/vector choice.
Hinting is ignored; CFF2/variable and colour fonts are not
parsed; Type2 seac is skipped; TTC uses the first face only
(source-documented).

Tranche 4d slice 4 (20 Dec 2026), ttf.rs alone whole as its own
component — tranche 4d (other pure engines), after
sbc/pcm/hid-report, bidi/tts and mp3. A Rattle userspace library
for LenaOS in userspace within Unix/Linux (Hurd-style); no
syscalls, no I/O in the component itself.

## Provenance

- Source: `kernel/src/common/drivers/vesa/ttf.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,277 lines, md5 `77acdca2f53ae717267769c01d89fa4f`
  (inventory figure 1,277 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,232 of
  the 1,244 body lines (34–1,277) are byte-verbatim in
  `src/lib.rt`, the other 12 documented non-verbatim
  (5 D1, 5 D2, 1 D4, 1 D6), plus the appended D2/D3 boundary
  block. The module doc (1–32) is summarised in the header.
- Deviations: D1 `alloc::` → `std::` (Vec import, `alloc::vec!`,
  `alloc::string::String`, two `alloc::boxed::Box::leak`).
  D2 boundaries: `use super::font_data;` and `use spin::Mutex;`
  become comments pointing at the boundary block;
  `crate::browser::image::unzlib` → `crate::image::unzlib`
  (real image sibling); `crate::fs::boot_disk::read_file` →
  local `boot_disk::read_file`; `crate::println!` → `println!`.
  D3 stub boundary block appended: `font_data` carries empty
  LATIN/CJK/ARABIC/HEBREW base64 strings — the generated
  `font_data.rs` subsets (2,361 lines, md5
  `66ae62ad8d95e5f6be73aeca849511ba` in the snapshot) are not
  duplicated, so embedded faces decode to nothing and
  `embedded_*`/`use_vector` answer only from an installed
  pack until the linking server supplies the real data (a
  decision for Jeff); `boot_disk::read_file` returns `None`
  for every path, so `load_font_pack_from_disk` finds nothing
  until the server supplies boot-disk bytes
  (`install_font_pack` itself is real); the `spin::Mutex`
  replacement is a thin wrapper over `std::sync::Mutex` with
  spin's `lock()` shape (poison recovered), so every lock
  site is verbatim. `unzlib` is not stubbed. D4 an `ensures`
  on `is_cff` (empty input is not CFF); no `#[total]` —
  parsing/rasterising allocate and crafted tables are not
  plainly non-panicking. D6 `b64_decode` widened to `pub` for
  the tests. (D5 unused: nothing duplicated.)

## Limits and bugs preserved (honest list)

- No magic check; offset-0 table = missing; duplicates
  last-wins; missing maxp/hhea read header/record bytes.
- Composite scale skipped, not applied; point-matching is
  zero offset; 4 composite levels max.
- gid past num_glyphs has/advances with empty bitmap;
  .notdef unreachable; units 0 → inf advance; negative px
  mirrors; NaN px → 1×1 at (i32::MAX, i32::MAX); over-512
  raster empties but keeps left/top.
- CFF ignored if glyf+loca present; CFF2/empty CharStrings
  rejected; Type2 unknown op clears stack, seac ends glyph;
  FDSelect unknown format → FD 0, FD index clamps.
- Pack install leaks (replacement leaks the old pack too),
  generation bumps only on success; boot-disk load stops at
  the first file found even if rejected (source behaviour,
  untestable under the D3 stub).
- Deterministic output; truncation/flip sweep (3,000+ runs)
  with no panics — not a no-panic claim for arbitrary tables.

## Files

- `src/lib.rt` — the translation (1,484 lines).
- `tests/differential.rs` — 19 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
