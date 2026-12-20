# pcm — PCM plumbing for voice (levels, resamplers, VAD, WAV)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header; the ai-math
sibling built as a module): 19/19 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`, on hand/Python-computed
levels and FNV-1a checksums, resample arithmetic, VAD timing
and the golden vad_selftest (20/20). The preflight checker
(`tools/preflight/preflight.py sbc pcm hid-report`) passes clean
for this component (1 clause, 0 errors/warnings) — a
contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding pins
below; it proves nothing about the Rattle contracts.

**Headline finding: the VAD enforces neither its frame size nor
its threshold.** Any slice length counts as one frame (two
1-sample loud frames trigger); a NaN threshold never triggers and
a negative threshold triggers on silence. The FIR decimator
zero-pads at the edges, so DC overshoots near the start (4000 in,
4495 out at frame 1 of a short buffer) before settling;
`deinterleave_mono` clamps channels to at least 1, averages with
truncation toward zero, ignores trailing partial bytes and panics
on an absurd channel count (`channels*2` overflow);
`wav_encode_mono` validates nothing (rate 0 writes a zero-rate
header, rate near u32::MAX wraps the byte-rate field). Fixing
any of this is a LenaOS source change for Jeff to commission;
the translation is verbatim.

One format contract above the drivers: capture/consumption 16 kHz
mono, playback 48 kHz stereo. RMS/peak, FNV-1a PCM checksum,
linear resample mono → stereo 48 kHz, 31-tap FIR decimation
48 kHz stereo → 16 kHz mono, USB-capture deinterleave and
resample-to-16 kHz, the VAD state machine (0.5 s pre-roll,
decaying trigger counter, 0.9 s hangover, 30 s cap, 0.5 s tail),
offline `vad_trim`, WAV encoder, golden `vad_selftest`.

Tranche 4d slice 1 (20 Dec 2026), sbc.rs + pcm.rs + hid_report.rs
each whole as its own component — the small pure codecs/parsers
opening tranche 4d (other pure engines). A Rattle userspace
library for LenaOS in userspace within Unix/Linux (Hurd-style);
no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/drivers/audio/pcm.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  520 lines, md5 `f5fe069b1efc006ec26d0b8baa80d893`
  (inventory figure 520 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 489 of
  the 507 body lines (14–520) are byte-verbatim in
  `src/lib.rt`, the other 18 documented non-verbatim
  (9 D1, 8 D2, 1 D4). The module doc (1–12) is summarised in
  the header.
- Deviations: D1 `alloc::` → `std::` on the Vec import and the
  eight `alloc::vec!` sites. D2 boundaries: `crate::ai::math::`
  → `crate::ai_math::` for `sqrt_f32`/`sin_cos_f32` (the real
  sibling component, not a stub), `super::SAMPLE_RATE` (48_000,
  drivers/audio/mod.rs) as the literal `48_000` on its two
  lines, and `crate::println!` → `println!` (host logging edge).
  D4 an `ensures` on `peak` (result at most 32768) plus
  `#[total]`. (D3/D5/D6 unused: nothing stubbed or duplicated.)

## Limits and bugs preserved (honest list)

- VAD frame size/threshold unchecked (see headline); frames
  after completion ignored until `take_utterance`, which resets
  but keeps the threshold; `vad_trim` ignores a partial final
  frame and returns None for speech running to the buffer end.
- Resampling truncates toward zero and holds the last sample;
  rate 0/empty yields empty. Decimator edge overshoot; trailing
  odd sample ignored, fewer than 3 frames yield nothing.
  Non-48 kHz resample-to-16 kHz is linear (aliasing above
  8 kHz, as the source states).
- Deinterleave clamp/truncation/panic and WAV validation
  absence as above.

## Files

- `src/lib.rt` — the translation (612 lines).
- `tests/differential.rs` — 19 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
