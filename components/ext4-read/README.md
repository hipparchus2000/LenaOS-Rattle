# ext4-read — read path, descriptors in the right units

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 37/37 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The ext2 headline bug is NOT shared: ext4 reads its group
descriptors in byte units, so spec-correct images mount and
read.** Where ext2 passed the filesystem block number to a
device-block read, ext4's `group_desc` computes a byte offset
(`gdt_block*block_size + group*desc_size`) and `read_bytes`
is byte-granular throughout. Verified offline 20 Dec 2026
against real images (`mkfs.ext4` default 4K blocks and
`-b 1024`, label REALEXT4, `hello.txt` + `sub/nested.txt`
added with debugfs): both mount, list
`[lost+found, hello.txt, sub]`, read both files, and report
`write_enabled` true (clean state, empty journal). A third
image (`-b 1024 -I 128`) mounts and reads but
`fs_read_metadata` **panics** — the finding below, on a real
image. This is consistent with ext4 being LenaOS's
second-drive filesystem (exercised against real Linux
volumes) while ext2 apparently never was.

Filesystem-formats tranche (20 Dec 2026): the ext4 read path
as a Rattle userspace library for LenaOS running in
userspace within Unix/Linux (Hurd-style —
`userspace/docs/USERSPACE.md`). No syscalls; the linking
server owns the device and hands over an image. Writes are a
later tranche; the mount write gate is translated and
reported (`write_enabled`/`ro_reason`) because it is part
of mount, but nothing here writes.

## Provenance

