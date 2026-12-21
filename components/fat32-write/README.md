# fat32-write — write path

## Round 34 (21 Dec 2026): prep slice, bugs fixed both sides

Proved count before this slice: 85/124; fat-read-path
proved round 31. This slice addresses round 31's
follow-up (write/create/remove INode truncation) and
the write-path findings the original translation
pinned. **Not proved yet** — coordinator pushes and
runs the VM proved build; no push/VM in this slice.

Every bug below was reproduced pre-fix by the LenaOS
host regression
`tests/rattle_round34_fat32_write_host_test.rs`
(20 checks failed, then the cyclic-directory check
hung to timeout), fixed in LenaOS
`kernel/src/common/fs/fat32/mod.rs` and mirrored
here, never weakening a test or contract:

- **write_file over a directory** converted it to a
  file and freed its chain, orphaning its contents.
  Now refused `IsDirectory` before allocating;
  StreamWriter `finish` rechecks too.
- **INode/cluster truncation alias:** `fs_write`,
  `fs_create`, `fs_remove` truncated INodes above
  u32::MAX to a low cluster (2^32+2 was the root).
  Now refused; parent/start clusters must be live
  allocated clusters (not 0/1, EOF-range, free, or
  the root for `fs_write`). Cluster 0/1 directory
  entries no longer alias the root sector in scan /
  lookup / split_parent.
- **Alloc caps:** mount compares `total_sectors`
  with the image/device (device `block_count` 0 =
  unknown, tolerated), bounds the root cluster by
  the data area, truncates the cached FAT to
  `data_clusters + 2` (padding entries are neither
  counted free nor allocated past the disk), and
  sanitises an FSInfo sector inside the FAT/data.
  Oversize `write_file`/stream refuse `NoSpace` up
  front; every error after allocation rolls the new
  chain back (write, stream, create_dir, fs_create,
  dir-slot extension, rename destination). The
  allocator never hands out the root cluster.
- **LFN:** scan validates order sequence and
  checksum (orphan/corrupt LFNs no longer rename the
  next file); find matches the raw 8.3 alias (no
  duplicate entry on alias overwrite); overwrite and
  stream finish clear stale LFNs; delete/rename
  clear LFNs across cluster boundaries (was:
  inherited by the next file in the freed slot).
- **Cyclic chains:** free counts each cluster once
  and stops at root/excluded/already-free entries
  (deleting a root-pointing file no longer frees the
  root; an old entry aliasing the new chain no
  longer frees the new file); `find_free_dir_slot`
  is bounded (was: infinite loop);
  `fs_write` counts the existing chain and refuses
  cyclic/huge offsets before mutating.
- **Overflow:** `fs_write` checked size (no u32
  truncation), empty write is a no-op (was: extended
  the file), sparse gaps zeroed (was: stale disk
  bytes); checked arithmetic on block offsets,
  directory indexes, stream written count; path/name
  caps (4096/1024) on write operations.
- **Rename:** case-insensitive subtree check plus
  cluster-identity check (`/sub` → `/SUB/inner` was
  a self-cycle orphaning the subtree), case-only
  rename works, moved directory `..` updated,
  `create_dir` writes `..` = 0 under the root.
- Counted loops throughout the touched paths;
  scaffolding synced with fat-read-path round 31
  (mount block_size, read_clusters skip bound, scan
  caps, lookup cap, read_file allocation cap).
- Contracts: 15 → 20 clauses, mount clause restated
  in the fat-read-path proved shape (geometry,
  `root_cluster < length fat`, FAT length now `≤`
  because of the disk cap — the old `≡` was false
  after the fix, corrected not weakened);
  `specs.clusterOk` for allocation results,
  `IsPowerOfTwo`, LFN-checksum/raw-name bounds.
  Preflight: 20 clauses, 0 errors, 0 warnings
  (was 15 clauses, 1 warning).
- Differential: 60/60 checks pass (was 51; finding
  pins inverted to pass criteria, free counts now
  disk-capped 56 not FAT-sized 122, +10 round-34
  checks). Strip recipe in the test header (python
  brace-block stripper, Jeff method); generated
  `tests/lib.rs` deleted afterwards.
- Host regression: 22/22 checks pass
  (`rustc -O -C overflow-checks=on`, timeout 60).
  Round-31 host test still 9/9 (its LFN fixture now
  carries the correct checksum byte).
- No kernel cargo build in this slice (per task).

