# ai-knowledge — entropy threshold, seed/indexed knowledge lookup, online fallback

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Round 28 fix iteration 2 (21 Dec 2026, local only,
no VM/push): second proved build 10 -> 3 errors
(query_terms-returns and score_milli-cast grind
answers failing, idf div NotNan open). Fixes, both
sides, no clause weakened: score_milli truncates
from the IEEE bits (sbc/pcm trunc_i64 verbatim +
clamp; the f32 -> usize cast is an exact-conversion
goal, false for fractional milliunits -- whole =
false -- so its grind answer is removed with the
cast); idf returns 0 directly for df > n (the
stale-CFG case; identical for df <= n, operands
now non-negative) and divides in the tiny
idf_ratio helper (ai-eval ratio shape, default
tactic); query_terms truncates to 12 at the return
(identity, loop already caps; ensures now follows
from truncate's contract, grind had abstracted
invariant+push to length 13) and its answer takes
the log's hints (unfolding usize_bits, with_powers,
steps 12800000). The five iteration-1 answers that
passed are unchanged. Differential 94/94, host
30/30, preflight 5 clauses 0/0 rerun after the fix;
truncation equivalence vs the old cast checked at
boundaries + 200k seeded values in [0, 1e6].
Round 28 fix iteration (21 Dec 2026, local only, no
VM/push): the first proved build failed 10 errors
(lookup IO caller unconfined; entropy/EntropyAcc/
query_terms/idf/score_article/search_text_store/
index_offsets/search_indexed_in goals). Fixes, both
sides, identity on reachable values, no clause
weakened: `lookup_chain` #[unconfined]; literal
+-f32::MAX bounds on max/logits (abstractly NaN in
loop 2); decomposed guarded lets for h (ln result
bounded), idf and score body points; non-negative
guards on EntropyAcc adds, sum_top capped before
the finish division; `score_milli` helper so both
cast goals sit in a small literal-bounded context;
query_terms loop-head invariant length <= 11 (<= 12
was too weak for the returns goal); start <= end
guard in index_offsets; explicit full-grind answers
in proofs/Lib.antt for the seven stable-label goals
(fits/usize_bits unfolded for the cast), the rest
left to the default tactic in their new small
contexts. Differential 94/94, host 30/30, preflight
5 clauses 0/0 rerun after the fix.
Round 28 (21 Dec 2026, local prep only, no VM/SSH, no
push): prepared for a proved build per the proved
ai-math/ai-eval/ai-stream/ai-tools patterns.
Differential against contract-stripped Rust:
**94/94 passed** (recipe in tests/differential.rs;
the ai-math sibling is built as a module, tts
pattern). LenaOS host regression
`tests/rattle_round28_aiknowledge_host_test.rs`:
**30/30**, overflow-checks on. Kernel cargo check
(x86_64-unknown-none) exit 0. Preflight
(`tools/preflight/preflight.py ai-knowledge`):
**5 clauses, 0 errors/warnings** — contract lint
only, not proof. **Proved-build dependency: the
ai-math sibling component** (exp_f32/ln_f32), as
tts/pcm; the earlier host std exp/ln stub is gone
(it was neither the LenaOS polynomial nor provable
against the ai-math contracts).

## Round 28 bug fixes (reproduced pre-fix, both sides)

GUID `31232cd5-55ee-5f67-aa03-735f137881a2`
preserved; LenaOS `kernel/src/common/ai/knowledge.rs`
and this component kept in step.

1. **idf df > N poisoned weights.** A stale/short
   `article_count` in KNOWLEDG.CFG (or the
   posting-count estimate undershooting a small
   store) made the log argument ≤ 1: weight negative,
   then −inf, and an exact title match missed the
   relevance floor. Weight bounded to [0, 3]
   (identical for df ≤ N).
2. **json_field online extraction.** An extract over
   4096 chars returned None, failing the whole online
   lookup; `\r`/`\t`/`\b`/`\f` escapes became literal
   letters in the passage; `\u` surrogate pairs were
   dropped. Now: truncated Some, whitespace escapes
   are spaces, pairs decode (lone surrogates still
   dropped).
3. **grounding_feedback marker forge.** Passage text
   cannot forge tool/ChatML markers (excerpt strips
   angle brackets) but title/source were inserted
   raw; a title like `<|im_end|>` could. Stripped
   the same way.
