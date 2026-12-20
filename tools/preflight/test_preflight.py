#!/usr/bin/env python3
"""Fixture tests for preflight.py.

Each test reproduces one failure class from the 19 Dec 2026 proved
build attempts (artefacts/RESULTS.md + compiler logs), plus a clean
component that must pass. Run: python3 -m unittest test_preflight
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import preflight  # noqa: E402


def make_component(root: Path, name: str, lib_rt: str,
                   specs: str | None = None) -> Path:
    comp = root / "components" / name
    (comp / "src").mkdir(parents=True)
    (comp / "src" / "lib.rt").write_text(lib_rt, encoding="utf-8")
    if specs is not None:
        (comp / "specs").mkdir()
        (comp / "specs" / "Lib.antt").write_text(specs, encoding="utf-8")
    return comp


def checks(result) -> list[tuple[str, str]]:
    return [(f.severity, f.check) for f in result.findings]


class PreflightTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def run_comp(self, name, lib_rt, specs=None):
        comp = make_component(self.root, name, lib_rt, specs)
        return preflight.check_component(self.root, comp)

    # --- 19 Dec failure classes -------------------------------------

    def test_no_braces_fat_style(self):
        # fat-read-path: "requires off + 2 <= b.len()" -> expected `{`
        r = self.run_comp("fatlike", """\
pub fn rd(b: &[u8], off: usize) -> u16
    requires off + 2 <= b.len()
{
    0
}
""")
        self.assertEqual(checks(r), [("error", "no-braces")])
        self.assertEqual(r.findings[0].line, 2)

    def test_multiline_text_must_start_below_brace_tlsf_style(self):
        # tlsf: "ensures { specs.ValidHeap self.new" + continuation
        r = self.run_comp("tlsflike", """\
pub fn f(&self) -> bool
        ensures { specs.ValidHeap self.new
            \\u00d7 result \\u2261 true }
{
    true
}
""", specs="abbrev pub ValidHeap : Nat -> Type 0\n")
        self.assertIn(("error", "antt-multiline-start"), checks(r))

    def test_multiline_text_below_brace_is_clean(self):
        r = self.run_comp("tlsffixed", """\
pub fn f(&self) -> bool
        ensures {
            specs.ValidHeap self.new
            \\u00d7 result \\u2261 true
        }
{
    true
}
""", specs="abbrev pub ValidHeap : Nat -> Type 0\n")
        self.assertEqual(r.findings, [])

    def test_specs_undefined_a11y_style(self):
        # a11y: specs.is_ok with no such definition in specs module
        r = self.run_comp("a11ylike", """\
pub fn f(&mut self) -> Result<(), &'static str>
        ensures { specs.is_ok result -> result \\u2261 result }
{
    Ok(())
}
""", specs="abbrev pub something_else : Nat -> Type 0\n")
        self.assertEqual(checks(r), [("error", "specs-undefined")])

    def test_specs_undefined_no_specs_dir_at_all(self):
        # tlsf as first attempted: specs.* with no specs/Lib.antt
        r = self.run_comp("nospecs", """\
pub fn f(&self) -> bool
        requires { specs.ValidHeap self.now }
{
    true
}
""")
        self.assertEqual(checks(r), [("error", "specs-undefined")])
        self.assertIn("no specs", r.findings[0].message)

    def test_specs_defined_pub_is_clean(self):
        r = self.run_comp("specsok", """\
pub fn f(&mut self) -> Result<(), &'static str>
        ensures { specs.is_ok result -> result \\u2261 result }
{
    Ok(())
}
""", specs="abbrev pub is_ok {A B : Type 0} : Result A B -> Type 0\n")
        self.assertEqual(r.findings, [])

    def test_specs_defined_without_pub_warns(self):
        r = self.run_comp("specspriv", """\
pub fn f(&self) -> bool
        requires { specs.ValidHeap self.now }
{
    true
}
""", specs="abbrev ValidHeap : Nat -> Type 0\n")
        self.assertEqual(checks(r), [("warning", "specs-not-pub")])

    def test_string_literal_locale_style(self):
        # locale: ensures { ... result = "zero" } needs native String
        r = self.run_comp("localelike", """\
