# tls-client — TLS 1.3 client, record layer, stream

**Round 34 prep (21 Dec 2026): re-translated, fixed both
sides, ready for proved build — not yet proved.**
Differential tests against contract-stripped Rust with the
real sibling crypto components: **260/260 passed**.
LenaOS host regression
`tests/rattle_round34_tls_client_host_test.rs`: **80/80**
(pre-fix: 44 pass / 35 fail, then an overflow panic at a
65,535-char server name — bugs proved before fixing).
Preflight (`tools/preflight/preflight.py tls-client`):
30 clauses, 0 errors, 0 warnings.

Proved-build attempt 1 failed with 2 errors: duplicate
`Drop` impl for `TlsStream` — the translation had added
`#[derive(Drop)]` (for linearity) on top of LenaOS's
manual `impl Drop` (which closes the stream). Fixed in
`lib.rt` only, by removing the derive and keeping the
manual impl, with a comment at the struct so it is not
re-added; a scan of every `derive(Drop)` type against
every manual `impl Drop` in the file found no other
overlap (the three host `State` derives are in separate
modules). Re-run after the fix: differential **260/260**,
host regression **80/80**, preflight 30 clauses,
0 errors, 0 warnings; generated `tests/lib.rs` deleted.
Ready for proved-build attempt 2 — still not proved.

Proved-build attempt 2 failed with 25 errors; all fixed
in `lib.rt`/`proofs/Invariants.antt` only (no clause
weakened — one strengthened), ready for attempt 3:

- Clause/field forms (3): `sni_host_name` ensures now
  `length (v.now) ≤ 253` (v is a slice reference);
  read_exact invariant `length now.buf` (a `&mut` slice
  in a loop record has no `.now`).
- IO/total (6): println-carrying
  `derive_handshake_secrets`, `derive_application_secrets`,
  `verify_server_finished`, `parse_certificate_verify_message`
  `#[total]` → `#[unconfined]`; `process_server_hello`
  (printlns, was unannotated) and `Drop::drop` (calls
  unconfined `close`) gained `#[unconfined]`.
- Tactic goals (16): `TlsState` marked `#[total]` so its
  derived `eq` is total (encrypt/decrypt record goals,
  `#[total]` retained on those functions);
  `send_record` refuses data > 65535 instead of
  truncating the u16 record length (callers ≤ 16401);
  `flight_stage` saturating increment; empty-`cert_der`
  guard before `cert_der[1..]`; alert-length guard in
  `read` before `fragment[1]` (read_record already
  enforces it); `try_read` clamps the host receive count
  to the buffer; `close` idempotently re-asserts
  closed/fd_closed after the close_notify send borrow;
  `parse_certificate_message` ensures strengthened to
  `1 ≤ certs ≤ 8` with `length certs ≤ 8` carried in
  both loop invariants; `parse_ipv4` counted loop
  `0..4` (was enumerate) and host `Ipv4Address::new`
  marked `#[total]`; host counters saturating (poll,
  next_fd, closes, OCSP/fetched calls, plus sig_calls
  pre-emptively); host x509 generic `with(f)` helper
  removed (arbitrary-closure precondition goal) —
  callers inline lock + `get_or_insert_with(default_state)`.

Re-run after the fixes: differential **260/260**, host
regression **80/80** (LenaOS side unchanged this
iteration; the guards above are unreachable via the
real callers or fail closed where LenaOS truncated),
preflight 30 clauses, 0 errors, 0 warnings; generated
`tests/lib.rs` deleted. Still not proved — attempt 3
is the test. Residual risks: `#[total]` on the
`TlsState` enum itself (compiler-suggested form; the
alternative `#![total(derives)]` is the proved pattern
in accessibility-state-machine/locale-catalogue/regex
if the enum form is rejected), and cast goals in
`generate_client_hello` that the ill-formed SNI clause
may have suppressed in attempt 2.

Proved-build attempt 3 failed with 1 error, at the
interface step: `#[derive(Debug, ...)]` on the
`#[total]`-marked `TlsState` — "a macro derives this,
so the type's mark wouldn't cover it" (lib.rt:230).
Fixed in `lib.rt` only, no clause weakened: `Debug`
removed from that one derive (LenaOS keeps it; Debug
on `TlsState` is unused in this component and its
differential tests, and a manual `fmt` impl would add
a new unproved function; crate-wide
`#![total(derives)]` would touch every derive incl.
the host block). `#[total]` stays — the total
encrypt/decrypt record functions need the derived
`PartialEq` covered. Comment at the enum so Debug is
not re-added. Re-run: differential **260/260**, host
regression **80/80** (LenaOS unchanged), preflight
30 clauses, 0 errors, 0 warnings; generated
`tests/lib.rs` deleted. Still not proved — attempt 4
is the test. Residual risk: whether the remaining
macro derives (Clone/Copy/PartialEq/Eq/Drop) on the
`#[total]` enum are covered, or the interface step
stopped at the first; if it rejects those too, the
fallback is `#![total(derives)]` with the enum mark
removed (accessibility/locale/regex proved form).

