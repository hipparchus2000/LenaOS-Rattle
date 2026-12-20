# wasm — WebAssembly parser, validator and interpreter

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 279/279 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline findings are `table.grow`'s reversed operands
(and ignored declared maximum), and a negative active-segment
offset panicking instantiation.** `table.grow` pops the delta
as the init funcref and the funcref as the delta — the
validator has the spec order, so a valid module grows by the
wrong amount and fills with the wrong index, straight past
its declared table maximum (only the 10M appliance cap is
checked). A negative active data/elem offset is cast from i32
to usize, the bounds check wraps, and `Runtime::new` panics
on a slice index instead of failing instantiation cleanly.
Also pinned: `table.get` on a null entry traps (spec: returns
null), active data/elem segments are not dropped after
instantiation so `memory.init`/`table.init` can re-copy them,
trailing bytes inside a section and a nameless custom section
are accepted, `i32.const` accepts overlong 10-byte LEB,
imported memories/tables instantiate as empty (the JS layer
is documented to LinkError first), call arguments are
padded/truncated/coerced and host results unchecked, bulk
memory/table operations cost one fuel regardless of size, and
`Memory::new` silently clamps. Fixing any of this is a LenaOS
source change for Jeff to commission, not a translation
change; the translation is verbatim.

This is the browser's WebAssembly engine: binary parser,
spec-style type validator (operand-stack typing with
unreachable polymorphism, run inside `load()`), and a
fuel-bounded (200M), call-depth-bounded (512) interpreter for
the core spec — numeric i32/i64/f32/f64, structured control,
single table/memory, globals, imports/exports, data/elem
segments, start function, bulk memory/table operations and
trunc_sat. No SIMD, threads, GC, tail calls, multi-memory,
exceptions, externref, shared/memory64 or extended-const:
modules using those fail to compile honestly. Memory is
capped at `MAX_PAGES` 4096 (256 MiB) and tables at
`MAX_TABLE_ELEMS` 10M; growth past either fails as -1 (table
maximum aside — see findings). Imported functions are supplied
by the host (the JS bridge) through the `HostFn` callback,
which receives the import-function index.

Browser tranche 4b (20 Dec 2026): the WASM engine as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`). No
syscalls; no file/network I/O in the component. This is the
first slice of tranche 4b (JS+WASM): WASM landed whole,
JS follows in slices like layout (see root README for the
re-measured `js.rs` size and slice approach).

## Provenance

- Source: `kernel/src/common/browser/wasm.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  2,942 lines (verified by `wc -l`; the inventory figure
  2,942 re-measured exact), dependencies beyond `alloc`:
  only `crate::browser::BrowserError` and `crate::println!`
  in `init()`. No `unsafe` in the source (verified by
  grep); none added (the word in `src/lib.rt` is in the
  header comment).
- Converted: the whole file — types, binary parser,
  structural checks, type checker, `load`/`init`, `Runtime`
  instantiation/execution, bulk ops, load/store, and the
  numeric interpreter with its exact trunc/floor/ceil/sqrt
  helpers — verbatim bodies/constants. Extraction was
  mechanical; a line check confirms every source line from
  line 36 is verbatim in `src/lib.rt` apart from the
  deviations below (4 non-verbatim lines: the three
  contract-clause signatures and the `println!` line; the
  module doc, lines 1–27, and the use lines, 29–34, are
  summarised/transformed in the `lib.rt` header, not
  carried verbatim).
- Omitted/stubbed: nothing. No later-slice stubs remain;
  the component is complete in one slice. Absences in the
  source (unsupported proposals above) are pinned as
  behaviour below.
- Deviations: D1 `alloc::` → `std::` on the 4 use lines
  (`vec!` paths are unqualified in the source, unchanged).
  D2 `BrowserError` duplicated verbatim as a marked
  BOUNDARY from `kernel/src/common/browser/mod.rs`, its
  `use` removed, `crate::println!` → `println!`, so the
  component compiles standalone stripped. D3 3 single-line
  contract clauses and 14 `#[total]` marks added
  (`#[total]` only on plainly non-allocating, non-panicking
  helpers: `Value::value_type`/`default_for`,
  `ExportKind::as_str`, `Memory::pages`, `sat_i32`/`sat_i64`,
  trunc/floor/ceil f32/f64, `fmin64`/`fmax64`). Contracts
  claim only structural bounds (export-kind name length
  ≤ 8, `Memory::new` min ≤ 4096, `import_count` ≤ imports)
  — spec validation/execution conformance is **not**
  claimed, because the findings below break it.

## Limits and bugs preserved (honest list)

