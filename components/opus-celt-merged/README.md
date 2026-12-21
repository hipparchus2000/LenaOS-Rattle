# opus-celt-merged

Merged crate for the five mutually-recursive opus-celt components
(alloc/energy/pvq/rate/synth), round 3 fix loop 20 Dec 2026. Bodies
verbatim, sibling paths rewritten. Originals are re-export shims.

Round 36 (21 Dec 2026, local only): proved-build preparation
following opus-silk / opus-silk-synth, unlocking opus-hybrid/video.
Crafted parameters and pub fields clamp to the coded domain
(identity on genuine frames), integer arithmetic saturates, float
state is finite-clamped (NaN -> 0, infinities -> bound). Contracts
in x-pair / `specs.z_in` / `specs.fin_le` form (`specs/Lib.antt`),
accumulator loop invariants in `proofs/Invariants.antt`, explicit
tactic answers in `proofs/Lib.antt`. Differential vectors in
`tests/differential.rs` (Jeff boundary method: limit-1/limit/
limit+1, seeded random, storage-type extremes); LenaOS regression
test `tests/rattle_round36_opus_celt_host_test.rs`. UNVERIFIED
until the VM proved build runs; loop-invariant field names follow
the bundle1/silk-synth generated naming and may need iteration
against the first VM log.

Attempt 3 (r36b log, 45 errors: 6 invariant + 39
tactic, 312 goals): missing invariant fields added
(loop-tell_frac, loop-c-2 x2, loop-j-5/6,
loop-j-2, loop-j-then-*), &mut slice lengths
now.x.old / now.work.old. Bodies shaped pdf/silk
style, mirrored in LenaOS (lenaos-bugfix
opus_celt_*.rs): clamp_i32/clamp_usize and
bound_f32/f64 helpers state bounds for the tactic,
float arithmetic through bound-guarded
fadd/fsub/fmul/fdiv (d* in synth), int->float
casts by exact halves / below 2^24, float->int
casts by IEEE bits, counters saturate, shift
amounts mask, decode_pulses closure and
quant_partition map become named fn / get()
matches, imdct_block_fft rebuilds its FFT plan
per call (vorbis precedent; cached plan twiddle
length unobservable -- perf cost, values
identical). Explicit grind answers for the
returns goals resting on clamp/bound ensures.
One clause corrected as false as stated:
band_cap ensures 9152 -> 9792 (genuine maximum,
LM3 stereo band 18; differential rows pin it).
No other clause weakened; ilog/max_pseudo/
Ctx::pulses2bits/interp_bits2pulses gained
ensures. Differential 20/20 and LenaOS host test
20/20 (overflow-checks on), preflight PASS.
UNVERIFIED until the VM proved build runs.

Attempt 4 (r36c log, 21 errors, all clause-shape):
clamp_i32 `lo ≤ hi` / `lo ≤ result × result ≤ hi`
resolved to the Nat operators against the ℤ (i32)
arguments in all four module copies (16 errors,
both passes) — restated as `specs.z_le`, an exact
constructor-case ℤ ordering in `specs/Lib.antt`
(z_between cannot state it: negative-lo call sites
-128/-2048/-60); clamp_usize keeps the ℕ form.
Invariant bounds on i32 accumulators (boost 10143,
total_boost 262144, _step 6) restated as
`z_in` (exactly 0 ≤ x ≤ n, maintained by the
bodies); energy loop-i-2 dropped its mis-assigned
`now.c` conjunct (c is the inner loop-c-2, still
stated). proofs/Lib.antt `from` lines hoisted above
the declarations, explicit clamp_i32 returns
answers added (z_le unfolded), z_le added to the
unfolding lines resting on clamp ensures. No clause
weakened; band_cap 9792 unchanged. Bodies
unchanged, so the LenaOS mirror
(lenaos-bugfix opus_celt_*.rs) needs no change —
clamp_i32 bodies verified identical both sides.
UNVERIFIED until the VM proved build runs.

Attempt 6 (r36d log, 11 errors: 3 invariant +
8 tactic-function): rate `psum` is i32 (ℤ), so
`now.psum ≤ 262144` in loop-rev_j / loop-rev_j-2
resolved to the Nat operators — restated as
`z_le now.psum (pos 262144)`, not `z_in`: psum can
go negative on crafted input (negative tmp against
negative thresh / cap-clamp), so 0 ≤ psum would be
false; `.min(262144)` on every update maintains
exactly psum ≤ 262144. Rate loop-j (the skip
`loop { let j = coded_bands - 1 … }`) has no carried
`j` field — invariant restated on the carried
`coded_bands`: 1 ≤ coded_bands ≤ 21 (starts at
end ≤ 21, decrements only from ≥ 2). No bound
weakened. Bodies unchanged, so the LenaOS mirror
(lenaos-bugfix opus_celt_*.rs) needs no change —
psum `.min(262144)` updates and the coded_bands
skip loop verified identical in opus_celt_rate.rs.
Remaining r36d errors are the 8 tactic-function
goal sets (alloc/energy/pvq x3/synth x3), untouched
by this slice. UNVERIFIED until the VM proved
build runs.