Proved-build attempt 4 failed with 2 errors, both fixed
with no clause weakened, ready for attempt 5:

- Invariant type error (`Invariants.antt:55`):
  `length now.buf` — in the `read_exact` loop record
  `buf` is a `MutValue (List ℕ)`, not the list itself
  (the attempt-2 "no `.now`" note was wrong in the other
  direction). Now `length now.buf.old`; a slice's length
  does not change, so the fill bound is the same fact.
- `generate_client_hello` tactic goals (2): the
  `exts.len() as u16` cast (`len-4.result < 2^16`, line
  537) and the `handshake_message` precondition
  (`length body.now < 16777216`, line 540). Both were
  lost at the `for a in sig_algs` iterator loop, whose
  invariant was ⊤, so `exts`/`body` lengths were
  forgotten after it (every earlier cast, incl. the
  SNI-length ones, had passed). Fixed in `lib.rt` only
  by unrolling the fixed six signature schemes —
  byte-identical ClientHello, length tracking now runs
  straight through (exts ≤ ~344 incl. the ≤253-byte
  SNI, body ≤ ~387). No invariant added: a plain
  `length exts ≤ 512` loop invariant would not be
  inductive without an iterator-remainder relation.

Re-run after the fixes: differential **260/260**, host
regression **80/80** (LenaOS unchanged — the unroll is
semantics-identical), preflight 30 clauses, 0 errors,
0 warnings; generated `tests/lib.rs` deleted. Still
not proved — attempt 5 is the test.

Proved-build attempt 5 failed with 1 error, fixed with
no clause weakened, ready for attempt 6: the
`read_exact` tactic goal was not the fill bound — the
`filled ≤ length buf.old` loop invariant (attempt 4
form) was accepted — but `fits` for `tmp[..n]` at the
`socket::recv` arm (line 1161): recv's returned count
is not bounded by its type, so `n ≤ 4096` was unknown.
Fixed in `lib.rt` only, same clamp as `try_read`'s
host-receive arm (attempt 2) and platform/websocket:
`let n = n.min(tmp.len())` before slicing. The
`n > 0` guard plus non-empty `tmp` means `rx_buf`
still grows, so the next iteration drains into `buf`
and `filled` progresses; a real recv never returns
more than `tmp.len()`, so behaviour is unchanged.
Re-run after the fix: differential **260/260**, host
regression **80/80** (LenaOS unchanged), preflight
30 clauses, 0 errors, 0 warnings; generated
`tests/lib.rs` deleted. Still not proved — attempt 6
is the test.

## Provenance

- The first translation (20 Dec, 44/44 differential) was
  **stale**: from the 1,373-line pre-crypto-batch
  `kernel/src/common/tls/mod.rs`, pinning its findings
  as-is. Round 34 re-translates from the current LenaOS
  source (2,009 lines after round-34 fixes), which already
  contains the round-20 X.509/TLS fixes — verified present
  before merging, so no LenaOS change was needed for them:
  strict ServerHello (legacy version, session-id echo,
  compression, exact/no-duplicate extensions),
  EncryptedExtensions validation, strict flight order,
  RFC 8446 record limits, CCS exactly `[1]`
  handshake-only, KeyUpdate both directions, fatal alerts
  with RFC descriptions, checked X25519, certificate
  entry caps (≤8, ≤16 KiB).
- Crypto now comes from the sibling components (sha256,
  hkdf, chacha20-poly1305, x25519, rng — the tls-server
  proved dep set) instead of the first translation's
  deterministic host stubs. `constant_time_eq` inlined
  from `crypto/mod.rs`; `shared_secret_checked` mirrors
  LenaOS `crypto/x25519` (x25519 component exports only
  `shared_secret`). Host block remains for
  socket/DNS/TCP-poll/timer/x509/revocation edges
  (scripted doubles; x509 Certificate shape mirrors the
  real `tls/x509.rs`). Key-bearing state gets
  `derive(Drop)` for linearity.
- Contracts claim only length/state facts (30 clauses:
  alert descriptions, record/fragment length bounds,
  state transitions and refusals, alert length ≤ 24,
  close flags). Handshake security needs a specs
  vocabulary for transcripts/secrets/AEAD and is **not**
  claimed; the differential peer carries behaviour.
  Specs: `is_ok`/`is_err` only (copied from tls-server).
  Invariants in `proofs/Invariants.antt` carry the
  parser while-loops; default tactic `auto`.
- The differential strip recipe is in the test header;
  the deterministic rng double it uses is a counter
  `fill_bytes` (byte = incrementing counter, marks source
  Fallback) with `last_source`/`set_source`/`reset` —
  wiring only, not entropy, so the peer can replicate
  the client's X25519 private key.

