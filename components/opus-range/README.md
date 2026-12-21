# opus-range — Opus range (entropy) decoder (RFC 6716 §4.1)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 28/28
passed 21 Dec 2026 (round 14: counted loops, wrapping/
saturating arithmetic, normalize invariant + ensures;
the two finding pins now assert the fixed behaviour) with `~/.cargo/bin/rustc --edition 2021 -O`.
That proves the translated bodies behave as the vectors
expect — including the finding pins below; it proves
nothing about the Rattle contracts.

**Headline findings (fixed in Rattle round 14, 21 Dec 2026;
LenaOS merge pending): `icdf` did not validate `ftb`, and
`bits(32)` corrupted subsequent raw-bit reads.** Unlike
`decode_bin`/`bit_logp` (both reject > 16 with the error
flag), `icdf(table, 32)` shifts by 32 — masked to 0 in the
-O stripped build, so it decodes a symbol with `r = rng`
and sets no error (it would panic with overflow checks
on). `bits(32)` returns the right 32 bits but the
`end_window >>= 32` clear is likewise masked to 0, so the
next `bits(8)` re-reads the low byte of the same 32 bits
instead of the next byte from the frame end. Also pinned:
`bit_logp(0)` always returns true and consumes nothing;
unterminated/empty icdf tables flag the error and return
the last index with decoding continuing; invalid parameters
flag and consume nothing. Fixing any of this is a LenaOS
source change for Jeff to commission; the translation is
verbatim.

This is the entropy layer both Opus sub-codecs share:
initialisation/renormalisation (`rng > 2**23` invariant,
zero-fill past the frame), symbol decode/update, the
`decode_bin`/`bit_logp`/`icdf`/`icdf16` alternate methods,
raw bits packed backwards from the frame end, uniform
integers, and `tell`/`tell_frac` bit accounting. One frame
per decoder; the bytes are borrowed.

Browser tranche 4c slice 1 (20 Dec 2026). A Rattle
userspace library for LenaOS in userspace within Unix/Linux
(Hurd-style); no syscalls, no I/O, no dependencies.

## Provenance

- Source: `kernel/src/common/browser/opus_range.rs` in
  LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  389 lines, md5 `9a1d173338849ecbc0d2e1650ce52952`
  (inventory figure 389 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 332 of
  the 336 body lines (54–389) are byte-verbatim in
  `src/lib.rt`, the other 4 documented non-verbatim
  (1 D6 widening, 3 D4 contract-clause signature lines).
  The module doc (1–53) is summarised in the header.
- Deviations: D4 three ensures clauses (`new` rng bound,
  `rng()`/`error()` field identity) + 2 `#[total]`;
  RFC 6716 conformance is **not** claimed in contracts.
  D6 widening: `ilog`. (D1/D2/D3/D5 unused.)

## Limits and bugs preserved (honest list)

- `icdf`/`icdf16` ftb was unvalidated and `bits(32)` did
  not clear the window; both fixed in Rattle round 14
  (ftb > 16 flags error, returns 0; window cleared),
  LenaOS merge pending (see headline).
- `bit_logp(0)` always true, free. Error-flag-and-continue
  throughout: corrupt input zero-fills and decoding
  proceeds so callers can conceal — the source's design,
  preserved, but callers must check `error()`.
- Raw bits over-read past the frame flags the error but
  still returns zero-filled bits; `uint` out-of-range
  saturates to `ft - 1` with the flag set.

## Files

- `src/lib.rt` — the translation (425 lines).
- `tests/differential.rs` — 27 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
