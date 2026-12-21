# opus-silk-synth — SILK reconstruction to PCM (RFC 6716 §4.2.7.5.2–§4.2.9)

**Round 30 (21 Dec 2026): not proved.** First proved
census: 18 functions with open goals
(opus-silk-synth-r30.log on VM). The ∨ order clause
and stage1 ≤ 31 requires are replaced by clamps
(order 16 else 10; stage1.min(31)), fixed both
sides; crafted values no longer panic.

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header, which builds
the opus/opus-range/opus-silk sibling components as modules
exactly as hkdf builds sha256): 20/20 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts.

**Headline findings: the direct entry points validate almost
nothing, and `synth_packet` trusts the pub packet/frame
fields.** `reconstruct_nlsf_q15` panics on `stage1 >= 32` and
`lpc_from_nlsf_q15` panics on order 11/15/17 (the NB/MB
ordering table), while order 0/1/2/9/10 compute as given;
extreme stage-2 residuals (even `i32::MAX`) still stabilise
to a strictly increasing NLSF vector, and out-of-range NLSF
inputs are clamped/wrapped through the cosine-table index
rather than rejected. Crafted `frame_samples` 0/321,
`subframes` 0/5, `stage1` 32 and pitch lags 0/-1000/100000
all panic in `synth_packet`, a voiced frame with zero gains
produces non-finite PCM (division by gain in rewhitening),
`intervals == 0` returns `Ok(0)`, and intervals beyond the
coded frames appends the good interval before erroring
"missing mid frame" — genuine opus-silk output never does any
of this. Output is not clamped to [-1, 1]: all-0xff WB
mono/stereo packets peak at 1.08/0.94 (resampler overshoot
past the clamped synthesis), and an all-zero packet is
near-silence, not silence (max 0.00043, excitation
offset/dither). Hybrid, CELT-only and DTX packets error by
name; a multi-frame packet whose second frame is DTX appends
the first frame's 960 samples before erroring. FEC with no
LBRR errors appending nothing; partly covered LBRR is
silence-padded and counted. Fixing any of this is a LenaOS
source change for Jeff to commission; the translation is
verbatim.

This turns the regular frames' side information and
excitation pulses into real 48 kHz PCM for SILK-only packets,
mono and stereo, NB/MB/WB, 10/20/40/60 ms: NLSF
reconstruction/stabilisation, LSF interpolation, NLSF-to-LPC
conversion with range and prediction-gain limiting,
excitation dequantization, LTP/LPC synthesis, stereo unmixing
and resampling, plus LBRR FEC recovery, concealed-audio state
advance and resampler priming. Landing it (with opus-silk)
completes the SILK chain next to the finished CELT chain.

Browser tranche 4c slice 4 (20 Dec 2026), with opus-silk.
A Rattle userspace library for LenaOS in userspace within
Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_silk_synth.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,377 lines, md5 `b64879bc90a4707a83ef1f9f530d4de8`
  (inventory figure 1,377 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,292 of
  the 1,299 body lines (79–1,377) are byte-verbatim in
  `src/lib.rt`, the other 7 documented non-verbatim
  (1 D1 `alloc::` → `std::`, 4 D2 dependency lines, 2 D4
  contract-clause signature lines). The module doc (1–78) is
  summarised in the header.
- Deviations: D1 `alloc::` → `std::` on the one Vec import
  line (as in imdct-fft/opus-celt-synth). D2 cross-file
  dependencies as documented boundaries — `opus` and
  `opus-range` are real sibling components from slice 1 and
  `opus-silk` is this same slice, not stubs; sibling linking
  spelling is the compile-later question shared with
  hkdf/tls-server. opus-hybrid (slice 5, landed)
  joins SILK to CELT through `decode_frame_with_decoder`;
  nothing here needs it, so no D3 stub is carried. D4 requires
  on `reconstruct_nlsf_q15`/`lpc_from_nlsf_q15` stating the
  safe domain; RFC conformance is **not** claimed.
  (D3/D5/D6 unused.)

## Limits and bugs preserved (honest list)

- Almost no parameter validation (see headline); the D4
  requires state the domain instead of fixing the code.
- Output overshoots [-1, 1]; the linking media server owns
  any final clamping/limiting.
- Hybrid packets error by name in this single-mode decoder;
  the full hybrid path is opus-hybrid (slice 5), entering
  through `decode_frame_with_decoder`. DTX comfort noise and
  PLC extrapolation likewise live in opus-hybrid.
- No audio sink / A/V sync here; the linking media server
  owns output.

## Files

- `src/lib.rt` — the translation (1,406 lines).
- `tests/differential.rs` — 20 checks; strip recipe (with the
  opus/opus-range/opus-silk siblings) in its header. Generated
  `tests/lib.rs` deleted after each run.