## Round-34 fixes (both LenaOS and Rattle)

- Fallback-RNG warning read `last_source()` **before** the
  ClientHello filled the random (stale; could miss the
  fallback entirely). Now read after the fill.
- SNI sent for IP literals, and name length truncated at
  `u16` — `len as u16 + 3` panicked at 65,535 chars with
  overflow checks, malformed hello otherwise. SNI now
  omitted for empty / >253-byte / IPv4-literal /
  non-hostname names; hostname validation still runs on
  the full name, so it fails closed.
- RSA PKCS#1 v1.5 offered and accepted for
  CertificateVerify — RFC 8446 forbids it there. Offered
  schemes are now PSS + ECDSA only; PKCS#1 remains valid
  for certificate chain signatures (x509-side).
- Stapled OCSP soft-failed with no issuer cert presented,
  and a stapled `Unknown` verdict proceeded. A presented
  staple must now verify `Good` or the handshake aborts.
- Certificate-entry extensions parsed loosely: trailing
  bytes ignored, duplicate/malformed `status_request`
  silently dropped (revocation downgrade by omission).
  Now strict on every entry: exact consumption, no
  duplicates, staple only on the leaf, exact lengths.
- Plaintext fatal alert in `read()` surfaced as clean EOF
  `Ok(0)` (truncation ambiguity); `try_read` plaintext
  alert length/level unchecked. Alerts are now classified
  by description in both paths; alert level validated
  everywhere; empty application record is not EOF.
- Socket fd double-closed on some handshake failures
  (fd-reuse hazard) and leaked on the fatal-alert path.
  `fd_closed` tracked separately; closed exactly once on
  every path, including Drop after a fatal read error.
- Legacy `connect()` silently defaulted a garbage port
  to 443, split IPv6 literals at the first colon, and
  returned a snapshot carrying live traffic secrets with
  sequence numbers reset to 0. Now strict host[:port]
  parsing and a secret-free report snapshot;
  `parse_ipv4` canonical dotted-decimal only (no leading
  zeros/signs — parser-ambiguity).
- No state guards: a second ClientHello appended to the
  transcript and replaced the private key, a second
  ServerHello replayed over a live connection (leaving a
  cipher suite set on failure), `derive_*_secrets`
  callable anytime. All guarded; cipher suite set only
  after full ServerHello validation.
- Post-handshake buffer cap rejected a maximal
  NewSessionTicket (128 KiB body + 4-byte header).
- Secrets never wiped (now zeroed on close), transcript
  cap guards every transcript hash (SHA-256 length
  field), write/KeyUpdate send failure marks the stream
  dead, saturating deadline/length arithmetic, counted
  write chunk loop, `rposition` padding scan, dead
  `days_from_civil` removed, stale ECDSA doc corrected.

## Remaining honest limits

- Revocation **fetching** soft-fails by policy: no
  staple with no issuer/URI, and fetched `Unknown`, all
  proceed (logged). A presented staple hard-fails.
- No ALPN, PSK, resumption (tickets validated, not
  used), early data, HelloRetryRequest, or client
  certificates. NST extension contents are not parsed.
- Expiry checks skip when the host clock is `None`
  (x509-side, loud). IDNA encoding is the caller's job.
- Handshake/read deadlines depend on the host socket
  `recv` returning; a blocking-forever recv defeats them.
- Secrets are wiped on close, but intermediate copies
  (transcript clones, HKDF outputs, the peer's records)
  are not. Sequence numbers refuse at `u64::MAX`;
  KeyUpdate rolls keys and resets. Decrypt sequence
  increments before MAC verification — the connection is
  dead on MAC failure, so no nonce reuse follows.
- `try_read` after close errors (`IoError`) where `read`
  returns EOF `Ok(0)` — poll consumers distinguish
  no-data from death that way; kept deliberately.
- Alert after ServerHello but before handshake keys are
  derived (e.g. low-order share) is plaintext best-effort.

## Files

- `src/lib.rt` — translation, findings/fixes in header.
- `specs/Lib.antt`, `proofs/Lib.antt`,
  `proofs/Invariants.antt` — vocabulary, tactic, loop
  invariants.
- `tests/differential.rs` — 260 checks: ClientHello/SNI
  boundaries (252/253/254/255/32767/65535/65536/70000),
  ServerHello strictness + all truncations + seeded
  random/mutated, full handshake with real crypto,
  app-data chunking (0/1/16383/16384/16385/32768/32769
  + seeded sizes), flight-order/EE/certificate/CV-scheme
  matrices, revocation matrix, record/alert/CCS limits,
  KeyUpdate both directions + body validation + split
  records, NST valid/maximal/malformed, encrypted and
  plaintext alerts, try_read polling, legacy connect
  parsing, seeded-random malformed wire (fd closed
  exactly once throughout).
