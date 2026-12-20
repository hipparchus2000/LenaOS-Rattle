# desktop-apps — native app window state and actions

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **60/60 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py desktop-apps`):
1 clause, 0 errors/warnings — contract lint only.

Tranche 5 slice 7 (20 Dec 2026). Source:
`kernel/src/common/desktop/apps.rs`, 1,216 lines, md5
`bcfcb233732d02be5548703c93f93dc0`, snapshot
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`;
none added. Deviations D1 alloc→std, D2 crate→host
boundaries, D3 appended in-memory FS/users/process/
scheduler/platform/mm/timer/vesa-bitmap stubs, D4
ensures on `term_max_lines` (32).

Covers Notepad load/save/find/replace, Terminal commands
and completion/history/scroll, Task Manager sort/kill,
User Manager toggle/admin/delete/add, Paint tools/
undo/redo/fill/resize/PPM/PNG, Settings job form.

## Findings pinned, not fixed

- Terminal path resolution does not normalise embedded
  `..` components (`x/../y` stays literal).
- `kill_selected` reports “Killed process N” even when
  PID does not exist; only PID 0/none are guarded here.
- User Manager toggle/admin/delete/add actions contain
  no admin check in this file (boundary may enforce).
- Add-user password is retained after validation failure;
  cleared only after a create attempt.
- Paint undo snapshots the full canvas (up to 10);
  resize clears undo/redo; flood-fill stack grows with
  region; PPM parser accepts up to 2000×2000 and
  trailing bytes.
- `encode_png` indexes `px[y*w+x]` without a length
  check, so a short pixel buffer panics.
- `draw_line_px` is dead code in this file
  (compiler warning).

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 60 checks, strip recipe in header.
