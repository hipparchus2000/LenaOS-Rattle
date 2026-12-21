// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: host knowledge boundary shared. cmd_eval
// returns () and prints scores/gate; observable state here is
// the boundary lookup calls + online-flag handling.
//   { echo 'pub mod ai_eval {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/\.lock()/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-ai-eval && timeout 60 /tmp/diff-ai-eval
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::ai_eval;
use lib::ai_eval::host;
use lib::ai_eval::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {
    host::knowledge::reset(); host::drivers::timer::reset();
    host::knowledge::set_online_enabled(true);
    cmd_eval();
    let calls = host::knowledge::calls();
    check!("37 embedded cases looked up", calls.len() == 37);
    check!("online disabled during every lookup", calls.iter().all(|(_, on)| !on));
    check!("online restored after", host::knowledge::online_enabled());
    check!("first case query", calls[0].0.contains("cliff railway open"));
    check!("last case is a probe query", calls[36].0.len() > 10);
    check!("queries unique-ish", {
        let mut q: Vec<&String> = calls.iter().map(|(q, _)| q).collect();
        q.sort(); q.dedup(); q.len() >= 35
    });
    // Second run: same count, online was off and stays off.
    host::knowledge::reset();
    cmd_eval();
    check!("second run 37 calls", host::knowledge::calls().len() == 37);
    check!("online stays off", !host::knowledge::online_enabled());
    // Scripted hits for the local titles: lookups still 37,
    // branch/gate arithmetic runs over real embedded cases
    // (printed; cmd_eval returns no status — finding).
    host::knowledge::reset();
    for (sub, title) in [
        ("cliff railway", "Aberystwyth cliff railway"),
        ("Aberystwyth University", "Aberystwyth"),
        ("rivers meet", "Aberystwyth"),
        ("Cardiff", "Cardiff"),
        ("Welsh", "Welsh language"),
        ("Wikipedia", "Wikipedia"),
        ("National Library", "National Library of Wales"),
        ("LenaOS", "LenaOS"),
        ("Raspberry Pi", "Raspberry Pi"),
        ("entropy", "Entropy"),
        ("language model", "Large language model"),
        ("Kiwix", "Kiwix"),
        ("Wales", "Wales"),
    ] {
        host::knowledge::add_hit(sub, title,
            "Aberystwyth cliff railway 1896 778 feet 237 metres 1921 university 1872 \
             Rheidol Ystwyth Cardiff capital 1955 population 360,000 Wales peak \
             Welsh language Wikipedia National Library LenaOS Raspberry Pi entropy \
             large language model Kiwix");
    }
    host::knowledge::set_threshold(1.0);
    cmd_eval();
    check!("scripted-hit run 37 calls", host::knowledge::calls().len() == 37);
    check!("scripted-hit online off during", host::knowledge::calls().iter().all(|(_, on)| !on));
    // Threshold extremes do not change lookup count (branch only).
    host::knowledge::reset();
    host::knowledge::set_threshold(0.0);
    cmd_eval();
    check!("threshold 0 still 37", host::knowledge::calls().len() == 37);
    host::knowledge::reset();
    host::knowledge::set_threshold(99.0);
    cmd_eval();
    check!("threshold 99 still 37", host::knowledge::calls().len() == 37);
    // Round 18 boundary: query_terms cap 12 (11/12/13 terms).
    let q = |n: usize| (0..n).map(|i| format!("term{:02}", i))
        .collect::<Vec<_>>().join(" ");
    check!("query_terms 11 under cap", host::knowledge::query_terms(&q(11)).len() == 11);
    check!("query_terms 12 at cap", host::knowledge::query_terms(&q(12)).len() == 12);
    check!("query_terms 13 capped to 12", host::knowledge::query_terms(&q(13)).len() == 12);
    check!("query_terms dedup/short", host::knowledge::query_terms("the the a an abc abc") == vec!["the".to_string(), "abc".to_string()]);

    // Round 22 (Jeff testing addition): seeded deterministic
    // samples. query_terms cap boundary 12: 2 below (10, 11),
    // at cap (12), 2 above (13, 14), 3 in-range random-ish
    // counts from a fixed-seed LCG, plus 0; cap and dedup
    // invariants checked each time. Threshold: f32 type
    // boundaries/midpoints (MIN, -1.0, 0.0, 1.0, MAX, NaN)
    // -- branch choice only, lookup count stays 37 and the
    // grounding ratio path (min/max clamp, round 22) runs
    // through the scripted-hit cases above.
    {
        let mut seed: u32 = 0x5eed_0022;
        let mut counts = vec![0usize, 10, 11, 12, 13, 14];
        for _ in 0..3 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            counts.push((seed >> 24) as usize % 20);
        }
        for n in counts {
            let terms = host::knowledge::query_terms(&q(n));
            check!("query_terms seeded cap", terms.len() == n.min(12));
            let mut dedup = terms.clone(); dedup.sort(); dedup.dedup();
            check!("query_terms seeded dedup", dedup.len() == terms.len());
        }
        for th in [f32::MIN, -1.0, 0.0, 1.0, f32::MAX, f32::NAN] {
            host::knowledge::reset();
            host::knowledge::set_threshold(th);
            cmd_eval();
            check!("threshold boundary still 37", host::knowledge::calls().len() == 37);
        }
        // Round 23: threshold_cmp clamp boundaries
        // (sweep range [0, 3]: just below / at / just
        // above both ends, plus infinities for the
        // is_finite tie-break guard). Lookup count is
        // the observable; printed best threshold is
        // exercised through the sweep each run.
        for th in [-0.001f32, 0.0, 0.001, 2.999, 3.0, 3.001,
                   f32::INFINITY, f32::NEG_INFINITY] {
            host::knowledge::reset();
            host::knowledge::set_threshold(th);
            cmd_eval();
            check!("threshold clamp boundary still 37", host::knowledge::calls().len() == 37);
        }
    }
    // Round 24: seeded thresholds across the sweep
    // range (f1_score/sweep_better extraction);
    // lookup count stays 37 and the sweep runs.
    {
        let mut seed: u32 = 0x5eed_0024;
        for _ in 0..8 {
            seed = seed.wrapping_mul(1664525)
                .wrapping_add(1013904223);
            let th = (seed >> 8) as f32 / 16777216.0 * 3.0;
            host::knowledge::reset();
            host::knowledge::set_threshold(th);
            cmd_eval();
            check!("seeded threshold still 37",
                host::knowledge::calls().len() == 37);
        }
    }
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
