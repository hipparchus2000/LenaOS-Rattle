# bundle2-music — voice music library, matching and playback queue

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **24/24 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-music`): 1 clause,
0 errors/warnings — contract lint only, not proof.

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
`{ result <= 1000 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- match_score returns 850 for any substring containment either way, so a one-letter query contained in a title scores 850; edit_distance gives up (MAX/2) over 64 chars, which then saturates edit_score to 0.
- parse_voice lowercases for matching but slices the original by byte length: non-ASCII text whose lowercase changes byte length can mis-slice/panic at a non-char-boundary (orig_rest indexing).
- parse_id3 frame_size is trusted to advance pos even when body_end was clamped to the tag end, so a truncated final frame ends parsing; duplicate frames overwrite earlier ones.
- scan caps at 2000 tracks mid-directory (return, not break) and playlist name is the segment before the last dot only (rsplit('.').nth(1)), so 'my.list.m3u' is named 'list'.
- Playback is blocking whole-track; stop clears the queue but a playing track finishes (stated in the stop message).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 24 checks, strip recipe in header.
