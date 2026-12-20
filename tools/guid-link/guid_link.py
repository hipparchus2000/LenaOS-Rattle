#!/usr/bin/env python3
"""GUID traceability hard rule (Jeff, 20 Dec 2026).

Mechanical generation, no hand-checking: deterministic UUIDv5 per
functional area (Rattle component / apps office tool), mirrored as a
comment in Rust <-> Rattle (and office HTML). Index maps
GUID -> requirement -> design -> code -> tests, FS/URS visible as
unimplemented where absent. Checker reports unmatched, duplicated
and drifted GUIDs. Games are excluded by design.

Usage:
  guid_link.py generate [--rattle DIR] [--lenaos DIR] [--apps DIR]
  guid_link.py check    [--rattle DIR] [--lenaos DIR] [--apps DIR]
Defaults assume sibling checkouts under ~/workspace.
"""
import argparse, json, re, sys, uuid
from pathlib import Path

NS = uuid.UUID("6f1a2b3c-4d5e-4f60-8a1b-2c3d4e5f6071")  # fixed, never change
MARK = re.compile(r"LENAOS-LINK:\s*([0-9a-f-]{36})\s+component=(\S+)\s+area=(\S+)")
OFFICE = ["richtext-editor", "sheet", "calc", "slides", "draw", "math", "base"]

def guid(kind, name):
    return str(uuid.uuid5(NS, f"lenaos-link:{kind}:{name}"))

def first_rust_source(readme: Path):
    txt = readme.read_text(errors="ignore")
    prov = readme.parent/"PROVENANCE.md"
    if prov.exists(): txt += prov.read_text(errors="ignore")
    m = re.search(r"((?:kernel|shared)/src/[A-Za-z0-9_./-]+\.rs)", txt)
    return m.group(1) if m else None

def rattle_file(comp: Path):
    for p in [comp/"src/lib.rt", *sorted(comp.glob("*.rattle")), *sorted(comp.glob("src/*.rt"))]:
        if p.exists(): return p
    return None

def insert(path: Path, line: str, html=False):
    text = path.read_text(errors="ignore")
    guid_in_line = MARK.search(line).group(1)
    if any(m.group(1) == guid_in_line for m in MARK.finditer(text)):
        return "present"
    # shared Rust file may carry several area GUIDs; prepend each
    if html:
        path.write_text(f"<!-- {line} -->\n" + text)
    else:
        path.write_text(f"// {line}\n" + text)
    return "inserted"

def collect(rattle, lenaos, apps):
    entries = []
    for comp in sorted((rattle/"components").iterdir()):
        if not comp.is_dir(): continue
        readme = comp/"README.md"
        title = comp.name
        if readme.exists():
            m = re.search(r"^#\s+(.+)", readme.read_text(errors="ignore"), re.M)
            if m: title = m.group(1).strip()
        src = first_rust_source(readme) if readme.exists() else None
        rf = rattle_file(comp)
        tests = comp/"tests/differential.rs"
        if not tests.exists():
            cand = sorted(comp.glob("*test*.rs")); tests = cand[0] if cand else None
        entries.append(dict(
            guid=guid("component", comp.name), component=comp.name, area=comp.name,
            requirement=title, design=f"components/{comp.name}/README.md",
            fs="UNIMPLEMENTED", urs="UNIMPLEMENTED",
            rust=src, rattle=str(rf.relative_to(rattle)) if rf else None,
            tests=str(tests.relative_to(rattle)) if tests else "UNTESTED"))
    for name in OFFICE:
        entries.append(dict(
            guid=guid("office", name), component=name, area=f"office-{name}",
            requirement=f"Office tool: {name}", design="apps README/FEATURE_LISTS",
            fs="UNIMPLEMENTED", urs="UNIMPLEMENTED", rust=None, rattle=None,
            apps=f"apps/apps/{name}.html", tests="UNTESTED"))
    return entries

