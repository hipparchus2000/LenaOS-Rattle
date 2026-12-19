# Contract fixes — 19 Dec 2026 (evening)

Status: **UNVERIFIED.** Every fix below is a transcription made
after the bootstrap VM session, from its logs. Nothing has been
compiled or proved since. The preserved `rattle` binary cannot
check contracts on this machine (the `contracts` step needs
`--logic-hashes` and the standard-library logic, which are not
here), so the next VM session is the first real test. No
contract was weakened or deleted to make an error go away;
where a clause changed shape, the proposition is the same and
the change is listed.

Evidence: `~/workspace/proactivity/lenaos-rattle/artefacts/`
(`RESULTS.md`, `logs/*proved*.log`, `lena-build/` sources as
built). Syntax references: Rattle guide/handbook summaries of
anthropics/rattle @ 3237c14 (rattle.best/guide,
rattlehandbook.com/guides/contracts and /antt-basics,
prodogon.com/blog/rattle/rattle-contracts-and-specs and
/rattle-project-layout-and-build-rules).

## What the VM proved, and what it stopped at

Bodies: locale, a11y and tlsf compiled **unproved** (after the
three small fixes in RESULTS.md); fat's body compiled with its
clauses stripped. Proved builds: none passed; all stopped at
contract vocabulary, not code. Error counts: a11y 41, tlsf 16,
fat 15, locale 1. Note the checker appears to report only the
first unknown name per clause (e.g. tlsf's `AllocResult`,
`ListInvariant`, `mappingInsert` were never flagged, and
several a11y `ListenMode.*` occurrences were not), so every
occurrence was fixed, not only the flagged ones.

## Layout (all components, matching the VM build)

