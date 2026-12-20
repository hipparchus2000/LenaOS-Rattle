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
