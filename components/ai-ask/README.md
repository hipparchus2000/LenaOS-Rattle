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
