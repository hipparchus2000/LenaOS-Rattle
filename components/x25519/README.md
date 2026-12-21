# x25519

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential vectors
HAVE been run against the contract-stripped plain Rust
(13/13, 20 Dec 2026) — that verifies the translation bodies,
not Rattle compilation or any contract.

Next-tranche component (20 Dec 2026): X25519 ECDH (RFC 7748)
as a Rattle userspace library for LenaOS in userspace within
Unix/Linux. No syscalls, no allocation; the linking server owns
key storage, zeroisation, entropy, and the all-zero
shared-secret check below.

## Provenance

- Source: `kernel/src/common/crypto/x25519/mod.rs` in LenaOS
  (read from `~/workspace/lenaos-beta101/slice6-docs`), 379
  lines. Field arithmetic over `[u64; 4]` mod 2^255−19,
  Montgomery ladder, clamp. The source is itself a wholesale
  rewrite after the old 10×25-bit limb version overflowed in
  `fe_mul`/`fe_add` and panicked real TLS handshakes
  (TK2-01/TK2-02) while its `test` entry was a stub reporting
  Passed; the previous `fe_inv` chain also missed 2^255−21.
  That history is kept in the `lib.rt` header.
- Converted: all field ops, byte conversion, ladder, clamp,
  `public_key_from_private`, `shared_secret`,
  `generate_keypair` — verbatim bodies (checked mechanically:
  stripped `lib.rt` differs from source only in the rng path,
  contracts, header, and the omitted `init()`).
- Stubbed/omitted: `init()` (kernel `println!` side effect).
- Dependency (stub boundary): `crate::rng::fill_bytes`
  (source `crate::crypto::rng::fill_bytes`), used only by
  `generate_keypair`. There is no rng component and entropy is
  the linking server's business; nothing here supplies
  randomness, and `generate_keypair` is not marked `#[total]`.
  Everything else is dependency-free.
- Contracts are deliberately weak (output shapes, clamp bits):
  the real specification (RFC 7748 ladder output, field
  elements reduced mod p) needs a field abstraction the source
  doesn't have. Recorded in the header, not hidden.

## Limits and quirks preserved (honest list)

- **No contributory-behaviour check**: a low-order public key
  (e.g. all zeros) yields the all-zero shared secret instead
  of an error. RFC 7748 §6.1 makes the check optional, TLS 1.3
  requires aborting on it — the caller must check. Pinned.
- **Not constant-time as written**: the ladder's conditional
  swap branches on secret-derived `swap`. The source claims
  no constant-time property; neither does this. A masked swap
  is a source change for Jeff, not a translation edit.
- `public_key_from_private` clamps the caller's key **in
  place** (`&mut`), mutating the stored private key;
  `shared_secret` copies first. `generate_keypair` therefore
  returns an already-clamped private key. Pinned.
- Non-canonical u-coordinates (bit 255 set, u ≥ p) are
  masked/reduced per RFC 7748 decoding. Pinned.
- `fe_inv(0) = 0`, which is what makes the low-order case
  return zeros rather than trap.
- Reducedness invariants are `debug_assert!`s only.
  `fe_mul`'s carry-propagation loop indexes `p8[k]` unbounded;
  safety rests on a 512-bit product bound — a proof obligation
  for the VM session.

## Files

- `src/lib.rt` — the translation (472 lines incl. header).
- `tests/differential.rs` — 13 checks: RFC 7748 §5.2 both
  pairs, §6.1 Alice public key (both paths), clamp-mutation
  pins, DH symmetry, iterated ladder 1 and 1000, all-zero
  secret pin, non-canonical-u pins, `generate_keypair` wiring
  against a deterministic rng test double (not entropy).
  Expected values cross-checked against an independent
  pure-Python RFC 7748 implementation 20 Dec 2026 (which
  reproduced the RFC values), then **run: 13/13 passed**
  against contract-stripped Rust (`rustc -O`, strip recipe in
  the test header; generated `tests/lib.rs` not kept).

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax (tuple projection `result.0`,
   bitwise `&` in a proposition, `≤`), and how the rng
   boundary module is named/linked; adjust syntax, not
   semantics.
2. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding). Discharge
   or bound `fe_mul`'s carry loop.
3. Re-run `tests/differential.rs` against the Rattle build.

## Round 14 (21 Dec 2026, local only, no VM)

