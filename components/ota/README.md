# ota — Signed OTA verify/apply/rollback

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **37/37 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py ota`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/ota/mod.rs`, 627 lines, md5
`e47fe00c74c00c3d3ba13b7e65d38624`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
570 of 596 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Boot-disk streaming FS, SHA-256, ECDSA verdict, heap and flush are host boundaries; packages are built in tests with the boundary digest so parsing/apply logic is exercised end to end.

## Findings pinned, not fixed

- Only four paths are protected: a signed package may
  overwrite e.g. /COOKIES.TXT, /WEBSTOR.TXT, /JOBS.TXT or
  /MANIFEST.TXT. Duplicate entry paths in one package are not
  rejected. Version monotonicity is checked only when state
  is `good` -- a rolled-back/none state with a recorded
  version accepts a downgrade without force, and a malformed
  version in the state file parses as 0.
- Newly-added files get no backup, so rollback leaves them in
  place (state lists only backed-up files). The trust root is
  a plain key file on the boot disk (source states the limit:
  no secure boot, disk writers can replace key or kernel).
  `ota verify` does not check version monotonicity.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 37 checks, strip recipe in header.

## Round 21 (21 Dec 2026, local, proved-log fix)

Against the round-20 proved log (1 error: `∧` not in scope).
Clause fixes: `∧` → `×` in verify_package_streaming, and the
same-class `Vec<u8>` binder in hex_decode → `List ℕ` (not yet
reported; contracts stopped at the first clause). Invariants:
hex_decode carries `length out ≡ pair` and trimmed-length ≤
input length; verify carries `length entries ≡ _ei` with the
count bounds (the ensures rests on it); apply_entry's comps
invariant drops `.now` on the Vec local. Body shaping, all
value-identical: valid_update_path via strip_prefix (no
path[1..] slice goal), backup_path via get() at the rfind
index, host SHA stub counted in usize, StreamReader
read_exact saturating guard (a seek past EOF could overflow
pos+len — host-stub only, same Err), storage flush marked
#[unconfined] (lock-counter stub; callers already unconfined).
No clause weakened. Differential re-run (adapted strip):
53/53. Preflight clean. Expected remaining: chunk-loop
remaining/want arithmetic in verify, format-length in
backup_path's ensures, load_key slice goals if the length
check does not discharge them.

## Round 22 (21 Dec 2026, local, proved-log fix)

Against the round-21 log (6 errors, all slice-fit /
loop-init). hex_decode gains a never-firing
trimmed-length guard (the loop-pair init fact);
verify/apply_entry chunk slices get never-firing
want ≤ buf.len() guards plus buf-length/first4_len
loop invariants, first4 copy via get_mut/get;
apply_entry path components via get(1..); hex prefix
prints via get(..16); StreamReader copy via get()
with saturating pos. Same values on reachable paths;
empty entry path no longer panics. No clause
weakened. Seeded/boundary differential block
(entry-count 15/16/17, seeded payloads, chunk ±2):
61/61. Preflight clean. Expected remaining:
remaining/want arithmetic, backup_path format
length, load_key slices.

## Round 23 (21 Dec 2026, local, proved-log fix)

Against the round-22 log (1 error): the chunk
loop's init goal needed buf length, which the
outer entry loop invariant did not carry.
loop-_ei now states length buf == 65536 (init
from vec![0; CHUNK], preserved through the
chunk loop's own invariant). No clause weakened,
no code change. Boundary block (entry sizes
0/1/65535/65536/65537): 66/66. Preflight clean.
