# TLSF allocator — contracts and proof status

**UNVERIFIED. Compile pending.** Every contract below is stated, none
is proved, and no Rattle/AnTT toolchain has been run. `src/heap.rt`
carries the `requires`/`ensures` clauses; `specs/heap_spec.antt`
defines the predicates they reference. This file maps the plan's
headline properties to those clauses, records what is deliberately
not contracted, and lists the holes and findings from reading the
source (text only; the cloned code was not executed).

## Headline properties (docs/PLAN.md, slice 2)

| Property | Where stated | Status |
|---|---|---|
| Allocation returns non-overlapping blocks | `ValidHeap` ghost live set: user regions pairwise disjoint, each inside its block, before the footer; `AllocResult` frame clause preserves other live bytes | Stated, unproved |
| Free coalesces | `ValidHeap`: no two adjacent free blocks; `DeallocResult`: merges both physical neighbours; corollary: freeing everything in any order restores one free block of size `total`, `used = 0` | Stated, unproved |
| Largest-free-block accounting honest | `largestFreeBlock` = maximum free-block size (not `total - used`); `largest_free` ensures equality with it under `ValidHeap` | Stated, unproved |
| Failure is a value, not a panic | `AllocResult`: null exactly when alignment is invalid or no free block holds `needFor size align`, heap byte-for-byte unchanged; no `#[never_panics]` claimed yet — panic-freedom (overflow, indexing) is a proof obligation, see holes | Stated, unproved |

Supporting properties also stated: alignment honoured
(`result % max(align,16) = 0`, always at least 16), `used` accounting
exact (block sizes, header/footer/slack included; split slack charged
is 0 or 16 bytes, since block sizes are multiples of 16), churn
counters exact (successful allocs / block bytes / effective frees
only), split remainder reinserted when ≥ 32 bytes, bitmap search never
returns a too-small block (mapping lemma), fallback is true best-fit,
double-free narrow case is a no-op, `validate` returns `Ok` iff
structurally valid.

## Per-function clauses in `src/heap.rt`

16 clauses inserted; bodies otherwise verbatim (diff against the Rust
original is header + clauses only).

- `empty` — ensures `EmptyHeap`.
- `init` — requires `ValidWindow`; ensures `ValidHeap` + `Initialised`
  (capped/aligned window, one free block, or empty heap if < 32 bytes
  survive alignment).
- `used` / `total` / `churn` — ensures projection equality. Trivial
  as stated; their honesty comes from `ValidHeap`, which callers must
  have established. Deliberately no `requires` on these three: they
  only read fields, so they are safe on any `Heap`, valid or not.
- `largest_free`, `live_histogram` — require `ValidHeap` (they walk
  lists / tiling through raw pointers); ensure equality with the
  model functions.
- `mapping_insert` — requires `InsertableSize` (multiple of 16,
  32 ≤ size < 2³¹); ensures model equality, hence class in range.
- `mapping_search` — no requires (total on all `need`, including the
  fl = 26 past-the-table result); ensures model equality.
- `insert_free` / `remove_free` — contract over `ListInvariant`, not
  `ValidHeap`: mid-alloc/dealloc the tiling invariant is temporarily
  broken, the list invariant is not. This split is the main
  structural decision in the spec.
- `find_block` — ensures bitmap-candidate semantics, including the
  honest `None` meaning ("no class at/above search class", *not*
  "nothing fits").
- `find_block_fallback` — ensures true best-fit; `None` iff nothing
  fits. Together with `find_block` this gives honest failure.
- `alloc` — requires `ValidHeap` + `AllocArgsInRange`; ensures
  `ValidHeap` + `AllocResult` (null-iff, alignment, accounting,
  frame).
- `dealloc` — requires `ValidHeap` + `FreeablePointer` (null, live,
  or the narrow double-free case); ensures `ValidHeap` +
  `DeallocResult` (coalescing, accounting, frame, no-op cases).
- `validate` — requires `ReadableWindow`; ensures `Ok` iff
  `StructuralValid`. Note the asymmetry: `Ok` does not prove full
  `ValidHeap`, because the ghost live set and churn history are not
  checkable from memory.

No `#[total]` or `#[never_panics]` anywhere. Termination of the list
walks depends on acyclicity (part of `ListInvariant`), and
panic-freedom depends on discharging every arithmetic/indexing
obligation; claiming either attribute now would be asserting what the
compile-later phase has to prove.

## Deliberately not contracted

- **Exact address choice.** The allocator is deterministic (bitmap
  head-of-class, LIFO within class, fallback scan order), but
  `AllocResult` states existence/properties, not the exact pointer.
  Exact offsets are pinned by `TEST-VECTORS.md` for differential
  testing instead; strengthening the contract to exact choice is
  possible later if a proof wants it.
