# imdct-fft — mixed-radix FFT core for the CELT/Vorbis IMDCTs

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 21/21
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`,
against direct DFT/DCT-IV definitions computed in the test
with std f64 sin/cos. That proves the translated bodies
behave as the vectors expect — including the finding pins
below; it proves nothing about the Rattle contracts.

**Headline findings: size contracts are `debug_assert`-only.**
`FftPlan::new` does not enforce `fft_smooth` in release:
`new(0)` builds an empty plan whose `twiddle()` panics
(modulo 0), and `new(7)` silently computes correctly via
`fft_rec`'s direct-DFT fallback (quadratic, not rejected).
Short `data`/`scratch`/`x`/`out` buffers panic on slice
indexing rather than erroring (there is no error channel);
oversized buffers are accepted with the tail untouched.
`dct4_via_fft` on an odd plan size truncates `N = m/2` and
returns a number that is not the DCT-IV of anything asked
for. Fixing any of this is a LenaOS source change for Jeff
to commission, not a translation change; the translation is
verbatim.

This is the shared FFT core under both audio IMDCTs: a
mixed-radix (2/3/5) complex FFT with the + sign convention
`X[k] = sum_t x[t] * exp(+2 pi i k t / m)`, a cached
twiddle table `tw[j] = exp(i pi j / (2m))` (quarter-step, so
IMDCT pre/post rotations are lookups), and the DCT-IV
wrapper Vorbis needs. CELT sizes 240/480/960/1920 are
`2^a * 3 * 5`; Vorbis sizes are powers of two. The source
doc records the speed-over-bit-exactness trade (~1e-6
relative f32 rounding vs the direct cosine sums).

Browser tranche 4c slice 1 (20 Dec 2026): the small
foundational media pieces first, whole files. A Rattle
userspace library for LenaOS in userspace within Unix/Linux
(Hurd-style); no syscalls, no I/O — callers own the plan
cache and work buffers.

## Provenance

- Source: `kernel/src/common/browser/imdct_fft.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  253 lines, md5 `bb5c0e6bfef68709be0b7041e1c177a4`
  (inventory figure 253 re-measured exact). Dependencies
  beyond `alloc`: none. No `unsafe` in the source (grep);
  none added.
- Converted: the whole file. Extraction was mechanical; a
  line check confirms 206 of the 211 body lines (43–253)
  are byte-verbatim in `src/lib.rt`, the other 5 documented
  non-verbatim (1 D1 `alloc::` → `std::`, 2 D6 visibility
  widenings, 2 D4 contract-clause signature lines, one of
  the D6 lines also gaining `#[total]`). The module doc
  (1–42) is summarised in the `src/lib.rt` header, not
  carried verbatim.
- Deviations: D1 `alloc::` → `std::`. D4 two ensures
  clauses (`fft_smooth` 0-case, `FftPlan::size`) + 3
  `#[total]`; DFT/DCT-IV correctness is **not** claimed in
  contracts. D6 widenings: `cmul`, `sin_cos_f64`.
  (D2/D3/D5 unused: no host edge, no stubs.)

## Limits and bugs preserved (honest list)

- `debug_assert`-only size contracts (see headline):
  release panics on short buffers and `twiddle` of a
  zero plan; non-smooth sizes compute via direct DFT.
- Odd-plan `dct4_via_fft` truncates N silently.
- Twiddles carry f64-Taylor residue (e.g. `twiddle(m)` real
  part ~4.6e-17, not exact 0); consumers must use
  tolerances, as the tests do.
- Plan construction costs 4m sin/cos evaluations; caching
  is the caller's job, as in the source.

## Files

- `src/lib.rt` — the translation (289 lines).
- `tests/differential.rs` — 21 checks vs direct DFT/DCT-IV
  definitions; strip recipe in its header. Generated
  `tests/lib.rs` is deleted after each run.
