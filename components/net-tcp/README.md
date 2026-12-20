# net-tcp — TCP state machine, segmentation, listen/accept

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **44/44 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py net-tcp`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/tcp.rs`, 656 lines, md5
`d3d21cc7ac45e2b0e2643b14a972a982`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
555 of 570 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
IP send, config, poll and timer are host boundaries; sent segments recorded and parsed back in tests.

## Findings pinned, not fixed

- No retransmission, congestion or flow control: send
  ignores the peer window; out-of-order segments are dropped
  (no reassembly buffer), and a segment too big for the
  64 KiB rx buffer is ACKed (ack_num advances first) then
  discarded whole.
- ISNs are predictable: a global counter starting at 1000,
  +1 per connection. Receive checksum, header_len < 20 and
  urgent pointer are not validated; an unknown-connection
  segment always gets RST+ACK, even an RST itself.
- Peer FIN moves Established -> CloseWait -> LastAck in one
  handler, so the app can never send remaining data after a
  half-close; TimeWait has no timer (reaped on next connect).
  `send` holds the connection-table lock across the IP send
  (ARP/poll re-entrancy risk); connect sends SYN before the
  connection is inserted, so a fast SYN-ACK would RST.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 44 checks, strip recipe in header.
