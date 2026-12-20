# bundle2-notify — phone-companion notifications (HMAC, UDP/HTTP)

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **25/25 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle2-notify`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Slice B (20 Dec 2026). Source:
`kernel/src/common/bundle2/notify.rs`, 611 lines, md5
`89d135cbe1ed60c6442d6ad441c0b1cd`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Whole file,
mostly verbatim; deviations D1 alloc→std, D2 crate/super/
spin edges→host boundaries, D3 appended host block
(in-memory FS/net, recording drivers, deterministic
crypto stubs; SHA-256/BLAKE2s boundary copies are real
so vectors check, AEAD/DH/ECDSA/TLS stubs are consistent
fakes, not cryptography), D4 ensures
`{ result.len() == count }`. Sibling bundle2 modules are boundaries;
each is converted as its own component in this slice.

## Findings pinned, not fixed

- Pairing token is persisted in plaintext hex in /NOTIFY.TXT (persist()); anyone reading the boot disk can forge notifications. Transport is plain HTTP/UDP on the LAN (header states this): HMAC authenticates, text is readable.
- post() works while unpaired and has no field-length limits (verify_inbound caps app/title/body at 64/200/1000); outbound/history/toasts are capped 32/64/4 with remove(0).
- verify_inbound checks counter before HMAC, and accept_inbound rate-limits before verification, so forged packets consume the 60/min budget and can lock out the real phone for the window.
- A poll advances last_counter (shared with notify), so polling and notifying must share one monotonic counter sequence on the phone or one will replay-reject the other.
- toast_rects does not clamp to screen width: on a screen narrower than 356px x goes negative.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 25 checks, strip recipe in header.
