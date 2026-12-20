# opus-celt-pvq — CELT PVQ band-shape decoding (RFC 6716 §4.3.4)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header, which builds
the seven other CELT sibling components as modules exactly as
hkdf builds sha256): 17/17 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts.

**Headline findings: `decode_shape` validates almost nothing,
and zero-pulse bands are noise-filled, not silent.**
`lm ≥ 4` and `end > 21` panic (band/bin indexes), but
`channels == 0`, `channels == 3`, `spread == 9` and
`coded_bands > end` do not panic — they decode (or skip) with
the values as given. A zero-bit mono LM3 shape has all 800
bins non-zero (LCG noise / folded-lowband fill) with norm
≈ √21; silence comes from the −28 energy floor at
denormalisation, as in the reference. Helper domains are
unchecked: `get_pulses(-5)` passes −5 through,
`pvq_codebook_size` saturates at `u32::MAX` (0 for negative
n), `log2_frac(0)` is −8, `bitexact_cos` outside its documented
[0, 16384] domain leaves Q15 (32767 → −36540), and
`decode_pulses` with n == 0 or k == 0 returns without
panicking while a short `iy` buffer panics. Fixing any of
this is a LenaOS source change for Jeff to commission; the
translation is verbatim.

This decodes the normalised MDCT coefficient shape of every
band and channel: per-band bit rebalancing, lowband folding,
TF/Hadamard stages, `compute_theta` split decoding, PVQ
unranking (`decode_pulses`/`alg_unquant`), spreading rotation
and mid/side stereo. Landing it (with opus-celt-synth)
removes opus-celt-energy's D3 stub block and completes the
CELT decode chain.

Browser tranche 4c slice 3 (20 Dec 2026), with
opus-celt-synth. A Rattle userspace library for LenaOS in
userspace within Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_celt_pvq.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,453 lines, md5 `2cfe9ac30f2d3566567be60e51290527`
  (inventory figure 1,453 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,346 of
  the 1,352 body lines (102–1,453) are byte-verbatim in
  `src/lib.rt`, the other 6 documented non-verbatim
  (4 D2 dependency lines, 2 D4 contract-clause signature
  lines). The module doc (1–101) is summarised in the header.
- Deviations: D2 cross-file dependencies as documented
  boundaries — `opus-celt-alloc`, `opus-celt-energy`,
  `opus-celt-rate` and `opus-range` are real sibling
  components, not stubs; the sibling graph is cyclic
  (energy → pvq → energy/rate), as in the source tree, and
  sibling linking spelling is the compile-later question
  shared with hkdf/tls-server. D4 requires on `decode_shape`/
  `decode_pulses` stating the safe domain; RFC conformance is
  **not** claimed. (D1/D3/D5/D6 unused.)

## Limits and bugs preserved (honest list)

- Almost no parameter validation (see headline); the D4
  requires state the domain instead of fixing the code.
- Zero-pulse fill is noise/folding by design; callers must
  apply band energies (denormalisation) for silence.
- Stops where anti-collapse/finalisation begin:
  opus-celt-synth, this same slice.

## Files

- `src/lib.rt` — the translation (1,446 lines).
- `tests/differential.rs` — 17 checks; strip recipe (with the
  seven CELT siblings) in its header. Generated
  `tests/lib.rs` deleted after each run.
