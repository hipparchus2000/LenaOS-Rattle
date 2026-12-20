# tls-server — TLS 1.3 server state machine, with findings

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 54/54 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O` (~7.5 s; ECDSA signing
via bignum is the cost). That proves the translated bodies
behave as the test-side TLS 1.3 client expects — including
the finding pins below; it proves nothing about the Rattle
contracts. Two further offline checks the same day: the
scalar-1 certificate was verified with OpenSSL 3.0.13
(subject/issuer CN=lenaos, 2020–2049, CA:FALSE/keyUsage/
serverAuth/SAN extensions, fingerprint and SPKI pin matching
Python hashlib, TBS signature `Verified OK`), and a real
`openssl s_client` (TLS 1.3, TLS_CHACHA20_POLY1305_SHA256,
X25519, ecdsa_secp256r1_sha256) completed a handshake against
the stripped server over a local socket bridge, exchanged
application data both ways, and closed with close_notify
(server reached Established, decrypted the client's message,
client decrypted the server's). The bridge/driver were
throwaway harness code, not retained; the retained tests are
the Rust differential suite.

Next-tranche component (20 Dec 2026): the poll-driven TLS 1.3
server (single suite ChaCha20-Poly1305-SHA256, X25519, ECDSA
P-256 self-signed identity) as a Rattle userspace library for
LenaOS in userspace within Unix/Linux (Hurd-style —
`userspace/docs/USERSPACE.md`). The caller feeds raw TCP bytes
and sends back wire bytes; the linking server owns the socket,
identity-key storage, timeouts and zeroisation. Key-bearing
state (`ServerIdentity`, `TlsServerSession`) gets
`derive(Drop)` for linearity, as in chacha20-poly1305; the
source never wipes secrets and neither does the translation.

## Provenance

- Source: `kernel/src/common/tls/server.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 966 lines,
  plus `ContentType`, `TlsError`, `MAX_RECORD_LEN`, `u24_len`,
  `record_header` from `tls/mod.rs` and `constant_time_eq`
  from `crypto/mod.rs` lines 43–54, inlined verbatim so the
  component stands alone (the TLS client in `mod.rs` is a
  separate component; its `From<X509Error>` impl is omitted).
- Converted: certificate generation (DER/base64 helpers,
  `identity_from_private_key`, `generate_identity`,
  `fingerprint`) and the whole session state machine (`feed`,
  record decrypt/encrypt, ClientHello parsing, key schedule,
  Finished/KeyUpdate) — verbatim bodies, checked mechanically
  against the source after stripping contracts (only brace
  placement differs where clauses were inserted, and one
  `crate::crypto::` path shortened for the inlined
  `constant_time_eq`).
- Stubbed/omitted: nothing from `server.rs`. Boundaries:
  sibling components chacha20-poly1305, ecdsa, hkdf, sha256,
  x25519 (all exist; linking spelling unconfirmed, as in rsa);
  `crate::rng::fill_bytes` (no rng component — entropy is the
  linking server's business; server random and both key
  generations draw through it); `println!` (kernel log import
  dropped, calls verbatim — the host macro must not write to
  the protocol stream; in the stripped tests it is std
  `println!`). Functions reaching rng/signing are not marked
  `#[total]`.
