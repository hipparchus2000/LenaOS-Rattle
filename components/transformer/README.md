# transformer — Qwen2 forward pass, slice-backed boundary

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used, nothing pushed
(local-only). The differential tests *have* been run against
the contract-stripped Rust (recipe in the test header):
**79/79 passed 20 Dec 2026** with
`~/.cargo/bin/rustc --edition 2021 -O`, including an end-to-end
forward on a tiny synthetic model against an independent naive
f64 reimplementation. That proves the translated bodies behave
as the vectors expect — including the finding pins below; it
proves nothing about the Rattle contracts.

## Provenance

- Source: `kernel/src/common/ai/transformer.rs` in LenaOS
  (`~/workspace/lenaos-beta101/slice6-docs/`), 759 lines.
- Converted verbatim (bodies/constants; `alloc::` → `std::`;
  verified token-identical to the source modulo the transforms
  listed in `src/lib.rt`'s header and the contract clauses):
  `Model`, `Model::from_parsed`, `Model::kv_bytes`, `RunState`
  + `RunState::new`, `rmsnorm`, `apply_rope` (NEOX rotate-half),
  `argmax`, `xorshift64`, `rand_f32`, `sample`, `forward`,
  `forward_logits`, `forward_batch`, private
  `find`/`meta_u32`/`meta_f32`. Single-line
  `requires`/`ensures` contracts on the key public functions.
- Boundary (in `src/lib.rt`, clearly fenced — the sibling
  gguf/matmul components and the tranche-8 stream host-shim
  replace this whole section; they were being converted in
  parallel and were not waited for or touched):
  - duplicated-from `gguf.rs`: `MetaValue`, `TensorInfo`
    (fields + `n_elements`; `size_bytes`/`ggml_block` omitted),
    `GgufFile` (fields + `get`/`get_u32`/`get_string` verbatim;
    `total_tensor_bytes`, `MetaValue::short` omitted),
    `GgufError` variants (Display omitted).
  - duplicated-from `math.rs` (= `components/ai-math`, done):
    `floor_f32`, `sqrt_f32`, `exp_f32`, `sin_cos_f32`,
    `ln_f32`, `silu`, verbatim. `f16_to_f32` omitted.
  - duplicated-from `matmul.rs`: `dot_scalar` verbatim, exposed
    as `dot`. The source `dot` is SIMD (SSE2/NEON) with a
    different summation order — agreement to float rounding,
    not bit-exact (the source's own note).
  - stream shim (not the source): `StreamError` variants
    duplicated-from `stream.rs` (Display/From omitted);
    `GgufStream` is an in-memory `{ parsed, data }` struct
    where `data[i]` is tensor *i* already dequantised to f32,
    row-major, parallel to `parsed.tensors`.
    `read_dequant_row` / `read_f32_tensor` / `gemv` /
    `gemv_batch` are boundary implementations over that data
    with the source signatures and index/dimension/type error
    checks (incl. F32/F16-only norm/bias tensors; F16 data
    must arrive pre-converted; a row past the tensor end is
    `TensorTruncated`). Dequantisation, disk paging, the RAM
    cache, per-32-block x-sums and the fused dequant-dot are
    omitted — that is the matmul/dequant/stream work.
  - watchdog host edge: the two
    `crate::drivers::timer::watchdog_kick()` call sites are
    kept, resolved to a no-op `watchdog_kick()` shim.
- Omitted entirely: GGUF parsing, quantised tensor types,
  tokeniser, generation loop, everything else in
  gguf/matmul/stream/dequant.

## Tests (`tests/differential.rs`, 79 checks)

Independent references only: hand/Python constants
(xorshift64 sequences), f64 arithmetic (rmsnorm), an
independent sample-draw reimplementation (std `exp`), a
distribution check (4,000 draws vs exact softmax, ±0.03), and
a naive f64 Qwen2 forward written from the architecture
description (exact libm, plain KV vectors) run on a tiny
synthetic model — embd 8, 2 heads, 1 KV head (GQA), ff 8,
vocab 5, 2 layers, biases on layer 0 only, tied and untied
variants, 4 positions. **Tolerance 1e-2 absolute on logits**
(observed max |diff| 5.9e-3): the source's exp (~1e-4 rel,
in silu/softmax), sin/cos (~1e-6) and sqrt (~1e-6 rel)
approximations compounding over 2 layers. A RoPE-layout or
GQA-mapping error would be O(0.1+), so the test still bites.
`forward_batch` vs sequential: 1e-6 (same scalar dot both
paths here). Also: `Model::from_parsed` valid/missing/invalid
metadata and tensors, KV/position edges (pos ≥ max_pos,
token ≥ vocab, repeated-pos idempotence bit-exact,
prefill-without-logits then continue, batch fill/overflow/
empty/bad-token).

## Findings pinned for Jeff (as-is, not fixed)

1. **`sample` has no NaN/inf guard.** Any NaN logit, a NaN
   temperature, a +inf logit, or all −inf logits poison the
   softmax sum to NaN; the draw loop never fires and it falls
   through to the last entry of the sorted list (observed:
   last index), still consuming the RNG. So one NaN logit in
   a 151,936 vocab silently samples a fixed token instead of
   failing. (`sample-*-pinned` checks.)
2. **`sample` on empty logits**: temp > 0 panics
   (`probs[keep-1]`, keep = 0); temp ≤ 0 returns 0 via
   `argmax`. `argmax(&[])` = 0 and a leading NaN sticks in
   `argmax` (nothing is > NaN). Contracts require non-empty.
3. **First `rand_f32` from a small seed ≈ 0** (xorshift needs
   warm-up): sampling once per seed 1..200 always picks the
   top token. Callers must seed widely / keep state.
4. **`get_u32` only accepts `Uint`** — an Int-encoded
   hyper-parameter reads as "missing", while `meta_f32`
   (rope base) accepts Int/Float/Uint. Asymmetric. And the
   u64→u32 cast truncates: `embedding_length = 2^32+8` is
   accepted as 8. (Both in the duplicated gguf surface, so
   they are gguf-component findings too.)
5. **`from_parsed` does no dimension cross-checks**: tensor
   dims need not match the hyper-parameters, `n_kv > n_head`
   and odd `head_dim` (RoPE silently leaves the last pair
   unrotated) are accepted; mismatches surface later as
   `BadTensorIndex` from the matmul boundary, or not at all.
   `max_pos = 0` is accepted (forward then always errors).
   Duplicate metadata keys / tensor names: first wins.
6. **Position discipline is caller-only**: forwarding at
   pos 2 with pos 0/1 never written attends over zero KV
   rows, no error. `forward_batch`'s `pos0 + batch` is
   unchecked arithmetic (wraps near `usize::MAX` in release;
   recorded, not run).
7. `rmsnorm` with empty `x` silently does nothing (0/0 inv,
   empty loop); short `w`/`out` panic by indexing — the
   `requires` contract states the precondition the source
   doesn't check.

## Files

- `src/lib.rt` — the translation (1,229 lines incl. boundary).
- `tests/differential.rs` — 79 checks (573 lines). Strip
  recipe in its header; generated `tests/lib.rs` is deleted
  after running.

## Compile-later checklist (VM session)

1. Confirm AnTT float-clause support + syntax; adjust syntax,
   not semantics. Several contracts quantify over `result`
   being `Ok m` / `Err …` — shape to confirm.
2. Replace the boundary section with the real gguf/matmul/
   stream components when they land; re-run differential
   tests (forward tolerance may move with SIMD dot order).
3. `rattle build --unproved`, then proved; record weakenings.

## Round 31 proved attempt (21 Dec 2026, VM) — NOT proved

Baseline (first attempt): exit 1, 7 contract-syntax
errors (`∧`/`∨`/`≠`/`Model`/`()`), after fixing a
root-owned `specs/Lib.antt` permission block in
`~/lena-build/transformer{,/proved}`. Syntax corrected
to `×`/`⊎`/`≢`/`types.Model`/`.now`/`.new` (attempts
b–d): 24 fns with goals, 292 goals — ~110 NotNan
float, rest in-bounds/overflow/index/cast/returns.

Prove-prep + bug fixes (both sides; LenaOS
`kernel/src/common/ai/transformer.rs`, host regression
`tests/rattle_round31_transformer_host_test.rs` 38/38,
bugs reproduced pre-fix with overflow-checks on):
counted loops with unique names + `proofs/Invariants.antt`,
saturating/checked index and length arithmetic,
`state_ok` entry validation (mismatched Model/RunState
is Err, not an indexing panic), `from_parsed` tensor-dim
cross-checks + odd-head_dim Err + non-finite/non-positive
rope_base Err, `sample` empty-logits return 0 (was panic),
`rmsnorm` common-prefix (was short-w/out panic; requires
removed, body checks — stronger), `apply_rope` head_dim 0
guard, `forward_batch` checked `pos0+batch` (was overflow
panic/wrap bypass), `kv_bytes` saturating, boundary
checked products + dot common-prefix, argmax tracked-value
form. Two clauses false as stated, corrected with
counterexamples: `kv_bytes` unconditional product
(overflow) and `forward_logits` Ok-implies-logits-len
(false when `want_logits=false`; now length preservation).
No ensures weakened; NaN/inf sample/argmax pins unchanged.

Attempts e–h: exit 1. Final (h): 15 errors / 118
goals, 103 of them NotNan float. Goal-free:
`from_parsed`, `forward`, `argmax`, `xorshift64`,
`rand_f32`, `gemv`, `gemv_batch`, `read_dequant_row`,
`read_f32_tensor`, `RunState::new`, `state_ok`.
`forward_logits`/`forward_batch` 72/103 → 11 goals
each, all float (cast-scale + NotNan). Remaining
non-NotNan: 9 cast goals (get_u32 truncation — gguf
finding, not fixed here; floor/meta_f32/exp/rmsnorm/
rope/scale exact-conversion), exp overflow_add,
kv_bytes returns, sample loop-ssi-preserved. This is the dequant float hard tail:
every f32 add/mul/div/sub on arbitrary weights/
activations needs a NotNan proof, and NaN/inf
propagation is the source semantics. No float clamp
added pending Jeff's non-finite policy (clamp / Err
where the API allows / leave in hard tail).
Differential 97/97 stripped, overflow-checks on
(Jeff boundary + seeded random + type extremes +
NaN/inf). Preflight clean, 12 clauses.

