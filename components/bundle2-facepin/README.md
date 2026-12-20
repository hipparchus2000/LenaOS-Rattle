# bundle2-facepin — face+PIN unlock decision core and enrolment

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **28/28 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-facepin`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/facepin.rs`, 430 lines, md5
`ed3e5b86c7884e285bd0cf4168ad146f`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result.len() > 0 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Photo-spoof caveat is in the source header: no depth/IR, video replay or a moved photo can pass the face leg; PIN is the real secret. No attempt limit/lockout in this file: verify can be retried indefinitely (each try costs PBKDF2 at the vault edge).
- decide() matches the best frame, so one good frame among many carries the match leg; liveness change band is mean-absolute template change 0.0008..0.08 with centroid thresholds dx 0.04 / nod 0.03.
- similarity() is a raw dot product with no normalisation of its inputs: non-unit templates can score above 1 (enrolled/frame templates are unit-norm by construction).
- enrol() averages frames without checking template length: short templates are silently zip-truncated in the average, and a user name containing '=' or a newline would corrupt the kv enrolment file (user is also the AEAD AAD).
- handle_command verify maps any challenge word other than left/right to Centre instead of rejecting it.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 28 checks, strip recipe in header.
