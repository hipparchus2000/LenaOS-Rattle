// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are UAX #9 / Arabic presentation-form
// rules worked by hand (levels, L2 reversal, mirroring,
// isolated/final/initial/medial picks, lam-alef) plus
// as-is behaviour. Findings pinned: isolates treated as
// embeddings with FSI by paragraph direction, letters
// outside the forms table unshaped, lam-alef split by a
// vowel mark not ligatured, ZWNJ/ZWJ kept in output,
// has_rtl counts a lone RLM, atom_class first-strong
// wins, unknown atom class bytes are neutral, embedding
// stack caps silently.
// NOT run against Rattle.
//   { echo 'pub mod bidi {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-bidi \
//     && timeout 60 /tmp/diff-bidi
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::bidi;
use lib::bidi::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check {
    ($name:expr, $cond:expr) => {
        if $cond { unsafe { PASS += 1 } } else {
            unsafe { FAIL += 1 }
            println!("FAIL {}", $name);
        }
    };
}

fn main() {
    // LTR text is a no-op; embedded Hebrew reverses in place.
    check!("ltr noop + hebrew embed",
        visual_order("abc", None) == "abc"
        && visual_order("abc \u{5D0}\u{5D1} def", None)
            == "abc \u{5D1}\u{5D0} def");
    // Numbers in an RTL paragraph sit left of the Hebrew,
    // digit order preserved, whichever side they start.
    check!("rtl numbers",
        visual_order("\u{5D0}\u{5D1} 123", None)
            == "123 \u{5D1}\u{5D0}"
        && visual_order("123 \u{5D0}\u{5D1}", None)
            == "\u{5D1}\u{5D0} 123"
        && visual_order("\u{627}123", None) == "123\u{FE8D}"
        && visual_order("\u{627} \u{661}\u{662}", None)
            == "\u{661}\u{662} \u{FE8D}");
    // Brackets mirror at odd levels; neutral-only RTL text
    // still resolves (the bidi-span-002 case).
    check!("mirroring",
        visual_order("(\u{5D0})", None) == "(\u{5D0})"
        && visual_order("(", Some(true)) == ")"
        && visual_order("()", Some(true)) == "()"
        && visual_order("a (b) c", Some(true)) == "a (b) c");
    // Arabic shaping: alsalam, beh pairs, right-joining
    // alef, lam-alef ligatures (isolated and final).
    check!("shaping forms",
        shape_arabic("\u{627}\u{644}\u{633}\u{644}\u{627}\u{645}")
            == "\u{FE8D}\u{FEDF}\u{FEB4}\u{FEFC}\u{FEE1}"
        && shape_arabic("\u{628}\u{628}") == "\u{FE91}\u{FE90}"
        && shape_arabic("\u{628}\u{627}") == "\u{FE91}\u{FE8E}"
        && shape_arabic("\u{627}\u{628}") == "\u{FE8D}\u{FE8F}"
        && shape_arabic("hello") == "hello");
    check!("lam-alef",
        shape_arabic("\u{644}\u{627}") == "\u{FEFB}"
        && shape_arabic("\u{644}\u{622}") == "\u{FEF5}"
        && shape_arabic("\u{628}\u{644}\u{627}")
            == "\u{FE91}\u{FEFC}"
        && visual_order("\u{627}\u{644}\u{633}\u{644}\u{627}\u{645}", None)
            == "\u{FEE1}\u{FEFC}\u{FEB4}\u{FEDF}\u{FE8D}");
    // Transparent marks are skipped for joining; tatweel
    // joins; ZWNJ breaks joining but is kept in output,
    // as is ZWJ (finding pin).
    check!("marks/tatweel/zwnj/zwj kept",
        shape_arabic("\u{628}\u{64E}\u{628}")
            == "\u{FE91}\u{64E}\u{FE90}"
        && shape_arabic("\u{628}\u{640}\u{628}")
            == "\u{FE91}\u{640}\u{FE90}"
        && visual_order("\u{628}\u{200C}\u{628}", None)
            == "\u{FE8F}\u{200C}\u{FE8F}"
        && visual_order("\u{628}\u{200D}\u{628}", None)
            == "\u{FE90}\u{200D}\u{FE91}");
    // Finding pins: lam-alef split by a vowel mark does
    // not ligature; peh (outside the table) is unshaped.
    check!("lam-fatha-alef + peh unshaped",
        shape_arabic("\u{644}\u{64E}\u{627}")
            == "\u{FEDF}\u{64E}\u{FE8E}"
        && shape_arabic("\u{67E}\u{67E}") == "\u{67E}\u{67E}");
    // Explicit controls: RLO reverses, controls hidden;
    // RLI isolate content stays put here; stray PDF and
    // 100-deep embedding are silently absorbed.
    check!("explicit controls",
        visual_order("abc\u{202E}def\u{202C}ghi", None)
            == "abcfedghi"
        && visual_order("abc\u{2067}def\u{2069}ghi", None)
            == "abcdefghi"
        && visual_order("a\u{202C}\u{202C}b", None) == "ab"
        && visual_order(&("\u{202B}".repeat(100) + "a"), None)
            == "a"
        && visual_order("\u{200E}", None) == ""
        && visual_order("a\u{200F}b", None) == "ab");
    // ET adjacent to EN joins the number run in RTL.
    check!("currency/percent in rtl",
        visual_order("\u{5D0} $5", None) == "$5 \u{5D0}"
        && visual_order("\u{5D0} 5%", None) == "5% \u{5D0}"
        && visual_order("a 1,234 b", None) == "a 1,234 b");
    // first_strong_rtl / has_rtl (lone RLM counts, pin).
    check!("first strong / has rtl",
        first_strong_rtl("123") == None
        && first_strong_rtl("  abc") == Some(false)
        && first_strong_rtl("1\u{5D0}") == Some(true)
        && has_rtl("a\u{200F}") && !has_rtl("abc 123"));
    // Multi-line: per line, base direction applies to all.
    check!("multiline",
        visual_order("\u{5D0}\nabc", None) == "\u{5D0}\nabc"
        && visual_order("abc\n\u{5D0}\u{5D1}", Some(false))
            == "abc\n\u{5D1}\u{5D0}"
        && visual_order("", None) == ""
        && visual_order("   ", Some(true)) == "   ");
    // Override: strict reversal + mirroring for RTL,
    // controls dropped both ways.
    check!("override",
        visual_order_override("ab(\u{5D0})", true)
            == "(\u{5D0})ba"
        && visual_order_override("a\u{202E}b", false) == "ab");
    // Atoms: class bytes, first-strong wins ("1a" is L),
    // unknown bytes neutral; L2 order both directions.
    check!("atom class/order",
        atom_class("abc") == 0 && atom_class("123") == 2
        && atom_class(" \u{5D0}") == 1 && atom_class("...") == 3
        && atom_class("1a") == 0
        && visual_atom_order(&[0, 3, 1, 3, 0], false)
            == vec![0, 1, 2, 3, 4]
        && visual_atom_order(&[0, 3, 1, 3, 0], true)
            == vec![4, 3, 2, 1, 0]
        && visual_atom_order(&[1, 3, 2], true) == vec![2, 1, 0]
        && visual_atom_order(&[9, 0], false) == vec![0, 1]
        && visual_atom_order(&[], true).is_empty());

    unsafe {
        println!("bidi differential: {}/{} passed",
                 PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1) }
    }
}
