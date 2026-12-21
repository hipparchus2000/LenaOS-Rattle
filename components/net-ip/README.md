# net-ip — IPv4 header, dispatch, ICMP ping, WireGuard route edge

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **34/34 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py net-ip`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/ip.rs`, 443 lines, md5
`36d0e05733be04094c44cffaaeb8540a`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
365 of 385 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
ARP resolve, TCP/UDP dispatch, WireGuard tunnel, timer and frame send are host boundaries; poll injects scripted IPv4 packets for ping.

## Findings pinned, not fixed

- Receive path does not verify the header checksum (the
  check is commented out), destination address or fragment
  flags: fragmented or misaddressed packets dispatch as if
  whole/local. total_len < header_len slices
  data[header_len..total_len] and panics (pinned by reading,
  not executed).
- Sent packets always carry IP ID 0; `next_packet_id` is a
  racy static mut used only for ping IDs. No fragmentation/
  PMTU: >1500-byte packets are refused, DF always set.
- ICMP: echo replies matched on (id, seq) only, not source;
  checksum/code unchecked; echo requests answered with the
  full payload. Single global ping-reply slot.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 34 checks, strip recipe in header.

## Round 20 proved-log fixes (21 Dec 2026, local only)

First proved build: 7 errors. Fixes, behaviour identical
(differential **48/48** rerun): ICMP fold loop typed
`0usize..8` (bare `0..8` made `_step` ℤ vs the ℕ invariant
bound); ping_host counted `attempt_idx` loop (the
`1..=count` record has `attempt-iterator`, no `attempt`
field) with invariants on attempt_idx; IPv4 checksum
loop-i invariant strengthened (only 9 words summed, i = 5
skipped: past 5, sum ≤ (i-1)*65535, giving the fold entry
sum ≤ 589815) and both checksums mask before the u16 cast
(as net-udp; identical after folding, no cast goal); ICMP
sum wrapping_add + saturating i step (2^64 == 1 mod 65535,
same checksum, no overflow goals on long data -- these
were masked by the invariant type errors); host
Ipv4Address::format manual digits space-padded (as net-dns;
format! length was unprovable for buf[..s.len()]) with
pos ≤ i*4 invariant; host poll/sleep_ms/advance
`#[unconfined]` plus saturating counter/clock adds (either
alone discharges the overflow goals; saturating keeps the
bodies provable if unconfined callers cascade).
No contract weakened.

## Round 22 proved-log fixes (21 Dec 2026, local only)

Round 21 log: 1 error -- ping_host calls host poll, which
may do any IO. Fix: `#[unconfined]` on ping_host (it also
calls unconfined sleep_ms; no in-component caller, so the
cascade stops there). No contract weakened. Jeff seeded
samples added to the differential (fixed seed xorshift64*:
header payload_len in/above/boundary/midpoints, from_bytes
below/in, send payload in/above, seeded checksum flip):
differential **75/75**. Preflight PASS.

## Round 23 proved-log fixes (21 Dec 2026, local only)

Round 22 log: 1 error -- ping_host cast-seq goal
`attempt < 2^16` is false for count > 65535 (count is
u32). Fix: mask before cast, `(attempt & 0xFFFF) as u16`
(truncation identical, as the checksums). No contract
weakened. Jeff seeded samples: seeded small ping counts
(seq = attempt) plus the u16 wrap boundary (attempt
65535/65536/65537 -> seq 65535/0/1, timeout 0, fake
clock): differential **79/79**. Preflight PASS.
