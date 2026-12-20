# tokenizer — BPE over a precomputed TOKT table

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 61/61 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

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

- `src/lib.rt` — the translation (272 lines), findings in
  its header.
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

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Tokenizer`
   model reference in the load clauses; adjust syntax, not
   semantics.
2. Decide with Jeff whether the findings (merged-bytes
   consistency check, duplicate resolution, pub-field
   desync, the 1024-byte error message) get fixed in the
   LenaOS source first — then re-translate and invert the
   finding pins — or proved as-is. The real Qwen table
   (151,936 tokens / 151,387 merges per the source header)
   as an external oracle belongs in that session too.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz table bytes and encode inputs
   differentially against the Rust original.
