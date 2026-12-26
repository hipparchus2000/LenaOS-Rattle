# LenaOS/Rattle 1.1 branch

Jeff, 26 Dec 2026: new branch porting LenaOS 1.1, GUID rule, then
fastRattleCheck. Supersedes prior rule "1.1 LenaOS only, not Rattle"
— latest instruction wins. New GUIDs mirrored=no unless Jeff says.

Basis: LenaOS 1.1 master 98a9eca (unproved; 124/124 = 1.02/Rattle
census) vs Rattle 124 components.

## First slice (contract-seeded bounds models, honest stubs, UNPROVED)
- dma-windows (isolation.rs DMA windows, MAX 16)
- backup-plan (backup_plan.rs, path 192/component 128/min sectors 4096)
- ipp-discovery (ipp_discovery.rs caps 4096/128/16/1024, poll >=250ms)

## Second slice (contract-seeded bounds models, honest stubs, UNPROVED)
Choice: most bounds-dense remaining — entropy-router (caps
512/256/4000/1200/2000/2000/65536, budget 100000mp, escalations
1000, cost>0, score>=350), accessibility11 (queue 16, text 240,
kind 32, magnifier 10..40 tenths), ipp-job (attributes 512,
values 4096, collection depth 4). GUIDs mirrored=no, index 135.

## Remaining 1.1 port queue
SMP release/GEMV (smp.rs), Bluetooth pairing + bt_wire, Atheros
ieee80211 MLME, VT-d runtime planners, Composer,
LenaAI bridge, system webapp/Settings,
backup real-disk restore, CSSOM, F64 SMP dispatch.
Existing Rattle components needing 1.1 delta review: bluetooth,
backup, css, html, js, permissions, users, accessibility.

fastRattleCheck = fast inner loop only; full Rattle remains gate.
No publishing/claims until evidence.

## fastRattleCheck run 26 Dec 2026 (measured, this VM)
Branch: 1,540 clauses (A 982 / B 494 / C 64), 95.8% A+B,
120 components with clauses, 113 fully A/B, 6.1s, 25.2MB peak.
Base snapshot: 1,528 clauses (A 970/B 494/C 64), 117/110, 5.6s.
Delta = +12 tier-A clauses from the 3 new components.
Preflight new components: 12 clauses, 0 errors/warnings, PASS.
Kernel VC discharge: 16/16 bounds VCs proved + certificate-verified
(0.006s). Checker tests 11/11. Coverage % is clauses, not difficulty;
new components are bounds models/stubs, UNPROVED.

## fastRattleCheck second slice 26 Dec 2026 (measured, this VM)
Branch: 1,558 clauses (A 1000 / B 494 / C 64), 95.9% A+B,
123 components with clauses, 116 fully A/B, 0.45s, 25.4MB peak.
Delta vs first slice = +18 tier-A clauses from 3 new components.
Preflight new components: 18 clauses, 0 errors/warnings, PASS.
Checker tests 11/11. Bounds models/stubs, UNPROVED; full Rattle gate.
