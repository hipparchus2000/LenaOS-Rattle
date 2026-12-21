# net-ntp — SNTP client

**UNVERIFIED — not proved with Rattle yet.** Round 14 tactic
prep (21 Dec 2026, local only, VM SSH denied): counted wait,
saturating deadline, clause in Some-bound form with upper
sanity bound, manual-digit host format + invariant.
Differential tests against contract-stripped Rust:
**17/17 passed 21 Dec 2026**. Preflight
(`tools/preflight/preflight.py net-ntp`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/ntp.rs`, 66 lines, md5
`cc2aeb66da0c99d1395732e24ba0ffb2`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
53 of 63 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
UDP, DNS, timer and RNG are host boundaries; replies scripted, wall-clock sets recorded.

## Findings pinned, not fixed

- One bad reply (mode/stratum/leap) aborts the whole sync
  immediately instead of waiting for a better one; only an
  originate-timestamp mismatch keeps waiting. Single server,
  single sample: no median/filtering, fraction ignored, so
  the clock is set to whole-second precision.
- Transmit timestamp is elapsed-ms as a nonce, not wall time;
  leap 1/2, stratum up to 15 and over-long replies are
  accepted; no Kiss-o'-Death/refid check; socket never
  closed; bind failure ignored.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 15 checks, strip recipe in header.
