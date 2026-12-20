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
