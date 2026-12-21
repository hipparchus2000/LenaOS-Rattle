# brotli — Brotli decompressor (RFC 7932)

**Proved 21 Dec 2026 (round 26 fix slice)** —
`bazel build //brotli/proved:brotli` exit 0 in
`~/lena-float` on the VM (log `~/brotli-r26c.log`),
from 22 errors in `~/brotli-r26.log`. No push in
this slice. Differential tests against
contract-stripped Rust (overflow-checks on):
**684/684** (10 original + Jeff boundary/seeded-random/
type-boundary checks). Preflight PASS, 17 contract
clauses (was 1, then 14). No clause weakened; the
original `brotli_decompress` ensures is unchanged.

Round 26 fix slice: `∧` → `×` pair clauses;
`Vec u8` clause → `(v : List ℕ)`; `dictionary_word`
param `length` → `wlen` (it shadowed the spec
`length`, so `length (out.new)` was ill-typed);
inclusive-range loops (`1..=15`) → counted `0..15`
(iterator records have no counter field, invariants
renamed `loop-ln_step`/`loop-len_step`); `&mut Vec`
invariant fields `length now.out.old`; length/prev
invariants (`lengths ≡ size`, `prev ≤ 15`,
`map ≡ size`, `end ≤ length out.old + mlen` through
cmd/lit/copy loops); added ensures for `take`
(slice shape `(v : _)`, `length (v.now) ≡ n`),
`compressed_meta_block` (`length out.new ≤
length out.old + mlen`) and `dictionary_word`
monotonicity; tactic-visible guards/clamps with
identical reachable semantics (lut0 `.min(63)`,
saturating mask subtraction, shape-index guard,
context-map run saturating/capped shift, mtf loop
counted by size with length guard, decode
`idx.max(0)` cast).

Round 26 tactic: counted loops throughout (bit fill,
prefix-code lengths, context map, ferment, compressed
meta-block bounded by mlen + 8*input_len + 2, main
meta-block loop bounded by 8*input_len + 2),
saturating arithmetic, mask-before-cast on every
`bits()` result and decode index, clamp-bounded
ensures (lut/context, bits ≤ 2^24-1, bit ≤ 1,
read_count 1..=256, block count, step ≤ 255,
distance 1..=600000000, context-map length,
dictionary out-length), loop invariants in
`proofs/Invariants.antt`, DOFFSET const loop unrolled
to its literal table. No IO, so no `#[unconfined]`;
the dictionary host statics are data only.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/http/brotli.rs`, 825 lines, md5
`115d9cace71f2171d566ab5f51806716`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
Deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 ensures clauses (structural bounds only).
Only the dictionary/transforms are boundaries (empty,
see findings). Test vectors generated with the
reference encoder (Python brotli) over dictionary-free
inputs, embedded as hex.

## Real bug found, reproduced before fixing (Rattle only)

- Dictionary-referencing streams slice-panicked on the
  empty host dictionary (`range end index 4636 out of
  range for slice of length 0`, reference-encoder stream
  for "the quick brown fox jumps over the lazy dog")
  instead of returning an error. `dictionary_word` now
  bounds-checks against `DICTIONARY.len()` and errors.
  LenaOS merge needed: same bounds check in
  `kernel/src/common/net/http/brotli.rs` (defence in
  depth there, where the real dictionary is linked;
  also guards any future dictionary/offset mismatch).
- `dictionary_word` appended to the output before the
  meta-block end check. It now takes a `limit` and
  checks the transformed length before appending.
  LenaOS merge: same pre-append limit check.
- A zero-length dictionary word under single-symbol
  codes consumed no input and produced no output, so
  the compressed meta-block loop could spin forever;
  the counted step bound turns that into an error.
  LenaOS merge: same step bound (or reject
  zero-progress commands).

No LenaOS edit or push in this slice; merges
above are for the parent to commission.

## Findings still pinned, not fixed

- The static dictionary is a boundary and empty in this
  component (brotli_dict.rs was not in the slice):
  streams using dictionary references now error cleanly
  (above) until the dictionary is converted/linked.
  Differential vectors therefore avoid dictionary
  references except the error check.
- Output cap is checked per meta-block before decoding;
  trailing garbage and nonzero padding are rejected.

## Files
- `src/lib.rt` — translation + round 26 tactic.
- `proofs/Invariants.antt` — loop invariants.
- `tests/differential.rs` — 684 checks, strip recipe
  in header.
