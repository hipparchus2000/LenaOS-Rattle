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

It also runs cheap bug-class lint warnings over the .rt bodies
(Jeff, 21 Dec 2026): overflow-prone arithmetic shapes, NaN/inf
traps, parser-index/alloc shapes, missing validation gates,
termination/progress shapes, credential exposure, and syntactic
tautological/contradictory clauses. These are warnings, not
errors: they never fail the gate unless --warnings-as-errors is
given, and a site verified safe by hand can be annotated with a
`// preflight: allow <check-id>` comment on its line or the line
above. --contract-only skips the bug-class warnings entirely.
See README.md for the check table and, honestly, what static
lint cannot see (guard dominance, dataflow, real termination).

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


# ---------------------------------------------------------------- bug-class lint
#
# Cheap static warnings for bug classes that proving/differential
# testing kept finding in rounds 9-29 (overflow at boundaries, NaN
# passing a reject-if-bad gate, parser panics on lying lengths,
# default credentials, exposed hashes, non-progress loops, vacuous
# clauses). Every check is a shape match on masked source with
# guard suppression: if the enclosing function segment already
# contains the obvious guard (a length comparison, a %/.min()
# definition, is_finite/is_nan, a MAX cap, an is_empty check), the
# site is not flagged. That keeps the warning list short enough to
# read; the price is false negatives, which is the right trade for
# a lint that must not flood. A warning means "verify this site",
# never "this is a bug". Sites verified by hand can carry
# `// preflight: allow <check-id>` on the line or the line above.

_FN_RE = re.compile(
    r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?"
    r"(?:async[ \t]+|unsafe[ \t]+|const[ \t]+)*"
    r"fn[ \t]+([A-Za-z_][A-Za-z0-9_]*)"
)


@dataclass
class FnSegment:
    name: str
    start: int          # start of the fn declaration line
    name_end: int       # just past the fn name (self-calls search from here)
    end: int            # start of the next fn, or EOF


def fn_segments(masked: str) -> list[FnSegment]:
    starts = [(m.start(), m.group(1), m.end(1))
              for m in _FN_RE.finditer(masked)]
    return [
        FnSegment(name, start, name_end,
                  starts[i + 1][0] if i + 1 < len(starts) else len(masked))
        for i, (start, name, name_end) in enumerate(starts)
    ]


def _segment_at(segments: list[FnSegment], pos: int) -> FnSegment | None:
    lo, hi = 0, len(segments) - 1
    found = None
    while lo <= hi:
        mid = (lo + hi) // 2
        if segments[mid].start <= pos:
            found = segments[mid]
            lo = mid + 1
        else:
            hi = mid - 1
    return found


def _balanced(masked: str, open_pos: int) -> int | None:
    """Position just past the bracket matching masked[open_pos]."""
    pairs = {"(": ")", "[": "]", "{": "}"}
    opener = masked[open_pos]
    closer = pairs[opener]
    depth = 0
    for k in range(open_pos, len(masked)):
        if masked[k] == opener:
            depth += 1
        elif masked[k] == closer:
            depth -= 1
            if depth == 0:
                return k + 1
    return None


def _top_split(arg: str) -> list[str]:
    parts, depth, cur = [], 0, []
    for ch in arg:
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        if ch == "," and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    parts.append("".join(cur))
    return parts


_WEAK_CREDENTIALS = {
    "admin", "user", "password", "root", "guest", "test",
    "letmein", "changeme", "123456", "12345678", "default",
}

_RECURSIVE_NAME_RE = re.compile(
    r"parse|render|layout|eval|walk|visit|traverse|decode|encode|"
    r"format|print|expand|resolve|collect|flatten|serialize|"
    r"deserialize|measure|paint|draw"
)


