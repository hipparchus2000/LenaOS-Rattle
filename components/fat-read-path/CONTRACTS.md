# fat-read-path — contracts

**Status: UNVERIFIED.** Nothing here is compiled or proved (slice 0, the
toolchain spike, is blocked on a ≥32 GiB machine). Contracts are written
inline in `src/lib.rt` as `requires`/`ensures` clauses in the shape
`docs/PLAN.md` describes; the exact Rattle surface syntax is unverified
until the toolchain runs. This file is the plain-language record of what
each contract claims, what is deliberately not claimed, and the holes.

Plan target for this slice (docs/PLAN.md, slice 3): *malformed images
rejected without panic or out-of-bounds read; directory walk terminates;
fuzz differential against the Rust original.*

## 1. Contracts stated inline

| Function | Contract | Why it should hold |
|---|---|---|
| `rd_u16` / `rd_u32` | requires the 2/4 bytes exist | callers pass fixed offsets into a 512-byte boot sector or a 32-byte entry slice |
| `read_blocks` | Ok ⇒ buffer held `count * block_size` bytes | explicit length and image-bounds checks (deviation D1) |
| `Fat32Fs::new` (mount) | Ok ⇒ `bytes_per_sector == block_size`, `sectors_per_cluster` a power of two in 1..=128, `bytes_per_cluster` their product and > 0, `fat_count/reserved_sectors/sectors_per_fat ≥ 1`, `sectors_per_fat ≤ 32768`, `root_cluster ≥ 2`, `data_start_sector ≥ 1`, `fat.len()` exactly the FAT size in entries | each is a checked refusal in the Stage-60 hardening, in the original's order |
| `cluster_to_sector` | result ≥ `data_start_sector` | `saturating_sub(2)`; note clusters 0/1/2 all map to the data start (F3) |
| `next_cluster` | Some(next) ⇒ 2 ≤ next ≤ 0x0FFFFFF6 | the range check is the function body |
| `read_clusters` | requires `bytes_per_cluster > 0`; Ok(n) ⇒ n ≤ buf.len() | mount contract gives the precondition; copies are min-clamped |
| `scan_dir_entries` | Ok ⇒ every name non-empty, not `.`/`..`, slot index inside the cluster | the push filter; index from the entry loop |
| `to_short_name` | result ≤ 12 chars | 8 + dot + 3 |
| `entry_to_cluster` | result is the high/low halves recombined | definition |
| `read_file` | Ok ⇒ len ≤ directory-entry size | allocates size, truncates to bytes read |
| `PagedFile::seek` | pos = min(offset, size) | definition |
| `PagedFile::read` | Ok(n) ⇒ n ≤ buf.len() and pos ≤ size | avail is min-clamped three ways |

## 2. Termination (to prove)

- `scan_dir_entries`: chain walk bounded by `fat.len() + 2` clusters
  (Stage-60 bound); inner loop bounded by entries per cluster. A cyclic
  directory chain terminates with duplicate entries (vector
  `dir-cyclic-chain`). This is the plan's "directory walk terminates".
- `read_clusters`: skip loop bounded by `offset / bytes_per_cluster`
  (truncated to u32, F7); copy loops bounded by buf.len(). A cyclic
  chain terminates, returning cyclic data (vector `read-clusters-cyclic`).
- `PagedFile::ensure_window`: forward walk bounded by the target index;
  `read` advances pos or stops. Cyclic chain + large size terminates at
  size (pos clamp), reading cyclic data.
- Mount FAT loop: `sectors_read` increases by ≥ 1 toward `fat_sectors`.

## 3. Memory safety / no-panic (to prove)

The translation has no `unsafe`, no pointer casts, no unchecked indexing
that isn't guarded by construction (fixed offsets into 512/32-byte
buffers, `fat.get(..)`, slice copies with min-clamped lengths). The
original achieves most of this with Stage-60 validation plus three
`unsafe` transmutes (boot sector, LFN entry, dir entry) — deviation D3
replaces those with explicit little-endian decoding at identical offsets.

Not claimed: allocation failure behaviour. `read_file` allocates the
directory-entry size up front (up to 4 GiB−1 from a corrupt entry);
`scan_dir_entries` on a cyclic chain allocates up to
`(fat.len()+2) × entries-per-cluster` entries before the bound stops it.
Rattle programs can abort on heap exhaustion even when proved
(docs/PLAN.md), so these are resource bounds to state, not safety claims.

## 4. Preserved behaviours that look wrong (F1–F8)

Translated as-is on purpose. Each is encoded in `vectors.json`; if the
differential run confirms the Rust original behaves this way, these are
candidate LenaOS issues to report back (the parallel stream paying rent),
not things to fix in the translation first.

- **F1 — LFN chunk order (likely bug).** Within one LFN entry, name1 is
  prepended, then name2 in front of it, then name3 in front of that, so
  an entry's 13 characters assemble as name3+name2+name1. "hello.html"
  (single LFN entry) lists as ".htmlhello" and `read_file("hello.html")`
  then fails NotFound (the 8.3 fallback comparison also misses, because
  the assembled LFN name replaces the 8.3 name). Across entries the order
  is correct. LenaOS images are built with 8.3 names
  (`scripts/create-image.py`), which would explain this surviving: LFN
  entries may never have been exercised. Vectors `dir-lfn-single`,
  `dir-lfn-two-entries`.
