// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected spans/captures are hand-computed from JS regex
// semantics and the source's stated deviations (char
// indices, small \p set, Nd via is_numeric, u ignored),
// NOT by echoing the implementation. Where the engine
// deviates from JS the deviation is pinned and labelled
// Round 29 fixes (were FINDING pins, now inverted):
// groups[0] is the whole match, budget completion is
// not poisoned (sticky a* truncates at the budget
// instead of returning None), empty iterations count
// toward min, parser depth is capped, group_count is
// capped. Remaining FINDING pins: MAX_STATES
// truncation, count-major repeat captures,
// captures retained across iterations, lenient syntax (leading quantifiers literal,
// duplicate flags, empty/duplicate group names, reversed
// ranges, unterminated \u{41, identity escapes, \9 empty),
// Unicode \w, dot matching \r/U+2028, first-lowercase
// ignore-case, lookbehind earliest-start captures, sticky
// clamping past the end, flags_string dropping d/u, pub
// field mutation. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[(targets|total)' \
//     src/lib.rt | sed -e 's/, Drop)/)/g' > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on \
//     tests/differential.rs -o /tmp/diff-regex \
//     && timeout 60 /tmp/diff-regex
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;

static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check {
    ($name:expr, $cond:expr) => {
        if $cond {
            unsafe { PASS += 1 }
        } else {
            unsafe { FAIL += 1 }
            println!("FAIL {}", $name);
        }
    };
}

fn m(p: &str, f: &str, t: &str) -> Option<(usize, usize)> {
    Regex::compile(p, f).unwrap().exec_from(t, 0).map(|x| (x.start, x.end))
}
fn mg(p: &str, f: &str, t: &str) -> Option<((usize, usize), Caps)> {
    Regex::compile(p, f).unwrap().exec_from(t, 0).map(|x| ((x.start, x.end), x.groups))
}

