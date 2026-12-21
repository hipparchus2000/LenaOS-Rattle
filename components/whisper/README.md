# whisper — speech-to-text (STT), encoder–decoder inference

**UNVERIFIED — round 36 attempt 8 shaping
(21 Dec 2026, from the 1-function attempt-8 log
`/tmp/r36e/whisper.log`), not proved with
Rattle (no VM this attempt).**
Differential tests run against the
contract-stripped Rust (recipe in the test
header): **113/113 passed** with
`~/.cargo/bin/rustc --edition 2021 -O
-C overflow-checks=on` under `timeout 60`, plus
the kernel host regression
`tests/rattle_round36_whisper_host_test.rs` in
LenaOS (15/15, real whisper.rs/math.rs/
dequant.rs/matmul.rs/gguf.rs/pcm.rs over
stubbed stream/timer/fs/capture/ask edges).
Preflight whisper: **61 clauses, 0 errors, 0
warnings** (57 at attempt 4; 4 ggml_block
ensures added at attempt 6, none weakened). That proves the
translated bodies behave as the vectors expect;
it proves nothing about the Rattle contracts.
Local-only: not pushed.

## Round 36 attempt 8 (1 function, 2 goals)

- **cmd_whispertest sin_cos requires (c, sv):**
  both call sites already carry literal guards
  (|arg| ≤ 100 Hann window, |arg| ≤ 10000 1 kHz
  sine; identity on reachable values, arg < 2π
  and < 2000π), but the default tactic does not
  unfold the specs fin_lt/±2^33 abbrevs — same
  failure decimate had at attempt 6. Explicit
  answers added to proofs/Lib.antt mirroring
  decimate's, narrowed with `grind only` to the
  exact guard facts the log names at each goal
  (`if-arg-ge/le`, `if-arg-ge-2`/
  `if-arg-le-then-arg-ge`) given this function's
  context depth. No shaping change, no clause
  weakened, proof-only so no LenaOS kernel
  mirror. Differential 113/113, preflight
  61 clauses 0/0. Remaining risk: whether grind
  closes at this context depth, and goals hidden
  behind cmd_whispertest, until the next VM
  attempt.

## Round 36 attempt 6 (3 errors)

- **Invariant type:** `cmd_whispertest`'s
  `wt_i3` loop was `0..1600i64` (ℤ) against
  the ℕ `≤` invariant operator. Counter is
  `usize` now with an i64 cast inside; same
  values, pinned by cmd-whispertest-9-of-9.
- **`size_bytes` total/returns:** `ggml_block`
  had missed the attempt-4 gguf sync's
  `#[total]` and its ty 4/5=None (plus 12/30)
  ensures, so against the abstract contract
  `size_bytes` could neither end nor return
  None at ty 4/5. Synced verbatim from the
  gguf component (4 clauses added, none
  weakened); pinned by attempt6-ggml-block-total
  (3/4/5/6, 12, 30, 31; size_bytes ty5/ty12).
- **decimate sin_cos cw requires:** the
  literal |warg| ≤ 100 guard was in the body
  but the default tactic did not unfold the
  specs fin_lt/±2^33 abbrevs. pcm's proven
  explicit grind answers ported verbatim
  (s and cw) into proofs/Lib.antt.
- Mirror: bit-identical shaping/proof only.
  Kernel already matches (gguf.rs table has
  ty 4/5 absent → None; whisper.rs
  whispertest pcm formula; pcm.rs warg), so
  no LenaOS kernel change. Remaining risk:
  goals hidden behind these three, and
  whether grind closes cw at whisper's
  context depth, until the next VM attempt.

## Round 36 attempt 4 (20 errors: IO/grind/tactic)

