# browser-session — browser session, navigation, input/events, global API

**UNVERIFIED — not proved with Rattle.** Round 37 shaping
(21 Dec 2026) against `/tmp/r37-browser-session-2.log`
(88 errors: 22 IO-confinement, 66 tactic goals); **no VM
proved-build run this slice, so still unproved** until the
next one. Differential tests against contract-stripped Rust
(overflow checks on): **132/132 passed 21 Dec 2026** (120
original + 12 round-37 boundary). Preflight
(`tools/preflight/preflight.py browser-session`): 26 clauses,
0 errors/warnings — contract lint only, not proof.

Round 37 shaping (proved patterns from image-merged/video/
wasm/permissions; no clause or test weakened, no grind
answers added): `#[unconfined]` propagated transitively to
honest IO callers (navigate/fetch/render/dispatch/pointer/
keyboard/global wrappers); bounded-float helpers
(`bound_f32/f64`, `add/sub/mul/div_1e9[_f64]`, trunc-from-
IEEE-bits, bit-constructed f32<->f64 and u64->f64, exact
int->float clamped at 2^24, JS timestamps capped 1e12 ms)
with finiteness vocabulary in new `specs/Lib.antt`;
saturating counters/arithmetic; `get`/`first`/`last` over
indexing/slicing; closure-to-match/nested-fn where the
closure call carried an overflow/cast precondition;
`+ Unconditional` on `with_framebuffer`'s callback;
host-stub shaping (lock counters saturating, parser
slicing get-based, framebuffer index in usize).
Behaviour changes, all at extremes: empty animation
skipped (was `frames[0]` panic — real latent bug); NaN/inf
geometry, scroll and JS numbers clamp/map to bounds
instead of poisoning; range step with min>max yields a
bound (was `f64::clamp` panic); mouse button >= 8 maps
modulo 8 (was debug panic); float->int clamps at ±1e9,
int->float caps at 2^24 (1e12 for timestamps). Identity
within caps for reachable page values.

Rattle slice D (20 Dec 2026). Source:
`kernel/src/common/browser/mod.rs`, 5583 lines, md5
`a1acca5bec90729f12230756f3bce7e4`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
Leading module doc (5 lines) summarised here/in the
lib.rt header, not carried. 5393 of 5578 body lines
byte-verbatim; deviations D1 alloc→std, D2
crate/super/spin/lazy_static→host boundaries, D3 appended
host block (scripted sibling boundaries for html (minimal parser/DOM), css, js (property-bag wrappers + dispatcher model), layout (20px stacked boxes), render, image, video, wasm and placeholder codec modules; kernel boundaries for timer/audio, hanglog, mm heap pressure, notify, sha256 stand-in, platform permissions/clipboard, net/DHCP/HTTP and boot-disk FS. Sibling behaviour lives in its own components; these stubs only model the surface this file calls),
D4 ensures on BrowserConfig::default (viewport_width == 1024).

## Findings pinned, not fixed

- URL parsing is split-based: a second `://` anywhere is InvalidUrl; unparseable/overflowing ports stay in the host with the default port; fragment is split before query so `#f?q=1` loses the query; scheme is case-sensitive (`HTTP://` parses, fetch rejects UnsupportedProtocol); `data:` URLs fail parsing (no `://`).
- Unknown extensions default to Html content type, so `.json`/`.png` navigations are parsed as HTML; ContentType Json/Text/Image/Unknown and UnsupportedContentType are unreachable from `content_type()`. Protocol-relative `//host/path` resolves onto the base host.
- CSS/JS/WASM navigations keep the previous document/title; a CSS apply failure aborts navigation after `current_url` was already updated. HTTP error status is HttpStatus and keeps the old page; heap Refuse tears down JS, keeps the document as a static shell, and refuses with OutOfMemory; Warn toasts once per crossing.
- `set_focus` with an invalid/non-focusable path filters to None and blurs (returns true); a11y activation of a link navigates via the default action even though handled=false (no JS handler); single-line inputs strip newlines on insert; form reset restores install-time values but re-applies the current `checked` attribute (no initial checked snapshot); viewport clamps silently to 320..1920 x 240..1200.
- `eval_js` statement detection is textual (any `;` or listed prefixes), so `1;` returns "undefined"; fragment links do not navigate (anchor scroll TODO in source); form POST is logged/treated as GET (source comment).

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 132 checks, strip recipe in header.
- `specs/Lib.antt` — finiteness vocabulary for the bounded-float helpers (round 37).
