# setup — first-boot setup wizard and /SETUP.TXT state

## Round 32 fix attempt 2 (21 Dec 2026, local only, NOT proved)

Server log `/tmp/r32logs/setup.log`: 7 errors, all fixed
in code, no invariants needed and nothing weakened:
draw/draw_language remaining plain `+`/`-` geometry
(loop `y`, `cx+12/48`, `cx+col_w-52`, footer rows) is
now saturating; enumerate `i+1` (draw_language,
prompt_language, handle_command) is `i.saturating_add(1)`;
`run_wizard` refuses a >64-char password in the loop and
re-checks the bound before arming replace-all (its
requires is `length password + 6 < 2^61`; prompt fields
cap at 64, so this is unreachable defence, mirrored in
LenaOS with the geometry/index changes); the bundle2
host stub's `STATE` held `&'static str` fields (no
generatable first-value proof) and now holds owned
`String`s, empty = "off" (describe/settings_value return
String; set_all signature unchanged). Differential
**263/263** (2 new bundle2 describe pins), LenaOS host
**191/191** with overflow-checks, preflight PASS 3
clauses. Awaiting server re-prove.

## Round 32 prove-prep (21 Dec 2026, local only, NOT proved)

Local prep only: no VM/SSH/push. Differential
**261/261**, LenaOS host regression
`tests/rattle_round32_setup_host_test.rs` **191/191**
(pre-fix verified **27/191**, 164 failures),
preflight PASS **3 clauses** (was 1: the old
`valid_timezone` ensures `!result + length ≤ 48` was
false as stated for long invalid input, corrected to
the implication form — not weakened; hostname/admin
length ensures added in the same form). Round 29
users security preserved (first-boot no-accounts,
PBKDF2/lockout in users, replace-all only while
armed); setup now arms that gate only just before use.

Fixed both sides (LenaOS `kernel/src/common/setup/mod.rs`
+ this component, GUID 340d4d37-eb60-5566-a8a4-520d96b7e239):

- Mutating `setup hostname/timezone/language/welcome`
  require admin/no-session (run/reset already did);
  on an Absent image they no longer write `state=done`
  with no admin (legacy accounts stayed live, wizard
  never ran) — not persisted, run setup first.
- `save()` refuses invalid/newline-injecting fields,
  non-canonical locale, out-of-range or table-
  mismatching tz offset, and done-with-no-admin.
- `load()` strips a BOM, duplicate `state=` and
  done-with-no-valid-admin fail safe to pending,
  admin is validated, tz offset is range-checked
  (-720..=840) and recomputed for known zones.
- Wizard usernames validated (`a/b`, `..`, `a=b`
  refused; home is `/home/<name>`); timezone segments
  must be non-empty (`Europe/`, `A//B` refused).
- Wizard proves SETUP.TXT writable (pending) before
  replacing accounts, and arms replace-all only then
  (an abort previously left it armed, no disarm API).
- Graphical geometry clamped/saturating: screens
  <40px and `u32::MAX` widths no longer produce huge
  rects / wrapped casts; prompt field index guarded;
  stub counters saturating; save/draw/draw_language
  `#[unconfined]` (host edges, as load/wizard already).
- Jeff boundary method in both tests: limit-1/limit/
  limit+1 (hostname/admin 32, timezone 48, offset
  -720/840), seeded-random strings vs independent
  rules, i32/u32 type extremes and halfway points.

Remaining as-is: 64-char wizard fields (silent
password truncation), ASCII-printable input, locale
applied live before an abort, fixed offsets/no DST,
language on Absent applies live only, two-file
(users.txt + SETUP.TXT) update is not atomic if the
final done-write fails after replace (pending +
redo recovers), armed gate still has no disarm if
replace itself fails after arming. A legacy
done-with-empty-admin image now re-runs the wizard
(fail-safe; accounts replaced on completion).

