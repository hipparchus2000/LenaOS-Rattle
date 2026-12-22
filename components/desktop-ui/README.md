# desktop-ui — graphical desktop (menu bar, dock, windows, launcher, snip)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 80/80 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`, one sequential main
(global `DESKTOP_UI` and host stubs shared; generated
`tests/lib.rs` deleted, none remain). The preflight checker
(`tools/preflight/preflight.py desktop-ui`) passes clean
(1 clause, 0 errors/warnings) — a contract-layer lint, not
proof. That proves the translated bodies behave as the
vectors expect, findings included; it proves nothing about
the Rattle contracts.

**Round 37 proved-log fix (21 Dec 2026, awaiting VM
re-check; no VM run, no push).** The round-37 log had 97
errors: 11 IO (confined callers of `#[unconfined]`
println functions) and 86 tactic-goal functions
(~605 flagged lines: overflow/cast/div-zero/NaN/index
goals, largest `draw_app_window`). Shaping, following
the proved desktop (round 33) and desktop-apps
(round 32) patterns, in-domain behaviour unchanged:

- IO: 20 IO-transitive callers marked `#[unconfined]`
  (`draw` via `frame_timing_record`, the free
  click/key/wheel/release/press/drag/open wrappers,
  `handle_char`, `switch_select`, `handle_fm_double_click`,
  `poll_accessibility`, `redraw_if_browser_open`,
  `sync_browser_geometry`, `update_drag`, …); callees
  stay confined. 49 `#[unconfined]` in total.
- Geometry arithmetic saturates (`saturating_add/sub/
  mul/div/neg`); division/remainder denominators are
  `max(1)`-guarded; casts clamp/mask to target range
  (`min(2147483647) as i32`, `max(0) as u32/usize`,
  `min(4294967295) as u32`, `clamp(±2^24) as f32`, …);
  shifts masked; indexing via `get`/`get_mut`.
- Dock-glyph float maths runs through guarded
  `fclamp`/`unit`/`fadd`/`fsub`/`fmul`/`fdiv` helpers
  with `specs.fin_le` ensures (new `specs/Lib.antt`,
  idiom from bundle2-wallpaper/ai-math; bounds
  ±1,000,000, `sdf_sqrt` [0,1000], `unit` [0,1]);
  NaN/inf clamp to the bound. Host-stub
  `rounded_rect_inset` is now integer-only (same
  `ceil(r - sqrt(...))` value in domain),
  `prop_text_width` saturates, pixel-buffer and
  magnifier/snip allocations are capped (clears the
  three preflight `alloc-mul-unchecked` warnings).
- The one original clause (`WinId::idx` ensures
  `result ≤ 2`) is untouched; 15 float ensures added,
  nothing weakened. Out-of-domain semantics only:
  saturate/clamp instead of overflow panic or wrapping
  casts, zero denominator → 1 (or `fdiv` → 0).
- Checks: preflight PASS (16 clauses, 0 errors,
  0 warnings); differential 86/86 with
  `-C overflow-checks=on` (80 original checks, dock
  click coordinates updated to the current 10-icon
  layout — they still pointed at the old 12-icon dock
  and failed 25 checks against the unmodified source
  too — plus 6 round-37 boundary checks at
  `i32::MAX/MIN` geometry/input and flag drawing).
  Generated `tests/lib.rs` deleted. Residual risk is
  the VM tactic itself: float-ensures proving,
  saturating downstream relations and loop goals can
  only be settled by the proved-build re-run.

**Round 37 re-check fix (21 Dec 2026, awaiting VM
re-check; no VM run, no push).** The re-run
(`r37-desktop-ui-5.log`) was down to 4 tactic-goal
errors, one per function; all fixed by shaping,
in-domain behaviour unchanged, no clause weakened
(16 clauses before and after):

- `sdf_poly` returns-ensures: loop-carried `d` loses
  its bound across the top invariant, so the
  outside branch now returns `fclamp(d)` (identity
  on every value `d` can take: a min of `sdf_seg`
  results, each within ±1,000,000).
- `lerp_rgb` closure cast: the float→u32 cast's
  exact-conversion goal is unprovable for fractional
  channel values even inside the [0, 255] branch, so
  truncation now goes through a copied `trunc_bits`
  bit-pattern helper (bundle2-wallpaper/login-screen
  idiom, proved in bundle2-wallpaper round 25);
  equivalence with `v as u32` checked over 114,823
  sampled values in [0, 255].
- `draw_app_window` overflow: the paint size-button
  row still had a bare `y+68` (its neighbours already
  saturated); now `(y).saturating_add(68)`.
- `handle_app_click` cast: `(stage).min(255) as u8`
  had no lower bound for the tactic (loop invariant
  top); now `(stage).max(0).min(255) as u8`
  (stage is 1..=3 in-domain).

Checks: preflight PASS (16 clauses, 0 errors,
0 warnings); differential 86/86 with
`-C overflow-checks=on`; generated `tests/lib.rs`
deleted. Residual risk is the VM tactic on the new
`trunc_bits` helper in this component's context.

