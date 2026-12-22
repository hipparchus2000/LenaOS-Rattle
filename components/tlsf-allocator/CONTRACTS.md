# TLSF allocator — contracts and proof status

> **Round 37 tlsf41 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf41 proved build: **1 error**, the witness grind
> (`proofs/Lib.antt:4716`): `grind` stopped at its own
> limit of ways to fit one lemma to the terms in sight,
> genuine both-coalesce countermodel (i = 1,
> intermediate length 2, final length 1, len-2 = 3), no
> instance of `ranges-after-if-i-gt0` facts.1. The
> tlsf40 prev-allocated-for-all in W1/W2 enlarged the
> 4-way witness goal past that limit (the same grind
> passed the smaller tlsf40 witness). Per the log's
> guidance and the passing alloc case-conditional split
> (tlsf27), the witness is split by the prev-branch
> length relation: a pure length disjunction (final
> length = n1, or final + 1 = n1 — the hnextlen shape)
> plus two case-conditional witness premises
> (final = n1 → W1⊎W2, carrying
> prev-allocated-for-all; final + 1 = n1 → W3⊎W4,
> carrying the free prev), each a 2-way goal with the
> antecedent listed, proved by the witness grind's
> hints verbatim (plus `hcond`).
> `dealloc_shape_of_cases` recombines in term mode,
> conclusion unchanged, no clause weakened. No
> src/spec change, differential unchanged (proofs
> only). **Not proved** — next VM build decides.
>
> **Round 37 tlsf40 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf40 proved build: **1 error**, the `hprev` premise
> grind (`proofs/Lib.antt:4759`): prev-allocated-for-all
> at final length `= n1`, or a free prev exists at final
> length `+ 1 = n1`. Countermodel is the genuine
> both-coalesce case (i = 1, intermediate length 2, final
> length 1), length terms unlooked, no instance of
> `ranges-after-if-i-gt0` facts.1; that grind was
> unchanged from tlsf39, so it sits at `grind`'s edge
> like the next-branch forms that failed tlsf28–37. The
> fix mirrors tlsf36: the witness disjuncts now carry
> the prev-branch fact themselves
> (prev-allocated-for-all added to W1/W2, the
> no-prev-coalesce cases; W3/W4 already carry the free
> prev, W1/W3 already carry next-allocated-for-all and
> that witness grind has passed since tlsf36). Every
> conclusion component is then in the witness, so
> `hnextlen` and `hprev` are redundant and deleted with
> their call-site grinds; `dealloc_shape_of_cases`
> takes the witness alone, body 4 cases (was 16),
> conclusion unchanged, no clause weakened. Witness
> grind hints verbatim. No src/spec change, differential
> unchanged (proofs only). **Not proved** — next VM
> build decides.
>
> **Round 37 tlsf39 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf39 proved build: **2 errors**, both fields of the
> explicit `hfree` tuple (`proofs/Lib.antt:4770, 4823`):
> `get_elem?` at `i + 1` = `Some element-value-2` and
> `element-value-2.allocated = false`; `grind` hit its
> lemma-fitting limit, countermodel
> `element-value-2.allocated = true`, `user = 1`, i = 1,
> intermediate length 2, final length 1. The witness was
> wrong: `element-value-2` is the `blocks[i].size`
> access — the freed block itself, allocated with
> `user = ptr` — not the next block. No witness name is
> needed: the witness premise already carries the free
> next block in its next-coalesce cases (with
> `n1 + 1 =` old length) and next-allocated-for-all in
> the others, so premise (B)'s existential is redundant
> given the pure length disjunction, the prev premise
> and the witness. `dealloc_shape_of_cases` now takes
> `hnextlen` alone (`n1 =` old length, or `n1 + 1 =` old
> length — a strictly weaker premise, conclusion
> unchanged, no clause weakened); its 16-case body is
> unchanged, mismatches contradicting on length
> arithmetic or the prev flag. `dealloc_next_of_cases`
> and the `hfree` tuple are deleted; the call site
> passes the passing `hnextlen` grind verbatim, prev
> and witness grinds unchanged. No src/spec change,
> differential unchanged (proofs only). **Not proved** —
> next VM build decides.
>
> **Round 37 tlsf38 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf38 proved build: **1 error**, the `hfree` premise
> of `dealloc_next_of_cases` (`proofs/Lib.antt:4749`):
> not a countermodel — `grind` builds no proof for the
> existential free-next goal, meeting the `Block` value
> field and finding no value at which it proves the
> later fields; its guidance is to write each value and
> call `grind` for each other field. The `hnextlen`
> length-disjunction grind before it passed, so the
> tlsf37 split worked. `hfree` is now that explicit
> tuple: witness `known.element-value-2.value` (the
> next block, as the length-lemma instances at `i + 1`
> already assume), then one `grind` per remaining field
> (`get_elem?` at `i + 1`; `allocated = false`), each
> with the identical hint list incl. `hl`. Lemma
> signature, conclusion, prev and witness premises
> unchanged; no clause weakened, no src/spec change,
> differential unchanged (proofs only).
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf37 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf36 proved build: **1 error**, premise (A) of
> `dealloc_next_of_cases` (`proofs/Lib.antt:4635`), the
> length-conditional form — same prev-only countermodel.
> (A) was deleted: the witness disjuncts now carry the
> next-branch fact themselves (allocated-for-all in the
> no-next-coalesce cases, `n1 + 1 =` old length in the
> next-coalesce cases), (B) kept as the shape lemma's
> first premise. tlsf37 proved build: **1 error**, that
> (B) grind itself (`proofs/Lib.antt:4635`): genuine
> both-coalesce countermodel (i = 1, intermediate length
> 2, final length 1), length terms unlooked, no instance
> of `ranges-after-if-i-gt0` facts.1 — byte-identical to
> tlsf36's (B) grind, so it was either unchecked behind
> (A) or grind search is not deterministic at this size.
> (B) is now split back into the tlsf27–29
> hnextlen/hnextfree shapes (pure length disjunction;
> shrunk length therefore a free next block exists),
> each proved by its tlsf29 grind verbatim (records incl.
> `after-if-i-gt0`/`end-self`, the ranges fact the log
> named, 13 length-lemma instances), recombined into
> (B) in term mode by the restored
> `dealloc_next_of_cases`. Shape lemma, conclusion, prev
> and witness premises unchanged; no clause weakened, no
> src/spec change, differential unchanged (proofs only).
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf35 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf34 and tlsf35 proved builds: **1 error** each,
> premise (A) of `dealloc_next_of_cases` (tlsf35 at
> `proofs/Lib.antt:4612`): existential allocated-next
> (tlsf34), then length equation in every disjunct
> with prev-branch-mirroring hints (tlsf35) — same
> genuine prev-only countermodel (i = 1, intermediate
> length 3, final length 2), length terms unlooked,
> no instance of `ranges-after-if-i-gt0` facts.1. The
> three-way disjunction form of (A) is exhausted, so
> the split is now by length case, mirroring the
> passing alloc case-conditional premises: (A)
> conditional on intermediate length = old length,
> antecedent listed in its grind plus length
> instances at `i` and `i + 1`, concluding no-next
> or an allocated next block exists; (B) keeps its
> passing hints/shape with the shrunk-length
> equation added to the free-next disjunct.
> `dealloc_next_of_cases` recombines in term mode as
> before. Conclusion, prev-branch and witness
> premises and every other answer unchanged; no
> src/spec change, no clause weakened, differential
> unchanged (proofs only). **Not proved** — next VM
> build decides.
>
> **Round 37 tlsf33 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf33 proved build: **1 error**, premise (A) of
> `dealloc_next_of_cases` (`proofs/Lib.antt:4536`):
> no next block, or every next block allocated, or
> the intermediate length shrank. Countermodel is
> the genuine prev-only case (i = 1, intermediate
> and old length 3, final length 2, next block
> present), length terms unlooked, no instance of
> `ranges-after-if-i-gt0.self-blocks-facts.1`.
> Premise (B) with the identical hint list passed,
> as did the prev-branch and witness premises: the
> existential free-next form is grind-feasible, the
> for-all allocated-next form is not (abstract-c
> forms failed tlsf28-30 the same way). Premise (A)
> is restated in existential form mirroring (B):
> no next block, or an allocated next block exists,
> or the length shrank; its grind also lists the
> `ranges-after-if-i-gt0` fact the log named.
> `dealloc_next_of_cases` recombines in term mode
> as before, the allocated-for-all conclusion from
> the existential witness by `get_elem?` uniqueness
> (grind only over the witness and the abstract
> get), mismatches contradicting on the condition,
> the neighbour flag or length arithmetic.
> Conclusion, premise (B), prev-branch and witness
> premises and every other answer unchanged; no
> src/spec change, no clause weakened, differential
> unchanged (proofs only). **Not proved** — next VM
> build decides.
>
> **Round 37 tlsf32 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf32 proved build: **1 error**, the merged
> next-branch premise grind (`proofs/Lib.antt:4456`),
> records-only mirroring the passing prev-branch
> premise: countermodel is the genuine both-coalesce
> case (i = 1, intermediate length 2, old length 3,
> final length 1), length terms unlooked, no instance
> of `ranges-after-if-i-gt0.self-blocks-facts.1`. With
> the 13 length instances the same goal hit grind's
> distance limit (tlsf31), so neither hint shape
> connects the branch to the length in one grind. The
> merged premise is split into two strictly weaker
> premises, each mirroring one half of the code
> condition `i + 1 < len && !blocks[i + 1].allocated`,
> proved by separate plain grinds and recombined in
> term mode by the new `dealloc_next_of_cases` lemma:
> (A) no next block, or every next block allocated,
> or the intermediate length shrank; (B) the
> intermediate length is the old length, or a next
> block exists and is free. Mismatches contradict on
> the condition, the neighbour flag or length
> arithmetic inside the lemma. Each grind lists only
> the records the next branch consumes
> (`after-if-i-gt0` / `end-self`, the prev branch's
> final state, dropped). `dealloc_shape_of_cases`,
> its conclusion and every other answer unchanged; no
> src/spec change, no clause weakened, differential
> unchanged (proofs only). **Not proved** — next VM
> build decides.
>
> **Round 37 tlsf31 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf31 proved build: **1 error**, the merged
> next-branch premise grind itself
> (`proofs/Lib.antt:4434`): not a countermodel but
> grind's own limit of ways to fit one lemma to the
> terms in sight, first search taking no instance of
> `ranges-after-if-i-gt0.self-blocks-facts.1`. That
> grind carried the 13 length-lemma instances the
> tlsf30 pure-length premise needed, on top of the
> forall/existential goal; the passing prev-branch
> premise beside it is records-only with
> `with_lists`. The next-branch grind now mirrors it
> exactly: records only, the 13 instances dropped,
> and the ranges fact swapped to
> `ranges-after-if-i-len-5.self-blocks-facts.1`, the
> intermediate state whose length is the premise's
> `n1` (the `gt0` ranges fact belongs to the prev
> branch's final state, as in the passing premise).
> Premise, conclusion and every other answer
> unchanged; no src/spec change, no clause weakened,
> differential unchanged (proofs only). **Not
> proved** — next VM build decides.
>
> **Round 37 tlsf30 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf30 proved build: **1 error**, the tlsf29 inner
> grind itself (`proofs/Lib.antt:4479`, goal
> `c.allocated ≡ true ⊎ n1 + 1 ≡ length old.blocks`
> for abstract `c`, `hget` listed, `hfree` fenced
> off): same countermodel (i = 1, intermediate length
> = old length = 3, next block free, after-prev
> length 2; length terms unlooked, no instance of
> `ranges-after-if-i-gt0.self-blocks-facts.1`). Every
> abstract-`c` form of the next-branch fact has now
> failed (tlsf28 both directions, tlsf29/30
> disjunction), while the disjunction premises around
> it pass (length disjunction; shrunk length → free
> next exists; prev-branch allocated-for-all /
> free-exists disjunction; witness disjunction). The
> three next-branch premises of
> `dealloc_shape_of_cases` are merged into one
> premise mirroring the passing prev-branch shape
> exactly: (every next block allocated × intermediate
> length = old length) ⊎ (a free next block exists ×
> intermediate length + 1 = old length), proved at
> the call site by one plain grind with the passing
> length-disjunction hint set (records plus length
> lemmas instantiated at `element-value` /
> `element-value-2`); no abstract `c` is introduced.
> `dealloc_next_len_of_free` retired; lemma body
> elims the merged premise and passes it whole to the
> same `grind only` cases. Conclusion unchanged; no
> src/spec change, no clause weakened, differential
> unchanged (proofs only). **Not proved** — next VM
> build decides.
>
> **Round 37 tlsf29 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf28 proved build: **2 errors** (alloc returns
> pointer-address mismatch; dealloc next-branch
> premise). The tlsf28 fix (alloc_result_user_eq
> transport; dealloc premise contraposed to free
> next block → shrunk length) passed alloc in the
> tlsf29 build, leaving **1 error**: that dealloc
> premise, same countermodel in both directions
> (i = 1, intermediate length = old length = 3, next
> block free; length terms unlooked). The premise
> is now proved in term mode via
> `dealloc_next_len_of_free`: inner plain grind goal
> is the branch disjunction for the concrete next
> block (allocated, or intermediate length + 1 =
> old length), `hget` listed, `hfree` fenced off,
> hints mirroring the passing prev-branch grind plus
> length lemmas instantiated at c / i + 1; transport
> lemma eliminates against `hfree`.
> `dealloc_shape_of_cases` and every passing premise
> unchanged; no src/spec change, no clause weakened,
> differential unchanged (proofs only). **Not proved**
> — next VM build decides.
>
> **Round 37 tlsf27 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf27 proved build: **2 errors**, the same two
> shape-case premises as tlsf26 — the tlsf26 hint
> additions changed nothing (alloc witness: `grind`
> did not look into `take`/`drop (i + 1) old.blocks`
> or `Tiling old.blocks`, no instance of the
> ranges-returned facts; dealloc next-branch: length
> terms unlooked, no instance of the
> ranges-after-if-i-gt0 facts; both countermodels the
> genuine case). Bare hints do not force
> instantiation, so both premises are restructured:
> (1) alloc witness is now two case-conditional
> premises of `alloc_shape_of_cases` (split conditions
> → split witness, no-split conditions → no-split
> witness), each a lambda-introduced plain grind whose
> antecedent pins the case, listing lemmas
> instantiated at the exact take/drop/set terms the
> log named (concrete newB/rem records). (2) Dealloc
> next-branch is now a pure length disjunction
> (`n1` = old length, or `n1 + 1` = old length) plus
> two case-conditional premises (equal → next
> allocated, shrunk → free next exists), each listing
> length lemmas instantiated at the exact
> length/`get_elem?` terms. Lemma conclusions
> unchanged; no src/spec change, no clause weakened,
> differential unchanged (proofs only). **Not proved**
> — next VM build decides.
>
> **Round 37 tlsf26 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf26 proved build: **2 errors** (alloc loop-init
> chain passed); no src/spec change, no clause
> weakened. Both are shape-case premises with genuine-
> case countermodels (alloc split lengths 1 → 2;
> dealloc next-coalesce i = 1, n1 = 2, old length 3)
> where `grind` did not look into the `length_in`
> terms and took no instance of the ranges facts
> connecting Vec length to List length. (1) Alloc
> witness premise now also lists
> `ranges-returned-self-blocks.self-blocks-facts.1`
> (the fact the log named) plus `length_set_blocks` /
> `length_append_blocks`, mirroring its passing branch
> premise. (2) Dealloc next-branch premise now also
> lists `after-if-i-gt0`, `borrow-deref_mut-2` and
> `ranges-after-if-i-gt0.self-blocks-facts.1`,
> mirroring its passing prev-branch premise. Preflight
> PASS (15 clauses, 0/0); differential unchanged
> (proof hints only). **Not proved** — next VM build
> decides.
>
> **Round 37 tlsf25 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf25 proved build: **3 errors**, same 3 sites; no
> spec change, no clause weakened. (1) Alloc loop-init
> chain component: inner plain grind still align = 17,
> a type nesting over 64 unread — the 28-way `||`
> branch hypothesis itself. Src splits the alignment
> chain into four let-bound groups of seven plus a
> shallow final branch (same alignments, same
> behaviour); inner grind lists args/max-align/
> with_powers, loop-init no longer unfolds `maxNat`.
> (2) Alloc returns shape witness premise (branch
> passed): `grind only` fenced off the unnamed split
> branch facts (alloc_size = 0 / need = 0 countermodel;
> log: `set_eq_take_drop` unused, take `only` out).
> Witness is plain grind with generic take/drop/set/
> length lemmas dropped from its hints and no length
> component in its goal; `alloc_shape_of_cases` takes
> `get_elem?` (passing returns get grind shape) and
> derives length cases inside from concrete instances.
> (3) Dealloc returns shape branch premise (witness
> passed): single 4-way branch disjunction over both
> coalesce ifs still failed plain (i = 1 / len = 3, no
> instance of ranges-after-if-i-gt0 facts). Branch is
> now two premises, one per if, sharing intermediate
> length `n1` = length of the after-first-if record's
> blocks; lemma combines them with the witness premise
> (16 cases, mismatches contradictory by neighbour
> flag or length). Preflight and differential re-run
> below. **Not proved** — next VM build decides.
>
> **Round 37 tlsf24 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf24 proved build: **3 errors**; no src/spec change,
> no clause weakened. (1) Alloc loop-init chain
> component: plain grind listing
> `isPow2AlignBool_of_chain` explored the unfolded
> maxNat cond chain (align = 18, nesting over 64);
> lemma now applied in term mode at
> `known.max-align.result` (inner plain grind goal is
> the chain disjunction over that result, the branch
> hypothesis's own shape), outer `grind only` over
> args/max-align transports to `maxNat align 16`.
> (2) Alloc returns shape witness premise (branch
> passed): plain grind hit instance limit on
> Tiling/usedSum/ranges facts; now `grind only` over
> its listed records + length/take/drop/set lemmas.
> (3) Dealloc returns shape branch premise (witness
> passed): branch cases shrunk to the
> allocated-neighbour facts the final shape needs tied
> to length change (both-alloc/len, prev-alloc/len+1,
> next-alloc/len+1, bare len+2), witness supplying
> free-neighbour existentials, mismatches contradictory
> by flag/length in the lemma; hints mirror the
> passing witness premise. Preflight PASS (15 clauses,
> 0/0). Differential re-run: Python port, 42,000
> random ops, PASS. **Not proved** — next VM build
> decides.
>
> **Round 37 tlsf23 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf23 proved build: **3 errors**, same 3 sites as
> tlsf22; no src/spec change, no clause weakened.
> (1) Alloc loop-init chain component: term-mode lemma
> with chain-disjunction inner goal still align = 17 —
> the answer's mega unfolding (eqNatBool, ValidHeap,
> every predicate) expands branch hypothesis/known
> types past nesting 64. Loop-init now unfolds only
> BestPrefix/InBlocks/takeN/maxNat/usize_bits; bound
> and BestPrefix-at-0 grind only, chain plain grind
> listing `isPow2AlignBool_of_chain` (need-total shape).
> (2)(3) Alloc/dealloc returns shape premises: plain
> grind over whole known hit instance limits again.
> Each split by standalone `alloc_shape_of_cases` /
> `dealloc_shape_of_cases` into branch disjunction
> (cond/neighbour facts + alloc_size/length; plain,
> small goal) and witness disjunction (blocks eq,
> field eqs, length; plain over its records, no
> cond/∀ in goal); mismatches contradictory inside
> lemma by length/neighbour flags. Dealloc hints add
> `element-value-2` (log). Preflight PASS (15 clauses,
> 0/0). Differential re-run: Python port, 42,000
> random ops, PASS. **Not proved** — next VM build
> decides.
>
> **Round 37 tlsf22 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf22 proved build: **3 errors**, all `grind` goals
> in `proofs/Lib.antt`; no src/spec change, no clause
> weakened. (1) Alloc loop-init chain component: plain
> grind listing `isPow2AlignBool_of_chain` explored the
> eqNatBool cond chain (align = 18 countermodel) and
> never reached the branch fact; now the lemma is
> applied in term mode so the inner plain grind's goal
> is the chain disjunction itself, at loop entry where
> the known is small. (2) Alloc returns shape premise:
> passed tlsf21, failed tlsf22 after the invariant
> component enlarged the known plain grind reads
> (nesting over 64, ranges facts uninstantiated,
> length terms unlooked); hints trimmed to the records
> the shape consumes, length lemmas added, still plain
> so the split path condition stays in reach.
> (3) Dealloc returns shape premise: `grind only`
> fences off the neighbour-allocated path conditions
> (in no named known field; plain passed tlsf19); back
> to plain grind over the trimmed list plus
> `deref-size` and the length lemmas. Preflight PASS
> (15 clauses, 0/0). Differential re-run: Python port,
> 42,000 random ops, PASS. **Not proved** — next VM
> build decides.
>
> **Round 37 tlsf21 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf21 proved build: **2 errors**; no src/spec change,
> no clause weakened. (1) Alloc returns chain premise:
> plain grind over args/max-align/ranges-returned facts
> still hit nesting over 64, no instance of
> ranges-returned-self-blocks-facts.1 — the alignment
> branch fact is in no named known field and the
> final-return known is too large for plain grind to
> reach it. Now the fact is carried through the scan:
> the alloc loop invariant (`proofs/Invariants.antt`)
> gains `isPow2AlignBool (maxNat align 16) ≡ true`,
> proved at loop entry (plain grind listing
> `isPow2AlignBool_of_chain`, as the passing need-total
> answer does at the same point; init is now the
> invariant tuple, bound/BestPrefix components the
> previous mega-grind unchanged), preserved and read
> at the return by `grind only` over `known.loop-i`.
> (2) Dealloc returns shape premise: `grind only` hit
> its distance limit; the listed set carried
> fields/lemmas the shape never consumes (user,
> saturating_add-free_count, ranges-after-if-i-gt0
> facts, `minNat_spec (free_count + 1)`, with_powers)
> — dropped, leaving args/in-Some/element-value, the
> two after-if branch records, len-2,
> borrow-deref_mut-2, end-self and take/drop/set.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf20 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf20 proved build: **2 errors**, both edge-of-limit
> grinds in `proofs/Lib.antt`; no src/spec change, no
> clause weakened. Alloc returns chain premise: plain
> grind over `isPow2AlignBool_of_chain` +
> args/max-align/elements read the whole known, hit
> nesting over 64, no instance of
> ranges-returned-self-blocks-facts.1; now the lemma
> applied in term mode, inner plain grind goal is the
> chain disjunction itself, listing args/max-align +
> the ranges-returned facts, elements dropped.
> Dealloc returns shape premise: plain grind hit the
> instance limit (passed tlsf19); now `grind only`
> over exactly its already-listed fields. Preflight
> PASS (15 clauses, 0/0). Differential re-run:
> Python port, 42,000 random ops, PASS. **Not
> proved** — next VM build decides.
>
> **Round 37 tlsf19 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf19 proved build: **2 errors**, both single
> premises of the term-mode success lemmas in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc returns needFor premise: plain
> grind over both chain lemmas plus the connecting
> records hit the instance limit (nesting over 64,
> needFor = None countermodel); now
> `needFor_some_of_chain` in term mode — chain
> premise plain grind over just
> `isPow2AlignBool_of_chain` + args/max-align (chain
> fact in no named field, tlsf16), formula premise
> `grind only` over exactly the passing else-best
> `needFor_cases` fields. Dealloc returns used
> premise: grind listed no bound instance, never
> looked into `get_elem?` (old = new = 0, size = 1
> countermodel); now standalone `dealloc_used_eq`
> (valid + get + allocated + new.used = old.used −
> b.size; bound via `get_elem_inblocks` /
> `inblocks_alloc_size_le_usedSum`) in term mode,
> premises mirroring the passing ones. Preflight
> PASS (15 clauses, 0/0). Differential re-run:
> Python port, 42,000 random ops, PASS. **Not
> proved** — next VM build decides.
>
> **Round 37 tlsf18 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf18 proved build: **3 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc else-best `BestPrefix` extraction:
> invariant is in `known.loop-i`, unlisted (grind
> never looked into `length blocks`); now term-mode
> `bestPrefix_at_length` mirroring
> `foundPrefix_at_length`, invariant (loop-i listed)
> and i = length each a small `grind only`. Alloc
> returns plain grind hit the instance limit again
> (nesting over 64, `Structural h'` countermodel):
> now `alloc_success_result` applied in term mode,
> each of its 17 premises a small grind — needFor
> plain (alignment-chain fact is in no named field),
> get/free/fit plain over loop-i/after-loop-i/
> in-Some-best/deref-block, field equations plain
> over end-self/saturating records, shape plain over
> after-if-size-ge32/deref_mut/end-self plus
> take/drop/set lemmas. Dealloc returns plain grind
> hit the instance limit (`Structural h'`,
> replicate/zip_with not unfolded, no instance of
> ranges-after-if-i-gt0 facts): now
> `dealloc_success_result` in term mode likewise
> (15 premises), replicate/zip_with unfolded, shape
> grind lists after-if-i-gt0/after-if-i-len-5/len-2/
> borrow-deref_mut-2 and the ranges facts named.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf17 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf17 proved build: **4 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Dealloc prev-coalesce `DeallocResult`
> mega-grind hit the step limit; prev and both
> (same shape, both at the edge) are now term-mode
> tuples mirroring next-coalesce, with standalone
> `dealloc_no_live_after_coalesce_prev` / `_both`
> and `inblocks_coalesce_prev_frame` / `_both_frame`
> stated at j (b at j+1, c at j+2; new
> `dropN_add_three`). Alloc else-best need formula:
> the checked_add/map intermediates are named known
> fields (`checked_add-need_raw`, `in-Some`,
> `checked_add`, `map-need`) and were unlisted
> (field-0 = 33 countermodel); listed now, answer
> unfolds `maxNat`/`roundUp16`/`alignUp16`. Alloc
> returns plain grind hit the instance limit
> (passed tlsf16): now unfolds only
> `maxNat`/`roundUp16`/`alignUp16`/`replicate`/
> `zip_with`, lists `needFor_some_of_chain` +
> `isPow2AlignBool_of_chain`, the
> ranges-returned facts the log named and the
> connecting records; generic take/drop/set lemmas
> dropped. Dealloc else-found `FoundPrefix`
> extraction: invariant is in `known.loop-i`,
> unlisted (tlsf16's len/ranges/end-self changed
> nothing); `loop-i` listed there and in the
> i = length grind.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf16 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf16 proved build: **4 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc no-split `user + size` bound:
> copied from split (newB.size = need), no-split
> newB.size = b.size, so that grind now also lists
> `hfit` (need ≤ b.size). Dealloc next-coalesce
> suffix: `tiling_decomp` at i+1 gives `Tiling`
> over `dropN (i + 1 + 1)`, lemma states
> `dropN (i + 2)`, not definitionally equal; new
> `dropN_add_two` (induction) + transport grind
> for that argument. Alloc else-best chain premise:
> the alignment-chain branch fact is in no named
> known field (align = 17 countermodel), and is not
> needed — bad alignment is already an
> honest-failure reason in `AllocResult`;
> `alloc_else_best_result` now takes
> `needFor ≡ None ⊎ needFor ≡ Some need` (new
> `needFor_cases` from the need formula alone).
> Dealloc else-found `FoundPrefix` extraction now
> also lists `len`, `ranges-after-loop-i` and
> `end-self`, mirroring the passing alloc
> else-best BestPrefix extraction.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf15 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf15 proved build: **4 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc no-split `AllocResult` (instance
> limit) and dealloc next-coalesce `DeallocResult`
> (step limit) were the last two mega-grinds; both are
> now term-mode tuples mirroring the passing split /
> no-coalesce branches, with new standalone
> `dealloc_no_live_after_coalesce_next` (append-case
> elim; suffix from `tiling_decomp` at i+1 plus the
> dropN head equation) and
> `inblocks_coalesce_next_frame` (induction, d ≠ b/c).
> Prev/both-coalesce branches passed tlsf15 and are
> untouched. Alloc else-best `needFor` premise: plain
> grind read the whole known (nesting/instance limit);
> now `needFor_some_of_chain` in term mode, chain and
> formula premises each `grind only` over the
> already-named connecting fields. Dealloc else-found
> `FoundPrefix` premise: grind could not unfold it;
> new term-mode `foundPrefix_user_eq` transfers the
> invariant at `user.result` to `ptr.address`.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.
>
> **Round 37 tlsf14 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf14 proved build: **6 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc split `InBlocks hs.0 h'.blocks`:
> `hget` was unlisted, so `alloc_split_blocks_eq`
> stayed conditional (countermodel `get_elem? = None`);
> both lemmas now fully applied (`inl refl`).
> `dealloc_no_live_after_replace`: one `grind only`
> over partially applied tiling/injectivity lemmas
> never looked into `Tiling`/`InBlocks`; now `elim`
> the append cases in term mode (prefix / replacement
> / suffix), each branch fully applied tiling facts +
> injectivity, `replicate`/`zip_with` unfolded.
> Alloc/dealloc loop-preserved: the goal is the
> invariant pair `(i+1) % address_space ≤ length ×
> Prefix`, not the prefix alone, so the wrapper's
> implicit `m` never unified; both answers are now
> that pair (bound grind, wrapper), pinning
> `m = address_space`. Dealloc's loop-i record has no
> `found` field (i/is-between/invariant; invariant
> pins `found = None`), so found/found' are `None`.
> Alloc else-best `needFor` premise: `grind only`
> never tied `field-0` to size/align (unnamed
> checked_add/map intermediates); plain grind, as in
> the passing need-total answer. Dealloc else-found
> `FoundPrefix` premise: grind would not unfold it /
> instantiate its forall; new term-mode
> `foundPrefix_at_length` applied at `after-loop-i.i`.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.

"> **Round 37 tlsf13 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf13 proved build: **8 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc split / dealloc no-coalesce term
> tuples: `LiveBlockOf` is one component, so its
> three parts are now a nested tuple (9-vs-7 and
> 5-vs-3 component errors); alloc no-live grinds
> list `hlive` (`hlive.0.user ≡ user` was unlisted).
> `dealloc_no_live_after_replace`: `tiling_decomp`
> now applied to `htil hget` before projecting the
> prefix flag. Alloc/dealloc loop-preserved and
> alloc else-best / dealloc else-found: one
> `grind only` over every connecting field still hit
> distance/instance limits, and dealloc preserved
> named nonexistent `known.after-if-allocated` (the
> record is `known.not-then-allocated`; goal found
> is `None`). All four answers are now term-mode
> applications of their wrapper lemma, each premise
> a small `grind only` over just its fields; the
> preserved wrappers take the `(i + 1) % m` index
> with `m` implicit (unified from the goal) and the
> mod equation as a premise, and the else wrappers
> take `ValidHeap` of the new heap plus `SameState`
> as premises. Preflight PASS (15 clauses, 0/0).
> Differential re-run: Python port, 42,000 random
> ops, PASS. **Not proved** — next VM build decides.
>
> **Round 37 tlsf12 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf12 proved build: **6 errors**, all grind limits
> in `proofs/Lib.antt`; no src/spec change, no clause
> weakened. Alloc split `AllocResult` and dealloc
> no-coalesce `DeallocResult` components are now built
> in term mode (inr tuple, field equations as
> components), each remaining subgoal a small
> `grind only` or a standalone lemma at concrete
> arguments: new `inblocks_split_frame` (induction)
> and `dealloc_no_live_after_replace` (tiling position
> exclusion), `tiling_free_range_no_live` applied
> directly, concrete InBlocks instances for the
> dealloc frame; no generic lemma is listed. Alloc
> loop-preserved (distance limit) now connects the
> branch record to one `alloc_best_step` wrapper
> stated just before the answer, plus max-align /
> if-need-total. Alloc else-best, dealloc
> loop-preserved and dealloc else-found were plain
> grind reading the whole known; all three are now
> `grind only` over the named known fields plus one
> wrapper lemma stated just before the answer
> (`alloc_else_best_result`, `dealloc_found_step`,
> `dealloc_else_found_result`); dealloc preserved
> names `known.after-if-allocated` / `.found` by the
> same naming as alloc's `after-if-not-allocated`.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.

> **Round 37 tlsf11 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf11 proved build: **6 errors**, all grind
> instance limits in `proofs/Lib.antt`; no src/spec
> change, no clause weakened. Alloc split and dealloc
> no-coalesce success lemmas: one grind over
> ValidHeap + result together was too much, so both
> success lemmas (all six branches) now build
> `((Structural, WindowCoherent), result)` in term
> mode, each component a separate `grind only` with
> only the instances it consumes. New
> `alloc_split_blocks_eq` (induction) gives the
> canonical takeN-append form of the set(insert)
> blocks equation. Alloc loop-preserved is now
> `grind only` over the loop/element/branch records
> (plain grind read the whole known, nesting over
> 64) and neither preserved answer unfolds its
> prefix predicate, so the step lemmas match the
> goal term for term. Alloc else-best / dealloc
> else-found: the connecting known fields
> (after-loop-i, in-None-best/in-None, end-self,
> len, user) were unlisted and the result predicates
> were unfolded, so grind explored the saturating
> counter disjunct; both now list those fields,
> unfold almost nothing, and
> `bestPrefix_none_no_fits` takes any bestSize.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops, PASS.
> **Not proved** — next VM build decides.

> **Round 37 tlsf10 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf10 proved build: **7 errors**, all in
> `proofs/Lib.antt`; no src/spec change, no clause
> weakened. `dealloc_none_result` is now term-mode
> (grind could not synthesise the `LiveUser → ⊥`
> lambda from partially applied instances; its
> countermodel explored the saturating right
> disjunct at `free_count = u64::MAX`).
> `alloc_success_result`/`dealloc_success_result`
> grind instance limits: both now `elim` the shape
> disjunction first (split/no-split; four coalesce
> cases), each branch `grind only` over the common
> premises, that branch, and lemma instances
> partially applied to the concrete prefix/suffix/
> block terms instead of generic forall lemmas;
> alloc no longer unfolds `needFor`/`eqNatBool`/
> `roundUp16` (the 27-case chain expansion) —
> standalone `needFor_facts` extracts chain/need
> facts once. New helpers: `valid_heap_facts`
> (non-empty Structural/WindowCoherent facts, win
> existential carried), `tiling_prevFree_weaken`,
> `get_elem_of_dropN_head`,
> `tilingTo_prefix_prevFree_false`. Alloc loop
> preserved drops `only` (it fenced off ranges/deref
> facts; generic step lemmas found no term) and
> applies both step lemmas to
> blocks/i/need/best/best_size/element, plain grind
> like validate-preserved; dealloc preserved is the
> single `foundPrefix_step_keep` instance at
> `found=None` (loop-head value; a found block
> breaks) with known fields named. Alloc
> need-total/else-best early returns: mega-grind
> (30 generic lemmas, every unfolding) hit case/
> instance limits on the alignment-chain branches;
> now standalone `alloc_failure_result`,
> `bestPrefix_none_no_fits`,
> `isPow2AlignBool_of_chain`,
> `needFor_some_of_chain`, answers plain grind over
> just those instances, narrowed unfoldings.
> Preflight PASS (15 clauses, 0/0). Differential
> re-run: Python port, 42,000 random ops over 7
> windows incl. huge alignments, chain equivalence,
> tiling/used/largest/histogram oracle,
> honest-failure unchanged, double/foreign free
> no-op, free-all restores one block. **Not proved**
> — next VM build decides.

> **Round 37 tlsf9 fix (22 Dec 2026, local, UNVERIFIED).**
> tlsf9 proved build: **8 errors**. Five term-mode
> projection-shape errors in `proofs/Lib.antt` (tuple/
> sigma components project by flattened index `h.1`,
> `h.2`, … `h.8`, not nested pairs; forall-append
> helpers take the quantified block fixed), fixed with
> direct components and a standalone
> `bestPrefix_forall_fit_le`. `pow2_align16` was
> unprovable as stated — grind treats `bit_and` as
> uninterpreted apart from the mask lemma, and no mask
> instance connects `bit_and a (a - 1)` to `a % 16`
> (countermodel `a = 17`) — so alloc's alignment test
> and `specs needFor` now state the power-of-two
> alignments explicitly as the equality chain
> 16, 32, …, 2³¹ (bucketOf threshold shape). Observable
> behaviour identical: a power-of-two align above 2³¹
> previously reached need > total (or checked_add
> overflow) and returned null unchanged, and still
> does; only the `AllocResult` failure reason there is
> now `needFor ≡ None` instead of Some-need-over-total,
> success having already been impossible. No clause
> weakened. The two dealloc-returns grind instance
> limits: total-eq0 drops `only` and unfolds
> replicate/zip_with per the log; else-found goes
> through standalone `dealloc_none_result` with
> `grind only` over the named known fields.
> Preflight PASS (15 clauses, 0/0). Differential:
> Python port updated to the chain, 42,000 random ops
> incl. huge alignments, chain-vs-bit-test equivalence
> with the >2³¹ null argument, tiling/used/largest/
> histogram oracle, honest-failure unchanged,
> double/foreign free no-op, free-all restores one
> block. **Not proved** — next VM build decides; label
> movement possible from the alloc if-chain.
> LenaOS mirror note: kernel `heap.rs` bit test is
> observably equivalent; no mirror change needed for
> behaviour, only if exact source identity is wanted.

> **Round 37 tactic-goal fix (21 Dec 2026, local, UNVERIFIED).**
> First proved build of the slab-table design
> (`/tmp/r37-tlsf3.log`): **6 errors**, all tactic goals —
> init 3, largest_free 1, alloc 14, dealloc 7,
> live_histogram 5, validate 10 — and **zero raw-pointer
> errors** (TLSF had 28). Every loop invariant was ⊤.
> This round: prefix-predicate loop invariants for all
> five scans (`proofs/Invariants.antt`, predicates at the
> end of `specs/Lib.antt`), list/tiling lemmas by
> induction and explicit answers for the 44 retained/
> created goal labels (`proofs/Lib.antt`), and
> value-preserving shaping so code and spec arithmetic
> match term for term (division alignment, bit-test
> power-of-two in `needFor`, bucket thresholds in
> `bucketOf`; equivalences checked in the differential).
> Two goals were **false as stated**, fixed at the
> source, neither a weakening of a headline property:
> (1) churn counters overflowed at u64::MAX — they now
> saturate, exact until saturation, stated in
> `AllocResult`/`DeallocResult` (no `ValidHeap` bound is
> closed under +1, so exact-+1 + no-overflow + preserved
> validity was unsatisfiable); (2) `validate` returned
> Ok on a misaligned-start table, so Ok → `Structural`
> was false — it now checks start/end alignment.
> Implied bounds (`used ≤ total`, start/end % 16,
> `cap ≤ 5592404`) are explicit in
> `Structural`/`WindowCoherent`; validity unchanged.
> Preflight PASS (15 clauses, 0/0). Differential: Python
> port, 42,000 random ops over 7 windows incl. unaligned
> base, tiling/used/largest/histogram oracle after every
> op, honest-failure state-unchanged, double/foreign
> free no-op, free-all restores one block, plus shaping
> equivalences and the saturation/validate
> counterexamples. **Not proved** — only the next VM
> proved build can say that; expect label movement from
> the shaping (alloc not-power-of-two return, histogram
> leading-zeros goals gone, counter-overflow goals gone).
> LenaOS mirror note: kernel `heap.rs` needs the same
> saturating counters and validate alignment check to
> stay identical; not done here (component only).


> **TLSF RETIRED — slab-table replacement, 21 Dec 2026.**
> Round 37 proved build: 48 errors, 28 raw-pointer derefs
> with no proving rule (intrusive free lists alias user
> data; separation vocabulary not yet exposed). Jeff's
> decision: prove as-is bounded, else replace both sides
> with a provable slab/arena allocator, never weaken
> contracts. It was stuck, so TLSF is retired on both
> sides (LenaOS `kernel/src/common/mm/heap.rs` and this
> component; directory/GUID name kept for census
> stability). New design: sorted block-descriptor table
> (`Vec<Block>` here, packed u32 arrays in the kernel
> window prefix), best-fit, split/coalesce, honest
> failure, double-free/foreign-pointer no-op. Zero
> raw-pointer dereferences remain; contracts are over
> the table field, no ghost memory. UNVERIFIED: no VM
> proved build of the new design yet. Host evidence:
> LenaOS allocator host test passes (326,972 checks,
> incl. keystroke-churn and table-exhaustion
> regressions); Python spec model matches the Rust heap
> trace exactly over 3,000 random ops. Below this note,
> TLSF-era text is historical.


**UNVERIFIED. Compile pending.** Every contract below is stated, none
is proved, and no Rattle/AnTT toolchain has been run. `src/lib.rt`
carries the `requires`/`ensures` clauses; `specs/Lib.antt`
defines the predicates they reference. This file maps the plan's
headline properties to those clauses, records what is deliberately
not contracted, and lists the holes and findings from reading the
source (text only; the cloned code was not executed).

## Headline properties (docs/PLAN.md, slice 2)

| Property | Where stated | Status |
|---|---|---|
| Allocation returns non-overlapping blocks | `ValidHeap` ghost live set: user regions pairwise disjoint, each inside its block, before the footer; `AllocResult` frame clause preserves other live bytes | Stated, unproved |
| Free coalesces | `ValidHeap`: no two adjacent free blocks; `DeallocResult`: merges both physical neighbours; corollary: freeing everything in any order restores one free block of size `total`, `used = 0` | Stated, unproved |
| Largest-free-block accounting honest | `largestFreeBlock` = maximum free-block size (not `total - used`); `largest_free` ensures equality with it under `ValidHeap` | Stated, unproved |
| Failure is a value, not a panic | `AllocResult`: null exactly when alignment is invalid or no free block holds `needFor size align`, heap byte-for-byte unchanged; no `#[never_panics]` claimed yet — panic-freedom (overflow, indexing) is a proof obligation, see holes | Stated, unproved |

Supporting properties also stated: alignment honoured
(`result % max(align,16) = 0`, always at least 16), `used` accounting
exact (block sizes, header/footer/slack included; split slack charged
is 0 or 16 bytes, since block sizes are multiples of 16), churn
counters exact (successful allocs / block bytes / effective frees
only), split remainder reinserted when ≥ 32 bytes, bitmap search never
returns a too-small block (mapping lemma), fallback is true best-fit,
double-free narrow case is a no-op, `validate` returns `Ok` iff
structurally valid.

## Per-function clauses in `src/lib.rt`

16 clauses inserted; bodies otherwise verbatim (diff against the Rust
original is header + clauses only).

- `empty` — ensures `EmptyHeap`.
- `init` — requires `ValidWindow`; ensures `ValidHeap` + `Initialised`
  (capped/aligned window, one free block, or empty heap if < 32 bytes
  survive alignment).
- `used` / `total` / `churn` — ensures projection equality. Trivial
  as stated; their honesty comes from `ValidHeap`, which callers must
  have established. Deliberately no `requires` on these three: they
  only read fields, so they are safe on any `Heap`, valid or not.
- `largest_free`, `live_histogram` — require `ValidHeap` (they walk
  lists / tiling through raw pointers); ensure equality with the
  model functions.
- `mapping_insert` — requires `32 ≤ size` (round 10, widened from
  `InsertableSize`: `validate` calls it on corrupt-heap header sizes
  that may be ≥ 2³¹, and code/model agree for all size ≥ 32, fl then
  ≥ 26); ensures model equality. Class in range follows only under
  `InsertableSize`, which remains `insert_free`'s precondition.
- `mapping_search` — requires `need ≤ 2³¹` (round 10: the rounding
  can wrap `usize` above that; alloc already checks
  `need ≤ total ≤ 2³¹ − 16`); ensures model equality, including the
  fl = 26 past-the-table result.
- `insert_free` / `remove_free` — contract over `ListInvariant`, not
  `ValidHeap`: mid-alloc/dealloc the tiling invariant is temporarily
  broken, the list invariant is not. This split is the main
  structural decision in the spec.
- `find_block` — requires `ValidHeap` + `need ≤ 2³¹`; ensures
  bitmap-candidate semantics, including the honest `None` meaning
  ("no class at/above search class", *not* "nothing fits").
- `find_block_fallback` — ensures true best-fit; `None` iff nothing
  fits. Together with `find_block` this gives honest failure.
- `alloc` — requires `ValidHeap` + `AllocArgsInRange`; ensures
  `ValidHeap` + `AllocResult` (null-iff, alignment, accounting,
  frame).
- `dealloc` — requires `ValidHeap` + `FreeablePointer` (null, live,
  or the narrow double-free case); ensures `ValidHeap` +
  `DeallocResult` (coalescing, accounting, frame, no-op cases).
- `validate` — requires `ReadableWindow`; ensures `Ok` iff
  `StructuralValid`. Note the asymmetry: `Ok` does not prove full
  `ValidHeap`, because the ghost live set and churn history are not
  checkable from memory.

No `#[total]` or `#[never_panics]` anywhere. Termination of the list
walks depends on acyclicity (part of `ListInvariant`), and
panic-freedom depends on discharging every arithmetic/indexing
obligation; claiming either attribute now would be asserting what the
compile-later phase has to prove.

## Deliberately not contracted

- **Exact address choice.** The allocator is deterministic (bitmap
  head-of-class, LIFO within class, fallback scan order), but
  `AllocResult` states existence/properties, not the exact pointer.
  Exact offsets are pinned by `TEST-VECTORS.md` for differential
  testing instead; strengthening the contract to exact choice is
  possible later if a proof wants it.
- **Contents of allocated memory.** Uninitialised (stale bytes from
  previous occupants, list pointers, headers). No zeroing promise —
  matching `GlobalAlloc::alloc`, not `alloc_zeroed`.
- **Thread safety / reentrancy.** The core takes `&mut self`; the
  spin lock lives in the untranslated kernel wrapper
  (`allocator.rs`). Interrupt-context allocation is excluded by the
  kernel's single-core, no-alloc-in-interrupt rule, also wrapper-side.
- **`GlobalAlloc`/`Layout` guarantees.** `Layout`'s bounds (size +
  align ≤ `isize::MAX`, align a power of two) are what make several
  preconditions below unreachable in the kernel; the core contracts
  state their own bounds so they do not silently depend on `Layout`.
