# LenaOS buglist + correctness-lint audit — 2026-12-20

Audit only. No edits, no pushes, no prettying. Repos read as text:
`~/workspace/lenaos-bugfix` (LenaOS) and `~/workspace/lenaos-rattle` (Rattle).
Screenshot evidence used: `screenshots/lenaos-2026-12-18-{mahjongg,settings-general,terminal,calendar}.png`,
`screenshots/lenaos-101-{desktop,apps-launcher}.png` in lenaos-bugfix.

## Method / limitation (important)

- Static read/grep + geometry arithmetic + screenshot inspection only.
- **cargo clippy/check, ruff, ESLint, Rattle preflight and tests were NOT run.**
  The first `exec` touching the repos (a `git log/status`) returned an
  execution-risk security notice prohibiting running/building/testing repo
  content or running git/package-manager commands inside it. That overrides
  the "run clippy if feasible" part of the brief until Jeff/parent explicitly
  approves executing repo code. Everything below is therefore *proved by
  reading*, not by a build. Recorded historical lint state is cited as such.
- LenaOS tree was already dirty when first looked at (many modified files
  under `kernel/src/common/...`); line numbers are for the tree as read
  2026-12-20 ~19:07 GMT and may drift under concurrent work.
- Rattle is not a git checkout at `~/workspace/lenaos-rattle` (no `.git`);
  components are `components/<name>/src/lib.rt` + `tests/differential.rs`.

## Verdict table

| # | Screenshot bug | Verdict | One-line reason |
|---|---|---|---|
| 1 | Mahjongg tile codes (6D, RD, 1C…) | **Still present, by design; mapping correct** | No Mahjong glyphs in font; renderer substitutes text labels. Not a codepoint bug. |
| 2 | "WebbOS Terminal" / "WebbOS Browser – …" | **Already fixed** (residual WebbOS elsewhere) | Terminal, `info`, browser title, menu bar, UA all say LenaOS now. |
| 3 | Settings overlap (clock text over Apps/Backup tabs) | **Mostly fixed; residual overflow risk** | Clock moved to x+570 after 6th tab; Access-tab footer + several long lines still unwrapped/unclipped. |
| 4 | Taskbar menu: logout/restart/shutdown | **Still missing (proved)** | No power/session menu in native desktop at all; i18n strings exist, nothing consumes them. Serial-only reboot/shutdown. |
| 5 | Apps as tasks, minimise/restore | **Partly fixed; core limit still present** | Minimise/restore/taskbar work for 3 windows only (Browser/Files/one native App). Each HTML app and each native app replaces the previous one — no per-app task. |
| 6 | File double-click / right-click, desktop vs manager | **Double-click fixed in manager + desktop folders; right-click still missing; associations narrow** | Manager opens folders/.htm/.html/.txt/.md/.log only; desktop has only 3 folder icons, no files; no context menu outside web pages. |
| 7 | Dock terminal/users/paint/calendar | **Terminal/Users/Paint present; Calendar not in dock** | Calendar is only in Apps launcher. All three native dock apps share the single App window (see 5). |

---

## 1. Mahjongg tile codes — still, intentional fallback, mapping correct

- Game emits correct Unicode Mahjong codepoints:
  `system/games/mahjong.html:540-567` — Winds U+1F000.., Dragons U+1F004..,
  Chars U+1F007.., Bams U+1F010.., Dots U+1F019.., Flowers U+1F022..,
  Seasons U+1F026... Deck construction `mahjong.html:516-537` is a standard
  144-tile deck. Flowers/Seasons bypass glyphs with icon+label
  (`mahjong.html:574-608`), which is why ORC etc. look different in the shot.
- Renderer deliberately substitutes codes because the font has no glyph:
  `kernel/src/common/browser/render.rs:2740-2764` — "Mahjong tile codepoints
  (U+1F000..) have no glyph in the 8x8 font and rendered as blank tiles;
  substitute short labels (E/S/W/N winds, RD/GD/WD dragons, 1C..9C chars,
  1B.. bams, 1D.. dots, F/S flowers/seasons)", with a 0.78 font shrink at
  `render.rs:2729-2735` because expanded labels are wider than the single
  glyph layout measured.
