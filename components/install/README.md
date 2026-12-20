# install — GPT/FAT32/exFAT installer

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **38/38 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py install`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/install/mod.rs`, 745 lines, md5
`6cec722c6e05b63510e9e7b6e0dc96f9`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
678 of 706 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Storage (scripted in-memory disks), boot-disk files, FAT32/exFAT drivers and SHA-256 are host boundaries; GPT/FAT/exFAT bytes written to the scripted disk are inspected directly.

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
- `tests/differential.rs` — 38 checks, strip recipe in header.
