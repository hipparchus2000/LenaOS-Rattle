# wasm — WebAssembly parser, validator and interpreter

**UNVERIFIED — proved build attempt 11 (round 36) returned
1 error (`impl-Runtime-exec` goals its tactic doesn't
prove, 8 goals, after the attempt-10 hidden-binder
removal); reshaped below, awaiting the next VM session.
Never present this slice as proved.**
No server was used this round. The differential tests *have*
been run against the contract-stripped Rust (recipe in the test
header): **286/286 passed 21 Dec 2026** with
`~/.cargo/bin/rustc --edition 2021 -O`, and again with
`-C overflow-checks=on`, after the attempt-11 reshaping
(host regression 87/87 likewise, release-overflow and
debug).
That proves the translated bodies behave as the vectors
expect; it proves nothing about the Rattle contracts.
Preflight: **17 clauses, 0 errors, 0 warnings, PASS** —
contract lint only, not proof.

## Attempt 11 fixes (1 error / 8 goals, both sides)

Mirrored identically in LenaOS `wasm.rs` (bodies
re-verified identical modulo D1–D5 by stripped diff —
remaining diff is the header, the D2 boundary type, two
preflight-allow comments and HostFn line wrapping); no
clause weakened, behaviour bit-identical on every input,
including mutated oversized memory. All 8 goals were in
`exec`, unmasked once the hidden binder went:

