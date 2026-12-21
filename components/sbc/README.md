# sbc — SBC encoder for A2DP

Round 24 (21 Dec 2026, VM proved): PROVED --
`bazel build //sbc/proved:sbc` exit 0.
usize_bits dropped from unfolding lines (cannot
unfold here); drain ends with a bitcount <= 7
clamp (no-op) replacing the grind-only
preserved-2 answer/lemma (iterator bound was
dropped by only); f32 -> int casts (quantiser
q, selftest v) are trunc_i64 IEEE-bit shifts
after grind distance/step limits. Differential
20/20, selftest 10/10, preflight clean. No
clause weakened.

Round 23 (21 Dec 2026, local, from round 22 proved
log: 5 errors): selftest loop counter is
0usize.. (invariant typed it ℤ, now.i <= 2560
failed ℕ vs ℤ); allocate bitneed uses
saturating_sub (identical, never saturates;
overflow goal had element ranges out of tactic
reach); cos_approx quotient/product guarded lets
(nested NotNan t2..r); levels built exactly as
the cast rounds (2^n - 1 exact to n = 24, 2^n
from bits above) instead of the inexact u64 ->
f32 cast; drain invariant relates bitcount to
iterations left and cast-q /
loop-sb-4-preserved-2 get explicit grind only
answers with a drain arithmetic lemma. Seeded
boundary samples added; 20/20, selftest 10/10.
No clause weakened.

Round 22 (21 Dec 2026, local, from round 21 proved
log: 6 errors): allocate invariants fixed (first
bitneed loops have no count field); crc8 invariant
carries the empty-input conditional; cos_approx
polynomial decomposed into bounded lets with
NaN-catching clamps; basis and quantiser
decomposed into sanitised steps (packed values
unchanged, incl. loud/u>1 saturation); bitcount
<= 7 invariant at quantise loop heads for the
drain-init goal; selftest pushes PCM instead of
indexed assignment; explicit grind answers for
loop/cast/returns goals. Seeded boundary
differential samples added; 19/19. No clause
weakened.


Round 21 (21 Dec 2026, local, from round 20 proved log:
9 errors): allocate loop-sb-2/loop-c-2 invariants
added; crc8/cos/allocate/drain loops are 0usize..N
(ℕ counters, was ℤ vs ℕ literals); log2_ceil returns
u32 (result is never negative for v > 1; as i32 its
ensures typed ℤ vs ℕ) with the same values;
specs/Lib.antt added (fin idiom from ai-math);
cos_approx/sin_approx return 0 for NaN/inf/|x| > 405
and clamp the reduced angle to [-4,4], with
|result| <= 2 ensures; basis/analysis element guards
and accumulator clamps; scale-factor packing loop
reshaped to sb in 0..4 (sb+1 < 8 was unprovable);
quantiser n capped at 49 and sf at 15, manual q
clamp, masked bit-drain casts with bitcount <= 56
invariant; frame_length ensures <= 10000; selftest
get() indexing and phase clamp. No clause weakened.
Differential 18/18, selftest 10/10. Behaviour deltas
are all on inputs that previously produced garbage
or overflow-masked values (mono bitpool 255, huge
angles), recorded at the sites.

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 18/18 passed
20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`, on
hand-worked header/frame-length/CRC-8 vectors (CRC cross-checked
in Python), an allocation-sum sweep over bitpool 2..=53, tone and
silence encodes, and the in-guest selftest (10/10). The preflight
checker (`tools/preflight/preflight.py sbc pcm hid-report`)
passes clean for this component (1 clause, 0 errors/warnings) —
a contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding pins
below; it proves nothing about the Rattle contracts.

**Headline finding: the config is trusted, not validated, and
`blocks`/`subbands` are only half-used.** Any sample rate other
than 16000/32000/44100 encodes as 48000 in the header (22050
included); `blocks`/`subbands` feed `samples_per_frame`/
`frame_length` but the header always says 16 blocks / 8 subbands
and `encode_frame` hardcodes 128 samples, so blocks=4 or
subbands=4 panics indexing the frame buffer, blocks=32 consumes
512 interleaved samples but encodes only the first 256 into a
110-byte frame where `frame_length()` says 208, and blocks=0
panics on the empty frame. Bitpool is likewise unchecked: 0, 1,
54 and 255 all encode frames of `frame_length()` bytes (stereo),
and mono bitpool 255 allocates up to 36 bits to one subband —
past the u32 quantiser's `1<<n`, so packed values are
overflow-masked garbage in release (debug would panic on the
shift). `parse_header` checks only the sync byte and enough bytes
for the scale factors: CRC never verified, blocks/alloc bits
ignored, joint-stereo/dual-channel both report 2 channels.
Fixing any of this is a LenaOS source change for Jeff to
commission; the translation is verbatim.

The in-tree SBC encoder, mandatory A2DP subset (16/32/44.1/48
kHz, mono/stereo, 16 blocks, 8 subbands, loudness/SNR allocation,
bitpool 2..=53 by intent): 80-tap modulated pseudo-QMF analysis
filterbank fitted from a reference decoder, scale factors, spec
bit allocation, CRC-8, MSB-first quantised packing, leftover
PCM kept across calls at sample granularity, `parse_header` for
fixtures, and the in-guest selftest.

Tranche 4d slice 1 (20 Dec 2026), sbc.rs + pcm.rs + hid_report.rs
each whole as its own component — the small pure codecs/parsers
opening tranche 4d (other pure engines). A Rattle userspace
library for LenaOS in userspace within Unix/Linux (Hurd-style);
no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/platform/sbc.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  464 lines, md5 `7675d79432a523171949a2ba6138c01b`
  (inventory figure 464 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 435 of
  the 442 body lines (23–464) are byte-verbatim in
  `src/lib.rt`, the other 7 documented non-verbatim
  (5 D1, 1 D2, 1 D4). The module doc (1–21) is summarised in
  the header.
- Deviations: D1 `alloc::` → `std::` on the Vec import and the
  four `alloc::vec!` sites. D2 `use crate::println;` dropped;
  selftest `println!` is std (host logging edge, as in css).
  D4 an `ensures` on `crc8` (empty slice gives 0x0f) plus
  `#[total]`. (D3/D5/D6 unused: nothing stubbed or duplicated.)

## Limits and bugs preserved (honest list)

- Unvalidated config and half-used blocks/subbands (see
  headline); unknown rate encodes as 48 kHz; bitpool unchecked.
- `parse_header` verifies no CRC and maps joint/dual to 2
  channels; header+scale-factors alone parses.
- Leftover PCM kept at sample granularity; 72-sample history
  carries across frames, so identical chunks encode
  differently after loud audio.
- Source's own limit, carried over: fitted filterbank verified
  against ffmpeg's decoder, not yet a physical speaker.

## Files

- `src/lib.rt` — the translation (542 lines).
- `tests/differential.rs` — 18 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
