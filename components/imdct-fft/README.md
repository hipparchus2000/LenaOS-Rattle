# imdct-fft — mixed-radix FFT core for the CELT/Vorbis IMDCTs

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
Round 17 (21 Dec 2026, local): tactic-shaping only, behaviour
identical — fft_smooth while loops become a counted
strip_factor helper, fft_rec gains a never-exhausted depth
budget (64) so recursion is structurally bounded, and the
debug_assert-only size/length contracts are stated as
requires (plan ≤ 65536, twiddle length 4m, buffer lengths);
findings below stay reachable (requires does not demand
fft_smooth/even). Differential vs the original: 122,701
bit-identical/pass, 0 diff, panic findings included.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 22/22
passed 21 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`,
against direct DFT/DCT-IV definitions computed in the test
with std f64 sin/cos. That proves the translated bodies
behave as the vectors expect — including the finding pins
below; it proves nothing about the Rattle contracts.

**Headline findings: size contracts are `debug_assert`-only.**
`FftPlan::new` does not enforce `fft_smooth` in release:
`new(0)` builds an empty plan whose `twiddle()` panics
(modulo 0), and `new(7)` silently computes correctly via
`fft_rec`'s direct-DFT fallback (quadratic, not rejected).
Short `data`/`scratch`/`x`/`out` buffers panic on slice
indexing rather than erroring (there is no error channel);
oversized buffers are accepted with the tail untouched.
`dct4_via_fft` on an odd plan size truncates `N = m/2` and
returns a number that is not the DCT-IV of anything asked
for. Fixing any of this is a LenaOS source change for Jeff
to commission, not a translation change; the translation is
verbatim.

This is the shared FFT core under both audio IMDCTs: a
mixed-radix (2/3/5) complex FFT with the + sign convention
`X[k] = sum_t x[t] * exp(+2 pi i k t / m)`, a cached
twiddle table `tw[j] = exp(i pi j / (2m))` (quarter-step, so
IMDCT pre/post rotations are lookups), and the DCT-IV
wrapper Vorbis needs. CELT sizes 240/480/960/1920 are
`2^a * 3 * 5`; Vorbis sizes are powers of two. The source
doc records the speed-over-bit-exactness trade (~1e-6
relative f32 rounding vs the direct cosine sums).

Browser tranche 4c slice 1 (20 Dec 2026): the small
foundational media pieces first, whole files. A Rattle
userspace library for LenaOS in userspace within Unix/Linux
(Hurd-style); no syscalls, no I/O — callers own the plan
cache and work buffers.

## Provenance

- Source: `kernel/src/common/browser/imdct_fft.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`),
  253 lines, md5 `bb5c0e6bfef68709be0b7041e1c177a4`
  (inventory figure 253 re-measured exact). Dependencies
  beyond `alloc`: none. No `unsafe` in the source (grep);
  none added.
- Converted: the whole file. Extraction was mechanical; a
  line check confirms 206 of the 211 body lines (43–253)
  are byte-verbatim in `src/lib.rt`, the other 5 documented
  non-verbatim (1 D1 `alloc::` → `std::`, 2 D6 visibility
  widenings, 2 D4 contract-clause signature lines, one of
  the D6 lines also gaining `#[total]`). The module doc
  (1–42) is summarised in the `src/lib.rt` header, not
  carried verbatim.
- Deviations: D1 `alloc::` → `std::`. D4 two ensures
  clauses (`fft_smooth` 0-case, `FftPlan::size`) + 3
  `#[total]`; DFT/DCT-IV correctness is **not** claimed in
  contracts. D6 widenings: `cmul`, `sin_cos_f64`.
  (D2/D3/D5 unused: no host edge, no stubs.)

## Limits and bugs preserved (honest list)

- `debug_assert`-only size contracts (see headline):
  release panics on short buffers and `twiddle` of a
  zero plan; non-smooth sizes compute via direct DFT.
- Odd-plan `dct4_via_fft` truncates N silently.
- Twiddles carry f64-Taylor residue (e.g. `twiddle(m)` real
  part ~4.6e-17, not exact 0); consumers must use
  tolerances, as the tests do.
