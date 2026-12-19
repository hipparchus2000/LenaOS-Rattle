# LenaOS Userspace — Hurd-style LenaOS within Unix/Linux, Rattle core

Jeff's direction, 19 Dec 2026: "is there a way we could make it like
hurd, like something that runs within linux" — "ok lets do userspace
LenaOS". This is that project. It does not modify LenaOS (the bootable
OS) or the four translated Rattle components; it builds beside them.

## The idea in one paragraph

Linux is the substrate (the Mach role): processes, memory, drivers,
network, filesystems. LenaOS is a set of cooperating userspace servers
(the Hurd role) that provide the LenaOS personality: session, desktop,
apps, files, settings/locale, accessibility, inference. Apps are the
existing single-file HTML LenaOS apps, unchanged, running in windows
on a LenaOS desktop served locally. The policy-bearing core —
supervisor, capability grants, accessibility gate, locale, allocator,
FAT — is Rattle, so the parts that decide *who may do what* are the
parts with contracts and proofs. Everything else is a thin host shim
that Rattle replaces piece by piece as the toolchain allows.

## Why this shape

The point is not LenaOS-on-Linux as an end in itself — Linux already
provides a kernel. The point is proofs, portability and a testbed
(Jeff, 19 Dec 2026): the policy-bearing core gets Rattle contracts
proving its properties for every input; the clean core/host split
(179,670 convertible lines, kernel-only code left in LenaOS) means
that verified core carries from WSL2/Pi/VM/kiosk today to bare metal
when a freestanding Rattle target exists; and Linux userspace is a
fast lab bench for differential tests, fuzzing, crash/restart drills
and soak runs, gathering evidence before any compiler-fork decision.
Findings feed back into bootable LenaOS, which remains the appliance.

- Rattle today targets x86-64 Linux userspace only. This design makes
  that a feature, not a limitation: the verified core runs where
  Rattle can build it.
- LenaOS apps are already HTML single files with a `LenaOS.*` JS door.
  In userspace the door is backed by IPC to LenaOS servers instead of
  kernel syscalls. Apps don't change.
- Hurd lesson applied: servers are separate processes with narrow IPC,
  restartable independently; a crashed file server is not a crashed
  desktop. Capability handles, not ambient authority: an app gets a
  handle to *its* folder, not the filesystem.
- It runs anywhere Linux runs: Jeff's PC under WSL2, a Pi, a VM, or
  full-screen as a session (`cage`/kiosk browser) for the appliance
  feel. Airgapped by default: binds localhost, no outbound calls.

## Architecture

```
  Browser window (desktop shell: dock, windows, taskbar)
        |  HTTP localhost            ^ LenaOS.* JS door (fetch)
        v                            |
  +----------------------------------------------------------+
  | host shim (Python today, Rattle servers replacing it)    |
  |  session/supervisor  files  settings+locale  todo  apps  |
  +----------------------------------------------------------+
        |  IPC: line-delimited JSON over Unix socket,
        |  capability handle in every request
  +----------------------------------------------------------+
  | Rattle core (policy): supervisor state machine,          |
  | capability grants, a11y gate, locale catalogue,          |
  | TLSF allocator, FAT read path                            |
  +----------------------------------------------------------+
        |
  Linux: processes, FS, network, drivers
```

Servers (Hurd-style, each independently restartable):

1. **session** — supervisor: starts/stops/restarts servers, owns the
   capability table, health checks. Policy in Rattle
   (`supervisor/src/lib.rt`); host executes its decisions.
2. **files** — sandboxed file service. Each app principal gets a
   capability for its own folder plus granted collections; path
   escapes are refused (same rule as LenaOS sandbox).
3. **settings** — settings + locale, backed by the translated locale
   catalogue component.
4. **todo** — the agent-framework todo store, same three tools.
5. **apps** — serves the LenaOS HTML apps/games from a system folder.
6. Later: **inference** (GGUF, listen gate from the a11y component),
   **browser** (LenaOS browser engine as a server), **audio**,
   **network** policy, **store** (curated PWAs).

IPC: one Unix socket, line-delimited JSON,
`{"cap": "...", "server": "files", "op": "read", "args": {...}}`.
Capabilities are unguessable tokens issued by session per principal;
the Rattle supervisor decides grants, the host checks tokens.

## Slices

- **Slice 1 (this build): runnable skeleton.** Desktop shell with
  dock/windows serving real LenaOS apps; session supervisor spawning
  server subprocesses with restart; files server with capability
  sandbox; settings/locale + todo servers; Rattle supervisor policy
  source; tests proving sandbox refusal, restart, IPC round-trips.
  Host shim is Python (runs today, no toolchain needed); Rattle
  supervisor compiles next VM session alongside contract fixes.
- Slice 2: Rattle session server actually running (compile supervisor
  + a11y + locale on the VM, ship binaries, host shim shrinks to
  socket plumbing). Fix the four components' contracts so proved
  builds pass — same VM session.
- Slice 3: `LenaOS.*` JS door backed by IPC (storage, settings,
  notifications) so apps persist through servers, not localStorage.
- Slice 4: inference server + listen switch (a11y gate), GGUF
  autoload setting — same behaviour as LenaOS 1.01.
- Slice 5: kiosk session mode (full-screen, no Linux desktop visible),
  Pi image recipe, installer.
- Slice 6: browser server (LenaOS engine), store, OTA-style updates.

## Honest limits (internal)

- Slice 1 host is Python, not Rattle; the Rattle supervisor is source
  only until the next VM compile session. Nothing here is proved yet.
- Desktop is a browser window, not a compositor. Kiosk mode (slice 5)
  closes most of the feel gap; true Wayland compositor is out of scope.
- Apps run with browser sandbox + capability IPC; that is a different
  (arguably stronger) isolation story than LenaOS single address
  space, but it is not the same system and shouldn't be sold as such.
