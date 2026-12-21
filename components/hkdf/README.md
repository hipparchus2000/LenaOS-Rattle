# hkdf

**PROVED (round 12, 21 Dec 2026)** — `bazel build
//hkdf/proved:hkdf` exit 0 on the Hetzner VM (~/lena-float
tree, against //sha256/proved:sha256), unproved variant also
exit 0. Differential vectors not yet run against the Rattle
build.

Next-tranche component (19 Dec 2026): HKDF-SHA-256 (RFC 5869)
plus TLS 1.3 HKDF-Expand-Label / Derive-Secret (RFC 8446 §7.1)
as a Rattle userspace library for LenaOS running in userspace
within Unix/Linux (Hurd-style: Linux is the substrate, LenaOS
is cooperating userspace servers — `userspace/docs/USERSPACE.md`).
It makes no syscalls and owns no I/O; the linking LenaOS server
owns key storage, zeroisation and when derivation happens.

## Provenance

- Source: `kernel/src/common/crypto/hkdf/mod.rs` in LenaOS
  (`~/workspace/lenaos-beta/repo`), 122 lines, RFC 5869,
  allocating `Vec` for OKM and label encodings.
- Converted: `extract`, `expand`, `derive`, the `labels`
  module, `make_label`, `expand_label`, `derive_secret` —
  verbatim bodies.
- Stubbed/omitted: `init()` (kernel `println!` side effect)
  and the `#[cfg(test)]` module, whose RFC 5869 case-1 inputs
  are in the differential tests with the full known answers
  (the source test asserted only the output length).
- Dependency: components/sha256 (HMAC-SHA-256, SHA-256,
  `DIGEST_SIZE`), as the source depends on
  `crate::crypto::sha256`. The import keeps that shape
  (`crate::sha256`); sibling-component linking in the Rattle
  userspace build is unconfirmed — see checklist. Source
  `alloc::vec::Vec` becomes the userspace `Vec`, same calls.
- Contracts state the safe domain rather than fixing code:
  `expand`/`derive` require `out_len ≤ 255 * DIGEST_SIZE`
  (8160) and ensure the result length; label functions
  require label ≤ 249 bytes (with the `"tls13 "` prefix),
  context ≤ 255 bytes, and output length ≤ 8160.

## Limits and quirks preserved (honest list)

- Past 8160 output bytes the source's expand counter wraps
  (`i as u8`: 256 → 0, 257 → 1) instead of erroring as
  RFC 5869 requires; `expand_label`'s `u16` length can ask
  for that. The contracts exclude it; callers in userspace
  must respect them until/unless the source is fixed (a
  source fix is Jeff's call, not a translation change).
- `make_label` truncates label/context length bytes with
  `as u8`; contracts exclude over-long inputs.
- Empty salt equals RFC 5869's absent salt only via HMAC
  key zero-padding; pinned in tests so it stays true.
- No zeroisation of PRK/OKM intermediates in the source;
  none added. In userspace that obligation sits with the
  linking server.
- The `length` parameter name may collide with the AnTT
  `length` operator in clauses (docs/CONTRACT-FIXES.md
  models); proposition is stated, spelling to confirm.

## Files

- `src/lib.rt` — the translation.
- `tests/differential.rs` — 20 checks: RFC 5869 Appendix A
  SHA-256 cases 1–3 (PRK + OKM, `derive` = extract+expand),
  empty-salt equivalence, expand boundaries 0/1/33/8160 and
  the prefix property, TLS 1.3 label bytes, Expand-Label /
  Derive-Secret values for an all-zero secret, and the
  Derive-Secret = Expand-Label(Hash(messages)) identity.
  Expected values cross-checked against Python
  hashlib/hmac 19 Dec 2026; not yet run against this
  translation. Strip recipe in its header builds the
  sha256 dependency in as a module.

## Compile-later checklist (VM session)

1. ~~Confirm AnTT clause syntax, the `length`-parameter
   collision, sibling import~~ done round 12 (`length` param
   renamed `out_len`; clauses use numeric 32, DIGEST_SIZE is
   not in scope in AnTT clauses; sha256::hmac length bounds
   propagated; expand loop counted 0..n with invariant in
   `proofs/Invariants.antt`; also fixed a missing `>` in
   make_label's `-> Vec<u8>` return type).
2. ~~`rattle build --unproved`, then proved~~ both exit 0
   round 12; no contract weakening.
3. Run `tests/differential.rs` (strip recipe in its header)
   against the stripped Rust and the Rattle build.
