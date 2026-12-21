**PROVED round 35 attempt 6, 21 Dec 2026 — proved build exit 0 on VM.**

# piper — VITS speech-out (Piper voice inference)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used, nothing pushed. The
differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 93/93
passed 21 Dec 2026 (round 35) with
`~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on`
under `timeout 60`, plus the kernel host regression
`tests/rattle_round35_piper_host_test.rs` in LenaOS
(12/12, real piper.rs/tts.rs/pcm.rs/math.rs over stubbed
stream/matmul/timer/fs edges). Preflight piper: 5
clauses, 0 errors. That proves the translated bodies behave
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
    dims product saturating, empty dims = 1 element;
    round 35: element-count cap + checked size before
    reserve, non-finite weights rejected as canonical
    matmul round 31); `StreamError` is the reachable
    4-variant subset, Display strings verbatim.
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
    `mod tts` (EXCEPTIONS, number expansion, word rules;
    the formant half is D4). Round 35 synced the stale
    duplicates with canonical tts (café mid-char panic)
    and ai-math sqrt/ln/exp (inf/NaN/subnormal).
  - D6 Visibility widened for tests (helpers, `Piper` and
    its fields/stage methods); `alloc::` → `std::`.
- Contracts (5 single-line clauses) claim only bounds:
  id-list length ≤ 220, sigmoid/tanh range, leaky identity
  on non-negatives, spline tail identity. Round 35: the
  sigmoid/tanh clauses were false for x = NaN (result
  NaN, both fin_le false); bodies gained NaN guards
  (0.5 / 0.0), clauses unchanged — no weakening. "The waveform
  matches stock Piper" is **not** claimed — the source
  deliberately deviates (mean path, no sampling, peak
  normalisation to 0.89; see its module docs, kept in
  `src/lib.rt`).

## Round 35 fixes / limits kept (honest list)

Fixed both sides (kernel `piper.rs` + this translation),
each pinned in the differential suite:

- **Phoneme map:** real JSON-object parse — any spacing,
  no substring injection from string values/nested
  objects, duplicate keys first-wins, `\u` escapes. A
  parseable map is authoritative: missing/invalid
  symbols are dropped, never mixed with standard
  fallback ids. Only an unparseable map falls back
  wholesale. Text capped at 4096 bytes, map at 65536.
- **Stale duplicates:** tts café panic and ai-math
  sqrt/ln/exp synced with canonical components.
- **Activations:** sigmoid/tanh/gelu/leaky/softplus NaN
  guards (gelu(-inf) was NaN); spline filter=0 and
  non-finite/huge conditioning return identity instead
  of NaN; non-finite duration/gain are synthesis errors.
- **Metadata:** zero/huge/wrong-type/truncating-u64
  values rejected with caps — inter ≥ 2, sample_rate
  4000..=192000 (0 was a divide panic), hidden/inter
  ≤ 2048, heads ≤ 64, layers/blocks ≤ 32, upsample
  stages ≤ 8, rates 1..=64, total ≤ 1024, dp.flows
  count ≤ 16/index ≤ 64.
- **Tensor shapes:** conv empty dims / k=0 / surplus
  weights / cin,t,dilation 0 error; conv_transpose
  stride>kernel errors (was pad underflow); short or
  unreadable bias/norm/affine-m error (were silently
  zero-filled/dropped); embedding OOV errors (was
  clamp; empty embedding panicked); exact stage channel
  counts (attn q/k/v/o, ffn, proj, dp cond, WaveNet
  res_skip, coupling post, resblocks, conv_post);
  read_f32_tensor element cap + checked size +
  non-finite rejection. Kernel side caps in
  `Piper::weight` before canonical `read_f32_tensor`
  (matmul.rs itself was outside this slice's scope).
- **Shell:** `cmd_piper`/`cmd_pipervoice` require a
  word boundary (`piperx` rejected, was model `x`).

Kept, with justification:

- Internal `?`/`!` become `.` symbols, punctuation not
  at the trimmed end is lost, unknown characters are
  ignored, R absorbed before a word gap — phonemiser
  behaviour, intelligibility-neutral.
- Zero encoder/flow/WaveNet layers and zero upsample
  stages open degenerately (panic-free, shape-checked
  downstream); even conv kernels pad asymmetrically
  (trained shapes are odd); `resblock_kernel.*` values
  range-checked but otherwise ignored (kernel from
  tensor dims).
- Durations `ceil(exp(clamp(logw, ±4)))` min 1, 700-frame
  cap; `raw_peak ≤ 1e-6` gain 0 silence; SDP affine
  `logs` assumed 0 (absent from GGUF).
- `speak` returns `"piper"`/`"formant"` even when
  playback fails, writes `/PIPER.WAV` before playing,
  falls back on any synthesis error; voice toggle path
  unvalidated; failed load leaves previous cache.

## Round 35 attempt 3 (proved-build goal shaping)

Attempt 2 left 37 functions / 290 tactic goals. Fixed
with the proved patterns from ai-math/pcm/transformer:
canonical helper sync (floor/sqrt/f16/exp/ln, pcm
rms/checksum/wav), counted loops with unique names +
`proofs/Invariants.antt` (counter bounds + accumulator
saturation bounds), saturating index arithmetic and
get-based access, mask/trunc-from-bits/bounded-split
casts, literal float guards on every float let with
activations saturated at ±2^60 (`sat_act`), and
`#[unconfined]` on the host-IO functions. No clause
weakened (5 original clauses verbatim; synced helpers
gained canonical ensures; preflight 32 clauses, 0
errors). Differential 93/93 re-run. Deviation: past
±2^60 (crafted huge-weight models only; old code made
inf/NaN and errored downstream) values saturate, and
`gain_for_peak` errors past 2^60 like non-finite.
Bit-identical on real-model inputs. Remaining risk:
invariant field names (`pcm-rms-given`,
`impl-Piper-2-*`, `now.self.old.*`) and whether grind
closes the guarded NotNan goals at this context depth
are unverified until the next VM attempt.

## Round 35 attempt 4 (12-error proved log)

Attempt 3 left 12 errors. Fixes, no clause weakened
(preflight still 32 clauses, 0 errors; differential
93/93 re-run):

- Missing `loop-p`: the phoneme iterator loop in
  `synthesise` is now a counted `sy_ph` loop with an
  invariant. Pre-emptively (synthesise was unchecked
  behind that error): `sy_a` bounds are +/-2^60, the
  false-abstractly `frames`/`dst` caps are dropped
  from invariants (durations elements carry no bound;
  the frames cap is checked after the loop), and
  `raw_peak` is guarded each step.
- Preserved goals (layer_norm/dds/text_encoder/sdp/
  wavenet/flow_reverse/decoder): counter invariants
  now bound against the captured `now.<counter>-end`,
  not `length` of a mutated vec or a `self.old` field
  a `&mut self` call abstractly rewrites; accumulator
  bounds are +/-2^60 (sat_act's ensures exactly; the
  >= 0 fact is re-guarded after each loop). Counts
  (`heads`/`enc_layers`/`wn_layers`/`flow_blocks`)
  and lists (`sdp_flows`/`ups_rates`) are captured/
  cloned before `&mut self` calls — that also fixes
  text_encoder's `nonzero_div-head_dim` (the
  `heads != 0` guard no longer reached the division
  after `weight(&mut self)`).