- **IO (10):** `#[unconfined]` sat on pure
  callees called from confined bodies —
  `StreamError` Display `fmt_to` (×3, via
  `format!` in read_vec/linear_batch/
  linear_one), `find_idx` (×3), `detokenize`
  (cmd_whispertest), `GgufFile::get` (get_u32),
  `TensorInfo::n_elements` (read_vec), gemv's
  `dequant_err` closure. Fix is total/confined
  shaping, not marking callers unconfined:
  gguf duplicates (`n_elements`/`size_bytes`/
  `get`/`get_u32`/`get_string`/
  `total_tensor_bytes`) sync to the gguf
  component's proved `#[total]` counted-loop
  forms with its ensures + invariants (7
  clauses added) and its two returns grind
  answers; Display/From, `find_idx`,
  `detokenize` (get-based table access),
  `dequant_err`, `read_tensor`/`cached_range`/
  `read_dequant_row`/`read_f32_tensor`/
  `read_row`, MemoryHost/GgufStream/
  WhisperState constructors go plain confined
  (piper proved form); `cmd_whispertest` goes
  `#[unconfined]` (host log, piper's
  cmd_pipertest). Remaining unconfined: Host
  trait, Config::from_stream, mlp/encode/
  Decoder/transcribe orchestration, shell —
  every caller unconfined or external.
- **Grind (6):** plain grind abstracted the
  loop invariants away (counterexamples: mel
  length 1 at 0 samples; mel_frames 4901 at
  464001 samples; mono 13 at 12 data bytes)
  and hit depth/ways limits on parse_wav.
  Length ensures now cap by construction at
  every return (ai-knowledge truncate pattern):
  log_mel truncates to
  `samples.len().saturating_mul(mel_bins)`,
  parse_wav truncates every Ok vec to
  `data.len()`, transcribe_pcm caps
  mel_frames at `samples.len()/160 + 2000`
  (both paths). All identity on reachable
  values: mel is allocated frames×mel_bins
  with frames = samples/160; WAV output is at
  most one sample per two data bytes (8 kHz
  resample at most doubles frames =
  pcm/(2·channels)); segments partition the
  samples, at most 20, each mel_frames at most
  seg/160 + 100 (1 s silence pad, 30 s cap).
  Grind answers take the log's hints:
  `grind (with_powers) steps 12800000`,
  `unfolding usize_bits`.
- **Tactic (4 functions):** Q6_K `q as f32`
  cast goals (dequant_q6k_block q1–q4,
  dequant_dot_scalar q3/q4; q1/q2 fixed too)
  — tactic cannot see the bit_or 6-bit bound;
  raw values now go through
  `small_u32_f32(raw) - 32.0`, same values,
  pinned at both extremes (all-ones block
  31.0/dot 7936, zero block −32.0/dot −8192).
  decimate sin_cos requires: warg0 alias +
  continue guard did not reach the goal; pcm
  canonical if-else form (else dead, i < 31).
  parse_wav returns-else: truncate cap above.
- No clause weakened (50 original clauses
  verbatim, 7 added). Shaping is bit-identical
  on every input, so no LenaOS kernel mirror
  was needed (as piper attempt 3 / whisper
  attempt 3). Remaining risk: whether grind
  closes the capped ensures at this context
  depth, the new gguf given/invariant names in
  this crate, and goals hidden behind the
  first error per function are unverified
  until the next VM attempt.

## Round 36 fixes (both sides)

Fixed in kernel `whisper.rs` and mirrored here,
each pinned in the differential suite:

- **mel_bins=0 panic / metadata trust:**
  `Config::from_stream` caps every dim
  (d ≤ 4096, heads ≤ 64, layers ≤ 64,
  ffn 1..=32768, mel_bins 1..=512,
  vocab 1..=262144, max_src/max_tgt 1..=8192),
  rejects Uint metadata above u32::MAX instead
  of truncating in `get_u32` (counterexample:
  2^32+2 read back as mel_bins 2), checks
  sot/transcribe/no_timestamps/eos < vocab,
  and validates the token list length ≥ vocab
  before decode (was: after, short list
  silently dropped ids). Zero layers stay
  accepted (degenerate, panic-free).
- **NaN logits panic:** non-finite weights are
  rejected at load (stale dequant/matmul
  duplicates synced to rounds 30/31:
  MAX_COLS, block Result, non-finite
  rejection, `StreamError::NonFiniteWeight`,
  read_f32_tensor cap + checked size);
  `Decoder::step` errors on non-finite logits;
  beam top-8 uses `total_cmp` with a finite
  filter (was `partial_cmp().unwrap()`).
- **Beam eos poisoning:** log-sum-exp is over
  allowed candidates only (id ≤ eos, not
  suppressed/begin-suppressed/trigram-banned).
  A huge logit above eos previously made every
  allowed log-prob ~−100 and length
  normalisation favoured long hypotheses
  (ids `[1,0,0,0,2,0,0,3,0,0]`); now `[1]`.
  Same for a suppressed huge-logit token.
  Begin-suppress is a bool vec (was
  O(vocab × list) `contains` per candidate).
