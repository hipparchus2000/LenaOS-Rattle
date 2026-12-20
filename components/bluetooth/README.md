# bluetooth — Bluetooth Classic A2DP stack (HCI/L2CAP/SDP/AVDTP/AVRCP)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **64/64 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bluetooth`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Source: `kernel/src/common/platform/bluetooth.rs`, 2472 lines, md5
`827eb206f21f8ba53eaf55eb811a4594`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Translated file
`src/lib.rt` is 2597 lines including header and the appended
host boundary block. Whole file mostly verbatim; deviations
D1 alloc::/core:: -> std::, D2 crate::/super::/spin edges ->
explicit `host` boundary block (real SHA-256/SHA-1/
ChaCha20-Poly1305/in-memory case-insensitive FS where
semantics matter, recording stubs elsewhere), D3 one
single-line ensures clause, D4 findings pinned not fixed.
No unsafe in source; none added.

## Findings pinned, not fixed

- Pairing is Just Works auto-confirm for any device, legacy PIN '0000' replied to any requester, and incoming ACL connections are accepted from any address; no user confirmation or allowlist in this layer.
- init enables inquiry+page scan (0x03: discoverable and connectable) despite the comment saying discoverable off by default.
- connect() continues unpaired when authentication fails or times out; encryption is never requested (ConnectionComplete encryption byte ignored).
- SbcCaps::negotiate clamps bitpool with clamp(min.max(2), max.max(2)): a sink advertising min>max (e.g. min 60, max 53) panics in clamp instead of returning None.
- L2CAP/AVDTP/SDP responses are not matched by identifier/transaction/signal to the request; l2cap_connect proceeds as 'configured' after 8 packets even if neither config response nor request arrived; channels are global, not per-device, so a second device reuses the first device's channels.
- suspend() sends the local INT SEID (1) rather than the sink ACP SEID used for open/start; disconnect() does not clear channels/streaming/state itself (relies on the disconnection event arriving in pump).
- parse_addr accepts 1-digit groups and '+'-signed hex via from_str_radix; parse_event ignores trailing bytes past the declared length; SDP continuation state is ignored and truncated lengths are clamped rather than rejected.
- Devices/channels vectors are unbounded; next_cid increments without wrap handling. FakePeer acl_send computes local_cid by subtraction that underflows for unexpected CIDs (fixture only).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 64 checks, strip recipe in header.
