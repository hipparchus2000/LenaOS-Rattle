# net-socket — BSD-style socket API over TCP/UDP

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **53/53 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py net-socket`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice E (20 Dec 2026). Source: `kernel/src/common/net/socket.rs`,
565 lines, md5 `146fdc9cc22d9de9ff42e8e6d69b432b`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
530 of 565 lines byte-verbatim; deviations D1 alloc/core→std,
D2 crate/spin/lazy_static→host boundaries, D3 appended host block
(scripted tcp/udp edges, poll counter, advancing timer stub),
D4 ensures on `format_socket_addr`.

## Findings pinned, not fixed

- **`print_sockets` panics** once any socket has a local/remote
  port: `copy_from_slice` of the 15-byte address format into a
  16-byte buffer. Pinned with `catch_unwind` in the tests.
- Domain/protocol/type combinations are unvalidated (`Inet6`
  accepted though everything underneath is IPv4; stream socket
  with UDP protocol accepted).
- Fds are never reused and the socket table only grows; close of
  an unknown or already-closed fd returns `Ok`.
- Each socket allocates a 64 KiB `rx_buffer` that is never used;
  `non_blocking` is never read and has no setter, so stream
  `recv` always waits (10 s) despite the flag.
- No ephemeral UDP port allocation: a connected-but-unbound UDP
  socket cannot `send`, and having connected it can no longer
  `bind` (state check), so it is stuck.
- Stream `connect` has no state check (re-connect overwrites
  `tcp_id`, leaking the old connection) and on timeout/closed
  the TCP connection is not closed (leak pinned in tests).
- `send`/`sendto`/`recvfrom`/`bind`/`listen`/`close` hold the
  `SOCKETS` lock across tcp/udp edges — the deadlock shape the
  `connect`/`recv` comments carefully avoid.
- `accept` always creates `Inet` sockets; `listen` backlog
  ignored; `get_socket` returns a snapshot with an empty
  `rx_buffer`; this file's `NetError` duplicates `net::NetError`
  with different variants.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 53 checks, strip recipe in header.
