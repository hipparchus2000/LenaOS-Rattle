# LenaOS-Rattle

Complete operating system (x86_64 and ARM64) with its own browser, desktop
and local inference engine to facilitate airgapped local intelligence,
written in Anthropic Rattle by LLMs — originally Kimi and Claude, more
recently Muse.

A lean OS and desktop with built-in inference engines — a low attack
surface for local embedded intelligence. This is the Rattle translation of
[LenaOS](https://github.com/hipparchus2000/LenaOS): same system, verified
component by component.

> **Status (19 Dec 2026): phase 1, verified core on Linux — not bootable
> yet.** Rattle supports only x86-64 Linux userspace today (no freestanding
> or ARM target, no inline assembly), so this repo translates real LenaOS
> components to Rattle with contracts and proofs, differential-tested
> against the Rust originals. A bootable LenaOS/Rattle kernel needs a
> freestanding-target fork of Rattle — a separate phase-2 decision. No
> Rattle code is proved yet; slice 0 (toolchain spike) is scaffolded and
> blocked on a >=32 GiB bootstrap machine.

Jeff Davies, started 19 December 2026. Parallel stream: this project does
not modify LenaOS itself. Findings (bugs found by contracts) are reported
back as LenaOS issues.

## Why phase 1 is not a kernel

Rattle today supports only x86-64 Linux userspace: no freestanding target,
no ARM/Pi target, no inline assembly. Anthropic's README lists kernel
development as an open question. A bootable LenaOS/Rattle kernel therefore
needs a compiler fork first — a separate phase-2 decision after the
allocator slice proves out.

Phase 1 translates real LenaOS components to Rattle with contracts and
proofs, differential-tested against the Rust originals:

- Slice 0 — toolchain spike (see `slice0-toolchain-spike/`)
- Slice 1 — locale catalogue lookup + fallback
- Slice 2 — TLSF allocator core (the OOM-fix allocator)
- Slice 3 — FAT parser / storage read path
- Slice 4 — accessibility listen/wake-word state machine

Each slice: Rust-dialect translation first (memory safety), contracts added
one property at a time, differential tests on shared vectors, proof status
reported honestly (proved / unproved / holes). An unproved build is never
presented as verified.

## Hard constraint: bootstrap machine

Rattle has no prebuilt binaries. Bootstrap needs x86-64 Linux, AVX2,
32 GiB RAM, 12 cores, 4-6 hours; running programs wants 16 GiB.
The Muse VM (4 cores / 7.8 GiB, measured 19 Dec 2026) cannot bootstrap it.
Slice 0 is therefore scaffolded and ready, blocked on a machine decision:
Jeff's PC if it has >=32 GiB, a rented VM for bootstrap day, or AnTT-only
learning first with no toolchain claims.

## Status

19 Dec 2026: repo created by Jeff, scaffold pushed. No Rattle code proved
yet. Nothing here is verified until slice 0 runs on a suitable machine.

Plan: `docs/PLAN.md`. Licence: MIT, matching LenaOS.