Every component is now a crate-shaped tree: `src/lib.rt`
(locale: `src/lib.rt` module root + `src/i18n.rt`,
`src/locale.rt`, `src/catalogue_table.rs`), `specs/Lib.antt`
where `specs.*` vocabulary is used, and a `BUILD.bazel`.
Renames: `fat32_read.rattle` → `fat-read-path/src/lib.rt`;
`i18n.rattle`/`locale.rattle` → `locale-catalogue/src/*.rt`
(+ the VM's 3-line `lib.rt`); `tlsf-allocator/src/heap.rt` →
`src/lib.rt`; `tlsf-allocator/specs/heap_spec.antt` →
`specs/Lib.antt` (prose preserved as comments at its end).

One deliberate deviation from the VM's BUILD files: the proved
target now carries the canonical name (`//tlsf:tlsf`, unproved
is `//tlsf:tlsf_unproved`), the opposite of the VM's
`tlsf`/`tlsf_proved`. Reason: `specs/Lib.antt` imports the
crate's generated types as `Rattle.tlsf.types`, and the crate
name follows the target name (VM log: module
`Rattle.a11y_proved.specs`). Under the old naming the proved
build's crate would be `tlsf_proved` and the import would not
resolve. If the old target names are wanted back, the specs
imports must change with them.

## Error classes and fixes

### 1. Fat: 16 clauses Rust-style, no braces (15 `expected {` errors)

All 16 `requires`/`ensures` clauses in
`components/fat-read-path/src/lib.rt` rewritten as AnTT
propositions (`≡ ≢ → × ⊎ ≥ ≤`, `result`, `self.old`/`self.new`,
`length` of the slice/List model, `b.now`/`buf.old`/`buf.new`).
The 15 reported errors cover 13 clause starts plus recovery;
`read_clusters`' ensures and `PagedFile::read`'s ensures were
not separately reported but were the same shape and are fixed.
Transcription choices, each preserving the proposition:

- `result.is_ok() ==> P(result.unwrap())` becomes
  `(v : T) → result ≡ Ok v → P(v)` (mount, read_clusters,
  read_file, paged read); `next_cluster`'s match becomes
  `(next : ℕ) → result ≡ Some next → 2 ≤ next × next ≤ 268435446`
  (literals for FAT_ENTRY_MIN/MAX, since private constants may
  not be in `types`).
- `read_blocks`: `specs.is_err result ⊎ length buf.new ≥ count * block_size`.
- `entry_to_cluster`: `(h << 16) | l` becomes
  `entry.now.cluster_high * 65536 + entry.now.cluster_low`
  (equal for u16 fields).
- `seek`: `offset.min(size)` becomes the two implications.
- `to_short_name`: `result.chars().count() ≤ 12` becomes
  `specs.charCount result ≤ 12`, charCount counting
  non-continuation UTF-8 bytes (exact for valid UTF-8).
- `scan_dir_entries`: `specs.ScanEntriesOk result self.bytes_per_cluster`,
  defined in specs as the original `.all(...)` over entries
  (name non-empty, not "."/"..", idx < bytes_per_cluster/32).
- `read_file`: the clause referenced `self.lookup(path)`, a
  Rattle function contracts cannot call. Now:
  `(v : List ℕ) → result ≡ Ok v → (e : types.DirEntry) →
  specs.IsLookupEntry self.now path.now e × length v ≤ e.size`,
  with IsLookupEntry defined in specs as lookup's graph
  (component split, directory walk, synthesised root entry).
  See uncertainty below: its ScanContains piece is outline-only,
  which makes this clause *stronger* than intended until
  formalised, not weaker.
- Mount clause keeps every conjunct, with
  `specs.IsPowerOfTwo` (exact disjunction for the u8) and
  `length fs.fat ≡ (fs.sectors_per_fat * fs.bytes_per_sector) / 4`.

New `components/fat-read-path/specs/Lib.antt`: is_ok/is_err,
IsPowerOfTwo, charCount, ScanEntriesOk, IsLookupEntry and
helpers. (is_ok is defined for completeness; clauses now use
the Ok-pattern form.)

### 2. A11y: `specs.is_ok/is_err/is_some` undefined; enum variants not in scope

- New `components/accessibility-state-machine/specs/Lib.antt`
  defining is_ok/is_err/is_some existentially
  (`is_ok r = (v : A) × r ≡ Ok v`) plus `andb`.
- Every clause occurrence `ListenMode.X` / `Indicator.X` /
  `PollDecision.X` → `types.ListenMode.X` etc. (22 ListenMode,
  6 Indicator, 3 PollDecision), and constants
  `WAKE_THRESHOLD_MILLI`, `WAKE_WINDOW_MS` → `types.*`
  (the compiler itself suggested `types.WAKE_THRESHOLD_MILLI`).
- VM body fix applied: `#[derive(Drop)]` on `LineWriter`.
- Three further clause bugs the VM had not reached (first-error
  masking): `length self.new.wake_phrase` named a method, not a
  field → `self.new.phrase_len`; `wake_armed ≡ (mode ≡ …)`
  compared Bool with a proposition →
  `(self.new.wake_armed ≡ true ↔ mode ≡ types.ListenMode.WakeWord)`;
  `idle_unload_min × 60000` used × (product) for multiplication
  → `*`. The one Bool error the VM did report,
  `result.load_llm ≡ (llm_present × llm_table_present)`, is now
  `result.load_llm ≡ specs.andb llm_present llm_table_present`.

### 3. Locale: contract string literal `"zero"` has no meaning

The proved build's only error: `"zero"` checked against the
`&str` model `RefValue (List ℕ)`. `plural_category`'s clause
now compares `result.now` against byte lists
(`[ 122, 101, 114, 111 ]` for "zero", etc.), keeping all six
alternatives. No `specs.*` is used in locale, so no
`specs/Lib.antt` was created (the VM showed an absent specs
module is fine). Locale's other clauses (`result < 13`,
`result < 5`, `result ≡ 0 ⊎ result ≡ 5 ⊎ result ≡ 6`) passed
the contracts step as-is and are untouched.

### 4. Tlsf: all `specs.*` predicates undefined; heap_spec.antt not included

- VM body fix applied: 9 multi-line clauses reformatted so the
  AnTT text starts below the `{` (init ensures; insert_free,
  remove_free, alloc, dealloc requires+ensures).
