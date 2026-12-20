# bundle2-podcast — podcast subscriptions, RSS/Atom/OPML, download/play

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **18/18 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-podcast`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/podcast.rs`, 492 lines, md5
`64454f598aaca7f7b13d72d2db6c2703`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result.len() > 0 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Feed/episode parsing is a tolerant XML scan (no DOM): entities/CDATA/namespaces beyond the handled forms can leak through raw, and episode identity is a truncated SHA-256 of the guid (8 bytes hex).
- Downloads are whole-file in RAM (64 MiB cap, feed 4 MiB cap) and MP3-only; resume position is saved from elapsed wall time around blocking playback, so pauses/seeks inside the player would skew it.
- make_opml escapes only & and double-quote in title/url (not <, >, or single quote); parse_opml round-trips its own output (selftest) but foreign OPML with single-quoted attributes may not parse.
- Subscriptions and positions share /PODCAST.TXT; a feed URL containing a newline cannot be represented.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 18 checks, strip recipe in header.
