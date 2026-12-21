# bignum

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 22/22 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect; it proves
nothing about the Rattle contracts.

Next-tranche component (20 Dec 2026): minimal big unsigned
integers (little-endian u32 limbs) as a Rattle userspace
library for LenaOS running in userspace within Unix/Linux
(Hurd-style: Linux is the substrate, LenaOS is cooperating
userspace servers — `userspace/docs/USERSPACE.md`). It makes
no syscalls; the linking LenaOS server (via components/rsa,
and ECDSA later) owns all I/O. No `derive(Drop)`: these are
public numbers the source clones freely.

## Provenance

- Source: `kernel/src/common/crypto/bignum.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  255 lines, heap-allocated `Vec<u32>` limbs.
- Converted: `BigUint` entire — constructors, big-endian
  byte conversion, `is_zero`/`bit_len`/`bit`, `cmp_abs`,
  `add`, `sub`, `mul`, in-place helpers, `divmod`, `rem`,
  `modpow` — verbatim bodies (checked mechanically against
  the source after stripping contracts). `alloc::vec!`
  becomes the userspace `vec!`.
- Stubbed/omitted: nothing; no `init()` or `#[cfg(test)]`
  in the source. Its in-kernel test vector (2^10 mod 1000,
  `testing/mod.rs`) is in the differential tests.
- Contracts are length/field-level only (limb counts,
  result lengths, panic domains excluded by `requires`).
  The arithmetic value relations — `result = self + other`,
  the divmod identity, modpow congruence — need a specs
  vocabulary for the limb model that does not exist yet and
  are **not** claimed; the differential tests pin values.

## Limits and quirks preserved (honest list)

- `sub`/`sub_assign`: `self >= other` is caller-guaranteed,
  checked only by `debug_assert`. Release builds wrap
  modulo 2^(32·limbs(self)) on violation, and limbs of
  `other` beyond self's length are ignored entirely
  (`sub(5, 2^32+3) = 2`). Both pinned in tests (the tests
  accept the debug-build panic instead of the wrap).
- `to_be_bytes(len)` silently truncates if `len` is too
  small (value mod 256^len) and returns empty for `len = 0`.
- `divmod`/`rem` panic on zero divisor, `modpow` panics on
  zero modulus (assert, both build modes; contracts exclude
  the domains). Modulus 1 gives 0; 0^0 mod m = 1 for m > 1.
- Not constant-time (source says so): binary long division
  and square-and-multiply branch on bits. Fine for public
  RSA/ECDSA-verify inputs; must not be reused for secret
  exponents or scalars.
- The source header says "only the operations RSA
  verification needs", but `add`'s in-kernel caller is
  `ecdsa.rs`, not RSA. Header not carried over as fact.
- Normalisation invariant (no leading zero limbs, zero =
  empty Vec) is maintained by `normalize()` everywhere and
  derived `PartialEq` relies on it; `limbs` is private.

## Files

- `src/lib.rt` — the translation (378 lines).
- `tests/differential.rs` — 22 checks: constructors and
  normalisation, byte conversion incl. truncation pin,
  bit_len/bit, cmp, add/sub/mul/divmod/rem against Python
  integers on 2048/1024-bit operands, carry/borrow chains,
  (2^1024−1)², sub-underflow pins, div-by-zero and
  zero-modulus panic pins, modpow (source vector, RSA-shaped
  2048-bit, Python vector, edges). Expected values computed
  20 Dec 2026 with Python integers, not from this
  translation; run against stripped Rust, 22/22 passed.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax (tuple projections
   `result.0`/`result.1`, `↔`, private-field access
   `result.limbs`); adjust syntax, not semantics.
