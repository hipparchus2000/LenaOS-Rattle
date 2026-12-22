# html — HTML parser, DOM and selector engine

**UNVERIFIED — not proved with Rattle.** Round 37 slice A
(21 Dec 2026) arena-ized the DOM (Jeff-approved, generation
handles, no user limit) to remove the round-35 attempt-4
blocker; the next proved attempt is the coordinator's VM
step. Never present this slice as verified. Converted
offline; no server was used. The differential tests *have*
been run against the contract-stripped Rust (recipe in the
test header): 179/179 passed 21 Dec 2026 after round 37
(160 round-35 expectations unchanged, 19 new arena boundary
checks) with `~/.cargo/bin/rustc --edition 2021 -O` and in
an overflow-checks build. The pre-arena owned-tree build
was also run as an oracle against the arena build on 4,287
inputs (hand cases, depth 510/511/512/513/600/1000 and
sibling 4999/5000/5001 boundaries, every prefix of a
sample document, 2,000 seeded random-byte and 2,000
tag-soup inputs): serialization, text, element count,
doctype, scripts, stylesheets, fragment roots and 25
selector/tag/class/id queries identical on all 4,287.
That proves behaviour preservation; it proves nothing
about the Rattle contracts. Note the generated-build
dependency: this component carries `Image` (from the image
component) as a boundary type, so a proved build of html
depends on the image component's proved status.

Round 37 proved-fix iteration 9 (21 Dec 2026, log
`r37-html-12`, 3 errors; build/create_test_document
now pass): the last three are the slot-chain goals
(alloc reuse, get_mut Some, get_mut None-inl).
`grind only` over the exact chain still did not look
into the connecting terms themselves --
`set deref_mut.result.old index slot.new`,
`length deref_mut.result.old`,
`length_in DomSlot-Value deref_mut.result.new` --
countermodels length 1, index 0, NthSlot = none.
The log's instruction is to list a lemma about the
terms it did not look into, or take `only` out; both
done: `get_elem_set_same` / `length_set` /
`get_elem_some_length` proved in proofs by induction
(the `get_elem_append_length` pattern) and listed
instantiated at the exact set/length terms the log
names, and the three calls drop `only` (elim branch
equations and every listed instance kept, plus
steps). Passing `grind only` calls untouched.
No clause weakened, no src change.
Preflight html: 23 clauses, 0 errors, 0 warnings.
Differential re-run: 179/179 (release and
overflow-checks). Still UNVERIFIED
-- next proved attempt is the coordinator's VM step.

Round 37 proved-fix iteration 8 (21 Dec 2026, log
`r37-html-11`, 5 errors; element/element_mut/
text_content/build-inl now pass): alloc reuse and
get_mut (both components) still abstract the
deref_mut has_elements / slice get_mut GetsOr chain
under full grind (countermodels: length 1, index 0,
NthSlot = none). get_mut's branch equations
(in-Some.is, if-generation-generation.is, as_mut
found/updates, end-slot, value-2-is, end-value)
live inside after-match-get_mut.branch and were
never named by any listed instance, so get_mut now
elims the branch in both components (iteration 7's
pattern) and the slot field is `grind only` over
the exact chain; alloc reuse likewise grind only,
now including in-Some-get_mut.is. build inr uses
the branch fields the log lists: witness
borrow-set_html_root-in-None.new (no borrow-e),
set_html_root-in-None ensures. create_test_document
writes its root through set_html_root (identical
tag/children) so the witness is the named
borrow-set_html_root.new, HandleIsElement from
alloc-root ensures applied, length from
set_html_root ensures.1. No clause weakened.
Preflight html: 23 clauses, 0 errors, 0 warnings.
Differential re-run: 179/179 (release and
overflow-checks). Still UNVERIFIED
-- next proved attempt is the coordinator's VM step.

