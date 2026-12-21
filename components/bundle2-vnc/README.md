**PROVED round 35 attempt 2, 21 Dec 2026 — proved build exit 0 on VM.**

# bundle2-vnc — VNC/RFB remote desktop over VeNCrypt/TLS

**UNVERIFIED — round 35 attempt 1 proved build failed
with 11 tactic-goal errors (21 Dec 2026); attempt-2
fixes below, differential+preflight re-run, proved
build not yet re-run (no VM in this slice).**

Attempt-2 fixes (no clause weakened): mask-before-cast
(exact truncation) in convert_pixels, des_encrypt_block,
process_conn ServerInit w/h, build_update count/rect,
service_clipboard length, host ConnectionId::new and
VesaDriver::copy_pixels; scale_channel clamps v to 255
+ saturating_mul (was overflow for v>255, max!=255);
permute guards in_bits>64 (u64 shift overflow);
parse_version_digits saturating mul/add (exact, max
999); changed_tiles loop invariants corrected to
origin+frame+64 — the old bound was false (final tile
step overshoots the frame edge by <64: ry=0,
frame_h=65, ty 64->128 > 65). Core changes mirrored
to LenaOS vnc.rs; host/invariant changes are
component-only.
Differential tests against contract-stripped Rust
(overflow-checks on): **176/176** (22 original, findings
flipped to fixed behaviour, + Jeff boundary
limit-1/limit/limit+1, ~3 seeded-random in range, 2
above, 2 below, type extremes + halfway: u8
bpp/depth/shift, u16 coords/counts, u32
keysym/rect/cut-length, framebuffer dim/pixel caps).
LenaOS host regression
`tests/rattle_round35_vnc_host_test.rs` in lenaos-bugfix:
**111/111**; the same suite pre-fix was **87 pass / 24
fail**, every failure a bug fixed this round.
Preflight (`tools/preflight/preflight.py bundle2-vnc`):
**PASS, 5 clauses, 0 errors/warnings** (was 1 clause, 1
alloc-mul warning) — contract lint only, not proof. No
clause weakened or corrected: the pre-existing
`server_format` ensures was strengthened
(`result.bpp ≡ 32 × result.depth ≡ 24`), four added
(`framebuffer_pixels` Some ≤ 16777216,
`modifiers_from_keys` ≤ 15, `modifier_key_index` ≤ 256,
`scancode_for_ascii` ≤ 57). No false clause found, so no
counterexample correction was needed.

Round 35 tactic (wallpaper/facepin/smb patterns): host
block trimmed to the surface used (dhcp/udp/ip, b64,
kv_set, parse_ipv4, tcp_send_all, notify, music, fake
AEAD/DH/ECDSA, wall clock, vesa drawing, fs dirs/policy
extras removed; host `tcp_recv_available` was the
unbounded pre-round-18 form, now bounded), kv/hex/rng/
boot-disk helpers in proved wallpaper/facepin forms,
`#[unconfined]` on lock/IO callers (enabled, status_line,
start/stop_listening, close_conn, tls_established,
framebuffer_size, snapshot, take_active_conn,
service_clipboard, execute, drop_conn, kick_all_conns,
plus the existing queue_rfb/print_identity/persist/
ensure_identity/init/auth_failed/process_conn/
process_active_message/poll/service_framebuffer/
handle_command), counted loops with unique variable
names and guarded `get()` indexing in the confined core
(convert_pixels, permute, DES, vnc_key, be32,
parse_version_digits, changed_tiles, build_update,
commit_prev), checked/saturating arithmetic throughout,
`proofs/Invariants.antt` with complete counter-bound
records for those functions plus the proved host forms.
Remaining proof risks: `loop` in process_conn
(unconfined), while-loops in changed_tiles/poll,
iterator/closure surface in unconfined callers
(split_once, drain/collect, chars collect), host tcp/fs
BTreeMap surface, `conn.buf.remove(0)`, format! in
status_line/persist paths.

## Round 35 bug fixes (proved pre-fix, fixed both sides)

- **Auth lockout bypass by held connections**: lockout
  was only checked when the client version arrived, so
  up to MAX_CONNS connections held in parallel past that
  point could still try passwords during the lockout —
  and a correct one was accepted. Now revalidated at
  TLS-established and at the Auth stage (rejection during
  lockout does not count, so held connections cannot
  extend it).
