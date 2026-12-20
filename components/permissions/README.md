# permissions — HTML app permissions and sandbox (capability broker)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 72/72 passed
20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`, as one
sequential main (broker state is global statics, as in the
source), building the sha256 sibling as a module so
`crate::sha256::hash`/`hmac` resolve to the real sibling, and
running the in-source selftest whole (33/33) against the D3 host
stub. The preflight checker
(`tools/preflight/preflight.py permissions`) passes clean for
this component (1 clause, 0 errors/warnings) — a contract-layer
lint, not proof. That proves the translated bodies behave as
the vectors expect — including the finding pins below; it
proves nothing about the Rattle contracts.

**Headline findings: a `file.read:` grant can read protected
system paths, and a session while-using grant shadows a later
persisted deny.** `check_file_read` has no protected-path check
before `picker_grant` (write and delete both check first), so
any grant of `file.read:/APPKEY.TXT` — settable through the
serial `permissions grant` command or grant import, both of
which accept arbitrary capability strings for known apps —
makes the device key readable through the broker, defeating
the HMAC grant file it keys. And `set_grant` with Deny (or
Always) writes only the persisted list without clearing a
session WhileUsing grant for the same capability, while
`grant_mode` consults the session list first — so denying a
capability the user earlier allowed "while using" does not
take effect until the session grants are invalidated or the
machine reboots. Also pinned: web origin identity ignores the
port (`https://example.com:8443` and `:443` are the same
principal, sharing storage and grants); a port-declared
`network.https:host:8443` origin can never satisfy
`check_network` (it checks `can("network.https:host")`, which
the ported declaration does not match); leading-zero
(`0177.0.0.1`), decimal (`2130706433`), IPv6 link-local
(`[fe80::1]`) and `sub.localhost` hosts are not "local" to
`check_network`, so web pages may contact them — the
resolved-IP check is the only net; mail/service ports block
even explicit user navigation, while RDP 3389 is open to web
pages; `request()` queues prompts for never-grantable
capabilities (`system.write`); `effective_capabilities` lists
grants `can()` refuses; first-party `can()` ignores grants
entirely (an imported grant for Writer shows in effective
capabilities but never authorises); a store app presented
with an empty code hash is trusted without verification, and
an unregistered `SHEET.HTML` dropped in `/APPS/ADDED` resolves
first-party; `compose_draft` checks no capability at all;
network/notification stats are keyed by `app_id` alone (users
and signers share counters) and `record_network_bytes`
bypasses the rate/quota checks entirely; Writer's
`documents.modify` does not imply delete, so
`collection_delete` refuses for the office apps;
`clear_app_data` removes top-level files only and leaves
grants, prompts and stats; `guard_user_write` lets a non-admin
write `/APPDATA/...` and other users' `/HOME/...` (only the
protected list is refused); add-only `check_file_write` passes
for an existing file (`collection_write` then refuses);
capability normalisation lowercases file paths in
`file.read:` capabilities; a corrupt `/APPKEY.TXT` fails
closed and `set_grant` then silently does not persist. Fixing
any of this is a LenaOS source change for Jeff to commission;
the translation is verbatim.

The policy core: every page gets an immutable principal (user,
app id, trust tier, signer, code hash, declared capabilities);
browser/filesystem/network layers consult this module on every
operation. Tiers: first-party (reserved ids, pre-approved
least-privilege grants, no prompts), curated store (signed/
pinned catalogue identity, dangerous capabilities prompt just
in time), sideloaded HTML (untrusted, temporary private
storage), web (origin isolation, no local files or LAN by
default). Grants persist HMAC-authenticated under a device key
in `/APPKEY.TXT`; the filesystem broker sandboxes apps to
their private/cache roots and granted collections, prompting
for one-file picker grants outside; the network broker checks
declared origins, LAN grants, mail ports and resolved IPs,
with rate/byte/notification quotas. Source-documented limits:
FAT has no ACLs so enforcement lives in the brokers; offline
card modification remains possible without secure boot
(tampering detected, grants fail closed); a policy boundary in
a single-address-space OS, not hardware process isolation.

Tranche 5 slice 1 (20 Dec 2026), permissions.rs alone whole as
its own component — tranche 5 (desktop + policy, HOST-SHIM,
10 files / 12,649 lines), policy cores first, after tranche 4d
completed with pdf. A Rattle userspace library for LenaOS in
userspace within Unix/Linux (Hurd-style); the filesystem, user
session, timer, RNG and JS-storage edges are boundaries, not
I/O performed here.

## Provenance