- **Wrapping casts (5)**: `table.get`/`ref.func` pushed
  `*f as i32` (exact goal false for f ≥ 2^31 —
  counterexample f = 0x8000_0000), load/store formed
  `pop_i32 as u32 as u64` and memory.grow `pop_i32 as
  u32` (false for negative addresses/delta). These
  escaped attempt 3's cast sweep because the binder
  error masked `exec`'s goals. Now `wrap_i32(*f as
  i64)` / `wrap_u32(pop_i32(stack)?)`, the attempt-3
  forms.
- **`pages()` requires (2)**: memory.size called it
  through a `map` closure and memory.grow directly,
  with no cap guard — the requires
  `length data ≤ 268435456` is false for a mutated
  oversized memory (counterexample: 4097 pages). Both
  now guard-form as `Memory::grow` already did: past
  the cap memory.size keeps the exact wrapped page
  count the cast produced (mask form) and memory.grow
  charges nothing and returns -1, as before.
- **Index after `charge()` (1)**: `memories[0].grow`
  after the fuel charge — the `&mut self` charge call
  abstractly rewrites `memories`, so the `is_empty`
  fact does not carry to the index. Now
  `first_mut().ok_or(...)?`, the misc bulk-op shape;
  unreachable in real execution, a trap rather than a
  panic abstractly.

Regression: 4 checks added to both suites (286
differential / 87 host) — seeded + boundary funcref
wrap (0, 1, 2^31−1, 2^31, u32::MAX−1, u32::MAX, 32
seeded), load/store address wrap at the extremes and
32 seeded address/offset pairs against the native
oracle, memory.grow delta −1/i32::MIN/1, and
memory.size/grow at exactly 4096 and 4097 pages
(grow −1 under a fuel budget of 10, data unchanged).

## Attempt 10 fixes (1 error, proof layer only)

No body or clause changed on either side, so there is
nothing to mirror in LenaOS `wasm.rs` (bodies re-verified
identical modulo D1–D5 by stripped diff — remaining diff
is the header, the D2 boundary type, two preflight-allow
comments and HostFn line wrapping); no clause weakened,
no invariant field changed.

- **Hidden binder**: `impl-Runtime-exec` in
  `proofs/Invariants.antt` still took
  `collections-btree_map-BTreeMap-read-Hidden`, which the
  attempt-10 log says nothing here can pass to it, so
  remove that binder. Binder and its
  `Rattle.std.contracts` import are removed; the record
  now has the plain `impl-Runtime-exec-given {𝓁, _}`
  shape of every other record in the file. This is the
  same finding as attempt 8's String binder, one type
  later: attempt 3 added both hidden binders on the
  log's direction then, attempts 8/10 removed them on
  the log's direction now. The unpassable binder made
  the definition unusable, so removing it strengthens
  nothing and weakens nothing — the loop invariants it
  guarded are stated exactly as before.

## Attempt 8 fixes (4 errors, proof layer only)

No body or clause changed on either side, so there is
nothing to mirror in LenaOS `wasm.rs` (bodies re-verified
identical modulo D1–D5 by stripped diff); no clause
weakened.

- **Hidden binder**: `impl-Runtime-exec` in
  `proofs/Invariants.antt` took
  `string-String-read-Hidden`, which the log says nothing
  here can pass to it. That binder (and its import) is
  removed; the BTreeMap hidden binder stays.
- **Parser loop goals (3)**: the counted-loop bounds in
  `parse`/`parse_instrs_until_end`/`parse_instr` were
  stated against the length of the *current*
  `self.old.data`, which a `&mut self` callee abstractly
  rewrites, so each `loop-...-preserved` goal was false
  as stated. The bounds are now stated against the
  captured loop end (`now.<counter>-end` = `data.len()+1`
  at loop entry; the piper attempt-4 / bundle2 form),
  preserved directly from the loop test. The exec bound
  had the same flaw against the current
  `self.old.fuel_budget` (recursive `exec` abstractly
  rewrites it; its goals were masked by the binder
  error), so it too is stated against its captured end.
  Proof-internal only: the bounds are the same numbers
  the ranges capture.

## Attempt 4 fixes (14 errors, both sides)

Mirrored identically in LenaOS `wasm.rs`; no clause
weakened, behaviour bit-identical on reachable inputs.

- **Invariant fields/shape (4)**: a record must list
  every loop in its function. `parse` gains its 19
  section-body loop fields, `parse_instr` `loop-self`,
  `exec` `loop-instr`, all top stated as `0 ≤ 0` (their
  goals closed in attempt 4 with no invariant help; no
  clause rests on them). The counted loops were
  inclusive ranges — RangeInclusive iterators with a
  `<var>-iterator` field and no counter — and are plain
  ranges now: `0..data.len() + 1` (sections/instrs/If)
  and `0..fuel_budget` for exec (a further iteration
  could only meet the fuel-out head check, the same Err
  as falling out unfinished; `fuel ≤ fuel_budget`).
- **Tactic goals (10)**: rem masks in
  `u64_to_f64`/`u64_to_f32`/`f64_to_f32` are
  `(1 << shift).saturating_sub(1)` (the `2^shift ≥ 1`
  pow fact was not derivable); `f32_to_f64` exponent is
  `exp + 896`, not `exp - 127 + 1023` (underflowed for
  exp < 127); `isqrt_u128` guards `y == 0` (unreachable)
  and `wrapping_add`s the Newton sum (< 2^65 reachable);
  `sqrt_f64` saturates `k -= 2` and the
  `a - sig * sig` remainder and guard-forms the
  `biased`/`sig` casts; the unsigned div/rem closures
  (0x6E/0x70/0x80/0x82) guard on the wrapped divisor
  itself (`ub == 0` iff `b == 0`), which the goal sees.

## Attempt 3 fixes (63 errors / 255 goals, both sides)

Mirrored identically in LenaOS `wasm.rs` (bodies identical
modulo D1–D5; D5 is the Rattle-only `+ Unconditional` on
`HostFn`, the hid-report shape discharging the FnMut
call_mut requires goal). No clause weakened.

- **Invariant names/forms**: Parser given-names take the
  lifetime segment (`impl-Parser-a-*`, per did-you-mean);
  `impl-Runtime-exec` takes its hidden String/BTreeMap
  read types (gguf shape); isqrt/sqrt counters are
  `usize` ranges so invariant bounds are ℕ, not ℤ.
  `import_count`/`vts` are counted loops with invariant
  records (ota shape) — `filter().count()`/`collect()`
  lengths were opaque.
- **Cast goals (the bulk)**: Rattle `as` casts carry
  exact-conversion goals, false for Wasm wrapping/
  rounding/truncating casts. All such conversions are
  now bit constructions and mask arithmetic:
  `wrap_u32/i32/u64/i64`, `trunc_u8/u16`, `sext8/16`,
  `trunc_mag_u64` (sat/trunc float->int), `u64_to_f32/f64`
  and `i32/i64_to_f32/f64` (round-to-nearest-even),
  `f32_to_f64` widening and `f64_to_f32` demotion by
  bits. Verified against the Rust casts on 2M random
  bit patterns plus rounding-boundary magnitudes
  (oracle harness, not committed).
- **NotNan goals**: float add/sub/mul/div case-split
  NaN-producing operands first (NaN, opposite
  infinities, inf*0, inf/inf, 0/0) and return NaN
  explicitly; floor/ceil/nearest clamp to state
  finiteness (ai-math shape), identity on reachable
  values.
- **Index/overflow/requires goals**: indexing is
  `get`/`get_mut` (parser version bytes, declared
  functions, active segments, bulk ops, load/store via
  a plain `read_mem` fn instead of the closure whose
  requires were open at every call site); pos/depth/
  shift counters saturate; `keep_top` is checked_add +
  guard form; clause returns (`load`, `Runtime::new`)
  are guard forms stating the ensures as branch facts;
  `Memory::grow` guards the `pages()` requires cap
  (past it grow returned -1 anyway); `numeric_sig`'s
  requires is guarded at the Checker call site;
  table.size clamps at i32::MAX.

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
`MAX_TABLE_ELEMS` 10M; growth past either (or past a declared
maximum) fails as -1. Imported functions are supplied by the
host (the JS bridge) through the `HostFn` callback, which
receives the import-function index.

## Round 36 fixes (both sides, LenaOS + Rattle)

Applied identically to LenaOS
`kernel/src/common/browser/wasm.rs` and this translation;
GUID `1f56b675-d8b6-5335-b206-5d40d1448ed6` preserved,
bodies identical modulo D1–D4 (see `src/lib.rt` header).
The previously pinned findings are fixed and their
differential pins inverted:

- **`table.grow` operands reversed + maximum ignored** —
  delta is popped from the top, init funcref below it;
  the declared table maximum (captured at instantiation)
  and the appliance cap both bound growth, -1 past either,
  table unchanged. Boundary-tested at max-1/max/max+1 and
  delta = u32::MAX.
- **Negative active-segment offset panicked** — offsets are
  read as u32 addresses with checked range arithmetic;
  instantiation fails cleanly (data and elem).
- **`table.get` on null trapped** — returns null; only
  out-of-bounds traps.
- **Active segments not dropped** — active data/elem and
  declarative elem segments are dropped at instantiation;
  `memory.init`/`table.init` from them traps for n > 0.
- **Parser leniency** — trailing bytes inside a section
  reject; a custom section must carry a valid UTF-8 name;
  `i32.const` is a 5-byte-max signed LEB with range check
  (2^31 rejects); block types and `ref.null` heap types go
  through a checked s33 reader (a type index of 2^32 no
  longer truncates to type 0, other negative block types
  reject); the limits flag is a single byte, not a LEB.
- **Imported memory/table instantiated empty** — load still
  accepts (valid module), `Runtime::new` fails, matching
  the JS layer's LinkError. Structural limits are also
  re-checked at instantiation for hand-built modules.
- **Unchecked host boundary** — `call_func` requires exact
  argument count and types; host results require exact
  count and are converted to the declared result types
  (JS ToInt32 wrapping for i32, because the JS bridge
  returns loosely typed Numbers — integral as i64,
  fractional as f64 — so rejection would break JS imports;
  conversion keeps the stack/caller types exact).
  Imported global values are type-checked; defined-global
  init and segment-offset constant expressions must
  produce exactly one value of the right type (no silent
  default/coercion).
- **Bulk ops cost one fuel** — `memory.init/copy/fill`,
  `table.init/copy/fill/grow` charge one fuel per
  byte/element, checked before any mutation (an
  out-of-fuel bulk op traps with memory/table untouched);
  `memory.grow` charges per new page, but only when the
  grow will succeed — a failing grow still returns -1,
  including delta = u32::MAX. Call depth 512 and the
  fuel-0 empty-function behaviour are unchanged.
- **Quadratic uncharged work** — duplicate-export
  validation was O(exports²) (now an O(1) length check);
  `call_func`/`Call`/validator scanned or collected the
  import list per call (function types are precomputed
  once in `Runtime` and the `Checker`); globals were
  cloned per defined global and per validated function,
  and whole data/elem segments cloned at instantiation
  and per `memory.init`/`table.init` (all removed).
- **Mutated-module traps** — a branch escaping a function
  traps instead of returning Ok; block/loop/if normal
  completion trims to the declared results; table/memory
  ops with no table/memory or a wrong index trap
  (`table.init`/`table.copy` indices were previously
  dropped on the floor); defined-function results are
  type-checked. Pub fields still bypass load-time
  validation in general — see limits.
- **Checked ranges everywhere** — bulk/load/store/segment
  `start + n` arithmetic is overflow-checked, so the u32
  extremes trap instead of wrapping (32-bit usize) or
  panicking (debug builds).

## Proved-build preparation (round 36)

- **Counted loops**: every `while`/`loop` is now a counted
  range loop with a unique counter (section scan,
  instruction scan, If then-branch scan, wasm `Loop`
  execution bounded by `fuel_budget + 1`, `isqrt_u128`,
  `sqrt_f64` normalisation), each with a record in
  `proofs/Invariants.antt` stating the counter bound.
  Other loops are for-each/plain ranges. Recursion is
  bounded by `MAX_NESTING` (256) / `MAX_DEPTH` (512) /
  fuel; whether the proved build accepts those measures
  is for the VM session — the invariants file says so
  rather than claiming it.
- **Contracts**: 17 clauses. One pre-existing clause was
  **false as placed** and is corrected, not weakened:
  `result ≤ length self.now.imports` sat on `func_type_of`
  (result is `Option<&FuncType>`; counterexample: any
  call) and now sits on `import_count`. `as_str` was
  strengthened to `5 ≤ length ≤ 8` ("table" is the
  counterexample to any larger lower bound). Added true
  structural bounds: `Memory::new` data length,
  `Memory::grow` cap-or-unchanged, `Memory::pages` under
  a stated requires, `read_count` ≤ 1,000,000,
  `numeric_sig` total on 69..=196, `load` version/single
  memory/table, `Runtime::new` table/memory caps,
  `vts`/`take_args`/`keep_top`/`pop_i32` length facts.
  No clause states anything about the recursive `Instr`
  tree (abstract in the clause layer, the html Element
  situation) and no float clause is stated because
  `fin_le` forms are false at NaN (counterexample:
  `floor(NaN) = NaN`, `fin_le NaN NaN` is false) —
  omission, not weakening.
- **Specs**: new `specs/Lib.antt` with `is_ok`/`is_err`
  copied from the fat-read-path specs, with the
  recursive-type and NaN reasoning recorded.
- `proofs/Lib.antt` unchanged (auto tactic).

## Provenance and deviations

- Source: `kernel/src/common/browser/wasm.rs` in LenaOS
  (`~/workspace/lenaos-bugfix`), 3,336 lines after round 36
  (`wc -l`); this translation 3,506 lines including header,
  boundary type and clauses. No `unsafe` either side.
- D1 `alloc::` → `std::` on the 4 use lines. D2
  `BrowserError` duplicated verbatim as a marked BOUNDARY,
  `crate::println!` → `println!`, `init()` `#[unconfined]`.
  D3 contract clauses and 14 `#[total]` marks (plainly
  non-allocating, non-panicking helpers only). D4 `Drop`
  derives and `#![targets("x86_64-linux")]`.
