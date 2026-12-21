# bundle2-wireguard — WireGuard inbound VPN responder

**PROVED round 31, 21 Dec 2026** — `bazel build
//bundle2-wireguard/proved:bundle2_wireguard` EXIT:0 on the
Rattle VM (build `~/lena-build`, synced only this component
to `bundle2-wireguard{,/proved}`). Proved count 71 -> 72/124.
Differential tests against contract-stripped Rust: **41/41**
(was 24/24). Preflight: 3 clauses, 0 errors/warnings.
LenaOS host regression test
`tests/rattle_round31_wireguard_host_test.rs`: **71/71**
(45 pass / 18 fail pre-fix, all 18 bug-related).

Attempts: baseline proved = 1 parse error (`result()` in the
single ensures, also sign-flipped vs documented intent;
restored stronger documented form, not weakened). Clause
syntax fixes -> 19 errors (kdf Vec indexing/cast, handshake
in-bounds, transport length goal, replay loop bounds,
handle_packet/send_inner counter overflows, 12 host-stub
goals). Fixes -> 4 errors (poll slice fit, replay/hex loop
invariants, start_listening IO) -> EXIT:0. One further
rebuild after host bind-failure injection stub added.

## Real bugs fixed (both sides, verify-before-fix)

- Reserved bytes nonzero accepted in handshake initiation
  and transport header (type word is u32 LE 1/4) — reject.
- Transport counter >= REJECT_AFTER_MESSAGES
  (2^64-2^13-1) accepted; send_counter += 1 could wrap
  and reuse AEAD nonce — refuse both directions at limit.
- allowed_ips prefix > 32 accepted (config + setpeer),
  silently routed as /32 while status/persist showed /99
  — `parse_allowed` validates 0..=32, rejects whole value.
- setpeer invalid allowed-ips/preshared arg silently kept
  old value under new peer key — validate all, then mutate.
- last_timestamp not persisted (captured initiation
  replayed after reboot replaced session/endpoint) and
  not reset on genkey/setpeer (old peer's timestamp
  blocked new peer) — persisted in /WG.TXT after each
  handshake, loaded in init, reset on genkey/setpeer.
- Config port=0 accepted (bind udp/0) — falls back default.
- start_listening ignored udp::bind failure, marked
  listening so enable never retried — only on Ok.
- Stat counters (drops/handshakes/rx/tx/hs_count) += 1
  overflow goals — saturating_add.
- Replay `started` derived from global rx_packets —
  per-session `replay_started` flag (latent fragility;
  shown equivalent before, now explicit).
- Rattle drift: ee/se (and es/ss) zero shared secret now
  via `shared_secret_checked`, mirroring LenaOS.
- poll slice bound `min(n, buf.len())` defensive guard.

Proof-shape only (Rattle): kdf -> kdf1/kdf2/kdf3 tuples
(same outputs), aead_encrypt length ensures, padding via
resize, counted while loops + `proofs/Invariants.antt`
(replay i<=32, hex_decode i<=len), host-stub saturating/
wrapping/masked-cast fixes, `#[unconfined]` poll/
start_listening.

## Findings pinned, not fixed (policy limits)

- One peer, IPv4 inner packets only, no cookie replies
  under load (mac2 accepted as zero; handshake port
  rate-limited instead) — header-stated limits.
- Private key lives in /WG.TXT on the boot disk in
  base64 (same trust level as the disk; no whole-disk
  encryption). last_timestamp now also lives there.
- Roaming: endpoint updates on authenticated packets.
- Session established_ms recorded but never read: no
  session age/rekey timeout enforced in this file.
- Transport pads inner packets to a 16-byte multiple;
  replay window 2048 counters, replay_check marks on
  first sight (dropped-after-marking packet cannot be
  retransmitted with same counter — WireGuard-normal).
- Inner dst not checked against tunnel_ip;
  process_ipv4_packet does not forward, so peer reaches
  local services only. Observed, not changed.

## Files
- `src/lib.rt` — translation + host boundary block.
- `proofs/Lib.antt`, `proofs/Invariants.antt`.
- `tests/differential.rs` — 41 checks, strip recipe in header.
