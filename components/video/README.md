# video — <video> playback player (WebM/VP8 + Opus/Vorbis sync)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header; all fifteen
siblings built as modules): 53/53 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`, on hand-built WebM/EBML
fixtures carrying the vp8 suite's ffmpeg/libvpx 64×48
key+inter frames, synthetic Opus packets and a minimal
hand-built Vorbis CodecPrivate, plus error/finding cases;
sibling re-runs webm 14/14, vp8 26/26, vorbis 28/28 and
opus-hybrid 20/20 — 141 checks in all. The preflight checker
(`tools/preflight/preflight.py video`) passes clean (1 clause,
0 errors/warnings) — a contract-layer lint, not proof. That
proves the translated bodies behave as the vectors expect —
including the finding pins below; it proves nothing about the
Rattle contracts.

**Headline: tranche 4c (media codecs) is complete** — 16 of
16 files, 19,350 lines. This player joins the finished
siblings: webm demux, vp8 decoding, opus/opus-hybrid PCM,
vorbis PCM and image pixels. Findings, pinned not fixed:
**width/height report the track header, not the decoded
image** (320×240 header over 64×48 frames; 0×0 with no header
while frames decode); **a future first frame displays at
position 0 and an inter-first file constructs Ok** with error
set and no image (seeking to a key frame recovers);
**invisible frames decode only when the next shown frame is
due**, and out-of-order timestamps display by file order;
**zero-duration playback never ends or loops**, looping wraps
by one modulo, `is_paused()` is true when Ended, and a tick
regression is credited on the next poll; **one-shot Opus
ignores pre-skip/gain and reports the last packet's channel
count** (stereo-then-mono returns stereo-interleaved samples
labelled mono), and an empty A_OPUS track still returns
`Some(Ok(..))` with 0 channels while `has_opus_audio()` is
false; **streaming gaps pad by allocating the whole gap** (a
packet at 10 s makes the first 240 ms `take_audio` count
476,160 silence frames — no timestamp cap); **corrupt Opus
framing resumes on the next `take_audio`** with `audio_error`
retained after later clean packets, and the underrun counter
was never observed to move (short takes end at EOF, unpadded);
**Vorbis streaming consumes the packet at the position as
warmup and never flushes the tail** (48 kHz fixture: one-shot
1,280 samples, streaming 1,248), and a bad Vorbis
CodecPrivate still reports `has_vorbis_audio()` true while
streaming returns empty with the error named; muted/NaN
volume submit counted silence, an over-buffered sink holds
but stale audio is still dropped first, and `controls_hit`
with a NaN box returns PlayPause. Fixing any of this is a
LenaOS source change for Jeff to commission; the translation
is verbatim.

The player is a pure state machine over (file bytes, demuxed
frame index, tick clock): VP8 key/inter/invisible frames
decoded in stream order through a stateful decoder, exact
seek by re-decoding from the key frame at or before the
target, play/pause/toggle/poll/loop, Opus head/inventory and
one-shot PCM (CELT/SILK/hybrid, DTX counted), Vorbis one-shot
PCM at native rate, and the streaming A/V-sync path
(`take_audio`: media-timeline stereo i16 at 48 kHz, 240 ms
target / 400 ms hold / 120 ms drop-late, OpusHead pre-skip
and gain, decoder warmup on seek, LBRR FEC recovery, PLC/DTX
concealment, Vorbis resampled to 48 kHz, counted silence so
the timeline never slips, `audio_generation` flush
signalling), plus native-controls hit geometry. No H.264
anywhere: royalty-free VP8 first.

Browser tranche 4c slice 9 (20 Dec 2026), video.rs alone,
completing tranche 4c. A Rattle userspace library for LenaOS
in userspace within Unix/Linux (Hurd-style); no syscalls, no
I/O.

## Provenance

- Source: `kernel/src/common/browser/video.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,417 lines, md5 `82ce58ad6421428e928aa984e81fa3d2`
  (inventory figure 1,417 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,351 of
  the 1,362 body lines (56–1417) are byte-verbatim in
  `src/lib.rt`, the other 11 documented non-verbatim
  (8 D1, 2 D2, 1 D4). The module doc (1–54) is summarised in
  the header.
- Deviations: D1 `alloc::` → `std::` on eight lines (Arc/Vec
  imports, two status-line return types, three `format!`
  calls, one `String::new()`). D2 `super::image` and
  `super::{opus, opus_celt_synth, opus_hybrid, vorbis, vp8,
  webm}` → `crate::` spellings on the two import lines; all
  seven are real sibling components, nothing stubbed. D4 an
  `ensures` on `seek_fraction` (result in 0.0..=1.0) plus
  `#[total]`. (D3/D5/D6 unused: no stub is carried — this
  slice completes tranche 4c.)

## Limits and bugs preserved (honest list)

- Track-header dimensions, future/inter first frame,
  invisible-frame timing, file-order display (see headline).
- Zero-duration never ends; loop single modulo; tick
  regression credited; `is_paused()` true when Ended.
- One-shot Opus pre-skip/gain ignored, last-packet channels,
  empty-track `Some(Ok)` with 0 channels.
- Uncapped gap silence allocation; corrupt-framing resume
  with retained error; underrun counter unobserved.
- Vorbis warmup packet consumed, flush tail missing
  streaming, bad CodecPrivate still `has_vorbis_audio()`.
- No sibling header/README/test recipe named video as a
  later file, so no sibling files changed in this slice.

## Files

- `src/lib.rt` — the translation (1,531 lines).
- `tests/differential.rs` — 53 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