- **WAV permissiveness:** strict RIFF walk —
  RIFF size must match file length exactly,
  every chunk plus pad byte must fit (no
  clamping), fmt precedes data, duplicate
  fmt/data rejected, fmt < 16 rejected (was
  silently ignored), byte_rate/block_align
  must be consistent, data must be whole
  frames, no trailing bytes. Unknown chunks
  still skipped; fmt ≥ 16 accepted.
- **Shape/extreme guards:** tanh/gelu NaN
  (tanh's old requires-finite hid a false
  ensures for NaN — counterexample
  tanh(NaN)=NaN, both fin_le false; clause
  strengthened, requires dropped, body
  guards), reflect_idx i128 period
  (i64::MIN overflowed), log_mel/layernorm/
  attn/conv/linear shape guards (short
  slices panicked, t_in=0 underflowed),
  attn non-finite-max row zeroed, read_vec
  exact-count check before allocation,
  record/listen ms capped at 300000.
- **Stale duplicates synced:** ai-math
  floor/sqrt/f16/exp/sin_cos/ln and pcm
  rms/peak/decimate/wav_encode to the
  canonical proved-shape bodies (piper/pcm
  patterns: literal guards, counted loops,
  trunc-from-bits), bringing in round-17
  sqrt(inf/subnormal), exp/ln NaN, ln(inf),
  sin_cos large-|x| fixes; dequant/matmul
  to current kernel (above); dot min-length.

## Round 36 proved-build shaping

Following piper/permissions/bluetooth: small
pure functions are confined with contracts +
`proofs/Invariants.antt` (ai-math helpers,
fir_step/rms/peak/decimate/wav_encode, tanh,
gelu, reflect_idx, trigram_forbidden,
byte_table, ggml_block, cache_bytes/
is_cached/load_cache, resident_bytes);
host IO, inference orchestration
(encode/decoder/beam/log_mel/attn/layernorm),
dequant/matmul/gguf/stream duplicates and
the shell are `#[unconfined]` (67 sites),
their ensures (log_mel/transcribe_pcm/
parse_wav length bounds) stated as
documentation. No clause weakened: the 11
original clauses are kept or strengthened
(tanh requires dropped after the NaN guard;
log_mel window requires dropped after the
shape guard returns empty); synced helpers
gained canonical ensures; new ensures on
gelu tails, decimate/wav_encode lengths.
Specs gained fin_neg0/fin2/fin_neg2/fin10/
fin_neg10/fin32768/fin_neg32768/fin_2pow30/
fin_2pow33/fin_neg_2pow33/fin_2pow100/
fin10000000/fin_neg10000000/sub32.
Remaining proof risks: invariant field names
(`loop-w_i`, `loop-pb/tb`, decimate
`loop-i-2`, top-level given names) and
whether grind closes reflect_idx's
rem_euclid ensures, trigram's contains, and
byte_table's next bound at this context
depth are unverified until the VM attempt;
`dyn Host` trait objects and `Vec<Vec<f32>>`
KV caches may need reshaping.

