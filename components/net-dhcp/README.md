# net-dhcp — DHCP client, lease renewal

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **32/32 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py net-dhcp`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/dhcp.rs`, 628 lines, md5
`d6a4421014724d6a6c2177e540c17607`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
535 of 553 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Raw frame send, UDP bind, timer, RNG and config-apply are host boundaries; poll injects scripted OFFER/ACK packets into process_dhcp_packet, as the RX path would.

## Findings pinned, not fixed

- State is `static mut` globals touched from process/tick/
  start with no synchronisation (unsafe throughout).
- An ACK's yiaddr and server are not checked against the
  offer/request: any valid-xid ACK binds whatever address it
  carries. An offer with no server-id (0.0.0.0) is accepted.
- Option parsing: a zero-length message-type option reads
  the following byte as the type (and panics at buffer end).
  Lease 0 leaves lease/renew times unset, so tick never
  renews or expires; a lost renewal ACK is not retried until
  lease expiry (renew-at is cleared before the ACK).
- Renewal re-REQUESTs the last offer's IP broadcast with no
  ciaddr; DECLINE/RELEASE are defined but never sent; a
  failed start leaves state Selecting.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 32 checks, strip recipe in header.
