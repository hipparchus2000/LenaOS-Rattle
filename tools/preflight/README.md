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

## Tests

```sh
cd tools/preflight && python3 -m unittest test_preflight
```

Fixture tests reproduce each 19 Dec failure class plus a clean
component that passes, comment/string false-positive guards, and
CLI exit codes. Python 3, standard library only.
