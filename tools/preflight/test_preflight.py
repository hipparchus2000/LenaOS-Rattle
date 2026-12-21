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


class BugWarningTests(unittest.TestCase):
    """Bug-class lint warnings (21 Dec 2026): each check fires on
    its shape and stays quiet on the guarded form. Warnings only:
    they never turn PASS into FAIL by themselves."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def run_comp(self, name, lib_rt, specs=None):
        comp = make_component(self.root, name, lib_rt, specs)
        return preflight.check_component(self.root, comp)

    def only(self, name, lib_rt):
        r = self.run_comp(name, lib_rt)
        return [f.check for f in r.findings]

    # NaN / inf
    def test_partial_cmp_unwrap(self):
        self.assertEqual(self.only("pcu", """\
pub fn s(v: &mut [f32]) { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); }
"""), ["partial-cmp-unwrap"])
        self.assertEqual(self.only("pcuok", """\
pub fn s(v: &mut [f32]) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
}
"""), [])

    def test_float_nan_eq(self):
        self.assertEqual(self.only("naneq", """\
pub fn f(x: f32) -> bool { x == f32::NAN }
"""), ["float-nan-eq"])

    def test_nan_unsafe_reject_and_safe_forms(self):
        self.assertEqual(self.only("nanrej", """\
pub fn set_ratio(v: f32) -> Result<(), u32> {
    if v < 0.0 || v > 1.0 { return Err(1); }
    Ok(())
}
"""), ["nan-unsafe-reject"])
        self.assertEqual(self.only("nansafe", """\
pub fn set_ratio(v: f32) -> Result<(), u32> {
    if !(v >= 0.0 && v <= 1.0) { return Err(1); }
    Ok(())
}
pub fn set_score(score: f32) -> Result<(), u32> {
    if !score.is_finite() { return Err(1); }
    if score < 0.5 { return Err(2); }
    Ok(())
}
"""), [])

    def test_clamp_unchecked_bounds(self):
        self.assertEqual(self.only("clampbad", """\
pub fn f(args: &[f32]) -> f32 { args[1].clamp(args[0], args[2]) }
"""), ["clamp-unchecked-bounds"])
        self.assertEqual(self.only("clampok", """\
pub fn f(x: f32) -> f32 { x.clamp(0.0, 1.0) }
"""), [])

    # Overflow shapes
    def test_drain_arith_and_guard(self):
        self.assertEqual(self.only("drainbad", """\
pub fn f(buf: &mut Vec<u8>, len: usize) { buf.drain(..4 + len); }
"""), ["drain-arith"])
        self.assertEqual(self.only("drainok", """\
pub fn f(buf: &mut Vec<u8>, len: usize) -> bool {
    if buf.len() < 4 + len { return false; }
    buf.drain(..4 + len);
    true
}
"""), [])

    def test_len_sub_underflow_and_guards(self):
        self.assertEqual(self.only("lensub", """\
pub fn f(data: &[u8], offset: usize) -> usize { data.len() - offset }
"""), ["len-sub-underflow"])
        self.assertEqual(self.only("lensubok", """\
pub fn f(data: &[u8], offset: usize) -> usize {
    let off = offset % 512;
    data.len() - off
}
pub fn g(stack: &[u8], n: usize) -> Result<usize, u32> {
    if stack.len() < n { return Err(1); }
    Ok(stack.len() - n)
}
"""), [])

    def test_shift_from_parsed_and_guard(self):
        self.assertEqual(self.only("shiftbad", """\
pub fn f(bytes_per_sector_shift: u32) -> u32 {
    1u32 << bytes_per_sector_shift
}
"""), ["shift-from-parsed"])
        self.assertEqual(self.only("shiftok", """\
pub fn f(bytes_per_sector_shift: u32) -> Result<u32, u32> {
    if bytes_per_sector_shift > 12 { return Err(1); }
    Ok(1u32 << bytes_per_sector_shift)
}
"""), [])

    def test_alloc_mul_and_uncapped(self):
        self.assertEqual(self.only("allocmul", """\
pub fn f(width: usize, height: usize) -> Vec<u32> {
    vec![0u32; width * height]
}
"""), ["alloc-mul-unchecked"])
        self.assertEqual(self.only("allocmulok", """\
pub fn f(width: usize, height: usize) -> Vec<u32> {
    let n = width.checked_mul(height).unwrap_or(0);
    vec![0u32; n]
}
"""), [])
        self.assertEqual(self.only("alloccap", """\
pub fn f(count: usize) -> Vec<u8> { Vec::with_capacity(count) }
"""), ["uncapped-alloc"])

    def test_len_cast_narrow_and_counter(self):
        self.assertEqual(self.only("castbad", """\
pub fn f(params: &[u8]) -> u8 { params.len() as u8 }
"""), ["len-cast-narrow"])
        self.assertEqual(self.only("counterbad", """\
pub struct M { next_user_id: u32 }
impl M { pub fn f(&mut self) { self.next_user_id += 1; } }
"""), ["counter-overflow"])

    # Parser shapes
    def test_parts_index_unguarded_and_guard(self):
        self.assertEqual(self.only("parts", """\
