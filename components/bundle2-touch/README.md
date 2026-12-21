# bundle2-touch — touchscreen HID, gestures and on-screen keyboard

**Round 29 fifth fix (21 Dec 2026, local only).**
One ℕ-vs-ℤ error left in this class: every
counter a ℕ invariant bounds is explicitly
`usize` now (`i`, `size`, draw_osk `r`/`li`, as
`_ui` was), so no inference types it ℤ against
the invariant. The osk ensures already state
i32 bounds with `pos` literals. Identity, no
clause weakened. Awaiting VM rerun.

**Round 29 fourth fix (21 Dec 2026, local only).**
One ℕ-vs-ℤ clause: unused `_ui` counter is
`0..64usize` now (ai-cmd `_di` form). Awaiting
VM rerun.

**UNVERIFIED — translated, not compiled or proved with Rattle yet.**
Round 29 local prove-prep (21 Dec 2026): counted
descriptor scan (invariant in `proofs/Invariants.antt`),
capped report_count field loop, saturating gesture/OSK/
map arithmetic, guarded indexing, host block trimmed
to spin/FS/kv/timer/vesa/input. Differential tests
against contract-stripped Rust (overflow-checks on,
Jeff boundaries + seeded random + type extremes):
**45/45 passed**. Round 29 proved attempt: the ensures
clause's nested `result.1.1.0` projected an integer;
flat `result.2` now (ecdsa 5-tuple precedent),
same statement. R29 rerun: 5 errors -- incomplete
parse_report_descriptor invariant record (inner
loop fields missing; now complete, loop vars
renamed unique), set_osk IO caller osk_click
missing #[unconfined] (added), tactic goals in
map_point/osk_hit/draw_osk (capped exact casts,
guarded divisions, trunc-bits float->i32, ASCII
byte rows, panel-geometry ensures, draw_osk
invariant record). Awaiting VM rerun.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/touch.rs`, 698 lines, md5
`785b305015e249b7795c4874e009a14b`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; round 29 fixes merged back to LenaOS
(both sides in step, regression
`tests/rattle_round29_slice_c_host_test.rs` in LenaOS).
Deviations D1 alloc→std, D2 crate/super/spin edges→host
boundaries, D3 appended host block (trimmed round 29),
D4 ensures
`{ result.2 == 56 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Single-touch only: multi-touch contact IDs are parsed past, first contact wins (header). No I2C/DSI panel drivers claimed.
- Calibration is swap/invert/margin only (no per-axis scale/offset fit), persisted in /BUNDLE2.TXT shared with wallpaper.
- Gesture thresholds are fixed (tap/long-press 600ms/swipe) with no per-user tuning; a slow tap becomes a right-click.
- OSK rows are fixed lower/symbol layouts; no locale layouts in this file.

Round 29 bugs verified pre-fix then fixed both sides:
usage-range ending u32::MAX panicked, report_count
u32::MAX hung the parser on an untrusted descriptor,
gesture/OSK/map i32-extreme panics, osk_hit divide-by-
zero on narrow screens, NaN margin accepted. Remaining
findings above are pinned, not fixed.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 45 checks, strip recipe in header.
- `proofs/Invariants.antt` — descriptor-scan invariant.