- Source: `kernel/src/common/platform/permissions.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  2,321 lines, md5 `74d3d079e35261a787c8fa3ddc0c68f6`
  (inventory figure 2,321 re-measured exact). No `unsafe`
  (grep); none added.
- Converted: the whole file. Mechanical extraction; 2,243 of
  the 2,297 body lines (25–2,321) are byte-verbatim in
  `src/lib.rt`, the other 54 documented non-verbatim
  (8 D1, 45 D2, 1 D4), plus the appended D2/D3 boundary
  block. The module doc (1–23) is summarised in the header.
- Deviations: D1 `alloc::` → `std::` (BTreeMap/format/String/
  Vec imports, four `alloc::vec!` sites). D2 boundaries:
  `use crate::println;` becomes a comment (std `println!`,
  host logging edge); `use spin::Mutex;` →
  `use host::spin::Mutex;`;
  `crate::crypto::sha256::{hash,hmac}` → `crate::sha256::…`
  (real sha256 sibling);
  `crate::crypto::rng`, `crate::fs::boot_disk`,
  `crate::users`, `crate::drivers::timer` and
  `crate::browser::js` → `host::…` pointing at the boundary
  block. D3 stub boundary block appended:
  `host::spin::Mutex` over `std::sync::Mutex` (css pattern;
  poisoned lock panics); an in-memory `boot_disk`
  (read/write/delete/list/is_file/is_dir/create_dir plus the
  `as_caller` write-caller guard) with exact-case keys — real
  FAT is case-insensitive, a documented stub difference — so
  grant persistence, store registry/catalogue resolution and
  the file brokers run end-to-end in tests; a settable current
  user (default none = guest/serial-admin, as source); a
  settable millisecond clock (`ticks`/`elapsed_ms`); a
  deterministic xorshift RNG stub that is explicitly not
  cryptographic (device keys minted under it are predictable;
  the real host must supply a CSPRNG);
  `clear_storage_partition` records the call (the js sibling
  exists but is not linked whole for this one edge).
  `hash`/`hmac` are not stubbed. D4 an `ensures` on
  `short_hash` (result is 8 characters); no `#[total]` — the
  broker allocates, locks and calls host edges. (D5/D6
  unused: nothing duplicated, no visibility widening — tests
  use the pub surface and boundary test hooks.)

## Limits and bugs preserved (honest list)

- `file.read:` grants bypass protected paths in
  `check_file_read` (write/delete check first); serial
  `grant` and grant import accept arbitrary capability
  strings for known apps, including `shell` (stored, though
  `can()` refuses it) and file grants for system files.
  Import blocks `mail.send` even for first-party apps and
  accepts grants naming any user.
- Session WhileUsing grants shadow later persisted
  Deny/Always decisions; persisted Once grants resurrect
  across reboot until spent; `can()` never consumes Once,
  `authorize()` does; prompt dedupe keys on app+user+
  capability, not signer/tier; 32-prompt global cap,
  4 pending file prompts per app.
- Store identity matches by filename anywhere under
  `/APPS/ADDED`; empty code hash skips verification;
  first-party filename in `/APPS/ADDED` (unregistered) or
  the disk root resolves first-party; sideloaded identity
  is the hash of the uppercased path; web identity is
  scheme+host, port-blind. `InstalledEntry.version` is
  parsed and never read.
- URL parsing: port overflow becomes 0 (then the scheme
  default), space in host accepted, userinfo/underscore/
  control characters rejected, trailing dots trimmed.
  Canonicalisation percent-decodes once, rejects `~`
  aliases, drive prefixes, backslashes and NUL.
- Private/cache roots are 32-bit `short_hash` components
  (birthday collisions share a root at ~65k apps/users);
  quota counts only `PRIVATE_QUOTA` (`CACHE_QUOTA`,
  `STORAGE_QUOTA`, `MAX_WEBSOCKETS` are defined and unused
  in this file), `dir_usage` caps depth 4 and 256 entries
  per directory, so nested/many-file usage undercounts.
- Network: `network.web` grant reaches any public HTTPS
  host; LAN grant permits plain HTTP; declared-origin
  check is exact host+port with the port-declaration bug
  above; stats destinations cap at 16, byte quota is
  recorded before refusal so the app stays over quota.
- Settings cache refreshes at most once a second and
  never caches an empty list; `handle_command` grant
  defaults to Always and cannot address apps with spaces
  in their names; the in-source selftest mutates real
  grants/prompts on a live machine (it cleans up after
  itself) and is 33/33 under the host stub.
- Deterministic output under the stub clock/RNG;
  boundary effects (in-memory disk, predictable key,
  recorded storage clears) are the D3 stub, not source
  behaviour.

## Files

- `src/lib.rt` — the translation (2,641 lines).
- `tests/differential.rs` — 72 checks; strip recipe in its
  header. Generated `tests/lib.rs` deleted after each run.
