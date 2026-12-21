# opus-silk-synth — SILK reconstruction to PCM (RFC 6716 §4.2.7.5.2–§4.2.9)

**Round 33 iteration 3 (21 Dec 2026, local only,
NOT proved):** against the r33b VM log (4 errors).
(1) Invariant record fields: stabilize_nlsf's
`0..=order` and `i+1..=order` are inclusive-range
iterators (i-iterator/t-iterator fields, no i/t),
so loop-i / loop-t-else-i-order invariants did not
typecheck; src now uses counted exclusive ranges
to a literal order_plus (11/17), identical
sequences, invariants unchanged. (2)
finite_clamp-returns: full grind hit its
lemma-distance limit chaining abstract bound
<= 1e30 < 2^100 (hypothesis names for a grind-only
form are not in the log); src routes the result
through the literal +/-2^100 guard instead
(identity always, |r| <= 1e30; f64_to_f32_2
pattern), ensures unchanged. (3) synth_frame's
one remaining goal not_nan_div-ratio answered in
proofs/Lib.antt with grind only the four guard
facts named in the log (num [0, 65536], gain
[81920, 1686110208]; imdct-fft pattern). All
identity on reachable values, both sides, no
clause weakened. Differential 26/26, LenaOS host
10/10, preflight PASS 9 clauses. Awaiting
coordinator VM build.
**Round 33 fix (21 Dec 2026, local only, NOT
proved):** against the round-33 VM log (4 errors).
(1) Invariants.antt type error: stabilize_nlsf's
bare `0..20` inferred i32 (the variable is
unused), so `_step` was signed in the model and
did not fit `now._step ≤ 20`; now `0..20usize`.
(2) synth_frame loop-init goals (x4): the
accumulator invariants state +/-2^100 but entry
rested on finite_clamp, which had no ensures; it
now states +/-2^100 (bound capped at 1e30),
answered explicitly in proofs/Lib.antt, and the
LPC-synthesis entry is finite_clamp-wrapped like
the other three (identity: product <= 32768*1e15).
(3) NotNan goals: synth_frame ratio division
gains the gain bounds in its guard (identity,
gain clamped above; same for the 65536/gain and
gain/65536 divisions); Resampler::new kernel-sum
add extracted to tiny bounded_add_f64 helper
(ai-knowledge idf_ratio pattern); synth_packet_kind
unmix nested mul-in-add split into single guarded
operations. All identity on reachable values, both
sides, no clause weakened (one ensures added).
Differential 26/26, LenaOS host 10/10, preflight
PASS 9 clauses. Awaiting coordinator VM build.
**Round 33 (21 Dec 2026, local only, NOT proved):**
attempt 4 left 3 errors (log not held locally;
hardening audit of attempt-3 goal sites + masked
functions). f64_to_f32_2 early +/-0 return routed
through the literal [-2, 2] guard (from_bits of
abstract sign bits left ensures open);
downsample_box capacity capped at 2^20 (internal
unbounded abstractly; length still exact);
synth_frame/synth_packet_kind len and
stabilize_nlsf order restated as branch facts;
Resampler::new phase/ratio floats by exact match
instead of usize casts; synth_table_check loops
explicit 0usize and invariant strengthened
(ok <= total, flat initial+32 conjuncts);
Resampler::process _step invariant dropped to
trivial (nothing needs it; relational form was
tactic-depth). All identity on reachable values,
both sides, no clause weakened. Differential
26/26 (new check: table check exact + Jeff
channels limit-1/limit/limit+1, seeded random,
type extremes), LenaOS host 10/10, preflight
PASS 8 clauses. Awaiting coordinator VM build.
**Round 32 fix attempt 3 (21 Dec 2026, local only, NOT
proved):** against the VM log
(/tmp/r32logs2/opus-silk-synth.log: 17 functions,
238 goals). All 17 rewritten with the proved
pcm/imdct-fft patterns, both sides, no clause
weakened (synth_frame ensures strengthened to
2..=320; new helper ensures + specs/Lib.antt float
vocabulary; proofs/Invariants.antt counter/accumulator
bounds): exact order/ratio/n1 by match instead of
lpc_order()/internal_rate_hz() (ensures too weak /
absent), counted loops only (no rev/iterator/windows/
closure loops), get()/get_mut()/saturating arithmetic
throughout, bounded single-operation float lets with
literal guards, f32_mac/f32_mac_sub accumulator
helpers (ensures +/-2^100), i32->f32 by 12-bit halves
and f64->f32 / f64 trunc by bits (bit-identical;
direct casts' exact-conversion goals are false),
coef_q12/tap_q7 helpers, downsample_box extraction,
synth_frame indices in the usize work-buffer domain.
Every guard is identity on reachable values:
differential 25/25 (overflow-checks on), LenaOS host
regression 10/10, preflight PASS 8 clauses, and PCM
bit-identical to the pre-round-32 implementation on
9,216 genuine-packet decodes (all TOCs x fills x
lengths, state carried). Awaiting VM proved build;
remaining risk is invariant loop naming/fields and
tactic depth in synth_frame/synth_packet_kind, not
known-false goals.

**Round 32 prep (21 Dec 2026, local only, NOT
proved):** round-30 census was 18 functions with
open goals (1 error: the ∨ requires clause, since
replaced by clamps both sides). This slice fixes the
remaining goal sources found by audit + probe
(overflow-checks on, verified before fixing):
crafted pub packet/frame fields panicked
(frame_samples 0/1/321/MAX, subframes 0/5/MAX, lags
outside 16..=288, intervals/FEC subframes) or gave
non-finite PCM (zero voiced gains); extreme stage-2
residuals and alternating-extreme NLSFs overflowed
i32; stereo-weight interpolation overflowed across
packets. Fixes both sides (GUID
0899c5f7-b4be-5369-998a-952be9a7826c): clamp crafted
fields to the coded domain (identity on opus-silk
output), saturating integer arithmetic,
finite-clamped LPC/residual/unmix/resampler state,
`synth_frame` ensures result ≤ 320. Differential
25/25 (overflow-checks on; Jeff boundary +
seeded-random + type extremes), LenaOS host
regression
`tests/rattle_round32_opus_silk_synth_host_test.rs`
10/10, preflight PASS 1 clause 0 errors/warnings.
Awaiting VM proved build; float NotNan goals in the
synthesis/resampler accumulators are the main risk.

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
exactly as hkdf builds sha256): 25/25 passed 21 Dec 2026 (round 32; originally 20/20 on 20 Dec) with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts.

