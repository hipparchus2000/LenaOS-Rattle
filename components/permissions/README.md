**PROVED round 35 attempt 4, 21 Dec 2026 — proved build exit 0 on VM.**

# permissions — HTML app permissions and sandbox (capability broker)

**Round 35 attempt 4 (21 Dec 2026): tactic fixes for the
2 attempt-3 goals — ready for re-attempt, not yet
proved.** `normalize_capabilities` length > 0: the
empty case is split out before the `any()` scan
(`is_empty` push, else-if `any` push), so
non-emptiness follows from is_empty/push alone
without the tactic seeing through `any()`'s Checks
spec to know a present storage.private means
length > 0; ≤ 65 was already proved (loop invariant
out ≤ 64 + one push). `import_grants` overflow (5
goals, skipped ×4 + imported): saturating counters
(clear_tree shape; take(1024) means saturation
never bites), so no invariant relating counters to
the iterator is needed. No clause weakened (still
9), no behaviour change on any feasible input.
Differential **93/93**, preflight 9 clauses 0
errors 0 warnings. The attempt-3 in-code guards
(counted hex/device_key/parse_ipv4 loops, get()
root_level/trash tag, mask-before-cast mapped IPv4,
saturating clear_tree/clear_app_data/selftest,
hash_input + 2^61 hmac guards in
short_hash/hash12/mac_matches/backup_wrap_key/
save_persisted) and both attempt-4 shapes are now
mirrored in LenaOS `kernel/src/common/platform/
permissions.rs` (host regression **31/31**);
Rattle-only: `#[unconfined]`, Unconditional closure
bound, host fill_bytes stub. No VM, no push.

**Round 35 attempt 3 (21 Dec 2026): tactic fixes for the
28 errors in the attempt-2 proved build — ready for
re-attempt, not yet proved.** The 10 IO errors:
`#[unconfined]` propagated transitively to every caller
of the grant-store IO functions (`load_persisted`/
`set_grant`/`queue_prompt`/`principal_for_url_with_hash`
and, through `grant_mode`/`grants_for`, `can`/
`authorize`/`check_file_*`/`check_network`/settings
and the rest — 40 unconfined functions in total, none
left calling an unconfined function unmarked). The 18
tactic goals: counted `hex` loop + invariant (users
shape), `normalize_capabilities` loop invariant
(out ≤ 64; single storage.private push after the
loop), counted host `fill_bytes` loop + invariant +
mask-before-cast, mask-before-cast in `is_local_host`
mapped-IPv4, saturating counters (`clear_tree`,
`clear_app_data`, selftest check closure), `get()`
instead of tactic-invisible slicing/indexing
(`principal_for_url_with_hash` root-level test,
`trash_previous` tag, `device_key` hex pairs counted
0..32, `parse_ipv4` counted 0..4), sha256/hmac 2^61
length bound guarded in code (`hash_input` ensures +
truncate past an infeasible length; `mac_matches`/
`backup_wrap_key`/`save_persisted` fail closed), and
`Unconditional` on the `with_actor`/
`with_system_broker` closure bound (backup/appstore
shape; differential strip recipe updated). No clause
weakened (9 clauses now, the added `hash_input`
ensures); no behaviour change on any feasible input.
Differential **93/93** (selftest 33/33 inside),
preflight 9 clauses 0 errors 0 warnings. LenaOS
semantic mirror of the in-code guards was still owed
on the kernel copy at that point (done in attempt 4
above); no VM, no push.

**Round 35 prep (21 Dec 2026): re-translated, fixed both
sides, ready for proved build — not yet proved.**
Differential tests against contract-stripped Rust with the
real sha256 sibling: **93/93 passed** (in-source selftest
33/33 inside that). LenaOS host regression
`tests/rattle_round35_permissions_host_test.rs`: **31/31**
(real kernel `permissions.rs` + real sha256 over stub
disk/user/clock/RNG edges). Preflight
(`tools/preflight/preflight.py permissions`): 8 clauses,
0 errors, 0 warnings. Proved count unchanged by this prep
(91/124 at round start); no VM, no push.

**Stale-component finding:** the body was *not* stale — it
already matched current LenaOS (2,325 lines) including the
protected-path check in `check_file_read`. The README and
differential pins were stale: pre-round differential ran
**71/72**, the one failure being the old
"file.read grant reads /APPKEY.TXT (finding)" pin — the
counterexample that disproves that documented claim. The
strip recipe in the test header was also stale (current
annotations/`targets`/`unconfined` and the host stub's
`std::sync::Mutex` lock types); recipe updated and the host
boundary now uses its own spin Mutex throughout.

## Round 35 fixes (both copies, GUID
`fc0e6a6e-924c-55b4-9bfb-91efa3cec7bf` retained)

Security gates:
- Latest grant decision wins: a persisted Deny/Always is no
  longer shadowed by an earlier session while-using grant;
  remove/revoke are signer-scoped.
- `request()` never queues prompts for never-grantable
  capabilities, `mail.send`, or `file.read:`/`file.write:`
  (the generic request path was a file-grant social-
  engineering bypass around `prompt_file_access`'s
  protected/other-app/web refusals).
- `set_grant` refuses never-grantable, non-first-party
  `mail.send`, web/protected file grants, and any
  capability/user/app/signer carrying `|`, newline or
  controls — those forged extra lines in the HMAC-signed
  grant file. Import likewise refuses shell/process/protected
  file grants (shell was stored before); serial `grant` with
  an unrecognised mode errors instead of defaulting Always.
- Store identity: empty or mismatched code hash quarantines
  to sideloaded and returns there — it no longer falls
  through to first-party by filename (tampered
  `/APPS/ADDED/SHEET.HTML` elevated to Writer), and
  `/APPS/ADDED` is never a first-party location. Catalogue
  file must be a bare 8.3 leaf; names are log-sanitised.
