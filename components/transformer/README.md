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
