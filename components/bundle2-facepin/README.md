# bundle2-facepin — face+PIN unlock decision core and enrolment

**PROVED, round 27 (21 Dec 2026)** — VM
`bazel build //bundle2-facepin/proved:bundle2_facepin`
exit 0 (`~/bundle2-facepin-r27d.log` on the VM;
baseline 22 errors, first fix `length result` ->
`length (result.now)`, then 3 errors: luma stepwise
guarded sums, dim_f32 ensures + side_f guard,
liveness closures -> match + sanitised centroids).
Unproved variant also builds exit 0.
Differential tests against contract-stripped Rust
(overflow-checks on): **145/145** (28 original +
Jeff boundary limit-1/limit/limit+1, seeded random
3 good/2 above/2 below, storage-type boundary/
midpoint checks: u32 dims incl. MAX/2/MAX-1/MAX,
f32 centroids/elements incl. NaN/inf/MAX, PIN/user/
frame/template lengths, dx threshold, i16
quantisation extremes, hex round-trips).
Preflight (`tools/preflight/preflight.py
bundle2-facepin`): **PASS, 10 clauses, 0
errors/warnings** — contract lint only.
No clause weakened or corrected; 9 fin_le bounds
ensures added (san_tpl/clamp_big/unit/clamp255/
san_255/dim_f32/sqrt_f32/luma_at/chan).

Round 27 tactic (as bundle2-wallpaper round 25):
counted loops everywhere with
`proofs/Invariants.antt` (counter bounds + float
accumulator bounds), literal float guards with
`specs/Lib.antt` fin_le ensures, saturating/
clamped arithmetic, bit-truncation instead of
float->i16 cast, ai-math normalised-Newton
sqrt_f32 (input capped 2^30), host block trimmed
to the surface used (boot-disk, hex/kv, rng,
vault, image stub; net/tcp/udp/b64/notify/music/
DH/ECDSA stubs removed).

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/facepin.rs`, 430 lines, md5
`ed3e5b86c7884e285bd0cf4168ad146f`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS, recording image stub, deterministic
crypto stubs; AEAD/PBKDF2 stubs are consistent
fakes, not cryptography), D4 ensures clauses.
Sibling bundle2 modules are boundaries; each is
converted as its own component in this slice.

## Real bugs found, reproduced before fixing

All reproduced in contract-stripped Rust with
overflow-checks on, fixed in Rattle and merged to
LenaOS `kernel/src/common/bundle2/facepin.rs`
(GUID line preserved), regression test
`tests/rattle_r27_facepin_host_test.rs` in LenaOS
(84 checks, PASS; cargo check kernel PASS):

- `features_from_pixels` w*h u32 overflow panic at
  65536x65536 (wrap would pass the length check and
  index out of bounds). Fix: dims capped 16384,
  u64 area check.
- Sampled-mean divisor was (side/4)^2 but
  step_by(4) takes ceil(side/4) samples per axis:
  mean_luma 125.0 vs true 80.0 at side 17, centroid
  weights distorted. Fix: true sample count.
- `liveness` with empty templates: change = NaN
  (0/0), both band comparisons false, liveness
  PASSED on centroid travel alone. Fix: templates
  exactly 1024, centroids finite in [-2, 2], frames
  capped 64.
- `enrol` accepted NaN templates (norm NaN is not
  < 0.1), short templates silently zip-truncated,
  and a user containing '=' or newline corrupted
  the kv file (enrolled_user read back None). Fix:
  all rejected; user 1-64 chars, frames capped 64.
- `handle_command verify` mapped any unknown
  challenge word to Centre. Fix: rejected.

## Findings pinned, not fixed

- Photo-spoof caveat is in the source header: no depth/IR, video replay or a moved photo can pass the face leg; PIN is the real secret. No attempt limit/lockout in this file: verify can be retried indefinitely (each try costs PBKDF2 at the vault edge).
- decide() matches the best frame, so one good frame among many carries the match leg; liveness change band is mean-absolute template change 0.0008..0.08 with centroid thresholds dx 0.04 / nod 0.03.
- similarity() is a raw dot product with no normalisation of its inputs: non-unit templates can score above 1 (enrolled/frame templates are unit-norm by construction; Rattle form sanitises elements to [-2, 2] and clamps the sum to [-4096, 4096]).

## Files
- `src/lib.rt` — translation (1091 lines).
- `tests/differential.rs` — 145 checks, strip recipe in header.
- `proofs/Invariants.antt` — counted-loop invariants.
- `specs/Lib.antt` — fin_le float contract vocabulary.
