// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: SESSION global + host boundaries shared.
//   { echo 'pub mod ai_ask {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-ai-ask && timeout 60 /tmp/diff-ai-ask
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::ai_ask;
use lib::ai_ask::host;
use lib::ai_ask::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn reset() {
    cmd_askreset();
    host::knowledge::reset(); host::stream::reset(); host::tools::reset();
    host::transformer::reset(); host::piper::reset(); host::console::reset();
    host::drivers::timer::reset(); host::fs::boot_disk::reset();
}
fn scripted(text: &str, entropy: f32) -> Result<GenOutput, String> {
    Ok(GenOutput::scripted(text.to_string(), entropy))
}
fn main() {
    reset();
    let g = GenOutput::scripted("x".into(), 2.0);
    check!("scripted entropy", g.entropy.tokens == 1 && g.entropy.mean_entropy == 2.0
        && g.entropy.max_entropy == 2.0 && g.entropy.mean_top_prob == 0.0);
    let out = run_tool_loop("q", |_| scripted("  Paris.  ", 0.2)).unwrap();
    check!("plain trimmed", out.answer == "Paris." && out.generations == 1
        && out.tool_calls == 0 && !out.lookup_triggered && out.citation.is_none());
    check!("generator error", run_tool_loop("q", |_| Err("boom".to_string())).err().as_deref() == Some("boom"));
    let out = run_tool_loop("q", |_| scripted(
        "<tool_call>{\"name\": \"add_todo\", \"arguments\": {\"item\": \"milk\"}}</tool_call>", 0.2)).unwrap();
    check!("mutation templated", out.answer == "Added: milk" && out.generations == 1 && out.tool_calls == 1);
    let mut step = 0;
    let out = run_tool_loop("q", |fb| { step += 1;
        if step == 1 { scripted("<tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>", 0.2) }
        else { scripted(&format!("List: {}", fb.unwrap_or("").trim()), 0.2) } }).unwrap();
    check!("read regen", out.generations == 2 && out.answer.contains("milk"));
    let mut step = 0;
    let out = run_tool_loop("q", |fb| { step += 1;
        if step == 1 { scripted("<tool_call>{\"name\": \"add_todo\", \"arguments\": {\"item\": \"eggs\"}}</tool_call><tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>", 0.2) }
        else { scripted(&format!("Both: {}", fb.unwrap_or("").replace('\n', ";")), 0.2) } }).unwrap();
    check!("mixed batch regenerates finding", out.generations == 2 && out.tool_calls == 2
        && out.answer.contains("Added: eggs"));
    let mut step = 0;
    let out = run_tool_loop("q", |fb| { step += 1;
        match step {
            1 => scripted("<tool_call>{bad</tool_call>", 0.2),
            2 => { assert!(fb.unwrap_or("").contains("bad tool call"));
                   scripted("<tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>", 0.2) }
            _ => scripted("<tool_call>{bad again</tool_call>", 0.2),
        } }).unwrap();
    check!("malformed cumulative across success finding",
        out.malformed == 2 && out.answer.starts_with("Sorry"));
    let mut step = 0;
    let out = run_tool_loop("q", |fb| { step += 1;
        if step == 1 { scripted("<tool_call>{\"name\": \"nope\", \"arguments\": {}}</tool_call>", 0.2) }
        else { scripted(&format!("Said {}", fb.unwrap_or("").trim()), 0.2) } }).unwrap();
    check!("unknown fed back", out.answer.contains("unknown tool"));
    let out = run_tool_loop("q", |_| scripted(
        "<tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>", 0.2)).unwrap();
    check!("iteration cap 3", out.tool_calls == 3 && out.answer.contains("iteration limit"));
    let mut step = 0;
    let batch4 = "<tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>".repeat(4);
    let out = run_tool_loop("q", |_| { step += 1;
        if step <= 2 { scripted("<tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>", 0.2) }
        else if step == 3 { scripted(&batch4, 0.2) }
        else { scripted("<tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>", 0.2) } }).unwrap();
    check!("batch overshoots cap finding", out.tool_calls == 6 && out.answer.contains("iteration limit"));
    let out = run_tool_loop("capital?", |_| scripted("Cardiff.", 0.2)).unwrap();
    check!("low entropy direct", !out.lookup_triggered && out.generations == 1);
    let mut step = 0;
    let out = run_tool_loop("Tell me about the Aberystwyth cliff railway", |fb| { step += 1;
        if step == 1 { scripted("Probably a railway.", 3.5) }
        else { assert!(fb.unwrap_or("").contains("Local knowledge lookup"));
               scripted("It opened in 1896.", 0.3) } }).unwrap();
    check!("high entropy grounded", out.lookup_triggered && out.generations == 2
        && out.citation.as_deref() == Some("Aberystwyth cliff railway")
        && out.answer == "It opened in 1896. [Aberystwyth cliff railway]");
    check!("lookup used original prompt",
        host::knowledge::queries().last().map(|s| s.as_str())
            == Some("Tell me about the Aberystwyth cliff railway"));
    let out = run_tool_loop("zqxjkvb blorple?", |_| scripted("42.", 3.5)).unwrap();
    check!("high entropy no source", out.lookup_triggered && out.answer.contains("I don't know"));
    let mut step = 0;
    let out = run_tool_loop("cliff railway?", |_| { step += 1;
        if step == 1 { scripted("guess", 3.5) } else { scripted("still guessing", 3.5) } }).unwrap();
    check!("grounded once only", out.generations == 2 && out.answer.contains("still guessing"));
    let mut step = 0;
    let out = run_tool_loop("cliff railway?", |_| { step += 1;
        if step == 1 { scripted("guess", 3.5) }
        else { scripted("The Aberystwyth cliff railway opened in 1896.", 0.2) } }).unwrap();
    check!("citation substring no bracket append", !out.answer.contains('['));
    let mut step = 0;
    let out = run_tool_loop("save", |fb| { step += 1;
        if step == 1 { scripted("<tool_call>{\"name\": \"write_note\", \"arguments\": {\"name\": \"x\", \"text\": \"y\"}}</tool_call>", 0.2) }
        else { scripted(&format!("Said {}", fb.unwrap_or("").trim()), 0.2) } }).unwrap();
    check!("default consent denies write_note", out.answer.contains("user declined write_note"));
    let out = run_tool_loop_with_consent("save",
        |_| scripted("<tool_call>{\"name\": \"write_note\", \"arguments\": {\"name\": \"note\", \"text\": \"hi\"}}</tool_call>", 0.2),
        |q| host::knowledge::lookup_chain(q), |_, _| true).unwrap();
    check!("granted write_note templated", out.generations == 1 && out.answer.contains("Saved note NOTE.TXT"));
    let mut step = 0;
    let out = run_tool_loop_with("blorple?", |fb| { step += 1;
        if step == 1 { scripted("42", 3.5) }
        else { assert!(fb.unwrap_or("").contains("Blorple")); scripted("It is 7.", 0.2) } },
        |_| Some((host::knowledge::Passage { title: "Blorple".into(), source: "Wikipedia (online)".into(),
            text: "Blorple is 7.".into(), score: 1000 }, host::knowledge::LookupSource::Online))).unwrap();
    check!("injected online grounded", out.answer == "It is 7. [Blorple]");

    reset();
    host::fs::boot_disk::seed("/TABLE", b"table");
    let mut stream = host::stream::GgufStream::open("/M").unwrap();
    let model = host::transformer::Model::from_parsed(&stream.parsed, 64).unwrap();
    let mut st = host::transformer::RunState::new(&model);
    check!("prefill empty", prefill_ids(&mut stream, &model, &mut st, &[], 5) == Ok(5));
    check!("prefill empty no forward", host::transformer::forwards().is_empty()
        && host::transformer::batches().is_empty());
    let ids: Vec<u32> = (0..10).collect();
    check!("prefill batched end pos", prefill_ids(&mut stream, &model, &mut st, &ids, 0) == Ok(10));
    check!("prefill batches of 4", host::transformer::batches().iter().map(|b| b.0.len()).collect::<Vec<_>>() == vec![4, 4, 2]);
    check!("prefill last flag only final", host::transformer::batches().iter().map(|b| b.2).collect::<Vec<_>>() == vec![false, false, true]);
    host::stream::set_cached(true);
    let mut stream2 = host::stream::GgufStream::open("/M").unwrap();
    check!("prefill cached single", prefill_ids(&mut stream2, &model, &mut st, &[1, 2, 3], 0) == Ok(3)
        && host::transformer::forwards().len() == 3);
    host::transformer::set_fail(true);
    check!("prefill failure mapped", prefill_ids(&mut stream, &model, &mut st, &[1, 2, 3, 4], 0)
        .err().map(|e| e.contains("batched forward failed")).unwrap_or(false));
    host::transformer::set_fail(false);

    reset();
    host::fs::boot_disk::seed("/TABLE", b"table-bytes");
    host::transformer::queue_next(&[0, b'H' as u32, b'i' as u32, 151645]); // first consumed by prefix prefill
    let ans = ask_once("/MODEL", "/TABLE", "hello?").unwrap();
    check!("ask_once answer", ans == "Hi");
    check!("session opened model once", host::stream::opens() == vec!["/MODEL".to_string()]);
    host::transformer::queue_next(&[b'Y' as u32, b'o' as u32, 151645]);
    let ans = ask_once("/MODEL", "/TABLE", "again?").unwrap();
    check!("ask_once reuses session", ans == "Yo" && host::stream::opens().len() == 1);
    check!("resident bytes cached model", resident_bytes() == 1_000_000);
    preload("/MODEL", "/TABLE").unwrap();
    check!("preload same paths no rebuild", host::stream::opens().len() == 1);
    evict_session();
    check!("evict drops resident", resident_bytes() == 0);
    host::transformer::queue_next(&[0, 151645]);
    let ans = ask_once("/MODEL", "/TABLE", "hi").unwrap();
    check!("ask after evict rebuilds, empty answer", ans.is_empty() && host::stream::opens().len() == 2);
    check!("ask missing table error", ask_once("/MODEL", "/NOPE", "hi").is_err());
    check!("failed build leaves no session", resident_bytes() == 0);

    reset();
    host::fs::boot_disk::seed("/TABLE", b"table-bytes");
    host::transformer::queue_next(&[0, b'O' as u32, b'k' as u32, 151645]);
    cmd_ask("ask /MODEL /TABLE what is up?");
    check!("cmd_ask speaks reply", host::piper::spoken() == vec!["Ok".to_string()]);
    cmd_ask("ask /MODEL");
    cmd_ask("ask");
    check!("cmd_ask usage no speak", host::piper::spoken().len() == 1);
    cmd_askreset();
    check!("cmd_askreset drops", resident_bytes() == 0);
    reset();
    cmd_asktoy();
    check!("asktoy dispatched tools", host::tools::calls().len() >= 10);
    reset();
    cmd_dotbench("dotbench");
    check!("dotbench runs", true);
    cmd_dotbench("dotbench /MODEL");
    check!("dotbench batch opens model", host::stream::opens().contains(&"/MODEL".to_string()));

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
