# exfat-read — read path, checksums unverified, trait read ignores NoFatChain

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 53/53 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**Read path only.** Mount/boot-region validation, FAT/cluster
chain (chained and contiguous/NoFatChain), directory entry
sets (file/stream/name), lookup, whole-file and paged reads,
and trait metadata. The source's write side is omitted or
stubbed `ReadOnly` (below) and converts later; the allocation
bitmap is still read and validated at mount because mount
depends on it.

**Headline findings.** Unlike ext2, this mount is genuinely
hardened (geometry, FAT/heap overlap, heap inside volume,
root range, FAT cache cap, bitmap size, upcase table
decompressing to exactly 65536 with the mandatory first 128
mappings) and a spec-shaped image reads correctly. The sharp
edges are: **no checksum is ever verified** — boot-region
checksum, must-be-zero bytes, revision, PercentInUse, upcase
TableChecksum, entry-set SetChecksum and stream NameHash are
all ignored, so the test image carries garbage in every one
and still mounts and reads (documented in the source header;
pinned here); **the trait `fs_read` ignores NoFatChain**
(also documented), so a contiguous file reads correctly via
`read_file`/`open_paged` but `fs_read` walks the FAT and
returns `Ok(0)` past the first cluster; and **an absurd
bitmap/upcase DataLength aborts the process**, because
`read_chain_bytes` allocates `Vec::with_capacity(len)` before
checking the chain (allocation failure is not a catchable
panic; pinned by construction in the test header, verified
once during conversion, not run in the suite). Fixing any of
these is a LenaOS source change for Jeff to commission, not a
translation change; the translation is verbatim.

Filesystem-formats tranche (20 Dec 2026): the exFAT read path
as a Rattle userspace library for LenaOS running in userspace
within Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`).
No syscalls; the linking server owns the device and hands
over an image.

## Provenance

- Source: `kernel/src/common/fs/exfat/mod.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 1900 lines,
  read subset only, plus the FsError/FileType/Permissions/
  Metadata/INode subset of `kernel/src/common/fs/mod.rs`, as
  in ext2.
- Converted: constants, `ExFatEntry`, `name_hash`/
  `set_checksum`, UTF-16 helpers, `le_*` decoders,
  `ExFatFs::new` (mount), `cluster_to_sector`, `read_cluster`,
  `next_cluster`, `read_chain_full`, `read_chain_bytes`,
  `upcase_units`, `scan_dir`, `scan_dir_bytes`, `find_in_dir`,
  `resolve`, `read_file`, `read_file_data`, `list_dir`,
  `open_paged` + `ExFatPagedFile`, and the FileSystem trait
  read operations as `fs_*` methods — verbatim bodies.
  Extraction was mechanical (asserted substitutions); a line
  check confirms every source line not verbatim in
  `src/lib.rt` is one of the deviations/omissions below.
- Stubbed/omitted: the whole write side — allocation,
  entry-set building, `write_file`/`delete_file`/
  `rename_file`/`create_dir`/`copy_file`, the stream writer,
  `write_cluster`, `split_parent`/`validate_name`/
  `create_dir_in`, trait `write`/`create`/`remove` (stubbed
  `ReadOnly`), `init()` kernel glue, `println!` diagnostics,
  `FIXED_TIMESTAMP` (write-only).
- Deviations: D1 device → `image: Vec<u8>` +
  `device_block_size`, ext2's `read_blocks` (out-of-image/
  too-small buffer ⇒ IoError; kernel device behaviour there
  is unknown — in particular the fixed 512-byte boot buffer
  makes >512-byte-sector volumes fail IoError here before
  the geometry check). The mount heap guard's
  `free_heap()` becomes a caller-supplied `free_heap: u64`
  parameter, preserving the guard verbatim. D2 `Arc` → `Rc`
  in `open_paged`/`ExFatPagedFile` (as initrd). D3 no unsafe
  in the source read path; `le_*` were already explicit
  little-endian, only clauses added. D6 logging dropped
  (with the free-cluster count computed only for the log).
  D7 trait impl → `fs_*` inherent methods, write ops stubbed
  ReadOnly, `volume_label` widened to pub for the tests (the
  source has no getter). D8 `spin::Mutex` caches (FAT,
  bitmap) → plain `Vec` — the read path never mutates them
  after mount; `alloc_hint` (write-only) dropped.
- Contracts (9 clauses) claim only bounds: decode lengths,
  read lengths, upcase table size, `read_file` cap.
  "Malformed image ⇒ error, never panic/hang/abort" is
  **not** claimed — it is false of this source (below).

## Limits and bugs preserved (honest list)

- **Checksums/timestamps never verified/read** (above).
  Metadata fabricates: root cluster ⇒ Directory/size 0,
  anything else (subdirectory, empty file, nonexistent
  cluster, cluster 0) ⇒ Regular/size = bytes_per_cluster,
  blocks 1, all permissions true including write, uid/gid/
  times 0. An empty file's INode is 0: `fs_read` on it is
  InvalidArgument, `fs_read_dir(0)` is Ok(empty).
- **Trait `fs_read`**: ignores NoFatChain (above), returns
  at most one cluster per call, knows no file size (cluster
  slack past EOF is returned, directory clusters read as
  file data), INode truncates u64 → u32.