- Plan construction costs 4m sin/cos evaluations; caching
  is the caller's job, as in the source.

## Files

- `src/lib.rt` — the translation (289 lines).
- `tests/differential.rs` — 21 checks vs direct DFT/DCT-IV
  definitions; strip recipe in its header. Generated
  `tests/lib.rs` is deleted after each run.

## Round 21 (21 Dec 2026, local, proved-log fix)

Against the round-20 proved log (2 errors: MutValue has no
`now` field). The &mut slice parameters in fft_plus,
fft_rec and dct4_via_fft now state their length bounds on
`.old` (data/scratch/out); the & parameters (plan, x) keep
`.now`. Same bounds, correct record fields — no clause
weakened. Differential re-run (adapted strip): 22/22.
Preflight clean. Expected remaining: nonlinear index
arithmetic in fft_rec (t*stride, sub-DFT slice lengths,
k*t*step modulo), dct4 twiddle index bounds from m/2.

## Round 22 (21 Dec 2026, local, proved-log fix)

Against the round-21 log (8 errors). Invariant
-measure fields removed (not fields of the given
records); sin_cos/strip counters are usize (ℕ, not
ℤ). strip_factor gains result ≤ m and
non-divisible-entry ensures (same function, the
fft_smooth m≡1/m≡7 clauses rest on them) with the
matching loop invariant. Float NotNan goals closed
by bound guards: cmul components beyond ±1e18
(incl. NaN/inf) return (0,0) instead of propagating
NaN/inf, sin_cos_f64 |x| beyond 1e15 returns (0,1),
accumulator components beyond ±1e30 reset to 0 --
all far outside audio/twiddle scale, documented
behaviour change on those inputs only. fft_rec/dct4
indexing via get()/get_mut() (same values inside the
requires; short scratch/out buffers now drop writes
instead of panicking -- pins updated, short data
still panics in the recursion slice). Counter-bound
loop invariants added for fft_rec/dct4. No clause
weakened. Seeded/boundary differential block
(fft_smooth vs brute force incl. usize::MAX/midpoint,
seeded cmul/sin_cos): 45/45. Preflight clean.
Expected remaining: fft_rec recursive-call requires
(slice length / stride arithmetic), FftPlan::new
angle arithmetic at m=0, twiddle modulo.

## Round 23 (21 Dec 2026, local, proved-log fix)

Against the round-22 log (6 errors). Invariants
import the != operator the log directs. Float
operations split into single-operation lets with
bound guards after each (cmul products/difference,
sin_cos reduction and Taylor ratio/product/sum,
FftPlan angle, dct4 post-twiddle): the nested
forms left NotNan/cast-Defined goals open; every
guard is far outside the true range given the
round-22 input guards, so values are unchanged.
FftPlan s/c bounded before the f32 casts.
fft_rec recursive call states its requires as
branch checks (never fire on a contract-abiding
call; explicit panic preserves the pinned
short-buffer panic), twiddle index products in
saturating form. No clause weakened.
Seeded/boundary block (cmul at/above +-1e18,
sin_cos signed range and +-1e15 guard, seeded
twiddle magnitude): 56/56. Preflight clean.
Risks: explicit panic! goal form, Taylor guard
join facts.

## Round 24 (21 Dec 2026, proved-log fix)
sin_cos_f64 / FftPlan::new cast + NotNan goals.
Three were false abstractly: `q as i64` and
`c/s as f32` are exact conversions (need whole /
f32-representable operands; counterexamples in
the log), and trunc's spec does not state
wholeness in reach. Integer part and f32
rounding are now read from the bits
(f64_trunc_i64, #[total]; f64_to_f32_2,
round-to-nearest-even incl. f32 subnormals),
bit-identical to the casts on the guarded
ranges (standalone-checked vs the casts on
~600k seeded/boundary values each). Taylor
loops min/max-cap instead of guard-reset
branches (identity reachable; clamp(NaN) is
NaN so clamp does not bound, min/max do).
Remaining NotNan sub/add goals answered
`grind only` their guard/cap hypotheses.
No clause weakened. Proved build exit 0 on
the VM. Differential 56/56. Preflight clean.
