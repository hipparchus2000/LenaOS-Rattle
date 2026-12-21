# html — HTML parser, DOM and selector engine

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 160/160 passed 21 Dec 2026 after round 35
with `~/.cargo/bin/rustc --edition 2021 -O` and in a debug
(overflow-checks) build. That proves the translated bodies
behave as the vectors expect; it proves nothing about the
Rattle contracts. Note the generated-build dependency: this
component carries `Image` (from the image component) as a
boundary type, so a proved build of html depends on the
image component's proved status.

Round 35 (21 Dec 2026, Jeff-commissioned source fixes applied
identically to LenaOS `kernel/src/common/browser/html.rs` and
this translation; GUID `641bb45d-3f5d-5b0c-9f07-ba859d4ccd15`
and every contract clause preserved, none weakened) fixed the
findings this README previously pinned:

- **Hang on unterminated start tag** — EOF inside a tag now
  discards the token and returns (`<div`, `<div a=`, `<div a="x`).
- **Unbounded DOM recursion** — 512 open-element depth cap,
  excess start tags flattened (children/text kept, end tag
  swallowed); count/text/serialize/walk/clone/find are
  iterative. The old 1,000-deep pin now expects 512 kept divs
  (515 elements with html/head/body), justified at
  `MAX_DOM_DEPTH` in the source. Selector nesting capped at
  64, compounds per complex selector at 256.
- **Selector panic / invalid selectors matching** —
  unterminated quoted attribute values and every invalid
  shape (`:not()`, `#`, `>p`, `p>`, `p,,div`, bad nth, ...)
  match nothing, including inside `:not()`; one bad list
  member invalidates the whole list. nth coefficients
  saturate at the i64 ends, matching is i128. `:has` gained
  `+`/`~` sibling modes.
- **Stray `<`** is literal text (`a < b>`, `<3>`); tag names
  allow `_:.`, attribute names `.@`.
- **Attributes** — whitespace around `=`, duplicates dropped
  after the first, nameless `=x` dropped, stray `/` is a
  separator (only `/>` self-closes).
- **Serialize injection** — crafted tag/attribute names,
  comment data and PI target/data are sanitised.
- **Entities** — numeric references to NUL/surrogates/
  out-of-range decode to U+FFFD at any digit length; literal
  NUL in text/attributes/raw text is U+FFFD.
- **Raw text** ends only at `</script` + delimiter
  (`</scriptx>` is script text); unclosed and
  ancestor-closed script/style are captured.
- **Foreign content case** — `foreignObject`, `viewBox` and
  the rest of the spec case-adjustment lists are restored in
  SVG/MathML, so the integration-point namespace switch
  works; selector/find tag matching is case-insensitive.
- **`rel`/`type` case** — `rel` is a case-insensitive token
  list (alternate stylesheet excluded), `type=module` is
  case-insensitive and trimmed.

Round 35 attempt 2 (21 Dec 2026): the proved build's
contracts step rejected 7 clause forms; all 7 restated, no
proposition weakened, bodies unchanged. The rejected forms
were false/ill-typed in the clause model, not in the bodies
(counterexamples are model-level): `∃ (k : String), (k, v) ∈
self.now.attributes` — existentials are `(k : T) × P` (the
fat-read-path form), `∈` is not in clause scope, and `v`
is a `&str` (`v.now` is its byte list), now `(k : List ℕ) ×
specs.AttrMember self.now k v.now`; `contains s '&'` —
`contains` not in scope and `result ≡ s` compared a
`String` with a `RefValue`, now `¬ specs.ContainsAmp s.now
→ result ≡ s.now`; `d.root.tag` / `(d.root).children` /
`elem.now.children` — the recursive `Element` is not a
record in the clause layer (`types.Element-Type` /
`Element-Value`), so the field propositions moved verbatim
into new `specs/Lib.antt` predicates over the generated
`Element` type (`TagIsHtml`, `TwoChildren`, `NoChildren`,
the fat/tlsf specs pattern; whether Element fields are
projectable in specs is what the next proved attempt must
confirm — if not, the error lands in those definitions
with the propositions intact, not dropped); `result ≡ Some
doc.root` — `doc` is a `&Document` RefValue (only `.now`)
and `result` is an `Option<&Element>`, now `(v : _) ×
result ≡ Some v × v.now ≡ doc.now.root`. Differential
re-run after the restatement: 160/160 (release and
overflow-checks); preflight html: 11 clauses, 0 errors,
0 warnings. Still UNVERIFIED — no proved build has passed.

