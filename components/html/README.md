# html — HTML parser, DOM and selector engine

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 149/149 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline finding is a hang: an unterminated start tag
never returns.** `parse_start_tag` at EOF loops forever —
the attribute name is empty, the progress guard consumes
`None`, and it repeats — so `<div`, `<`, `<div a`,
`<div a=` and `<div a="x` all spin (one case is executed
on a timed thread in the tests; the rest share the loop
and are deliberately not executed). A truncated page or a
fragment cut mid-tag therefore wedges the parser rather
than yielding a DOM. End tags, comments, doctype, PI and
CDATA at EOF all finish. Second: **there is no depth or
size cap anywhere** — the tree builder is iterative, but
`count_descendants`, `text_content`, `serialize_*`,
`walk_descendants`, `clone_element` and derived
Clone/Drop all recurse per nesting level, and selector
`:not/:is/:has` parsing recurses per nesting, so deeply
nested input is a stack-overflow (abort) risk in those
paths (by inspection; tests bound depth at 1,000).
Third: a selector with an unterminated quoted attribute
value (`[href="x]`) **panics** slicing past the end in
`parse_attr_sel` (pinned via `catch_unwind`). And `parse`
**never returns `Err`** — `BrowserError` is dead in this
component; any garbage yields some DOM.

The rest is a small, deliberate subset of HTML tree
construction, with the gaps pinned rather than fixed:
stray `<` swallows text (`a < b>` makes a `<b>` element,
`<3>` a tag named `3`; tag names are `[A-Za-z0-9-]` only,
so `<my_el>` is tag `my` with attr `_el` and
`foreignObject` lowercases to `foreignobject`, meaning
the SVG integration-point namespace switch can never
match); a space before `=` in an attribute breaks it
(`class = "x"` → `class=""` plus a nameless attr);
duplicate attributes are kept with first-wins lookup;
self-closing non-void elements really close; entities
are ~36 named plus numeric, semicolon required within
12 bytes, `&#0;` inserts a real NUL, unknown/surrogate/
out-of-range stay literal; raw text ends at the first
`</script` *prefix* (so `</scriptx>` ends it, is ignored
as a stray end tag, and following content lands inside
the still-open script); script/style capture misses a
sole unclosed top-level element and one closed by an
ancestor; `rel` must be exactly `stylesheet`, `type`
exactly `module`, `async`/`defer` by mere presence;
implied closes cover li/dt/dd/table/option/block-closes-p
but there is no adoption agency or foster parenting;
`normalize_head_body` reorders stray content before an
explicit non-empty body to after it, and a second
`<html>` nests inside the body; any `<!...>` that is not
a comment/CDATA is an unparsed doctype (last wins);
CDATA in HTML content is literal text; `<?xml?>` is
dropped but `<?xml-stylesheet?>` kept as a `#pi` element;
BOM stripped, charset ignored, invalid UTF-8 lossy.
DOM helpers: paths count text/comment nodes, `+1`/`01`
parse as indices, `find_first_tag` is case-sensitive
while `get_by_tag` lowercases, `clone_element` carries
computed styles/image but drops iframe content (against
its own doc comment), and `serialize_*` escapes
script/style text so it is not a round trip. Selectors:
unknown/interactive pseudos match nothing, pseudo-
elements match their element, `:checked` also honours a
`__checked` attribute, query scope cannot match
ancestors above the scope, `:has` depth is capped at 64.
Fixing any of this is a LenaOS source change for Jeff to
commission, not a translation change; the translation is
verbatim.

This is the browser's DOM half: the linking server hands
over document bytes and owns fetching (images, iframes,
external scripts), CSS layout and JS. The fields for
those (`fetched_images`, `image`, `image_src`,
`iframe_content`, `computed_styles`) are carried as
explicit state and never filled by `parse`.

AI tranche 4a (20 Dec 2026): the HTML component as a
Rattle userspace library for LenaOS running in userspace
within Unix/Linux (Hurd-style — `userspace/docs/
USERSPACE.md`). No syscalls; no file/network I/O in the
component.

## Provenance

