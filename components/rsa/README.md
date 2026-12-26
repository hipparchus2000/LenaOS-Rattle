# rsa — verification only (PSS emLen finding fixed 26 Dec 2026)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 24/24 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the vectors expect — including
the finding pins below; it proves nothing about the Rattle
contracts.

**The headline finding (FIXED 26 Dec 2026, see end of
file): RSASSA-PSS verification was broken when the
modulus bit length is 1 mod 8** (521, 2041, 2049, …
bits). `raw_verify` always returns k = ⌈modBits/8⌉ bytes,
but RFC 8017 emLen is ⌈(modBits−1)/8⌉ = k−1 in that case,
and `pss_verify` slices maskedDB/H from the *start* of the
k-byte buffer instead of dropping its leading zero byte.
The length guard (`em.len() != em_len && em.len() != k`)
can never fire because `em.len()` is always k, so the
misalignment is silent and a **valid PSS signature is
rejected**. Fail-closed (no forgery), but a real
interoperability bug for any certificate whose modulus
lands on those bit lengths. Reproduced offline 20 Dec 2026
three ways: Python simulation of the source algorithm, a
real 521-bit key with a Python EMSA-PSS-encoded signature,
and the stripped translation itself (raw operation recovers
`00 ‖ EM` exactly, `pss_verify` still says false — both
pinned in the tests). Fixing it is a source change for Jeff
to commission, not a translation change; the translation is
verbatim.

Next-tranche component (20 Dec 2026): RSA PKCS#1 v1.5 and
RSASSA-PSS *verification* (SHA-256/384/512) as a Rattle
userspace library for LenaOS running in userspace within
Unix/Linux (Hurd-style — `userspace/docs/USERSPACE.md`). It
makes no syscalls and holds no private key material; the
linking LenaOS server supplies public keys from certificates
and owns all I/O. No `derive(Drop)`.

## Provenance

- Source: `kernel/src/common/crypto/rsa.rs` in LenaOS (read
  from `~/workspace/lenaos-beta101/slice6-docs`), 212 lines,
  plus `constant_time_eq` from `kernel/src/common/crypto/mod.rs`
  lines 43–54, inlined verbatim as in aes/chacha20-poly1305.
- Converted: `RsaHash`, `RsaPublicKey`
  (from_be_bytes/key_len/raw_verify), `pkcs1_v15_verify`,
  `mgf1`, `pss_verify` — verbatim bodies (checked
  mechanically against the source after stripping contracts).
- Stubbed/omitted: nothing; no `init()` or `#[cfg(test)]`
  in the source. Its in-kernel 1024-bit test vectors
  (`testing/mod.rs`) are in the differential tests.
- Dependencies: components/bignum, components/sha256,
  components/sha384, as the source depends on
  `crate::crypto::{bignum,sha256,sha384}`. Imports keep that
  shape (`crate::bignum` etc.); sibling-component linking in
  the Rattle userspace build is unconfirmed — see checklist.
- Contracts claim only length facts (digest lengths, EM
  length, wrong-length digest rejects). "True iff valid
  signature" needs a specs vocabulary for BigUint values and
  EMSA encodings and is **not** claimed.

## Limits and bugs preserved (honest list)

- **PSS emLen misalignment** (above): valid signatures
  were rejected when modBits ≡ 1 (mod 8). FIXED 26 Dec
  2026; 521-bit pin inverted, boundary vectors added.
- **PSS panics instead of returning false** when
  `salt_len == masked_db_len` (ps_len underflows; the check
  is `< salt_len` where RFC 8017 needs
  masked_db_len ≥ salt_len+1) and when the key is too small
  for the hash (em_len < h_len+1, e.g. 512-bit key with
  SHA-512; masked_db_len underflows). The x509 caller passes
  `salt_len` from the certificate, so both are reachable
  with attacker-supplied parameters — in the kernel that is
  a panic/DoS, not a clean reject. Both pinned with
  `catch_unwind`. The contracts do not exclude these domains
  because key_len/em_len are not expressible without the
  specs vocabulary; they are stated here instead of being
  silently contracted away.
- No public-key validation: e = 0, e = 1 (trivially
  forgeable — a hand-built EM "verifies", pinned), even n
  and n = 1 are accepted; only s ≥ n, wrong signature
  length and n = 0 are rejected.
