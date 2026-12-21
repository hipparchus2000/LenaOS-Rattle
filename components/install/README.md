# install — GPT/FAT32/exFAT installer

**Proved, round 27 (21 Dec 2026)** — VM
`bazel build //install/proved:install` exit 0
(`~/install-r27f.log` on VM; first attempt 1 contract
error — ensures on an impl method, moved to the host
`BlockDevice` trait, same clause — then 5 goal
functions: write_gpt(+closure), format_fat32,
build_upcase_table, format_exfat; fixed by tactic
below, no clause weakened or corrected, clause count
still 1). Differential tests against
contract-stripped Rust (overflow-checks on):
**99/99** (38 original + Jeff boundary
limit-1/limit/limit+1, seeded random 3 good/2 below,
storage-type boundary/midpoint checks: GPT minimum
34849 sectors, exFAT minimum total 165921, FAT32
spc transition at ESP 250000/250001, u64/usize
MAX/MAX-1/MAX/2 offsets and counts, up-case table
decompressed from the formatted volume and checked
identity/a-z/Latin-1). Preflight
(`tools/preflight/preflight.py install`): **PASS,
1 clause, 0 errors/warnings** — contract lint only.

Round 27 tactic (as net-socket round 26): counted
loops (GPT UTF-16 name loops over byte literals,
FAT32 spc doubling capped at 128, exFAT spc_shift,
exFAT geometry fixed-point bounded at 8 with a
non-convergence error, up-case table init/mapping/
run scan, exFAT sector/label loops) with invariants
in `proofs/Invariants.antt` (entries/chunk/region/
root lengths, spc/shift caps, done bounds, up-case
scan bounds), saturating arithmetic (IndexedDisk
offset, GPT last-usable/data-last, FAT32/exFAT
geometry, write/cluster LBA closures, FAT chunk
advance, host counters), guarded/masked casts
(spc, hidden-sectors, run, FAT/heap offsets,
cluster numbers, label length), explicit guards
(FAT32 partition at least 32768 sectors, exFAT
cluster size 512..=33,554,432, FAT/heap offsets in
32-bit field range, system clusters within cluster
count), checked host storage arithmetic.
Storage (scripted in-memory disks), boot-disk files,
FAT32/exFAT drivers and SHA-256 are host boundaries;
GPT/FAT/exFAT bytes written to the scripted disk are
inspected directly.

## Real bug found, reproduced before fixing

- **`IndexedDisk` offset overflow**: pub struct/fields,
  `start_lba + start` unchecked — start_lba near
  u64::MAX with a start inside sector_count panicked
  (overflow-checks) / would wrap to a low LBA in
  release, so a write could land on the wrong sector.
  Reproduced in LenaOS host test (4 panics pre-fix);
  saturating now, storage rejects the saturated LBA.
  Merged to LenaOS `kernel/src/common/install/mod.rs`
  (GUID line preserved) with the tactic hardening
  above; regression
  `tests/rattle_r27_install_host_test.rs` **80/80**
  (pre-fix 73 pass / 7 fail incl. 3 test-size errors
  since fixed), `cargo check -p kernel` exit 0
  (16 pre-existing warnings).

Slice C (20 Dec 2026). Source:
`kernel/src/common/install/mod.rs`, 745 lines, md5
`6cec722c6e05b63510e9e7b6e0dc96f9`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
Deviations D1 alloc→std, D2 crate/super/spin/
lazy_static→host boundaries, D3 one ensures clause
(structural bound only, on the host trait since
round 27).

## Findings pinned, not fixed

- Safety is device index + the literal word `confirm` only:
  no model/serial/size confirmation, and any fourth command
  word is ignored (`install 1 confirm exfat junk` installs).
  Disk/partition GUIDs are fixed constants, so two LenaOS
  disks carry identical GUIDs (stated as reproducibility).
- Only metadata areas are written (GPT, boot/FAT/root,
  exFAT system clusters): previous target contents elsewhere
  remain recoverable -- format is not a wipe. A failure after
  partitioning leaves the target partitioned/formatted with
  no rollback.
- Payload files are held whole in heap; models are listed in
  the manifest, not copied; `/OTAKEY.TXT` is copied from the
  install media if present (trust root comes with the media).
  Small non-exFAT installs can produce a FAT32 volume under
  the 65525-cluster FAT32 minimum. The exFAT volume label is
  LENAOS while its GPT partition name is LENAOS-DATA.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 99 checks, strip recipe in header.
- `proofs/Invariants.antt` — round 27 loop invariants.
