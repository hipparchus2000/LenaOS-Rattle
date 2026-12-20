# opus-hybrid — unified Opus PCM decoder (RFC 6716 §4.5)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header, which builds
the ten SILK/CELT sibling components as modules exactly as
hkdf builds sha256): 20/20 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`, including a sweep over
all 32 TOC configurations. That proves the translated bodies
behave as the vectors expect — including the finding pins
below; it proves nothing about the Rattle contracts.

**Headline findings: starved frames decode on with no error
flag, and PLC silently clamps its channel count.** A 1-byte
hybrid frame still yields the full 960 samples; an all-0xff
full-band hybrid frame peaks at 1.08, outside [-1, 1] (no
clipping anywhere). `decode_plc`/`decode_plc_dtx` clamp
channels to 1..=2 (0 → mono, 3 → stereo output) instead of
erroring. PLC with no history is counted silence of exact
length, never invented signal; DTX empty frames decode to
comfort/silence of TOC duration and do not count as mode
transitions; FEC on CELT-only, empty, multi-frame or no-LBRR
packets errors by name appending nothing. Fixing any of this
is a LenaOS source change for Jeff to commission; the
translation is verbatim.

This is the one decoder for every mode: hybrid frames decode
SILK below the 8 kHz crossover and CELT bands 17..19/21 above
it on the same range decoder, summed at 48 kHz, with
redundancy cross-fade (§4.5.1), LBRR FEC recovery (§4.2.5),
PLC/DTX concealment and §4.5 mode-transition resets. Landing
it completes the Opus chain — no D3 stub remains; the
single-mode CeltPcmDecoder/SilkPcmDecoder still error by name
on other modes, exactly as the source does, and their
README/header boundary notes were updated in this slice.

Browser tranche 4c slice 5 (20 Dec 2026), with webm. A Rattle
userspace library for LenaOS in userspace within Unix/Linux
(Hurd-style); no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/browser/opus_hybrid.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  1,174 lines, md5 `335128ef60626c937631faceba2ccbf2`
  (inventory figure 1,174 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 1,002 of
  the 1,018 body lines (157–1,174) are byte-verbatim in
  `src/lib.rt`, the other 16 documented non-verbatim
  (1 D1, 13 D2, 2 D4). The module doc (1–156) is summarised
  in the header.
- Deviations: D1 `alloc::` → `std::`. D2 cross-file
  dependencies as documented boundaries — opus, opus-range,
  opus-celt-energy, opus-celt-synth, opus-silk and
  opus-silk-synth are real sibling components from slices
  1–4, not stubs; sibling linking spelling is the
  compile-later question shared with hkdf/tls-server.
  D4 requires on `decode_plc`/`decode_plc_dtx` stating
  channels 1..=2; RFC conformance is **not** claimed.
  (D3/D5/D6 unused.)

## Limits and bugs preserved (honest list)

- Starved/corrupt frames decode on with no error flag (see
  headline); output is never clipped to [-1, 1].
- PLC channel count clamped silently; D4 requires state the
  domain instead of fixing the code.
- PLC is extrapolation, not recovery (source's own honest
  limit); hybrid FEC recovery is SILK low band only.
- No audio sink / A/V sync here; the linking media server
  owns output.

## Files

- `src/lib.rt` — the translation (1,101 lines).
- `tests/differential.rs` — 20 checks; strip recipe (with the
  ten siblings) in its header. Generated `tests/lib.rs`
  deleted after each run.
