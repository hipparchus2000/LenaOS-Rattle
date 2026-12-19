# chacha20-poly1305

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape, differential vectors not yet run against it.
Never present this slice as verified.

Next-tranche component (19 Dec 2026): ChaCha20 stream cipher,
Poly1305 authenticator and the RFC 8439 AEAD composition as a
Rattle userspace library.

## Provenance

- Source: `kernel/src/common/crypto/chacha20/mod.rs` in LenaOS
  (`~/workspace/lenaos-beta/repo`), 437 lines, no allocation;
  plus its only dependency, `constant_time_eq` from
  `kernel/src/common/crypto/mod.rs` lines 43–54, inlined
  verbatim so the component is standalone.
- Converted: `ChaCha20`, `Poly1305` (26-bit-limb donna-32,
  clamp masks as in source), `ChaCha20Poly1305`
  encrypt/decrypt/compute_mac — verbatim bodies, whole file.
- Stubbed/omitted: `init()` self-test only (kernel `println!`;
  its RFC 8439 §2.8.2 inputs are in the differential tests).
- Contracts: buffer invariants, counter starts at 1,
  poly-key generation restores the counter, and the security
  property — decrypt verifies before touching the buffer, so
  on `false` the ciphertext is unchanged. Key-bearing state
  gets `derive(Drop)`; key+nonce reuse remains a host
  obligation no contract here enforces. Syntax UNVERIFIED.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 10 vectors: RFC 8439 §2.5.2
  Poly1305 tag (one-shot + streamed), §2.8.2 AEAD tag,
  decrypt round-trip, tampered tag/AAD refused with buffer
  untouched, empty AEAD, keystream involution over 200 bytes,
  constant-time-eq. The two RFC tags were transcribed from
  the RFC values — re-check against the RFC text on the VM
  session before trusting a pass/fail.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax + `derive(Drop)`; adjust syntax,
   not semantics.
2. `rattle build --unproved`, then proved; record weakenings.
3. Run `tests/differential.rs` (strip recipe in its header).
