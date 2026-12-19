# ai-math

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape, differential vectors not yet run against it.
Never present this slice as verified.

Next-tranche component (19 Dec 2026): the inference engine's
small float helpers (no libm in the kernel) as a Rattle
userspace library.

## Provenance

- Source: `kernel/src/common/ai/math.rs` in LenaOS
  (`~/workspace/lenaos-beta/repo`), 145 lines, zero
  dependencies, no allocation, pure functions.
- Converted: `floor_f32`, `sqrt_f32`, `f16_to_f32`, `exp_f32`,
  `sin_cos_f32`, `ln_f32`, `silu` — verbatim bodies/constants,
  whole file, including the M4/#87 subnormal-exponent fix.
- Stubbed/omitted: nothing.
- Quirks preserved: floor exact only for |x| < 2^31 (contract
  `requires` says so); sqrt(negative) = 0, ln(non-positive) =
  −inf (never NaN); exp clamps outside ±80. Float contracts
  are restricted to finite in-range claims — whether AnTT can
  state float bounds at all is a VM-session question; if it
  cannot, these clauses become vector-pinned properties, which
  is a finding to record, not paper over.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 28 vectors against libm/Python
  reference values at the source's stated tolerances (exp
  ~1e-4 rel, sin/cos ~1e-6, ln ~1e-7, sqrt ~1e-6 rel), f16
  conversions exact incl. subnormal boundaries, inf/NaN/−0,
  and the clamp/quirk cases. Not yet run against this
  translation.

## Compile-later checklist (VM session)

1. Confirm AnTT float-clause support + syntax; adjust syntax,
   not semantics.
2. `rattle build --unproved`, then proved; record weakenings.
3. Run `tests/differential.rs` (strip recipe in its header).
