# fat32-write — write path, with a directory-destroying overwrite

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 51/51 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline finding: `write_file` over a directory converts
it to a file and frees its cluster chain.** Unlike
`delete_file`, `create_stream_writer` and `copy_file`, which
all refuse a directory destination, `write_file` never checks
`ATTR_DIRECTORY` on the existing entry: it clears the
directory bit, points the entry at the new data, then frees
the old chain. The directory's contents are orphaned (their
clusters stay allocated, unreachable) and the directory
cluster returns to the free pool. Since `delete_file`/
`fs_remove` refuse directories and there is no rmdir anywhere,
this accident is the only way a directory can be destroyed.
Pinned in `write-over-directory`. Fixing it is a LenaOS source
change for Jeff to commission, not a translation change; the
translation is verbatim.

This component complements `components/fat-read-path` (the read
path): everything that mutates an image. Note the source here
is newer than fat-read-path's — its LFN assembly is already
fixed (chunk prepend; the source comment credits the Rattle
translation, Beta 1.01 slice 5a), so the scaffolding scan here
assembles "hello.html" correctly where fat-read-path pins
".htmlhello". Each translation is verbatim to its own source;
the divergence is pinned (`lfn-fixed-in-this-source`).

## Provenance

- Source: `kernel/src/common/fs/fat32/mod.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 1951 lines,
  plus the FsError/FileType/Permissions/Metadata/INode
  subset of `kernel/src/common/fs/mod.rs`, as in
  fat-read-path.
- Converted (write path): `write_cluster`, the FAT
  cache/dirty/flush machinery (`set_fat_entry[_cached]`,
  `write_fat_sector`, `flush_fat`), alloc/free
  (`find_free_cluster` + hint, `alloc_cluster[_cached]`,
  `free_chain[_cached]`), `update_fsinfo`, directory-entry
  writing (`find_entry_loc`, `write_dir_entry`,
  `mark_deleted`, `mark_lfn_deleted`, `find_free_dir_slot`),
  8.3 name rules (`to_83_name`, `is_83_char`, `name_error`),
  `split_parent`, `write_file`, `delete_file`, `rename_file`,
  `create_dir`/`create_dir_in`, `copy_file`,
  `create_stream_writer` + `StreamWriter`
  (write_chunk/finish/abort/Drop), and the FileSystem trait
  write operations as `fs_write`/`fs_create`/`fs_remove`/
  `fs_write_metadata` — verbatim bodies. Extraction was
  mechanical (asserted substitutions); a line check confirms
  every source line in the converted ranges not verbatim in
  `src/lib.rt` (76 lines) is one of the deviations/contracts
  below.
- Read/mount scaffolding included only to exercise writes
  (overlap with fat-read-path, which remains the read-path
  component): mount (`new`), `cluster_to_sector`,
  `read_cluster`, `next_cluster`, `read_clusters`,
  `scan_dir_entries`/`read_dir_entries`/`find_entry`/
  `to_short_name`/`lookup`/`entry_to_cluster`, `list_dir`,
  `read_file`.
- Omitted: `open_paged`/`PagedFile` and the trait read
  operations (`fs_name`/`fs_root`/`fs_read_metadata`/
  `fs_read`/`fs_lookup`/`fs_read_dir`) — fat-read-path;
  `mount()`/`init()` kernel glue; `println!` diagnostics.
  There is no truncate operation in the source to convert
  (shrinking is overwrite-with-less; `fs_write` never
  shrinks the recorded size).
- Deviations (fat-read-path pattern): D1 device →
  `image: RefCell<Vec<u8>>` + `block_size`, `read_blocks`/
  `write_blocks` free functions (out-of-image or short
  buffer ⇒ IoError, no partial write; kernel device
  behaviour there is unknown), `dev_*` stand-ins, flush is
  Ok, plus added `image_snapshot()`/`free_cluster_count()`
  accessors for the caller/tests. D2 `spin::Mutex` →
  `RefCell` (initrd pattern; `lock()` → `borrow_mut()`).
  D3 unsafe transmutes → explicit little-endian
  decode/encode at identical offsets. D4 mount heap query
  → `free_heap` parameter. D5 `Arc<Fat32Fs>` in
  StreamWriter → `&'a Fat32Fs` borrow. D6 logging dropped,
  `alloc::format!` → `format!`. D7 trait impl → `fs_*`
  inherent methods.
- Contracts (17 single-line clauses) claim only bounds:
  decode offsets, read/write lengths, next-cluster range,
  short-name length, StreamWriter written ≤ size. "A write
  never corrupts/leaks/loses data" is **not** claimed — it
  is false of this source (below).

## Limits and bugs preserved (honest list)

- **write_file over a directory** (above): converts and
  frees it; contents orphaned.
