# desktop — desktop manager, HTML pages, hosted-app content

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Offline conversion, no server. Differential tests against
contract-stripped Rust: **40/40 passed 20 Dec 2026**.
Preflight (`tools/preflight/preflight.py desktop`): 1 clause,
0 errors/warnings — contract lint only, not proof.

Tranche 5 slice 6 (20 Dec 2026), after Jeff's explicit
go-ahead to convert `desktop/mod.rs` and run stripped-Rust
tests/preflight. Source:
`kernel/src/common/desktop/mod.rs`, 1,529 lines, md5
`c6d01c94bc995d2adff7fd6709c0fae8`, read from
`~/workspace/lenaos-beta101/slice6-docs`. No `unsafe`; none added.
1,511 of 1,525 body lines byte-verbatim; deviations D1
alloc→std, D2 crate/spin/lazy_static→host boundaries,
D3 appended host block (lazy mutex, users login/current,
ui open_app recording), D4 ensures on `get_max_z_index`.
Sibling `ui` is a boundary; `apps`/`embedded_icons`
declarations are placeholder modules in this component
(apps converted separately as desktop-apps; embedded
icons are generated data outside the tranche).

## Findings pinned, not fixed

- **HTML login page still prints default credentials**
  `admin/admin` and `user/user`, unlike the pixel login
  screen where TK-21 removed them.
- Desktop HTML interpolates window titles, desktop item
  names/paths and app names/titles/descriptions unescaped.
- Generated desktop page renders icons/taskbar/menu but
  no window elements or window content.
- Focus does not clear other `Focused` windows; minimize
  leaves active window active; maximize toggles minimized
  straight to maximized; close refocuses highest ID, not
  highest z; singleton relaunch does not un-minimize.
- Logout clears desktop state but makes no users-edge
  logout call; launching apps after logout still works.
- Hosted JS uses `postMessage(..., '*')`; browser iframe
  sandbox combines `allow-scripts` with
  `allow-same-origin`; file/process/user lists use
  `innerHTML`; browser navigation defaults to `http://`.
- `wallpaper` and `taskbar_height` fields never read
  (compiler warning); browser title remains WebbBrowser.

Fixes are LenaOS source changes for Jeff to commission;
translation is verbatim.

## Files
- `src/lib.rt` — translation.
- `tests/differential.rs` — 40 checks, strip recipe in header.
