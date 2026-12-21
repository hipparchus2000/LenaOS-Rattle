# TLSF allocator — contracts and proof status

**UNVERIFIED. Compile pending.** Every contract below is stated, none
is proved, and no Rattle/AnTT toolchain has been run. `src/lib.rt`
carries the `requires`/`ensures` clauses; `specs/Lib.antt`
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

## Per-function clauses in `src/lib.rt`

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
- `mapping_insert` — requires `32 ≤ size` (round 10, widened from
  `InsertableSize`: `validate` calls it on corrupt-heap header sizes
  that may be ≥ 2³¹, and code/model agree for all size ≥ 32, fl then
  ≥ 26); ensures model equality. Class in range follows only under
  `InsertableSize`, which remains `insert_free`'s precondition.
- `mapping_search` — requires `need ≤ 2³¹` (round 10: the rounding
  can wrap `usize` above that; alloc already checks
  `need ≤ total ≤ 2³¹ − 16`); ensures model equality, including the
  fl = 26 past-the-table result.
- `insert_free` / `remove_free` — contract over `ListInvariant`, not
  `ValidHeap`: mid-alloc/dealloc the tiling invariant is temporarily
  broken, the list invariant is not. This split is the main
  structural decision in the spec.
- `find_block` — requires `ValidHeap` + `need ≤ 2³¹`; ensures
  bitmap-candidate semantics, including the honest `None` meaning
  ("no class at/above search class", *not* "nothing fits").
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

## Round 10 separation-frame pass (21 Dec 2026, local, unproved)

Spec-reading against the bodies found clauses that were false or
unprovable as stated; all fixes are in `specs/Lib.antt` plus the
three contract bounds above, bodies untouched, nothing weakened at
a public boundary:

- **Frame clauses were false.** `AllocResult`/`DeallocResult`
  framed all memory outside the chosen/freed footprint, but
  `remove_free` splices the chosen/coalescing blocks' list
  neighbours' link words and `insert_free` writes the old class
  head's prev word — all outside that footprint. Now
  `MemFrameOutside` (footprint = chosen span for alloc, merged
  span for dealloc) with a `LinkWordOfFree` exception for
  +8/+16 words of pre-state free blocks, plus explicit
  `LiveBytesPreserved`. That owned-link-words/framed-rest split
  is the separation-logic content; no points-to connective is
  invented, since none is confirmed available to specs.
- **`ListInvariant` was false at its call sites.**
  `ListCoherence` included list-length = tiling-free-count, which
  fails mid-alloc (chosen unlinked, header still free),
  mid-dealloc (neighbours unlinked, headers still free) and at
  init's `insert_free` (uninitialised window memory). The count
  clause moved to `Structural`; `ValidHeap` is exactly as strong,
  the internal invariant is chains + bitmaps.
- **`floorLog2` capped at 30**, so model ≠ code for size/need
  ≥ 2³¹. Extended to 2⁶³; below 2³¹ unchanged.
- **Sentinel/headroom bounds stated**: `ValidWindow` base ≥ 1,
  `WindowCoherent` start ≥ 16 and end ≤ `usize::MAX − 2³¹`
  (alloc's `base + 16 + align − 1` needs the latter under
  `ValidHeap` alone).
- **Witnesses named**: split remainder (free, class head) in
  `AllocResult`, merged block (free, class head, covering the
  freed span) in `DeallocResult`; fallback disjunct now requires
  bitmap miss, as the code's `or_else` does.
- `InsertableFreeBlock` footprint disjointness;
  `FreeBlockInserted`/`Removed` splice values and conditional
  frames (no frame exception at address 8/16 when the neighbour
  is null).

Still open, in the order a proved build will hit them: the
number-to-pointer casts (addresses as `usize`, provenance
discarded at `init`; a pointer-provenance refactor of the core,
to be done with the toolchain, not blind), tactic goals
(`proofs/Lib.antt` is still only default `auto`; no loop
invariants), ghost-field encoding of `(mem, live)` (F8), and
`ReadableWindow` not bounding `validate`'s chain reads (F5).
Preflight passes locally (28 clauses); that is neither a compile
nor a proof.

## Round 12 tactic/ghost pass (21 Dec 2026, local, UNVERIFIED)