- Picker grants refuse web principals and protected paths
  whatever rows exist; an explicit Deny for a path beats a
  broader allow. `check_file_read` splits secret system
  files (never readable) from system code/catalogue
  (first-party/store readable again — the blanket protected
  check had made those branches unreachable).
- Web origin identity includes a non-default port
  (`:8443` ≠ `:443` storage/grants; default port normalised).
  Port-declared `network.https:host:8443` origins can now
  satisfy `check_network`.
- Local-host detection covers leading-zero (`0177.0.0.1`),
  decimal (`2130706433`), hex (`0x7f000001`), short
  (`127.1`), `sub.localhost`, `.internal`, IPv6
  loopback/link-local/ULA/site-local/multicast and
  IPv4-mapped private forms. Service-port block adds
  RDP 3389/VNC 5900/LDAP/NFS/etc. for pages/apps, and no
  longer blocks typed user navigation. Special-purpose IPv4
  ranges (TEST-NET, benchmarking, 192.0.0/24) are private.
- Actor is a stack: nested entry guards as the inner
  principal, not the outer one's rights.
- `guard_user_write` (non-admin) refuses `/APPDATA`,
  `/APPCACHE`, `/TRASH` and other users' `/HOME/...`.
- Device key must be exactly 64 hex digits (junk embedding
  64 hex chars was accepted); HMAC compare is
  non-early-exit; a Deny/revoke applies for the session even
  when persistence fails (corrupt key), logged.
- `effective_capabilities` lists only what `can()`
  authorises; picker file grants now answer `can()` so they
  list truthfully. `documents.manage` no longer implies
  unknown `documents.*` actions.

Validation / overflow / termination:
- `parse_url`: port digits-only and in range (`:99999` used
  to become the scheme default), no space/control hosts, no
  empty labels, scheme shape checked, IPv6 tail must be
  empty or `:port`, length bounded. `file://` authority
  other than empty/localhost cannot borrow system locations.
- `canonical_path` rejects percent-decoded NUL/backslash/
  controls and trailing-dot/space / all-dot FAT aliases
  (`APPKEY.TXT.`).
- Prompt queue: per-app cap 4 under the global 32 (one page
  could starve all prompts), dedupe includes signer/tier,
  id never wraps to the 0 sentinel.
- Private quota counts all files (no 256-entry cap) and
  deep trees fail closed instead of undercounting to zero;
  saturating arithmetic in quota/stats/notify/broker depth.
  Reserved FAT leaf names (CON/PRN/NUL/COM1…) refused.
- `clear_app_data` recurses (nested files survived clear/
  uninstall). Add-only `check_file_write` refuses existing
  files at check time. Network/notify stats keyed by
  user+signer+app, not app_id alone. Declared-list, import,
  registry/catalogue and grant-file loads are bounded.
  Storage-partition components escape `:`/`%` so
  (user, app) pairs cannot collide.

Contracts: the one pre-existing clause (`short_hash`
length 8) is retained unweakened; seven true structural
clauses added (private/cache/trash root lengths, `hex`
length, `hash12` length, `normalize_capabilities` bounds).
No clause was weakened or corrected — the false claim was
in the old README/test pin, disproved above.

## Policy items for Jeff (not changed)

- Root/`/GAMES`/`/STORE` first-party-by-filename trust
  (documented test/gallery behaviour) and 32-bit
  `short_hash` private-root collisions (~65k apps/users)
  remain; both are location/format trade-offs.
- `compose_draft` itself checks no capability; its JS
  broker caller gates on `authorize("mail.compose")`, and an
  in-function `can()` recheck would break allow-once
  (already consumed). Defence-in-depth would need a caller
  change outside this slice.
- Writer's `documents.modify` still does not imply delete,
  so `collection_delete` refuses for office apps;
  `file.write:` picker grants still imply delete.
- Collection writes have no byte quota; cache quota
  (`CACHE_QUOTA`) is still unenforced (no size at
  `check_file_write`); `record_network_bytes` is accounting
  only, enforcement is at `record_network`.
- Import still accepts grants naming any user (backup
  restore semantics) and non-protected picker file grants;
  clear-data does not revoke grants (uninstall does, via
  appstore). Apps with spaces in their names still cannot
  be addressed by the serial `grant` command.
- Persisted Once grants still resurrect across reboot until
  spent; prompt principal is the user who was asked, even
  if the session user changes before approval.

## Provenance

- Source: `kernel/src/common/platform/permissions.rs` in
  LenaOS (`~/workspace/lenaos-bugfix`), now 2,926 lines,
  md5 `0e16f18c0563dc2ef5e47c513d5b5007`. No `unsafe`.
- `src/lib.rt` (3,288 lines): header + verbatim body with
  the documented D1/D2 spellings (`alloc::`→`std::`,
  `crate::crypto::sha256::`→`sha256::` real sibling,
  host edges → `host::…`), `derive(Drop)`/`#[unconfined]`
  annotations, 9 contract clauses, and the D3 host boundary
  block (spin Mutex over std, in-memory exact-case disk —
  real FAT is case-insensitive — settable user/clock,
  deterministic non-cryptographic RNG stub; real host must
  supply a CSPRNG). Normalised body diff vs LenaOS is only
  clause brace lines.
- `tests/differential.rs` — 93 checks, strip recipe in its
  header; generated `tests/lib.rs` deleted after each run.
  Jeff boundary method: limit-1/limit/limit+1 (ports
  65535/65536, prompt caps, quota), seeded-random
  invariants (2,000), type extremes (`u64::MAX` bytes).
