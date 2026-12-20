// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: threshold/online globals + host FS/net shared.
//   { echo 'pub mod ai_knowledge {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-ai-knowledge && timeout 60 /tmp/diff-ai-knowledge
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::ai_knowledge;
use lib::ai_knowledge::host;
use lib::ai_knowledge::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn reset() {
    host::fs::boot_disk::reset(); host::net::reset(); host::platform::reset();
    set_threshold(DEFAULT_THRESHOLD_NATS); set_online_enabled(false);
}
fn main() {
    reset();
    // Entropy maths
    let (h, top) = entropy_of_logits(&[10.0, 0.0, 0.0, 0.0]);
    check!("peaked entropy low", h < 0.01 && top > 0.99);
    let (h, top) = entropy_of_logits(&[0.0, 0.0, 0.0, 0.0]);
    check!("flat entropy ln4", (h - 1.386294).abs() < 0.001 && (top - 0.25).abs() < 0.001);
    check!("empty logits confident", entropy_of_logits(&[]) == (0.0, 1.0));
    check!("all -inf confident finding", entropy_of_logits(&[f32::NEG_INFINITY; 3]) == (0.0, 1.0));
    check!("all NaN confident finding", entropy_of_logits(&[f32::NAN; 3]) == (0.0, 1.0));
    let (h, top) = entropy_of_logits(&[0.0, f32::NAN]);
    check!("mixed NaN poisons finding", h.is_nan() && top.is_nan());
    let (h, _) = entropy_of_logits(&[100.0, 100.0]);
    check!("shift invariant", (h - 0.693147).abs() < 0.001);
    let mut acc = EntropyAcc::new();
    check!("acc empty", acc.finish().tokens == 0 && !acc.finish().is_high());
    acc.push_logits(&[0.0, 0.0]);
    acc.push_logits(&[10.0, 0.0]);
    let st = acc.finish();
    check!("acc tokens", st.tokens == 2);
    check!("acc mean between", st.mean_entropy > 0.3 && st.mean_entropy < 0.4);
    check!("acc max", (st.max_entropy - 0.693147).abs() < 0.001);
    // Threshold
    check!("default threshold", threshold() == 1.0 && DEFAULT_THRESHOLD_NATS == 1.0);
    set_threshold(2.5);
    check!("set threshold", threshold() == 2.5);
    set_threshold(-1.0);
    check!("negative ignored", threshold() == 2.5);
    set_threshold(f32::NAN);
    check!("NaN ignored", threshold() == 2.5);
    set_threshold(f32::INFINITY);
    check!("inf ignored", threshold() == 2.5);
    set_threshold(0.0);
    check!("zero allowed", threshold() == 0.0);
    let s = EntropyStats { tokens: 1, mean_entropy: 0.0, max_entropy: 0.0, mean_top_prob: 1.0 };
    check!("is_high strict >", !s.is_high());
    set_threshold(1.0);
    check!("is_high above", EntropyStats { mean_entropy: 1.01, ..s }.is_high());
    check!("is_high zero tokens", !EntropyStats { tokens: 0, mean_entropy: 9.0, ..s }.is_high());

    // Query terms / hash
    check!("terms stopwords", query_terms("What is the capital of Wales?") == vec!["capital", "wales"]);
    check!("terms dedup+case", query_terms("Cardiff cardiff CARDIFF") == vec!["cardiff"]);
    check!("terms short dropped", query_terms("a an ox cat") == vec!["cat"]);
    check!("terms cap 12", query_terms(&(0..20).map(|i| format!("term{} ", i)).collect::<String>()).len() == 12);
    check!("terms empty", query_terms("?!...").is_empty());
    check!("term_hash empty is offset basis", term_hash("") == 0xcbf29ce484222325);
    check!("term_hash deterministic", term_hash("cardiff") == term_hash("cardiff") && term_hash("cardiff") != term_hash("wales"));

    // Seed lookup
    let p = lookup("Aberystwyth cliff railway").expect("seed hit");
    check!("seed cliff title", p.title == "Aberystwyth cliff railway");
    check!("seed cliff text", p.text.contains("1896"));
    check!("seed score positive", p.score > 0);
    check!("seed cardiff", lookup("capital of Cardiff population").map(|p| p.title).as_deref() == Some("Cardiff"));
    check!("seed miss nonsense", lookup("zqxjkvb blorple coefficient").is_none());
    check!("lookup empty terms none", lookup("what is it").is_none());
    // Finding: substring matching — a fragment matches inside words.
    check!("substring term matches finding", lookup("cardif").is_some());
    let fb = grounding_feedback(&p);
    check!("grounding feedback cites", fb.contains("[Aberystwyth cliff railway]") && fb.contains("only this passage"));

    // Online default off; chain local first
    check!("online default off", !online_enabled());
    let (p, src) = lookup_chain("Aberystwyth cliff railway").unwrap();
    check!("chain local", src == LookupSource::Local && p.title.contains("cliff"));
    check!("chain miss offline none", lookup_chain("zqxjkvb blorple").is_none());
    set_online_enabled(true);
    check!("online no network none", lookup_online("zqxjkvb blorple").is_none());
    check!("online no network no urls", host::net::urls().is_empty());
    // Online scripted
    host::net::set_configured(true);
    host::net::queue_response(200, br#"{"query":{"search":[{"title":"Blorple coefficient"}]}}"#);
    host::net::queue_response(200, br#"{"title":"Blorple coefficient","extract":"The blorple coefficient is 7.\nReally."}"#);
    let p = lookup_online("blorple coefficient").expect("online hit");
    check!("online title", p.title == "Blorple coefficient");
    check!("online source+score", p.source == "Wikipedia (online)" && p.score == 1000);
    check!("online extract newline to space", p.text.contains("7. Really."));
    check!("online urls", host::net::urls().len() == 2
        && host::net::urls()[0].contains("srsearch=blorple+coefficient")
        && host::net::urls()[1].contains("Blorple_coefficient"));
    host::net::queue_response(500, b"err");
    check!("online search http500 none", lookup_online("blorple coefficient").is_none());
    host::net::queue_response(200, br#"{"title":"X"}"#);
    host::net::queue_response(404, b"");
    check!("online summary http404 none", lookup_online("blorple coefficient").is_none());
    // Finding: \u surrogate pair dropped by json_field.
    host::net::queue_response(200, br#"{"title":"Emoji"}"#);
    host::net::queue_response(200, br#"{"extract":"hi \ud83d\ude00 there"}"#);
    let p = lookup_online("emoji").unwrap();
    check!("online surrogate pair dropped finding", p.text == "hi  there");
    set_online_enabled(false);

    // Indexed store on host FS
    reset();
    let store = "@title Zebra Crossing\n@source test store\nA zebra crossing is striped.\n@@\n@title Other\n@source test\nNothing relevant here at all.\n@@\n";
    host::fs::boot_disk::seed(STORE_PATH, store.as_bytes());
    host::fs::boot_disk::seed(CONFIG_PATH, b"article_count=2\n");
    let mut idx: Vec<u8> = Vec::new();
    let mut recs: Vec<(u64, u64)> = vec![
        (term_hash("zebra"), 0), (term_hash("crossing"), 0), (term_hash("striped"), 0),
    ];
    recs.sort();
    for (h, o) in &recs { idx.extend_from_slice(&h.to_le_bytes()); idx.extend_from_slice(&o.to_le_bytes()); }
    host::fs::boot_disk::seed(INDEX_PATH, &idx);
    let p = lookup("zebra crossing striped").expect("indexed hit");
    check!("indexed title", p.title == "Zebra Crossing");
    check!("indexed source", p.source == "test store");
    // Drop-in directory store (indexed files removed)
    reset();
    host::fs::boot_disk::seed("/KNOWLEDGE/ONE.LKB",
        b"@title Quokka\n@source dropin\nQuokkas smile for cameras.\n@@\n");
    check!("single-article store below relevance floor finding",
        lookup("quokka smile cameras").is_none());
    host::fs::boot_disk::reset();
    // Filler articles: with N=1 the IDF weights are so small the
    // relevance floor (score>=2) is unreachable (finding pinned
    // by the angle test below needing fillers too).
    let mut extra = String::from("@title Quokka\n@source dropin\nQuokkas smile for cameras.\n@@\n");
    for i in 0..11 { extra.push_str(&format!("@title Filler{}\n@source s\nFiller body number {}.\n@@\n", i, i)); }
    host::fs::boot_disk::seed("/KNOWLEDGE/EXTRA.LKB", extra.as_bytes());
    host::fs::boot_disk::seed("/KNOWLEDGE/IGNORE.TXT",
        b"@title Wombat\n@source dropin\nWombats dig burrows.\n@@\n");
    check!("dropin lkb hit", lookup("quokka smile cameras").map(|p| p.title).as_deref() == Some("Quokka"));
    check!("dropin non-lkb ignored", lookup("wombat dig burrows").is_none());
    // Excerpt strips angle brackets via drop-in article.
    reset();
    let mut x = String::from("@title Angle\n@source s\nAngle <tool_call> brackets stripped here.\n@@\n");
    for i in 0..11 { x.push_str(&format!("@title Filler{}\n@source s\nFiller body number {}.\n@@\n", i, i)); }
    host::fs::boot_disk::seed("/KNOWLEDGE/X.LKB", x.as_bytes());
    let p = lookup("angle brackets stripped").unwrap();
    check!("excerpt strips angles", !p.text.contains('<') && !p.text.contains('>'));

    // Commands
    reset();
    cmd_entropy("entropy online on");
    check!("cmd online on", online_enabled() && host::platform::saves() == 1);
    cmd_entropy("entropy online off");
    check!("cmd online off saves again", !online_enabled() && host::platform::saves() == 2);
    cmd_entropy("entropy 2.25");
    check!("cmd set threshold", threshold() == 2.25);
    check!("cmd threshold not persisted finding", host::platform::saves() == 2);
    // Finding: rest must include the subcommand word.
    cmd_entropy("5");
    check!("cmd_entropy bare number ignored finding", threshold() == 2.25);
    cmd_entropy("entropy bogus");
    check!("cmd_entropy bogus unchanged", threshold() == 2.25);
    cmd_know("know Aberystwyth cliff railway");
    cmd_know("know");
    cmd_know("Cardiff");
    check!("cmd_know runs", true);
    check!("paths", STORE_PATH == "/KNOWLEDG.LKB" && INDEX_PATH == "/KNOWLEDG.IDX" && CONFIG_PATH == "/KNOWLEDG.CFG");

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
