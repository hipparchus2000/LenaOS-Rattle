# bundle2-vnc — VNC/RFB remote desktop over VeNCrypt/TLS

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **22/22 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-vnc`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/vnc.rs`, 1835 lines, md5
`b3b7205179e6cdeba573cdf545dac2b3`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result.bpp == 32 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Source convert_pixels fast path is an unsafe raw-parts slice reinterpretation cfg-gated to little-endian; translation replaces it with a safe to_le_bytes loop (D2, byte-identical on LE).
- Encrypted-only by design: plain RFB None/VNC-auth types are never offered; X509None (no password) only when explicitly enabled with no password set, and a set password cannot be bypassed via None. Auth failures lock out 30s after 3 fails (constants in file).
- DES challenge-response inside TLS is the RFB password leg: password is truncated/padded to 8 bytes with bit-reversed key bytes (vnc_key), so passwords differing after byte 8 are equivalent.
- TLS private key is persisted in /VNC.TXT config (hex) — same trust level as the boot disk, no whole-disk encryption.
- Clipboard is shared both ways with the viewer (cut text capped 60000 bytes); a connected viewer can read/write the LenaOS clipboard.
- Framebuffer updates are tile-based (64px) with a 100ms minimum update interval; MAX_CONNS=4 but a non-shared session kicks the previous viewer.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 22 checks, strip recipe in header.
