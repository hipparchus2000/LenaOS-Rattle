// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: host knowledge boundary shared. cmd_eval
// returns () and prints scores/gate; observable state here is
// the boundary lookup calls + online-flag handling.
//   { echo 'pub mod ai_eval {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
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
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
