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

## Next slices

1. Shell integration: spawn a domain per tab/app window, route
   panic/fault through `on_crash`, crash page UI, restart timer.
2. Address-space mechanism + IPC rings; browser tab first.
3. Capability broker intents; permissions prompt on widening
   (never self-widening).
4. Driver domains, restartable, IOMMU/DMA containment.
5. Crash dumps/telemetry, fuzz untrusted parsers inside domains.