def bug_warnings(masked: str, raw: str,
                 strings: list[tuple[int, int]], add) -> None:
    """add(pos, check_id, message) records one warning."""
    segments = fn_segments(masked)
    raw_lines = raw.split("\n")
    starts = line_starts(masked)

    def allowed(pos: int, check: str) -> bool:
        line = line_of(starts, pos)
        for ln in (line, line - 1):
            if 1 <= ln <= len(raw_lines):
                text = raw_lines[ln - 1]
                if "preflight: allow" in text and (
                        check in text
                        or text.rstrip().endswith("preflight: allow")):
                    return True
        return False

    def warn(pos: int, check: str, msg: str) -> None:
        if not allowed(pos, check):
            add(pos, check, msg)

    def ctx(pos: int, limit: int = 4000) -> str:
        seg = _segment_at(segments, pos)
        lo = seg.start if seg else 0
        return masked[max(lo, pos - limit):pos]

    def seg_key(pos: int) -> int:
        seg = _segment_at(segments, pos)
        return seg.start if seg else -1

    # --- NaN / inf -------------------------------------------------
    for m in re.finditer(
            r"partial_cmp\s*\([^;]{0,120}?\)\s*\.\s*unwrap\s*\(\s*\)",
            masked):
        warn(m.start(), "partial-cmp-unwrap",
             "partial_cmp().unwrap() panics on NaN; use unwrap_or("
             "Ordering::Equal) or total_cmp, or prove finiteness first")

    for m in re.finditer(
            r"(?:==|!=)\s*(?:f32|f64)::NAN\b|(?:f32|f64)::NAN\s*(?:==|!=)",
            masked):
        warn(m.start(), "float-nan-eq",
             "comparison against NAN is always false (==) / true (!=); "
             "use is_nan()")

    # Reject-if-bad range gate: `if v < lo || v > hi { return Err }`
    # passes NaN (both comparisons false) -- the facepin liveness
    # bug shape. The safe form is `if !(v >= lo && v <= hi)`.
    for m in re.finditer(r"\bif\s+([^\{;]{0,160}?)\{", masked):
        cond = m.group(1)
        if "is_nan" in cond or "is_finite" in cond:
            continue
        if cond.strip().startswith("!("):
            continue
        has_lt = re.search(r"<(?!=)", cond)
        has_gt = re.search(r">(?!=)", cond)
        floaty = re.search(r"\d+\.\d+", cond) or re.search(
            r"\b\w*(?:score|confidence|similarity|ratio|prob\w*)\b",
            cond)
        if not floaty:
            continue
        body = masked[m.end():m.end() + 240]
        rejects = re.search(
            r"\breturn\s+(?:Err|None|false)\b|::Deny\b|\breturn\s*\(",
            body)
        if "||" in cond and has_lt and has_gt and rejects:
            pass
        elif (has_lt or has_gt) and re.search(
                r"\b\w*(?:score|confidence|similarity)\w*\b", cond) \
                and rejects:
            pass
        else:
            continue
        before = ctx(m.start(), 2000)
        if "is_nan" in before or "is_finite" in before:
            continue
        warn(m.start(), "nan-unsafe-reject",
             "reject-if-bad float comparison passes NaN (all "
             "comparisons false); use !(v >= lo && v <= hi) or an "
             "is_finite() gate before this check")

    clamp_seen: set[int] = set()
    for m in re.finditer(r"\.clamp\s*\(", masked):
        end = _balanced(masked, m.end() - 1)
        if end is None:
            continue
        args = _top_split(masked[m.end():end - 1])
        if len(args) != 2:
            continue
        if all(re.fullmatch(r"[\s\-0-9_.]+(?:f32|f64|usize|u32|i32)?",
                            a) for a in args):
            continue  # literal bounds
        if not any(re.search(r"[A-Za-z_]", a) for a in args):
            continue
        # Integer clamp sites are usually ordered by construction;
        # flag only float-evidence bounds (decimal, min/max/floor/
        # ceil names, or indexed CSS-style args), where NaN and
        # inverted bounds arrive from parsed input.
        joined = " ".join(args)
        if not (re.search(r"\d+\.\d+", joined)
                or "args[" in masked[max(0, m.start() - 40):m.start()]):
            continue
        if seg_key(m.start()) in clamp_seen:
            continue
        clamp_seen.add(seg_key(m.start()))
        warn(m.start(), "clamp-unchecked-bounds",
             "clamp() with variable bounds panics if min > max "
             "(and on NaN float bounds); verify the bounds are "
             "ordered and finite at this site")

    # --- overflow shapes -------------------------------------------
    for m in re.finditer(r"\.drain\s*\(\s*\.\.", masked):
        end = _balanced(masked, masked.find("(", m.start()))
        if end is None:
            continue
        arg = masked[m.end():end - 1]
        if not re.search(r"[A-Za-z0-9_\)\]]\s*[+\-*]\s*[A-Za-z0-9_(]",
                         arg):
            continue
        if "saturating" in arg or ".min(" in arg or "checked" in arg:
            continue
        norm = re.sub(r"\s+", "", arg)
        before = re.sub(r"\s+", "", ctx(m.start(), 1500))
        if ("<" + norm) in before or ("<=" + norm) in before \
                or (norm + "<=") in before or (">=" + norm) in before:
            continue  # `if buf.len() < 4 + len { break }` guard
        if re.match(r"[\w.]+\.len\(\)-\d+$", norm) \
                and ".len()>" in before:
            continue  # `if buf.len() > 8192 { drain(..len-4096) }`
        warn(m.start(), "drain-arith",
             f"drain(..{arg.strip()}) panics if the arithmetic "
             f"exceeds the buffer length (lying length field?); "
             f"guard with a length check or .min(len) first")

    seen: set[tuple[int, str]] = set()
    for m in re.finditer(
            r"([A-Za-z_][\w.]*)\.len\(\)\s*-\s*"
            r"([A-Za-z_][\w.]*?\.len\(\)|[A-Za-z_][\w.]*)", masked):
        expr = re.sub(r"\s+", "", m.group(0))
        key = (seg_key(m.start()), expr)
        if key in seen:
            continue
        seen.add(key)
        sub = m.group(2)
        sub = sub[:-6] if sub.endswith(".len()") else sub
        sub = sub.split(".")[-1]
        before = ctx(m.start())
        if sub and re.search(
                rf"\b{re.escape(sub)}\s*(?:<=|<|>=|>)", before[-1500:]):
            continue
        if sub and re.search(
                rf"(?:<|<=)\s*(?:[\w.]*\.)?{re.escape(sub)}\b",
                before[-400:]):
            continue  # `if stack.len() < n { return Err }` guard
        if sub and re.search(
                rf"\blet\s+(?:mut\s+)?{re.escape(sub)}\b[^;]*"
                rf"(?:%|\.min\()", before):
            continue  # offset = x % bpc, or clamped with .min(len)
        if ".min(" in before[-300:] and "len()" in before[-300:]:
            continue
        if sub and (f"{sub} +=" in before or f"{sub}=" in before
                    and "while" in before[-1500:]):
            continue  # loop counter bounded by the loop condition
        if m.group(2).endswith(".len()") and any(
                t in before for t in
                ("strip_prefix", "strip_suffix", ".trim", "starts_with",
                 "ends_with", ".split")):
            continue  # subtrahend is a derived substring/suffix
        warn(m.start(), "len-sub-underflow",
             f"{m.group(0).strip()} underflows (panic/wrap) if the "
             f"subtrahend exceeds the length; guard it, clamp with "
             f".min(), or use saturating_sub")

    for m in re.finditer(
            r"\b(?:1|1024)(?:u8|u16|u32|u64|usize)?\s*<<\s*"
            r"([A-Za-z_][\w.]*)", masked):
        tail = m.group(1).split(".")[-1]
        if not re.search(r"shift|log", tail):
            continue
        before = ctx(m.start(), 2000)
        if re.search(rf"\b{re.escape(tail)}\s*(?:<=|<|>=|>)", before) \
                or re.search(rf"\b{re.escape(tail)}\.min\(", before):
            continue
        warn(m.start(), "shift-from-parsed",
             f"shift by {m.group(1)} with no range check in this "
             f"function; a parsed shift >= the type width panics "
             f"(or wraps) -- validate the field first")

    alloc_seen: set[tuple[int, str]] = set()

    def alloc_arg(pos: int, arg: str, kind: str) -> None:
        arg = arg.strip()
        if "*" not in arg:
            return
        if any(t in arg for t in
               ("checked_", "saturating_", ".min(", "MAX")):
            return
        factors = [f.strip() for f in arg.split("*")]
        ident_factors = [f for f in factors
                         if re.search(r"[A-Za-z_]", f)
                         and not re.fullmatch(
                             r"[\d_]+(?:usize|u32|u64|f32|f64)?", f)]
        if len(ident_factors) < 2:
            return
        # Dimension-shaped multiplications only (width*height and
        # kin, or field-access factors like info.width): generic
        # a*b allocations are mostly bounded by construction.
        if not re.search(
                r"width|height|\b(?:w|h|dw|dh|sw|sh|nw|nh|rows|cols|"
                r"stride)\b|\w+\.(?:width|height|w|h)\b", arg):
            return
        before = ctx(pos, 2000)
        if re.search(r"(?:width|height)\s*(?:>|>=)", before) \
                or "MAX" in before:
            return
        key = (seg_key(pos), re.sub(r"\s+", "", arg))
        if key in alloc_seen:
            return
        alloc_seen.add(key)
        warn(pos, "alloc-mul-unchecked",
             f"{kind} size `{arg}` multiplies two variables with "
             f"no checked_mul/cap; dimension fields from a parser "
             f"can overflow the allocation size or force a huge "
             f"allocation -- cap the dimensions first")

    for m in re.finditer(
            r"\b(?:with_capacity|reserve|resize)\s*\(", masked):
        end = _balanced(masked, m.end() - 1)
        if end is not None:
            alloc_arg(m.start(),
                      _top_split(masked[m.end():end - 1])[0],
                      "allocation")
    for m in re.finditer(r"\bvec!\s*\[", masked):
        end = _balanced(masked, m.end() - 1)
        if end is None:
            continue
        inner = masked[m.end():end - 1]
        if ";" in inner:
            alloc_arg(m.start(), inner.rsplit(";", 1)[1], "vec!")

    for m in re.finditer(
            r"\bwith_capacity\s*\(\s*(len|count|size|total|entries|n)"
            r"(?:\s+as\s+usize)?\s*\)", masked):
        before = ctx(m.start(), 2000)
        if "MAX" in before or ".min(" in before or "clamp" in before \
                or re.search(rf"\b{m.group(1)}\s*(?:>|>=)", before):
            continue
        warn(m.start(), "uncapped-alloc",
             f"with_capacity({m.group(1)}) with no cap in this "
             f"function; a lying count/length field forces a huge "
             f"allocation before any data is read -- cap it first")

    cast_seen: set[tuple[int, str]] = set()
    for m in re.finditer(
            r"(\.len\(\)|\b(?:len|size|count|total)\b)\s+as\s+(u8)\b",
            masked):
        key = (seg_key(m.start()), m.group(1) + m.group(2))
        if key in cast_seen:
            continue
        cast_seen.add(key)
        before = ctx(m.start(), 2000)
        if re.search(r">\s*(?:255|65535)\b", before) or "MAX" in before \
                or ".min(" in before:
            continue
        warn(m.start(), "len-cast-narrow",
             f"length cast to {m.group(2)} truncates silently past "
             f"the type maximum (protocol length fields are the "
             f"usual victim); check the bound before casting")

    for m in re.finditer(
            r"\b(next_[A-Za-z0-9_]*?(?:id|cid))\s*\+=\s*1\b", masked):
        warn(m.start(), "counter-overflow",
             f"{m.group(1)} += 1 panics/wraps at the type maximum "
             f"(a loaded id near MAX reaches it); use "
             f"saturating_add or skip taken ids")

    # --- parser shapes ---------------------------------------------
    parts_seen: set[tuple[int, str]] = set()
    for m in re.finditer(
            r"\b(parts|fields|segments|tokens)\[(\d+)\]", masked):
        key = (seg_key(m.start()), m.group(1))
        if key in parts_seen:
            continue
        parts_seen.add(key)
        before = ctx(m.start())
        var = m.group(1)
        if re.search(rf"\b{var}\.len\(\)\s*(?:==|!=|>=|>|<|<=)",
                     before) or f"{var}.is_empty()" in before \
                or f"{var}.get(" in before:
            continue
        warn(m.start(), "parts-index-unguarded",
             f"{var}[{m.group(2)}] indexed with no length check on "
             f"{var} in this function; malformed input with fewer "
             f"fields panics -- check len() or use .get()")

    for m in re.finditer(r"\bfrom_utf8_unchecked\b", masked):
        warn(m.start(), "unchecked-utf8",
             "from_utf8_unchecked on possibly-untrusted bytes is "
             "undefined behaviour if invalid; validate first")

    for seg in segments:
        if not re.match(r"(?:parse|decode|from_bytes|from_str|"
                        r"deserialize)", seg.name):
            continue
        head = masked[seg.start:seg.start + 700]
        if not head.lstrip().startswith("pub"):
            continue  # internal helpers inherit caller validation
        if "&[u8]" not in head and "&str" not in head:
            continue
        if re.search(r"\(\s*_\w+\s*:", head):
            continue  # stub ignoring its input
        if re.search(r"&\[u8;\s*\d+\]", head):
            continue  # fixed-size record, length is in the type
        body = masked[seg.start:min(seg.end, seg.start + 30000)]
        if any(t in body for t in
               (".len()", "is_empty", "MAX", "Err(", "is_finite",
                "validate", "check_", ".get(", ".first(", ".split",
                ".chars(", ".bytes(", "starts_with", "strip_prefix",
                ".parse(", ".iter(", ".windows(", ".chunks(")):
            continue
        if not re.search(r"\[[A-Za-z_][\w.]*\]|\.unwrap\(\)", body):
            continue  # no risky indexing/unwrap: delegation
        warn(seg.start, "missing-validation-gate",
             f"{seg.name} takes raw input but its body shows no "
             f"length/emptiness/cap check and no error path; "
             f"verify malformed input cannot panic or be trusted")

    # --- termination / progress ------------------------------------
    for m in re.finditer(r"\b(?:loop|while\s+true)\s*\{", masked):
        end = _balanced(masked, m.end() - 1)
        if end is None:
            continue
        body = masked[m.end():end]
        if re.search(r"\b(?:break|return)\b", body):
            continue
        warn(m.start(), "loop-no-exit",
             "loop body contains no break/return; if this is a "
             "server/event loop say so with preflight: allow, "
             "otherwise it cannot terminate")

    for m in re.finditer(
            r"\bwhile\s+([A-Za-z_][\w.]*)\s*(?:<|<=|>|>=|!=)\s*"
            r"[^\{;]{1,80}?\{", masked):
        end = _balanced(masked, m.end() - 1)
        if end is None:
            continue
        body = masked[m.end():end]
        var = m.group(1).split(".")[-1]
        if re.search(rf"\b{re.escape(var)}\s*"
                     rf"(?:\+=|-=|\*=|/=|<<=|>>=|%=|\|=|&=|=(?!=))",
                     body):
            continue
        if re.search(r"\b(?:advance|next|consume|bump|skip|eat|pop|"
                     r"drain|remove|read|break|return)\b", body):
            continue
        warn(m.start(), "while-no-progress",
             f"while loop on {m.group(1)} never assigns {var} and "
             f"shows no advance/consume/break; a parser state that "
             f"fails to progress hangs here")

    for seg in segments:
        if not _RECURSIVE_NAME_RE.search(seg.name):
            continue
        if not re.search(r"(?:parse|decode|deserialize|expand)",
                         seg.name):
            continue  # tree walks are bounded by the parser's depth
        body = masked[seg.name_end:min(seg.end, seg.start + 60000)]
        if not re.search(
                rf"(?<![\w.])(?:self\.|Self::)?{re.escape(seg.name)}"
                rf"\s*\(", body):
            continue
        if re.search(r"\b(?:depth|fuel|budget|max_depth|level|"
                     r"remaining|nesting)\b",
                     masked[seg.start:min(seg.end,
                                          seg.start + 60000)]):
            continue
        warn(seg.start, "recursion-no-depth",
             f"{seg.name} calls itself with no depth/fuel/level "
             f"parameter or check; deeply nested input recurses "
             f"until the stack goes -- cap the depth")

    # --- credentials ------------------------------------------------
    contents: list[tuple[int, int, str]] = []
    for s, e in strings:
        lit = raw[s:e]
        if len(lit) >= 2 and lit[0] == '"' and lit[-1] == '"':
            contents.append((s, e, lit[1:-1]))
    for (s1, e1, c1), (s2, e2, c2) in zip(contents, contents[1:]):
        if c1 == c2 and c1 in _WEAK_CREDENTIALS \
                and re.fullmatch(r"[\s,]*", raw[e1:s2]) \
                and re.search(r"user|password|create|login|auth|"
                              r"account|setup",
                              masked[max(0, s1 - 300):s1]):
            warn(s1, "default-credential",
                 f"adjacent identical weak literals \"{c1}\", "
                 f"\"{c2}\" look like a default username/password "
                 f"pair; first boot must ask, not ship known "
                 f"credentials")
    for s, e, c in contents:
        if len(c) < 3 or c.lower() in ("none", "null"):
            continue
        before = masked[max(0, s - 80):s]
        if re.search(r"\b(?:password|passwd|pin)\w*\s*[:=]\s*$",
                     before):
            warn(s, "default-credential",
                 "password/pin assigned a string literal in code; "
                 "hard-coded credentials ship to every install")

    for m in re.finditer(
            r"\bstruct\s+([A-Z][A-Za-z0-9_]*)\s*\{([^}]*)\}", masked):
        field = re.search(
            r"\bpub\s+(password_hash|passwd_hash|pin_hash|"
            r"credential_hash|secret_hash|password|credential)\b",
            m.group(2))
        if not field:
            continue
        accessors = re.findall(
            r"\bpub\s+fn\s+([A-Za-z_][\w]*)\s*\([^)]*\)[^\{;]*->"
            r"[^\{;]*\b" + re.escape(m.group(1)) + r"\b", masked)
        where = (f" handed out by pub {', '.join(accessors[:4])}"
                 if accessors else "")
        warn(m.start(2) + field.start(), "hash-exposure",
             f"pub {field.group(1)} on {m.group(1)}{where}; "
             f"password hashes must never leave the auth check -- "
             f"make the field private and return a hash-free view")

    for seg in segments:
        if not re.search(r"hash.*password|password.*hash", seg.name):
            continue
        if re.search(r"legacy|verify|pbkdf", seg.name):
            continue
        body = masked[seg.start:min(seg.end, seg.start + 20000)]
        if re.search(r"\b(?:sha256|sha1|md5)\b", body) and not any(
                t in body for t in
                ("pbkdf", "argon", "scrypt", "bcrypt", "iterations",
                 "salt")):
            warn(seg.start, "weak-password-hash",
                 f"{seg.name} is a single fast hash with no salt/"
                 f"iterations visible; use a slow salted KDF "
                 f"(PBKDF2/argon2) for stored passwords")


