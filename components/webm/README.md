# webm — WebM (EBML/Matroska subset) demuxer

Round 24 (21 Dec 2026, VM proved): PROVED --
`bazel build //webm/proved:webm` exit 0.
parse_cluster loop invariants carry tracks
length unchanged (returns clause); the two
f64 -> int cast Defined goals (sample_rate,
duration) stayed open under grind only from
their branch bounds (lemma-distance limit,
also at exact integer-max guards and unsigned
targets), so both casts are trunc_u64 IEEE-bit
shifts, exact trunc, guards tightened to the
saturation points (sr > u32::MAX, q >= 2^64).
Differential 56/56, preflight clean. No clause
weakened.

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

## Round 21 (21 Dec 2026, local, proved-log fix)

Against the round-20 proved log (2 errors). Clause fixes:
frame_bytes `length (result.now)` (result is a slice
reference), demux `∧` → `×`. Cap contracts stated on the
helpers demux's ensures rests on: parse_tracks tracks ≤ 16,
parse_block/parse_cluster frames ≤ 200000 (requires+ensures,
push sites already guard exactly those caps); keyframe loop
invariant carries the best-index bound; parse_block's frame
loop invariant carries the frames cap. CodecPrivate and
DiscardPadding reads via get() (ranges are inside data on
every reachable path; same bytes, no slice goal). No clause
weakened. Differential re-run (adapted strip): 21/21.
Preflight clean. Expected remaining: while-loop
termination/invariant goals in parse_tracks/parse_cluster/
demux (next_element advance is not yet stated as a clause),
Reader index goals (pos+width ≤ data length not stated),
lace-size arithmetic in parse_block.

## Round 22 (21 Dec 2026, local, proved-log fix)

Against the round-21 log (11 errors). Invariant names
corrected to the log's field lists (impl-Reader-a-*,
loop-_li-in_2/in_default); cap invariants added for
parse_tracks (inner loops entered below 16),
parse_cluster and demux passes (tracks ≤ 16, frames
≤ 200000 -- the requires/returns facts). Reader/vint/
block-header indexing via get() (same bytes reachable);
float() f32→f64 cast bounded with NaN/inf preserved;
sample_rate saturating cast stated with literal bounds;
signed vint accumulated in u64 with a bound guard;
duration quotient stated with literal bounds and a
hi/lo scale split (same saturating result). REAL BUG
fixed here, to merge back: EBML lace `prev = first as
i64` wrapped negative for a first lace size above
i64::MAX, so crafted deltas could resurrect a size;
prev is i128 now. No clause weakened.
Seeded/boundary differential block (seeded truncations,
keyframe ms i64 boundaries/midpoints): 39/39.
Preflight clean. Expected remaining: while-loop
advance/termination facts in next_element consumers,
lace-size arithmetic, DiscardPadding shifts.

## Round 23 (21 Dec 2026, local, proved-log fix)

Against the round-22 log (4 errors). parse_cluster
record gains the missing loop-b (DiscardPadding
bytes, frames cap). parse_block lace loops carry
pos <= end (vint readers gain the conditional
ensures pos.old <= end -> pos.new <= end) and
lace_sizes length tracking the counter; li loop
bounds corrected to 257 (256 laces plus the
EBML n_laces == 1 extra final lace -- FINDING
pinned: n_laces == 1 still reads a first size
and appends a final lace, yielding 2 frames;
merge-back candidate). Branch guards state
pos <= end / lace count before the used-sum
subtraction and frame loop. parse_tracks /
parse_block / parse_cluster gain unchanged-table
ensures (frames/tracks respectively) for the
demux loop preservation goals. sample_rate and
duration casts staged through i64/i128 with
integer clamps (direct float->int Defined goals
stayed open at the exact bounds; same saturating
results incl. NaN), duration scale/product/
quotient split into single operations with bound
guards. Seeded/boundary block (sample_rate and
duration at cast bounds + seeded in-range):
56/56. Preflight clean. Risks: unchanged-table
ensures frame reasoning, i128 cast Defined at
the 1e38 guard.
