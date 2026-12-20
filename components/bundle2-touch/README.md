# bundle2-touch — touchscreen HID, gestures and on-screen keyboard

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **33/33 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-touch`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/touch.rs`, 698 lines, md5
`785b305015e249b7795c4874e009a14b`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result.2 == 56 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Single-touch only: multi-touch contact IDs are parsed past, first contact wins (header). No I2C/DSI panel drivers claimed.
- Calibration is swap/invert/margin only (no per-axis scale/offset fit), persisted in /BUNDLE2.TXT shared with wallpaper.
- Gesture thresholds are fixed (tap/long-press 600ms/swipe) with no per-user tuning; a slow tap becomes a right-click.
- OSK rows are fixed lower/symbol layouts; no locale layouts in this file.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 33 checks, strip recipe in header.
