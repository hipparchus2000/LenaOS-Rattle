# bundle2-touch — touchscreen HID, gestures and on-screen keyboard

**PROVED — round 30 (21 Dec 2026): proved build
`//bundle2-touch/proved:bundle2_touch` exit 0 on
the VM** (log `bundle2-touch-r30d.log`, 9.8s).
Differential **47/47** (contract-stripped Rust,
overflow-checks on, Jeff boundaries + seeded
random + type extremes); LenaOS regression
`tests/rattle_round29_slice_c_host_test.rs`
**12/12**; preflight PASS (7 clauses, 0 errors).
No clause weakened; no push (parent aggregates).

Round 30 finish, in order: (1) the last r29h
contract error was `result.2 ≤ pos 980` — plain
≤ is Prim.Native.Nat's, so the ℤ width typed
against ℕ; signed operators carry the suffix,
`result.2 ≤ℤ pos 980`, same statement. (2) That
unmasked theorem goals in three functions, all
fixed both sides (LenaOS touch.rs in step,
identity on reachable values): long-item
descriptor skip clamped to desc.len() (the
i ≤ desc.len() invariant was false on overshoot;
get past the end and get(len) both break),
arithmetic sign-extend + masked report_id
(narrowing/wrapping casts left exact-cast
goals), read-only slot scan then one get_mut
(mutating in the loop left loop-oi2-preserved
open), and float NotNan shaping — specs/Lib.antt
fin_le vocabulary (wallpaper idiom), unit_clamp
/ apply_margin / mul_unit_coord fin_le ensures,
apply_margin closure became a guarded helper
(only n in (0, 1) divides; n ≤ 0 → 0 and
n ≥ 1 → 1 are the old unit_clamp results),
draw_osk bounds stated in [0, 1]. Regression
checks added both sides: osk_rect cap
boundaries 1059/1060/1061 + extremes + seeded
random, long-item overshoot, sign-extend
size 1/2/4 (incl. i32::MIN), report_id low
byte of 0x1234, margin 0.4/-1/1/NaN/±inf.

Round 29 prove-prep: counted descriptor scan
(invariant in `proofs/Invariants.antt`), capped
report_count field loop, saturating gesture/OSK/
map arithmetic, guarded indexing, host block
trimmed to spin/FS/kv/timer/vesa/input, complete
invariant records, #[unconfined] osk_click,
explicit `usize` counters against ℕ invariants.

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
- `tests/differential.rs` — 47 checks, strip recipe in header.
- `proofs/Invariants.antt` — descriptor-scan + draw_osk invariants.
- `specs/Lib.antt` — fin_le float contract vocabulary (round 30).
