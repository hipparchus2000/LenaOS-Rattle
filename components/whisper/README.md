# whisper — speech-to-text (STT), encoder–decoder inference

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves in a later VM session (bootstrap machine); until
then this is a Rust-dialect translation with contract clauses in
the documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 97/97 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts. Local-only: not pushed (push approval expired,
awaiting Jeff).

**Headline findings, pinned not fixed:** a huge logit on a
token above `eos` can never be emitted, yet still enters the
full-vocab log-sum-exp, so every allowed token's log-prob is
~−100 and length normalisation then favours long hypotheses —
the transcript garbles instead of stopping
(`beam-token-above-eos-poisons-lse`). Quiet mel bins sit on the
f32 direct-DFT noise floor (log10 power ~−3 where an f64 DFT
says −7..−9), above the max−8 clamp, so the clamp does not
hide them (`log-mel-vs-naive-dft` compares signal bins and
bounds the rest). `mel_bins = 0` in metadata panics on
`mel.len() / mel_bins`, and NaN logits panic in the beam
top-8 `partial_cmp().unwrap()` when more than 8 candidates
exist. WAV parsing is permissive in ways a strict reader is
not: RIFF size ignored, chunk sizes clamped to the file,
duplicate `fmt `/`data` chunks last-wins, `data` before `fmt `
accepted, a `fmt ` chunk under 16 bytes silently ignored.
Fixing any of these is a LenaOS source change for Jeff to
commission, not a translation change; the translation is
verbatim apart from the deviations below.

