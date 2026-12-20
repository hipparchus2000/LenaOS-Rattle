# opus-celt-alloc — CELT TF/spread/dynalloc/trim header decode (RFC 6716 §4.3)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header, which
builds the seven other CELT sibling components (recipe updated
in slice 3 when pvq/synth landed; re-run 15/15 then) —
originally the sibling opus/opus-range/opus-celt-energy/
opus-celt-rate components as modules exactly as hkdf builds
sha256): 15/15 passed 20 Dec 2026 (re-run after 4c slice 2
removed the NB_EBANDS boundary, see below)
with `~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**Headline findings: no parameter validation.**
`band_cap`/`boost_quanta`/`decode_alloc_header` panic on
band ≥ 21, LM ≥ 4 and channels == 0, and
`decode_alloc_header` panics on end > 21 — but
channels == 3 does not panic: it silently reads the next
LM row of `CACHE_CAPS` (`cap[0] = 168` at LM0) and computes
caps for a 3-channel frame the format does not have.
`start > end` is not rejected either: the TF/dynalloc loops
run zero times but spread and trim are still decoded,
consuming symbols. Budget-starved frames default (spread
normal, trim 5, no boosts) with negative `bits_remaining`
(-9 on an empty frame) and no error flag — gates, not
errors, shape the result. On an all-zero LM3 transient
frame the reserved tf_select bit decodes true, giving
`tf_res = 3` for every band. Fixing any of this is a LenaOS
source change for Jeff to commission; the translation is
verbatim.

This decodes the CELT allocation-header symbols in Table 56
order — TF resolution per band (with the reserved
tf_select bit), spreading decision, dynamic-allocation
boosts gated by the normative `cache_caps50` caps, and
allocation trim — leaving the range decoder exactly where
`clt_compute_allocation` (a later 4c file) expects it, with
bits-remaining and the anti-collapse reservation derived.

Browser tranche 4c slice 1 (20 Dec 2026). A Rattle
userspace library for LenaOS in userspace within Unix/Linux
(Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_celt_alloc.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  320 lines, md5 `ce6996fc7b0853b1d2eafbf1bb2b6270`
  (inventory figure 320 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 246 of
  the 250 body lines (71–320) are byte-verbatim in
  `src/lib.rt`, the other 4 documented non-verbatim
  (2 D2 dependency lines, 2 D4 contract-clause signature
  lines). The module doc (1–70) is summarised in the header.
- Deviations: D2 cross-file dependencies as documented
  boundaries — `crate::opus_range::RangeDecoder` is the
  sibling `components/opus-range` landed in this same
  slice (a real dependency, not a stub; sibling linking
  spelling is the compile-later question shared with
  hkdf/tls-server). `NB_EBANDS = 21` was duplicated in a
  marked BOUNDARY block in slice 1; opus-celt-energy landed
  in 4c slice 2 (20 Dec 2026), so the block is deleted and
  the import restored as `crate::opus_celt_energy::NB_EBANDS`
  — a real sibling dependency now, and the test recipe
  builds the energy/rate/opus siblings too. D4 requires/ensures on
  `band_cap`/`boost_quanta` stating the safe domain
  (LM ≤ 3, channels 1..=2, band ≤ 20); RFC conformance is
  **not** claimed. (D1/D3/D5/D6 unused.)

## Limits and bugs preserved (honest list)

- Invalid-parameter panics and the channels == 3 wrong-row
  read (see headline); the D4 requires state the domain
  instead of fixing the code.
- `start > end` still consumes spread/trim symbols.
- Starved frames default silently with negative
  `bits_remaining`; callers must gate on budget, as the
  reference decoder does.
- Stops where `clt_compute_allocation` starts: skip/
  intensity/dual-stereo, fine energy and PVQ shapes are
  later 4c files, not stubbed here.

## Files

- `src/lib.rt` — the translation (345 lines).
- `tests/differential.rs` — 15 checks; strip recipe (with
  the opus/opus-range/opus-celt-energy/opus-celt-rate
  siblings) in its header. Generated
  `tests/lib.rs` deleted after each run.
