# aes — a stub, not AES-GCM

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape, differential vectors not yet run against it.
Never present this slice as verified. Converted offline; no
server was used.

**And the bigger warning: the LenaOS source contains no AES.**
Inspection 19 Dec 2026: `crypto/aes/mod.rs` is 99 lines with
no S-box, key schedule, rounds, GHASH or counter mode.
`encrypt_in_place` XORs the buffer with the raw key repeated
every 16/32 bytes and folds the ciphertext into a 16-byte
"tag"; nonce and AAD are ignored. The source labels itself a
placeholder ("not real AES-GCM", init prints "(stub)"),
`crypto/mod.rs` says AES-GCM suites are unsupported, and
nothing in the kernel calls `AesGcm`. This component
translates that stub verbatim so the record is honest; it
must not be linked into any LenaOS userspace server (LenaOS
in userspace within Unix/Linux, Hurd-style —
`userspace/docs/USERSPACE.md`) as if it were authenticated
encryption. A real AES-128/256 + GCM component is new work
for Jeff to commission, not a translation.

Next-tranche component (19 Dec 2026), converted as found.

## Provenance

- Source: `kernel/src/common/crypto/aes/mod.rs` in LenaOS
  (`~/workspace/lenaos-beta/repo`), 99 lines, plus
  `constant_time_eq` from `kernel/src/common/crypto/mod.rs`
  lines 43–54, inlined verbatim as in chacha20-poly1305.
- Converted: constants, `AesGcm`
  (new_128/new_256/encrypt_in_place/decrypt_in_place), and
  the dead `AesState` struct (declared, never used — kept so
  its deadness is visible rather than tidied away).
- Stubbed/omitted: `init()` (kernel `println!` side effect).
- Contracts claim only what is true: constructors set
  `key_len`, encrypt/decrypt preserve buffer length,
  decrypt returning false leaves the buffer unchanged,
  `constant_time_eq` length mismatch. `derive(Drop)` on the
  key-bearing state. No round-trip/confidentiality/
  authenticity contract — none holds.

## Limits and bugs preserved (honest list)

- Not AES, not GCM, not secure in any respect: repeating-key
  XOR (known plaintext recovers the key; zero key is the
  identity), unkeyed XOR-fold tag (anyone can recompute it),
  nonce/AAD ignored (same plaintext + key always gives the
  same ciphertext and tag).
- Decrypt rejects its own ciphertext: it recomputes the
  expected tag by encrypting a clone of the ciphertext, so
  it checks fold(plaintext) against encrypt's
  fold(ciphertext). Round-trip only works when the folds
  coincide (all-zero key, empty input). Supplying the
  plaintext fold as tag is accepted. All pinned in tests.
- Decrypt clones the ciphertext twice and discards both;
  allocation behaviour preserved verbatim.
- No AES-192, no block API, no key zeroisation — there is
  no cipher here to have variants of.

## Files

- `src/lib.rt` — the translation, warning in its header.
- `tests/differential.rs` — 19 checks in two groups:
  non-conformance pins against FIPS 197 AES-128/256 block
  vectors (cross-checked 19 Dec 2026 against OpenSSL 3.0.13
  `enc -aes-{128,256}-ecb -nopad`) and NIST/McGrew-Viega
  GCM vectors for zero key/nonce, empty and 16-byte inputs,
  both key sizes (cross-checked against an independent
  Python AES+GHASH implementation validated on the
  FIPS/OpenSSL outputs; `cryptography` was not installed),
  which the stub must **not** match; and stub-behaviour pins
  (exact XOR/fold outputs, nonce/AAD ignored, key repeat,
  broken round-trip, plaintext-fold-tag acceptance, zero-key
  and empty round-trips, tampered-tag rejection) computed
  with Python from the source algorithm. Not yet run
  against this translation.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax + `derive(Drop)`; adjust
   syntax, not semantics. Decide with Jeff whether this
   stub is even worth proving, or whether the VM time goes
   to a real AES-GCM component instead (in which case the
   non-conformance pins invert into pass criteria).
2. If kept: `rattle build --unproved`, then proved; record
   any clause that had to weaken (a weakening is a finding).
3. Run `tests/differential.rs` (strip recipe in its header)
   against the stripped Rust and the Rattle build.
