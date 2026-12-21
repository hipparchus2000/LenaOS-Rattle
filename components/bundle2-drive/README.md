# bundle2-drive — Google Drive encrypted mirror

**UNVERIFIED — round 34 attempt 1 ran on the VM and
failed with 6 tactic errors** (same_origin,
json_string, resumable_session, download, host rng
fill_bytes, host vault fake_hash; log
`/tmp/r34logs/bundle2-drive.log`); fix iteration done
locally, attempt 2 not yet run (no VM/SSH in this
slice).
Differential tests against contract-stripped Rust
(overflow-checks on): **68/68** (40 original, findings
flipped to fixed behaviour, + Jeff boundary
limit-1/limit/limit+1, seeded random in range,
storage-type boundaries/halfway: resume offset
usize::MAX-1/MAX, content-range end total-1/total,
expires_in u64::MAX, manifest sha length 63/64/65).
Preflight (`tools/preflight/preflight.py
bundle2-drive`): **PASS, 1 clause, 0 errors/warnings**
— contract lint only, not proof. No clause weakened
or corrected (`default_enabled` ensures
`result ≡ false` unchanged).

Round 34 attempt-1 fixes (13 goals, no clause
weakened): same_origin origin slice -> guarded
`base.get(..origin_end)` match (podcast pattern; no
slice goal rests on find); json_string surrogate-pair
filter/and_then closure indexing `s[2..6]` -> explicit
match + guarded `s.get(2..6)` (closure FnOnce
precondition was the goal); resumable_session +
download `stalls += 1` (9 overflow goals) ->
`stalls.saturating_add(1)` at all 10 sites (reachable
stalls <= 4096 iterations, so behaviour identical);
host fill_bytes/fake_hash -> bundle2-facepin proved
forms verbatim (masked casts, guarded get_mut;
byte-identical output) with facepin counter-bound
invariants added to `proofs/Invariants.antt`.
Differential re-run **68/68**, preflight re-run
**PASS, 1 clause, 0 errors/warnings**; generated
`tests/lib.rs` deleted.

