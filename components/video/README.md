# video — <video> playback player (WebM/VP8 + Opus/Vorbis sync)

**UNVERIFIED — not compiled or proved with Rattle yet.**
Round 36 (21 Dec 2026): NOT yet proved — r36l log
1 error (`impl-VideoPlayer-take_audio` goals)
addressed locally, awaiting proved build. The 6
goals: `overflow_sub-dropped_frames` (pos_sample −
audio_cursor), `overflow_sub-adv` (cursor −
queue_start), `overflow_sub-avail` (queue_end −
cursor), `not_nan_mul-gain` (clamp01(volume) ×
audio_gain), `overflow_add-s` (base + c),
`not_nan_mul-s` (sample × gain). Reachable state
never overflows or makes NaN there (cursor/
queue_start ≥ 0 by construction — reset from
ms_to_sample, then saturating_add of non-negative
takes; audio_gain is exp2 of a bounded OpusHead
dB value, clamp01 finite), but the tactic sees
only i64/f32 field ranges, over which the old
forms do overflow (probe: panic under
overflow-checks at MAX−MIN / MIN−MAX / MAX+1) and
make NaN (0×inf, 1×NaN, inf×0, NaN×1). Shaping,
identity on reachable values, mirrored in LenaOS
video.rs: the three subtractions and the sample
index saturate (at saturation get() misses to
silence instead of wrapping to sample 0); both
products go through new `fmul_or_zero` — exact
IEEE product except NaN → 0 (finite operands
multiply under a literal ±f32::MAX guard so the
tactic sees finiteness; inf×non-zero keeps its
sign). fmul was not usable: it maps a NaN operand
to its bound, turning NaN PCM/gain into loud
negative audio instead of the pinned silence.
Bit-identical to the old product whenever that is
not NaN (500k seeded f32 bit patterns + specials,
composed gain→sample exact downstream), so i16
output is unchanged for every input. Boundary
(OpusHead gain_q8 i16::MIN/−256/−1/0/1/256/MAX ×
volume NaN/−inf/−1/0/inf/2/subnormal, muted;
drop-late 119/120/121 ms; sink 11519/11520/11521/
19200/19201) + 32 seeded volume/gain vs the clamp
oracle. Differential 68/68 (was 65), LenaOS host
rattle_round36 16/16 (was 13), round-33 host
still 7/7, preflight PASS 17 clauses 0/0, no
clause weakened. Earlier r36k log 2 errors
addressed locally:
ms_to_sample ensures `0 ≤ result` on an i64 result
typed the literal ℕ against ℤ, so (graphics
integer_sqrt pattern) it now returns u64 clamped
to i64::MAX with ensures `result ≤ 9223372036854775807`
— the bound remains, strengthened with the upper
bound that makes both callers' `as i64` cast back
to the signed timeline exact; clamping at
i64::MAX (not u64::MAX) keeps every value
identical to the old i64 saturating_mul,
saturation included. Boundary (T = i64::MAX/48,
T±1/T+2, i64::MAX-1 via poll-drop dropped_frames,
seek to i64::MAX) + 32 seeded positions exact vs
the old-formula oracle, differential and host.
Earlier r36i log 12 errors addressed locally: the
2 `<=` scope errors were that same ensures
(`0 <= result` → `0 ≤ result`); the 10
tactic-goal functions (vorbis_to_stereo48,
vorbis_ensure_until, audio_plc_stereo,
audio_ensure_until, keyframe_at_or_before_index,
decode_frame, show_frame_at, poll, controls_hit,
seek_fraction) are shaped with bounded float
helpers (bound_f32/fadd/fsub/fmul/fdiv/bound_f64/
dadd/dsub/usize_f64/u64_f32_small/i64_f64_small/
f64_to_f32_big/trunc_i64_f64/frame_at, opus-hybrid
round-36 pattern, specs fin_2pow100/fin16777216/
fin_2pow40 in specs/Lib.antt), saturating timeline
subtractions and FEC/PLC indices, PLC channel
normalisation to the decoder's 1..=2 stride,
keyframe/decode/show index guards (get() instead
of frames[i]), poll tick range-check before the
i64 cast, and clamp01 #[total] so seek_fraction's
#[total] discharges. No clause weakened (17
clauses, preflight PASS 0 errors/warnings).
Real bugs, verified pre-fix by probe (new checks
failed 3/5, 60/63) and fixed both sides (GUID
60a11320-94d2-55df-8254-3f4bed46a428):
- **Crafted TimestampScale timeline wrap**: scale
  u64::MAX with a negative block timestamp drove
  the Opus gap subtraction past i64::MIN; it
  wrapped to a huge positive gap and PLC-concealed
  the 480,000-frame cap for a packet in the past.
  Timeline subtractions now saturate.
