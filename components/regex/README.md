# regex — JS-flavoured backtracking regex engine

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 296/296 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline findings are the bounded search silently
missing matches, and `groups[0]` always being `None`.**
The engine enumerates each step's outcomes into a capped
state list (`MAX_STATES` 512, duplicates not deduplicated)
under a step budget (`MAX_BUDGET` 200,000 per start
position). `seq_states` checks `budget == 0` *before*
checking end-of-sequence, so a match whose last step spends
the final budget unit is discarded whole: sticky `a*`
matches 199,997 a's and returns `None` on 199,998, rather
than a truncated match — and unanchored `exec_from` then
rescans every later start with a fresh budget, which is
quadratic on long input (observed hanging >60 s on
`a*` over 250,000 a's in a probe; deliberately not pinned
at that scale). The state cap likewise drops real matches:
sticky `(?:a|aa|…|a^513)b` on 513 a's + `b` is `None`
(unanchored, the scan finds a later start instead). A
lookbehind that exhausts the budget yields `None` overall
for both polarities — the source comment's "negative
lookbehind may wrongly succeed" does not survive the
`seq_states` budget check in the paths tested. And
`Match.groups[0]` is always `None`: captures are seeded
with `None` and only `Group` nodes (index ≥ 1) write a
slot, so the whole-match span exists only as
`Match.start`/`end`, despite the `Caps` doc comment.
Repeat enumerates by repetition count, most first, so
capture choice differs from JS backtracking order —
`(a+)+$` on `"aa"` captures `(1,2)`, not `(0,2)` —
captures are not reset between iterations
(`(a(b)?)+` on `"aba"` keeps group 2 from iteration one),
and empty iterations are filtered, so `(a?)+`, `()+`,
`(?:)+`, `^+` and `(?=a)+` never match. There is no
recursion-depth limit anywhere (parser group nesting,
`seq_states` per sequence term, `Box<Node>` drop): a
200,001-char literal pattern stack-overflowed with an
abort in a probe, deliberately not pinned in the test
binary it would kill. Fixing any of this is a LenaOS
source change for Jeff to commission, not a translation
change; the translation is verbatim.

This is the browser JS engine's regex: literals, `.`,
`* + ? {n,m}` greedy/lazy, classes incl. `\d \w \s` and
negations, `^ $ \b \B`, capturing/non-capturing/named
groups, alternation, backreferences, escapes incl.
`\xHH \uHHHH \u{...}`, lookahead/lookbehind, `\p{...}`
property escapes (small set), and `g i m s y` flags
(`u`/`d` accepted and ignored). The linking server owns
pattern/text strings and any `lastIndex` state.

AI tranche (20 Dec 2026): the regex engine as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`). No
syscalls; no file I/O in the component.

## Provenance

- Source: `kernel/src/common/browser/regex.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  954 lines (verified by `wc -l`), no dependencies beyond
  `alloc`, no host edges at all — no printing, no kernel
  calls, no other LenaOS module referenced. No `unsafe`
  in the source (verified by grep); none added.
- Converted: the whole file — `Regex::compile`,
  `flags_string`, `exec_from`, the state-enumerating
  matcher, and the full parser — verbatim bodies/constants.
  Extraction was mechanical; a line check confirms every
  source line from the first `use` (line 26) is verbatim in
  `src/lib.rt` apart from the deviations/contracts below
  (0 non-verbatim lines; the module doc, lines 1–24, is
  summarised in the `lib.rt` header, not carried verbatim).
- Omitted/stubbed: nothing. Absences in the source (no
  named backreferences, no inline flags, no `lastIndex`
  state, 17-name `\p` set) are pinned as behaviour below.
- Deviations: D1 `alloc::` → `std::` at every occurrence
  (3 use lines, 8 `vec!` paths, 1 `format!` path). D2
  7 single-line contract clauses and 11 `#[total]` marks
  added (`#[total]` only on plainly non-allocating,
  non-panicking helpers: `scalar_or_never`, `is_word`,
  `is_space`, `eq_char`, `class_matches`, `prop_matches`,
  `prop_known`, parser `peek`/`peek_at`/`next`/`eat`).
  Contracts claim only bounds (`start ≤ end`,
  `flags_string` length ≤ 5, `group_names` length =
  `group_count`) — JS conformance, search completeness
  and capture correctness are **not** claimed, because
  the caps above break them.

## Limits and bugs preserved (honest list)

