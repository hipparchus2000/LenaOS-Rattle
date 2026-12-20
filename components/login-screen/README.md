# login-screen — pixel login card, key handling, login attempt

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 78/78
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`,
as one sequential main (the global login screen is shared, as
in the source; `show()` re-seeds it between phases; the
x86_64 test host takes the wallpaper branch of `draw()` —
the `#[cfg(target_arch = "riscv64")]` flat branch is carried
verbatim, not exercised; generated tests/lib.rs deleted,
none remain). The preflight checker
(`tools/preflight/preflight.py login-screen`) passes clean
for this component (1 clause, 0 errors/warnings) — a
contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding
pins below; it proves nothing about the Rattle contracts.

**Headline findings: no attempt limit in this file, and a
successful login leaves the password in the global.** Nothing
here counts failures, locks out or delays: 20 wrong guesses
in a row all reach the desktop edge (pinned; any throttling
would have to live in the desktop/users edge, which is a
boundary here). `attempt_login` on success calls `hide()`,
which clears nothing — username and password stay in the
global `LoginScreen` until the next `show()` clears them
(by reading; the fields are private and `handle_key` is
inert while hidden). Also pinned: Ctrl-X on the password
field clears it without copying (the comment's
username-only rule covers the clipboard, and the cut still
applies — Ctrl-C in password copies nothing, the clipboard
keeps the username); Enter from the username field carries
a Ctrl-A selection into the password field, so the next
keystroke replaces the whole password; Escape clears the
field but leaves `login_failed` and `selected_all` standing
(the error strip survives Escape and Tab); printable keys
and paste clear the error even on the Button, where they
change nothing else; `show_password` and `cursor_position`
are dead state (compiler-warned never-read for the former;
no arrow/Home/End handling, cursor always at the end,
positioned at a fixed 8px per character although the text
is proportional, bullets included);
`draw_gradient_background`/`draw_logo`/`draw_input_field`/
`draw_button` are dead code (compiler-warned, never called),
so `BG_BOTTOM` is unused by the live draw; input is
ASCII-only (bytes ≥128 ignored, paste filters to printable
ASCII) with a 32-char cap on both fields, and the username
reaches `desktop::login` untrimmed, exactly as typed,
spaces included. The TK-21 removal stands verified: no
default credentials are drawn or present in the file.
Fixing any of this is a LenaOS source change for Jeff to
commission; the translation is verbatim.

The login policy core: the 400×300 card centred on screen
(origin goes negative under 400×300 — clipping is the
driver's, pinned in the recording stub), wallpaper-or-flat
background, backbuffer `begin_frame`/`present` for the full
draw with direct `redraw_fields` per keystroke (TK2-15,
pinned: no flip in the field repaint), bullets for the
password (plaintext never drawn, pinned), TK-13 visible
error strip cleared on retype, Tab focus cycle
username→password→button, Enter semantics per field,
Ctrl-A/C/X/V with the password kept off the clipboard,
Escape/Backspace, and `attempt_login` through the desktop
edge with password cleared and focus returned on failure.

Tranche 5 slice 5 (20 Dec 2026), login_screen.rs whole as
its own component, landed alongside graphics/mod.rs as its
own component in the same job (graphics is the slice's
headline file; this 613-line file was under the agreed
small-file threshold for a second landing) — tranche 5
(desktop + policy, HOST-SHIM, 10 files / 12,649 lines by
inventory), after permissions (slice 1), users (2), setup
(3) and syscall+scheduler (4). A Rattle userspace library
for LenaOS in userspace within Unix/Linux (Hurd-style); the
framebuffer, wallpaper, strings, clipboard and credential
check are boundaries, not I/O performed here.

## Provenance

- Source: `kernel/src/common/login_screen.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  613 lines, md5 `7469565e3cbf23ae5b88ab8e1c3a4d5d`
  (inventory figure re-measured exact at 613 — this file has
  not grown since the inventory; the growth the root README
  warned about is in the desktop/ files still to land).
  No `unsafe` (grep); none added.
- Converted: the whole file. Mechanical extraction; 587 of
  the 608 body lines (6–613) are byte-verbatim in
  `src/lib.rt`, the other 21 documented non-verbatim
  (3 D1, 17 D2, 1 D4), plus the appended D3 boundary block.
  The module doc (1–4) is summarised in the header.
- Deviations: D1 `alloc::` → `std::` (string::String
  import, two bullets String sites; the two `alloc::format!`
  sites ride on D2 lines and are counted there, once).
  D2 boundaries: `use crate::println;` becomes a comment
  (std `println!`, host logging edge); `spin::Mutex` becomes
  `host::spin::Mutex`; the `lazy_static` global becomes a
  plain static over the boundary Mutex (const new over the
  const `LoginScreen::new`, same hidden start);
  `crate::drivers::vesa`, `crate::desktop`,
  `crate::bundle2::wallpaper`, `crate::platform::message`
  (6 sites) and `crate::platform::clipboard_set/get` become
  `host::...`. The palette's `use super::vesa::colors;` is
  verbatim, resolving through the boundary import. The
  desktop sibling is not pulled in for `desktop::login`:
  desktop/mod.rs is not converted yet (next tranche-5
  slice), so the stub records attempts and returns a
  settable verdict — behind it sits `users::login`, already
  translated in components/users at the account level.
  D3 stub boundary block appended: spin::Mutex over
  std::sync::Mutex; a recording VESA driver (initialised
  flag, settable size, recorded frame/clear/rect/text/
  present/hline/vline/circle calls, vesa-ordered
  `colors::WHITE`); a settable wallpaper draw; `message()`
  returning the key itself (the real catalogue localises —
  documented stub difference); a settable clipboard; a
  recording `desktop::login` with settable verdict and no
  throttling modelled.
  D4 an `ensures` on `palette::rgb` (alpha byte is 0xFF);
  no `#[total]` — it allocates, locks and calls host edges.
  (D5 unused: nothing duplicated. D6 unused: no visibility
  widening — fields, `Field` and the dead helpers stay
  private.)

## Limits and bugs preserved (honest list)

- No attempt limit/lockout/delay here; credentials retained
  in the global after success until next `show()`; username
  logged on every attempt (serial log, as in the source).
- Ctrl-X clears the password without copying; selection
  carries across Enter username→password; Escape leaves
  error/selection standing; error cleared by keys that
  change nothing on the Button.
- Dead state (`show_password`, `cursor_position`) and dead
  helpers (gradient/logo/input/button, `BG_BOTTOM`);
  cursor at fixed 8px/char against proportional text;
  ASCII-only 32-char fields; untrimmed username; card
  origin negative on small screens (driver clips).
- Boundary effects (recording driver, key-echoing
  `message()`, settable clipboard/verdict/wallpaper) are
  the D3 stub, not source behaviour.

## Files

- `src/lib.rt` — the translation (1,001 lines).
- `tests/differential.rs` — 78 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
