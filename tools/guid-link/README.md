# GUID linking — hard rule

Jeff, 20 Dec 2026: every functional area in LenaOS, LenaOS-Rattle and
apps office tools carries a stable GUID comment mirrored Rust ↔ Rattle,
stable if files move/rename. Games excluded. No hand-checking:
`guid_link.py generate` mechanically derives deterministic UUIDv5s from
component names, inserts `// LENAOS-LINK: <guid> component=<name> area=<name>`
(HTML comment in office tools), and writes `docs/GUID-INDEX.md/json`
(requirement → design → code → tests; FS/URS UNIMPLEMENTED where absent).

After any change on either side (standing parallel rule): run generate,
then `guid_link.py check` — reports unmatched, duplicated and drifted
GUIDs, missing markers. New features always add GUIDs via generate.
Run preflight too before any proved-build attempt.
