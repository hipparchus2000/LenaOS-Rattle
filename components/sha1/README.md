# sha1

**UNVERIFIED — translated, not compiled or proved with Rattle.**
No server session until confident offline (Jeff, 19 Dec 2026);
until then this is a Rust-dialect translation with contract
clauses in the documented shape, differential vectors not yet
run against it. Never present this slice as verified.

Next-tranche component (19 Dec 2026): SHA-1 as a Rattle
userspace library — LenaOS in userspace within Unix/Linux
(Hurd-style: Unix/Linux is the substrate, LenaOS is
cooperating userspace servers). No dependencies, no
allocation, so no host shim is needed.

**Security, as in the source:** SHA-1 here is an identifier
(OCSP CertID issuer name/key hash, RFC 6960), not a
signature. Do not use it for anything security-bearing;
signatures stay SHA-256+ (`components/sha256`).

## Provenance

- Source: `kernel/src/common/crypto/sha1.rs` in LenaOS
  (`~/workspace/lenaos-beta/repo`), 143 lines, FIPS 180-1,
  added Stage 76 for OCSP issuer hashes.
- Converted: `Sha1` (new/update/compress/finalize),
  `Default`, one-shot `hash` — verbatim bodies.
- Stubbed/omitted: `selftest()` only (its `alloc::vec::Vec`
  streaming check goes with it, leaving the component
  allocation-free; its vectors are in the differential
  tests, plus the million-a it skipped for speed).
- Contracts: buffer invariant (`buf_len < 64` across
  update/finalize), `len` grows by input length (mod 2^64;
  the source uses `wrapping_add`/`wrapping_mul(8)`, so the
  length field wraps past 2^64 bytes fed — preserved, not
  fixed). `derive(Drop)` on the state for Rattle linearity
  (finalize consumes self). Clause literals, not constants,
  per `docs/CONTRACT-FIXES.md`. Syntax UNVERIFIED.
- Limits: finalize pads by feeding bytes through `update`
  until `buf_len == 56`; totality rests on `buf_len`
  cycling modulo 64, which will likely need a loop
  invariant to prove. No constant-time or side-channel
  claim is made or inherited.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 12 vectors: FIPS 180-1 ("",
  "abc", 56-byte, million-a), padding boundaries
  55/56/63/64/65, streaming vs one-shot (the source
  selftest's 0..200 sequence in 7-byte chunks, empty
  updates). Expected values cross-checked against Python
  hashlib 19 Dec 2026; not yet run against this translation
  (no rustc on this machine).

## Compile-later checklist (offline first, then VM session)

1. Confirm AnTT clause syntax + `derive(Drop)` against the
   toolchain; adjust syntax, not semantics. Watch the
   `self.buf_len` requires form (CONTRACT-FIXES uncertainty
   5: may need `self.now.buf_len`).
2. Add a loop invariant for finalize's padding loop if
   totality stalls; record any clause that had to weaken
   (a weakening is a finding).
3. `rattle build --unproved`, then proved.
4. Run `tests/differential.rs` (strip recipe in its header)
   against the stripped Rust and the Rattle build.