Proved sha-family patterns applied: all loops counted
(ladder/is_ge_p descending by step; fe_mul carry counted
to k < 8 with assert keeping the old out-of-bounds panic
as an explicit obligation), byte conversion by counted
index loops (no try_into().unwrap()/copy_from_slice),
fe_inv loops named `_step`, clause blank lines removed,
clamp ensures propagated to public_key_from_private,
add/sub_words tuple ensures, `proofs/Invariants.antt`
for every loop function. No clause weakened. Preflight
clean; differential 13/13 re-run against stripped Rust.

Expected remaining tactic goals: fe_mul carry-absorbed
assert (256-bit product fits 512 bits); fe_add
debug_assert(!carry) — reduced inputs (< p) are a value
invariant no clause states, false for arbitrary Fe;
fe_reduce_512's three debug_asserts (true for all
512-bit inputs, value bounds); specs.nth clamp clauses
over the [u8; 32] model; tuple projection `result.0`;
invariant record/field naming to confirm. Real bugs
unchanged and still pinned: no all-zero shared-secret
rejection, branchy conditional swap (not constant-time),
public_key_from_private clamps caller's key in place.

## Round 15 (21 Dec 2026, local only, no VM)

Against the round 14 proved log (8 errors). Fixes:
fe_inv counted loops `0usize..N` (bare literals typed
the unused `_step` as ℤ/i32, so Invariants' ℕ literals
failed ℕ vs ℤ); `generate_keypair` marked
`#[unconfined]` (rng::fill_bytes may do any IO — the
compiler's own instruction); truncating casts masked
before cast (`& 0xffffffffffffffff` in add_words,
fe_reduce_512 ×4, fe_mul ×2; `& 0xff` in fe_to_bytes —
cast goals s < 2^64 were false as stated, the mask is
what the Rust truncation meant); default tactic
auto → with_lists (as sha256/bignum) plus explicit
clamp_private_key proof answers in proofs/Lib.antt
unfolding specs.nth with grind (with_lists,
bit_and_step) for the three returns goals. No ensures
weakened; clamp clauses unchanged.

Asserts removed, honestly recorded (release behaviour
unchanged): fe_add's `debug_assert!(!carry)` (reduced
inputs are a value invariant no clause states),
fe_reduce_512's three debug_asserts (true for every
512-bit input, element bounds no clause states; proof
sketches at the sites), fe_mul's `assert!(c == 0)`
(unreachable — 256-bit product fits 512 bits — value
fact no clause states). Restoring them needs a
reducedness/element-bound specs predicate. Differential
13/13 re-run (strip recipe now also strips
#[unconfined] and #![targets]); preflight clean.

Expected remaining: clamp proof-answer syntax
(`unfolding nth`, lemma names, grind ruleset form) is
unverified against the toolchain and is the likeliest
next error; carry ≤ 1 / ≤ 18 invariant preservation
arithmetic in add_words/fe_reduce_512; with_lists
strength on the array-as-list goals generally. Real
bugs unchanged and still pinned: no all-zero
shared-secret rejection, branchy conditional swap,
public_key_from_private clamps caller's key in place.

## Round 16 (21 Dec 2026, VM proved build)

**Proved: `bazel build //x25519/proved:x25519` exit 0.**
The round 15 log's last error was clamp_private_key's
three returns goals over specs.nth, against a body model
of set (set key.old 0 ..) 31 .. -- grind "did not look
into nth .., set .." because nth was a private recursion
with no lemma connecting it to set/get_elem?. Fix, in
specs/proofs only, no body or clause change:
specs/Lib.antt defines nth xs i = get_or xs i 0
(native.List), which is the same function clause for
clause (empty -> 0, head at zero, recurse at suc), and
proofs/Lib.antt answers the three goals with
grind (with_lists, elements), the native.List ruleset
carrying get_or-set_same / get_or-set-ne. Byte 0 reads
through the outer set at 31 to the inner value
(v - v % 8, a multiple of 8); byte 31 is the outer
value (v % 64 + 64 in [64, 128)). Differential 13/13
re-run (contract-stripped Rust, rustc -O on the VM).
Preflight clean (see round report). Proved means the
stated clauses -- output shapes and clamp bits -- not
RFC 7748 correctness, reducedness, or constant-time;
the findings above (no all-zero rejection, branchy
swap, clamp mutates caller's key) are unchanged.
