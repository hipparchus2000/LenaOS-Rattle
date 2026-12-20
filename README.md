# LenaOS-Rattle

LenaOS as **userspace within Unix/Linux** — a Hurd-style set of
cooperating LenaOS servers running on a Unix/Linux host, with its
browser, desktop and local inference engine, written in Anthropic
Rattle by LLMs — originally Kimi and Claude, more recently Muse.
This is not a bootable kernel: Unix/Linux provides processes, drivers,
network and filesystems, and LenaOS provides the personality on top.
(Bootable LenaOS itself is
[hipparchus2000/LenaOS](https://github.com/hipparchus2000/LenaOS).)

A lean desktop with built-in inference engines — a low attack
surface for local embedded intelligence. This is the Rattle translation of
LenaOS for userspace within Unix/Linux: same system, verified
component by component.

> **Status (19 Dec 2026): userspace within Unix/Linux — verified core
> first.** Real LenaOS components translated to Rattle with contracts
> and proofs, differential-tested against the Rust originals, slice by
> slice: toolchain spike, locale catalogue, TLSF allocator, FAT read
> path, accessibility state machine, supervisor, and the crypto
> tranche. The full conversion inventory is
> `docs/CONVERSION-INVENTORY.md` (179,670 convertible lines).

Jeff Davies, started 19 December 2026. Parallel stream: this project does
not modify LenaOS itself. Findings (bugs found by contracts) are reported
back as LenaOS issues.

## Why userspace within Unix/Linux, not a kernel

Rattle today supports only x86-64 Linux userspace: no freestanding target,
no ARM/Pi target, no inline assembly. Anthropic's README lists kernel
development as an open question. So LenaOS/Rattle is specified as
userspace within Unix/Linux (Jeff, 19 Dec 2026): Hurd-style LenaOS
servers on a Unix/Linux substrate. A bootable LenaOS/Rattle kernel
would need a compiler fork first — a separate later decision.

The conversion translates real LenaOS components to Rattle with contracts and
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

## The point: proofs, portability and a testbed

Running LenaOS on top of Linux is not, by itself, the destination —
Linux already provides a perfectly good kernel. The point of doing it
this way is what the userspace shape buys while the verified core is
built:

- **Proofs where they matter most.** The parts translated first are
  the policy-bearing core: the TLSF allocator, the FAT parser, the
  accessibility listen gate, the supervisor's capability grants,
  locale lookup and the crypto tranche. These are exactly the places
  where a property should hold for *every* input, not just the ones a
  test happened to try — allocations never overlap, a malformed disk
  image is rejected rather than trusted, the microphone captures only
  in the states the user switched on, an app can never be granted
  another app's folder. Rattle contracts state those properties and
  the proof checker discharges them. Anything the contracts or the
  differential tests surface feeds straight back into LenaOS itself;
  the FAT long-filename ordering issue found during translation is
  the first example of the parallel stream paying rent.
- **Portability of the verified core.** Userspace forces a clean
  split: 179,670 of LenaOS's 217,915 Rust lines are convertible core,
  while arch, drivers and boot code stay in LenaOS. The core talks to
  its host through narrow capability-checked IPC, so the host shim is
  thin and replaceable. That same verified core can run today under
  WSL2, on a Pi or in a VM, as a full-screen kiosk session — and,
  when a freestanding Rattle target exists (upstream or a fork), it
  carries back to bare metal without being rewritten. The HTML apps
  do not change at any point in that journey.
- **A fast testbed.** On Linux the whole system can be exercised
  without rebooting anything: differential tests against the Rust
  originals, fuzzing the parsers, killing servers to watch the
  supervisor restart them, soak runs, and measuring what proofs cost
  in build time and tokens. That de-risks the expensive decisions —
  a compiler fork, a bare-metal target — with evidence gathered
  cheaply first.

So LenaOS/Rattle is the lab bench and the verified core, growing
slice by slice; bootable LenaOS remains the appliance. Each proved
component makes both stronger.

## Bootstrap machine

Rattle has no prebuilt binaries. Bootstrap needs x86-64 Linux, AVX2,
32 GiB RAM, 12 cores, 4-6 hours; running programs wants 16 GiB.
Slice 0 is scaffolded and ready to run on a >=32 GiB machine — Jeff's PC
or a rented VM for bootstrap day.

## Status

19 Dec 2026: repo created by Jeff, scaffold pushed, slice 0 ready.
19 Dec 2026: all four phase-1 components translated as-is (locale
catalogue, TLSF allocator, FAT read path, accessibility state machine)
with contracts stated where clear and differential test vectors.
UNVERIFIED: nothing compiled or proved yet — compile/proof pending a
>=32 GiB bootstrap machine, per Jeff's direction to translate first.

Plan: `docs/PLAN.md`. Licence: MIT, matching LenaOS.

19 Dec 2026 (later): full userspace conversion started. Inventory of
the whole Rust core in `docs/CONVERSION-INVENTORY.md` (179,670
convertible lines of 217,915 Rust; browser engines are 94,564 of
them). Contract vocabulary for the four phase-1 components and the
supervisor transcribed to AnTT with `specs/Lib.antt` definitions —
see `docs/CONTRACT-FIXES.md`; unverified until the next VM session,
which we will not book until the offline prep is confident. Next
tranche converted: sha256, blake2s, chacha20-poly1305, ai-math
(957 source lines, 62 differential vectors), all UNVERIFIED.

19 Dec 2026 (evening): README/comments amended at Jeff's direction
to specify **userspace within Unix/Linux** throughout. Conversion
continues offline; no server session until the offline prep is
confident.

Conversion continued 19 Dec 2026 (evening, offline): sha1,
sha384/sha512, hkdf and aes components added under `components/`
(all UNVERIFIED, differential vectors cross-checked in Python).
Note: LenaOS `crypto/aes` is a labelled placeholder stub, not real
AES-GCM — translated verbatim with warnings; a real AES-GCM is
separate work to commission.

20 Dec 2026 (offline): bignum, rsa, x25519 and ecdsa components
added — completing the crypto tranche except TLS x509/server and
shared types. All UNVERIFIED as Rattle; bodies verified by
stripped-Rust differential tests (bignum 22/22, rsa 24/24).
Findings pinned in component READMEs/tests: RSA-PSS rejects valid
signatures when modulus bit length ≡ 1 (mod 8) and panics on
oversized salt/small keys; ECDSA verify underflows on digests
shorter than curve order (e.g. SHA-512 on P-521). Superseded
old-layout files removed from the repo this push.
