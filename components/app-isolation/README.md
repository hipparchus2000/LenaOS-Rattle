# app-isolation — domain supervisor policy core (panic containment)

**UNVERIFIED as Rattle — not compiled or proved.** First slice of
Jeff's app-isolation programme (20 Dec 2026), written in parallel
with the LenaOS Rust original
`kernel/src/common/process/isolation.rs` under the standing
both-sides rule; GUID mirrored in both files.

Design: domains are the unit of containment — each browser tab,
app, system webapp and (later) driver server is a domain. A panic
kills that domain only. Tabs show a crash page (no restart loop);
apps/drivers restart with exponential backoff, max 3 per window,
then quarantine. Watchdog hang = crash. Child capabilities are a
subset of the parent's, granted at spawn, never widened.

This slice is policy only: no address-space mechanism, IPC or
capability broker yet — those call into this core next slices.
Differential tests run against contract-stripped Rust; preflight
must pass before any proved-build attempt.

Slice 2 (20 Dec 2026): shell integration — ShellIsolation binds
shell object ids (tab/app/system-webapp/driver) to domains, panic
routing by object, crash page + reload, restart timer tick(),
watchdog routing, quarantine reset. Driver isolation design slice:
fixed recovery order mask-interrupts → quiesce-DMA/IOMMU-revoke →
reset-device → restart → regrant-DMA → unmask; driver_may_restart
gates restart on pre-steps. Differential 26/26, LenaOS unit 10/10.
Mechanism (address spaces/IPC/broker) still next slices.

Slice 3 (20 Dec 2026): address-space/IPC/capability-broker mechanism
core — AddressSpace regions with W^X, overlap/align refusal, guard
pages, generation reset; bounded generation-tagged IpcRing (full =
backpressure, stale peer messages dropped+counted, batch drain);
CapabilityBroker intents (cap required, dangerous needs user
confirmation, self-widen always refused, audit counters).
Slice 4: supervisor crash dumps — bounded CrashDumpRing (32,
oldest overwritten+counted, clean exits not dumped),
route_and_dump so no crash path skips the dump, latest/count per
shell object. Differential 48/48, LenaOS unit 14/14, kernel build
clean, preflight clean (2 clauses). Arch page-table/IPC wiring and
shell UI for dumps still next; unverified as Rattle.

Slice 5 (20 Dec 2026): arch wiring mechanism models — per-domain
page-table roots/ASIDs with PTE flag translation (W^X refused at
translation, guard = not-present, generation switch flush plan,
teardown returns root), BrowserTabChannel shared-memory rings
(broker-decided intents + frames tab->shell, input shell->tab,
stale generation dropped, dead-tab frame cleared), driver IOMMU
DMA windows (overlap/align refused, translate faults counted,
revoke-by-domain quiesce), crash-dump UI rows + telemetry counters
(by cause/kind, broker/dump totals), deterministic seeded mutation
fuzz of the untrusted intent-frame parser (total parser, WidenCaps
frames rejected, round-trip invariant). Differential 70/70, LenaOS
unit 19/19, kernel build clean, preflight clean, GUID checker
128 entries problems=0. Arch CR3/IOMMU register writes and shell
UI rendering still next; unverified as Rattle.
