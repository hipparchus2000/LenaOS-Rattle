# sha384

**UNVERIFIED — translated, not compiled or proved with Rattle.**
No server session until confident offline (Jeff, 19 Dec 2026);
until then this is a Rust-dialect translation with contract
clauses in the documented shape, differential vectors not yet
run against it. Never present this slice as verified.

Next-tranche component (19 Dec 2026): SHA-384 (and the
SHA-512 engine it wraps) as a Rattle userspace library —
LenaOS in userspace within Unix/Linux (Hurd-style:
Unix/Linux is the substrate, LenaOS is cooperating
userspace servers). No dependencies, no allocation, so no
host shim is needed.

## Provenance

- Source: `kernel/src/common/crypto/sha384/mod.rs` in
  LenaOS (`~/workspace/lenaos-beta/repo`), 223 lines,
  FIPS 180-4. SHA-384 is SHA-512 with a different initial
  value, truncated to 48 bytes; the source module carries
  both hashes, so both are converted — this component is
  not SHA-384-only.
- Converted: `compress`, `Sha512` (new/update/finalize),
  `Sha384` (new/update/finalize, wrapping `Sha512` with
  the H384 initial state), both `Default`s, one-shot
  `hash` (SHA-384) and `hash512` — verbatim bodies,
  including the source's `debug_assert_eq!`s.
- Stubbed/omitted: `init()` only (kernel `println!` side
  effect).
- Contracts: buffer invariant (`buffer_len < 128` across
  update/finalize, stated through `inner` for the Sha384
  wrapper), `total_len` grows by input length (mod 2^64),
  `compress` requires a 128-byte block (the source's
  debug_assert, as a clause). `derive(Drop)` on both
  states for Rattle linearity (finalize consumes self).
  Clause literals, not constants, per
  `docs/CONTRACT-FIXES.md`. Syntax UNVERIFIED — the
  `result.inner.buffer_len` field-chain form especially
  (CONTRACT-FIXES uncertainty 3/5); if it does not check,
  restate via a specs predicate, do not drop it.
- Limits/quirks preserved: `total_len` uses plain `+=`
  (wraps past 2^64 bytes fed) while `bit_len` uses
  `wrapping_mul(8)`; finalize pads through `update` until
  120 bytes are buffered, then feeds the 8-byte length
  through `update` too, so the FIPS 128-bit length field's
  high half is zero padding — correct below 2^64 bits fed,
  not a general 128-bit length. Finalize totality rests on
  `buffer_len` cycling modulo 128 to reach 120; a loop
  invariant will likely be needed to prove it. No
  constant-time or side-channel claim is made or inherited.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 18 vectors: SHA-384 FIPS
  180-4 ("", "abc", 112-byte, million-a), padding
  boundaries 111/112/127/128/129 for the 128-byte block,
  streaming vs one-shot; SHA-512 ("", "abc", 112-byte,
  a112, streaming, million-a); plus a guard that SHA-384
  is not a truncation of SHA-512 (different IV). Expected
  values cross-checked against Python hashlib 19 Dec 2026;
  not yet run against this translation (no rustc on this
  machine).

## Compile-later checklist (offline first, then VM session)

1. Confirm AnTT clause syntax + `derive(Drop)` against the
   toolchain; adjust syntax, not semantics. Watch the
   `self.buffer_len` / `result.inner.*` clause forms
   (CONTRACT-FIXES uncertainty 3/5).
2. Add a loop invariant for finalize's padding loop if
   totality stalls; record any clause that had to weaken
   (a weakening is a finding).
3. `rattle build --unproved`, then proved.
4. Run `tests/differential.rs` (strip recipe in its header)
   against the stripped Rust and the Rattle build.
