# browser-render — framebuffer and layout-tree painting

**UNVERIFIED — shaped against the round-37 proved-build error
logs (80 errors/1971 goals, then 5 errors/15 goals in
`r37-browser-render-6.log`: i32-cast overflows in `draw_rect`,
`render_box_inner` dashed borders, `render_char`, `blit_image`,
`paint_canvas`, fixed by clamping coordinates/loop bounds to
i32 range and saturating the dash-skip arithmetic — identity
on sane values, clamped iterations past i32::MAX could not
paint anyway), not re-proved (no VM this slice).**
Differential tests against contract-stripped Rust:
**60/60 passed 21 Dec 2026** (45 original + 15 IO-shaping
boundary checks, overflow checks on).
Preflight (`tools/preflight/preflight.py browser-render`):
20 clauses, 0 errors/warnings — contract lint only, not proof.

Round-37 IO shaping (proved patterns from browser-session /
css / graphics, no clause weakened — the single
`Framebuffer::new` ensures is kept): bounded-float/cast
helpers with `specs/Lib.antt` fin_le clauses (identity on sane
finite values; NaN/inf/extremes clamp to ±1e9, int→float
clamps at 2^24, float division by zero saturates
sign-preserving, int div/rem by zero is 0, narrowing u8 casts
mask as the originals did — colour-channel extraction relies
on it), saturating int arithmetic, get/get_mut over indexing,
2^26-pixel allocation caps (over-cap framebuffer/image keeps
dimensions with an empty buffer; rotated-box offscreen over
cap paints unrotated), clip-bounded painting loops, counted
i64 Bresenham `draw_line`, `+Unconditional` closure bounds.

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
- `tests/differential.rs` — 60 checks, strip recipe in header.
- `specs/Lib.antt` — fin_le float contract vocabulary for the helpers.
