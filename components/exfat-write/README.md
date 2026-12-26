# exfat-write — write path, entry sets spec-valid (26 Dec 2026)

**UNVERIFIED — round 34 prove attempt 2 failed with 3
errors (21 Dec 2026); fix iteration 2 applied locally,
not yet re-proved** (VM session is the coordinator's;
exfat-read proved round 30, 85/124 proved before this
slice). Never present this slice as verified.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header):
69/69 passed 21 Dec 2026, overflow-checks on. That proves
the translated bodies behave as the vectors expect —
including the finding pins below; it proves nothing about
the Rattle contracts. Preflight clean, 16 clauses,
0 warnings.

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
fsck is the risk. (The former second headline — NoFatChain
rename stripping the flag and delete/overwrite leaking the
tail — was fixed both sides in round 34, below; the
AllocationPossible/NameHash/directory-DataLength/boot-
sector findings remain Jeff's call, pinned in
`write-new-file-spec-findings`.)

**26 Dec 2026 fix (unproved, re-proof owed; mirrored in
LenaOS kernel):** NameHash over up-cased units,
AllocationPossible set iff FirstCluster allocated,
directory DataLength/ValidDataLength created at one
cluster and re-synced to the chain on extension/write
(legacy 0 repaired), mount reconciles the bitmap
against every live chain (clear bit for a live cluster
never handed out; unreferenced clusters become free),
shared-chain delete/overwrite keeps the other set's
data, delete marks before freeing, rename rolls back
on delete failure and repairs directory lengths.
Differential **73/73** stripped, overflow-checks on.
Boot sector still never written (PercentInUse stale).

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
- Contracts (16 single-line clauses) claim only bounds:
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
- **NoFatChain** (fixed round 34): rename preserves the
  flag, delete/overwrite/`fs_remove`/stream-overwrite free
  the contiguous tail. Trait `fs_write` still walks the
  FAT (documented, as `fs_read` does in exfat-read).
- **Rename:** subtree refusal is case-insensitive via the
  up-case table (round 34). Case-only and self renames are
  AlreadyExists. Rename is create-then-delete, so a failure
  between them leaves two live sets sharing one chain;
  deleting either of any duplicate sets frees the other's
  data (pinned).
- **Allocation trusts the bitmap for ordinary clusters:**
  a clear bit for a live file's cluster hands that cluster
  out. System clusters (root/bitmap/upcase) and past-FAT
  clusters are never handed out, freed, or trait-written,
  and bitmap/upcase entries aliasing system clusters
  refuse mount (round 34). `free_chain` on a cyclic chain
  frees the cycle entry twice (idempotent).
- **Directory mutation on a zero/invalid directory
  cluster** is refused before allocating (round 34; was
  FAT[0] clobber + leak), as is an oversized
  SecondaryCount set running past the directory stream
  (was: new file written Ok but invisible).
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
  INode above u32::MAX, an invalid inode (999) and
  root/bitmap/upcase inodes are refused, and the offset
  span is checked against volume/free space with cyclic
  chains refused before mutating (round 34).
  `fs_create` with Symlink/etc.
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

- `src/lib.rt` — the translation (2468 lines), findings in
  its header. `proofs/Invariants.antt` — counted-loop
  invariants (round 34).
