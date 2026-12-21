# vault — encrypted volume layer (XChaCha20-Poly1305 sectors, PBKDF2)

**PROVED round 26 (21 Dec 2026)** — bazel proved
target `//vault/proved:vault` exit 0 on the
session-2 VM (`~/vault-r26d.log` final tree).
First attempt (`~/vault-r26.log`) had 2 errors:
`format_with_salt` uses `write_sector` which may
do IO (fixed: `#[unconfined] format_with_salt`,
propagating from write_sector's println) and a
`selftest-overflow_add-records_offset` tactic goal
(fixed: saturating offsets in selftest, then
`get()`/`get_mut()`/`copy_at()` for the resulting
slice-fits goals at records_offset-derived
positions; identical values, tamper checks fail
honestly if ever out of bounds). No clause
weakened, no explicit goal answers needed. Differential tests
against contract-stripped Rust (overflow-checks on):
**126/126** (37 original, 1 pinned-finding check
updated to fixed behaviour, Jeff boundary/seeded-
random 3/2/2 + type-boundary/midpoint checks added).
Preflight (`tools/preflight/preflight.py vault`):
PASS, 4 contract clauses, 0 errors/warnings —
contract lint only, not proof. No clause weakened
(pbkdf2 length ensures unchanged; 3 added:
quarter_round + host quarter requires indices < 16,
records_offset ensures ≥ 128).

Round 26 tactic (rounds 24/25 method): counted loops
throughout (host SHA-256/SHA-1/ChaCha20-Poly1305/RNG
replaced with the proved appstore forms verbatim —
counted padding/block/poly1305-reduce/xor-stream,
wrapping bitlen/counter/u128 limbs, mask-before-cast;
`proofs/Invariants.antt` carries the appstore SHA
loop invariants), saturating offset/size arithmetic
(records_offset/image_size/table/record offsets),
mask-before-cast in v1 migration, `get()`/`get_mut()`
slice access everywhere in open/read/write (no slice
goal rests on a length guard), `#[unconfined]` format
(host RNG) alongside migrate/write_sector/selftest
(println IO).

## Real bugs found, reproduced before fixing

- `write_sector`/`read_sector` panicked when a caller
  truncated the pub `image` field or inflated the pub
  `sector_count` (direct indexing of image/generations;
  reproduced all four combinations). Now bounds-checked
  before any mutation: write returns false, read None.
- `format_with_salt` produced images `open()` refuses:
  iterations=0 (pbkdf2 clamps to 1, header stored 0),
  iterations > 10,000,000, sector_count > 1,000,000 —
  and sector_count=u32::MAX attempted a ~2.3 TiB
  allocation (arithmetic; not run). Now iterations
  clamp to 1..=10,000,000 and sector_count to
  ≤ 1,000,000 (open's own caps); stored header fields
  report the clamped values. The sector clamp itself
  is not differential-tested at the cap (a 1M-sector
  format writes 1M sectors); the header-rejection side
  is tested at cap+1/u32::MAX/midpoint/seeded-above.

## LenaOS merge needed (not done this slice)

`kernel/src/common/platform/vault.rs` (GUID line
preserved): clamp iterations/sector_count in
format_with_salt to open's caps (1..=10_000_000,
≤1_000_000) with named constants shared by open;
bounds-check image/generations in write_sector
(return false before bumping generation) and
read_sector (None) instead of direct indexing;
saturating offset arithmetic optional parity.
Verify-before-fix in LenaOS first (truncated-image
panic + zero-iteration unopenable), then
`cargo check -p kernel`.

Source: `kernel/src/common/platform/vault.rs`, 579
lines, md5 `3f4e585b44b46c5d972d8be3dfa9f939`, read
from `~/workspace/lenaos-beta101/slice6-docs`.
Translated `src/lib.rt` is 1043 lines including header
and host boundary block. Deviations D1 alloc::/core::
-> std::, D2 crate::/super::/spin edges -> explicit
`host` boundary block (real SHA-256/SHA-1/ChaCha20-
Poly1305 where semantics matter, recording stubs
elsewhere), D3 ensures/requires clauses. No unsafe in
source; none added.

## Findings still pinned, not fixed

- open() accepts trailing bytes beyond the expected
  image length and a sector_count of 0; iterations up
  to 10,000,000 are accepted from the header (a crafted
  image can make open() burn ~500x the default KDF work).
- Whole-image rollback is undetectable (documented in
  source: no trusted monotonic counter); the generation
  table is unauthenticated by design (tampering fails
  tag checks, but can deny service / force re-encryption
  generations).
- Key material (Vault.key, derived keys) is never
  zeroized on drop; passphrase strength is not checked
  in format().
- write_counter saturates at u64::MAX silently; sector
  generation exhaustion refuses writes (fail-closed)
  but there is no rekey path.
- v1 migration decrypts every sector into memory at
  once (sector_count up to 1,000,000 in open() implies
  up to ~512 MiB of plaintext buffers on first write).

## Files
- `src/lib.rt` — translation + round 26 tactic.
- `proofs/Invariants.antt` — host SHA loop invariants.
- `tests/differential.rs` — 126 checks, strip recipe
  in header.
