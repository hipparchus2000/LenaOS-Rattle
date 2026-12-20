# revocation — TLS revocation: CRL/OCSP verification and fetching

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **37/37 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py revocation`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Source: `kernel/src/common/platform/revocation.rs`, 850 lines, md5
`f189396e5c659458e41da8ca52d055d3`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Translated file
`src/lib.rt` is 1271 lines including header and the appended
host boundary block. Whole file mostly verbatim; deviations
D1 alloc::/core:: -> std::, D2 crate::/super::/spin edges ->
explicit `host` boundary block (real SHA-256/SHA-1/
ChaCha20-Poly1305/in-memory case-insensitive FS where
semantics matter, recording stubs elsewhere), D3 one
single-line ensures clause, D4 findings pinned not fixed.
No unsafe in source; none added.

## Findings pinned, not fixed

- parse_time does not range-check hour/minute/second or day-of-month validity (31 Feb, 25:99:99 accepted and normalised); fractional seconds and timezone offsets are ignored rather than rejected; GeneralizedTime without seconds defaults to 0.
- CRL: the inner TBS signature algorithm is not compared with the outer one; version value is unchecked; extensions are ignored wholesale, so a delta CRL or issuing-distribution-point-scoped CRL is treated as a full CRL; entry revocation dates/reasons are not parsed. crl_status has no thisUpdate future check, and with now=None a stale CRL is accepted.
- OCSP: trailing data after the top-level response / response bytes / basic response is not rejected; producedAt is not validated; nonce and singleExtensions are ignored (replay within the freshness window is accepted, documented in request builder); responder certs that fail to parse are silently skipped.
- Delegated-responder path prints a debug line with cert details on every attempt; when now=None the responder validity window is not checked.
- check_fetched tries only the first OCSP and first CRL URI and soft-fails to Unknown (documented policy); http_fetch enforces the size cap only after the full body is downloaded, and bringing the network up can install a static QEMU user-net config as a side effect.
- hex_decode (selftest fixtures) silently maps invalid hex to 0 and drops a trailing odd nibble.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 37 checks, strip recipe in header.
