# TLSF ownership redesign — round 17 groundwork (local, UNVERIFIED)

> **RESOLVED BY REPLACEMENT, 21 Dec 2026.** Jeff's bounded
> prove-as-is attempt was round 37 (48 errors, 28
> raw-pointer). Rather than wait for separation-logic
> vocabulary, both sides now use the slab-table allocator
> (see README.md note and src/lib.rt header); TLSF is
> retired. This file remains as the audit record of why.

Status: spec/proof groundwork only. No allocator body or behaviour
change, no VM run, proved count unchanged (27/124, TLSF still
unproved; round-16 baseline 44 errors = 28 raw-pointer + 9
unanswered + 6 tactic-fail + 1 subproof). Preflight after this
round: PASS, 28 clauses, 0 errors/warnings. Nothing here is a
proof; only a VM proved build can say what moved.

## 1. Audit: the ∀-ghost clauses were false as stated

Root cause: `Heap` fields do not determine the ghost state
`(mem, live)`. Every predicate that quantified over *every*
coherent/ghost-valid interpretation therefore claimed the
function's actual result under interpretations where that result
is different. Verified with a Python model encoding the spec
definitions literally (`/tmp/tlsf_audit.py`, `/tmp/tlsf_audit2.py`
in the round-17 session; counterexamples reproduced below so the
evidence does not depend on /tmp surviving).

1. **ListedFreeBlock** (∀ mem, ListCoherence → … blockSize ≡ size).
   Heap: free 256 @4096 (class (3,0)), allocated 768 @4352,
   window [4096,5120). Fabricated coherent mem′: header/footer at
   4096 = 272 (same class (3,0), next/prev 0, in-window). Coherence
   holds, blockSize mem′ 4096 = 272 ≠ 256. False. This is why
   alloc's `remove_free-requires` goal was unprovable, not hard.
2. **InsertableFreeBlock** (∀ mem → every chain member disjoint
   from the insert span). Mid-alloc heap, free 256 @4864, insert
   span [4352,4608). Fabricated coherent mem′ chains
   4864 → 4352 (both class (3,0), prev words consistent); member
   4352 overlaps the span. False. Init was the exception (all
   heads 0, ChainContains vacuous — model-checked).
3. **FreeablePointer / DeallocResult** (∀ mem live, GhostValid →).
   Single allocated 256 @4096, real user 4112 (align 16).
   Alternate ghost-valid live′: user 4128 (align 32), base word at
   4120. Same fields, GhostValid holds, but ptr 4112 is neither a
   live user nor a double-free case in that ghost. False.
4. **LargestFreeBlock / FindBlockResult / BestFitResult /
   LiveHistogram / AllocResult** (∀ ghost). Window [4096,5664):
   free 512, alloc 256, free 544, alloc 256 (used 512, free list
   (4,0): 4096→4864). Alternate ghost-valid tiling: free 528,
   alloc 240, free 528, alloc 272 — same fields, heads, bitmaps,
   used, churn; boundaries shifted by 16 inside classes. Largest
   free 544→528, chosen block sizes and histogram buckets differ.
   AllocResult's success branch additionally required the (false)
   Find/BestFit conjuncts, so it was unsatisfiable on this heap.
5. **GhostValid was also incomplete, in the other direction.**
   Structural's count clause does not imply free blocks are
   exactly the list members: a fabricated chain member inside an
   allocated block's slack (header/footer/link words in interior
   words, span disjoint from the user region) satisfies coherence
   + count while the real free block is unlisted. The prose always
   intended exactness; the definition did not state it.

### Corrections made (intended meaning, not weakening)

In `specs/Lib.antt`:

- Single-mem content predicates `ListedIn h mem base size` and
  `InsertableIn h mem base size`; `ListedFreeBlock` /
  `InsertableFreeBlock` now carry one existential coherent mem.
- Combined preconditions `RemoveFreePre` / `InsertFreePre`
  (= WindowCoherent × the above), now used by
  `remove_free`/`insert_free` in `src/lib.rt`, so the list
  invariant and the membership/disjointness facts are about the
  *same* mem — two separate existentials would not guarantee that.
- `FreeBlockInserted`/`FreeBlockRemoved` gained the matching
  `InsertableIn`/`ListedIn` hypothesis on their ∀ mem clause
  (without it the splice claim was false for fabricated mem).
- `LargestFreeBlock`, `FindBlockResult`, `BestFitResult`,
  `AllocResult`, `DeallocResult`, `LiveHistogram`,
  `FreeablePointer`: ∀ ghost → single existential ghost witness.
  Callers supply the ghost from `ValidHeap`; producers must still
  establish the full outcome for that witness.
