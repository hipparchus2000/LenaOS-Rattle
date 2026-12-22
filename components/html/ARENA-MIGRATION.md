# Arena DOM — LenaOS migration map (round 37 slice A)

Status: the arena is implemented in this component
(`src/lib.rt`, differential 179/179, old-tree oracle
4,287/4,287 identical). LenaOS itself is **not** migrated
in this slice — full both-sides is too large for one slice
and faking it would be worse than mapping it. This file is
the precise map for the LenaOS side, counted 21 Dec 2026
in `~/workspace/lenaos-bugfix` (the only clone carrying
the round-35 `MAX_DOM_DEPTH` html.rs; GUID
`641bb45d-3f5d-5b0c-9f07-ba859d4ccd15` in both files).

## The new shape (what LenaOS html.rs becomes)

- `NodeHandle { index: usize, generation: u64 }` — Copy.
  Generation 0 never issued; `NodeHandle::invalid()` never
  resolves.
- `DomArena { slots, free }` — `alloc`/`create_element`/
  `create_text`/`create_comment`, `get`/`get_mut`/
  `element`/`element_mut`/`is_live`, `remove` (bumps
  generation; u64::MAX slot retired, never wraps),
  `free_subtree`, `append_child`/`insert_child` (cycle
  guard, no implicit detach), `detach_child` (node stays
  live), `children`, `count_descendants`, `import_from`
  (deep copy across arenas, handles remapped). No
  node-count cap anywhere.
- `Element` — same fields, except
  `children: Vec<NodeHandle>`. `Element::new`/`get_attr`
  and `set_attr(&mut Element, …)` are unchanged.
- `Node::Element(Element) / Text / Comment` — flat.
- `Document { doctype, arena: DomArena, root: NodeHandle,
  scripts, stylesheets, fetched_images }`, plus
  `root_element()`/`element(h)`/`element_mut(h)`/
  `head()`/`body()`/`element_count()`.
- `Fragment { arena, roots: Vec<NodeHandle> }` from
  `parse_fragment`; import roots into the document arena
  before attaching.
- Signature moves (same names): `text_content(arena, h)`,
  `set_text_content(arena, h, text) -> bool`,
  `serialize_element/serialize_children/serialize_node
  (arena, h)`, `clone_element(arena, h, deep) ->
  Option<NodeHandle>`, `element_at(doc, path) ->
  Option<NodeHandle>`, `element_at_in(arena, h, rel)`,
  `element_at_mut/element_at_in_mut -> Option<&mut
  Element>`, `query_all_from/get_by_tag_from/
  get_by_class_from/find_by_id_from/find_first_tag_from
  (arena, scope, base, …)`. Document-wide `query_all`,
  `get_by_tag`, `get_by_class`, `find_by_id`,
  `find_first_tag`, `matches_path`, `closest_path`,
  `parse`, `create_test_document`, `decode_entities`,
  `init` keep their signatures.
- Semantics to carry over exactly: paths count
  text/comment nodes; detach ≠ free (detached nodes stay
  live until `free_subtree`); `set_text_content` detaches
  old children live; clone carries computed styles/image,
  drops iframe content, #text/#comment/#pi shallow clones
  keep children; crafted cycles truncate at the repeated
  ancestor in every walk; a shared (DAG) subtree counts /
  serializes once per occurrence; stale handles yield
  `""`/`0`/`None`/`false`, never alias a reused slot.
- The 512 open-element parser depth cap, 64 selector
  nesting cap and 256 compound cap are unchanged
  behaviour, not arena limits.

## Where LenaOS uses the DOM (counted, not estimated)

| file | lines | html:: lines | Element lines | Node:: | .children | .root |
|---|---|---|---|---|---|---|
| kernel/src/common/browser/js.rs | 30,690 | 290 | 442 | 218 | 132 | 11 |
| kernel/src/common/browser/mod.rs | 5,584 | 53 | 65 | 12 | 16 | 14 |
| kernel/src/common/browser/css.rs | 4,357 | 1 | 31 | 13 | 10 | 2 |
| kernel/src/common/browser/layout.rs | 35,049 | 1 | 21 | 12 | 788* | 2 |
| tests/rattle_round35_html_host_test.rs | 529 | 1 | 19 | 12 | 14 | 10 |
| tests/browser-compliance/harness/src/main.rs | 1,623 | 16 | 10 | 7 | 7 | 7 |

