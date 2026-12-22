# css — CSS parser, cascade, @supports/@media, lengths/colours

Round 37 slice C (21 Dec 2026): dependency audit vs pending html arena; clause fixes (rgb ensures was on rgba, parse existential `→`→`×`) and both-sides panic fixes (`clamp()` min>max now CSS max(min,min(val,max)), `#`-hex multibyte returns None; pins inverted). Remaining panic pin: hand-built empty Selector only.

Round 37 proved-build fix (21 Dec 2026, log r37-css2, 49 errors):
println IO removed (apply_styles/init, parse_viewport
#[unconfined] dropped), ptr::eq first-legend check replaced by
element-sibling-index comparison, nth_matches clause numeral
`pos 0` (parameter renamed position) + i64 arithmetic, saturating
counters/depth/order/specificity, get()-slicing throughout the
goal sites, bound-guarded float helpers (pdf pattern: NaN->low
bound, inf clamps; non-finite hues/lengths now clamp instead of
NaN-poisoning), trunc_u8 from IEEE bits, empty/inconsistent
hand-built Selector matches nothing instead of panicking (pins
inverted). No clause weakened. Same edits applied to the css
copy embedded in components/layout. Preflight PASS (css+layout);
differential css 166/166, layout 501/501 (stripped Rust).

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 166/166 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts. CSS grid was at 91.5% in LenaOS (Jeff, 20 Dec
2026); translated as-is, gaps pinned, **not** improved toward
Chrome. In this file grid is only `@supports` validation plus
pass-through storage — grid layout itself is in `layout.rs`,
outside this tranche.

**The headline findings are cascade/var() semantics and three
reachable panics, not the parser.** The parser never errors:
garbage is skipped, a rule with one invalid selector-list
member keeps the valid members, empty rules vanish, unknown
and even digit-leading properties (`9bad`) are stored, and
every declaration value is raw `Value::Keyword` text. There
is no inheritance in this file — `declarations_for` returns
matching author rules + inline `style` + JS overrides only
(inherited properties are layout's job; only custom
properties flow). The cascade sort is (important, layer,
specificity, order) with author < inline < JS, so a JS
override loses to any `!important` declaration, and
`order = rule_idx*4096 + decl_idx` interleaves a rule with
more than 4096 declarations into the next rule. Custom
property names are lowercased at parse (`--MyVar` →
`--myvar`) but `var()` lookup is case-sensitive and only
lowercase `var(` is recognised, so `var(--MyVar)` substitutes
empty text; unknown vars also substitute empty (not
invalid-at-computed-value-time) and cyclic vars are left in
place after 8 passes. Panics pinned with `catch_unwind`:
`Cascade::matches` on a hand-built `Selector` with no
compounds or too few combinators (pub fields; parsed
selectors cannot do this), `eval_length` `clamp()` with
min > max (`f32::clamp` panics), and `Color::parse("#éx")`
slicing inside a multi-byte char. Smaller pins: media-query
`rem` is broken (`10rem` → `"10r"` → 0, so
`(min-width: 100rem)` matches a 1024px viewport);
`@layer`/`@container`/`@scope` blocks are skipped whole
(deliberate); grid shorthands are never expanded
(`grid-column`, `grid-template-*` pass through raw,
`grid-gap` unexpanded while `gap` expands) and
`@supports` accepts `repeat(foo)`/`minmax(foo)` on shape
alone while rejecting `subgrid`; `flex: 0 0 4` pushes
grow/shrink then returns without basis; non-ASCII inside a
string literal is mangled byte-by-byte by `strip_comments`;
the declarations cache can serve stale `:focus-within`
results when a descendant gains `autofocus` (`:has` disables
the cache); `content_urls` returns background URLs too.
Fixing any of this is a LenaOS source change for Jeff to
commission, not a translation change; the translation is
verbatim.

This is the CSS half of the browser stack: parsing,
selector matching, cascade, shorthand expansion, `var()`,
`calc()`/`min()`/`max()`/`clamp()` lengths, colours,
`@media`/`@supports` evaluation. The linking server owns
the DOM, stylesheet fetching and font metrics (boundary
types in `src/lib.rt`); layout/paint consume the cascade
output elsewhere.

AI tranche 4a (20 Dec 2026): the CSS engine as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`).
No syscalls in the component.

## Provenance

- Source: `kernel/src/common/browser/css.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  4,356 lines (verified by `wc -l`). Dependencies:
  `alloc`, `crate::browser::{html::{Document, Element,
  Node}, BrowserError}`, `crate::println`, `spin::Mutex`,
  and `crate::drivers::vesa` font metrics for the `ch`
  unit. No `unsafe` in the source (the word occurs only
  as the CSS `unsafe` alignment keyword).
- Converted: the whole file — selector/compound/pseudo
  types, `Color`, splitting helpers, `@supports`
  validation, stylesheet/declaration/selector parsing
  (incl. nesting), media queries, `Cascade` (build, cache,
  matching incl. `:has`/`:lang`/`:dir`/disabled,
  declarations for element and pseudo-element),
  `element_siblings`, `resolve_vars`, `expand_declaration`,
  `parse_length_token`, `eval_length`, `value_to_string`,
  `apply_styles`, `init`, `image_urls`/`content_urls` —
  verbatim bodies/constants. Extraction was mechanical; a
  line check confirms every source body line (4,324 lines
  after the 32-line module doc, summarised in the header)
  is verbatim in `src/lib.rt` apart from the deviations
  below (10 non-verbatim lines: the 5 removed host-edge
  `use` lines and 5 function signatures that gained
  contract clauses).
- Omitted/stubbed: only host edges (D2). Grid layout,
  layout/paint consumption and HTML parsing are other
  files, not omitted parts of this one.
- Deviations: D1 `alloc::` → `std::` everywhere. D2 host
  edges replaced by a marked BOUNDARY block so the
  stripped file compiles standalone: (a) `Document`/
  `Element`/`Node`/`StylesheetRef`/`BrowserError`
  duplicated from `html.rs`/`mod.rs`, reduced to the
  fields `css.rs` reads (`get_attr` verbatim, `Element::new`
  adapted); (b) `spin::Mutex` → local wrapper over
  `std::sync::Mutex` with the same `new`/`lock` surface
  (poisoned lock panics on unwrap where spin would spin);
  (c) `crate::drivers::vesa` → local font-metric stub
  (no atlas/vector face, `prop_advance('0') = 7`), so
  stripped `1ch = 0.525em` is a boundary value, not
  source behaviour — the real engine measures the actual
  '0' glyph; (d) `crate::println` dropped, the two
  `println!` calls resolve to `std::println` (host logging
  edge to wire in Rattle). D3 5 single-line `ensures`
  clauses and 4 `#[total]` marks added (`#[total]` only
  on non-allocating, non-panicking `rgb`, `rgba`,
  `nth_matches`, `is_box_longhand`). Contracts claim only
  `parse` always `Ok`, empty media query true, `rgb`/`rgba`
  field identity and the `nth_matches` a=0 case — no CSS
  conformance is claimed.

## Limits and bugs preserved (honest list)

- **Parser/cascade** (above): never errors, invalid
  selector-list members dropped individually, no
  inheritance here, JS overrides lose to `!important`,
  4096-declaration order overflow, empty JS value removes
  inline declarations (partial shorthand keeps surviving
  longhands).
- **Custom properties:** name lowercasing vs case-sensitive
  `var()` lookup, uppercase `VAR(` unresolved, unknown →
  empty, 8-pass cap leaves cycles, `:root` vars only from
  single-compound `:root` rules, duplicates kept, last wins.
- **Grid as-is:** no grid shorthand expansion, `@supports`
  track-list validation is shape-only (`repeat(foo)`
  passes), `subgrid`/`masonry` and slash in
  `grid-template-columns` rejected; nothing here lays out.
- **At-rules/media/supports:** `@layer`/`@container`/
  `@scope`/`@keyframes`/`@font-face` skipped whole,
  `@import` not fetched, `@media`/`@supports` evaluated at
  parse time and discarded if non-matching; media `rem`
  broken, range syntax false, invalid orientation treated
  as landscape, colour scheme light, reduced-motion
  `reduce` true; `@supports` mixed and/or malformed,
  known property + `var(--x)` always true, CSS-wide
  keywords rescue only known properties.
- **Selectors:** leading/trailing/double combinators
  dropped or overwritten, second type selector wins,
  invalid `:nth-child()` → (0,0) never matches, `:not()`
  empty matches everything, `:is()` empty nothing, unknown
  pseudos never match but count for specificity;
  `:where` 0, `:is`/`:not`/`:has` max argument.
- **Panics:** hand-built empty/inconsistent `Selector` in
  `matches`, `clamp()` min > max, `#`-hex slicing a
  multi-byte char — all pinned, none reachable from parsed
  selectors alone.
- **Lengths/colours/shorthands:** unitless = px,
  `parse_length_token` no exponent (`1e2px` → 1, unit
  `e2px`) and tolerates `5 px`; `calc` div-by-zero and
  unknown unit are `None`; `rgb()` fifth component loses
  alpha, invalid alpha → 255, channels clamp, `hsl` hue
  deg/bare only; margin etc. truncate past 4 tokens,
  `border-radius` first radius only, `background` keeps
  raw + first colour token, `flex: 0 0 4` partial push,
  negative flex factor returns nothing, `gap`/`overflow`
  ignore extra tokens.
- **Text/cache/urls:** `strip_comments` mangles non-ASCII
  in strings and escaped quotes end strings early;
  declarations-cache key misses deep descendants
  (`:focus-within`/`autofocus` staleness pinned);
  `cached_from_document` is a one-entry global FNV cache;
  `image_urls` groups by property not source order, dedups,
  excludes `data:`; `content_urls` is an alias returning
  background URLs too; `apply_styles` does not mutate the
  document.

## Files

- `src/lib.rt` — the translation (4,660 lines), findings
  in its header.
- `tests/differential.rs` — 166 checks: parse recovery and
  at-rules/nesting, specificity tuples, cascade
  specificity/order/`!important`/inline/JS layers and
  removal, combinator/nth/attribute/`:has`/pseudo-element/
  `:root`/`:empty`/`:checked`/`:disabled`/`:lang`/`:dir`
  matching, `var()` case/fallback/cycle, shorthand
  expansion incl. grid pass-through, `@supports` incl.
  grid shape-only validation, media queries incl. broken
  `rem`, colours, lengths/`calc`/`clamp`, splitting, image
  URLs, the three panic pins, cache staleness, order
  overflow, sheet dedup. Run against stripped Rust,
  166/166 passed. `tests/lib.rs` is generated by the
  recipe in the test header and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Stylesheet`
   model reference in the `parse` clause; adjust syntax,
   not semantics.
2. Decide with Jeff whether the findings (var() case
   mismatch, media `rem`, `clamp` panic, cache staleness,
   grid expansion) get fixed in the LenaOS source first —
   then re-translate and invert the finding pins — or
   proved as-is. The real DOM/font boundary (attribute
   casing from the HTML parser, actual `ch` advance)
   belongs in that session too.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz stylesheet/selector text differentially
   against the Rust original (the panic pins are the
   first fuzz targets).
