# blake2s

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape, differential vectors not yet run against it.
Never present this slice as verified.

Next-tranche component (19 Dec 2026): BLAKE2s-256 (RFC 7693,
unkeyed — the form WireGuard's Noise handshake uses) as a
Rattle userspace library.

## Provenance

- Source: `kernel/src/common/crypto/blake2s.rs` in LenaOS
  (`~/workspace/lenaos-beta/repo`), 135 lines, zero
  dependencies, no allocation.
- Converted: `Blake2s` (new/update/finalize/compress), `g`,
  `Default`, `hash_parts`, `hash` — verbatim bodies, whole file.
- Stubbed/omitted: nothing (no I/O, no init). The WireGuard
  HMAC/HKDF wrappers over BLAKE2s live in the WireGuard module
  and are out of scope.
- Quirk preserved: last block stays buffered until finalize,
  so `buf_len` may be exactly 64 between updates (contract
  says `≤ 64`, unlike sha256's `< 64`). `derive(Drop)` on the
  state for linearity; syntax UNVERIFIED.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 11 vectors: RFC 7693 Appendix B
  ("abc"), "", 56-byte, boundaries 55/56/64/65, streaming,
  `hash_parts` splitting, million-a. Expected values
  cross-checked against Python `hashlib.blake2s` 19 Dec 2026;
  not yet run against this translation.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax + `derive(Drop)`; adjust syntax,
   not semantics.
2. `rattle build --unproved`, then proved; record weakenings.
3. Run `tests/differential.rs` (strip recipe in its header).