- **`realloc`.** Not implemented in the core; the wrapper inherits
  the default alloc-copy-free. Nothing to translate.
- **Timing.** O(1) bitmap search / O(free blocks) fallback are design
  claims in the source comments, not contracts; Rattle proves no
  constant-time properties anyway (per docs/PLAN.md).

## Holes and findings (from reading, not running)

- **F1 — unchecked `need_raw + 15` in `alloc`.** `size + overhead` is
  `checked_add`, but rounding up (`(need_raw + 15) & !15`) is not. A
  direct caller with e.g. `size = usize::MAX - 24, align = 16` wraps
  `need` to a small value in release (panics in debug) and can be
  handed a tiny block for an astronomic request. Unreachable via
  `GlobalAlloc`/`Layout`; `Heap::alloc` is `pub` and its safety
  comment states no bound. Contract response: `AllocArgsInRange`
  precondition. LenaOS-side suggestion (for Jeff, not actioned):
  state the bound in the safety comment, or use `checked_add(15)`.
  Per plan, findings go back as LenaOS issues — none filed from here.
- **F2 — alignment promotion quirk.** `align.max(16)` runs before the
  power-of-two check, so `align` ∈ {0, 3, 12, …} is silently treated
  as 16 rather than rejected; `align = 24` returns null. Preserved
  as-is in `needFor`; differential vectors pin it.
