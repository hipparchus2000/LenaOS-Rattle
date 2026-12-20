# opus-celt-rate — CELT bit allocation + fine-energy decode (RFC 6716 §4.3.3, §4.3.2.2)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header, which builds
the seven other CELT sibling components (recipe updated in
slice 3 when pvq/synth landed; re-run 14/14 then) — originally
the sibling opus/opus-range/opus-celt-alloc/opus-celt-energy
components as modules exactly as hkdf builds sha256): 14/14
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`,
including a 1,728-combination invariant sweep. That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts.

**Headline findings: `compute_allocation` validates almost
nothing, and `decode_fine_energy` does not validate ebits.**
LM ≥ 4, channels == 3 and alloc_trim = 99 do not panic (they
just shift thresholds/tilt or allocate like a 3-channel mono);
`start > end` panics in stereo (LOG2_FRAC_TABLE index
underflow) but returns `coded_bands = end` consuming nothing in
mono; `start == end`, channels == 0 and end > 21 panic. Zero
caps still yield ebits 8/1 via the excess-to-fine conversion
and negative caps yield pvq_bits = 12 on band 0. Negative/zero
total clamps to 0 and allocates the starved shape with no
error flag. For fine energy, ebits ≤ 0 bands are silently
skipped, but ebits = 31 gives f = 2³¹−1 and a −1.5 correction
(the `1 << ebits` shift wraps in the -O stripped build),
ebits = 32 gives f = −1 and −1.0, and ebits ≥ 33 hits the
range decoder's `bits()` error path (f = 0, error flag set)
with the correction still applied. In-domain ebits is 0..=8
by construction from `compute_allocation`. Fixing any of this
is a LenaOS source change for Jeff to commission; the
translation is verbatim.

This computes the CELT bit allocation (skip/intensity/
dual-stereo reservations, thresholds, trim tilt, prototype
bisection and interpolation, leftover redistribution, fine/PVQ
split) and decodes fine-energy raw bits, leaving the range
decoder where PVQ shape decoding (a later 4c file) expects it.
On zero-filled input the skip flags all decode false, so even
a generous budget skips down to `coded_bands = 1` and parks
the excess in balance (6,432 of 8,000 at LM3 stereo) — the
allocation follows the symbols, not the budget.

Browser tranche 4c slice 2 (20 Dec 2026), with
opus-celt-energy. A Rattle userspace library for LenaOS in
userspace within Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_celt_rate.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  619 lines, md5 `b41f4a2bfe9a5620815d8b64ce4bfead`
  (inventory figure 619 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 526 of
  the 531 body lines (89–619) are byte-verbatim in
  `src/lib.rt`, the other 5 documented non-verbatim
  (3 D2 dependency lines, 2 D4 contract-clause signature
  lines). The module doc (1–88) is summarised in the header.
- Deviations: D2 cross-file dependencies as documented
  boundaries — `opus-celt-alloc` (`EBANDS`),
  `opus-celt-energy` (`NB_EBANDS`, this slice) and
  `opus-range` are real sibling components, not stubs; the
  sibling graph is cyclic (rate ↔ energy), as in the source
  tree, and sibling linking spelling is the compile-later
  question shared with hkdf/tls-server. D4 requires on
  `compute_allocation`/`decode_fine_energy` stating the safe
  domain (`start < end` for allocation — `start == end`
  panics); RFC conformance is **not** claimed.
  (D1/D3/D5/D6 unused; the private `interp_bits2pulses`
  helper stays private.)

## Limits and bugs preserved (honest list)

- Almost no parameter validation (see headline); the D4
  requires state the domain instead of fixing the code.
- Starved totals allocate silently with no error flag;
  callers must gate on budget, as the reference decoder does.
- Stops where PVQ shape decoding starts: `pvq_bits` is the
  reference `pulses` array before `quant_all_bands`, a later
  4c file, not stubbed here.

## Files

- `src/lib.rt` — the translation (651 lines).
- `tests/differential.rs` — 14 checks; strip recipe (with the
  opus/opus-range/opus-celt-alloc/opus-celt-energy siblings)
  in its header. Generated `tests/lib.rs` deleted after each
  run.
