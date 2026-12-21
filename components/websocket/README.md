# websocket — WebSocket client transport

Round 25 slice C (21 Dec 2026, VM proved): PROVED --
`bazel build //websocket/proved:websocket` exit 0
(baseline 11 errors). Counted loops + invariants
(base64 3-byte groups via b64_byte arithmetic,
handshake head attempts capped 131072 with saturating
15 s deadline, write_raw steps, read_available
256 pages = 1 MiB per call, send_frame mask bytes,
poll_message 1024 frames per poll, find_subslice with
ensures, host fill_bytes counted bytes), saturating
capacity/host counters, recv/send counts clamped to
the buffer/remaining before slicing, mask masked
before the u32 cast. No clause weakened; the original
base64 ensures is unchanged, two ensures added
(b64_byte < 128, find_subslice bound, read_head head
length within rx). Differential 137/137 (stripped
Rust, overflow-checks on; boundary limit-1/limit/
limit+1 + seeded-random + u16 type-boundary checks),
preflight clean (4 clauses).

Real bugs fixed, each reproduced before fixing (the
partial-frame hang by execution under timeout; the
rest were pinned by the 43-check differential, now
updated to the fixed behaviour), and merged into
LenaOS `kernel/src/common/net/http/websocket.rs`
(GUID line preserved, cargo check -p kernel exit 0):

- `poll_message` busy-looped forever on a partial
  frame when no new bytes arrived, and on an endless
  ping/fragment stream. Now: no-growth read returns
  None; at most 1024 frames consumed per poll.
- `read_available` drained TCP into rx with no cap.
  Now at most 256 pages (1 MiB) per call.
- Handshake: status line merely containing ` 101`
  passed (now must be HTTP/1.0 or 1.1 101), Connection
  header unverified (now must contain "upgrade"),
  duplicate Sec-WebSocket-Accept last-wins (now
  rejected), unsolicited subprotocol ignored when
  none offered (now rejected), CRLF/space in URL and
  CRLF in protocol/origin interpolated into the
  request (now rejected before sending).
- Frames: 1-byte close payload became Close(1005)
  (now protocol error / Failed); send_text/send_binary
  still sent after close()/done (now Err).
- Lying recv/send counts panicked slices; deadline
  and frame capacity additions could overflow
  (saturating/clamped now).

Still pinned, not fixed: userinfo silently stripped;
IPv6 literal hosts do not parse; close codes/reason
UTF-8 not validated (lossy); no Drop, so dropping a
stream leaks the fd/TLS session; record_network is
called with 0 bytes before connecting.

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **43/43 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py websocket`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/http/websocket.rs`, 558 lines, md5
`7425cf93272e5618f1d77b2b9ae0627a`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
507 of 530 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Socket/TCP/TLS, DNS, permissions, RNG, SHA-1 digest and timer are host boundaries; handshake responses and frames scripted, sent frames captured and unmasked in tests. A WsConnId placeholder type stands in for tcp::ConnectionId at the socket boundary.

## Files
- `src/lib.rt` — translation.
- `proofs/Invariants.antt` — round-25 loop invariants.
- `proofs/Lib.antt` — default tactic.
- `tests/differential.rs` — 137 checks, strip recipe in header.
