# blake2s

**PROVED (round 12, 21 Dec 2026)** — `bazel build
//blake2s/proved:blake2s` exit 0 on the Hetzner VM
(~/lena-float tree), unproved variant also exit 0.
Differential vectors not yet run against the Rattle build.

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
  state for linearity.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 11 vectors: RFC 7693 Appendix B
  ("abc"), "", 56-byte, boundaries 55/56/64/65, streaming,
  `hash_parts` splitting, million-a. Expected values
  cross-checked against Python `hashlib.blake2s` 19 Dec 2026;
  not yet run against this translation.

## Compile-later checklist (VM session)

1. ~~Confirm AnTT clause syntax + `derive(Drop)`~~ done round 12.
2. ~~`rattle build --unproved`, then proved~~ both exit 0 round 12;
   no contract weakening (counter made wrapping_add, RFC 7693 t
   is 64-bit; cast masking; compress preserves buf_len/total;
   `proofs/Invariants.antt` loop invariants).
3. Run `tests/differential.rs` (strip recipe in its header).