def generate(rattle, lenaos, apps):
    entries = collect(rattle, lenaos, apps); stats = {}
    for e in entries:
        line = f"LENAOS-LINK: {e['guid']} component={e['component']} area={e['area']}"
        if e.get("rattle"):
            stats[insert(rattle/e["rattle"], line)] = stats.get("x",0)+1
        if e.get("rust") and (lenaos/e["rust"]).exists():
            insert(lenaos/e["rust"], line)
        if e.get("apps") and (apps/e["apps"]).exists():
            insert(apps/e["apps"], line, html=True)
    (rattle/"docs/GUID-INDEX.json").write_text(json.dumps(entries, indent=1)+"\n")
    rows = ["# GUID index — requirement → design → code → tests", "",
      "Hard rule (Jeff, 20 Dec 2026): every functional area in LenaOS,",
      "LenaOS-Rattle and apps office tools carries a stable GUID comment,",
      "mirrored Rust ↔ Rattle. Games excluded. Generated mechanically by",
      "`tools/guid-link/guid_link.py generate`; check with `... check`.",
      "FS/URS columns show UNIMPLEMENTED where no document exists yet —",
      "unimplemented/untested is visible, never hidden.", "",
      "| GUID | Component | Requirement | Design | Rust | Rattle/Apps | Tests | FS | URS |",
      "|---|---|---|---|---|---|---|---|---|"]
    for e in entries:
        code2 = e.get("rattle") or e.get("apps") or "—"
        rows.append(f"| `{e['guid']}` | {e['component']} | {e['requirement']} | {e['design']} | {e.get('rust') or '—'} | {code2} | {e['tests']} | {e['fs']} | {e['urs']} |")
    (rattle/"docs/GUID-INDEX.md").write_text("\n".join(rows)+"\n")
    print(f"entries={len(entries)} index=docs/GUID-INDEX.md/json")
    return entries

def scan(root, suffixes):
    found = {}
    for p in root.rglob("*"):
        if p.suffix in suffixes and p.is_file():
            for m in MARK.finditer(p.read_text(errors="ignore")):
                found.setdefault(m.group(1), []).append((str(p.relative_to(root)), m.group(2)))
    return found

def check(rattle, lenaos, apps):
    entries = json.loads((rattle/"docs/GUID-INDEX.json").read_text())
    index = {e["guid"]: e for e in entries}
    problems = []
    if len(index) != len(entries): problems.append("duplicate GUID in index")
    sides = {"rattle": scan(rattle/"components", {".rt", ".rattle"}),
             "lenaos": scan(lenaos, {".rs"}),
             "apps": scan(apps/"apps/apps", {".html"})}
    for side, found in sides.items():
        for g, hits in found.items():
            if g not in index: problems.append(f"unmatched {side} {g} {hits}")
            for path, comp in hits:
                if g in index and comp != index[g]["component"]:
                    problems.append(f"drift {side} {path} component={comp} index={index[g]['component']}")
            # duplicate within same side+file set beyond one Rust file shared by slices is allowed only in lenaos
            if side != "lenaos" and len(hits) > 1:
                problems.append(f"duplicate {side} {g} {hits}")
    for e in entries:
        if e.get("rattle") and e["guid"] not in sides["rattle"]:
            problems.append(f"missing rattle marker {e['component']}")
        if e.get("rust") and e["guid"] not in sides["lenaos"]:
            problems.append(f"missing rust marker {e['component']} {e['rust']}")
        if e.get("apps") and e["guid"] not in sides["apps"]:
            problems.append(f"missing apps marker {e['component']}")
    print(f"index={len(entries)} rattle={len(sides['rattle'])} lenaos={len(sides['lenaos'])} apps={len(sides['apps'])} problems={len(problems)}")
    for p in problems: print(" ", p)
    return 1 if problems else 0

if __name__ == "__main__":
    ap = argparse.ArgumentParser(); ap.add_argument("cmd", choices=["generate", "check"])
    home = Path.home()/"workspace"
    ap.add_argument("--rattle", default=str(home/"lenaos-rattle"))
    ap.add_argument("--lenaos", default=str(home/"lenaos-bugfix"))
    ap.add_argument("--apps", default=str(home/"your_files/github-apps"))
    a = ap.parse_args()
    r, l, apx = Path(a.rattle), Path(a.lenaos), Path(a.apps)
    if a.cmd == "generate": generate(r, l, apx)
    else: sys.exit(check(r, l, apx))
