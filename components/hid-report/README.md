# hid-report — USB HID boot-protocol report parsing

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 18/18 passed
20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`, on
hand-worked boot-report layouts and the UK/AltGr/dead-key tables.
The preflight checker (`tools/preflight/preflight.py sbc pcm
hid-report`) passes clean for this component (1 clause,
0 errors/warnings) — a contract-layer lint, not proof. That
proves the translated bodies behave as the vectors expect —
including the finding pins below; it proves nothing about the
Rattle contracts.

**Headline finding: extended/navigation keys never reach the
desktop as documented.** Their codes (0x81..=0x88) are >= 0x20,
so they take the text/IME branch and land in `unicode` with
`ascii` 0 — the PS/2-style ascii delivery the module doc promises
does not happen (Delete 127, Enter, Esc unaffected). The UK #/~
remap for usage 0x32 is likewise unreachable: its table ascii is
0, so the layout branch never runs and UK/US both emit
ascii/unicode 0 (UK shift-3 £ does work). Phantom state (all six
slots 0x01) is detected only after `pressed_keys`/modifiers are
overwritten, so held keys are never released and the next report
emits six KeyRelease events for keycode 1; duplicate keycodes
press twice (duplicated Caps Lock toggles twice, back off);
release ascii uses the current shift/caps state, not the state
at press; absorbed IME keys (Ctrl+Shift+U, hex digits, dead
keys) still emit releases. Fixing any of this is a LenaOS source
change for Jeff to commission; the translation is verbatim.

The shared boot keyboard (8-byte) and boot mouse (3/4-byte)
parser: keycode→ASCII tables (shift/caps), UK/US layout remap,
modifier tracking, press/release diffing, Stage 77 IME basics
(AltGr combos, dead keys, Ctrl+Shift+U hex entry), mouse
position/button/wheel tracking clamped to configurable screen
bounds, events emitted by callback.

Tranche 4d slice 1 (20 Dec 2026), sbc.rs + pcm.rs + hid_report.rs
each whole as its own component — the small pure codecs/parsers
opening tranche 4d (other pure engines). A Rattle userspace
library for LenaOS in userspace within Unix/Linux (Hurd-style);
no syscalls, no I/O.

## Provenance

- Source: `kernel/src/common/drivers/usb/hid_report.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  585 lines, md5 `f171a73fdcb82327251036b363acc7bf`
  (inventory figure 585 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 558 of
  the 559 body lines (27–585) are byte-verbatim in
  `src/lib.rt`, the other 1 documented non-verbatim (1 D4).
  The module doc (1–25) is summarised in the header.
- Deviations: D4 an `ensures` on `keycode_to_ascii` (keycodes
  >= 0x80 map to 0) plus `#[total]`. (D1/D2/D3/D5/D6 unused:
  no `alloc::` or cross-file references in the source, nothing
  stubbed or duplicated.)

## Limits and bugs preserved (honest list)

- Extended keys in unicode not ascii; UK #/~ unreachable;
  phantom/duplicate/release-state behaviour (see headline).
- Keypad usages (0x54+) and F-keys map to ascii 0 (events still
  emitted); Num Lock tracked/reported but has no mapping
  effect; GUI modifier bits ignored; right Alt is AltGr, never
  Alt; num lock defaults on, so MOD_NUM is set from the first
  event.
- Dead key + non-combining character emits the dead character
  and drops the current one; hex entry caps at 6 digits and a
  surrogate/control/out-of-range value emits nothing on finish;
  Esc cancels IME and is still emitted.
- Short reports silently ignored, extra trailing/reserved bytes
  ignored; mouse events always carry modifiers 0, button high
  bits masked, move precedes button events,
  `set_screen_dimensions` with a non-positive dimension ignored
  whole. One parser instance shares state across keyboards, as
  the source states.

## Files

- `src/lib.rt` — the translation (666 lines).
- `tests/differential.rs` — 18 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