fn main() {
    // ---- table-driven spans: (pattern, flags, text, span) ----
    let cases: &[(&str, &str, &str, Option<(usize, usize)>)] = &[
        // literals and search
        ("abc", "", "xxabcxx", Some((2, 5))),
        ("abc", "", "ab", None),
        ("", "", "abc", Some((0, 0))),
        ("", "", "", Some((0, 0))),
        ("a", "", "ba", Some((1, 2))),
        (r"a\.b", "", "a.b", Some((0, 3))),
        (r"a\.b", "", "axb", None),
        (r"\*", "", "a*b", Some((1, 2))),
        ("a b", "", "xa bx", Some((1, 4))),
        // dot
        (".", "", "\n", None),
        (".", "s", "\n", Some((0, 1))),
        (".", "", "\r", Some((0, 1))),          // FINDING: JS . excludes \r
        (".", "", "\u{2028}", Some((0, 1))),    // FINDING: JS . excludes U+2028
        ("a.c", "", "abc", Some((0, 3))),
        ("a.c", "", "a\nc", None),
        ("a.c", "s", "a\nc", Some((0, 3))),
        (".*", "", "abc\ndef", Some((0, 3))),
        (".*?", "", "abc", Some((0, 0))),
        (".+", "", "\nabc", Some((1, 4))),
        // quantifiers greedy/lazy/exact
        ("a*", "", "bbb", Some((0, 0))),
        ("a+", "", "bbb", None),
        ("a?", "", "b", Some((0, 0))),
        ("a{3}", "", "aaaa", Some((0, 3))),
        ("a{2,}", "", "aaaa", Some((0, 4))),
        ("a{2,}", "", "a", None),
        ("a{2,3}", "", "aaaa", Some((0, 3))),
        ("a{2,3}?", "", "aaaa", Some((0, 2))),
        ("a{2,}?", "", "aaaa", Some((0, 2))),
        ("a+?", "", "aaa", Some((0, 1))),
        ("a+?b", "", "aaab", Some((0, 4))),
        ("a*?a", "", "aaa", Some((0, 1))),
        ("a*a", "", "aaa", Some((0, 3))),
        ("a{0}", "", "a", Some((0, 0))),
        ("a{0,0}", "", "a", Some((0, 0))),
        ("a{0,1}", "", "a", Some((0, 1))),
        ("(ab)+", "", "ababab", Some((0, 6))),
        ("(ab)+?", "", "abab", Some((0, 2))),
        ("a??", "", "a", Some((0, 0))),
        ("a??a", "", "a", Some((0, 1))),
        ("ba{2,4}b", "", "baaaab", Some((0, 6))),
        ("ba{2,4}b", "", "bab", None),
        // backtracking through quantifier states
        ("a+aa", "", "aaaa", Some((0, 4))),
        (".*b", "", "abcbd", Some((0, 4))),
        (".*?b", "", "abcbd", Some((0, 2))),
        // character classes
        ("[abc]", "", "xby", Some((1, 2))),
        ("[a-z]+", "", "abc123", Some((0, 3))),
        ("[^a-z]+", "", "abc123", Some((3, 6))),
        ("[0-9a-f]+", "", "deadbeefg", Some((0, 8))),
        ("[]a]", "", "]", Some((0, 1))),
        ("[]a]", "", "a", Some((0, 1))),
        ("[^]]", "", "a", Some((0, 1))),
        ("[^]]", "", "]", None),
        ("[a-]", "", "-", Some((0, 1))),
        ("[-a]", "", "-", Some((0, 1))),
        (r"[a\-z]", "", "-", Some((0, 1))),
        (r"[\]]", "", "]", Some((0, 1))),
        (r"[\\]", "", "\\", Some((0, 1))),
        ("[[]", "", "[", Some((0, 1))),
        ("[^a]", "", "\n", Some((0, 1))),
        (r"[\d]+", "", "a123", Some((1, 4))),
        (r"[\D]+", "", "12ab", Some((2, 4))),
        (r"[\w-]+", "", "a-b!", Some((0, 3))),
        (r"[\s]", "", "a b", Some((1, 2))),
        (r"[\b]", "", "\u{8}", Some((0, 1))),
        ("[z-a]", "", "m", None),               // FINDING: reversed range compiles, empty
        ("[Z-a]", "", "[", Some((0, 1))),
        ("[Z-a]", "i", "[", None),              // FINDING: lowercased to z..a
        ("[A-Z]", "i", "q", Some((0, 1))),
        ("[a-z]", "i", "Q", Some((0, 1))),
        (r"[\d-z]", "", "-", Some((0, 1))),     // FINDING: splice then literal - and z
        (r"[\d-z]", "", "5", Some((0, 1))),
        (r"[\d-z]", "", "z", Some((0, 1))),
        ("[.*]", "", "*", Some((0, 1))),
        ("[a-cx-z]+", "", "abcxyzq", Some((0, 6))),
        // escape classes
        (r"\d+", "", "ab123cd", Some((2, 5))),
        (r"\D+", "", "12ab34", Some((2, 4))),
        (r"\w+", "", "  ab_1 !", Some((2, 6))),
        (r"\W+", "", "ab !cd", Some((2, 4))),
        (r"\s+", "", "ab \t\ncd", Some((2, 5))),
        (r"\S+", "", "  abc  ", Some((2, 5))),
        (r"\d", "", "\u{663}", None),           // Arabic-Indic digit: \d is ASCII
        (r"\w", "", "\u{e9}", Some((0, 1))),    // FINDING: \w is Unicode alphanumeric
        (r"\w+", "", "caf\u{e9}!", Some((0, 4))),
        (r"\s", "", "\u{a0}", Some((0, 1))),
        (r"\s", "", "\u{200b}", None),
        // anchors and boundaries
        ("^a", "", "ba", None),
        ("^a", "", "ab", Some((0, 1))),
        ("a$", "", "ba", Some((1, 2))),
        ("a$", "", "ab", None),
        ("^$", "", "", Some((0, 0))),
        ("^$", "", "a", None),
        ("^b", "m", "a\nb", Some((2, 3))),
        ("^b", "", "a\nb", None),
        ("a$", "m", "a\nb", Some((0, 1))),
        ("a$", "", "a\n", None),
        ("$", "m", "a\nb", Some((1, 1))),
        ("^", "m", "a\nb", Some((0, 0))),
        ("^b", "m", "a\rb", None),              // multiline recognises only \n
        (r"\bword\b", "", "a word here", Some((2, 6))),
        (r"\b", "", " a", Some((1, 1))),
        (r"\B", "", "", Some((0, 0))),
        (r"\b", "", "", None),
        (r"\B", "", "ab", Some((1, 1))),
        (r"a\b", "", "a ", Some((0, 1))),
        (r"a\B", "", "ab", Some((0, 1))),
        (r"a\b", "", "ab", None),
        (r"\b\u{e9}\b", "", " \u{e9} ", Some((1, 2))), // Unicode word boundary
        // alternation
        ("cat|dog", "", "hotdog", Some((3, 6))),
        ("a|ab", "", "ab", Some((0, 1))),
        ("ab|a", "", "ab", Some((0, 2))),
        ("(a|ab)c", "", "abc", Some((0, 3))),
        ("a|", "", "b", Some((0, 0))),
        ("|a", "", "b", Some((0, 0))),
        ("x|y|z", "", "azb", Some((1, 2))),
        ("(?:ab|a)b", "", "ab", Some((0, 2))),
        // backreferences
        (r"(\w+) \1", "", "abc abc", Some((0, 7))),
        (r"(a)(b)\2\1", "", "abba", Some((0, 4))),
        (r"(a)\1", "", "aa", Some((0, 2))),
        (r"(a)\1", "", "ab", None),
        (r"(a+)\1", "", "aaaa", Some((0, 4))),
        (r"\9", "", "x", Some((0, 0))),         // FINDING: nonexistent group = empty
        (r"\1(a)", "", "a", Some((0, 1))),      // forward reference = empty
        (r"(a)?\1", "", "b", Some((0, 0))),     // unmatched group = empty
        (r"(a)\10", "", "aa0", Some((0, 3))),   // \1 then literal 0
        (r"(A)\1", "i", "Aa", Some((0, 2))),
        // lookahead / lookbehind
        ("a(?=b)", "", "ab", Some((0, 1))),
        ("a(?=b)", "", "ac", None),
        ("a(?!b)", "", "ac", Some((0, 1))),
        ("a(?!b)", "", "ab", None),
        (r"\d+(?=px)", "", "12px", Some((0, 2))),
        ("(?<=a)b", "", "ab", Some((1, 2))),
        ("(?<=a)b", "", "cb", None),
        ("(?<!a)b", "", "cb", Some((1, 2))),
        ("(?<!a)b", "", "ab", None),
        ("(?<=ab)c", "", "abc", Some((2, 3))),
        (r"(?<=\d+)px", "", "12px", Some((2, 4))),
        ("(?<=^a)b", "", "ab", Some((1, 2))),
        ("(?=a+)a", "", "aa", Some((0, 1))),
        // named / non-capturing groups
        ("(?:ab)+", "", "abab", Some((0, 4))),
        (r"(?<year>\d{4})-(?<month>\d{2})", "", "2026-12", Some((0, 7))),
        ("(?<>a)", "", "a", Some((0, 1))),      // FINDING: empty name accepted
        ("(?<a b>a)", "", "a", Some((0, 1))),   // FINDING: space in name accepted
        ("(?<x>a)(?<x>b)", "", "ab", Some((0, 2))), // FINDING: duplicate names
        // unicode property escapes
        (r"\p{L}+", "", "12ab\u{e9}", Some((2, 5))),
        (r"\p{Lu}", "", "aB", Some((1, 2))),
        (r"\p{Ll}+", "", "ABcd", Some((2, 4))),
        (r"\P{L}+", "", "ab12", Some((2, 4))),
        (r"\p{Nd}", "", "\u{b2}", Some((0, 1))), // FINDING: Nd is is_numeric superset
        (r"\p{Nd}", "", "5", Some((0, 1))),
        (r"\p{ASCII}+", "", "ab\u{e9}", Some((0, 2))),
        (r"\p{Any}", "", "\n", Some((0, 1))),
        (r"[\p{L}]+", "", "12ab", Some((2, 4))),
        (r"[^\p{L}]+", "", "ab12", Some((2, 4))),
        (r"\p{White_Space}", "", "a b", Some((1, 2))),
        (r"\p{Letter}+", "", "1ab", Some((1, 3))),
        (r"\p{Decimal_Number}", "", "\u{b2}", Some((0, 1))),
        (r"\p{N}+", "", "a12", Some((1, 3))),
        // escapes
        (r"\n", "", "a\nb", Some((1, 2))),
        (r"\r\t", "", "\r\t", Some((0, 2))),
        (r"\f\v", "", "\u{c}\u{b}", Some((0, 2))),
        (r"\0", "", "\0", Some((0, 1))),
        (r"\x41", "", "A", Some((0, 1))),
        (r"\x4a", "", "J", Some((0, 1))),
        (r"\u0041", "", "A", Some((0, 1))),
        (r"\u{41}", "", "A", Some((0, 1))),
        (r"\u{1F600}", "", "\u{1F600}", Some((0, 1))),
        (r"\u{D800}", "", "\u{10ffff}", Some((0, 1))), // FINDING: surrogate maps to U+10FFFF
        (r"\u{110000}", "", "\u{10ffff}", Some((0, 1))), // FINDING: out of range likewise
        (r"\u{41", "", "A", Some((0, 1))),      // FINDING: unterminated \u{ still parses
        (r"\cA", "", "cA", Some((0, 2))),       // FINDING: identity escape, no control char
        (r"\a", "", "a", Some((0, 1))),
        (r"\e", "", "e", Some((0, 1))),
        (r"\k<x>", "", "k<x>", Some((0, 4))),   // FINDING: no named backreference
        (r"\01", "", "\0\u{31}", Some((0, 2))), // \0 then literal 1
        (r"\/", "", "/", Some((0, 1))),
        (r"\\", "", "\\", Some((0, 1))),
        // flags
        ("a", "i", "A", Some((0, 1))),
        ("A", "i", "a", Some((0, 1))),
        ("[k]", "i", "\u{212a}", Some((0, 1))), // Kelvin sign lowercases to k
        ("i", "i", "\u{130}", Some((0, 1))),    // FINDING: first lowercase char only
        ("s", "i", "\u{17f}", None),            // long s does not fold to s
        ("a", "y", "ba", None),                 // sticky anchors at from
        ("a", "g", "ba", Some((1, 2))),         // g has no effect in exec_from
        ("a", "gg", "a", Some((0, 1))),         // FINDING: duplicate flags accepted
        ("a", "du", "a", Some((0, 1))),         // d/u accepted and ignored
        ("^b", "mi", "a\nB", Some((2, 3))),
        // lenient syntax (FINDINGS)
        ("*", "", "*", Some((0, 1))),
        ("+a", "", "+a", Some((0, 2))),
        ("?", "", "?", Some((0, 1))),
        ("a**", "", "aaa*", Some((0, 4))),
        ("a**", "", "aaa", None),
        ("{3}", "", "{3}", Some((0, 3))),
        ("a{,5}", "", "a{,5}", Some((0, 5))),
        ("a{2}{3}", "", "aa{3}", Some((0, 5))),
        ("a{2}{3}", "", "aa{{{", None),
        ("a{2", "", "aa{2", Some((1, 4))),      // malformed brace is literal {, rescan
        // empty iterations count toward min (round 29 fix)
        ("(a?)+", "", "", Some((0, 0))), // round 29: empty iteration counts
        ("()+", "", "", Some((0, 0))),
        ("(?:)+", "", "", Some((0, 0))),
        ("^+", "", "", Some((0, 0))),
        ("(?=a)+", "", "a", Some((0, 0))),
        ("(a?)*", "", "a", Some((0, 1))),
        ("(a?)*", "", "", Some((0, 0))),
        // unicode / char indices
        (".", "", "\u{1F600}a", Some((0, 1))),
        ("..", "", "\u{1F600}a", Some((0, 2))),
        ("a", "", "\u{1F600}a", Some((1, 2))),  // char index, not byte/UTF-16
        ("e\u{301}", "", "e\u{301}", Some((0, 2))),
        ("\u{e9}+", "", "x\u{e9}\u{e9}", Some((1, 3))),
        // bounded catastrophic patterns: must terminate, no match
        ("(a+)+$", "", "aaaaaaaaaaaaaaaaaaaaaaaaaaaa!", None),
        ("(a|aa)+$", "", "aaaaaaaaaaaaaaaaaaaaaaaa!", None),
        ("a{4294967295}", "", "a", None),
    ];
    for (i, (p, f, t, want)) in cases.iter().enumerate() {
        check!(&format!("case-{i} {p:?} {f:?} {t:?}"), m(p, f, t) == *want);
    }

    // ---- captures ----
    // Round 29 fix: groups[0] is the whole match
    check!("groups0-whole-match",
        mg("(a)(b)", "", "ab") == Some(((0, 2), vec![Some((0, 2)), Some((0, 1)), Some((1, 2))])));
    check!("groups-unmatched-none",
        mg("(a)(b)?", "", "a") == Some(((0, 1), vec![Some((0, 1)), Some((0, 1)), None])));
    check!("groups-nested",
        mg("((a)(b))", "", "ab")
            == Some(((0, 2), vec![Some((0, 2)), Some((0, 2)), Some((0, 1)), Some((1, 2))])));
    check!("groups-repeat-last-iteration",
        mg("(a|b)+", "", "aba") == Some(((0, 3), vec![Some((0, 3)), Some((2, 3))])));
    // FINDING: captures not reset between iterations (JS: group 2 undefined)
    check!("groups-retained-across-iterations",
        mg("(a(b)?)+", "", "aba")
            == Some(((0, 3), vec![Some((0, 3)), Some((2, 3)), Some((1, 2))])));
    // FINDING: count-major repeat order (JS captures (0,2) here)
    check!("groups-count-major-repeat",
        mg("(a+)+$", "", "aa") == Some(((0, 2), vec![Some((0, 2)), Some((1, 2))])));
    check!("groups-alt-repeat-a-aa",
        mg("(a|aa)+$", "", "aaa") == Some(((0, 3), vec![Some((0, 3)), Some((2, 3))])));
    check!("groups-alt-repeat-aa-a",
        mg("(aa|a)+$", "", "aaa") == Some(((0, 3), vec![Some((0, 3)), Some((2, 3))])));
    check!("groups-lookahead-kept",
        mg("(?=(a+))a", "", "aa") == Some(((0, 1), vec![Some((0, 1)), Some((0, 2))])));
    check!("groups-negative-lookahead-discarded",
        mg("(?!(a))b", "", "b") == Some(((0, 1), vec![Some((0, 1)), None])));
    // FINDING: lookbehind earliest start (JS captures (1,2) here)
    check!("groups-lookbehind-earliest-start",
        mg("(?<=(a|aa))b", "", "aab") == Some(((2, 3), vec![Some((2, 3)), Some((0, 2))])));
    check!("groups-alt-branch-untaken",
        mg("(a)|(b)", "", "b") == Some(((0, 1), vec![Some((0, 1)), None, Some((0, 1))])));
    check!("groups-empty-alt",
        mg("(a|)b", "", "b") == Some(((0, 1), vec![Some((0, 1)), Some((0, 0))])));
    check!("groups-lazy-capture",
        mg("(a+?)a", "", "aaa") == Some(((0, 2), vec![Some((0, 2)), Some((0, 1))])));
    check!("groups-greedy-backtrack-capture",
        mg("(a+)a", "", "aaa") == Some(((0, 3), vec![Some((0, 3)), Some((0, 2))])));

    // ---- compile metadata ----
    let rx = Regex::compile(r"(?<year>\d{4})-(?:\d{2})-(?<day>\d{2})", "gimsy").unwrap();
    check!("meta-group-count", rx.group_count == 2);
    check!("meta-group-names",
        rx.group_names == vec![Some("year".to_string()), Some("day".to_string())]);
    // Multibyte group name kept whole (byte-length
    // guard truncated it in the fourth fix).
    check!("meta-group-name-multibyte",
        Regex::compile("(?<\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}>a)", "")
            .unwrap().group_names
            == vec![Some("\u{1f600}".repeat(10))]);
    check!("meta-pattern-stored", rx.pattern == r"(?<year>\d{4})-(?:\d{2})-(?<day>\d{2})");
    check!("meta-flags-fields",
        rx.global && rx.ignore_case && rx.multiline && rx.dot_all && rx.sticky);
    check!("meta-flags-string", rx.flags_string() == "gimsy");
    // FINDING: accepted d/u flags are dropped by flags_string
    check!("meta-flags-string-drops-du",
        Regex::compile("a", "du").unwrap().flags_string() == "");
    check!("meta-flags-string-order",
        Regex::compile("a", "ysmig").unwrap().flags_string() == "gimsy");
    check!("meta-noncap-not-counted",
        Regex::compile("(?:a)(?=b)(?<=c)", "").unwrap().group_count == 0);
    check!("meta-lookahead-group-counted",
        Regex::compile("(?=(a))", "").unwrap().group_count == 1);

    // ---- exec_from offsets, sticky, global ----
    let rx = Regex::compile("a+", "").unwrap();
    check!("from-middle", rx.exec_from("aa aa", 2).map(|x| (x.start, x.end)) == Some((3, 5)));
    check!("from-at-end", rx.exec_from("aa", 2).is_none());
    check!("from-past-end-empty-pattern",
        Regex::compile("", "").unwrap().exec_from("ab", 99).map(|x| (x.start, x.end))
            == Some((2, 2)));
    // FINDING: sticky from past the end clamps and can match empty there
    check!("sticky-from-past-end-clamps",
        Regex::compile("", "y").unwrap().exec_from("ab", 99).map(|x| (x.start, x.end))
            == Some((2, 2)));
    check!("sticky-from-exact",
        Regex::compile("a", "y").unwrap().exec_from("ba", 1).map(|x| (x.start, x.end))
            == Some((1, 2)));
    check!("sticky-anchor-from",
        Regex::compile("^a", "y").unwrap().exec_from("ba", 1).is_none());
    // FINDING: no lastIndex state; global exec repeats identically
    let rx = Regex::compile("a", "g").unwrap();
    check!("global-no-state",
        rx.exec_from("aa", 0).map(|x| x.start) == Some(0)
            && rx.exec_from("aa", 0).map(|x| x.start) == Some(0));

    // ---- invalid patterns: Err, never panic ----
    let invalid = [
        "(", ")", "(a", "a)", "[a", "[", "\\", "a\\", r"\xZZ", r"\x4", r"\x",
        r"\u12", r"\u{}", r"\u{ZZ}", r"\u{123456789}", "(?<", "(?<name",
        "(?<name>a", "(?x)a", "(?i)a", "(?P<n>a)", "(?'n'a)", "a{2,1}",
        "a{9999999999}", r"[a-\d]", r"[\1]", r"\pL", r"\p{}", r"\p{Foo}",
        r"\p{gc=Lu}", r"\p{L", "(?=a", "(?<=a", "(?:a", "(?<>", "[]",
    ];
    for p in invalid {
        let r = std::panic::catch_unwind(|| Regex::compile(p, "").is_err());
        check!(&format!("invalid-{p:?}"), matches!(r, Ok(true)));
    }
    for f in ["x", "v", "-", "G", " "] {
        check!(&format!("invalid-flag-{f:?}"), Regex::compile("a", f).is_err());
    }
    // malformed texts against assorted patterns: no panic
    let no_panic = std::panic::catch_unwind(|| {
        for p in [r"[\p{L}]+", "(a|aa)+$", r"(?<=\w+)!", "[^a-z]*", r"\b\w+\b"] {
            let rx = Regex::compile(p, "gimsy").unwrap();
            for t in ["", "\n\n", "\u{1F600}\u{301}", "a!b@c#", "\0\0"] {
                let _ = rx.exec_from(t, 0);
                let _ = rx.exec_from(t, 3);
            }
        }
        true
    });
    check!("no-panic-malformed-texts", matches!(no_panic, Ok(true)));

    // ---- pub-field mutation (FINDINGS) ----
    let mut rx = Regex::compile("a", "").unwrap();
    rx.ignore_case = true;
    check!("mut-ignore-case-live", rx.exec_from("A", 0).map(|x| x.end) == Some(1));
    let mut rx = Regex::compile("a", "").unwrap();
    rx.pattern = "zzz".to_string();
    check!("mut-pattern-inert", rx.exec_from("a", 0).map(|x| x.end) == Some(1));
    let mut rx = Regex::compile("(a)", "").unwrap();
    rx.group_count = 0;
    check!("mut-group-count-shrink",
        rx.exec_from("a", 0).map(|x| x.groups) == Some(vec![Some((0, 1))]));
    let mut rx = Regex::compile("a", "").unwrap();
    rx.group_count = 3;
    check!("mut-group-count-grow",
        rx.exec_from("a", 0).map(|x| x.groups) == Some(vec![Some((0, 1)), None, None, None]));

    // ---- depth: moderate nesting/sequence is fine ----
    // (Round 29: nesting is capped at MAX_DEPTH and
    // seq_states is iterative, so a long literal no
    // longer stack-overflows; boundary checks below.)
    let pat = "(".repeat(200) + "a" + &")".repeat(200);
    let rx = Regex::compile(&pat, "").unwrap();
    check!("deep-groups-200",
        rx.group_count == 200 && rx.exec_from("a", 0).map(|x| (x.start, x.end)) == Some((0, 1)));
    let pat = "a".repeat(2000);
    let text = "a".repeat(2000);
    check!("long-literal-2000",
        Regex::compile(&pat, "y").unwrap().exec_from(&text, 0).map(|x| x.end) == Some(2000));

    // ---- budget and state caps ----
    // Round 29 fix: completion is checked before the
    // budget, so sticky a* matches up to the budget
    // (199,999) and truncates there instead of the old
    // poisoned None at 199,998. Truncation past the
    // budget remains a documented bounded-engine limit.
    for (n, want) in [(199_996usize, 199_996usize), (199_997, 199_997),
                      (199_998, 199_998), (199_999, 199_999),
                      (200_000, 199_999), (300_000, 199_999)] {
        let t = "a".repeat(n);
        check!(&format!("budget-astar-{n}"),
            Regex::compile("a*", "y").unwrap().exec_from(&t, 0).map(|x| x.end) == Some(want));
    }
    // Lookbehind over 300k chars exhausts the budget before
    // reaching the real start: positive and negative both None.
    let t = "a".repeat(300_000) + "b";
    check!("budget-lookbehind-none",
        Regex::compile("(?<=a)b", "y").unwrap().exec_from(&t, 300_000).is_none());
    check!("budget-negative-lookbehind-none",
        Regex::compile("(?<!a)b", "y").unwrap().exec_from(&t, 300_000).is_none());
    // MAX_STATES: the 513th alternative state is dropped.
    let mut pat = String::from("(?:");
    for i in 1..=513 {
        if i > 1 { pat.push('|'); }
        pat.push_str(&"a".repeat(i));
    }
    pat.push_str(")b");
    let t = "a".repeat(513) + "b";
    check!("maxstates-alt513-sticky-none",
        Regex::compile(&pat, "y").unwrap().exec_from(&t, 0).is_none());
    check!("maxstates-alt513-scan-finds-later",
        Regex::compile(&pat, "").unwrap().exec_from(&t, 0).map(|x| (x.start, x.end))
            == Some((1, 514)));

    // ---- round 29 boundaries (Jeff method) ----
    // limit-1/limit/limit+1, ~3 seeded-random in range,
    // 2 above, 2 below, storage-type extremes/midpoints.
    let mut seed = 0x2545F491u64;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); (seed >> 33) as usize };
    // Depth cap: 511 nested groups compile, 512 is Err.
    for d in [510usize, 511, 512, 513] {
        let pat = "(".repeat(d) + "a" + &")".repeat(d);
        check!(&format!("depth-{d}"), Regex::compile(&pat, "").is_ok() == (d <= 511));
    }
    let mut depths = vec![1usize, 255, 510];
    for _ in 0..3 { depths.push(1 + rnd() % 511); }
    for _ in 0..2 { depths.push(512 + rnd() % 500); }
    for d in depths {
        let pat = "(".repeat(d) + "a" + &")".repeat(d);
        check!(&format!("depth-rand-{d}"), Regex::compile(&pat, "").is_ok() == (d <= 511));
    }
    // Long literal: iterative seq_states, no stack overflow.
    for n in [1999usize, 2000, 2001, 5000] {
        let pat = "a".repeat(n); let t = "a".repeat(n);
        check!(&format!("long-literal-{n}"),
            Regex::compile(&pat, "y").unwrap().exec_from(&t, 0).map(|x| x.end) == Some(n));
    }
    // group_count cap: MAX panicked before (overflow).
    for gc in [0usize, 1, 99_998, 99_999, 100_000, usize::MAX / 2, usize::MAX] {
        let mut rx = Regex::compile("(a)", "").unwrap();
        rx.group_count = gc;
        let want = gc.min(99_999) + 1;
        check!(&format!("caps-cap-{gc}"),
            rx.exec_from("a", 0).map(|x| x.groups.len()) == Some(want));
    }
    // Quantifier {n,m} boundaries + seeded random.
    let mut quants: Vec<(u32, u32, usize)> = vec![(0,0,0),(0,1,1),(1,1,1),(2,3,2),(2,3,3),(2,3,4),(3,3,2)];
    for _ in 0..3 { let lo = (rnd() % 5) as u32; quants.push((lo, lo + (rnd() % 4) as u32, rnd() % 9)); }
    for _ in 0..2 { quants.push((5 + (rnd() % 5) as u32, 12, rnd() % 4)); }
    for _ in 0..2 { quants.push((0, 2, 5 + rnd() % 5)); }
    for (lo, hi, n) in quants {
        let pat = format!("^a{{{lo},{hi}}}$");
        let t = "a".repeat(n);
        let want = if n >= lo as usize && n <= hi as usize { Some((0, n)) } else { None };
        check!(&format!("quant-{lo}-{hi}-{n}"), m(&pat, "", &t) == want);
    }
    check!("quant-u32-max", m("a{4294967295}", "", "a").is_none());
    check!("quant-u32-max-pair", Regex::compile("a{4294967295,4294967295}", "").is_ok());
    // exec_from offsets around the end + type extremes.
    let rx = Regex::compile("a*", "y").unwrap();
    for from in [0usize, 1, 2, 3, 4, 100, usize::MAX / 2, usize::MAX] {
        let want = from.min(3);
        check!(&format!("from-{from}"),
            rx.exec_from("aaa", from).map(|x| (x.start, x.end)) == Some((want, 3)));
    }
    // Empty-iteration fill captures.
    check!("empty-fill-capture",
        mg("(a?){2}", "", "a") == Some(((0, 1), vec![Some((0, 1)), Some((1, 1))])));

    println!("regex: {}/{} passed", unsafe { std::ptr::addr_of!(PASS).read() }, unsafe { std::ptr::addr_of!(PASS).read() + std::ptr::addr_of!(FAIL).read() });
    if unsafe { std::ptr::addr_of!(FAIL).read() } > 0 { std::process::exit(1); }
}
