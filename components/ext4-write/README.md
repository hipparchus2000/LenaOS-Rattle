# ext4-write — write path

## Round 36 (21 Dec 2026): prep slice, bugs fixed both sides

ext4-read proved round 31. This slice syncs the
duplicated mount/read scaffolding with that proved
shape (geometry revalidation, walk caps, counted
loops, saturating/checked arithmetic,
mask-before-cast) and fixes the write-path findings
the original translation pinned, in LenaOS
`kernel/src/common/fs/ext4/mod.rs` and mirrored
here, never weakening a test or contract. **Not
proved yet** — coordinator pushes and runs the VM
proved build; no push/VM in this slice. Preflight:
30 clauses, 0 errors, 0 warnings. Contracts
12 → 30 clauses; `proofs/Invariants.antt` covers
every counted loop (unique counter names,
fat32-write/ext4-read shapes); specs gained
`blockOk`/`inodeOk`.

Attempt 6 (VM proved build) failed with 39 errors:
7 invariant name/shape (Inner impl blocks 2/3/4
given names, tea counter ℤ vs ℕ, inclusive-range
iterator fields, slice length) and 32 tactic-goal
functions. Attempt 7 fixes, mirrored in LenaOS
`kernel/src/common/fs/ext4/mod.rs`, no clause or
test weakened (contracts 30 → 41 clauses, all
strengthenings: geometry_ok now also states
blocks_per_group/desc_size/sb length, walk/collect
extent out-length requires/ensures, entry_needed
name_len ≤ 255 requires, inner write/delete/
mkdir/rename path+data-cap ensures with early
guards): given names per did-you-mean
(impl-Inner-2/3/4-*; reserve_blocks, not the
reserved_blocks did-you-mean), inclusive loops
restated as exclusive counted ranges with identical
iteration counts, tea counter 0usize..16,
label_bytes/extents/chunk/old/new_entries length
over .now, missing-field invariants restated over
-end fields, start/run_start/split bounds added.
Tactic goals addressed by mask-before-cast,
saturating arithmetic, and explicit length/index/
empty-runs/raw-length guards at the goal sites
(staged_block best index, build_leaf/build_extent
slice fits, dir/dx/create raw and block lengths),
plus set_time/stage_inode/new_inode_raw short-buffer
guards (raw 131 / inode_size 129 previously panicked
in wr16). Preflight: 41 clauses, 0 errors,
0 warnings. Differential 59/59 synthetic;
LenaOS host regression 24/24 synthetic (real-image
args not available in this slice). **Not proved
yet** — coordinator reruns the VM proved build;
no push/VM in this slice.

Attempt 8 (VM proved build) failed with 13 errors:
1 invariant field (`e.len`, `e` is a RefValue) and
12 tactic-goal functions. Attempt 9 fixes, mirrored
in LenaOS `kernel/src/common/fs/ext4/mod.rs`, no
clause or test weakened (contracts 41 → 42:
group_range ensures start ≤ end, return reshaped
to start.min(end); reserve_inode ensures also
1 ≤ n): e.now.len; tea/md4/dir_append counters
restated over their -end fields; tx_commit/reserve
staged/reserved lengths over the current tx, not
args.tx (removes/pushes move it); signed-byte hash
value by arithmetic (as i8 InRange is false above
127), str2hashbuf store guarded by idx < out.len();
gd_patch F + Unconditional with every caller
closure guarding gd.len() (and itable-unused
saturating); collect_extent_leaves cap guard
before push (walk shape); begin_write/build_leaf
length guards at the index sites; dir_remove
saturating offset guards; delete/create_dir
re-guards after &mut borrows (ipg, parent.raw,
inode_num). Preflight: 42 clauses, 0 errors,
0 warnings. Differential 59/59 synthetic; LenaOS
host regression 24/24 synthetic (real-image args
not available in this slice). **Not proved yet** —
coordinator reruns the VM proved build; no
push/VM in this slice.

