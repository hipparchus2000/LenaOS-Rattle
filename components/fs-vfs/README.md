# fs-vfs — virtual filesystem layer, mount table

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **24/24 passed 20 Dec 2026**.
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

## Findings pinned, not fixed

- **`open()` is a stub**: it prefix-matches the mount table with
  no path-boundary check (`/database` opens on the `/data`
  mount, pinned) and no longest-prefix rule (first mount wins,
  so `/` mounted early shadows `/data`), ignores `OpenFlags`,
  never checks the file exists (the TODO in source), allocates
  an fd, and there is no open-file table and no close/read/write
  API in this file at all. Fds are monotonic, never reused.
- Mount paths are unnormalised: `/data` and `/data/` are distinct
  mount points (pinned), relative mount paths are accepted, and
  duplicate detection is exact-string only.
- `unmount` has no busy check; unmounting `/` is allowed
  (pinned). `print_stats` holds the mount lock across
  `fs.name()`/`fs.root()` calls.
- `init()` is not idempotent (driver inits re-run, pinned) and
  mounts no root filesystem.
- `Permissions::default()` shadows the `Default` trait without
  implementing it; `to_mode` has no setuid/sticky bits;
  `Metadata` timestamps/uid/gid are always 0; `FsError::Success`
  sits in the error enum; the `File`/`Directory` traits are
  defined but unused in this file.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 24 checks, strip recipe in header.

## Round 16 (21 Dec 2026, VM proved)

Proved exit 0 (`bazel build //fs-vfs/proved:fs_vfs`,
~/lena-float). Fixes: `Metadata::file` blocks saturating_add;
`open` strip_prefix instead of byte-index slicing (char-
boundary panic domain); NEXT_FD and host driver init counters
wrapping_add. No clause weakened (sole ensures `to_mode ≤
0o777` unchanged). Differential 24/24 against stripped Rust.
Real-bug note for LenaOS merge: fd/init counters overflowed
at u32::MAX (debug panic / release wrap to a duplicate fd).
