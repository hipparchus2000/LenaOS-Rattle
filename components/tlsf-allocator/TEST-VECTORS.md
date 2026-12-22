# TLSF allocator — differential test vectors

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


**UNVERIFIED. Compile pending.** Nothing here has been run: the exact
values below are hand-derived from reading `heap.rs` (arithmetic
checked, code not executed), and the scenario vectors are transcribed
from LenaOS `tests/allocator_host_test.rs`. When a Rattle toolchain
exists, run the same vectors against (a) the Rust original via a host
harness and (b) the Rattle build, and compare after every operation:
null-ness, user-pointer offset from window base, `used`, `total`,
`largest_free`, `churn`, `live_histogram`, `validate` result, and
fill/verify contents of live blocks. Any mismatch is a translation
bug or a hand-derivation bug — either way it stops the slice until
explained.

Conventions: window base `B` is 4096-aligned (as in the host test);
offsets are `ptr - B`. `need(size, align) = max(32, round_up_16(size
+ max(align,16) + 8))` for power-of-two `max(align,16)`. Fresh heap =
`Heap::empty()` then `init(B, size)`, unless a vector says re-init.
Exact offsets pin the as-is deterministic choice (bitmap
head-of-class, LIFO within class, best-fit fallback); if a future
proof-driven refactor changes block choice, the property oracles in
the scenario vectors still apply but exact offsets must be re-derived
and the change called out, not silently absorbed.

## V0 — size-class mapping (unit)

Private functions; expose via a test shim in both harnesses.

`mapping_insert`: 32→(0,0), 48→(0,4), 64→(1,0), 96→(1,4),
128→(2,0), 1048576→(15,0), 1073741824→(25,0), 1610612736→(25,4).

`mapping_search`: 32→(0,0), 33→(0,1), 48→(0,4), 49→(0,5), 64→(1,0),
65→(1,1), 100→(1,5), 128→(2,0).

## V1 — init, basic alloc/free/reuse, churn (1 MiB)

- init: `total = largest_free = 1048576`, `used = 0`,
  `churn = (0,0,0)`, histogram all zero, `validate` Ok.
- `a = alloc(100, 8)`: need 128, offset 16, `used = 128`,
  `largest_free = 1048448`, `churn = (1,128,0)`,
  histogram bucket 2 = (1,128).
- `b = alloc(100, 8)`: offset 144, `used = 256`,
  `largest_free = 1048320`. Fill `a` with 0x11 before, verify after.
- `free(a)`: `used = 128`, `largest_free = 1048320` (remainder still
  largest), `churn = (2,256,1)`, `validate` Ok.
- `c = alloc(100, 8)`: reuses the hole — offset 16, `used = 256`.
- `free(b)`: merges with remainder, `used = 128`,
  `largest_free = 1048448`.
- `free(c)`: merges with the merged block, `used = 0`,
  `largest_free = total = 1048576`, `churn = (3,384,3)`,
  `validate` Ok.
- `z = alloc(0, 8)`: non-null, need 32, offset 16, `used = 32`,
  histogram bucket 0 = (1,32). `free(z)`, then `free(null)` no-op:
  `used = 0`, `churn = (4,416,4)`, `validate` Ok.

## V2 — alignment and the promotion quirk (4 MiB, re-init per case)

- `alloc(1, 4096)`: need 4112, offset 4096, `used = 4112`,
  `largest_free = 4190192`. Free restores `largest_free = 4194304`.
- `alloc(17, 32)`: need 64, offset 32, `used = 64`.
- `alloc(100, 1)`: promoted to 16, need 128, offset 16.
- `alloc(100, 3)`: promoted to 16 (finding F2), need 128, offset 16.
- `alloc(0, 0)`: promoted to 16, need 32, offset 16.
- `alloc(100, 24)`: null, heap unchanged (`used = 0`,
  `largest_free = total`, churn unchanged).

## V3 — split, remainder, whole-heap, split threshold (1 MiB)

- `small = alloc(48, 16)`: need 80, offset 16, `used = 80`,
  `largest_free = 1048496`.
- `big = alloc(1044480, 16)` (total − 4096): need 1044504, offset 96,
  `used = 1044584`, `largest_free = 3992`.
- `free(big)` then `free(small)`: `used = 0`,
  `largest_free = 1048576`, `validate` Ok.
- Whole heap, twice: `w = alloc(1048552, 16)` (total − 24): need
  exactly 1048576, offset 16, `used = total`, `largest_free = 0`;
  fill/verify all bytes; `free(w)` restores one block.
- Remainder 16 (too small to split): `alloc(1048536, 16)`: need
  1048560, remainder 16 < 32, so block size is the whole heap:
  `used = 1048576`, `largest_free = 0`, churn bytes increase by
  1048576 (not 1048560). Free restores.
- Remainder exactly 32 (splits): `alloc(1048520, 16)`: need 1048544,
  `used = 1048544`, `largest_free = 32`. Then `alloc(0, 16)` takes
  the remainder: offset 1048560, `used = 1048576`,
  `largest_free = 0`. Free both (either order) restores one block.

## V4 — coalescing both directions (1 MiB)

`a, b, c = alloc(10000, 16)` ×3: need 10032 each, offsets 16, 10048,
20080; `used = 30096`, `largest_free = 1018480`.

- `free(b)`: `used = 20064`, `largest_free = 1018480`, `validate` Ok
  (middle hole does not merge; neighbours allocated).
- `free(a)`: merges right into a 20064 free block; `used = 10032`,
  `largest_free = 1018480` (remainder still largest).
