# exfat-write — write path, entry sets not quite spec-valid

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 61/61 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline findings are spec-validity, not crashes.** The
source header claims entry sets are built "with correct
NameHash and SetChecksum, so external readers accept what this
kernel writes". The SetChecksum half is true — computed
correctly on build, recomputed on size update, verified by the
tests' independent parser on every set written. The NameHash
half is not: it is hashed over the name units as stored, not
over the up-cased units the spec defines, so any name with a
lowercase (or otherwise up-case-mapped) character gets a wrong
NameHash. Every set written also has stream
GeneralSecondaryFlags = 0, so AllocationPossible is clear even
when FirstCluster names an allocated chain (the spec requires
it set then, clear only with FirstCluster 0), and directory
DataLength is written 0 at `create_dir` and never updated when
the directory chain is extended. The boot sector is never
written at all, so PercentInUse stays stale (documented hint),
VolumeDirty is never set/cleared, and the boot checksum stays
as found. LenaOS reads by chain and full name comparison, so
it round-trips its own volumes; a strict external reader or
fsck is the risk. The other headline: **the write side assumes
FAT-chained files**, so renaming a contiguous (NoFatChain)
file strips the flag without building a chain and the renamed
file no longer reads, while deleting/overwriting one frees
only its first cluster and leaks the rest. Pinned in
`write-new-file-spec-findings`, `rename-contig-strips-nofatchain`
and `delete-contig-leaks-tail`. Fixing any of this is a LenaOS
source change for Jeff to commission, not a translation change;
the translation is verbatim.

This component complements `components/exfat-read` (the read
path): everything that mutates an image. The mount/read
scaffolding duplicated here is the minimum the write path
itself calls (below); exfat-read remains the read-path
component and also carries `open_paged` and the trait read
operations, omitted here. Unlike fat32-write's source, this
source is the same one exfat-read translated, so the shared
scaffolding does not diverge.

Filesystem-formats tranche (20 Dec 2026): the exFAT write path
as a Rattle userspace library for LenaOS running in userspace
within Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`).
No syscalls; the linking server owns the device, hands over a
mutable image and writes back `image_snapshot()`.

## Provenance

- Source: `kernel/src/common/fs/exfat/mod.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 1900 lines,
  plus the FsError/FileType/Permissions/Metadata/INode subset
  of `kernel/src/common/fs/mod.rs`, as in exfat-read.
- Converted (write path): `write_cluster`, FAT/bitmap
  write-back (`set_fat_entry[_cached]`, `write_fat_sector`,
  `flush_bitmap`, `flush_fat_range`), alloc/free
  (`alloc_cluster`, `alloc_chain_batched`, `free_chain`,
  `alloc_hint`), `write_chain_bytes`, directory mutation
  (`extend_dir_chain`, `find_free_set_slot`,
  `patch_dir_stream`, `mark_set_deleted`, `update_set_sizes`,
  `build_entry_set`, `create_entry_in`), `split_parent`,
  `validate_name`, `create_dir_in`, `write_file`,
  `create_stream_writer` + `ExFatStreamWriter`
  (write_chunk/finish/abort/Drop), `delete_file`,
  `rename_file`, `create_dir`, `copy_file`, and the
  FileSystem trait write operations as
  `fs_write`/`fs_create`/`fs_remove`/`fs_write_metadata` —
  verbatim bodies. Extraction was mechanical (asserted
  substitutions); a line check confirms every source line in
  the converted ranges not verbatim in `src/lib.rt` (107
  lines) is one of the deviations/contracts below.
- Mount/read scaffolding included only because the write path
  calls it (overlap with exfat-read, which remains the
  read-path component): constants, `ExFatEntry`,
  `name_hash`/`set_checksum`, UTF-16 helpers, `le_*`
  decoders, mount (`new`), `cluster_to_sector`,
  `read_cluster`, `next_cluster`, `read_chain_full`,
  `read_chain_bytes`, `upcase_units`, `scan_dir`/
  `scan_dir_bytes`, `find_in_dir`, `resolve`,
  `read_file`/`read_file_data` (copy_file reads through
  them), `list_dir`.
