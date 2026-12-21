# net-udp — UDP sockets, header, checksum, DHCP dispatch

**UNVERIFIED — not proved with Rattle yet.** Round 14 tactic
prep (21 Dec 2026, local only): u64 checksum sum, counted
loops, saturating length field, manual-digit host format +
invariant. Differential tests against contract-stripped
Rust: **31/31 passed 21 Dec 2026** (incl. >128 KiB checksum
vs u64 reference fold). Preflight
(`tools/preflight/preflight.py net-udp`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/udp.rs`, 220 lines, md5
`8f7225e4a750ac0b8addc7e571f011d2`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
172 of 185 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
IP send and DHCP dispatch are host boundaries (recorded); config is scripted.

## Findings pinned, not fixed

- `receive_from` pops from the end of the queue: datagrams
  are delivered LIFO, newest first, and a too-small buffer
  truncates and discards the rest of the datagram.
- Incoming checksum, destination IP and length sanity are not
  verified (length < 8 queues an empty datagram; length is
  clamped to the buffer). `calculate_checksum` includes the
  header's current checksum field, so it is only correct when
  the caller zeroed it first (send_to does).
- `send_to` length wrapped in u16 for payloads over 65527 bytes
  (round 14: saturates at 65535 in Rattle; rejecting oversize
  outright is the LenaOS-side fix to commission). Checksum
  u32 sum likewise overflowed/wrapped wrong over ~128 KiB
  (round 14: u64 sum).
  `get_ephemeral_port` is dead code, never called; the queue
  cap (64) drops newest silently.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 30 checks, strip recipe in header.