- **Auth terms not revalidated / sessions not revoked**:
  a VeNCrypt X509None handshake that had passed subtype
  choice before a password was set still got an
  unauthenticated desktop at ClientInit, and
  setting/clearing/rotating the password or toggling
  none-auth never kicked existing viewers (Active has no
  idle timeout). Now ClientInit revalidates the offered
  subtype, and password set/clear always disconnects all
  connections; none on/off disconnects when it changes
  the offered subtype.
- **Modifier aliasing**: Shift_L/R, Ctrl_L/R, Alt_L/R and
  Super_L/R shared one bit each pair, so releasing one
  side cleared the modifier while the other side was
  still held. Conn now tracks a per-physical-key mask
  (`modifier_key_index`) and derives the shared bits
  (`modifiers_from_keys`).
- **Version parse**: non-digits defaulted to 0, so
  `RFB 003.00x` was accepted as minor 0. Strict 3-digit
  parse (`parse_version_digits`), garbage drops.
- **Pixel format**: depth was unvalidated (depth 0 or
  255 with bpp 32 accepted); now 1..=bpp.
  `convert_pixels` panicked on shift ≥ 32 in a
  directly-constructed format; checked shifts drop the
  channel instead.
- **Tile/update overflow + short slices**:
  `changed_tiles` overflowed on rx+rw near u32::MAX and
  panicked indexing when prev/cur were shorter than
  frame_w*frame_h; `build_update`/`commit_prev` trusted
  rects (header could promise bytes the body could not
  supply, rect count truncated to u16). All saturating/
  guarded; build_update filters invalid rects before the
  header and caps the count at u16::MAX.
- **Framebuffer allocation** (preflight alloc-mul):
  `snapshot` allocated width*height unchecked and
  ServerInit truncated w/h to u16. New
  `framebuffer_pixels` cap (dim ≤ 16384, pixels ≤
  16,777,216, checked multiply) gates ClientInit and
  snapshot; resize is checked before snapshot so an
  over-cap mode drops for reconnect instead of leaving
  the request pending forever.
- **Empty/off-screen update request** was silently
  dropped, leaving the viewer waiting for an update that
  never comes; now answered with an empty
  FramebufferUpdate.
- **Counters/deadline overflow**: fails, clients_total,
  updates_sent, lockout deadline and the input-buffer
  length sum are saturating. TLS-closed Active
  connections with an incomplete message buffered no
  longer sit as zombie viewers. `be16`/`be32`/`permute`
  guarded; `auth_response` unwrap removed.
- **Stale translation**: the .rt copy had dropped the
  `is_established` check in `service_framebuffer`'s main
  update path; re-translated. Cores verified identical
  modulo D1/D2/D3/D4 (unsafe LE fast path in LenaOS vs
  safe loop here is the only other difference).

## Findings pinned, not fixed

- Encrypted-only by design: plain RFB None/VNC-auth types are never offered; X509None (no password) only when explicitly enabled with no password set, and a set password cannot be bypassed via None. Auth failures lock out 30s after 3 fails (constants in file).
- DES challenge-response inside TLS is the RFB password leg: password is truncated/padded to 8 bytes with bit-reversed key bytes (vnc_key), so passwords differing after byte 8 are equivalent.
- TLS private key is persisted in /VNC.TXT config (hex) — same trust level as the boot disk, no whole-disk encryption.
- Clipboard is shared both ways with the viewer (cut text capped 60000 bytes); a connected viewer can read/write the LenaOS clipboard.
- Framebuffer updates are tile-based (64px) with a 100ms minimum update interval; MAX_CONNS=4 but a non-shared session kicks the previous viewer.
- SetEncodings lists over 256 entries drop the viewer (pinned cap, tested at 255/256/257).

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/vnc.rs`, 1835 lines at
translation, md5 `b3b7205179e6cdeba573cdf545dac2b3`,
read from `~/workspace/lenaos-beta101/slice6-docs`.
Whole file, mostly verbatim; deviations D1 alloc→std,
D2 crate/super/spin edges→host boundaries, D3 appended
host block (in-memory FS/net, recording drivers,
deterministic TLS stub — consistent fake, not
cryptography), D4 ensures clauses. Sibling bundle2
modules are boundaries; each is converted as its own
component. Round 35 fixes merged back to LenaOS (GUID
line preserved both sides), regression test
`tests/rattle_round35_vnc_host_test.rs` **111/111**.
No kernel cargo check run (coordinator's step); host
test compiles the real module with stubs.

## Files
- `src/lib.rt` — translation.
- `proofs/Lib.antt`, `proofs/Invariants.antt` — proof
  entry + loop invariants.
- `tests/differential.rs` — 176 checks, strip recipe in
  header.
