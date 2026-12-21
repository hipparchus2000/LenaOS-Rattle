# graphics — software canvas, global context, colour utilities

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 72/72
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`,
as one sequential main (the global context is shared, as in
the source; the area-overflow panic is pinned via
`catch_unwind` on a local context; generated tests/lib.rs
deleted, none remain). The preflight checker
(`tools/preflight/preflight.py graphics`) passes clean for
this component (1 clause, 0 errors/warnings) — a contract-layer
lint, not proof. That proves the translated bodies behave as
the vectors expect — including the finding pins below; it
proves nothing about the Rattle contracts.

**Headline findings: the colour packing is red/blue-swapped
against the VESA driver, and the canvas area arithmetic is
u32.** `colors::rgb`/`rgba` pack alpha, blue, green, red and
the constants match that order internally (RED is
`0xFF0000FF`), but the VESA driver's `colors` module — and
the login palette — pack alpha, red, green, blue (vesa RED
is `0xFFFF0000`, which is BLUE here; YELLOW/CYAN likewise
swap). Anything drawn with these colours into a VESA-ordered
buffer comes out red/blue-swapped (pinned: `rgb(255,0,0) ==
RED == 0xFF0000FF`). In the snapshot only `init`/
`set_context`/`print_info` are called from main.rs and the
canvas itself is never presented, so the swap is latent, not
live. `init_buffer` computes `(width * height)` in u32: a
65536×65536 context allocates 0 pixels and `set_pixel` then
panics indexing (pinned); 65537×65536 wraps to a 65,536-pixel
buffer for a 4-billion-pixel canvas. Also pinned:
`Framebuffer`/`FramebufferInfo` are dead types (never
constructed — private fields, no constructor — masks never
read; the raw pointer is a field only, no `unsafe` anywhere
in the file); `blit` copies an uninitialised source's pixels
as 0 over the destination (no transparency, no skip);
`draw_rect` with w or h of 0 still draws the far edge one
pixel outside the nominal rectangle (w=0 draws columns x
and x−1); unknown, non-ASCII and newline characters all draw
as a solid 8×8 block (no line breaking in `draw_text`);
scale 0 draws nothing; `fill_rect` with w = u32::MAX casts
to a negative i32 range and draws nothing; `context()`
clones the whole pixel buffer on every call and
`init()`/`set_context()` silently discard the old canvas;
`get_pixel` before allocation returns 0, indistinguishable
from a black pixel. Fixing any of this is a LenaOS source
change for Jeff to commission; the translation is verbatim.

The drawing policy core: lazy pixel allocation (deferred
until first in-bounds draw, so early boot pays nothing),
clear/set/get pixel with bounds clipping, filled and outline
rectangles, Bresenham line and circle, filled circle via
integer sqrt, blit with negative-offset clipping, 8×8 bitmap
text (printable ASCII table) at integer scale, the global
1024×768 context resized by main.rs to the live mode, and
`print_info` preferring the live VESA framebuffer over the
stale context (TK2-38, verified in test output: 1280×800 /
4000 KB from the stubbed live mode, context fallback
otherwise).

Tranche 5 slice 5 (20 Dec 2026), graphics/mod.rs whole as
its own component, landed alongside login_screen.rs as its
own component in the same job (graphics is the slice's
headline file; the 613-line login_screen was under the
agreed small-file threshold for a second landing) — tranche
5 (desktop + policy, HOST-SHIM, 10 files / 12,649 lines by
inventory), after permissions (slice 1), users (2), setup
(3) and syscall+scheduler (4). A Rattle userspace library
for LenaOS in userspace within Unix/Linux (Hurd-style); the
live framebuffer edge is a boundary, not I/O performed here.

## Provenance

- Source: `kernel/src/common/graphics/mod.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  430 lines, md5 `8c5c14a25f8cec6f2baf3dfdd53914d6`
  (inventory figure re-measured exact at 430 — this file has
  not grown since the inventory). No `unsafe` (grep); none
  added.
- Converted: the whole file. Mechanical extraction; 416 of
  the 426 body lines (5–430) are byte-verbatim in
  `src/lib.rt`, the other 10 documented non-verbatim
  (2 D1, 7 D2, 1 D4), plus the appended D3 boundary block.
  The module doc (1–3) is summarised in the header.