Round 37 proved-fix iteration 6 (21 Dec 2026, log
`r37-html-9`, 9 errors; alloc push arm and get_attr
now pass, build RootTwoChildren regressed): 3 errors
are ill-typed `ensures.value.0/.1` -- the log shows
`ensures.value` is the first ensures clause alone (a
function), so get/get_mut's second (None) clause was
never nameable at the element/element_mut/
text_content call sites that need it (countermodels:
`get.result = none` with a live HandleIsElement
witness, contradicting only the None clause; that is
why listing `ensures.value` in iterations 3-4 never
helped). Each Some/None pair is now one `×` ensures
clause -- same conjunction, neither component
weakened -- so `ensures.value.0/.1` are the two
components, and the four proof answers are tuples of
the component proofs. The slot-chain goals (alloc
reuse arm, get_mut both components) list the
instances the log names as untaken
(`ranges-*.self-*-facts.1`), deref_mut's
`range-last_length`/`range-length` (the length terms
grind did not look into), and unfold the slice-model
definitions the known dump names
(`Self-DerefSlice.has_elements`, `specs.slice.GetsOr`,
`I-SliceIndex.fits/picks/is_kept`) -- the chain from
`NthSlot self.new.slots` through end-self,
has_elements and GetsOr to the get_mut result is
exactly those definitions. Build: RootTwoChildren
gets the replicate/zip_with/usize_bits unfolding the
log hints at, RootTagIsHtml lists the element_mut
match branch for witness case-split, and tag+children
are written through one `set_html_root` helper whose
ensures is the `×` of both clause facts, as the last
write in both arms (same assignments/values).
create_test_document allocs its root with children
preset instead of the element_mut/alloc match
(identical arena: same allocation order, slot,
generation and fields). No clause weakened (23
clauses after the four merges). Preflight html: 23
clauses, 0 errors, 0 warnings. Differential re-run:
179/179 (release and overflow-checks). Still
UNVERIFIED -- next proved attempt is the
coordinator's VM step.