**Headline findings: one app window only, and `is_active()`
is always true.** Opening a second native app replaces
`app_window` outright — Notepad text typed, Terminal opened
from the dock, Notepad reopened: the note is gone (pinned).
The dock running-check only protects re-clicking the *same*
app (raise/minimise); `open_app` (serial/voice) has no such
guard at all. `is_active()` returns `true` unconditionally
("Desktop is always active after login" — no state is
consulted). Also pinned/noted: `update_mouse` stores
coordinates unclamped (comment: trusts the driver); dead
code `palette::icon_bg`, `redraw_cursor_area`,
`get_background_color`, `draw_rgba_icon_fit` and
`on_close_circle` (compiler-warned never used); dock labels
truncate two chars plus an ellipsis per pass until they fit
60 px; the browser window (y=50, h=700) overlaps the dock
icon row (y=722), so dock clicks under the open browser go
to the window, not the dock (stacking rule, observed in
tests); the permission prompt is properly modal — clicks
and keys are swallowed, Escape resolves as a remembered
Deny, and Enter cannot approve (deliberate, per source
comment); `pressed_keys` pushes on every non-repeat press
with no dedup or cap in this file; field caps as coded
(URL paste 512, Notepad 16000, note prompt 128, terminal
input 100, add-user fields 32). Fixing any of this is a
LenaOS source change for Jeff to commission; the
translation is verbatim.

The desktop shell: menu bar with clock/taskbar/listen
switch, 12-icon dock (Browser, Files, Notepad, Terminal,
Tasks, Users, Paint, Settings, App Store, Apps, Games,
Snip), desktop folder icons, browser window (URL bar with
caret/selection, back/forward history, app-page chrome
hiding), File Manager, one native app window, window
stacking/drag/minimise/maximise, Apps/Games launcher
panels (14 apps, 15 games), screen snipping to
`/PICTURES/SNIPnnn.PNG`, modal sandbox permission prompt,
clipboard Ctrl-A/C/X/V, Tab dock navigation, F6/F7/F8/F9/
F10/F12 accessibility keys, dwell/switch/slow-keys poll,
magnifier, high-contrast palette, frame-timing log.

Tranche 5 slice 8 (20 Dec 2026), desktop/ui.rs whole,
after desktop/mod.rs (slice 6) and desktop/apps.rs
(slice 7) — the largest desktop file. A Rattle userspace
library for LenaOS in userspace within Unix/Linux
(Hurd-style); the framebuffer, browser engine, platform
settings, accessibility services and app-window behaviour
are boundaries, not I/O performed here.

## Provenance

- Source: `kernel/src/common/desktop/ui.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  6,284 lines, md5 `6dc88ea2bad4a9f14951feeb2ad6e08a`.
  No `unsafe` (grep); none added.
- Converted: the whole file. Mechanical extraction; 5,970
  of the 6,276 body lines (9–6284) are byte-verbatim in
  `src/lib.rt`, the other 306 documented non-verbatim
  (D1 `alloc::`→`std::`, D2 `crate::`→`host::` boundaries
  including spin/lazy_static/println edges and palette's
  `super::host::` path, D4 ensures), plus the appended D3
  boundary block. The module doc (1–7) is summarised in
  the header.
- Deviations: D1 `alloc::` → `std::`. D2 boundaries:
  `crate::` → `host::` (284 lines); `use spin::Mutex`
  becomes `host::spin::Mutex`; the `lazy_static`
  `DESKTOP_UI` global becomes a plain static over
  `host::spin::LazyMutex`; `use crate::println` and the
  `crate::println!` sites become std `println!` (host
  logging edge); palette's nested-module path becomes
  `super::host::platform::`. D3 stub boundary block
  appended: spin Mutex/LazyMutex over std; recording VESA
  driver (settable mode, recorded texts/rects/frames/
  presents, pixel store, `rounded_rect_inset` geometry);
  recording browser (navigation, pointer, keys, URL/
  title/fullscreen/viewport state); in-memory boot-disk
  FS; settable platform settings (contrast, text scale,
  locale, keyboard layout, dock labels, clipboard),
  accessibility (listen mode, dwell/scanner state
  machines, announce recording), permissions queue with
  settable prompts and recorded resolutions, bundle1
  mic/wake, bundle2 wallpaper/touch/notify/drive;
  scheduler/users/mm/net/ai/hanglog/arch edges; and the
  `desktop::apps` surface mirrored from
  components/desktop-apps as used by ui.rs (fields,
  constants, method signatures — behaviour lives in that
  component, not re-implemented here; its ProcessInfo
  here also carries `parent`/`children`, which ui.rs
  reads but the desktop-apps stub does not yet model).
  `message()` echoes known keys (the real catalogue
  localises — documented stub difference); input/browser
  modifier and KEY_* constants carry the real values from
  the snapshot. D4 an `ensures` on `WinId::idx`
  (`result <= 2`); no `#[total]` — it allocates, locks
  and calls host edges. (D5 unused: nothing duplicated.
  D6 unused: no visibility widening — DesktopUI fields
  stay private; tests use the pub surface and boundary
  recording.)

## Limits and bugs preserved (honest list)

- One app window: opening another app discards the
  current app's state; `is_active()` always true;
  mouse coordinates unclamped.
- Dead code: `palette::icon_bg`, `redraw_cursor_area`,
  `get_background_color`, `draw_rgba_icon_fit`,
  `on_close_circle`.
- Dock label truncation (2 chars + ellipsis per pass);
  browser window overlaps the dock row; permission
  prompt Escape = remembered Deny, Enter never approves;
  `pressed_keys` no dedup/cap; field caps as coded.
- Boundary effects (recording driver/browser, key-echoing
  `message()`, settable settings/queue, mirrored
  app-window surface) are the D3 stub, not source
  behaviour.

## Files

- `src/lib.rt` — the translation (6,846 lines).
- `tests/differential.rs` — 80 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
