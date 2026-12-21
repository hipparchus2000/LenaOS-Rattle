# scheduler — scheduled inference jobs (/JOBS.TXT)

**PROVED round 30 (21 Dec 2026): `//scheduler/proved:scheduler`
exit 0 on the VM (14 baseline errors -> 0), unproved also
exit 0. Differential 169/169 (overflow-checks on, Jeff
boundary/type-extreme values). Fixes merged to LenaOS
`kernel/src/common/scheduler.rs` + host regression
`tests/rattle_round30_scheduler_backup_host_test.rs`
(34/34 with backup). Fixed both sides: spec() bit-7
DAY_NAMES panic (mask), mutate-before-save ghost changes
(commit-after-save clone), id u32::MAX wrap (Err now),
append_log cap wiping a huge newline-free log (tail
kept), now+secs/next_after/tick/runs u64 overflows
(saturating), civil() wrap at u64::MAX (day cap),
days_from_civil saturating, guarded unesc slices;
#[unconfined] IO callers + cookies-form broker (Rattle
only). No clause weakened (weekday ensures unchanged).
Still pinned, NOT fixed: no authorisation check in this
file, disabled jobs run via run-now, panic in execute
wedges RUNNING (kernel panic=abort), load() uncapped/
duplicate ids, past one-offs stay enabled next_run 0,
Feb-31 rolls, %XX mojibake, append_log without broker.

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 152/152
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`,
as one sequential main (the job cache, RUNNING flag and tick
throttle are global, as in the source; `reload_after_restore`
re-seeds the cache from a crafted `/JOBS.TXT` between phases
and the ask_once-panic phase runs last). The preflight checker
(`tools/preflight/preflight.py scheduler`) passes clean for
this component (1 clause, 0 errors/warnings) — a contract-layer
lint, not proof. That proves the translated bodies behave as
the vectors expect — including the finding pins below; it
proves nothing about the Rattle contracts.

**Headline findings: no authorisation check anywhere, failed
saves still mutate, and a panicking run wedges the scheduler.**
Nothing in this file checks who is calling `jobs add/edit/del/
enable/disable/run/setmodel` or the CRUD/run API (any shell/
Settings gating is elsewhere, not here): any caller can add,
delete and run jobs — a prompt to the local model through the
allowlisted todo tool loop, with model/table paths of their
choosing. `add_job`/`update_job`/`delete_job`/`set_enabled`/
`set_model` mutate the in-memory list *before* `save()`, so a
failed write returns `Err` yet the change stands and persists
on the next successful save (pinned: a "ghost" job added
during a write failure is live immediately and on disk after
the next add). `run_and_record` has no enabled check, so a
disabled job runs via run-now; and if `execute` panics (the
boundary stub's panic stands in for any panic in the inference
edge), the RUNNING flag is never cleared — every later run
returns "another job is already running" and `tick` no-ops
forever. Also pinned: `next_run` re-anchors from the run
*start*, so inference longer than the interval is already due
again at the next tick; `load()` enforces no job cap (40 jobs
load; add then refuses), no name/prompt/model length caps and
no id uniqueness (duplicate ids load, delete removes all of
them, a non-numeric id loads as 0, `enabled` is true only for
`"1"`, extra fields are ignored, a relative `once +2h` in the
file re-anchors to load time); `spec()` panics on a crafted
`AtTime` days mask with bit 7 set (indexing `DAY_NAMES[7]`)
and emits unparseable specs for `days=0`, `Every(0)` and
hour 25, which would drop the job at next load; a past
one-off and `once +0s` add as enabled with `next_run` 0 and
stay that way through ticks (only reload-after-restore
disables them); `once 2026-02-31` is accepted and rolls into
3 March, extra date components are ignored, `7:5`/`+7:05`
parse as times; `%XX` unescaping pushes bytes as chars, so a
crafted `%C3%A9` name loads as mojibake `cafÃ©` (the escaper
itself only emits ASCII escapes, so its own round-trip is
clean); `append_log` writes `/JOBS.LOG` as system caller but
*without* the `with_system_broker` elevation `save()` uses,
rewrites the whole log lossily each run, and its 64 KiB cap
drains to the first newline — one huge newline-free log is
wiped entirely, new entry included; id allocation is
max+1, wrapping `u32::MAX` to 0 in release (debug would
panic); the tick throttle means no tick in the first second
after boot, and all due jobs run back-to-back in one tick.
Fixing any of this is a LenaOS source change for Jeff to
commission; the translation is verbatim.

The scheduled-inference policy core: every/daily/weekdays/
weekly/day-set/once schedule specs with canonicalisation,
missed runs coalescing into one on the next tick (verified:
30 days off, one run, re-anchored), no wall clock = jobs wait
and say so, model/table absence logged as an error rather
than a fabricated answer, deterministic caps on the add path
(32 jobs, 40/500/800-char name/prompt/result, 5s–366d
intervals, one job at a time). This is *not* the process
scheduler (`process/scheduler.rs` is a different file, not in
this tranche inventory).

Tranche 5 slice 4 (20 Dec 2026), scheduler.rs whole as its
own component, landed alongside syscall/mod.rs as its own
component in the same job (syscall is the slice's headline
file; this 881-line file was under the agreed small-file
threshold for a second landing) — tranche 5 (desktop +
policy, HOST-SHIM, 10 files / 12,649 lines), policy cores
first, after permissions (slice 1), users (slice 2) and
setup (slice 3). A Rattle userspace library for LenaOS in
userspace within Unix/Linux (Hurd-style); the boot disk, wall
clock, system broker and inference edges are boundaries, not
I/O performed here.

## Provenance

- Source: `kernel/src/common/scheduler.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  881 lines, md5 `16636ebca7470e7c25f90a77d741b602`
  (inventory figure re-measured exact at 881). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 819 of
  the 849 body lines (33–881) are byte-verbatim in
  `src/lib.rt`, the other 30 documented non-verbatim
  (4 D1, 25 D2, 1 D4), plus the appended D3 boundary block.
  The module doc (1–31) is summarised in the header.
