# bundle2-drive — Google Drive encrypted mirror

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **40/40 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-drive`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/drive.rs`, 1430 lines, md5
`3a66cbb2d500a1c7346bf9b65687f1af`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result == false }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Pre-unlock client_secret is persisted in plaintext in /DRIVE.TXT until first unlock migrates it to client_secret_enc (persist() else-branch); the header claim 'only ever persisted as ciphertext' is therefore not true before first unlock.
- api_base config override redirects OAuth/Drive endpoints to an arbitrary base (sync only warns); a non-HTTPS override would send bearer tokens/refresh grants in clear if the HTTP edge allows it.
- json_string/json_u64 find the first '"field"' occurrence anywhere, including inside a string value, and json_string rejects unknown escapes but maps lone surrogates to '?'.
- manifest_json does not escape the sha256 field (only path/remote), and manifest_lookup matches the first entry with that path.
- resume_offset accepts any '...-N' string (no 'bytes=0-' check); parse_content_range accepts end<start and total=0 without validation (callers bound-check).
- Mirror list is rebuilt from any config key starting with 'mirror', so an unrelated mirrorXYZ key becomes a mirrored path.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 40 checks, strip recipe in header.