Round 35 attempt 4 (21 Dec 2026): the contracts step's
only 4 errors are the `specs/Lib.antt` field projections
(`e.attributes`, `e.tag`, `e.children` ×2): "projects
from a record, but this has type `Element-Type`". So
`Element-Type` is the right model type name (no clause
site errored) but the mutually recursive Element/Node
type is abstract in specs too — the fat/tlsf record
pattern only covers non-recursive types, no `Model` impl
syntax or example exists in any component to copy (only
tlsf's comment naming it as a future proper fix), and
regex's arena pattern was for a private Node, whereas
Element/Node are the public DOM API. Blocker documented
in full at the top of `specs/Lib.antt`; clauses and
propositions left intact, none weakened. Unblocking
needs Rattle recursive-model support (Model/ghost field,
generated accessors, or an eliminator) or Jeff's decision
to arena-ize the DOM in LenaOS and here together.

The rest remains a small, deliberate subset of HTML tree
construction, with the gaps pinned: `parse` never returns
`Err`; no input-size/sibling/attribute-count caps; ~36 named
entities, semicolon required; no adoption agency or foster
parenting; `normalize_head_body` reorders stray content
before an explicit non-empty body to after it, and a second
`<html>` nests inside the body; any `<!...>` that is not a
comment/CDATA is an unparsed doctype (last wins); CDATA in
HTML content is literal text; `<?xml?>` is dropped but
`<?xml-stylesheet?>` kept as a `#pi` element; BOM stripped,
charset ignored, invalid UTF-8 lossy. DOM helpers: paths
count text/comment nodes, `+1`/`01` parse as indices,
`clone_element` carries computed styles/image but drops
iframe content, and `serialize_*` escapes script/style text
so it is not a round trip. Selectors: unknown/interactive
pseudos are invalid and match nothing, pseudo-elements match
their element, `:checked` also honours a `__checked`
attribute, query scope cannot match ancestors above the
scope, `:has` descendant depth is capped at 64.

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

## Limits preserved (honest list)

- **Derived Clone/Drop still recurse** on a crafted tree
  deeper than the parser's 512 cap; every helper in this
  component is iterative. No caps on input size, attribute
  count or sibling count (tests: 5,000 siblings, 500 attrs,
  200k text — all fine).
- **Tokenizer subset:** tag/attr name charsets, entity
  table/limits, CDATA-as-text, doctype/PI handling,
  self-closing semantics.
- **Tree construction subset:** implied closes with scope
  boundaries only; misnesting folds; head/body
  normalization reordering and second-`html` nesting;
  presence-only `async`/`defer`.
- **Helpers/selectors:** path index quirks,
  clone/serialize asymmetries, pseudo-class
  approximations (above).

## Files

- `src/lib.rt` — the translation (3,591 lines),
  round-35 fixes and remaining quirks in its header.
- `specs/Lib.antt` — contract vocabulary (attempt 2):
  `AttrMember`, `ContainsAmp`, `TagIsHtml`, `TwoChildren`,
  `NoChildren`, each the original clause proposition
  verbatim over the generated types.
- `tests/differential.rs` — 160 checks with hand-computed
  DOM/serialization expectations: skeleton/normalization,
  doctype/comment/PI/CDATA, tags/attributes (quoting,
  duplicates, malformed), void/self-closing, misnesting,
  implied closes, entities (named/numeric/malformed),
  raw text/RCDATA/pre, script/style capture, namespaces,
  DOM helpers, serialize/fragment/clone (including crafted
  injection), selectors (combinators, attribute ops, nth
  extremes, not/is/has, invalid shapes, scope, escapes),
  bounded scale/depth (512 cap), EOF-in-tag returns,
  every-prefix parsing and a seeded random corpus. Run
  against stripped Rust, 160/160 passed (release and
  debug/overflow-checks). `tests/lib.rs` is generated by
  the recipe and deleted afterwards. The LenaOS side has
  the matching host regression at
  `tests/rattle_round35_html_host_test.rs` in LenaOS
  (142 checks).

## Compile-later checklist (VM session)

1. BLOCKED (attempt 4, see above and `specs/Lib.antt`
   header): Element is abstract in specs too
   (`Element-Type` is not a record), so the four field
   projections cannot elaborate and html cannot pass the
   contracts step. Next step is Rattle recursive-model
   support (Model/ghost field, generated accessors, or
   an eliminator for `Element-Type`) or Jeff's decision
   to arena-ize the DOM both sides — not dropping or
   weakening the tag/children/attributes propositions.
2. Round 35 fixed the findings in the LenaOS source and
   this translation together and inverted the pins. A
   WHATWG html5lib-tests corpus as an external oracle
   belongs in the VM session too; expect the subset gaps
   above to show as failures there.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz document bytes and selector strings
   differentially against the Rust original.