- `specs/heap_spec.antt` (pseudo-AnTT prose) transcribed into
  `specs/Lib.antt`: every name the clauses use is defined —
  EmptyHeap, ValidWindow, ValidHeap, Initialised, usedBytes,
  totalBytes, churnCounters, InsertableSize, mappingInsert,
  mappingSearch, ListInvariant, InsertableFreeBlock,
  FreeBlockInserted, ListedFreeBlock, FreeBlockRemoved,
  FindBlockResult, BestFitResult, AllocArgsInRange,
  AllocResult, FreeablePointer, DeallocResult, ReadableWindow,
  ValidateResult — over ghost state (mem, live) as the prose
  specifies: tiling with no adjacent free blocks, used
  accounting, free-list/bitmap coherence, live-entry
  correspondence and disjointness, churn consistency, frame
  conditions on alloc/dealloc, honest-failure and coalescing
  content. The original prose is preserved as comments at the
  end of the file; where definition and prose differ, the
  prose is the contract and the definition is the bug.
- Two clauses changed from function to relational form, same
  proposition, because the value depends on ghost memory and
  cannot be a function of the fields alone:
  `result ≡ specs.largestFreeBlock self.now` →
  `specs.LargestFreeBlock self.now result`, and
  `result ≡ specs.liveHistogram self.now` →
  `specs.LiveHistogram self.now result`.

### 5. Supervisor: Rust-style clauses inside braces

`userspace/supervisor/src/lib.rt` had never been compiled; its
5 clauses used `==`, `==>`, `!=`, `&&`, `||`, `!`,
`result.is_some()`, `forall i in 0..n`, and array indexing.
Transcribed: `≡ → ≢ × ⊎ ¬`, `types.PrincipalKind.System`,
`types.Scope.*`, `types.MAX_SERVERS`/`MAX_RESTARTS`,
`specs.is_some`, `(i : ℕ) → i < … →`, and indexing via a
`specs.Nth` relation over the List model with
`(g : types.Grant)` / `(slot : types.ServerSlot)` binders.
New `userspace/supervisor/specs/Lib.antt`: is_some, Nth.
No proposition changed.

## Remaining uncertainty (in the order the VM will hit it)

1. **Specs import modules.** `Result/Ok/Err/Option/Some/None`
   are imported from `RattleGenerated.Prelude` (the clause
   prelude) — a guess. `ℕ`/operators from `Prim.Native.Nat`,
   `Bool/cond/false` from `std.Bool`, `ltb` from `native.Bool`,
   `≡` from `std.Path`, `List/length` from `native.List` are
   documented; `⊥/Unit/×/⊎/≢` from `std.Logic`/`std.Path` and
   operator-import spellings (`◌≤◌` etc.) are pattern guesses.
   The compiler's errors usually name the right module
   (it did for `types.WAKE_THRESHOLD_MILLI`); fix imports first.
2. **`types.*` shape.** `types.ListenMode.Off`,
   `types.Fat32Fs`, `types.DirEntry`, `types.Grant`,
   `types.ServerSlot`, `types.MAX_SERVERS` assume the generated
   `types` module mirrors type/variant/constant names. If the
   generated names differ (hyphenated, flattened), every clause
   binder/variant needs the real spelling — one search-replace
   per name once known.
3. **Generated-types import in specs.** Tlsf/fat specs import
   `Heap`/`Fat32Fs`/`DirEntry` from `Rattle.tlsf.types` /
   `Rattle.fat.types` and access fields (`h.used`, `e.size`).
   Field names, the module path, and whether private fields
   (Heap's, Fat32Fs's) are visible to specs are all unconfirmed.
4. **AnTT definition syntax.** Recursive `abbrev pub`
   definitions (charCount, Nth, Tiling, …), list patterns
   (`[]`, `x ∷ xs`), `zero`/`suc` patterns, tuple literals
   `(0, 0)` and projections `.0/.1/.3`, record declaration
   (LiveEntry), `Unit {0}`, `record {}` for `()`, universe
   `Type 0` for payloads, and `↔`/`¬` in clauses are all
   best-effort from handbook examples.
