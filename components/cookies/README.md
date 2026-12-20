# cookies — Cookie jar, SameSite, persistence

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **39/39 passed 20 Dec 2026**. Preflight
(`tools/preflight/preflight.py cookies`): contract lint only,
not proof.

Slice C (20 Dec 2026). Source:
`kernel/src/common/net/http/cookies.rs`, 853 lines, md5
`84a395c73c53477a47656f12ab32102c`, read from
`~/workspace/lenaos-beta101/slice6-docs`.
796 of 809 non-blank source lines byte-verbatim;
deviations D1 alloc→std, D2 crate/super/spin/lazy_static→host
boundaries, D3 one ensures clause (structural bound only).
Url parse, wall clock, boot-disk file and system broker are host boundaries; clock scripted, persisted file inspected.

## Findings pinned, not fixed

- `Domain=co.uk` (or any public suffix) is accepted from a
  host under it: no public-suffix check on the Domain
  attribute, so supercookies can be set for sibling sites.
  `__Secure-`/`__Host-` name prefixes are not enforced, and
  cookie names are not validated (spaces etc. accepted).
- `load()` trusts /COOKIES.TXT: no 200-cookie cap, duplicate
  or expired entries are kept when the wall clock is unknown.
  Persistence is plaintext tab-separated via the system
  broker. SameSite=None+Secure set from http://localhost is
  stored but then never sent (Secure requires https in
  matching), an inconsistency with the localhost exception.
- document.cookie ignores SameSite (stated: first-party
  context, no cross-site iframes); header_for prunes expired
  cookies across all partitions. The module header still
  says foo.github.io siblings are same-site, but the suffix
  list now includes github.io (stale comment).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 39 checks, strip recipe in header.
