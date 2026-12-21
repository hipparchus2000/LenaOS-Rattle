# folder-model — folder model / Resources / crash dumps / system webapps core

**UNVERIFIED as Rattle — not compiled or proved.** First slice of
Jeff's folder-model programme (20 Dec 2026), written in parallel
with the LenaOS Rust original
`kernel/src/common/process/folder_model.rs` under the standing
both-sides rule; GUID mirrored in both files
(`4f1bacd2-7512-51ed-b4a5-00bbadb07275`, deterministic UUIDv5 via
`tools/guid-link/guid_link.py`, name
`lenaos-link:component:folder-model`). Wired into `mod.rs`; shell `resources` command renders seeded table (slice 8).

Design (Jeff): everything is a folder. An installed PWA is a
folder wearing an app icon — primary click launches, right-click
→ "Resources" opens the folder (app data, documents, game saves,
crash dumps, backups). Documents, trash, backups, app data, user
account, A/B slots, crash dumps, model files, devices, shares,
game saves, albums and projects are folders opened the same way.
Bookmarks/shortcuts live on the desktop and in folders
(http/https only); the service worker stays hidden/integrated.

System webapps (Settings first, Paint earlier) are read-only
signed bundled folders. No raw filesystem, no shell: effects go
through the capability broker as intents; raw-FS/shell intents
are forbidden outright and a manifest asking for those caps is
invalid. State-changing intents (settings write, file save) need
user confirmation each time.

Crash-dump folders: deterministic name
`crash-<app>-g<generation>-t<tick>-<panic|fault|hang>`, strict
parse (no aliases), supervisor writes once at creation then
immutable, user may inspect/delete from Resources, GUID link
back to the crashed app. Clean exits are never dumped.

This slice is policy only: resource kinds, launch-vs-Resources,
read-only enforcement by actor, bounded folder table
(add/rename/remove gates), manifest + bookmark validation.
Terminal rendering done slice 8 (`resources` command + boot proof line, QEMU-verified seed/render); file-manager rendering, real filesystem backing and broker wiring are next. Differential 59/59, LenaOS unit 7/7. Differential tests run against
contract-stripped Rust; preflight must pass before any
proved-build attempt.
Slice 10: unified desktop/file-manager/taskbar click dispatch;
differential 73/73. Unverified as Rattle.

## Round 28 (21 Dec 2026, local proved-build prep only)

**Not proved, no VM attempt yet.** Prepared per fs-vfs /
install proved patterns. Differential against
contract-stripped Rust (overflow-checks on): **213/213**
(73 prior, all still passing, + Jeff boundary
limit-1/limit/limit+1, seeded-random LCG crash
roundtrips, storage-type extremes + halfway: name
63/64/65, table 64/65, title 63/64/65, URL 255/256/257,
port 0/1/65535/65536, tick 10^19 boundary, u32/u64
MAX/MAX-1/MAX/2, GUID 35/36/37, windows 12/13th, nav
history 16). Preflight
(`tools/preflight/preflight.py folder-model`): **PASS,
1 clause, 0 errors/warnings** — contract lint only.
LenaOS merge-back regression
`tests/rattle_round28_folder_host_test.rs` **133/133**,
`cargo check -p kernel` exit 0 (16 pre-existing
warnings). GUID
`4f1bacd2-7512-51ed-b4a5-00bbadb07275` preserved both
sides; no clause weakened — the sole ensures
(`result ≤ 64`) moved from the `count` impl method to
free `folder_count` (install round 27: ensures on an
impl method was a contract error), same statement,
count delegates.

Round 28 tactic: counted loops throughout (table
count/get/add/rename/remove, name/reserved/GUID scans,
crash digit scan/writer, bookmark scans, render,
window set), loop invariant for `folder_count` in
`proofs/Invariants.antt` (`i ≤ 64 × n ≤ i`; rename
fields if the VM goal dump names them differently),
saturating/checked counters (`next_id`/`next_win`
exhaust to 0 = refused, never a wrapped duplicate;
window `seq` saturating, focus miss no longer burns a
sequence number), remaining-space guards instead of
`pos + len`, clamped `Name`/`ResourceLine` `as_str`
(forged pub `len` slice-panicked), manual render
(no `write!`/`{:?}`, counted over the fixed table
instead of unbounded `1..next_id`, output unchanged),
manifest `unwrap()` removed. No IO/host edges, so no
`#[unconfined]` expected.

## Real bugs found, reproduced before fixing