- Deviations: D1 `alloc::` → `std::` (vec::Vec, vec macro).
  D2 boundaries: `use crate::println;` becomes a comment
  (std `println!`, host logging edge); `spin::Mutex` becomes
  `host::spin::Mutex`; the `lazy_static` global becomes a
  plain static over the boundary Mutex (const new, same None
  start); `crate::drivers::vesa` in `print_info` becomes
  `host::drivers::vesa`.
  D3 stub boundary block appended: spin::Mutex over
  std::sync::Mutex; a settable VESA driver stub
  (initialised flag, width/height/size) so `print_info`'s
  TK2-38 live-mode branch and its context fallback both run
  — no drawing reaches it, as none does in the source.
  D4 an `ensures` on `colors::rgb` (alpha byte is 0xFF);
  no `#[total]` — it allocates and locks. (D5 unused:
  nothing duplicated. D6 unused: no visibility widening —
  the font table and `integer_sqrt` are exercised through
  `draw_text`/`fill_circle`.)

## Limits and bugs preserved (honest list)

- Colour packing red/blue-swapped vs the VESA driver and
  login palette (latent: canvas never presented in the
  snapshot); u32 area overflow panics/under-allocates;
  dead `Framebuffer`/`FramebufferInfo` types.
- Blit overwrites with 0 from an uninitialised source;
  zero-size `draw_rect` draws outside the nominal rect;
  unknown/non-ASCII/newline glyphs are solid blocks; no
  text wrapping or line breaking; fixed 8px advance.
- `context()` full-buffer clone per call; `init`/
  `set_context` discard silently; `get_pixel` unallocated
  reads as black. Whole-shape drawing is per-pixel through
  `set_pixel` (bounds check + lazy-init check per pixel).
- Boundary effects (settable VESA info, std Mutex poisoning
  semantics) are the D3 stub, not source behaviour.

## Files

- `src/lib.rt` — the translation (625 lines).
- `tests/differential.rs` — 72 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.

## Round 21 (21 Dec 2026, local, proved-log fix)

Against the round-20 proved log (2 errors: `>>` not in
scope in clauses). colors::rgb/rgba ensures restated as
`result / 16777216 ≡ 255` / `≡ a` — division by 2^24 is
exactly the top byte for a u32, same proposition.
integer_sqrt casts masked (sqrt of an i32 / positive i64 is
already in range; mask states the truncating cast for the
tactic). draw_text invariant drops `.now` on the Vec local.
No clause weakened. Differential re-run (adapted strip):
79/79. Preflight clean. Expected remaining: i64 range-loop
invariant preservation in fill/draw rect and draw_char
(px0/py0 overflow for abstract i64 origins), Bresenham err
bounds, bitmap row cast/shift goals.

## Round 22 (21 Dec 2026, local, proved-log fix)

Against the round-21 log (15 errors). The ℤ-counter
invariants are gone by reshaping, not by weakening:
fill_rect/draw_rect/draw_char pixel loops are clamped
u32 counted loops, draw_circle/fill_circle counted
unsigned (fill_circle dy = step - r), draw_line_i64
clamps endpoints to ±2^32 (every caller inside it)
with a u64 step counter, draw_text cursor and
draw_char origins saturate (huge text/scale overflowed
before -- real bug, clipped now). integer_sqrt /
integer_sqrt_i64 return u32/u64 with real bound
ensures (`0 ≤ result` typed ℕ against ℤ); same values.
colors::rgb/rgba in arithmetic byte-packing form
(same values, division ensures now arithmetic).
Invariant fields match the new counters. No clause
weakened. Seeded/boundary differential block (colour
packing at u8 boundaries/midpoints + seeded, i32
extreme line endpoints): 99/99. Preflight clean.
Expected remaining: Bresenham err arithmetic,
bitmap shift goals, global-context lock goals.

## Round 23 (21 Dec 2026, local, proved-log fix)

Against the round-22 log (4 errors). The three
inclusive counted loops (draw_line_i64,
draw_circle, fill_circle) are exclusive
saturating_add(1) forms -- same step counts
(bounds far from overflow), and the counter is
now a field the invariants can name; invariant
bounds include the exit head value.
integer_sqrt clamps at 46341 instead of masking
(true max 46340 for i32, so the clamp never
fires; the mask left the ensures open against
integer_sqrt_i64's 2^32 - 1 bound). No clause
weakened. Seeded/boundary block (circle radii
-2..2 and seeded, seeded diagonal line counts):
115/115. Preflight clean.

## Round 24 (21 Dec 2026, proved-log fix)
draw_line_i64 / draw_circle overflow goals: the
loop invariants only bound _step, leaving x/y/err
abstract i64. dx/dy are clamped to [0, 2^33] and
x/y/err clamped at each loop head to their true
reachable bounds (line: x/y within the ±2^32
endpoint clamp, |err| ≤ 2^34; circle: x/y within
±2^31, |err| ≤ 2^34, true |err| ≤ radius) --
identity on every reachable iteration, same
pixels. No clause weakened. Proved build exit 0
on the VM. Differential 115/115 (76 s, extreme-
endpoint lines). Preflight clean.
