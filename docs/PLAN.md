# LenaOS/Rattle — feasibility and starting plan

> **Amendment (Jeff, 19 Dec 2026):** LenaOS/Rattle is specified as
> **userspace within Unix/Linux** — Hurd-style LenaOS servers on a
> Unix/Linux substrate, not a bootable kernel. Conversion continues
> on that basis; a bootable kernel would be a separate later
> decision needing a Rattle compiler fork.

Prepared 19 December 2026, after Jeff said: when locales/accessibility is
complete, start a new parallel project translating LenaOS into Anthropic
Rattle, called LenaOS/Rattle, not otherwise impacting LenaOS.

## Why userspace at all — proofs, portability, testbed

Jeff, 19 Dec 2026, put the obvious question: there does not seem to
be much point running LenaOS on Linux, since Linux already works.
The answer, agreed the same evening, is that the userspace system is
not the destination — it is how the verified core gets built:

1. **Proofs.** The policy-bearing components (allocator, FAT parser,
   accessibility gate, supervisor grants, locale, crypto) get Rattle
   contracts stating properties for every input — non-overlapping
   allocations, malformed images rejected, microphone capture only
   in user-enabled states, no grant of another app's folder.
   Differential tests against the Rust originals run alongside, and
   findings feed back into LenaOS (first example: the FAT
   long-filename ordering issue found in translation).
2. **Portability.** The conversion inventory separates 179,670
   convertible core lines from kernel-only arch/driver/boot code.
   Narrow capability-checked IPC keeps the host shim thin, so the
   same core runs under WSL2, on a Pi, in a VM or as a kiosk
   session today, and carries to bare metal unchanged if/when a
   freestanding Rattle target (upstream or fork) arrives. HTML apps
   are untouched throughout.
3. **Testbed.** Linux userspace is the lab bench: differential
   testing, fuzzing, crash/restart drills and soak runs without
   rebooting hardware or waiting on QEMU, plus measured evidence on
   proof cost before committing to a compiler fork.

Bootable LenaOS remains the appliance; LenaOS/Rattle is the verified
core and the evidence-gathering stream beside it.

## Verdict in one paragraph

Why not indeed — but not as a straight whole-OS translation first. Rattle
today cannot build a kernel: Anthropic's own README lists "Rattle for kernel
development" as an open question needing a freestanding target, a hardware
model and assembly stubs, and the only supported target is x86-64 Linux
without glibc. So LenaOS/Rattle phase 1 should be a *verified LenaOS core on
Linux* — real LenaOS components translated to Rattle with contracts and
proofs, differential-tested against the Rust originals — with a separate,
explicit decision later on whether to fork Rattle to add the freestanding
target a bootable LenaOS/Rattle kernel would need. That keeps LenaOS itself
untouched, as Jeff directed, and spends the token headroom where it actually
helps: contracts, proofs and translation.

## What Rattle is (primary source, checked 19 Dec 2026)

Source: https://github.com/anthropics/rattle (single initial commit
3237c1496, 17 Dec 2026, Apache-2.0) and rattle/README.md in the same repo.

- Rust-like, dependently typed; functions carry `requires`/`ensures`
  contracts written in AnTT, Anthropic's proof assistant in the same repo.
- Contracts become proof obligations over MIR (formal semantics); verified
  backends lower MIR to an x86 Linux executable. The source→MIR frontend is
  trusted, not proved (surface language has no formal semantics yet).
- A Rust dialect exists: ordinary Rust without contracts can compile and get
  memory-safety proofs, often without manual proof effort. That is the
  on-ramp for translation.
- Demos: verified compiler (small expression language), verified zlib,
  verified ray tracer; AnTT library with nearly all of Lean's Mathlib
  (>230,000 theorems); formal x86/Linux model that boots Linux.
- Ships two Agent Skills (Rattle and AnTT) for AI coding tools — directly
  usable by Muse workers.
- Status warnings, Anthropic's own words: research preview, not maintained,
  not accepting contributions, not security audited, known holes in both
  AnTT and Rattle, do not use for production. Proofs end at a model of x86
  and Linux whose match with real hardware is tested, not proved. Verified
  programs can still abort on stack/heap exhaustion; no liveness or
  constant-time proofs; C FFI contracts are axioms.
