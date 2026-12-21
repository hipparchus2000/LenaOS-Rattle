# fat-read-path

> **Update 19 Dec 2026 (evening):** body compiled unproved on the
> bootstrap VM (clauses stripped); all 16 clauses transcribed to
> AnTT form in `src/lib.rt` + `specs/Lib.antt`, still UNVERIFIED.
> See `../../docs/CONTRACT-FIXES.md`.

> **UNVERIFIED.** Translated Rust → Rattle as-is on 19 Dec 2026, ahead of
> the toolchain: not compiled, not proved, not differential-tested, and
> no LenaOS code was executed to produce it (source read as text only).
> Compile/proof wait on slice 0 (≥32 GiB machine; see
> `../../slice0-toolchain-spike/README.md`). An unproved build is never
> presented as verified — and this is not even a build yet.

Slice 3 of the phase-1 verified core (see `../../docs/PLAN.md`): the
LenaOS FAT32 **read** path — mount/BPB validation, whole-FAT cache load,
cluster-chain reads, directory scan with LFN assembly, path lookup,
whole-file and paged reads, and the VFS trait's read operations. The
write path (alloc/free, write_file, rename, StreamWriter, …) is
deliberately excluded; the read path is pure over
(image, block_size, free_heap), which is what makes differential testing
against the Rust original tractable.

## Files

- `src/lib.rt` — the translation, with inline `requires`/`ensures`
  contracts (surface syntax unverified, semantics are the spec).
- `CONTRACTS.md` — what each contract claims, termination and no-panic
  arguments to prove, holes H1–H6, and preserved behaviours F1–F8.
- `PROVENANCE.md` — source commit and hashes, line-by-line map of what
  was translated vs excluded, and the complete deviation list D1–D7.
- `vectors.json` — hand-derived differential test vectors over one
  synthetic base image: mount refusals, directory/LFN cases, reads,
  paged reads. Expected values encode as-is behaviour.

## Headline finding (to confirm by differential test)

**F1, likely a LenaOS bug:** LFN assembly prepends name1, then name2,
then name3, so each LFN entry's 13 characters come out reversed in
chunks — "hello.html" lists as ".htmlhello" and can't be opened by its
long name. Preserved exactly in the translation and vectors; if the
differential run confirms it, it gets reported back as a LenaOS issue
rather than fixed here first. LenaOS's own images use 8.3 names, which
would explain it surviving unnoticed.

## Next steps (when the toolchain exists)

1. Compile unproved; fix surface syntax only, recording any forced
   semantic change as a new deviation in PROVENANCE.md.
2. Run `vectors.json` differentially against the Rust original; the
   original is the referee where hand-derivation and reality disagree.
3. Fuzz malformed images (plan target: rejected without panic or
   out-of-bounds read; directory walk terminates).
4. Prove contracts one property at a time; report proved / unproved /
   holes honestly.

Round 9 (21 Dec 2026): specs forward references removed —
rev/revAll helpers and splitOn moved above components,
implicit {E}/{X} binders bound in ScanEntryOk/
AllScanEntries/ScanEntriesOk clauses.
Iteration 2: clause fields fixed (buf.new/buf.old,
self.now.bytes_per_cluster), read_blocks checked_mul.
Specs parse; proved reaches tactic goals in 11 functions.