- **Allocation trusts the FAT size, not the disk size.**
  Mount never compares FAT entries/total_sectors with the
  device and `find_free_cluster` scans the whole cached FAT
  (the mount free count likewise counts FAT entries, not
  disk clusters). On an image whose FAT covers more clusters
  than the disk has, `write_file` allocates past the end of
  the disk, flushes that FAT state, then fails writing data
  — cluster marked EOF and free count decremented: a leak.
  Same leak shape for any error after the chain is
  allocated+flushed (directory-slot NoSpace, dir-entry
  IoError); rollback exists only inside the allocation loop
  (that part works: full-disk rollback is pinned too).
- **LFN entries are second-class on write.** Writes create
  8.3 names only. Overwriting an LFN file by its 8.3 alias
  doesn't find it (scan reports the LFN name; neither
  comparison matches), so a second entry with the same 8.3
  name is created. Overwriting by a matching name leaves
  the old LFN entries in place (rename clears them, write
  doesn't). `mark_deleted`/`mark_lfn_deleted` only clear
  LFNs in the same cluster: an LFN chain ending at a cluster
  boundary survives deletion and is inherited by the next
  file created in the freed slot (it lists under the dead
  file's long name).
- **`fs_write` (trait) is cluster-addressed and trusting:**
  no directory check (writing a directory's cluster corrupts
  it), sparse gaps allocated but not zeroed (stale disk
  bytes become file content), an empty write at a large
  offset still extends the chain and grows the recorded
  size, and the size update scans only the root directory
  for the first entry with a matching start cluster (subdir
  files grow data but not size; shared-cluster alias loses;
  size never shrinks; `new_size` truncates to u32 — that
  last one by construction, not run).
- **Freeing trusts the chain:** a cyclic chain's entry is
  freed twice and `free_clusters` inflated (then written to
  FSInfo); deleting a file whose entry points at the root
  cluster frees the root chain.
- **Rename checks are lexical and case-sensitive:** the
  subtree refusal compares raw components, so renaming
  `/sub` to `/SUB/inner` is allowed — the entry is created
  inside sub itself and the root entry deleted, orphaning
  the subtree as a self-referential cycle. Renaming a file
  under itself is InvalidArgument (not NotDirectory); a
  case-only rename is AlreadyExists. Moving a directory
  doesn't update its `..` entry, and `create_dir_in` writes
  `..` = parent cluster even when the parent is the root
  (spec wants 0).
- **Path/name quirks:** `split_parent` trims `/` both ends,
  so `write_file("newdir/", …)` creates a file called
  newdir; `to_83_name` rejects `.txt`, `a..txt`, spaces,
  non-ASCII but accepts `foo.` and lowercase;
  `name_error` mirrors it. Timestamps are all zero (new
  entries) or carried over (overwrite); read-only files can
  be overwritten/deleted, attrs otherwise preserved;
  `fs_create` with Symlink/CharDevice/etc. silently creates
  a regular file; empty files get cluster 0, which
  `fs_write` then refuses.
- **FAT/FSInfo details:** `write_fat_sector` rebuilds the
  sector from the masked cache, so reserved entries 0/1 get
  their top nibble written back as 0 on the first FAT write;
  both copies stay in sync. `update_fsinfo` checks the two
  signatures but not the 0xAA55 trailer, writes next-free =
  2 (not 0xFFFFFFFF) when full, and silently does nothing
  on failure. The alloc hint means a just-freed low cluster
  isn't reused until wrap. `find_free_dir_slot` on a cyclic
  directory chain loops forever (pinned by construction in
  the test header, not run).
- **StreamWriter:** over-size `write_chunk` refused without
  consuming (retry smaller works); short `finish` aborts
  and frees; abort/drop leave the old file untouched but
  written bytes remain in freed clusters; zero-size stream
  creates a cluster-0 entry; directory and >4 GiB refused
  before allocating.

## Files

- `src/lib.rt` — the translation (2127 lines), findings in
  its header.
- `tests/differential.rs` — 51 checks over a hand-built
  synthetic image (layout in the test header; 512-byte
  clusters, 2 FATs, root with HELLO.TXT + SUB/NEST.TXT):
  create/overwrite/delete/rename/mkdir/copy/stream/trait
  writes verified against image bytes (FAT copies, slots,
  FSInfo) and read back, plus the finding pins above. Run
  against stripped Rust, 51/51 passed. `tests/lib.rs` is
  generated by the recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.Fat32Fs` model
   reference in the mount clause; adjust syntax, not
   semantics.
2. Decide with Jeff whether the headline findings
   (write-over-directory, alloc-past-disk leak, LFN alias
   duplication, rename case-cycle) get fixed in the LenaOS
   source first — then re-translate and invert the finding
   pins into pass criteria — or proved as-is.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle build;
   fuzz operation sequences (write/delete/rename/stream on
   malformed images) differentially against the Rust
   original, including device-error behaviour (D1) that
   this component models as IoError.