**Headline findings FIXED round 32 (see top):** the
direct entry points and `synth_packet` trusted the
pub packet/frame fields — crafted sizes/lags
panicked, zero voiced gains produced non-finite
PCM, extreme residuals/NLSFs overflowed. All
clamped/saturated/finite-guarded both sides,
identity on genuine opus-silk output. Still pinned:
`intervals == 0` returns `Ok(0)`, intervals beyond
the coded frames append the good interval before
erroring "missing mid frame", output is not clamped
to [-1, 1] (all-0xff WB mono/stereo peak at
1.08/0.94), an all-zero packet is near-silence not
silence (max 0.00043). Hybrid, CELT-only and DTX
packets error by name; a multi-frame packet whose
second frame is DTX appends the first frame's 960
samples before erroring. FEC with no LBRR errors
appending nothing; partly covered LBRR is
silence-padded and counted.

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

- Crafted-field validation is by clamping to the
  coded domain (round 32), not by erroring: a crafted
  packet synthesises something finite rather than
  being rejected.
- Output overshoots [-1, 1]; the linking media server owns
  any final clamping/limiting.
- Hybrid packets error by name in this single-mode decoder;
  the full hybrid path is opus-hybrid (slice 5), entering
  through `decode_frame_with_decoder`. DTX comfort noise and
  PLC extrapolation likewise live in opus-hybrid.
- No audio sink / A/V sync here; the linking media server
  owns output.

## Files

- `src/lib.rt` — the translation (1,529 lines).
- `tests/differential.rs` — 25 checks; strip recipe (with the
  opus/opus-range/opus-silk siblings) in its header. Generated
  `tests/lib.rs` deleted after each run.
