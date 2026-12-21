# x509 — parsing and chain verification, with constraint findings

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 40/40 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O` (~1.2 s). That proves the
translated bodies behave as the vectors expect — including the
finding pins below; it proves nothing about the Rattle
contracts. The root store in the tests is a test-double LRS1
blob holding the three test roots; no Mozilla root is trusted
by the tests.

**The headline findings: intermediate constraints are not
enforced, and a malformed EKU is treated as absent.**
`build_path` checks an intermediate only for `is_ca`,
validity and signature: its extKeyUsage is ignored (the source
documents this limit), its basicConstraints pathLenConstraint
is not even parsed (only the cA boolean is kept), and keyUsage
is never parsed anywhere. Pinned with a chain through a
clientAuth-only, pathLen-0 intermediate to a sub-CA and leaf,
which verifies here and which OpenSSL 3.0.13 rejects on both
purpose and path length. Separately, `parse_eku` returns
`None` on any DER error inside the extKeyUsage value and
`eku_allows` reads `None` as "absent = unrestricted", so a
leaf whose EKU extension is present but unparseable passes the
serverAuth gate and the whole chain verifies. A CA would have
to issue such a certificate, so this is a validation-semantics
bug rather than a remote forgery — but it inverts the intended
fail-closed reading, and the same shape re-enables the CN
fallback for a malformed SAN. Fixing either is a source change
for Jeff to commission, not a translation change; the
translation is verbatim.

Next-tranche component (20 Dec 2026): X.509 DER parsing,
SAN/CN hostname matching, RSA (PKCS#1 v1.5 + RSASSA-PSS) and
ECDSA (P-256/P-384/P-521) signature verification, and DFS path
building to the Mozilla root store, as a Rattle userspace
library for LenaOS running in userspace within Unix/Linux
(Hurd-style — `userspace/docs/USERSPACE.md`). It makes no
syscalls; the linking TLS server supplies the presented chain,
host name and clock (or `None`, which skips every validity
check with a loud warning) and owns all I/O. No `derive(Drop)`.

## Provenance

- Source: `kernel/src/common/tls/x509.rs` in LenaOS (read from
  `~/workspace/lenaos-beta101/slice6-docs`), 1030 lines.
- Converted: everything in the file — `X509Error`, oid/eku
  tables, `SigScheme`, `PublicKey`, `Certificate`, the `Der`
  TLV reader, algorithm/PSS-parameter parsing, time parsing,
  CN/SAN/EKU/AIA/CDP extraction, `parse_certificate`,
  hostname matching, `verify_chain`/`build_path`/
  `build_path_test` (kept `cfg(feature = "test-ca")`-gated
  verbatim), `verify_certificate_verify`, `verify_signature`,
  `RootAnchor`, `find_roots` — verbatim bodies (checked
  mechanically against the source after stripping the header,
  contracts and `#[total]`; only dependency paths shortened).
  Nothing stubbed or omitted from the file.
- Dependencies, as the source has them, paths shortened to
  the sibling-component shape (`crate::rsa`, `crate::ecdsa`,
  `crate::sha256`): components/rsa, components/ecdsa and
  components/sha256 exist; sibling linking in the Rattle
  userspace build is unconfirmed — see checklist. Their own
  findings propagate: the rsa PSS emLen misalignment rejects
  PSS chains whose issuer modulus bit length is 1 mod 8 and
  its panic domains are reachable from certificate-stated salt
  lengths; the ecdsa P-521/SHA-512 debug underflow is reachable
  via an ECDSA-SHA512 P-521 chain in an overflow-checked build.