- Deviations: D1 `alloc::`/`core::` → `std::`
  (format/String/Vec imports, `sync::atomic`).
  D2 boundaries: `use crate::println;` becomes a comment
  (std `println!`, host logging edge); `spin::Mutex` becomes
  `host::spin::Mutex`; `crate::fs::boot_disk`,
  `crate::drivers::timer`, `crate::platform::permissions`
  and `crate::ai::ask` become `host::...`. The permissions
  sibling is not pulled in for `with_system_broker`: the
  real broker elevates the permissions component's own stub
  disk, which would split this component's stub disk in two;
  the boundary stub records broker entries and calls through
  (the broker's bookkeeping is the permissions slice's,
  already translated there).
  D3 stub boundary block appended: spin::Mutex over
  std::sync::Mutex; an in-memory boot_disk (exact-case keys;
  real FAT is case-insensitive, a documented stub difference)
  with recorded write caller, settable write failure and
  `is_file`, so `/JOBS.TXT` and `/JOBS.LOG` run end-to-end;
  a settable wall clock (unix, trusted flag, elapsed_ms); a
  recording `with_system_broker`; a settable `ask_once`
  (recorded calls, canned answer/error, optional panic to
  pin the RUNNING-flag finding — the panic is stub-induced,
  the stuck flag is the translated code's).
  D4 an `ensures` on `weekday` (Mon-first weekday at most 6);
  no `#[total]` — it allocates, persists and calls host
  edges. (D5 unused: nothing duplicated. D6 unused: no
  visibility widening.)

## Limits and bugs preserved (honest list)

- No authorisation check in `handle_command` or any CRUD/run
  entry point; model/table paths arbitrary (validated only
  for existence at run time, empty allowed at set time).
- Mutate-before-save: failed writes return `Err` with the
  change standing in memory and persisting later;
  `run_and_record`/tick/reload ignore save results entirely.
- Disabled jobs run via run-now; panic in execute wedges
  RUNNING (and tick) forever; re-anchor from run start
  (long inference refires immediately); all due jobs run
  back-to-back in one tick; no tick in the first second.
- `load()` uncapped and unvalidated (count, lengths,
  duplicate/zero ids, extra fields, relative one-offs
  re-anchoring); `spec()` panics on days bit 7, unparseable
  for days=0/Every(0)/hour 25; past/`+0s` one-offs enabled
  forever with `next_run` 0; Feb-31 rolls to March; loose
  time/date parsing; `%XX` mojibake on crafted files.
- `append_log` without the system broker, whole-log lossy
  rewrite, cap can wipe a newline-free log; id max+1 wraps.
  Wall clock treated as local time, setup timezone not
  applied (documented in the source). `clean()` caps count
  leading spaces and strips newlines from results.
- Boundary effects (exact-case stub disk, settable clock,
  recording broker, canned/panicking ask_once) are the D3
  stub, not source behaviour.

## Files

- `src/lib.rt` — the translation (1,178 lines).
- `tests/differential.rs` — 152 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
