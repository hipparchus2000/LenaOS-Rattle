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
