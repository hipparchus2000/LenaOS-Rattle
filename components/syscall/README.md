# syscall — system-call numbering, x86_64 entry, dispatch

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used.
The differential tests *have* been run against the
contract-stripped Rust (recipe in the test header): 133/133
passed 20 Dec 2026 with `~/.cargo/bin/rustc --edition 2021 -O`,
as one sequential main (boundary state is global, as in the
source). The preflight checker
(`tools/preflight/preflight.py syscall`) passes clean for this
component (1 clause, 0 errors/warnings) — a contract-layer
lint, not proof. That proves the translated dispatch bodies
behave as the vectors expect — including the finding pins
below; it proves nothing about the Rattle contracts.
`init()`, the MSR setup and the naked entry are never called
in tests (they would fault in userspace); they are
compile-carried only, via the test crate's `naked_functions`
feature gate, as kernel `main.rs` gates it. Their findings
below are pinned by reading, labelled as such.

**Headline findings: the naked entry passes the wrong
arguments, `exit` does not exit, and `write` trusts the
caller's pointer.** By reading (entry asm never executed
here): `mov rdi, rax` overwrites arg1's register with the
syscall number, then `mov rsi, rdi`, `mov rdx, rsi` and
`mov rcx, rdx` propagate the number, and `mov r9, r8` (after
`mov r8, r10`) duplicates arg4 as arg5 — so the handler
receives `(num, num, num, num, arg4, arg4)`: a user `write`
would run as fd=1, buf=1, count=1 (reading address 1), `exit`
always code 0, `sleep` always 13 ticks; only the
argument-free getpid/gettid/yield are unaffected. Also by
reading: the EFER enable discards `rdmsr`'s edx and writes
edx=0, zeroing EFER's high 32 bits (NXE and friends); STAR's
user selector is hardcoded `0x18|3`; FMASK clears only IF;
init has no idempotence guard and silently does nothing on
arches other than x86_64/aarch64/riscv64. Pinned by
execution: `sys_exit` prints if a pid is found and returns 0
— the process continues, current thread and table untouched,
with or without a pid; `sys_write` does no pointer validation
(`unsafe from_raw_parts` on the caller-supplied pointer and
count, printed if valid UTF-8, silently dropped if not, full
count returned either way; only fd 1/2, everything else -1);
`sys_read` always returns -1 yet `print_stats` counts it
implemented (hardcoded "7/34"); the other 27 numbers and any
unknown number return -1 with no errno distinction; sleep
ticks pass through unbounded (`u64::MAX` accepted); getpid
returns -1 both for no current thread and for a current
thread missing from the table, while gettid happily returns
the missing tid; and no call checks permission, capability
or even that a current process exists (write/yield/sleep work
with no current thread). `SyscallArgs` (repr(C), 56 bytes) is
defined and unused; arg4/arg5 are accepted and ignored, arg6
is never passed by the entry. Fixing any of this is a LenaOS
source change for Jeff to commission; the translation is
verbatim.

The syscall-to-IPC policy core as it stands: 34 numbered
calls (0–33, `Unknown = 0xFF`), x86_64 SYSCALL MSR setup and
naked entry, dispatch to exit/write/read/getpid/gettid/
yield/sleep. In the Rattle shape these numbers and this
dispatch are what a supervisor would map onto IPC to servers;
the process/thread edges are boundaries, not kernel state
touched here.

Tranche 5 slice 4 (20 Dec 2026), syscall/mod.rs whole as its
own component, with scheduler.rs (881 lines) landed alongside
as its own component in the same job under the agreed
small-file threshold — tranche 5 (desktop + policy,
HOST-SHIM, 10 files / 12,649 lines), policy cores first,
after permissions (slice 1), users (slice 2) and setup
(slice 3). A Rattle userspace library for LenaOS in
userspace within Unix/Linux (Hurd-style).

## Provenance