Baseline proved build on the VM (`//tlsf-allocator/proved:tlsf_allocator`,
round-11 tree): **49 errors** — 28 "no rule proves this statement:
this makes or follows a raw pointer", 9 functions with goals
`proofs/` doesn't answer (165 goal lines, incl. 28 by-hand
raw-deref subgoals and loop invariants for
largest_free/find_block_fallback/live_histogram/validate), and
12 functions with tactic-unproved goals (38 goal lines: mostly
`returns` ghost clauses, plus mapping_*/find_block arithmetic).
`used`/`total`/`churn` already prove. Proved exit 0 is not
feasible in one round: per Rattle's BY_HAND.md, every function
that dereferences the window needs a handwritten
separation-logic proof, and the ghost `mem : ℕ → ℕ` in specs is
not yet connected to owned raw bytes (`requires*`/`ensures*`
`bytes_at`), so read values are unconstrained for tactics and
loop invariants over list walks cannot be preserved yet. That
ownership encoding (starred clauses + a ghost field/formula
carrying the window, then by-hand proofs per dereferencing
function) is the remaining work, in that order; nothing was
stubbed and no clause was weakened to reduce the count.

Done this round, all strengthening or value-preserving:

- **Model aligned with code arithmetic** (`specs/Lib.antt`):
  `pow2 n = 2 ^ n` (was recursive, same values) and
  `floorLog2 n = cond (ltb n 32) 5 (log2 n)` (was a 64-way cond
  chain, same values). Core's `LeadingZeros` record is stated
  in `log2`, and goals present shifts as `x / 2 ^ k`, so the
  pure mapping goals become arithmetic instead of chain
  unfolding.
- **Bitmap ranges in `ListCoherence`**: `fl_bitmap < 2^26` and
  every `sl_bitmap[fl] < 256`. Without them the spec allowed
  bits the code never sets and `find_block`'s `trailing_zeros`
  could land ≥ 26 / ≥ 8 and index out of bounds under a
  supposedly valid heap — false safety by omission.