- Boundaries not converted here: `crate::roots`
  (`ROOTS_LRS1`/`ROOT_COUNT`, the generated Mozilla store in
  `tls/roots.rs`, 2524 lines of MPL-2.0 data — a data slice of
  its own), `crate::test_ca::TEST_CA_DER` (test-ca feature
  only; whether the Rattle build has an equivalent gate, and
  who may enable it, is Jeff's compile-later decision), and
  `crate::println!` (the linking server's logging boundary,
  kept verbatim).
- Contracts claim only length/bounds facts (DER/TBS/signature
  lengths against the input, reader position monotonicity,
  CDP URL cap, chain leaf size cap). "Accepts exactly the
  valid chains for this host" needs a specs vocabulary for DER
  structure, names, times and signature validity and is
  **not** claimed.

## Limits and bugs preserved (honest list)

- **Intermediate EKU/pathLen/keyUsage not enforced** (above).
  Root-store `path_len` and leaf EKU *are* enforced; name
  constraints, policies, revocation and CT are out of scope in
  the source (AIA/CDP URLs are collected, never fetched).
- **Malformed EKU = unrestricted, malformed SAN = CN fallback**
  (above); malformed AIA/CDP silently yield no URLs.
- **SAN present but IP-only still allows CN** for a DNS host:
  the fallback triggers whenever `san_dns` is empty.
- **Duplicate extensions**: last wins per type, where RFC 5280
  requires rejection (pinned with two SANs); duplicate `[3]`
  blocks merge/overwrite; unknown optional TBS fields are
  skipped by tag.
- **TBS vs outer signature algorithm not compared**
  (`_sig_alg2` discarded; pinned SHA384-inside-SHA256 chain
  verifies). Algorithm parameters unchecked (non-NULL RSA/ECDSA
  params, trailing parameter TLVs ignored; pinned), while an
  RSASSA-PSS SPKI key is `Unsupported` outright.
- **PSS parameters order-dependent**: `[1]` MGF before `[0]`
  hash lets an MGF/signature hash mismatch through (fails
  closed at verify, but the parsed scheme misstates the
  certificate); absent `[0]` infers the hash from the MGF
  instead of the SHA-1 default-and-reject; duplicates
  last-wins, trailerField ignored at any value, negative/empty
  saltLength read as large/zero unsigned. All pinned via
  `parse_sig_scheme`.
- **Time parsing**: 31 February rolls into March, second 60
  accepted, junk between seconds and the trailing `Z` ignored
  (all pinned); offsets/fractional seconds rejected. A
  pre-1970 UTCTime wraps `not_before` to a huge `u64`
  (pinned: `NotYetValid` at any real clock; with no clock the
  same certificate verifies).
- **basicConstraints is a byte pattern** (`30 ?? 01 01 FF` at
  fixed offsets, length byte unchecked): a crafted
  `30 00 01 01 FF` value counts as CA:true and chains as an
  intermediate (pinned); a BER `01 01 01` cA counts as false.
- **`find_roots` can panic** on a truncated/corrupt LRS1 blob:
  the key slice is taken before the hash check with no `klen`
  bounds check (kind 5 also underflows `split_at(klen-4)` for
  `klen < 4` on a hash match). The blob is compiled-in data,
  not attacker input, but the source header's "never a panic"
  does not cover it. Probed offline with a truncated test blob
  (panic reproduced 20 Dec 2026); not pinned in the
  differential tests because their root blob is a fixed const
  that must also serve the positive chain vectors.
- **DER reader**: length-of-length over 2 bytes is `Malformed`
  (any TLV over 65535 bytes; the 16 KiB chain cap makes this
  mostly moot in `verify_chain`), non-minimal short lengths
  accepted, indefinite length rejected, multi-byte tags read
  as one tag byte. Trailing data after the certificate is
  rejected; trailing data inside certificate/TBS/validity/
  SPKI/RSA-key/ECDSA-signature SEQUENCEs is ignored (ECDSA
  signature with trailing garbage verifies, pinned). Version
  unchecked (v1-shaped certificate with extensions verifies,
  pinned), serial may be negative/empty (pinned), name matching
  is exact DER-contents byte equality.
- **Hostname**: a wildcard also matches the literal host
  `*.example.com` (pinned); one left-most label otherwise, no
  trailing-dot normalisation, ASCII case-insensitive only.
  `parse_ipv4` accepts leading zeros and a leading `+`, so
  `192.000.002.010` matches SAN 192.0.2.10 (pinned) — an
  ambiguity against octal-reading parsers. IPv6 SANs are
  dropped at parse.
- **Chain shape**: at most 8 presented certificates, each at
  most 16 KiB, path search visits at most 6; unparseable
  extras are skipped, not fatal; the leaf need not be non-CA;
  validity inclusive at both ends; `now = None` skips validity,
  root validity and distrust-after. `X509Error::IssuerMismatch`
  and `::NotCa` are never constructed — every path failure is
  `ChainDoesNotTerminateAtAnchor`.
- The source header is stale ("ECDSA chains are rejected",
  "PublicKey (RSA only)"): the code parses EC keys
  (uncompressed points only, not checked on-curve at parse)
  and verifies ECDSA. The header was not carried over as fact.

## Files

- `src/lib.rt` — the translation (1,300 lines incl. header),
  findings in its header.
- `tests/differential.rs` — 40 checks over 25 embedded
  certificates: OpenSSL 3.0.13 RSA/EC/PSS/SHA-384/SHA-512
  chains (cross-checked with `openssl verify`), hostname/IP/
  wildcard variants, the deep-chain and crafted-certificate
  finding pins (malformed EKU/SAN, IP-only SAN, duplicate SAN,
  alg mismatch, weird leaf, BC pattern, pre-1970/Feb-31 times,
  lax IPv4), validity/EKU/issuer/tamper/shape rejects,
  malformed-DER rejects and no-panic truncation/corruption
  sweep, unsupported SPKI, `hostname_matches` table,
  `parse_sig_scheme` PSS-parameter pins, ECDSA/RSA
  `verify_signature` and `verify_certificate_verify`, and
  `find_roots` against the test-double store. Run against
  stripped Rust, 40/40 passed. `tests/lib.rs` is generated by
  the recipe and not kept.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax (binders over `Certificate`,
   `self.old`/`self.new` reader positions) and how sibling
   components (rsa/ecdsa/sha256) plus the roots data slice,
   test-ca gate and `crate::println!` logging boundary are
   named and linked; adjust syntax/imports, not semantics.
2. Decide with Jeff whether the intermediate-constraint,
   malformed-EKU/SAN, duplicate-extension, alg-mismatch and
   time-parsing findings get fixed in the LenaOS source first
   (then re-translate and invert the finding pins into pass
   criteria) or proved as-is.
3. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding). The
   `#[total]` claims on the recursive path builders need their
   visited-set measure made explicit for the prover.
