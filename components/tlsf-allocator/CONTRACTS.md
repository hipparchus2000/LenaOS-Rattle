# TLSF allocator — contracts and proof status

> **Round 37 tlsf22 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf22 proved build: **3 errors**, all `grind` goals
> in `proofs/Lib.antt`; no src/spec change, no clause
> weakened. (1) Alloc loop-init chain component: plain
> grind listing `isPow2AlignBool_of_chain` explored the
> eqNatBool cond chain (align = 18 countermodel) and
> never reached the branch fact; now the lemma is
> applied in term mode so the inner plain grind's goal
> is the chain disjunction itself, at loop entry where
> the known is small. (2) Alloc returns shape premise:
> passed tlsf21, failed tlsf22 after the invariant
> component enlarged the known plain grind reads
> (nesting over 64, ranges facts uninstantiated,
> length terms unlooked); hints trimmed to the records
> the shape consumes, length lemmas added, still plain
> so the split path condition stays in reach.
> (3) Dealloc returns shape premise: `grind only`
> fences off the neighbour-allocated path conditions
> (in no named known field; plain passed tlsf19); back
> to plain grind over the trimmed list plus
> `deref-size` and the length lemmas. Preflight PASS
> (15 clauses, 0/0). Differential re-run: Python port,
> 42,000 random ops, PASS. **Not proved** — next VM
> build decides.
>
> **Round 37 tlsf21 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf21 proved build: **2 errors**; no src/spec change,
> no clause weakened. (1) Alloc returns chain premise:
> plain grind over args/max-align/ranges-returned facts
> still hit nesting over 64, no instance of
> ranges-returned-self-blocks-facts.1 — the alignment
> branch fact is in no named known field and the
> final-return known is too large for plain grind to
> reach it. Now the fact is carried through the scan:
> the alloc loop invariant (`proofs/Invariants.antt`)
> gains `isPow2AlignBool (maxNat align 16) ≡ true`,
> proved at loop entry (plain grind listing
> `isPow2AlignBool_of_chain`, as the passing need-total
> answer does at the same point; init is now the
> invariant tuple, bound/BestPrefix components the
> previous mega-grind unchanged), preserved and read
> at the return by `grind only` over `known.loop-i`.
> (2) Dealloc returns shape premise: `grind only` hit
> its distance limit; the listed set carried
> fields/lemmas the shape never consumes (user,
> saturating_add-free_count, ranges-after-if-i-gt0
> facts, `minNat_spec (free_count + 1)`, with_powers)
> — dropped, leaving args/in-Some/element-value, the
> two after-if branch records, len-2,
> borrow-deref_mut-2, end-self and take/drop/set.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf20 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf20 proved build: **2 errors**, both edge-of-limit
> grinds in `proofs/Lib.antt`; no src/spec change, no
> clause weakened. Alloc returns chain premise: plain
> grind over `isPow2AlignBool_of_chain` +
> args/max-align/elements read the whole known, hit
> nesting over 64, no instance of
> ranges-returned-self-blocks-facts.1; now the lemma
> applied in term mode, inner plain grind goal is the
> chain disjunction itself, listing args/max-align +
> the ranges-returned facts, elements dropped.
> Dealloc returns shape premise: plain grind hit the
> instance limit (passed tlsf19); now `grind only`
> over exactly its already-listed fields. Preflight
> PASS (15 clauses, 0/0). Differential re-run:
> Python port, 42,000 random ops, PASS. **Not
> proved** — next VM build decides.
>
> **Round 37 tlsf19 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf19 proved build: **2 errors**, both single
> premises of the term-mode success lemmas in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc returns needFor premise: plain
> grind over both chain lemmas plus the connecting
> records hit the instance limit (nesting over 64,
> needFor = None countermodel); now
> `needFor_some_of_chain` in term mode — chain
> premise plain grind over just
> `isPow2AlignBool_of_chain` + args/max-align (chain
> fact in no named field, tlsf16), formula premise
> `grind only` over exactly the passing else-best
> `needFor_cases` fields. Dealloc returns used
> premise: grind listed no bound instance, never
> looked into `get_elem?` (old = new = 0, size = 1
> countermodel); now standalone `dealloc_used_eq`
> (valid + get + allocated + new.used = old.used −
> b.size; bound via `get_elem_inblocks` /
> `inblocks_alloc_size_le_usedSum`) in term mode,
> premises mirroring the passing ones. Preflight
> PASS (15 clauses, 0/0). Differential re-run:
> Python port, 42,000 random ops, PASS. **Not
> proved** — next VM build decides.
>
> **Round 37 tlsf18 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf18 proved build: **3 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc else-best `BestPrefix` extraction:
> invariant is in `known.loop-i`, unlisted (grind
> never looked into `length blocks`); now term-mode
> `bestPrefix_at_length` mirroring
> `foundPrefix_at_length`, invariant (loop-i listed)
> and i = length each a small `grind only`. Alloc
> returns plain grind hit the instance limit again
> (nesting over 64, `Structural h'` countermodel):
> now `alloc_success_result` applied in term mode,
> each of its 17 premises a small grind — needFor
> plain (alignment-chain fact is in no named field),
> get/free/fit plain over loop-i/after-loop-i/
> in-Some-best/deref-block, field equations plain
> over end-self/saturating records, shape plain over
> after-if-size-ge32/deref_mut/end-self plus
> take/drop/set lemmas. Dealloc returns plain grind
> hit the instance limit (`Structural h'`,
> replicate/zip_with not unfolded, no instance of
> ranges-after-if-i-gt0 facts): now
> `dealloc_success_result` in term mode likewise
> (15 premises), replicate/zip_with unfolded, shape
> grind lists after-if-i-gt0/after-if-i-len-5/len-2/
> borrow-deref_mut-2 and the ranges facts named.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf17 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf17 proved build: **4 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Dealloc prev-coalesce `DeallocResult`
> mega-grind hit the step limit; prev and both
> (same shape, both at the edge) are now term-mode
> tuples mirroring next-coalesce, with standalone
> `dealloc_no_live_after_coalesce_prev` / `_both`
> and `inblocks_coalesce_prev_frame` / `_both_frame`
> stated at j (b at j+1, c at j+2; new
> `dropN_add_three`). Alloc else-best need formula:
> the checked_add/map intermediates are named known
> fields (`checked_add-need_raw`, `in-Some`,
> `checked_add`, `map-need`) and were unlisted
> (field-0 = 33 countermodel); listed now, answer
> unfolds `maxNat`/`roundUp16`/`alignUp16`. Alloc
> returns plain grind hit the instance limit
> (passed tlsf16): now unfolds only
> `maxNat`/`roundUp16`/`alignUp16`/`replicate`/
> `zip_with`, lists `needFor_some_of_chain` +
> `isPow2AlignBool_of_chain`, the
> ranges-returned facts the log named and the
> connecting records; generic take/drop/set lemmas
> dropped. Dealloc else-found `FoundPrefix`
> extraction: invariant is in `known.loop-i`,
> unlisted (tlsf16's len/ranges/end-self changed
> nothing); `loop-i` listed there and in the
> i = length grind.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf16 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf16 proved build: **4 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc no-split `user + size` bound:
> copied from split (newB.size = need), no-split
> newB.size = b.size, so that grind now also lists
> `hfit` (need ≤ b.size). Dealloc next-coalesce
> suffix: `tiling_decomp` at i+1 gives `Tiling`
> over `dropN (i + 1 + 1)`, lemma states
> `dropN (i + 2)`, not definitionally equal; new
> `dropN_add_two` (induction) + transport grind
> for that argument. Alloc else-best chain premise:
> the alignment-chain branch fact is in no named
> known field (align = 17 countermodel), and is not
> needed — bad alignment is already an
> honest-failure reason in `AllocResult`;
> `alloc_else_best_result` now takes
> `needFor ≡ None ⊎ needFor ≡ Some need` (new
> `needFor_cases` from the need formula alone).
> Dealloc else-found `FoundPrefix` extraction now
> also lists `len`, `ranges-after-loop-i` and
> `end-self`, mirroring the passing alloc
> else-best BestPrefix extraction.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf15 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf15 proved build: **4 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc no-split `AllocResult` (instance
> limit) and dealloc next-coalesce `DeallocResult`
> (step limit) were the last two mega-grinds; both are
> now term-mode tuples mirroring the passing split /
> no-coalesce branches, with new standalone
> `dealloc_no_live_after_coalesce_next` (append-case
> elim; suffix from `tiling_decomp` at i+1 plus the
> dropN head equation) and
> `inblocks_coalesce_next_frame` (induction, d ≠ b/c).
> Prev/both-coalesce branches passed tlsf15 and are
> untouched. Alloc else-best `needFor` premise: plain
> grind read the whole known (nesting/instance limit);
> now `needFor_some_of_chain` in term mode, chain and
> formula premises each `grind only` over the
> already-named connecting fields. Dealloc else-found
> `FoundPrefix` premise: grind could not unfold it;
> new term-mode `foundPrefix_user_eq` transfers the
> invariant at `user.result` to `ptr.address`.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf14 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf14 proved build: **6 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc split `InBlocks hs.0 h'.blocks`:
> `hget` was unlisted, so `alloc_split_blocks_eq`
> stayed conditional (countermodel `get_elem? = None`);
> both lemmas now fully applied (`inl refl`).
> `dealloc_no_live_after_replace`: one `grind only`
> over partially applied tiling/injectivity lemmas
> never looked into `Tiling`/`InBlocks`; now `elim`
> the append cases in term mode (prefix / replacement
> / suffix), each branch fully applied tiling facts +
> injectivity, `replicate`/`zip_with` unfolded.
> Alloc/dealloc loop-preserved: the goal is the
> invariant pair `(i+1) % address_space ≤ length ×
> Prefix`, not the prefix alone, so the wrapper's
> implicit `m` never unified; both answers are now
> that pair (bound grind, wrapper), pinning
> `m = address_space`. Dealloc's loop-i record has no
> `found` field (i/is-between/invariant; invariant
> pins `found = None`), so found/found' are `None`.
> Alloc else-best `needFor` premise: `grind only`
> never tied `field-0` to size/align (unnamed
> checked_add/map intermediates); plain grind, as in
> the passing need-total answer. Dealloc else-found
> `FoundPrefix` premise: grind would not unfold it /
> instantiate its forall; new term-mode
> `foundPrefix_at_length` applied at `after-loop-i.i`.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.