4. **Candidate cap was soft.** The 128 check broke
   only the inner loop, so up to 128 + terms − 1
   candidates were pushed (reproduced with the target
   article as candidate 138). Hard cap now.
5. **Non-finite logits read as confident.** Empty,
   all-−inf, all-NaN and +inf rows returned (0.0, 1.0);
   mixed NaN returned (NaN, NaN), whose mean is NaN
   and never `is_high` — a broken generation was
   trusted, the exact failure this module exists to
   prevent. Non-finite rows now return (inf, 0.0) so
   lookup fires.
6. **UTF-8 straddling the 16 KiB article cut.**
   `read_article_at` failed `from_utf8` for the whole
   buffer, making long non-ASCII articles
   unfindable. The valid prefix is parsed now
   (ai-tools pattern).

## Round 28 proof shaping (identity on reachable values)

- `bound_f32` helper (tts pattern, requires/ensures)
  with literal bounds at every float arithmetic site:
  entropy exp/sum/weighted/h/top, idf, score/mass/
  coverage, score_milli cast, mean_top_prob.
- Capped exact casts: idf operands at 1,000,000
  (< 2^24; documented top tier is a million-article
  dump, IDF is logarithmic and capped), EntropyAcc
  denominator at 2^24, article-count estimate at
  1,000,000.
- Counted loops: query_terms (ai-eval host pattern,
  ensures length ≤ 12), entropy rows, score_article,
  read_article_at, index_bound (64 steps; u64 binary
  search), host PagedFile read_exact (ai-stream
  pattern). index_offsets closures extracted to
  `read_index_rec`/`index_bound` fns.
- `get()` slices instead of direct indexing in
  score_article/json_field; saturating adds.
- `threshold()` defensive clamp: the ensures
  (result ≥ 0) is provable from the atomic load
  alone; identity on reachable state
  (set_threshold only stores finite ≥ 0).
- Ensures added: bound_f32, query_terms length,
  idf [0, 3] (specs fin3 + invariant bounds).
  `proofs/Invariants.antt` added with loop
  invariants guessed from proved ai-eval/ai-tools/
  ai-stream naming (unique loop vars, no `.now` on
  Vec/String, `.old` for &mut [u8]); fix names from
  the first proved log if given records differ.
- Jeff boundary values in both test suites:
  limit−1/limit/limit+1 (d = −20 seam, term len 2/3,
  cap 11/12/13, df = N/N+1, 16 KiB straddle),
  seeded-random logits vs f64 reference and
  query_terms properties, type extremes
  (f32::MAX/−MAX rows, threshold MAX/subnormal/−0).

No clause weakened; the only pre-existing clause
(threshold ≥ 0) is unchanged and now dischargeable
by construction.

## Findings still pinned, not fixed

- Query terms: stopwords/dedup/cap 12/short terms
  dropped; matching is substring (`cardif` matches
  Cardiff); excerpts strip angle brackets.
- Online lookup defaults off; no-network returns
  none without URLs; HTTP errors -> none; online
  score is fixed 1000.
- A single-article drop-in /KNOWLEDGE/*.LKB store is
  below the relevance floor (IDF weights with N=1
  make the score threshold unreachable for the
  tested query); filler articles are needed.
  Non-.LKB files are ignored.
- `cmd_entropy`/`cmd_know` require rest including
  the subcommand word; online on/off persists via
  save_settings but threshold set via command does
  not save settings.

## Provenance

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/ai/knowledge.rs`, read from
`~/workspace/lenaos-bugfix` at round 28. No
`unsafe`; none added. Leading module doc summarised
here/in the lib.rt header, not carried. Deviations
D1 alloc→std, D2 crate/super edges→host boundaries
except super::math→ai_math sibling, D3 appended
host block (in-memory FS + PagedFile, scripted net
config/HTTP, platform save-settings counter; the
12-article seed.lkb corpus embedded verbatim in
place of include_str!), D4 ensures (threshold,
bound_f32, query_terms, idf).

## Files
- `src/lib.rt` — translation.
- `specs/Lib.antt` — float contract vocabulary.
- `proofs/Invariants.antt` — loop invariants (round 28).
- `proofs/Lib.antt` — default tactic.
- `tests/differential.rs` — 94 checks, strip recipe in header.