- **Empty-window coherence**: `WindowCoherent`'s total = 0
  branch (and `Structural`'s) now states used/bitmaps/heads
  zero, as empty/init-small establish. Before, `ReadableWindow`
  admitted total = 0 with nonzero bitmaps, `validate` returned
  `Ok`, and `ValidateResult`'s Ok → `StructuralExists` was false.
- **Provenance stated**: `WindowCoherent`/`Structural` carry
  `origin.address ≡ origin_addr ≤ start < origin_addr + 16`;
  `EmptyHeap`/`Initialised` name the origin;
  `FieldsUnchangedExceptLists` and the alloc/dealloc success
  cases now frame origin/start/end/total unchanged.
- **Tactic answers for the pure functions**
  (`proofs/Lib.antt`): default tactic is now `with_powers`
  (auto + shift/power lemmas); per-goal `grind` answers for
  `empty` returns and all 8 `mapping_insert`/`mapping_search`
  goals, with lemmas `bit_and_seven` (bit_and n 7 = n % 8),
  `mask_round_down` (masking = rounding down to a multiple of
  2^k, the division form `mappingSearch` states),
  `log2_ge_five`, and `AllZero`/`AllZeroRows` over `replicate`.

**Not yet verified**: these edits were synced to the VM but
the confirming proved build was not run (see the round-12
report); treat the goal reduction as intended, not measured,
until `bazel build //tlsf-allocator/proved:tlsf_allocator`
is run and the error count compared with the 49 baseline.

## Round 14 owned-bytes separation pass (21 Dec 2026, local, UNVERIFIED)

VM SSH was denied at the egress proxy this round, so nothing
here is compiled or proved; preflight passes (28 clauses).
Baseline is the round-13 proved log: 48 errors — 28 raw-pointer
by-hand sites, 9 functions with unanswered goals, 9 tactic-
unproved functions, 2 grind-limit errors in proofs/.

Done, all strengthening or value-preserving, bodies untouched:

- **`OwnedSeparation` stated and conjoined into `GhostValid`**
  (`specs/Lib.antt`): every free-block span and every allocated
  block's header/footer/base word is disjoint from every live
  user region. This is the owned-bytes partition (allocator
  words vs user words) the 28 by-hand dereference proofs need,
  stated over the ghost `mem` because no `requires*`/`ensures*`
  `bytes_at` vocabulary is confirmed available to specs —
  inventing it would break the typechecking rounds 9–13
  reached. It is implied by `Structural` +
  `LiveCorrespondence`, so which heaps are valid is unchanged;
  consumers (by-hand proofs, frame clauses) can now cite it
  by name instead of re-deriving tiling disjointness per site.
- **`ListChain` block bounds**: `32 ≤ blockSize` and
  `head + blockSize ≤ end` added. Without them a size-16 list
  member satisfied `ListCoherence` (`mappingInsert 16` is
  class (0, 4)), so `remove_free`'s `mapping_insert`
  precondition and `base+8`/`base+16` writes were unprovable
  from `ListInvariant` alone.
- **`ListedFreeBlock` explicit bounds**: `InsertableSize`,
  alignment, and `start ≤ base`, `base + size ≤ end`, all
  derivable from tiling at the alloc/dealloc call sites.
  `remove_free`'s overflow goals now have a hypothesis to
  consume.
- **`mask_round_down` restricted to `k ≤ 28`** (proof lemma
  only, no clause weakened): the sole call site is
  `mapping_search` with `need ≤ 2^31`, so `k = e - 3 ≤ 28`;
  the `k ≤ 64` form made grind abstract `2^k` to `2^64 - 1`
  and fail on a spurious counterexample (round-13 log).

Checked locally by a Python port of the `src/lib.rt` bodies
over a bytearray window (20,000 random alloc/dealloc ops,
5 window sizes incl. unaligned): `OwnedSeparation`, the new
`ListChain`/`ListedFreeBlock` bounds, and
`LiveBytesPreserved` held after every operation, and freeing
everything restored one free block. That validates the spec
clauses against the algorithm, not the AnTT encoding.

Still open, unchanged in kind: the 28 by-hand raw-pointer
proofs in `proofs/Invariants.antt` (their `given` types are
generated on the VM; the owned-bytes vocabulary they consume
is in Rattle's BY_HAND.md, not in this repo), loop invariants
for largest_free/find_block_fallback/live_histogram/validate
carrying the ghost existential, and the tactic `returns`
goals. Expected error movement on the next VM run: the two
grind-limit errors and remove_free's overflow/mapping goals
should reduce if grind consumes the new bounds; the 28
by-hand sites will not move until the BY_HAND vocabulary is
available. No LenaOS merge-back: no body or behaviour change.

## Round 15 (21 Dec 2026, local; round-14 proved log read)

Round-14 log: 46 errors = 28 raw-pointer no-rule + 9
"goals proofs/ doesn't answer" + 8 "tactic doesn't prove"
+ 1 grind-limit (`mask_round_down`). The tactic sections
are the real failing subset: remove_free/insert_free have
none, so their overflow/in_bounds/shl goals already
discharge under the default tactic once round 14's bounds
landed. No other component answers a by-hand raw-pointer
goal; every `proofs/Invariants.antt` in the tree gives
loop invariants only, and BY_HAND.md is not in this repo.

Done, strengthening or bug-fixing, bodies untouched:

- **`ChainContains` empty-list bug fixed**: `head ≡ 0`
  counted as containing `target ≡ 0`, making
  `InsertableFreeBlock`'s disjointness clause false at
  init (it quantifies over every coherent ghost `mem`,
  and `mem 0` is arbitrary). Init's
  `insert_free-requires` goal was false as stated.
- **`IsFreeBlockAt`/`IsAllocatedBlockAt` window bound**
  (`a + blockSize ≤ end`, from tiling): alloc's
  `overflow_add-base` split point had nothing to consume.
- **`mapping_insert`/`mapping_search` ensures bounds**
  (`result.1 < 8`; `size < 2^31 → result.0 < 26`), single
  conjoined clause so `ensures.value` keeps its shape.
- **`mask_round_down` grind facts**: `with_powers` +
  power monotonicity/positivity instead of
  `grind only (bit_and_step)`, which abstracted `2^k` to
  `2^64 - 1` ignoring `k ≤ 28`.
- **Explicit tactic answers** for the round-14
  tactic-failing goals that are ghost-witness/arithmetic
  work (init ×3, dealloc/histogram/validate early
  returns, find_block in_bounds ×3, alloc ×6). Main-walk
  `returns` goals needing the by-hand read/write ensures
  are deliberately not answered.
- **`proofs/Invariants.antt` created**: loop invariants +
  measures for live_histogram and validate only (addr ≤
  end; list_count ≤ free_count ≤ 2^31, the bound
  validate's `list_count + 1` overflow goal needs).
  largest_free/find_block_fallback `loop-cur` omitted:
  `cur` advances through a raw read whose value is
  unconstrained until the by-hand ensures exist, so no
  honest invariant/measure over it is provable yet.

Expected movement: the grind-limit error and some tactic
errors (init possibly whole, if its three answers land)
should reduce; the 28 by-hand sites, the 9 unanswered
errors and the main `returns` goals will not move until
the BY_HAND owned-bytes vocabulary is available to write
`(e : Entry …) → …-goal e` proofs against. Preflight:
PASS, 0 errors/warnings. No LenaOS merge-back: no body
or behaviour change (contract clauses only).

## Round 16 (21 Dec 2026) — lemma decomposition, BY_HAND survey

VM proved-build baseline (round 15 log): **59 errors**
(28 raw-pointer "no rule proves this statement", 13
grind-limit, 9 proofs-unanswered functions, tactic-fail
functions, witness/field-name errors). After round 16
(dev checker `--only impl-Heap-`, same error shape):
**44 errors** = 28 raw-pointer + 9 unanswered +
6 tactic-fail functions (init, largest_free, find_block
returns-then, find_block_fallback, alloc
remove/insert-requires, validate main returns) +
1 proof-file subproof (find_block heads-2 sl_bits
positivity in the advanced-fl branch).

Only `proofs/Lib.antt` changed. No body change, no
clause weakened, core not stubbed. Preflight: PASS
(28 clauses, 0 errors/warnings). Differential: no
runnable TLSF harness exists (TEST-VECTORS.md is
UNVERIFIED/hand-derived); body untouched, so nothing
to re-run.

Closed this round: mask_round_down, log2 bounds,
mapping_search mapping_insert-requires + returns,
dealloc both early returns (dealloc tactic-fail gone),
alloc not-power-of-two / need-total / or-else-none /
overflow_add-base, find_block three in_bounds goals
(heads-2 modulo the positivity subproof above),
live_histogram + validate total=0 early returns.
Technique: state early-return content as spec lemmas
with explicit ghost witnesses; answers extract
premises from `known`. `grind_qf` closed the or_else
BestFitResult extraction where `grind` hit step limits
at every budget. Explicit answers weaker than the
default tactic were removed — an explicit answer
replaces the default, so a failing one is worse than
none.

BY_HAND vocabulary found (rattle-src docs/BY_HAND.md,
library/bump, core Unsafe/Memory specs): assertions
`P ∗ Q`, `P ⊢ Q`, `itself`, `a ⨾ b`, `mono`; `room`,
`points`, `raw_bytes p n`, `own`/`place`/`shared`,
`alive`, `observed`. Starred clauses
`requires*`/`ensures* { specs.bytes_at p size }` take
and return raw memory and need by-hand proofs.
Whole-function: `f-by_hand: goals.f` in proofs with
`implementing` scripts (reserving/storing/loading/
returning/…). One labelled block: contract in
proofs/Invariants.antt (`f-label-given`), proof
`(e : Entry …) → f-label-goal e` in proofs/Lib.antt;
compiler already auto-segments each TLSF deref into
such subgoals. `unsafe impl Owns` (bump allocator's
Chunks/Top) makes the type own its window bytes.
Blocker: none of this is available to current Heap
methods — `&mut self` owns the fields, not the window;
ghost `mem`/`OwnedSeparation` is a predicate, not
`raw_bytes` ownership. Closing the 28 needs an
ownership redesign: starred `bytes_at origin total`
threaded through methods + by-hand scripts, or
`impl Owns` for Heap/a window wrapper, with live
regions separated from allocator words as real
ownership formulas.

Suspected false clauses (not weakened, flagged):
`ListedFreeBlock`/`InsertableFreeBlock` quantify over
every `mem` with `ListCoherence h mem`. Coherence
alone has no tiling/count constraint, so a fabricated
coherent `mem'` can give a listed block a different
size in the same mapping class, or chain members
overlapping an insert span. alloc's
remove_free-requires / insert_free-requires are
therefore likely unprovable as stated, not merely
grind-hard. Fix direction: single-mem combined
predicates or threading a ghost mem/live model
through contracts, with remove/insert frame clauses
connecting the mems. Init's insert_free-requires is
the exception (zero heads make disjointness vacuous).
