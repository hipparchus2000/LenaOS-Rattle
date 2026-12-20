# js — JavaScript engine (programme slices 1–10: core types + `impl JsContext` + promises/tokenizer/AST/parser + evaluator core + spread/member/DOM wrappers + window/style/events/native builtins + DOM helpers/WASM bridge/custom elements + DOM methods/window/postMessage + execute/init/Stage-70 web-API/native constructors, lines 1–26227)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 385/385 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O` (131 slice-1 checks +
45 slice-2 checks + 37 slice-3 checks + 31 slice-4 checks +
23 slice-5 checks + 27 slice-6 checks + 27 slice-7 checks +
20 slice-8 checks + 20 slice-9 checks + 24 slice-10 checks;
stub-shaped pins honestly re-pinned as member
access/binding/arguments, then window/native, then
Map/Set/RegExp/Symbol/Promise/prototype-method, then
DOM-method, then web-API/native-constructor behaviour
became real). That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**Headline findings.** Slice 10: storage/URL/history/
location, encodeURIComponent/atob, Date statics,
typed-array construction, the Error family
(`new Error('x').message` is `'x'`) and the other native
constructors are real now; global count 301 → 312 (the
11 typed-array globals). Findings:
**encodeURIComponent and encodeURI are the same
pct_encode** (encodeURI encodes `/`, both encode `!'()*`);
**decodeURI decodes `%2F`**; **atob ignores invalid
characters, btoa encodes UTF-8 bytes** (U+00E9 → `w6k=`,
JS Latin-1 `6Q==`); **`storage.length` is a function**;
**URLSearchParams toString uses `%20` not `+` and `set()`
moves the key to the end**; **`new URL('not a url')` does
not throw** (href verbatim, protocol `:`, origin
`null`), and location with no base has protocol `:`;
**history starts length 1 with an empty stack** (first
pushState keeps length 1, popstate never dispatched);
**`String.fromCodePoint(0x1F600).length` is 1**,
`fromCharCode(-1)` is NUL; **`Object(5)` is `{}`**;
**DOMException default name is `"DOMException"`**;
**Uint8Clamped rounds via round_js** (2.5 → 3);
**crypto.randomUUID rides the fixed-seed random**.
Stub-shaped here, pinned as such: Date/typed-array/
ArrayBuffer property access (`getTime`, `length`,
`byteLength`) via `builtin_object_get`, stream/
mutation-observer/FileReader/DOMParser/XMLSerializer/
audio handlers. Boundary-shaped: localStorage in-memory
only (boot-disk write discarded), no RTC (timeOrigin is
the 2026-01-01 fallback base), broker file/collection
reads/writes fail null/false, clipboard a process-global
string, CSS media/supports reduced, WebSocket connect
always fails (error + close 1006 async), sendBeacon
false. Slice 9: DOM methods proper are
real now — `getElementById`, `querySelector`,
`createElement` (lowercasing, invalid names throw),
`removeChild`, `contains`/`closest`/`matches`,
`cloneNode`, `add/removeEventListener` + `dispatchEvent`,
`alert`/`confirm`/`prompt`, `postMessage` (microtask
delivery). Findings: **confirm auto-accepts, prompt
returns its default or `""`, alert only logs**
(source-documented); **`document.hasFocus()` and
`queryCommandSupported` are hard-coded true**,
`queryCommandValue` is `""`, `getAnimations()` always
`[]`, `animate()` a finished stub; `document.write`
appends the fragment to body. JS `appendChild`
validates — self/invalid/document appends throw — so
slice 8's `dom_append_child` silent-invalid behaviour
is not what `appendChild` does. Stub-shaped here,
pinned as such: `appendChild`/`append`/`insertBefore`
return/validate but do not insert (`dom_insert` stub),
`set/remove/toggleAttribute` do not mutate
(`set/remove_attr_mutating` stubs; get/has/names real),
collections (`querySelectorAll`, `getElementsBy*`,
`children`) have no length (`collection_wrapper`
stub), `createRange`/`getContext` bare objects,
`execCommand` false, postMessage origin `""`
(`parse_url_parts` stub). Slice 8: the DOM attribute layer
and custom elements are real now — `el.attributes`
(NamedNodeMap/Attr with stable identity, value tracking,
`getNamedItemNS`/`removeNamedItemNS` really removing),
`customElements.define/get/whenDefined` with validation
errors and upgrade of existing elements (constructor +
connectedCallback run) — and the WebAssembly bridge
primitives are real, though **i64 crosses as Number,
losing precision past 2^53** (documented in source).
Stub/boundary-shaped here, pinned as such:
`customElements.getName` returns null
(`values_same_object` stub), `removeNamedItem` returns
the Attr but does not remove it (`remove_attr_mutating`
stub), and `WebAssembly.validate` is false / `compile`
rejects CompileError (wasm boundary: no engine wired in,
`load()` always fails). `native_dom_method` itself is
the next slice, so appendChild/getElementById are still
stub-shaped; `dom_append_child` (not yet JS-reachable)
silently returns Undefined for non-element parent/child
and returns the child for parent == child instead of
throwing. Slice 7:
**`Object.prototype.toString.call` stringifies the
receiver** (`[]` → `""`, `null` → `"null"`, `5` → `"5"`);
**array callbacks ignore `thisArg`** on real arrays and
visit holes as undefined; **sort puts null/undefined
first** (stringified `""`); **`flat` keeps holes**;
**`substring` negatives are from-the-end**;
**string-pattern `replace` stringifies a function
replacement** (regex + function calls it);
**`Number.toString(radix)` drops fractions**
(`(255.5).toString(16)` is `"255.5"`) and accepts radix
37; **`parseInt('0b11')` is 0**; **`Symbol().description`
is `""`**; **`new Set('abc')` is empty**; a bound method's
name is `"bound "` with length 0; an exec result is a
plain object, not an Array. Map/Set/RegExp/XHR/Symbol/
Promise statics (a Promise executor now settles) and
String/Array/Object/Function/Boolean/Number prototype
methods are real now. Slice 6: **`Math.round(-2.6)` is −2**
(round_js negatives, slice 1) and **`Math.sign(-0)` is +0**;
**`JSON.parse` ignores trailing garbage, trailing commas and
leading zeroes**, mojibakes non-ASCII strings byte-wise, and
**its errors are uncatchable** (`JsErr::Browser(JsError)`, not
SyntaxError); **`JSON.stringify` ignores toJSON/replacer/
space** and emits BTreeMap-sorted keys; **`Object.keys('ab')`
is `[]` and `Object.assign(null,…)` returns null** instead of
throwing, `Object.getPrototypeOf({})` is null;
**`structuredClone(function)` returns the function**;
**`el.style` does not read the inline style attribute**
(only JS-written computed_styles; computed style does see
it). Window synthesis, style/computed style, inline handlers,
event dispatch/bubbling and the first native builtins
(eval/Function/console/Math/JSON/Object/Array statics/Proxy/
Reflect/global functions/Promise instance methods) are real
now; a Promise executor is still never run and
`Promise.resolve`/`parseInt`/`[].push` are still stub-shaped
(later slices). Slice 5: **`compare_values` compares
mixed types stringified** (`'10'<9` true, `null<1` false) and
**NaN compares Equal** (`NaN>=NaN` true); **`({}).__proto__`
is null and `[1].__proto__` undefined**, `'toString' in {}`
false, `[] instanceof Object` false; **DOM `tagName` is
lowercase** (`"body"`, JS `"BODY"`). Member/index access,
destructuring, parameters and arguments are real now, so
**the prelude runs to completion** and defines its globals
(count 268 → 300 at slice 5, 301 at slice 6; it overwrites `URL.createObjectURL` with an
anonymous JS function and adds `navigator.serviceWorker`),
even though the native handlers then still returned
Undefined (slices 6–7 have since landed most of them).
Slice 4: **`[]+[]` and `[1]+[2]` are
NaN** (`+` stringifies only when an operand is already a
String; arrays/objects go through `to_number`); **primitive
`'x' instanceof String` / `5 instanceof Number` are true**
(name/shape-based instanceof); **switch completion value is
undefined**; **own_keys are BTreeMap-sorted, not
insertion-ordered**; classic `import`/`export` now throw
ReferenceError at eval. Slice 1: `round_js` is wrong for every
negative non-integer (`trunc(x + 0.5)`: −2.6 → −2, JS −3).
Slice 2: **Promise/Map/Set/XMLHttpRequest/URLSearchParams/
TextEncoder/TextDecoder globals are plain objects, not
callable constructors** (slice 4's `eval_new` now makes
`new Promise`/`new Map`/`new Set` work anyway); **PointerEvent is registered twice**
(kind 28, then EVENT_INTERFACES overwrites it with kind 87 —
`define_global` overwrites silently); **sloppy `set()` to
a new name defines it in the current scope, not the global**
(though slice 4's `assign_to` defines in the global); and **`random`'s xorshift seed
is a fixed constant, never reseeded**, so every context's
Math.random sequence is identical. Slice 3: **a foreign
thenable is not adopted** (`adopt_value` fulfils it as a plain
value); **settle queues finallys before then handlers**
regardless of registration order; **the microtask drain
budget discards the microtask that trips it**; **no ASI
restricted productions** (`return\nx` returns x, `a\n++b` is
`a++` then `b`); **`-a**b` and `a??b||c` parse** (both
SyntaxErrors in JS); **classic-script `import`/`export`
misparse as identifier expressions** instead of erroring;
`010` is decimal, `1_000`/`123n` split into number +
identifier, `1.2.3` is swallowed whole and becomes 0, a lone
surrogate escape is dropped, unterminated strings/comments
end silently, and `of` is a hard keyword while
class/async/await/yield/import/export/static/get/set are
plain identifiers. Also pinned from earlier slices:
`fmt_number` never uses exponent form, `"0x"`/`"0b"`/`"0o"`
parse as 0, `"infinity"` in any case is Infinity,
`to_number` of any array is NaN, `ln_approx(0)` is NaN,
`sqrt_approx` never converges at extreme magnitudes,
`pow_approx(-0, 3)` loses the sign, user functions stringify
as `[native code]`, Style/ClassList/Dataset/Collection
wrappers as `[object Object]`, `is_private_name` is
ASCII-only, kind aliases (clearImmediate = clearInterval 11,
scrollBy = scrollTo 26, close/focus/blur 28, Number.prototype.
toLocaleString = toString 0), `dom_exception` keeps the
colon for an empty message, screen fixed 1024×768,
`set_viewport` ignores non-positive/NaN, and `teardown`
empties the graph but the shell keeps base_url/viewport/
principal/counters. Fixing any of this is a LenaOS source
change for Jeff to commission, not a translation change; the
translation is verbatim.

This is the browser's JavaScript engine: a tree-walking
interpreter. Slice 1 landed the core value/object/scope
types; slice 2 the whole first `impl JsContext` block
(registration, scopes, release/teardown, hoisting); slice 3
promises/microtasks/async resumption, websocket polling,
timers, the tokenizer, the full AST and the parser; slice 4
the evaluator core first part (statement/expression
evaluation, binary ops, instanceof, function calling,
classes, `new`, generators, modules, Proxy/Reflect helpers,
own/enumerable keys, private fields, construction); slice 5
spread/destructuring, pattern/parameter binding, argument
evaluation, `compare_values`, member/index access, DOM
wrappers and `dom_element_get/set`/`dom_document_get`,
iframe documents, `window_named`; slice 6 `dom_window_get`
(window synthesis + named access), style/computed-style,
inline handlers, events/dispatch/bubbling, child/parent
paths, grid/serialize/css-prop helpers, and the native
builtins first part (eval, Function, console, Math, JSON,
Object, Array statics, Proxy, Reflect, global functions,
Promise instance methods, promise_all/race/any internals);
slice 7 the native builtins remainder (Map/Set, RegExp,
http_request/Response/XHR, iterators/generators, Symbol,
Promise statics, parseInt/parseFloat, Object/Function/
Boolean/Number/String/Array prototype methods and kind
tables); slice 8 DOM helpers/WASM bridge/custom
elements; slice 9 `native_dom_method` whole plus
postMessage/event-listener/window methods; slice 10
execute/init, the Stage 70 web-API first part (storage,
URL/URLSearchParams, text codecs, atob/btoa,
encode/decodeURIComponent, matchMedia, history, location
snapshot, typed arrays, Date, LenaOS broker,
clipboard/beacon/performance/crypto/CSS, event/computed-
style methods, FormData/WebSocket methods) and
`native_ctor` whole.
**Scripts now run for real** — arithmetic, control flow,
closures, classes, try/catch, template literals, modules,
member/index access, destructuring, window/style/events,
Math/Object/JSON, Map/Set/RegExp, `[].push`,
`Promise.resolve`, `parseInt`, a settling Promise
executor — and the prelude eval inside `install_builtins`
runs to completion (global count 312).
**But 12 native handlers still return Undefined**
(collection/classlist/character-data/symbol-iterator/
text-node/style plus slice 10's new stream/mutation-
observer/FileReader/DOMParser/XMLSerializer/empty-array
stubs) and insertion/attribute-mutation/collection/
dataset/classList helpers and `builtin_object_get` are
still D3 stubs, so `appendChild`/`setAttribute` do not
mutate the tree here, collections have no length, and
Date/typed-array/ArrayBuffer property access is
stub-shaped undefined (pinned as such), and fetch/XHR
reject at the network boundary. Slice 10 landed
execute/init + the Stage 70 web-API first part +
`native_ctor` whole (23938–26227; the suggested end
~26200 straddles `native_ctor` 25605–26227, so the slice
extends to its close). `prelude.js` itself is copied verbatim to
`src/prelude.js` for the `include_str!`.

Browser tranche 4b (20 Dec 2026): the JS engine as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`). No
syscalls in the component; the linking browser server owns
the DOM, network, clock, permissions and WASM instances.

## Slice map (source: `kernel/src/common/browser/js.rs`, 30,326 lines)

One accumulating component: later slices append to
`src/lib.rt` and grow `tests/differential.rs`; each stub
is deleted and replaced verbatim when its slice lands.

| Source lines | Contents | Status |
|---|---|---|
| 1–82 | Module doc (summarised in lib.rt header; stale in places — see findings) | done (slice 1) |
| 84–96 | Imports (transformed, D1/D2) | done (slice 1) |
| 98–2375 | Born stamps + cycle registry; `Value`/`CollectionSpec`/`DomRef`/`TypedData`/`CanvasOp`/`EventInit`/`JsObject`; `Function`; RegExp/Xhr/Class/Promise/Timer/Map/Set/Iterator/Generator/Proxy/Module/Microtask/Mutation/All/Any state types; `Scope`; `JsErr`/`Flow`; no_std float helpers; `fmt_number`; `impl Value`; `parse_js_number`; equality; `html_interface_for`; `event_is_a`; make/with-props helpers; `WsEntry`; scope-release counters; `JsContext` fields; step/watchdog constants; `GraphNode` | done (slice 1) |
| 2376–4648 | `impl JsContext`: `new`/`tick`/`with_dom`/setters/accessors, `make_error`/`throw_error`/`dom_exception`/`type_error`, `eval_code`, `define_global`/`install_builtins` (incl. prelude `include_str!`)/`populate_builtin_prototypes`/`install_web_globals`, `current_scope`/`define`/`call_function_value`/`get`/`set`/`push_scope`/`pop_scope`, `release_scope`, `cycle_roots`, `maybe_sweep_cycles`, `teardown`, `log`/`get_output`, `random`, `run`/`run_inner`, `hoist_vars`/`hoist_functions`/`eval_statements`/`eval_block` (4649–4650 blank/doc) | done (slice 2) |
| 4651–7856 | `impl JsContext` promises (`new_promise`/`promise_of`/`promise_resolvers`/`settle_promise`/`adopt_value`/`then_internal`/`drain_microtasks`/`run_async_body`/`resume_async`/`poll_websockets`/`finish_websocket`/`ws_entry_mut`/`pump_timers`), `Token`/`KEYWORDS`/`Tokenizer`, AST (`Pattern`/`Declarator`/`Statement`/`Expr`/`ChainStep`), `has_use_strict`, `Parser` | done (slice 3) |
| 7857–10913 | Evaluator core, first part: `eval_while`/`eval_do_while`/`eval_for(-in)` (7863–8017), `eval_statement` 8018, `assign_to`/`read_target`/`apply_compound`, `eval_expr` 8508, `eval_binary` 9138, `instanceof` 9197, `call_value` 9409, `call_function` 9436, `eval_class` 9587, `eval_new` 9734, generators (`gen_yield`/`iterable_values`/`gen_step`), modules (`load_module`/`run_module`/`run_as_module`), Proxy/Reflect helpers, `own_keys`/`enumerable_keys`, private fields, `make_proxy`/`construct_value`/`construct_function`, spread banner 10911–10913 | **done (slice 4)** |
| 10914–14181 | Evaluator core, second part (first half): spread/destructuring (`iterable_or_throw` 10918, `bind_pattern` 10942, `rest_object` 11018, `bind_params` 11035, `eval_args` 11057, `pattern_names` 11073, `function_length` 11094, `pattern_from_expr` 11109, `compare_values` 11171), member/index access (`lookup_proto` 11194, `get_member` 11210, `set_member` 11625, `get_index` 11889, `set_index` 11984, `delete_member`/`delete_index`), DOM wrappers (`element_wrapper` 12108, `document_wrapper` 12146, `window_wrapper` 12156, style/classlist/dataset wrappers, `with_element(_mut)`), `dom_element_get` 12255, child/sibling/select/form helpers, `element_rect`, `dom_element_set` 13306, `dom_document_get` 13621, `implementation_object`/`detached_wrapper`/`owner_document_for`/`doc_content_type`, `iframe_document` 13884, `elements_by_tag_value`, `form_data_entries`, `dom_set_title`, `window_named` 14144 | **done (slice 5)** |
| 14182–15499 | Evaluator core, second part (remainder): `dom_window_get` 14186, style/computed-style (`style_get` 14250, `computed_chain`, `computed_style_get(_pseudo)`, `style_set`), inline handlers, events (`make_event` 14703, `fire_at_node` 14901, dispatch), `child_path`/`parent_path`, grid/serialize/css-prop helpers | **done (slice 6)** |
| 15500–17136 | Native builtins, first part: `arg_num`/`arg_str`, `native_eval` 15510, `native_function_ctor`, `native_console`, `native_math`, `native_json` + JsonParser, `describe_own_property`, `native_object`, `native_array_static`, `native_proxy_ctor`, Reflect helpers + `native_reflect`, `native_global_fn` (timers/fetch/getComputedStyle/structuredClone/postMessage), `native_promise_method`, `promise_all`/`race`/`any` + all/any reaction handlers | **done (slice 6)** |
| 17137–19597 | Native builtins, remainder: Map/Set (`new_map` 17139), RegExp, http_request/Response/XHR, iterators/generators, Symbol, Headers/Response/XHR/Map/Set methods, Promise resolve/statics, parse_int/float, Object.prototype, Function call/apply/bind, bool/number/string/array methods, method-kind tables (19598 blank; 19599 is the DOM banner) | **done (slice 7)** |
| 19599–21685 | DOM helpers + WASM bridge + custom elements: DomScope, take/rekey wrappers, dom_append/remove_child, Attr/NamedNodeMap, compare/normalize/equality, validate_insert, XML/PI helpers, namespace lookup, custom-element upgrade/subtree, wasm_to_js/js_to_wasm, native_wasm_prim, wasm_host_call, native_custom_elements (21686 blank) | **done (slice 8)** |
| 21687–23936 | `native_dom_method` whole (21687–23806) + percent_decode_str (23808), native_post_message (23838), native_add/remove_event_listener (23875/23899), native_window_method (23912) | **done (slice 9)** |
| 23938–26227 | execute/init (23938–23948) + Stage 70 web-API first part (storage 23956+, url_object 24102, search_params 24147, b64/webapi 24254+, text codec/history 24417+, typed arrays 24508+, Date 24654+, LenaOS broker 24976+, clipboard/beacon/performance/crypto/css/computed/event 25163+, FormData/WebSocket methods 25431+, dom_exception_code 25576) + `native_ctor` whole (25605–26227) | **done (slice 10)** |
| 26229–30326 | audio (26229+), `builtin_object_get` 26332, typed/dataview/blob/stream methods, collection/classlist/character-data/text-node/mutation helpers 27965+, FileReader/DOMParser/XMLSerializer/style tail | planned |

Each planned range splits further at clean function
boundaries as needed, like layout. Exact next boundary:
**line 26229** (`native_empty_array`; 26228 blank).
Suggested next range: slice 11 = 26229–~28500 (audio
helpers/context, `builtin_object_get` — which makes
Date/typed-array/ArrayBuffer/collection property access
real — typed/dataview/blob/stream methods, then
collection/classlist/character-data methods from 27965
— split at the nearest clean function boundary at or
before the suggested end, verified in source) — the
watchdog chains it; not started here.

Later-slice stubs (D3, all marked in `src/lib.rt`):
12 `native_*` handlers returning `Undefined`
(collection/classlist/character-data/symbol-iterator/
text-node/style methods, plus slice 10's references
`native_empty_array` — real body returns `[]` —
`native_stream_method`, `native_mutation_observer_method`,
`native_filereader_method`, `native_parser_method`,
`native_serializer_method`), `make_audio_context` a bare
object, `JsContext::{deliver_mutations, make_selection,
queue_attribute_mutation}` inert/bare, and the
later-slice helpers slices 4–7 call: `builtin_object_get`
(so Date/typed-array/ArrayBuffer property access is
undefined here), collection/dataset/classList/text-node/
mutation helpers (`collection_wrapper`,
`child_collection_wrapper`, `set_interface_proto`,
`scoped_descendants`, `collection_get`, `class_list_get`,
`dataset_set`, `path_is_connected`, `form_owner`,
`all_child_wrappers`, `detach_all_children`,
`queue_child_list_mutation`, `set_attr_mutating`,
`text_wrapper`, `text_node_text`/`set`/`get`,
`style_set_css_text`, `class_list`,
`collection_entries`/`collection_named`, `dataset_get`,
`element_namespace`, `is_html_element`), slice 8's
references: `shift_sibling_wrappers`/`detach_text_wrapper`
inert, `JsContext::{child_wrapper_at, html_attr_name,
is_comment_path, remove_attr_mutating}` None/identity/
false/None (so `removeNamedItem` does not remove), and
slice 9's references: `is_xml_name` a minimal functional
name check, `validate_qualified_name` accepting with no
prefix, `take_node` None, `dom_insert` 0 inert
(appendChild/append/prepend/insertBefore-style insertion
does not insert), `node_index_of` None,
`element_matches_detached` false, and
`JsContext::{make_range, make_tree_walker,
canvas_context}` bare objects / `exec_command` false. Boundary types/services (D2)
are separate: reduced `html::Document`/`Element`/`Node`
(slice 5: the fields this slice reads, minimal functional
helpers, no HTML parser — `parse` fails, `parse_fragment`
yields one text node), reduced `JsRegex`, `Image`
duplicated, websocket/Principal/wasm handles,
`BrowserError` verbatim, local `spin::Mutex`,
`principal_for_url` keeping only the URL, inert
`enter_actor`/`exit_actor`/`as_caller`, dropped `hanglog`
events, monotonic std `timer::elapsed_ms`/`ticks`, fixed
en-GB `locale()`, (slice 3) `websocket::WsMessage`
duplicated verbatim with an inert `WsStream::poll_message`,
(slice 4) `resolve_url` returning the specifier unchanged
plus `Response` reduced to status/body, (slice 5)
`layout::layout` always failing, inert `cookies`, empty
`Principal::storage_partition`, (slice 6) the CSS
cascade reduced to computed_styles + inline style
attribute (no stylesheet/selectors/specificity/var(),
pseudo declarations empty), `Color::parse` hex/integer-rgb
only, split helpers copied verbatim from components/css,
(slice 7) `JsRegex` the whole regex engine duplicated
from components/regex renamed/wrapped in a module,
`Principal` gaining tier/request with allowing permission
checks, and the net/http/fs shapes `http_request` touches
reduced (network never configured, DHCP never starts, no
file exists) so `http_request` always returns Err, and
(slice 8) `html::Element` gaining `attr_namespaces`,
`html::query_all` reduced to tag-name and `[is="name"]`
selectors, and the `wasm` module reduced to the shapes
the bridge reads with `load()` always failing (no WASM
engine wired in; the real engine is components/wasm), so
`WebAssembly.validate` is false and `compile` rejects,
(slice 9) `html::find_by_id(_from)`/`query_all_from`/
`clone_element`/`closest_path`/`matches_path` minimal
functional walks with selector matching reduced to one
compound selector (tag/#id/.class/[attr], no
combinators/pseudo-classes; `query_all` widened to the
same matching, root included, element-scoped searches
exclude the scope) and `Principal::authorize` allowing,
and (slice 10) boot-disk write accepted-and-discarded
(localStorage in-memory only), emergency reserve never
releases, `with_system_broker` runs its closure,
`STORAGE_QUOTA`/`MAX_WEBSOCKETS` at their real values
(5 MiB/8), css media/supports reduced (empty/all/screen
and width/height features vs 1024×768; declaration =
non-empty identifier-ish property and value; condition =
parenthesised with a colon), no RTC (`now_ms` fixed-base
fallback, timeOrigin 2026-01-01 + ticks), `Principal`
can/request/effective_capabilities/tier-name reduced and
allowing, the `perm` broker surface failing file/
collection reads/writes (null/false to JS; notify
allowed, compose inert, mail_drafts empty), the platform
clipboard a process-global string, and websocket
`connect` always failing (new WebSocket queues
`__ws_fail`: error + close 1006 async).

## Provenance

- Source: `kernel/src/common/browser/js.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  30,326 lines, md5 29d6b97b38eb076672bb4218d9472ae4
  re-verified at slice 10. Converted so far: lines
  1–26227. `prelude.js` (3,232 lines, 108,348 bytes,
  same folder) copied verbatim to `src/prelude.js`,
  md5-checked identical. No `unsafe` in lines 1–26227
  (verified by grep); none added.
- Slice 10 converted lines 23938–26227 verbatim (2,290
  lines; suggested end ~26200 straddles `native_ctor`
  25605–26227, so the slice extends to its close, 26228
  blank, next boundary 26229 `native_empty_array`).
  Extraction was mechanical; a line check confirms every
  source line in range is verbatim in `src/lib.rt` apart
  from 105 documented non-verbatim lines (30 `alloc::` →
  `std::` D1, 23 `crate::` host paths → boundary names
  D2, 52 visibility widenings D6).
  No `unsafe` in the slice (grep). Slice 9 had converted
  21687–23936 (2,250 lines, 39 non-verbatim).
- Deviations: D1 `alloc::` → `std::` everywhere. D2 host
  edges as the marked BOUNDARY blocks (above). D3
  later-slice stubs (above). D4 2 ensures clauses
  (`canonical_index` bound, `random` in [0,1)) + 13
  `#[total]` from slice 1; ECMAScript conformance is
  **not** claimed. D6 visibility widenings for the tests
  (38 in slice 1; 6 in slice 2; 20 in slice 3; 4 in
  slice 4; 4 in slice 5; 5 in slice 6; 10 in slice 7;
  16 in slice 8; 6 in slice 9; 52 in slice 10).
  (D5 unused;
  numbering follows layout.)

## Limits and bugs preserved (honest list)

- **Web-API/native constructors (slice 10):**
  encodeURIComponent == encodeURI (both encode `!'()*`,
  encodeURI encodes `/`), decodeURI decodes `%2F`, atob
  lenient, btoa UTF-8, `storage.length` a function,
  URLSearchParams `%20` + set-moves-to-end, invalid URL
  does not throw, empty-base location protocol `:`,
  history length-1-empty-stack/no popstate,
  fromCodePoint length 1, fromCharCode(-1) NUL,
  `Object(5)` is `{}`, DOMException default name
  `"DOMException"`, Uint8Clamped round_js rounding,
  deterministic crypto UUIDs. Stub-shaped here:
  Date/typed/ArrayBuffer property access, stream/
  mutation-observer/FileReader/DOMParser/XMLSerializer/
  audio handlers, 12 native handlers Undefined.
  Boundary-shaped: localStorage in-memory only, no RTC,
  broker file/collection failure, global clipboard,
  reduced CSS media/supports, WebSocket connect failure,
  sendBeacon false.
- **DOM methods/window/postMessage (slice 9):**
  confirm auto-accepts, prompt returns default/`""`,
  alert logs; hasFocus/queryCommandSupported hard-coded
  true, queryCommandValue `""`, getAnimations `[]`,
  animate finished stub, document.write appends to
  body. appendChild validates (throws) — slice 8's
  dom_append_child silent behaviour is not JS-visible
  that way. Stub-shaped here: appendChild/append/
  insertBefore do not insert, set/remove/toggleAttribute
  do not mutate, collections have no length,
  createRange/getContext bare, execCommand false,
  postMessage origin `""` without a base (real with one,
  slice 10).
  Boundary-shaped: compound selectors only.
- **DOM helpers/WASM/custom elements (slice 8):**
  i64 crosses the WASM bridge as Number (precision loss
  past 2^53, documented); `dom_append_child` silently
  Undefined/child-returning for invalid/self append
  (JS appendChild validates and throws, slice 9).
  Stub-shaped here: `removeNamedItem` inert
  (`customElements.getName` was null until slice 10). Boundary-shaped: WebAssembly
  validate false / compile CompileError (no engine
  wired in).
- **Native remainder (slice 7):**
  `Object.prototype.toString.call` stringifies the
  receiver; array callbacks ignore thisArg and visit
  holes; sort null/undefined first; flat keeps holes;
  substring negatives from-the-end; string-pattern
  replace stringifies a function replacement;
  `Number.toString(radix)` drops fractions, radix 37
  accepted; `parseInt('0b11')` 0; `Symbol().description`
  `""`; `new Set('abc')` empty; bound name `"bound "`
  length 0; exec result not an Array; typeof Map/Set
  `"object"`. Stub-shaped here: 29 native handlers return
  Undefined (so `encodeURIComponent`, `atob`,
  `new Event().type`, `new Error('x').message` are
  undefined/empty, event preventDefault/stopPropagation
  and style/computed getPropertyValue inert), DOM
  methods/collections inert (`getElementById` undefined,
  `children` a bare object), module load always fails,
  fetch/XHR reject at the network boundary
  (`http_request` real, no network configured).
- **Window/style/events/native (slice 6):**
  `Math.round` negatives, `Math.sign(-0)` +0; JSON.parse
  lenient/mojibake/uncatchable-error, JSON.stringify
  ignores toJSON/replacer/space, sorted keys;
  Object.keys non-object `[]`, assign(null) null,
  getPrototypeOf({}) null; structuredClone(function)
  passthrough; `el.style` ignores the inline style
  attribute; global count 301. Computed style is
  boundary-shaped (no stylesheet cascade).
- **Evaluator/member/DOM (slices 4–5):** `[]+[]`/`[1]+[2]`
  NaN; primitive instanceof true; switch completion
  undefined; own_keys/for-in sorted not insertion-ordered;
  sloppy assignment defines in the global (assign_to)
  while `set()` defines in the current scope;
  `compare_values` mixed types stringified and NaN Equal;
  `({}).__proto__` null, `[1].__proto__` undefined,
  `'toString' in {}` false, `[] instanceof Object` false;
  DOM `tagName` lowercase; prelude runs to completion
  (global count 301 at slice 6, overwrites
  `URL.createObjectURL` anonymous, adds
  `navigator.serviceWorker`).

- **Promises/microtasks (slice 3):** thenables not
  adopted; finallys queued before handlers on settle;
  drain resets `steps`, budget 10,000 discards the
  tripping microtask and leaves the rest queued; a
  finally callback's pending promise is not awaited;
  `Microtask::Call` logs only `Throw` (other errors
  silent); `then` on a non-promise treats it as
  fulfilled; resolver ids are never removed from
  `promise_ids`. The positive cycle sweep is still
  deliberately not exercised in tests (process-global
  registry — sweeping would clear other live contexts'
  unmarked nodes).
- **Tokenizer (slice 3):** number/escape/keyword/
  identifier findings in the headline list; regex-vs-
  division heuristic treats `}` as expression-ending
  (source comment admits the blind spot); an
  unterminated regex falls back to division; flags are
  any alphabetic run, unvalidated.
- **Parser (slice 3):** no ASI restricted productions;
  `-a**b`, `a??b||c` accepted; classic import/export
  misparse; `async function*` is a loud parse error
  (deliberate); errors are bare `JsError` with no
  position.
- **Registration shape (slice 2):** Promise/Map/Set/XHR/
  URLSearchParams/TextEncoder/TextDecoder are plain
  objects; PointerEvent/HTMLCollection/NodeList are
  registered twice and silently overwritten (PointerEvent
  ends kind 87); NodeList.prototype.forEach is Array's;
  kind aliases clearImmediate/scrollBy/close/focus/blur/
  toLocaleString; most native functions have 0 dummy
  params (arity table is DOM-only, slice 1). Global count
  is 312 since slice 10 installed the 11 typed-array
  globals (301 before that).
- **Scope/hoisting (slice 2):** sloppy set defines in the
  current scope; `pop_scope` at global is a no-op;
  `hoist_vars` recurses block/if/while/do/for/switch/try/
  labeled/export but not function bodies or for-in
  declarators, and never overwrites; `hoist_functions`
  is top-level-list only.
- **Watchdog/random/log (slice 2):** `tick` aborts past
  MAX_STEPS (10,000,000) with an uncatchable JsTimeout,
  plus spin/hard time budgets (boundary clock here);
  `random` fixed-seed xorshift64*, identical per context;
  `log` appends to the output buffer and `println!`s;
  a failed prelude eval logs a multi-KB `{:?}` dump.
- **Errors (slice 2):** stack is `"Name: msg"` only;
  `dom_exception` keeps the colon on empty messages;
  error objects carry own message/name/stack/constructor.
- **Memory (slice 2):** `release_scope` exact accounting
  clears dead cycles on pop and keeps externally
  referenced ones (both pinned); `maybe_sweep_cycles`
  only runs on page contexts past SWEEP_EVERY;
  `teardown` clears the reachable graph (1,111 nodes for
  a fresh context in probing) but keeps the shell fields.
- **Slice 1 list stands:** `round_js` negatives, number
  formatting/parsing, array `to_number`, float-helper
  extremes, `to_string` shape, ASCII private names,
  stale module doc — see lib.rt header for the full list.

## Files

- `src/lib.rt` — the translation (29,147 lines), findings
  in its header.
- `src/prelude.js` — verbatim copy of the source prelude
  (3,232 lines), for the `include_str!`; not translated.
- `tests/differential.rs` — 385 checks: slice 1 (131)
  constants/registry, `Value` conversions, fmt/parse,
  float helpers, equality, JsObject/Scope/Function,
  GraphNode, state types; slice 2 (45) construction and
  defaults, global registration tables and kinds,
  prototype population, with_dom/setters/accessors, error
  shapes, eval/run/call, define/get/set/scopes, hoisting,
  random/tick/log, scope release, sweep gate, teardown;
  slice 3 (37) tokenizer (radix/number findings, escapes,
  templates, regex-vs-division, keyword table, private
  names, unicode identifiers), parser (decls/patterns,
  control flow, class, arrows/generators, precedence,
  ASI and grammar findings, new/chain/import, literals,
  modules, use-strict, whole-prelude parse), promises
  (then/catch/finally kinds, resolvers, propagation,
  adoption, finally ordering, drain budget), timers/
  websockets/async body; slice 4 (31) arithmetic/
  coercion findings, let/var/const/block scope, sloppy
  vs strict assignment, if/ternary/logical, relational
  operators, loops/labels, switch, functions/
  closure/arrow/recursion, parameters/arguments/
  member access, typeof/unary, equality/in/instanceof,
  throw/try, class/new, template literals, compound
  assignment, bitwise, destructuring/spread,
  async/generator, own_keys/iterable_values, modules,
  classic import/export, stub native handlers, this;
  slice 5 (23) bind_params defaults/rest/destructuring,
  bind_pattern nested/rename/holes/swap/rest/errors,
  spread, eval_args order, pattern_names/
  function_length/pattern_from_expr/compare_values
  direct, proto chain/getter/setter, __proto__ findings,
  index/delete/length truncation, primitives/optional
  chaining, stub array/string/regexp methods, function
  name/length, class methods, for-in order, stub window
  synthesis, stub native statics, prelude globals, DOM
  document/body/title/doctype/tagName, boundary cookie/
  innerHTML, stub DOM methods/collections, element
  wrapper get/set; slice 6 (27) window synthesis/named
  access, eval/Function, console, Math + round/sign
  findings, JSON stringify/parse + lenient/mojibake/
  uncatchable findings, Object/Array/Reflect/Proxy,
  global fns + stub parseInt/encodeURIComponent,
  queueMicrotask/timers, structuredClone, Promise
  then/executor-pending, promise_all/any internals,
  fetch rejection, child/parent/css/serialize helpers,
  style get/set + inline-attr finding, computed style
  boundary + stub getPropertyValue, inline handler,
  dispatch bubbling + stub preventDefault, stub
  constructed events, postMessage; slice 7 (27) Map/Set
  + typeof-Map/string-seed findings, RegExp source/flags/
  lastIndex/exec named groups/not-Array/match/matchAll/
  search/replace $-patterns/SyntaxError, Symbol
  for/keyFor/description finding, parseInt/parseFloat
  tables, Object.prototype + toString.call finding,
  Function call/apply/bind + bound-name finding,
  Boolean/Number + radix finding, String methods +
  substring/replace findings, Array methods + thisArg/
  holes/sort/flat findings, generators, Promise statics,
  XHR boundary error, make_response/Headers direct, kind
  tables/helpers direct, iterator/gen_result direct;
  slice 8 (20) NamedNodeMap/Attr identity/fields/value
  tracking, get/removeNamedItemNS, STUB removeNamedItem
  inert, setNamedItem errors, customElements define/get/
  validation/upgrade-on-define, STUB getName null,
  extends validation, whenDefined resolve/reject,
  BOUNDARY WebAssembly validate/compile, wasm_to_js/
  js_to_wasm + i64 precision finding, native_wasm_prim
  unknown instance/kind, split_parent_index, XML name/
  char validity, PI attributes/entities/malformed,
  pi_data escaping, custom-name validity,
  attr_for/current_attrs/dom_scope_of direct,
  native_custom_elements direct; slice 9 (20)
  getElementById, querySelector BOUNDARY compound/
  scoped, STUB collections, createElement + invalid
  name, STUB appendChild no-insert + validation throws,
  STUB set/remove/toggleAttribute inert + get/has/names,
  removeChild, contains/closest/matches,
  compareDocumentPosition/getRootNode/isEqual/isSame,
  cloneNode deep/shallow, createTextNode/Comment/
  Fragment/Attribute + STUB text read,
  add/removeEventListener + dispatchEvent, window
  alert/confirm/prompt FINDING, postMessage microtask +
  STUB origin, percent_decode_str direct, document.write
  BOUNDARY, STUB createRange/execCommand/getContext,
  FINDING hasFocus/queryCommandSupported/animations,
  unknown-kind direct, body.remove/getBoundingClientRect;
  slice 10 (24) execute/init + parse_url_parts/origin_of,
  URL parts + FINDING invalid URL, URLSearchParams
  FINDING %20/set-move, encode/decode FINDING, atob/btoa
  FINDING, storage FINDING length-function, history
  FINDING first-push, location snapshot, text codecs +
  STUB typed length, typed direct/clamp FINDING + STUB
  index, Date statics/iso + STUB methods, Error family,
  String/Number statics FINDING, Blob/File/ArrayBuffer
  + STUB byteLength, object URLs, clipboard BOUNDARY,
  beacon/performance/crypto, CSS/matchMedia BOUNDARY,
  event methods, FormData, WebSocket BOUNDARY fail,
  LenaOS broker BOUNDARY, native_ctor misc + STUB
  handlers, Array/Object ctor FINDING.
  Run against stripped Rust, 385/385 passed.
  `tests/lib.rs` and `tests/prelude.js` are generated by
  the recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax for the two ensures clauses;
   adjust syntax, not semantics. Note the recursive
   `Value`/`Scope`/`GraphNode`/`Statement`/`Expr` shapes,
   the global cycle registry (`Mutex` statics), `NativeFn`
   pointers taking `&mut JsContext`, and `include_str!`
   of prelude.js will need Rattle-side decisions.
2. Decide with Jeff whether the findings (round_js
   negatives, plain-object Promise/Map/Set, PointerEvent
   double registration, sloppy-set scope, fixed random
   seed, kind aliases, fmt exponent form, bare-radix/
   infinity parsing, array to_number, ln(0), sqrt
   extremes, `[native code]` user functions, DOM-wrapper
   to_string, ASCII private names, stale module doc,
   thenable adoption, finally ordering, drain-budget
   discard, ASI, `-a**b`/`a??b||c`, classic import/export
   misparse, number-token splits, array/object `+` NaN,
   primitive instanceof, switch completion, sorted
   own_keys, stringified/NaN compare, __proto__ null/
   undefined, lowercase tagName, Math.round negatives, sign(-0), JSON.parse leniency, structuredClone function, el.style inline attribute, Object.prototype.toString.call, array
   thisArg/holes/sort/flat, substring negatives, replace
   function stringified, Number radix, parseInt 0b,
   Symbol description, Set string seed, bound name,
   WASM i64-as-Number, dom_append_child silent invalid
   append, confirm auto-accept/prompt default,
   hasFocus/queryCommandSupported hard-coded true,
   encodeURI==encodeURIComponent, atob lenient/btoa
   UTF-8, storage.length a function, URLSearchParams
   %20, invalid URL not throwing, history empty-stack,
   fromCodePoint length, Object(5) {}, DOMException
   default name) get
   fixed in the
   LenaOS source first — then re-translate and invert the
   finding pins — or proved as-is. A JS engine oracle
   (test262 subset / a reference engine) belongs in that
   session once scripts can run.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz Value conversion/equality, tokenizing/
   parsing, and, once the evaluator lands, script
   execution differentially against the Rust original.
