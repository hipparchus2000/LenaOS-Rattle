# webm — WebM (EBML/Matroska subset) demuxer

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header; no siblings
needed): 14/14 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`, on hand-built EBML
fixtures. That proves the translated bodies behave as the
vectors expect — including the finding pins below; it proves
nothing about the Rattle contracts.

**Headline findings: truncation errors by the first missing
piece, and `frame_bytes` trusts the pub fields.** A file cut
inside the Segment reports "no Segment", never a partial
demux; caps fail closed (64 MiB / 200,000 frames / 16 tracks).
`keyframe_at_or_before` assumes frames are in timestamp order
(it stops at the first later frame), so out-of-order
invisible/altref frames can hide a later keyframe. A crafted
out-of-range `FrameRef` yields an empty slice from
`frame_bytes` (release build; the range addition wraps), not
an error — genuine demux output is always in range. Fixing
any of this is a LenaOS source change for Jeff to commission;
the translation is verbatim.

EBML header (DocType webm/matroska), Segment >
SeekHead/Info/Tracks/Cluster, SimpleBlock/Block lacing (none,
Xiph, fixed-size, EBML), unknown-size Segment/Cluster. Frames
are (timestamp_ms, keyframe, byte range into the input) — no
payload copying. VP8 video is the supported codec; VP9, AV1
and H.264 are recognised and rejected by name. The first audio
track's packets are retained as frame refs (CodecPrivate,
CodecDelay, SeekPreRoll) for the opus/vorbis components.

Browser tranche 4c slice 5 (20 Dec 2026), with opus-hybrid.
A Rattle userspace library for LenaOS in userspace within
Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/webm.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  751 lines, md5 `22356b495c2cc0feb9874191b9714960`
  (inventory figure 751 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 716 of
  the 719 body lines (33–751) are byte-verbatim in
  `src/lib.rt`, the other 3 documented non-verbatim
  (2 D1, 1 D4). The module doc (1–32) is summarised in the
  header.
- Deviations: D1 `alloc::` → `std::` on the String/Vec
  imports. D4 requires on `frame_bytes` stating the frame
  range lies inside the input. (D2/D3/D5/D6 unused: no
  cross-file dependencies and nothing stubbed — audio
  packets are handed on as frame refs.)

## Limits and bugs preserved (honest list)

- Truncation/corruption errors by first missing piece; no
  partial demux, no resync.
- `keyframe_at_or_before` timestamp-order assumption and
  `frame_bytes` pub-field trust (see headline).
- VP8 only by design; no decoding here, demux only.

## Files

- `src/lib.rt` — the translation (789 lines).
- `tests/differential.rs` — 14 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
