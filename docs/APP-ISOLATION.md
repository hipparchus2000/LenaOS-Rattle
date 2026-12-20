# App isolation — design and slices

Jeff's pipeline, 20 Dec 2026: after Rattle first pass and GUID
linking, app isolation — browser and each tab, plus other apps, in
userspace so a panic does not take down LenaOS. Standing rule:
every change lands on LenaOS and LenaOS-Rattle in parallel, with
GUIDs (app-isolation GUID `542ee481-9099-59c5-a5d3-7f77efb7e9e0`).

## Shape

- **Domain** = unit of containment: browser tab, app, system
  webapp, later driver server. One domain crashing/hanging never
  touches siblings, parent, shell or desktop.
- **Policy core first** (slice 1, done): pure supervisor deciding
  crash-page vs restart-with-backoff vs quarantine, watchdog hang
  detection, capability masks granted at spawn, children subset
  only. No allocation/arch/IPC in the core, so it is identical in
  Rust and Rattle and differential-testable offline.
- **Mechanism next**: separate address spaces / userspace servers
  per domain, shared-memory rings + batching for frame/input,
  capability broker for privileged intents (settings/files/device),
  crash dumps with GUID links, supervisor restart of driver
  servers (riskiest first), IOMMU/DMA containment for drivers.

## Slice 1 (this slice)

- LenaOS: `kernel/src/common/process/isolation.rs`, wired as
  `process::isolation`, 6 unit tests.
- Rattle: `components/app-isolation/`, 13 differential checks,
  preflight clean (1 clause, 0 errors/warnings).
- Rules pinned: tab panic → crash page, sibling untouched; app
  restart backoff 100/200/400 ticks, 3 per window then quarantine;
  window reset after healthy run; child caps ⊆ parent; watchdog
  hang contained; clean exit/double crash no-ops.

## Slices 2-4 (done)

2. Shell integration: ShellIsolation domain per tab/app window,
   panic routing, crash page + reload, restart timer, watchdog.
   Driver recovery order + DMA gate.
3. Address-space/IPC/broker mechanism core: W^X regions, guard
   pages, generation reset; bounded generation-tagged IPC rings
   (backpressure, stale-drop, batch drain); capability broker
   (dangerous intents need confirmation, never self-widening).
4. Supervisor crash dumps: bounded ring, route_and_dump, per-object
   latest/count. Differential 48/48, unit 14/14, preflight clean.

## Slice 5-6 (done)

5. Arch mechanism models: per-domain roots/ASIDs, PTE flags,
   BrowserTabChannel rings, IOMMU DMA windows, crash UI rows +
   telemetry, intent-frame fuzz. Differential 70/70, unit 19/19.
6. Actual register wiring: CR3 load/readback asm (boot reload
   self-test), VT-d register probe + DMAR parse + gated enable
   sequence, shell `isolation` UI command, UpdateRollback A/B,
   GrantSet capability permissions, BackupRestorePlan.
   Differential 92/92, unit 25/25, preflight/GUID clean.

## Slice 7 (done, arch only)

Live domain roots + VT-d root/context tables. Domain PML4 =
kernel half (256..512) copied verbatim from the live kernel
root + domain-owned user half (0..256); certified roots only
reach CR3, LiveSwitchGate is browser-tab-first until a tab
switch is proven, load+readback with rollback to the
previous CR3. VT-d root (256 bus) / context (256 devfn) /
second-level table builders and validators (pass-through,
DID 0, write-only DMA refused); translation enables only
from a VtdTablesProof certifying validated tables, a context
entry and >=1 DMA mapping per assigned driver domain, and
explicit fault-isolation under INCLUDE_PCI_ALL — bounded
polls, TE rolled back on timeout/pending faults. No live
enable without tables/mappings, and not yet wired into
boot/shell runtime or QEMU-verified. Differential 132/132,
unit 31/31, boot self-test 23/23, preflight clean, kernel
build clean.

## Next slices

1. Wire slice 7 into runtime: allocate a browser-tab domain
   root frame, switch live in QEMU and back; allocate VT-d
   root/context/second-level frames for a driver domain and
   enable translation in QEMU (q35+intel-iommu), fault-test
   an unassigned device.
2. Folder-model/Resources + crash-dump folders + system-webapps core done (components/folder-model, GUID 4f1bacd2-7512-51ed-b4a5-00bbadb07275, differential 56/56, preflight clean); wire into shell/file manager next. Buglist/lint audit docs/BUGLIST-LINT-2026-12-20.md; protected-path read fixed both sides.
3. Rattle compile/proof session (paid 32 GiB) after backup
   restore test on real image.

## Slice 8 (live runtime proof)

Boot wiring in LenaOS `main.rs`: allocate browser-tab domain
root + PDPT frames, build/certify root (kernel half copied),
live CR3 switch, touch heap under domain root, return to kernel
root with readback. VT-d: root/context/second-level frames for
assigned driver domain (bus0 devfn 0xF8 slot, DID 4), AW from
CAP.SAGAW, certify with fault-isolate-unassigned, enable
translation, read FSTS/FRCD fault record, then disable TE
before drivers start DMA (proof + rollback, not yet permanent
enable). Fault decode/SAGAW/disable mirrored both sides.
Folder-model `resources` shell command seeded/rendered.
Buglist verify-before-fix subset in desktop UI.

### Slice 8 verification (20 Dec 2026 evening)