- So the screenshot is current behaviour, not a regression and not a wrong
  mapping. Real fix is glyphs (draw tile faces procedurally / add a Mahjong
  glyph set / render suits as pips+characters in the game), not codepoint
  changes. Note layout still measures 1 glyph while render draws 2 chars —
  the 0.78 shrink is a fudge; centred text in a tile can still sit off-centre.
- Rattle parity: same fallback, `components/browser-render/src/lib.rt:2761-2796`
  (approx; `0x1F000 => "E"` at :2785).

## 2. WebbOS terminal/browser names — already fixed

- Terminal banner: `kernel/src/common/desktop/apps.rs:240`
  `"LenaOS Terminal — type 'help'"`; `info` at `apps.rs:427-428`
  `"LenaOS 1.01-beta  x86_64"`; `hostname`/`uname` `apps.rs:459-460`.
  Screenshot's "WebbOS Terminal / WebbOS v0.1.0" is gone.
- Browser window title: `kernel/src/common/desktop/ui.rs:1559-1569` — comment
  records the "WebbOS Browser - <title>" prefix was removed in Beta 1.01;
  title is now page title or localised "Browser". Menu bar `ui.rs:2774-2776`
  draws "LenaOS". Default page title `kernel/src/common/browser/html.rs:1104`
  "LenaOS Browser"; UA `browser/js.rs:3447-3448`, `net/http/mod.rs:180`
  `LenaOS/1.0`.
- Residual user-visible WebbOS (not terminal/browser, still worth a sweep):
  - `hello.html:5,12,14` "Hello from WebbOS" — this is the page the Browser
    dock icon opens by default (`ui.rs:4344-4349` navigates to
    `file:///hello.html`), so it *is* user-visible on first Browser click.
  - `kernel/src/main.rs:634` serial "✓ WebbOS kernel initialized successfully!"
  - `bootloader/src/main.rs:242` bootloader_name "WebbOS Bootloader"
  - `kernel/src/common/testing/mod.rs:123` "WebbOS Test Suite"
  - Do **not** rename: password-hash salt `users/mod.rs:495` (`b"WebbOS"`,
    changing it invalidates every stored password), ICMP payload
    `net/ip.rs:369`, crate name `webbos-shared`, `webbos.img`. Those are
    compatibility identifiers, not branding.
- Rattle drift: terminal banner matches (`desktop-apps/src/lib.rt:250`) but
  `info` says `"LenaOS 1.0-beta"` (`lib.rt:438`) vs LenaOS `1.01-beta` —
  small parity drift, exactly the kind GUID-linking should catch.

## 3. Settings overlap — screenshot cause fixed, class of bug still present

Screenshot: clock-status text drawn across the Apps/Backup tab buttons.
Current code: six tabs at `ui.rs:2246-2251` (Jobs/General/Bluetooth/Apps/
Backup/Access), button geometry `ui.rs:2559-2564` (x+12+idx*90, 80 wide →
last tab ends x+542), clock text at `ui.rs:2252` x+570, y+44.
`clock_status()` (`kernel/src/common/scheduler.rs:448-459`) is
`clock YYYY-MM-DD HH:MM (trusted|untrusted)` (~32 chars) or
`clock not set (no RTC/NTP) - jobs wait` (~37 chars). At AA advance
(~5–6 px/char at scale 1, `drivers/vesa/mod.rs:1299-1317`) that ends around
x+740–790 in a 760-wide window (`apps.rs:1081-1082` APP_W=760, APP_H=560):
fits or just overflows the right edge depending on trusted/untrusted — no
longer over the tabs, but still unmeasured, unwrapped and unclipped.
`draw_text_prop` has no window clip, so any overflow paints over the desktop.