- Contracts claim only length/state facts (alert/record
  lengths, phase on error/close, empty buffers at start,
  `der_int`'s non-empty domain). Handshake security needs a
  specs vocabulary for transcripts/secrets/AEAD and is **not**
  claimed.

## Limits and bugs preserved (honest list)

- **KeyUpdate `update_requested=1` is ignored.** The server
  never sends its own KeyUpdate; the source comment claiming
  the RFC permits that is wrong (RFC 8446 §4.6.3: MUST send
  one before the next application-data record). Interop still
  works — the client keeps decrypting under the old server
  keys — but it is a MUST violation. The KeyUpdate body is
  never read: empty or any byte rolls the client keys. Both
  pinned.
- **`encrypt_app` has no phase guard.** Before the handshake
  (or after close) it encrypts under the all-zero initial
  application key/IV — pinned by decrypting such a record
  with the zero key — and burns server sequence numbers, so
  the first real record would be at seq ≥1 and a conforming
  client would fail to decrypt it. Caller discipline only.
- **Most fatal errors send no alert.** Only ClientHello
  processing failures produce a plaintext alert (via
  `take_pending_alert`); bad Finished, bad record MAC,
  unexpected messages and peer alerts just close the session
  — a bare TCP close where RFC 8446 requires a fatal alert.
  Sent descriptions are coarse: everything but unsupported
  version is handshake_failure (40), including malformed
  ClientHello parse errors (decode_error would be 50).
- **`feed` discards collected output on error.** Valid
  application plaintext coalesced in one feed with a later
  bad record is lost with the `Err`; a plaintext alert record
  kills even an Established session (`AlertReceived`),
  discarding plaintext the same way. (Encrypted alert, by
  contrast, returns `Ok` with plaintext so far.)
- **ClientHello validation is permissive.** Legacy/record
  version bytes and compression methods are never checked, a
  session_id over 32 bytes is echoed in the ServerHello,
  duplicate extensions are accepted (last X25519 share wins),
  trailing bytes after the extensions block and a truncated
  final extension header are ignored, `supported_groups` is
  not consulted, and an odd-length cipher-suite list can
  false-positive ChaCha by reading the compression-length
  byte as the suite's low half. All pinned. What *is*
  checked, and pinned as rejects with alerts: ChaCha suite,
  TLS 1.3 in supported_versions, X25519 share present and not
  small-order (all-zero shared secret), ecdsa_secp256r1_sha256
  offered. No HelloRetryRequest.
- **Coalesced extra handshake bytes poison Finished.** Only
  one message is taken per plaintext handshake record, so a
  second ClientHello (or garbage) in the same record stays in
  `hs_buf` and is parsed before the valid client Finished,
  killing the handshake. Split ClientHellos (across records
  or byte-by-byte feeds) work; both pinned.
- ChangeCipherSpec records are skipped in any phase with any
  content (not just `0x01` during the handshake), zero-length
  handshake/CCS records are ignored, and the server always
  sends its own CCS even for an empty session_id
  (middlebox-compat mode is for non-empty ids). Records up to
  `MAX_RECORD_LEN` = 17408 are accepted, above the RFC
  TLSCiphertext maximum of 16640. Buffer growth is otherwise
  bounded by the record cap and the 64 KiB handshake cap.
- No handshake deadline (caller owns timeouts), no ALPN/SNI
  selection (EncryptedExtensions always empty), no client
  certificates, PSK, resumption or early data — as the source
  header states; built for the VNC VeNCrypt server.
- Certificate is deterministic from the private key (RFC 6979
  signing, fixed CN/SAN `lenaos`, UTCTime 2020–2049, serial
  from the public point); trust is the fingerprint/SPKI pin
  compared out of band, like an SSH host key. `der_len`
  truncates lengths ≥ 65536 and `der_int` panics on an empty
  magnitude; both unreachable from internal call sites.
  `generate_identity` panics (`expect`) if signing returns
  `None` — a panic path, not an error return.
- Secrets (identity key, traffic secrets/keys) sit in plain
  fields, cloned into each session, never wiped. Finished
  comparison is constant-time; the all-zero shared-secret
  check is not. ECDSA signing inherits components/ecdsa's
  non-constant-time scalar multiplication.

## Files

- `src/lib.rt` — the translation (1,226 lines), findings in
  its header.
- `tests/differential.rs` — 54 checks against a test-side
  TLS 1.3 client written from RFC 8446: OpenSSL-pinned
  certificate values, full handshake with CertificateVerify
  and server Finished verification, application data both
  ways (padding, empty, 16 KiB chunking), close_notify,
  split/coalesced feeding, KeyUpdate (valid, requested,
  empty-body), refused ClientHellos and their alert bytes,
  record-layer rejects, and the permissive-validation /
  zero-key / poisoned-Finished finding pins. Run against
  stripped Rust, 54/54 passed.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax (`specs.is_err`, phase equality
   `self.new.phase ≡ Phase.Closed`, `↔` shapes) and how
   sibling components (chacha20-poly1305/ecdsa/hkdf/sha256/
   x25519) plus the rng/println boundaries are named and
   linked; adjust syntax/imports, not semantics.
2. Decide with Jeff whether the findings (KeyUpdate MUST,
   `encrypt_app` phase guard, missing fatal alerts,
   ClientHello strictness) get fixed in the LenaOS source
   first — then re-translate and invert the pins — or proved
   as-is with the caller obligations as contract
   preconditions.
3. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` (strip recipe in its
   header) against the Rattle build, and repeat the OpenSSL
   s_client interop against it.
