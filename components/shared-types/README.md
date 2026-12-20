# shared-types — shared value types, boot/physical dropped

**UNVERIFIED — translated, not compiled or proved with Rattle.**
Compiles/proves next VM session (bootstrap machine); until then
this is a Rust-dialect translation with contract clauses in the
documented shape. Never present this slice as verified.
Converted offline; no server was used. The differential tests
*have* been run against the contract-stripped Rust (recipe in
the test header): 12/12 passed 20 Dec 2026 with
`~/.cargo/bin/rustc --edition 2021 -O`. That proves the
translated bodies behave as the source definitions state —
including the finding pins below; it proves nothing about the
Rattle contracts.

Next-tranche component (20 Dec 2026): the plain value types
shared across LenaOS (`ByteSize`, `Pid`, `Tid`, `Result<T>`,
`Error`, page constants) as a Rattle userspace library for
LenaOS in userspace within Unix/Linux (Hurd-style —
`userspace/docs/USERSPACE.md`). No syscalls, no allocation, no
key material (no `derive(Drop)`).

## Provenance

- Sources: `shared/src/types.rs` (247 lines) and
  `shared/src/lib.rs` (11 lines) in LenaOS, read from
  `~/workspace/lenaos-beta101/slice6-docs`.
- Converted, verbatim bodies (checked mechanically against
  the source after stripping contracts; only brace placement
  differs where clauses were inserted): `ByteSize`, `Pid`,
  `Tid`, `Result<T>`, `Error` (`is_ok`/`is_err`), `PAGE_SIZE`,
  `PAGE_SHIFT`. The crate root is flattened into the one file:
  `pub mod types; pub use types::*;` becomes the definitions
  themselves; `#![no_std]` and the docsrs attribute are
  dropped (userspace component, not a no_std crate).
- **Dropped at the boundary** (boot/physical types, per the
  conversion inventory): `shared/src/bootinfo.rs` (the
  bootloader-to-kernel handoff, KERNEL-ONLY), `PhysAddr`,
  `VirtAddr` (including `as_ptr`/`as_mut_ptr` and the
  identity-mapping `to_phys`), `MemoryRegionType`,
  `MemoryRegion`, and the kernel layout constants
  `KERNEL_BASE`, `USER_SPACE_LIMIT`, `KERNEL_STACK_SIZE`. A
  userspace server has no physical addresses; the substrate
  owns the memory map. Nothing here stubs the dropped types —
  anything referencing them stays on the kernel side.
  `PAGE_SIZE`/`PAGE_SHIFT` are kept as buffer-granularity
  constants, with the finding below.
- Contracts claim only value facts (constructor/accessor
  round-trips, conversions never grow the value, `is_ok`
  exactly on `Error::Success`). What a `Pid` or an `Error`
  means to the substrate is not claimed.

## Limits and bugs preserved (honest list)

- **`Error::Success` lives in the error type**, so
  `Err(Error::Success)` is constructible (pinned) and
  `Error::is_ok` exists to ask an error whether it is not
  one. Discriminants are explicit (`repr(u32)`,
  `Unknown = 0xFFFFFFFF`) — an ABI-shaped numbering with no
  conversion from raw values, no `Display`, and no mapping to
  substrate errno values; the linking server invents that
  mapping at its own risk.
- **`Pid`/`Tid` accept every `u64`** (pinned): 0 (special in
  the Linux substrate) and values above `pid_t`'s i32 range,
  which cannot name a substrate process. Truncation at the
  boundary is the caller's problem. No generation counter, so
  a recycled id is indistinguishable from the original.
- `ByteSize::as_usize` truncates on a 32-bit host (the
  contract states only `result ≤ value`); `to_kb`/`to_mb`/
  `to_gb` are lossy floor divisions with no rounding or
  remainder access; there is no checked arithmetic. It is a
  wrapper, not a quantity type with operations.
- `PAGE_SIZE` is hard-coded 4096 (`PAGE_SHIFT` 12, consistent
  with it). On a substrate with 16 KiB or 64 KiB pages (some
  ARM64 Linux) the constant is simply wrong; it is a LenaOS
  convention, not a host query.
- `Result` and `Error` are unqualified names re-exported at
  the crate root in the source; importing this component
  wholesale shadows `core::result::Result` in the importer,
  exactly as in the source crate.

## Files

- `src/lib.rt` — the translation (207 lines), boundary and
  findings in its header.
- `tests/differential.rs` — 12 checks: round-trips, floor
  divisions, ordering, all error discriminants, `is_ok`/
  `is_err`, the `Err(Success)` and unvalidated-id finding
  pins, page constants, const construction, copy semantics.
  Run against stripped Rust, 12/12 passed.

## Compile-later checklist (VM session)

1. Confirm AnTT clause syntax (field projection `result.0`,
   `↔` shapes, `#[total]` on `const fn`) and how the
   component is named/linked by other userspace servers;
   adjust syntax, not semantics.
2. Decide with Jeff whether the boundary is right — in
   particular whether `PAGE_SIZE` stays a LenaOS convention
   or becomes a substrate query, and whether `Pid`/`Tid`
   gain validation where they cross to the host.
3. `rattle build --unproved`, then proved; record any clause
   that had to weaken (a weakening is a finding).
4. Re-run `tests/differential.rs` (strip recipe in its
   header) against the Rattle build.