- **Infinite controls click sought to 0**:
  controls_hit(inf, h, inf, y) returned Seek(0)
  through inf/inf; bounded fsub/fdiv make it None.
  The NaN-box PlayPause finding pin is kept.
- **seek_fraction inexact casts**: both sides now
  shift below 2^24 before the f32 casts (ratio
  error under 2^-23 relative; truncation never
  rounds a before-end position to 1).
Differential then 65/65 (was 63), LenaOS host regression
tests/rattle_round36_video_host_test.rs then 13/13 (was 11) and
the round-33 host test still 7/7. Overflow-checks
still cannot be used (vp8 sibling, below).
Round 33 local prep (21 Dec 2026) for a proved attempt;
never present this slice as verified. Dependencies
image/vp8 (image-merged), vorbis and opus-hybrid
(opus-celt-merged chain) are themselves unproved, so
video cannot prove until that chain does, however
clean its own body is.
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

## Round 33 prep (21 Dec 2026)

Counted loops (packet scans, ensure-until bounded by
retained packets, resampler bounded by rate, counted
pad/keyframe scan), saturating counters/arithmetic
throughout, IEEE-bits trunc_i64 for the i16 sample
conversion, clamp01 (NaN -> 0), ensures on
ms_to_sample/clamp01/seek_fraction (3 clauses,
preflight PASS 0 errors/warnings). Differential
58/58 (was 53; Jeff boundary + seeded-random +
type-extreme checks added), LenaOS host regression
tests/rattle_round33_video_host_test.rs 7/7. The
differential strip recipe was refreshed for the
merged siblings (image-merged/opus-celt-merged alias
modules, sibling paths rewritten to crate::).
Overflow-checks cannot be used for the differential:
the vp8 sibling loop filter overflows on the fixture
key frame ((k-4) as usize * stride) — pre-existing,
outside this slice.

Real bugs, verified pre-fix by probe (7/7 new checks
failed, 51/58) and fixed both sides (GUID
60a11320-94d2-55df-8254-3f4bed46a428):
- **Far/late audio gap allocated whole**: first
  240 ms take counted/allocated 476,160 silence
  frames for a packet at 10 s (crafted timestamps
  unbounded, incl. PLC runs). Now pads/conceals
  only to the target and does not consume the
  packet until playback reaches it; PLC capped
  at 10 s defensively.
- **Crafted Duration**: demuxer saturates to
  u64::MAX, `as i64` = -1, so seek clamped to 0
  and playback never ended; position/sample
  multiplication overflowed. Duration clamped to
  i64::MAX, ms->sample saturating.
- **Sink count wrap**: `sink_buffered_frames as
  i64` wrapped huge counts negative, submitting
  instead of holding. Compared in usize.
- **Vorbis rate explosion**: CodecPrivate rate
  1 Hz made the resampler emit 48,000 frames per
  input frame. Streaming rates outside
  4 kHz..=384 kHz are named and silent (one-shot
  native-rate decode unaffected) — policy for
  Jeff to revisit if sub-4 kHz streams matter.
- **Seek(NaN)**: controls_hit with an infinite
  box returned a NaN fraction outside 0..=1.

Findings still pinned, not fixed: track-header
dimensions, future/inter first frame, invisible
timing, file-order display, zero-duration never
ends, loop single modulo, tick regression credit,
one-shot Opus pre-skip/gain/channels, empty-track
Some(Ok), corrupt-framing resume with retained
error, Vorbis warmup/flush-tail/bad-private
has_vorbis_audio, NaN box PlayPause.

## Files

- `src/lib.rt` — the translation (round 36 shaping).
- `tests/differential.rs` — 68 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
