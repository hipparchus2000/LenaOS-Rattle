# tlsf-allocator — LenaOS/Rattle slice 2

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


> **Update 19 Dec 2026 (evening):** body compiled unproved on the
> bootstrap VM; `specs/Lib.antt` transcribed from the pseudo-AnTT
> prose, still UNVERIFIED. See `../../docs/CONTRACT-FIXES.md`.

> **UNVERIFIED — compile pending.** This component has not been
> compiled, proved, or run. No Rattle/AnTT toolchain was available
> (slice 0 is blocked on a ≥32 GiB x86-64 Linux machine; see
> `../../slice0-toolchain-spike/README.md`). The translation below was
> produced by reading the LenaOS Rust source as text only — the cloned
> code was not executed — and every contract in it is stated, not
> proved. Do not present any part of this as verified, and do not
> treat a future `rattle build --unproved` success as verification
> either (per `../../docs/PLAN.md`, unproved guarantees nothing).

Translation of the LenaOS kernel heap core — two-level segregated fit
(TLSF) with boundary-tag coalescing, the allocator that replaced the
exact-size-class allocator in the 18 Dec 2026 OOM investigation — into
Rattle's Rust dialect, as-is, with contracts. Slice 2 of the phase-1
verified core in `../../docs/PLAN.md`: allocation returns
non-overlapping blocks, free coalesces, largest-free-block accounting
is honest, failure is a value not a panic.

## Files

- `src/lib.rt` — the translation. Function bodies are the Rust
  original verbatim; the only additions are a provenance header and
  16 `requires`/`ensures` contract clauses (diff against the original
  confirms header + clauses only, 508 → 579 lines). No `#[total]` /
  `#[never_panics]` claimed anywhere.
- `specs/Lib.antt` — the specification model the clauses
  reference (`specs.ValidHeap`, `specs.AllocResult`, …), written in
  precise pseudo-AnTT pending a toolchain. Read its header first: the
  allocator's state lives in window memory and allocation history,
  not in the `Heap` struct, so contracts are over a ghost state
  (fields, memory, live set). Encoding that ghost state is the main
  formalisation task.
- `CONTRACTS.md` — headline properties mapped to clauses, what is
  deliberately not contracted, holes/findings F1–F8, suggested proof
  order.
- `TEST-VECTORS.md` — differential vectors: exact hand-derived
  offsets/accounting (V0–V8) plus the LenaOS host test's scenarios
  with invariant oracles (S1–S5). Nothing has been run; exact values
  are derivations to be checked, not results.

## Scope: core only, wrapper excluded

Translated: `kernel/src/common/mm/heap.rs`, the pure-`core` heap core
(`Heap::empty/init/alloc/dealloc`, accounting, histogram, `validate`).

Not translated, deliberately: `kernel/src/common/mm/allocator.rs` —
the `GlobalAlloc` impl, spin mutex, `#[global_allocator]` static,
x86 page-mapping / aarch64 identity-window `init_heap`, stats
accessors, alloc-error handler. That is kernel plumbing with no
Rattle userspace equivalent (no freestanding target, no `static mut`;
see `../../docs/PLAN.md`), and phase 1 is a verified core on Linux,
not a kernel. The contract boundary is the `Heap` API; a future
userspace harness supplies the window (e.g. a boxed buffer) and any
locking. `realloc` does not exist in the core (wrapper inherits
alloc-copy-free), so there is nothing to translate for it.

## Provenance

Source read as text on 19 Dec 2026 from
`~/workspace/lenaos-beta101/LenaOS-lang/` (HEAD
`48f9f3f41fefa4eda884532d2b8f49265bf07e57`, 19 Dec 2026 14:31 GMT).
All three relevant files are byte-identical in every LenaOS tree in
the workspace — `lenaos-beta/repo` (HEAD `5d18823…`),
`lenaos-beta101/slice1` and `slice2` (HEAD `cc37b16…`),
`lenaos-beta101/LenaOS-lang`, and `lenaos-f64` (no git) — so the
choice of tree does not affect the translation.