- **F3 — double-free guard is narrow.** It works when the freed block
  still exists unchanged (the host test's case). If the block has
  coalesced or been reused, the word at `ptr - 8` and the header at
  the old base may be anything, and the checks may not save the
  lists. The source comment says as much ("common case"); the
  contract's `FreeablePointer` says it precisely.
- **F4 — `dealloc` reads before it validates.** The base word at
  `ptr - 8` is read for any in-window pointer, live or not. Fine
  under the safety contract; it means `dealloc` cannot be made safe
  for arbitrary pointers by its own checks alone.
- **F5 — `validate` is not safe on arbitrary corrupt state.** A list
  node at `end - 16` makes it read `cur + 16` out of window; a cycle
  is caught only by the count check after walking. Hence
  `ReadableWindow` as a precondition: checker for believed-valid
  heaps, not a parser. (Slice 3's FAT parser is the opposite case.)
- **F6 — histogram top bucket.** Sizes above 2³⁰ (possible: total can
  reach 1280 MiB in the kernel, cap is 2³¹ − 16) are clamped into
  bucket 25, so the comment's "32 B..1 GiB" understates it. Model
  states the clamp; behaviour preserved.
- **F7 — counter/arithmetic overflow obligations.** Churn counters
  are `u64` and increment unchecked (2⁶⁴ allocations to wrap —
  unreachable, still an obligation). `init` computes `base + 15` and
  `base + size` unchecked; `alloc` computes `base + 16 + align - 1`
  unchecked. All are covered by `ValidWindow`/`AllocArgsInRange`
  headroom, and each will surface as a proof obligation at compile
  time. `debug_assert!`s in `insert_free`/`remove_free`/`find_block`
  likewise need a Rattle-side decision (keep as obligations, or
  promote to contract clauses — the clauses above already imply
  them).
- **F8 — the ghost-state encoding is the real work.** As the spec
  header explains, `ValidHeap` is over (fields, window memory, live
  set), none of which Rattle can see from the struct alone. Options
  for compile-later: ghost field carrying the model, contracts over
  a model parameter, or refactoring the core onto an owned buffer
  with offsets instead of raw addresses (easier to prove, no longer
  as-is, and changes the differential story). Not decided here;
  translation kept as-is per instructions.

## Suggested proof order (compile-later)

1. Mapping lemmas (`mappingInsert` range, class lower bounds,
   `mappingSearch` guarantee) — pure arithmetic, no pointers.
2. `ListInvariant` preservation by `insert_free`/`remove_free`.
3. `init` establishes `ValidHeap`; `find_block`/`find_block_fallback`
   semantics.
4. `alloc`/`dealloc` preserve `ValidHeap` with accounting and frame.
5. Corollaries: non-overlap, honest failure, full coalescing.
6. Only then consider `#[never_panics]` / `#[total]` on the pure and
   walking functions respectively.

## Round 10 separation-frame pass (21 Dec 2026, local, unproved)

Spec-reading against the bodies found clauses that were false or
unprovable as stated; all fixes are in `specs/Lib.antt` plus the
three contract bounds above, bodies untouched, nothing weakened at
a public boundary:

- **Frame clauses were false.** `AllocResult`/`DeallocResult`
  framed all memory outside the chosen/freed footprint, but
  `remove_free` splices the chosen/coalescing blocks' list
  neighbours' link words and `insert_free` writes the old class
  head's prev word — all outside that footprint. Now
  `MemFrameOutside` (footprint = chosen span for alloc, merged
  span for dealloc) with a `LinkWordOfFree` exception for
  +8/+16 words of pre-state free blocks, plus explicit
  `LiveBytesPreserved`. That owned-link-words/framed-rest split
  is the separation-logic content; no points-to connective is
  invented, since none is confirmed available to specs.
- **`ListInvariant` was false at its call sites.**
  `ListCoherence` included list-length = tiling-free-count, which
  fails mid-alloc (chosen unlinked, header still free),
  mid-dealloc (neighbours unlinked, headers still free) and at
  init's `insert_free` (uninitialised window memory). The count
  clause moved to `Structural`; `ValidHeap` is exactly as strong,
  the internal invariant is chains + bitmaps.
- **`floorLog2` capped at 30**, so model ≠ code for size/need
  ≥ 2³¹. Extended to 2⁶³; below 2³¹ unchanged.
- **Sentinel/headroom bounds stated**: `ValidWindow` base ≥ 1,
  `WindowCoherent` start ≥ 16 and end ≤ `usize::MAX − 2³¹`
  (alloc's `base + 16 + align − 1` needs the latter under
  `ValidHeap` alone).
- **Witnesses named**: split remainder (free, class head) in
  `AllocResult`, merged block (free, class head, covering the
  freed span) in `DeallocResult`; fallback disjunct now requires
  bitmap miss, as the code's `or_else` does.
- `InsertableFreeBlock` footprint disjointness;
  `FreeBlockInserted`/`Removed` splice values and conditional
  frames (no frame exception at address 8/16 when the neighbour
  is null).

Still open, in the order a proved build will hit them: the
number-to-pointer casts (addresses as `usize`, provenance
discarded at `init`; a pointer-provenance refactor of the core,
to be done with the toolchain, not blind), tactic goals
(`proofs/Lib.antt` is still only default `auto`; no loop
invariants), ghost-field encoding of `(mem, live)` (F8), and
`ReadableWindow` not bounding `validate`'s chain reads (F5).
Preflight passes locally (28 clauses); that is neither a compile
nor a proof.

## Round 12 tactic/ghost pass (21 Dec 2026, local, UNVERIFIED)

Baseline proved build on the VM (`//tlsf-allocator/proved:tlsf_allocator`,
round-11 tree): **49 errors** — 28 "no rule proves this statement:
this makes or follows a raw pointer", 9 functions with goals
`proofs/` doesn't answer (165 goal lines, incl. 28 by-hand
raw-deref subgoals and loop invariants for
largest_free/find_block_fallback/live_histogram/validate), and
12 functions with tactic-unproved goals (38 goal lines: mostly
`returns` ghost clauses, plus mapping_*/find_block arithmetic).
`used`/`total`/`churn` already prove. Proved exit 0 is not
feasible in one round: per Rattle's BY_HAND.md, every function
that dereferences the window needs a handwritten
separation-logic proof, and the ghost `mem : ℕ → ℕ` in specs is
not yet connected to owned raw bytes (`requires*`/`ensures*`
`bytes_at`), so read values are unconstrained for tactics and
loop invariants over list walks cannot be preserved yet. That
ownership encoding (starred clauses + a ghost field/formula
carrying the window, then by-hand proofs per dereferencing
function) is the remaining work, in that order; nothing was
stubbed and no clause was weakened to reduce the count.

Done this round, all strengthening or value-preserving:

- **Model aligned with code arithmetic** (`specs/Lib.antt`):
  `pow2 n = 2 ^ n` (was recursive, same values) and
  `floorLog2 n = cond (ltb n 32) 5 (log2 n)` (was a 64-way cond
  chain, same values). Core's `LeadingZeros` record is stated
  in `log2`, and goals present shifts as `x / 2 ^ k`, so the
  pure mapping goals become arithmetic instead of chain
  unfolding.
- **Bitmap ranges in `ListCoherence`**: `fl_bitmap < 2^26` and
  every `sl_bitmap[fl] < 256`. Without them the spec allowed
  bits the code never sets and `find_block`'s `trailing_zeros`
  could land ≥ 26 / ≥ 8 and index out of bounds under a
  supposedly valid heap — false safety by omission.
- **Empty-window coherence**: `WindowCoherent`'s total = 0
  branch (and `Structural`'s) now states used/bitmaps/heads
  zero, as empty/init-small establish. Before, `ReadableWindow`
  admitted total = 0 with nonzero bitmaps, `validate` returned
  `Ok`, and `ValidateResult`'s Ok → `StructuralExists` was false.
- **Provenance stated**: `WindowCoherent`/`Structural` carry
  `origin.address ≡ origin_addr ≤ start < origin_addr + 16`;
  `EmptyHeap`/`Initialised` name the origin;
  `FieldsUnchangedExceptLists` and the alloc/dealloc success
  cases now frame origin/start/end/total unchanged.
- **Tactic answers for the pure functions**
  (`proofs/Lib.antt`): default tactic is now `with_powers`
  (auto + shift/power lemmas); per-goal `grind` answers for
  `empty` returns and all 8 `mapping_insert`/`mapping_search`
  goals, with lemmas `bit_and_seven` (bit_and n 7 = n % 8),
  `mask_round_down` (masking = rounding down to a multiple of
  2^k, the division form `mappingSearch` states),
  `log2_ge_five`, and `AllZero`/`AllZeroRows` over `replicate`.

**Not yet verified**: these edits were synced to the VM but
the confirming proved build was not run (see the round-12
report); treat the goal reduction as intended, not measured,
until `bazel build //tlsf-allocator/proved:tlsf_allocator`
is run and the error count compared with the 49 baseline.

## Round 14 owned-bytes separation pass (21 Dec 2026, local, UNVERIFIED)

VM SSH was denied at the egress proxy this round, so nothing
here is compiled or proved; preflight passes (28 clauses).
Baseline is the round-13 proved log: 48 errors — 28 raw-pointer
by-hand sites, 9 functions with unanswered goals, 9 tactic-
unproved functions, 2 grind-limit errors in proofs/.

Done, all strengthening or value-preserving, bodies untouched:

- **`OwnedSeparation` stated and conjoined into `GhostValid`**
  (`specs/Lib.antt`): every free-block span and every allocated
  block's header/footer/base word is disjoint from every live
  user region. This is the owned-bytes partition (allocator
  words vs user words) the 28 by-hand dereference proofs need,
  stated over the ghost `mem` because no `requires*`/`ensures*`
  `bytes_at` vocabulary is confirmed available to specs —
  inventing it would break the typechecking rounds 9–13
  reached. It is implied by `Structural` +
  `LiveCorrespondence`, so which heaps are valid is unchanged;
  consumers (by-hand proofs, frame clauses) can now cite it
  by name instead of re-deriving tiling disjointness per site.
- **`ListChain` block bounds**: `32 ≤ blockSize` and
  `head + blockSize ≤ end` added. Without them a size-16 list
  member satisfied `ListCoherence` (`mappingInsert 16` is
  class (0, 4)), so `remove_free`'s `mapping_insert`
  precondition and `base+8`/`base+16` writes were unprovable
  from `ListInvariant` alone.
- **`ListedFreeBlock` explicit bounds**: `InsertableSize`,
  alignment, and `start ≤ base`, `base + size ≤ end`, all
  derivable from tiling at the alloc/dealloc call sites.
  `remove_free`'s overflow goals now have a hypothesis to
  consume.
- **`mask_round_down` restricted to `k ≤ 28`** (proof lemma
  only, no clause weakened): the sole call site is
  `mapping_search` with `need ≤ 2^31`, so `k = e - 3 ≤ 28`;
  the `k ≤ 64` form made grind abstract `2^k` to `2^64 - 1`
  and fail on a spurious counterexample (round-13 log).

Checked locally by a Python port of the `src/lib.rt` bodies
over a bytearray window (20,000 random alloc/dealloc ops,
5 window sizes incl. unaligned): `OwnedSeparation`, the new
`ListChain`/`ListedFreeBlock` bounds, and
`LiveBytesPreserved` held after every operation, and freeing
everything restored one free block. That validates the spec
clauses against the algorithm, not the AnTT encoding.

Still open, unchanged in kind: the 28 by-hand raw-pointer
proofs in `proofs/Invariants.antt` (their `given` types are
generated on the VM; the owned-bytes vocabulary they consume
is in Rattle's BY_HAND.md, not in this repo), loop invariants
for largest_free/find_block_fallback/live_histogram/validate
carrying the ghost existential, and the tactic `returns`
goals. Expected error movement on the next VM run: the two
grind-limit errors and remove_free's overflow/mapping goals
should reduce if grind consumes the new bounds; the 28
by-hand sites will not move until the BY_HAND vocabulary is
available. No LenaOS merge-back: no body or behaviour change.

## Round 15 (21 Dec 2026, local; round-14 proved log read)

Round-14 log: 46 errors = 28 raw-pointer no-rule + 9
"goals proofs/ doesn't answer" + 8 "tactic doesn't prove"
+ 1 grind-limit (`mask_round_down`). The tactic sections
are the real failing subset: remove_free/insert_free have
none, so their overflow/in_bounds/shl goals already
discharge under the default tactic once round 14's bounds
landed. No other component answers a by-hand raw-pointer
goal; every `proofs/Invariants.antt` in the tree gives
loop invariants only, and BY_HAND.md is not in this repo.

Done, strengthening or bug-fixing, bodies untouched:

- **`ChainContains` empty-list bug fixed**: `head ≡ 0`
  counted as containing `target ≡ 0`, making
  `InsertableFreeBlock`'s disjointness clause false at
  init (it quantifies over every coherent ghost `mem`,
  and `mem 0` is arbitrary). Init's
  `insert_free-requires` goal was false as stated.
- **`IsFreeBlockAt`/`IsAllocatedBlockAt` window bound**
  (`a + blockSize ≤ end`, from tiling): alloc's
  `overflow_add-base` split point had nothing to consume.
- **`mapping_insert`/`mapping_search` ensures bounds**
  (`result.1 < 8`; `size < 2^31 → result.0 < 26`), single
  conjoined clause so `ensures.value` keeps its shape.
- **`mask_round_down` grind facts**: `with_powers` +
  power monotonicity/positivity instead of
  `grind only (bit_and_step)`, which abstracted `2^k` to
  `2^64 - 1` ignoring `k ≤ 28`.
- **Explicit tactic answers** for the round-14
  tactic-failing goals that are ghost-witness/arithmetic
  work (init ×3, dealloc/histogram/validate early
  returns, find_block in_bounds ×3, alloc ×6). Main-walk
  `returns` goals needing the by-hand read/write ensures
  are deliberately not answered.
- **`proofs/Invariants.antt` created**: loop invariants +
  measures for live_histogram and validate only (addr ≤
  end; list_count ≤ free_count ≤ 2^31, the bound
  validate's `list_count + 1` overflow goal needs).
  largest_free/find_block_fallback `loop-cur` omitted:
  `cur` advances through a raw read whose value is
  unconstrained until the by-hand ensures exist, so no
  honest invariant/measure over it is provable yet.

Expected movement: the grind-limit error and some tactic
errors (init possibly whole, if its three answers land)
should reduce; the 28 by-hand sites, the 9 unanswered
errors and the main `returns` goals will not move until
the BY_HAND owned-bytes vocabulary is available to write
`(e : Entry …) → …-goal e` proofs against. Preflight:
PASS, 0 errors/warnings. No LenaOS merge-back: no body
or behaviour change (contract clauses only).

## Round 16 (21 Dec 2026) — lemma decomposition, BY_HAND survey

VM proved-build baseline (round 15 log): **59 errors**
(28 raw-pointer "no rule proves this statement", 13
grind-limit, 9 proofs-unanswered functions, tactic-fail
functions, witness/field-name errors). After round 16
(dev checker `--only impl-Heap-`, same error shape):
**44 errors** = 28 raw-pointer + 9 unanswered +
6 tactic-fail functions (init, largest_free, find_block
returns-then, find_block_fallback, alloc
remove/insert-requires, validate main returns) +
1 proof-file subproof (find_block heads-2 sl_bits
positivity in the advanced-fl branch).

Only `proofs/Lib.antt` changed. No body change, no
clause weakened, core not stubbed. Preflight: PASS
(28 clauses, 0 errors/warnings). Differential: no
runnable TLSF harness exists (TEST-VECTORS.md is
UNVERIFIED/hand-derived); body untouched, so nothing
to re-run.

Closed this round: mask_round_down, log2 bounds,
mapping_search mapping_insert-requires + returns,
dealloc both early returns (dealloc tactic-fail gone),
alloc not-power-of-two / need-total / or-else-none /
overflow_add-base, find_block three in_bounds goals
(heads-2 modulo the positivity subproof above),
live_histogram + validate total=0 early returns.
Technique: state early-return content as spec lemmas
with explicit ghost witnesses; answers extract
premises from `known`. `grind_qf` closed the or_else
BestFitResult extraction where `grind` hit step limits
at every budget. Explicit answers weaker than the
default tactic were removed — an explicit answer
replaces the default, so a failing one is worse than
none.

BY_HAND vocabulary found (rattle-src docs/BY_HAND.md,
library/bump, core Unsafe/Memory specs): assertions
`P ∗ Q`, `P ⊢ Q`, `itself`, `a ⨾ b`, `mono`; `room`,
`points`, `raw_bytes p n`, `own`/`place`/`shared`,
`alive`, `observed`. Starred clauses
`requires*`/`ensures* { specs.bytes_at p size }` take
and return raw memory and need by-hand proofs.
Whole-function: `f-by_hand: goals.f` in proofs with
`implementing` scripts (reserving/storing/loading/
returning/…). One labelled block: contract in
proofs/Invariants.antt (`f-label-given`), proof
`(e : Entry …) → f-label-goal e` in proofs/Lib.antt;
compiler already auto-segments each TLSF deref into
such subgoals. `unsafe impl Owns` (bump allocator's
Chunks/Top) makes the type own its window bytes.
Blocker: none of this is available to current Heap
methods — `&mut self` owns the fields, not the window;
ghost `mem`/`OwnedSeparation` is a predicate, not
`raw_bytes` ownership. Closing the 28 needs an
ownership redesign: starred `bytes_at origin total`
threaded through methods + by-hand scripts, or
`impl Owns` for Heap/a window wrapper, with live
regions separated from allocator words as real
ownership formulas.

Suspected false clauses (not weakened, flagged):
`ListedFreeBlock`/`InsertableFreeBlock` quantify over
every `mem` with `ListCoherence h mem`. Coherence
alone has no tiling/count constraint, so a fabricated
coherent `mem'` can give a listed block a different
size in the same mapping class, or chain members
overlapping an insert span. alloc's
remove_free-requires / insert_free-requires are
therefore likely unprovable as stated, not merely
grind-hard. Fix direction: single-mem combined
predicates or threading a ghost mem/live model
through contracts, with remove/insert frame clauses
connecting the mems. Init's insert_free-requires is
the exception (zero heads make disjointness vacuous).

## Loop audit — tlsf sequence to tlsf57, structural fix tlsf58 (22 Dec 2026)

Jeff's check: are we in an A-B-C-A-B-C loop? Audited
against the per-build notes at the head of
`proofs/Lib.antt`, the tlsf9–tlsf41 notes at the head
of this file, and `/tmp/r37-tlsf44.log` …
`/tmp/r37-tlsf57.log`.

| Builds | Errors | Sites |
|---|---|---|
| tlsf4–8 | 20 → 13 → 11 → 11 → 8 | whole component |
| tlsf9–14 | 8, 7, 6, 6, 8, 6 | alloc/dealloc mega-grinds, loop steps |
| tlsf15–21 | 4, 4, 4, 3, 2, 2, 2 | success-lemma premises, one site retiring at a time |
| tlsf22–25 | 3, 3, 3, 3 | same 3 sites (alloc chain, alloc shape, dealloc shape) |
| tlsf26–28 | 2, 2, 2 | same 2 shape premises |
| tlsf29–38 | 1 each | dealloc next-branch premise in successive forms: abstract-c (29–30), merged premise (31–32), premise (A) (33–36), premise (B) (37), explicit `hfree` tuple (38) |
| tlsf39–43 | 2, 1, 1, 1, 1 | `hfree` fields (39, wrong witness), `hprev` (40), witness grind (41), W1/W2 conditional (42), hwit0a witness invention (43) |
| tlsf44–48 | 3, 3, 1, 2, 2 | hwit0a fields (44–45), neighbour-case lemma internals (46–47), alloc/alloc tuple (48) |
| tlsf49–57 | 1 each, nine builds | one subcase only: no-next-block / allocated-prev, equation `new.blocks = set old.blocks i freed` (49, 54–56 direct/conditional forms) or its first half `after-if-i-len-5.self-blocks = set old.blocks i freed` (50–53, 57) |

**Verdict: not a whole-proof loop, but a real local
loop at the end, and an oscillation pattern before
it.** The count trend is genuinely down (20 → 8 → 6
→ 4 → 3 → 2 → 1) and sites retire permanently
(alloc gone after tlsf28, chain/loop sites gone
after tlsf25); nothing already proved has come back.
But inside the dealloc shape proof the error has
repeatedly moved to the adjacent premise rather
than dying: premise (A) tlsf33–36, then (B) tlsf37;
the merged premise tlsf31–32; tlsf40 fixed `hprev`
by enlarging the witness and the enlarged witness
grind failed tlsf41. That is the signature of
`grind` at its lemma-fitting limit — each fix
redistributes goal size, the total stays at the
limit, and the failure surfaces next door. tlsf49–57
are worse: nine builds, one subcase, the same
genuine countermodel family (i = 1–2, allocated
prev, intermediate/final lengths 2/1 or 3/2), the
same unlooked `set …` and `length old.blocks`
terms, the same missing `ranges-after-if-i-gt0`
instance, in nine forms (disequality argument, mid
split, `grind only`, enlarged hints, concrete
`get_elem? = None`, pair goal, direct form,
conditional premise, two conditional steps). Every
one of those forms left a single grind proving the
field mutations **plus** a coalesce branch together.
Continuing in that family would be the loop Jeff
asked about.

**Structural change (tlsf58, local, UNVERIFIED).**
The failing goal `mid = set old.blocks i freed` no
longer exists. `dealloc_aa_set_of_steps` now takes
three single-equation steps, one per mechanism in
the code, recombined by transitivity in the lemma
body: (0) mutations alone,
`borrow-deref_mut-2.new = set old.blocks i freed`,
no branch records in the goal; (1) next branch
alone, `after-if-i-len-5.self-blocks =
borrow-deref_mut-2.new`, conditional on the length
bound and `length pre = length old.blocks` (derived
in the lemma from step 0 by `length_set_blocks`),
with no `set` term in that goal at all; (2) prev
branch alone, `new.blocks = mid`, tlsf57's passing
step verbatim. Conclusion unchanged, no clause
weakened, no src/spec change. Preflight PASS
(15 clauses, 0 errors/warnings); differential
unchanged (proofs only, src/spec untouched).
**Not proved** — next VM build decides; no VM push
made from here. Stop rule agreed by this audit: if
step 0 or step 1 fails, the log names which single
mechanism `grind` cannot see, and the next move is
a term-mode extraction of that mechanism — not a
tenth form of the combined equation.

**tlsf58 result / tlsf59 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf58 proved build: **1 error**, but
neither step 0 nor step 1 — an elaboration error in
the recombination body itself
(`proofs/Lib.antt:3816`): grind terms nested inside
the outer grind's hint list have no expected type
and cannot be checked; the log's guidance is a typed
`let`. The call-site steps check against the lemma's
declared signature and were not named. tlsf59
rewrites only that body in term mode: four typed
lets, one equation each (length `pre`; `mid = pre`
by applying step 1; `mid = set …` by transitivity;
`h'.blocks = mid` by applying step 2), conclusion by
transitivity. No grind in a hint list, no grind over
more than two equations, no hint shuffle. Signature,
conclusion and call site unchanged; no clause
weakened, no src/spec change, differential unchanged
(proofs only). Preflight PASS (15 clauses, 0/0).
**Not proved** — next VM build decides; no VM push
made from here.

**tlsf59 result / tlsf60 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf59 proved build: **1 error**, step 0
of `dealloc_aa_set_of_steps` (`proofs/Lib.antt:5523`):
`borrow-deref_mut-2.new = set old.blocks i freed`, the
two field mutations (`allocated = false`, then
`user = 0`) in one grind; genuine countermodel (i = 1,
allocated prev, `len-2.result` = 2, intermediate/final
lengths 2/2, `borrow-deref_mut-2.new` length 2), grind
did not look into the `set` term or `length old.blocks`,
no instance of `ranges-after-if-i-gt0` facts.1. The
tlsf58 audit's stop rule fires — step 0 is the mechanism
grind cannot see whole — so tlsf60 extracts it
term-mode rather than reshaping it:
`dealloc_aa_set_of_steps` takes the intermediate table
`pre1` (call site: `known.borrow-deref_mut.new`, the
list after the first mutation, a record no dealloc
grind had ever listed) and two single-mutation steps,
`pre1 = set old.blocks i (b with allocated = false,
user kept)` and `pre = set pre1 i freed`, recombined in
the lemma body by the new pure induction lemma
`set_set_same_blocks` (`set (set bs i x) i y =
set bs i y`) in a typed let. No grind proves both
mutations; steps 1/2, conclusion and every other
subcase/witness unchanged; no clause weakened, no
src/spec change, differential unchanged (proofs only).
Preflight PASS (15 clauses, 0/0) — see below.
**Not proved** — next VM build decides; no VM push made
from here. If either single-mutation step fails, the
log names which field write grind cannot see and the
next move is a src-side single whole-record assignment,
not another proof form.

**tlsf60 result / tlsf61 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf60 proved build: **1 error**,
hstep0b of `dealloc_aa_set_of_steps`
(`proofs/Lib.antt:5599`):
`borrow-deref_mut-2.new = set borrow-deref_mut.new i
freed`. hstep0a (`allocated = false`) passed; the
second single write failed as stated because its goal
record is rebuilt from the original block `b`, so that
grind had to connect the element read in `pre1` back
through hstep0a's table equation, which was not in its
goal (genuine countermodel i = 1, allocated prev,
`element-value-2.value.user` = 1, lengths 2/2; `set`
term and `length old.blocks` unlooked, no instance of
`ranges-after-if-i-gt0` facts.1). Structural fix, not
a hint shuffle: hstep0b is now conditional on the
element actually in `pre1` — for every `c` with
`get_elem? pre1 i = Some c`, `pre = set pre1 i (c with
user = 0, other fields c's own)` — so the call-site
grind goal is the single user write itself, with no
`b`-field reconstruction and no `old.blocks` term. The
lemma body instantiates `c` term-mode (the record
hstep0a wrote, present in `pre1` by
`get_elem_set_same_blocks` at a new `i < length
h.blocks` premise, supplied at the call site by the
passing `dealloc_aa_of_set` bound grind verbatim),
then the same `set_set_same_blocks` recombination.
hstep0a, steps 1/2, conclusion and every other
subcase/witness unchanged; no clause weakened, no
src/spec change, differential unchanged (proofs only).
**Not proved** — next VM build decides; no VM push
made from here.

**tlsf61 result / tlsf62 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf61 proved build: **1 error**, and
the conditional hstep0b fix passed — the error moved
to `proofs/Lib.antt:5753`, the allocated-next /
allocated-prev subcase of the alloc/alloc set
equation (`neighbour_alloc_case3` inr/inl `hc`: next
block exists, `hc.0.allocated = true`;
`prev_alloc_case3` inr/inl `hp`: `i = hp.0 + 1`, prev
allocated), still proved by one direct grind of
`new.blocks = set old.blocks i freed` over both field
mutations and both coalesce branches together
(countermodel i = 2, hp.0 = 1, both neighbours
allocated, `len-2.result` = 4,
`borrow-deref_mut-2.new` length 4, after-if-i-gt0
length 2; `set` term and its length unlooked, no
instance of `ranges-after-if-i-gt0` facts.1).
tlsf61's signature change did not affect this branch:
tlsf58–61 changed only the no-next / allocated-prev
lemma and its call, and this grind is tlsf48's,
recorded passing at tlsf49/54 while that subcase
failed. It is the same direct combined grind the
tlsf58 loop audit condemned, left standing in this
subcase — with both `get_elem_set_other_blocks`
instances only partially applied, the tlsf49 lesson
(a function awaiting its disequality argument, not a
`get_elem?` equation) — and it flipped at grind's
fitting limit once the no-next steps passed.
Structural fix, not a hint shuffle: this subcase now
routes through the analogous decomposition
`dealloc_aa_set_of_steps_next_alloc` (conclusion the
set equation itself, recombination by typed lets in
the lemma body). hstep0a, the conditional hstep0b and
hstep2 (prev branch) are the passing no-next call's
steps verbatim; hstep1 is the next branch alone,
`mid = pre`, conditional on `pre = set old.blocks i
freed`, `length pre = length old.blocks`, and the
allocated next block (`get_elem? old.blocks (i + 1)
= Some hc.0`, `hc.0.allocated = true` as goal
antecedents), read through the fully applied
`get_elem_set_other_blocks` instance at `i + 1`. No
grind in this subcase proves mutations plus a branch,
or both branches; the direct whole-equation grind no
longer exists here. The two `i = 0` direct subcases
(one trivial branch each, passing tlsf61), every
other witness and every existing lemma
signature/conclusion unchanged; no clause weakened,
no src/spec change, differential unchanged (proofs
only: src/lib.rt md5 6ff5f35f8a912b82a3e80f46a64ada68,
specs/Lib.antt md5 f6dd6a42ab97e8e03c7cf0edf8e053d0,
both as before). Preflight PASS (15 clauses, 0/0);
paren/bracket/brace balance checked. **Not proved**
— next VM build decides; no VM push made from here.
Residual risk: hstep1 is the one new grind (next
branch barred by an allocated flag rather than a
length bound); if it fails, the log names that single
mechanism and the next move is term-mode extraction
of it, not another combined form. The `i = 0` direct
grinds remain the same pattern in miniature and
could flip likewise; they are untouched here to
avoid redistributing a passing search.

**tlsf62 result / tlsf63 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf62 proved build: **1 error**, and
the tlsf62 decomposition passed — the allocated-next
/ allocated-prev set equation is gone from the log.
The error moved to `proofs/Lib.antt:5986`, hwitFA of
`dealloc_shape_of_cases` in
`impl-Heap-dealloc-returns` (free next block
`hnext : (c : Block) × get_elem? old.blocks (i + 1)
≡ Some c × c.allocated ≡ false`, allocated-prev
forall `hprev`), still proved by one grind of the
whole sigma tuple `((f c : Block) × get_elem?
old.blocks (i + 1) ≡ Some c × c.allocated ≡ false
× f.base ≡ b.base × f.size ≡ minNat (b.size +
c.size) 18446744073709551615 × f.user ≡ 0
× f.allocated ≡ false × new.blocks ≡ takeN i
old.blocks ++ f ∷ dropN (i + 2) old.blocks
× length new.blocks + 1 ≡ length old.blocks
× prev-alloc forall)`, so grind had to guess the
value fields `f` and `c`: "write each value, and
call `grind` for each other field: `(v, grind L,
grind L)` … `grind` builds no proof here; it met a
field that is a value, and found no value for it at
which it proves the later fields". Structural fix,
not a hint shuffle: all three sigma witnesses of
that identical shape — hwitFA (5986), hwitAF
(allocated-next forall, free prev) and hwitFF
(free next, free prev) immediately after it — now
supply every value field explicitly term-mode as
the log directs: `f` the goal-shaped merged record
(base and `minNat` size exactly as each goal
states, `user = 0`, `allocated = false`),
`c = hnext.0`, `p = hprev.1`, `j = hprev.0`; the
get/allocated/index fields are the `hnext`/`hprev`
projections themselves (`hnext.1`, `hnext.2`,
`hprev.2`, `hprev.3`, `hprev.4`), the four
f-field equations are `grind only (elements)`
each, the trailing forall is `hprev`/`hnext`
itself, and only the blocks and length equations
keep the original grind hint list verbatim, one
field per grind. No grind in dealloc-returns now
guesses a value. Scan of the remaining grinds in
dealloc-returns for the condemned direct combined
pattern (one grind over both field mutations and
both coalesce branches) found exactly the two
`i = 0` alloc/alloc subcases flagged in the tlsf62
entry — no-next `hi0` and allocated-next `hi0`,
the second with `get_elem_set_other_blocks` only
partially applied (the tlsf49 lesson) — and no
others (the rest are single-field premises, the
passing step grinds, or contradiction grinds).
Both are the same pattern, so both now route
through the analogous decomposition
`dealloc_aa_set_of_steps_i0` (conclusion the set
equation itself, recombination by typed lets in
the lemma body, as in `dealloc_aa_set_of_steps` /
`_next_alloc`): hstep0a and the conditional
hstep0b verbatim from the passing calls, hstep1
the next branch alone (`mid = pre`, conditional
on `pre = set old.blocks i freed` and its length)
barred by the passing no-next length-bound step
verbatim in the first subcase and by the tlsf62
allocated-next step verbatim (fully applied
`get_elem_set_other_blocks` at `i + 1`) in the
second, hstep2 the prev branch alone
(`new.blocks = mid`, conditional on `mid = set
old.blocks i freed` and `i = 0`). No direct
whole-equation or whole-tuple grind remains in
dealloc-returns; every other witness and every
existing lemma signature/conclusion unchanged; no
clause weakened, no src/spec change, differential
unchanged (proofs only: src/lib.rt md5
6ff5f35f8a912b82a3e80f46a64ada68, specs/Lib.antt
md5 f6dd6a42ab97e8e03c7cf0edf8e053d0, both as
before). Preflight PASS (15 clauses, 0/0);
paren/bracket/brace balance checked (comments
stripped). **Not proved** — next VM build decides;
no VM push made from here. Residual risk: the
blocks/length field grinds in hwitFA/AF/FF are
isolated and value-fixed but still span the
mutations, the coalesce branch(es) and the
take/drop shape together; if one fails, the log
names that single field and subcase and the next
move is decomposition of that equation, not
another witness form. In the `i = 0` calls the one
genuinely new grind is hstep2 (prev branch barred
by `i = 0` rather than an allocated prev block);
hstep0a/hstep0b/hstep1 mirror passing steps.

**tlsf63 result / tlsf64 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf63 proved build: **2 errors**
(18.7s), both in hwitFA of `dealloc_shape_of_cases`
(free next block, allocated-prev forall), exactly
the residual risk flagged in the tlsf63 entry: the
explicit-value sigma witnesses and the `i = 0`
decomposition passed, and hwitAF/hwitFF passed, but
FA's blocks field grind (line 6228,
`new.blocks ≡ takeN i old.blocks ++ merged ∷
dropN (i + 2) old.blocks`) stopped at grind's
lemma-fitting limit — the log directs proving part
of the goal as a lemma of its own with fewer
hypotheses in reach, `grind only (...)` — and its
length field grind (line 6239,
`length new.blocks + 1 ≡ length old.blocks`) left
`take_eq_takeN` unused, finding no term for
`take_eq_takeN`/`drop_eq_dropN`. Structural fix, not
a hint shuffle: all three coalesce witnesses'
blocks equations now route through
single-mechanism step lemmas mirroring
`dealloc_aa_set_of_steps` —
`dealloc_fa_blocks_of_steps`,
`dealloc_af_blocks_of_steps`,
`dealloc_ff_blocks_of_steps` — conditional steps
recombined by typed lets in the lemma bodies.
hstep0a/hstep0b are the two field mutations
verbatim from the passing alloc/alloc calls; each
coalesce branch is alone in operational form (size
write as a `set`, `Vec::remove` as the native
take/drop form: next branch
`mid ≡ take (i + 1) (set pre i merged) ++
drop (i + 2) (set pre i merged)`, prev branch
`new.blocks ≡ take i (set mid j merged) ++
drop (i + 1) (set mid j merged)`); each barred
branch is alone (`new.blocks ≡ mid` by `i = 0` or a
concrete allocated prev block, `mid ≡ pre` by the
length bound or a concrete allocated next block —
the `prev_alloc_case3`/`neighbour_alloc_case3`
cases at the call sites, free-neighbour branches
contradicting the forall exactly as in the
alloc/alloc call); and the take/drop shape
conversion is pure induction lemmas applied fully
at concrete arguments in typed lets
(`remove_set_shape_blocks`, `takeN_set_le_blocks`,
`dropN_set_gt_blocks`,
`takeN_append_le_length_blocks`,
`takeN_takeN_le_blocks`,
`dropN_append_suc_length_blocks`,
`get_elem_takeN_append_lt_blocks`,
`get_elem_append_length_blocks`,
`minNat_saturating_add_next` for the both-coalesce
saturating size). No branch grind spans mutations,
a branch and shape translation together, and no
bare `take_eq_takeN`/`drop_eq_dropN`/
`set_eq_take_drop`/`length_set_blocks`/
`length_append_blocks` hints remain in these
witnesses — every list lemma instance is fully
applied. Each length field is a corollary of its
blocks equation in a typed let (`grind only` over
`hblocks`, a fully applied `length_append_blocks`
and `length_take_drop_get` instances, plus
`i ≡ j + 1` where needed), not an independent
known grind. The same decomposition was applied
proactively to hwitAF and hwitFF (identical
pattern, passing tlsf63) so the failure does not
flip one subcase per build. Every other witness
and every existing lemma signature/conclusion
unchanged; no clause weakened, no src/spec change,
differential unchanged (proofs only: src/lib.rt md5
6ff5f35f8a912b82a3e80f46a64ada68, specs/Lib.antt
md5 f6dd6a42ab97e8e03c7cf0edf8e053d0, both as
before). Preflight PASS (15 clauses, 0/0);
paren/bracket/brace balance checked (comments
stripped). **Not proved** — next VM build decides;
no VM push made from here. Residual risk: the
genuinely new grinds are the two coalesce-branch
steps in operational form (next branch in FA/FF,
prev branch in AF/FF; AF/FF's merged record
`user = 0` still rests on whatever known facts
carried it through tlsf63, retained in those step
hint lists with `hnext`/`hprev`), the barred-branch
steps in their concrete-case forms, and the pure
shape lemmas' induction clauses; if one fails, the
log names that single mechanism and the next move
is term-mode extraction of it, not another combined
form.

**tlsf64 result / tlsf65 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf64 proved build: **2 errors**
(10.3s), both elaboration, not grind — mis-projections
of `length_take_drop_get`, whose return type (proofs/
Lib.antt:2695) is the 2-component `length (takeN i bs)
≡ i × length bs ≡ i + 1 + length (dropN (i + 1) bs)`,
so `.0` is the take length and `.1` the total length:
line 4866 used `.1` where `length (takeN i h.blocks)
≡ i` was expected, and line 7090 used `.2`, which does
not exist on a 2-component `×`. Audit of every use of
`length_take_drop_get` in proofs/Lib.antt found all
ten projection sites were written 1-indexed in the
tlsf64 code, the other eight latent behind the two
reported errors; all ten are now corrected to the
component their context uses, nothing else changed:
`.1`→`.0` (take length) at 4866 (htakelen in
`dealloc_ff_blocks_of_steps`), 7063 (FA barred-prev
grind, paired with `length_append_blocks` over the
takeN shape), 7086 (FA hlen), 7279 (AF hlen, take
length at `hprev.0`), 7442 (FF prev-branch grind,
likewise paired with `length_append_blocks`), and
7482 (FF hlen, take length at `hprev.0`); `.2`→`.1`
(total length) at 4877 (hmidlen grind in
`dealloc_ff_blocks_of_steps`, at `i + 1`), 7090 (FA
hlen, at `i + 1`), 7282 (AF hlen, at `i`), and 7485
(FF hlen, at `i + 1`). Every other use was checked
and is correct as it stands: the twelve non-projection
grind-hint uses (3307, 3393, 5169, 5231, 5245, 5297,
5311, 5373, 5390, 5391, 6132, 6206) pass the lemma
whole, so both components are in reach and no
projection can misfire, and the definition/recursive
clauses at 2695–2704 are unchanged. No clause
weakened, no hint shuffle, no lemma signature or
conclusion changed, no src/spec change, differential
unchanged (proofs only: src/lib.rt md5
6ff5f35f8a912b82a3e80f46a64ada68, specs/Lib.antt md5
f6dd6a42ab97e8e03c7cf0edf8e053d0, both as before).
Preflight PASS (15 clauses, 0/0); paren/bracket/brace
balance checked (comments stripped). **Not proved**
— next VM build decides; no VM push made from here.
Residual risk: the corrected projections now supply
the equations the tlsf64 grinds were written to
receive, but whether those grinds close (in
particular the FA/FF branch grinds at 7063/7442 and
the three hlen corollaries) is still untested, since
elaboration stopped tlsf64 before they ran.

**tlsf65 result / tlsf66 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf65 proved build: **1 error** (13s),
and the tlsf65 projection fixes passed — the error is
the flagged genuinely-new grind, the AF prev-coalesce
branch step in operational form (`proofs/Lib.antt:7223`,
hwitAF of `dealloc_shape_of_cases` in
`impl-Heap-dealloc-returns`, via
`dealloc_af_blocks_of_steps`): goal `new.blocks ≡
take i (set after-if-i-len-5.self-blocks hprev.0
merged) ++ drop (i + 1) (set after-if-i-len-5.
self-blocks hprev.0 merged)`, countermodel i = 1,
hprev.0 = 0, len-2 = 2; grind did not look into the
take/set term and took no instance of
`ranges-after-if-i-gt0` facts.1 or `hnext`. Mechanism:
that one grind had to rewrite through the antecedent
`mid ≡ set old.blocks i freed` (via the fully applied
`get_elem_set_other_blocks` / `get_elem_set_same_blocks`
instances in its hint list) to find the two elements
the prev branch's guard and size write actually read
in `mid` — p at j and the freed record at i — on top
of the guard, the saturating size write, the remove
and the merged record's `user = 0`. Structural fix per
the tlsf58 audit stop rule, not a hint shuffle: every
coalesce step is restated conditional on the exact
antecedents the branch consumes in the table it
actually reads, and those element equations are
derived in the step-lemma bodies term-mode. AF hstep2
now takes `mid ≡ set old.blocks i freed`, `i ≡ j + 1`,
`get_elem? mid j ≡ Some p`, `get_elem? mid i ≡ Some
freed`, `p.allocated ≡ false`; the body derives the
two get equations in typed lets (`grind only` over
hmidset/hgetp/hlt and fully applied
`get_elem_set_other_blocks` / `get_elem_set_same_blocks`
instances, disequality as its own typed let), and the
call-site grind's set/length derivation instances are
replaced by the antecedents plus one fully applied
`get_elem_some_length_blocks` at mid/i (the remove
bound the dropped `length_set_blocks` instance used
to supply). FA/FF prev/next steps have the identical
exposure — antecedents about `old.blocks`, elements
read in `pre`/`mid` — so the same extraction is
applied proactively to all three remaining coalesce
steps, as tlsf64 did for the decomposition itself:
FA and FF hstep1 take `get_elem? pre i ≡ Some freed`
and `get_elem? pre (i + 1) ≡ Some c` (derived in the
bodies from hstep0 by the same set instances), FF
hstep2 takes `get_elem? mid j ≡ Some p` and
`get_elem? mid i ≡ Some next-merged` (derived from
hmidshape by fully applied
`get_elem_takeN_append_lt_blocks` /
`get_elem_append_length_blocks`, the instances that
leave its call-site hint list, with
`minNat_saturating_add_next` retained as the size
translation the branch consumes). Conclusions,
barred branches, the two field mutations, every other
witness and every lemma conclusion unchanged; no
clause weakened, no src/spec change, differential
unchanged (proofs only: src/lib.rt md5
6ff5f35f8a912b82a3e80f46a64ada68, specs/Lib.antt md5
f6dd6a42ab97e8e03c7cf0edf8e053d0, both as before;
proofs/Lib.antt md5 73f15e02304aa84be41d61a0cc9ada84).
Preflight PASS (15 clauses, 0/0); paren/bracket/brace
balance checked (comments stripped). **Not proved**
— next VM build decides; no VM push made from here.
Residual risk: the four call-site branch grinds are
smaller and antecedent-exact but still span guard,
size write and remove in operational form, and AF/FF's
merged `user = 0` still rests on whatever known facts
carried it through tlsf63/65 (hnext/hprev and both
ranges facts retained in those hint lists); FA/FF
passed tlsf65 in the old form, so their restatement
could in principle flip at grind's fitting limit. If
a branch step still fails, the log names that single
branch with its exact inputs in reach, and the next
move is splitting guard/write from remove — which
needs a named intermediate table from the generated
known records — not another antecedent form.

**tlsf66 result / tlsf67 fix (22 Dec 2026, local,
UNVERIFIED).** tlsf66 proved build: **1 error**
(13.2s), the same AF prev-coalesce branch grind
(`proofs/Lib.antt:7323`, hwitAF of
`dealloc_shape_of_cases`): goal `new.blocks ≡ take i
(set mid hprev.0 merged) ++ drop (i + 1) (set mid
hprev.0 merged)`, i = 1, hprev.0 = 0, grind did not
look into the take/set term and took no instance of
`ranges-after-if-i-gt0` facts.1 or `hnext`. The
tlsf66 antecedent-exact restatement did not close
it; proof-side decomposition of this branch is
exhausted, so tlsf67 is the structural move the
tlsf58 audit stop rule prescribed: **src-side
extraction**. Both coalesce branches are the same
operation — write the merged record at j, remove
j + 1 (next: j = i; prev: j = i - 1) — so they now
share one helper, `coalesce_pair(blocks: &mut
Vec<Block>, j, merged)` in `src/lib.rt`, with its
own contract in `specs/Lib.antt`:
`requires { j + 1 < length (blocks.old) }`,
`ensures { specs.CoalescePair blocks.old blocks.new
j merged }`, where `CoalescePair bs bs' j merged`
states the full result dealloc needs, nothing
omitted: `bs' ≡ take (j + 1) (set bs j merged) ++
drop (j + 2) (set bs j merged)` (Vec::remove's
operational form, exactly the shape the tlsf64
step lemmas already consume) `× length bs' + 1 ≡
length bs`. `merged` is supplied by the caller
(left block's base, saturating size sum, user = 0,
allocated = false), so the ensures carries no
existential witness for grind to guess (the tlsf63
lesson) and no forall instance for it to miss.
The helper is proved standalone in `proofs/Lib.antt`
(`coalesce_pair-returns`, one write + one remove in
its own small context, `grind (with_lists,
elements)`; goal name follows the free-function
pattern, cf. ai-math `floor_checked-returns-goal`).
`dealloc` keeps its guards, field mutations and
branch structure verbatim — same if conditions, so
the `after-if-i-len-5` / `after-if-i-gt0` known
records the proof references keep their names — and
each branch now builds `merged` and calls the
helper; the existing step-lemma goals, antecedents
and hint lists are unchanged in form, and the
branch grinds consume the helper contract through
the after-if records (`CoalescePair` added to
`impl-Heap-dealloc-returns`' unfolding and to the
specs import in proofs; specs now imports
`set, take, drop` from `native.List`, as proofs
already did) instead of grinding guard + size
write + remove together. No existing clause
weakened; clause count 15 → **17** (helper requires
+ ensures). Behaviour identical: same algorithm,
same accounting, same observable results. The one
internal difference: the prev branch previously
kept the free prev block's `user` field in the
merged record; the helper writes the caller-built
record with `user = 0`. That field is 0 in every
reachable state (init/split/freed records all carry
user = 0) and is never read for a free block
(alloc overwrites the whole record, validate /
largest_free / live_histogram ignore it, the
dealloc search requires allocated), so no
observable behaviour changes even on a
valid-per-specs but unreachable table. Equivalence
checked locally (no differential harness in this
component): Python old-vs-new dealloc model —
17,455 random tables (including unreachable
free-user ≠ 0) observable-equal, and 300 trials ×
200 reachable alloc/dealloc churn ops full-table
identical including user fields. Preflight PASS
(17 clauses, 0 errors/warnings);
paren/bracket/brace balance checked (comments
stripped) on src/specs/proofs. md5s: src/lib.rt
81083ef6e39d9d2268b7cdd3f0027fa7, specs/Lib.antt
14e44546a1de16c0989cf4371aa47faa, proofs/Lib.antt
8552fea2a6adcadc39f58172b682a4da. **Not proved** —
next VM build decides; no VM push made from here.
**LenaOS mirror requirement (not done in this
slice):** `kernel/src/common/mm/heap.rs` must get
the equivalent refactor — one `coalesce_pair`
helper over its packed table (write merged record
at j, remove j + 1) called from both dealloc
coalesce branches, merged record built by the
caller with user = 0 — so the two sides stay the
same algorithm for differential testing; until
then the kernel side is algorithm-identical but
not structure-identical, and its prev branch still
keeps the free prev entry's user field (0 in every
reachable state, as above). Residual risk: the
new goal surface is the helper's own returns goal
(explicit answer added), its in-bounds/overflow
goals and dealloc's caller-requires goals (next:
the guard verbatim; prev: i < length of the
mid table, the same fact the inline remove(i)
needed and the default tactic previously closed),
all left to the default tactic; the branch step
grinds must still connect the caller-built
`merged` record to the goal record (base/size via
the antecedent element equations, saturating_add
to minNat as before, FF prev via
`minNat_saturating_add_next` already in its hint
list) — but that is now a record equality plus a
contract rewrite, with no guard, write or remove
in the grind. FA/FF branch grinds passed tlsf66
inline and could in principle flip on the changed
known-record contents; if any of these fail, the
log names that single goal and the fix is an
explicit answer for it, not another branch form.

**tlsf67 result — PROVED (22 Dec 2026, VM).** tlsf67
proved build: **exit 0**, `Build completed successfully`
(log `/tmp/r37-tlsf67.log`). The closing move was the
src-side extraction described in the tlsf67 fix entry
above: both dealloc coalesce branches now call the one
`coalesce_pair(blocks, j, merged)` helper in
`src/lib.rt` (write the caller-built merged record at
`j`, remove `j + 1`), contracted by
`requires { j + 1 < length (blocks.old) }` /
`ensures { specs.CoalescePair blocks.old blocks.new j
merged }` and proved standalone, so no branch grind
spans guard + size write + remove together. Clause
count **17** (15 + helper requires/ensures); no clause
weakened at any point in the sequence. This was the
last unproved component: count now **124/124 (100%)**
on the 124-component-directory basis.

Loop-audit verdict, closed out: not a whole-proof
loop — error counts fell 20 → 8 → 6 → 4 → 3 → 2 → 1
and sites retired permanently (alloc gone after
tlsf28, chain/loop sites after tlsf25, nothing proved
came back) — but a real local loop at the end:
tlsf49–57 were nine builds on one subcase (the
no-next / allocated-prev set equation) at `grind`'s
lemma-fitting limit, each form redistributing goal
size so the failure surfaced in the adjacent premise.
That loop was broken structurally, not by another
form of the combined equation: tlsf58+ decomposed the
goal into single-mechanism steps (mutations, each
branch, shape conversion as separate lemmas), and
when proof-side decomposition of the AF prev-coalesce
branch was exhausted at tlsf66, the tlsf58 stop rule
fired and tlsf67 extracted the mechanism into src as
`coalesce_pair`, which proved first build.

**LenaOS mirror still pending.** The kernel
`heap.rs` mirror of `coalesce_pair` (one helper over
the packed table, merged record built by the caller
with `user = 0`, called from both dealloc coalesce
branches) has not been done yet; until it lands the
kernel side is algorithm-identical but not
structure-identical, and its prev branch still keeps
the free prev entry's user field (0 in every reachable
state, never read for a free block). The proof above
is for this component as written; it is not a proof
of the kernel heap until the mirror lands and is
checked the same way.
