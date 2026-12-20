# image — PNG/JPEG/GIF/WebP(VP8L+VP8)/SVG decoder + DEFLATE bodies

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header; the cyclic
image/vp8 siblings built as modules): 51/51 passed 20 Dec 2026,
re-run in slice 8 with the lossy check re-pinned to real
decoding after the D3 stub was deleted, with `~/.cargo/bin/rustc --edition
2021 -O`, on hand-built PNGs (stored-block zlib builder, all
five filters, palette/tRNS/grey+alpha/2-bit), embedded
Pillow-generated PNG/JPEG (baseline, grey, progressive)/GIF/
WebP fixtures, Python zlib/gzip bodies, SVG text cases, and a
truncation/byte-flip sweep; a webm sanity re-run passed 14/14.
The preflight checker (`tools/preflight/preflight.py vp8 image`)
passes clean (2 clauses, 0 errors/warnings) — a contract-layer
lint, not proof. That proves the translated bodies behave as
the vectors expect — including the finding pins below; it
proves nothing about the Rattle contracts.

**Lossy WebP is real (slice 8).** image.rs and vp8.rs are
cyclic; slice 7 landed image first with a small marked D3 stub
for `decode_vp8`/`decode_alpha` erroring by name, and slice 8
landed components/vp8 and deleted the stub. VP8 stills,
ALPH + VP8 and animated lossy frames now decode through the
real sibling, as VP8L lossless (stills and animated frames)
always did. Checksums are uneven:
PNG chunk CRCs and the zlib Adler-32 are not verified, the
gzip CRC is (multi-member gzip concatenates, trailing junk
errors); trailing garbage after PNG IEND is ignored and
PNG/JPEG/GIF missing a final trailer byte still decode, while
a truncated WebP chunk errors by size. `format_name` does not
know SVG ("unknown", inherited by `describe`) though `decode`
accepts it. The GIF canvas comes from the frames, not the
logical screen (header width 0 still decodes at frame size;
0–1cs delays clamp to 100 ms). SVG text/paths are not rendered
(documented subset); missing/percentage dimensions give the
concrete 300×150 default as intrinsic size, zero width is kept
as intrinsic 0 with no ratio, negative width is absent, em/in
units convert, oversized dimensions error. 16-bit PNG samples
scale by the high byte. Fixing any of this is a LenaOS source
change for Jeff to commission; the translation is verbatim.

DEFLATE inflate plus zlib/gzip/HTTP-deflate body decoding;
PNG colour types 0/2/3/4/6, bit depths 1/2/4/8/16, all five
filters, Adam7, PLTE + tRNS; baseline/extended/progressive
JPEG (Huffman DCT, grey and YCbCr, sampling to 4×4, restart
markers, spectral selection and successive approximation);
GIF87a/89a (LZW, interlace, transparency, disposal, NETSCAPE
loop, animation compositing); WebP container (VP8X/ALPH/ANIM/
ANMF) with VP8L lossless and VP8 lossy (via the vp8
sibling); bounded SVG rasteriser
(rect/circle/ellipse/line/polyline/polygon, intrinsic
size/ratio rules). Pixels are 0xAARRGGBB u32s. Caps: each
dimension ≤ 4096, ≤ 1,048,576 pixels; animations ≤ 128 frames
/ 4M composited pixels, truncated to fit.

Browser tranche 4c slice 7 (20 Dec 2026), image.rs alone with
the small D3 vp8 stub; stub deleted in slice 8 (vp8). A Rattle userspace library for LenaOS
in userspace within Unix/Linux (Hurd-style); no syscalls, no
I/O.

## Provenance

- Source: `kernel/src/common/browser/image.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  3,592 lines, md5 `d6cd65ce2472eb2632c1c2a7f800a1e3`
  (inventory figure 3,592 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 3,555 of
  the 3,565 body lines (28–3592) are byte-verbatim in
  `src/lib.rt`, the other 10 documented non-verbatim
  (4 D1, 3 D2, 1 D4, 2 D6).
  (Slice 7 appended a D3 stub module; slice 8 deleted it.)
  The module doc (1–27) is summarised in the header.
- Deviations: D1 `alloc::` → `std::` on the three imports and
  the `describe` format line. D2 `super::vp8` →
  `crate::vp8` at the three call sites (the real sibling since
  slice 8). D3 the slice-7 stub module, deleted in slice 8. D4 an `ensures` on `is_svg`
  (empty input is not SVG) plus `#[total]`. D6 `check_dims`
  and `decode_vp8l_sized` widened `pub(crate)` → `pub`, the
  surface vp8 imports. (D5 unused.)

## Limits and bugs preserved (honest list)

- Lossy WebP (VP8, ALPH + VP8, animated lossy frames) decodes
  through the real vp8 sibling since slice 8; vp8's own
  findings (starved frames decode on, alpha width-0 panic)
  are pinned in its README/tests.
- PNG CRCs / zlib Adler unverified; gzip CRC verified;
  trailer/trailing tolerance uneven by format (see headline).
- `format_name`/`describe` report SVG as "unknown".
- GIF canvas from frames, not the logical screen; delay clamp.
- SVG subset: no text/paths/gradients, transforms beyond
  translate/scale not rendered; intrinsic-size rules as above.
- Caps fail closed (1024×1024 exactly at the pixel cap
  decodes, 1025×1024 errors). Robustness measured: every
  truncation and single-byte 0x00/0x80/0xff flip of the
  PNG/JPEG/GIF/WebP/zlib/gzip fixtures and an SVG sample ran
  through the public entry points with no panics (a bounded
  sweep is kept in the differential suite).

## Files

- `src/lib.rt` — the translation (3,688 lines; slice 8 deleted
  the D3 stub).
- `tests/differential.rs` — 51 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