Attempt 6b (r36d log, tactic goals only; the
attempt-6 invariant slice untouched, not
reverted): the 8 functions' 52 goals
(alloc-decode_alloc_header 12,
energy-decode_coarse_energy 7,
pvq-renormalise_vector 2, pvq-decode_pulses 2,
pvq-quant_partition 1, synth-anti_collapse 9,
synth-imdct_block_fft 1,
synth-impl-CeltSynth-comb_segment 18) were
mostly false as stated against the abstract
specs -- icdf / sqrt_f32 / clamp_usize ensures
do not bound their results and the loop
invariants do not carry logp / tf_changed /
prev / coeffs values -- so bodies are shaped,
mirrored in LenaOS (lenaos-bugfix
opus_celt_alloc/energy/pvq/synth.rs; rate
untouched), identity on genuine values: casts
through clamp_i32, TF table reads through
get(), spread/trim through clamp_usize (new
alloc copy), boost/total_boost through
clamp_i32 at their invariant caps,
dynalloc_logp saturating_sub, energy/pvq/synth
float arithmetic through the bound-guarded
fadd/fsub/fmul/fdiv helpers (new energy fsub;
comb_segment's nested acc expression split into
single guarded operations, same operation
order), icdf capped before the i32 cast, qi
clamped to the laplace range before i32_f32,
decode_pulses iy write through get_mut,
quant_partition n2 capped at x.len(),
anti_collapse n0/n/base capped at 22/176/624
with the fill write through get_mut on a
saturating index and filled re-capped at 1600
each band, imdct_block_fft passes scratch[..m]
so the fft_plus length clauses hold (scratch
past m was never written). Explicit grind
answers in proofs/Lib.antt for the seven
remaining true-but-chained goals: alloc
returns (grind only the two branch records),
alloc loop-tell_frac / loop-i-4 preserved
(z_in/z_le unfolded), quant_partition
split_at_mut-x1 requires, anti_collapse
loop-j-2 / loop-i preserved (grind only the
loop/test/cap facts), imdct_block_fft
fft_plus requires. No clause weakened;
Invariants.antt unchanged. Differential 20/20
and LenaOS host test 20/20 (overflow-checks
on), preflight PASS (90 clauses, 0 errors).
UNVERIFIED until the VM proved build runs;
grind-only fact names (min-n, min-filled,
if-saturating_add-*) follow the r36d log naming
and may need iteration against the next log.

Attempt 8 (r36e log, 2 errors): anti_collapse
loop-i preserved named known.min-filled; the
generated record's in-scope fact is min-filled-2
(compiler suggestion) -- renamed, other fields
unchanged. rate-interp_bits2pulses had 14 goals:
13 overflow goals in the fine/PVQ split (den,
nclogn, offset, bits+offset, ebits, c*ebits,
MAX_FINE_BITS-ebits) plus the intensity
coded_bands+1-start sub, all false as stated
against the abstract context (EBANDS/LOG_N and
bits/ebits elements only i32-ranged there), so
the body is shaped with saturating ops, mirrored
in LenaOS (lenaos-bugfix opus_celt_rate.rs;
interp body verified identical both sides apart
from the ensures line), identity on genuine
values (den <= 353, LOG_N + log_m <= 60,
coded_bands > start). The remaining goal,
loop-_step preserved, is true as stated (z_in
_step 6 invariant plus _step < 6 test) and is
answered explicitly in proofs/Lib.antt with
z_in unfolded, grind only the loop/test facts.
No clause weakened; Invariants.antt unchanged.
Differential 20/20, LenaOS round-36 host test
20/20 and opus_celt_rate host test PASS 66169
checks (overflow-checks on), preflight PASS
(90 clauses, 0 errors, 0 warnings). UNVERIFIED
until the VM proved build runs.

Attempt 10 (r36f log, 1 error): rate-interp_bits2pulses
had 5 goals, all in the fine/PVQ split and false as
stated against the abstract context (channels/n bounds
invisible there; genuine c in 1..=2, n > 1 so den >= 2,
extra_fine <= 8): overflow_add-offset (offset +=
den<<BITRES>>2), overflow_add-offset-then-
saturating_add-saturating_mul{,-2} (offset += nclogn>>2
/ >>3), nonzero_div-ebits (ebits/den),
overflow_mul-extra_bits (extra_fine*c). Body shaped
saturating/guarded (offset saturating_add x3,
ebits/den.max(1), extra_fine.saturating_mul(c)),
mirrored in LenaOS (lenaos-bugfix opus_celt_rate.rs;
interp body verified identical both sides apart from
the ensures line), identity on genuine values. No
clause weakened; proofs/Invariants unchanged.
Regression: allocation fine-split boundary/seeded/
extremes check added to tests/differential.rs and
LenaOS tests/rattle_round36_opus_celt_host_test.rs
(limit-1/limit/limit+1, i32/usize extremes, 300-case
seeded sweep, allocation invariants). Differential
21/21, LenaOS round-36 host test 21/21 and
opus_celt_rate host test PASS 66169 checks
(overflow-checks on), preflight PASS (90 clauses,
0 errors, 0 warnings). UNVERIFIED until the VM
proved build runs.
