# folder-model — folder model / Resources / crash dumps / system webapps core

**UNVERIFIED as Rattle — not compiled or proved.** First slice of
Jeff's folder-model programme (20 Dec 2026), written in parallel
with the LenaOS Rust original
`kernel/src/common/process/folder_model.rs` under the standing
both-sides rule; GUID mirrored in both files
(`4f1bacd2-7512-51ed-b4a5-00bbadb07275`, deterministic UUIDv5 via
`tools/guid-link/guid_link.py`, name
`lenaos-link:component:folder-model`). Wired into `mod.rs`; shell `resources` command renders seeded table (slice 8).

Design (Jeff): everything is a folder. An installed PWA is a
folder wearing an app icon — primary click launches, right-click
→ "Resources" opens the folder (app data, documents, game saves,
crash dumps, backups). Documents, trash, backups, app data, user
account, A/B slots, crash dumps, model files, devices, shares,
game saves, albums and projects are folders opened the same way.
Bookmarks/shortcuts live on the desktop and in folders
(http/https only); the service worker stays hidden/integrated.

System webapps (Settings first, Paint earlier) are read-only
signed bundled folders. No raw filesystem, no shell: effects go
through the capability broker as intents; raw-FS/shell intents
are forbidden outright and a manifest asking for those caps is
invalid. State-changing intents (settings write, file save) need
user confirmation each time.

Crash-dump folders: deterministic name
`crash-<app>-g<generation>-t<tick>-<panic|fault|hang>`, strict
parse (no aliases), supervisor writes once at creation then
immutable, user may inspect/delete from Resources, GUID link
back to the crashed app. Clean exits are never dumped.

This slice is policy only: resource kinds, launch-vs-Resources,
read-only enforcement by actor, bounded folder table
(add/rename/remove gates), manifest + bookmark validation.
Terminal rendering done slice 8 (`resources` command + boot proof line, QEMU-verified seed/render); file-manager rendering, real filesystem backing and broker wiring are next. Differential 59/59, LenaOS unit 7/7. Differential tests run against
contract-stripped Rust; preflight must pass before any
proved-build attempt.
Slice 10: unified desktop/file-manager/taskbar click dispatch;
differential 73/73. Unverified as Rattle.
