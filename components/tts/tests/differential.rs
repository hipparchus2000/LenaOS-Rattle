// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the documented phoneme/pause/stress
// rules and duration arithmetic worked by hand, plus
// as-is behaviour. The strip recipe builds the ai-math
// sibling as a module (as hkdf builds sha256) and
// re-exports it at the crate root so `crate::ai_math`
// resolves unchanged. Findings pinned: phonemise panics
// on non-ASCII letters (accented, Arabic, lone pound
// sign), unparseable numbers vanish silently, commas
// anywhere ignored, ".5"/"5." read as "five", trillion
// reads "thousand billion", ordinal suffixes unchecked,
// money fraction-then-unit, pauses stack (comma+gap=4
// SIL, ellipsis=15), every number/function word over
// three letters stressed, synthesise always peak-
// normalises to 24000 and is deterministic.
// NOT run against Rattle.
//   { echo 'pub mod ai_math {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       ../ai-math/src/lib.rt; echo '}'; \
//     echo 'pub mod tts {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-tts \
//     && timeout 60 /tmp/diff-tts
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{ai_math, tts};
use lib::tts::*;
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

fn names(text: &str) -> Vec<&'static str> {
    phonemise(text).iter().map(|p| p.0).collect()
}
fn sil_count(text: &str) -> usize {
    names(text).iter().filter(|p| **p == "SIL").count()
}

