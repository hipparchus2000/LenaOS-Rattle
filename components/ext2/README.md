# ext2 — read-only, descriptor-unit bug fixed

**Proved round 26 (21 Dec 2026): `bazel build
//ext2/proved:ext2` exit 0 on the session-2 VM**
(`~/ext2-r26a.log`, re-verified `~/ext2-r26b.log`), after fixing the 5 first-build
errors without weakening any clause: the walk invariant
now bounds entries by `off` (the counted-loop variable
is an iterator, not a named field), `valid_block_size`
and `fast_symlink_len` gained ensures stating what
callers need (block size is 1024/2048/4096; target
length < 60), and `new`'s groups cast/loop bound drop
the mask that hid the checked-exact value from the
tactic. No push in this slice. Preflight PASS,
**13 contract clauses** (9 before round 26; mount
gained block-size and groups ≥ 1 ensures, none
weakened — the read ensures' `buf.new.old`/`buf.now.new`
model guesses were corrected to the proved
components' `buf.old` / `buf.new` form, same bound). Differential tests against
contract-stripped Rust with overflow-checks on:
**77/77** (recipe in the test header). Also verified
against real `mkfs.ext2 -b 1024/2048/4096 -I 128
-O filetype` images (hello.txt + 20,000-byte big.bin +
subdir, populated with debugfs): mount, root listing,
lookup and byte-exact reads all pass at device block
sizes 512 and the filesystem block size — the positive
vector the original translation failed.

Filesystem-formats tranche: the ext2 read-only filesystem
as a Rattle userspace library for LenaOS running in
userspace within Unix/Linux (Hurd-style —
`userspace/docs/USERSPACE.md`). No syscalls; the linking
server owns the device and hands over an image.

## Provenance

- Source: `kernel/src/common/fs/ext2/mod.rs` in LenaOS at
  batch-3 hardening (`~/workspace/lenaos-bugfix` HEAD
  `7baf510`, "ext2 descriptor units + validation"), plus
  the FsError/FileType/Permissions/Metadata/INode subset
  of `kernel/src/common/fs/mod.rs`, as in fat-read-path.
  The 20 Dec translation was of the pre-batch-3 source
  (575 lines) and pinned its bugs; this round re-aligns
  to the hardened source and puts it in tactic form.
- Round 26 tactic: every loop is a counted range loop
  (descriptor table, inode block pointers, fast-symlink
  raw bytes, `read_inode_data` chunk steps, directory
  walk `block.len()/8 + 1` steps, dir-block and entry
  scans, lookup components) with invariants in
  `proofs/Invariants.antt`; saturating/checked arithmetic
  throughout; mask-before-cast on narrowing casts
  (inode number, block offset, target length, raw
  symlink bytes; groups cast is checked-exact); bounds ensures on mount and reads;
  every method re-validates block_size/geometry before
  dividing, shifting or allocating. No `#[unconfined]`:
  there are no host edges. The LenaOS generic
  `walk_dir_block` closure becomes a Vec-returning walk
  that callers scan.
- Deviations (fat-read-path pattern): D1 device →
  `image: Vec<u8>` + `device_block_size`, byte-offset
  `read_bytes` (out-of-image ⇒ IoError). D3 explicit
  little-endian decode at identical offsets; non-UTF-8
  directory names are omitted from `fs_read_dir`, not
  listed lossily. D6 logging dropped. D7 trait impl →
  `fs_*` inherent methods, `lookup(path)` kept public.

## Bugs fixed (reproduced first, pins inverted)

Reproduction before fixing: the old differential passed
34/34 without overflow checks — pins included — and
panicked with overflow-checks on at `log_block_size = 32`
(`1024 << 32`). The headline finding was verified 20 Dec
against a real mkfs.ext2 image: mount read the group
descriptor table in filesystem blocks passed straight to
a device-block API, so the parsed "descriptor" was
superblock bytes (`inode_table` from `r_blocks_count`)
and a spec-correct image mounted but its root could not
be read. Fixed in LenaOS batch 3 and therefore here:

- Descriptor table read in bytes at the right offset;
  multi-group tables span all groups; descriptor bitmap /
  inode-table ranges and free counts validated.
- Mount validates beyond the magic: log_block_size ≤ 2,
  first_data_block, blocks/inodes per group bounds,
  reserved/free counts, filesystem fits the image,
  unknown incompatible features (incl. ext4 extents)
  refused, inode_size a power of two in 128..=block_size,
  group counts by blocks and inodes must agree. Zero
  geometry, huge block size, unchecked inode_size are
  `InvalidFilesystem`, not panics. The descriptor table
  must fit inside the image before it is allocated.
- Directory walk validates rec_len (≥ 8, multiple of 4,
  inside the block) and name_len; `rec_len = 0` is an
  error, not the old infinite loop. Live entries must
  name an inode within inodes_count.
- Sparse holes at every indirection level read as
  zeroes (was: direct read block 0, indirect NotFound).
  Triple-indirect implemented (was NotImplemented).
  Block pointers at/past blocks_count refused.
- Fast symlinks return their inline target (was: target
  bytes read as block numbers ⇒ IoError).
- Mode checks compare the file-type field exactly (was:
  bit tests admitting char/block devices and sockets as
  readable files/directories); metadata reports the real
  type for all seven types, real uid/gid incl. rev ≥ 1
  high halves (was fabricated 0), large-file size high
  half only with the ro-compat feature, blocks rounded
  up. Reading a directory is IsDirectory.
- INode numbers above u32::MAX are NotFound, not
  truncated aliases. Deleted/unknown-type inodes are
  NotFound/InvalidFilesystem at read_inode.

Round 26 hardening beyond the LenaOS source — **report
for LenaOS merge, not edited there** (this slice is
Rattle-only, no LenaOS edit or push in this slice):

- **2048/4096-byte devices can never mount in LenaOS**:
  `read_bytes` requires the byte offset to be
  device-block aligned and the superblock offset 1024
  is not aligned for dev_bs > 1024 (1024 % 2048 ≠ 0).
  Here the superblock is read at byte 1024 whatever the
  device block size (validated 512/1024/2048/4096 and
  ≤ filesystem block size); real-image check passes at
  dev = 2048/4096. LenaOS needs an align-down read (or
  byte-offset device read) for large-sector devices.
- rev_level > 1 refused (LenaOS accepts any rev ≥ 1).
- Directory size capped at blocks_count blocks and
  fs_read_dir entries capped at 1,048,576: cycling block
  pointers in a crafted image otherwise make the walk
  run/allocate for the size field's full range.

## Differential coverage (77/77, overflow-checks on)

Spec-correct synthetic 1K image (real descriptor at
block 2) plus 2048/4096 images; listing, lookup, direct /
single / double / triple-indirect reads, sparse holes,
fast/slow symlinks, exact mode types, metadata, read-only
surface. Mount validation boundaries: device block sizes
0/511/512/513/1024/2048/4096/8192/usize::MAX, geometry
fields at limit−1/limit/limit+1 and u32::MAX, inode_size
set, feature flags, multi-group, descriptor ranges,
pointer at last block vs one past. Directory corruption
cases each refused by both read_dir and lookup. Jeff's
method: seeded LCG samples of read offsets/lengths in,
at and past EOF against a byte model (hello + big.bin),
inode numbers in/above range and at u64 type boundaries,
300 seeded single-field superblock mutations and 100
seeded random images (magic forced half the time) —
mount + use must error or work, never panic or hang.

## Files

- `src/lib.rt` — translation + round 26 tactic, 1082 lines.
- `proofs/Invariants.antt` — loop invariants (new).
- `proofs/Lib.antt`, `specs/Lib.antt` — unchanged.
- `tests/differential.rs` — 77 checks, strip recipe in
  header. `tests/lib.rs` is generated and deleted after.

## Next

1. Merge the three round-26 findings above into LenaOS
   `kernel/src/common/fs/ext2/mod.rs` (align-down
   superblock read first — it is a real mount failure on
   2K/4K-sector devices), cargo check, push with Jeff.
2. Re-run real mkfs images against the proved build
   (differential re-run 77/77 after the proof fixes).