- `FindBlockResult`/`BestFitResult` Some branches now carry
  `ListedIn` (fallback choice is a list member by construction;
  previously unstated, and alloc's remove precondition needs it).
- `GhostValid` gained `FreeListExact` (both directions of
  free-blocks-are-list-members), completing the prose definition.
  Dealloc's coalescing neighbours consume the forward direction.
- Ghost ownership vocabulary: `Span` (lo,len), `SpanDisjoint`,
  `SpanInsideWindow`, `wordList`/`BytesAtGhost`, `headerSpan`,
  `footerSpan`, `linkSpans`, `baseWordSpan`, `blockSpan`,
  `userSpan`, `OwnsWindowGhost`. No Rattle surface syntax is
  invented; these name the spans a starred `bytes_at` / `impl Owns`
  redesign must own, in ghost form.

In `proofs/Lib.antt`: `valid_empty` (FreeListExact vacuity),
`dealloc_noop`, `dealloc_outside`, `alloc_noop_none/total/bestfit`,
`chosen_overflow` updated to the existential shapes. These are
unverified until the VM run; the early-return answers that were
closed in round 16 are the regression risk to check first.

Not corrected, audited and left: `AllocArgsInRange`,
`ValidWindow`, mapping predicates, `ListCoherence` bounds,
`WindowCoherent`, frame clauses (MemFrameOutside/LiveBytesPreserved
are over a named mem pair, not ∀-ghost), `ValidateResult`
(existential already), `Initialised` (via LargestFreeBlock).

## 2. Raw-pointer site census (28 derefs, src/lib.rt)

All go through `ptr_at(addr)` = `origin.byte_add(addr -
origin_addr)`; provenance is the window origin. "Owns" = the span
that must be allocator-owned (starred `bytes_at`) or shared-read
at that site; ghost names are the new spec vocabulary.

| # | line | fn | R/W | address | span / invariant needed |
|---|------|----|-----|---------|--------------------------|
| 1 | 220 | largest_free | R | cur | headerSpan cur; cur is ListedIn member, blockSize = free size |
| 2 | 224 | largest_free | R | cur+8 | linkSpans cur .0; next is next member or 0 (ListChain) |
| 3 | 285 | insert_free | W | base | headerSpan base; blockSpan base size owned, InsertableIn |
| 4 | 286 | insert_free | W | base+size-8 | footerSpan base size; same owned span |
| 5 | 289 | insert_free | W | base+8 | linkSpans base .0; same owned span |
| 6 | 290 | insert_free | W | base+16 | linkSpans base .1; same owned span |
| 7 | 292 | insert_free | W | head+16 | linkSpans head .1; head is old class head, disjoint from insert span (InsertableIn) |
| 8 | 307 | remove_free | R | base+8 | linkSpans base .0; ListedIn base size |
| 9 | 308 | remove_free | R | base+16 | linkSpans base .1; ListedIn |
| 10 | 310 | remove_free | W | prev+8 | linkSpans prev .0; prev is chain predecessor or 0 |
| 11 | 323 | remove_free | W | next+16 | linkSpans next .1; next is chain successor or 0 |
| 12 | 354 | find_block | R | base | headerSpan base; base is class head, ListedIn |
| 13 | 372 | find_block_fallback | R | cur | headerSpan cur; cur ListedIn member |
| 14 | 379 | find_block_fallback | R | cur+8 | linkSpans cur .0; ListChain next |
| 15 | 430 | alloc | W | base | headerSpan base; chosen blockSpan owned after remove_free |
| 16 | 431 | alloc | W | base+alloc_size-8 | footerSpan; inside chosen span, split remainder already reinserted disjoint |
| 17 | 436 | alloc | W | user-8 | baseWordSpan user; inside allocated span, disjoint from userSpan handed out |
| 18 | 461 | dealloc | R | user-8 | baseWordSpan user; ptr live or double-free (FreeablePointer ghost) |
| 19 | 465 | dealloc | R | base | headerSpan base; base from base word, in-window 16-aligned (checked) |
| 20 | 478 | dealloc | R | base+size | headerSpan of next physical block; tiling successor, FreeListExact if free |
| 21 | 490 | dealloc | R | base-8 | footerSpan of prev physical block; tiling predecessor, FreeListExact if free |
| 22 | 519 | live_histogram | R | addr | headerSpan addr; tiling walk, addr is block start or end |
| 23 | 556 | validate | R | addr | headerSpan addr; ReadableWindow only — corrupt-state reads, see §4 |
| 24 | 564 | validate | R | addr+size-8 | footerSpan; size checked in-window before read |
| 25 | 575 | validate | R | addr+size | headerSpan of next block; addr+size < end checked |
| 26 | 601 | validate | R | cur | headerSpan cur; cur in-window checked, size not yet |
| 27 | 608 | validate | R | cur+16 | linkSpans cur .1; needs cur+32 ≤ end (ReadableWindow head bound; chain successors not covered) |
| 28 | 612 | validate | R | cur+8 | linkSpans cur .0; same caveat as 27 |

Plus non-deref pointer sites: `origin` field, `ptr_at` itself
(byte_add provenance), `init` taking `base: *mut u8`, `alloc`
returning `ptr_at(user)`, `dealloc` taking `ptr`. Those are where
ownership enters/leaves: init must take `bytes_at base size`
(starred), alloc must give out `bytes_at user req_size` while
retaining the rest of the block span, dealloc must take it back
(or the double-free case must be ownership-free, which is the
hard part — see step 5).

## 3. Migration order (VM-confirmed vocabulary required)

Do not write starred clauses / `impl Owns` into lib.rt until the
exact BY_HAND surface is confirmed on the VM; guessing syntax
locally would break the unproved build that currently passes.
Order, each step independently checkable on the VM:

1. **Probe**: smallest possible starred clause + by-hand proof on
   one read site (find_block #12) and one write site
   (insert_free #3), or `unsafe impl Owns` for a window wrapper
   vs Heap itself. Decide: Owns-on-Heap (methods get window
   ownership from `&mut self`) is strongly preferred if available
   — starred threading through every method signature is the
   fallback. Record which in CONTRACTS.md.
2. **init**: take window ownership, establish OwnsWindowGhost as
   real ownership; insert_free of the single block is the first
   splice proof (InsertableIn vacuous).
3. **insert_free/remove_free**: starred pre/post over
   blockSpan base size + linkSpans of the spliced neighbour
   (sites 3–11). Ghost side is ready: InsertFreePre/RemoveFreePre
   + FreeBlockInserted/Removed frame clauses state exactly the
   words written.
4. **Read-only walks**: find_block, find_block_fallback,
   largest_free (sites 1–2, 12–14) under shared ownership; add
   the missing loop-cur invariants (cur is a chain member, fuel =
   remaining chain length) once reads connect to ListChain.
5. **alloc/dealloc**: split/merge ownership transfer. Alloc:
   chosen span → allocated span + remainder span (reinserted) +
   userSpan given out. Dealloc: userSpan taken back, coalesce
   neighbours via FreeListExact, merged span reinserted.
   Double-free/no-op paths must not require ownership of ptr
   (caller may not have it) — keep them ghost-only or
   shared-read of baseWordSpan/headerSpan.
6. **live_histogram/validate** (sites 22–28): shared-read tiling
   walk. Validate's precondition is only ReadableWindow, so its
   ownership claim is weaker than GhostValid; either strengthen
   validate's requires to ValidHeap (contract change, check host
   tests' corrupt-state use) or keep validate's sites as
   explicitly assumed reads. Decide with Jeff; do not silently
   strengthen.
7. **Retire ghost mem** only when ownership formulas carry the
   same content: GhostValid becomes the refinement statement
   linking bytes_at content to mem/live, then mem/live can move
   into the Owns model. Until then both layers coexist and the
   ∃-ghost predicates above are the contract surface.

## 4. Remaining for the VM proved build

- Regression-check round-16 closures against the ∃-ghost shapes
  (alloc/dealloc early returns, find_block bounds, mapping_*).
- alloc remove/insert-requires and dealloc neighbour removes:
  now true statements; proof needs ListedIn/InsertableIn
  extraction from Find/BestFit (done in spec) and FreeListExact
  (dealloc neighbours, split-remainder disjointness from tiling).
- init/largest_free/find_block returns, find_block_fallback,
  validate main returns: tactic-fail in round 16; ∃-ghost shapes
  should help (witness = requires ghost), ownership still blocks
  the deref-connected parts.
- The 28 raw-pointer goals: blocked on §3 step 1, unchanged.
- validate sites 26–28: chain-successor reads have no in-window
  bound under ReadableWindow alone (only heads are bounded);
  ownership or a stronger requires must supply it.

## 5. LenaOS merge-back

No new allocator bug found; bodies untouched. Known findings
F1–F8 in CONTRACTS.md stand (F5 covers validate's corrupt-state
reads, including site 26's mapping_insert on a possibly-zero
header size). The false clauses were spec-encoding bugs in this
component, not LenaOS heap.rs bugs.