Same pattern elsewhere in Settings (all fixed-offset, no wrap/clip):
- Access tab footer `ui.rs:2548-2549`: one ~180-char unwrapped line at
  x+12 — guaranteed to run past the 760 window edge.
- General tab: 14 rows from y+74 step 26 (`ui.rs:2355-2370`), then 5 info
  lines from ry+10 step 18 (`ui.rs:2402-2423`), status at y+h-24
  (`ui.rs:2552-2553`). Arithmetic: rows end y+436, info ends ~y+520,
  status y+536 — fits at APP_H=560 with ~16 px to spare; any added row
  (Dock labels was the 14th) pushes info into the status line. Locale
  picker (`ui.rs:2371-2398`, geometry `ui.rs:2583-2591`) correctly paints
  over rows and suppresses info lines.
- Jobs tab header/job lines/edit help `ui.rs:2260-2329` and Bluetooth/Apps/
  Backup lines are long single strings truncated by char count (94) in some
  places, not at all in others; char-count truncation ≠ pixel width in a
  proportional font, so overlap/overflow is locale-dependent (longer
  translations make every one of these worse; tab labels themselves are
  localised into fixed 80 px buttons).
- Maximised/small screens: content is fixed-offset from window origin
  (`win_rect` `ui.rs:827-849`); at 640×480 the 760×560 app window exceeds
  the screen and maximised height (sh-112) is less than the fixed content
  height, so rows/info/status overlap. Default 1280×800/1920×1080 is fine.

Rattle parity: identical geometry, `desktop-ui/src/lib.rt:2286-2292`
(clock at x+570).

## 4. Taskbar menu logout/restart/shutdown — still missing, proved

- Native desktop (`ui.rs`) contains no logout/restart/shutdown/power menu:
  grep of `kernel/src/common/desktop/ui.rs` for logout/restart/shutdown/
  power finds nothing. Menu bar draw `ui.rs:2770-2837` is LenaOS label +
  taskbar buttons + date/clock + listen switch; click handling
  `ui.rs:4172-4226` handles listen switch, launcher, taskbar buttons —
  clicking "LenaOS" itself does nothing.
- The strings exist and are translated but unused:
  `kernel/src/common/platform/i18n_table.rs:7` shutdown, `:8` restart,
  `:67` logout; zero callers of `msg("shutdown"|"restart"|"logout")` in the
  kernel. Rattle catalogue mirrors this (`locale-catalogue/src/catalogue_table.rs:22,23,82`).
- Only routes today: serial console `reboot`/`shutdown`
  (`kernel/src/main.rs:3379-3383`, `3409-3413`, both sync via
  `fs::boot_disk::sync_linux()` then `cpu::reboot()/shutdown()`), and the
  legacy HTML DesktopManager logout (`desktop/mod.rs:411-419`, wrapper
  `:488-491`) which nothing in the native UI calls — and which itself does
  not call `users::logout` (Rattle pins this:
  `components/desktop/README.md:37-38`; also `generate_html` at
  `desktop/mod.rs:499-500` has no caller outside the module — dead path).
- Consequence: a GUI user cannot log out, restart or shut down cleanly;
  power-off is a hard cut, skipping the `sync_linux()` flush the serial
  path does. This is the clearest "still a bug" in the list.
- Fix shape (for parent, not done here): LenaOS-label menu (or power button
  in menu bar) → Log out / Restart / Shut down using existing i18n keys;
  restart/shutdown must reuse the serial path's sync-then-cpu sequence;
  logout must drop the users session (`users::logout(session_id)`,
  `users/mod.rs:532-534`) and return to login screen, not just clear
  DesktopManager state. Confirm dialog for restart/shutdown.

## 5. Apps as tasks, minimise/restore — mechanism fixed, per-app tasks still absent

What works now (Beta 1.01 slice 2):
- Window controls close/minimise/maximise on every window
  `ui.rs:1410-1450`; minimise `ui.rs:1452-1458`; maximised = work area
  `ui.rs:827-849`; minimised windows hidden but open `ui.rs:1079-1097`.