Whisper tranche (20 Dec 2026): the in-tree Whisper
encoder–decoder (tiny.en GGUF layout, cropped inference,
beam-width-3 decode with no-repeat-trigram suppression,
log-mel front end with direct 400-point DFT) as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`). No
syscalls, drivers, filesystem or clock: the linking server
implements `Host` and owns the explicit `WhisperState` cache.

## Provenance

- Source: `kernel/src/common/ai/whisper.rs` in LenaOS
  (`~/workspace/lenaos-beta101/slice6-docs`), 1446 lines.
  Dependencies inspected: `ai/{dequant,gguf,matmul,math,
  stream}.rs`, `drivers/audio/{mod,pcm}.rs`,
  `drivers::timer`, `fs::boot_disk`, `ai::ask`, `println!`,
  `lazy_static` + `spin::Mutex` model cache.
- Converted: the whole file — `Config::from_stream`,
  `tanh_f32`/`gelu`/`layernorm_rows`, tensor access
  (`find_idx`/`read_vec`/`linear_batch`/`linear_one`/
  `read_row`), `attn_core`/`mlp_batch`/`add_into`,
  `reflect_idx`/`log_mel`, `conv_stage`/`encode`, `Decoder`
  (self/cross KV cache, `new`/`step`), `trigram_forbidden`,
  `Transcript`, `transcribe_pcm` (long-form segmentation) /
  `transcribe_segment` (beam search), `byte_table`/
  `detokenize`, `parse_wav_16k_mono`, `load_source`, and the
  shell surface (`evict_cache`/`preload`/`resident_bytes`/
  `transcribe_samples`/`run_transcribe`/`transcribe_source`/
  `cmd_transcribe`/`cmd_listen`/`cmd_voiceask`/
  `cmd_whispertest`) — verbatim bodies apart from the
  deviations below. Extraction was mechanical (asserted
  substitutions); a line check confirms every source line not
  verbatim in `src/lib.rt` (260 of 1390 non-empty) is the
  module doc header (summarised in the lib header, not
  carried — it also still says "greedy" where the code does
  beam search), the `use` lines, or one of the deviations /
  contracts below.
- Duplicated-from dependency helpers (minimum the module
  itself calls; sibling components own the full modules):
  math `floor_f32`/`sqrt_f32`/`f16_to_f32`/`exp_f32`/
  `sin_cos_f32`/`ln_f32`; gguf `GgufError`/`MetaValue`/
  `TensorInfo`/`ggml_block`/`GgufFile` (+ `get`/`get_u32`/
  `get_string`/`total_tensor_bytes`); dequant `row_bytes`/
  block dequantisers/`dequant_row`/`dequant_dot_scalar`;
  matmul `dot` (scalar multi-accumulator fallback) / `axpy`
  (scalar fallback) / `read_dequant_row`/`read_f32_tensor`/
  `gemv`; stream `StreamError`; audio pcm `VAD_THRESHOLD`/
  `rms`/`peak`/`decimate48_stereo_to_16k_mono`/
  `wav_encode_mono`.
- Omitted: nothing from `whisper.rs`. Not converted (host
  side, behind `Host`): GGUF header parsing and paged disk
  streaming (`gguf::parse_from_opts`, `PagedFile`,
  `boot_disk::open_paged`), boot-disk file read, HDA capture
  + VAD (`capture_utterance_ms`), timer/watchdog hardware,
  heap accounting (`free_heap`), `ai ask` (`ask::cmd_ask`),
  console printing. `MetaValue::short`, `ggml_type_name`,
  `dequant_dot`/`dequant_dot_xsums`/`dequant_dot_multiacc`,
  `gemv_batch`, `sum_f32`, SIMD `dot`/`axpy`, and the rest of
  pcm (VAD state machine, resamplers) were not needed and not
  duplicated.
- Deviations:
  - D1 global `MODEL_CACHE: spin::Mutex<Option<(String,
    GgufStream)>>` → explicit `WhisperState { cache }`; shell
    functions become methods taking `&mut self` and
    `&mut dyn Host`. Cache semantics preserved: path-string
    hit (a changed file at the same path is not noticed),
    evict, resident bytes, preload budget
    (`heap_free − 16 MiB`, saturating), `run_transcribe`'s
    inline open path kept distinct from `preload` as in the
    source. Single-threaded userspace; no lock to contend.
  - D2 kernel services → `Host` trait (8 methods: `ticks`,
    `watchdog_kick`, `log`, `heap_free`, `open_model`,
    `read_file`, `capture_utterance_ms`, `ask`).
    `crate::println!` → `host.log(&format!(..))`, same message
    text; `ticks()`/`watchdog_kick()` threaded as a first
    `host` parameter through `linear_batch`/`linear_one`/
    `mlp_batch`/`conv_stage`/`encode`/`Decoder::new`/
    `Decoder::step`/`log_mel`/`transcribe_pcm`/
    `transcribe_segment`/`gemv`. `open_with_arrays(path)` →
    `host.open_model(path)`; capture error widened
    `&'static str` → `String`. Two log sites hoist
    `host.ticks()` into a `__ms` local (borrow rules; same
    value, same text), and `cmd_whispertest`'s leg closure
    collects lines and flushes them through `host.log` at the
    end (same lines, same order).
  - D3 `GgufStream` slice-backed: the host hands over the
    parsed header plus the whole file image.
    `read_tensor`/`cached_range`/`load_cache`/`cache_bytes`
    keep the source semantics (tensor-size bounds, 0 at/past
    end, short image → short read / `TensorTruncated`,
    budget-gated residency); `load_cache` only flips the
    resident flag since the image is already host memory.
    `MemoryHost` is an in-memory `Host` (models/files by
    path, canned capture, deterministic ticks, captured
    logs/asks) for tests and simple linkers.
  - D4 SIMD `dot`/`axpy` → the source's own scalar fallbacks
    (`dot_multiacc` renamed `dot`). Summation order differs
    from SSE2/NEON by float rounding, as the source notes.
    `gemv` calls `dequant_dot_scalar` instead of the fused
    `dequant_dot_xsums` fast path (per-32 x-sum precompute
    dropped): same maths, different summation order, slower.
  - D5 visibility widened for the component boundary/tests:
    `Config` + fields, `tanh_f32`, `gelu`, `layernorm_rows`,
    `attn_core`, `reflect_idx`, `log_mel`, `trigram_forbidden`,
    `byte_table`, `detokenize`, `load_source`, duplicated
    helpers are `pub`; `#[derive(Debug)]` added to
    `Transcript`, `Clone` to `GgufFile`. Added accessors:
    `WhisperState::new`/`cached_path`, `GgufStream::new`/
    `is_cached`, `MemoryHost`.
  - D6 `alloc::` → `std::`, `core::` → `std::`.