- **Contents of allocated memory.** Uninitialised (stale bytes from
  previous occupants, list pointers, headers). No zeroing promise —
  matching `GlobalAlloc::alloc`, not `alloc_zeroed`.
- **Thread safety / reentrancy.** The core takes `&mut self`; the
  spin lock lives in the untranslated kernel wrapper
  (`allocator.rs`). Interrupt-context allocation is excluded by the
  kernel's single-core, no-alloc-in-interrupt rule, also wrapper-side.
- **`GlobalAlloc`/`Layout` guarantees.** `Layout`'s bounds (size +
  align ≤ `isize::MAX`, align a power of two) are what make several
  preconditions below unreachable in the kernel; the core contracts
  state their own bounds so they do not silently depend on `Layout`.
- **`realloc`.** Not implemented in the core; the wrapper inherits
  the default alloc-copy-free. Nothing to translate.
- **Timing.** O(1) bitmap search / O(free blocks) fallback are design
  claims in the source comments, not contracts; Rattle proves no
  constant-time properties anyway (per docs/PLAN.md).

## Holes and findings (from reading, not running)

- **F1 — unchecked `need_raw + 15` in `alloc`.** `size + overhead` is
  `checked_add`, but rounding up (`(need_raw + 15) & !15`) is not. A
  direct caller with e.g. `size = usize::MAX - 24, align = 16` wraps
  `need` to a small value in release (panics in debug) and can be
  handed a tiny block for an astronomic request. Unreachable via
  `GlobalAlloc`/`Layout`; `Heap::alloc` is `pub` and its safety
  comment states no bound. Contract response: `AllocArgsInRange`
  precondition. LenaOS-side suggestion (for Jeff, not actioned):
  state the bound in the safety comment, or use `checked_add(15)`.
  Per plan, findings go back as LenaOS issues — none filed from here.
- **F2 — alignment promotion quirk.** `align.max(16)` runs before the
  power-of-two check, so `align` ∈ {0, 3, 12, …} is silently treated
  as 16 rather than rejected; `align = 24` returns null. Preserved
  as-is in `needFor`; differential vectors pin it.
- **F3 — double-free guard is narrow.** It works when the freed block
  still exists unchanged (the host test's case). If the block has
  coalesced or been reused, the word at `ptr - 8` and the header at
  the old base may be anything, and the checks may not save the
  lists. The source comment says as much ("common case"); the
  contract's `FreeablePointer` says it precisely.
- **F4 — `dealloc` reads before it validates.** The base word at
  `ptr - 8` is read for any in-window pointer, live or not. Fine
  under the safety contract; it means `dealloc` cannot be made safe
  for arbitrary pointers by its own checks alone.
- **F5 — `validate` is not safe on arbitrary corrupt state.** A list
  node at `end - 16` makes it read `cur + 16` out of window; a cycle
  is caught only by the count check after walking. Hence
  `ReadableWindow` as a precondition: checker for believed-valid
  heaps, not a parser. (Slice 3's FAT parser is the opposite case.)
- **F6 — histogram top bucket.** Sizes above 2³⁰ (possible: total can
  reach 1280 MiB in the kernel, cap is 2³¹ − 16) are clamped into
  bucket 25, so the comment's "32 B..1 GiB" understates it. Model
  states the clamp; behaviour preserved.
- **F7 — counter/arithmetic overflow obligations.** Churn counters
  are `u64` and increment unchecked (2⁶⁴ allocations to wrap —
  unreachable, still an obligation). `init` computes `base + 15` and
  `base + size` unchecked; `alloc` computes `base + 16 + align - 1`
  unchecked. All are covered by `ValidWindow`/`AllocArgsInRange`
  headroom, and each will surface as a proof obligation at compile
  time. `debug_assert!`s in `insert_free`/`remove_free`/`find_block`
  likewise need a Rattle-side decision (keep as obligations, or
  promote to contract clauses — the clauses above already imply
  them).
- **F8 — the ghost-state encoding is the real work.** As the spec
  header explains, `ValidHeap` is over (fields, window memory, live
  set), none of which Rattle can see from the struct alone. Options
  for compile-later: ghost field carrying the model, contracts over
  a model parameter, or refactoring the core onto an owned buffer
  with offsets instead of raw addresses (easier to prove, no longer
  as-is, and changes the differential story). Not decided here;
  translation kept as-is per instructions.

## Suggested proof order (compile-later)

1. Mapping lemmas (`mappingInsert` range, class lower bounds,
   `mappingSearch` guarantee) — pure arithmetic, no pointers.
2. `ListInvariant` preservation by `insert_free`/`remove_free`.
3. `init` establishes `ValidHeap`; `find_block`/`find_block_fallback`
   semantics.
4. `alloc`/`dealloc` preserve `ValidHeap` with accounting and frame.
5. Corollaries: non-overlap, honest failure, full coalescing.
6. Only then consider `#[never_panics]` / `#[total]` on the pure and
   walking functions respectively.
