# users — multi-user accounts, authentication and sessions

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 70/70 passed
20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`, as one
sequential main (the manager is a global, as in the source),
building the sha256 sibling as a module so
`crate::sha256::Sha256` resolves to the real sibling. The
preflight checker (`tools/preflight/preflight.py users`) passes
clean for this component (1 clause, 0 errors/warnings) — a
contract-layer lint, not proof. That proves the translated
bodies behave as the vectors expect — including the finding
pins below; it proves nothing about the Rattle contracts.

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
  replace-all; last-admin counts inactive admins; id/session
  counters increment without overflow checks (a crafted
  `u32::MAX` id in the file makes `next_id` overflow).
- Boundary effects (in-memory exact-case disk, recorded
  caller, forced write failure) are the D3 stub, not source
  behaviour.

## Files

- `src/lib.rt` — the translation (900 lines).
- `tests/differential.rs` — 70 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
