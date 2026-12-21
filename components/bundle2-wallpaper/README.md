# bundle2-wallpaper — wallpaper presets, custom image and dock icon theme

**PROVED 21 Dec 2026 (round 25)** on the Helsinki VM:
`bazel build //bundle2-wallpaper/proved:bundle2_wallpaper`
exit 0 (log `~/bundle2-wallpaper-r25e.log` on the VM;
baseline was 17 errors). Unproved variant also builds.
Differential tests against contract-stripped Rust
(overflow-checks on): **815/815 passed 21 Dec 2026**,
including Jeff boundary (limit-1/limit/limit+1),
seeded-random and type-boundary (u32::MAX, ±inf,
NaN) checks. Preflight: 11 clauses, PASS.

Round-25 preparation: counted loops + Invariants.antt,
saturating arithmetic, float guards with specs fin_le
ensures (unit/ratio_dim/mul_unit/libm_sin/axis_pos),
bit-truncation instead of float->int casts, arithmetic
rgb packing, host block trimmed to the surface this
component uses (spin, boot-disk kv, counted bundle2 kv
helpers, VESA stub, image stub; unused net/tcp/hex/b64/
notify/music stubs removed). No clause weakened; the
original preset_pixel alpha ensures is unchanged.

Real bugs verified by reproduction before fixing
(overflow-checks stripped Rust panics): scale_cover
sw*sh and dw*dh u32 overflow at 65536x65536, draw
w*h u32 overflow. Fix: u64 area checks, each dim
capped 16384, area capped 8192x8192 pixels, empty/
false over cap; preset coordinates clamped to [0,1]
(NaN -> 0, in-domain unchanged). LenaOS merge of
these fixes is pending (see round-25 report).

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
- `tests/differential.rs` — 815 checks, strip recipe in header.
- `proofs/Invariants.antt` — counted-loop invariants.
- `specs/Lib.antt` — fin_le float contract vocabulary.
