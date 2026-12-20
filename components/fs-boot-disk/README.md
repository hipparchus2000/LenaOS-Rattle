# fs-boot-disk — boot-disk mounts, write policy, file API

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **87/87 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py fs-boot-disk`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice E (20 Dec 2026). Source:
`kernel/src/common/fs/boot_disk.rs`, 1,107 lines, md5
`91ced802f268b6daf64bd1dfadc87130`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
1,015 of 1,107 lines byte-verbatim; deviations D1 alloc/core→std,
D2 crate/spin/lazy_static→host boundaries, D3 appended host block
(in-memory fake FAT32/exFAT/ext4 drivers, block-device/storage
edge, VFS mount registry, session edge, permission guards),
D4 ensures on `normalize_path`. Each fake filesystem starts empty,
so a remount loses files in tests — a stub artefact, unlike the
real on-disk drivers.

## Findings pinned, not fixed

- Reads are unrestricted by the write policy: any caller can read
  system files/keys through this API (pinned). The policy is a
  write choke point only, as its own header says.
- Caller context is one global atomic: interleaved contexts or
  out-of-order guard drops leak the override, ordering is
  `Relaxed`, and with no session the default caller is `System`
  (fail-open for serial/setup/admin, pinned).
- Policy/routing case mismatch: `/DATA/...` is policy-allowed as
  the data partition (case-insensitive) but mount routing is
  case-sensitive, so it lands in the root filesystem (pinned).
  Similarly `/linux` root-level files outside the listed system
  directories are user-writable, the root system-file list is
  finite (a new config file not listed is writable), and
  executable/model extensions are protected only at the root.
- GPT parsing checks no header/entry CRCs; the `/data` partition
  is merely the first partition whose start differs from the ESP
  (could be an MSR or second ESP); entries crossing a sector
  boundary are truncated/skipped; the protective-MBR check does
  not verify the `0x55AA` signature.
- `mount_boot_disk` is re-runnable: `BOOT_PARTITIONS` accumulates
  duplicates, mount slots are replaced, VFS mount errors are
  ignored (`let _`), and `root_volume_start` keeps reporting the
  first-ever entry after a remount (pinned).
- `OffsetDiskWrapper` bounds-checks against the partition sector
  count, not the disk size, and `start_lba + start` is unchecked
  addition; buffer length is not validated against `count`
  (left to the device edge).
- Cross-mount rename is copy-then-delete with policy/guards
  re-checked in `delete_file`; if the delete fails both copies
  exist. Same-mount rename re-resolves the destination mount and
  applies its relative path to the source filesystem.
- `is_data_path` is dead code (compiler warning); `read_file`
  loads whole files into heap (streaming API exists alongside);
  `mount_second_drive` trusts ext4 magic alone and takes the
  first candidate that probes.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 87 checks, strip recipe in header.
