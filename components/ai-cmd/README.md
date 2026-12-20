# ai-cmd — AI serial commands (toy/run/bench/tooltest dispatch)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **39/39 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py ai-cmd`): 1 clause,
0 errors/warnings — contract lint only, not proof.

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
- `run /MODEL /TABLE 4 hello` (double space) shifts splitn fields and does not open the model; `tooltest<tool_call>` without a space is not dispatched because the first whitespace token is not exactly `tooltest`.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 39 checks, strip recipe in header.
