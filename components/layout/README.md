# layout — CSS layout engine (programme slices 1–12, complete: types/tree/style/parsing, measurement + intrinsic sizing, core dispatch, block + inline layout, multi-column + margin/BFC helpers, inline fragmentation, flex + baselines + natural height, grid tracks/placement/intrinsic sizing, grid layout proper, lane sizing/intrinsic width + subgrid helpers, remaining lanes placement helpers + grid-lanes layout, table layout + collapsing borders + MathML layout)

Round 37 proved-build fix, next iteration (21 Dec 2026, log r37-layout6, 15 errors: track_at, table_natural_width, table_min_width, layout_table + closures 13/17-20/29/30, get_cell, get_cell_mut, layout_math, apply_first_letter-block-1-find; ~140 in_bounds/index/overflow goals): Track::auto marked #[total] (track_at auto-ends/auto-allowed goals); remaining direct indexing/slicing in table_natural_width/table_min_width/layout_table/get_cell/layout_math/apply_first_letter::find eliminated panic-free, identity on reachable indices -- f32_at/bool_at/spec_at reads, get().unwrap_or(parent) tr/cell reads, get_mut() slot writes (RHS computed first), let-else-continue mut child/cell bindings, slice get().unwrap_or(&[]), text get(..).unwrap_or("") with saturating_add for the first-letter end, float .sum() -> fadd fold in the shrink loop; get_cell_mut now returns Option<&mut LayoutBox> (no borrowable parent fallback for &mut; 3 callers let-else-continue, unreachable index skipped instead of panicking). No clause weakened (6 clauses unchanged). Preflight PASS (0 errors, 3 recursion warnings); differential 502/502 with `-C overflow-checks=on` against contract-stripped Rust. Not re-proved (no VM this slice).