## Round 37 slice B (float tail)

Math duplicates synced to ai-math proved bodies.
ACT_B=2^60 activation checks in forward/
forward_batch: non-finite/past-bound weights or
activations are Err(NonFiniteWeight), never silent
NaN logits. sample NaN/inf poisoning fixed both
sides (NaN excluded, +inf first wins, all-non-
finite/non-finite temp greedy). from_parsed caps
(embd 16384, layers/heads 256, ff 65536, vocab/
max_pos 1M, rope_base <= 1e9); get_u32 truncation
refused (kernel gguf.rs same cast flagged).
Differential 106/106, preflight clean. Not yet
VM-proved; sort/partial_cmp and cast goals are
expected remaining risk.

## Round 37 proved attempt — 1 error, synced to proved dequant shaping (local only)

VM attempt (`/tmp/r37-transformer.log`): 1 error.
Synced the shared surface to components/dequant's
proved round-37 shaping, no clause weakened
(dot/dot_scalar gain the empty ensures —
strengthening, true by the new early return):

- dot_scalar/dot: `length (a.now) ≡ 0 → result ≡
  specs.fin0` ensures + empty early Ok-form return
  (0.0), dequant's proved pattern; loop-di
  invariant gains di/di-end ≡ 0 → s ≡ fin0 clauses
  (dequant ds_i pattern).
