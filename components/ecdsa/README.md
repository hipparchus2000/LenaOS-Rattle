# ecdsa

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential vectors
HAVE been run against the contract-stripped plain Rust
(26/26, 20 Dec 2026) — that verifies the translation bodies,
not Rattle compilation or any contract. **This component also
cannot compile in Rattle until a bignum component exists**
(below).

Next-tranche component (20 Dec 2026): ECDSA verification for
NIST P-256/P-384/P-521 plus P-256 signing (RFC 6979
deterministic k, low-s) as a Rattle userspace library for
LenaOS in userspace within Unix/Linux. No syscalls; the linking
server owns key storage, zeroisation and entropy. Allocation
behaviour preserved (`alloc::vec::Vec`).

## Provenance

- Source: `kernel/src/common/crypto/ecdsa.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 363 lines.
  Verify exists for the Mozilla root store (39/113 roots EC,
  mostly P-384); signing was added for the VNC VeNCrypt TLS
  server, RFC 6979 so a regenerated certificate is
  byte-identical.
- Converted: `Curve` params/order, `hex`, `Fp` arithmetic,
  Jacobian `pt_double`/`pt_add`/`scalar_mul`, `verify`,
  `public_from_private_p256`, `generate_keypair_p256`,
  `sign_p256` — verbatim bodies (checked mechanically:
  stripped `lib.rt` differs from source only in dependency
  paths, contracts and header). Nothing in the file stubbed
  or omitted; the boundaries are its dependencies.
- Dependencies (stub boundaries, honest):
  - `crate::bignum::BigUint` (source `super::bignum`) —
    **no bignum component exists yet** (255 lines, inventory
    CONVERT). API surface used is listed in the `lib.rt`
    header. `Fp::add`/`sub` silently assume inputs already
    reduced mod p; `BigUint::sub` assumes self ≥ other. Those
    invariants are the first contracts bignum/Fp need.
  - `crate::sha256::hmac` — components/sha256 exists; sibling
    linking spelling is the hkdf compile-later question.
  - `crate::rng::fill_bytes` — no rng component; entropy is
    the linking server's business, as in components/x25519.
- Contracts are deliberately weak (shapes only): the real
  specification needs a curve/bignum abstraction neither
  source has. `#[total]` on `verify`/`public_from_private_p256`
  is conditional on bignum terminating; `sign_p256` and
  `generate_keypair_p256` are not total (unbounded retry
  loops: RFC 6979 candidate rejection, scalar 0 or ≥ n).

## Limits, quirks and findings preserved (honest list)

- **FINDING (debug panic, proved)**: `verify` computes
  `digest.len() * 8 - n.bit_len()` in `usize` before checking
  the digest is long enough. Any digest shorter than the order
  underflows — including the standard SHA-512 (512-bit) on
  P-521 (521-bit). With overflow checks on it panics (stripped
  debug build trapped at `p521-verify`, 20 Dec 2026); with them
  off it wraps, short-circuits, and behaves correctly. One
  reordering fixes it, but that is a source change for Jeff,
  not a translation edit. Release behaviour pinned in tests.
- **Not constant-time, and signing handles secrets**:
  `scalar_mul` branches on scalar bits; bignum `modpow`/
  `divmod` are data-dependent. The source states this plainly
  ("a stated limitation for a LAN appliance"); repeated here so
  nobody upgrades the claim by accident.
- `sign_p256` low-s normalises, so output differs from raw
  RFC 6979 Appendix A where s > n/2 ("sample": s becomes
  n − s). Pinned.
- `verify` checks Q on-curve, coordinates < p, 0 < r, s < n;
  it does not check encoding lengths (leading zeros accepted,
  pinned) and cannot see a point-at-infinity Q.
- Curve params are re-parsed from hex (with `unwrap()`s) on
  every `params()`/`order()` call — every verify/sign.
  `hex()` drops a trailing odd nibble; safe only for internal
  constants (contract requires even length).
- `bits2octets` subtracts n at most once: sound only because
  digest and n are both 256-bit and 2^256 − n < n.
- `coord_len` is pub but unused inside the file.

## Files

