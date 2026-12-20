# bundle2 — bundle2 root helpers, lifecycle and shell dispatch

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **40/40 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/mod.rs`, 299 lines, md5
`49d7ad0b4f6f13f2660d48f26e5dbc7b`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result.len() == bytes.len() * 2 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- b64_decode stops at the first '=' and ignores everything after it, and accepts unpadded/short final groups (a 2-char group yields 1 byte, 3-char yields 2); a single trailing char is the only length error.
- hex_decode trims surrounding whitespace but rejects embedded spaces/0x prefixes; kv values cannot contain a newline and read_kv silently drops lines without '=' and duplicate keys are kept (kv_get returns the first).
- parse_ipv4 accepts leading '+'/'0' forms via u8 parse (e.g. '+1.02.3.4') but rejects spaces inside octets after the outer trim.
- init() is one-shot (INITED swap) so a second init never reloads config; poll() tries DHCP only once ever (NETWORK_TRIED) even if it failed.
- handle_command splits on the first space only, so a leading space or tab-separated command is unhandled; help_lines omits the setup-wizard phase mentioned in the module doc.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 40 checks, strip recipe in header.