- proofs/Invariants.antt imported
  Rattle.transformer.specs.Lib — the only component
  in the corpus with the .Lib suffix; every proved
  component imports Rattle.<component>.specs.
  Aligned to Rattle.transformer.specs.
- sat_act/guard_act bodies already identical to
  dequant's proved forms; math duplicates already
  synced to ai-math proved bodies (slice B).

Preflight clean, differential 106/106 stripped,
overflow-checks on. Not yet re-proved on the VM;
no VM/push in this slice. If the single VM error
was not the specs import / dot empty case, its
log line is needed to shape the actual goal.

## Round 37 attempt 7 — 8 errors addressed locally (not VM-proved)

Log `/tmp/r37-transformer-7.log`: 2 missing
`loop-bias` invariant fields (forward_logits/
forward_batch array-of-tuples bias loops; trivial
`0 ≤ 0` invariants added) and 6 fns with goals
(10 goals). No clause weakened; differential
111/111 stripped, overflow-checks on (106 + 5 new
rope_base f64→f32 bit-exactness checks); preflight
clean, 40 clauses. No VM/push in this slice.

- `floor_checked` (3 goals): ai-math's proved
  `le_trans`/`sub_one_le` lemmas + answers copied
  verbatim into proofs/Lib.antt (was default tactic
  only); same duplicated floor body.
