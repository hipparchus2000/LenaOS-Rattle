# ext4-write — write path, with a symlink-delete hang

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 49/49 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline finding: deleting a fast symlink hangs
forever.** `delete_file` decides `want_dir` via `is_dir`,
which follows the final symlink, so a link to a file
proceeds; `collect_blocks` then treats the non-extent inode
as indirect-mapped and reads the target bytes in `i_block`
as direct block pointers (`"hell"` = block 0x6c6c6568);
`commit_free` loops forever on a run starting past
`blocks_count` (its `chunk_end` clamps to `blocks_count` and
`block` resets to it every iteration). Reproduced on a real
`mkfs.ext4` image (link created with debugfs; the delete
never completed, killed by timeout). A slow (extent)
symlink to a file deletes cleanly, and a symlink to a
directory is refused `NotDirectory` by the same `is_dir`
check. Pinned by construction in the test header (running
it would hang the test). Fixing it is a LenaOS source change
for Jeff to commission, not a translation change; the
translation is verbatim.

**The write path itself is sound on real images.** Verified
offline 20 Dec 2026 against real `mkfs.ext4` images
(default 4K blocks, `-b 1024`, `-b 2048`, `-I 128`, label
REALEXT4, populated with debugfs): create/mkdir/overwrite/
rename/copy/delete/stream all `e2fsck`-clean and readable
back by debugfs; 300 files created in the root, then 120
more after `e2fsck -D` indexed the root (htree insertion +
leaf split), still clean, 420 files listed by debugfs. Two
real-image caveats below: failed operations leave the
superblock marked "not clean with errors", and a write
spilling into a lazy-init group leaves it `BLOCK_UNINIT`,
which e2fsck does flag.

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
  ext4-read could drop the lock, writes cannot);
  `Arc<Ext4Fs>` for the stream writer kept. D9 wall clock →
  `Inner.now_unix` state set via added `set_now_unix()`,
  default 0, exactly the kernel's
  `wall_clock_unix().unwrap_or(0)` fallback.
- Contracts (12 single-line clauses) claim only bounds:
  decode offsets, read/write lengths, mount block size,
  `read_file`/whole-file write caps, stream buffer cap,
  dirent size. "A write never corrupts/leaks/hangs" is
  **not** claimed — it is false of this source (below).

## Limits and bugs preserved (honest list)

- **Deleting a fast symlink hangs** (above). Slow symlink
  to a file deletes cleanly; symlink to a directory is
  refused `NotDirectory`; writing through a final symlink
  is `InvalidArgument` (parent symlinks are followed).
- **Lazy-init groups are never initialised.** Allocating
  blocks/inodes in a group still marked
  `BLOCK_UNINIT`/`INODE_UNINIT` (`bg_flags`, descriptor
  offset 18) does not clear the flags, and descriptor free
  counts are adjusted from whatever mkfs left. Small writes
  stay in the initialised goal group and e2fsck is clean; a
  33 MiB write on a fresh 64 MiB 1K-block mkfs image spilled
  into uninit groups and e2fsck reported tens of thousands
  of `BLOCK_UNINIT` errors plus wrong free counts (exit 4).
  Pinned synthetically (flag survives a write).
- **Failed operations leave the filesystem marked dirty.**
  `begin_write` writes superblock state 2 before planning;
  `finish_write` marks clean only on success, and
  non-IoError failures don't disable writes.
  Write-over-directory, delete-missing,
  rename-onto-existing etc. leave state 2 on disk (real
  image: dumpe2fs "not clean with errors") until the next
  successful write or an explicit `sync()` — which marks
  clean unconditionally, including after an IoError
  mid-commit that may have partially applied. The mount
  count increments once per write operation, not per mount
  (300 file creations ⇒ +300), and `last_mounted` is
  overwritten with `LenaOS /linux`.