2. Decide the specs vocabulary for limb-model value
   relations; until then the arithmetic contracts above
   stay unclaimed — do not weaken the length clauses to
   make a proof go through without recording it as a
   finding.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` (strip recipe in its
   header) against the Rattle build.

## Round 14 (21 Dec 2026, local only, no VM)

Proved sha-family patterns applied: all loops counted (no
`while`/`.rev()`/`iter_mut`/`.get()`), saturating index
arithmetic (to_be_bytes/bit_len/add capacity), numeric
bounds `requires` (from_be_bytes input < 2^58 bytes →
result < 2^56 limbs; mul limb-sum < 2^57; divmod/rem/
modpow self < 2^57, divisor/modulus < 2^56 — chosen so
modpow's internal mul/rem bounds discharge from rem's
ensures alone), set_bit disjunctive ensures, divmod
rem-pad guard so sub_assign's length requires discharges
by construction, `proofs/Invariants.antt` for every loop
function, default tactic `with_lists` (as sha256). No
clause weakened. Preflight clean; differential 22/22
re-run against stripped Rust.

Expected remaining tactic goals: mul carry-absorbed
assert (product fits self+other limbs); sub_assign
debug_assert (self ≥ other is a value relation, not
implied by length requires); divmod rem-length invariant
preservation and final rem ≤ divisor limbs (value
argument); divmod/modpow assert!(!is_zero) from requires
+ is_zero ensures; tuple projections `result.0/.1`;
invariant record/field naming (`impl-BigUint-*-given`,
`loop-_step`, args paths) to confirm against the real
toolchain. Findings for LenaOS merge: to_be_bytes old
isize form wrapped for len > isize::MAX (unreachable,
allocation fails first); sub length-only precondition
cannot be discharged by ecdsa callers from clauses
(params p.sub(3), Fp::add s.sub(p)) — needs a limb-value
specs vocabulary or lower-bound ensures.

## Round 15 (21 Dec 2026, local only, no VM)

Against the round 14 proved log (11 errors). Root cause
of most: `mod` is a reserved word in AnTT, so
`proofs/Invariants.antt` failed to parse and **every loop
invariant was ⊤** — the in_bounds/returns/overflow goals
were that one syntax error, not ten separate problems.
Fixes: `%` with `◌%◌` imported; add invariant restated
without `n` (the loop record has no such field, only
i-end) and `max` written as a branch; truncating casts
masked before cast (add/mul/inc `& 0xffffffff`,
to_be_bytes `& 0xff` — Rattle cast goals demand the
value already fit, Rust truncation is not accepted);
mul intermediates u128; sub_assign borrow via
`overflowing_sub` (no signed intermediate); divmod caps
rem at divisor's limb count at the end of every step and
in the early return, so the remainder ensures and the
strengthened invariant (rem ≤ divisor limbs, was +1)
discharge by construction; set_bit requires relaxed
i < 2^61 → i < 2^62 so divmod's bit index discharges
from nbits ≤ 32·limbs(self), limbs < 2^57;
from_be_bytes requires tightened by 3 bytes
(< 2^58−3) because the result < 2^56 limbs ensures was
false at exactly 2^58−1 input bytes (ceil gives 2^56).
No ensures weakened.

Asserts removed, honestly recorded (release behaviour
unchanged in both cases): mul's `assert!(carry == 0)`
(unreachable — product fits self+other limbs — but a
value fact no length clause states) and sub_assign's
`debug_assert!(self >= other)` (value relation, no
specs vocabulary; debug builds now wrap like release,
tests accept either and still pass 22/22 in both -O and
debug). Restoring either needs a limb-value specs
vocabulary. Preflight clean (bignum+x25519: 0 errors,
0 warnings).

Expected remaining: invariant preservation where the
tactic must do div arithmetic (divmod quo via set_bit's
disjunctive ensures, i/32+1 ≤ limbs(self)); add
invariant preservation from i < n; normalize/cmp_abs
invariant field naming now actually exercised for the
first time (file never parsed before); from_be_bytes
returns arithmetic with the % clause. The value
relations (result = self + other etc.) remain unclaimed.
