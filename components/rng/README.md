# rng — entropy sources and ChaCha20 DRBG

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **8/8 passed 20 Dec 2026** (host has
RDRAND, so the hardware path ran as written).
Preflight (`tools/preflight/preflight.py rng`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice E (20 Dec 2026). Source: `kernel/src/common/crypto/rng.rs`,
239 lines, md5 `686b58cba631e4d209e0089a883e4ce3`, read from
`~/workspace/lenaos-beta101/slice6-docs`. 224 of 239 lines
byte-verbatim; deviations D1 alloc/core→std, D2 crate/spin edges→
host boundaries, D3 appended host block (spin mutex, timer ticks,
ChaCha20 keystream stub — consistent stream, not the real cipher,
which lives in its own component), D4 ensures on `random_u64`.
The 5 `unsafe` occurrences (CPUID, RDRAND/TSC/CNTVCT asm, BCM283x
MMIO) are carried verbatim; the riscv64 `f64_bsp` path is
verbatim and not compiled on the x86_64 host.

## Findings pinned, not fixed

- `LAST_SOURCE` initialises to `Rdrand`, so `last_source()`
  claims hardware entropy before any fill (pinned).
- `fill_bytes` updates the reported source only at seed time;
  afterwards it is stale whatever later fills do.
- The DRBG is seeded once and never reseeded (no reseed interval
  or entropy refresh), uses a zero nonce, and the key sits in a
  plain static with no zeroisation. Rekey-from-keystream gives
  the stated forward secrecy between fills; an empty fill still
  rekeys (pinned).
- The fallback mixer (TSC ^ ticks<<32 ^ known-increment counter,
  xorshift-multiply) is predictable, as its own comments say —
  it is not a CSPRNG seed, and the TLS layer's warning about it
  is itself stale (see tls-client).
- BCM283x RNG base address is hard-coded per board feature and
  the control register is rewritten for every word; RDRAND is
  retried 10 times with no RDSEED, and CPUID is re-checked on
  every `next_u64` call.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 8 checks, strip recipe in header.

Round 7 pointer proofs (21 Dec 2026, proved census11/12): the
number->pointer cast error was BCM283x MMIO in bcm_rng_word (plus
the read_volatile/write_volatile helpers). Userspace Rattle has no
MMIO and casts have no generated proof, so bcm_rng_word is now a
host stub returning None: seeding falls back and reports
RngSource::Fallback rather than faking hardware entropy. The real
register sequence stays in the LenaOS kernel counterpart. No
by-hand proof was written, for the same reason as app-isolation.
