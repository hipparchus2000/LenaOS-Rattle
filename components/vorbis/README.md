# vorbis — Vorbis I audio decoder

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header; the
imdct-fft sibling built as a module): 28/28 passed 20 Dec 2026
with `~/.cargo/bin/rustc --edition 2021 -O`, on hand-built
Vorbis headers, with the direct and FFT IMDCT tails checked
against the spec formula computed in f64 in the test; the
imdct-fft suite was re-run 21/21. The preflight checker
(`tools/preflight/preflight.py vorbis`) passes clean (1 clause,
0 errors/warnings) — a contract-layer lint, not proof. That
proves the translated bodies behave as the vectors expect —
including the finding pins below; it proves nothing about the
Rattle contracts.

**Headline finding: a short setup header panics instead of
erroring.** A setup packet of 1–6 bytes whose first byte is
0x05 hits the `data[1..7]` slice in the signature check and
panics; empty and wrong-first-byte headers error cleanly, and
the id/comment parsers length-check first. PCM output is also
never clipped to [-1, 1] (max floor over a unit residue peaks
at 15.29; a large codebook minimum at ~1957), trailing bytes
are ignored in headers and packets alike, a codebook with every
entry sparse-unused parses (silent packets decode, nonzero
floors fail at the residue classbook), residue ranges clamp to
the half-block with an oversized partition silently decoding
no residue, and floor-1 y values above the multiplier range
are accepted. Fixing any of this is a LenaOS source change for
Jeff to commission; the translation is verbatim.

Identification/comment/setup headers in both the Ogg
three-packet form and the WebM `A_VORBIS` Xiph-laced
CodecPrivate form; codebooks (ordered/sparse lengths, lookup
types 0/1/2), floor 1 synthesis (floor 0 parsed, named
unsupported at decode), residues 0/1/2, mappings with submaps
and coupling, modes, IMDCT (FFT form via imdct-fft at block
>= 128, direct form below), Vorbis window and overlap-add to
interleaved f32 PCM at the native sample rate. Up to 8
channels; block sizes 64..=8192.

Browser tranche 4c slice 6 (20 Dec 2026), vorbis.rs alone —
the other audio codec, next to the finished Opus chain. A
Rattle userspace library for LenaOS in userspace within
Unix/Linux (Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/vorbis.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,763 lines, md5 `d39657743dde3cacd98790a832234bc8`
  (inventory figure 1,763 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,714 of
  the 1,724 body lines (40–1763) are byte-verbatim in
  `src/lib.rt`, the other 10 documented non-verbatim
  (8 D1, 1 D2, 1 D4). The module doc (1–39) is summarised in
  the header.
- Deviations: D1 `alloc::` → `std::` on the three imports and
  the five `setup_summary` format/String lines. D2
  `super::imdct_fft` → `crate::imdct_fft`, the real sibling
  component from 4c slice 1, not a stub. D4 an `ensures` on
  `ilog` (ilog(0) is 0) plus `#[total]`. (D3/D5/D6 unused:
  nothing stubbed — floor 0 erroring by name is the source's
  own behaviour.)

## Limits and bugs preserved (honest list)

- Short setup header starting 0x05 panics (see headline);
  no PCM clipping; trailing bytes ignored; sparse-unused
  codebooks parse; residue clamp/skip and floor-1 y above
  range accepted as-is.
- Floor 0 packets error by name; more than 8 channels
  rejected at the id header; comment bodies counted, not
  kept (vendor is lossy UTF-8).
- Failed packets advance neither the counters nor the
  overlap state; `reset()` drops overlap, keeps counters.
  First packet yields no output (overlap), as in the
  reference decoder.

## Files

- `src/lib.rt` — the translation (1,823 lines).
- `tests/differential.rs` — 28 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
