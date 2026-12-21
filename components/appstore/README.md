# appstore — app store catalog/install/remove

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **31/31 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py appstore`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Source: `kernel/src/common/platform/appstore.rs`, 421 lines, md5
`9ce647d559ddf90c5878e17435bea63b`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Translated file
`src/lib.rt` is 815 lines including header and the appended
host boundary block. Whole file mostly verbatim; deviations
D1 alloc::/core:: -> std::, D2 crate::/super::/spin edges ->
explicit `host` boundary block (real SHA-256/SHA-1/
ChaCha20-Poly1305/in-memory case-insensitive FS where
semantics matter, recording stubs elsewhere), D3 one
single-line ensures clause, D4 findings pinned not fixed.
No unsafe in source; none added.

## Findings pinned, not fixed

- Unsigned catalog is the trust root when no /STOREKEY.TXT is provisioned (documented in source; list says so).
- Catalog version line may appear anywhere, not only first; a later #version= overwrites an earlier one, and unparsable version becomes None (anti-rollback skipped) even in a signed catalog.
- valid_entry allows file names like 'A..HTM' is refused but '.HTM' (empty stem) and 'A.HTM ' variants: stem may be empty; id/version/name fields are not length/charset bounded beyond id, and name may contain '|' shifting fields (extra fields ignored).
- Registry lines are matched by 'id|' prefix only: a registry line for a different app whose id has this id as prefix-plus-pipe is distinct, but duplicate/corrupt registry lines are silently kept; save_registry ignores write failure.
- install writes the app file before updating the registry and ignores create_dir failure; a failed registry save still reports installed. Remove deletes file/registry even if the app was never installed, then errors; revoke/clear-data run before delete succeeds.
- Permission-escalation check only applies when a registry line already exists; first install of a dangerous-permission app needs no approval flag in this layer.
- Anti-rollback STOREVER write failure is ignored, so a signed newer catalog can be replayed later if the write did not land.
- handle_command 'remove' takes the whole remainder as id (spaces included), unlike install parsing.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 31 checks, strip recipe in header.

## Round 21 (21 Dec 2026, local, proved-log fix)

Against the round-20 proved log (13 errors). Clause:
hex_decode `Vec<u8>` binder → `List ℕ`. parse_catalog gains
the loop-line invariant `length out ≤ 256` (push site guards
exactly that). hex rewritten to digit-table pushes — same
lowercase output, the format!("{:02x}") length was the
loop-preserved goal. install_approved's 12-char hash prefixes
via get() (64-char hex on every reachable path; the direct
slice needed a char-boundary fact no clause states).
hex_decode invariant carries length/trim bounds; to_digit
casts masked. Host crypto (boundary copies, kept confined
rather than exempted): SHA-256/SHA-1 counted block form with
the base+64 guard and unrolled h update (chunks_exact length
and enumerate index were the goals); quarter gains the
a/b/c/d < 16 requires (callers are literals); xor_stream and
poly1305 counted forms (chunks_mut/chunks lengths unknown to
the tactic); reduce/poly1305 u128 sums in wrapping form with
masked casts (true sums fit — carry is small — wrapping
states the same value without overflow/cast goals), reduce's
conditional subtract in u64 wrapping form (ge makes the
final borrow 0, exact); rng fill_bytes cast masked.
with_system_broker marked #[unconfined] (the real broker is
a lock counter; the stub's closure precondition was the
goal). No clause weakened. Differential re-run (adapted
strip): 45/45. Preflight clean. Expected remaining:
confined callers of the now-unconfined broker if the effect
propagates (save_registry/install_approved/remove would
need marking), padding-loop and hmac index goals in host
crypto, valid_entry/parse_catalog iterator goals.

## Round 22 (21 Dec 2026, local, proved-log fix)

Against the round-21 log (7 errors). IO callers of the
unconfined broker marked #[unconfined] (save_registry,
install, install_approved, remove -- the round-21
prediction); with_system_broker gains + Unconditional
(hid-report/ai-tools idiom) discharging the FnOnce
precondition. hex_decode never-firing cleaned-length
guard (loop-pair init). Host SHA-256/SHA-1 block guard
in saturating form (same break condition, no base+64
overflow) plus base ≤ length msg loop invariants.
Catalog key/sig slices via get(). No clause weakened.
Seeded/boundary differential block (id length 31/32/33,
seeded ids, hex lengths either side of 128): 55/55.
Preflight clean. Expected remaining: padding-loop and
hmac index goals in host crypto, iterator goals in
valid_entry/parse_catalog, closure captures at broker
call sites if Unconditional does not accept them.

## Round 23 (21 Dec 2026, local, proved-log fix)

Against the round-22 log (2 errors): host
SHA-256/SHA-1 hash records gain the missing
loop-msg / loop-i..i-4 fields matching the log,
counter bounds from the counted ranges, first
inner loop carrying base + 64 <= length msg for
its indexing. No clause weakened, no code
change. Boundary block: SHA-256/SHA-1 known
answers at padding/block boundaries
(0/55/56/57/64/65/119/120/128 bytes) plus
seeded determinism: 67/67. Preflight clean.
Risk: inner-loop index/overflow goals may
surface once the records are complete.