- Contracts (11 single-line clauses) claim only small
  bounds/identities: tanh range, gelu(0), reflect index
  range, log-mel length vs samples×bins, trigram ban count,
  byte-table size, WAV output length ≤ input length,
  transcript mel-frame bound, resident-bytes zero when
  uncached. "Transcription is correct" is not claimed.

## Limits and bugs preserved (honest list)

- **Beam log-probs include banned tokens.** Log-sum-exp is
  over the full vocab before suppression / `id > eos`
  filtering (source comment: as stock Whisper). A dominant
  banned logit makes all allowed log-probs very negative and
  length normalisation favours long hypotheses
  (`beam-token-above-eos-poisons-lse`, exact ids pinned).
  Candidates are only `id ≤ eos`, so any text token above
  `eos` in another model's vocab could never be emitted.
- **Beam tie-breaking.** Equal scores resolve by candidate
  generation order and `max_by` last-maximum: suppressing the
  winning token in the synthetic model leaves `ids=[3]`, not
  `[0]` (`beam-suppress-winner-tie`). EOS candidates do not
  consume beam width; duplicate sequences are dropped;
  early-stop is the source's heuristic.
- **Panics on malformed metadata/logits.** `mel_bins=0` →
  division by zero; NaN logits with >8 candidates →
  `partial_cmp().unwrap()` panic in top-8 selection (≤8
  candidates would not panic); short `window`/`filterbank`
  slices to `log_mel` → index panic. All pinned with
  `catch_unwind`. `Config` accepts zero encoder/decoder
  layers, `max_tgt` equal to the prompt length (empty
  transcript, `truncated=true`), and truncates u64 metadata
  to u32 in `get_u32`; non-`Uint` metadata reads as missing.
- **Mel noise floor.** Direct f32 DFT + approximate
  sin/cos/ln: quiet bins read log10 power ~−3 vs f64 −7..−9,
  above the max−8 clamp (`log-mel-vs-naive-dft`). Signal bins
  match the naive DFT to 2e-2 in scaled units. Silence is
  exactly −1.5; empty/sub-hop input yields zero frames.
- **WAV permissiveness.** RIFF size field ignored; chunk
  sizes clamped to the file (truncated `data` accepted,
  `fmt ` claiming 1000 bytes with 16 present accepted);
  duplicate chunks last-wins; `data` before `fmt ` accepted;
  `fmt ` <16 bytes ignored (then "no fmt chunk"); odd
  trailing data byte dropped; rates 8–48 kHz accepted
  (48 kHz FIR decimation, others linear interpolation with
  truncation toward zero — aliasing accepted per source
  docs), outside that rejected; format ≠1 (incl.
  WAVEFORMATEXTENSIBLE 65534), bits ≠16, channels ∉{1,2}
  rejected. Files under 44 bytes rejected before chunk scan.
  Stereo averaging truncates toward zero.
- **Long-form segmentation.** Cuts at the quietest 0.5 s
  frame in the last 5 s of each 29 s window (first frame wins
  ties); silent segments are skipped *before* the model
  config is read, so >29 s of silence transcribes to empty
  even with a bogus stream (`longform-silence-skips-model`).
  The 20-segment cap leaves one oversized final segment,
  capped at 30 s inside `transcribe_segment` with
  `truncated` set (`longform-segment-cap-truncated`). The
  segment <0.1 s skip is unreachable: cuts land in
  [start+388000, start+460000] and segmentation only runs
  while >464000 samples remain, so every segment exceeds
  4000 samples (code-reading finding; the silent-tail case is
  pinned instead). Short (≤29 s) input has no silence gate in
  `transcribe_pcm` — the gate lives in the shell
  (`transcribe_samples`/`run_transcribe`, RMS < 160).
