# net-dhcp — DHCP client, lease renewal

**PROVED 21 Dec 2026 (round 26)** — `bazel build
//net-dhcp/proved:net_dhcp` exit 0 on the Rattle VM
(`~/net-dhcp-r26b.log`), no push. Differential tests
against contract-stripped Rust (overflow-checks on):
**158/158** (32 original + Jeff boundary/seeded-random/
type-boundary checks). Preflight PASS, 2 contract clauses.
No clause weakened: the is_bound bool-dichotomy tautology
was corrected from `+` (Nat addition in clauses; type
error expected ℕ / got Type 0) to the sum/disjunction
shape `⊎` used in proved ecdsa/rsa/bignum — is_bound takes
no argument and reads global state, so no bound can be
stated there; the meaningful clause is valid_reply
true → length ≥ 240, kept as-is. Host fill_bytes was
rewritten in the counted form of proved net-dns/net-ntp
(chunks_mut gave no chunk.len() ≤ 8 fact for the index
goal; same random_u64 consumption order).

Round 26 tactic (round 24/25 method, as proved net-tcp):
counted loops throughout (ipv4_checksum word pairs +
8-step fold, parse_offer/parse_ack option walks bounded
by data.len()+1), wrapping u64 checksum accumulator,
mask-before-cast (checksum, IP/UDP length fields, XID),
saturating lease/renew times, backoff and elapsed-time
subtractions, option-length check rewritten overflow-free
(len > remaining-2), payload > 65507 rejected before the
u16 length casts, manual-digit Ipv4Address::format with
loop invariant `pos ≤ i*4` in `proofs/Invariants.antt`,
masked MacAddress hex digits, `#[unconfined]` send_dhcp_packet
(host send edge) + host poll/sleep_ms/advance (start_dhcp,
send_discover/request, process_dhcp_packet, parse_ack and
tick were already unconfined).

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/dhcp.rs`, 628 lines, md5
`d6a4421014724d6a6c2177e540c17607`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
Deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 ensures clauses (structural bounds only).
Raw frame send, UDP bind, timer, RNG and config-apply are host boundaries; poll injects scripted OFFER/ACK packets into process_dhcp_packet, as the RX path would.

## Real bugs found, reproduced before fixing (Rattle only)

- Zero-length message-type option (53, 0): the parser read
  the following byte as the type — panicking at buffer end
  (index 242 of 242, reproduced), or smuggling an OFFER/ACK
  (53,0,2 accepted as an offer, reproduced). Both parsers
  now require len ≥ 1.
- Lease times `now + lease_secs * 1000` overflowed
  (panic with overflow checks, reproduced with lease
  u32::MAX at now = u64::MAX-1000 ms). Now saturating
  add/mul for lease-end and renew-at.

Hardening, not reachable bugs (internal callers pass
~260-byte payloads and a 20-byte header): ipv4_checksum
u32 accumulator would overflow past ~128 KiB of 0xFF
(now wrapping u64, same folded checksum); send_dhcp_packet
u16 length casts truncated for payload > 65507 (now
rejected with PacketTooLarge).

**LenaOS merge needed (not done here):** the two bug fixes
above in `kernel/src/common/net/dhcp.rs` — len ≥ 1 guard
on the message-type option in both option parsers, and
saturating lease/renew arithmetic. The checksum/payload
hardening is optional parity.

## Findings still pinned, not fixed

- State is `static mut` globals in the LenaOS source
  touched from process/tick/start with no synchronisation
  (Mutexes in this translation).
- An ACK's yiaddr and server are not checked against the
  offer/request: any valid-xid ACK binds whatever address it
  carries. An offer with no server-id (0.0.0.0) is accepted.
- Lease 0 leaves lease/renew times unset (or stale from a
  previous lease), so tick may never renew or expire; a lost
  renewal ACK is not retried until lease expiry (renew-at is
  cleared before the ACK).
- Renewal re-REQUESTs the last offer's IP broadcast with no
  ciaddr; DECLINE/RELEASE are defined but never sent; a
  failed start leaves state Selecting.

## Files
- `src/lib.rt` — translation + round 26 tactic (962 lines).
- `proofs/Invariants.antt` — format loop invariant.
- `tests/differential.rs` — 158 checks, strip recipe in header.
