# gguf — GGUF v3 header reader, alignment trusted as-is

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 172/172 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline findings are trust, not crashes.** The parser
is well hardened against absurd counts (100,000 tensors /
metadata pairs, 1,000,000 bytes per string, 10,000,000 array
elements, 8 dimensions, 16 MiB of stored header bytes — all
pinned at and over the cap), and malformed input errors
cleanly, never panics, in every vector. What it does not do
is validate the header against the format or the file:
`general.alignment` 7 rounds the tensor-data offset up to a
multiple of 7, alignment `u64::MAX` is accepted with
`data_offset = u64::MAX`, tensor offsets/dimensions can
point anywhere, zero dimensions and zero `n_dims` are
accepted (`n_dims` 0 gives `n_elements` 1 by empty product),
and unknown/reserved ggml type ids (4, 5, 31+) parse fine,
only making sizes `None`. Smaller pins: `get_u32` truncates
a `Uint` above `u32::MAX` via `as u32` (0x1_0000_0005 reads
back as 5); bool metadata accepts any nonzero byte; an
array of unknown/nested element type (9, 99) with length 0
is accepted because the type is only checked per element;
skipped string-array elements are not UTF-8-validated
(captured ones are); duplicate keys resolve first-wins,
including `general.alignment`. Capture mode
(`parse_from_opts(.., true)`) is keyed by name + element
type only, so `tokenizer.ggml.tokens` as a u32 array
captures as `IntArray` and a suppress-token key as a string
array captures as `StrArray`. And the stored-bytes cap is
checked after each value is already allocated, and
asymmetrically: capture mode raises the metadata cap to
64 MiB but the tensor-name check still uses 16 MiB, so a
capture-mode header storing 17 MiB of metadata parses with
zero tensors and then fails `CountTooLarge` on the first
tensor name, even an empty one. All pinned in the tests.
Fixing any of this is a LenaOS source change for Jeff to
commission, not a translation change; the translation is
verbatim.

This is the header half of the inference stack: metadata +
tensor table, tensor data never read. The linking server
owns the model file and hands over a slice (`parse`) or any
sequential `ByteSource` over its own file access
(`parse_from`/`parse_from_opts`, source borrowed and left
positioned exactly after the header — pinned with a counting
source); the tokenizer vocabulary itself stays counted-not-
stored here, as in the source, and lives in
`components/tokenizer` as a precomputed table.

AI tranche (20 Dec 2026): the GGUF reader as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`). No
syscalls; no file I/O in the component.

## Provenance

- Source: `kernel/src/common/ai/gguf.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 699 lines
  (verified by `wc -l`), no dependencies beyond
  `alloc`/`core::fmt` and the kernel console macro in
  `print_summary`.
- Converted: `GgufError` + `Display`, `MetaValue` +
  `short()`, `TensorInfo` (`n_elements`/`size_bytes`),
  `ggml_block`, `ggml_type_name`, `GgufFile`
  (`get`/`get_u32`/`get_string`/`total_tensor_bytes`), the
  `ByteSource` trait, `SliceSource`, the `&mut S` blanket
  impl, the private `Reader`, `parse`, `parse_from`,
  `parse_from_opts`, `MAX_STORED_HEADER_BYTES` — verbatim
  bodies/constants. Extraction was mechanical (asserted
  substitutions); a line check confirms every source line
  outside the module doc and `print_summary` is verbatim in
  `src/lib.rt` apart from the deviations/contracts below
  (the 9 non-verbatim lines found are `print_summary`'s
  opening lines, omitted per D2).
- Omitted (the one host edge): `print_summary` (source
  lines 619–699), which prints through `crate::println!`.
  Documented boundary, not a silent drop: formatting a
  summary is the linking server's job, and everything it
  printed is reachable through the converted accessors
  plus `MetaValue::short()` and `ggml_type_name()`. There
  is no tensor-data reader, writer or validator in the
  source to convert.
- Deviations: D1 `alloc::` → `std::` throughout and
  `core::fmt` → `std::fmt`. D2 `print_summary` omitted
  (above). D3 20 single-line contract clauses and 8
  `#[total]` marks added (`#[total]` only on the
  non-allocating, non-panicking `n_elements`, `size_bytes`,
  `ggml_block`, `get`, `get_u32`, `get_string`,
  `total_tensor_bytes`, `SliceSource::new`; parsing and
  string formatting allocate, so they are not total).
  Contracts claim only version/alignment/data-offset
  shape, empty cases and table entries: "the header is a
  valid GGUF file" is **not** claimed — it is false of
  this source (above).

## Limits and bugs preserved (honest list)

- **Alignment trusted** (above): 0 becomes 32 and a
  non-`Uint` value is ignored, but any other u64 stands,
  non-power-of-two and beyond-EOF included; only a
  wrapping `div_ceil * alignment` multiply errors, and
  that path is unreachable from a small header (pinned
  reachable behaviour: `u64::MAX` accepted). First
  duplicate wins.
- **Tensor table not validated** (above): offsets, dims
  and type ids unchecked against the file; trailing bytes
  after the header ignored; `size_bytes` rounds up to
  whole ggml blocks and saturates rather than overflowing
  (`n_elements` saturates too).
- **Accessor quirks:** `get_u32` truncation, first-match
  `get`, wrong-type lookups are `None` (a signed metadata
  value is invisible to `get_u32`/`general.alignment`).
