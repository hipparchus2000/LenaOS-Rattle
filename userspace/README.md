# LenaOS Userspace (within Unix/Linux)

LenaOS running in userspace within Unix/Linux, Hurd-style:
Unix/Linux is the substrate,
LenaOS is cooperating userspace servers, and the policy core —
supervisor, capability grants, accessibility gate, locale — is
Rattle. The LenaOS desktop and its HTML apps run in a browser
window, served locally; apps reach files/settings/todo through
capability-checked IPC to LenaOS servers, each independently
restartable.

The point is proofs, portability and a testbed: Rattle contracts on
the policy-bearing core, a verified core that carries from
WSL2/Pi/VM/kiosk to bare metal when a freestanding target exists,
and a fast Linux lab bench for differential tests and soak runs —
with findings feeding back into bootable LenaOS.

Design and slice plan: `docs/USERSPACE.md`.

Run slice 1:

```
python3 host/lenaos_user.py --port 8765
# open http://127.0.0.1:8765
```

Tests: `python3 tests/test_userspace.py` (22 checks: grant policy,
sandbox refusal, IPC, crash/restart, desktop serving).

Layout:

- `docs/USERSPACE.md` — architecture and slices
- `supervisor/src/lib.rt` — Rattle supervisor policy (grant rules,
  restart limits) with contracts; compiles on the next VM session
- `host/lenaos_user.py` — host shim: session supervisor, files /
  settings / todo servers, desktop shell. Mirrors the Rattle policy
  until the built supervisor replaces the mirror
- `tests/` — differential/policy tests