- Omitted: `open_paged`/`ExFatPagedFile` and the trait read
  operations (`fs_name`/`fs_root`/`fs_read_metadata`/
  `fs_read`/`fs_lookup`/`fs_read_dir`) — exfat-read;
  `init()` kernel glue; `println!` diagnostics. There is no
  truncate, rmdir or format/label operation in the source to
  convert (shrinking is overwrite-with-less; `fs_write` never
  shrinks the recorded size; directories cannot be removed).
- Deviations (fat32-write/exfat-read pattern): D1 device →
  `image: RefCell<Vec<u8>>` + `device_block_size`,
  `read_blocks`/`write_blocks` free functions (out-of-image
  or short buffer ⇒ IoError, no partial write; kernel device
  behaviour there is unknown), `dev_*` stand-ins, flush is
  Ok, plus added `image_snapshot()`/`free_cluster_count()`
  accessors and `volume_label` widened to pub. D2
  `spin::Mutex` → `RefCell` (`lock()` → `borrow_mut()`).
  D3 no unsafe in the source write path; entry sets are
  already built byte-by-byte little-endian. D4 mount heap
  query → `free_heap` parameter. D5 `Arc<ExFatFs>` in
  ExFatStreamWriter → `&'a ExFatFs` borrow. D6 logging
  dropped. D7 trait impl → `fs_*` inherent methods
  (`fs_write_metadata` is ReadOnly in the source itself).
- Contracts (13 single-line clauses) claim only bounds:
  decode/read/write lengths, next-cluster range, name length,
  entry-set size, StreamWriter written ≤ size. "A write never
  corrupts/leaks/loses data, and what is written is spec-valid
  exFAT" is **not** claimed — it is false of this source
  (below).

## Limits and bugs preserved (honest list)

- **Entry-set spec validity** (above): AllocationPossible
  always clear, NameHash over raw rather than up-cased units,
  directory DataLength 0 and never maintained, boot sector
  never written (PercentInUse/VolumeDirty/boot checksum as
  found). SetChecksum is correct everywhere, including after
  `fs_write` size updates. Timestamps are fixed
  2026-12-11 22:00 and attrs reset to ARCHIVE/DIRECTORY on
  every new/renamed/overwritten set (read-only/hidden/system
  lost; read-only files can be overwritten/deleted anyway).
- **NoFatChain destruction** (above): rename strips the flag
  and builds no chain (renamed file unreadable); delete/
  overwrite frees via the FAT, leaking all but the first
  cluster — or freeing an unrelated chain if the FAT entries
  are stale. `copy_file` is safe; trait `fs_write` walks the
  FAT (documented, as `fs_read` does in exfat-read).
- **Rename checks are lexical and case-sensitive:** renaming
  `/sub` to `/SUB/inner` is allowed — the new set is created
  inside sub itself and the root entry deleted, orphaning the
  subtree as a self-referential cycle. Case-only and self
  renames are AlreadyExists. Rename is create-then-delete, so
  a failure between them leaves two live sets sharing one
  chain; deleting either of any duplicate sets frees the
  other's data (pinned).
- **Allocation trusts the bitmap, and the bitmap is
  trusted:** an all-clear bitmap hands out the root cluster
  itself to the next write (pinned). On a short FAT,
  `alloc_cluster` marks the bitmap cache and advances the
  hint before the FAT write fails IoError — cache and disk
  diverge, cluster lost for the session (pinned).
  `alloc_chain_batched` rolls back cleanly on NoSpace but not
  on that error or a final flush error (by construction).
  `free_chain` on a cyclic chain frees the cycle entry twice
  (idempotent, no counter to inflate); deleting an entry
  pointing at the root cluster frees the root chain and then
  errors marking it deleted.
