# net-socket — BSD-style socket API over TCP/UDP

**Proved, round 26 (21 Dec 2026)** — VM
`bazel build //net-socket/proved:net_socket` exit 0
(`~/net-socket-r26.log` on VM; first attempt 3 errors:
`format_socket_addr` ensures needed `length (result.now)`
— result is `&[u8]`, x509 `length (v.now)` shape — and
host udp `receive_from` lacked the `n ≤ length (buf.old)`
ensures its tcp counterpart has, leaving `recv`'s Dgram
goal unprovable; both fixed, no clause weakened).
Differential tests
against contract-stripped Rust (overflow-checks on):
**158/158** (53 original, 2 pinned checks updated to fixed
behaviour, + Jeff boundary limit-1/limit/limit+1, seeded
random 3 good/2 above/2 below, and storage-type
boundary/midpoint checks: u16 ports incl. digit edges
9/10…9999/10000, usize fds incl. MAX/2/MAX-1/MAX, i32
flags, backlog, data/recv-buf lengths, exact counted-loop
poll counts 501/1001). Preflight
(`tools/preflight/preflight.py net-socket`): **PASS,
8 clauses, 0 errors/warnings** — contract lint only.
No clause weakened or corrected; 7 bounds ensures added
(send/sendto/recv `n ≤ length`, host tcp send/receive and
udp send_to/receive_from).

Round 26 tactic (as net-tcp round 25 / net-ip): counted
connect wait (`0..=5000/10+2`) and recv wait
(`0..=10_000/10+2`) with saturating elapsed (was unbounded
`loop` + `elapsed - start` underflow if the clock stalled
or went backwards), saturating fd counter and
`fd.saturating_add(1)` table resize, counted
`format_socket_addr`/`format_u16`/`print_sockets` loops
with invariants in `proofs/Invariants.antt`
(`pos ≤ buf.old` both loops, `pos ≤ 5`,
host `Ipv4Address::format` `pos ≤ i*4` as net-tcp),
mask-before-cast digit `((n % 10) & 0xFF) as u8`,
`listen`/`accept` `local_port.unwrap()` → `ok_or
(InvalidState)` (unreachable via the API — Bound/Listening
imply a port — but unprovable across the global table),
`#[unconfined]` connect/recv + host poll/sleep_ms,
saturating host poll/timer/close counters, wrapping host
ephemeral port (65535 → 49152), unused host `Lazy`/`Deref`
surface removed.

Slice E (20 Dec 2026). Source: `kernel/src/common/net/socket.rs`,
565 lines, md5 `146fdc9cc22d9de9ff42e8e6d69b432b`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.

## Real bugs found, reproduced before fixing

- **`print_sockets` panicked** once any socket had a
  local/remote port: `buf.copy_from_slice(&s[..16.min(s.len())])`
  copies the 15-byte `Ipv4Address::format()` into a 16-byte
  buffer (15 ≠ 16). Reproduced stripped-Rust overflow-checks
  on: `copy_from_slice: source slice length (15) does not
  match destination slice length (16)` — and in the stripped
  harness it also poisoned the table lock for every later
  call. Fixed both local and remote sites:
  `buf[..s.len()].copy_from_slice(&s);`
- **Stream `connect` leaked the TCP connection** on
  timeout/Closed/TimeWait (returned `ConnectionRefused`
  without `tcp::close`), and likewise if the socket had
  vanished during the wait. Reproduced: close count
  unchanged after a timed-out connect. Now closes the
  connection on both paths before returning the error.

### LenaOS merge instructions (coordinator; not done here)

In `kernel/src/common/net/socket.rs` (GUID line preserved):
1. `print_sockets`, both address sites:
   `buf.copy_from_slice(&s[..16.min(s.len())]);` →
   `buf[..s.len()].copy_from_slice(&s);`
2. `connect` stream arm: on `!established`, add
   `let _ = tcp::close(conn_id);` before
   `return Err(NetError::ConnectionRefused);`
   (`tcp::close` is already used in that file, close());
   same close if the socket lookup after establishment
   fails. Optional parity hardening, same file: counted
   wait loops + `saturating_sub` elapsed in connect/recv,
   saturating `NEXT_FD` increment and `fd + 1` resize,
   `local_port.unwrap()` → `ok_or(NetError::InvalidState)`
   in listen/accept. Then `cargo check -p kernel`.

## Findings still pinned, not fixed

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
  `tcp_id`, leaking the old connection); it also sets
  `local_port` but never `local_addr`, so `print_sockets`
  shows `*:port` for outbound connections.
- `send`/`sendto`/`recvfrom`/`bind`/`listen`/`close` hold the
  `SOCKETS` lock across tcp/udp edges — the deadlock shape the
  `connect`/`recv` comments carefully avoid.
- `accept` always creates `Inet` sockets; `listen` backlog
  ignored; `get_socket` returns a snapshot with an empty
  `rx_buffer`; this file's `NetError` duplicates `net::NetError`
  with different variants.

## Files
- `src/lib.rt` — translation + round 26 tactic (894 lines).
- `proofs/Invariants.antt` — format loop invariants.
- `tests/differential.rs` — 158 checks, strip recipe in header.
