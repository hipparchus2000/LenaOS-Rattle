# ai-knowledge — entropy threshold, seed/indexed knowledge lookup, online fallback

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **61/61 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py ai-knowledge`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/ai/knowledge.rs`, 769 lines, md5
`9fe8ea97c07d9e5a6b2dcb63adb84819`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
Leading module doc (34 lines) summarised here/in the
lib.rt header, not carried. 702 of 735 body lines
byte-verbatim; deviations D1 alloc→std, D2
crate/super/spin/lazy_static→host boundaries, D3 appended
host block (math exp/ln via std boundary, in-memory FS + PagedFile, scripted net config/HTTP, platform save-settings counter; the 12-article seed.lkb corpus is embedded verbatim in place of include_str! (143 lines)),
D4 ensures on threshold (result >= 0.0).

## Findings pinned, not fixed

- Empty/all--inf/all-NaN logits return confident (0.0, 1.0); mixed [0, NaN] poisons to (NaN, NaN). Threshold: negative/NaN/inf ignored, zero allowed, is_high is strict >, zero tokens never high.
- Query terms: stopwords/dedup/cap 12/short terms dropped; matching is substring (`cardif` matches Cardiff); excerpts strip angle brackets.
- Online lookup defaults off; no-network returns none without URLs; HTTP errors -> none; `\u` surrogate pairs are dropped in online JSON extraction; online score is fixed 1000.
- A single-article drop-in /KNOWLEDGE/*.LKB store is below the relevance floor (IDF weights with N=1 make the score threshold unreachable for the tested query); filler articles are needed. Non-.LKB files are ignored.
- `cmd_entropy`/`cmd_know` require rest including the subcommand word; online on/off persists via save_settings but threshold set via command does not save settings.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 61 checks, strip recipe in header.
