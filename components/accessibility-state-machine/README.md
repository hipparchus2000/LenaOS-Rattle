# accessibility-state-machine

> **Update 19 Dec 2026 (evening):** body compiled unproved on the
> bootstrap VM; contract vocabulary transcribed (`types.*`,
> `specs/Lib.antt`), still UNVERIFIED. See `../../docs/CONTRACT-FIXES.md`.

**UNVERIFIED — translated, not compiled or proved with Rattle.**
The Rattle bootstrap needs a ≥32 GiB x86-64 Linux machine
(`docs/PLAN.md` slice 0); until then this is a Rust-dialect
translation with contract clauses in the documented shape,
checked only as plain Rust against differential vectors.
Never present this slice as verified.

Slice 4 of LenaOS-Rattle: the accessibility listen / wake-word
state machine and the microphone privacy gate — the component
whose contract is Jeff's privacy property: background capture
only in armed wake-word mode, mute beats everything, and the
taskbar indicator tells the same story as the gate.

## Source translated (as-is)

LenaOS at commit `05ac45b` (19 Dec 2026, "Beta 1.01
accessibility"; source was complete, so this is a translation
of shipped code, not of the plan alone):

- `kernel/src/common/platform/accessibility.rs` — listen mode
  (off / push-to-talk / wake-word, default "Computer"), wake
  phrase validation, first-enable consent, indicator text,
  GGUF autoload + idle-unload policy, wake counters, settings
  lines for the listen keys.
- `kernel/src/common/platform/bundle1.rs` §5 — mic mute, wake
  arming, `capture_allowed` gate, capture accounting.
- `kernel/src/common/drivers/audio/mod.rs` — the explicit and
  background capture entry points that funnel through the gate
  (composed here as `begin_capture`).
- `kernel/src/common/ai/wake.rs` — poll decision, 1600 ms
  window, 100 ms gap / 30 s error backoff, detection threshold
  0.85. The DTW template spotter itself is **not** in this
  slice; only its gate-facing decisions are.
- `docs/ACCESSIBILITY.md` — the shipped plan.

Out of scope (rest of accessibility.rs, later slices if
wanted): reader announcements, braille, sticky/slow/dwell/
switch/magnifier, serial command parsing, desktop drawing.
Locale: the indicator strings are hard-coded English in the
Rust with no i18n catalogue entry (checked `i18n.rs` /
`i18n_table.rs`); translated as-is, localisation is slice 1's
catalogue work plus a LenaOS change.

## Files

- `src/lib.rt` — the translation. Kernel globals become one
  `ListenState` value; side effects (log, announce, save,
  preload/evict, capture) become returned errors/plans for
  the host; no allocation (24-byte phrase buffer, caller
  buffers for text); every function intended `#[total]`.
- `CONTRACTS.md` — the mic-gate truth table, what each clause
  claims, what is only vector-pinned, host obligations.
- `tests/differential.rs` — 60 vectors run as plain Rust with
  contract clauses stripped (reproduction steps in its
  header). Passing 60/60 on 19 Dec 2026.

## Quirks preserved, not fixed

A translation that silently fixes is a fork. These shipped
behaviours are preserved and flagged for Jeff as LenaOS
questions, in `src/lib.rt` as Q1–Q5:

- **Q1** Explicit capture works in Off mode; only background
  capture is restricted. (The plan's contract shorthand said
  otherwise — see CONTRACTS.md.)
- **Q2** Muting doesn't change mode/arming; muting
  mid-capture shows MIC MUTED while that capture finishes.
  The gate is an entry check, not continuous.
- **Q3** Boot restore (`load_setting`) bypasses mute/consent/
  phrase-filtering; `mic_muted=off`/`wake_armed=off` lines are
  no-ops (loader only acts on `=on`). Gate still fails closed.
- **Q4** Idle unload evicts Whisper even in wake-word mode,
  although the Rust comment says wake mode keeps it.
- **Q5** A refused `privacy wake on` while muted clears the
  arming flag even if mode is WakeWord (mode/flag desync;
  gate requires both, so it fails closed).

## Compile-later checklist (slice 0 machine)

1. Confirm crate layout for Rattle (`src/lib.rt`? `specs/`
   folder for AnTT predicates?) against anthropics/rattle
   `tests/outside` pattern; adjust paths, not semantics.
2. Confirm AnTT clause syntax: multiple `ensures`, enum
   equality, `specs.is_ok/is_err/is_some`, field access on
   `self.old/self.new`, counter `+1` vs u64 wrap.
3. `rattle build --unproved` first (guarantees nothing),
   then proved; record proof time and any clause that had
   to weaken. A weakened clause is a finding, not a fix.
4. Re-run `tests/differential.rs` vectors against the Rattle
   build's behaviour, not just the stripped Rust.
