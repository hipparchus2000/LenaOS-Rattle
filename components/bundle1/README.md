# bundle1 — Bundle 1: privacy switch, WiFi assessment, CalDAV/IMAP sync, maps, LENABAK1 backup, UVC, power policy

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **98/98 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py bundle1`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Source: `kernel/src/common/platform/bundle1.rs`, 2263 lines, md5
`f821900f2495cb5fe797cbdfa346f569`, read from
`~/workspace/lenaos-beta101/slice6-docs`. Translated file
`src/lib.rt` is 2776 lines including header and the appended
host boundary block. Whole file mostly verbatim; deviations
D1 alloc::/core:: -> std::, D2 crate::/super::/spin edges ->
explicit `host` boundary block (real SHA-256/SHA-1/
ChaCha20-Poly1305/in-memory case-insensitive FS where
semantics matter, recording stubs elsewhere), D3 one
single-line ensures clause, D4 findings pinned not fixed.
No unsafe in source; none added.

## Findings pinned, not fixed

- set_wake_armed(true) never stores WAKE_ARMED=true itself; capture_allowed requires wake_armed() AND accessibility WakeWord, so arming depends on the accessibility layer setting the flag back (load_privacy) — if it does not, wake capture stays refused while the log says ARMED. privacy_report says 'explicit-only' whenever unmuted, even when wake is armed.
- host_is_local filter_map parse: '127.0.0.1.evil' yields 4 numeric parts and counts as local, so Basic auth over plain HTTP would be allowed to that hostname; '127.1' style forms are not local. caldav_query_body interpolates start/end into XML unescaped.
- CalDAV/IMAP index serialisation escapes only summary (cal) / replaces newline with space (mail): '|' or newline in uid/etag/href/from/subject corrupts or loses data on round-trip; CR is not cleaned in mail fields.
- parse_imap_fetch searches UID/FLAGS/RFC822.SIZE in the whole response including the header literal, so a crafted Subject can spoof fields; literal length is capped for storage but the scan jumps the full declared length.
- IMAP greeting is a single read (a split greeting fails), tagged-OK detection is substring search (a literal containing the marker can end the read early), and UID FETCH first_uid is UIDNEXT-count, not the most recent count messages when UIDs are sparse.
- MapPack accepts entries with x/y outside the zoom range, duplicate (zoom,x,y) entries (binary search picks one), and offsets pointing into the header/index; attribution is lossy UTF-8.
- UvcAssembler: an oversize payload clears the frame but later payloads keep appending to the poisoned frame; if FID toggle and EOF complete two frames in one feed, only the first is returned and the second is counted done but discarded.
- power_advice ignores freq-capped (bit1) and soft-temp-limit (bit3) current bits on their own, and a negative/implausible temperature reads as Normal. validate_nvram: a later invalid macaddr= clears an earlier valid one; duplicate keys are accepted.
- backup_open accepts plain_len smaller than the archive structure implies only via later checks; passphrase minimum is length in bytes, not characters/entropy. Sync response size caps are checked after the whole body is downloaded.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 98 checks, strip recipe in header.
