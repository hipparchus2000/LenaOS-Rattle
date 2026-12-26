# aes — AES-128/256-GCM (FIPS 197 + SP 800-38D)

**UNVERIFIED as Rattle — translated, not compiled or proved
with the Rattle toolchain.** The differential tests pass
against the contract-stripped Rust (53/53, 26 Dec 2026,
recipe in the test header), which proves the bodies
against FIPS 197 / SP 800-38D vectors; it proves nothing
about the contracts. Never present this slice as proved.

## History: the stub is gone

This component previously translated, verbatim and under a
DO NOT USE header, a LenaOS placeholder that was not AES
at all: repeating-key XOR, unkeyed XOR-fold tag, nonce/AAD
ignored, decrypt rejecting its own ciphertext. LenaOS
master has since replaced that stub with a real AES-GCM
(`kernel/src/common/crypto/aes/mod.rs`); this component is
now a translation of that implementation, so the
hazardous fake-crypto API is removed rather than renamed
or left fail-closed. Nothing in either tree calls
`AesGcm` yet (checked 26 Dec 2026) and the LenaOS TLS
stack still offers ChaCha20-Poly1305 only, so this is
correct standalone code waiting for a caller, not a live
suite.

One bug was found in the LenaOS source while translating
and fixed in both trees (26 Dec 2026): J0 derivation for
non-96-bit nonces passed the nonce as AAD to `ghash`,
putting the nonce bit length in the wrong half of the
GHASH length block, so 8/11/13/16-byte-nonce ciphertexts
did not match SP 800-38D (12-byte nonces were unaffected,
which is why it survived). Reproduced against an
independent Python AES+GHASH reference (AES block via
OpenSSL ECB, validated on the NIST vectors) before the
fix, matching after it, in both the LenaOS Rust harness
and this translation. The nonce-length boundary vectors
(0/8/11/12/13/16) in the tests pin it.

## Provenance

- Source: `kernel/src/common/crypto/aes/mod.rs` in LenaOS
  master, plus `constant_time_eq` from
  `kernel/src/common/crypto/mod.rs`, inlined verbatim as
  in chacha20-poly1305. `init()` (kernel `println!`)
  omitted.
- Translation changes are proof-style only, semantics
  preserved: counted loops instead of `while`/`chunks`/
  closures/`iter_mut`/`try_into`, manual byte copies
  instead of `copy_from_slice` ranges, saturating length
  arithmetic in the GHASH length block. S-box built
  algorithmically (GF inverse + affine), as in the
  source — no embedded table.
- Contracts claim only what is true and expressible:
  constructors set `rounds` (10/14), encrypt/decrypt
  preserve buffer length, tag length, decrypt returning
  false zeroes the buffer (binder clause over
  `specs.nth`). The placeholder's "false leaves buffer
  unchanged" clause was corrected, not weakened: it is
  false of this body, and zeroing is the stronger true
  statement. AEAD correctness itself needs a specs
  vocabulary that does not exist yet; the vectors pin it.
  `derive(Drop)` on the key-bearing state.

## Limits

- Not constant-time: S-box table lookups can leak via
  cache timing; GHASH is bit-serial with branchless
  masks. Revisit before wiring into a handshake.
- No AES-192, no block API exposed, no key zeroisation
  beyond `derive(Drop)` linearity.
- Nonce reuse under the same key is catastrophic, as
  with any GCM; the caller owns nonce uniqueness. Length
  requires (< 2^61 bytes) keep the GHASH length block
  inside u64; real inputs are nowhere near.

## Files

- `src/lib.rt` — the translation, history in its header.
- `tests/differential.rs` — 53 checks: NIST/McGrew-Viega
  zero-key vectors (empty and 16-byte, both key sizes),
  nonce-length boundaries 0/8/11/12/13/16 with exact
  ciphertext+tag from the independent reference,
  sequential-key/AAD vectors, plaintext lengths
  0/1/15/16/17/31/32/33/64 and AAD lengths 0/1/15/16/17
  round-trips, tamper/wrong-key/wrong-nonce/wrong-AAD
  rejection with buffer zeroing, nonce/AAD-matters pins,
  and placeholder-output-gone pins.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax (`specs.nth` binder clause,
   `⊎` rounds clause, `derive(Drop)`); adjust syntax,
   not semantics. Loop invariants will be needed for the
   counted loops (none written yet — `proofs/Lib.antt`
   only sets the default tactic).
2. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
3. Re-run `tests/differential.rs` against the Rattle
   build.