Round 37 proved-build fix, next iteration (21 Dec 2026, log r37-layout5, 100 errors / 767 goals, track_at + grid_intrinsic/natural overflow_sub + lanes_size_tracks through cell_half_borders closures): track_at unwrap_or_else(Track::auto) (unknown-F totality) -> match; ci/ri minus placed -> saturating_sub; in_bounds mass eliminated across lanes/subgrid/table by panic-free accessors (existing f32_at/usize_at/bool_at/track_at plus new #[total] spec_at/opt_usize_at/placed4_at, zero/None/auto default, identity on reachable indices), get().unwrap_or(parent) child reads, get_mut() slot writes/push/extend (RHS computed first), let-else-continue / `?` for mut child and baseline-closure reads (no whole-`b` capture), slice get().unwrap_or(&[]), styles string reads via get().map(as_str).unwrap_or(""), nested lane_baseline/cand/occupied via get_mut chains; cast goals via usize_i32/i32_usize (incl. rem_euclid divisor max(1), lane_shift, reps), overflow add/sub/neg saturating, % ncand/cycle_len guarded max(1), float .sum() -> fadd fold, usize sum -> saturating fold, remaining unwrap() -> unwrap_or(0)/if-let. No clause weakened (6 clauses unchanged). Preflight PASS (0 errors, 3 recursion warnings); differential 502/502 with `-C overflow-checks=on` against contract-stripped Rust. Not re-proved (no VM this slice).

Round 37 proved-build fix, next iteration (21 Dec 2026, log r37-layout4, 100 errors / 716 goals in the next 100 functions, floor_f32 through layout_grid closure 18): #[total] on the bound-guarded float helpers (both copies) so floor/ceil/round/rem_euclid totality goals close; format_counter divisor guarded >= 1 by branch (not .max) and byte/symbol reads via get(); apply_bg_list generic Fn replaced by a BgListKind enum (unknown-F precondition goal); flush closure cur += len -> fadd; and the in_bounds mass (494 goals) eliminated across calculate_layout..layout_grid by panic-free accessors f32_at/usize_at/bool_at/i32_at/opt_f32_at/placed_at/track_at (zero/auto default, identity on reachable indices), get()/get_mut() with let-else-continue for child/item bindings, get().unwrap_or(parent) for child reads, slice get().unwrap_or(&[]), InlineItem field reads via get().map().unwrap_or(default); cast goals via usize_i32/i32_usize, overflow add/sub saturating, float .sum() -> fadd fold, remaining unwrap() in goal functions -> unwrap_or/let-else. No clause weakened (6 clauses unchanged). Preflight PASS (0 errors, 3 recursion warnings); differential 502/502 with `-C overflow-checks=on` against contract-stripped Rust. Not re-proved (no VM this slice).


Round 37 proved-build fix (21 Dec 2026, log r37-layout3, 100 errors / 493 goals in the first 100 functions): init println IO removed (no-op), 2x core::ptr::eq cell identity replaced by (section, tr_idx, cell_idx) index comparison, whole layout body float-shaped through bound-guarded helpers verbatim from the embedded css module (kept in sync; NaN->low bound, inf clamps, div/rem by zero saturate, identity within +-1e18), saturating int arithmetic, exact-halves int->float and trunc-from-bits float->int casts (cap +-1e9, NaN->0), panic-free float clamp, get()/get_mut() at goal-site indexing/slicing, cjk-decimal i32::MIN saturating_abs (panic pin inverted), rem_euclid x/0 = 0 and NaN font-size measure finite (pins inverted). Embedded css segment unchanged (already synced with components/css apart from layout boundary fields and the parse ensures existential). No clause weakened. Preflight PASS (6 clauses, 0 errors, 3 recursion warnings, down from 7); differential 502/502 (501 + round-inf-nan-clamp, 3 pins inverted) with `-C overflow-checks=on` against contract-stripped Rust. Not re-proved (no VM this slice).

Round 37 slice C: duplicated-css clause/panic fixes synced (rgb ensures, parse `×`, clamp, hex), Edge::uniform ensures moved off horizontal (was ill-typed, literal \u escapes), 4× partial_cmp().unwrap()→total_cmp() both sides (NaN-safe sort).

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 501/501 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts. CSS grid was at 91.5% in LenaOS (Jeff, 20 Dec
2026); translated as-is, gaps pinned, **not** improved toward
Chrome. Slice 9 lands `layout_grid` itself
(23845–27503), so grid items are placed, sized and
aligned; slice 10 lands lane track sizing, lanes
intrinsic width and the subgrid helpers
(27506–30785), so subgrid items inherit parent tracks
and a lanes container's intrinsic width computes;
slice 11 lands the remaining lanes placement helpers
and `layout_grid_lanes` (30787–33602), completing the
grid programme (21053–33602), so grid-lanes
containers lay out their children (masonry placement,
fit-tolerance, dense packing, track/fill-reverse and
row lanes all compute); slice 12 lands table layout
+ collapsing borders + MathML layout (33603–35048),
completing the layout programme — the whole
35,048-line file is translated and no later-slice
stubs remain.

**Slices 1–12 are the whole layout programme — the
complete 35,048-line engine.** `layout()` builds the fully styled box
tree, slice 2 adds measurement + intrinsic sizing, slice
3 the core dispatch (`calculate_layout`, abspos/fixed
placement), slice 4 block + vertical-writing layout,
slice 5 multi-column layout plus the margin-collapse/BFC
helpers and text splitting/sanitisation, and slice 6
inline fragmentation, slice 7 flex layout with
first/last baselines and natural heights, and slice 8
grid tracks/placement/intrinsic sizing, slice 9
`layout_grid` itself, slice 10 lane sizing/
intrinsic width + subgrid helpers, slice 11 the
remaining lanes placement helpers + `layout_grid_lanes`,
and slice 12 table layout + collapsing borders +
MathML layout:
in-flow block
children stack with
sibling/empty/collapse-through margin collapsing, floats
pack/wrap and are contained by BFCs (`overflow:hidden`,
flow-root, multicol, …) with BFC float avoidance,
clearance works, auto margins centre, abspos static
positions are recorded, vertical-rl/lr containers
progress block children and form real inline columns,
multicol fragments content into balanced/fill-auto
columns with spanners and column rules, and horizontal
inline runs wrap/align/justify, shorten beside floats,
place vertical-align atoms, and fragment decorated
inline boxes across lines with per-line fragment rects
(incl. inside multicol), and flex containers lay out
their items (row/column/reverse, wrap, grow/shrink/
basis, order, gap, justify/align/align-content,
baseline and last-baseline alignment, anonymous text
items, vertical writing modes) with real first/last
baselines and natural heights, and grid track parsing
(repeat/auto-fill/auto-fit/minmax/named lines/areas),
line resolution, auto-flow placement, align offsets,
grid baselines, intrinsic width and natural height
compute, and grid containers lay out their items
(track sizing, placement, self/content alignment,
baseline alignment, abspos children, resolved-track
serialisation), and subgrid items inherit parent
tracks in layout and intrinsic sizing (cols/rows/both
axes, offset spans, named lines, nested, RTL,
vertical writing) while lanes intrinsic width
computes for fixed/minmax/repeat templates, and
grid-lanes containers lay out their children
(masonry placement under the shorter lane,
fit-tolerance, definite/span/order placement, row
lanes, track/fill-reverse, dense backfill,
self/content alignment, subgridded lanes), and table
containers lay out their rows/cells (colspan/rowspan
placement, col hints, fixed/auto column sizing,
captions, sections, definite-height row
distribution, vertical-align, collapsing-border
edge resolution with winning segments and
visibility:collapse tracks, table natural/min
widths) and MathML containers lay out mrow/mfrac/
msup/msub/msubsup/msqrt/mroot/mtable. Do not present
`layout()` output as CSS-conformant: it is the as-is
engine, findings below included.

## Slice map (source: `kernel/src/common/browser/layout.rs`, 35,048 lines)

One accumulating component: later slices append to
`src/lib.rt` and grow `tests/differential.rs`; each stub is
deleted and replaced verbatim when its slice lands.

| Source lines | Contents | Status |
|---|---|---|
| 1–21 | Module doc (summarised in lib.rt header) | done (slice 1) |
| 22–30 | Imports (replaced by boundary, D2) | done (slice 1) |
| 31–6398 | Float helpers; all layout/style types (`LayoutBox`, `LayoutStyles`, gradients, backgrounds, transforms, shadows); align resolution; `layout()` entry; `Dimensions`/`GridCb`/`AbsCb`; layout-tree build; first-letter; counters/content/quotes; pseudo boxes; inline splitting; table fixup; block-in-inline splitting; SVG subtree build; default display; style computation (cascade consumption, inheritance, UA defaults, presentational attributes); value parsing (colours, gradients, background layers/images/data URLs, background-image registry, `apply_declaration`, justify/align/overflow/transform/angle/shadow) | **done (slice 1)** |
| 6399–9664 | Measurement + intrinsic sizing (`measure_text_width` at 6399, monospace/Ahem detection, font factors, `text_width`, `resolve_edges`, specified sizes, `sizing_keyword`, image/svg/control intrinsic sizes, `intrinsic_ratio`, clamps, contain-intrinsic-size, auto-repeat snapping, natural/min-content widths incl. flex contributions, multicol intrinsic, min atoms, math widths) | **done (slice 2)** |
| 9665–12775 | Core layout dispatch (`computed_overflow` at 9672, overflow/scroll extents, `calculate_layout` at 10343, abspos placement, `fix_safe_static_positions` at 11590) | **done (slice 3)** |
| 12776–14763 | Block + inline layout (incl. vertical writing modes) | **done (slice 4)** |
| 14764–16253 | Multi-column layout (also margin-collapse/BFC helpers 15428–15807, `sanitize_text_styles` 15954, inline-atom baseline helpers 16034–16253) | **done (slice 5)** |
| 16254–17536 | Inline fragmentation (`InlineFragment` at 16271, `inline_expandable` 16378, `empty_inline_atom` 16673, `layout_inline_run` 16695) | **done (slice 6)** |
| 17537–21052 | Flex layout (carrying `first_baseline` 17544) | **done (slice 7)** |
| 21053–23844 | Grid tracks/placement helpers (`Track`/`TrackKind`, `grid_tracks_named`, areas, `LineSpec`, `grid_shorthand_end` 21739, `parse_grid_line`, `resolve_grid_axis`, `grid_place`, grid/lanes align offsets, grid baselines, `grid_intrinsic_width`, `grid_natural_height`, `serialize_resolved_tracks`, `subgrid_baseline_participants`) | **done (slice 8)** |
| 23845–27503 | Grid layout proper (`layout_grid` at 23845) | **done (slice 9)** |
| 27506–30785 | Lane sizing/intrinsic + subgrid helpers (`LaneMode` doc 27506, `lanes_size_tracks`, `lanes_intrinsic_width_inh` 29168, subgrid template/inherit/adjust/contributions to `subgrid_track_contributions` 30227) | **done (slice 10)** |
| 30787–33602 | Remaining lanes placement helpers + grid-lanes layout (`lanes_is_row` doc 30787, `layout_grid_lanes` 31214) | **done (slice 11)** |
| 33603–34837 | Table layout + collapsing borders | **done (slice 12)** |
| 34838–35048 | MathML layout (`layout_math` 34842) + `init()` 35045–35048 | **done (slice 12)** |

Later-slice stubs: none remain. The last four D3
stubs (`table_natural_width` 34040, `table_min_width`
34138, `layout_table` 34190, `layout_math` 34842)
were deleted in slice 12 and replaced verbatim; the
stub block itself is gone from `src/lib.rt`. The two
stub-labelled checks were re-pinned real (table
container in block flow: 200×26 with a 22px cell;
`div{display:table}` natural width 92.4 via the
anonymous tr/td). The eight stubs whose real bodies
landed in slice 11, the fifteen in slice 10, the
`layout_grid` stub in slice 9 and the twelve in
slice 8 were likewise deleted (see slice notes in
the root README status entries).

This is the layout half of the browser stack: it consumes
the css component's cascade and the html component's DOM
(boundary types in `src/lib.rt`); paint/render consume the
box tree elsewhere.

AI tranche 4a slices 1–12 (20 Dec 2026): the layout engine as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`).
No syscalls in the component.

## Provenance

- Source: `kernel/src/common/browser/layout.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  35,048 lines (verified by `wc -l`); these slices are
  lines 1–35048, the whole file (slice 1: 1–6398, slice 2: 6399–9664,
  slice 3: 9665–12775, slice 4: 12776–14763, slice 5:
  14764–16253, slice 6: 16254–17536, slice 7:
  17537–21052, slice 8: 21053–23844, slice 9:
  23845–27503, slice 10: 27506–30785, slice 11:
  30787–33602, slice 12: 33603–35048).
  Dependencies: `alloc`, `crate::browser::{css,
  html::{Document, Element, Node}, image, BrowserError}`,
  `crate::platform::text_scale`,
  `crate::drivers::vesa::bidi::{first_strong_rtl,
  shape_arabic}`, `crate::drivers::vesa::{font_aa, ttf,
  prop_advance}`, `spin::Mutex`, `crate::println`
  (imported, unused in these slices). No `unsafe` in the
  slices (the word occurs only as the CSS `unsafe`
  alignment keyword, incl. two comments in slice 3
  and one in slice 9; none in slices 10–12).
- Converted: lines 31–35048 verbatim bodies/constants.
  Extraction was mechanical; a line check confirms every
  source body line is verbatim in `src/lib.rt` apart from
  the deviations below. Slice 1: 6,368 lines after the
  21-line module doc and 9-line use block, 44 non-verbatim
  lines (39 `alloc::`/host-edge path rewrites, 1 function
  signature that gained a contract clause, and the 4-line
  trailing doc comment for `measure_text_width` demoted
  to a plain comment, D5 — restored as a doc comment in
  slice 2). Slice 2: 3,266 lines (6399–9664), 28
  non-verbatim lines (6 `crate::drivers::vesa::` →
  `drivers::vesa::` boundary-path rewrites, 3 `alloc::` →
  `std::`, 19 visibility widenings, D6, two of which also
  carry the `crate::browser::image::Image` → `Image`
  boundary-type rewrite). Slice 3: 3,111 lines
  (9665–12775), 8 non-verbatim lines (2 `alloc::` →
  `std::`, 6 visibility widenings, D6). Slice 4: 1,988
  lines (12776–14763), 4 non-verbatim lines (4 visibility
  widenings, D6; no `alloc::`/`crate::` paths in range).
  Slice 5: 1,490 lines (14764–16253), 10 non-verbatim
  lines (1 `alloc::` → `std::`, 9 visibility widenings,
  D6). Slice 6: 1,283 lines (16254–17536), 5
  non-verbatim lines (2 `crate::drivers::vesa::` →
  `drivers::vesa::` boundary-path rewrites, 3 visibility
  widenings, D6). Slice 7: 3,516 lines (17537–21052),
  10 non-verbatim lines (2 `alloc::` → `std::`, 8
  visibility widenings, D6). Slice 8: 2,792 lines
  (21053–23844), 44 non-verbatim lines (7 `alloc::` →
  `std::`, 37 visibility widenings, D6). Slice 9:
  3,659 lines (23845–27503), 1 non-verbatim line
  (1 visibility widening, D6; no `alloc::`/`crate::`
  paths in range). Slice 10: 3,280 lines
  (27506–30785), 31 non-verbatim lines (2 `alloc::` →
  `std::`, 29 visibility widenings, D6). Slice 11:
  2,816 lines (30787–33602), 8 non-verbatim lines
  (8 visibility widenings, D6; no `alloc::`/`crate::`
  paths in range). Slice 12: 1,446 lines
  (33603–35048), 44 non-verbatim lines (1 `alloc::` →
  `std::`, 43 visibility widenings, D6).
- Omitted/stubbed: host edges (D2) only; the D3
  later-slice stubs are retired (slice 12). Nothing
  in lines 1–35048 is omitted.
- Deviations: D1 `alloc::` → `std::` everywhere. D2 host
  edges replaced by a marked BOUNDARY block so the
  stripped file compiles standalone: (a) `mod css` is
  `components/css/src/lib.rt` duplicated verbatim (its
  boundary block and body) so `Cascade`/`ElemCtx`/
  `LengthCtx` and the length/colour/splitting helpers
  behave exactly as translated there; the only edits
  inside it unify the reduced DOM types with what layout
  reads (`Document` gains `doctype` + `fetched_images`,
  `Element` gains `image`, `Element::new` initialises
  it); (b) `Image` duplicated from `image.rs` (struct +
  Debug, as in components/html), `image::decode` → stub
  returning `Err`, so `data:` URL images never decode in
  the stripped build; (c) `platform::text_scale()` →
  stub returning 1 (source clamps a settings value to
  1..=2), so stripped root font size is unscaled;
  (d) `first_strong_rtl` → stub over common RTL/LTR
  ranges only, exotic-script `dir=auto` is a boundary
  value; (e) `spin::Mutex` → local wrapper over
  `std::sync::Mutex` (poisoned lock panics on unwrap
  where spin would spin); (f) `crate::println` dropped;
  no `println!` calls in slices 1–11, slice 12's
  `init()` carries one verbatim resolving to
  `std::println` stripped (as in components/css);
  (g) slice 2 font
  metrics: top-level `drivers` boundary module mirroring
  the css module's stub (no atlas glyph, no vector face,
  `prop_advance` 7 for every glyph) plus
  `bidi::shape_arabic` as the identity, so stripped
  `measure_text_width` is 0.525em per char and Arabic is
  unshaped — boundary values, not source behaviour; the
  real glyph metrics are the font server's; (h) slice 6
  bidi atom ordering: `atom_class`/`visual_atom_order`
  boundary stubs in the same `drivers` module over the
  common ranges (classes 0 L/1 R/2 number/3 neutral;
  LTR reverses R runs, RTL reverses the group sequence
  keeping L/number runs intact), so mixed-bidi atom
  order is a boundary value, not the real UAX#9 tables.
  D3 later-slice stubs retired in slice 12: the last
  four (`table_natural_width`, `table_min_width`,
  `layout_table`, `layout_math`) were deleted and
  replaced verbatim and the stub block removed; no
  D3 stubs remain and every formatting context
  computes.
  D4 1
  single-line `ensures` clause and 6 `#[total]` marks
  added in slice 1 (`#[total]` only on the
  non-allocating, non-panicking float helpers and
  `Edge::uniform`); no new clauses in slices 2–12. D5
  trailing `measure_text_width` doc comment (lines
  6395–6398) demoted in slice 1, restored in slice 2. D6
  visibility widened for the tests (slice 2): 18 private
  functions and the `SizingKw` enum are `pub` (font
  factors, `text_width`, `resolve_edges`,
  `specified_width`, `sizing_keyword`, `img_intrinsic_*`,
  `intrinsic_ratio`, `clamp_width`, `is_whitespace_text`,
  `is_math_tag`, `natural_width`, `min_content_width`,
  `collapse_ws`, `control_natural_width`, `svg_intrinsic`,
  `math_natural_width`); slice 3 widens 6 more
  (`overflow_rect`, `estimate_overflow_rect`,
  `calculate_layout`, `fix_safe_static_positions`,
  `layout_out_of_flow`, `place_abspos_child`); slice 4
  widens 4 more (`auto_margin_offset`,
  `layout_block_children`, `layout_vertical_block`,
  `layout_vertical_inline_run`); slice 5 widens 9 more
  (`multicol_geometry`, `establishes_bfc`,
  `is_self_collapsing`, `split_text_children`,
  `sanitize_text_styles`, `atom_baseline_offset`,
  `atom_ascent_descent`, `va_baseline_shift`,
  `va_placement_rel_baseline`); slice 6 widens 3 more
  (`inline_expandable`, `empty_inline_atom`,
  `layout_inline_run`); slice 7 widens 8 more
  (`first_baseline`, `last_baseline`,
  `balance_partition`, `flex_axes`,
  `subtree_has_percent_height`, `layout_flex`,
  `distribute`, `natural_height`); slice 8 widens 15
  more functions (`grid_template_tokens`,
  `grid_tracks_named`, `implicit_pattern_track`,
  `grid_areas`, `grid_shorthand_end`, `parse_grid_line`,
  `named_line`, `resolve_grid_axis`, `grid_place`,
  `grid_align_offset`, `lanes_align_offset`,
  `grid_baseline_y`, `grid_baseline_x`,
  `subtree_is_orthogonal`, `serialize_resolved_tracks`),
  5 types (`TrackKind`, `Track`, `GridArea`, `LineSpec`,
  `GridSpec`) and their fields; slice 9 widens 1 more
  (`layout_grid`); slice 10 widens 23 more functions
  (`lane_mode`, `lanes_size_tracks`,
  `lanes_template_invalid`, `lanes_running`,
  `lanes_dense_opening`, `lanes_intrinsic_width_inh`,
  `template_has_subgrid`, `subgrid_disabled`,
  `is_subgrid_template`, `subgrid_span_fallback`,
  `axis_start_at_end`, `axis_insets`,
  `subgrid_parent_lines`, `pass_subgrid_tracks`,
  `make_subgrid_inherit`, `inherited_tracks`,
  `subgrid_child_width`, `subgrid_child_height`,
  `subgrids_physical_axis`, `subgrid_adjust`,
  `subgrid_line_names`, `edge_inset_estimate`,
  `subgrid_track_contributions`), the `LaneMode` and
  `SubgridInherit` types and `SubgridInherit`'s fields;
  slice 11 widens 8 more (`lanes_is_row`,
  `lanes_placement_order`, `lanes_fit_tolerance`,
  `lanes_item_lane_contribution`,
  `lanes_item_flow_estimate`, `lanes_natural_height`,
  `lanes_natural_height_inh`, `layout_grid_lanes`);
  slice 12 widens 14 more functions (`table_rows`,
  `span_attr`, `table_placement`, `table_cols`,
  `border_cand`, `resolve_edge`, `collapsed_grid`,
  `cell_half_borders`, `table_natural_width`,
  `table_min_width`, `layout_table`, `get_cell`,
  `get_cell_mut`, `layout_math`), 5 types
  (`TablePlaced`, `ColInfo`, `EdgeWin`,
  `CollapsedGrid`, `BorderCand`) and their fields;
  bodies unchanged.

