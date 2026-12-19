# sha256

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape, differential vectors not yet run against it.
Never present this slice as verified.

Next-tranche component (19 Dec 2026): SHA-256 + HMAC-SHA-256 as
a Rattle userspace library.

## Provenance

- Source: `kernel/src/common/crypto/sha256/mod.rs` in LenaOS
  (`~/workspace/lenaos-beta/repo`), 240 lines, FIPS 180-4,
  zero dependencies, no allocation — chosen for exactly that.
- Converted: `Sha256` (new/update/finalize/process_block),
  `Default`, one-shot `hash`, `hmac` — verbatim bodies.
- Stubbed/omitted: `init()` self-test only (kernel `println!`
  side effect; its "abc" vector is in the differential tests).
- Contracts: buffer invariant (`buffer_len < 64` across
  update/finalize), `total_len` grows by input length.
  `derive(Drop)` on the state for Rattle linearity
  (finalize consumes self). Syntax UNVERIFIED.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 13 vectors: FIPS 180-4 ("", "abc",
  56-byte, million-a), padding boundaries 55/56/64/65,
  streaming vs one-shot, RFC 4231 HMAC cases 1 + 6 (long key).
  Expected values cross-checked against Python hashlib/hmac
  19 Dec 2026; not yet run against this translation.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax + `derive(Drop)` against the
   toolchain; adjust syntax, not semantics.
2. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding).
3. Run `tests/differential.rs` (strip recipe in its header)
   against the stripped Rust and the Rattle build.
