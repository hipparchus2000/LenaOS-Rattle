# net — network stack core, interface registry, packet pump

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **33/33 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py net`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice E (20 Dec 2026). Source: `kernel/src/common/net/mod.rs`,
551 lines, md5 `d2ea8ed7bdfb38d82ebb7b5181587234`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
523 of 551 lines byte-verbatim; deviations D1 alloc/core→std,
D2 crate/spin/lazy_static→host boundaries, D3 appended host block
(recording drivers/dhcp/ip/arp/tcp/udp stubs), D4 ensures on
`interface_count`. Siblings `ntp`/`dns`/`socket`/`http` are
placeholder modules (socket/http converted separately as
net-socket/http-client).

## Findings pinned, not fixed

- `Ipv4Address::format` returns a zero-padded 15-byte buffer;
  trailing NULs reach callers (`set_config`/`print_stats` print
  them, visible in the differential output).
- Registry lock is held across driver `send`/`receive`/`name`/
  `mac_address` calls (reentrancy/deadlock surface with a
  spinlock); no unregister, no duplicate registration check,
  default interface is simply the first registered.
- `poll()` truncates frames at a 2048-byte buffer, caps at 32
  packets per interface per call, and would slice-panic if a
  driver returned `n > 2048`.
- `process_packet` ignores the destination MAC (frames for other
  hosts accepted), drops IPv6 and unknown ethertypes silently,
  and `IN_PACKET_PROCESSING` is not reentrancy-safe (a nested
  call clears the flag for the outer call) nor panic-safe.
- `NetworkConfig::is_configured` checks only `ip != 0`;
  `set_config` validates nothing (netmask/gateway/DNS arbitrary).
- `init()` initialises only `drivers`; tcp/udp/dhcp/dns/socket/
  http get no init call from this file.
- `NetError::Success` sits in the error enum; `Ipv6Address` has
  no `as_bytes`/`format`.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 33 checks, strip recipe in header.

## Round 20 proved-log fixes (21 Dec 2026, local only)

First proved build: 5 errors. Fixes, behaviour identical
(differential **37/37** rerun): poll inner loop typed
`0usize..32` and invariant strengthened to
`processed ≤ idx*32 + _pkt` (the old
`processed ≤ (idx+1)*32` was not preserved -- at the bound
one more packet broke it in the abstraction); host stub
init/tick/print_stats (tcp+udp) `#[unconfined]` plus
saturating counter adds (either alone discharges the
u32 overflow goals; saturating keeps the bodies provable
if unconfined callers cascade into poll). No contract
weakened.

## Round 22 proved-log fixes (21 Dec 2026, local only)

Round 21 log: 1 error -- poll calls host dhcp::tick, which
may do any IO. Fix: `#[unconfined]` on poll, ensures kept
as stated; no in-component caller, cascade stops there
(other components call their own host poll stubs). No
contract weakened. Jeff seeded samples added (fixed seed:
EtherType/IpProtocol full-type vs reference + boundaries/
midpoints, seeded subnet/Port, poll drain cap in/above):
differential **88/88**. Preflight PASS.