- **Value parsing:** bool any-nonzero, length-0 unknown
  element arrays accepted, skipped strings not
  UTF-8-checked but length-capped, capture keyed by
  name+element-type, stored-bytes cap post-hoc and
  asymmetric between metadata (64 MiB capture) and tensor
  names (16 MiB always). Float32 metadata widens to f64
  as-is (NaN, −0 pinned). Empty keys and empty tensor
  names are accepted.

## Files

- `src/lib.rt` — the translation (734 lines), findings in
  its header.
- `tests/differential.rs` — 172 checks over hand-built
  GGUF v3 fixtures (layout in the test header; no real
  model file used): every scalar/array value type, capture
  on/off per key, tensor table and alignment arithmetic
  hand-computed, the full 31-entry ggml type table plus
  reserved/unknown ids, size rounding/saturation,
  malformed/truncated/absurd-count inputs at and over
  every cap, a counting/failing `ByteSource` pinning
  header-only consumption and the `&mut S` blanket impl,
  and the finding pins above. Run against stripped Rust,
  172/172 passed. `tests/lib.rs` is generated by the
  recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.GgufFile`
   model reference in the parse clauses; adjust syntax,
   not semantics.
2. Decide with Jeff whether the findings (alignment
   validation, `get_u32` truncation, length-0 unknown
   arrays, capture keying, the asymmetric stored-bytes
   cap) get fixed in the LenaOS source first — then
   re-translate and invert the finding pins — or proved
   as-is. A real llama.cpp GGUF file as an external oracle
   (the source header's 338/338 tensor-offset chain claim)
   belongs in that session too.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz header bytes differentially against the
   Rust original (truncations and count fields especially).

## Round 21 (21 Dec 2026, local, proved-log fix)

Against the round-20 proved log (1 error: clauses on a
trait-impl method). The SliceSource offset bound
(`self.new.off ≤ length self.new.data`) moved to inherent
`read_exact_slice`/`skip_slice` methods with the trait impl
delegating — the trait cannot name SliceSource's fields, and
the proposition is unchanged, still proved where the body
lives. Also: `get_u32`'s truncating cast masked (same value),
`Reader::take` gains a length ensures (its callers index the
buffer), `Reader::i8` via `i8::from_le_bytes` (same value, no
cast goal), parse loop invariants now carry
`length metadata ≡ _mi` / `length tensors ≡ _ti` and the
string-array loop its `si ≤ length v` bound. No clause
weakened. Differential re-run (adapted strip: also removes
`#[unconfined]`/`#[total]`/`Drop`): 187/187. Preflight clean.
Expected remaining: format-length goals in `MetaValue::short`,
`data_offset % alignment` arithmetic, Reader try_into goals
if the take ensures does not discharge them.

## Round 22 (21 Dec 2026, local, proved-log fix)

Against the
round-21 log (2 errors, contracts stage). SliceSource
ensures now `length (self.new.data.now)` (data is a slice
reference; same bound). Reader-value / parse_from_opts
invariants carry the len / n_dims caps their preservation
rests on. No clause weakened. Seeded/boundary differential
block added (ggml ty range, u32 type boundaries/midpoints):
197/197. Preflight clean. Theorem stage not yet reached
in the log, so expect first theorem goals next round
(format-length in short()/ggml_type_name, alignment
modulo, Reader take length).

## Round 23 (21 Dec 2026, local, proved-log fix)

Against the round-22 log (10 errors). Invariant
record corrected to impl-Reader-S-value (generic
segment) and parse_from_opts takes the
string-String-read Hidden binder the log directs.
Empty-case ensures rest on strengthened loop
invariants (accumulator initial value at i = 0 /
empty table). ggml_block ensures strengthened
(ty 5 -> None, Some block bounds 1..=256 /
1..=292, discharging size_bytes' div_ceil).
short()/ggml_type_name pad-if-short branch facts
state their length ensures (format!/literal
lengths were open goals); no push fires on a
real name. CONTRACT BUG corrected, false as
stated: ggml_type_name ensures claimed length
>= 3 but "I8" (ty 24) is 2 bytes; ensures is
>= 2 now, differential ggml-name-24 caught the
padding form. SliceSource inherent methods gain
the off <= len requires their ensures needs
(false without it: a failed read leaves off
unchanged; off is private and maintained by
construction in LenaOS), trait impl guards the
same condition with the same Truncated result.
Reader f32 -> f64 cast bounded with NaN/inf
preserved. Seeded/boundary block (dims product
vs saturating fold, short lengths, f32 metadata
at cast boundaries): 213/213. Preflight clean.
Risks: Hidden-binder definition form is the
log's directed shape but unconfirmed against
the kernel; parse_from_opts alignment-modulo
and Reader take-length goals may surface next.

## Round 24 (21 Dec 2026, proved-log fix)
ggml_block ensures: `∧` is not conjunction --
rewritten as pair type `(1 ≤ e) × (e ≤ 256) ×
(1 ≤ b) × (b ≤ 292)`, same clause. That let the
contracts check through and exposed invariant
shape errors: Reader::value / parse_from_opts
givens take the hidden string-String-read
instance and the contract Generics argument
(binder order: hidden instance, then generics,
with `⦃unnamed-variable = ...⦄` on the contract
type); Reader loop fields are loop-_i /
loop-_i-then-matches / loop-_i-in_9. Returns
goals (empty dims/tensors, metadata/tensors
length caps) answered with explicit grind in
proofs/Lib.antt, hidden binder on the
parse_from_opts answers. No clause weakened.
Proved build exit 0 on the VM. Differential
213/213. Preflight clean.