- **`table.grow` reversed + maximum ignored** (above):
  grow-by-2/fill-ref.func-1 grows by 1 filling index 2;
  ref.func 100 + delta 0 grows a max-8 table 4 → 104.
- **Negative segment offset panics** (above), data and
  elem both pinned under `catch_unwind`; positive
  out-of-bounds offsets fail instantiation cleanly.
- **`table.get` null traps**; funcrefs are i32-encoded
  (null = -1) in the interpreter, so `ref.is_null` is
  `v < 0`. `call_indirect` null/out-of-bounds/type-mismatch
  all trap as spec.
- **Active segments not dropped** (above); passive
  segments, `data.drop`/`elem.drop`, declarative-segment
  `table.init` rejection and data-count requirements all
  behave as spec.
- **Parser leniency:** trailing bytes inside a section
  skipped (function bodies exact), custom section needs no
  valid name, `i32.const` overlong LEB to 10 bytes with
  `as i32` truncation. Strict: magic/version, section
  order/duplicates/unknown ids, section size past input,
  invalid value types/opcodes (SIMD, tail-call, stray
  `else`), limits min > max, shared/memory64 flags,
  duplicate exports, code/function count mismatch, locals
  over 100,000, nesting over 256 (100 nested blocks run),
  memory min over 65536 at load.
- **Imported memory/table instantiate empty** (above);
  imported globals are supplied by value in import order,
  count checked, types not. Multiple memories/tables are
  rejected at load even across import + defined.
- **Unchecked host boundary** (above): argument
  padding/truncation/coercion, host result type/count,
  imported global types. Host traps propagate; the host
  receives the import-function index (0-based among
  function imports).
- **Fuel/depth:** 200M fuel per top-level call (nested
  calls share it, `set_fuel_budget` overrides), depth 512
  traps on self-recursion, bulk ops cost one fuel each
  (64 KiB `memory.fill` on a budget of 10 pinned), fuel 0
  still returns from an empty function. Partial mutation
  before a trap is not rolled back.
- **Caps:** memory min 4097 / table min 10,000,001 load
  fine and fail at `Runtime::new`; `Memory::new` clamps
  min to 4096 silently; `memory.grow` honours the declared
  maximum and the cap, returning -1 past either.
- **Pub-field mutation** bypasses validation (mutated
  `br 5` body escapes the function and returns Ok, pinned).
- **Numeric semantics** are otherwise spec-shaped in the
  vectors: wrapping arithmetic, div/rem traps (including
  INT_MIN / -1), shift-count masking, signed/unsigned
  comparisons and loads, nearest-ties-to-even with signed
  zero, min/max signed zero, correctly rounded sqrt,
  trunc traps vs trunc_sat saturation, reinterpret and
  sign-extend. NaN payloads canonicalise in min/max
  (spec-permitted nondeterminism).

## Files

- `src/lib.rt` — the translation (3,084 lines), findings
  in its header.
- `tests/differential.rs` — 279 checks, modules encoded by
  a hand-rolled encoder in the test: header/section/parser
  shape and leniency pins, metadata and `Memory` direct,
  i32/i64 arithmetic/comparison tables, f32/f64 arithmetic,
  nearest/min/max/sqrt, conversions and all trunc_sat
  variants, control flow (block/loop/if/br_table/return/
  select/multi-value), locals/globals/calls/recursion/
  depth/fuel, host imports and imported globals, start
  function, memory load/store widths/grow/data segments/
  bulk ops, table/elem/ref operations, imported
  memory/table boundary, validation rejections (type
  mismatch, underflow, unreachable polymorphism, declared
  functions, alignment, data-count), and the finding pins
  above. Run against stripped Rust, 279/279 passed.
  `tests/lib.rs` is generated by the recipe and deleted
  afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Memory` /
   `types.Module` model references; adjust syntax, not
   semantics. Note the recursive `Instr` tree and the
   interpreter/validator recursion (nesting capped at 256,
   call depth at 512) will need a Rattle-side decision.
2. Decide with Jeff whether the findings (`table.grow`
   operand order/maximum, negative-offset panic,
   `table.get` null trap, active-segment dropping, parser
   leniency, imported memory/table instantiation, host
   boundary checks, bulk-op fuel) get fixed in the LenaOS
   source first — then re-translate and invert the finding
   pins — or proved as-is. The official Wasm spec test
   suite (or a reference engine) as external oracle for
   the non-finding cases belongs in that session too.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz module bytes differentially against the
   Rust original (bounded sizes — declared memory/table
   caps and fuel are the bounds that matter).