Attempt 10 (VM proved build) failed with 6 errors,
all cast-range goals in `gd_patch` closures plus
`reserve_inode`'s ensures. Attempt 11 fixes,
mirrored in LenaOS
`kernel/src/common/fs/ext4/mod.rs`, no clause or
test weakened (contracts stay 42): mask-before-cast
on the lo halves (`csum`/`free`/`unused`/`used`
`& 0xFFFF`, exact truncation, hi halves already
proved); `reserve_inode` casts `num as u32`
directly (masking hid `11 ≤ num ≤ inodes_count`
from the ensures; bounds restated explicitly in
the guard). Two real bugs found proving the goals
first with crafted gd counts (boundary
halfway/limit-1/limit/limit+1/u16::MAX, desc64
split-count and bitmap-csum lo/hi pins,
reserve_inode at/past `inodes_count`/`first_ino`):
`commit_free_inode` and `gd_used_dirs` increments
were uncapped (free blocks already capped at
blocks_per_group), so a gd count at/above
inodes_per_group inflated past it and
`u16::MAX + 1` wrapped to 0; both now cap at
inodes_per_group. `gd_used_dirs` also read the
split count as i32, sign-flipping a crafted hi
half negative so the count collapsed to 0; now
u32 arithmetic. Preflight: 42 clauses, 0 errors,
0 warnings. Differential 65/65 synthetic; LenaOS
host regression 30/30 synthetic (real-image args
not available in this slice). **Not proved yet**
— coordinator reruns the VM proved build; no
push/VM in this slice.

Attempt 4 (VM contracts check) failed with 1 error,
form only: mount clause `fs.inner.block_size` —
`inner` is `RefCell<Inner>` (D8), and RefCell fields
model as `Unit` in clauses, so the projection is
ill-typed (ext4-read's `inner` is a plain `Inner`,
hence its identical-looking clause proved; same
class as fat32-write attempt 1 `length fs.fat`).
Restated at full strength over a new plain mirror
field `Ext4Fs.block_size: u32`, set from the same
mount local that initialises `Inner.block_size`;
`Inner.block_size` is never assigned after mount,
so the mirror stays exact and the
1024/2048/4096 disjunction is unchanged. Dropping
or weakening it was not done. Preflight after:
30 clauses, 0 errors, 0 warnings; differential
59/59 synthetic (real-image checks need the
mkfs.ext4 images as args, as before).

Evidence: LenaOS host regression
`tests/rattle_round36_ext4_write_host_test.rs`
24/24 synthetic + 4/4 real `mkfs.ext4` images
(4K, 1K, 2K, `-b 1024 -I 128`, hello.txt via
debugfs; write/mkdir/delete/read-back in memory),
overflow-checks on, including Jeff-method
boundary/seeded-random crafted-image write ops
(400 images). Differential here 63/63 including
the same real images (recipe in the test header).
Pre-fix the host regression failed its first check
(mount count per op) and the fast-symlink delete
errored/hung by construction on real images.

Bugs fixed:

- **Deleting a fast symlink hung / errored.**
  `delete_file` followed the final symlink for
  `want_dir`, then `collect_blocks` read the target
  text in `i_block` as indirect pointers and
  `commit_free` looped on a run past
  `blocks_count`. Now delete never follows the
  final component (link to a directory deletes the
  link), fast-symlink and device/fifo/socket
  inodes own no blocks, and freeing clips runs to
  `[first_data_block, blocks_count)` and merges
  duplicates/overlaps so each block is freed once
  and counts cannot inflate or overflow (capped at
  `blocks_count`/`inodes_count`/per-group).
  Uninitialised extents keep their physical start
  (reads as zeroes, freed on delete — was leaked
  via a 0 sentinel); extent lengths over 32768 are
  split, not truncated.
- **Failed operations left the fs dirty and the
  in-memory free counts mutated**, so the next
  successful op persisted counts against bitmaps
  that never changed. Planning now snapshots the
  superblock; a pre-commit failure discards staged
  metadata, rolls counts back and marks clean
  (direct data writes only land in still-free
  blocks). A commit-phase IoError still leaves the
  fs dirty, disables writes, and `sync()` now
  refuses to mark it clean. Mount count bumps once
  per mount, not per op. A device/image smaller
  than `blocks_count` mounts read-only instead of
  failing part-way.
- **Lazy-init groups:** allocation skips
  `BLOCK_UNINIT`/`INODE_UNINIT` groups instead of
  scanning an uninitialised bitmap and leaving the
  flag for e2fsck (a spill used to produce tens of
  thousands of `BLOCK_UNINIT` errors). Capacity in
  uninit groups is refused `NoSpace` until Linux
  initialises them; overwriting an existing file
  in an inode-uninit group still works.
