# Rattle contract preflight checker

A static linter that catches, locally in seconds, the contract-layer
failures that stopped the first LenaOS-Rattle proved builds on
19 Dec 2026 — before anyone pays for a server session to discover
them one compiler error at a time.

## Standing rule (Jeff, 20 Dec 2026)

**Always run the preflight checker after changes to LenaOS (and its
LenaOS-Rattle counterpart), before any proved-build / server
attempt.** It is the gate in front of the expensive step:

```sh
python3 tools/preflight/preflight.py --changed   # components you touched
python3 tools/preflight/preflight.py <component> # one named component
python3 tools/preflight/preflight.py             # everything
```

Exit code is the gate: `0` = no errors, proceed to attempt a proved
build; `1` = errors found, fix them first; `2` = usage/lookup
problem. Add `--warnings-as-errors` for a stricter gate, `--json`
for machine-readable output. (`--changed` needs a git working tree;
in a snapshot without `.git`, name the components explicitly.)

## What it checks

Each check reproduces a real 19 Dec 2026 compiler failure
(`~/workspace/proactivity/lenaos-rattle/artefacts/RESULTS.md` and
the logs beside it):

| Check | Severity | 19 Dec failure |
|---|---|---|
| `no-braces` | error | fat-read-path: `requires off + 2 <= b.len()` → `error: expected \`{\`` |
| `antt-multiline-start` | error | tlsf: clause text on the `{` line of a multi-line clause → `error: antt text of several lines must start below its \`{\`` |
| `specs-undefined` | error | a11y/tlsf: `specs.is_ok`, `specs.ValidHeap` etc. with no definition in the component's `specs/*.antt` (no specs dir = every `specs.*` ref is an error) |
| `specs-not-pub` | warning | `specs.*` defined in `specs/*.antt` without `pub`; may not be nameable from clauses |
| `string-literal` | error | locale: `"zero"` in a clause; AnTT has no native String type against the `&str` model |
| `unbalanced-braces` | error | clause braces never balance before end of file |
| `type-not-in-scope` | error | a11y: `ListenMode.PushToTalk` where the type is never defined/imported in the component |
| `bare-type-variant` | warning | bare `Type.Variant` for a locally defined type; the 19 Dec build rejected this form even then — `types.Type.Variant` is the form that worked |
| `types-unknown` | warning | `types.Type` in a clause where `Type` is not defined/imported in the component's sources |

Comments and string/char literal contents are masked before
scanning (offsets preserved), nested braces in clauses are handled,
and references are only checked inside `requires`/`ensures`
clauses — a local variable called `specs` in a code body is not
flagged.

## What it does not check

**This is not a proof checker.** It does not type-check AnTT, does
not discharge proof obligations, and cannot tell whether a contract
is true, provable, well-stated, or vacuous. It does not verify that
`specs/*.antt` definitions themselves compile, that imported names
are correct, or that clause vocabulary beyond the checks above
exists. Passing preflight means only **"ready to attempt a proved
build"** — the AnTT kernel in the real Rattle toolchain is the only
thing that can say "proved", and it does so deterministically,
without trusting whoever (human or AI) wrote the code and proofs.

Known limits, honestly:

- Clause keywords are recognised at the start of a line (the house
  style in every component) or immediately after a signature's
  closing paren. A clause written in some other position would be
  missed.
- `specs.*` definitions are recognised from `abbrev`/`def`/
  `theorem`/`lemma`/`data`/`record`/`inductive`/`type` declarations
  and plain top-level definitions in `specs/*.antt`. Names merely
  imported into a specs file are not counted as definitions.
- Type-scope checks are name-based heuristics over the component's
  own sources, hence warnings where the answer is uncertain.

## Bug-class lint warnings (21 Dec 2026)

Jeff's round-29 ask: test as many bug classes simply as possible
in the pre-Rattle script. These run over the `.rt` bodies as
**warnings only** — they never fail the gate unless
`--warnings-as-errors` is given, and `--contract-only` skips them.
A warning means "verify this site", not "this is a bug": each
check is a shape match with guard suppression (if the enclosing
function already shows the obvious guard — length comparison,
`%`/`.min()` definition, `is_finite`, a `MAX` cap, `is_empty` —
the site is not flagged). A site verified safe by hand can carry
`// preflight: allow <check-id>` on its line or the line above.
The footer summarises findings by check; `--json` includes
`findings_by_check`.

