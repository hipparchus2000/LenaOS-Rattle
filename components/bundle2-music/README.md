# bundle2-music — voice music library, matching and playback queue

**Proved, round 27 (21 Dec 2026)** — VM
`bazel build //bundle2-music/proved:bundle2_music` exit 0
(`~/bundle2-music-r27b.log` on VM; first attempt 14 errors:
`ensure_scanned` needed `#[unconfined]`, overflow/in-bounds
goals in id3_text/parse_id3/edit_distance/match_score/
parse_voice/downmix/shuffle/queue_pos/host fill_bytes+
fake_hash, and fn-pointer preconditions in
best_field_matches; all fixed, no clause weakened).
Differential tests against contract-stripped Rust
(overflow-checks on): **88/88** (24 original + Jeff
boundary limit-1/limit/limit+1, seeded random 3 good/2
above/2 below, storage-type boundaries: edit-distance
cutoff 63/64/65/100/1000, track_no u32 max/max+1,
frame/ext sizes u32::MAX, play offsets 0/999/1000/1001/
u32::MAX, rate 0/u32::MAX, channels 0/1/2/3, scan depth
and 2000-track cap of 2001). Preflight
(`tools/preflight/preflight.py bundle2-music`): **PASS,
1 clause, 0 errors/warnings** — contract lint only.

Round 27 tactic: `#[unconfined]` ensure_scanned;
id3_text loop invariant `i ≤ length body.now` in
`proofs/Invariants.antt`; parse_id3 saturating
end/ext/body_end/pos adds and guarded loop condition
(`pos ≤ end && end - pos ≥ 10`, was `pos + 10 ≤ end`);
edit_distance guarded `get`/`get_mut` indexing with
saturating adds/subs; match_score saturating_mul +
`.min(1000)` clamp (ensures unchanged); parse_voice
guarded `get(..)` slicing with saturating_sub/add;
downmix `first()`/`get(1)`; shuffle saturating
denominator; best_field_matches field selector
(0 artist / 1 album) instead of a fn pointer, guarded
`tracks.get(first)`; execute saturating queue_pos
add/sub; host fill_bytes zip copy (same byte stream),
fake_hash saturating index arithmetic + mask-before-cast.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/music.rs`, 665 lines, md5
`9c90630daf9da3d9aa6d59cf5fe024bd`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result ≤ 1000 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Real bug found, reproduced before fixing

- **`match_score` overflowed on long unrelated strings**:
  edit_distance returns `usize::MAX/2` over 64 chars,
  then `dist * 700` panicked with overflow checks
  (wrapped in release, edit_score coincidentally 0).
  Reproduced stripped-Rust overflow-checks on:
  `match_score("a"*100, "b"*100)` → `attempt to multiply
  with overflow`. Fixed `dist.saturating_mul(700)`
  (score still 0), token_score likewise, result clamped
  `.min(1000)`. **Merged to LenaOS**
  `kernel/src/common/bundle2/music.rs` (GUID line
  preserved), regression test
  `tests/rattle_r27_music_host_test.rs` **31/31**,
  `cargo check -p kernel` (x86_64-unknown-none) exit 0.

## Findings still pinned, not fixed

- match_score returns 850 for any substring containment either way, so a one-letter query contained in a title scores 850; edit_distance gives up (MAX/2) over 64 chars, which then saturates edit_score to 0.
- parse_voice slices the original by the lowercased
  rest's byte length: safe as written because
  `to_ascii_lowercase` preserves byte length and
  non-ASCII bytes (verified round 27: İSTANBUL/Şarkı
  queries parse correctly) — the earlier mis-slice
  concern does not apply to the ASCII-only lowercase.
- parse_id3 frame_size is trusted to advance pos even when body_end was clamped to the tag end, so a truncated final frame ends parsing; duplicate frames overwrite earlier ones.
- scan caps at 2000 tracks mid-directory (return, not break) and playlist name is the segment before the last dot only (rsplit('.').nth(1)), so 'my.list.m3u' is named 'list'.
- Playback is blocking whole-track; stop clears the queue but a playing track finishes (stated in the stop message).

## Files
- `src/lib.rt` — translation + round 27 tactic (934 lines).
- `proofs/Invariants.antt` — id3_text loop invariant.
- `tests/differential.rs` — 88 checks, strip recipe in header.