| File | Lines | sha256 | Last touched |
|---|---|---|---|
| `kernel/src/common/mm/heap.rs` (translated) | 508 | `dca8b7c62bfc76b2bd78ebf31ba345b68ece88aad39ac5398745067b7bafd0fc` | `e8462d6` 18 Dec 2026 (OOM slice 3) |
| `kernel/src/common/mm/allocator.rs` (excluded wrapper) | 149 | `084a96718f6c6571bb4adee8bda14780b4b2b052f84d55e7ba1bb2c93c6e8e3b` | `f56ba8f` 19 Dec 2026 (f64 port) |
| `tests/allocator_host_test.rs` (scenario vectors) | 474 | `e599fca517fa61f67650a0c08c58f98e8216be366dc1c72adc4c4a2846ecd43f` | `6a0f5e5` 18 Dec 2026 (OOM slices 1+4) |

Rattle contract syntax (`requires { … }` / `ensures { … }` after the
signature, `result`, `self.old` / `self.new` / `self.now`, `≡` for
equality, `×` for conjunction, `specs.` for the crate's AnTT library,
`.rt` source files) follows `../../docs/PLAN.md`'s account of
anthropics/rattle at commit `3237c1496` (17 Dec 2026) and guide
summaries of the same commit. It has not been checked against the
compiler; expect transcription fixes at bootstrap, especially around
raw pointers, `unsafe fn` contracts, `const fn` with a contract
(`empty`), and how ghost state is declared.

## Findings worth Jeff's eye (detail in CONTRACTS.md)

- **F1:** `alloc`'s rounding `(need_raw + 15) & !15` is unchecked —
  a direct caller near `usize::MAX` wraps `need` small. Unreachable
  via `GlobalAlloc`/`Layout`, unstated in the safety comment. The
  contract makes it an explicit precondition (`AllocArgsInRange`).
  Per plan, findings are reported back as LenaOS issues; none has
  been filed from here.
- **F8:** proving this as-is needs a ghost model of window memory +
  live set; the alternative (owned buffer, offsets not addresses) is
  easier to prove but is a refactor, not a translation. Decision for
  the compile-later phase, not taken here.

## Compile-later checklist

1. Slice 0 first: bootstrap Rattle on a ≥32 GiB x86-64 Linux machine,
   record wall-clock/RAM, run the `cat` demo proved.
2. Layout is now `src/lib.rt` + `specs/Lib.antt` + `BUILD.bazel`,
   as built on the 19 Dec 2026 bootstrap VM (body unproved;
   proved build stopped at contract vocabulary).
3. Build unproved; fix Rust-dialect mismatches (raw-pointer casts,
   `debug_assert!`, array-of-arrays heads, `leading_zeros`) without
   changing behaviour — any behaviour change reopens the vectors.
4. Differential-test V0–V8 and S1–S5 against the Rust original;
   record exact checkpoint numbers for S1–S5 once both sides agree.
5. Verify the transcribed `specs/Lib.antt` against AnTT, decide the
   ghost-state encoding (F8), then prove in the order in
   `CONTRACTS.md`: mapping lemmas → list invariant → init/search →
   alloc/dealloc → corollaries → only then `#[never_panics]` /
   `#[total]` where earned.
6. Report proof status honestly at each step: proved / unproved /
   holes. Until step 5 completes, this component stays UNVERIFIED.

Status 19 Dec 2026: translation + contracts + vectors written,
unverified, compile pending. Nothing pushed.

Round 8 (21 Dec 2026): specs/Lib.antt import fixes (reserved
◌×◌/◌⊎◌/◌≢◌ removed, ≢ rewritten as ≡→⊥, binder parentheses,
Rattle.tlsf_allocator.types). Pointer core remains: proved
needs separation-logic ghost state, not a stub.

