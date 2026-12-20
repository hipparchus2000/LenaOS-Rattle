# browser-render — framebuffer and layout-tree painting

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **45/45 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py browser-render`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/browser/render.rs`, 4895 lines, md5
`fe4b453c8e7ca42596a355516cf1fe05`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
Leading module doc (15 lines) summarised here/in the
lib.rt header, not carried. 4803 of 4880 body lines
byte-verbatim; deviations D1 alloc→std, D2
crate/super/spin/lazy_static→host boundaries, D3 appended
host block (trimmed duplicated-from layout types (only fields/methods render reads), css LengthCtx with simplified eval_length (plain px/%/em/rem/vw/vh/pt/bare; calc/min/max/clamp are the css component's job), js CanvasOp, image Image, video control constants, vesa glyph/bidi/ttf boundaries returning no AA/vector glyphs, spin mutex, and BrowserError duplicated with the real browser/mod.rs variants/discriminants),
D4 ensures on Framebuffer::new (width == width).

## Findings pinned, not fixed

- Zero-height `draw_rect` paints row y-1; blend alpha >255 saturates opaque; transparent/alpha-0 blends are no-ops; translucent destination source-over preserves alpha.
- `RenderContext::init_framebuffer` second call updates viewport but keeps the old framebuffer size (mismatch until caller clears it, as set_viewport does).
- Body background propagates to canvas; display:none and opacity-0 subtrees are skipped; visibility-hidden element's own paint is skipped but children still paint; z-index paints above later siblings.
- `render`/`render_focus` return Ok on all tested paths; BrowserError is effectively dead in this file.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 45 checks, strip recipe in header.