| Check | Bug class |
|---|---|
| `partial-cmp-unwrap` | `partial_cmp().unwrap()` panics on NaN |
| `float-nan-eq` | `== NAN` / `!= NAN` is constant |
| `nan-unsafe-reject` | reject-if-bad float range gate (`v < lo \|\| v > hi` → Err) passes NaN; safe form is `!(v >= lo && v <= hi)` or an `is_finite` gate |
| `clamp-unchecked-bounds` | float-evidence `clamp()` with variable bounds panics if min > max or NaN |
| `drain-arith` | `drain(..4 + len)` with no dominating length guard; lying length field panics |
| `len-sub-underflow` | `x.len() - offset` with no guard/`%`/`.min()` definition of the subtrahend |
| `shift-from-parsed` | `1 << *shift*`/`*log*` field with no range check in the function |
| `alloc-mul-unchecked` | dimension-shaped allocation size (`width * height`, `info.width * info.height`) with no `checked_mul`/cap |
| `uncapped-alloc` | `with_capacity(len/count/…)` with no cap in the function |
| `len-cast-narrow` | length cast to `u8` truncates silently (protocol length fields) |
| `counter-overflow` | `next_*_id += 1` panics/wraps at the type maximum (loaded id near MAX) |
| `parts-index-unguarded` | `parts[N]`/`fields[N]` with no length check in the function |
| `unchecked-utf8` | `from_utf8_unchecked` |
| `missing-validation-gate` | pub `parse`/`decode`/`from_*` on raw bytes/str with no length/cap/error path and a risky index/unwrap |
| `loop-no-exit` | `loop {}` body with no `break`/`return` |
| `while-no-progress` | `while pos < len` body never assigns `pos`, no advance/consume/break |
| `recursion-no-depth` | `parse`/`decode`/`expand`-named self-recursion with no depth/fuel/level |
| `default-credential` | adjacent identical weak literals (`"admin", "admin"`) in a user/password context, or a password/pin assigned a literal |
| `hash-exposure` | `pub password_hash` (or kin) on a struct, naming pub accessors that hand it out |
| `weak-password-hash` | `hash_password`-shaped fn using a single fast hash, no salt/iterations/KDF visible |
| `tautological-clause` | `ensures { true }`, `ensures { result ≡ result }`, false-antecedent ensures |
| `contradictory-clause` | `ensures { false }`, requires pinning one variable to two literals, `length … < 0` |

First full run (21 Dec 2026, after the users security slice
landed): 124 components, 934 clauses, 0 errors, 100 warnings in
35 components, PASS. Largest classes: `len-sub-underflow` 10,
`alloc-mul-unchecked` 19, `missing-validation-gate` 12,
`len-cast-narrow` 14, `counter-overflow` 10,
`recursion-no-depth` 9. Eight checks fired zero times on the
corpus and stand as regression guards (`float-nan-eq`,
`unchecked-utf8`, `loop-no-exit`, `while-no-progress`,
`default-credential`, `hash-exposure`, `weak-password-hash`,
`contradictory-clause`) — notably the credential trio, which the
pre-fix `users` component would have tripped. Sampled hits were
mostly plausible verify-me sites (unvalidated `width * height`
allocations, `header.log2_partitions` shift, CSS `clamp` on
parsed args, JS NaN-unsafe range rejects); known false-positive
shapes are loop-invariant subtractions, protocol CIDs that wrap
by design, and parse entry points that delegate validation to a
helper. Annotate verified sites with `preflight: allow` rather
than weakening a check.

### What static lint cannot check (plan list)

Honestly out of reach for shape matching, in rough value order:

- **Guard dominance / dataflow**: whether a length check actually
  dominates the drain/slice on every path, whether bounds proven
  in a caller hold in a callee, overflow *combinations*
  (`a + b` where each is separately bounded but the sum is not).
  Needs range analysis or the prover, not regexes.
- **Type-aware float flow**: NaN produced by arithmetic
  (`0.0/0.0`, empty-template division — the facepin liveness bug)
  reaching a comparison through variables, fields or returns;
  accept-if-good gates combined with other criteria. The lint
  only sees the comparison site's shape.
- **Parser state machines**: injection states, resynchronisation
  after malformed input, length fields trusted across messages,
  unbounded collection growth inside a loop (`push` with no cap
  check — too common to flag by shape), mutual recursion depth.
- **Termination in general**: progress measures, loops whose exit
  depends on input content, recursion on tree depth built by a
  parser (only direct self-recursion in parse-named fns is seen).
- **Clause truth/vacuity beyond syntax**: satisfiability of
  requires, whether ensures actually constrains the interesting
  behaviour, false clauses that are well-shaped. That is the
  AnTT kernel's job; preflight only catches the syntactic
  tautologies above.
- **Validation semantics**: whether a gate checks the *right*
  bound, constant-time credential comparison, lockout/session
  policy, hash exposure through serialisation/debug output.
  The credential checks catch shapes, not policy.

Fixture tests for every check above (positive shape + guarded
negative) live in `test_preflight.py` (`BugWarningTests`).

## Tests

```sh
cd tools/preflight && python3 -m unittest test_preflight
```

Fixture tests reproduce each 19 Dec failure class, every
bug-class warning above (positive + guarded negative), a clean
component that passes, comment/string false-positive guards, and
CLI exit codes. Python 3, standard library only.