- Browser tranche 4b (20 Dec 2026): the WASM engine as a
  Rattle userspace library for LenaOS running in userspace
  within Unix/Linux (Hurd-style). No syscalls; no
  file/network I/O in the component.

## Remaining limits (honest list)

- `Memory::new` clamps `min` to 4096 by design; its
  contract states the clamp. A declared memory/table over
  the appliance caps loads and fails at `Runtime::new`
  (memory min over the spec 65536 fails at load).
- Pub fields bypass load-time validation; round 36
  hardened the exec shapes above, but funcrefs are still
  i32-encoded (null = -1) and numeric exec trusts the
  validator for operand types.
- `call_func` clones the function body per call (the
  borrow workaround; take-and-restore breaks recursion),
  so call cost includes O(body) uncharged allocation.
  Native stack depth is call depth (512) × block nesting
  (256) exec frames in the worst case.
- Partial mutation before a trap is not rolled back,
  matching trap semantics. NaN payloads canonicalise in
  min/max (spec-permitted nondeterminism).
- Numeric semantics are spec-shaped in the vectors:
  wrapping arithmetic, div/rem traps (including
  INT_MIN / -1), shift-count masking, signed/unsigned
  comparisons and loads, nearest-ties-to-even with signed
  zero, min/max signed zero, correctly rounded sqrt,
  trunc traps vs trunc_sat saturation, reinterpret and
  sign-extend.

