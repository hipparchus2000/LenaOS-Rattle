# vault — encrypted volume layer (XChaCha20-Poly1305 sectors, PBKDF2)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **37/37 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py vault`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Source: `kernel/src/common/platform/vault.rs`, 579 lines, md5
`3f4e585b44b46c5d972d8be3dfa9f939`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Translated file
`src/lib.rt` is 849 lines including header and the appended
host boundary block. Whole file mostly verbatim; deviations
D1 alloc::/core:: -> std::, D2 crate::/super::/spin edges ->
explicit `host` boundary block (real SHA-256/SHA-1/
ChaCha20-Poly1305/in-memory case-insensitive FS where
semantics matter, recording stubs elsewhere), D3 one
single-line ensures clause, D4 findings pinned not fixed.
No unsafe in source; none added.

## Findings pinned, not fixed

- open() accepts trailing bytes beyond the expected image length and a sector_count of 0; iterations up to 10,000,000 are accepted from the header (a crafted image can make open() burn ~500x the default KDF work).
- format_with_salt with iterations=0 produces an image open() then refuses ('implausible KDF iteration count'), because pbkdf2 clamps to 1 but the header stores 0.
- Whole-image rollback is undetectable (documented in source: no trusted monotonic counter); the generation table is unauthenticated by design (tampering fails tag checks, but can deny service / force re-encryption generations).
- Key material (Vault.key, derived keys) is never zeroized on drop; passphrase strength is not checked in format().
- write_counter saturates at u64::MAX silently; sector generation exhaustion refuses writes (fail-closed) but there is no rekey path.
- v1 migration decrypts every sector into memory at once (sector_count up to 1,000,000 in open() implies up to ~512 MiB of plaintext buffers on first write).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 37 checks, strip recipe in header.