5. **Models.** `&str` result as `result.now : List ℕ` (locale),
   String/Vec/slice as `List ℕ` bytes, raw pointers as `ℕ`,
   `[(u64, u64); 26]` as `List (ℕ × ℕ)`, tuple entry
   `(String, DirEntry, u32, usize)` as `List ℕ × E × ℕ × ℕ`,
   `Result<(), &'static str>` as `Result Unit E`. The locale
   error message supports the first; the rest are inference.
   `self.field` for `&self` methods (a11y indicator, fat
   cluster_to_sector, supervisor check) was *not* flagged by
   the VM where it appeared before a flagged name, so it was
   kept; if it errors, it becomes `self.now.field`.
6. **Ghost-state encoding (tlsf).** Existential (mem, live)
   per predicate; conjunctions of two existentials do not force
   the same mem (mitigated by ∀-mem forms for
   Listed/InsertableFreeBlock). Proper fix remains a ghost
   field / Model on Heap. `ValidWindow` states only its
   arithmetic part; the ownership part needs separation-logic
   vocabulary. `ValidateResult`'s `Ok (record {})` is a guess
   for the unit model.
7. **Fat lookup relation.** `ScanContains` is outline-only
   (LFN assembly incl. the preserved name3+name2+name1 order,
   chain-walk bound, deleted/end markers, find_entry name
   match not yet formalised). Until it is exact, read_file's
   clause is stronger than the original, so its proof will
   block there — by design, not silently weaker.
8. **Proofs.** Even with contracts checking, proved builds
   will stop at open proof goals: there is no `proofs/Lib.antt`
   (default tactic `auto`) and no loop invariants yet. That is
   the next phase; this phase's gate is the contracts step.

## Exact VM commands to verify

Assemble a workspace mirroring the VM's `lena-build/` (the
artefacts' BUILD.bazel targets were `//a11y:a11y` +
`//a11y:a11y_proved`, likewise tlsf/fat/locale; names here are
swapped per the layout note above, and supervisor is new):

```sh
mkdir -p lena-build/{a11y,tlsf,fat,locale,supervisor}
cp -r components/accessibility-state-machine/src components/accessibility-state-machine/specs components/accessibility-state-machine/BUILD.bazel lena-build/a11y/
cp -r components/tlsf-allocator/src components/tlsf-allocator/specs components/tlsf-allocator/BUILD.bazel lena-build/tlsf/
cp -r components/fat-read-path/src components/fat-read-path/specs components/fat-read-path/BUILD.bazel lena-build/fat/
cp -r components/locale-catalogue/src components/locale-catalogue/BUILD.bazel lena-build/locale/
cp -r userspace/supervisor/src userspace/supervisor/specs userspace/supervisor/BUILD.bazel lena-build/supervisor/
cat > lena-build/MODULE.bazel <<'EOF'
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle-src/rattle")
EOF
cd lena-build
```

Sanity (in the rattle checkout, as on the VM):
`echo hello | bazel run //tests/programs/cat`

Body regression first (must still build; guarantees nothing):

```sh
bazel build //a11y:a11y_unproved //tlsf:tlsf_unproved //fat:fat_unproved //locale:locale_unproved //supervisor:supervisor_unproved
```

Then contracts, one component at a time, capturing logs. The
`.dev` target is the handbook's `antt check --allow-holes`
equivalent (prints goals/errors without demanding proofs);
the plain target is the full proved build, expected to stop
at open proof goals once contracts check:

```sh
bazel run //locale:locale.dev   2>&1 | tee locale-contracts.log
bazel run //a11y:a11y.dev       2>&1 | tee a11y-contracts.log
bazel run //fat:fat.dev         2>&1 | tee fat-contracts.log
bazel run //tlsf:tlsf.dev       2>&1 | tee tlsf-contracts.log
bazel run //supervisor:supervisor.dev 2>&1 | tee supervisor-contracts.log
bazel build //locale:locale //a11y:a11y //fat:fat //tlsf:tlsf //supervisor:supervisor
```

Fix order if errors return: specs imports (uncertainty 1),
then `types.*` spellings (2), then specs syntax (4), then
models (5). Report per component: contracts step pass/fail
with first errors, unproved build pass/fail, and only then
proof-goal counts. Nothing is verified until a proved build
passes; an unproved build guarantees nothing.
