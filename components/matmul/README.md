# matmul — streaming GEMV over GGUF tensors

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 26/26 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O` (2 dead-code warnings:
the boundary `StreamError::NotFound`/`Io` variants and
`TensorInfo::name`, kept for source fidelity). That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts.

AI tranche (20 Dec 2026): `y = W x` over GGUF tensors streamed
row by row, the SIMD dot/sum/axpy kernels, and batched GEMV
for prefill, as a Rattle userspace library.

## Provenance

- Source: `kernel/src/common/ai/matmul.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 530 lines,
  12 `unsafe` sites (below).
- Converted: the whole file — `dot_scalar`, `dot`, `sum_f32`,
  `dot_multiacc`, `dot_sse2`, `sum_sse2`, `dot_neon`,
  `sum_neon`, `axpy`, `axpy_sse2`, `axpy_neon`,
  `read_dequant_row`, `read_f32_tensor`, `gemv`,
  `gemv_batch` — verbatim bodies/constants apart from the
  deviations below (extraction was mechanical, substitutions
  asserted; a line check confirms every source line not
  verbatim in `src/lib.rt` — 126 lines — is a use line, a
  contract-split signature, a boundary substitution, or an
  unsafe/SIMD line replaced under D3).
- Mutual dependence: matmul calls `dequant::{dequant_dot_xsums,
  dequant_row, row_bytes}`; dequant calls `matmul::{dot,
  sum_f32}`. Split: **this component is canonical for
  dot/sum/axpy/gemv** and duplicates the whole dequant body
  at the end of `src/lib.rt`; `components/dequant` is
  canonical for dequantisation and duplicates `dot`/`sum_f32`.
  Both compile standalone when contract-stripped. Duplication
  is marked `duplicated-from`; keep in sync by
  re-translation. One crafted Q4_K spot test here pins the
  duplicated copy against dequant's vectors.
- Boundary (converted vs boundary/omitted, exactly):
  - Converted bodies take `&mut S where S: TensorSource`
    instead of `&mut GgufStream`; `stream.parsed.tensors` →
    `stream.tensors()`; `crate::drivers::timer::
    watchdog_kick()` → `stream.watchdog_kick()` (trait
    default no-op; the linking server wires its watchdog).
  - `TensorInfo` (fields, `n_elements`, `size_bytes`) and
    the `StreamError` variants the bodies use
    (`NotFound`, `Io`, `BadTensorIndex`,
    `UnknownTensorType`, `TensorTruncated`) are duplicated
    from gguf.rs/stream.rs. `StreamError::Parse(GgufError)`
    is **omitted** — no converted body constructs it, and it
    names the GGUF parser's error type (gguf tranche).
  - `SliceStream` is new boundary code (not translated): a
    slice-backed `TensorSource` over an in-memory image
    (`data` at `data_offset + tensor.offset`), with a
    `cached` flag modelling stream.rs's whole-file RAM cache
    (zero-copy `cached_range` when true, always `None` when
    false) and a `kicks` counter so tests pin the
    every-4096-rows watchdog cadence. Where the model
    cannot reproduce the disk path: `read_tensor` on a
    short image returns `TensorTruncated` (stream.rs's
    cache-path behaviour) rather than a short count; the
    short-count branches in the converted bodies are
    exercised through a stub `TensorSource` in the tests.
  - Omitted: the rest of stream.rs (open/parse/paging/cache
    loading) and gguf.rs (parser, metadata) — gguf/stream
    tranche. Nothing else in matmul.rs is omitted.
- Duplicated dependency helpers (marked): `ggml_block`
  (gguf.rs), `f16_to_f32` (math.rs, canonical in
  `components/ai-math`), the whole dequant.rs body
  (canonical in `components/dequant`).
- Deviations: D1 `alloc::` → `std::`. D2 trait boundary
  above. D3 unsafe → safe (below). D4 duplicated helpers.
  D5 single-line contract clauses on key pub fns (23 clauses
  in the file including the duplicated dequant/helpers):
  equal-length `requires` on dot/axpy, length/zero bounds
  elsewhere.

## Unsafe sites (12) and numeric exactness

- 6 dispatch sites (`dot`/`sum_f32`/`axpy` × x86_64/aarch64):
  unsafe blocks removed, calls block-wrapped (a bare call
  needs a semicolon where an unsafe block did not);
  `cfg(target_arch)` dispatch retained as in the source.
