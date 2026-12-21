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

Slice 6 (20 Dec 2026): actual register wiring + shell UI +
rollback/grants/backup cores. CR3: cr3_value/validate_switch
pure, read_cr3/load_cr3/invlpg real asm on x86_64 bare metal
(host/Rattle stub refuses), apply_switch_plan load+readback;
kernel boot reloads current CR3 (TLB flush) and prints boot
self-test. VT-d: register offsets, GCMD/GSTS/RTADDR/CCMD
encode/decode, pure DMAR parser, probe_vtd_mmio volatile reads,
vtd_enable_translation sequence (root table -> SRTP poll ->
global context invalidate -> TE poll, bounded) gated until
root/context tables exist; ACPI walk captures DMAR base and
boot probes real registers when firmware describes an IOMMU.
Shell UI: fixed-line status renderer + terminal `isolation`
command (status/crash/reload/tick) over live shell state.
UpdateRollback A/B pending-boot attempts -> rollback (mirrors
ota mark_boot_good/bootloader counting), GrantSet capability
permissions (dangerous needs confirmation, expiry, revoke,
spawn caps = requested ∩ granted), BackupRestorePlan
(verify-first manifest checksum, duplicate refusal, secrets
skipped unless asked, dry-run, rollback snapshot required;
mirrors platform/backup.rs). Differential 92/92, LenaOS unit
25/25, preflight clean, GUID checker problems=0. Per-domain
CR3 switch with live domain roots and VT-d enable with real
root/context tables still next; unverified as Rattle.
QEMU evidence (20 Dec 2026): default machine boot
`[isolation] boot selftest 15/15 cr3=0x1df93000 reload=ok`,
no DMAR; q35+intel-iommu boot DMAR parsed (1 DRHD, regs
0xfed90000) and real VT-d registers probed
ver=0x10 cap=0xd2008c22260206 ecap=0xf00f4a gsts=0x0.
Shell command live exercise blocked by first-boot setup
wizard on the test image; renderer unit-tested, command
compile-wired in main.rs dispatch.

Slice 7 (20 Dec 2026): live domain roots + VT-d root/context
tables, arch only, no live enable without tables/mappings.
Per-domain CR3: build_domain_root copies the kernel half
(PML4 256..512) verbatim from the live kernel root and takes
the user half (0..256) from the domain alone — shell user
mappings are never inherited, user-accessible kernel entries,
stale non-present entries and an empty kernel half are
refused; validate_domain_root re-checks bit-identical kernel
half + non-empty user half; install_user_pml4 cannot write
the kernel half. certify_domain_root mints the only token
the live switch accepts; LiveSwitchGate is browser-tab-first
(driver/app/system kinds refused until a tab switch is
proven), live_switch_plan requires a valid previous CR3 for
rollback, execute_live_switch/return_from_domain are real
CR3 load+readback on x86_64 bare metal with reload-previous
rollback on mismatch (host/Rattle stub refuses, gate
unproven). VT-d: VtdRootTable (256 bus entries) and
VtdContextTable (256 devfn entries) builders/validators —
pass-through TT, DID 0, reserved bits and stale entries
refused, FPD left 0 so faults report; second-level PTE/index
builders (write-only DMA refused, intermediate levels R|W);
DriverDomainAssignments (one owner per device, DID =
domain+1, mapping counts, revoke-by-domain).
certify_vtd_tables mints VtdTablesProof only when root +
context tables validate, context count matches present
buses, every assigned driver domain has a context entry and
>=1 second-level mapping, and INCLUDE_PCI_ALL is either
fully assigned or explicitly fault-isolated;
vtd_enable_translation_proven accepts only that proof,
bounded polls, refuses to swap root under live translation,
and rolls TE back off on timeout or pending faults.
Differential 138/138, LenaOS unit 32/32, boot self-test
23/23, preflight clean (2 clauses), kernel build clean.
Slice 8 wired into boot and QEMU-verified: live browser-tab
CR3 switch+return (heap_ok, tab_proven) and VT-d enable
proof on q35+intel-iommu (translation on, no fault, TE
cleared pre-drivers). Not permanent VT-d enable and no
per-tab runtime switching yet; unverified as Rattle.
Slice 10: DMA inventory/assignment, 16 GiB identity-window
permanent VT-d gate, desktop tab focus, backup restore executor;
differential 170/170. Unverified as Rattle.

Round 7 pointer proofs (21 Dec 2026, proved census11/12): the 11
number->pointer cast errors were all VT-d MMIO in
probe_vtd_mmio / vtd_enable_translation /
vtd_enable_translation_proven / vtd_disable_translation /
vtd_read_fault (plus the read_volatile/write_volatile helpers).
Userspace Rattle has no MMIO and casts have no generated proof, so
these are now host stubs that validate purely then refuse — the
behaviour this README and the differential tests already described
("host/Rattle stub refuses"), matching load_cr3/read_cr3. Real
register sequencing stays in the LenaOS kernel counterpart; pure
VT-d encode/decode, table certification and VTD_ENABLE_SEQUENCE
remain here as the proved-able surface. No by-hand proof was
written: a hand proof of an MMIO cast would claim more than
userspace can honour.

