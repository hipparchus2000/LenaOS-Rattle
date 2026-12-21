# bundle2-selftest — bundle2 in-guest self-test (bundle2test)

**UNVERIFIED — round 32 proved attempt 1: 5 errors;
attempt 2 local fix done, proved build not yet rerun**
(local only in this slice). Attempt 1 errors: `println!`
in `Tally::check` outside `#[unconfined]`; facepin frame
closure `not_nan_add`; `run()` goals (float cast/add in
the other-frames loop, SMB `resp[68..70]`, WireGuard
`wg_kdf` indexing via `make_initiation` and direct,
OSK coordinate overflow, TLS hello length casts,
`frag_len` cast); `frame` body-length cast; `wg_kdf`
counter cast. Attempt 2 fixes, no clause weakened
(`Tally::check` requires/ensures verbatim, now
`#[unconfined]` — ecdsa/net-ntp form): bounded float
operands in both facepin fixture sites (identity on
reachable values, literal per-frame delta instead of
`n as f32`), SMB guard `resp.len() >= 70` (see bug
below), all `wg_kdf` results read via
`get(i).copied().unwrap_or([0u8; 32])` (missing key
fails the leg, never panics), saturating OSK
coordinates, and mask-before-cast at every length/
counter cast (`& 0xff` / `& 0xffff` / `& 0xffff_ffff`,
exact truncating cast, value-identical). Differential
tests against contract-stripped Rust (overflow-checks
on): **181/181** (5 original + Jeff boundary
limit-1/limit/limit+1, seeded random, storage-type
extremes: SHA-256 padding 55/56/57, block 63/64/65,
119/120/127/128/129, BLAKE2s block edges, HMAC key
63/64/65, TLS record 16383/16384/16385, legacy_version
0x0302/0x0303/0x0304, policy path table). Stripped
run(): **24/61 legs pass** against the sibling default
stubs (37 sibling legs fail by design; crypto, policy
and TLS-guard legs pass). Preflight
(`tools/preflight/preflight.py bundle2-selftest`):
**PASS, 3 clauses, 0 errors/warnings** (also with
`--warnings-as-errors`) — contract lint only, not
proof. No clause weakened: `Tally::check` ensures
`pass + fail` grows by exactly 1 is unchanged, with a
new requires (both counters below u32::MAX) stating
the precondition the saturating increments need.
LenaOS regression `tests/rattle_round32_selftest_host_test.rs`
**9/9**; against the pre-fix source it fails 2 checks
(broken policy deletes /users.txt) then panics on the
short handshake response. `cargo check -p kernel`
(x86_64-unknown-none, build-std) exit 0.