## Limits and bugs preserved (honest list)

Fixing any of this is a LenaOS source change for Jeff to
commission, not a translation change; the translation is
verbatim. Pins are in `tests/differential.rs` where the
public surface reaches them.

- **Float helpers:** `round_f32` is not exact
  half-away-from-zero (`x + 0.5` in f32: the largest f32
  below 0.5 rounds to 1.0; `round_f32(16777215.0)` =
  16777216.0). `rem_euclid_f32(-1.0, 33554432.0)` equals
  the divisor magnitude. Signed zeros preserved
  throughout.
- **`layout()` entry:** never returns `Err`. Quirks-mode
  detection is substring-based (`doctypehtml` and
  `htmlfoo` are standards mode; transitional/frameset
  with `http` anywhere is standards; `publicfoo` counts
  as `public`). Overflow propagation erases body
  `scroll`/`auto` when the root axis is visible, rewrites
  root `hidden`/`clip` to visible, and applies to every
  direct `body` child. Root float/clear handling and the
  provisional abspos origin (auto root margins evaluate
  to 0) are as written.
- **Tree build:** `display:none` children are dropped
  except `<col>` (kept as a `None` box); a dropped
  child's subtree is still built first. Inline
  flattening discards the inline box's attrs/path/marker.
  `content: url(...)` with a fetched image returns a
  childless replaced box even for controls. Control
  state is presence-based (`checked="false"` is checked;
  `textarea value=""` overrides its text; last `selected`
  option wins; `label=""` overrides option text).
  List markers: display-none `li` siblings still advance
  the ordinal; a reversed non-`ol` parent decrements
  through 0 into negatives; `disc`/`circle`/`square`
  collapse to `Bullet` unless any `::marker` declaration
  exists; marker padding rewrite triggers only on
  padding-left exactly `"0"` and is always physical left.
  `::after` boxes are tagged `"::before"`. Pseudo
  writing-mode/direction declarations apply twice (also
  in `compute_styles`).
