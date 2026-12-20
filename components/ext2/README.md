# ext2 — read-only, with a mount finding

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 34/34 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline finding: mount reads the group-descriptor
table in the wrong units, so a spec-correct ext2 image
mounts but its root directory cannot be read.** The
superblock read is in device blocks (`read_blocks(2, 2)` =
bytes 1024..2048 on a 512-byte device, correct), but the
descriptor read passes the filesystem block number straight
through (`read_blocks(gd_block, gd_blocks)`): with 1024-byte
fs blocks it reads byte 1024 — the superblock itself — as
the descriptor table, and only `gd_blocks*512` of the
`gd_blocks*1024` buffer. No device block size makes both
reads right. The parsed "descriptor" is therefore
superblock bytes: `inode_table` comes from `r_blocks_count`.
Verified offline 20 Dec 2026 against a real image
(`mkfs.ext2 -b 1024 -I 128 -O filetype`, `hello.txt` added
with debugfs, reserved blocks 51): the translation mounts
it, `fs_read_dir(root)` and `lookup("hello.txt")` return
NotDirectory, and root metadata is Regular/size 0 — the
inode table is read from block 51. The synthetic test image
sets `r_blocks_count` to the real inode-table block so the
rest of the read path can be exercised at all; a
spec-correct variant and a real-descriptor-ignored variant
pin the failure. Fixing it is a LenaOS source change for
Jeff to commission, not a translation change; the
translation is verbatim. (Whether ext2 was ever exercised
against a real image in LenaOS is unknown from here; ext4
is the second-drive filesystem, which would explain this
surviving.)

Filesystem-formats tranche start (20 Dec 2026): the ext2
read-only filesystem as a Rattle userspace library for
LenaOS running in userspace within Unix/Linux (Hurd-style —
`userspace/docs/USERSPACE.md`). No syscalls; the linking
server owns the device and hands over an image.

## Provenance

- Source: `kernel/src/common/fs/ext2/mod.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 575 lines,
  plus the FsError/FileType/Permissions/Metadata/INode
  subset of `kernel/src/common/fs/mod.rs`, as in
  fat-read-path.
- Converted: Superblock/GroupDescriptor/Inode/DirEntry and
  constants, `Ext2Fs::new`, `read_block`, `read_inode`,
  `read_inode_data`, `get_block_number`,
  `read_indirect_block`, `find_dirent`, `lookup`,
  `mode_to_file_type/permissions`, and the FileSystem trait
  operations as `fs_*` methods — verbatim bodies. Extraction
  was mechanical (asserted substitutions); a line check
  confirms every source line not verbatim in `src/lib.rt`
  is one of the deviations/omissions below.
- Stubbed/omitted: `write_block` (dead code, no caller),
  `mount()`/`init()` kernel glue, `println!` diagnostics.
- Deviations (fat-read-path pattern): D1 device →
  `image: Vec<u8>` + `device_block_size`, fat-read-path's
  `read_blocks` (out-of-image/too-small buffer ⇒ IoError;
  kernel device behaviour there is unknown). D3 unsafe
  `ptr::read`/casts over `#[repr(C)]` → explicit
  little-endian decode at identical offsets; where the
  original read out of bounds (UB) the translation panics
  on slice indexing, and `fs_read_dir` names are
  `from_utf8_lossy` where the original built a String from
  unchecked UTF-8. D6 logging dropped. D7 trait impl →
  `fs_*` inherent methods, `lookup` widened to pub.
- Contracts (9 clauses) claim only bounds: descriptor
  count at mount, decode buffer lengths, read lengths.
  "Malformed image ⇒ error, never panic/hang" is **not**
  claimed — it is false of this source (below).

## Limits and bugs preserved (honest list)

- **Group-descriptor unit bug** (above): spec-correct
  images mount but do not read; multi-group images also
  get a half-length descriptor table (later groups parse
  as zeroes, inode table = block 0).
- **Mount validates only the magic.** `blocks_per_group=0`
  divides by zero in mount, `inodes_per_group=0` in
  `read_inode`, `1024 << log_block_size` panics with
  overflow checks on and wraps in release (pinned in the
  `-O` build), a 1 MiB block size mounts and fails on read,
  `inode_size` is unchecked (0 aliases all inodes, 100
  panics on decode), feature flags are ignored (ext4
  extent inodes mount and are read as block pointers),
  `blocks_count` is never compared with the device, an
  inode in a nonexistent group panics on indexing, and
  `blocks_count=0` mounts with zero descriptors then
  panics on first use. All pinned.
- **Directory walk trusts rec_len/name_len**: `rec_len=0`
  loops forever (pinned by construction in the test
  header, not run — it hangs); entries running off the
  block panic here (OOB read in the original). Deleted
  entries skipped; `.`/`..` resolve in lookup, filtered
  from `fs_read_dir`; unknown dirent type ⇒ Regular;
  invalid-UTF-8 names list lossily and cannot be looked
  up by their listed name.
- **Sparse files wrong both ways**: zero direct block
  reads filesystem block 0 instead of zeroes; zero
  indirect pointer is NotFound instead of a hole.
  Triple-indirect ⇒ NotImplemented. Fast symlinks are
  read as block numbers (IoError); slow symlinks return
  target bytes.
- **Mode checks test bits, not type**: `fs_read` admits
  char/block devices and sockets; the directory check
  admits block devices and sockets as directories;
  metadata (which masks correctly) disagrees.
- Metadata fabricates uid/gid = 0, size is 32-bit only,
  blocks integer-divided; INode numbers truncate
  u64 → u32 (`2^32+11` aliases inode 11). Read-only:
  write/create/remove/write_metadata ⇒ ReadOnly.

## Files

- `src/lib.rt` — the translation (875 lines), findings in
  its header.
- `tests/differential.rs` — 34 checks over a hand-built
  synthetic image (layout in the test header): listing,
  lookup, direct/single/double-indirect reads, sparse and
  symlink behaviour, mode confusion, metadata fabrication,
  and malformed-image rejects/panics. Run against stripped
  Rust, 34/34 passed. `tests/lib.rs` is generated by the
  recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Ext2Fs`
   model reference in the mount clause; adjust syntax,
   not semantics.
2. Decide with Jeff whether the descriptor-unit bug (and
   the mount-validation gaps) get fixed in the LenaOS
   source first — then re-translate and invert the
   finding pins into pass criteria, including a real
   mkfs.ext2 image as a positive vector — or proved
   as-is with the panic/hang domains as contract
   preconditions.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz malformed images (rec_len/name_len/
   geometry) differentially against the Rust original.
