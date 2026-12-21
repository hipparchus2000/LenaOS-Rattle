# fs-boot-disk — boot-disk mounts, write policy, file API

**UNVERIFIED — round 33 local prep (21 Dec 2026), not yet
compiled or proved with Rattle.** Differential tests against
contract-stripped Rust (overflow-checks on): **124/124
passed** (was 121; +3 r33-iteration-3 stub-bound checks). LenaOS host regression
(`tests/rattle_round33_fs_boot_disk_host_test.rs` in
lenaos-bugfix, real boot_disk.rs via `#[path]`, scripted
FAT32/exFAT/ext4/storage/session/permission edges):
**44/44 passed**; pre-fix the same file was 19 pass /
25 fail. `cargo check -p kernel`: no diagnostics in
boot_disk.rs; the one error is pre-existing in another
slice's `drivers/audio/mp3.rs` (`vec!` macro not in scope),
12 warnings tree-wide. Preflight
(`tools/preflight/preflight.py fs-boot-disk`): PASS,
6 clauses, 0 errors, 0 warnings — contract lint only,
not proof. No clause weakened; the one pre-existing clause
(`normalize_path` length ≥ 1) is unchanged, five true
clauses added (`drives_report` 2–4 lines, `mount_id` ≤ 2,
`gpt_partitions` ≤ 1024, `mbr_partitions` ≤ 4,
`OffsetDiskWrapper::partition_block_count` ≡ sector_count,
the inherent clause carrier the trait `block_count`
delegates to -- round 33 fix iteration: the proved
build rejected the clause on the trait-impl method
(1 error; impl methods take clauses from their trait,
which cannot name the wrapper's fields), so the same
proposition moved to the inherent method, gguf
round 23 pattern, nothing weakened).

Source: `kernel/src/common/fs/boot_disk.rs` in
`~/workspace/lenaos-bugfix`, GUID link
`3f6da6d3-bba4-53c5-983b-1fb32014840b` mirrored both
sides. No `unsafe`; none added. Deviations D1
alloc/core→std, D2 crate/spin/lazy_static→host boundaries,
D3 appended host block (in-memory fake FAT32/exFAT/ext4
drivers, block-device/storage edge, VFS mount registry,
session edge, permission guards; host stub arithmetic
checked/saturating in round 33), D4 ensures clauses on
six functions; IO-transitive callers are `#[unconfined]`.
Each fake filesystem starts empty, so a remount loses
files in tests — a stub artefact, unlike the real
on-disk drivers.

## Round 33 bug fixes (verified pre-fix, fixed both sides)

Each was reproduced against the pre-fix code first (host
test above, overflow-checks on), then fixed identically
in LenaOS Rust and this component:

- **Write-policy bypass via FAT 8.3 truncation aliases**:
  the FAT32 driver's lookup truncates stem to 8 / extension
  to 3, so `/users.txtx`, `/users.txt `, `/settingsx.cfg`,
  `/kernel.elfx`, `/knowledgx/x` named the protected entry
  while the policy judged only the literal path (delete /
  rename-away / write-into-directory). Policy now judges
  the 8.3-truncated form as well (`fat83_form`, mirroring
  `to_short_name`), and `/KNOWLEDG` is a system dir.
- **`/linux` root-level files writable**: `/linux/vmlinuz`,
  `/linux/initrd.img`, any root-level file, plus
  `/linux/opt`, `/linux/srv`, `/linux/lost+found`. All
  system now; `/linux/home/...` stays writable.
- **Caller-guard leak**: one global atomic restored by
  value, so out-of-order guard drops leaked the override
  after every guard was gone. Now a stack of
  (guard id, caller); drop removes its own entry.
- **`OffsetDiskWrapper` wrap**: `start_lba + start`
  unchecked (crafted start near u64::MAX wrapped onto low
  sectors), bounds only against the partition count, buffer
  length unvalidated. Now `checked_abs` checks partition,
  real disk size and `count * block_size` buffer length.
- **Crafted GPT partitions**: first=0/last=u64::MAX
  overflowed the sector count (panic); partitions beyond
  the disk and overlapping the MBR/GPT header accepted;
  `/data` could be a partition overlapping the ESP
  (aliasing the root fs as user-writable); entries_lba < 2
  accepted; protective-MBR 0x55AA signature unchecked.
  All refused/skipped now; entries-LBA addition checked.
- **MBR partition beyond the disk** accepted as a
  second-drive ext4 candidate with a huge wrapper; now
  bounded by the real disk size. `probe_ext4` start+2
  checked (defence in depth; not reachable via the
  ≥4096-sector candidate gate).
- **Remount stale state**: `BOOT_PARTITIONS` accumulated
  (stale `root_volume_start`), `DATA_FS` stayed mounted
  from the previous disk. Records and /data now replace
  on every successful root mount.
- Same-path rename/copy on case-insensitive mounts is a
  no-op when the file exists (was FAT `AlreadyExists`);
  missing-file same-path still errors. Dead `is_data_path`
  removed. `copy_file_streaming` is a counted chunk loop
  with min-before-cast (was `(size - done) as usize`).

## Residual risks / not fixed

- Reads are unrestricted by the write policy: any caller
  can read system files/keys through this API. The policy
  is a write choke point only, as its own header says.
  Jeff's call if reads should be gated.
- Caller context is still one global stack (single address
  space): interleaved contexts on different threads share
  the top entry, and with no session the default caller is
  `System` (fail-open for serial/setup/admin, by design).
- Policy/routing case mismatch: `/DATA/...` is
  policy-allowed as the data partition (case-insensitive)
  but mount routing is case-sensitive, so it lands in the
  root filesystem. The root system-file list is finite (a
  new config file not listed is writable), and
  executable/model extensions are protected only at the
  root.
- GPT parsing checks no header/entry CRCs; the `/data`
  partition is the first non-ESP, non-overlapping
  partition (could still be an MSR). Entries crossing a
  sector boundary with < 56 bytes visible are skipped.
- VFS mount errors are still ignored (`let _`): the
  boot-disk API works via the globals even if VFS
  registration failed. `read_file` loads whole files into
  heap (streaming API exists alongside).
  `mount_second_drive` trusts ext4 magic alone and takes
  the first candidate that probes and mounts.
- Cross-mount rename is copy-then-delete; if the delete
  fails both copies exist.
- Proof risk: macro-generated fake filesystems and
  `dyn BlockDevice + Drop` in the host block, `OnceLock`
  lazy statics, string split/join/upper-casing in
  `normalize_path`/`fat83_form`, `retain` closure in the
  caller stack, and the `block_count` field clause are
  the likeliest first-attempt failures. Mount/IO paths
  are `#[unconfined]`, so a pass does not prove them.

## Files
- `src/lib.rt` — translation + host boundary block.
- `tests/differential.rs` — 121 checks, strip recipe in
  header (Jeff boundary method + seeded random).
- `proofs/Lib.antt` — auto-tactic only.
- `proofs/Invariants.antt` — r33 iteration 3 loop
  invariants: `gpt_partitions` (length out ≤ i ≤
  num_entries ≤ 1024), `mbr_partitions` (length out
  ≤ i ≤ 4), `copy_file_streaming` (done ≤ size,
  buffer length ≡ 65536). The other two tactic
  goals were host-stub bounds, fixed in code:
  `write_sector` now checks `base + n` (overflowed
  at idx = usize::MAX/512, n = 512) and
  `device_disk` is total — out-of-range idx returns
  an empty disk whose reads fail, matching the real
  storage edge (which constructs a handle for any
  idx) instead of panicking on index. No clause
  weakened or changed; awaiting VM re-check.
