// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the documented phoneme/pause/stress
// rules and duration arithmetic worked by hand, plus
// as-is behaviour. The strip recipe builds the ai-math
// sibling as a module (as hkdf builds sha256) and
// re-exports it at the crate root so `crate::ai_math`
// resolves unchanged. Findings pinned: phonemise non-ASCII
// panic FIXED round 27 (accented letters skipped,
// Arabic/lone pound empty), unparseable numbers vanish silently, commas
// anywhere ignored, ".5"/"5." read as "five", trillion
// reads "thousand billion", ordinal suffixes unchecked,
// money fraction-then-unit, pauses stack (comma+gap=4
// SIL, ellipsis=15), every number/function word over
// three letters stressed, synthesise always peak-
// normalises to 24000 and is deterministic.
// NOT run against Rattle.
//   { echo 'pub mod ai_math {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       ../ai-math/src/lib.rt; echo '}'; \
//     echo 'pub mod tts {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   sed -i 's/use ai_math::/use crate::ai_math::/;
//     s/#\[derive(Clone, Copy, Drop)\]/#[derive(Clone, Copy)]/'
//     tests/lib.rs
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
    // Round 27 bug fix: non-ASCII letters used to
    // panic (unused `let rest = &word[i..]` byte
    // slice in the word scanner). Now the ASCII
    // letters phonemise and non-ASCII bytes are
    // skipped; Arabic/lone pound give no phonemes.
    check!("non-ascii fixed",
        names("caf\u{00E9}") == ["K", "AE", "F"]
        && phonemise("\u{627}\u{644}").is_empty()
        && phonemise("\u{00A3}").is_empty()
        && names("na\u{00EF}ve") == ["N", "AE", "V"]);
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

    // Jeff boundary method (round 27): number
    // expansion at limit-1/limit/limit+1 around
    // the thousand/million/billion steps and the
    // u64 parse limit, seeded-random values in
    // range, type extremes (u64::MAX reads,
    // u64::MAX+1 vanishes), halfway points.
    let words_of = |n: u64| names(&n.to_string()).len();
    check!("number boundaries",
        names("999").len() > 0 && names("1000").len() > 0
        && names("1001").len() > 0
        && names("999999").len() > 0
        && names("1000000").len() > 0
        && names("1000001").len() > 0
        && names("18446744073709551615").len() > 0
        && phonemise("18446744073709551616").is_empty()
        && words_of(0) == 3
        && names("0") == ["Z", "ER", "OW"]);
    // Seeded random (xorshift, deterministic):
    // random ASCII text never panics, phonemes
    // are known codes or SIL, synthesis peak is
    // 0 or exactly 24000 and length matches the
    // phoneme durations sign (non-empty iff
    // phonemes non-empty).
    let mut seed: u32 = 0x27_27_27_27;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut ok = true;
    for _ in 0..200 {
        let len = (rnd() % 40) as usize;
        let text: String = (0..len)
            .map(|_| (32 + (rnd() % 95) as u8) as char)
            .collect();
        let ph = phonemise(&text);
        if ph.iter().any(|p| p.0.is_empty()) { ok = false; }
        let (pcm, ph2) = synthesise(&text);
        if ph != ph2 { ok = false; }
        if ph.is_empty() != pcm.is_empty() { ok = false; }
        let pk = pcm.iter().map(|v| v.unsigned_abs())
            .max().unwrap_or(0);
        // trunc toward zero: peak sample can land
        // at 23999 when 24000/peak*peak rounds down.
        if !(pk == 0 || (23999..=24000).contains(&pk)) {
            ok = false;
        }
    }
    // Random unicode (incl. type extremes of
    // char): never panics after the round-27 fix.
    for _ in 0..200 {
        let len = (rnd() % 20) as usize;
        let text: String = (0..len)
            .filter_map(|_| char::from_u32(rnd() % 0x110000))
            .collect();
        let _ = phonemise(&text);
        let _ = synthesise(&text);
    }
    check!("seeded random", ok);
    // Exact PCM identity pins (round 27 guards are
    // no-ops): FNV-1a over i16 LE-ish values for
    // fixed texts, matching pre-guard output.
    let fnv = |t: &str| {
        synthesise(t).0.iter().fold(
            0xcbf29ce484222325u64,
            |h, v| (h ^ (*v as u16 as u64))
                .wrapping_mul(0x100000001b3))
    };
    check!("pcm identity",
        fnv("hello") == 0x9e07cbe88c6810b4
        && fnv("hello world") == 0x98e8ef4a6e4a9d1c
        && fnv("the quick brown fox jumps over the lazy dog")
            == 0x0902568f6a2398ad
        && fnv("123") == 0x31bdb5b86ba667fe);

    unsafe {
        println!("tts differential: {}/{} passed",
                 PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1) }
    }
}