- 6 SIMD bodies (`dot_sse2`, `sum_sse2`, `dot_neon`,
  `sum_neon`, `axpy_sse2`, `axpy_neon`): unsafe /
  `target_feature` / intrinsics replaced by safe lane
  emulations — two `[f32; 4]` accumulators lane-for-lane
  with the vector originals, scalar tail unchanged,
  horizontal sum keeping each arch's grouping (SSE2
  `(a0+a2)+(a1+a3)` from `_mm_movehl_ps`; NEON
  `(a0+a1)+(a2+a3)` from `vpadd_f32`). Names retained so
  dispatch/call sites stay verbatim; they no longer contain
  SSE2/NEON.
- **Bit-exactness**: every f32 multiply/add is the same
  operation in the same order as the intrinsics (separate
  mul+add, no FMA in either; Rust does not contract), so
  `dot`/`sum_f32`/`axpy` are bit-identical to the unsafe
  originals on their respective arches. No summation order
  was changed anywhere. As in the source, the SSE2 and NEON
  groupings differ from each other and from `dot_scalar`,
  agreeing only to float rounding — pinned with a crafted
  vector (`[1e20, 1, -1e20, 1, 1e20, 1, -1e20, 1]`) where
  scalar = 1, SSE2-lane = 4, NEON-lane/multiacc = 0
  (Python f32). If Rattle cannot express `cfg(target_arch)`
  dispatch, collapsing to one grouping is a deviation from
  the other arch's results at rounding level, to record
  then — not silently.
- The one forced behaviour change: length mismatches the
  source only `debug_assert`s were out-of-bounds reads/writes
  (undefined) in the SIMD bodies. The safe bodies ignore
  extra `b`/`src` elements and panic on indexing when
  `b`/`src` is short (`axpy` after updating the elements
  before the panic point — pinned).
- `gemv`/`gemv_batch`/`read_dequant_row`/`read_f32_tensor`:
  verbatim apart from D1/D2, so results are bit-identical
  given the same stream bytes; tests pin them against naive
  triple-loop reference computations on synthetic
  F32/F16/Q4_0/Q4_1/Q5_0/Q5_1/Q8_0/Q4_K/Q6_K matrices
  (cached and uncached paths agreeing), exact hand-computed
  F32/F16 cases, and the watchdog cadence (kick at row 0
  and every 4096 rows, even for tiny matrices).

## Findings pinned, not fixed (for Jeff)

- **No row bound check** in `read_dequant_row`: row 99 of a
  2-row tensor is caught only by the stream returning
  short/truncated. A stream that returned bytes there would
  be dequantised without complaint.
- **Dims beyond `[cols, rows]` silently ignored** by
  `gemv`/`gemv_batch`/`read_dequant_row` (a `[32, 2, 99]`
  tensor is read as 2 rows), while `read_f32_tensor`
  multiplies all dims and accepts a 0-d tensor as 1 element.
- **Error collapse**: every dequantiser failure surfaces as
  `UnknownTensorType`, including known-but-unimplemented
  types (Q8_1 etc.), a K-quant with `cols` not a multiple
  of 256, and quantised tensors passed to `read_f32_tensor`.
  Shape mismatches (x/y/out lengths, dims < 2, batch 0) all
  surface as `BadTensorIndex`.
- **Partial writes on failure**: `gemv` failing mid-matrix
  (truncated row) leaves earlier `y` rows already written.
- **Wrapping length arithmetic** (release): `gemv_batch`'s
  `batch*cols`/`batch*rows` checks wrap — batch = 2^63 over
  dims `[2, 0]` passes the checks with empty xs/ys, then
  the per-batch xsums loop iterates `batch` times: a hang,
  not an error (pinned by construction, not run — running
  it does not terminate). `read_f32_tensor` with dims
  `[2^62]` (F32) wraps `size` to 0, reads empty, then
  panics in `out.reserve(n)` (capacity overflow) instead
  of erroring (pinned by running).
- `cols` not a multiple of 32 floors the xsums block count
  (`cols / 32`); harmless for F32/F16 (xsums ignored) and
  unreachable for block types (row_bytes rejects), but
  silent. Zero rows returns `Ok` with no watchdog kick;
  zero cols returns `Ok` with `y` zeroed via empty dots.
