# ai-tools — model tool-call parsing, registry, dispatch, confined file tools

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **71/71 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py ai-tools`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/ai/tools.rs`, 562 lines, md5
`20427e44957acf8706afdf8d60a9d12d`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
Leading module doc (24 lines) summarised here/in the
lib.rt header, not carried. 506 of 538 body lines
byte-verbatim; deviations D1 alloc→std, D2
crate/super/spin/lazy_static→host boundaries, D3 appended
host block (in-memory FS, timer wall clock, scheduler fmt_time as unix-<t>, mm HeapPressure, scripted knowledge lookup/online boundaries),
D4 ensures on is_mutation (result == result).

## Findings pinned, not fixed

- First `"name"` anywhere wins, even inside arguments placed before the outer name; `\u` JSON escapes are not decoded (`add\u005ftodo` -> `addu005ftodo`); a malformed first <tool_call> breaks parsing and a later valid call is ignored; bare JSON in prose is treated as a tool call.
- Full TOOLS_SYSTEM prompt is stale (only todo tools, no write_note) while the terse prompt advertises all 9 tools.
- Todo newline is stripped, not space-replaced (`a\nb` -> `ab`); numeric remove out of range does not fall back to substring; non-UTF8 todo file reads empty and the next add overwrites it.
- Legacy dispatch reports unknown for new tools; default dispatch allows legacy todo mutations but denies write_note; confined /HOME paths reject `..`/absolute escapes, empty path means /HOME; read cap 2,000 chars, binary NUL rejected; write-note names sanitised/truncated to 8 chars; consent only for mutations.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 71 checks, strip recipe in header.

## Round 20 proved-log fixes (21 Dec 2026, local only)

First proved build: 5 errors. Fixes, behaviour identical
(differential **82/82** rerun): todo_snapshot invariant
`length now.items` (Vec field, no `.now`); parse_tool_call /
json_object_field slices via `get()` (ranges always valid:
find position / ascii braces, start ≤ i added to the
json_object invariant) instead of direct indexing whose
fits goals auto could not discharge; parse_tool_calls loop
typed `0usize..4` and head invariant strengthened to
`length out ≤ 3` (a 4th push breaks; ≤ 4 alone allowed a
5th in the abstraction, so the ≤ 4 ensures failed);
dispatch_with_consent consent bound `+ Unconditional`
(callback must have no preconditions, as hid-report's
`dyn FnMut + Unconditional` sink; generic-bound form is
unverified -- if the VM rejects it, switch to
`&mut (dyn FnMut(&str, &str) -> bool + Unconditional)`).
No contract weakened.