- **Counters/content/quotes:** `counter-reset: a 1 none
  b 2` discards the whole list; counter parsing is
  whitespace-token based (`a 1.5` creates counters `a`
  and `"1.5"`); style names are case-sensitive
  (`Decimal` → decimal); `cjk-decimal` at `i32::MIN`
  panics; single-symbol `symbols(alphabetic "x")`
  allocates O(value); unknown content/`url(...)` still
  generates an empty pseudo box; a slash outside a
  string terminates content evaluation (alternative text
  ignored); `counter (x)` with a space produces empty.
  First-letter: punctuation-only first text stops the
  search; "letter" is Unicode alphanumeric (`123abc`
  splits `1|23abc`); declarations apply twice around
  sanitisation.
- **Table fixup:** classification is flag-based, not
  tag-based (text boxes would carry the flags without
  sanitisation — see D3 stub note); anonymous boxes
  retain much of the parent style; stray row/caption/
  section share one anonymous table but row and cell
  runs do not merge; whitespace separates stray cells
  outside a table but is dropped inside; flex/grid/text
  parents are not fixed up directly; newly created
  wrappers are not re-fixed.
- **Style computation/UA:** table flags are tag-only
  (`div{display:table-cell}` does not set `table_cell`;
  `td{display:block}` keeps it). `hidden="false"` still
  hides. Invalid `bgcolor` clears background; invalid
  `color` leaves colour unchanged. Dimension attributes
  are naïvely suffixed (`width="10em"` → `"10empx"`).
  Canvas/video aspect ratio accepts infinities. Legacy
  `<font size>` is exact-match only. `caption-side:
  bottom` is **not** inherited by the caption
  (`inherited_from` omits `caption_bottom` despite its
  field comment). Button radius removal is textual
  (`border` shorthand alone does not trigger it).
  Blockification is asymmetric (floated `inline-block`
  stays inline-block). Ahem `ch` rewrite mojibakes
  non-ASCII bytes. UA input-type matching is
  case-sensitive (`type="CHECKBOX"` gets the white
  background/border, `type="checkbox"` does not).
  `td`/`tr`/sections default to `Block`; only `table`
  defaults to `Table`.