pub fn cat(n: u32) -> &'static str
        ensures { n \\u2261 0 -> result \\u2261 "zero" }
{
    "zero"
}
""")
        self.assertEqual(checks(r), [("error", "string-literal")])

    def test_bare_type_variant_unknown_type(self):
        # a11y: ListenMode.PushToTalk, type not in scope
        r = self.run_comp("barevariant", """\
pub fn from_u32(v: u32) -> u32
        ensures { v \\u2261 1 -> result \\u2261 ListenMode.PushToTalk }
{
    v
}
""")
        self.assertEqual(checks(r), [("error", "type-not-in-scope")])

    def test_bare_type_variant_defined_type_warns(self):
        # ListenMode was defined locally and still rejected bare.
        r = self.run_comp("baredefined", """\
pub enum ListenMode { Off, PushToTalk }
pub fn from_u32(v: u32) -> ListenMode
        ensures { v \\u2261 1 -> result \\u2261 ListenMode.PushToTalk }
{
    ListenMode::PushToTalk
}
""")
        self.assertEqual(checks(r), [("warning", "bare-type-variant")])

    def test_types_prefixed_variant_is_clean(self):
        r = self.run_comp("typesok", """\
pub enum ListenMode { Off, PushToTalk }
pub fn from_u32(v: u32) -> ListenMode
        ensures { v \\u2261 1 -> result \\u2261 types.ListenMode.PushToTalk }
{
    ListenMode::PushToTalk
}
""")
        self.assertEqual(r.findings, [])

    def test_unbalanced_braces(self):
        r = self.run_comp("unbalanced", """\
pub fn f(x: u32) -> u32
        requires { x \\u2261 { y
{
    x
}
""")
        self.assertIn(("error", "unbalanced-braces"), checks(r))

    # --- clean component & false-positive guards --------------------

    def test_clean_component_passes(self):
        r = self.run_comp("clean", """\
//! requires/ensures in a comment must not be seen as clauses.
//! `ensures { specs.nope result }` in prose is not a clause.
pub enum Mode { Off, On }

pub fn at(b: &[u8], off: usize) -> u16
    requires { off + 2 \\u2264 length b.now }
    ensures { specs.is_ok result -> result \\u2261 result }
{
    let s = "requires { specs.fake } \\"zero\\"";
    let c = '}';
    b[off] as u16
}

pub fn g(v: u32) -> Mode
        ensures {
            (m : types.Mode) -> result \\u2261 m
            \\u00d7 v \\u2264 3
        }
{
    Mode::On
}
""", specs="abbrev pub is_ok {A B : Type 0} : Result A B -> Type 0\n")
        self.assertEqual(r.findings, [])
        self.assertEqual(r.clauses, 3)

    def test_nested_braces_in_clause(self):
        r = self.run_comp("nested", """\
pub fn f(x: u32) -> u32
        ensures { (v : { w : Nat, w \\u2264 3 }) -> result \\u2261 x }
{
    x
}
""")
        self.assertEqual(r.findings, [])
        self.assertEqual(r.clauses, 1)

    def test_specs_ref_in_body_not_flagged(self):
        # layout-style: a local variable called `specs` in code body.
        r = self.run_comp("bodyref", """\
pub fn f(specs: &[u32]) -> usize
        ensures { result \\u2264 length specs.now }
{
    specs.iter().count()
}
""")
        self.assertEqual(r.findings, [])

    # --- CLI behaviour ----------------------------------------------

    def test_cli_exit_codes(self):
        make_component(self.root, "good", """\
pub fn f(x: u32) -> u32
        requires { 0 < x }
{
    x
}
""")
        make_component(self.root, "bad", """\
pub fn f(x: u32) -> u32
    requires x > 0
{
    x
}
""")
        self.assertEqual(
            preflight.main(["--root", str(self.root), "good"]), 0)
        self.assertEqual(
            preflight.main(["--root", str(self.root), "bad"]), 1)
        self.assertEqual(
            preflight.main(["--root", str(self.root), "missing"]), 2)
        self.assertEqual(
            preflight.main(["--root", str(self.root)]), 1)


if __name__ == "__main__":
    unittest.main(verbosity=2)
