# testing — Kernel test framework and suites

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **6/6 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py testing`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/testing/mod.rs`, 535 lines, md5
`13e350ea393585928de74c62ea08012d`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
445 of 481 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Crypto/TLS edges are scripted KAT boundaries (correct answers for the suite's known inputs, corrupt toggle for SHA-256): the differential pins suite/framework behaviour, not crypto correctness, which lives in the crypto components.

## Findings pinned, not fixed

- Most suites are hardcoded `Passed` entries that test
  nothing (memory, process, network, crypto, VFS -- the TLS
  suite comment admits this); only the TLS suite runs real
  known-answer tests. `run_tests` returns (), so a caller
  cannot detect failure programmatically; TestSuite counts
  are private with no accessor.
- `hex_bytes` maps invalid/uppercase nibbles to 0 silently
  and panics on odd-length input; `hex_eq` is lowercase-only.
  The colour codes are computed into `_color_code` and never
  used (and lack the ESC byte). `assert_test!` ignores its
  name argument and expands to `$crate::testing::...`, so the
  linking crate must expose this module as `testing`.
  X.509 KATs are x86_64-only; the RNG test only checks two
  fills differ.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 6 checks, strip recipe in header.

## Round 20 proved-log fixes (21 Dec 2026, local only)

First proved build: 3 errors, **all in the x509 dependency,
none in testing** -- the build stopped at x509's contracts
step, so testing itself was never checked. x509 fixes
needed there (not edited here, another component):
`Certificate` -> `types.Certificate` with field access
`c.der` / `c.tbs` / `c.signature` (no `.now`, as gguf's
`types.GgufFile` / `length f.metadata`), and
hostname_matches ensures Bool/proposition mix ->
`length (pattern.now) ≡ 0 → (result ≡ true ↔ length (host.now) ≡ 0)`
(as bignum's `result ≡ true ↔ length ... ≡ 0`).

Testing-local fixes ahead of that unblocking, behaviour
identical on valid inputs (differential **7/7** rerun):
hex_eq ensures was **false as stated** --
`!result + length bytes*2 ≡ length hex` fails e.g.
bytes=[0xab], hex="abcde" (odd length, returns false,
1+2 ≠ 5) -- corrected to the intended
`result ≡ true → length bytes*2 ≡ length hex`;
host KAT counters saturating_add; host unhex / x25519 /
chacha hex slices via `get(..).unwrap_or("00")` +
`unwrap_or(0)` (identical on the fixed even-length hex
literals, no fits/unwrap goals); bignum modpow modulus-0
guard + wrapping_mul (identical: product fits u128);
hostname boundary slice/index via `get()`; bad_sig[0]
via first_mut. Remaining unknown: everything the x509
block masked (hex_bytes/hex_eq/TestSuite-run invariants,
run_*_tests calling unconfined suite.run()).

## Round 22 proved-log fixes (21 Dec 2026, local only)

Round 21 log: 3 errors, again all in the x509 dependency
(testing itself still never checked). This round the x509
fixes diagnosed in Round 20 were applied in
components/x509/src/lib.rt (3 ensures lines only):
`Certificate` -> `types.Certificate`, field access
`c.der`/`c.tbs`/`c.signature` (no `.now`), and
hostname_matches Bool/proposition mix ->
`(result ≡ true ↔ length (host.now) ≡ 0)`. Same strength,
no contract weakened. (x509 differential strip recipe is
pre-existing broken -- unresolved `bignum`/`sha256` imports
-- unrelated; ensures lines are stripped by the recipe.)

Testing-local, ahead of unblocking: `#[unconfined]` on the
six run_*_tests suite functions (each calls unconfined
suite.run(); run_tests already unconfined) and on the host
rng fill_bytes stub (matches the rng component). Jeff
seeded samples added (fixed seed: assert_test i32 seeded/
boundaries/midpoints, seeded suite/runner sizes, seeded
TestResult equality): differential **31/31**. Preflight
PASS (net-ip, net, testing, x509). Remaining unknown:
everything the x509 block masked in testing's own typing/
theorem step (hex_bytes/hex_eq/run invariants).

## Round 23 proved-log fixes (21 Dec 2026, local only)

Round 22 log: 5 errors, all in testing itself (x509
unblocked; no x509 edit needed this round). Fixes, no
contract weakened: TestRunner::run closure bound
`+ Unconditional` (discharges the FnOnce pre goal, as
appstore with_system_broker; no in-component caller);
the three host unhex map closures `i+2` ->
`i.saturating_add(2)` (closure is Unconditional, so the
add overflowed at any i; identical for i < s.len());
host bignum modpow mask before the u64 cast
(`(r & 0xffffffffffffffff) as u64`, truncation identical;
r <= modulus in fact but the loop invariant is top).
Jeff seeded samples: seeded modpow vs u128 reference +
boundaries (modulus 0 guard/1/u64::MAX, base u64::MAX,
exp 0), seeded capturing runner closures (unhex is
private, exercised via run_tests KATs): differential
**47/47**. Preflight PASS (net-ip, testing).

## Round 24 proved build (21 Dec 2026)

`bazel build //testing/proved:testing` **passes** (exit 0)
once x509 was fixed (round 23's 28 errors were all in the
x509 dependency; no testing code changed this round).
Differential **47/47** rerun, preflight PASS.
