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

## Next slices

1. Arch wiring: real page tables per domain (browser tab first),
   shared-memory ring transport, broker intents from shell/apps.
2. Driver domains in mechanism, IOMMU/DMA containment.
3. Crash-dump UI/folders, telemetry, fuzz untrusted parsers
   inside domains.
