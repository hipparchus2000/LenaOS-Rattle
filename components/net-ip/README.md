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