Round 37 proved-fix iteration 5 (21 Dec 2026, log
`r37-html-8`, 9 errors): countermodels showed grind
abstracting away the connecting terms -- the append in
alloc's push arm, has_elements/GetsOr in get_mut, and
the second (None) ensures clause in element/
element_mut/text_content (listing `ensures.value`, the
product, took no instance of either component). Fixes:
alloc push lists an instantiated
`get_elem_append_length` lemma (proved in proofs by
induction); get_mut arms list
`deref_mut.ensures.before/.after`, the GetsOr ensures
and end-slot/end-self; element/element_mut/text_content
list `ensures.value.0/.1` with the witness `h`; build's
RootTagIsHtml tag write goes through
`set_html_root_tag`, whose ensures states the byte list
directly instead of String::from's from_gives in both
arms (same assignment/value); get_attr's witness tuple
nests `(k, (i, p, grind, grind, grind))` as instructed.
No clause weakened (one clause added, the helper's).
Preflight html: 27 clauses, 0 errors, 0 warnings.
Differential re-run: 179/179 (release and
overflow-checks). Still UNVERIFIED -- next proved
attempt is the coordinator's VM step.

Round 37 proved-fix iteration 4 (21 Dec 2026, log
`r37-html-7`, 10 errors; iteration 3's unfolding/
instance additions changed nothing, and the get_attr
measure fix exposed its returns-then-eq goal): the
log's instruction for the 5 value-field refusals is
"write each value, and call grind for each other
field", so alloc (both arms) and get_mut write the
slot witness as a record and grind the fields,
listing the ensures instances connecting the slot
list to the operation (get_mut/deref_mut/push/len/
end-slot/end-self). The 4 no-proof goals
(get_mut/element/element_mut None arms, text_content)
introduce their binders by lambda and grind with the
introduced witness `h` plus the relevant ensures
instance -- grind had taken no instance of a
universal hypothesis with the witness uninstantiated;
iteration 3's `ranges.*-free-facts.1` instances were
free-list facts, irrelevant to slot resolution, and
are dropped. get_attr writes its AttrMember witness
(k = matched pair's key, i = loop index, p = pair).
Two goals were abstractly unprovable as shaped, not
merely unproved: build RootTagIsHtml in the alloc
arm, where `Element::new("html")`'s tag is opaque
(Element::new has no ensures; children, written in
both arms, proved as RootTwoChildren) -- src now
writes `e.tag = String::from("html")` in both arms,
identical value; and create_test_document, whose
if-let left element_mut's None arm to refute --
src now uses build's match/alloc-arm shape, None
arm unreachable on real paths, behaviour identical.
No clause weakened. Preflight html: 26 clauses,
0 errors, 0 warnings. Differential re-run: 179/179
(release and overflow-checks). Still UNVERIFIED --
next proved attempt is the coordinator's VM step.

Round 37 proved-fix iteration 3 (21 Dec 2026, log
`r37-html-5`, 10 errors): `get_attr`'s loop measure
drops the `.now` (in a measure a reference stands for
what it points to now). The other 9 are the structural
grind answers in `proofs/Lib.antt`: 5 value-field
refusals (alloc x2, get_mut, build RootTagIsHtml,
create_test_document -- no witness value at which the
later fields prove while the Vec/String model encoding
is opaque) and 4 no-proof goals (get_mut/element/
element_mut None arms, text_content). Each failing goal
now names the encoding definitions the log said do not
unfold there (`replicate`, `zip_with`, and `usize_bits`
imported from `RattleSpecs.ThisTarget` directly, the
ai-math round-24 pattern), and the 4 no-proof goals
list the instance the log said the first search took
none of (`known.get.ensures.value` /
`known.get_mut.ensures.value` for the element/
element_mut None arms, `known.ranges.self-free-facts.1`
for get_mut's None arm, `known.ranges.arena-free-facts.1`
plus `known.element.ensures.value` for text_content).
The 4 answers that passed (create_element, get None
arm, contains_amp false arm, build RootTwoChildren)
are untouched. No clause weakened, no src change.
Preflight html: 26 clauses, 0 errors, 0 warnings.
Differential re-run: 179/179 (release and
overflow-checks). Still UNVERIFIED — the next proved
attempt is the coordinator's VM step.

Round 37 proved-fix iteration 2 (21 Dec 2026, log
`r37-html-4`, 13 errors): `get_attr`'s missing
`loop-i-measure` added (`length attributes - i`).
The 9 structural goal errors (alloc ×2 arms, get,
get_mut ×2, element, element_mut, contains_amp false
arm, build ×2, create_test_document, text_content)
get explicit grind answers in `proofs/Lib.antt`:
`grind (with_lists, elements) steps 12800000` with
every specs abbrev the goal mentions on the unfolding
line (the default tactic does not unfold
HandleIsElement/HandleIsNode/RootTagIsHtml/etc.;
elements is the x25519 get_elem?-over-set/push
ruleset for the slot reasoning). Two goals were
**false abstractly as stated**, not merely unproved:
`create_test_document` — `element_mut(root)` could
return None in the contract model because no clause
said the `create_element` handle resolves, and
element_mut's None clause then refutes
RootTwoChildren; fixed by a `HandleResolves` ensures
on `create_element` (proved from alloc's ensures at
the Element::new witness, its own grind answer
added). Tokenizer fits/overflow goals —
`consume_until`/`parse_attr_value` slice
`input[start..pos]` panics abstractly when the
initial pos is past the input end, and `i + 1`/`i + 2`
overflow at `i = length = 2^64 - 1` in the model, so
no reachable-state invariant proves them; fixed with
`get(..).unwrap_or(&[])` slices and saturating scan
arithmetic/get-indexing in tokenize's comment/CDATA/
PI scans, identical on every reachable path.
alloc's premise restated as `specs.NodeIsElement`
(same proposition; preflight's bare-variant check
misread `types.Node-Type.Element` as `Type.Element`
and errored on the pre-existing clause). No clause
weakened. Preflight html: 26 clauses, 0 errors,
0 warnings. Differential re-run: 179/179 (release
and overflow-checks). Still UNVERIFIED — the next
proved attempt is the coordinator's VM step.

Round 37 proved-fix iteration (21 Dec 2026, log
`r37-html6`, 27 errors = 3 ill-typed clause forms each
reported twice + 21 functions with unproved goals):
ill-typed forms restated with the same propositions
(`length self.now.input.now`, `self.new.pos ≡
self.old.pos`, `a ≡ pos 0`). One clause was **false as
stated**: `element_at` claimed an empty path always
returns the root, but a `Document` whose root handle is
stale (`NodeHandle::invalid()`) or denotes a text node
returns `None`; restated with the missing premise (root
denotes an element), the proposition `parse`/
`create_test_document` establish. No other clause
weakened. Goal fixes, all patterns from proved
components: ensures on `alloc`/`get`/`get_mut`/`element`/
`element_mut`/`DomBuilder::build`/`element_at_in`/
`contains_amp` so structural clauses follow at their
return sites (`build` restates the normalised
html>[head,body] root shape after `normalize_head_body`,
a no-op on reachable paths; `create_test_document`
writes children through `element_mut`, same allocation
order; `text_content` no-children wrapper early return
over a walk helper; `parse_fragment` clears roots on
empty input, reachable no-op); counted `get_attr`/
`contains_amp` loops with `proofs/Invariants.antt`
invariants and index-form `AttrMember`/`ContainsAmp`
plus `get_elem?`-defined `NthSlot` in specs (same
propositions, x25519 pattern); saturating arithmetic
where the bound is a length the tactic cannot carry
(counters, raw-text/css-escape/i64/compound-depth
arithmetic — identical on reachable values);
`get(..).unwrap_or(..)` slices instead of indexing
slices whose `fits` goal is undischarged (identical
where the slice fitted, i.e. every reachable path);
`match` instead of `and_then`/`filter`/`map`/`any`
closures whose precondition is known at the call site
but not in the closure contract (`decode_entities`,
`match_part`); `alloc` discarding a forged free-list
entry via `get_mut` instead of panicking on
`slots[index]` (unreachable through the API);
`+ Unconditional` on `walk_descendants`/`find_first_from`
callbacks (hid-report/wasm pattern, deviation D4 in the
source header; LenaOS keeps plain `dyn FnMut`/`Fn`).
Default tactic `with_lists` (regex pattern). Preflight
html: 25 clauses, 0 errors, 0 warnings. Differential
re-run after the fix iteration: 179/179 (release and
overflow-checks). Still UNVERIFIED — the next proved
attempt is the coordinator's VM step; if goals remain
they should land in the new ensures bodies
(alloc/get/element_mut slot reasoning) or the two
counted-loop invariants, with propositions intact.

Round 37 slice A (21 Dec 2026, Jeff-approved arena DOM both
sides, generation handles, no user limit; this slice is the
html component plus the LenaOS migration map — LenaOS
itself is not migrated here, see `ARENA-MIGRATION.md` for
the counted usage inventory and migration order):
`Document` owns a `DomArena`; `Element.children` is
`Vec<NodeHandle>` (index + generation), `Node` is flat,
and the private selector AST is arena-flattened the same
way (`SelectorArena`), so no recursive type remains in the
component and Element's fields project in specs again.
Removing a node bumps its slot generation (u64::MAX slots
retire rather than wrap), stale/forged handles resolve to
None everywhere, detach keeps a node live (DOM semantics)
while `remove`/`free_subtree` invalidate, append/insert
guard against cycles, and every walk truncates a crafted
cycle at the repeated ancestor. There is no node-count
cap; the round-35 512 open-element depth cap is unchanged
behaviour. GUID `641bb45d-3f5d-5b0c-9f07-ba859d4ccd15`
and all 11 contract clauses preserved, none weakened:
clause propositions restated over arena resolution
(`RootTagIsHtml`/`RootTwoChildren`/`NoChildren` in
`specs/Lib.antt`, each adding the generation match the
owned tree had by construction). Preflight html: 11
clauses, 0 errors, 0 warnings.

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
  64, compounds per complex selector at 256. (Round 37:
  derived Clone/Drop no longer recurse either — the arena
  types are flat.)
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

- **Arena lifecycle is explicit**: detach keeps nodes live
  until `free_subtree`; a caller that never frees grows the
  arena for the document's lifetime (no cap by design).
  Crafted cycles (children written directly, bypassing
  `append_child`'s guard) truncate in every walk; a shared
  DAG subtree counts/serializes per occurrence. No caps on
  input size, attribute count, sibling or node count
  (tests: 5,000 siblings, 500 attrs, 200k text, 100,001
  live nodes and 100,001 reuse cycles — all fine).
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

- `src/lib.rt` — the translation, round-35 fixes and the
  round-37 arena DOM + selector arena in its header.
- `specs/Lib.antt` — contract vocabulary (round 37):
  `AttrMember`, `ContainsAmp` unchanged; `NthSlot`,
  `HandleIsElement`, `RootTagIsHtml`, `RootTwoChildren`,
  `NoChildren` state the original tag/children
  propositions over arena resolution.
- `ARENA-MIGRATION.md` — LenaOS counterpart inventory
  (counted per file in `~/workspace/lenaos-bugfix`) and
  the migration order for html.rs → css → layout → mod →
  js, with the detached-tree and lifecycle decisions.
- `tests/differential.rs` — 179 checks: the 160 round-35
  hand-computed DOM/serialization expectations (access
  path moved to handles, expectations unchanged) plus 19
  arena boundary checks (generation issue/bump/neighbours,
  index boundaries, double-remove, 100,001 reuse cycles
  and live nodes, detach-vs-free, cycle guards, crafted
  cycle walks, DAG sharing, clone independence,
  fragment import, stale-handle-everywhere). Run against
  stripped Rust, 179/179 passed (release and
  overflow-checks). `tests/lib.rs` is generated by the
  recipe and deleted afterwards. The LenaOS side has the
  matching host regression at
  `tests/rattle_round35_html_host_test.rs` in LenaOS
  (142 checks, still owned-tree API until the LenaOS
  migration slice).

## Compile-later checklist (VM session)

1. Round 37 removed the attempt-4 blocker by construction
   (no recursive type remains; Element is a record). The
   next proved attempt must confirm, in order: (a) the
   generated type names in `specs/Lib.antt`
   (`Rattle.html.types.Document-Type` / `DomArena-Type` /
   `DomSlot-Type` / `NodeHandle-Type` / `Element-Type` and
   the `Node-Type.Element` constructor) elaborate; (b) the
   `NthSlot`/`HandleIsElement` predicates and the three
   restated clauses discharge against the builder/
   normalize bodies (alloc + normalize is the proof work:
   root tag html, exactly head+body children); (c) derives
   on the flat arena/selector types need no size measure.
   If (a) fails, fix names in specs only — do not weaken
   propositions. If (b) fails, the error should land in
   the parse/create_test_document/text_content goals with
   the propositions intact.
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
5. LenaOS migration per `ARENA-MIGRATION.md` is a separate
   slice (html.rs copy-back, then css/layout/mod/js);
   until it lands, the two sides differ in API shape by
   design and the GUID link is the traceability anchor.