*layout's 788 `.children` are overwhelmingly its own
layout-box tree, not DOM children; its DOM surface is the
21 Element lines. render.rs has no DOM surface at all.
`html::` occurrences across js.rs+mod.rs: Node 154,
Element 69, set_attr 27, text_content 23, element_at_mut
16, find_first_tag 11, element_at 8, parse_fragment 7,
set_text_content 6, clone_element 4, Document 4, parse 3,
serialize_element/query_all_from/query_all/matches_path/
find_first_tag_from/find_by_id_from/find_by_id 2 each,
serialize_children/get_by_tag/init/element_at_in_mut/
element_at_in/closest_path 1 each. js.rs alone has 92
children-mutation sites (push/insert/remove/retain/
clear/drain/append/extend/pop/truncate/assign).

## Migration order (each step compilable, tests green)

1. **html.rs** — replace with this component's bodies
   (alloc:: for std::, host BrowserError/Image edges back
   to `crate::browser::…`, GUID line kept). The component
   is the translation of this file, so this is a copy-back
   with those mechanical reversals, then
   `tests/rattle_round35_html_host_test.rs` updated to
   handles (its 142 checks, expectations unchanged) plus
   the 19 arena boundary checks ported.
2. **css.rs** (read-only) — `ElemCtx<'a>` holds
   `&'a Element` + ancestors; become `(arena, handle)`
   contexts or keep `&Element` for the element itself and
   resolve children through the arena where it walks
   (`walk`, `mix_elem`, `element_siblings`,
   `has_autofocus`, `is_disabled` legend scan). Selector
   matching itself only reads tag/attributes/children
   handles. No mutation sites.
3. **layout.rs** (read-only over DOM) — entry points
   taking `&Element`/`&Document` gain the arena; child
   iteration resolves handles; `text_content(elem)` at
   line 3498 is a local recursive copy — replace with
   `html::text_content(arena, h)` (also removes a
   recursion the arena walks already bound). Writes to
   `computed_styles`/`image`/`image_src` (9 sites) go
   through `arena.element_mut(h)`.
4. **mod.rs** (browser shell) — `element_at_mut` callers
   (13) keep working via the new `Option<&mut Element>`;
   root traversals for image/iframe fill (15
   computed_styles/image/iframe sites) resolve handles;
   `parse_fragment` consumers import roots into
   `doc.arena` then append. Document ownership
   (`Arc<Mutex<Document>>`) is unchanged — the arena
   moves inside Document.
5. **js.rs** (the large one, do last, in sub-slices) —
   - `detached: BTreeMap<u32, html::Element>` (line 1890)
     becomes `BTreeMap<u32, NodeHandle>` into the owner
     document's arena (owner tracking already exists,
     line 2029); detached paths (`"d3/0/1"`) resolve with
     `element_at_in(arena, handle, rel)`. Detached nodes
     are then ordinary live arena nodes: append = detach
     from old parent + `append_child`, no tree move.
   - The 92 children-mutation sites become
     `append_child`/`insert_child`/`detach_child`/
     children-vec edits through `element_mut(h)`, with
     the cycle guard replacing the owned tree's
     structural impossibility. HierarchyRequestError
     paths map to the `false` returns.
   - `html::Node` constructions (154) become
     `create_element/create_text/create_comment` allocs;
     pattern matches on `Node::Element(e)` become
     `arena.element(h)` / `arena.get(h)`.
   - Removal semantics: DOM removeChild = `detach_child`
     (wrapper keeps the handle, node stays live);
     `free_subtree` only where the JS layer knows the
     node is dead (detached-cycle sweep, document
     teardown) — that is where generations bump and stale
     JS wrappers start resolving to None instead of
     aliasing. Do not free on detach.
   - innerHTML: `parse_fragment` (7 sites) → import roots
     → replace children; outerHTML/serialize/textContent
     sites take `(arena, h)` per the signature table.
6. **Harness** — browser-compliance harness (16 html::
   lines) to handles; re-run WPT/compliance subsets that
   were green before, same expectations.

## Risks / decisions for the LenaOS slice

- Borrow discipline: `&Element` held across an arena
  mutation no longer compiles; sites that read-then-mutate
  must clone the small field (tag/attrs) or re-resolve by
  handle. This is the bulk of the js.rs work, not the
  renames.
- Parent pointers still do not exist; anything that
  walked up via paths keeps doing so, or js.rs adds its
  own handle→parent map. The arena deliberately does not
  grow one in this slice.
- Slot growth: detached-but-never-freed nodes accumulate
  in the document arena until teardown. The
  detached-cycle sweep is the place to `free_subtree`;
  measure live_count before/after in the soak.
- `Fragment.arena` still contains the wrapped
  html/head/body slots; only `roots` are imported. Fine
  as-is; freeing the wrapper slots is an optional tidy.