- **Detokenize drops silently.** Special `<|…|>` tokens,
  unknown ids, codepoints ≥512 and unmapped codepoints
  (324..512) are skipped; invalid UTF-8 becomes lossy
  replacement chars. `byte_table` maps space to codepoint
  288 (0x120) as GPT-2 byte-BPE requires.
- **Shell quirks.** Command parsers always discard the first
  whitespace token as the command word (`cmd_transcribe`
  with `"m.gguf a.wav"` is a usage error). `record:abc` /
  `record:-5` / overflowing ms fall back to 5000 ms;
  `record:0` captures 0. `transcribe_samples` silence-gates
  before opening the model; `run_transcribe` loads the source
  first, gates, then opens. `voiceask` evicts the cache only
  on a non-empty transcript, before `ask`. `preload` caches
  the stream even when the RAM budget refuses residency
  (`ram_cache=false`, resident 0, transcription still works).
- **Decoder state is not transactional** (code reading, not
  pinned): a `Decoder::step` that errors mid-layer may have
  appended to some layers' self-KV caches and does not
  advance `pos`; retrying the step would corrupt the cache.
  Beam clones carry the full cross-KV per beam, as the source
  notes (~1–2 MB for tiny.en).
- **Numeric helpers** keep their source quirks: `exp_f32`
  clamps outside ±80, `ln_f32(non-positive) = −inf`,
  `sqrt_f32(negative) = 0`, GELU is the tanh approximation
  (<2e-3 from exact erf at the pinned points), LayerNorm
  uses biased variance. BF16 tensors are refused by the
  duplicated dequantiser; Q8_0/F32/F16 pinned, other ggml
  types duplicated verbatim but untested here.

## Files

- `src/lib.rt` — the translation (2720 lines: ~1240 whisper
  body/shell, ~980 duplicated dependency helpers, ~500 host
  boundary/state/header).
- `tests/differential.rs` — 97 checks: DSP hand values
  (tanh/gelu/layernorm/reflect/attn/trigram/byte-table/
  detokenize/rms/peak/decimate/dequant/dot/axpy), log-mel vs
  naive f64 DFT + silence/empty/1 kHz-bin + panic pins, WAV
  hand-built files (valid mono/stereo, 8k/44.1k/48k resample,
  wrong format/bits/channels/rate, truncated/clamped/
  duplicate/extra chunks, empty), tiny synthetic-model
  transcription (hand-derived ids/text/frame counts,
  determinism, error paths, suppress/begin-suppress/tie/
  above-eos/max_tgt/zero-layers/lang-detect, mel_bins=0 and
  NaN panics), long-form segmentation (two segments, silence
  skips, segment cap), and state/host shell (preload hit/
  evict/resident/no-RAM-cache, silence gate order,
  load_source record variants, cmd_*/voiceask,
  `cmd_whispertest` 9/9).

## Compile-later checklist (VM session)

1. Confirm AnTT float-clause support + syntax; adjust syntax,
   not semantics. The `length`/`result is Ok` clause shapes
   are guesses in the documented style.
2. `rattle build --unproved`, then proved; record weakenings.
   `dyn Host` trait objects and `Vec<Vec<f32>>` KV caches may
   need reshaping for Rattle — that is a finding to record,
   not paper over.
3. Run `tests/differential.rs` (strip recipe in its header);
   delete the generated `tests/lib.rs` after.
4. Reconcile duplicated helpers with the sibling ai-math /
   gguf / dequant / matmul / stream / pcm components when
   they land; this component should then import, not copy.
