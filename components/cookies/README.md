# cookies — Cookie jar, SameSite, persistence

Round 28 fix iteration 2 (21 Dec 2026, local only): the
second VM proved build was down to 1 error --
parse_expires overflow_sub-cur (`48 <= b` at `b - b'0'`
in the time-field scan; the loop invariant does not
carry that span bytes are digits/colons). Fixed in code,
both sides, no clause/invariant change: the digit branch
is guarded by `b.is_ascii_digit()` (the day/year scan
pattern, which proved), a non-digit sets `bad` and
rejects the date -- unreachable by span construction,
so behaviour is unchanged. Differential **93/93**, host
regression **33/33**, preflight PASS (1 clause) rerun;
proved build not yet re-attempted.

Round 28 fix iteration 1 (21 Dec 2026, local only): the
first VM proved build failed 4 errors
(registrable_domain, parse_expires, parse_set_cookie,
host with_system_broker). Fixes, behaviour unchanged
and mirrored in LenaOS cookies.rs: registrable_domain
rebuilt with counted trim/build/suffix scans, sentinel
dot positions and byte-wise ASCII lowering (non-ASCII
chars copied whole), so the length ensures follows
from the loop invariants instead of the
trim/lowercase/slice specs; parse_expires rebuilt with
counted month/colon/span/field/token scans, sentinel
day/year (0 = unseen) and capped digit values
(1000 time, 100000 token), invariants carrying
day ≤ 31 / year ≤ 9999; parse_set_cookie quoted-value
slice via get() (no fits goal); host with_system_broker
gains + Unconditional and #[unconfined] (appstore
idiom), host timer/LazyMutex surface trimmed to what
is used. No clause weakened or corrected.
Differential **93/93**, host regression **33/33**,
preflight PASS (1 clause) rerun after the iteration;
proved build not yet re-attempted.

Round 28 slice (21 Dec 2026, local prep, first VM proved
build failed -- see fix iteration above): counted `unesc` loop and
counted `registrable_domain` dot scan (replacing
split/collect/format/join) with invariants in
`proofs/Invariants.antt`, saturating seq/civil-date/host
counters, `#[unconfined]` on the IO-transitive callers
(persist/apply/header_for/document_cookie/
set_document_cookie/count/parse_set_cookie), single
eviction in apply (reachable-state bound: load caps at
200, replace does not grow, push adds at most one).
No clause weakened or corrected; the one
`registrable_domain` ensures (result no longer than
input) is unchanged and now follows from the result
being a suffix slice of the trimmed ASCII-lowercased
host. Differential **93/93** (stripped Rust,
overflow-checks on; Jeff boundary pair-total
4095/4096/4097 + seeded-random 3 in/2 above/2 below,
Max-Age i64::MIN/half/MAX, Expires hour/minute/second
and month-day boundaries, registrable dot counts),
preflight PASS (1 clause, 0 errors/warnings).

Real bugs fixed, each reproduced before fixing (probe
in stripped Rust, overflow-checks on), and merged into
LenaOS `kernel/src/common/net/http/cookies.rs` (GUID
line preserved, `cargo check -p kernel` exit 0, host
regression `tests/rattle_round28_cookies_host_test.rs`
33/33):

- `Expires` with a huge hour overflowed `hh * 3600`
  and panicked (server-controlled). Time fields are
  range-checked now (hour <= 23, minute/second <= 59),
  the time span is blanked before the day/year scan
  (a missing day was taken from the hour), and the
  day must exist in the month (31 Feb rolled into
  March). An invalid date ignores the attribute:
  session cookie, not persisted (RFC 6265bis).
- Supercookies: `Domain=com`, `Domain=co.uk` and
  `Domain=github.io` were accepted and sent to sibling
  sites. Public-suffix Domains (single label or in
  the two-level list) and empty-label domains are
  rejected now.
- `__Secure-` / `__Host-` prefixes were unenforced.
  Now: Secure required; `__Host-` also explicit
  Path=/ and no Domain attribute (case-insensitive).
- Cookie names with spaces/CR/LF and values with
  CR/LF were stored and emitted verbatim in the
  outgoing Cookie header (injection). Names must be
  RFC 7230 tokens, values control-free now.
- Secure cookies set from http://localhost were
  stored but never sent. Localhost/127.0.0.1 receive
  their Secure cookies over http now.
- `load()` trusted /COOKIES.TXT: 501 entries loaded
  past the 200 cap, duplicates kept, %-escaped CR/LF
  names accepted. Cap, dedupe and name/value
  validation apply during load now.

Still pinned, not fixed: no full public-suffix list
(an unlisted two-level suffix can still be a Domain);
values may contain spaces; persistence is plaintext
tab-separated via the system broker; expired entries
are kept/sent while the wall clock is unknown;
document.cookie ignores SameSite (first-party
context, no cross-site iframes); header_for prunes
expired cookies across all partitions.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 93 checks, strip recipe in header.
- `proofs/Invariants.antt` — counted-loop invariants (round 28).