- **F2 — LFN is ASCII-only.** Code units ≥ 0x80 become `?`; no UTF-16
  decoding, no checksum or sequence-number validation. Vector
  `dir-lfn-nonascii`.
- **F3 — Clusters 0 and 1 alias the root.** `cluster_to_sector`
  saturates, so an entry with start cluster 0 reads the data-area start
  sector instead of erroring. Vector `cluster-to-sector`,
  `read-empty-cluster0`.
- **F4 — Mount checks less than the spec.** No 0x55AA signature check,
  no "FAT32   " type-string check, no root-cluster upper bound, and
  `total_sectors` is never compared with the actual device size (a
  4-sector-total image mounts fine on a bigger device; a huge root
  cluster mounts and only fails on first directory read). Vectors
  `mount-no-55aa-no-fstype`, `mount-root-cluster-huge`,
  `mount-data-start-lt-total`.
- **F5 — `.` and `..` never resolve.** They are filtered from directory
  scans, so path lookup of `docs/../hello.htm` is NotFound, not
  normalised. Vector `read-dotdot`.
- **F6 — VFS metadata is fabricated.** `fs_read_metadata` consults no
  directory entry: any non-root inode is a regular file of exactly one
  cluster, rwxrwxrwx, epoch times. `fs_read` has no file-size clamp.
  Vectors `fs-metadata`, `fs-read-no-size-clamp`.
- **F7 — u32 truncations.** Cluster skip counts and PagedFile window
  index are `(offset / bytes_per_cluster) as u32`; inode→cluster
  truncates u64 to u32. Only reachable with offsets/inodes far beyond
  any real FAT32 file, preserved anyway.
- **F8 — Case asymmetry in find_entry.** The as-given name compares
  case-insensitively; the 8.3-truncated name compares case-sensitively
  against the (possibly mixed-case LFN) entry name. Mostly masked by F1.

## 5. Holes / open questions for compile-and-prove day

- **H1.** Contract surface syntax (`requires`/`ensures` placement,
  `result`, `==>` , quantifiers over Vec) is guessed from docs/PLAN.md.
  First compile will rewrite syntax; semantics above are the spec.
- **H2.** Whether Rattle's std has `String`/`Vec`/`to_ascii_lowercase`/
  `chars().take()` with Rust semantics. `to_short_name` counts chars;
  `find_entry` lowercases ASCII only. A std difference here is a
  semantic deviation to record, not paper over.
- **H3.** `insert(0, ..)` in LFN assembly is O(n) per char in Rust;
  preserved for fidelity. Any optimisation must keep F1's exact output.
- **H4.** Proof of `scan_dir_entries` name contract needs the LFN buffer
  cap (255) and the push filter related; the entries Vec bound
  (section 3) is not yet stated as a contract.
- **H5.** No contract yet states "read path never writes": true by
  construction here (image is only read), worth an explicit frame
  condition if Rattle supports one.
- **H6.** Deviation D1's error model: the kernel BlockDevice
  implementations (ATA/SDHCI) may panic, wrap LBA, or return short reads
  where the translation returns IoError (e.g. boot read with a 4096-byte
  block device, vector `mount-block-size-4096`). Differential testing
  against the real devices — or reading their code — decides which
  vectors describe LenaOS and which describe only this translation.


## Round 31 (21 Dec 2026): PROVED

Proved build `//fat-read-path/proved:fat_read_path` on the
Hetzner VM exited 0 (log `~/fat-read-path-r31.log` on the VM);
preflight clean (22 clauses, 0 errors, 0 warnings).
Differential test `tests/differential.rs`: 12/12 checks pass
(synthetic image; strip recipe in its header). LenaOS host
regression `tests/rattle_round31_fat_host_test.rs` in the
LenaOS tree: 9/9 checks pass.

Fixes made both sides (LenaOS `kernel/src/common/fs/fat32/mod.rs`
and this translation) unless noted: huge INodes (> u32::MAX)
refused in trait read/lookup/read_dir instead of truncating to
a low cluster (reproduced pre-fix: 2^32+3 read cluster 3);
offset cluster-skip no longer truncates to u32 and is bounded
by FAT length (cyclic chains terminate); scan chain bound in
usize; bytes-per-cluster / FAT-length caps in read/scan;
read_file allocation capped at chain capacity; paged window
index truncation guarded; lookup path cap 4096 and trait
lookup name cap 1024; mount refuses block_size 0 (zero-geometry
counterexample) and > 512. LFN assembly synced to LenaOS
Beta 1.01's segment-order fix (name1+name2+name3 per entry;
the old F1 reversal is gone both sides). One false clause
corrected, not weakened: read_file's ensures quantified over
all entries; it is now existential over the looked-up entry
(counterexample recorded above read_file in src/lib.rt).
Spec formalisations restated equivalently for proof
(AllScanEntries append form, splitGoF forward split,
LookupFromN fuel form); ScanContains remains the stated
outline predicate. `vectors.json` predates these fixes and
is superseded by tests/differential.rs where they differ.
Write-path INode truncation in LenaOS was out of scope for
this read-path slice and is not claimed fixed.
