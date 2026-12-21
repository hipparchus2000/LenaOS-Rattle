# fat-read-path — provenance

Translated 19 Dec 2026, read-as-text only: the LenaOS source was read,
never compiled or executed, for this translation. **UNVERIFIED** — not
compiled under Rattle, not proved, not differential-tested. Compile and
proof wait on slice 0 (toolchain spike, needs a ≥32 GiB x86-64 Linux
machine; see `../../slice0-toolchain-spike/README.md`).

## Source

- Repo: LenaOS (`hipparchus2000/LenaOS`), local checkout
  `~/workspace/lenaos-beta/repo`, commit
  `5d18823bc2e9f31136835b01695fabfbb80f8cd1` (19 Dec 2026, "OOM
  acceptance: 9,700-char typing run recorded honestly"), working tree
  clean for the files below.
- Main file: `kernel/src/common/fs/fat32/mod.rs` (1,947 lines),
  sha256 `5f0684b97c04050f732be302a027f7eb0f9c2a4b2374671ab2ca78c7edd42c89`.
- Types file: `kernel/src/common/fs/mod.rs` (FsError, FileType,
  Permissions, Metadata, INode), sha256
  `a63cfa972cd68d2e64aa85fd2277981c35fd5c442080841e8819fd83daecc767`.
- Device interface: `kernel/src/common/storage/mod.rs`,
  `trait BlockDevice` (read_blocks/write_blocks/block_size/block_count/
  flush/name). Only `read_blocks` and `block_size` are used by the read
  path.

## Line map (original → translation)

| Original lines | Item | In translation |
|---|---|---|
| 26–107 | BootSector, DirEntry, LfnEntry, attr/FAT constants | yes, decode functions added (D3) |
| 110–145 | Fat32Fs struct | yes, write state dropped (D2) |
| 149–344 | `new` (mount: BPB validation, FAT cache load) | yes (D1, D4, D6) |
| 347–378 | cluster_to_sector, read_cluster, next_cluster | yes (write_cluster excluded) |
| 380–436 | read_clusters | yes |
| 438–636 | scan_dir_entries, read_dir_entries, find_entry, to_short_name | yes |
| 638–678 | lookup, entry_to_cluster | yes |
| 693–1049 | FAT write/alloc/free, dir-entry write, name validation, split_parent | **excluded (write path)** |
| 1050–1328 | write_file, delete_file, rename_file, create_dir | **excluded** |
| 1329–1338 | copy_file | excluded (read half is read_file) |
| 1340–1405 | list_dir, read_file, open_paged | yes (D5) |
| 1407–1464 | create_stream_writer | **excluded** |
| 1466–1473 | attrs_to_file_type | yes |
| 1484–1607 | PagedFile (seek/read/read_exact/read_at) | yes (D5) |
| 1609–1740 | StreamWriter | **excluded** |
| 1742–1791 | FileSystem: name, root, read_metadata, read | yes, as `fs_*` methods (D7) |
| 1792–1923 | FileSystem: write, create, remove (+ write_metadata) | **excluded** |
| 1864–1870, 1924–1937 | FileSystem: lookup, read_dir | yes, as `fs_lookup`, `fs_read_dir` |
| 1939–1947 | mount(), init() | no (kernel registration glue) |

## Deviations (complete list; anything else differing is a bug in the translation)

- **D1 — Device becomes a byte image.** `Box<dyn BlockDevice>` →
  `image: Vec<u8>` + `block_size: usize`; `read_blocks` is a free
  function over the image returning IoError for out-of-image reads or a
  too-small buffer. The kernel devices' behaviour in those cases is
  unknown (CONTRACTS.md H6). This makes the read path a pure function of
  (image, block_size, free_heap), which is what differential testing
  needs.
- **D2 — Mutexes become plain fields.** `Mutex<Vec<u32>>` FAT cache and
  `Mutex<u32>` free-cluster count → plain `Vec<u32>` / `u32`; the
  write-only `fat_dirty_sectors` and `alloc_hint` fields are dropped.
  Justification: no read-path function mutates any of them; every
  mutation is in the excluded write path. If the write path is ever
  translated, this deviation must be revisited.
- **D3 — Unsafe transmutes become explicit decoding.** The original
  reads BootSector/LfnEntry/DirEntry via `ptr::read` and pointer casts
  over `#[repr(C, packed)]` / `#[repr(C)]` layouts. The translation
  decodes little-endian fields at the identical byte offsets (offsets
  recorded in the struct comments). Same values on LenaOS's
  little-endian targets; removes alignment/aliasing assumptions.
- **D4 — Heap query becomes a parameter.** Mount's
  `crate::mm::allocator::free_heap()` → `free_heap: u64` parameter. The
  16 MiB reserve check itself is preserved exactly.
- **D5 — Arc becomes a borrow.** `open_paged(self: &Arc<Self>)` and
  PagedFile's `Arc<Fat32Fs>` → `PagedFile<'a>` borrowing `&'a Fat32Fs`.
  Lifetime only; no semantic change.
- **D6 — Console logging dropped.** All `println!` diagnostics in mount
  and scan_dir_entries are omitted. Error values and control flow are
  unchanged; the log text is not part of the read path's contract.
- **D7 — Trait impl becomes inherent methods.** The `FileSystem` trait
  read operations are `fs_name`/`fs_root`/`fs_read_metadata`/`fs_read`/
  `fs_lookup`/`fs_read_dir` on Fat32Fs, since the trait's write
  operations are out of scope and Rattle trait support is unverified.
  Bodies unchanged.

## What "as-is" preserved

Validation order and error values at mount (including checks the spec
would add but LenaOS doesn't do), the Stage-60 hardening bounds, LFN
assembly order (CONTRACTS.md F1, likely a real LenaOS bug), ASCII-only
LFN conversion, 8.3 lowercasing, case handling in find_entry, cluster
0/1 aliasing, u32 truncations, fabricated VFS metadata, and every
short-read/truncation behaviour. `vectors.json` encodes these as
hand-derived expected values; none was produced by running code.


## Round 31 (21 Dec 2026): PROVED

Proved build `//fat-read-path/proved:fat_read_path` on the
Hetzner VM exited 0 (log `~/fat-read-path-r31.log` on the VM);
preflight clean (22 clauses, 0 errors, 0 warnings).
Differential test `tests/differential.rs`: 12/12 checks pass
(synthetic image; strip recipe in its header). LenaOS host
regression `tests/rattle_round31_fat_host_test.rs` in the
LenaOS tree: 9/9 checks pass.

Fixes made both sides (LenaOS `kernel/src/common/fs/fat32/mod.rs`
and this translation) unless noted: huge INodes (> u32::MAX)
refused in trait read/lookup/read_dir instead of truncating to
a low cluster (reproduced pre-fix: 2^32+3 read cluster 3);
offset cluster-skip no longer truncates to u32 and is bounded
by FAT length (cyclic chains terminate); scan chain bound in
usize; bytes-per-cluster / FAT-length caps in read/scan;
read_file allocation capped at chain capacity; paged window
index truncation guarded; lookup path cap 4096 and trait
lookup name cap 1024; mount refuses block_size 0 (zero-geometry
counterexample) and > 512. LFN assembly synced to LenaOS
Beta 1.01's segment-order fix (name1+name2+name3 per entry;
the old F1 reversal is gone both sides). One false clause
corrected, not weakened: read_file's ensures quantified over
all entries; it is now existential over the looked-up entry
(counterexample recorded above read_file in src/lib.rt).
Spec formalisations restated equivalently for proof
(AllScanEntries append form, splitGoF forward split,
LookupFromN fuel form); ScanContains remains the stated
outline predicate. `vectors.json` predates these fixes and
is superseded by tests/differential.rs where they differ.
Write-path INode truncation in LenaOS was out of scope for
this read-path slice and is not claimed fixed.
