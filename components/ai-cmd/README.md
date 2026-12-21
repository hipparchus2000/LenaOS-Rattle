# ai-cmd — AI serial commands (toy/run/bench/tooltest dispatch)

**PROVED round 30 (21 Dec 2026, VM exit 0, first
attempt this slice).** Last error was 1 tactic goal,
`cmd_bench loop-xi-preserved`: invariant
`xi ≤ length x` could not be preserved through
`get_mut` (no length link for the tactic). Fill loop
now bounded by `cols` (== x.len() by construction,
capped MAX_COLS), invariant `xi ≤ cols × cols ≤
1048576` (facepin constant-bound form). Identity on
reachable values, no clause weakened/corrected, no
real bug, no LenaOS change. Differential **85/85**
(overflow-checks on, incl. Jeff boundary/seeded
random/type-extreme bench cols cases from r29),
preflight PASS (8 clauses, 1 pre-existing tautology
warning). VM log `ai-cmd-r30.log`; not pushed.

**Round 29 fifth fix (21 Dec 2026, local only).**
cmd_bench tactic goal: the `acc + dot` add is
guarded at ±2^32 itself (tts smooth_step form;
fin_le invariant/ensures alone gave the tactic
no finite operands), clamped acc as unreachable
fallback; cols cap restated at the deq/x allocs
and carried in the loop-r invariant. Identity
on reachable values, no clause weakened.
Awaiting VM rerun.

**Round 29 fourth fix (21 Dec 2026, local only).**
cmd_bench tactic goal: loop-r invariant carries
`1 ≤ best_rows` for `r % best_rows`, acc via
`bound_f32` at ±2^32. No clause weakened.

**Round 29 fix slice (21 Dec 2026, local only, not
pushed, no SSH).** Tactic shaping for the 12 r29
goals (print_dequant/cmd_bench/cmd_run + host
tokenizer/transformer/matmul stubs): `bound_f32`
with new `specs/Lib.antt` fin_le vocabulary,
bounded accumulators, capped int->f32 casts +
guarded rate division, restated `best_rows > 0`
before the bench modulo, `try_from` dims/token,
guarded get/slice sites, counted host stubs,
unique loop names + invariants (plain-arg path
`now.<arg>.now` corrected). No clause weakened.
Differential **85/85** (overflow-checks on).
Preflight: 8 clauses, 0 errors, 1 pre-existing
tautological-clause warning (parse_usize).
Behaviour identical on reachable values; float
sums saturate at +/-2^32 instead of inf/NaN,
stub logits cap 2^20 -- LenaOS mirror is a
parent decision, not done in this slice.

**Round 29 prove-prep (21 Dec 2026, local only, not
pushed, VM not touched).** Counted loops, saturating
arithmetic, tensor-width cap `MAX_COLS` 1,048,576,
invariants in `proofs/Invariants.antt`; preflight
PASS (1 clause in this component). Real bugs fixed
in both LenaOS and Rattle, each reproduced first:
`run` double-space field shift (fields now skip
whitespace runs), `run ... raw:` empty prompt
silently becoming a full ChatML prompt (now empty-
prompt error, no open/prefill), unbounded dequant/
bench allocation from unvalidated GGUF dims (width
cap, checked `row_bytes`/offset; `dims[0]` indexing
removed), `nan`/`inf` temp/top_p reaching `sample`
unsanitised, usage naming `gen_` for the `gen`
subcommand (Rattle drift only). Differential
**80/80** with overflow-checks on, incl. Jeff
boundaries (steps 0/1/30/31/32 + seeded random +
`usize::MAX`/overflow-parse, cols at cap-1/cap/cap+1/
`u64::MAX`, temp/top_p extremes).

**PROVED 21 Dec 2026 round 30 (VM bazel
`//ai-cmd/proved:ai_cmd` exit 0).** Differential tests against
contract-stripped Rust: **85/85 passed 21 Dec 2026** (round 30; was 80/80).
Preflight (`tools/preflight/preflight.py ai-cmd`): 8 clauses,
0 errors, 1 tautology warning — contract lint only, not proof.

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/ai/cmd.rs`, 761 lines, md5
`fe442a5fefcd5a7c64578768e513c531`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
Leading module doc (19 lines) summarised here/in the
lib.rt header, not carried. 577 of 742 body lines
byte-verbatim; deviations D1 alloc→std, D2
crate/super/spin/lazy_static→host boundaries, D3 appended
host block (recording ask/knowledge/eval/whisper/piper dispatch targets and scripted stream/model/tokenizer/dequant/matmul/tools/FS/timer boundaries (many source lines differ only by crate::println! -> println!)),
D4 ensures on parse_usize (result == result).

## Findings pinned, not fixed

- Dispatch passes the whole `rest` including the subcommand word to ask/knowledge/whisper/piper handlers; unknown/empty/uppercase subcommands fall to usage (case-sensitive).
- Toy steps clamp to 1..31 and invalid numeric arguments silently default; usage-only forms do not open files; open/model/forward failures stop cleanly.
- `tooltest<tool_call>` without a space is not dispatched because the first whitespace token is not exactly `tooltest`. (Round 29 fixed the double-space `run` field shift.)

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 85 checks, strip recipe in header.
- `proofs/Invariants.antt` — counted-loop/float-bound invariants.
- `specs/Lib.antt` — fin_le float contract vocabulary.
