# http-client — HTTP/HTTPS client, URL, redirects, content-encoding

**UNVERIFIED — round 32 local prep (21 Dec 2026), not yet
compiled or proved with Rattle.** Differential tests against
contract-stripped Rust: **171/171 passed**. LenaOS host
regression (`tests/rattle_round32_http_host_test.rs` in
lenaos-bugfix, real cookies/brotli/websocket submodules,
scripted socket/DNS/TLS/permissions): **52/52 passed**.
`cargo check -p kernel` exit 0, 16 pre-existing warnings,
none in http. Preflight (`tools/preflight/preflight.py
http-client`): PASS, 8 clauses, 0 errors, 0 warnings —
contract lint only, not proof.

Attempt 3 fix (local, 21 Dec 2026): VM log
`/tmp/r32logs2/http-client.log` had 12 errors. `⊔` in
`default_port` ensures is not in scope; corrected to `⊎`
(the disjunction bignum proves with), clause unchanged in
meaning. The other 10 functions' goals were slice-fit /
overflow / underflow / index goals the auto tactic could
not bound: `parse_inner`, `decode_chunked`, `Url::parse`
now use `get()`/`checked_add`/`saturating_sub` at exactly
those sites (out-of-range/truncated is the same
`InvalidResponse`/`InvalidUrl`); `interim`, `header_count`,
`trailer_bytes`, redirect `depth`, and the host-stub
`next_fd`/`closes` counters use `saturating_add`;
`parse_ipv4` guards `i >= 4` before `bytes[i]`; host
`recv` uses `saturating_sub` + `get()`. All identity on
reachable inputs; panic becomes error/saturate only at
unreachable extremes. No clause weakened or removed.
Differential re-run after the fix: **171/171 passed**,
preflight PASS, 8 clauses. Still UNVERIFIED until the
VM proved build passes.

Source: `kernel/src/common/net/http/mod.rs` in
`~/workspace/lenaos-bugfix`, GUID link
`e29019ec-ea7f-5564-a627-584fc6c6707c` mirrored both sides.
No `unsafe`; none added. Deviations D1 alloc/core→std,
D2 crate/spin/lazy_static→host boundaries, D3 appended host
block (scripted socket with per-connection response scripts
and send/recv failure injection, DNS, TLS stream,
permissions broker, cookie jar, Brotli, gzip/deflate),
D4 ensures clauses on small pure functions
(`Method::as_str`, `Version::as_str`,
`normalize_dot_segments`, `default_port`, `parse_port`,
`valid_header_name`, `is_redirect`, `Client::new`);
IO-transitive callers and the response parser are
`#[unconfined]`. Siblings `brotli`/`cookies` are boundaries;
`brotli_dict`/`websocket` are placeholder modules.

## Round 32 bug fixes (verified pre-fix, fixed both sides)

Each was reproduced against the pre-fix code first (probe
program, overflow-checks on), then fixed identically in
LenaOS Rust and this component:

- **Scheme downgrade to plaintext**: any non-`https` scheme
  with an explicit port (`ftp://host:21`) was accepted and
  sent over plain HTTP; upper-case `HTTPS://host:443` was
  not `is_https()` and also went plaintext. Now only
  http/https parse, scheme/host normalised to lower case.
- **HTTPS skipped the resolved-IP private-address check**
  the HTTP path does for app principals. Shared helper now
  runs on both paths, before connect/handshake.
- URL parse: userinfo (`user@host`) accepted, empty host
  and port 0 accepted, fragment kept in the path and sent
  to the server, query-only URL mangled the host, IPv6
  literals unparsed, spaces/controls sent verbatim, signed
  ports accepted. All fixed; IPv6 literals parse (host
  stored bare, bracketed in Display/Host) but connecting
  still needs an IPv6 stack — resolve fails cleanly.
  `Url::validate()` re-checks hand-built URLs before the
  wire. Host label (63) / total (253) limits enforced.
- Request serialisation: caller headers could duplicate
  `Host`/`Content-Length` and inject CRLF; empty-body POST
  sent no `Content-Length`; `Host` omitted port 80/443
  regardless of scheme; `Version::Http2` was emitted as
  the request-line version. Now client-owned/invalid
  headers are refused in `header()` and skipped in
  `to_bytes()` even if inserted directly, defaults are
  suppressed rather than duplicated, body-bearing methods
  send `Content-Length: 0`, Host port is scheme-aware,
  wire version is HTTP/1.1 (1.0 preserved).
- Response parse: huge `Content-Length`/chunk size
  **overflowed and panicked**; incomplete CL body silently
  became empty; zero-header and no-reason-phrase responses
  were rejected; headers without a colon were silently
  skipped; duplicate differing CL was last-wins; chunked
  consumed-length was header + decoded, not wire, and a
  missing terminal chunk was accepted; 100 Continue was
  returned as the final response; status codes outside
  100–599 / non-3-digit were not checked; no header/body
  size cap. Now: truncation is an error, malformed headers
  and differing duplicate CL (incl. comma lists) are
  rejected, chunked returns wire consumed length incl.
  trailers and requires the terminal chunk, interim 1xx
  (except 101) is skipped (max 8), HEAD/204/304 carry no
  body, TE+CL framing follows RFC 9112 §6.3 with CL
  removed downstream, caps are 64 KiB headers / 256 header
  lines / 32 MiB wire response (decoded compressed bodies
  keep the existing 16 MiB cap).
- Client: partial `socket::send` was not looped (truncated
  request proceeded); recv/TLS-read error was treated as
  EOF and the partial response parsed; the fd leaked on
  connect/send error; 301/302 kept POST method+body (only
  303 converted); `Authorization` was stripped only
  cross-host, not on https→http downgrade or port change;
  `follow_redirects`/`max_redirects` had no setters;
  `timeout_ms` was a dead field. Now sends loop (zero
  progress is an error), transport errors are errors,
  socket/TLS close on every path, 301/302/303 convert
  POST (303 any non-GET/HEAD) to GET dropping body and
  Content-Type, credentials strip on any origin change,
  setters exist with max-redirects clamped to 100, dead
  field removed. Strict dotted-quad parsing (no leading
  zeros/sign) so the address checked is the address used.

## Residual risks / not fixed

- No client timeout enforcement of its own: plain socket
  recv has the socket layer's 10 s wait, TLS reads a 30 s
  deadline; a slow-drip server under the 32 MiB cap can
  hold a request for a long time.
- 32 MiB wire cap may refuse a legitimately large plain
  download (browser/podcast/Drive/CalDAV/revocation are
  the current callers; compressed bodies already capped
  at 16 MiB decoded). Jeff's call if a bigger cap is
  wanted.
- IPv6: parse/display only; no IPv6 connect path.
- Percent-encoded dot segments (`%2e%2e`) are not
  normalised in direct `Url::parse` paths (redirect
  resolution normalises literal dot segments); servers
  that decode them own that behaviour.
- Duplicate non-CL response headers remain last-wins
  (except Set-Cookie/Content-Encoding); obs-fold is
  rejected as malformed.
- Proof risk: host-stub `Mutex`/`OnceLock` closure goals,
  BTreeMap iteration in `to_bytes`/`redirect_headers`,
  string case-folding in `Url::parse`, and the
  `valid_header_name` length clause are the likeliest
  first-attempt failures. Parser/client IO paths are
  `#[unconfined]`, so a pass does not prove them.

## Files
- `src/lib.rt` — translation + host boundary block.
- `tests/differential.rs` — 171 checks, strip recipe in
  header (Jeff boundary method + seeded random).
- `proofs/Lib.antt` — auto-tactic only.
