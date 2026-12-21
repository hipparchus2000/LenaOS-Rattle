# bundle2-notify — phone-companion notifications (HMAC, UDP/HTTP)

**Round 29 fix slice (21 Dec 2026, local only, not
pushed, no SSH).** For the 21 r29 errors:
`#[unconfined]` on `verify_poll` (calls `persist`;
handle_udp/handle_http already were) and
`draw_toasts` (graphics IO), toast_rects loop
invariant for its unchanged ensures,
cap-before-push queues (post/accept_inbound),
counted byte-level json_escape, snapshot
outbound_json, counted poll_http/stop_listening
loops, guarded poll slice, try_from casts, host
helpers in proved form (hex_decode masks, counted
read_kv, facepin fill_bytes, retain
unlisten/close, restated receive bounds),
invariants for the counted loops. No clause
weakened. Differential **38/38**
(overflow-checks on). Preflight: 1 clause,
0 errors/warnings. Behaviour identical on
reachable values.

**UNVERIFIED — translated, not compiled or proved with Rattle yet.**
Round 29 local prove-prep (21 Dec 2026): counted
toast/outbound/draw loops, saturating counters and
toast/Content-Length arithmetic, guarded slices,
`#[unconfined]` IO callers, host block trimmed to the
surface used with vault-form SHA-256 + facepin
hex_encode (invariants in `proofs/Invariants.antt`).
Differential tests against contract-stripped Rust
(overflow-checks on, Jeff boundaries + seeded random
+ type extremes): **38/38 passed** (fix slice; was 32/32). Preflight:
1 clause, 0 errors/warnings — lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/notify.rs`, 611 lines, md5
`89d135cbe1ed60c6442d6ad441c0b1cd`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; round 29 fixes merged back to LenaOS
(both sides in step, regression
`tests/rattle_round29_slice_c_host_test.rs` in LenaOS).
Deviations D1 alloc→std, D2 crate/super/spin edges→host
boundaries, D3 appended host block (trimmed round 29;
real SHA-256/HMAC boundary), D4 ensures
`{ result.len() == count }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Pairing token is persisted in plaintext hex in /NOTIFY.TXT (persist()); anyone reading the boot disk can forge notifications. Transport is plain HTTP/UDP on the LAN (header states this): HMAC authenticates, text is readable.
- post() works while unpaired and has no field-length limits (verify_inbound caps app/title/body at 64/200/1000); outbound/history/toasts are capped 32/64/4 with remove(0).
- verify_inbound checks counter before HMAC, and accept_inbound rate-limits before verification, so forged packets consume the 60/min budget and can lock out the real phone for the window.
- A poll advances last_counter (shared with notify), so polling and notifying must share one monotonic counter sequence on the phone or one will replay-reject the other.
- toast_rects does not clamp to screen width: on a screen narrower than 356px x goes negative.

Round 29 bugs verified pre-fix then fixed both sides:
toast_rects(i32::MIN) panic and HTTP Content-Length
u64::MAX overflow panic in poll_http. Remaining
findings above are pinned, not fixed.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 38 checks, strip recipe in header.
- `proofs/Invariants.antt` — toast/json/poll/host counted-loop invariants.