- `meta_f32` cast-result: `v as f32` exact-
  conversion goal is false for general f64 (0.1);
  replaced by `f64_to_f32_bits`, bit rounding
  (imdct-fft/browser-render idiom widened to full
  binary32 range), bit-identical to the cast on
  the guarded range incl. subnormals (also checked
  against the cast on 1.88M random in-range f64s
  locally, outside the differential suite).
- `kv_bytes` returns: `and_then` closures hid each
  checked_mul's SomeIf ensures; nested matches
  expose them, plus a full-grind answer.
- `rmsnorm` loop-rsi / `sample` loop-spi/sci/sti
  preserved: accumulator invariant lower bound
  0 was false given only sat_act's ±2^60 ensures
  (no sign fact); corrected to -2^60 (body guards
  recheck ≥ 0 before use), grind-only answers
  over the invariant/test/sat_act hypotheses.
- `apply_rope` sin_cos requires: angle guard was
  inclusive at ±2^33, sin_cos requires strict;
  guard made strict (identity: sin_cos returns
  (0,1) there, an identity rotation, as is the
  continue), grind_qf answer unfolding fin_lt.
- `sample` returns-in-Some: first_inf id return
  now guarded by `id < logits.len()` (identity on
  reachable inputs; invariant does not track
  first_inf), else argmax.

## Round 37 attempt 8 — 3 errors addressed locally (not VM-proved)

Log `/tmp/r37-transformer-8.log`: 3 errors. No
clause weakened; differential 112/112 stripped,
overflow-checks on (111 + 1 new kv_bytes check);
preflight clean, 40 clauses. No VM/push in this
slice.

- `kv_bytes` returns grind hit its instance limit
  — and the clause was false for the checked_mul
  body: n_layer = max_pos = 2^32, kv_dim = 0
  overflowed the first checked_mul and returned
  MAX while the product is 0, violating
  result <= product. Body is now a saturating_mul
  chain (exact product capped at MAX; semantics
  change only in that overflow-then-zero case),
  answer is grind-only over the three
  saturating_mul facts. Kernel-side kv_bytes may
  want the same sync.
- `forward_logits` loop-fwp2-preserved and
  `forward_batch` loop-bp2-preserved: softmax sum
  invariant lower bound 0 was false given only
  sat_act's +-2^60 ensures (as rmsnorm/sample in
  attempt 7); corrected to -2^60 (body rechecks
  sum >= 0 each iteration, sum > 0 after the
  loop), grind-only answers over the
  invariant/test/saturating_add/sat_act facts.
