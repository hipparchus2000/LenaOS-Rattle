# bundle2-podcast — podcast subscriptions, RSS/Atom/OPML, download/play

**UNVERIFIED — round 28 local prep done, proved build
not yet run** (no VM/SSH in this slice). Differential
tests against contract-stripped Rust (overflow-checks
on): **115/115** (18 original + Jeff boundary
limit-1/limit/limit+1, seeded random 3 good/2 above/
2 below, storage-type boundaries/halfway: resume
seconds 4294966/4294967/4294968/u32::MAX/2/MAX-1/MAX,
RSS+Atom caps 199/200/201, entity codepoints
0x10FFFE/0x10FFFF/0x110000/u32::MAX, feed size
4 MiB-1/4 MiB/4 MiB+1, episode 64 MiB+1, usize::MAX
indices). Preflight
(`tools/preflight/preflight.py bundle2-podcast`):
**PASS, 1 clause, 0 errors/warnings** — contract
lint only, not proof. No clause weakened or
corrected (`make_opml` ensures `length result > 0`
unchanged).

Round 28 tactic (music/facepin/vault patterns):
counted scan loops (`0..len.saturating_add(1)`) in
xml_unescape/tag_text/attr_value/parse_feed
enclosure+link scans/parse_opml, guarded `get()`
slices everywhere (no slice goal rests on a find
result or a digest/hex length), saturating resume
arithmetic, `#[unconfined]` load_config/fetch (IO
callers, as music ensure_scanned / users round 27),
host block trimmed to the surface used (facepin
tactic: spin, boot-disk FS as music proved it,
queued HTTP, hex/notify/music, timer, MP3 probe;
net tcp/udp/dhcp, b64/kv/ipv4 helpers, HMAC, decode/
play_pcm, wall clock removed), host hex_encode in
facepin proved form and host SHA-256 in vault round
26 proved form verbatim, both with invariants in
`proofs/Invariants.antt`. Remaining proof risks:
scan loops carry no invariants (guarded arithmetic
only, music-style omission — tactic may still ask),
`make_opml` length ensures over String::from/push_str,
guarded `Vec::remove(i)`/`q.remove(0)` index goals,
let-else inside counted loops, closure/iterator
surface (any/find/map/split).

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/podcast.rs`, 492 lines at
translation, md5 `64454f598aaca7f7b13d72d2db6c2703`,
read from `~/workspace/lenaos-beta101/slice6-docs`.
Whole file, mostly verbatim; deviations D1 alloc→std,
D2 crate/super/spin edges→host boundaries, D3 appended
host block (in-memory FS/net, recording drivers,
deterministic crypto stubs; SHA-256 boundary copy is
real so vectors check), D4 ensures
`{ length result > 0 }`. Sibling bundle2 modules are
boundaries; each is converted as its own component in
this slice. Round 28 fixes merged back to LenaOS
(GUID line preserved), regression test
`tests/rattle_round28_podcast_host_test.rs` **45/45**,
`cargo check -p kernel` (x86_64-unknown-none,
build-std) exit 0.

## Real bugs found, reproduced before fixing

All reproduced pre-fix on contract-stripped Rust with
overflow-checks on, fixed in Rattle and merged to
LenaOS `kernel/src/common/bundle2/podcast.rs`:

- **`play` resume overflow panic**: position comes
  from /PODCAST.TXT and can be u32::MAX; `resume *
  1000` panicked (`attempt to multiply with
  overflow`, wrapped in release), `resume + played`
  and elapsed subtraction likewise unguarded, and
  play indexed `feeds[feed_idx].episodes[ep_idx]`
  directly. Saturating mul/add/sub, played capped at
  u32::MAX, guarded `get()` lookup now.
- **Attribute shadowing**: attr_value took the first
  substring match, so enclosure `data-url="http://bad"`
  shadowed `url="http://good"` (same data-xmlUrl= in
  OPML — the tail slice hid the preceding name char —
  and data-rel=/data-href= in Atom). Attribute name
  must now start the string or follow whitespace;
  parse_opml also rejects a name char before xmlUrl.
- **Atom uncapped**: 201 entries → 201 episodes where
  RSS caps at 200. Same 200 cap now.
- **Config injection via feed URL**: add_feed accepted
  `http://x/feed.xml\npos=deadbeef:999999`, writing a
  forged resume line into /PODCAST.TXT. http(s)-only
  with no whitespace now; parse_opml likewise rejects
  bare-http prefixes (`httpevil://...` accepted before,
  then never reloaded from config).
- **Phantom elements**: `<itemized>`, `<entrypoint>`,
  `<enclosurex>`, `<linkfoo>` parsed as real
  item/entry/enclosure/link. Tag-name boundary check
  now (scan continues past phantoms).
- **make_opml escaping**: only & and double-quote were
  escaped; `<`/`>` in title/url broke the OPML.
  Escaped now (& first), round-trips.
- **Bad indices played episode 0**: handle_command
  mapped unparsable/overflowing feed/episode indices
  (`play 99999999999999999999999999 0`, `episodes -1`)
  to 0 via unwrap_or(0). Usage error now; empty arg
  still defaults to 0.
- **Duplicate config lines**: load_config kept
  duplicate feed URLs and duplicate pos= keys (first
  position wins on play, duplicates re-saved forever).
  Deduped on load now.

## Findings pinned, not fixed

- Feed/episode parsing is a tolerant XML scan (no DOM): entities/CDATA/namespaces beyond the handled forms can leak through raw, episode identity is a truncated SHA-256 of the guid (8 bytes hex, 8 hex chars in the file name — collisions share a download), a self-closing `<title/>` shadows a later real title, spaces around `=` in attributes (`xmlUrl = "..."`) do not parse, and xmlUrl text in element content can still be picked up.
- Downloads are whole-file in RAM (64 MiB cap, feed 4 MiB cap, both checked only after the whole body is fetched) and MP3-only; resume position is saved from elapsed wall time around blocking playback, so pauses/seeks inside the player would skew it.
- Subscriptions and positions share /PODCAST.TXT; a feed URL containing whitespace is now rejected rather than represented.

## Files
- `src/lib.rt` — translation + round 28 tactic (911 lines).
- `proofs/Invariants.antt` — host SHA-256 + hex_encode loop invariants.
- `tests/differential.rs` — 115 checks, strip recipe in header.
