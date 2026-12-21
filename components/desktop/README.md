# desktop — desktop manager, HTML pages, hosted-app content

**UNVERIFIED — not yet proved with Rattle.**
R33 iteration 3 (21 Dec 2026): the proved build's
3 IO errors were the `current_user`/`generate_html`/
`list_apps` wrappers -- the first `DESKTOP_MANAGER`
lock runs `DesktopManager::new`, whose
`register_app` println!s, so the wrappers are now
honestly `#[unconfined]` (the methods they call
stay confined). No behaviour or clause change;
awaiting VM re-check.
Differential tests against contract-stripped Rust:
**87/87 passed 21 Dec 2026** (overflow-checks on;
was 40/40 on 20 Dec, pre-fix run of the new
vectors 43 pass / 44 fail). LenaOS host regression:
`tests/rattle_round33_desktop_host_test.rs`
**98/98** against the real `desktop/mod.rs`
(pre-fix: ~54 failures then a counter-overflow
panic). Preflight (`tools/preflight/preflight.py
desktop`): 1 clause, 0 errors, **0 warnings**
(was 5 counter-overflow warnings) — contract
lint only, not proof.

Tranche 5 slice 6 (20 Dec 2026), after Jeff's explicit
go-ahead to convert `desktop/mod.rs` and run stripped-Rust
tests/preflight. Source:
`kernel/src/common/desktop/mod.rs`, GUID
`835a23e0-b88b-5270-b149-26ca9c423d6e` preserved both
sides. No `unsafe`; none added. Deviations D1
alloc→std, D2 crate/spin/lazy_static→host boundaries,
D3 appended host block (lazy mutex, users
login/logout/current with session recording, ui
open_app recording), D4 ensures on `get_max_z_index`.
Sibling `ui` is a boundary; `apps`/`embedded_icons`
declarations are placeholder modules in this component
(apps converted separately as desktop-apps; embedded
icons are generated data outside the tranche).

## Round 33 proof-prep (21 Dec 2026, proved 80/124)

All bugs verified pre-fix (differential + host
test above), fixed identically in `src/lib.rt`
and LenaOS `desktop/mod.rs`; bodies remain
identical apart from header/host/Drop/unconfined/
ensures deviations:

- **Default credential hints removed** from the
  HTML login page (`admin/admin`, `user/user`).
  Current state checked first: the round 29 users
  slice removed the default accounts (first-boot
  setup), but this page still printed the hints —
  wrong and a credential disclosure. Hint CSS and
  the WebbOS-era subtitle went with it.
- **Desktop HTML escaped** (`escape_html` for
  window titles/icons, desktop item names/paths,
  app names/titles/descriptions) and the generated
  page now renders window elements with content
  (trusted built-in app HTML raw by design;
  minimized/maximized classes, geometry, z-index).
- **Window invariants**: launch/focus demote other
  Focused windows (at most one Focused); minimize
  of the active window refocuses the highest-z
  non-minimized window (none active if all
  minimized); close refocuses by highest z, not
  highest id; maximize toggles Maximized→Focused
  and restores Minimized→Focused instead of
  jumping to Maximized; focus keeps a maximized
  window maximized and un-minimizes (singleton
  relaunch included); launch z is max-z+1, not
  len+1 (which duplicated a surviving z after a
  close).
- **Session lifecycle**: the users session id is
  stored at login and `users::logout` is called
  on desktop logout (previously discarded, so the
  session/admin flag survived — the residual noted
  in `desktop/ui.rs`, whose comment is now stale
  for the desktop-login path); re-login ends the
  previous session; a failed login leaves a live
  session untouched; a login whose `current_user`
  is None fails closed and ends the new session.