- **Bounded search** (above): budget-poisoned completion,
  quadratic rescan after budget exhaustion, `MAX_STATES`
  truncation with duplicate states burning the cap,
  lookbehind budget exhaustion yielding `None`.
  Catastrophic patterns at moderate size do terminate:
  `(a+)+$` on 28 a's + `!` and `(a|aa)+$` on 24 a's + `!`
  return `None` quickly.
- **Captures:** `groups[0]` always `None`; count-major
  repeat order; captures retained across iterations;
  lookahead keeps first-branch captures, negative
  lookahead discards; lookbehind tries earliest start
  first (`(?<=(a|aa))b` on `"aab"` captures `(0,2)`, JS
  `(1,2)`); backreference to an unmatched, forward, or
  nonexistent group matches empty (`\9` with no groups);
  `\10` is `\1` + `"0"`.
- **Lenient syntax:** leading `*`/`+`/`?` literal, `a**`
  is `a*` + literal star, duplicate flags accepted,
  named groups accept empty/duplicate/space-containing
  names, reversed class ranges compile and match nothing
  (`[z-a]`; `[Z-a]` under `i` lowercases to the empty
  range z..a), `[\d-z]` is digit-or-hyphen-or-z,
  unterminated `\u{41` still matches `"A"`, identity
  escapes pass through (`\cA` matches `"cA"`, `\k<x>` is
  literal). Strict: `[a-\d]`, `[\1]`, `\pL` without
  braces, inline flags `(?i)`, `a{2,1}`, u32-overflowing
  `{n}`, unknown flag/property — all compile errors,
  never panics (pinned under `catch_unwind`).
- **Semantics vs JS:** `\w` is Unicode alphanumeric + `_`
  (matches é; `\b` likewise), `\d` ASCII only, `.`
  excludes only `\n` (matches `\r`, U+2028), multiline
  `^`/`$` recognise only `\n`, ignore-case compares
  first lowercase chars only (U+0130 = `i`, Kelvin sign =
  `k`, long-s ≠ `s`), `\p{Nd}` is `is_numeric` (matches
  ²), indices are char indices (not bytes/UTF-16),
  surrogate and >U+10FFFF `\u` escapes map to U+10FFFF
  and match a literal one, `g` has no effect inside
  `exec_from` (no `lastIndex`; repeated calls repeat),
  sticky `from` past the end clamps to the end and can
  match empty there, `flags_string` drops accepted
  `d`/`u`.
- **Pub-field mutation:** flag fields are read live at
  match time, shrinking `group_count` discards captures
  (guarded, no panic), mutating `pattern` is inert (the
  parsed root is private).
- **No depth limit** (above): parser nesting,
  `seq_states`, matcher recursion and `Box` drop all
  recurse unbounded; 200 nested groups and a 2,000-char
  literal are pinned working, the observed 200k-char
  stack-overflow abort is not pinned.

## Files

- `src/lib.rt` — the translation (1,092 lines), findings
  in its header.
- `tests/differential.rs` — 296 checks: a table of
  hand-computed spans (literals, dot, greedy/lazy/exact
  quantifiers, classes, escape classes, anchors,
  alternation, backreferences, lookaround, named groups,
  `\p` properties, escapes, flags, lenient syntax,
  empty-iteration filtering, char-index Unicode, bounded
  catastrophic patterns), capture-vector checks, compile
  metadata, `exec_from` offsets/sticky/global, 36 invalid
  patterns and 5 invalid flags under `catch_unwind`,
  pub-field mutation, moderate depth, and the
  budget/`MAX_STATES`/lookbehind cap pins. Run against
  stripped Rust, 296/296 passed. `tests/lib.rs` is
  generated by the recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Regex` /
   `types.Match` model references; adjust syntax, not
   semantics. Note the matcher/parser recursion and the
   `Caps`/`Node` tree shapes will need a Rattle-side
   decision (depth limits are a finding, above).
2. Decide with Jeff whether the findings (`groups[0]`,
   budget poisoning/quadratic rescan, state-cap false
   negatives, count-major captures, capture retention,
   empty-iteration filtering, depth limits, lenient
   syntax) get fixed in the LenaOS source first — then
   re-translate and invert the finding pins — or proved
   as-is. A JS engine (V8/SpiderMonkey) as external
   oracle for the non-finding cases belongs in that
   session too.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz patterns/texts differentially against the
   Rust original (bounded lengths — see the quadratic
   rescan and stack-depth findings).