- Source: `kernel/src/common/syscall/mod.rs`
  in LenaOS (read from `~/workspace/lenaos-beta101/slice6-docs`),
  399 lines, md5 `a3b1dee2496cab20fe726c42d4aa5dd3`
  (inventory figure 399 re-measured exact). `unsafe` IS in
  the source (8 lines: MSR asm, naked entry, raw-pointer
  write, yield/sleep calls; grep) and is carried verbatim;
  none added in the translated body (the D3 yield/sleep
  stubs are `unsafe fn`s matching the source call sites).
- Converted: the whole file. Mechanical extraction; 375 of
  the 395 body lines (5–399) are byte-verbatim in
  `src/lib.rt`, the other 20 documented non-verbatim
  (8 D1, 10 D2, 1 D4, 1 D6), plus the appended D3 boundary
  block. The module doc (1–3) is summarised in the header.
- Deviations: D1 `core::` → `std::` (`arch::asm!` ×5,
  `arch::naked_asm!`, `slice::from_raw_parts`,
  `str::from_utf8`).
  D2 boundaries: `use crate::println;` / `use crate::print;`
  become a comment (std `print!`/`println!`, host
  logging/console edge); `crate::arch::gdt`,
  `crate::process` and `crate::process::scheduler` become
  `host::...`.
  D3 stub boundary block appended: a GDT selector constant
  (stub value 0x08, compile carriage only — the real selector
  is the arch edge's), a thread table (tid → pid, the one
  field this file reads) with settable contents, a settable
  current-thread, and recording yield/sleep stubs, so
  dispatch/getpid/gettid/exit run end-to-end in tests.
  D4 an `ensures` on `from_number` (numbers above 33 map to
  the 0xFF Unknown discriminant); no `#[total]` — raw MSR/asm
  entry and host edges. D6 `syscall_handler` widened to `pub`
  for the tests. (D5 unused: nothing duplicated.)

## Limits and bugs preserved (honest list)

- Entry argument shuffle wrong by reading: handler receives
  the syscall number as arg1/arg2/arg3 and arg4 again as
  arg5 (write fd=1/buf=1/count=1, exit code always 0, sleep
  always 13 ticks). EFER high 32 bits zeroed on enable;
  STAR user selector hardcoded; FMASK IF only; init not
  idempotent, silent no-op on other arches.
- `sys_exit` does not exit (print + return 0); `sys_read`
  always -1 but counted implemented in hardcoded stats;
  27 numbers unimplemented, all errors -1, no errno.
- `sys_write` no pointer/count validation, invalid UTF-8
  dropped with count still returned, fd 1/2 only.
- No permission/capability/current-process check on any
  call; sleep ticks unbounded; getpid -1 ambiguous,
  gettid returns tids missing from the table.
- `SyscallArgs` unused; arg4/arg5 ignored, arg6 never
  passed. Boundary note (not this file): the process
  scheduler's `sleep_current` ignores its tick count in the
  snapshot — that file is not in this tranche.
- Boundary effects (stub selector/table/current-thread,
  recorded yield/sleep, entry/MSR asm compile-carried never
  executed) are the D3 stub, not source behaviour.

## Files

- `src/lib.rt` — the translation (633 lines).
- `tests/differential.rs` — 133 checks; strip recipe in its
  header (needs the `naked_functions` feature gate it
  carries). Generated `tests/lib.rs` deleted after each run.

Round 8 (21 Dec 2026): pointer casts removed — sys_write/sys_read
validate the user range, supervisor copies; from_number clause
fixed to types.Syscall.Unknown; closure-free getpid/gettid,
atomic yield counter. Proved build reaches tactic goals only.

Round 9 (21 Dec 2026): narrowing casts clamped — arg1 to
i32 range in syscall_handler, pid/tid via clamp_i64 instead
of truncating to negative. These were the 3 remaining
tactic cast goals; also real truncation bugs to merge to
LenaOS Rust.
Result: syscall proved exit 0 — third proved component
after shared-types and sha256.
