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
