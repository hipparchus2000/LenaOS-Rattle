#!/usr/bin/env python3
"""Rattle contract preflight checker (static linter only).

Catches, locally and in seconds, the contract-layer failures that
stopped the first LenaOS-Rattle proved builds on 19 Dec 2026
(see ~/workspace/proactivity/lenaos-rattle/artefacts/RESULTS.md and
the compiler logs beside it):

  * Rust-style requires/ensures clauses without braces
    (compiler: "error: expected `{`")
  * multi-line AnTT clause text starting on the same line as '{'
    (compiler: "error: antt text of several lines must start
    below its `{`")
  * specs.<name> references with no definition in the component's
    specs/*.antt (compiler: "module ...specs has no <name> that
    can be named from here")
  * string literals inside contract clauses (no native String
    type in AnTT against the &str model)
  * unbalanced braces in a clause
  * bare Type.Variant references in contracts (compiler: "no
    module, record or data type `Type` is in scope"; the form
    that worked was types.Type.Variant)

This is NOT a proof checker. It does not type-check AnTT, does not
discharge proof obligations, and cannot tell whether a contract is
true, provable, or even meaningful. Passing preflight means only
"ready to attempt a proved build" -- the AnTT kernel in the real
Rattle toolchain is the only thing that can say "proved".

Standing rule (Jeff, 20 Dec 2026): always run this checker after
changes to LenaOS (and its LenaOS-Rattle counterpart), before any
proved-build / server attempt.

Usage:
    preflight.py                    # all components
    preflight.py fat-read-path js   # named components only
    preflight.py --changed          # components with git changes
    preflight.py --json             # machine-readable output
    preflight.py --root PATH        # repo root (default: ../..)

Exit code: 0 = no errors (warnings allowed), 1 = errors found,
2 = usage / lookup problem. With --warnings-as-errors, warnings
also give exit 1.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from dataclasses import asdict, dataclass, field
from pathlib import Path

# ---------------------------------------------------------------- findings


@dataclass
class Finding:
    component: str
    path: str          # path relative to repo root
    line: int          # 1-based
    severity: str      # "error" | "warning"
    check: str         # short class id, e.g. "no-braces"
    message: str


@dataclass
class ComponentResult:
    name: str
    files: int = 0
    clauses: int = 0
    findings: list[Finding] = field(default_factory=list)


# ---------------------------------------------------------------- lexing
#
# We mask comments and string/char literal *contents* with spaces
# (preserving length and newlines, so offsets and line numbers stay
# exact), while recording string-literal spans separately so the
# string-in-contract check can still see them. Clause extraction and
# reference checks then run on the masked text, so a `requires` in a
# comment or a `specs.foo` in a string is never mistaken for code.

_RAW_STRING_RE = re.compile(r'(?<![A-Za-z0-9_])r(#+)"')
_CHAR_RE = re.compile(r"'(?:\\(?:[nrt0\\'\"]|x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\})|[^'\\\n])'")


def mask_source(text: str) -> tuple[str, list[tuple[int, int]]]:
    """Return (masked_text, string_spans). Spans are [start, end)."""
    out = list(text)
    strings: list[tuple[int, int]] = []
    i, n = 0, len(text)

    def blank(a: int, b: int) -> None:
        for k in range(a, min(b, n)):
            if out[k] != "\n":
                out[k] = " "

    while i < n:
        two = text[i:i + 2]
        if two == "//":
            j = text.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif two == "/*":
            depth, j = 1, i + 2
            while j < n and depth:
                if text[j:j + 2] == "/*":
                    depth += 1
                    j += 2
                elif text[j:j + 2] == "*/":
                    depth -= 1
                    j += 2
                else:
                    j += 1
            blank(i, j)
            i = j
        elif (m := _RAW_STRING_RE.match(text, i)) is not None:
            closer = '"' + m.group(1)
            j = text.find(closer, m.end())
            j = n if j < 0 else j + len(closer)
            strings.append((i, j))
            blank(i, j)
            i = j
        elif text[i] == '"':
            j = i + 1
            while j < n:
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == '"' or text[j] == "\n":
                    break
                j += 1
            j = min(j + 1, n) if j < n and text[j] == '"' else j
            strings.append((i, j))
            blank(i, j)
            i = j
        elif text[i] == "'" and (m := _CHAR_RE.match(text, i)) is not None:
            blank(i, m.end())
            i = m.end()
        else:
            i += 1
    return "".join(out), strings


def line_starts(text: str) -> list[int]:
    starts = [0]
    for m in re.finditer("\n", text):
        starts.append(m.end())
    return starts


def line_of(starts: list[int], pos: int) -> int:
    lo, hi = 0, len(starts) - 1
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if starts[mid] <= pos:
            lo = mid
        else:
            hi = mid - 1
    return lo + 1  # 1-based


# ---------------------------------------------------------------- clauses

# A clause keyword at the start of a line (the house style in every
# component), or immediately after a closing paren of a signature.
_CLAUSE_RE = re.compile(
    r"(?m)^[ \t]*(requires|ensures)\b|\)[ \t]+(requires|ensures)\b"
)


@dataclass
class Clause:
    keyword: str
    kw_pos: int
    brace_pos: int | None      # position of '{', None if missing
    end_pos: int | None        # position just past matching '}'
    unbalanced: bool = False


def extract_clauses(masked: str) -> list[Clause]:
    clauses: list[Clause] = []
    n = len(masked)
    for m in _CLAUSE_RE.finditer(masked):
        keyword = m.group(1) or m.group(2)
        kw_pos = m.start(1) if m.group(1) else m.start(2)
        # Skip spaces/tabs only: '{' must be on the same line,
        # otherwise the compiler says "expected `{`".
        j = m.end()
        while j < n and masked[j] in " \t":
            j += 1
        if j >= n or masked[j] != "{":
            clauses.append(Clause(keyword, kw_pos, None, None))
            continue
        depth, k = 0, j
        while k < n:
            if masked[k] == "{":
                depth += 1
            elif masked[k] == "}":
                depth -= 1
                if depth == 0:
                    break
            k += 1
        if k >= n:
            clauses.append(Clause(keyword, kw_pos, j, None, unbalanced=True))
        else:
            clauses.append(Clause(keyword, kw_pos, j, k + 1))
    return clauses


# ---------------------------------------------------------------- specs defs

_SPEC_DEF_RE = re.compile(
    r"(?m)^[ \t]*(?:abbrev|def|theorem|lemma|data|record|inductive|type)"
    r"[ \t]+(pub[ \t]+)?([A-Za-z_][A-Za-z0-9_']*)"
)
# A plain top-level definition: `name ... :` or `name ... =` at col 0.
_SPEC_PLAIN_RE = re.compile(
    r"(?m)^([A-Za-z_][A-Za-z0-9_']*)[ \t]*(?:\{[^}]*\})?[ \t]*[:=]"
)


def spec_definitions(component_dir: Path) -> dict[str, bool]:
    """name -> is_pub, from specs/*.antt (comments masked)."""
    defs: dict[str, bool] = {}
    specs_dir = component_dir / "specs"
    if not specs_dir.is_dir():
        return defs
    for path in sorted(specs_dir.glob("*.antt")):
        text = path.read_text(encoding="utf-8", errors="replace")
        # AnTT line comments start with -- ; blank them out.
        text = re.sub(r"(?m)--.*$", "", text)
        for m in _SPEC_DEF_RE.finditer(text):
            defs[m.group(2)] = bool(m.group(1))
        for m in _SPEC_PLAIN_RE.finditer(text):
            defs.setdefault(m.group(1), True)
    return defs


_TYPE_DEF_RE = re.compile(
    r"\b(?:enum|struct|trait|union|type|const|static)[ \t]+"
    r"([A-Z][A-Za-z0-9_]*)"
)
_USE_RE = re.compile(r"(?m)^[ \t]*(?:pub[ \t]+)?use[ \t]+([^;]+);")


def defined_types(sources: list[str]) -> set[str]:
    """Type names defined or imported in the component's .rt sources."""
    names: set[str] = set()
    for masked in sources:
        names.update(_TYPE_DEF_RE.findall(masked))
        for m in _USE_RE.finditer(masked):
            # Every Capitalised identifier in a use path counts as
            # imported (covers `use a::{B, C}` groups approximately).
            names.update(re.findall(r"\b[A-Z][A-Za-z0-9_]*\b", m.group(1)))
    return names


# ---------------------------------------------------------------- checking

_SPECS_REF_RE = re.compile(r"(?<![\w.])specs\.([A-Za-z_][A-Za-z0-9_]*)")
_BARE_VARIANT_RE = re.compile(
    r"(?<![\w.])([A-Z][A-Za-z0-9_]*)\.([A-Z][A-Za-z0-9_]*)"
)
_TYPES_REF_RE = re.compile(
    r"(?<![\w.])types\.([A-Z][A-Za-z0-9_]*)(?:\.([A-Z][A-Za-z0-9_]*))?"
)


def check_component(root: Path, component_dir: Path) -> ComponentResult:
    name = component_dir.name
    result = ComponentResult(name=name)
    rt_files = sorted(component_dir.rglob("*.rt"))
    result.files = len(rt_files)

    masked_by_file: dict[Path, tuple[str, list[tuple[int, int]]]] = {}
    for path in rt_files:
        text = path.read_text(encoding="utf-8", errors="replace")
        masked_by_file[path] = mask_source(text)

    spec_defs = spec_definitions(component_dir)
    has_specs = (component_dir / "specs").is_dir() and any(
        (component_dir / "specs").glob("*.antt")
    )
    types_known = defined_types([m for m, _ in masked_by_file.values()])

    def add(path: Path, line: int, severity: str, check: str, msg: str) -> None:
        result.findings.append(Finding(
            component=name,
            path=str(path.relative_to(root)),
            line=line, severity=severity, check=check, message=msg,
        ))

    for path in rt_files:
        masked, strings = masked_by_file[path]
        starts = line_starts(masked)
        for clause in extract_clauses(masked):
            result.clauses += 1
            kw_line = line_of(starts, clause.kw_pos)

            if clause.brace_pos is None:
                add(path, kw_line, "error", "no-braces",
                    f"{clause.keyword} clause without braces "
                    f"(compiler: expected `{{`); AnTT clauses are "
                    f"{clause.keyword} {{ ... }}")
                continue
            if clause.unbalanced or clause.end_pos is None:
                add(path, kw_line, "error", "unbalanced-braces",
                    f"{clause.keyword} clause braces never balance "
                    f"before end of file")
                continue

            body_start = clause.brace_pos + 1
            body_end = clause.end_pos - 1
            body = masked[body_start:body_end]
            open_line = line_of(starts, clause.brace_pos)
            close_line = line_of(starts, body_end)

            # (b) multi-line clause text must start below '{'
            if close_line > open_line:
                eol = masked.find("\n", clause.brace_pos)
                if masked[body_start:eol].strip():
                    add(path, open_line, "error", "antt-multiline-start",
                        "antt text of several lines must start below "
                        "its `{` (move the clause text to the next line)")

            # (d) string literals inside the clause
            for s, e in strings:
                if body_start <= s < body_end:
                    add(path, line_of(starts, s), "error", "string-literal",
                        "string literal in contract clause; AnTT has no "
                        "native String type against the &str model "
                        "(compare byte lists / length instead)")

            # (c) specs.* references must be defined in specs/*.antt
            for m in _SPECS_REF_RE.finditer(body):
                ref = m.group(1)
                if ref in ("now", "old", "new"):
                    continue  # model projection on a variable named specs
                line = line_of(starts, body_start + m.start())
                if ref not in spec_defs:
                    where = ("no specs/*.antt in this component"
                             if not has_specs else
                             "not defined in specs/*.antt")
                    add(path, line, "error", "specs-undefined",
                        f"specs.{ref} used in contract but {where}")
                elif not spec_defs[ref]:
                    add(path, line, "warning", "specs-not-pub",
                        f"specs.{ref} is defined without `pub`; it may "
                        f"not be nameable from contract clauses")

            # (f) bare Type.Variant references
            for m in _BARE_VARIANT_RE.finditer(body):
                type_name, variant = m.group(1), m.group(2)
                line = line_of(starts, body_start + m.start())
                if type_name in types_known:
                    add(path, line, "warning", "bare-type-variant",
                        f"bare {type_name}.{variant} in contract; the "
                        f"19 Dec proved build rejected this form even "
                        f"for locally defined types -- use "
                        f"types.{type_name}.{variant}")
                else:
                    add(path, line, "error", "type-not-in-scope",
                        f"{type_name}.{variant} in contract but "
                        f"{type_name} is never defined or imported in "
                        f"this component (compiler: no module, record "
                        f"or data type `{type_name}` is in scope)")

            # types.Type[.Variant] where Type is unknown locally
            for m in _TYPES_REF_RE.finditer(body):
                if m.group(1) not in types_known:
                    line = line_of(starts, body_start + m.start())
                    add(path, line, "warning", "types-unknown",
                        f"types.{m.group(1)} in contract but "
                        f"{m.group(1)} is not defined or imported in "
                        f"this component's sources")

    result.findings.sort(key=lambda f: (f.path, f.line, f.check))
    return result


# ---------------------------------------------------------------- CLI


def discover_components(root: Path) -> list[Path]:
    comp_root = root / "components"
    if not comp_root.is_dir():
        return []
    return sorted(p for p in comp_root.iterdir() if p.is_dir())


def changed_components(root: Path) -> list[Path] | None:
    """Components with uncommitted git changes, or None if no git."""
    try:
        proc = subprocess.run(
            ["git", "-C", str(root), "status", "--porcelain"],
            capture_output=True, text=True, timeout=30,
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    if proc.returncode != 0:
        return None
    names: set[str] = set()
    for line in proc.stdout.splitlines():
        path = line[3:].strip().strip('"')
        if " -> " in path:
            path = path.split(" -> ", 1)[1]
        parts = Path(path).parts
        if len(parts) >= 2 and parts[0] == "components":
            names.add(parts[1])
    return [root / "components" / n for n in sorted(names)
            if (root / "components" / n).is_dir()]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Rattle contract preflight checker (static linter; "
                    "passing means ready to attempt a proved build, "
                    "not proved).")
    parser.add_argument("components", nargs="*",
                        help="component names to check (default: all)")
    parser.add_argument("--root", type=Path,
                        default=Path(__file__).resolve().parents[2],
                        help="repo root containing components/")
    parser.add_argument("--changed", action="store_true",
                        help="only components with uncommitted git changes")
    parser.add_argument("--json", action="store_true",
                        help="machine-readable JSON output")
    parser.add_argument("--warnings-as-errors", action="store_true",
                        help="exit 1 if warnings are found too")
    args = parser.parse_args(argv)

    root = args.root.resolve()
    if args.changed and args.components:
        parser.error("--changed and named components are mutually exclusive")

    if args.changed:
        selected = changed_components(root)
        if selected is None:
            print("preflight: --changed needs a git working tree",
                  file=sys.stderr)
            return 2
        if not selected:
            print("preflight: no changed components; nothing to check.")
            print("Reminder: preflight is a linter, not a proof checker.")
            return 0
    elif args.components:
        selected = []
        for name in args.components:
            candidate = root / "components" / name
            if not candidate.is_dir():
                print(f"preflight: no such component: {name}",
                      file=sys.stderr)
                return 2
            selected.append(candidate)
    else:
        selected = discover_components(root)
        if not selected:
            print(f"preflight: no components/ under {root}",
                  file=sys.stderr)
            return 2

    results = [check_component(root, d) for d in selected]
    errors = sum(1 for r in results for f in r.findings
                 if f.severity == "error")
    warnings = sum(1 for r in results for f in r.findings
                   if f.severity == "warning")
    clauses = sum(r.clauses for r in results)

    if args.json:
        print(json.dumps({
            "components_scanned": len(results),
            "clauses": clauses,
            "errors": errors,
            "warnings": warnings,
            "findings": [asdict(f) for r in results for f in r.findings],
            "note": "preflight is a static linter, not a proof checker; "
                    "passing means ready to attempt a proved build",
        }, indent=2))
    else:
        for r in results:
            if not r.findings:
                continue
            print(f"\n{r.name} ({r.clauses} clauses)")
            for f in r.findings:
                print(f"  {f.path}:{f.line}: {f.severity} "
                      f"[{f.check}] {f.message}")
        clean = sum(1 for r in results if not r.findings)
        print(f"\npreflight: {len(results)} components scanned, "
              f"{clauses} contract clauses, {errors} errors, "
              f"{warnings} warnings, {clean} components clean.")
        if errors:
            print("preflight: FAIL -- fix errors before any proved "
                  "build / server attempt.")
        else:
            print("preflight: PASS -- ready to attempt a proved build. "
                  "This is not a proof; only the AnTT kernel can say "
                  "'proved'.")

    if errors or (args.warnings_as_errors and warnings):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
