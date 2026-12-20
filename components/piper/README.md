# piper — VITS speech-out (Piper voice inference)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used, nothing pushed. The
differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 82/82
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`
under `timeout 60`. That proves the translated bodies behave
as the vectors expect — including the finding pins below; it
proves nothing about the Rattle contracts.

Next-tranche component (20 Dec 2026): the in-tree Piper/VITS
inference (text → phoneme ids → transformer encoder → SDP
duration predictor → coupling flow → HiFi-GAN decoder → PCM)
as a Rattle userspace library for LenaOS running in userspace
within Unix/Linux (Hurd-style). No syscalls; the linking
server owns the model file, clock, audio device, filesystem
and formant fallback, and hands this component a parsed model
plus callbacks (`Host`).

## Provenance

- Source: `kernel/src/common/ai/piper.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 1446 lines.
- Converted: **the whole file** — phoneme-id mapping
  (`fallback_id`/`map_id`/`is_vowel`/`ipa_for`/`text_to_ids`),
  small maths (`sigmoid`/`tanh_f32`/`gelu`/`leaky`/`softplus`),
  `spline_inverse`, the model (`Piper::open` as `from_host`,
  `tensor_idx`/`weight`/`weight_opt`/`conv`/`conv_transpose`/
  `layer_norm`/`dds`/`text_encoder`/`conv_flow`/`sdp`/
  `wavenet`/`flow_reverse`/`decoder`), `SynthOut`, and the
  public shell (`evict_cache`/`preload`/`resident_bytes`/
  `synthesise`/`speak`/`set_voice_model`/`voice_model`/
  `speak_reply_if_enabled`/`cmd_piper`/`cmd_pipervoice`/
  `cmd_pipertest`) behind the Host boundary. Extraction was
  mechanical (asserted substitutions); a line check confirms
  every source line not verbatim in `src/lib.rt` (157 of 1396
  non-blank) is one of the deviations below (println→log,
  pub widening, alloc→std, watchdog counter, boundary paths,
  global-state/clock/shell signatures).
- Omitted: nothing from piper.rs. GGUF parsing, the formant
  synth, audio playback and file writing are host boundaries,
  not conversions (below).
- Deviations:
  - D1 Stream/model: `GgufStream` → `HostModel` from
    `Host::load_model` (metadata + tensors as
    name/dims/ty/bytes). `get`/`get_u32`/`get_string`
    duplicated-from gguf.rs (first key wins, Uint truncates
    u64→u32, non-Uint/Str → None). `ModelStream::load_cache`
    keeps the source accounting (cached iff file_size ≤
    budget, resident = file_size or 0) but copies nothing —
    the host holds the bytes. `heap_free()` →
    `Host::heap_free`. Tensor reads via duplicated-from
    `matmul::read_f32_tensor` over the byte slice (F32/F16
    only, short → TensorTruncated, extra bytes ignored,
    dims product saturating, empty dims = 1 element);
    `StreamError` is the reachable 3-variant subset, Display
    strings verbatim.
  - D2 Global state: the two `lazy_static spin::Mutex`
    caches (resident model, voice toggle) → explicit
    `PiperState` fields (Rattle: no static mut/lazy_static).
    Semantics preserved: one resident model, different path
    replaces, failed load leaves the previous cache, voice
    model unvalidated. Not preserved: cross-caller
    sharing/locking — the host owns one `PiperState` and
    serialises access.
  - D3 Clock/watchdog/log: `timer::ticks()` → `Host::now`;
    `watchdog_kick()` → `Piper::watchdog_kicks` counter
    (observability only); `crate::println!` → `Host::log`,
    same formatted strings.
  - D4 Audio/fs/formant: `play_pcm` → `Host::play_pcm`,
    `boot_disk::write_file("/PIPER.WAV")` →
    `Host::write_file`, `tts::synthesise` →
    `Host::formant_synth` (samples at `tts::SYNTH_RATE`).
    `pcm::rms`/`peak`/`pcm_checksum`/`wav_encode_mono`
    duplicated-from `drivers/audio/pcm.rs` verbatim.
  - D5 Duplicated dependency helpers, marked at each site:
    `ai/math.rs` floor/sqrt/f16/exp/ln (ai-math is
    canonical); `matmul::axpy` scalar branch only
    (SSE2/NEON omitted, identical per-element results);
    `drivers/audio/tts.rs` phonemise chain verbatim in
    `mod tts` (EXCEPTIONS, number expansion, word rules —
    573/573 non-blank lines verbatim; the formant half is
    D4). Sibling components were being converted in
    parallel; these duplicates should be reconciled with
    the canonical tts/ai-math components when they land.
  - D6 Visibility widened for tests (helpers, `Piper` and
    its fields/stage methods); `alloc::` → `std::`.
- Contracts (5 single-line clauses) claim only bounds:
  id-list length ≤ 220, sigmoid/tanh range, leaky identity
  on non-negatives, spline tail identity. "The waveform
  matches stock Piper" is **not** claimed — the source
  deliberately deviates (mean path, no sampling, peak
  normalisation to 0.89; see its module docs, kept in
  `src/lib.rt`).

