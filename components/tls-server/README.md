# tls-server — TLS 1.3 server state machine

**PROVED round 31 (21 Dec 2026): `//tls-server/proved:tls_server`
builds proved on the VM** (attempt 10; baseline 1 specs error,
then 22 → 6 → 3 → 2 → 1 → 0 goals). Census context at slice
start: 71/124 proved, so this is the 72nd, subject to parallel
slices. Differential tests: 71/71 against contract-stripped
Rust (test-side TLS 1.3 client, recipe in the test header).
LenaOS host regression: `tests/rattle_round31_tlsserver_host_test.rs`
29/29.

Poll-driven TLS 1.3 server (single suite
ChaCha20-Poly1305-SHA256, X25519, ECDSA P-256 self-signed
identity) as a Rattle userspace library for LenaOS in
userspace within Unix/Linux. The caller feeds raw TCP bytes
and sends back wire bytes; the linking server owns the
socket, identity-key storage, timeouts and zeroisation.
Key-bearing state gets `derive(Drop)` for linearity; the
source never wipes secrets and neither does the translation.

## Provenance

- Re-translated round 31 from the current LenaOS
  `kernel/src/common/tls/server.rs` (1093 lines at slice
  start), plus `ContentType`, `TlsError`, the `MAX_*` record
  limits, `alert_description`, `u24_len`, `record_header`
  from `tls/mod.rs` and `constant_time_eq` from
  `crypto/mod.rs`, inlined so the component stands alone.
  `shared_secret_checked` is inlined mirroring LenaOS
  `crypto/x25519` (the x25519 component exports only
  `shared_secret`): low-order shares are refused.
- The first translation (20 Dec, 54/54 differential) pinned
  findings as-is. Those were already fixed in LenaOS by
  crypto batch 2 (20 Dec, commit b99b5ff) — verified before
  merging, so no LenaOS behaviour change was needed for
  them; the pins are inverted in the differential suite:
  KeyUpdate answered when requested and body validated
  (exactly 0/1), server `key_update` API, `encrypt_app`
  phase-guarded, fatal alerts on every fatal error
  (plaintext/handshake/app keys as appropriate, RFC
  descriptions), strict ClientHello (legacy/record version,
  session_id ≤ 32, even suites, compression exactly [null],
  exact extension lengths, no duplicates/trailing bytes,
  supported_groups consulted), RFC 8446 record limits
  (plaintext 16384, ciphertext 16640, inner 16385, handshake
  message 128 KiB), CCS exactly `[1]` handshake-only,
  checked X25519.
- Round-31 proof-shape changes, mirrored into LenaOS
  `server.rs` (behaviour-preserving): counted loops in
  base64/fingerprint/encrypt_record/ClientHello pair parsing
  with `base64_char`/`hex_char` match helpers (length-exact
  `push_str`), masked length casts, inlined bounds checks
  (the `need` closure was prover-opaque), `rposition`
  padding scan, transcript/certificate length guards
  (1 MB hello/cert/transcript entry bounds, 10 MB transcript
  before Finished/app secrets, SHA-256 2^61 length-field
  guards). Rattle-only: `der_seq1..4` arity helpers (same
  DER bytes; length ensures stateable without a
  sum-over-slice spec) and the masked `record_header` cast
  (LenaOS `tls/mod.rs` is the tls-client component, not
  touched; the mask is semantics-identical).
- Contracts claim only length/state facts  (37 clauses:
  record/alert lengths, phase on error/close, phase guards,
  empty buffers at start, `der_int` domain). Handshake
  security needs a specs vocabulary for transcripts/secrets/
  AEAD and is **not** claimed; the differential client
  carries behaviour. Two first-translation clauses were
  false as stated and corrected, not weakened: `der_int`
  upper bound +4 → +5 (255-byte magnitude with sign pad and
  3-byte DER length), `close_notify` length ≤ 22 → ≤ 24
  (the record is exactly 24 bytes). `encrypt_app`'s clause
  was restated for the phase guard. `fingerprint` gained the
  SHA-256 length precondition its sibling `hash` requires.
- Specs: `is_ok`/`is_err` only. The template
  `charCount`/`isContinuation` were unused and ill-formed
  (`[]` names no constructor) — the baseline error.
  Invariants in `proofs/Invariants.antt` carry the counted
  loops; default tactic `auto`.

## Remaining honest limits

- Plaintext collected in a `feed` that later errors is
  discarded with the `Err` (wire bytes queued before the
  error are preserved ahead of the pending alert). An
  encrypted alert returns `Ok` with plaintext so far.
- No handshake deadline (caller owns timeouts), no ALPN/SNI
  selection (EncryptedExtensions always empty), no client
  certificates, PSK, resumption, early data or
  HelloRetryRequest — built for the VNC VeNCrypt server.
  The server always sends CCS, including for an empty
  session_id.
- Certificate deterministic from the private key (RFC 6979,
  CN/SAN `lenaos`, UTCTime 2020–2049, serial from the public
  point); trust is the fingerprint/SPKI pin compared out of
  band. `der_len` truncates lengths ≥ 65536 and `der_int`
  panics on an empty magnitude; both unreachable internally.
  `generate_identity` panics (`expect`) if signing returns
  `None`.
- Secrets sit in plain fields, cloned into each session,
  never wiped. Finished comparison is constant-time; the
  all-zero shared-secret check uses the source's constant
  accumulator. ECDSA signing inherits ecdsa's
  non-constant-time scalar multiplication. Sequence numbers:
  decrypt refuses at `u64::MAX`, encrypt saturates — nonce
  reuse after 2^64−1 records under one key is a
  caller-lifetime limit; KeyUpdate rolls keys and resets.

## Files

- `src/lib.rt` — the translation, findings/fixes in its header.
- `specs/Lib.antt`, `proofs/Lib.antt`,
  `proofs/Invariants.antt` — vocabulary, tactic, loop invariants.
- `tests/differential.rs` — 71 checks: OpenSSL-pinned
  certificate, full handshake with CertificateVerify and
  Finished verification, app data both ways (padding, empty,
  16 KiB chunking boundaries + seeded sizes), KeyUpdate both
  directions and body validation, refused ClientHellos and
  alert bytes/descriptions, record/handshake limit
  boundaries (16384/16385, 16640/16641, 131072/131073,
  u16::MAX, 0xFFFFFF), strict-validation rejects,
  seeded-random malformed input (no panic, alert on error).
