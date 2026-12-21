# ai-ask — ask pipeline: entropy gate, knowledge grounding, tool loop, sessions

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **41/41 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py ai-ask`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/ai/ask.rs`, 1346 lines, md5
`7bf28ff48e212b9dd430f1a5e3a9eb63`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
Leading module doc (31 lines) summarised here/in the
lib.rt header, not carried. 1252 of 1315 body lines
byte-verbatim; deviations D1 alloc→std, D2
crate/super/spin/lazy_static→host boundaries, D3 appended
host block (scripted knowledge/stream/tokenizer/transformer/tools/dequant/matmul/piper/console/timer/FS boundaries; the in-source cmd_asktoy self-test runs 23/23 against them. Real sibling behaviour lives in its own components),
D4 ensures on GenOutput::scripted (entropy.tokens == 1).

## Findings pinned, not fixed

- Mixed mutation+read tool batch regenerates instead of templated confirmation; malformed-call count is cumulative across a later successful call (second malformed overall -> apology).
- Tool iteration cap is checked before a batch: a 4-call batch at tool_calls=2 executes all four (total 6, overshooting MAX_TOOL_ITERS=3).
- Entropy lookup uses the original prompt, grounds once only, accepts a still-high grounded answer, and appends the citation bracket only if the title is not already a substring.
- Default consent denies write_note; granted mutations are templated. Session reuse is keyed by model/table paths; a failed table build leaves no session.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 41 checks, strip recipe in header.

## Round 33 prep (21 Dec 2026)

Prepared for proof (not yet proved; proved count stays
80/124 until the VM run). Differential 47/47 with
overflow-checks on (was 41; strip recipe updated for
unconfined/Drop/Unconditional/lock), preflight 1 clause
clean. LenaOS host regression
`tests/rattle_round33_aiask_host_test.rs` 8/8 (7/8 fail
against pre-fix ask.rs; sibling modules are scripted
stubs, ask.rs is the real kernel file).

Bugs fixed both sides: tool iteration cap binds per
call (was per batch: 4-call batch at tool_calls=2 ran
6; skipped calls now reported, never a bare
confirmation), malformed apology on consecutive
malformed (was cumulative across a success), non-finite
entropy fail-closed (NaN read as low), citation appended
unless already bracketed at the end (was suppressed by
any title mention), display_safe sanitising of model/
tool text in consent/tool/answer/gen console prints
(ESC could forge the consent prompt), cmd_ask/dotbench
word-boundary + whitespace-tolerant parsing, entropy
excludes terminator token, prefill refuses past-context
up front, budget/context arithmetic saturating.

Limits kept pinned: mixed mutation+read batch
regenerates, parser silently truncates batches past 4
calls, entropy lookup uses original prompt and grounds
once only (still-high grounded answer accepted), default
consent denies write_note while legacy todo mutations
proceed, session reuse keyed by paths, failed build
leaves no session. Proof risks: closures/generics,
SESSION global lock, host edges, float entropy.

## Round 33 fix (21 Dec 2026, local only, no VM/push)

First proved build: 28 errors (4 IO, 24 functions with
tactic goals). Fixed in src, no clause weakened:

- IO: `#[unconfined]` completed — run_tool_loop,
  run_tool_loop_with, preload, cmd_dotbench,
  dotbench_batch (the 4 log sites; dotbench/preload
  goals were masked behind their IO errors, shaped
  pre-emptively below).
- Closure pre goals (generate/lookup/consent):
  `+ Unconditional` on F/L/C bounds and host
  dispatch_with_consent (hid-report/ai-tools pattern).
- Overflow goals were false at the type max:
  saturating counters (generations/malformed/streak/
  tool_calls/gen_count/step/pass/total), consent
  deadline, prefill pos/i, host kv_bytes, timer
  ticks/kicks, tool-argument brace depth.
- Float cast/NotNan goals: bound_f32 +
  usize/u64_to_f32_bounded + rate_per_sec/ratio_ms/
  melem_per_sec/diff_per_iter/acc_add helpers
  (ai-cmd pattern, new specs/Lib.antt); tok/s and
  dotbench prints go through them, identity below
  2^24. Host entropy/EntropyAcc mirror ai-knowledge's
  shaped version (non-finite row now infinite entropy,
  was confident (0,1) in the stub) with its loop
  invariants in proofs/Invariants.antt; host matmul
  dot/sum bounded counted (ai-cmd shape).
- Index/fits goals: guarded slices in
  encode_with_specials and host tools one/parse,
  chunk.first() in prefill, argmax tracks best value,
  try_from casts (argmax token, dotbench tokens,
  tokenizer decode, dotbench bytes), guarded
  dotbench row writes.
- proofs/Lib.antt: grind answers for the four float
  goals ai-knowledge needed them for after identical
  shaping (entropy sub-d/sub-h, EntropyAcc sum adds).

Merged to LenaOS ask.rs (helpers without contract
clauses, saturating/guarded/bounded sites; host-block
shaping is Rattle-only). Differential 56/56 with
overflow-checks on (was 47; strip recipe now also
strips `+ Unconditional`), preflight 10 clauses
clean, LenaOS host regression
`tests/rattle_round33_aiask_host_test.rs` 12/12
(was 8; asktoy legs 23/23 inside it). Not proved
until the VM rerun; proved count unchanged.