All reproduced in a stripped-Rust probe first, fixed
both sides:

- **Creation gate missing**: `add` gated only the
  parent, so top-level (parent 0) any actor could
  create SystemWebApp/AbSlot/CrashDump/Device, and in
  a user folder the user could forge a system webapp
  or crash dump. New `may_create` gates by kind at any
  parent (system kinds signed-update only, crash dumps
  supervisor only, other apps nothing; owning app may
  create its AppData/GameSave in its app folder).
- **Crash dump not immutable**: child adds passed
  `creating=true`, so the supervisor could add inside
  an existing dump. Parent gate now `creating=false`.
- **Menu vs remove**: context menu offered no DELETE
  for CrashDump/Backup although user delete in
  Resources is the design and `remove` allows it.
  DELETE offered; COPY/RENAME still refused.
- **Crash-name roundtrip**: tick ≥ 10^19 generated a
  20-digit name the parser rejected (19-digit cap);
  maximal name is 55 bytes > old MAX_NAME 48, so it
  was also BadName as an entry. Cap 20 digits
  (checked arithmetic still rejects > u64::MAX),
  MAX_NAME 64.
- **Bookmarks**: DEL accepted in URL, any port text
  accepted (`:abc`, `:99999`, `:`), host labels
  unchecked (`example..com`, `exa_mple.com`). Port
  1..=65535, label shape checked; scheme now ASCII
  case-insensitive, still http/https only.
- **Orphans / supervisor / dispatch**: removing a
  parent orphaned children (now Forbidden while
  children present); supervisor could rename/remove
  an installed app (now refused); desktop right-click
  on a plain folder opened it while the file manager
  showed a menu (now menu; launchable kinds still
  open Resources on desktop, 1-click launch / dock
  behaviour unchanged); launch with a full window
  set reported Launch with no window (now Deny).

Pinned, not changed: duplicate names are
case-sensitive (`Notes`/`notes` coexist; reserved
names are case-insensitive); signed update may add
inside Backup/SystemWebApp (backup service / bundle
update); desktop primary click on a folder moves the
shared file-manager nav (unified dispatch by design).

## Next (VM)

Attempt `bazel build //folder-model/proved:folder_model`
(target name by fs-vfs/install convention — confirm on
VM). Likely goal areas: `folder_count` invariant
naming, string slicing in bookmark/crash parse,
`contains`/`strip_prefix` modelling. Fix goals without
weakening the clause; re-run differential + preflight
after any change.

## Round 28 fix iteration (21 Dec 2026, local only)

VM proved build failed with **17 errors** (~28 goals);
`folder_count` and its invariant were not among them,
so that invariant naming is confirmed. Every goal was
a bound the prover could not carry across a loop or a
call (slot/index/digit-count carried past its loop,
`position`'s Option with no index bound, str-slice
fits from a digit count, counter overflow). Fixes,
both sides, no clause weakened (sole ensures still
`folder_count result ≤ 64`, preflight 1 clause):

- Insert-inside-search-loop in `FolderTable::add` and
  `WindowSet::open` (no slot carried past the loop).
- Explicit unreachable bound guards after
  `position()` in rename/remove (re-guarded after
  their second loops) and focus/minimise/close;
  `seed_resources` guards the returned name length;
  `FileManagerNav::back` clamps depth to 16.
- `Name::from_str`: explicit length bound + copy
  counted over `MAX_NAME` with a length guard.
- `Writer::u64` / `ResourceLine::push_u32`: loop
  index is the digit count, bound restated after.
- Byte-level parsing: `parse_crash_dump_name` /
  `take_u64(b, start)` thread offsets (21-digit scan
  rejects >20 by count, saturating digit subtract);
  `validate_bookmark` threads host/colon offsets,
  `has_scheme_ci` is boolean-only, port arithmetic
  saturating (count/range rejections unchanged).
- Window counters saturating (max 12, never wraps).

No new loop invariants: each bound is now a loop
test, an in-loop guard, or a restated check, so
nothing needs carrying. Verified locally:
differential **213/213**, LenaOS host regression
**133/133**, preflight **PASS (1 clause, 0/0)**, plus
a 6,019-case fuzz of the byte-level bookmark/crash
parsers against the original semantics (0
mismatches). Not proved until the VM rerun; residual
risk is guard-fact retention the goal dump has not
yet exercised (e.g. `Name` len cast from the stated
`s.len()` bound, `Writer` `pos + i` as in the
already-proved `Writer::str`).
