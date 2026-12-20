# websocket — WebSocket client transport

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

## Findings pinned, not fixed

- `poll_message` busy-loops forever on a partial frame: if
  rx holds an incomplete frame and no new bytes arrive,
  read_available reports true (established / would-block) and
  rx is non-empty, so the loop repeats without returning
  (pinned by reading; executing it would hang the suite).
  read_available also drains the whole TCP buffer into rx
  with no cap before parsing.
- Handshake: status line merely containing ` 101` passes,
  Connection header is not verified, duplicate
  Sec-WebSocket-Accept last-wins, an unsolicited subprotocol
  is ignored when none was offered, and protocol/origin/path
  values are interpolated into the request unsanitised
  (CRLF injection). Userinfo is silently stripped; IPv6
  literal hosts do not parse.
- Frames: 1-byte close payload becomes Close(1005) instead of
  a protocol error; close codes/reason UTF-8 are not
  validated (lossy); send_text/send_binary still send after
  close()/done; no Drop, so dropping a stream leaks the
  fd/TLS session. record_network is called with 0 bytes
  before connecting.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 43 checks, strip recipe in header.