**Round 29 security slice (21 Dec 2026, not yet re-proved)** —
wizard arms the users setup gate (`begin_setup`), boot hook
also runs when there are no accounts (no defaults exist),
`setup run`/`reset` require admin/no-session. Differential
109/109; preflight PASS, 1 clause.

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 105/105
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`,
as one sequential main (the wizard, users manager and boundary
state are global, as in the source), building the real users,
sha256 and locale-catalogue siblings as modules so
`crate::users::replace_all_with_admin`, `crate::locale::Locale`
and `crate::i18n::message_in` resolve to the real siblings —
the wizard really replaces the crafted default accounts, in
the real users component, on the shared stub disk. The
preflight checker (`tools/preflight/preflight.py setup`) passes
clean for this component (1 clause, 0 errors/warnings) — a
contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding
pins below; it proves nothing about the Rattle contracts.

**Headline findings: `handle_command` has no authorisation
check, and three of its subcommands can retire first-boot
setup without creating an admin.** Nothing in this file checks
who is calling `setup run` / `reset` / `hostname` / `timezone`
/ `language` / `welcome` (any shell gating is elsewhere, not
here): a logged-in normal user can `setup reset` and
`setup run` and replace every account with their own admin
(pinned in tests, through the real users sibling — the same
hole the users slice pinned in `replace_all_with_admin`
itself, now shown reachable from this caller). And on an
Absent (legacy/dev) image, `setup hostname`, `setup timezone`
or `setup welcome` write `state=done` with `admin=` empty —
the well-known `admin`/`admin` and `user`/`user` defaults stay
live and the wizard will never run — while `setup language`
on Absent, inconsistently, applies the locale live and
persists nothing. Also pinned: `save()` writes fields
verbatim, so a newline in `admin`/`hostname` injects extra
`key=value` lines that `load()` obeys (duplicate keys are
last-wins, including `state`); `run_wizard` replaces all
accounts *before* writing `state=done`, so a failed
`/SETUP.TXT` write leaves setup pending with the defaults
already gone and the whole wizard to redo (it does recover on
redo); `load()` trusts `admin` and `tz_offset_min` unchecked
(`../evil`, `999999`, `+45` all load), never recomputes the
offset from the timezone name (Tokyo with offset 0 loads
as-is), silently keeps defaults for invalid
hostname/timezone/locale, treats empty/non-UTF8/no-`state=`
files as pending (by design), and misses a BOM-prefixed
`state=`; choosing a language applies locale (and, in the
source, keyboard layout) immediately, so aborting afterwards
leaves the live locale changed but nothing persisted; wizard
input is ASCII-printable only (non-ASCII username bytes are
dropped, `café` becomes `caf`), fields cap at 64 chars (a
70-char password is silently truncated to 64 in both fields
and then matches), `/` usernames are accepted (home
`/home/a/b`), escape sequences type their brackets (`[A` is a
valid admin name), Tab is Enter everywhere including the
language step, and `+1`/`01`/lowercase native names all
choose a language; the graphical card geometry underflows on
a screen narrower than 40px (`600.min(w-40)` cast to a huge
`u32` rect width — what the real driver does with that is
outside this file); timezone offsets are fixed standard-time
values with no DST (London/Lisbon/Dublin 0 year-round, by
documented design), unknown zones store offset 0, and the
boot hook's Done path does not apply the persisted locale
(applying it is someone else's job, not this file's). Fixing
any of this is a LenaOS source change for Jeff to commission;
the translation is verbatim.

The first-boot policy core: detection is marker-based
(`/SETUP.TXT` `state=pending` only; no file = legacy/dev image
booting as before, defaults and all), a pending wizard cannot
be skipped (Ctrl-C/Ctrl-D abort only the attempt; the boot
hook restarts it, so login is never reached with the defaults
live), and completion replaces every account via the users
sibling and persists `state=done`. This is the caller of the
`replace_all_with_admin` the users slice translated.

Tranche 5 slice 3 (20 Dec 2026), setup/mod.rs alone whole as
its own component — tranche 5 (desktop + policy, HOST-SHIM,
10 files / 12,649 lines), policy cores first, after
permissions (slice 1) and users (slice 2). A Rattle userspace
library for LenaOS in userspace within Unix/Linux
(Hurd-style); the boot-disk, console, framebuffer,
current-locale/clipboard and bundle2 edges are boundaries,
not I/O performed here. Syscall-to-IPC is the next policy
file and was left for its own slice rather than bundled here.

## Provenance

- Source: `kernel/src/common/setup/mod.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  891 lines, md5 `87b5726d1f04c21ac0f93285f6b1b43f`
  (inventory figure 891 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 800 of
  the 851 body lines (41–891) are byte-verbatim in
  `src/lib.rt`, the other 51 documented non-verbatim
  (5 D1, 43 D2, 1 D4, 2 D6), plus the appended D2/D3 boundary
  block. The module doc (1–39) is summarised in the header.
- Deviations: D1 `alloc::`/`core::` → `std::` (format/String
  imports, `str::from_utf8`, `hint::spin_loop` ×2).
  D2 boundaries: `use crate::{print, println};` becomes a
  comment (std `print!`/`println!`, host logging/console
  edge; std `print!` does not flush per prompt);
  `crate::fs::boot_disk`, `crate::platform`,
  `crate::drivers::vesa`, `crate::drivers::timer`,
  `crate::console`, `crate::desktop::ui` and `crate::bundle2`
  become `host::...`. `crate::users::replace_all_with_admin`
  stays verbatim — users is the real sibling (bringing the
  real sha256 sibling with it).
  D3 stub boundary block appended: `boot_disk` re-exports the
  users sibling's in-memory stub disk, so `/SETUP.TXT` and
  `/users.txt` share one stub disk as they share the real one
  (exact-case keys; real FAT is case-insensitive, a documented
  stub difference; recorded write caller and settable write
  failure come with it); `platform` re-exports the real
  locale-catalogue `Locale` and resolves `message()` through
  its real catalogue in a settable current locale (default
  en-GB), with a settable clipboard — keyboard-layout
  application is not modelled; a recording vesa driver stub
  (uninitialised by default = serial-only, as the pdf slice
  stubbed it; settable size/initialised, recorded
  texts/rects/presents/flags, deterministic 8px-per-byte stub
  text metric, not glyph metrics) with a spin-style
  `driver().lock()` guard; a queued console `getchar` (empty
  queue returns `None`, so the wizard spin-loops exactly as
  on hardware with no key pressed — tests feed complete
  scripts); a watchdog-kick counter; bundle2 service-state
  stubs with safe defaults (stub strings are not source
  behaviour); a recording `draw_flag`. users, sha256 and
  locale-catalogue are not stubbed.
  D4 an `ensures` on `valid_timezone` (a true result bounds
  the length at 48); no `#[total]` — it allocates, prompts,
  draws and calls host edges. D6 `tz_offset_min`,
  `valid_hostname` and `valid_timezone` widened to `pub` for
  the tests (valid_timezone's line is counted under D4, which
  also widened it). (D5 unused: nothing duplicated.)

## Limits and bugs preserved (honest list)

- `handle_command` has no authorisation check in this file;
  `run`/`reset` replace or re-arm account replacement for any
  caller. Hostname/timezone/welcome on an Absent image write
  `state=done` with no admin (defaults live, wizard never
  runs); language on Absent persists nothing.
- `save()` newline injection via admin/hostname (and any
  field); `load()` duplicate keys last-wins, `admin` and
  `tz_offset_min` unchecked, offset never recomputed from
  the timezone name, invalid hostname/timezone/locale keep
  defaults silently, BOM `state=` missed, welcome values
  other than done/pending ignored.
- `run_wizard` replaces accounts before persisting
  `state=done` (failed write = pending setup, defaults gone,
  redo required); the `replace_all_with_admin` error branch
  is unreachable through the wizard's stricter validation.
  Locale applied live before completion/abort.
- Wizard input ASCII-printable only, 64-char fields (silent
  password truncation), 32-char language input, `/` and
  bracket usernames, Tab-as-Enter, Ctrl-X clears a password
  field without copying (by design), serial mirror does not
  erase on selection-replace/backspace-clear.
- Fixed standard-time offsets, no DST, unknown zone offset 0
  (documented limits); `valid_timezone` accepts `A/B`,
  `Europe/`, `Etc/GMT+1` (offset then 0); hostname is
  lowercase-only. Language grid/prompts hardcode 14 locales
  (2×7, `1..=14`).
- Graphical geometry underflows on screens under 40px wide;
  password stars are byte-length (input is ASCII-only, so
  equal to chars). Boot-hook Done path applies nothing.
- Boundary effects (shared exact-case stub disk, recording
  driver, queued console, stub bundle2/clipboard/current
  locale, unflushed std `print!`) are the D3 stub, not
  source behaviour.

## Files

- `src/lib.rt` — the translation (1,362 lines).
- `tests/differential.rs` — 105 checks; strip recipe in its
  header (the i18n sibling's multi-line clause needs the awk
  step shown there). Generated `tests/lib.rs` deleted after
  each run.