Whisper tranche (20 Dec 2026): the in-tree Whisper
encoder–decoder (tiny.en GGUF layout, cropped inference,
beam-width-3 decode with no-repeat-trigram suppression,
log-mel front end with direct 400-point DFT) as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`). No
syscalls, drivers, filesystem or clock: the linking server
implements `Host` and owns the explicit `WhisperState` cache.

## Round 36 attempt 3 (proved-build goal shaping)

Attempt 2 left 38 functions / 400 tactic goals
(`/tmp/r36b/whisper.log`): the round-36 prep had
marked host IO, inference orchestration and the
dequant/matmul/gguf duplicates `#[unconfined]`,
but unconfined does not discharge tactic goals.
Fixed with the proved piper attempt-3 patterns:
counted loops with unique names + invariants in
`proofs/Invariants.antt` (counter bounds against
the captured loop end; float accumulators
re-guarded in the bodies), saturating index
arithmetic and get-based access instead of
overflow/in-bounds goals, mask/trunc-from-bits/
bounded-split casts (`get_u32` mask, `i8_byte_f32`
for the false-abstractly `as i8` InRange goals,
`usize_to_f32_bounded`/`f32_to_u32_bounded`),
literal float guards on every float let with
activations saturated at ±2^60 (`sat_act`), the
beam `norm` closure replaced by `norm_score`
(its cast/NotNan goals were closure
preconditions at every call site), counted forms
of the beam/long-form/WAV-chunk loops, and
`proofs/Lib.antt` grind answers for the true
goals: `floor_checked`'s three returns goals
(ai-math/piper proven answers, `le_trans`/
`sub_one_le` ported) and the log_mel/
transcribe_pcm/parse_wav length ensures.
Unconfined remains only on host-IO/shell
functions. No clause weakened: the 46 original
clauses are verbatim, 4 added (ggml_block
bounds, sat_act/i8_byte/small_u32 ensures);
preflight 50 clauses, 0 errors. Differential
111/111 (attempt-3 saturation/i8 pin added).
Deviation: past ±2^60 (crafted huge-weight
models only; old code made inf/NaN and errored
downstream) values saturate; layernorm
`d > 32768` and attn `head_dim > 4096` are
no-op/zero (Config caps are far inside).
Bit-identical on real-model inputs, so no
LenaOS kernel mirror was needed (shaping only,
as piper attempt 3). Remaining risk: invariant
given/field names (`impl-Decoder-step-given`,
`now.<counter>-end`), whether grind closes the
length ensures and guarded NotNan goals at this
context depth, and goals hidden behind the
first error per function are unverified until
the next VM attempt.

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

## Limits kept (honest list; round-36 fixes above)

- **Candidates are only `id ≤ eos`**, so any text token
  above `eos` in another model's vocab could never be
  emitted (kept: tiny.en layout). The LSE poisoning
  that came with it is fixed (round 36, above).
- **Beam tie-breaking.** Equal scores resolve by candidate
  generation order and `max_by` last-maximum: suppressing the
  winning token in the synthetic model leaves `ids=[3]`, not
  `[0]` (`beam-suppress-winner-tie`). EOS candidates do not
  consume beam width; duplicate sequences are dropped;
  early-stop is the source's heuristic.
- **Malformed metadata/logits** are errors now (round
  36, above). `Config` still accepts zero encoder/
  decoder layers and `max_tgt` equal to the prompt
  length (empty transcript, `truncated=true`);
  non-`Uint` metadata reads as missing.
- **Mel noise floor.** Direct f32 DFT + approximate
  sin/cos/ln: quiet bins read log10 power ~−3 vs f64 −7..−9,
  above the max−8 clamp (`log-mel-vs-naive-dft`). Signal bins
  match the naive DFT to 2e-2 in scaled units. Silence is
  exactly −1.5; empty/sub-hop input yields zero frames.
- **WAV strictness** (round 36, above); rates
  8–48 kHz accepted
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

- `src/lib.rt` — the translation + round-36
  shaping + attempt-3/4 goal shaping.
- `tests/differential.rs` — 113 checks: DSP hand
  values, log-mel vs naive f64 DFT, strict WAV
  hand-built files, tiny synthetic-model
  transcription (suppress/tie/above-eos/
  max_tgt/zero-layers/lang-detect, mel_bins=0
  and NaN errors), long-form segmentation,
  state/host shell, and round-36 boundary +
  seeded-random checks (limit-1/limit/limit+1,
  type extremes, mutated-WAV no-panic).
- `specs/Lib.antt` — float contract vocabulary
  (round-36 constants added).
- `proofs/Lib.antt` — auto tactic + attempt-3/4
  grind answers (floor_checked, length ensures,
  gguf returns).
- `proofs/Invariants.antt` — loop invariants
  for the confined functions (round 36) and
  the attempt-3 counted loops.

## Compile-later checklist (VM session)

1. `rattle build --unproved`, then proved;
   record weakenings. `dyn Host` trait objects
   and `Vec<Vec<f32>>` KV caches may need
   reshaping for Rattle — that is a finding to
   record, not paper over.
2. Invariant field names / grind closure for
   reflect/trigram/byte_table are the first
   expected errors (see proof risks above).
3. Run `tests/differential.rs` (strip recipe
   in its header); delete `tests/lib.rs` after.
4. Reconcile duplicated helpers with sibling
   ai-math/gguf/dequant/matmul/stream/pcm
   components; import, not copy, when they land.
