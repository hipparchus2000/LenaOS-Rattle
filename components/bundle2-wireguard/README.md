# bundle2-wireguard — WireGuard inbound VPN responder

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **24/24 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-wireguard`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/wireguard.rs`, 749 lines, md5
`1c4dec5556cf7aac19a4af3549c4e442`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result.len() >= inner.len() + 32 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- One peer, IPv4 inner packets only, no cookie replies under load (mac2 accepted as zero; handshake port rate-limited instead) — header-stated limits.
- Private key lives in /WG.TXT on the boot disk in base64 (same trust level as the disk; no whole-disk encryption).
- Roaming: endpoint updates on authenticated packets, so a peer that can authenticate from a new address moves the tunnel endpoint.
- Session established_ms is recorded but never read (compiler warning): no session age/rekey timeout is enforced in this file.
- Transport pads inner packets to a 16-byte multiple; replay window is 2048 counters (32x64 bitmap) and replay_check marks on first sight, so a packet dropped after marking cannot be retransmitted with the same counter.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 24 checks, strip recipe in header.
