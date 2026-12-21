# opus-silk — SILK layer decoding (RFC 6716 §4.2)

**PROVED round 30 (21 Dec 2026):**
`//opus-silk/proved:opus_silk` exit 0 on the VM
(log opus-silk-r30d.log). The round-29 `pos`-literal
requires still typed the comparison in ℕ against the
ℤ argument (2 errors); the same domains are now
`specs.z_in x n` (specs/Lib.antt, existential natural
witness, exactly 0 ≤ x ≤ n — not weakened). Proving
then exposed 13 functions with open goals; fixed with
sym ensures (result < pdf length), counted loops,
clamps/saturating arithmetic identity on reachable
state, and real-bug fixes both sides: crafted
`frame_count > 12` and LBRR `subframes == 0` no longer
panic (clamped). Differential 21/21, LenaOS host
regression tests/rattle_round30_opus_host_test.rs 8/8.

**Round 29 fifth fix (21 Dec 2026, local only).**
gain_q16/log2lin requires literals are `pos`
literals now (`(a ≥ pos 0) × (a ≤ pos N)`, the
proved opus-range invariant form; bare literals
typed ℕ against the i32/ℤ argument at 926/935).
Same domain, not weakened. Call sites state the
domain (decode clamps the gain, identity on
reachable private state; gain_q16 clamps
in_log_q7 only inside its domain, out-of-domain
pins unchanged). Awaiting VM rerun.

**Round 29 fourth fix (21 Dec 2026, local only).**
gain_q16/log2lin requires restated as parenthesised
× pairs (was ∧, which blocked opus-hybrid as a
dependency). Same statement. Awaiting VM rerun.

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header, which builds
the opus/opus-range sibling components as modules exactly as
hkdf builds sha256): 21/21 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`, including an invariant
sweep over fills/bandwidths/durations/stereo. That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts.

**Headline findings: starved/corrupt frames decode on with no
error flag, and `gain_q16` does not clamp its domain.** A 1-byte
0xff WB frame reports tell 688 bits and a 100-byte 0xff frame
tell 2981 bits (the frame is 800 bits), `range_error` false in
both, because the range decoder zero-fills past the frame end;
the all-0xff LBRR frame saturates (log-gains 63, NLSF stage-2
+10, extra LSBs 10, pulse magnitudes in the thousands).
`gain_q16(-1)` is 69632 and `gain_q16(64)` is 1979711488,
outside the coded 0..=63 range, `log2lin` saturates to
`i32::MAX` at 3967 and to 0 below 0, and at the i32 extremes
`gain_q16` wraps (`i32::MAX` → 0, `i32::MIN` → `i32::MAX`).
Crafted pub fields are clamped (round 30):
`frame_count` above 12 and LBRR `subframes == 0`
no longer panic in `regular()`/`lbrr()` /
`note_fec_recovery`.
Empty (DTX), CELT-only, SILK super-wide/full, hybrid over
20 ms and non-SILK durations error by name, not panics.
Fixing any of this is a LenaOS source change for Jeff to
commission; the translation is verbatim.

This decodes the complete SILK bitstream — header VAD/LBRR
flags, LBRR and regular frames interleaved mid/side, stereo
prediction weights, mid-only, frame type, subframe gains,
NLSF stage 1/2, LSF interpolation, voiced LTP parameters,
LCG seed and the signed excitation pulse vector — for
SILK-only and hybrid packets, mono and stereo, 10/20/40/60 ms.
Hybrid packets stop exactly at the end of the SILK layer with
the range decoder positioned for the CELT section. Landing it
(with opus-silk-synth) completes the SILK chain next to the
finished CELT chain.

Browser tranche 4c slice 4 (20 Dec 2026), with
opus-silk-synth. A Rattle userspace library for LenaOS in
userspace within Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_silk.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,524 lines, md5 `ff9c6231de4104a1467c7bff9a9147b8`
  (inventory figure 1,524 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,451 of
  the 1,455 body lines (70–1,524) are byte-verbatim in
  `src/lib.rt`, the other 4 documented non-verbatim
  (2 D2 dependency lines, 2 D4 contract-clause signature
  lines). The module doc (1–69) is summarised in the header.
- Deviations: D2 cross-file dependencies as documented
  boundaries — `opus` and `opus-range` are real sibling
  components from slice 1, not stubs; sibling linking spelling
  is the compile-later question shared with hkdf/tls-server.
  opus-hybrid (slice 5, landed) joins this SILK layer
  to CELT on the same range decoder; nothing here needs it, so
  no D3 stub is carried. D4 requires on `gain_q16`/`log2lin`
  stating the safe domain; RFC conformance is **not** claimed.
  (D1/D3/D5/D6 unused.)

## Limits and bugs preserved (honest list)

- Starved/corrupt frames decode on with no error flag (see
  headline); callers must gate on tell/length themselves, as
  the reference concealment design expects.
- `gain_q16` domain unclamped and wrapping at the extremes;
  the D4 requires state the domain instead of fixing the code.
- Pub packet/frame fields trusted (panics above).
- Sample reconstruction is opus-silk-synth, this same slice;
  the full hybrid path is opus-hybrid (slice 5).

## Files

- `src/lib.rt` — the translation (1,553 lines).
- `tests/differential.rs` — 21 checks; strip recipe (with the
  opus/opus-range siblings) in its header. Generated
  `tests/lib.rs` deleted after each run.