- **Value parsing:** `parse_angle("100grad")` is 0
  (`grad` shadowed by `rad` suffix). Unknown
  justify/align keywords fall back (`Start`/`Stretch`)
  rather than being ignored. Only the first
  `box-shadow` is kept. Gradient colour hints are
  ignored; `currentcolor` in stops becomes black.
  `apply_declaration` has a duplicate unreachable
  `column-gap` inherit arm (compiler warning, preserved);
  `initial`/`unset`/`revert` are conflated for most
  properties, and `background-size: initial` (etc.)
  clears all background layers. Background-image
  registry is keyed by URL as written, so the same
  written URL under different bases collides (noted in
  source). `extract_css_urls` finds `url(` inside
  strings/comments too and stops at the first `)`.
  Transform functions do not compose (last wins);
  background shorthand size mode blindly consumes two
  tokens (`center / 10px no-repeat` makes `no-repeat`
  the size height); radial/conic prelude detection is
  greedy (`radial-gradient(red circle, blue)` loses
  red); `grid: calc(100% / 3) / 1fr` splits inside the
  calc; unlisted `inherit` falls through to the main
  match (`background-size: inherit` stores `"inherit"`
  as a size); `background-position: initial` clears
  all layers; `base64_decode` never returns `None` and
  skips invalid chars; `data:` prefix is case-sensitive.
  Nested `image-set(` recursion can stack-overflow.
- **Measurement/intrinsic sizing (slice 2):** only the
  first font family is consulted for monospace/Ahem (a
  later generic fallback does not count);
  `measure_text_width` has no sign/NaN guard;
  letter-spacing is added after every char including the
  last; `sizing_keyword` accepts `fit-content()` as
  `Some("")` and non-standard `stretch(<limit>)`, rejects
  trailing junk, lowercases the limit; negative intrinsic
  image width passes through, zero ratio fits to 0×150;
  bare canvas/video always have ratio 2 (300×150 defaults,
  non-numeric attrs included, `width="200px"` included);
  a broken `img` with no width attr is 0 wide;
  `collapse_ws` preserves NBSP (not CSS space);
  `is_math_tag` omits the MathML token elements
  (`mi`/`mo`/`mn`/`mtext`/`annotation-xml`), so their
  natural width is the generic children sum; `mroot`
  natural width ignores the index child; scrollbar
  thickness reserves 10px only for `overflow:scroll`,
  never `auto`; `clamp_width` applies max before min so
  min wins; percentage width has no basis in intrinsic
  sizing so content wins; control widths are fixed
  constants (checkbox 13, range 129, file 220) regardless
  of font size, text-input size caps at 320px total.
- **Core dispatch (slice 3):** aspect-ratio transfer does
  not shrink a block-fill auto width (`height:50px` +
  `aspect-ratio:2` stays containing-width wide, not
  100px); auto root margins evaluate to 0, so the root
  is never centred by `margin:0 auto`;
  `contain-intrinsic-size` height applies while the
  block-fill width still fills the containing block;
  `overflow:scroll` gutters (10px) fold into padding and
  `scroll_width`/`scroll_height` report the scrollport
  (90×40 in a 100×50 box), not the border box;
  `estimate_overflow_rect` caps recursion at depth 24
  and returns `None` for grid/table/multicol/text/float/
  wrapping-flex shapes, so gutter decisions there fall
  back to intrinsic extents (natural heights stubbed at
  0 until their slice, so auto-scrollbar decisions are
  stub-shaped); `template_pct_frac` sums every `%`
  number in the raw template text (including inside
  functions/comments), clamped to 0..1; relative/sticky
  percentage offsets use the box's own inherited
  direction for the over-constrained rule (noted in
  source as an approximation); abspos static position
  and safe-alignment fixups depend on stubbed
  `distribute`/`grid_align_offset`/`lanes_align_offset`
  (0) and unrecorded static positions until the
  block/flex/grid slices land — stub behaviour, pinned
  as such, not source findings.
- **Block/inline (slice 4):** no new source finding
  pinned beyond stub-shaped behaviour. Sibling margin
  collapsing (incl. negative), collapse-through parent
  top, auto margins (centre/left-only/over-wide clamp),
  RTL packing, percentage width/margin/height, float
  packing/wrapping/escape, clearance absorbing margins,
  align-content centre/space-between, vertical-rl/lr
  block progression and vertical inline columns all
  behaved as CSS expects on the vectors. Coordinates
  are parent-relative (abspos/fixed shifted by body's
  8px UA margins in the re-pinned checks).