## Files

- `src/lib.rt` — the translation, round-36 header.
- `specs/Lib.antt` — contract vocabulary (round 36).
- `proofs/Invariants.antt` — counted-loop records
  (round 36); `proofs/Lib.antt` — auto tactic.
- `tests/differential.rs` — 286 checks (recipe in its
  header; `tests/lib.rs` is generated and deleted
  afterwards). LenaOS-side regression:
  `tests/rattle_round36_wasm_host_test.rs` in
  `~/workspace/lenaos-bugfix` — 87 checks, boundary /
  seeded-differential / type-extreme / mutation-fuzz,
  passed release and overflow-checks builds.

## Compile-later checklist (VM session)

1. Next attempt: confirm the attempt-11 shapes
   discharge (exec wrap casts, pages() cap guards,
   first_mut after charge; exec with no hidden
   binders, parser and exec counter bounds against
   the captured loop ends); adjust syntax, not
   semantics. The recursive
   `Instr` tree and the parser/checker/exec recursion
   measures (`MAX_NESTING`/`MAX_DEPTH`/fuel) will need
   a Rattle-side decision, as with html's Element.
2. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
3. Re-run `tests/differential.rs` against the Rattle
   build; the official Wasm spec test suite (or a
   reference engine) as external oracle belongs in that
   session too.
