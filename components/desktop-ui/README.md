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