pub fn f(parts: &[&str]) -> &str { parts[0] }
"""), ["parts-index-unguarded"])
        self.assertEqual(self.only("partsok", """\
pub fn f(parts: &[&str]) -> &str {
    if parts.is_empty() { return ""; }
    parts[0]
}
"""), [])

    def test_unchecked_utf8(self):
        self.assertEqual(self.only("utf8bad", """\
pub fn f(b: &[u8]) -> &str { unsafe { core::str::from_utf8_unchecked(b) } }
"""), ["unchecked-utf8"])

    def test_missing_validation_gate(self):
        self.assertEqual(self.only("nogate", """\
pub fn parse_header(data: &[u8]) -> u32 { data[3] as u32 }
"""), ["missing-validation-gate"])
        self.assertEqual(self.only("gateok", """\
pub fn parse_header(data: &[u8]) -> Result<u32, u32> {
    if data.len() < 4 { return Err(1); }
    Ok(data[3] as u32)
}
"""), [])

    # Termination / progress
    def test_loop_no_exit(self):
        self.assertEqual(self.only("loopbad", """\
pub fn f() { loop { tick(); } }
"""), ["loop-no-exit"])
        self.assertEqual(self.only("loopok", """\
pub fn f() { loop { if done() { break; } tick(); } }
"""), [])

    def test_while_no_progress(self):
        self.assertEqual(self.only("whilebad", """\
pub fn f(pos: usize, len: usize) {
    let mut pos = pos;
    while pos < len { peek(pos); }
}
"""), ["while-no-progress"])
        self.assertEqual(self.only("whileok", """\
pub fn f(mut v: f32) -> f32 {
    while v < 1.0 { v *= 10.0; }
    v
}
"""), [])

    def test_recursion_no_depth(self):
        self.assertEqual(self.only("recbad", """\
fn parse_expr(b: &[u8]) -> u32 {
    if b.is_empty() { 0 } else { parse_expr(&b[1..]) }
}
"""), ["recursion-no-depth"])
        self.assertEqual(self.only("recok", """\
fn parse_expr(b: &[u8], depth: usize) -> u32 {
    if depth > 64 || b.is_empty() { 0 }
    else { parse_expr(&b[1..], depth + 1) }
}
"""), [])

    # Credentials
    def test_default_credential(self):
        self.assertEqual(self.only("defcred", """\
pub fn setup(m: &mut Manager) {
    m.create_user_internal("admin", "admin", true);
}
"""), ["default-credential"])
        self.assertEqual(self.only("defcredok", """\
pub fn labels() -> (&'static str, &'static str) { ("Admin", "Admin") }
"""), [])

    def test_hash_exposure(self):
        self.assertEqual(self.only("hashexp", """\
pub struct User { pub id: u32, pub password_hash: [u8; 32] }
pub fn list_users() -> Vec<User> { Vec::new() }
"""), ["hash-exposure"])
        self.assertEqual(self.only("hashexpok", """\
pub struct User { pub id: u32, password_hash: [u8; 32] }
pub fn list_users() -> Vec<User> { Vec::new() }
"""), [])

    def test_weak_password_hash(self):
        self.assertEqual(self.only("weakhash", """\
fn hash_password(password: &str) -> [u8; 32] { sha256::hash(password) }
"""), ["weak-password-hash"])
        self.assertEqual(self.only("weakhashok", """\
fn hash_password(password: &str, salt: &[u8]) -> [u8; 32] {
    pbkdf2(password, salt, 100000)
}
"""), [])

    # Clauses
    def test_tautological_and_contradictory_clauses(self):
        r = self.run_comp("taut", """\
pub fn f(x: u32) -> u32
        ensures { result ≡ result }
{
    x
}
""")
        self.assertEqual([f.check for f in r.findings],
                         ["tautological-clause"])
        r = self.run_comp("contra", """\
pub fn f(x: u32) -> u32
        requires { x ≡ 2 ∧ x ≡ 3 }
{
    x
}
""")
        self.assertEqual([f.check for f in r.findings],
                         ["contradictory-clause"])
        r = self.run_comp("disjok", """\
pub fn f(x: u32) -> u32
        requires { x ≡ 2 ∨ x ≡ 3 }
{
    x
}
""")
        self.assertEqual(r.findings, [])

    # Suppression + CLI semantics
    def test_allow_comment_suppresses(self):
        self.assertEqual(self.only("allowed", """\
pub fn f(buf: &mut Vec<u8>, len: usize) {
    // preflight: allow drain-arith -- caller checked the length
    buf.drain(..4 + len);
}
"""), [])

    def test_warnings_do_not_fail_gate(self):
        make_component(self.root, "warny", """\
pub fn f(buf: &mut Vec<u8>, len: usize) { buf.drain(..4 + len); }
""")
        self.assertEqual(
            preflight.main(["--root", str(self.root), "warny"]), 0)
        self.assertEqual(
            preflight.main(["--root", str(self.root),
                            "--warnings-as-errors", "warny"]), 1)
        self.assertEqual(
            preflight.main(["--root", str(self.root),
                            "--contract-only",
                            "--warnings-as-errors", "warny"]), 0)