- **Data is written before success is known.** `write_file`
  writes data blocks (phase 1) before `dir_insert`, so a
  failure there (non-extent parent ⇒ `ReadOnly`, full
  indexed node ⇒ `NoSpace`) leaves the new data in
  still-free blocks. Reservation/rollback itself is clean:
  bitmaps and counts are not leaked, only the bytes and the
  dirty superblock remain.
- **Overwrite preserves the inode wholesale**: mode,
  uid/gid, links, generation, xattr area and flags — an
  `ENCRYPT_FL` file overwritten with plaintext stays marked
  encrypted; `INDEX_FL` stays on a regular file.
  Inline-data and triple-indirect existing files are
  refused (`NotImplemented`). Hard links see new content;
  deleting one link decrements correctly. Duplicate/
  overlapping extents are freed once per mention, inflating
  the free counts (bitmap clear is idempotent).
- **Rename never replaces** (`AlreadyExists`, including
  onto itself), cross-directory directory rename is
  `NotImplemented` (no `..` surgery), and the child's ctime
  is untouched. Name rules: 255 bytes ok, 256
  `InvalidArgument`, `.`/`..` refused, trailing slash
  trimmed (`write_file("x/")` creates file `x`), a NUL byte
  in a name is written verbatim into the dirent.
- **Stream writer buffers the whole file** (64 MiB cap,
  `NoSpace` past it, checked before any dirty marking);
  `create_stream_writer` checks nothing but size until
  `finish`; a short finish writes what arrived instead of
  aborting (unlike fat32-write); abort/drop write nothing.
  `copy_file` reads whole then writes; copy onto itself
  works.
- **Accounting trusts the image**: goal group is the
  parent's, inode allocation takes the lowest free inode
  ≥ `first_ino`, `reserved_blocks` gates reservation, and
  `blocks_count` is never compared with the image
  (ext4-read pin) — on a truncated image a write fails
  IoError part-way, disables further writes, and `sync()`
  still marks clean. New inodes inherit parent uid/gid,
  mode 0644/0755, time-derived generation (epoch + constant
  generation if the caller never sets the clock, D9).
  Directories grow (append/htree split) but never shrink;
  an emptied htree leaf stays indexed.
- **Write gate is mount-time only** (ext4-read): no
  metadata_csum / RECOVER / not-clean / MMP / meta_bg /
  dirdata / orphan / non-empty journal mount read-only and
  writes refuse `ReadOnly` before any dirty marking;
  inline_data/ea_inode/largedir filesystems are not gated;
  `inode_size > block_size` refuses at `begin_write`
  despite `write_enabled`.

## Files

- `src/lib.rt` — the translation (3023 lines), findings in
  its header.
- `tests/differential.rs` — 49 checks over a hand-built
  synthetic image (layout in the test header; 1K blocks,
  root with hello.txt/hard.txt/sub/link.txt/slowlink):
  create/overwrite/mkdir/delete/rename/copy/stream verified
  against image bytes (bitmaps, counts, superblock state,
  mount count, inode fields) and read back, linear + indexed
  directory growth and leaf split, fragmented depth-1 extent
  tree, metadata checksums verified with an independent
  crc32c, plus the finding pins above. Run against stripped
  Rust, 49/49 passed. `tests/lib.rs` is generated by the
  recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Ext4Fs` model
   reference in the mount clause; the `Arc` stream writer
   and `RefCell<Inner>` (D8) need a Rattle equivalent or a
   redesign agreed with Jeff.
2. Decide with Jeff whether the headline findings
   (fast-symlink delete hang, BLOCK_UNINIT groups,
   failed-op dirty superblock, sync-marks-clean) get fixed
   in the LenaOS source first — then re-translate and invert
   the finding pins into pass criteria, including the real
   mkfs.ext4 images as positive vectors — or proved as-is.
3. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle build;
   fuzz operation sequences (write/delete/rename/stream on
   malformed images) differentially against the Rust
   original, including device-error behaviour (D1) that this
   component models as IoError.
