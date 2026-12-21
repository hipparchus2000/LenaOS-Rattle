# ext4-read — read path, descriptors in the right units

**Proved round 31 (21 Dec 2026): `bazel build
//ext4-read/proved:ext4_read` exit 0 on the session-2 VM**
(`~/ext4-read-r31-h.log`, re-verified after final sync,
`~/ext4-read-r31-final.log`). Baseline was 5
contract-syntax errors, then 75 goals across 21
functions; fixed with the ext2 pattern (counted loops +
invariants, saturating/checked arithmetic,
mask-before-cast, per-method geometry revalidation,
walk caps) and by fixing real bugs in both this
component and LenaOS — no clause weakened (8 → 16
clauses, preflight PASS). Differential tests against
contract-stripped Rust with overflow-checks on:
**49/49** (recipe in the test header), including
Jeff-method boundary/seeded-random/type-extreme
vectors and 400 seeded crafted images. LenaOS host
regression `tests/rattle_round31_ext4_host_test.rs`:
16/16 including real `mkfs.ext4` images (default 4K,
`-b 1024`, `-b 1024 -I 128`, `-b 2048`,
`-b 4096 -I 128`, hello.txt via debugfs): mount, list,
read and root metadata all pass — the `-I 128`
metadata panic is fixed (created = 0, no crtime area).
No push in this slice.

**Bugs fixed round 31 (both sides):** metadata panic
on 128-byte inodes; groups subtraction underflow when
first_data_block > blocks_count (now geometry-checked:
first_data_block exact for the block size,
blocks/inodes-per-group ≤ block_size*8, rev ≤ 1,
inode_size ≤ block_size); INode u64→u32 truncation
aliasing; logical-block u32 wrap (past-u32 is a hole);
nonexistent-group and inode-table-past-blocks_count
aliasing; char/block/fifo/socket reported Unknown;
free/total_bytes overflow (saturating); unbounded
device block size (validated 512..=1048576);
unbounded crafted extent-tree/dir walks (extent,
node-budget, dir-block and dir-entry caps);
map_block logical+len overflow; journal block
indexing without a length check.

Filesystem-formats tranche: the ext4 read path as a
Rattle userspace library for LenaOS running in
userspace within Unix/Linux (Hurd-style —
`userspace/docs/USERSPACE.md`). No syscalls; the
linking server owns the device and hands over an
image. Writes are the ext4-write tranche; the mount
write gate is translated and reported
(`write_enabled`/`ro_reason`) because it is part of
mount, but nothing here writes. Group descriptors are
read in byte units (unlike the original ext2 bug), so
spec-correct images mount and read at 1K/2K/4K.

## Provenance

- Source: `kernel/src/common/fs/ext4/mod.rs` read
  subset in LenaOS, plus the FsError/FileType/
  Permissions/Metadata/INode subset of
  `kernel/src/common/fs/mod.rs`.
- Converted: feature/flag constants, `rd16`/`rd32`,
  crc32c (mount csum seed), `Inner`/`Extent`/
  `InodeInfo` state, `read_bytes`/`read_block`,
  `group_desc`/`gd_inode_table`, `read_inode`,
  `extents_of`/`walk_extent_node`/`map_block`,
  `read_inode_bytes`, `dir_entries`/`parse_dir_block`/
  `lookup_in`/`resolve` (symlinks inside the mount),
  `Ext4Fs::new` (mount validation, write gate,
  journal-empty check), `read_file`/`list_dir`/
  `open_paged`, and the FileSystem trait operations as
  `fs_*` methods.
- Omitted: everything write-side (ext4-write),
  `init()` kernel glue, `println!` diagnostics. The
  trait `fs_write`/`fs_create`/`fs_remove`/
  `fs_write_metadata` stubs return NotImplemented, as
  in the source.
- Deviations: D1 device → `image: Vec<u8>` +
  `device_block_size` (validated 512..=1048576, byte
  arithmetic exact in range, out-of-image ⇒ IoError).
  D6 logging dropped. D7 trait impl → `fs_*` inherent
  methods. D8 `Mutex<Inner>` → `Inner`; `Arc<Ext4Fs>`
  for the paged file kept.

## Remaining limits (honest list, pinned in tests)

- No checksum (superblock/group/inode/dir) is ever
  verified on read.
- `blocks_count` is not compared with the image size:
  a truncated image mounts, reads fail IoError.
  Unknown compat/ro_compat features are ignored;
  inline_data/ea_inode/largedir filesystems are not
  write-gated; an unreadable journal inode silently
  leaves writes enabled.
- `fs_read` has no type check (directories, devices,
  fifos, sockets read as data); `read_file` refuses
  only directories, caps at 512 MiB and allocates the
  whole file. Paged reads snapshot extents at open.
- Extents: eh_max, ordering and ei_block ignored;
  overlapping extents first-match; an initialized
  extent to physical block 0 reads as a hole;
  `extents_of` is eager; triple-indirect ranges read
  as zeroes; inline-data inodes are NotImplemented;
  per-inode encryption flags unchecked.
- Directory walk stops silently on rec_len = 0 /
  misaligned / overrunning entries and on a
  checksum-tail-shaped entry anywhere; `.`/`..` are
  filtered; a non-block-multiple directory size loses
  its last partial block; duplicate names first-wins;
  invalid-UTF-8 names list lossily.
- Resolve: symlinks stay inside the mount, > 8 hops
  is InvalidArgument, targets truncate at 4096 bytes,
  a trailing slash on a file resolves the file.
- Timestamps are 32-bit seconds only; metadata
  `blocks` is ceil(size/block_size), not i_blocks;
  `created` is 0 when the inode has no crtime area.

## Files

- `src/lib.rt` — the translation, findings in its
  header.
- `proofs/Invariants.antt` — counted-loop invariants.
- `tests/differential.rs` — 49 checks over a
  hand-built synthetic image plus Jeff-method vectors;
  run against stripped Rust with overflow-checks on,
  49/49. `tests/lib.rs` is generated by the recipe
  and deleted afterwards.
