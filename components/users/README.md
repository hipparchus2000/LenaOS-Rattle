# users — multi-user accounts, authentication and sessions

**Round 29 security slice (21 Dec 2026, not yet re-proved)** —
Jeff's fixes for the headline findings below, both sides in
step: no default accounts (first-boot setup asks for the
admin details), PBKDF2-HMAC-SHA256 with per-password
16-byte salt + stored iterations (100,000; legacy
credentials upgrade on first successful login), credential
fields private and Debug-redacted, 5-failure 1-hour lockout
persisted in /users.txt, `replace_all_with_admin` only
while setup is armed via `begin_setup` and refused after
completion. Differential now 167/167; preflight PASS,
14 clauses. Round 29 proved attempt: 1 parse error
(`expected a pattern`) -- `#[unconfined]` had landed
inside `create_user`'s parameter list; moved above
the fn (plus saturating hex-length/time-advance
arithmetic). R29 rerun: 1 tactic goal,
host-rng-fill_bytes (iter_mut stub loop; counted
loop + invariant now, facepin/websocket shape,
same xorshift sequence). Awaiting VM rerun. The round 27 text
below is history.

**Proved, round 27 (21 Dec 2026)** — VM
`bazel build //users/proved:users` exit 0
(`~/users-r27-final.log` on VM; first attempt 8 errors:
3 IO callers missing `#[unconfined]`
(set_user_admin/login/logout), hex_encode ensures,
3 counter-overflow goals, hash_password sha256
requires; second attempt 1 error, a dropped return
type in my pub-login signature edit; then clean).
Differential tests against contract-stripped Rust
(overflow-checks on): **128/128** (70 original + Jeff
boundary username 31/32/33, password 3/4/5, SHA
padding totals 55/56/64/65, seeded-random 3 good /
2 above / 2 below, storage-type extremes u32
0/MAX/2/MAX/MAX+1/-1 and u64 session 0/MAX/2/MAX,
group-id extremes, flag values). Preflight
(`tools/preflight/preflight.py users`): **PASS,
11 clauses, 0 errors/warnings** — contract lint only.
No clause weakened or corrected; 10 password-length
requires added (password + 6-byte salt < 2^61, the
sha256 update/finalize bound) propagated through
hash_password's callers — contract only, no
behaviour change, and no LenaOS change for that part.

Round 27 tactic: counted `hex_encode` loop with
invariant in `proofs/Invariants.antt`
(`length out ≡ i * 2`, bundle2/ota shape) and
saturating capacity hint, saturating
next_user_id/next_session_id/load next_id,
`#[unconfined]` IO callers above.

**Headline finding: `replace_all_with_admin` has no session
check.** Every other mutating public API (`create_user`,
`delete_user`, `set_user_admin`, `set_user_active`,
`change_password`) checks the session mirrors, but the
first-boot setup function that replaces *all* accounts —
including the defaults — with a single admin of the caller's
choosing checks only username/password shape. A logged-in
normal user can call it and become the sole admin (pinned in
tests). Also pinned: the well-known defaults `admin`/`admin`
and `user`/`user` stand indefinitely until setup runs or a
`/users.txt` appears (an empty or non-UTF8 file leaves whoever
is in memory standing, defaults included); password hashing is
one fast SHA-256 of password + fixed salt `"WebbOS"` — no
per-user salt, no KDF — and `list_users`/`current_user` hand
out the hashes to any caller, with no session check on either;
there is no login lockout or rate limit, and `authenticate`
compares hashes with ordinary `==`; session state goes stale —
logging out one of several sessions leaves `current_user` and
the privilege mirrors naming the logged-out user, deleting the
current admin leaves the mirrors claiming a logged-in admin
session (`current_user()` then reads `None`), and deactivating
a user blocks future logins but does not end an existing
session; no-session means administer (first-boot/serial by
design, but any unauthenticated caller in the single address
space inherits it); usernames may contain `/` (home becomes a
nested path), spaces and control characters other than `\n`,
and the duplicate check runs before validation; persistence is
best-effort (a failed write is logged, the in-memory change
stands and reports `Ok`) and whole-file, so a home/shell
containing `:` silently drops that user on the next boot;
loading skips uppercase-hash lines (`hex_decode` is
lowercase-only), malformed lines and bad ids, duplicate ids
are last-wins, bad group ids are silently dropped, and
`is_admin`/`is_active` are true only for exactly `"1"` — a file
with no admin or nobody active loads happily; groups are
persisted per user but there is no group API at all (`Group`,
the manager's group map and `next_group_id` are dead, as the
stripped-Rust warnings confirm); `get_current_time` is a
placeholder returning 0, so every session starts at time 0;
`replace_all_with_admin` resets user ids to 1000 (id reuse)
but not session ids; last-admin protection counts inactive
admins, and demoting the last admin returns the misnamed
`CannotDeleteLastAdmin`. Fixing any of this is a LenaOS source
change for Jeff to commission; the translation is verbatim.

The account/session policy core: users persist one
`:`-separated line each in `/users.txt`
(`id:username:hex-hash:is_admin:is_active:home:shell:groups`),
read at `init()` and rewritten after every mutation under a
system write-caller elevation. Session privilege mirrors
(atomics) let the boot-disk write policy ask who is logged in
without taking the manager lock — which `save_to_disk` runs
under. This is the component whose `current_user` edge the
permissions slice stubbed; linking the two is later work.