- **Hosted JS**: all 19 `postMessage(..., '*')`
  (including the login password) now target
  `window.location.origin`; all 6 message
  listeners check `e.source === window.parent`;
  file/process/user rendering builds DOM nodes
  with `textContent` instead of `innerHTML`
  (buttons use closures, no interpolated onclick);
  browser iframe sandbox is `allow-scripts` only
  (dropped `allow-same-origin`; reload re-sets the
  history entry instead of touching the opaque
  `contentWindow`); navigation defaults to
  `https://` (trimmed, empty refused,
  protocol-relative handled); title is
  "Web Browser", not WebbBrowser.
- **Counters/arithmetic**: `next_app_id` /
  `next_window_id` refuse at `u32::MAX` (exhausted
  sentinel) instead of panicking/wrapping to a
  duplicate id; item counter and focus/launch z
  saturate; cascade offset reduces `len % 20`
  before multiplying (positions unchanged). Dead
  `wallpaper` / `taskbar_height` fields removed.

Differential/host additions use Jeff's method:
limit-1/limit/limit+1, ~3 seeded-random in-range,
2 above, 2 below, type extremes (`u32::MAX`,
halfway) across id counters, z saturation, escape
lengths, plus 200–300-op seeded-random window
sequences asserting the focus/active invariants.

## Findings still pinned, not fixed

- `launch_app` is a trusted-caller API: serial
  `launch` and serial `login` (which bypasses
  `desktop::login`, so no session is stored here)
  must keep working without a desktop session;
  the graphical logged-out gate lives in
  `desktop/ui.rs` (`logged_out`), outside this
  component. Desktop logout therefore cannot end
  a serial-login session — no id is known here.
- `generate_html` has no kernel caller today (the
  native `ui.rs` desktop is what runs); the
  page/JS fixes keep the component surface safe
  if it is wired up again. `postMessage` to
  `window.location.origin` assumes the shell and
  hosted page share an origin, as a srcdoc-style
  embedding does.
- Window state is one enum, so a maximized window
  that loses focus to another window keeps
  `Maximized` while inactive (by design above);
  there is no separate focused+maximized state.
- App registry is built-in only; `register_app`
  does not check for duplicate names (launch by
  name finds the first).

## Round 33 fix iteration (proved-build errors)

First proved attempt: 5 IO errors -- confined callers
of `#[unconfined]` println functions (`register_app`,
`launch_app`, `close_window`, `login`, `logout`).
Fixed by marking the IO-transitive callers
`#[unconfined]` (384-println pattern, round 5):
`register_builtin_apps`, `DesktopManager::new`,
`launch_app_by_name`, and the free `launch_app` /
`close_window` / `login` / `logout` wrappers. No
`#[total]` was present to remove (header already
states it is not used); no clause touched (the one
`get_max_z_index` ensures stands). Behaviour and
LenaOS Rust unchanged -- `#[unconfined]` is
Rattle-only. Residual risk: `DesktopManager::new`
is now unconfined and is passed as the
`LazyMutex::new(DesktopManager::new)` init fn
pointer (`fn() -> T: Unconditional` bound); if the
toolchain rejects an unconfined init pointer, the
fallback is splitting the registration printlns
out of the constructor chain (e.g. into `init()`).

## Remaining proof risks

- Only 1 contract clause (`get_max_z_index`
  result ≥ 0, trivial for u32); nothing weakened,
  no false clause found. Proof value is the
  tactic discharging the whole body.
- Iterator closures (`find`, `map`/`max`,
  `values_mut` demotion loop), `format!` page
  building, char-loop escaping, BTreeMap
  operations and the lazy-mutex/users/ui host
  boundaries remain as translated; the tactic may
  flag neighbouring arithmetic (cascade offset,
  geometry formatting) on first attempt, as in
  rounds 31–32 (first-attempt pass 0/6 there).
- Large string constants (HTML/CSS/JS) dominate
  the 1,863 lines; compile time, not goals, may
  be the cost.

## Files
- `src/lib.rt` — translation (1,863 lines).
- `tests/differential.rs` — 87 checks, strip recipe in header.