# ---------------------------------------------------------------- checking

_SPECS_REF_RE = re.compile(r"(?<![\w.])specs\.([A-Za-z_][A-Za-z0-9_]*)")
_BARE_VARIANT_RE = re.compile(
    r"(?<![\w.])([A-Z][A-Za-z0-9_]*)\.([A-Z][A-Za-z0-9_]*)"
)
_TYPES_REF_RE = re.compile(
    r"(?<![\w.])types\.([A-Z][A-Za-z0-9_]*)(?:\.([A-Z][A-Za-z0-9_]*))?"
)


def check_component(root: Path, component_dir: Path,
                    bug_lint: bool = True) -> ComponentResult:
    name = component_dir.name
    result = ComponentResult(name=name)
    rt_files = sorted(component_dir.rglob("*.rt"))
    result.files = len(rt_files)

    masked_by_file: dict[Path, tuple[str, list[tuple[int, int]]]] = {}
    raw_by_file: dict[Path, str] = {}
    for path in rt_files:
        text = path.read_text(encoding="utf-8", errors="replace")
        raw_by_file[path] = text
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

            if bug_lint:
                stripped = body.strip()
                kw = clause.keyword
                if stripped == "true":
                    add(path, kw_line, "warning", "tautological-clause",
                        f"{kw} {{ true }} constrains nothing; a "
                        f"vacuous clause proves nothing about the "
                        f"function -- state the real property")
                elif stripped == "false" and kw == "ensures":
                    add(path, kw_line, "warning",
                        "contradictory-clause",
                        "ensures { false } can never hold; the "
                        "clause is false as stated")
                elif re.search(r"(?:^|\u2227|\u00d7|\()\s*false\s*"
                               r"(?:\u2192|->)", stripped) \
                        and kw == "ensures":
                    add(path, kw_line, "warning", "tautological-clause",
                        "ensures with a false antecedent is vacuous; "
                        "it constrains nothing")
                else:
                    taut = re.search(
                        r"\b(result|[A-Za-z_][\w.]*)\s*\u2261\s*\1\b",
                        body)
                    if taut and len(stripped) <= len(taut.group(0)) + 4:
                        add(path, kw_line, "warning",
                            "tautological-clause",
                            f"{kw} clause is just "
                            f"{taut.group(0).strip()}; it constrains "
                            f"nothing -- state the real property")
                if kw == "requires" and "\u2228" not in body:
                    eqs: dict[str, str] = {}
                    for em in re.finditer(
                            r"\b([A-Za-z_][\w.]*)\s*\u2261\s*"
                            r"(-?\d+)\b", body):
                        prev = eqs.setdefault(em.group(1),
                                              em.group(2))
                        if prev != em.group(2):
                            add(path, kw_line, "warning",
                                "contradictory-clause",
                                f"requires pins {em.group(1)} to "
                                f"both {prev} and {em.group(2)}; "
                                f"no call can satisfy it, so every "
                                f"ensures is vacuous")
                            break
                    if re.search(r"\blength\s+[^\s]+\s*<\s*0\b",
                                 body):
                        add(path, kw_line, "warning",
                            "contradictory-clause",
                            "requires length ... < 0 is impossible "
                            "for a Nat length; no call can satisfy "
                            "it, so every ensures is vacuous")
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

    if bug_lint:
        for path in rt_files:
            masked, strings = masked_by_file[path]
            starts = line_starts(masked)

            def add_bug(pos: int, check: str, msg: str,
                        _path: Path = path,
                        _starts: list[int] = starts) -> None:
                add(_path, line_of(_starts, pos), "warning", check, msg)

            bug_warnings(masked, raw_by_file[path], strings, add_bug)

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
    parser.add_argument("--contract-only", action="store_true",
                        help="skip bug-class lint warnings; check "
                             "contract clauses only")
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

    results = [check_component(root, d,
                               bug_lint=not args.contract_only)
               for d in selected]
    errors = sum(1 for r in results for f in r.findings
                 if f.severity == "error")
    warnings = sum(1 for r in results for f in r.findings
                   if f.severity == "warning")
    clauses = sum(r.clauses for r in results)
    by_check: dict[str, int] = {}
    for r in results:
        for f in r.findings:
            by_check[f.check] = by_check.get(f.check, 0) + 1

    if args.json:
        print(json.dumps({
            "components_scanned": len(results),
            "clauses": clauses,
            "errors": errors,
            "warnings": warnings,
            "findings_by_check": dict(sorted(by_check.items())),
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
        if by_check:
            print("preflight: findings by check: " + ", ".join(
                f"{k}={v}" for k, v in sorted(by_check.items())))
            print("preflight: warnings are lint, not proof and "
                  "not failures; PASS/FAIL is decided by errors "
                  "only (unless --warnings-as-errors).")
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