Remaining honest limits (pinned, not fixed):
`fs_write` is cluster-addressed — writing a
subdirectory's cluster still corrupts it (trait
carries no type; only root refused), its size
update scans only the root directory (subdir files
grow data but not recorded size; shared-cluster
alias wins; size never shrinks). Writes create 8.3
names only; timestamps zero; read-only files can be
overwritten/deleted; `fs_create` with Symlink etc.
silently creates a regular file; empty files get
cluster 0. FAT sector rebuild zeroes the reserved
top nibble of entries 0/1; FSInfo trailer unchecked,
next-free written as 2 when full, failures silent;
alloc hint skips just-freed low clusters until wrap.
StreamWriter abort/drop leave written bytes in freed
clusters.

Attempt 1 (VM contracts check) failed with 3 errors,
all form, none semantic; fixed without weakening:
- specs `charCount []`: `[]` was not imported, so it
  parsed as a variable matching everything. Now
  imported from `RattleGenerated.Prelude` (the proved
  fat-read-path form; exfat-read's `std.List.[]` is
  the other proved spelling).
- Mount clause `length fs.fat`: the RefCell field
  models as `Unit`, so this is ill-typed (fat-read-
  path's `fat` is a plain `Vec`, hence its identical-
  looking clause proved). Restated over a new plain
  mirror field `fat_len: usize` (deviation D8), set
  from `fat.len()` at mount after the final gate
  bounds exactly that value; the FAT vec is never
  resized after mount (entries updated in place), so
  the mirror stays exact and both bounds
  (`fat_len ≤ sectors_per_fat*bytes_per_sector/4`,
  `root_cluster < fat_len`) keep their full strength.
  Dropping or geometry-only restatement would have
  weakened the clause, so neither was done.
- `fs_write` clause `length (buf.old)`: `buf` is a
  shared `&[u8]`, whose RefValue has only `now`
  (`old`/`new` are for `&mut`, as in `read_clusters`,
  unchanged). Now `length (buf.now)`, the proved
  exfat-write `fs_write` form; same bound.
Re-verified after the fix: differential 60/60, host
regression 22/22, preflight 20 clauses 0 errors /
0 warnings; generated `tests/lib.rs` deleted.

Attempt 2 (VM proved build) failed with 22 tactic
errors -- every loop invariant was top (no
`proofs/Invariants.antt` existed) and several bodies
used iterator/windows/closure forms the tactic cannot
see through. Prove iteration 2, mirrored in LenaOS
`kernel/src/common/fs/fat32/mod.rs`, no clause
weakened (20 -> 22 clauses: `char_count_bytes`
ensures and the exfat-write proved `write_chunk`
requires `written <= size`, maintained by
`create_stream_writer` + its own ensures):
- New `proofs/Invariants.antt` (18 functions): every
  loop in a failing function is a counted range loop
  with a name unique in its function; invariants are
  counter bounds plus length/count relations, shapes
  copied from fat-read-path (mount, read_clusters,
  scan, short names) and exfat-write (write_file,
  fs_write, StreamWriter).
- Real bug found by a goal: an LFN entry with order
  number 0 (e.g. order byte 0x20) after a complete
  sequence matched expected 0 and underflowed
  `order_num - 1` (panic with overflow checks).
  Reproduced pre-fix, now dropped; pinned by
  `lfn-order-zero-dropped` in both test suites.
- Allocator never hands out reserved clusters 0/1
  even with a stale hint (was: hint < 2 scanned from
  the hint); final gates restate the `clusterOk` /
  read-length / written-length ensures in code.
- Checked/saturating arithmetic and bind-once casts
  throughout the failing paths (INode/parent casts,
  FAT-length casts capped at 4,194,304 entries,
  rollback free-count cast, stream size cast under
  an explicit guard); `set_fat_entry` guards
  bytes_per_sector in its own body.
- Simplifications both sides: windows(2)/enumerate/
  chars().enumerate() -> counted index loops,
  to_83_name byte loops (same names refused: a
  multi-byte char was rejected by is_83_char anyway),
  entry_to_cluster arithmetic (LenaOS already had
  it), StreamWriter finish closure inlined and the
  final partial cluster padded from a fresh zeroed
  buffer instead of a zeroing loop (same disk bytes).
- Re-verified: differential 61/61 (was 60, +1 LFN
  order-zero check), host regression 23/23 (was 22,
  +1 same check), round-31 fat host test 9/9,
  preflight 22 clauses 0 errors / 0 warnings;
  generated `tests/lib.rs` deleted. No push/VM.

Attempt 3 (VM proved build) failed with 5 tactic
errors, down from 22. Prove iteration 3, mirrored
in LenaOS `kernel/src/common/fs/fat32/mod.rs`, no
clause or test weakened (22 clauses unchanged):
- `char_count_bytes` preserved/returns: the function
  and invariant are fat-read-path's proved shape, but
  its explicit grind answers had not been copied.
  `proofs/Lib.antt` now carries fat-read-path's
  append_assoc/append_cons/append_nil/
  charCount_append_byte_eq lemmas and the two goal
  answers, unchanged.