4. Re-run `tests/differential.rs` (strip recipe in its header)
   against the Rattle build, and against the real Mozilla
   roots slice once it exists.

## Round 24 proved build (21 Dec 2026)

`bazel build //x509/proved:x509` **passes** (exit 0), and
`//testing/proved:testing` passes against it. Round 23 log
had 28 errors, all here. No contract weakened; clauses
were corrected to the real models (`self.now.buf.now`,
slice binders `(v : _)`, `length (v.now)`), `check_validity`
callers (`verify_chain`, `build_path_test`) marked
`#[unconfined]`, default tactic `with_lists`, loop
invariants/measures in `proofs/Invariants.antt` (DER walks:
pos within buffer, measure buf-pos; CDP walk recursion
size `7 - depth`), explicit grind answers for three
returns/init goals. Differential **42/42** (40 original +
seeded/boundary hostname samples; adapted strip recipe:
unconfined/Drop stripped, sibling imports `crate::`-qualified,
roots/test-anchor placeholders substituted with the test
double / leaf — the header recipe is stale).

Behaviour changes made for the prover, identical on valid
inputs except where stated: CDP URL cap now enforced inside
the walk loop too (entry check alone let one level push
past 8, so the stated cap was false); `find_roots` on a
truncated/corrupt LRS1 blob now stops / yields Unsupported
instead of panicking (supersedes the panic finding above;
well-formed blob unchanged); RSA verify rebuilds the key
from its byte encoding (same n/e; modulus/exponent over
1 MiB rejected) so the limb bound is ensured by
construction; unreachable length guards (hash/rsa/ecdsa
input bounds, year > 9999, from_be_bytes lengths) reject
instead of overflowing; `days_from_civil` takes `y: u32`;
pre-1970 time wrap preserved via wrapping arithmetic.
The intermediate-constraint and malformed-EKU/SAN findings
above are unchanged and still pinned.