- `src/lib.rt` — the translation (465 lines incl. header).
- `tests/differential.rs` — 26 checks: P-256 verify + tamper/
  zero/s=n/off-curve/qx=p/leading-zero/long-digest-truncation,
  P-384 verify, P-521 verify (SHA-512 and short-digest release
  pin), public-of-1/2/0/n, RFC 6979 "sample"/"test" (with
  low-s pin), determinism, sign-verify round-trip, invalid-key
  `None`s, `generate_keypair_p256` wiring against a
  deterministic rng double. Expected values cross-checked
  against an independent pure-Python ECDSA/RFC 6979
  implementation 20 Dec 2026 (reproduced RFC 6979 A.2.5 k/r/s
  pre-normalisation), then **run: 26/26 passed** against
  contract-stripped Rust (`rustc -O`, ~2.2 s; strip recipe in
  the test header takes the LenaOS bignum source verbatim via
  `$BIGNUM_RS` until a bignum component lands; generated
  `tests/lib.rs` not kept).

## Compile-later checklist (VM session)

1. Convert bignum first (or confirm how this component links
   it); confirm AnTT syntax (`∨`, `mod`, tuple projection),
   sha256 sibling linking, and the rng boundary.
2. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding). State the
   Fp reduced-input invariants as contracts.
3. Re-run `tests/differential.rs` against the Rattle build;
   decide with Jeff whether the short-digest underflow is
   fixed in source first (it will trap any overflow-checked
   build on P-521+SHA-512).

## Round 16 (21 Dec 2026, VM proved build)

**Proved: `bazel build //ecdsa/proved:ecdsa` exit 0**
(11 errors in the round 15 log, bignum having since
proved). No clause weakened; several restructures are
value-identical only under the documented reduced-input
assumptions and are proof-driven, not LenaOS merge
material -- each is recorded at its site in src/lib.rt:

- `hex`: clause `mod` -> `%` (AnTT reserves `mod`; it
  did not parse), counted loop, total `hex_digit`
  (non-hex byte -> 0 instead of to_digit().unwrap()
  panic; private, curve constants only).
- `generate_keypair_p256` marked `#[unconfined]`
  (rng::fill_bytes may do any IO).
- Limb-length contracts on Fp/pt_double/pt_add/
  scalar_mul/params/order, bounds by construction
  because length-only contracts cannot imply a limb
  count from a value comparison: Fp add via rem
  (correct mod p for all inputs, slower than one
  conditional subtract), Fp sub via add(a, p - b),
  params b/gx/gy reduced mod p (identity, they are
  < p), nonzero_or_one flooring p/n at one limb
  (identity, constants are nonzero), qx/qy rem p after
  the < p check, bits2octets via rem n (identical,
  z < 2n). verify gains input-length requires
  (from_be_bytes' 2^58 - 3 byte bound; real encodings
  <= 66 bytes).
- **Real bug fix, LenaOS merge candidate**: verify's
  `digest.len() * 8 - n.bit_len()` underflowed for
  digests shorter than the order (SHA-512 on P-521
  included), panicking with overflow checks on. Now
  saturating (excess 0, the wrapped release result);
  truncation is repeated halving instead of divmod by
  a doubling-built 2^excess (same value).
- sign_p256's hmac closure over `&[&[u8]]` parts
  replaced by fixed-arity hmac_parts2/4 stating
  sha256::hmac's length bounds in requires (the parts
  list's total length is not in the closure's type, so
  its pre-contract could not discharge them). Same
  bytes hashed in the same order; bx passed as its
  two 32-byte halves.
- scalar_mul counted descending (no .rev());
  proofs/Invariants.antt for hex/scalar_mul/verify;
  default tactic auto -> with_lists.

Differential 26/26 re-run against contract-stripped
Rust **with overflow checks on** (rustc on the VM,
~22 s; recipe updated in the test header to strip the
bignum/sha256 components, which now exist) -- the
P-521 cases that previously trapped in debug now pass.
Proved means the stated clauses -- limb-length bounds
and shapes -- not signature correctness, reducedness,
or constant-time; the findings above otherwise stand.