QEMU default: `[isolation] boot selftest 23/23 reload=ok`,
`live tab CR3 switch=Ok heap_ok=true return=Ok
tab_proven=true switches=1`, no DMAR, system ready.
QEMU q35+intel-iommu: DMAR parsed, VT-d proof `aw=Aw39
did=4 enabled=true translation=true fault_present=false
disabled=true (TE cleared pre-drivers)`, system ready.
Tests: LenaOS unit isolation 32/32 + folder-model 7/7
(one test-compile bug found+fixed: non-mut gate),
Rattle differential app-isolation 138/138 + folder-model
59/59, preflight 0 errors/warnings, GUID checker
index=129 problems=0, kernel build clean (16 pre-existing
warnings). Folder shell: `resources`/`isolation` serial
commands compile-wired but serial shell unreachable after
desktop launch, so a `[resources] boot proof` line seeds+
renders the same table at boot. Honest limits: VT-d proof
rolls TE back before drivers (not permanent enable, no
real device DMA fault-tested), tab root is boot proof not
per-tab runtime switching, Rattle unverified as Rattle
until paid compile/proof session (keep machine up until
all verified, Jeff 20 Dec).

## Slice 9 (per-tab runtime, permanent VT-d gate, shell model)

TabRuntime: per-tab certified roots, focus = CR3 switch decision
(flush on tab change), stale generation refused, reload bumps
generation, close/crash of active tab returns to kernel root.
VT-d permanent gate: TE stays on only when every present DMA
device is assigned with mappings and faults are under the limit;
otherwise rollback (QEMU INCLUDE_PCI_ALL unassigned case).
DmaFaultLog: isolate unassigned, quarantine assigned domain,
disable translation on fault storm. Folder file-manager nav
(launch vs Resources vs folder, history/back), per-app WindowSet
(many windows, taskbar, minimise/restore/focus), right-click
context menus identical desktop/file-manager with read-only
system entries refusing rename/delete. Mahjong tile faces drawn
(ivory tile, suit stripe) behind labels in browser render.
Differential app-isolation 151/151, folder-model 68/68,
preflight clean. Honest limits: tab runtime decisions boot-proved,
not yet driven by live browser tab focus; VT-d permanent only
when assignment is complete; Rattle unverified until paid session.

## Slice 10 (DMA enumeration, permanent VT-d, dispatch, backup)

PCI enumeration at boot builds a DmaInventory (bus-master bit or
known DMA class; bridges/host excluded, duplicates refused,
overflow counted). Every inventoried bus-0 device is assigned to
the kernel driver domain (DID 4) sharing a 0-16 GiB identity
window of 2 MiB second-level leaves; permanent VT-d TE stays on
only when assignment is complete and no fault appears, otherwise
rollback. QEMU q35+intel-iommu first run faulted SATA at IOVA
0x100015500 (just over the original 4 GiB window) — window widened
to 16 GiB and retested. Desktop dispatch unifies desktop /
file-manager / taskbar clicks; desktop_tab_focus refuses stale
generations; RestoreExecutor is verify->snapshot->apply->commit
with rollback on hash mismatch. Differential app-isolation
170/170, folder-model 73/73, unit isolation 34/34, folder-model
9/9, preflight clean, GUID checker index=129 problems=0.
Honest limits: identity window is not per-driver DMA windows yet;
desktop dispatch/tab focus boot-proved, not yet driven by live
mouse clicks; Rattle unverified until paid compile/proof session
(keep machine up until all verified, Jeff 20 Dec; x86 binaries to
be published as LenaOS-Rattle release if it compiles).

## Slice 11 (per-driver DMA windows, live mouse, backup wiring)

Per-driver DMA windows replace the one shared identity domain:
each inventoried device gets a unique DID (4..) and a bounded
window (storage/network 256 MiB, display/multimedia 64 MiB,
other 16 MiB) allocated non-overlapping from an IOVA pool;
translate only inside the window, revoke on quarantine, pool
exhaustion refused. Live mouse clicks in the desktop event loop
now route through desktop_dispatch (taskbar region vs desktop)
before the existing click handling. Backup restore drives the
RestoreExecutor state machine over the real selected files
(snapshot/apply/commit logged; archives over the 64-entry plan
cap restore without it, logged). QEMU q35+intel-iommu:
windows=6 live=6 first_did=4 last_did=9, permanent=KeepEnabled,
no fault, system ready. Differential app-isolation 178/178,
preflight clean, GUID checker index=129 problems=0, kernel
build clean (16 pre-existing warnings). Honest limits: window
IOVA ranges are allocated/recorded and DIDs are per-device, but
second-level tables still identity-map within the window until
drivers use a DMA-mapping API; mouse dispatch logs the unified
action, icon hit-testing still in ui.rs; Rattle unverified until
paid compile/proof session.

## Slice 12 (DMA-mapping API, icon hit-test, backup cycle)

Driver DMA-mapping API: DmaMappingTable maps physical pages
into a driver's own window (first-fit, no overlap), handing
hardware a true non-identity IOVA; translate only via a live
mapping of that driver, write needs writable mapping, unmap/
revoke_driver kill translation. ui.rs icon_hit_id feeds real
desktop/dock icon ids into desktop_dispatch (miss = Deny).
Full backup create->open cycle proof at boot (bundle1 archive,
2 files, byte-identical). Differential app-isolation 192/192.
Honest limits: second-level VT-d tables still identity leaves
until per-mapping leaf programming; backup cycle in-memory,
not disk archive restore in QEMU; Rattle unverified until
paid compile/proof session.