- **Metadata aliasing:** group-descriptor bitmap /
  inode-table pointers are validated before any
  write trusts them (in range, past superblock/GDT,
  mutually distinct, table run inside the fs;
  strict paths also require the blocks marked used
  — a bitmap pointer aliasing the root directory
  fails its self-bit). The allocator never hands
  out known metadata blocks even if a crafted
  bitmap marks them free, reservation rollback
  truncates only its own runs, and inode-number
  arithmetic is u64 (group × ipg overflow aliased
  a low inode). `gd_patch`/`gd_read_tx`/
  `stage_inode`/inode commit refuse out-of-range
  group/inode numbers instead of writing into an
  aliased block.
- **Truncation/crafted-image class:** dx count
  capped by block length, `dx_insert` bounds
  checked, indirect levels capped, leaf split
  guarded, extent-leaf entries/budget checked,
  directory block counts capped (size truncation
  no longer aliases low logical blocks), indexed
  inode without the compat feature refused,
  `insert_into_leaf` name-length underflow fixed,
  parent link count saturates, path length capped
  at 4096, rename preserves device/fifo/socket
  dirent types and touches ctime, overwrite clears
  `ENCRYPT_FL`/`INDEX_FL`.

Honest limits remaining: data blocks are still
written before `dir_insert` is known to succeed
(bytes land in still-free blocks on failure;
bitmaps/counts roll back); rename never replaces
and cross-directory directory rename is
`NotImplemented`; stream writer buffers the whole
file (64 MiB cap) and a short finish writes what
arrived; directories grow but never shrink;
inline-data/triple-indirect files refuse;
`last_mounted` is overwritten `LenaOS /linux`;
a gd pointer aliasing a large contiguous marked
data run can still pass the marked-used checks
(corrupt-gd detection is structural, not proof).
The write gate remains mount-time (no
metadata_csum / RECOVER / not-clean / MMP /
meta_bg / dirdata / orphan / non-empty journal /
truncated device mount read-only).

---

Filesystem-formats tranche (20 Dec 2026): the ext4 write
path as a Rattle userspace library for LenaOS running in
userspace within Unix/Linux (Hurd-style —
`userspace/docs/USERSPACE.md`). No syscalls; the linking
server owns the device and hands over a mutable image,
writing it back via `image_snapshot()`.

This component complements `components/ext4-read` (the read
path): everything that mutates an image. The mount/read
scaffolding is duplicated from ext4-read (same bodies) only
because a write component must mount, resolve paths and
read back; ext4-read remains the read-path component, and
the paged reader / trait read operations are not duplicated.

## Provenance

