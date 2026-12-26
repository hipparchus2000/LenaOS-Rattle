# fs-vfs — virtual filesystem layer, mount table

**UNVERIFIED — fix of 26 Dec 2026 not compiled or proved
with Rattle (re-proof owed); round-16 proof predates it.**
Differential tests against contract-stripped Rust:
**60/60 passed 26 Dec 2026** (was 24/24, 20 Dec).
Preflight (`tools/preflight/preflight.py fs-vfs`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice E (20 Dec 2026). Source: `kernel/src/common/fs/mod.rs`,
443 lines, md5 `171c66c2f993bfc6eb0f7bfd9a105ddc`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
428 of 443 lines byte-verbatim; deviations D1 alloc/core→std,
D2 crate/spin/lazy_static→host boundaries, D3 appended host block
(recording driver-init stubs), D4 ensures on
`Permissions::to_mode`. Sibling `boot_disk` is a placeholder
module (converted separately as fs-boot-disk).

## Fixed 26 Dec 2026 (mirrored in LenaOS kernel fs/mod.rs)

- `open()` resolves for real: longest mount prefix on a
  path boundary (`/database` no longer opens on `/data`,
  `/` mounted early no longer shadows `/data`), component
  walk through `FileSystem::lookup` (nonexistent =
  NotFound, never a fake handle), `create` only for a
  missing final component, `truncate` of an existing file
  refused NotImplemented (trait has no truncate), flags
  validated, directory write-open refused where driver
  metadata is honest.
- Fds come from a bounded open-file table
  (MAX_OPEN_FILES 1024, fds 3..1027): lowest free slot,
  never wrapped or reused while open, TooManyOpenFiles
  at the cap. `close`/`read`/`write`/`seek` added.
- Mount paths normalised (`/data/` == `/data`, relative
  and `..` refused); unmount refused with open files.

## Findings still pinned

- `init()` is not idempotent (driver inits re-run, pinned)
  and mounts no root filesystem.
- `Permissions::default()` shadows the `Default` trait
  without implementing it; `to_mode` has no setuid/sticky
  bits; `Metadata` timestamps/uid/gid are always 0;
  `FsError::Success` sits in the error enum; the
  `File`/`Directory` traits are defined but unused.
- Directory-write refusal depends on driver
  `read_metadata`: exFAT/FAT32 report every non-root
  inode as Regular, so VFS cannot refuse those there.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 60 checks, strip recipe in header.

## Round 16 (21 Dec 2026, VM proved)

Proved exit 0 (`bazel build //fs-vfs/proved:fs_vfs`,
~/lena-float). Fixes: `Metadata::file` blocks saturating_add;
`open` strip_prefix instead of byte-index slicing (char-
boundary panic domain); NEXT_FD and host driver init counters
wrapping_add. No clause weakened (sole ensures `to_mode ≤
0o777` unchanged). Differential 24/24 against stripped Rust.
Real-bug note for LenaOS merge: fd/init counters overflowed
at u32::MAX (debug panic / release wrap to a duplicate fd).