- Source: `kernel/src/common/fs/ext4/mod.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 2862 lines,
  plus the FsError/FileType/Permissions/Metadata/INode
  subset of `kernel/src/common/fs/mod.rs`, as in
  fat-read-path.
- Converted: feature/flag constants, `rd16`/`rd32`, crc32c
  (mount csum seed), `Inner`/`Extent`/`InodeInfo` state,
  `dev_block_size`/`read_bytes`/`read_block`/`free_blocks`,
  `gdt_block`/`group_desc`/`gd_inode_table`, `read_inode`,
  `extents_of`/`walk_extent_node`/`map_block`,
  `read_inode_bytes`, `dir_entries`/`parse_dir_block`/
  `lookup_in`/`resolve` (symlinks inside the mount),
  `Ext4Fs::new` (mount validation, write gate,
  journal-empty check), `label`/`origin`/`write_enabled`/
  `ro_reason`/`total_bytes`/`free_bytes`, `read_file`/
  `list_dir`/`is_dir`/`is_file`/`open_paged`,
  `Ext4PagedFile`, and the FileSystem trait operations as
  `fs_*` methods — verbatim bodies. Extraction was
  mechanical (asserted substitutions).
- Stubbed/omitted: everything write-side (transaction
  staging, allocation, htree insertion + `dir_hash`/
  half-MD4/TEA, metadata_csum maintenance, `write_file`/
  `delete_file`/`create_dir`/`rename_file`/`copy_file`,
  stream writer, `sync`, `resolve_parent`, bitmap
  descriptor getters, counter setters, `wr16`/`wr32`,
  `now_unix`/`set_time`), `init()` kernel glue, `println!`
  diagnostics. The trait `fs_write`/`fs_create`/
  `fs_remove`/`fs_write_metadata` stubs are verbatim
  (NotImplemented in the source, not ReadOnly).
- Deviations (fat-read-path pattern): D1 device →
  `image: Vec<u8>` + `device_block_size`, fat-read-path's
  `read_blocks` (out-of-image/too-small buffer ⇒ IoError;
  kernel device behaviour there is unknown); call sites
  keep the source's unit arithmetic, including the
  sub-512-byte device mismatch. D3 no unsafe to replace —
  the source already decodes little-endian explicitly;
  out-of-bounds indexing panics as in the source. D6
  logging dropped (one dropped diagnostic evaluated
  `1024 << log_block_size`; huge values now reject cleanly
  instead of shift-panicking with overflow checks on).
  D7 trait impl → `fs_*` inherent methods. D8
  `Mutex<Inner>` → `Inner`, locks become references;
  `Arc<Ext4Fs>` for the paged file kept.
- Contracts (8 clauses) claim only bounds: decode offsets,
  read lengths, mount block size, `read_file` cap.
  "Malformed image ⇒ error, never panic/hang" is **not**
  claimed — it is false of this source (below).

## Limits and bugs preserved (honest list)

- **Metadata panics on 128-byte inodes**: `created` is
  `rd32(raw, 144)` with `raw` only `inode_size` long, so
  rev < 1 or `mkfs -I 128` filesystems panic in
  `fs_read_metadata` (confirmed on a real image, above).
  Timestamps are 32-bit seconds only, `blocks` is
  fabricated as ceil(size/block_size) not i_blocks,
  char/block/fifo/socket report `FileType::Unknown`;
  uid/gid do include high halves. INode numbers truncate
  u64 → u32 (`2^32+2` aliases the root).
- **Mount is thorough but not complete**: block size,
  unknown incompat, encrypt/casefold, bigalloc, inode/
  descriptor sizes and zero geometry are refused, and the
  write gate covers RECOVER/not-clean/MMP/meta_bg/
  dirdata/orphan/no-metadata_csum/non-empty journal — but
  `blocks_count` is never compared with the device (a
  3 KiB truncated image mounts, reads fail IoError),
  first_data_block past blocks_count wraps into the
  groups bound, unknown compat/ro_compat features are
  ignored, inline_data/ea_inode/largedir filesystems are
  not write-gated, an unreadable journal inode silently
  leaves writes enabled, and no checksum is ever verified
  on read.
- **No type check on read**: `fs_read` reads directories,
  devices, fifos and sockets as data; `read_file` refuses
  only directories, caps at 512 MiB (OutOfMemory) and
  allocates the whole file. Paged reads snapshot the
  extents at open.
- **Extents**: depth guard/magic/entry-overflow are
  InvalidFilesystem and cyclic trees terminate, but
  eh_max, ordering and ei_block are ignored, overlapping
  extents resolve first-match, an initialized extent to
  physical block 0 reads as a hole (uninitialized
  sentinel), `extents_of` is eager (one corrupt
  leaf/indirect block fails every read of the file),
  triple-indirect ranges read as zeroes rather than
  erroring, inline-data inodes are NotImplemented, and
  per-inode encryption flags are unchecked. The logical
  block truncates to u32 (a read at logical 2^32 wraps to
  logical 0).
- **Directory walk stops silently** on rec_len = 0 /
  misaligned / overrunning entries and on a
  checksum-tail-shaped entry anywhere (later entries
  lost; no hang — unlike ext2 — and no error); `.`/`..`
  are filtered so `fs_lookup(parent, ".")` is NotFound;
  a non-block-multiple directory size loses its last
  partial block; indexed block 0 contributes only
  `.`/`..` by design; duplicate names resolve first;
  invalid-UTF-8 names list lossily and cannot be looked
  up by their listed name.
- **Resolve**: symlinks stay inside the mount (absolute
  targets mount-relative, `..` cannot escape), > 8 hops
  is InvalidArgument, targets truncate silently at
  4096 bytes, a trailing slash on a file resolves the
  file, fast-symlink detection needs extents flag clear +
  i_blocks = 0 + size ≤ 60. `read_inode` takes size high
  bits only for regular files, does not check the group
  against the group count (a nonexistent group reads
  descriptor bytes from past the table), and reads the
  inode table by byte offset with no blocks_count check.
- **Device block size**: mount reads 4 device blocks for
  the superblock (4096-byte device needs a 16 KiB image
  to mount; 512 needs 3 KiB); any size ≥ 512 otherwise
  works, below 512 the source's unit mismatch applies.

## Files

- `src/lib.rt` — the translation (1254 lines), findings in
  its header.
- `tests/differential.rs` — 37 checks over a hand-built
  synthetic image (layout in the test header): listing,
  paths/symlinks, extent depth-1/holes/uninitialized/
  overlap/corruption, indirect + triple, mode confusion,
  metadata fabrication and the 128-byte panic, directory
  scan stops, paged reads, mount validation, write-gate
  precedence and journal check. Run against stripped
  Rust, 37/37 passed. `tests/lib.rs` is generated by the
  recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Ext4Fs`
   model reference in the mount clause; the `Arc` paged
   file and `Mutex`-free `Inner` (D8) need a Rattle
   equivalent or a redesign agreed with Jeff.
2. Decide with Jeff whether the 128-byte-inode metadata
   panic (and the other pins) get fixed in the LenaOS
   source first — then re-translate and invert the pins,
   including the real mkfs.ext4 images as positive
   vectors — or proved as-is with the panic domains as
   contract preconditions.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz malformed images (extent trees, rec_len,
   geometry) differentially against the Rust original.
5. Write tranche next: transaction/alloc/htree/csum
   sections of the same source file, reusing this
   component's state and mount.
