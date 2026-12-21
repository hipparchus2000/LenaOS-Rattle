# desktop-apps — native app window state and actions

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Local prep only (no VM/SSH/push in round 32).
Differential tests against contract-stripped Rust:
**167/167 passed 21 Dec 2026** (overflow-checks on;
was 60/60 on 20 Dec). LenaOS host regression:
`tests/rattle_round32_desktop_apps_host_test.rs`
**55/55** against the real `apps.rs`.
Preflight (`tools/preflight/preflight.py desktop-apps`):
1 clause, 0 errors, **0 warnings** — contract lint only.

Tranche 5 slice 7 (20 Dec 2026). Source:
`kernel/src/common/desktop/apps.rs`, GUID
`1c320f30-f841-5243-9f73-eec8336ca468` preserved both
sides. No `unsafe`; none added. Deviations D1 alloc→std,
D2 crate→host boundaries, D3 appended in-memory
FS/users/process/scheduler/platform/mm/timer/vesa-bitmap
stubs, D4 ensures on `term_max_lines` (32).

Covers Notepad load/save/find/replace, Terminal commands
and completion/history/scroll, Task Manager sort/kill,
User Manager toggle/admin/delete/add, Paint tools/
undo/redo/fill/resize/PPM/PNG, Settings job form.

## Round 32 proof-prep (21 Dec 2026, proved 76/124)

All bugs verified pre-fix in stripped Rust with
overflow-checks on, fixed identically in `src/lib.rt`
and LenaOS `apps.rs`:

- `term_resolve` normalises `.`/`..`/empty components
  (embedded `x/../y` stayed literal, so cd/cat/rm acted
  on a path the FS/write guard canonicalise differently).
- `kill_selected` refuses absent PIDs instead of
  reporting "Killed process N".
- Add-user password counted in chars (was bytes) and
  always cleared on validation failure (was retained).
- Stale user/job selections report "no longer exists"
  instead of silent no-op.
- History/scroll deltas saturating (extreme delta
  overflowed); history cap drains to 50 from any size;
  scrollbar geometry and `owned_bytes` saturating.
- Paint: brush clamped to UI range 0..=31 (`i32::MAX`
  overflowed `dx*dx`); line/ellipse endpoints clamped to
  [-4096,4096] with i64 counted loops (≤8192/≤32768
  steps; i32 extremes overflowed subtraction);
  fill/eyedropper/resize/`paint_set` checked-index
  (short pixel buffer panicked, now pads/no-ops);
  stamp text saturating + stops at right edge (long
  text overflowed `cx`); undo cap drains to 10 and
  size-mismatch undo/redo reports instead of silence.
- `save_paint` caps dims at 4096 and pads the raster
  white to match its PPM header; `encode_png` refuses
  zero/oversized dims (>16384 or >16,777,216 px, empty
  Vec) and pads short buffers (was index panic +
  `h*(1+w*3)` overflow); `parse_ppm` checked end offset.
- `load_paint` actually reuses the canvas buffer, as
  `parse_ppm`'s heap design requires (was a fresh Vec);
  failed load restores the canvas.
- Dead `draw_line_px` removed both sides.
- Host users stub now mirrors LenaOS
  `session_can_administer` (no-session/admin allowed,
  logged-in normal user refused) — the admin check was
  verified to live at that boundary, not missing.

Differential additions use Jeff's method: limit-1/
limit/limit+1, ~3 seeded-random in-range, 2 above,
2 below, type extremes (i32/isize/usize min/max) and
midpoints, across resolve/history/scroll/password/
brush/line/ellipse/fill/PNG/PPM/stamp domains.

## Findings still pinned, not fixed

- Terminal rm/cp/mv/mkdir guard only destination/source
  as coded; no confirmation/recursive semantics.
- Paint undo snapshots the full canvas (up to 10);
  resize clears undo/redo; PPM parser accepts up to
  2000×2000 and trailing bytes.
- `cat` of a huge file pushes every line before the
  300-line scrollback drain (bounded after, not during).

## Remaining proof risks

- `paint_fill` while-loop over a stack: termination
  argument is in-code (recolour before pushing
  neighbours, ≤4 pushes/pixel) but no machine-checked
  variant; stack allocation grows with region.
- Iterator loops over host-boundary collections
  (processes/users/jobs/dir listings, `split_whitespace`,
  `matches().count()`, sort closures) and String
  formatting remain as translated.
- Only 1 contract clause (`term_max_lines ≡ 32`);
  nothing weakened, no false clause found.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 167 checks, strip recipe in header.

## Round 32 attempt2 (proved log: 12 tactic-goal fns)

No clause weakened, no invariants needed: every goal
eliminated by restructure, identical in-range semantics,
mirrored in LenaOS `apps.rs` (host stubs mirror real
users/scheduler id allocation):

- `note_counts`, terminal `history`: `saturating_add(1)`.
- `paint_resize_cycle`: saturating index maths +
  `get_mut` (was overflow + in-bounds goals).
- `paint_brush_at`: circle test widened to i64
  (i32 squares always fit).
- `paint_line`/`paint_shape` ellipse: saturating i64
  interpolation, numerator clamped to ±2^40 before
  plain division by `steps.max(1)`/1000, min/max clamp
  to ±4096 before i32 cast.
- `adler32_png`: `wrapping_add` before `%65521`
  (a,b < 65521 in reality, never wraps).
- `encode_png`: masked casts (`&0xFF`, `&0xFFFF`,
  `&0xFFFF_FFFF`), saturating pixel index.
- `parse_ppm`/`next_token`: `data.get(start..i)`,
  `saturating_sub` reserve shortfall, `p.get(0..2)`.
- Host `create_user`: saturating id (mirrors LenaOS
  `next_user_id`); host `add_job`: checked id with
  "job id space exhausted" (mirrors LenaOS scheduler).

Differential **178/178** (11 new attempt2 checks),
LenaOS host regression **55/55**, preflight 1 clause
0 errors 0 warnings. Remaining risk: tactic may still
flag neighbouring arithmetic it previously passed
(e.g. endpoint subtraction/abs) once these goals clear;
no VM run in this attempt.