- `free(c)`: merges left (20064) and right (remainder): `used = 0`,
  `largest_free = 1048576`.

Re-init, allocate a/b/c again, reverse order:

- `free(c)`: merges with remainder; `used = 20064`,
  `largest_free = 1028512`.
- `free(b)`: merges right; `used = 10032`, `largest_free = 1038544`.
- `free(a)`: `used = 0`, `largest_free = 1048576`, `validate` Ok.

## V5 — double free, narrow case (1 MiB)

- `a = alloc(1000, 16)` offset 16, `b = alloc(1000, 16)` offset 1040
  (need 1024 each), `used = 2048`.
- `free(a)`: `used = 1024`, churn frees = 1.
- `free(a)` again: no-op — `used = 1024`, churn frees still 1,
  `validate` Ok. (Valid only because a's block is unchanged and
  uncoalesced; see CONTRACTS.md F3. Do not extend this vector to
  coalesced/reused cases — those are outside the contract.)
- `c = alloc(1000, 16)`: offset 16, distinct from `b`; fill/verify
  both, no aliasing. Free both: `largest_free = 1048576`.

## V6 — honest failure leaves heap usable (1 MiB)

- `alloc(1048576, 16)`: null (need 1048608 > total), unchanged.
- `alloc(usize::MAX - 100, 16)`: null, unchanged. (Inside
  `AllocArgsInRange`. `usize::MAX - 24` is deliberately *not* a
  vector: it is finding F1, outside the contract.)
- `a = alloc(500000, 16)`: need 500032, offset 16, `used = 500032`,
  `largest_free = 548544`.
- `alloc(600000, 16)`: null (need 600032 > largest), unchanged.
- `b = alloc(1000, 16)`: offset 500048, `used = 501056`,
  `largest_free = 547520`, `validate` Ok.
- Free both: `used = 0`, `largest_free = 1048576`,
  `churn = (2, 501056, 2)`.

## V7 — histogram (1 MiB)

`alloc(8,16)`, `alloc(100,16)`, `alloc(1000,16)`, `alloc(10000,16)`:
offsets 16, 48, 176, 1200; `used = 11216`, `largest_free = 1037360`;
non-zero histogram buckets exactly: 0→(1,32), 2→(1,128), 5→(1,1024),
9→(1,10032). Free all: histogram all zero, one free block.

## V8 — init edges

- `init(B, 0)`, `init(B, 31)`: empty heap, `total = used =
  largest_free = 0`, `alloc(0,16)` null, `free(null)` and
  `free(non-null)` both no-ops (total = 0 early return),
  `validate` Ok.
- Unaligned base: `init(B+8, 1048576)`: start aligns up to B+16, end
  aligns down to B+1048576, `total = largest_free = 1048560`;
  first `alloc(100,16)` offset 32 from B (16 from window start).
- Cap (model-only, do not allocate 3 GiB): `init(B, 3 GiB)` gives
  `total = 2147483632` (2³¹ − 16). Check against the spec, or with a
  sparse mapping if the harness supports it.

## Scenario vectors (from the LenaOS host test; invariant oracles)

Exact final numbers are *not* asserted for these — they were not run
here, and inventing them would poison the differential. The oracle is
the invariant set, checked identically on both sides; if both sides
also agree on exact `used`/`largest_free`/churn at checkpoints, record
those as new exact vectors then.

- **S1 keystroke churn** (the regression that killed the previous
  allocator): 64 MiB heap, xorshift64* seed `0x123456789ABCDEF0`;
  2000 pinned allocs of `16 + below(4096)`; 1000 keystrokes, each
  allocating ~1.3 MB of varied blocks (60% 16–527 B, 20% 512–8703 B,
  10% 8192–65535 B, 10% 65536–327679 B), retaining 16 blocks of 256–768 B,
  freeing churn in shuffled order. Oracle: no churn/retained alloc
  fails; every 100 keystrokes `validate` Ok and a 700000-byte alloc
  succeeds; at end `largest_free > 8 MiB`; freeing retained + pinned
  restores `used = 0`, one free block.
- **S2 pinned fragmentation**: 8 MiB heap, `alloc(65536,16)` until
  null — exactly 127 blocks (need 65568), remainder 61472. Free every
  even-indexed block (64 holes of 65568, 63 pins): `validate` Ok,
  `largest_free = 65568`, `alloc(200000,16)` null,
  `alloc(60000,16)` succeeds (need 60032; serving block/offset not
  asserted), free it, free pins: one free block,
  `alloc(4 MiB,16)` succeeds.
- **S3 randomised stress**: 32 MiB heap, seed `0xDEADBEEFCAFEF00D`,
  200000 ops, 55% alloc (sizes: 60% 1–1024 B, 25% 1024–33791 B,
  10% 32768–262143 B, 5% 262144–1048575 B; align `1 << below(9)`), else free a
  random live block after verifying its fill byte. Oracle: alignment
  honoured; contents intact at free and at every 20000-op checkpoint
  with `validate` Ok; every failure honest — sharper than the host
  test's bound, assert `largest_free < need(size, align)` per the
  contract; final free-all restores one block.
- **S4 growth pattern**: 16 MiB heap, 64 vectors doubling from 64 B
  over 12 rounds, alloc-copy-free interleaved. Oracle: no failure,
  copied contents intact, `validate` Ok each round, final free-all
  restores one block.
- **S5 alignment sweep**: 4 MiB heap; align ∈ {1,2,4,…,4096} × size
  ∈ {1,17,100,4096,70000}, all live simultaneously, fill/verify,
  `validate` Ok, free all, one block. (V2 pins exact offsets for a
  few; S5 is the breadth check.)
