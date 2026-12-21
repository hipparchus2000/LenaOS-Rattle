# mp3 — MPEG Layer III decoder

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 15/15 passed
20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`, on
hand-built zeroed and bit-crafted frames (every sample rate and
bitrate in both tables, ID3v2/Xing/Info/VBRI fixtures, crafted
side-info granules with exact PCM sums, reservoir fixtures).
The preflight checker (`tools/preflight/preflight.py mp3`)
passes clean for this component (1 clause, 0 errors/warnings) —
a contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding
pins below; it proves nothing about the Rattle contracts.

**Headline findings: format is fixed by the first frame, and
probe and decode can disagree.** Probe reports the first
header's rate/channels even when that frame is a skipped
Xing/Info frame (Xing stereo + mono audio probes as 2 channels,
decodes as 1), while the Decoder fixes rate/channels at the
first decoded frame and maps every later frame onto them (mono
then stereo drops the right channel, stereo then mono duplicates
mono, an MPEG-2 frame after MPEG-1 yields 576-sample frames
still labelled with the MPEG-1 rate). Probe duration likewise
uses the first header's samples/rate for every frame, and its
average bitrate is the plain per-frame mean, integer-truncated
(128+40+40 kbps probes as 69), not byte- or time-weighted;
duration truncates too (one 1152-sample 44.1 kHz frame is
26 ms). Also pinned: the confirming-sync check rejects a
genuine first frame when junk follows it instead of the next
header (frame + junk + frame probes and decodes as one frame —
the second; two frames then junk then a frame keeps all three);
info frames are excluded from counts/output but their main data
still feeds the bit reservoir; a reservoir back-pointer reaching
before the stream start yields a whole silent frame; reserved
Huffman tables 4/14 decode exactly as table 0; CRC is never
validated and the private/copyright/original/emphasis bits are
ignored; an ID3v2 tag whose declared size runs past EOF is
ignored and scanning falls back to byte 0. Fixing any of this is
a LenaOS source change for Jeff to commission; the translation
is verbatim.

MPEG-1/2/2.5 Layer III decoding — CBR/VBR, mono/stereo/dual/
joint stereo (MS + intensity, MPEG-1 and LSF forms),
long/short/mixed/start/stop blocks, scfsi, the bit reservoir —
with ID3v2 skipping, Xing/Info and VBRI info-frame skipping,
resynchronisation over junk, `probe`/`decode` plus the streaming
`Decoder` iterator, and self-contained polynomial sin/cos and
Newton pow helpers. Layers I/II, free-format bitrate and CRC
validation are not supported (source-documented).

Tranche 4d slice 3 (20 Dec 2026), mp3.rs alone whole as its own
component — tranche 4d (other pure engines), after
sbc/pcm/hid-report and bidi/tts. A Rattle userspace library for
LenaOS in userspace within Unix/Linux (Hurd-style); no syscalls,
no I/O.

## Provenance

- Source: `kernel/src/common/drivers/audio/mp3.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,705 lines, md5 `aca0e14ce613e13ed18e033d52080bdd`
  (inventory figure 1,705 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,674 of
  the 1,678 body lines (28–1,705) are byte-verbatim in
  `src/lib.rt`, the other 4 documented non-verbatim
  (3 D1, 1 D4). The module doc (1–26) is summarised in
  the header.
- Deviations: D1 `alloc::` → `std::` on the Vec import and the
  one `alloc::vec!` site, and `extern crate alloc;`
  dropped/replaced by a comment. D4 an `ensures` on
  `skip_id3v2` (empty input skips 0 bytes) plus `#[total]`.
  (D2/D3/D5/D6 unused: the file imports only alloc — no boundary
  or host edge, nothing stubbed or duplicated, everything public
  is already pub.)

## Limits and bugs preserved (honest list)

- First-frame format lock and the probe/decode format
  disagreement (see headline); truncated mean bitrate/duration.
- Confirming-sync rejection of a genuine first frame followed
  by junk; truncated tail silently dropped.
- Info-frame main data feeds the reservoir; over-reaching
  back-pointer is a silent frame, not an error; corrupt
  Huffman/side-info decodes as loud clipped garbage.
- Reserved Huffman tables 4/14 as table 0; CRC never validated;
  oversized ID3v2 falls back to scanning from byte 0.
- Deterministic output; zeroed frames are exact silence at the
  right lengths; garbage input does not panic in the vectors.

## Files

- `src/lib.rt` — the translation (1,801 lines).
- `tests/differential.rs` — 15 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.

## Round 33 prep (21 Dec 2026)

Prepared for proof (not yet proved; proved count stays
80/124 until the VM run). Differential 23/23 with
overflow-checks on (was 15), preflight 5 clauses clean,
new `specs/Lib.antt` float vocabulary with bounded
ensures on sin_f32/pow43 via bound_f32. LenaOS host
regression `tests/rattle_round33_mp3_host_test.rs` 11/11
(8/11 fail against pre-fix mp3.rs).

Bugs fixed both sides: probe format from first audio
frame (was skipped Xing frame's), per-frame duration +
byte-weighted rounded average bitrate (was first-header
pricing + per-frame mean), oversized ID3v2 claims the
file (was scan tag payload from byte 0), trailing ID3v1
stripped (was syncs in tag text counted as frames),
part2_3_length past available main data is a silent
granule (was invented zero bits as loud audio), Decoder
believes after an info frame like probe, info frames
prune the reservoir, main-data clone capped at 2112
bytes, duration_ms saturates. Proof-shaping guards:
sin_f32/pow43 finite-input guards (inf looped forever),
BitReader::bits cap 32, sfb_starts saturating, huff
-e widened, synth_d clamp, requantise q clamp, stereo
shift guard, reservoir-base guard.

Limits kept pinned: first-frame format lock for later
frames, confirming-sync rejection, info-frame main data
feeds reservoir, reserved Huffman tables 4/14 as table
0, CRC/private/emphasis ignored (CRC validation source-
documented unsupported), decode() output unbounded
(streaming Decoder is the bounded path). Float DSP
(NotNan goals) is the proof risk, as with dequant/
transformer/matmul.

## Round 33 proof-goal fix (21 Dec 2026)

From the VM log `mp3-r33.log` (22 functions with
open goals, ~150 goals): goal-shape rewrite both
sides (LenaOS `mp3.rs` synced identical body),
no clause weakened — the five existing clauses
stand and six literal bound ensures were added
(channels/granules 1..2, samples <= 1152,
side_info_len <= 32, sr_class <= 7, cos_f32 in
[-2, 2] like sin_f32). Saturating positions/
counters and get() slices in probe/find_frame/
next_frame/prune (no loop invariant needed);
counted range-reduction/scaling loops with
literal guards and bounded lets in sin_f32/
pow43, guarded cos_f32 shift; bounded DSP
helpers bound_big/mul_big/add_big/sub_big
(clamp 1e18, NaN to 0 — real requantised values
<= ~2e8, synthesis sums <= ~1e13, so never fires
on a decodable stream) through requantise/
stereo/alias/IMDCT/synthesis; IEEE-bits
trunc_i64 and 12-bit-split u32_to_f32/i32_to_f32/
usize_to_f32 for synth_d/build_imdct/requantise/
float_to_i16 casts; bits() capped at 31 bits and
i32::MAX so every cast is in range; min()-capped
indices/casts and saturating gain/region maths
in side-info/scalefactors/Huffman/line-map;
table-form illegal intensity position.
Behaviour changes only outside decodable ranges:
cos_f32 returns 0 for |x| > 102 (callers < 7),
pow2_quarter factor saturates at 1e18 in
requantise (real q <= 45), DSP magnitudes
saturate at 1e18 instead of inf/NaN propagation,
probe average saturates instead of wrapping.
Differential 25/25 (extreme-gain determinism and
500-frame probe pins added), LenaOS host
regression 13/13, preflight PASS 11 clauses.
Expected next VM round: the 22 error functions
addressed at every listed goal site; residual
risk is tactic reach on the new ensures and
counted-loop preserved goals, not open goal
shapes.

## Round 33 iteration 3 (21 Dec 2026)

From `mp3-r33b.log`: down to 4 functions / 5 goals,
all addressed both sides (LenaOS `mp3.rs` synced
identical body), no clause changed. sin_f32
`not_nan_div-ratio` and pow43 `not_nan_div-q`: the
numerator bound was stated before the loop and the
denominator bound inside it, and grind did not
combine stale and fresh branch facts (sin's
numerator was also a negation with no bound of its
own) — extracted `div_small(num, den)` in the
ai-knowledge `idf_ratio` shape (entry guard
num in [0, 16], den in [0.25, 256], goal alone in
a small context; guard never fires at either call
site), sin's sign factored out as
`-div_small(x2, denom)`, bit-identical to
`(-x2) / denom`. read_huffman `cast-v`: array
iterator gives only v < 2^32, so `v.min(15) as i32`
inside the loop (identity, both elements <= 15);
`cast-v-then-pos-part_end`: count1 `b` was i32 and
`min(31)` states no lower bound, replaced
`(0..4).rev()` + cast with literal `[3u32, 2, 1, 0]`
shifts. imdct_and_synth `in_bounds-sb_samples-2`:
`step_by`'s next_gives does not unfold, replaced
with a while loop whose test states i < 18
directly (same odd indices 1..17, saturating step).
Differential 25/25 overflow-checks on, LenaOS host
regression 13/13, preflight PASS 11 clauses.
Residual risk: grind reach on `div_small`'s own
NotNan goal (mitigated by the proved idf_ratio /
ratio / capped_div precedents); the other three
goal shapes are removed, not re-stated.