- Taskbar buttons in menu bar, one per open window incl. minimised,
  shared draw/click geometry `ui.rs:2754-2768`, draw `ui.rs:2812-2837`,
  click restore-or-minimise `ui.rs:4214-4226`. Dock click raise/minimise
  for the running app `ui.rs:4300-4335`; Alt-Tab cycles incl. minimised
  `ui.rs:4723-4743`; `raise()` restores `ui.rs:3835-3838`.

The limit: there are only three windows, ever.
- `enum WinId { Browser, FileManager, App }`, `ALL: [WinId; 3]`,
  minimised/maximised arrays `[bool; 3]` — `ui.rs:293-309`, `ui.rs:420-426`.
- Native apps share the one App window: `open_app_window`
  (`ui.rs:772-785`) unconditionally replaces `self.app_window` with a fresh
  `AppWindow::new(kind)` — opening Terminal while Notepad is open destroys
  Notepad state (the unsaved-changes guard at `ui.rs:1491-1505` only
  protects close, not replacement). `apps.rs:91-92` states it plainly:
  "Only one app window is open at a time". Rattle pins the same:
  `components/desktop-ui/README.md:16-23` ("one app window only… Notepad
  reopened: the note is gone").
- HTML apps/games share the one Browser window: `launch_item`
  (`ui.rs:3179-3193`) navigates the single browser to the app URL;
  App Store likewise `ui.rs:4356-4365`. So Calendar + Writer + Mahjong
  cannot coexist; taskbar shows one button titled by current page
  (`win_title` `ui.rs:860-875`), and minimising "Calendar" minimises
  whatever the browser currently shows.
- Taskbar geometry is unbounded (`x=92`, +148/button, `ui.rs:2758-2767`):
  fine for 3 buttons (ends x+528), but a per-app taskbar needs width
  capping/truncation before it collides with date/listen/clock on the right.

So: minimise/restore is fixed; "apps as tasks" is not — it needs a window
list keyed by app instance (native AppWindow per kind at minimum; browser
app pages as separate windows or at least retained page state per app).

## 6. File double-click / right-click, desktop vs manager

File Manager (double-click fixed):
- Single click selects (incl. ".."), `ui.rs:3973-3980`; double-click opens
  via `handle_fm_double_click` `ui.rs:3983-3991` → `fm_open_row`
  `ui.rs:1800-1835`: folder navigates, `.htm/.html` → Browser,
  `.txt/.md/.log` → Notepad, **everything else: "no viewer for this type
  yet"** (`ui.rs:1833`) — including .png (snips in /PICTURES!), .pdf,
  office docs, .ics, audio, despite Photos/Writer/etc. existing as HTML
  apps. Enter/Right keyboard open `ui.rs:5473-5476` shares the same path.
- Note `.htm` opened from manager becomes an "app page" only if path
  contains /APPS/ or /GAMES/ (`browser_app_page` `ui.rs:881-886`);
  a user .htm elsewhere correctly keeps the address bar.

Desktop:
- Only three folder icons exist (Documents/Downloads/Pictures),
  `setup_desktop_icons` `ui.rs:999-1043`; there are no desktop files.
  Single click selects (`ui.rs:4383-4391`), double-click opens File
  Manager at the folder (`ui.rs:5706-5726`), guarded so a covered icon
  doesn't steal clicks. That part is consistent with the manager.
- Folder-model/Resources programme (installed PWA = folder etc.) is not
  reflected on the desktop yet — desktop icons are hard-coded, not read
  from a Desktop folder.

Right-click (still missing):
- No context menu anywhere in native desktop/File Manager: right/middle
  press is forwarded only to web-page content (`handle_mouse_button_press`
  `ui.rs:5663-5671`, release fires DOM `contextmenu` `ui.rs:5631-5658`).
  Right-click on desktop, dock, taskbar, or a file row does nothing.
  So no Open/Rename/Delete/Properties/Resources on files, no desktop menu.

## 7. Dock terminal/users/paint/calendar

- Dock definition `ui.rs:942-956` (12 icons): Browser, Files, Notepad,
  **Terminal, Tasks, Users, Paint**, Settings, App Store, Apps, Games,
  Snip. Terminal/Users/Paint are present with procedural glyphs
  (`draw_dock_icon` label→glyph map `ui.rs:2975-2988`: Terminal 3, Users 5,
  Paint 6) and launch via AppKind mapping `apps.rs:41-51`.
- **Calendar is not in the dock** — it is in the Apps launcher only
  (`LAUNCHER_APPS` `ui.rs:260`, `file:///APPS/calendar.html`), as the
  1.01 apps-launcher screenshot shows. If the buglist expects Calendar in
  the dock, that is still unmet; if launcher-only is intended, it's a
  design call to confirm. Dock width arithmetic if added: 13 icons × 64 +
  16 = 848 px (`layout_dock_icons` `ui.rs:988-997`) — fits 1280, tight at
  1024, overflows 800-wide screens (no shrink/scroll logic).
- Caveat from §5: Terminal/Users/Paint dock clicks replace each other in
  the single App window; running-dot logic `dock_window` `ui.rs:3100-3118`
  can only mark the currently-open kind.

---

## Correctness lint / static audit

### Recorded state (not re-run — see limitation)
- Lint policy is correctness-only by design: `Cargo.toml` workspace lints —
  clippy `correctness = deny`, `suspicious = warn`, style/complexity/perf
  allowed, `dead_code = allow` (register maps/driver surface).
- `docs/QUALITY.md:221-227` records clippy kernel 903→0, bootloader 14→0,
  ruff 16→0, ESLint 34→0, cargo audit **not installed, not run**. That is a
  14-Dec-era result; the tree has changed a lot since (Beta 1.01, isolation,
  folder model), so "clippy clean" is **unverified for current code**.
- `profile.dev` sets `overflow-checks = false`, `debug-assertions = false`
  (root `Cargo.toml`); release likewise wraps arithmetic silently. In a
  kernel parsing untrusted files/network, silent wrap is a correctness/
  security choice to be aware of, not a style issue.

### Static counts (grep, this audit)
LenaOS `kernel+bootloader+shared` (178 .rs files):
TODO/FIXME/XXX/HACK 23 (most are TODO.TXT filename / test strings; real ones:
`process/scheduler.rs:119,158,219,287` context-switch/sleep-queue,
`drivers/storage/ahci.rs:114,138,146`, `fs/mod.rs:362`, `syscall/mod.rs:351`,
`users/mod.rs:501` get_current_time placeholder, `browser/mod.rs:4584`
anchor-scroll TODO); `todo!`/`unimplemented!` 0; `panic!` 3;
`.unwrap()` 302; `.expect(` 144; `allow(dead_code)` 18;
`allow(clippy::…)` 59 (render.rs 19, layout.rs 13); `unsafe` 553
(vendor/f64-bsp 146 of those).
Rattle `components+tools+userspace` (246 .rs/.rt): TODO-class 21,
`todo!`/`unimplemented!` 0, `panic!` 10 (mostly differential tests),
`.unwrap()` 4120 (**inflated by differential tests** — not comparable),
`.expect(` 155, `allow(clippy::…)` 59 (mirrors LenaOS).

Isolation/folder/permissions specifically — clean by grep:
- LenaOS `process/isolation.rs` (3139 lines) + `process/folder_model.rs`
  (1178) + `platform/permissions.rs` (2322): TODO 0, panic! 0, expect 0.
  `.unwrap()` 32, of which all but two are in tests; the two are
  constant manifests `folder_model.rs:695,708` (`Name::from_str("Settings")`
  / `"Paint"`) — provably safe. `unsafe` 12, all in isolation.rs CR3/CR3-
  load/invlpg/VT-d (`isolation.rs:1322-1354,1457,1478,2067,2096,2491`) —
  expected kernel mechanism, each is a named unsafe fn.
- Rattle `app-isolation`/`folder-model`/`permissions` lib.rt: TODO 0,
  panic! 0, expect 0, unwrap 26 (permissions 24 — check on next preflight
  run whether those are test-host stubs), unsafe 11.
- Desktop ui/apps/render unwrap sites are all guarded
  (`ui.rs:2717` effective_top==App, `:4736` non-empty check, `:5301-5323`
  dock_focus just set / is_some guard).

### Dead / unreachable (correctness-adjacent, not prettying)
- Legacy HTML DesktopManager (`desktop/mod.rs`, 1530 lines): `generate_html`
  no external caller, `logout` no native caller, its window/taskbar HTML
  never drawn (native `ui.rs` is the desktop). It still owns login state
  via `desktop::login` (`login_screen.rs:556`), so it can't just be deleted
  without moving that — but its app-menu/logout HTML is dead weight that
  also still advertises `admin`/`admin` (`desktop/mod.rs:639`).
- `embedded_icons.rs` (4664 lines, 9× `allow(dead_code)`): only folder icon
  used (`ui.rs:3416-3418`); rest is embedded-but-unused icon data in kernel.
- i18n shutdown/restart/logout strings (§4) and `acpi_shutdown`
  (`platform/mod.rs:886,916`, no caller found) — capability present, unwired.

## Vulnerabilities / security findings (verified still in LenaOS code)

Ranked; first three are pinned in Rattle READMEs and re-verified here in
LenaOS source, i.e. known-but-unfixed, not new discoveries:

1. **Permissions: `file.read:` grant can read protected system paths.**
   `check_file_read` (`platform/permissions.rs:1466-1508`) has no
   `is_protected_path` check before `picker_grant` (:1494,:1503), while
   write (:1512) and delete (:1543) both check first. A grant of e.g.
   `file.read:/APPKEY.TXT` (settable via serial grant/import) reads the
   key that HMACs the grant file. (`components/permissions/README.md:22-30`.)
2. **Users: `replace_all_with_admin` has no authorisation check.**
   `users/mod.rs:600-622` — any caller context replaces all accounts with a
   sole admin; only caller today is first-boot setup (`setup/mod.rs:726`),
   but the pub fn itself checks neither session nor admin, unlike
   create/delete/set_admin/change_password (`users/mod.rs:545-598`) which
   do. Defence-in-depth: gate it like the others / setup-only token.
   (`components/users/README.md:20-28`.)
3. **Password storage:** one fast SHA-256 of password + fixed salt "WebbOS",
   no per-user salt/KDF (`users/mod.rs:490-497`); `list_users`/`current_user`
   return full `User` incl. hash with no session check
   (`users/mod.rs:537-553`); min password length 4 (`users/mod.rs:606-608`);
   no login lockout/rate-limit found; well-known defaults exist until
   first-boot setup replaces them (`setup/mod.rs:13`, `desktop/mod.rs:639`
   even prints them). FAT has no ACLs, so USERS.TXT readability = offline
   cracking at SHA-256 speed. (`components/users/README.md:28-36`.)
4. **Session grant shadows persisted deny:** `grant_mode` consults session
   grants first (`permissions.rs:1043-1060`); `set_grant` with Deny/Always
   writes only the persisted list and does not clear a session WhileUsing
   grant (`permissions.rs:1062-1092`; `remove_grant` :1094-1105 does clear
   both). Denying an app in Settings may not take effect until reboot.
   (`components/permissions/README.md:30-36`.)
5. **No GUI logout/shutdown** (§4) is also a security/robustness issue:
   shared-machine session can't be ended from the GUI; hard power-off
   skips filesystem sync.
6. **Single-window app replacement** (§5) is a data-loss bug: opening any
   native app discards the previous app's unsaved state without the
   Notepad confirm dialog; same for HTML apps in the browser window.
7. Dependencies: tiny surface (spin, bitflags, bit_field, volatile,
   linked_list_allocator, lazy_static; bootloader uefi/uefi-raw) — good.
   But `cargo audit` has never been run (QUALITY.md), and versions in
   `kernel/Cargo.toml` are old-ish pins (spin 0.9, lazy_static 1.4,
   volatile 0.6). No audit result claimed here.
8. Test-CA feature is properly fenced (off by default, release+test-ca is a
   compile error per `kernel/Cargo.toml` comment + build.rs) — verified by
   reading the manifest only, not by building.

## Ranked fix list (correctness first, no prettying)

1. **Power/session menu** (§4): LenaOS menu → Log out / Restart / Shut down,
   reusing i18n keys + serial sync path + real `users::logout`. Small,
   user-visible, closes a data-loss path.
2. **Permissions protected-read check** (Vuln 1): add `is_protected_path`
   guard at top of `check_file_read`, mirror write/delete; add differential
   pin flip in Rattle permissions. One-line class fix.
3. **Gate `replace_all_with_admin`** (Vuln 2) + stop returning password
   hashes from `list_users`/`current_user` (Vuln 3, API-shape change —
   check User Manager/serial callers). KDF/per-user salt is a bigger,
   format-changing job; schedule separately, don't bundle.
4. **Session-vs-persisted grant precedence** (Vuln 4): `set_grant`
   Deny/Always should clear session grant for same cap (as `remove_grant`
   does).
5. **Per-app windows/tasks** (§5): at minimum retain one AppWindow per
   native kind (state preserved, taskbar button per open kind); then
   HTML app pages as retained windows. Until then, at least route
   app-replacement through the unsaved-changes guard so Notepad state
   isn't silently destroyed.
6. **File associations + right-click menu** (§6): open .png/.jpg in Photos,
   .pdf in viewer/Writer, office docs in office apps, .ics in Calendar;
   context menu on file rows/desktop (Open, Resources, Rename, Delete).
   Desktop icons from a real Desktop folder rather than hard-coded three.
7. **Settings text measurement** (§3): measure with `prop_text_width` and
   truncate/wrap to window width (clock line, Access footer, job lines);
   same for localised tab labels in 80 px buttons. Add a row-count guard
   so General info/status can't collide when rows are added.
8. **Mahjong glyphs** (§1): procedural tile faces or glyph set; remove
   render-time label expansion (and its layout/render width mismatch).
   Cosmetic but screenshot-visible; do after 1–7.
9. **Calendar in dock?** (§7): decision needed; if yes, add dock
   shrink/scroll for narrow screens at the same time.
10. **WebbOS sweep** (§2): hello.html, serial banner, bootloader name,
    test-suite banner. Explicitly keep salt/ICMP/crate/image names.
11. **Re-run lint properly** (needs execution approval): clippy kernel +
    bootloader per `docs/QUALITY.md:11`, ruff, ESLint-correctness,
    `cargo audit` (install first), Rattle preflight all components.
    Current "0 diagnostics" claim is stale.
12. **Dead-path removal** (only where it misleads): legacy DesktopManager
    HTML/logout, unused embedded icons, unwired `acpi_shutdown` (or wire
    it into fix 1). No formatting/style churn.

## Rattle parity summary

Desktop-ui/desktop-apps/browser-render/permissions/locale-catalogue mirror
LenaOS behaviour including the bugs above (3-window model
`desktop-ui/src/lib.rt:349`, Settings clock x+570 `:2292`, mahjong fallback,
dock without Calendar `:985-988` + launcher Calendar `:298`, fm associations
`:1852,1864`, unused power strings). Known drift: terminal `info` version
1.0-beta vs 1.01-beta. Any fix above must land on both sides per the
standing LenaOS/Rattle lockstep rule, with preflight run after changes —
which, like clippy, was not run in this audit (execution-risk block).