fn main() {
    check!("rate", SYNTH_RATE == 22050);
    // Exceptions, rules, stress (first vowel; short
    // exception words unstressed, longer ones stressed).
    check!("hello/the cat",
        phonemise("hello")
            == vec![("HH", false), ("AH", true),
                    ("L", false), ("OW", false)]
        && phonemise("the cat sat")
            == vec![("DH", false), ("AH", false), ("SIL", false),
                    ("K", false), ("AE", true), ("T", false),
                    ("SIL", false), ("S", false), ("AE", true),
                    ("T", false)]
        && phonemise("HELLO") == phonemise("hello")
        && phonemise("a") == vec![("AH", false)]);
    // Letter-to-sound rules: digraphs, silent e, -ed/-es
    // voicing, doubled consonants, ng, initial kn/gh.
    check!("word rules",
        names("station") == ["S", "T", "AE", "SH", "AH", "N"]
        && names("quickly") == ["K", "W", "IH", "K", "L", "IY"]
        && names("stopped") == ["S", "T", "AA", "P", "T"]
        && names("dogs") == ["D", "AA", "G", "Z"]
        && names("watches") == ["W", "AE", "CH", "IH", "Z"]
        && names("played") == ["P", "L", "EY", "D"]
        && names("wanted") == ["W", "AE", "N", "T", "IH", "D"]
        && names("finger") == ["F", "IH", "NG", "ER"]
        && names("singer") == ["S", "IH", "NG", "ER"]
        && names("knight") == ["N", "AY", "T"]
        && names("ghost") == ["G", "AA", "S", "T"]
        && names("ssss") == ["S", "S"]);
    // Apostrophes/hyphens: exception lookup after
    // stripping, hyphen splits into two stressed words.
    check!("dont/well-known",
        names("don't") == ["D", "OW", "N", "T"]
        && names("well-known")
            == ["W", "EH", "L", "SIL", "N", "AW", "N"]
        && names("1-2")
            == ["W", "AH", "N", "SIL", "T", "UW"]);
    // Numbers: value reading, and/point, leading-zero
    // digit-by-digit, each word stressed except "one".
    check!("numbers",
        names("123") == ["W", "AH", "N", "SIL", "HH", "AH",
                         "N", "D", "R", "D", "SIL", "AE", "N",
                         "D", "SIL", "T", "W", "EH", "N",
                         "T", "IY", "SIL", "TH", "R", "IY"]
        && names("3.14") == ["TH", "R", "IY", "SIL", "P",
                             "OY", "N", "T", "SIL", "W", "AH",
                             "N", "SIL", "F", "AO", "R"]
        && names("007") == ["Z", "ER", "OW", "SIL", "Z",
                            "ER", "OW", "SIL", "S", "EH",
                            "V", "EH", "N"]
        && names("1000000") == ["W", "AH", "N", "SIL", "M",
                                "IH", "L", "IY", "AH", "N"]
        && phonemise("100")[0] == ("W", false));
    // Ordinals/currency/percent/minus (suffix unchecked:
    // "2th" and "5st" pin; money fraction then unit).
    check!("ordinal/money/percent",
        names("42nd") == ["F", "AO", "R", "T", "IY", "SIL",
                          "S", "EH", "K", "AH", "N", "D"]
        && names("2th") == names("2nd")
        && names("5st") == ["F", "IH", "F", "TH"]
        && names("\u{00A3}5") == ["F", "AY", "V", "SIL",
                                  "P", "AW", "N", "D", "Z"]
        && names("\u{00A3}3.50").last() == Some(&"Z")
        && sil_count("\u{00A3}3.50") == 4
        && names("50%") == ["F", "IH", "F", "T", "IY", "SIL",
                            "P", "ER", "S", "EH", "N", "T"]
        && names("-5") == ["M", "IH", "N", "AH", "Z", "SIL",
                           "F", "AY", "V"]);
    // Finding pins: silent vanishing and loose parsing.
    check!("numbers vanish/loose",
        phonemise("99999999999999999999999").is_empty()
        && phonemise("1.2.3").is_empty()
        && names("123abc") == ["AE", "B", "K"]
        && names("abc123") == ["AE", "B", "K"]
        && names("1,00") == names("100")
        && names(".5") == names("5")
        && names("5.") == names("5")
        && names("1000000000000")
            == ["W", "AH", "N", "SIL", "TH", "AW", "Z", "AE",
                "N", "D", "SIL", "B", "IH", "L", "IY", "AH",
                "N"]);
    // Pauses stack: comma+gap 4 SIL, sentence 5 (no extra
    // gap after), ellipsis 15; edges trim; empty is empty.
    check!("pauses",
        sil_count("hello, world") == 4
        && sil_count("hello. world") == 5
        && sil_count("hello...world") == 15
        && phonemise("").is_empty()
        && phonemise("....").is_empty()
        && phonemise("%").is_empty()
        && names("hello \u{1F600} world")
            == ["HH", "AH", "L", "OW", "SIL", "W", "ER",
                "L", "D"]);
    // Finding pin: non-ASCII letters panic (byte-index
    // slicing in the word scanner).
    let panics = ["caf\u{00E9}", "\u{627}\u{644}", "\u{00A3}"]
        .iter()
        .all(|t| std::panic::catch_unwind(|| phonemise(t))
            .is_err());
    check!("non-ascii panic", panics);
    // Synthesis: exact sample counts from the duration
    // table (stressed vowel x1.35, truncation), peak
    // normalised to exactly 24000, fades to 0 at the
    // ends, deterministic, question changes PCM not
    // length, empty/punctuation-only is 0 samples.
    let (hello, ph) = synthesise("hello");
    let (a, _) = synthesise("a");
    let (hw1, _) = synthesise("hello world");
    let (hw2, _) = synthesise("hello world");
    let (q, _) = synthesise("what?");
    let (stmt, _) = synthesise("what");
    let peak = |pcm: &[i16]| pcm.iter()
        .map(|v| v.unsigned_abs()).max().unwrap_or(0);
    check!("synth counts/peak/determinism",
        hello.len() == 9293 && a.len() == 1984
        && hw1.len() == 18928
        && ph == phonemise("hello")
        && peak(&hello) == 24000 && peak(&a) == 24000
        && hello[0] == 0 && *hello.last().unwrap() == 0
        && hw1 == hw2
        && q.len() == stmt.len() && q != stmt
        && synthesise("").0.is_empty()
        && synthesise("....").0.is_empty());

    unsafe {
        println!("tts differential: {}/{} passed",
                 PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1) }
    }
}
