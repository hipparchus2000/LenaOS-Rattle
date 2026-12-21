# bundle1 — Bundle 1: privacy switch, WiFi assessment, CalDAV/IMAP sync, maps, LENABAK1 backup, UVC, power policy

**UNVERIFIED — round 36 attempt 6 (21 Dec 2026): the
attempt-5 VM proved build failed with 1 grind
error (`tile_nw_corner-cast-t` step limit);
addressed below, ready for re-proved build,
not yet proved.** Differential tests against
contract-stripped Rust: **154/154 passed** (was 98; the
old strip recipe no longer compiled at all — targets/
unconfined/Drop and the host spin-Mutex unwrap are in
the updated recipe in the test header). LenaOS host
regression `tests/rattle_round36_bundle1_host_test.rs`:
**40/40** (real kernel `bundle1.rs` + real
sha256/chacha20/vault over stub edges; the accessibility
stub deliberately does not set the wake flag back).
Preflight (`tools/preflight/preflight.py bundle1`):
**6 clauses, 0 errors, 0 warnings** — contract lint
only, not proof. Kernel target check
(`cargo +nightly-2025-01-15 check -p kernel --target
x86_64-unknown-none -Z build-std=...`) currently fails
on one error in `browser/wasm.rs` (`f64::rem_euclid`,
another slice's in-flight change), not in bundle1;
bundle1 itself compiles in the host test above.

Source: `kernel/src/common/platform/bundle1.rs` in
`~/workspace/lenaos-bugfix`, 3136 lines, md5
`41119a7d203b2da2bbe2ed01c94d936f`, GUID link
`9a6d4b94-2d01-520c-93b7-041eacc6e8e2` mirrored both
sides; identical modulo D1 alloc/core→std, D2
crate/super/spin→host boundary block, D3 ensures
clauses, D4 Drop derives/`#[unconfined]`. No clause
weakened: the single pre-existing clause (hex length
2×len) is unchanged and true, and no false clause was
found; five were added (`wifi_assessment` 8,
`base64_char` 1, `base64_encode` 4×((len+2)/3),
`backup_nonce` 24, `UvcProbeCommit::to_bytes` 26).
Counted hex/base64 loops (permissions/tls-server
shapes) and a counted host rng `fill_bytes` carry
invariants in `proofs/Invariants.antt`. Saturating
counters throughout the merge/selftest/assembler paths.

## Round 36 attempt 6 (1-error log, not yet re-proved)

The sole attempt-5 error was `tile_nw_corner-cast-t`
(`y as f32`): full-context `grind (with_powers)`
hit the 12,800,000 step limit with all the lon
facts in reach; the other 53 answers closed.
Clamped `y <= 524287` is now restated in src on
fresh alias `y_g` with a negated guard (piper
shape; identity on reachable values, return
dead), the cast reads `y_g`, and the answer is
`grind only (known.if-y_g-le, with_powers)`,
`unfolding fits`, steps 12800000 — no lon/n_tiles
context for grind to drown in. Shaped in src,
mirrored in LenaOS `bundle1.rs` (function
identical modulo std/core, host/crate), no other
answer changed, no clause weakened (6 unchanged).
Differential 154/154, LenaOS host regression
40/40, preflight 6 clauses 0 errors/warnings.
Remaining risk: predicted `known.if-y_g-le`
hypothesis name and whether bound-only grind
closes the exact cast — unverified until the
next VM attempt.

## Round 36 attempt 4 (18-error log, not yet re-proved)

All 18 were grind limits in the tile maths
(step / lemma-instance / case-split / depth), no
label errors, no open goals elsewhere; the other
38 answers closed. Sixteen now follow the piper
attempt-5 shape: each failing op's operand bounds
restated in src on fresh aliases (`x_g`/`n_g`,
`tan_g`/`sec_g`, `y_g`/`ny_g`, `lon_g`/`nlon_g`/
`lon2_g`/`lon3_g`, `t_g`/`nt_g`/`t2_g`/`t3_g`,
`lat_g`/`lat2_g`, `v1_g`/`s1_g` … `v3_g`/`s3_g`,
`result_g`/`fifth_g`/`result2_g`) with single-
variable negated guards, identity on reachable
values (true ranges in src comments; denominators
bounded >= 1, lat in [-2, 2] by atan_approx's own
final guard, which no ensures clause states for
the caller), and the answers grind only those
`known.if-<alias>-ge/le/gt` facts, `unfolding
fits`, steps 12800000. The remaining two,
`tile_for-cast-x`/`cast-y`, were false as stated:
f32 -> i64 is an exact-conversion goal and the
cast-x counterexample has `whole = false` for the
fractional tile coordinate, so both casts now go
through a bit-level `trunc_i64` (pcm/piper pattern,
bit-identical on the guarded finite ranges) and
their answers are dropped (54 answers total).
Shaped in src, mirrored in LenaOS `bundle1.rs`
(functions identical modulo std/core, host/crate,
`#[unconfined]`), no clause weakened (6 unchanged).
Differential 154/154, LenaOS host regression
40/40, preflight 6 clauses 0 errors/warnings.
Remaining risk: predicted `known.if-*` hypothesis
names, whether bounds-only grind closes each op,
trunc_i64's own default-tactic goals, and whether
the added guard branches tip any attempt-3
plain-grind answer downstream — unverified until
the next VM attempt.

## Round 36 attempt 3 (33-error log, not yet re-proved)

Labels fixed per did-you-mean (`tile_for-not_nan_add-y`
-> `add-x`, atan `mul-v` -> `mul-s`); eliminated
answers dropped (`atan add-v-2`, and all
`tile_nw_corner-atan-requires-*` after extraction).
Remaining shaped in src, mirrored in LenaOS
`bundle1.rs` (host crypto here only), no clause
weakened (6 unchanged): manual guards instead of
`clamp()` (opaque ensures, pcm precedent) and
stepwise lets reusing the target name in
tile_for/tile_nw_corner, so each NotNan/cast goal
sees one operation; cos guarded to [0.08, 1]
(true range [0.086, 1]) so tan/sec stay finite
and `tan + sec` cannot be inf + -inf (the one
open tile_for goal); atan extracted to
`atan_approx` and unrolled with literal scale 8
(the closure loop invariant was top, so v/scale
were abstract and all 13 atan grind answers hit
case-split depth); selftest indexing via
get/get_mut (tampered[mid] was false abstractly
for an empty blob, blob[..8] likewise); host
poly1305 chunk copy counted get/get_mut
(chunk.len() <= 16 abstract at the iterator) and
hchacha20 output counted/saturating/get_mut
(enumerate index abstract: overflow/index goals).
The 14 grind answers that failed in attempt 2
(2^z/are_powers terms plain grind did not look
into, plus depth failures) now carry
`with_powers`, `unfolding fits`, steps raised
(ai-math/bundle2 precedent); the 13 answers that
succeeded are unchanged plain grind; new stepwise/
atan_approx goals answered likewise (56 answers
total). Differential 154/154, LenaOS host
regression 40/40, preflight 6 clauses 0
errors/warnings. Remaining risk: predicted
stepwise/atan_approx goal labels and whether
with_powers grind closes the cast/NotNan goals,
unverified until the next VM attempt.

## Round 36 attempt 2 (tactic fixes, not yet re-proved)

All 25 erroring functions addressed; no clause weakened
(6 clauses unchanged). `#[unconfined]` added only where
honest (host-edge orchestration): `tile_for`/
`tile_nw_corner` (host ai::math) and `backup_create`/
`backup_open` (host crypto/vault/rng); callers were
already unconfined. Pure parsers/helpers stay confined
(bluetooth pattern) — unconfined alone does not
discharge tactic goals (`MapPack::tile`/`selftest`
were already unconfined and still errored), so every
goaled site was shaped in code, mirrored in LenaOS
`bundle1.rs` (host-boundary crypto here only):
get()/first() instead of slicing/indexing
(xml_unescape, ical_lines, caldav tag_text,
parse_imap_fetch, MapPack::tile, backup_path_allowed,
imap_tagged_line, selftest, map_pack windows),
saturating/wrapping arithmetic (merge, imap, map_pack
guard, backup_open, uvc offset, host sha bitlen/
chacha counter/poly1305-reduce u128), mask-before-cast
(host quarter indices, fill_bytes, poly1305 casts,
backup_create path_len min), counted throttled_report
0..4 loop + invariant in proofs/Invariants.antt, and
tile float sanitisation (finite/clamped host math,
nonzero denominators, integer n_tiles) plus 44 grind
answers in proofs/Lib.antt for the remaining true
NotNan/cast goals (ai-ask/ai-eval precedent; goals
eliminated by shaping have no answer). Differential
154/154, LenaOS host regression 40/40, preflight
6 clauses 0 errors/warnings.

## Round 36 fixes (both copies)

- **Privacy**: `set_wake_armed(true)` now stores
  WAKE_ARMED=true itself instead of depending on the
  accessibility layer setting it back via `load_privacy`
  (in the real tree it does; the setter logging ARMED
  while `capture_allowed` could still refuse was the
  bug). `privacy_report` no longer says "explicit-only"
  while wake is armed.
- **Plain-HTTP Basic auth gate**: `host_is_local` is a
  strict dotted-quad (exactly 4 decimal octets, no
  leading zeros) plus `localhost`/`::1`. Previously
  `127.0.0.1.evil` counted as local (filter_map parse)
  and would have received credentials over plain HTTP.
- **CalDAV**: `caldav_query_body` XML-escapes start/end
  (attribute injection); multistatus close-tag matching
  is exact-name (`</D:hrefx>` no longer closes href);
  numeric XML entities cannot inject NUL/controls.
- **Index files**: every CalDAV/IMAP index field is
  escaped (`\`, `|`, LF, CR), not just summary/subject —
  a `|`/newline in uid/etag/href/from previously
  corrupted the line or forged entries; mail newlines
  now round-trip instead of becoming spaces. Empty-uid
  cal lines and uid-0 mail lines are skipped on parse.
  Compatibility note: old index files parse as before
  except a literal `\n`/`\r` sequence in a previously
  unescaped field now reads as newline/CR.
- **IMAP**: UID/FLAGS/RFC822.SIZE are searched only
  outside the header literal (a crafted Subject could
  spoof them); a declared literal past the data or the
  sync cap stops the parse instead of pushing a partial
  header; first From/Subject/Date wins; `imap_quote`
  refuses all control characters; the greeting is read
  to its CRLF (split greetings work, bounded); tagged
  completion/OK is a literal-aware line scan (a literal
  containing `\r\nA003 OK` no longer ends the read or
  passes the OK check); the fetch is the most recent
  `count` messages by sequence number from SELECT
  EXISTS (`FETCH first:exists`), not `UID FETCH
  UIDNEXT-count:*`, which fetched fewer than count when
  UIDs were sparse. `sync imap` mistyped port/count is
  a usage error, not a silent 993/50 fallback.
- **Maps**: MapPack entries must lie inside the zoom
  grid (x,y < 2^zoom), be non-empty, not duplicate
  (zoom,x,y), and point after header+index (index bytes
  could pose as a tile); attribution must be valid
  UTF-8 text (was lossy); empty packs refused. PNG
  IHDR length must be 13 and dimensions 1..=8192.
  NaN/inf tile coordinates clamp to 0°; NW-corner
  indices clamp to the edge tile; `maps tile` zoom
  clamps consistently.
- **UVC**: once poisoned (ERR flag, bad header,
  oversize) later payloads of the frame are discarded,
  not appended; two frames completing in one feed
  (FID toggle + EOF) are queued (`take_ready`, bounded
  at 4, oldest dropped counted) instead of the second
  being counted done and discarded — note the xHCI
  caller still only takes the `feed` return, so a
  queued frame surfaces on its next feed; wiring
  `take_ready` there is outside this component. Header
  length must cover claimed PTS/SCR fields; 0×0 frame
  descriptors are skipped; counters saturate.
- **Power**: freq-capped (bit1) alone is Warm and
  soft-temp-limit (bit3) alone is Hot (both previously
  Normal), including with no temperature sensor;
  implausible temperatures (<−40 °C or >150 °C) are
  Unknown, not Normal. Latched bits alone stay Normal.
- **WiFi NVRAM**: duplicate keys refused; an invalid
  `macaddr=` refuses immediately (a later bad one used
  to clear an earlier valid one); keys are
  `[A-Za-z0-9_]`, values control-free; zero/broadcast/
  multicast MACs are not station addresses.
- **Backup**: passphrase minimum is 8 characters (was
  bytes — 3 multibyte characters passed); KDF
  iterations have a 10,000 floor on open (crafted
  iterations=1 archives refused; this code writes
  20,000); exact container length is checked before
  PBKDF2 runs (truncated/padded refuse cheaply);
  `plain_len` < 4 refused; archive paths must be strict
  UTF-8 (lossy could collide two paths onto one restore
  target); file size bounds-checked in u64 before any
  usize cast; create total saturates.

## Residual / not fixed here

- Sync response size caps are still checked after the
  HTTP body is downloaded (the HTTP client owns
  streaming caps; outside this component).
- Passphrase quality beyond 8 characters (entropy) is
  not judged; whole-disk encryption remains out of
  scope by design.
- Settings restore (`platform/mod.rs`) sets
  `wake_armed=on` via `load_privacy` without setting
  the accessibility listen mode, so background capture
  stays refused after reboot until wake is re-armed —
  fail-closed, but the persisted flag and the mode
  disagree; outside this component.
- Host boundary still contains real SHA-256/SHA-1/
  ChaCha20-Poly1305/PBKDF2 and float `sin_cos`/`ln`/
  `exp`/`sqrt` stubs (`host::ai::math`); proved-build
  behaviour there is the main unknown, as is closure
  handling in `imap_sync`/`handle_maps_command`.

## Files
- `src/lib.rt` — translation (3797 lines incl. header
  and host boundary block).
- `proofs/Invariants.antt` — counted-loop invariants.
- `proofs/Lib.antt` — default tactic.
- `tests/differential.rs` — 154 checks, strip recipe
  in header.
