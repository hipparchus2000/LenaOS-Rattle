# tokenizer — BPE over a precomputed TOKT table

**PROVED 21 Dec 2026 (round 13):** `bazel build
//tokenizer/proved:tokenizer` exit 0 on the Hetzner VM, and
the unproved `//tokenizer:tokenizer` also exit 0. Census-13
goals (rd_u32/load/id_of/merge_rank/encode/decode) were
closed with counted while loops, subtraction-form checked
arithmetic, and loop invariants in `proofs/Invariants.antt`
— no clause weakened. One original clause was **false** and
is corrected, with the counterexample in the source header:
`merge_rank` claimed `rank < length merges_sorted`, but
dedup shrinks `merges_sorted` while ranks keep pre-dedup
values (merges `[(0,0,_),(0,0,_),(1,1,_)]` dedup to length
2 holding rank 2); it now claims the true bound
`0 < length merges_sorted` for a found merge. That was a
contract bug, not a LenaOS code bug, so nothing was merged
back to LenaOS Rust (the overflow/cast sites are likewise
unreachable in the Rust source: `pos` only advances within
`data`, `len > 1024` short-circuits, >2^32 tokens cannot
fit in memory). The differential tests were re-run against
the contract-stripped Rust after the rewrite: 61/61 passed
21 Dec 2026.

**The headline findings are table trust, not the BPE loop.**
The encode loop itself is textbook and behaves exactly as
hand-computed in every vector: lowest-rank adjacent pair
first (rank beats left-to-right position), all
non-overlapping occurrences merged in one pass, chained
merges, byte fallback, termination even when a merge's
output is its own left input. What is not checked is the
table: a merged token's bytes need not equal
left-bytes ++ right-bytes, so encode can produce ids whose
decode is not the input (`"ab"` → `ZZ` in the pin); empty
tokens and duplicate token bytes are allowed; duplicate
single-byte tokens resolve last-id-wins for encode's byte
fallback while `id_of` returns the first match; duplicate
merge pairs resolve lowest-rank-wins. After `load`, the
pub `merges` field is always empty (cleared once the sorted
copy is built, ~1.8 MB saved on the real vocab per the
source comment), so rank order is unrecoverable from a
loaded `Tokenizer`. And `tokens`/`merges` are pub while
`merges_sorted`/`byte_token` are private load-time
snapshots, so mutating `tokens` afterwards desynchronises
the tokenizer: a pushed single-byte token is findable by
`id_of` and decodable but `encode` still errors on that
byte; truncating `tokens` leaves `encode` returning ids
`decode` then silently skips. Smaller pins: `decode`
silently skips unknown ids and lossy-decodes (U+FFFD);
`encode` does no pre-tokenization (merges apply across
spaces) and does not recognise special tokens
(`<|im_start|>` encodes byte-by-byte even when the table
contains it; `id_of` is the only way to reach it); `load`
ignores trailing bytes; a token over 1024 bytes errors with
the same "truncated token bytes" message as a genuinely
truncated one. Fixing any of this is a LenaOS source change
for Jeff to commission, not a translation change; the
translation is verbatim.

This is the tokenizer half of the inference stack, paired
with `components/gguf`: the GGUF reader deliberately counts
the ~151k-string vocabulary instead of storing it, and this
component loads the precomputed TOKT table built from it on
the host. The linking server owns the table file and hands
over its bytes; building the table stays a host-side job.

AI tranche (20 Dec 2026): the BPE tokenizer as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`). No
syscalls; no file I/O in the component.

## Provenance

- Source: `kernel/src/common/ai/tokenizer.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  210 lines (verified by `wc -l`), no dependencies beyond
  `alloc`, no host edges at all — no printing, no kernel
  calls, no other LenaOS module referenced.
- Converted: the whole file — `Tokenizer`, `rd_u32`,
  `load`, `id_of`, `merge_rank`, `encode`, `decode` —
  verbatim bodies/constants. Extraction was mechanical; a
  line check confirms every source line outside the module
  doc is verbatim in `src/lib.rt` apart from the
  deviations/contracts below (0 non-verbatim lines).
- Omitted/stubbed: nothing. There is no pre-tokenizer,
  special-token handling or table writer in the source to
  convert; those absences are pinned as behaviour, above.
- Deviations: D1 `alloc::` → `std::` in the two use lines
  (no other `alloc::` path occurs). D2 7 single-line
  contract clauses and 3 `#[total]` marks added
  (`#[total]` only on the non-allocating, non-panicking
  `rd_u32`, `id_of`, `merge_rank`; `load`/`encode`/`decode`
  allocate). Contracts claim only bounds and empty cases —
  notably `length t.merges ≡ 0` after load, which is true
  and is itself a finding: "encode and decode are
  inverses" is **not** claimed, because an inconsistent
  table (accepted, above) breaks it.

## Limits and bugs preserved (honest list)

- **Table consistency unchecked** (above): merged bytes
  vs parts, empty/duplicate tokens, duplicate byte tokens
  (last wins encode / first wins `id_of`), duplicate merge
  pairs (lowest rank wins).
- **Pub-field desync** (above): `merges` always empty
  after load; mutating `tokens` desynchronises encode
  from `id_of`/`decode`.
- **Encode/decode edges:** unknown byte is an error (no
  partial result), unknown decode id is silently skipped,
  lossy UTF-8 with split characters reassembled before
  conversion, no pre-tokenizer, no special tokens.
- **Load caps:** 1,000,000 tokens/merges (checked before
  allocating, but `Vec::with_capacity` at the cap is
  allocated before the first element is read — pinned:
  count exactly 1,000,000 with no tokens errors
  "truncated token", not "absurd"), 1024 bytes per token
  with the misleading shared error message, merge ids
  range-checked, token bytes not UTF-8-checked, trailing
  bytes ignored. All error strings pinned exactly.

## Files

- `src/lib.rt` — the translation, findings and round-13
  deviations (D3) in its header.
- `proofs/Invariants.antt` — loop invariants (tokens/merges
  counts and the 1,000,000 cap carried through load;
  syms ≤ input length through encode's merge passes).
  `proofs/Lib.antt` is the default tactic only; no
  hand-written tactic answers were needed.
- `tests/differential.rs` — 61 checks over hand-built TOKT
  fixtures (layout in the test header) with hand-computed
  BPE expectations: rank-beats-position, all-occurrences
  one-pass merging, chained and doubling merges (64 a's →
  one token, 63 → the binary decomposition), full
  256-byte fallback, UTF-8 split/lossy decode, special
  tokens, malformed/truncated/absurd tables with exact
  error strings, and the finding pins above. Run against
  stripped Rust, 61/61 passed. `tests/lib.rs` is generated
  by the recipe and deleted afterwards.

## Remaining checklist

1. Decide with Jeff whether the findings (merged-bytes
   consistency check, duplicate resolution, pub-field
   desync, the 1024-byte error message) get fixed in the
   LenaOS source — then re-translate and invert the
   finding pins. Proved as-is for now. The real Qwen table
   (151,936 tokens / 151,387 merges per the source header)
   as an external oracle is still outstanding.
2. Fuzz table bytes and encode inputs differentially
   against the Rust original.