- **Directory mutation on a zero/invalid directory cluster**
  (crafted entry, parent inode 0): the scan reads it as
  empty, `extend_dir_chain` allocates a cluster and links it
  by writing FAT[0] in both copies, then the patch fails
  IoError — extension cluster leaked, reserved entry
  clobbered. `fs_create` leaks its file cluster the same way
  (create_dir_in rolls back; fs_create does not). An
  oversized SecondaryCount makes `find_free_set_slot` append
  past the end marker, so the new file is written, extended
  for, and then invisible to the scan (pinned).
- **write_file allocates before looking up the old entry:**
  overwriting on a full volume fails NoSpace even at the same
  size (old file intact), writing over a directory allocates
  then frees and returns IsDirectory (unlike fat32-write, the
  directory survives), and a set whose length differs from
  the rebuilt one (vendor secondaries) cannot be overwritten
  at all. `delete_file`/`fs_remove` free the chain *before*
  marking the set deleted (crash/failure window pinned by
  construction in the test header). `copy_file` onto itself
  rewrites through a fresh chain, not the no-op its comment
  claims, and fails on a full volume.
- **`fs_write` (trait) is cluster-addressed and trusting:**
  no directory/system check (writing a directory cluster
  corrupts it), extension clusters not zeroed (stale bytes
  become content, ValidDataLength claimed over the gap), an
  empty write at a large offset extends the chain and grows
  the size, size update scans only the root for the first
  matching start cluster (subdir files grow data but not
  size; shared-cluster alias loses; size never shrinks),
  INode truncates u64 → u32, and an invalid inode (999)
  happily creates FAT[999]. `fs_create` with Symlink/etc.
  silently creates a regular file with a zeroed cluster and
  DataLength 0; empty `write_file` files get cluster 0, which
  `fs_write` then refuses. `fs_remove` does not validate the
  name, so it deletes crafted illegal-named files that
  `delete_file` refuses.
- **Path/name quirks:** `split_parent` trims `/` both ends,
  so `write_file("newdir/", …)` creates a file called newdir;
  `validate_name` rejects spec-illegal characters, `.`/`..`
  and >255 UTF-16 units but accepts trailing dots/spaces,
  `...`, DEL and leading spaces; an existing illegal-named
  file cannot be deleted/renamed/overwritten by path. FAT
  writes mirror the touched sector to every copy (reserved
  entries 0/1 preserved from cache, unlike fat32-write's
  masking); untouched sectors of a garbage second FAT stay
  garbage. The alloc hint means a just-freed low cluster
  isn't reused until wrap. StreamWriter: over-size chunk
  refused without consuming, short finish aborts and frees,
  abort/drop leave the old file intact but written bytes in
  freed clusters, zero-size stream creates a cluster-0 entry,
  directory created while the writer is open makes `finish`
  refuse and free its chain.

## Files

- `src/lib.rt` — the translation (2018 lines), findings in
  its header.
- `tests/differential.rs` — 61 checks over a hand-built
  spec-shaped synthetic image (layout in the test header; no
  mkfs.exfat/fsck.exfat on this machine, checked 20 Dec
  2026): create/overwrite/delete/rename/mkdir/copy/stream/
  trait writes verified against image bytes by an independent
  parser (own FAT/bitmap/chain/entry-set/SetChecksum/
  NameHash/upcase-table code) and by remount round-trips,
  plus the finding pins above. Run against stripped Rust,
  61/61 passed. `tests/lib.rs` is generated by the recipe
  and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.ExFatFs` model
   reference in the mount clause; adjust syntax, not
   semantics.
2. Decide with Jeff whether the headline findings
   (AllocationPossible/NameHash/directory DataLength,
   NoFatChain rename/delete, rename case-cycle, zero-cluster
   FAT[0] clobber) get fixed in the LenaOS source first —
   then re-translate and invert the finding pins into pass
   criteria, ideally including a Microsoft-formatted image
   and fsck.exfat as external oracles — or proved as-is.
3. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle build;
   fuzz operation sequences (write/delete/rename/stream on
   malformed images) differentially against the Rust
   original, including device-error behaviour (D1) that this
   component models as IoError.
