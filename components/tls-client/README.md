# tls-client — TLS 1.3 client, record layer, stream

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **44/44 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py tls-client`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice E (20 Dec 2026). Source: `kernel/src/common/tls/mod.rs`,
1,373 lines, md5 `0d3758ffefbdbfce2c1f25c4ee38d0af`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
1,336 of 1,373 lines byte-verbatim; deviations D1 alloc/core→std,
D2 crate edges→host boundaries, D3 appended host block, D4 ensures
on `u24_len`. Siblings `roots`/`server` are placeholder modules
(server converted separately as tls-server), `x509` is a boundary,
`test_ca` cfg lines carried verbatim (off by default).

The host crypto stubs are consistent deterministic transforms,
**not** the real algorithms (those live in sha256/hkdf/
chacha20-poly1305/x25519/rng components). The differential test
scripts a peer with the same stub edges and runs the full
handshake (ClientHello, ServerHello, CCS skip, encrypted
EE/Certificate/CertificateVerify/Finished, application data,
close) plus failure paths, so the logic in this file is exercised
end to end; the cryptography itself is not re-verified here.

## Findings pinned, not fixed

- The fallback-RNG warning reads `rng::last_source()` **before**
  `generate_client_hello` fills the random, so it reports the
  previous call's source (stale; first handshake may not warn).
- ServerHello legacy version, compression byte and session-id
  echo are unchecked; duplicate extensions last-wins; trailing
  extension bytes ignored. SNI is sent even for IP literals and
  the name length truncates at `u16`.
- EncryptedExtensions contents are ignored entirely; duplicate
  Certificate/CertificateVerify messages are accepted (second
  overwrites, both enter the transcript); message order is only
  partly enforced.
- Revocation soft-fails: stapled OCSP with no issuer cert, no
  staple with no issuer, and fetched `Unknown` all proceed.
  Stapled-revoked/invalid and fetched-revoked hard-fail (pinned).
- Inner-alert `close_notify` check reads `plain[0]` (the level
  byte, 1) instead of the description byte, so a clean close
  surfaces as `AlertReceived`, not EOF; conversely a plaintext
  fatal alert in `read()` surfaces as EOF `Ok(0)`, and
  `try_read` after close errors where `read` returns `Ok(0)`.
- Socket fd is closed twice on handshake failure (stream `Drop`
  plus `connect()`'s error path; pinned).
- Legacy `connect()` returns a `TlsConnection` snapshot of a
  stream that has already been closed (drop sends close_notify),
  resets sequence numbers, copies secrets, and silently defaults
  a garbage port to 443; `split_once(':')` breaks IPv6 literals.
- Private key and traffic secrets are retained in the struct
  with no zeroisation; record sequence numbers increment even on
  MAC failure; `days_from_civil` is dead code (compiler warning).
- Module doc says ECDSA chains are rejected; the ClientHello
  signature_algorithms and CertificateVerify parsing accept
  ECDSA schemes (doc stale, by reading).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 44 checks, strip recipe in header.
