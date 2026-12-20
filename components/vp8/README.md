# vp8 — VP8 key/inter frame decoder + WebP ALPH alpha

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header; the cyclic
image/vp8 siblings built as modules): 26/26 passed 20 Dec 2026
with `~/.cargo/bin/rustc --edition 2021 -O`, on embedded
Pillow/libwebp lossy WebP fixtures (gradient, solid, odd size,
ALPH alpha, animated), an ffmpeg/libvpx 64×48 key+inter stream,
and error/finding cases; the image suite re-ran 51/51 with its
lossy check re-pinned from the deleted D3 stub to real decoding.
The preflight checker (`tools/preflight/preflight.py vp8 image`)
passes clean (2 clauses, 0 errors/warnings) — a contract-layer
lint, not proof. That proves the translated bodies behave as
the vectors expect — including the finding pins below; it
proves nothing about the Rattle contracts.

**Headline: lossy WebP is real.** Landing vp8 deletes image's
D3 stub (slice 7): VP8 stills, ALPH + VP8 and animated lossy
frames decode through this component, as VP8L always did.
Measured correctness: libwebp fixtures decode byte-exact at
sampled pixels, and the libvpx key+inter stream is byte-exact
against libvpx's YUV planes through the same libwebp
fancy-upsampling conversion (all 6 frames, every pixel).
Findings, pinned not fixed: **starved/corrupt frames decode on
with no error flag** (the boolean decoder reads zeroes past the
buffer end — a key frame truncated to its 10-byte header, a
3-byte inter frame, a huge first-partition size and trailing
junk all decode Ok with garbage pixels; only frame tag, start
code, dimension caps, inter-before-key and the partition-size
table error by name); **version and scale bits are not
validated** (versions 0–7 decode identically, scale bits masked
off); **a resized key frame mid-stream is accepted** and a
following old-size inter frame decodes at the new dimensions;
**decode_alpha width 0, height > 1, horizontal filter panics**
(other filters return empty; raw trailing bytes and header high
bits ignored, 0×0 Ok, compression 2/3 error by name). Fixing
any of this is a LenaOS source change for Jeff to commission;
the translation is verbatim.

VP8 (RFC 6386): boolean entropy decoder, segmentation /
loop-filter / quantiser header, per-macroblock intra prediction
(16×16 and 4×4 B_PRED), inter prediction against last / golden /
altref references (nearest / near / zero / new / split motion
vectors, sign bias, sixtap or bilinear sub-pixel interpolation
by bitstream version), DCT coefficient tokens in 1/2/4/8 token
partitions, dequantisation, inverse WHT (Y2) + inverse DCT,
normal/simple loop filter, YUV 4:2:0 to RGB with libwebp-style
fancy chroma upsampling; stateful `Vp8Decoder` for streams
(invisible/altref frames reported via `show_frame`),
`decode_vp8` for a single key frame, `decode_alpha` for the
WebP ALPH chunk (raw or VP8L, four filters). Caps match image:
each dimension ≤ 4096, ≤ 1,048,576 pixels.

Browser tranche 4c slice 8 (20 Dec 2026), vp8.rs alone,
removing image's D3 stub. A Rattle userspace library for LenaOS
in userspace within Unix/Linux (Hurd-style); no syscalls, no
I/O.

## Provenance

- Source: `kernel/src/common/browser/vp8.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  2,348 lines, md5 `0e8188cbb3e1e45f48779d682156e31b`
  (inventory figure 2,348 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 2,315 of
  the 2,319 body lines (30–2348) are byte-verbatim in
  `src/lib.rt`, the other 4 documented non-verbatim
  (2 D1, 1 D2, 1 D4). The module doc (1–29) is summarised in
  the header.
- Deviations: D1 `alloc::` → `std::` on the two imports. D2
  `super::image` → `crate::image` on the one import line
  (check_dims / decode_vp8l_sized / Image, widened pub as
  image's D6 in slice 7); image and vp8 are cyclic exactly as
  in the source. D4 an `ensures` on `clamp128` (result in
  −128..=127) plus `#[total]`. (D3/D5/D6 unused: no stub is
  carried — this slice deletes image's D3 stub.)

## Limits and bugs preserved (honest list)

- Starved/corrupt frames decode on with no error flag (see
  headline); concealment, not rejection.
- Version/scale bits unvalidated; resized key frame plus
  old-size inter frame decodes at the new dimensions.
- `decode_alpha` width-0 horizontal-filter panic; raw trailing
  bytes and header high bits ignored.
- Caps fail closed via image's `check_dims` (4096×48 decodes,
  1024×1025 and 16383×16383 error). Robustness measured: every
  truncation and single-byte 0x00/0x80/0xff flip of a key frame
  and of an inter frame after its key frame ran with no panics
  (a bounded sweep is kept in the differential suite).

## Files

- `src/lib.rt` — the translation (2,437 lines).
- `tests/differential.rs` — 26 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
