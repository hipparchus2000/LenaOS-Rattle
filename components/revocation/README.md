# revocation — TLS revocation: CRL/OCSP verification and fetching

**PROVED — round 31, 21 Dec 2026.** `bazel build
//revocation/proved:revocation` succeeded on the VM
(attempts: baseline 17 errors → 2 → 0). Differential
tests against contract-stripped Rust: **77/77 passed**
(was 37/37). Preflight: 12 clauses, 0 errors/warnings.
LenaOS host regression test
`tests/rattle_round31_revocation_host_test.rs`:
**152/152** (pre-fix: 52 failures + overflow panic at
`now = u64::MAX`, verified before fixing).

Source: `kernel/src/common/platform/revocation.rs`
(now 1151 lines). Translated `src/lib.rt` is 1480 lines
including header and the trimmed host boundary block
(real SHA-1/SHA-256; unused ChaCha20-Poly1305/ECDsa/RNG
host code removed — dead code, not semantics).
Deviations: D1 alloc::/core:: -> std::, D2 crate::/
super:: edges -> explicit `host` boundary block,
D3 ensures/requires clauses (Der reader, der_len/
der_tlv, `build_ocsp_request` length > 40 — the
original clause, never weakened), D4 proof-shape
wrapping/saturating arithmetic, identical in range.

## Round 31 security fixes (mirrored LenaOS + Rattle)

Already fixed in LenaOS before this round, ported back
to the stale Rattle copy: strict `parse_time` (exact
length, Z only, real calendar dates incl. leap years,
hour/min/sec ranges, no fractional/offset, no
pre-1970) and CRL TBS/outer signature-algorithm match.

New in both:

- CRL: version must be absent/0/1; extensions require
  v2; delta-CRL (2.5.29.27), issuing-distribution-point
  (.28) and freshest-CRL (.46) extensions refused, so a
  delta/scoped CRL is never read as a full CRL; unknown
  critical extensions refused; entry certIssuer (.29,
  indirect CRL) refused; entry revocationDate required
  and validated; empty entry serials, duplicate/
  misplaced nextUpdate/revokedCertificates/extensions,
  unknown TBS fields and trailing data refused;
  nextUpdate < thisUpdate refused.
- `crl_status`: thisUpdate-in-the-future refused (1h
  skew, as OCSP).
- OCSP: trailing data refused at every level (top,
  responseBytes, basic response, responseData,
  singleResponse, CertID, hash algorithm, responderID,
  nextUpdate); producedAt validated and not future;
  certStatus payloads validated (good/unknown empty,
  revokedInfo revocationTime required); empty CertID
  serial refused; nextUpdate < thisUpdate refused;
  response/single extensions checked (unknown critical
  refused; nonce extension not honoured — none sent);
  delegated-responder debug print removed.
- Freshness arithmetic saturating: `now = u64::MAX`
  panicked pre-fix (overflow-checks on).
- DER lengths correct and minimal at/above 64 KiB in
  `name_tlv`/`der_len` (truncated pre-fix); DER reader
  refuses non-minimal length encodings.
- `hex_decode` (selftest fixtures) fail-closed: invalid
  or odd-length hex decodes to nothing instead of
  zero-filled bytes.

## Findings remaining, documented not changed

- Documented soft-fail policy unchanged: `check_fetched`
  tries only the first OCSP and first CRL URI and
  soft-fails to Unknown; fetched-response failure is
  not fatal (attacker who can block the fetch can
  already force that outcome).
- With `now = None` no freshness verdict is possible
  (stale CRL/OCSP accepted, delegated-responder
  validity window unchecked) — caller must supply a
  clock for freshness; same on both sides.
- `http_fetch` enforces the size cap after download
  (host HTTP API has no streaming cap here) and can
  install the static QEMU user-net config as a side
  effect when bringing the network up.
- Embedded responder certs that fail to parse are
  skipped (fail-closed overall: delegation then cannot
  verify); OCSP replay within the freshness window is
  accepted (no nonce sent, documented in the request
  builder).
- CRL without nextUpdate has no age cap (OCSP caps at
  7 days); a future-dated CRL is now refused, a stale
  one without nextUpdate is not — policy call for Jeff
  if he wants the OCSP-style cap mirrored.

## Files
- `src/lib.rt` — translation (proved).
- `tests/differential.rs` — 77 checks, strip recipe in header.
- `proofs/Lib.antt` — default tactic only; no invariants needed.
