# ota — Signed OTA verify/apply/rollback

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **37/37 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py ota`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/ota/mod.rs`, 627 lines, md5
`e47fe00c74c00c3d3ba13b7e65d38624`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
570 of 596 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Boot-disk streaming FS, SHA-256, ECDSA verdict, heap and flush are host boundaries; packages are built in tests with the boundary digest so parsing/apply logic is exercised end to end.

## Findings pinned, not fixed

- Only four paths are protected: a signed package may
  overwrite e.g. /COOKIES.TXT, /WEBSTOR.TXT, /JOBS.TXT or
  /MANIFEST.TXT. Duplicate entry paths in one package are not
  rejected. Version monotonicity is checked only when state
  is `good` -- a rolled-back/none state with a recorded
  version accepts a downgrade without force, and a malformed
  version in the state file parses as 0.
- Newly-added files get no backup, so rollback leaves them in
  place (state lists only backed-up files). The trust root is
  a plain key file on the boot disk (source states the limit:
  no secure boot, disk writers can replace key or kernel).
  `ota verify` does not check version monotonicity.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 37 checks, strip recipe in header.