- Source: `kernel/src/common/browser/html.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  2,378 lines (verified by `wc -l`). Host edges: only
  `crate::browser::BrowserError`,
  `crate::browser::image::Image` (behind `Arc`) and
  `crate::println` in `init()`. No `unsafe` in the
  source; none introduced (0 unsafe).
- Converted: the whole file — `Document`/`Element`/`Node`/
  `Script`/`StylesheetRef`, `Tokenizer`, `decode_entities`,
  `DomBuilder` + `normalize_head_body`, `parse`/`init`/
  `create_test_document`, path DOM helpers, serialize/
  escape, `parse_fragment`, and the full selector engine
  through `clone_element` — verbatim bodies/constants.
  Extraction was mechanical; a line check confirms every
  source line is verbatim in `src/lib.rt` apart from
  17 lines: the 2-line module doc, the 5 use lines
  (deviations D1/D2) and 9 signature lines whose `{`
  moved to make room for contract clauses, plus one
  blank line.
- Omitted/stubbed: nothing.
- Deviations: D1 `alloc::` → `std::` (use lines,
  `format!`/`vec!`, `sync::Arc`); `core::mem`/`core::ptr`
  kept as written. D2 host edges as boundaries:
  `BrowserError` (from `browser/mod.rs`) and `Image`
  struct + `Debug` (from `browser/image.rs`) duplicated
  verbatim in `src/lib.rt`, marked BOUNDARY, so the
  component compiles standalone stripped; `init()`'s
  `println!` is std. D3 11 single-line contract clauses
  and 3 `#[total]` marks added (`#[total]` only on the
  non-allocating, non-panicking `get_attr`,
  `Tokenizer::peek`/`next`). Contracts claim only plain
  structural facts — parse always Ok with an
  `html` root of exactly 2 children (head+body), empty
  cases, `get_attr` presence; "parses HTML per WHATWG"
  is **not** claimed, because the findings above break it.

## Limits and bugs preserved (honest list)

- **Hang on unterminated start tag** (above) — the one
  malformed-input class that neither errors nor returns.
- **Unbounded recursion** on deep DOMs/selectors in
  count/text/serialize/walk/clone/Drop (above); no caps
  on input size, attribute count or sibling count either
  (tests: 1,000 deep, 5,000 siblings, 500 attrs,
  200k text — all fine).
- **Selector panic** on unterminated quoted attr value.
- **Tokenizer subset:** tag/attr name charsets, stray-`<`
  swallowing, space-before-`=`, duplicate attrs,
  self-closing semantics, entity table/limits, raw-text
  prefix end, CDATA-as-text, doctype/PI handling.
- **Tree construction subset:** implied closes with scope
  boundaries only; misnesting folds; head/body
  normalization reordering and second-`html` nesting;
  script/style capture misses; exact-match
  `rel`/`type`, presence-only `async`/`defer`;
  `foreignObject` namespace switch unreachable.
- **Helpers/selectors:** path index quirks, case
  inconsistency in `find_first_tag`, clone/serialize
  asymmetries, pseudo-class approximations (above).

## Files

- `src/lib.rt` — the translation (2,595 lines), findings
  in its header.
- `tests/differential.rs` — 149 checks with hand-computed
  DOM/serialization expectations: skeleton/normalization,
  doctype/comment/PI/CDATA, tags/attributes (quoting,
  duplicates, malformed), void/self-closing, misnesting,
  implied closes, entities (named/numeric/malformed),
  raw text/RCDATA/pre, script/style capture, namespaces,
  DOM helpers, serialize/fragment/clone, selectors
  (combinators, attribute ops, nth, not/is/has, scope,
  escapes, the panic pin), bounded scale/depth, and the
  timed-thread hang pin. Run against stripped Rust,
  149/149 passed. `tests/lib.rs` is generated by the
  recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Document`
   model references in the parse clauses; adjust syntax,
   not semantics.
2. Decide with Jeff whether the findings (unterminated-
   tag hang first, then depth caps, selector panic,
   `foreignObject` case) get fixed in the LenaOS source
   first — then re-translate and invert the finding pins
   — or proved as-is. A WHATWG html5lib-tests corpus as
   an external oracle belongs in that session too; expect
   the subset gaps above to show as failures there.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz document bytes and selector strings
   differentially against the Rust original (with a
   timeout, per the hang).