- Source: `kernel/src/common/fs/ext4/mod.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 2862 lines,
  plus the FsError/FileType/Permissions/Metadata/INode
  subset of `kernel/src/common/fs/mod.rs`, as in ext4-read.
- Converted (write path): `wr16`/`wr32`, `dir_hash` +
  half-MD4/TEA, `set_time`, `write_bytes`/`write_block`/
  `flush`, free/reserved counter setters,
  `gd_block_bitmap`/`gd_inode_bitmap`, `resolve_parent`,
  `sync`, `create_stream_writer` + `Ext4StreamWriter`, the
  `Tx` staging machinery (`tx_read_block`/`tx_commit_phase`,
  `write_superblock`, `begin_write`/`sync_locked`/
  `finish_write`), group-descriptor patching (`gd_patch`/
  `gd_read_tx`/`bitmap_csum_patch`), allocation
  (`group_range`, `reserve_blocks`/`commit_alloc`/
  `commit_free`, `reserve_inode`/`commit_alloc_inode`/
  `commit_free_inode`, `gd_used_dirs`), `stage_inode`,
  checksum maintenance (`dir_block_csum`/`dx_block_csum`/
  `extent_leaf_csum`), `build_extent_tree`,
  `collect_blocks`/`collect_extent_leaves`, directory
  mutation (`parse_dir_entries_raw`/`entry_needed`/
  `insert_into_leaf`/`build_leaf`, `dir_insert`/
  `dir_append_block`/`set_i_blocks`/`dir_insert_indexed`/
  `dir_remove`, `dx_countlimit`/`dx_lookup`/`dx_insert`),
  `new_inode_raw`/`touch`, `write_file`/`delete`/
  `create_dir`/`rename` (inner + tx), the public
  `write_file`/`delete_file`/`create_dir`/`rename_file`/
  `copy_file`, and the FileSystem trait write operations as
  `fs_write`/`fs_create`/`fs_remove`/`fs_write_metadata`
  (NotImplemented stubs, verbatim) — verbatim bodies.
  Extraction was mechanical (asserted substitutions); a line
  check confirms every source line in the converted ranges
  not verbatim in `src/lib.rt` (36 lines) is one of the
  deviations/contracts/omissions below.
- Read/mount scaffolding included only to exercise writes
  (overlap with ext4-read): mount (`new`, incl. write gate
  and journal-empty check), `read_bytes`/`read_block`,
  `group_desc`/`gd_inode_table`, `read_inode`, `extents_of`/
  `walk_extent_node`/`map_block`, `read_inode_bytes`,
  `dir_entries`/`parse_dir_block`/`lookup_in`/`resolve`,
  `label`/`origin`/`write_enabled`/`ro_reason`/
  `total_bytes`/`free_bytes`, `read_file`/`list_dir`/
  `is_dir`/`is_file`.
- Omitted: `open_paged`/`Ext4PagedFile` and the trait read
  operations (`fs_read_metadata`/`fs_read`/`fs_lookup`/
  `fs_read_dir`) — ext4-read; `mount()`/`init()` kernel
  glue; `println!` diagnostics. There is no truncate,
  chmod, symlink/hard-link creation or xattr operation in
  the source to convert.
- Deviations (ext4-read/fat32-write pattern): D1 device →
  `image: RefCell<Vec<u8>>` + `device_block_size`,
  `read_blocks`/`write_blocks` free functions (out-of-image
  or short buffer ⇒ IoError, no partial write; kernel device
  behaviour there is unknown), flush is Ok, plus added
  `image_snapshot()` accessor. D6 logging dropped (the
  stream writer's short-finish diagnostic was the only
  record of the mismatch; the write still happens). D7
  trait impl → `fs_*` inherent methods. D8 `Mutex<Inner>` →
  `RefCell<Inner>` (`lock()` → `borrow()`/`borrow_mut()`;
  ext4-read could drop the lock, writes cannot), plus
  plain mirror `Ext4Fs.block_size` for the mount
  contract (attempt 4, above);
  `Arc<Ext4Fs>` for the stream writer kept. D9 wall clock →
  `Inner.now_unix` state set via added `set_now_unix()`,
  default 0, exactly the kernel's
  `wall_clock_unix().unwrap_or(0)` fallback.
- Contracts (30 single-line clauses) claim only bounds:
  decode offsets, read/write lengths, mount block size,
  geometry, `read_file`/whole-file write caps, stream
  buffer cap, dirent size, path caps, inode bound.
  "A write never corrupts/leaks/hangs" is **not**
  claimed.

## Files

- `src/lib.rt` — the translation, findings in
  its header.
- `tests/differential.rs` — 63 checks over a hand-built
  synthetic image (layout in the test header; 1K blocks,
  root with hello.txt/hard.txt/sub/link.txt/slowlink):
  create/overwrite/mkdir/delete/rename/copy/stream verified
  against image bytes (bitmaps, counts, superblock state,
  mount count, inode fields) and read back, linear + indexed
  directory growth and leaf split, fragmented depth-1 extent
  tree, metadata checksums verified with an independent
  crc32c, plus the finding pins above. Run against stripped
  Rust, 63/63 passed round 36. `tests/lib.rs` is generated by the
  recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. `rattle build --unproved`, then proved; record
   any clause that had to weaken (a weakening is a
   finding). The `Arc` stream writer and
   `RefCell<Inner>` (D8) need confirming against
   the toolchain; the `types.Ext4Fs` mount clause
   was confirmed ill-typed through the RefCell in
   attempt 4 and restated over the mirror field.
2. Re-run `tests/differential.rs` against the
   Rattle build, including real mkfs.ext4 images
   as args; e2fsck the written-back snapshots.
