# opus — Opus packet layer (RFC 6716 §3, RFC 7845 OpusHead)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 29/29
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`.
That proves the translated bodies behave as the vectors
expect — including the finding pins below; it proves
nothing about the Rattle contracts.

**Headline finding: a code 3 packet with frame count
49..=63 panics instead of returning an error.** The 6-bit
count field allows up to 63, but `frames`/`sizes` hold 48
entries and the 120 ms duration check runs after the frame
loop — so a malformed packet whose payload divides (CBR)
or whose VBR sizes parse far enough indexes out of bounds
and panics the decoder. Count 48 at 2.5 ms is exactly
120 ms and parses fine. Also pinned: `config_info(>31)`
panics (unreachable via TOC, exposed by the test widening);
OpusHead accepts trailing bytes, minor versions 1..=15,
duplicate mapping entries and stream counts above the
channel count; zero-length frames parse everywhere the
framing allows; `decode_packet` always errors (the source's
honest naming of the stateful decoder). Fixing any of this
is a LenaOS source change for Jeff to commission; the
translation is verbatim.

This is the packet layer: TOC decode (configuration →
mode/bandwidth/frame duration, stereo flag, packing code),
frame splitting for codes 0–3 (CBR/VBR/padding, frame
≤ 1275 bytes, packet ≤ 120 ms), `OpusHead` identification
header (mapping families 0/1), exact 48 kHz durations, and
`OpusInventory` track totals. Frame payloads are located
by `(start, len)`, not copied and not entropy-decoded here;
self-delimited (Ogg) packets are not parsed, as in the
source.

Browser tranche 4c slice 1 (20 Dec 2026). A Rattle
userspace library for LenaOS in userspace within Unix/Linux
(Hurd-style); no syscalls, no I/O, no dependencies.

## Provenance

- Source: `kernel/src/common/browser/opus.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  513 lines, md5 `5ab1e0286a987536e16b4613853bc4fb`
  (inventory figure 513 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 436 of
  the 440 body lines (74–513) are byte-verbatim in
  `src/lib.rt`, the other 4 documented non-verbatim
  (2 D4 contract-clause signature lines, 2 D6 widenings).
  The module doc (1–73) is summarised in the header.
- Deviations: D4 two ensures clauses (`audio_hz` bounds,
  `total_samples` product) + 2 `#[total]`; RFC conformance
  is **not** claimed in contracts. D6 widenings:
  `config_info`, `read_frame_size`. (D1/D2/D3/D5 unused;
  `decode_packet` naming the stateful entry point is source
  behaviour, not a translation stub.)

## Limits and bugs preserved (honest list)

- Code 3 count 49..=63 panic (see headline) — the one
  malformed-input path in this file that does not return
  an error.
- OpusHead leniency (trailing bytes, duplicates, excess
  streams, minor versions) and zero-length frames, as
  pinned. Mapping families above 1 are rejected by name.
- No PCM decode here by design; `decode_packet` validates
  framing then names `OpusPcmDecoder`.

## Files

- `src/lib.rt` — the translation (527 lines).
- `tests/differential.rs` — 29 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.

## Round 16 (21 Dec 2026, VM proved)

Proved exit 0 (`//opus/proved:opus`). Real bugs fixed:
code-3 frame count 49..=63 now errors ("frame count over
48") instead of panicking on the 48-entry arrays (CBR+VBR);
`config_info(config>31)` clamps instead of panicking.
Clause fixes: `∧`→`×`; total_samples ensures was misplaced
on frame_bytes (slice result) — moved, as a saturating-mul
bound `result ≤ samples_per_frame * frame_count`;
frame_bytes gains `length (result.now) ≤ length packet`.
Counted padding/VBR/CBR loops, saturating pos/padding/used
and inventory counters, frame_count clamped to 48 in
frame_bytes/feed (pub field). Differential 29/29; panic
pins inverted to error pins.