- **Multicol/margin/BFC/text (slice 5):** balance
  probe-down can shrink the container far below the
  tallest unbreakable item when sparse columns still
  fit the count (two 50px `break-inside:avoid` items in
  3 columns balance to a 17.71px container, second item
  in column 3 at y=14.57, both overflowing); balance
  tolerance (+0.5 in the unbreakable move test) settles
  ~0.5 short (119.51px for two 60px items, third item
  bottom overflowing); fragment slicing caps at
  `end_col+257` and drops the rest of the box (1000px
  block in 1px columns emits 257 fragments, 257px);
  `column-gap` wider than the box clamps column width
  to 1px so columns overflow the container;
  `contain:layout` does not establish a BFC (no
  containment arm in `establishes_bfc`);
  `sanitize_text_styles` does not reset grid/flex/break/
  column-rule properties, so text atoms carry them
  (incl. `break-before`). Balanced/fill-auto columns,
  spanners, column rules, break-before, RTL column
  order, tall-block fragmentation, BFC containment/
  avoidance, collapse-through and self-collapsing
  margins, leading-clear inhibition and text splitting
  (words/hyphen/pre/pre-line/nowrap/break-all/NBSP)
  otherwise behaved as CSS expects on the vectors.
  What does not compute yet is D3 stub-shaped (above):
  the grid/table/math contexts.
  (`effective_margin_bottom`'s min/max-height estimate
  used stubbed `natural_height` until slice 7; re-pinned
  real there.)
- **Inline fragmentation (slice 6):** `word-spacing` is
  not implemented anywhere in layout (no field; the
  space stays 8.4px at `word-spacing:10px`, 16px font);
  `::first-line` font-size applies to the strut and atom
  styles after measurement, so first-line atoms keep
  their pre-pseudo width/height (42/19.2) while the
  line grows to the pseudo line-height (38.4) and atom
  `font_size` reads 32; a trimmed line-edge space keeps
  `content_width` (8.4) and stale placement (0,0, or
  negative parent-relative y inside a fragmented span/
  multicol) with width 0; multicol balancing slices
  text lines (two 19.2px lines in 2 columns balance to
  a 10.2px container, second column starting at y=9,
  atoms overflowing); a negative-margin decorated
  span's owner/fragment width includes the margin
  extent (136px for 126px text + 10px padding at
  `margin:0 -20px`). Wrapping, alignment/justify
  (+`text-align-last`), hyphen breaks, nowrap/pre,
  text-indent, float-shortened lines, vertical-align
  (middle/top/bottom/sub/super), empty-atom zero
  height, nested decorated-span fragmentation and
  multicol text columns otherwise behaved as CSS
  expects on the vectors — against the boundary font
  (0.525em/char) and boundary bidi stubs, which pin
  arithmetic, not real glyph advances or UAX#9 order.
  (Inline-block baselines were stub-shaped until
  slice 7; re-pinned real there at 19.2px.)
- **Flex/baselines/natural height (slice 7):** no new
  source finding pinned beyond stub-shaped behaviour.
  Row/column/reverse, wrap/wrap-reverse, grow (incl.
  max-width clamp redistribution), shrink (incl.
  min-width floor, shrink:0 overflow, automatic
  min-content floor overflowing the container), basis
  px/%, justify, gap px/%, order, RTL row, align/
  align-self/stretch/align-content, baseline and
  last-baseline alignment, auto margins, abspos
  children, anonymous text items (pure whitespace
  generates none), inline-flex shrink-to-fit, nested
  flex and vertical-rl flex otherwise behaved as CSS
  expects on the vectors. Real `natural_height` also
  re-pins two earlier estimates: `overflow:auto` on a
  100×50 root now reserves the vertical gutter (51.2px
  estimated content), and a non-constraining
  `min-height` no longer separates the bottom margin.
  What did not compute yet was D3 stub-shaped (above);
  grid intrinsic width/natural height and grid-item
  baselines landed in slice 8.
- **Grid tracks/placement/intrinsic (slice 8):** an
  invalid track token (`banana`) becomes a stretchable
  auto track — the declaration is not dropped;
  `parse_grid_line` treats non-integer tokens as line
  names (`1.5` is a name, `a b` keeps `b`, `span -1`
  spans to a line named `-1`); `named_line` for an
  unknown name lands on the first implicit line past
  the explicit grid (the source's documented
  out-of-range-ordinal assumption). Track parsing
  (repeat/auto-fill/auto-fit collapse flag/minmax/
  percentage definite vs indefinite/min-content),
  template areas (non-rectangle name dropped), line
  resolution, auto-flow placement (definite-first,
  span wrap, dense backfill vs sparse), grid/lanes
  align offsets (incl. safe fallback), grid baselines,
  intrinsic width (fixed+gap, fr content contributions)
  and natural height otherwise behaved as CSS expects
  on the vectors. What did not compute yet was D3
  stub-shaped (above): `layout_grid` itself (landed
  slice 9), lanes/subgrid helpers, table/math contexts.
- **Grid layout (slice 9):** no new source finding
  pinned beyond stub-shaped behaviour. Fixed/fr/
  minmax/percentage/auto-stretch/min-max-content/
  fit-content tracks, gap (px/%), definite/span/
  negative/named-line/area placement, order, RTL,
  justify/align/self/content distribution, baseline
  alignment, item margins, anonymous text items,
  inline-grid, abspos children (incl. grid-area
  placement), vertical-rl transposition, aspect-ratio
  items and resolved-track serialisation otherwise
  behaved as CSS expects on the vectors. What did
  not compute yet was D3 stub-shaped (above):
  grid-lanes (children not laid out, auto height
  collapses), subgrid (ordinary track path until
  slice 10), table/math contexts.
- **Lane sizing/intrinsic + subgrid (slice 10):** a
  track size after `subgrid` (`grid-template-columns:
  subgrid 30px`) is accepted and ignored — the
  declaration is not dropped. Subgrid columns/rows/
  both axes, offset spans, named lines, parent
  gap/fr/auto tracks (contents size auto parent
  tracks per-track), nested subgrids, RTL, padding
  insets shrinking edge tracks, own gap shrinking
  tracks by half the gap difference per gutter,
  specified width/self-alignment ignored in the
  subgridded axis, abspos disabling subgrid, and
  vertical-rl transposition otherwise behaved as CSS
  expects on the vectors, as did lanes intrinsic
  width (fixed+gap, minmax natural/min-content,
  repeat, one implicit lane) and the direct helpers
  (`lane_mode`, `lanes_running`, `lanes_dense_opening`,
  `lanes_template_invalid`, span fallback clamping,
  axis insets, parent-line area clamping, negative
  adjusted tracks pinned negative, line-name
  auto-fill expansion, inherited-track override/
  fallback, per-track contributions). What did not
  compute yet was D3 stub-shaped (above):
  `layout_grid_lanes`, row-lanes intrinsic width,
  auto-lane intrinsic width sized by the contribution
  stub's natural width, and track-reverse/explicit
  fit-tolerance inert in intrinsic placement (all
  landed slice 11), table/math contexts.