- Missing (guide, via secondary summaries): `asm!`, procedural macros,
  build scripts, package manager, `static mut`, unions, `repr(C)` enums;
  std lacks HTTP/JSON/TLS/crypto/SQL/regex/async runtime; no `mmap` in
  `os::linux`. Bazel monorepo layout assumed.
- Toolchain cost: no prebuilt binaries. Bootstrap is 4–6 hours on 12 cores
  with 32 GiB RAM, x86-64 Linux with AVX2, rustup, gcc, Bazelisk. Running
  programs needs 16 GiB. First logic/stdlib proof check ~5 minutes on
  12 cores. Full tests 90+45 minutes, 32 GiB, 100 GB disk.
  `rattle build --unproved` skips proofs for iteration and guarantees
  nothing — never present an unproved build as verified.

## The two hard constraints for LenaOS specifically

1. **No kernel target.** LenaOS is a bare-metal OS (x86_64 + ARM64, Pi
   images, bootloader, interrupt handling). Rattle supports only x86-64
   Linux userspace; no ARM, no freestanding, no inline asm. A bootable
   LenaOS/Rattle is therefore a compiler-fork project first and a
   translation second.
2. **Toolchain machine.** This Muse VM is 4 cores / ~7.8 GiB RAM — well
   under the 32 GiB bootstrap requirement (and under the 16 GiB runtime
   guidance). The Pi 5 (8 GB) is ARM and also out. Tokens are not the
   bottleneck; a suitable x86-64 Linux machine is. Options: Jeff's PC if it
   has ≥32 GiB and can run Linux (dual boot / VM / WSL2 — WSL2 memory limits
   would need checking), a rented cloud VM for the bootstrap then smaller
   for iteration, or community prebuilt AnTT binaries (trust decision:
   unverified binaries checking proofs defeats part of the point; usable
   for learning AnTT, not for claims).

## Proposed phase 1 — verified core, parallel, zero impact on LenaOS

Gate: locales/accessibility complete (Jeff's condition). Nothing starts in
the LenaOS tree; new repo/folder `LenaOS-Rattle`, own Bazel module using
Rattle's `tests/outside` pattern.

Slice 0 — toolchain spike (needs the machine decision):
bootstrap Rattle, run `cat` demo proved, compile one LenaOS module in the
Rust dialect unproved, then proved. Report wall-clock, RAM peak, token burn.
Go/no-go evidence before committing the stream.

Slice 1 — locale catalogue (ties to the gate just completed):
translate the string catalogue lookup + fallback logic; contracts: every
key resolves in every shipped locale or falls back to en-GB, no panic on
missing key, RTL flag correctness. Small, pure, high contract value.

Slice 2 — TLSF allocator core (the OOM-fix allocator):
contracts: allocation returns non-overlapping blocks, free coalesces,
largest-free-block accounting honest, failure is a value not a panic.
This is the component whose bugs bit hardest in December; proving it is
the headline result.

Slice 3 — FAT parser / storage read path:
contracts: malformed images rejected without panic or out-of-bounds read,
directory walk terminates. Fuzz differential against Rust original.

Slice 4 — accessibility state machine (listen toggle / wake-word gate):
contracts: mic capture only in Listening/Push-to-talk states, indicator
state equals capture gate state, GGUF load/unload lifecycle transitions
legal. Directly proves the privacy property Jeff asked for.

Each slice: Rust-dialect translation first (memory safety), then contracts
added one property at a time, differential tests vs the Rust original on
shared vectors, proof status reported honestly (proved / unproved / holes).
No slice merges back into LenaOS; findings (bugs found by contracts) are
reported to Jeff as LenaOS issues, which is the parallel stream paying rent.

Phase 2 decision (only after slice 2 proves out): fork Rattle for a
freestanding x86-64 target — assembly stubs, hardware model subset,
interrupt entry — scoped as its own estimate. That is the road to a
bootable LenaOS/Rattle kernel; ARM/Pi would be a further target after that.

## Decisions for Jeff

1. Scope: phase-1 verified core as above (recommended), or go straight at
   the freestanding-target fork, or wait for Rattle to mature?
2. Machine: where does the 32 GiB bootstrap run — his PC (specs?), a rented
   VM for a day, or AnTT-only learning first with no toolchain claims?
3. Name/repo: `LenaOS-Rattle` public from the start, or private until
   slice 2 proves?