Round 9 (21 Dec 2026): specs forward references removed —
isPowerOfTwoBool moved above needFor, nthNat/nthRow/
headLength/RowLengthSum/ListLengthSum above ListCoherence,
LiveEntry made pub. Ghost-state design (mem/live) unchanged;
separation-logic proof still the open work.
Iteration 2: ≥ import, ValidateResult binder, pointer
clauses use base.address/ptr.address/result.address —
contracts now typecheck; remaining proved errors are the
9 number-to-pointer casts in the allocator core plus
tactic goals (separation-logic ghost proof proper).

Round 10 (21 Dec 2026, local only, not compiled/proved):
separation-frame pass over specs/Lib.antt + three contract
bounds in src/lib.rt; allocator bodies untouched, no clause
weakened at a public boundary. Fixes found by reading the
ghost specs against the bodies: (1) AllocResult/DeallocResult
frame clauses were false as stated — remove_free/insert_free
splice link words (+8/+16) of free blocks outside the
chosen/merged footprint; now MemFrameOutside with a
LinkWordOfFree exception plus explicit LiveBytesPreserved.
(2) ListCoherence's list-length = tiling-free-count clause
made ListInvariant false mid-alloc, mid-dealloc and at
init's insert_free (uninitialised window); count clause
moved to Structural, so ValidHeap strength is unchanged and
the internal invariant is the chains+bitmaps insert/remove
actually preserve. (3) floorLog2 stopped at 30, so the model
disagreed with the code for size/need ≥ 2^31 (fl = 26+,
past-the-table); extended to 2^63, values below 2^31
unchanged. (4) WindowCoherent/ValidWindow now state
start ≥ 16 / base ≥ 1 (0 is the empty-list/null sentinel)
and end ≤ usize::MAX − 2^31 headroom for alloc's user
pointer arithmetic. (5) InsertableFreeBlock requires
footprint disjointness from listed blocks, not just
non-membership; FreeBlockInserted/Removed state splice
values with conditional (nonzero-neighbour) frames.
(6) AllocResult names the split remainder and requires the
fallback only on bitmap miss; DeallocResult names the
merged block. (7) mapping_insert contract widened to
size ≥ 32 (validate calls it on corrupt-heap header sizes
≥ 2^31); mapping_search/find_block gained need ≤ 2^31
(rounding wrap above that; alloc already checks
need ≤ total). Preflight passes (28 clauses, 0 errors) —
that is not a proof or a compile. Remaining proved
blockers, unchanged in kind: the 9 number-to-pointer cast
errors reported round 9 (29 `as *` sites in source;
addresses stored as usize, provenance discarded at init —
fixing that is a pointer-provenance refactor of the core,
not a spec edit, and needs the toolchain to check), the
tactic goals proper (proofs/Lib.antt still only the default
`auto`), ghost-field encoding of (mem, live), and
ReadableWindow still not bounding validate's chain reads
(F5). No points-to vocabulary invented: none is confirmed
available to specs, and guessing would break the
typechecking round 9 reached.

Round 14 (21 Dec 2026, local only, VM SSH denied, unproved):
owned-bytes separation stated over the ghost mem
(`OwnedSeparation`, conjoined into `GhostValid` — allocator
words disjoint from live user regions, implied by tiling so
validity is unchanged); `ListChain` gained block-size bounds
(a size-16 member previously satisfied `ListCoherence`);
`ListedFreeBlock` gained explicit InsertableSize/window
bounds for remove_free's overflow goals; `mask_round_down`
restricted to its used range k ≤ 28. Bodies untouched, no
clause weakened. Preflight PASS (28 clauses); spec clauses
checked against a Python port of the bodies over 20k random
ops. The 28 by-hand raw-pointer proofs still need Rattle's
BY_HAND owned-bytes vocabulary, which is not in this repo —
that, not the ghost spec, is now the blocker. Detail in
CONTRACTS.md round 14.