- Scratch buffers are grown, never shrunk; `deq` tail
  beyond the xsums block count is left untouched.

## Files

- `src/lib.rt` — the translation (1652 lines), findings and
  deviations in its header.
- `tests/differential.rs` — 26 checks: dot/sum/axpy vs naive
  + order pin + mismatch panics, gemv/gemv_batch vs naive
  triple loop on synthetic quantised/F32/F16 matrices
  (cached/uncached, offsets, scratch reuse), read_* exact
  values, error-mapping/truncation/stub-source pins, shape
  quirks, watchdog cadence, SliceStream semantics. Run
  against stripped Rust, 26/26 passed. `tests/lib.rs` is
  generated by the recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and `cfg(target_arch)`
   support; if cfg is unsupported, decide the single
   canonical lane grouping with Jeff and record the
   other-arch rounding deviation.
2. Decide with Jeff whether the findings above (row bound
   check, dims handling, error collapse, wrapping lengths)
   get fixed in the LenaOS source first — then re-translate
   (and dequant's duplicated dot/sum) and invert the pins —
   or proved as-is.
3. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle build;
   fuzz synthetic tensors (dims/types/truncation) and
   activations differentially against the Rust original,
   including a real GGUF file through the eventual stream
   component.

## Round 37 slice B (float tail)

Was stale pre-round-30: rebuilt on round-37
dequant segment. StreamError::NonFiniteWeight,
read_f32 cap 64M + non-finite Err, checked
row/batch products, axpy common-prefix (kernel
SIMD OOB fixed both sides; Rattle axpy saturates/
skips non-finite, kernel exact). Differential
28/28 overflow-checks, preflight clean, invariants
added. Not yet VM-proved.

## Round 37 proved attempt 2 — 11 errors, synced to proved dequant (local only)

VM attempt (`/tmp/r37-matmul-2.log`): 11 errors.
components/dequant then proved exit 0 after its
attempt-1/3 shaping; this copy of the duplicated
dequant body predated that shaping. Synced verbatim
from dequant (bodies now identical; doc comments
only differ), no clause weakened — ggml_block gains
ty 0/2 ensures (strengthening):

- dequant_row exact blk/dst length guards + literal
  |base_v| <= 1048064 guard; dequant_dot_scalar /
  dequant_dot / dot_scalar / dot / sum_f32 empty
  early returns; dequant_dot_multiacc literal
  ACT_B/TOT_B rechecks; f16_to_f32 #[total] +
  m < 1024 subnormal test.
- proofs/Invariants.antt: dequant's strengthened
  dd_i/dd_b/dd_b3/ds_i empty clauses and inner-loop
  TOT_B bounds (dd_chunk/dd_h/dd_l4/dd_g,
  ma_chunk12/ma_half14/ma_l14/ma_g14); fin0 import.
- proofs/Lib.antt: dequant's attempt-3 grind
  answers ported (ma_chunk12-preserved,
  f16_step-preserved, bit_and_1023_le) under
  Rattle.matmul.* — hypothesis names are fn-local
  and the fn bodies are identical, but this is
  unverified until the VM run.

Preflight clean, differential 28/28 stripped,
overflow-checks on. Not yet re-proved on the VM;
no VM/push in this slice.

## Round 37 proved attempt 7 — 3 errors, hidden String binder (local only)

VM attempt (`/tmp/r37-matmul-7.log`): 3 errors, all in
`proofs/Invariants.antt` — `read_f32_tensor-given`,
`gemv-given` and `gemv_batch-given` hide
`string-String-read` (generic over `S: TensorSource`;
`tensors()` returns `TensorInfo` with a `String` name),
so citing definitions must take that binder too.
Fixed in gguf's proved `parse_from_opts` form: import
`string-String-read-Hidden` from `Rattle.std.contracts`
plus each fn's `-contract` from `Rattle.matmul.contracts`,
take `⦃the-string-String-read⦄` and the contract's
`Generics` argument, pass `generics` to the given.
Invariant fields unchanged; no clause weakened, no
src change. Preflight clean (34 clauses), differential
28/28 stripped, overflow-checks on. Not yet re-proved
on the VM; no VM/push in this slice.