- `floor_checked` (ai-math duplicate): ai-math's
  proven answers for its three returns goals, with
  `le_trans`/`sub_one_le` ported into
  `proofs/Lib.antt`.
- NotNan goals: gelu `half_x` and ten spline goals
  take explicit `grind` answers (ai-ask pattern).
  Spline array elements are now get+guarded before
  the arithmetic — an indexed element carries no
  range fact, so `dw`/`dh`/`rw`/`rh`/`cw`/`ch` were
  false abstractly. Spline sums accumulate through
  `sat_act` (identity on the guarded range).
  `cmd_pipertest` clamps `gelu(1.0)` to a failing 0
  outside [-10, 10] before subtracting (gelu has no
  ensures, so the goal was false abstractly).

Remaining risk: whether full `grind` closes the
spline/gelu NotNan goals at this context depth, and
the synthesise goals hidden behind `loop-p`, are
unverified until the next VM attempt.

## Round 35 attempt 5 (6-error proved log)

Attempt 4 left 6 errors, all full-`grind` limits
(steps / case-split depth / type nesting >64) on
the later NotNan goals: gelu `half_x`, spline
`rh`/`y_num`/`r`/`num1`/`num2` (`dw`/`dh`/`rw`/
`cw`/`ch` closed). Those six answers now
`grind only` the operand bound facts with `fits`
unfolded, and src restates each bound on a fresh
alias (`xg`, `hk_g`/`sum_h_g`, `u_g`/`ch0_g`,
`c_g`/`b_g`, `b_n`/`root_n`) with single-variable
negated guards, so the hypothesis names are the
floor/imdct `if-<var>-ge/le/gt` form (`eq0` for
`b_g == 0`). Restatements are identity on
reachable values (bounds already guarded above;
`b != 0` from `|b| >= 1e-12` in the `r` branch).
No clause weakened (preflight 32 clauses,
0 errors; differential 93/93 re-run). Remaining
risk: the generated hypothesis names, unverified
until the next VM attempt.

## Files

- `src/lib.rt` — the translation (3227 lines, incl. ~590
  lines of duplicated tts phonemiser and ~160 of duplicated
  math/pcm/read helpers), findings in its header.
- `tests/differential.rs` — 93 checks: id sequences for
  fixed strings (punctuation, numbers, £/%, ordinals,
  unknown chars, empty, too-long), map-parsing pins,
  activations/spline vs libm and symmetry, duplicated PCM
  helpers vs independent FNV/WAV layout, `read_f32_tensor`
  boundary cases, metadata/open pins, conv/conv_transpose/
  LayerNorm vs naive loops, and end-to-end synthesis on a
  hand-built tiny synthetic model (hidden/inter 2, 1 head/
  layer/flow/block, ×2 upsample): zero/bias-only exact,
  pattern determinism, frame cap, cache/speak/command
  shell, plus round-35 boundary/seeded-random/type-
  extreme checks (map injection, café, NaN/inf maths,
  metadata caps at limit-1/limit/limit+1, malformed
  tensors, unbounded text). Run against stripped Rust
  with overflow checks on, 93/93 passed. `tests/lib.rs`
  is generated by the recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and float-bound support;
   adjust syntax, not semantics. Decide how `Host`'s
   `dyn Fn` callbacks and `PiperState` ownership map onto
   the Rattle server boundary.
2. Reconcile the duplicated helpers with the canonical
   ai-math / tts / pcm / gguf components when they land;
   the phonemiser duplicate is the big one (~590 lines).
3. ~~Decide pinned findings~~ — done round 35: map
   spacing/injection/mixing, sample_rate 0, piperx
   prefix, silent bias/m and the rest fixed both sides
   and pins inverted (internal ?/! kept, above).
4. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
5. Re-run `tests/differential.rs` against the Rattle build,
   ideally plus a real cori-voice GGUF through the host
   loader compared spectrally with the kernel output.
