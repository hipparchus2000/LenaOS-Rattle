# net-arp — ARP cache, request/reply, resolve

**PROVED (round 13, 21 Dec 2026)** — `bazel build
//net-arp/proved:net_arp` exit 0 on the Hetzner VM
(~/lena-float tree), unproved `//net-arp:net_arp` also exit 0.
Census13's 6 errors fixed honestly: `resolve` wait is now a
counted loop (1000 attempts) with `saturating_sub` deadline,
`cleanup_cache` age is `saturating_sub` (future timestamp =
age zero), host `Ipv4Address::format` is manual digits (was
`format!`, no length bound for the prover) with loop invariant
`pos ≤ i * 4` in `proofs/Invariants.antt`, and host
`poll`/`sleep_ms`/`advance` use `saturating_add`. The
resolve/cleanup fixes are merged into LenaOS Rust
(`~/workspace/lenaos-bugfix/kernel/src/common/net/arp.rs`,
not pushed). Differential tests against contract-stripped
Rust: **34/34 passed 21 Dec 2026** (28 original + format,
future-timestamp cleanup, saturating timer).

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

Fixes for the above are LenaOS source changes for Jeff to
commission; translation is otherwise verbatim apart from the
round-13 arithmetic/loop fixes noted at the top.

## Files
- `src/lib.rt` — translation.
- `proofs/Invariants.antt` — `pos ≤ i * 4` for IPv4 format.
- `tests/differential.rs` — 34 checks, strip recipe in header.