Round 32 tactic (podcast/facepin/music patterns):
synced the 4 TLS-server legs and the
`shared_secret_checked` calls added to LenaOS since
translation (57 → 61 checks, run() now in step both
sides, GUID line preserved), host block trimmed to
the surface run() uses (net tcp/udp/dhcp/ip, b64/kv/
ipv4 helpers, dir listing, recording drivers removed;
1,397 → 1,426 lines only because of the TLS sync),
counted loops + guarded indexing in the host crypto/
fake/TLS stubs, SHA-256 in vault round 26 / podcast
round 28 proved form, BLAKE2s in wireguard round 31
proved form (with its `g()` index precondition),
hex_encode / fill_bytes / is_system_path in facepin
round 27 proved form, loop invariants for those four
in `proofs/Invariants.antt`, restoring caller guard
(users round 27 form), faithful write-policy stub.
Remaining proof risks: `run()` is `#[unconfined]` but
its body is large (closures, iterators, `matches!`,
tuple matching, float fixtures) — if unconfined does
not exempt it wholesale, expect a long goal list;
host `matches!` with long string-pattern lists and
`strip_prefix`/`starts_with` chains in the policy
stub; `CallerGuard` manual `Drop` impl (users proved
it); sibling stub enum/struct shapes; BLAKE2s counted
pass loop and HMAC/fake/TLS loops carry no invariants
(wireguard/music proved theirs without).

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/selftest.rs`, 689 lines at
translation, md5 `c2a2dd567b426b14c685da7c180074d7`,
read from `~/workspace/lenaos-beta101/slice6-docs`;
788 lines at round 32, in step with
`~/workspace/lenaos-bugfix`. Whole file, mostly
verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS, sibling stubs, deterministic crypto
stubs; SHA-256/BLAKE2s boundary copies are real so
vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 Tally::check clauses.
Sibling bundle2 modules are boundaries; each is
converted as its own component in this slice.

## Real bugs found, reproduced before fixing

Fixed in Rattle and merged to LenaOS
`kernel/src/common/bundle2/selftest.rs` unless noted:

- **Policy leg could destroy user config**: live
  enforcement attempted a real `delete_file("/users.txt")`
  as User, relying on the policy under test to block it;
  a broken policy deletes the config. Reproduced with a
  breakable-policy stub (seeded /users.txt gone pre-fix).
  Now sacrificial probe writes (`/system/selftest-probe.txt`,
  `/home/user/app.txt`), cleaned up as System if they
  unexpectedly succeed.
- **69-byte SMB response panicked** (attempt 2): the
  negotiate leg guarded `resp.len() > 68` then sliced
  `resp[68..70]`; a 69-byte response crashed instead of
  reporting FAIL. Guard is `>= 70` now. Rattle side
  fixed here; LenaOS merge still needed (local-only
  slice).
- **Short WireGuard response panicked**: the initiator
  leg sliced `resp[12..44]`/`resp[44..60]` before the
  length check inside `mac_ok`; a malformed short
  response crashed the guest instead of reporting FAIL
  (reproduced: range end 44 out of range for len 10).
  Whole verification now gated on `resp.len() == 92`.
- **None panicked instead of FAIL**: vnc keysym (×4),
  ECDSA `sign_p256`, TLS `identity_from_private_key`
  (×2) were unwrapped, and the synced
  `shared_secret_checked` calls used `.expect(...)`.
  All match/`unwrap_or` now.
- **Tally overflow**: `pass += 1` / `fail += 1` panic
  at u32::MAX (prover goal; unreachable via run()'s 61
  checks). Saturating increments both sides + requires
  precondition in the Rattle contract.
- **Dead code**: trailing `let _ = format!("")` kept
  only to use the format import; both removed.
- **Host stub caller guard never restored** (Rattle
  only): after `as_caller(User)` dropped, the caller
  stayed User/App, so later System writes were blocked
  (reproduced pre-fix). Restoring RAII guard now.
- **Host policy stub diverged from LenaOS** (Rattle
  only): case-sensitive (`/USERS.TXT`, `/kernel.elf`,
  `/system`, `/linux/usr/...` not system) yet flagged
  any nested `.gguf`; App caller missed `/COOKIES.TXT`.
  Faithful table now (case-insensitive, root-only
  config files, /data user space, /linux system dirs).

## Findings pinned, not fixed

- run() returns () — pass/fail exists only as printed lines, so no caller can gate on the result programmatically (shell dispatch in bundle2/mod.rs ignores a result).
- In this component every sibling leg is a shape-faithful default stub, so most sibling checks FAIL in the stripped run by design; the real legs are tested in the sibling components. Crypto legs (real SHA-256/BLAKE2s boundary copies), policy legs and TLS-guard stub legs pass.
- Several legs index sibling results behind `&&` length guards (`scaled[0]`, `episodes[0]`, `tiles[0]`, SMB `resp[68..70]`): safe by short-circuit, but `osk_rect` coordinates are added unchecked (touch's proved bounds are the guarantee).

## Files
- `src/lib.rt` — translation + round 32 tactic (1,462 lines).
- `proofs/Invariants.antt` — is_system_path / hex_encode / SHA-256 / fill_bytes loop invariants.
- `tests/differential.rs` — 181 checks, strip recipe in header.