- **Directory scan silently skips malformed sets**: missing
  stream secondary, name entries short of NameLength,
  truncated set at the end, unknown types; an oversized
  SecondaryCount swallows following entries; the end marker
  stops the scan. NameLength 0 lists an unreachable empty
  name; hidden/system attributes list anyway; duplicates
  list twice, lookup takes the first; a crafted `.` entry
  resolves, a name containing `/` lists but cannot resolve,
  lone surrogates list as U+FFFD and cannot be looked up by
  their listed name. `resolve` collapses empty components
  (trailing slash on a file resolves); backslash is ordinary.
- **Chain corruption**: `read_chain_full` (directories)
  treats bad-cluster marker/free/out-of-range/past-the-FAT
  next pointers as silent end-of-chain, and an invalid
  first cluster as an empty directory (`list_dir` on a
  directory pointing nowhere is Ok(empty)); cycles and
  >4 MiB directories are InvalidFilesystem.
  `read_chain_bytes` (files/bitmap/upcase) errors IoError on
  early end/cycle/invalid start. ValidDataLength is ignored
  (bytes past it are file content). `read_file` caps at
  64 MiB from the directory field alone; `open_paged` has
  no cap but silently short-reads a truncated chain.
- **Mount gaps**: `volume_length` never compared with the
  actual device/image (an inflated volume mounts if the
  structures read are present); `fat_length` never checked
  against `cluster_count` (a short FAT mounts, chains past
  its end truncate/error); the second FAT is never read or
  compared; FAT[0]/FAT[1] and bitmap contents never
  validated (all-ones bitmap mounts); duplicate bitmap/
  upcase/label entries: last wins; system entries hidden in
  a deleted set's secondaries are found by the raw root
  pass (deleted sets are not skipped there); bitmap/upcase
  are always read FAT-chained, so a contiguous-but-unchained
  system table fails mount; the upcase table beyond the
  first 128 is trusted completely (é matches É only if the
  volume's table maps it); absurd bitmap/upcase lengths
  abort (above).

## Files

- `src/lib.rt` — the translation (1146 lines), findings in
  its header.
- `tests/differential.rs` — 53 checks over a hand-built
  synthetic image (layout in the test header): listing,
  lookup/case-folding, chained and contiguous reads, paged
  reads, trait-read/metadata fabrication, crafted entry
  sets, chain corruption, and mount validation accepts/
  rejects. Run against stripped Rust, 53/53 passed.
  `tests/lib.rs` is generated by the recipe and deleted
  afterwards.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax and the `types.ExFatFs`
   model reference in the mount clause; adjust syntax,
   not semantics.
2. Decide with Jeff whether the checksum non-verification,
   trait-read NoFatChain gap and absurd-length abort get
   fixed in the LenaOS source first — then re-translate and
   invert the finding pins into pass criteria, including a
   Microsoft-formatted image as a positive vector — or
   proved as-is with those domains as contract
   preconditions. Convert the write side as its own
   component/tranche.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` against the Rattle
   build; fuzz malformed images (entry sets, geometry,
   upcase tables) differentially against the Rust original.

## Round 30 prove-prep (21 Dec 2026, local only)

Counted loops with unique names, `proofs/Invariants.antt`,
saturating/checked arithmetic, caps (path 4096/128
components, bitmap need+one cluster, upcase 262144,
chain length vs volume bytes, fs_read skip and paged
index bounded by cluster_count). Bugs fixed both sides
(LenaOS `fs/exfat/mod.rs`, host regression
`tests/rattle_round30_exfat_dequant_host_test.rs`):
absurd bitmap/upcase DataLength refused before
allocating (was a process abort), `nclusters` u32
truncation, cyclic fs_read/paged walks, paged index
u64→u32 truncation. Checksum non-verification and trait
`fs_read` ignoring NoFatChain remain pinned findings
(policy/API call for Jeff). Differential 56/56 stripped,
overflow-checks on (Jeff boundary + seeded random +
type extremes). Preflight clean, 10 clauses. Not yet
proved; VM was busy with another stream.

## Round 30 proved (21 Dec 2026, VM)

**PROVED**: `bazel build //exfat-read/proved:exfat_read`
exit 0 on attempt 4 (attempt 1: 2 errors — specs
`charCount []` constructor form, clause `Vec u8` →
`List ℕ`; attempt 2: 12 errors / ~19 goals; attempt 3:
5 errors / 4 goals). Fixes, no clause weakened:
surrogate-pair cp arithmetic (`*1024+` for `<<10|`),
string_to_units cast guard + bytes-slice signature
(str-slice char-boundary obligation is not provable
from byte bounds), checked `bytes_per_cluster`, FAT
chunk/index guards, contiguous-chain exact-length
check, resolve/read_file/paged guards, invariant
strengthening (fat_ei vs nbytes/chunk, upcase run
length, scan taken cap, `impl-ExFatFs-2-` naming for
the second impl block). New bug found by the cast
goals, verified pre-fix in differential + host test:
INode above u32::MAX truncated to a low cluster in
every trait op (2^32+5 read/wrote cluster 5, 2^32+2
was the root for lookup/create/remove/read_dir) —
now InvalidArgument both sides (LenaOS
`fs/exfat/mod.rs` all six sites; host regression
`huge-inode-refused`, 10/10). Differential 57/57
stripped, overflow-checks on. Checksum
non-verification and trait `fs_read` ignoring
NoFatChain remain pinned findings for Jeff.
