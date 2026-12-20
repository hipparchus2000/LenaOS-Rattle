# opus-celt-synth — CELT synthesis to PCM (RFC 6716 §4.3.2.3, §4.3.5–4.3.7)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header, which builds
the seven other CELT sibling components as modules exactly as
hkdf builds sha256): 16/16 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`, including the FFT
IMDCT checked against the direct form in the same file. That
proves the translated bodies behave as the vectors expect —
including the finding pins below; it proves nothing about the
Rattle contracts.

**Headline finding: the direct entry points validate almost
nothing.** `finalise_energy` panics on `channels == 3` /
`end > 21` and `anti_collapse` on `lm ≥ 4` / `channels == 3`
(indexes), while negative `bits_left` simply finalises
nothing. `imdct_block` does not validate n — n == 0 and
n == 7 compute via the direct form instead of erroring — but
a short `out` buffer panics, and `window_rise` has no bounds
check (i = 120 and beyond just evaluate the formula). The
own math helpers are approximations by design:
`sqrt_f32(negative)` is 0 and `exp2_f32` clamps its exponent
to ±60. SILK-only and hybrid packets error by name in
`CeltPcmDecoder`. Fixing any of this is a LenaOS source
change for Jeff to commission; the translation is verbatim.

This finishes the CELT frame: anti-collapse flag/fill, energy
finalisation, denormalisation, inverse MDCT (FFT-based, with
the direct form kept) with overlap-add, pitch post-filter and
de-emphasis, producing real 48 kHz PCM. Landing it (with
opus-celt-pvq) removes opus-celt-energy's D3 stub block and
completes the CELT decode chain: a zero-filled mono 20 ms
frame now decodes end to end to 960 PCM samples.

Browser tranche 4c slice 3 (20 Dec 2026), with
opus-celt-pvq. A Rattle userspace library for LenaOS in
userspace within Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_celt_synth.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  924 lines, md5 `cecc17d19ee569baa414e7ac65a8696c`
  (inventory figure 924 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 873 of
  the 889 body lines (36–924) are byte-verbatim in
  `src/lib.rt`, the other 16 documented non-verbatim
  (7 D1 `alloc::` → `std::`, 7 D2 dependency lines, 2 D4
  contract-clause signature lines). The module doc (1–35) is
  summarised in the header.
- Deviations: D1 `alloc::` → `std::` on the seven Vec lines
  (as in imdct-fft). D2 cross-file dependencies as documented
  boundaries — `imdct-fft`, `opus`, `opus-celt-alloc`,
  `opus-celt-energy`, `opus-celt-pvq` (this slice) and
  `opus-range` are real sibling components, not stubs; the
  sibling graph is cyclic (energy ↔ synth), as in the source
  tree, and sibling linking spelling is the compile-later
  question shared with hkdf/tls-server. D4 requires on
  `finalise_energy`/`anti_collapse` stating the safe domain;
  RFC conformance is **not** claimed. (D3/D5/D6 unused.)

## Limits and bugs preserved (honest list)

- Almost no parameter validation (see headline); the D4
  requires state the domain instead of fixing the code.
- Hybrid CELT enters through opus-celt-energy's live-decoder
  entry; the full hybrid/SILK path landed in slices
  4-5 (opus-silk, opus-silk-synth, opus-hybrid).
- No audio sink / A/V sync here; the linking media server
  owns output.

## Files

- `src/lib.rt` — the translation (983 lines).
- `tests/differential.rs` — 16 checks; strip recipe (with the
  seven CELT siblings) in its header. Generated
  `tests/lib.rs` deleted after each run.