- `key_len` derives from the modulus *value* (bit_len), so
  leading zero bytes in the certificate encoding shrink the
  expected signature length. Fail-closed interop quirk.
- PKCS#1 v1.5 parsing is strict — exact PS length, all
  0xFF, exact DigestInfo prefix, constant-time digest
  compare — no lax-parsing forgery surface; single-byte
  structural corruptions all reject (pinned via e = 1).
  Too-small keys fail closed, unlike PSS.
- PSS assumes MGF1 uses the signature hash and, for
  `salt_len = None`, salt length = hash length (TLS 1.3
  profile). Other salt lengths verify only when the caller
  states them, as the x509 caller does (pinned, salt 16).
- The source header's "ECDSA is NOT supported" is stale —
  `crypto/ecdsa.rs` exists and x509 dispatches to it.

## Files

- `src/lib.rt` — the translation (344 lines), finding in its
  header.
- `tests/differential.rs` — 24 checks: OpenSSL 3.0.13
  2048-bit PKCS#1 v1.5 and PSS signatures for
  SHA-256/384/512 (cross-checked with Python `pow()`/hashlib
  EMSA decoding), PSS salt-16, tamper/shape rejects, the
  source's own 1024-bit vectors, raw_verify and key_len
  quirks, e = 0/e = 1 acceptance, strict-parsing and
  PSS-structure isolation, the 521-bit finding pins and both
  panic pins. Run against stripped Rust, 24/24 passed.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax (the `Some v` binder clause on
   `raw_verify`, `×`/`⊎` shapes) and how sibling components
   (bignum/sha256/sha384) are named and linked; adjust
   syntax/imports, not semantics.
2. Decide with Jeff whether the PSS emLen and panic bugs
   get fixed in the LenaOS source first (then re-translate
   and invert the finding pins into pass criteria) or
   proved as-is with the panic domains as contract
   preconditions once the specs vocabulary can state them.
3. `rattle build --unproved`, then proved; record any
   clause that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` (strip recipe in its
   header) against the Rattle build.

## Round 16 (21 Dec 2026, VM proved)

Proved exit 0 (`//rsa/proved:rsa`, deps bignum/sha256/
sha384 proved variants). Real bugs fixed: PSS panics —
key too small for hash (em_len < h_len+1) and
salt_len == masked_db_len now return false instead of
underflowing (RFC 8017 emLen ≥ hLen+saltLen+2); the
521-bit emLen misalignment finding is NOT fixed (valid
signature still rejected, fail-closed, pinned).
Clause/bound work: digest_info_prefix `length (result.now)`;
hash/from_be_bytes/raw_verify/pkcs1/pss requires propagate
the bignum (<2^58-3 bytes, modulus <2^56 limbs) and sha
(length+256 < 2^61) bounds; key_len saturating + zero-limb
ensures; mgf1 counted loop with invariant in
proofs/Invariants.antt (step ≤ length out ≤ out_len);
pss slices via get() with guards. No ensures weakened.
Differential 24/24; panic pins inverted to false pins.

## 26 Dec 2026 — PSS emLen misalignment fixed

`pss_verify` now takes the low emLen bytes of the k-byte
raw result (emLen = ⌈(modBits−1)/8⌉, k−1 when
modBits ≡ 1 mod 8), requires leading bytes above emLen
to be zero, and the old dead guard
(`em.len() != em_len && em.len() != k`, never fireable)
is a real equality check. Mirrors the LenaOS master fix,
which already had this correct. No contract clause
changed. Differential now 33/33: the 521-bit pin inverted
(valid signature accepted, tamper/wrong-salt reject),
real-key boundary vectors at modulus bit lengths
2040/2041/2048/2049 (seeded prime search, e = 65537,
PSS SHA-256 salt 16, Python EMSA-PSS-ENCODE + sign,
pow()-verified recovery), an e = 1 leading-byte isolation
check (01‖EM255 rejects, 00‖EM255 accepts), and salt_len
neighbours 222/223/224/usize::MAX. Needs re-proof on the
VM (round 16 proof predates the body change); the new
offset loop is counted and slices stay get()-guarded.
Remaining known limits unchanged: no public-key
validation (e = 0/1 accepted — LenaOS master now rejects
these via `is_valid`, not yet ported here), key_len from
modulus value, MGF1-hash/salt-length profile assumptions.