## Limits and bugs preserved (honest list)

- **Phoneme-map parsing is exact-spacing JSON scraping:**
  `map_id` needs `"sym": [` verbatim; `{"h":[99]}`, empty,
  negative or >u32 ids all fall back silently to the
  standard table, and a permuted map missing a symbol mixes
  standard ids into the voice's own map. Symbols in neither
  map are dropped with no pad (unreachable via `ipa_for`
  today — every symbol it emits is in `fallback_id`).
- **Pause/punctuation quirks:** internal `?`/`!` become `.`
  symbols (SIL run), punctuation not at the trimmed end of
  the text is lost (`hello.)` ≡ `hello`), `hello..` ≡
  `hello.`, unknown characters are silently ignored, R is
  absorbed before a word gap even when the next word is
  vowel-initial (`far away`). Numbers, £/%, ordinals,
  leading-zero digit strings and `-5` follow the duplicated
  phonemiser exactly.
- **Thin metadata validation:** `inter 0`, zero encoder/flow/
  WaveNet layers, zero upsample stages and `sample_rate 0`
  all pass open; sample_rate 0 then panics (integer divide)
  in `synthesise`. Metadata of the wrong type silently
  defaults; Uint values truncate to u32; duplicate keys are
  first-wins. A `dp.flows.0.pre.weight` tensor would be
  treated as an SDP ConvFlow despite the affine comment.
  `resblock_kernel.*` values are ignored (kernel comes from
  tensor dims; only the count 3 matters).
- **Tensor-shape trust:** conv kernel size is `dims[0]`
  (empty dims panics once the shape check passes, k=0
  divides by zero, even kernels pad asymmetrically, surplus
  weights ignored, short bias zero-filled, unreadable bias
  or `dp.flows.0.m` silently absent). `conv_transpose`
  stride>k wraps the pad in release builds (all-bias
  output; overflow-checked builds panic). Text-encoder ids
  clamp to the last embedding row; empty embedding panics.
  Several stage channel counts are unchecked (`dp.proj`
  conditioning width, WaveNet last res_skip, `conv_flow`
  proj >29 ignored) — malformed models panic or silently
  truncate there rather than erroring.
- **Synthesis arithmetic:** durations are
  `ceil(exp(clamp(logw, ±4)))`, min 1, so the `frames == 0`
  check is dead and the 700-frame cap is the only guard;
  `raw_peak ≤ 1e-6` gives gain 0 (digital silence), gain is
  otherwise uncapped; the SDP affine `logs` is assumed 0
  (absent from the GGUF, per source comments).
- **Shell behaviour:** `cmd_piper` strips any `piper*`
  prefix (`piperx m.gguf a` loads model `x`); `speak`
  returns `"piper"`/`"formant"` even when playback fails,
  writes `/PIPER.WAV` before playing, and falls back to the
  formant synth on *any* synthesis error; the voice toggle
  accepts any path without validating it; a failed model
  load leaves the previously cached model resident.

## Files

- `src/lib.rt` — the translation (2550 lines, incl. ~590
  lines of duplicated tts phonemiser and ~160 of duplicated
  math/pcm/read helpers), findings in its header.
- `tests/differential.rs` — 82 checks: id sequences for
  fixed strings (punctuation, numbers, £/%, ordinals,
  unknown chars, empty, too-long), map-parsing pins,
  activations/spline vs libm and symmetry, duplicated PCM
  helpers vs independent FNV/WAV layout, `read_f32_tensor`
  boundary cases, metadata/open pins, conv/conv_transpose/
  LayerNorm vs naive loops, and end-to-end synthesis on a
  hand-built tiny synthetic model (hidden/inter 2, 1 head/
  layer/flow/block, ×2 upsample): zero model exact
  (durations 1, silent PCM, gain 0), bias-only exact
  (tanh(0.5) peak, normalised PCM ≈ 29163), affine-m
  durations, pattern model determinism/shape/finiteness/
  normalisation, frame cap, sample-rate-0 panic, cache/
  preload/evict semantics, speak fallback and command
  shell against a recording host harness. Run against
  stripped Rust, 82/82 passed. `tests/lib.rs` is generated
  by the recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and float-bound support;
   adjust syntax, not semantics. Decide how `Host`'s
   `dyn Fn` callbacks and `PiperState` ownership map onto
   the Rattle server boundary.
2. Reconcile the duplicated helpers with the canonical
   ai-math / tts / pcm / gguf components when they land;
   the phonemiser duplicate is the big one (~590 lines).
3. Decide with Jeff whether any pinned findings (map
   spacing, internal ?/!, sample_rate 0, piperx prefix,
   silent bias/m) get fixed in the LenaOS source first —
   then re-translate and invert those pins.
4. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
5. Re-run `tests/differential.rs` against the Rattle build,
   ideally plus a real cori-voice GGUF through the host
   loader compared spectrally with the kernel output.
