# opus-hybrid — unified Opus PCM decoder (RFC 6716 §4.5)

**Round 36 (21 Dec 2026): NOT yet proved -- r36h
log 5 errors addressed locally, awaiting proved
build.** Missing plc_record loop-c/loop-c-2 fields
plus open NotNan/cast goals in plc_tail_rms,
plc_pitch_period, plc_conceal and
decode_hybrid_frame (and a grain-shuffle i+1
overflow goal): float arithmetic in those four
functions now routes through bounded helpers
(finite_clamp/bound_f32/fadd/fsub/fmul/fdiv/
bound_f64/dadd/dmul/ddiv/usize_f32/usize_f64/
f64_to_f32_big, opus-celt-merged pattern, specs in
specs/Lib.antt), inclusive lag ranges and the
rev() grain shuffle became counted exclusive
loops, and proofs/Invariants.antt now states
counter + +/-2^100 accumulator bounds for every
loop in all five functions. Real bug fixed both
sides (mirrored in LenaOS opus_hybrid.rs): PCM /
history elements carry no finiteness contract, so
a NaN/inf sample propagated through the hybrid
sum, redundancy cross-fade and PLC extrapolation
into the output; non-finite operands now map to
0/the bound, identity on genuine finite values
(history clamped [-1.5, 1.5] in plc_record, gains
in [0, 1], comfort RMS capped). No clause
weakened. Differential 27/27 (25 prior + r36
finite/bounded PLC/DTX boundaries and seeded
hybrid+PLC), preflight 17 clauses 0 errors.
This also unblocks video (dependency) once the
proved build passes.

**Round 30 (21 Dec 2026): NOT yet proved.**
opus-silk (the ℕ/ℤ clause blocker) is proved, and
this component compiles unproved exit 0; differential
25/25. Proved build is blocked by two dependencies:
opus-silk-synth (18 functions with open goals, first
census opus-silk-synth-r30.log) and the
opus-celt-energy/synth shims over opus-celt-merged
(hard tail). No clause weakened.

**UNVERIFIED — translated, not compiled or proved with Rattle yet.**
Round 29 local prove-prep (21 Dec 2026): saturating
counters/capacities, guarded PCM/history indexing,
channel clamps in PLC helpers, saturating frame-bit
arithmetic (counted loops were already the shape);
invariant in `proofs/Invariants.antt`; the two
channel requires are unparenthesised × pairs
(`channels ≥ 1 × channels ≤ 2`; wedge form
rejected, and the parenthesised × form still
drew 2 wedge errors on the r29 rerun -- no wedge
anywhere in the component, grep-verified; opus
audio_hz proved this shape); fixes merged
back to LenaOS, both sides in step. Differential
tests against contract-stripped Rust (recipe in the
test header, SILK/CELT siblings as modules, CELT via
opus-celt-merged alias modules; overflow-checks on,
Jeff boundaries + seeded random packets + type
extremes): **25/25 passed**, including a sweep over
all 32 TOC configurations. That proves the translated
bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the
Rattle contracts. Preflight: 2 clauses, 0 errors.

**Headline findings: starved frames decode on with no error
flag, and PLC silently clamps its channel count.** A 1-byte
hybrid frame still yields the full 960 samples; an all-0xff
full-band hybrid frame peaks at 1.08, outside [-1, 1] (no
clipping anywhere). `decode_plc`/`decode_plc_dtx` clamp
channels to 1..=2 (0 → mono, 3 → stereo output) instead of
erroring. PLC with no history is counted silence of exact
length, never invented signal; DTX empty frames decode to
comfort/silence of TOC duration and do not count as mode
transitions; FEC on CELT-only, empty, multi-frame or no-LBRR
packets errors by name appending nothing. Those findings stay pinned. Round 29 verified bug:
decode_plc(usize::MAX/2, 2) panicked on the
samples*channels capacity overflow — saturating
capacity now (a genuinely huge concealment still
allocates its output; length semantics unchanged).

This is the one decoder for every mode: hybrid frames decode
SILK below the 8 kHz crossover and CELT bands 17..19/21 above
it on the same range decoder, summed at 48 kHz, with
redundancy cross-fade (§4.5.1), LBRR FEC recovery (§4.2.5),
PLC/DTX concealment and §4.5 mode-transition resets. Landing
it completes the Opus chain — no D3 stub remains; the
single-mode CeltPcmDecoder/SilkPcmDecoder still error by name
on other modes, exactly as the source does, and their
README/header boundary notes were updated in this slice.

Browser tranche 4c slice 5 (20 Dec 2026), with webm. A Rattle
userspace library for LenaOS in userspace within Unix/Linux
(Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_hybrid.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,174 lines, md5 `335128ef60626c937631faceba2ccbf2`
  (inventory figure 1,174 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,002 of
  the 1,018 body lines (157–1,174) are byte-verbatim in
  `src/lib.rt`, the other 16 documented non-verbatim
  (1 D1, 13 D2, 2 D4). The module doc (1–156) is summarised
  in the header.
- Deviations: D1 `alloc::` → `std::`. D2 cross-file
  dependencies as documented boundaries — opus, opus-range,
  opus-celt-energy, opus-celt-synth, opus-silk and
  opus-silk-synth are real sibling components from slices
  1–4, not stubs; sibling linking spelling is the
  compile-later question shared with hkdf/tls-server.
  D4 requires on `decode_plc`/`decode_plc_dtx` stating
  channels 1..=2; RFC conformance is **not** claimed.
  (D3/D5/D6 unused.)

## Limits and bugs preserved (honest list)

- Starved/corrupt frames decode on with no error flag (see
  headline); output is never clipped to [-1, 1].
- PLC channel count clamped silently; D4 requires state the
  domain instead of fixing the code.
- PLC is extrapolation, not recovery (source's own honest
  limit); hybrid FEC recovery is SILK low band only.
- No audio sink / A/V sync here; the linking media server
  owns output.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 27 checks; strip recipe in
  its header. Generated `tests/lib.rs` deleted after
  each run.
- `proofs/Invariants.antt` — loop invariants for
  plc_record/plc_tail_rms/plc_pitch_period/
  plc_conceal/decode_hybrid_frame (round 36).
- `specs/Lib.antt` — float bound vocabulary
  (round 36, opus-silk-synth pattern).
