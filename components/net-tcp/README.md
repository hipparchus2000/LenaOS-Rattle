# net-tcp — TCP state machine, segmentation, listen/accept

**PROVED 21 Dec 2026 (round 25 slice E)** — proved build
`//net-tcp/proved:net_tcp` exit 0 on the session-2 VM
(baseline 7 errors: calculate_checksum, handle_packet,
send, host format/poll/sleep_ms/advance), unproved build
exit 0. Differential tests against contract-stripped Rust
(overflow-checks on): **145/145** (44 original + Jeff
boundary/seeded-random/type-boundary checks). Preflight
PASS, 3 contract clauses. No clause weakened; two ensures
added (send returns data length, receive ≤ buf length).

Round 25 tactic: counted loops throughout (checksum word
pairs, counted send segmentation), wrapping u64 checksum
accumulator, mask-before-cast for payload/chunk lengths,
saturating counters (segments, rx guard, host poll/timer),
manual-digit Ipv4Address::format with loop invariant
`pos ≤ i*4` in `proofs/Invariants.antt`, `#[unconfined]`
send + host poll/sleep_ms/advance.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/tcp.rs`, 656 lines, md5
`d3d21cc7ac45e2b0e2643b14a972a982`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
Deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 ensures clauses (structural bounds only).
IP send, config, poll and timer are host boundaries; sent segments recorded and parsed back in tests.

## Real bugs found, reproduced before fixing, merged to LenaOS

- `calculate_checksum` u32 accumulator overflowed (panic
  with overflow checks, wrap without) past ~128 KiB of
  0xFF data — reproduced at 200,000 bytes. Now wrapping
  u64 (2^64 ≡ 1 mod 65535, same folded checksum).
- `header_len < 20` was accepted: payload slice included
  the 20 header bytes, ack_num advanced over them and they
  landed in rx_buffer (reproduced: 25 bytes queued for a
  5-byte payload with data_offset 0). Now dropped.

Both merged into LenaOS `kernel/src/common/net/tcp.rs`
(GUID line preserved, cargo check -p kernel exit 0).

## Findings still pinned, not fixed

- No retransmission, congestion or flow control: send
  ignores the peer window; out-of-order segments are dropped
  (no reassembly buffer), and a segment too big for the
  64 KiB rx buffer is ACKed (ack_num advances first) then
  discarded whole.
- ISNs are predictable: a global counter starting at 1000,
  +1 per connection. Receive checksum and urgent pointer
  are not validated; an unknown-connection segment always
  gets RST+ACK, even an RST itself.
- Peer FIN moves Established -> CloseWait -> LastAck in one
  handler, so the app can never send remaining data after a
  half-close; TimeWait has no timer (reaped on next connect).
  `send` holds the connection-table lock across the IP send
  (ARP/poll re-entrancy risk); connect sends SYN before the
  connection is inserted, so a fast SYN-ACK would RST.

## Files
- `src/lib.rt` — translation + round 25 tactic.
- `proofs/Invariants.antt` — format loop invariant.
- `tests/differential.rs` — 145 checks, strip recipe in header.