- `tests/differential.rs` — 69 checks over a hand-built
  spec-shaped synthetic image (layout in the test header; no
  mkfs.exfat/fsck.exfat on this machine, checked 20 Dec
  2026): create/overwrite/delete/rename/mkdir/copy/stream/
  trait writes verified against image bytes by an independent
  parser (own FAT/bitmap/chain/entry-set/SetChecksum/
  NameHash/upcase-table code) and by remount round-trips,
  plus the finding pins above. Run against stripped Rust,
  69/69 passed, overflow-checks on. `tests/lib.rs` is
  generated by the recipe and deleted afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.ExFatFs` model
   reference in the mount clause; adjust syntax, not
   semantics.
2. Decide with Jeff whether the remaining headline
   findings (AllocationPossible/NameHash/directory
   DataLength, boot sector) get fixed in the LenaOS source
   first — then re-translate and invert the finding pins
   into pass criteria, ideally including a Microsoft-
   formatted image and fsck.exfat as external oracles — or
   proved as-is. (NoFatChain rename/delete, rename
   case-cycle and zero-cluster FAT[0] clobber were fixed
   both sides in round 34.)
3. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle build;
   fuzz operation sequences (write/delete/rename/stream on
   malformed images) differentially against the Rust
   original, including device-error behaviour (D1) that this
   component models as IoError.

## Round 34 prove-prep (21 Dec 2026, local only)

Counted loops with unique names + `proofs/Invariants.antt`,
saturating/checked arithmetic, clause forms corrected to
the exfat-read proved shapes (16 clauses), scaffolding
synced with the round-30 kernel fixes (bitmap/upcase caps,
chain volume cap, resolve caps, scan cap, huge-INode
refusal). Bugs fixed both sides (LenaOS `fs/exfat/mod.rs`,
host regression `tests/rattle_round34_exfat_write_host_
test.rs`, reproduced first: 17 FAIL + cyclic `fs_write`
hang pre-fix, 23/23 after): `fs_write` invalid/system
cluster, huge-offset cyclic hang, cyclic-chain write,
past-volume/past-free extension and offset overflow;
zero/invalid directory FAT[0]/FAT[999] clobber + leaks;
oversized SecondaryCount invisible file; alloc/free/
trait-write system-cluster aliasing and bitmap/upcase
alias mount; NoFatChain tail leak + rename flag strip;
rename case-sensitive subtree bypass; short-FAT cache/
disk divergence and batched-alloc partial leaks; alloc
caps upfront (absurd stream/write size NoSpace, image
untouched); `build_entry_set` u8 truncation refusal,
stream cluster-count and `write_chunk` overflow checks,
path/name caps. Differential 69/69 stripped,
overflow-checks on (Jeff boundary + seeded random + type
extremes); generated `tests/lib.rs` deleted. Preflight
clean, 16 clauses, 0 warnings. Not yet proved; VM build
is the coordinator's. Spec-validity findings
(AllocationPossible, raw NameHash, directory DataLength,
boot sector) and trait `fs_write` directory-cluster/
NoFatChain limits remain pinned for Jeff.

## Round 34 prove attempt 1 fix iteration (21 Dec 2026)

Attempt 1: 19 errors — 6× `∧` not in scope (3 clauses,
duplicated), 1 given-name (lifetime segment missing:
`impl-ExFatStreamWriter-a-write_chunk-given`; its
invariants were ⊤), 12 functions with tactic goals
(25 goals). Fixes, no clause weakened: `∧` → `×` in
`next_cluster`/`build_entry_set`/`validate_name`;
given-name corrected; invariants strengthened
(`2 ≤ c` alloc/alloc-batched scan, `2 ≤ first`
free_contig + explicit `first < 2` guard, directory
`i/j ≤ blen` find_free_set_slot, `start ≤ end ≤
length bytes` split_parent, `entries_per_sector * 4 ≤
length sector` write_fat_sector); unreachable-bound
guards where the fact is not invariant-carried
(write_fat_sector slice, split_parent name/parent
bytes, rename component slices, write_chunk zeroing).
`write_chunk` ensures was false as stated for a
corrupt writer (`written > size` early-returns Err):
added `requires { self.old.written ≤ self.old.size }`
(16 clauses), ensures unchanged. Real overflow bugs
fixed: `free_cluster_count`/`count_allocatable`
computed `i as u32 + 2` (overflow at cluster_count
near u32::MAX; now bitmap index directly / u64
cluster — kernel count loop already saturating, no
kernel change there); `rollback_batched` `cc - 2`
underflow for cc < 2 and `fs_write`
`offset / bpc + 1` overflow — both fixed both sides
(kernel `fs/exfat/mod.rs`, u64::MAX empty-write pin
added to differential + host test). Differential
69/69 stripped overflow-checks on, host 23/23,
preflight clean 16 clauses 0 warnings, generated
`tests/lib.rs` deleted. Re-prove is the coordinator's.

## Round 34 prove attempt 2 fix iteration (21 Dec 2026)

Attempt 2: 3 errors, all tactic goals, no clause
weakened. (1) `write_file` `overflow_mul-set_entries`
and (2) `finish` closure
`result-requires-overflow_mul-set_entries`: both were
`set.len() != old.set_entries * 32` with no bound on
`set_entries` in `find_in_dir`'s contract (scan caps it
at 256 via the SecondaryCount byte, but that fact is
not contract-carried). Simplified both sides to
`old.set_entries.saturating_mul(32)` — same check for
every reachable value, absurd values saturate and
refuse InvalidArgument instead of overflowing (the
`update_set_sizes` pattern, already proved in this
component). (3) `write_chunk`
`loop-wc_zero_i-preserved`: the zeroing invariant
`wc_zero_i ≤ length buf` is not preservable because
nothing ties the mutated buffer's length to the loop
end. Simplified both sides to `self.buf.fill(0)`
(kernel was `iter_mut` zeroing), removing the counted
loop and its invariant; `loop-wc_step` invariant and
the written ≤ size clauses unchanged. Differential
69/69 stripped overflow-checks on, host 23/23,
preflight clean 16 clauses 0 warnings, generated
`tests/lib.rs` deleted. Re-prove is the coordinator's.