- **Grid-lanes layout (slice 11):** no new source
  finding pinned beyond stub-shaped behaviour.
  Masonry placement under the shorter lane, gap,
  fit-tolerance (normal = 1em, infinite, px/em/%,
  negative clamped to 0, unparseable falls back to
  1em), definite/span/order placement, row lanes and
  explicit direction, track-reverse (resolved tracks
  stay in template order) and fill-reverse, dense
  backfill, self/content alignment, anonymous text,
  margins, abspos children, fr/%/minmax/auto tracks,
  implicit lanes, named lines/areas, RTL and
  vertical-rl transposition, inline lanes, a lanes
  container as a flex item, subgridded lanes,
  repeat(auto-fill), aspect-ratio items, over-wide
  span clamping, row-lane fr/% tracks, resolved-track
  serialisation and the direct helpers (`lanes_is_row`,
  `lanes_placement_order`, `lanes_fit_tolerance`,
  item contribution/flow estimates, lanes natural
  height) otherwise behaved as CSS expects on the
  vectors. What did not compute yet was D3
  stub-shaped (above): table/math contexts (landed
  slice 12).
- **Table/collapsing borders/MathML (slice 12):**
  `rowspan="0"` clamps to 1 (no span-to-end-of-
  section); spans clamp at 512 (`colspan=9999` makes
  512 spacing columns, a 1044.8px table);
  `<colgroup span=N>` with no `<col>` children gives
  no column hints in layout or natural width (only
  `table_cols` expands it), so a colgroup width is
  ignored there; caption + a cell-less row returns 0
  height (the `ncols == 0` early return loses the
  laid-out caption); empty-table natural width is
  one border-spacing (2px); auto-layout shrink stops
  at min-content and overflows the specified table
  width (60px specified, 110.8 used); baseline
  vertical-align does no multi-cell baseline
  alignment (content at cell top; the UA middle
  default centres). MathML is a recognisable
  approximation (the source's words): `mfrac` with a
  third child just stacks it, `msubsup` natural width
  counts both scripts side by side (20.496) though
  layout stacks them in one script column (extent
  14.448), the `mroot` index sits at the content
  origin overlapping the radical reserve,
  `msqrt`/`mfrac` overwrite border-top for the
  overline/rule, and `layout_math` ignores definite
  height. Table placement (colspan/rowspan
  occupancy), fixed/auto column sizing, col hints,
  captions, sections, definite-height row
  distribution, vertical-align, collapsing-border
  precedence (hidden > width > style > origin),
  winning segments, visibility:collapse tracks,
  separate border-spacing, percentage cell widths
  and the MathML row/frac/script/radical/table
  shapes otherwise behaved as CSS expects on the
  vectors.
- **Recursion:** tree build, table fixup, inline
  splitting, `text_content`, SVG build and (slice 2)
  natural/min-content width recurse per DOM/box depth
  with no depth limit or memoisation; sibling type
  counting and list-ordinal scans are O(n²) on flat
  lists. Slice 3: `overflow_rect`,
  `fix_safe_static_positions` and abspos relayout
  recurse per box depth likewise
  (`estimate_overflow_rect` alone caps at 24). Slice 4:
  block/vertical layout and float-escape merging recurse
  per box depth likewise. Slice 5: Columnizer
  fragmentation, margin-collapse look-through and text
  splitting recurse per box depth likewise. Slice 6:
  `inline_expandable`/`collect_owner_items`/
  `empty_inline_atom` recurse per inline depth likewise.
  Slice 7: first/last baseline, flex layout and
  `natural_height` recurse per box depth likewise.
  Slice 8: grid intrinsic/natural sizing recurses per
  box depth likewise. Slice 9: `layout_grid` recurses
  per box depth likewise. Slice 10: lane sizing and
  subgrid contribution/child sizing recurse per box
  depth likewise. Slice 11: `layout_grid_lanes` and
  lanes natural-height sizing recurse per box depth
  likewise. Slice 12: table and MathML layout recurse
  per box depth likewise.

## Files

- `src/lib.rt` — the translation (40,346 lines, of which
  ~4,660 are the duplicated css boundary module),
  findings in its header.
- `tests/differential.rs` — 501 checks: float helpers and
  their rounding findings, defaults, colour/angle/URL
  parsing, background-image registry, `layout()` styled
  tree (inheritance, inline style, display-none,
  overflow propagation, root/block geometry pin),
  counters/content/quotes (styles, `attr()`, unknown
  content, `none` reset, cjk panic), first-letter, list
  markers, controls/SVG/img-alt, table fixup,
  caption-side finding, block-in-inline splitting, UA
  defaults and presentational-attribute findings, and
  style computation (flex/grid/position/gradients/
  backgrounds/transform/shadow/font/border/logical
  properties/align keywords/Ahem/CSS-wide keywords), plus
  slice 2 (56 checks): boundary measurement, monospace/
  Ahem first-family detection, font factors, `text_width`
  letter-spacing, `sizing_keyword` incl. limit arms and
  quirks, image intrinsic sizes incl. degenerate cases,
  `intrinsic_ratio` (aspect-ratio/img/canvas/svg),
  `collapse_ws`/whitespace/math tags, natural/min-content
  widths (text, padding/border, specified/%/keyword
  widths, min/max clamps, Ahem, nowrap, pre, block/flex
  children, contain-size, replaced defaults, hyphen
  min-content, aspect-ratio transfer, letter-spacing),
  `clamp_width`, `resolve_edges`, `specified_width`,
  scrollbar thickness, control widths, SVG intrinsic,
  math natural widths, and the grid/table intrinsic-width
  stub pin, plus slice 3 (37 checks): `computed_overflow`
  pairs, root-box sizing (specified/%/content-box/
  border-box/min-max/negative/aspect/scroll gutters/
  transform/intrinsic keywords/contain-intrinsic-size,
  auto-margin and aspect findings), in-flow child stub
  pin, abspos placement (left/top, right/bottom, stretch,
  over-constrained LTR, %, margin-auto centring, scroll
  extent, auto-static), fixed viewport/reached,
  `overflow_rect` direct (re-pinned parent-relative in
  slice 4), plus slice 4 (31 checks): block stacking/
  margin collapsing (sibling, negative, through parent
  top, padding separation), auto margins, RTL packing,
  percentage width/margin/height, floats (left/right/
  wrap/wider/margin/escape) and clearance, BFC float
  containment and self-collapsing margins (re-pinned
  real in slice 5), inline-run stub pin,
  abspos static after block, relative visual offset,
  align-content, vertical-rl/lr progression, vertical
  inline column, vertical auto width, flex/table stub
  containers in block flow, plus slice 5 (39 checks):
  multicol geometry (count/width/both/gap-overflow
  finding), balanced/fill-auto/spanner/rule/break-
  before/RTL/tall-fragment columns, balance shrink and
  short findings, multicol text (re-pinned real in
  slice 6, balance-sliced finding),
  fragment-cap finding, BFC variants and contain-layout
  finding, BFC margin containment/avoidance/too-wide,
  collapse-through top/bottom, flow-root float,
  leading-clear, empty-box collapse-through, min-height
  natural-height stub pin, `is_self_collapsing` direct,
  sanitize reset and keeps-grid/flex/break finding,
  split shapes (words/hyphen/pre/pre-line/nowrap/
  break-all/ws/NBSP/edge/idempotent), atom ascent/
  descent/baseline, vertical-align shift/placement,
  inline-block baseline stub pin, plus slice 6 (26
  checks): inline wrap, trimmed-space finding, centre/
  right/justify/justify-last alignment, decorated-span
  fragments across lines (sides sliced) and nested
  spans, `inline_expandable` eligibility, `br`,
  line-height scaling, vertical-align, inline-block
  text baseline stub pin, float-shortened lines, RTL
  boundary order, nowrap/pre, text-indent, hyphen
  break, long-word overflow and overflow-wrap:anywhere,
  word-spacing and ::first-line findings, empty inline
  atom, negative-margin span, multicol text columns,
  plus slice 7 (41 checks): flex row/grow/max-clamp/
  shrink/min-width/shrink-0/auto-min-content/basis/
  justify/gap/order/row-reverse/RTL/column/column-
  reverse/column-grow/wrap/wrap-reverse/align/align-
  self/stretch/align-content/baseline/last-baseline/
  margin-auto/abspos/anonymous-text/whitespace/empty/
  inline-flex/nested/vertical-rl, `distribute`,
  `balance_partition`, `flex_axes`, `natural_height` +
  first/last baseline direct, `subtree_has_percent_
  height`, plus slice 8 (33 checks): `parse_grid_line`
  (auto/numeric/named/span + name-quirks finding),
  `resolve_grid_axis`, `named_line`, template tokens,
  `grid_tracks_named` (named/repeat/auto-fill/auto-fit/
  minmax/%/min-content/invalid-token finding), implicit
  pattern, `grid_areas` (+non-rectangle), grid/lanes
  align offsets, `grid_place` (auto/definite/span/
  dense-vs-sparse), grid intrinsic width (fixed+gap/fr/
  areas/min-content), grid natural height,
  `layout_grid` stub pin (re-pinned real in slice 9),
  grid baselines, `serialize_resolved_tracks`, plus
  slice 9 (34 checks): grid container/items, gap wrap,
  fr/minmax/%/auto-stretch/min-max-content/fit-content
  tracks, items-centre, self-end, definite/span/
  negative/named-line/area placement, justify/align-
  content, auto-row stretch/size, column flow, order,
  RTL, item margins, baseline alignment, anonymous
  text item, inline-grid, abspos child/area,
  vertical-rl, aspect item, resolved tracks, and the
  lanes stub pin (subgrid stub pin re-pinned real in
  slice 10), plus slice 10 (36 checks): `lane_mode`
  arms, `lanes_running`, `lanes_dense_opening`,
  `lanes_template_invalid`, lanes intrinsic width
  (fixed+gap/minmax/repeat/none + row/auto stub-shaped
  pins), `template_has_subgrid`, subgrid cols/gap/
  rows/both-axes/offset/named-lines/auto-parent/
  fr-parent/nested/RTL/padding/own-gap/width-ignored/
  extra-track finding/abspos-disabled/vertical-rl,
  subgrid intrinsic contributions, and direct helpers
  (template/disabled/span-fallback/axis-start/insets/
  parent-lines/adjust/line-names/inherited/pass-
  reversed/child-size/contributions), plus slice 11
  (29 checks): `lanes_is_row`, `lanes_placement_order`,
  `lanes_fit_tolerance` (normal/infinite/px/%/negative/
  unparseable/em), item contribution/flow estimates,
  lanes natural height, masonry/gap/fit-tolerance
  geometry, definite/span/order, row lanes/direction,
  track-reverse/fill-reverse, dense gap backfill,
  self/content alignment, anonymous text/margins,
  abspos, fr/%/minmax/auto tracks, implicit lanes/
  named lines/areas, RTL/vertical-rl, inline lanes/
  flex item, subgridded lanes, repeat(auto-fill),
  aspect/empty/span-clamp, row-lane fr/%, resolved
  tracks (grid-lanes stub and lanes intrinsic row/auto
  checks re-pinned real), plus slice 12 (37 checks):
  basic/colspan/rowspan tables, rowspan-0 and
  span-clamp findings, fixed/auto col hints,
  colgroup-span finding, caption-bottom, sections,
  collapsing borders (segments/hidden/wider-dashed),
  separate spacing, vertical-align, definite-height
  distribution, shrink min-content floor, empty
  table/row, caption-no-cells finding,
  visibility:collapse col/row, percentage cell,
  direct helpers (`table_rows`/`table_placement`,
  `table_cols`, `border_cand`, `resolve_edge`,
  `collapsed_grid`/`cell_half_borders`), MathML
  mrow/mfrac (+third-child finding)/msup/msub/
  msubsup width finding/msqrt/mroot index finding/
  mtable/whitespace-empty (table container and
  table intrinsic-width stub checks re-pinned real).
  Run against stripped Rust, 501/501 passed.
  `tests/lib.rs` is generated by the recipe in the test
  header and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax; adjust syntax, not
   semantics. Decide whether the duplicated `mod css`
   becomes a real cross-component dependency in Rattle
   (it should — the duplication is a stripped-build
   device, marked D2).
2. Decide with Jeff whether the findings (grad angle,
   caption-side inheritance, quirks substrings, counter
   `none`/cjk panic, `::after` tag, UA case-sensitivity)
   get fixed in the LenaOS source first — then
   re-translate and invert the finding pins — or proved
   as-is. The real DOM/image/platform/bidi boundary
   belongs in that session too.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz stylesheet/DOM inputs differentially
   against the Rust original (the cjk panic and counter
   parsing are the first fuzz targets).
5. Layout programme complete (slice 12, 33603–35048;
   no D3 stubs remain), completing tranche 4a
   document engines (42,727). Next programme is 4b
   JS+WASM (32,487 in the inventory: `js.rs` 29,545 +
   `wasm.rs` 2,942; the current source `js.rs` is
   30,326 lines, so re-measure at slice planning),
   then 4c media codecs (19,350), 4d other pure
   engines (8,669). CSS grid as-is at 91.5%, gaps
   pinned, not improved toward Chrome.