"> **Round 37 tlsf13 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf13 proved build: **8 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc split / dealloc no-coalesce term
> tuples: `LiveBlockOf` is one component, so its
> three parts are now a nested tuple (9-vs-7 and
> 5-vs-3 component errors); alloc no-live grinds
> list `hlive` (`hlive.0.user ≡ user` was unlisted).
> `dealloc_no_live_after_replace`: `tiling_decomp`
> now applied to `htil hget` before projecting the
> prefix flag. Alloc/dealloc loop-preserved and
> alloc else-best / dealloc else-found: one
> `grind only` over every connecting field still hit
> distance/instance limits, and dealloc preserved
> named nonexistent `known.after-if-allocated` (the
> record is `known.not-then-allocated`; goal found
> is `None`). All four answers are now term-mode
> applications of their wrapper lemma, each premise
> a small `grind only` over just its fields; the
> preserved wrappers take the `(i + 1) % m` index
> with `m` implicit (unified from the goal) and the
> mod equation as a premise, and the else wrappers
> take `ValidHeap` of the new heap plus `SameState`
> as premises. Preflight PASS (15 clauses, 0/0).
> Differential re-run: Python port, 42,000 random
> ops, PASS. **Not proved** — next VM build decides.
>
> **Round 37 tlsf12 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf12 proved build: **6 errors**, all grind limits
> in `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc split `AllocResult` and dealloc
> no-coalesce `DeallocResult` components are now built
> in term mode (inr tuple, field equations as
> components), each remaining subgoal a small
> `grind only` or a standalone lemma at concrete
> arguments: new `inblocks_split_frame` (induction)
> and `dealloc_no_live_after_replace` (tiling position
> exclusion), `tiling_free_range_no_live` applied
> directly, concrete InBlocks instances for the
> dealloc frame; no generic lemma is listed. Alloc
> loop-preserved (distance limit) now connects the
> branch record to one `alloc_best_step` wrapper
> stated just before the answer, plus max-align /
> if-need-total. Alloc else-best, dealloc
> loop-preserved and dealloc else-found were plain
> grind reading the whole known; all three are now
> `grind only` over the named known fields plus one
> wrapper lemma stated just before the answer
> (`alloc_else_best_result`, `dealloc_found_step`,
> `dealloc_else_found_result`); dealloc preserved
> names `known.after-if-allocated` / `.found` by the
> same naming as alloc's `after-if-not-allocated`.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.

> **Round 37 tlsf11 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf11 proved build: **6 errors**, all grind
> instance limits in `proofs/Lib.antt`; no src/spec
> change, no clause weakened. Alloc split and dealloc
> no-coalesce success lemmas: one grind over
> ValidHeap + result together was too much, so both
> success lemmas (all six branches) now build
> `((Structural, WindowCoherent), result)` in term
> mode, each component a separate `grind only` with
> only the instances it consumes. New
> `alloc_split_blocks_eq` (induction) gives the
> canonical takeN-append form of the set(insert)
> blocks equation. Alloc loop-preserved is now
> `grind only` over the loop/element/branch records
> (plain grind read the whole known, nesting over
> 64) and neither preserved answer unfolds its
> prefix predicate, so the step lemmas match the
> goal term for term. Alloc else-best / dealloc
> else-found: the connecting known fields
> (after-loop-i, in-None-best/in-None, end-self,
> len, user) were unlisted and the result predicates
> were unfolded, so grind explored the saturating
> counter disjunct; both now list those fields,
> unfold almost nothing, and
> `bestPrefix_none_no_fits` takes any bestSize.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.

> **Round 37 tlsf10 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf10 proved build: **7 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. `dealloc_none_result` is now term-mode
> (grind could not synthesise the `LiveUser → ⊥`
> lambda from partially applied instances; its
> countermodel explored the saturating right
> disjunct at `free_count = u64::MAX`).
> `alloc_success_result`/`dealloc_success_result`
> grind instance limits: both now `elim` the shape
> disjunction first (split/no-split; four coalesce
> cases), each branch `grind only` over the common
> premises, that branch, and lemma instances
> partially applied to the concrete prefix/suffix/
> block terms instead of generic forall lemmas;
> alloc no longer unfolds `needFor`/`eqNatBool`/
> `roundUp16` (the 27-case chain expansion) —
> standalone `needFor_facts` extracts chain/need
> facts once. New helpers: `valid_heap_facts`
> (non-empty Structural/WindowCoherent facts, win
> existential carried), `tiling_prevFree_weaken`,
> `get_elem_of_dropN_head`,
> `tilingTo_prefix_prevFree_false`. Alloc loop
> preserved drops `only` (it fenced off ranges/deref
> facts; generic step lemmas found no term) and
> applies both step lemmas to
> blocks/i/need/best/best_size/element, plain grind
> like validate-preserved; dealloc preserved is the
> single `foundPrefix_step_keep` instance at
> `found=None` (loop-head value; a found block
> breaks) with known fields named. Alloc
> need-total/else-best early returns: mega-grind
> (30 generic lemmas, every unfolding) hit case/
> instance limits on the alignment-chain branches;
> now standalone `alloc_failure_result`,
> `bestPrefix_none_no_fits`,
> `isPow2AlignBool_of_chain`,
> `needFor_some_of_chain`, answers plain grind over
> just those instances, narrowed unfoldings.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops over 7
> windows incl. huge alignments, chain equivalence,
> tiling/used/largest/histogram oracle,
> honest-failure unchanged, double/foreign free
> no-op, free-all restores one block. **Not proved**
> — next VM build decides.

> **Round 37 tlsf9 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf9 proved build: **8 errors**. Five term-mode
> projection-shape errors in `proofs/Lib.antt` (tuple/
> sigma components project by flattened index `h.1`,
> `h.2`, … `h.8`, not nested pairs; forall-append
> helpers take the quantified block fixed), fixed with
> direct components and a standalone
> `bestPrefix_forall_fit_le`. `pow2_align16` was
> unprovable as stated — grind treats `bit_and` as
> uninterpreted apart from the mask lemma, and no mask
> instance connects `bit_and a (a - 1)` to `a % 16`
> (countermodel `a = 17`) — so alloc's alignment test
> and `specs needFor` now state the power-of-two
> alignments explicitly as the equality chain
> 16, 32, …, 2³¹ (bucketOf threshold shape). Observable
> behaviour identical: a power-of-two align above 2³¹
> previously reached need > total (or checked_add
> overflow) and returned null unchanged, and still
> does; only the `AllocResult` failure reason there is
> now `needFor ≡ None` instead of Some-need-over-total,
> success having already been impossible. No clause
> weakened. The two dealloc-returns grind instance
> limits: total-eq0 drops `only` and unfolds
> replicate/zip_with per the log; else-found goes
> through standalone `dealloc_none_result` with
> `grind only` over the named known fields.
> Preflight PASS (15 clauses, 0/0). Differential:
> Python port updated to the chain, 42,000 random ops
> incl. huge alignments, chain-vs-bit-test equivalence
> with the >2³¹ null argument, tiling/used/largest/
> histogram oracle, honest-failure unchanged,
> double/foreign free no-op, free-all restores one
> block. **Not proved** — next VM build decides; label
> movement possible from the alloc if-chain.
> LenaOS mirror note: kernel `heap.rs` bit test is
> observably equivalent; no mirror change needed for
> behaviour, only if exact source identity is wanted.

> **Round 37 tactic-goal fix (21 Dec 2026, local, UNVERIFIED).**
> First proved build of the slab-table design
> (`/tmp/r37-tlsf3.log`): **6 errors**, all tactic goals —
> init 3, largest_free 1, alloc 14, dealloc 7,
> live_histogram 5, validate 10 — and **zero raw-pointer
> errors** (TLSF had 28). Every loop invariant was ⊤.
> This round: prefix-predicate loop invariants for all
> five scans (`proofs/Invariants.antt`, predicates at the
> end of `specs/Lib.antt`), list/tiling lemmas by
> induction and explicit answers for the 44 retained/
> created goal labels (`proofs/Lib.antt`), and
> value-preserving shaping so code and spec arithmetic
> match term for term (division alignment, bit-test
> power-of-two in `needFor`, bucket thresholds in
> `bucketOf`; equivalences checked in the differential).
> Two goals were **false as stated**, fixed at the
> source, neither a weakening of a headline property:
> (1) churn counters overflowed at u64::MAX — they now
> saturate, exact until saturation, stated in
> `AllocResult`/`DeallocResult` (no `ValidHeap` bound is
> closed under +1, so exact-+1 + no-overflow + preserved
> validity was unsatisfiable); (2) `validate` returned
> Ok on a misaligned-start table, so Ok → `Structural`
> was false — it now checks start/end alignment.
> Implied bounds (`used ≤ total`, start/end % 16,
> `cap ≤ 5592404`) are explicit in
> `Structural`/`WindowCoherent`; validity unchanged.
> Preflight PASS (15 clauses, 0/0). Differential: Python
> port, 42,000 random ops over 7 windows incl. unaligned
> base, tiling/used/largest/histogram oracle after every
> op, honest-failure state-unchanged, double/foreign
> free no-op, free-all restores one block, plus shaping
> equivalences and the saturation/validate
> counterexamples. **Not proved** — only the next VM
> proved build can say that; expect label movement from
> the shaping (alloc not-power-of-two return, histogram
> leading-zeros goals gone, counter-overflow goals gone).
> LenaOS mirror note: kernel `heap.rs` needs the same
> saturating counters and validate alignment check to
> stay identical; not done here (component only).


> **TLSF RETIRED — slab-table replacement, 21 Dec 2026.**
> Round 37 proved build: 48 errors, 28 raw-pointer derefs
> with no proving rule (intrusive free lists alias user
> data; separation vocabulary not yet exposed). Jeff's
> decision: prove as-is bounded, else replace both sides
> with a provable slab/arena allocator, never weaken
> contracts. It was stuck, so TLSF is retired on both
> sides (LenaOS `kernel/src/common/mm/heap.rs` and this
> component; directory/GUID name kept for census
> stability). New design: sorted block-descriptor table
> (`Vec<Block>` here, packed u32 arrays in the kernel
> window prefix), best-fit, split/coalesce, honest
> failure, double-free/foreign-pointer no-op. Zero
> raw-pointer dereferences remain; contracts are over
> the table field, no ghost memory. UNVERIFIED: no VM
> proved build of the new design yet. Host evidence:
> LenaOS allocator host test passes (326,972 checks,
> incl. keystroke-churn and table-exhaustion
> regressions); Python spec model matches the Rust heap
> trace exactly over 3,000 random ops. Below this note,
> TLSF-era text is historical.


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
