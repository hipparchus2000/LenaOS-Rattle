# net-dns — DNS client, cache, CNAME chasing

**UNVERIFIED — not proved with Rattle yet.** Round 15
(21 Dec 2026, local only) fixes the round 14 proved log:
`#[unconfined]` on `query_once`/`resolve` (IO through
`query_once_port`/`lookup`), query ID masked `& 0xFFFF`
before the `as u16` cast (same value as truncation), and
all `from` lines in `proofs/Invariants.antt` hoisted to
the top — the mid-file `from` voided the whole file, so
neither the encode_name nor the host Ipv4 format
invariant (both already the proven net-arp/net-ntp form)
was loading. Round 14 tactic prep: counted
encode/decode/wait, saturating offsets, manual-digit
host format + invariants.
Differential tests against contract-stripped Rust:
**32/32 passed 21 Dec 2026, rerun round 15** (incl. 253-char name boundary; strip recipe in the test header now also removes `#[unconfined]`, `#![targets]`, `, Drop`, the `Unconditional` bound, and adds `.unwrap()` to std `Mutex::lock` calls). Preflight
(`tools/preflight/preflight.py net-dns`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/dns.rs`, 253 lines, md5
`868bc1f98f89e053c37d95aecdd37a95`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
221 of 240 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
UDP, timer, RNG and config are host boundaries; replies are scripted into the UDP receive queue, RNG scripted so query ID/source port are known.

## Findings pinned, not fixed

- The query carries no EDNS0 OPT record despite the header
  comment (arcount 0, no OPT appended); the 1232-byte receive
  buffer is the only trace. TC (truncation) is ignored, with
  no TCP fallback.
- A non-zero rcode returns `Some` with no IP, so `lookup`
  stops: the secondary server and retransmits are never tried
  for SERVFAIL/NXDOMAIN. qdcount 0 skips the echoed-question
  check entirely; CNAME answers are accepted from any class.
- Cache: TTL clamped to 10..3600s, eviction removes oldest
  inserted (not LRU), keyed by the original hostname; the
  socket is never closed and bind failure is ignored.
  `parse_ipv4` accepts leading zeros and a leading `+`.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 28 checks, strip recipe in header.
