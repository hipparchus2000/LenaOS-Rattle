# backup — OS backup/restore category, manifest, schedule layer

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **36/36 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py backup`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Source: `kernel/src/common/platform/backup.rs`, 722 lines, md5
`35f1293cf991936db48eef1e26bf3c1b`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Translated file
`src/lib.rt` is 1183 lines including header and the appended
host boundary block. Whole file mostly verbatim; deviations
D1 alloc::/core:: -> std::, D2 crate::/super::/spin edges ->
explicit `host` boundary block (real SHA-256/SHA-1/
ChaCha20-Poly1305/in-memory case-insensitive FS where
semantics matter, recording stubs elsewhere), D3 one
single-line ensures clause, D4 findings pinned not fixed.
No unsafe in source; none added.

## Findings pinned, not fixed

- Restore treats unknown paths as category 'legacy' and writes them when no category filter is given (container path policy is bundle1's gate, not re-checked here); manifest hashes are never verified against restored files in this layer.
- Grants are imported during the write loop, before later files are written; a later write failure rolls back files but not the imported grants. Read-back failure after writes does not roll back.
- category_of prefix rules (/HOME/, /APPDATA/, /APPS/ADDED/) accept '..' components and any depth/name; explicit create paths rely on category only.
- Passphrase wrapping is SHA-256(key||nonce||counter) XOR stream with HMAC over ciphertext only (nonce unauthenticated), compared non-constant-time; passphrase travels on the command line in handle_command.
- tick() records schedule_last_day before attempting the backup, so a failed scheduled backup is not retried that day; rotation deletes the oldest archive before the new create succeeds.
- create() total-size cap excludes grants/manifest; duplicate explicit paths are not deduped here; destination inside a backed-up category is not excluded.
- status_set writes values verbatim: a destination containing newline/'=' corrupts the status file parsing; schedule time HH:MM is not validated (never matches, silently never runs).
- collect_recursive caps at 900 entries/depth 5 silently, so a default backup can omit files without saying so in the manifest.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 36 checks, strip recipe in header.
