# bundle2-wallpaper — wallpaper presets, custom image and dock icon theme

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **29/29 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-wallpaper`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/wallpaper.rs`, 454 lines, md5
`f1ce51cdadaa93cf0f17fd3c5acecc53`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result / 16777216 == 255 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Unknown preset names fall through to the dusk gradient in preset_pixel; set_preset and init both validate against PRESETS (init falls back to coastal), so dusk-by-typo is only reachable by calling preset_pixel directly.
- Render cache is keyed only by screen size; correctness relies on every choice change (set_preset/set_off/set_file/init) clearing it — a same-size file replaced on disk under a File choice keeps serving the cached scale until choice/resize changes.
- Custom image is cover-cropped/bilinear-scaled once and cached at screen size; an unreadable file at draw time falls back to the coastal preset with a log line per cache-build attempt.
- Wallpaper and icon theme share /BUNDLE2.TXT with touch calibration; kv_set rewrites the whole file preserving other keys.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 29 checks, strip recipe in header.
