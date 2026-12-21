# Contracts — accessibility state machine (slice 4)

**PROVED 21 Dec 2026 (round 12)** — bazel proved target
`//accessibility-state-machine/proved:accessibility_state_machine`
exit 0 on the Rattle VM. The clauses in `src/lib.rt` use the
documented Rattle shape —
`requires`/`ensures` with an AnTT proposition, `result`,
`self.old`/`self.new`, `≡`/`×`/`→` — but the exact AnTT syntax,
the `specs.*` predicate names, and whether multiple `ensures`
clauses conjoin as written must be confirmed against the real
toolchain before any of this is called a proof. What *is* checked
today: the contract-stripped code compiles as plain Rust and
passes 60 differential vectors against the LenaOS source
behaviour (`tests/differential.rs`).

## The mic gate (the headline property)

`capture_allowed(explicit)` is the one gate every capture path
funnels through in LenaOS (`capture_utterance_backend` explicit,
`capture_background_ms` background, webcam explicit). Translated
truth table, exactly as the source implements it:

| muted | explicit | armed | mode      | result |
|-------|----------|-------|-----------|--------|
| yes   | either   | either| any       | Err "microphone muted by privacy switch…" |
| no    | yes      | either| any       | Ok |
| no    | no       | yes   | WakeWord  | Ok |
| no    | no       | no    | any       | Err "background capture refused…" |
| no    | no       | yes   | Off / PTT | Err "background capture refused…" |

Contract clauses on `capture_allowed` / `begin_capture` state
this in both directions (Ok ⇒ unmuted, and background Ok ⇒ armed
∧ WakeWord; muted ⇒ Err; background ∧ ¬armed ⇒ Err; background ∧
mode≠WakeWord ⇒ Err), plus accounting: Err increments
`captures_refused` by exactly 1, Ok changes nothing.

**Correction to the plan's shorthand:** `docs/PLAN.md` slice 4
says "mic capture only in Listening/Push-to-talk states". The
shipped code deliberately allows *explicit* capture in Off mode
(`ai listen`, `audio record` — user pressed something), and
restricts only *background* capture to armed WakeWord. The
contracts here state the shipped property, not the shorthand.
If Jeff wants the stricter property, that is a LenaOS behaviour
change first, then a re-translation — not a contract edit.

## Indicator = gate state

`indicator()` clauses: muted ⇒ `MicMuted`; unmuted ∧ capturing
⇒ `ListeningNow`; `ListeningNow` ⇒ capturing ∧ unmuted; and the
three mode labels when unmuted and not capturing. Note the
honest limit (quirk Q2): the gate is checked at capture *entry*.
Muting mid-capture flips the indicator to MIC MUTED while that
capture runs to completion — the indicator never claims
"LISTENING NOW" while muted, but it also does not stop an
in-flight capture. A continuous-gate property would need the
capture loop itself in scope; it is not in this slice.

## Mode transitions

- `set_listen_mode`: Ok ⇒ mode = requested, armed ⇔ WakeWord,
  consent recorded if requested ≠ Off, mute untouched.
  Err ⇒ was muted ∧ requested ≠ Off, and state wholly unchanged
  (a refusal is not a partial transition).
- `cycle_listen_mode`: result is the new mode; muted ⇒ Off.
- `set_mic_muted`: only the mute flag changes; mode and arming
  survive (unmute resumes the chosen listening).
- `set_wake_armed`: arm+unmuted ⇒ WakeWord∧armed; arm+muted ⇒
  disarmed (quirk Q5, fails closed); disarm ⇒ disarmed, and
  WakeWord drops to Off while push-to-talk is left alone.
- `poll_decision`: CaptureWindow ⇒ WakeWord ∧ unmuted (and the
  capture still re-passes the gate via `begin_capture(false)`).

## Wake phrase, counters, GGUF lifecycle

- `set_wake_phrase`: Ok ⇒ stored phrase is 3–24 chars;
  Err ⇒ state unchanged. (Filter/trim semantics are pinned by
  differential vectors; a full functional contract needs an
  AnTT spec of filter+trim — `specs.*` TODO for slice 0.)
- `note_wake_window` / `note_capture_start`: each counter
  increments by exactly 1 (modulo u64 wrap, matching atomic
  `fetch_add`; the `+ 1` in clauses is over mathematical
  integers and will need a no-wrap side condition or a
  wrapping spec in real AnTT).
- `is_detection`: true ⇔ score < 850 milli (Rust: `< 0.85`).
- `autoload_plan`: LLM ⇔ both files present; Whisper/Piper
  only when listening; Piper only with reader voice.
- `idle_unload_poll`: autoload ⇒ never; never-used ⇒ never;
  Some ⇒ idle ≥ configured minutes and the timer is reset so
  it fires once. Eviction contents (quirk Q4: Whisper always)
  are pinned by vectors, not yet by clause.
- `set_idle_unload_min`: result always in 1..=120.

## Not contracted (host obligations)

Serial log lines, reader announcements, settings saves,
template invalidation on phrase change, actual model
preload/evict, actual capture, and the DTW spotter's
false-accept rate are host behaviour. The translation returns
the same errors/plans the Rust acts on; proving the host acts
on them is integration work for when a Rattle LenaOS exists.
`load_setting` (boot restore, quirk Q3) is vector-pinned only.
