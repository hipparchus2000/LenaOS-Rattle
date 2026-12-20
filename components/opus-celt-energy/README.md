# opus-celt-energy — CELT frame header + coarse-energy decode (RFC 6716 §4.3, §4.3.2.1)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header, which builds
the seven other CELT sibling components as modules exactly as
hkdf builds sha256): 17/17 passed 20 Dec 2026, re-run the same
day after slice 3 removed the D3 stub block (stage ≥ 3 checks
re-pinned to real PVQ shape/PCM) with `~/.cargo/bin/rustc --edition 2021 -O`.
That proves the translated bodies behave as the vectors expect
— including the finding pins below; it proves nothing about the
Rattle contracts.

**Headline findings: no parameter validation on the direct
entry points, and energies are never clamped.**
`decode_coarse_energy` panics on LM ≥ 4, channels == 3 and
end > 21, and `energy_abs` panics on channel ≥ 2 / band ≥ 21;
`start > end` decodes nothing and consumes nothing.
`laplace_decode` is the exception — it `assert!`s its fs/decay
domain. On an all-0xff budget the Laplace qi values reach
+28..+53 per band and reconstructed energies +57..+90 (log2
amplitude) within one frame, with no error flag, and the
prediction state carries that into later frames. Starved
budgets fall back silently (fewer than 15 bits: 3-symbol icdf;
fewer than 2: one bit; none: qi = -1 consuming nothing), and
an all-0xff frame decodes as silence at the -28 floor, so the
next frame predicts from -4.5 at LM3. Hybrid / SILK-only /
medium-bandwidth / wrong-duration / 0–1-byte frames are
rejected by name (Err strings), not panics. Fixing any of this
is a LenaOS source change for Jeff to commission; the
translation is verbatim.

This decodes the CELT frame header gates (silence, post-filter,
transient, intra) and coarse Laplace energies in Table 56
order, holds the inter-frame prediction state and PLC decay,
and chains the stage entry points through allocation header,
fine energy, shape and PCM. Landing it removes slice 1's
`NB_EBANDS = 21` boundary duplication in opus-celt-alloc (the
import is restored there); slice 3 landing opus-celt-pvq and
opus-celt-synth removed this component's D3 stub block, so
stage ≥ 3 shape and stage ≥ 4 PCM are real.

Browser tranche 4c slice 2 (20 Dec 2026), with opus-celt-rate.
A Rattle userspace library for LenaOS in userspace within
Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_celt_energy.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  933 lines, md5 `bcda8ba5c120fe7ddc7e9c319930729d`
  (inventory figure 933 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 834 of
  the 843 body lines (91–933) are byte-verbatim in
  `src/lib.rt`, the other 9 documented non-verbatim
  (7 D2 dependency lines — including the pvq/synth imports
  and qualified constant restored to `crate::` in slice 3 —
  and 2 D4
  contract-clause signature lines). The module doc
  (1–90) is summarised in the header.
- Deviations: D2 cross-file dependencies as documented
  boundaries — `opus`, `opus-celt-alloc`, `opus-celt-pvq`,
  `opus-celt-rate`, `opus-celt-synth` and `opus-range` are
  real sibling components, not stubs (pvq/synth landed in
  slice 3, removing the D3 stub block this component
  originally carried); the sibling graph is cyclic
  (energy ↔ rate/pvq/synth, alloc → energy for `NB_EBANDS`),
  as in the source tree, and sibling linking spelling is the
  compile-later question shared with hkdf/tls-server. D4
  requires on `decode_coarse_energy`/`laplace_decode`
  stating the safe domain; RFC conformance is **not**
  claimed. (D1/D3/D5/D6 unused; no stubs remain.)

## Limits and bugs preserved (honest list)

- Invalid-parameter panics and unclamped energies (see
  headline); the D4 requires state the domain instead of
  fixing the code.
- Starved/silence fallbacks are silent, never errors;
  callers must gate on budget, as the reference decoder does.
- Shape (PVQ) and synthesis/PCM stages are real since
  slice 3 (opus-celt-pvq / opus-celt-synth); the hybrid
  entry still needs the later opus_hybrid file for the
  full SILK+CELT path.

## Files

- `src/lib.rt` — the translation (953 lines).
- `tests/differential.rs` — 17 checks; strip recipe (with the
  seven CELT siblings) in its header. Generated
  `tests/lib.rs` deleted after each run.
