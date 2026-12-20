# net-arp — ARP cache, request/reply, resolve

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **28/28 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py net-arp`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/arp.rs`, 330 lines, md5
`d1ca54360c1234095a21c411c15d6173`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
256 of 282 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Timer, config, interface/MAC and raw frame send are host boundaries; sent frames are recorded for the differential tests.

## Findings pinned, not fixed

- Any ARP packet poisons the cache: sender IP/MAC are cached
  before op validation, with no check the sender is on-link,
  non-zero or not us; the cached MAC is the Ethernet source,
  not the ARP sender-MAC field, so a mismatch is silently
  resolved in favour of the frame header.
- `lookup` returns pending entries (broadcast MAC) and expired
  entries: it checks neither `pending` nor timestamp.
  `cleanup_cache` never expires pending entries, and nothing
  bounds cache size.
- `send_arp_request` overwrites a resolved entry with a pending
  broadcast entry; frames are 42 bytes (no Ethernet padding to
  the 60-byte minimum -- left to the NIC boundary).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 28 checks, strip recipe in header.