Tranche 5 slice 2 (20 Dec 2026), users/mod.rs alone whole as
its own component — tranche 5 (desktop + policy, HOST-SHIM,
10 files / 12,649 lines), policy cores first, after permissions
(slice 1). A Rattle userspace library for LenaOS in userspace
within Unix/Linux (Hurd-style); the boot-disk edge is a
boundary, not I/O performed here. Setup (891 lines) is the
next policy file and was left for its own slice rather than
bundled here.

## Real bugs found, reproduced before fixing

- **Id counters panicked on overflow.** A crafted
  `/users.txt` line with id `u32::MAX` panicked
  `init()` at `next_id = id + 1`, and a loaded
  `MAX-1` made the next `create_user` panic at
  `next_user_id += 1` (both reproduced stripped-Rust,
  overflow-checks on, exit 101); `next_session_id`
  had the same shape. Fixed both sides with
  `saturating_add(1)` (LenaOS
  `kernel/src/common/users/mod.rs`, GUID line
  preserved; regression
  `tests/rattle_r27_users_host_test.rs` 34/34,
  `cargo check -p kernel` exit 0). At MAX the next
  id repeats MAX and overwrites that account —
  pinned, not wrapped.

### LenaOS merge instructions (coordinator; already applied locally)

In `kernel/src/common/users/mod.rs` (GUID preserved):
the three saturating counters above. Nothing else:
the password-length requires and counted hex loop
are Rattle-side contract/tactic only. The security
findings below were deliberately NOT fixed — they
are policy decisions for Jeff (see headline).

## Provenance

- Source: `kernel/src/common/users/mod.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  657 lines, md5 `83c46ca455c44d62bcf4aa9518910feb`
  (inventory figure 657 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 635 of
  the 653 body lines (5–657) are byte-verbatim in
  `src/lib.rt`, the other 18 documented non-verbatim
  (6 D1, 11 D2, 1 D4), plus the appended D2/D3 boundary
  block. The module doc (1–3) is summarised in the header.
- Deviations: D1 `alloc::`/`core::` → `std::` (String/Vec/
  format/BTreeMap imports, `sync::atomic`, `str::from_utf8`).
  D2 boundaries: `use crate::println;` and
  `use lazy_static::lazy_static;` become comments (std
  `println!`, host logging edge); `use spin::Mutex;` →
  `use host::spin::Mutex;` (then unused in stripped Rust — a
  warning, since the global names the lazy boundary);
  `crate::crypto::sha256` → `crate::sha256` (real sha256
  sibling, `Sha256` type included);
  `crate::fs::boot_disk` → `host::fs::boot_disk`; the
  `lazy_static!` USER_MANAGER block becomes a
  `host::lazy::LazyMutex` static so every
  `USER_MANAGER.lock()` call site stays verbatim.
  D3 stub boundary block appended: `host::spin::Mutex` over
  `std::sync::Mutex` (css pattern; poisoned lock panics); a
  lazy `OnceLock` mutex (first-use init, as `lazy_static`);
  an in-memory `boot_disk` (read/write plus the `as_caller`
  write-caller guard, recorded last-write caller and a
  settable write-failure switch) with exact-case keys — real
  FAT is case-insensitive, a documented stub difference — so
  `/users.txt` save/load run end-to-end in tests. `sha256`
  is not stubbed. D4 an `ensures` on `hex_encode` (result is
  twice the input length); no `#[total]` — it allocates,
  locks, hashes and calls host edges. (D5/D6 unused: nothing
  duplicated, no visibility widening — tests use the pub
  surface and boundary test hooks.)

## Limits and bugs preserved (honest list)

- `replace_all_with_admin` has no session/authorisation
  check; default `admin`/`user` passwords stand until setup
  or a valid `/users.txt`; no-session administers by design.
- Fast unsalted-per-user password hashing (fixed `"WebbOS"`
  salt, single SHA-256), hashes exposed via
  `list_users`/`current_user`, no lockout/rate limit,
  non-constant-time hash comparison, own-password change
  needs no old password, minimum password length 4.
- Stale session state: multi-session logout, deleting the
  current user, deactivating a logged-in user, and re-running
  `init()` (reload replaces users, sessions/current/mirrors
  untouched). Unlimited concurrent sessions per user.
- Username validation allows `/`, spaces, `\r` and other
  controls; case-sensitive names (`Admin` ≠ `admin`, same
  FAT home); duplicate check precedes validation.
- Persistence: best-effort whole-file rewrite (failure
  logged, `Ok` returned), `:` in home/shell drops the user
  at next load, lowercase-only hash hex, duplicate id
  last-wins, bad group ids dropped, flags true only for
  `"1"`, no-admin/all-inactive files load, empty/non-UTF8
  file leaves current users standing, `/users.txt` is a
  lowercase long name on FAT.
- Groups have no API (dead `Group`/map/`next_group_id`);
  session `start_time` always 0; user-id reuse after
  replace-all; last-admin counts inactive admins.
  (Round 27: id/session counters saturate instead of
  overflowing — at `u32::MAX` the next create repeats
  MAX and overwrites that account, pinned in tests;
  no wrap, no panic.)
- Boundary effects (in-memory exact-case disk, recorded
  caller, forced write failure) are the D3 stub, not source
  behaviour.

## Files

- `src/lib.rt` — translation + round 27 tactic (962 lines).
- `proofs/Invariants.antt` — hex_encode loop invariant.
- `tests/differential.rs` — 128 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