- `free_chain_inner` / `mark_lfn_before` loop init:
  the cap guard read `fat.len()` and `bound` read it
  again -- a second lock/borrow length is a fresh
  value to the prover, so the guard did not bound
  `bound <= 4194306`. Length now bound once in both
  functions, both sides; same behaviour.
- `find_free_cluster` loop init was false as stated
  for a 0/1-entry FAT (start clamps up to 2, past
  fat_len). Early `None` at fat_len <= 2, which is
  what both empty scans already returned.
- `find_free_cluster` / `update_fsinfo` in-bounds:
  fat_len came from an earlier borrow than the one
  indexed, so index < fat_len did not give index <
  length of the indexed FAT. Indexing is now
  `fat.get(i).copied() == Some(FAT_ENTRY_FREE)`
  (the exfat-write proved form; identical where the
  index is in range, which it always is).
  `update_fsinfo`'s invariant is now
  `fsinfo_i <= fat_len_usize + 2`: the counter starts
  at 2 even for a 0/1-entry FAT (range empty, FSInfo
  still written, so no early return there), and with
  `.get()` no goal needs the stronger bound.
- Re-verified: differential 61/61, host regression
  23/23, round-31 fat host test 9/9, preflight 22
  clauses 0 errors / 0 warnings; generated
  `tests/lib.rs` deleted. No push/VM.

Risks for the proved build: `clusterOk` allocation
clauses need the mount geometry (fat length cap, now
`fs.fat_len`) in scope for the prover.
Behaviour change to note: images whose LFN entries
carry a wrong checksum now list under their 8.3
name, and free-cluster counts drop on volumes whose
FAT has padding entries past the data area (both
correct per spec).

---

Original translation notes (20 Dec 2026, superseded
where round 34 above says otherwise):

This component complements `components/fat-read-path`
(the read path): everything that mutates an image.
Its LFN assembly was already fixed in the source
(chunk prepend, Beta 1.01 slice 5a).

## Provenance

- Source: `kernel/src/common/fs/fat32/mod.rs` in
  LenaOS, plus the FsError/FileType/Permissions/
  Metadata/INode subset of `kernel/src/common/fs/mod.rs`.
- Converted (write path): `write_cluster`, FAT
  cache/dirty/flush, alloc/free, `update_fsinfo`,
  directory-entry writing, 8.3 name rules,
  `split_parent`, `write_file`, `delete_file`,
  `rename_file`, `create_dir`/`create_dir_in`,
  `copy_file`, `create_stream_writer` +
  `StreamWriter`, and the FileSystem trait write
  operations as `fs_write`/`fs_create`/`fs_remove`/
  `fs_write_metadata`.
- Read/mount scaffolding included only to exercise
  writes (overlap with fat-read-path).
- Omitted: `open_paged`/`PagedFile` and trait read
  operations (fat-read-path); `mount()`/`init()`
  kernel glue; `println!` diagnostics. There is no
  truncate operation in the source.
- Deviations: D1 device → `image: RefCell<Vec<u8>>`
  + `block_size`, `read_blocks`/`write_blocks` free
  functions (out-of-image or short buffer ⇒ IoError,
  no partial write), `dev_*` stand-ins, flush is Ok,
  plus `image_snapshot()`/`free_cluster_count()`
  accessors. D2 `spin::Mutex` → `RefCell`. D3 unsafe
  transmutes → explicit little-endian decode/encode
  at identical offsets. D4 mount heap query →
  `free_heap` parameter. D5 `Arc<Fat32Fs>` in
  StreamWriter → `&'a Fat32Fs` borrow. D6 logging
  dropped. D7 trait impl → `fs_*` inherent methods.
  D8 (round-34 attempt 1) plain `fat_len: usize`
  mirroring the cached FAT length at mount for the
  mount contract (RefCell fields model as `Unit` in
  clauses); no LenaOS counterpart, FAT never resized
  after mount so the mirror stays exact.

## Files

- `src/lib.rt` — the translation, round-34 fixes and
  findings in its header.
- `specs/Lib.antt` — contract vocabulary
  (`clusterOk`, `IsPowerOfTwo`, `charCount`, …).
- `tests/differential.rs` — 61 checks over a
  hand-built synthetic image (512-byte clusters,
  2 FATs, root with HELLO.TXT + SUB/NEST.TXT),
  verified against image bytes and read back.
  `tests/lib.rs` is generated by the recipe and
  deleted afterwards.

## Compile-later checklist (VM session)

1. Proved build; record any clause that had to
   weaken (a weakening is a finding).
2. Re-run `tests/differential.rs` against the Rattle
   build; fuzz operation sequences differentially
   against the Rust original.