Round 34 tactic (wallpaper/music/podcast patterns):
host block trimmed to the surface used (spin,
boot-disk FS in wallpaper proved form, queued HTTP
with headers, kv/hex helpers in wallpaper/facepin
proved forms, notify, timer, rng, fake vault;
tcp/udp/dhcp/b64/ipv4/music/x25519/chacha/ecdsa/
HMAC/wall-clock removed), host SHA-256 in vault
proved form verbatim with invariants in
`proofs/Invariants.antt`, `#[unconfined]` on
lock/IO/println callers (persist, is/set/toggle
enabled, status/settings, http/http_full,
upload_status_query, unlock; init/ensure_access_
token/drive_search/resumable_*/download/vault_
secret/sync/restore/handle_command already were),
counted JSON scan loops with guarded `get()` slices,
checked/saturating arithmetic throughout. Remaining
proof risks: scan/iterator loops without invariants
(music-style omission — tactic may still ask),
`Vec::remove(0)` in host HTTP queue, closure/
iterator surface (split_whitespace, retain, any,
filter, map/collect in form()), `parts[0]` in
is_config_path after a length check, host fake_xor
indexing `stream[i % 32]` (fake_hash now guarded).

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/drive.rs`, 1430 lines at
translation, md5 `3a66cbb2d500a1c7346bf9b65687f1af`,
read from `~/workspace/lenaos-beta101/slice6-docs`.
Whole file, mostly verbatim; deviations D1 alloc→std,
D2 crate/super/spin edges→host boundaries, D3 appended
host block (in-memory FS/net, recording drivers,
deterministic crypto stubs; SHA-256 boundary copy is
real so vectors check, AEAD/PBKDF2 stubs are
consistent fakes, not cryptography), D4 ensures
`{ result == false }`. Sibling bundle2 modules are
boundaries; each is converted as its own component.
Round 34 fixes merged back to LenaOS (GUID line
preserved; cores verified identical modulo
translation edges), regression test
`tests/rattle_round34_drive_host_test.rs` **25/25**.
No kernel cargo run in this slice (coordinator's
call).

## Real bugs found, reproduced before fixing

All reproduced pre-fix on contract-stripped Rust
with overflow-checks on (the pinned findings below
were the starting list), fixed in Rattle and merged
to LenaOS `kernel/src/common/bundle2/drive.rs`:

- **Plaintext client secret at rest**: setup before
  first unlock persisted `client_secret=` in
  /DRIVE.TXT. Persist now never writes it; RAM-only
  until first unlock vaults it (setup must be re-run
  after a reboot preceding first unlock; a legacy
  plaintext entry disappears at the next persist).
- **api_base token redirection**: any override was
  honoured, sending OAuth grants/bearer tokens to
  that endpoint in clear or otherwise. Loopback-only
  now (http/https, localhost/127.0.0.1/[::1], no
  userinfo/query/fragment), refused at the `apibase`
  command and dropped at config load; `endpoints()`
  falls back to Google on anything invalid. A LAN
  mock server would now be refused — local mock only,
  as the command always claimed.
- **Resumable session URI**: only an https downgrade
  was refused, and only on https bases; an off-origin
  redirect leaked the bearer-equivalent session.
  Same scheme+authority as the upload base now.
- **JSON key matching**: `json_string`/`json_u64`
  found the first `"field"` anywhere, including
  inside a string value (escaped quotes), so a
  crafted note field could shadow `access_token`.
  Proper string-token scan now (nested keys still
  found for Drive `files[0].id`); `\b`/`\f` accepted,
  surrogate pairs combined (lone surrogate still
  `?`), `json_u64` requires a JSON delimiter
  (`3600.5`/`3600e3` rejected).
- **expires_in overflow**: `now + expires*1000`
  panicked/wrapped at u64::MAX in both token paths.
  Capped at one day, saturating arithmetic.
- **Range parsing**: `resume_offset` accepted any
  `x-N` (now strict `bytes=0-N`); `parse_content_
  range` accepted end<start, end>=total, total=0
  (now validated), and download could append past
  the declared total (capped). Download size cast
  `as usize` could truncate (now `try_from`).
- **Manifest injection**: sha256 was not escaped;
  lookup accepted any sha/remote. Escaped now;
  lookup requires 64 hex chars and a plain remote
  file name (no `..`/separators/query characters).
- **Mirror list / config path**: any `mirrorXYZ`
  config key became a mirrored path (now
  `mirror<digits>` only), and /DRIVE.TXT itself
  could be added, loaded, or restored over (lexical
  normalisation, case-insensitive; refused in all
  three). Drive query literals now escape
  folder_id/remote; server/config IDs are validated
  (bounded, `[A-Za-z0-9_-]`) before persist/query,
  so a crafted ID cannot inject a config line.
- **Partial credential state**: salt without
  verifier (or blobs without either) silently
  re-established under any passphrase, orphaning
  stored blobs. Refused now. Re-init also re-locks
  (no stale key/token/salt). Re-running `setup`
  invalidates the old client's refresh token,
  access token, pending device code and folder;
  `lock` clears the pending device code; empty
  token/device-code fields are rejected; an upload
  returning no usable file ID is a failure, not
  `Some("")`.

## Findings pinned, not fixed

- JSON extraction is still a scanner, not a parser: the first real key at any depth wins, so a nested object shadowing a top-level field (e.g. `{"x":{"id":"fake"},"id":"real"}`) still returns the nested value; malformed JSON can false-positive a key-shaped string followed by a colon.
- `manifest_lookup` matches the first entry with that path; duplicate-path manifests are not rejected (restore still SHA-256-verifies before writing, so the failure mode is a refused restore).
- Drive search takes the first of up to 10 results; multiple same-name folders/files are not disambiguated.
- Sync/restore trust the cached access token from a state snapshot; there is no mid-transfer lock check (single-threaded shell assumption).
- The client secret is RAM-only before first unlock, so setup-then-reboot loses it by design.

## Files
- `src/lib.rt` — translation + round 34 tactic.
- `proofs/Invariants.antt` — host SHA-256, hex_encode, rng fill_bytes + vault fake_hash loop invariants.
- `tests/differential.rs` — 68 checks, strip recipe in header.
