# bundle2-selftest — bundle2 in-guest self-test (bundle2test)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **5/5 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-selftest`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/selftest.rs`, 689 lines, md5
`c2a2dd567b426b14c685da7c180074d7`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ self.new.pass + self.new.fail == self.old.pass + self.old.fail + 1 }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- run() returns () — pass/fail exists only as printed lines, so no caller can gate on the result programmatically.
- In this component every sibling leg is a shape-faithful default stub (see README), so most sibling checks FAIL in the stripped run by design; the real legs are tested in the sibling components. Crypto legs (real SHA-256/BLAKE2s boundary copies) and the write-policy stub legs pass.
- The test claims not to rewrite user configuration, but the write-policy leg attempts a real delete of /users.txt as User and a real write as App, relying on the policy to block them.
- Trailing let _ = format!("") is dead code kept to use the format import.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 5 checks, strip recipe in header.
