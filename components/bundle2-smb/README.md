# bundle2-smb — SMB2/3 file share server

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **21/21 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-smb`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/smb.rs`, 1455 lines, md5
`fcb0e52baf96a156dc95759408235169`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result.session_id == 0 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Guest session, no signing/encryption (capabilities=0), dialect capped at 3.0.2 (3.1.1 declined): trusted-LAN only, stated in the header. Read-only is the default; writable must be explicit.
- Open files are buffered whole in RAM (16 MiB cap) and written through on WRITE/CLOSE; two clients editing one file have no coherence or locking beyond that.
- resolve_path confinement is lexical: .. and colon/drive segments are rejected, absolute paths are rebased under the share root (\secret -> /SHARE/secret), but a symlink-like alias on the boot disk (if the FS ever grows one) is not resolved here.
- Header flags/tree_id/session_id fields are parsed but never read (compiler warning): requests are not checked against the session/tree they claim.
- Wall-clock fallback is a fixed 2026-01-01 when no clock is set, so file timestamps can go backwards across boots.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 21 checks, strip recipe in header.
