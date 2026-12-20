# http-client — HTTP/HTTPS client, URL, redirects, content-encoding

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **72/72 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py http-client`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice E (20 Dec 2026). Source:
`kernel/src/common/net/http/mod.rs`, 1,024 lines, md5
`e85f95eee8a87a46aef3700ff193070c`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
987 of 1,024 lines byte-verbatim; deviations D1 alloc/core→std,
D2 crate/spin/lazy_static→host boundaries, D3 appended host block
(scripted socket with per-connection response scripts, DNS, TLS
stream, permissions broker, cookie jar, Brotli, gzip/deflate),
D4 ensures on `normalize_dot_segments`. Siblings `brotli`/`cookies`
are boundaries; `brotli_dict`/`websocket` are placeholder modules.

## Findings pinned, not fixed

- **Scheme handling can go plaintext**: any non-`https` scheme
  with an explicit port (`ftp://host:21`) is accepted and sent
  over plain HTTP; upper-case `HTTPS://host:443` is not
  `is_https()` and also goes plaintext. Unknown scheme without a
  port is rejected.
- **HTTPS path skips the resolved-IP private-address check** the
  HTTP path does for app principals (`check_resolved_ip` is only
  called in `request_http`).
- URL parse: userinfo rejected only incidentally (port parse
  fails), IPv6 literals unparsed, fragment kept in the path and
  sent to the server, empty host and port 0 accepted, scheme
  case-sensitive.
- Request serialisation is verbatim: caller headers can duplicate
  `Host`/`Content-Length` and inject CRLF; empty-body POST sends
  no `Content-Length`; `Host` omits port 80/443 regardless of
  scheme.
- Response parse: incomplete `Content-Length` body silently
  becomes empty (truncation accepted); status line without a
  reason phrase rejected; headers without a colon silently
  skipped; duplicates last-wins except `Set-Cookie` and
  `Content-Encoding`; chunked consumed-length return is header +
  decoded length, not wire length; no header/body size cap on
  plain bodies (read-to-close, unbounded `Vec`).
- Client: `timeout_ms` field never read (compiler warning),
  `follow_redirects`/`max_redirects` have no setters; partial
  `socket::send` is not looped (truncated request proceeds);
  recv error is treated as EOF and the partial response parsed;
  301/302 keep method+body for POST (only 303 converts);
  `Authorization` is stripped cross-host but other sensitive
  headers are forwarded.
- Doc comment claims HTTP/2; the client speaks HTTP/1.1 only
  (`Version::Http2` is parse-only).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 72 checks, strip recipe in header.