Round 36 (21 Dec 2026, proved-build prep, UNVERIFIED as
Rattle): audit fixes both sides (this component and LenaOS
`kernel/src/common/process/isolation.rs`), differential
262/262, LenaOS host regression
`tests/rattle_round36_app_isolation_host_test.rs` 72/72,
kernel unit tests 36/36, preflight PASS (12 clauses).
Pre-round differential failed: `execute_live_switch`
returned `ReadbackMismatch`, not `HostStub` — round-7
stubbing left the CR3 bodies live over no-op load/read;
`apply_switch_plan`/`return_from_domain` likewise. All
three now validate-then-refuse exactly as the LenaOS host
build, gate untouched.

Bugs fixed: spawn parent -2 treated as root (unclamped
caps), dead parent spawning, unknown cap bits granted
(new `cap::ALL` mask), stopped-slot reuse at generation 1
(stale IPC aliasing; generation now monotonic per slot),
heartbeat moving backwards, `tick()` auto-restarting
drivers without DMA quiesce (new gated `restart_driver`),
watchdog restart backoff flat instead of escalating,
reload losing parent linkage, null-page/zero/unknown/
guard-combo region perms and `may_access(want=0)`, arch
root-frame sharing and live-slot overwrite, stale-
generation tab channel speaking for a restarted domain,
raw ring WidenCaps and 2^32-truncated intent codes
delivered by `poll_intent`, IOMMU/DMA-mapping physical-end
overflow, DMAR INCLUDE_PCI_ALL missed on later DRHD /
host-address-width off by one / trailing partial entry /
unaligned register base, grant expiry merging (permanent
grant expired early; dangerous expiring grant extended
forever by a later permanent grant — grants now split by
expiry, revoke covers every entry), backup checksum
ignoring secret/category, restore executor rewinding on
second snapshot and continuing after rollback, status
rows hiding object ids > 63 and UTF-8 truncation emptying
a line, PML4 reserved bits 6-7 accepted, forgeable
`BuiltDomainRoot`/`VtdTablesProof` tokens (pub fields now
private with getters), VT-d context FPD accepted at
validate, `certify_vtd_tables` accepting a device on a
bus with no root entry / extra context entries /
per-domain instead of per-device mappings (contexts now
bound by present-bus order and exact devfn DID), tab root
sharing / unmasked root / reload-while-active focus
returning AlreadyActive, bridge counted DMA-capable,
identity window for 0 RAM, DID 0/duplicate/wrap, revoked
window slot leak, `allocate_all` partial allocation (now
all-or-nothing), DMA mapping phys 0, pub `count` fields
panicking slices (clamped), `assign_all` caller-bounded
loop, saturating counters throughout.

Contracts: the 2 pre-existing clauses retained
unweakened; 10 true structural clauses added
(`intent_code` 1..10, `render_isolation_status` bound,
`pml4_index`, VT-d fault record bounds,
`identity_window_gib`, `window_size`), bounds named in
`specs/Lib.antt`. No clause was weakened or corrected.
False pins corrected with counterexamples: differential/
kernel `caps_for(7,1000)==0` (grant-expiry merge bug —
network grant must survive camera expiry), kernel
`pci_is_dma_capable(bridge, bus-master)==true` and
`identity_window_gib(0)==1`. The five unbounded loops
(IpcRing pop/drain, poll_intent, parse_dmar, DMA
first-fit) plus the status render loop are counted loops
with records in `proofs/Invariants.antt`, following the
pdf/permissions pattern. Policy conformance remains
pinned by differential tests, not claimed by clauses.
Risks for the proved attempt: `std::fmt::Write` impl and
`write!` in status rendering, iterator adapters
(filter/count/max_by_key/from_fn), unsafe stub signatures,
and the drain invariant's `min` bound are the likeliest
first errors; generation exhaustion at u32::MAX still
saturates in Supervisor (TabRuntime reload refuses).

Round 36 attempt 3 (21 Dec 2026, from the 60-error
attempt-2 log /tmp/r36b/app-isolation.log, UNVERIFIED
as Rattle): the 3 invariant errors were inclusive
ranges (parse_dmar, DmaMappingTable::map — iterator
records with no counter field) and a missing loop-l
record (render clear loop); all three loops are now
exclusive counted ranges with records, plus a
running_count record for its ensures bound. The 57
tactic-goal errors are shaped in src, mirrored in
LenaOS isolation.rs: negative-id guards before i32 ->
usize casts (the cast obligation is false unguarded),
counted loops in place of filter/count/any/find
closures, get/get_mut in place of direct indexing,
saturating counters throughout, masked fuzz byte,
usize comparison in certify_vtd_tables. Three true
live_len ensures bounds added (15 clauses total);
no clause weakened. Remaining cast/slice obligations
carry grind answers in proofs/Lib.antt, labels from
the log. Differential 262/262, LenaOS host regression
72/72, preflight PASS (15 clauses, 0 warnings).
