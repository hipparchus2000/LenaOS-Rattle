// Differential vectors for src/lib.rt. Round 33 prep
// (UNVERIFIED as Rattle until the proved build runs on the
// VM). Sequential main: SESSION global + host boundaries
// shared. Round 33 bug fixes pinned below: tool cap binds
// per call (was per batch: 4-call batch at tool_calls=2
// ran 6), malformed apology on consecutive malformed
// (was cumulative across a success), non-finite entropy
// fail-closed (was read as low), citation appended unless
// already bracketed at the end (was suppressed by any
// title mention), console display sanitising of model/
// tool text, cmd_ask/dotbench word-boundary + whitespace-
// tolerant parsing, entropy excludes the terminator token,
// prefill refuses past-context up front. Limits kept
// pinned: mixed mutation+read batch regenerates, entropy
// lookup uses the original prompt and grounds once only,
// default consent denies write_note, session reuse keyed
// by model/table paths, failed build leaves no session.
// Boundary method (Jeff): limit-1/limit/limit+1, seeded-
// random scripts, storage-type extremes (batch sizes
// 2/3/4/10, malformed streaks, prefill pos at max_pos).
//   { echo 'pub mod ai_ask {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\)|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/ + Drop//g' -e 's/ + Unconditional//g' -e 's/ where fn() -> T: Unconditional//g' -e 's/self\.0\.lock()/self.0.lock().unwrap()/g' | awk '/pub mod knowledge \{/{h=1} h{gsub(/\.lock\(\)/, ".lock().unwrap()")} {print}'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-ai-ask && timeout 60 /tmp/diff-ai-ask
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
            3 => scripted("<tool_call>{bad again</tool_call>", 0.2),
            _ => scripted("Recovered after all.", 0.2),
        } }).unwrap();
    check!("round33: malformed streak resets on success",
        out.malformed == 2 && out.answer == "Recovered after all.");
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
    check!("round33: batch cap binds per call",
        out.tool_calls == 3 && out.answer.contains("iteration limit")
        && out.answer.contains("3 call(s) not executed"));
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
    check!("round33: citation appended despite mention",
        out.answer.ends_with("[Aberystwyth cliff railway]"));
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

    // ---- Round 33 additions (Jeff boundary method) ----
    reset();
    // Batch-size boundaries against MAX_TOOL_ITERS=3:
    // 2 and 3 mutations run templated, 4 runs 3 + reports
    // 1 skipped; 10 emitted calls are parser-capped to 4,
    // so also 3 run + 1 reported skipped (the parser's
    // silent truncation past 4 is a pinned limit).
    let batch = |n: usize| {
        reset();
        let text = (0..n).map(|i| format!(
            "<tool_call>{{\"name\": \"add_todo\", \"arguments\": {{\"item\": \"b{}\"}}}}</tool_call>", i))
            .collect::<String>();
        run_tool_loop("q", |_| scripted(&text, 0.2)).unwrap()
    };
    let b2 = batch(2);
    let b3 = batch(3);
    let b4 = batch(4);
    let b10 = batch(10);
    check!("round33: batch boundaries 2/3/4/10",
        b2.tool_calls == 2 && !b2.answer.contains("not executed")
        && b3.tool_calls == 3 && !b3.answer.contains("not executed")
        && b4.tool_calls == 3
        && b4.answer.contains("1 call(s) not executed")
        && b10.tool_calls == 3
        && b10.answer.contains("1 call(s) not executed"));
    // Non-finite entropy is high, fail-closed: NaN and inf
    // with no local source disclose uncertainty.
    reset();
    let nan_out = run_tool_loop("zqxjkvb blorple?",
        |_| scripted("42.", f32::NAN)).unwrap();
    let inf_out = run_tool_loop("zqxjkvb blorple?",
        |_| scripted("42.", f32::INFINITY)).unwrap();
    check!("round33: nan/inf entropy fail-closed",
        nan_out.lookup_triggered
        && nan_out.answer.contains("I don't know")
        && inf_out.lookup_triggered
        && inf_out.answer.contains("I don't know"));
    // Prefill context boundaries (host model max_pos=64):
    // end exactly at 64 ok, 65 refused, usize::MAX refused
    // without overflow.
    reset();
    host::fs::boot_disk::seed("/TABLE", b"table");
    let mut stream3 = host::stream::GgufStream::open("/M").unwrap();
    let model3 = host::transformer::Model::from_parsed(
        &stream3.parsed, 64).unwrap();
    let mut st3 = host::transformer::RunState::new(&model3);
    check!("round33: prefill context boundary",
        prefill_ids(&mut stream3, &model3, &mut st3,
                    &[1, 2, 3, 4], 60) == Ok(64)
        && prefill_ids(&mut stream3, &model3, &mut st3,
                       &[1, 2, 3, 4], 61).is_err()
        && prefill_ids(&mut stream3, &model3, &mut st3,
                       &[1], usize::MAX).is_err()
        && prefill_ids(&mut stream3, &model3, &mut st3,
                       &[], 64) == Ok(64));
    // cmd_ask whitespace-tolerant, word-boundary checked.
    reset();
    host::fs::boot_disk::seed("/TABLE", b"table-bytes");
    host::transformer::queue_next(&[0, b'O' as u32, b'k' as u32, 151645]);
    cmd_ask("ask  /MODEL   /TABLE   what is up?");
    check!("round33: cmd_ask double spaces",
        host::piper::spoken() == vec!["Ok".to_string()]);
    cmd_ask("askfoo /MODEL /TABLE hi");
    check!("round33: cmd_ask word boundary",
        host::piper::spoken().len() == 1);
    cmd_askreset();
    // Seeded-random generator scripts always terminate with
    // tool_calls <= MAX_TOOL_ITERS and bounded generations.
    reset();
    let scripts = [
        "plain answer",
        "<tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>",
        "<tool_call>{bad</tool_call>",
        "<tool_call>{\"name\": \"add_todo\", \"arguments\": {\"item\": \"x\"}}{\"name\": \"add_todo\", \"arguments\": {\"item\": \"y\"}}</tool_call>",
        "<tool_call>{\"name\": \"nope\", \"arguments\": {}}</tool_call>",
    ];
    let mut seed = 0x1234567u32;
    let mut fuzz_ok = true;
    for _ in 0..300 {
        let mut pick = || {
            seed ^= seed << 13; seed ^= seed >> 17;
            seed ^= seed << 5;
            scripts[(seed % scripts.len() as u32) as usize]
        };
        let out = run_tool_loop("q", |_| {
            let t = pick();
            scripted(t, 0.2)
        }).unwrap();
        fuzz_ok &= out.tool_calls <= 3 && out.generations <= 10;
    }
    check!("round33: seeded script fuzz bounded", fuzz_ok);

    // ---- Round 33 fix additions (28-error log) ----
    // Host entropy mirrors ai-knowledge: non-finite rows
    // report infinite entropy (was confident (0,1) in the
    // stub), flat/peaked maths unchanged, acc mean finite.
    reset();
    let (h_nan, top_nan) = host::knowledge::entropy_of_logits(
        &[f32::NAN, 0.0]);
    let (h_inf, _) = host::knowledge::entropy_of_logits(
        &[f32::INFINITY, 0.0]);
    let (h_empty, _) = host::knowledge::entropy_of_logits(&[]);
    let (h_flat2, top_flat2) = host::knowledge::entropy_of_logits(
        &[0.0, 0.0, 0.0, 0.0]);
    check!("r33fix: entropy non-finite fail-closed",
        h_nan.is_infinite() && top_nan == 0.0
        && h_inf.is_infinite() && h_empty.is_infinite()
        && (h_flat2 - 1.386).abs() < 0.01 && top_flat2 > 0.24);
    let mut acc = host::knowledge::EntropyAcc::new();
    acc.push_logits(&[10.0, 0.0, 0.0, 0.0]);
    acc.push_logits(&[0.0, 0.0, 0.0, 0.0]);
    let stats = acc.finish();
    check!("r33fix: entropy acc finish",
        stats.tokens == 2 && stats.mean_entropy > 0.6
        && stats.mean_entropy < 0.8 && stats.max_entropy > 1.3
        && stats.mean_top_prob > 0.5);
    let mut acc_nan = host::knowledge::EntropyAcc::new();
    acc_nan.push_logits(&[f32::NAN]);
    check!("r33fix: entropy acc nan mean infinite",
        acc_nan.finish().mean_entropy.is_infinite());
    // argmax: empty, NaN-first, tie keeps first.
    check!("r33fix: argmax boundaries",
        host::transformer::argmax(&[]) == 0
        && host::transformer::argmax(&[f32::NAN, 5.0]) == 0
        && host::transformer::argmax(&[1.0, 3.0, 3.0, 2.0]) == 1);
    // kv_bytes saturates instead of wrapping.
    let big = host::transformer::Model {
        n_embd: 0, n_layer: usize::MAX, n_head: 0, n_kv: 2,
        n_ff: 0, vocab: 0, rope_base: 0.0, output: None,
        max_pos: usize::MAX,
    };
    check!("r33fix: kv_bytes saturating",
        big.kv_bytes() == usize::MAX);
    // Tokenizer decode drops ids past u8 (no wrap).
    let tok = host::tokenizer::Tokenizer::load(b"x").unwrap();
    check!("r33fix: decode drops wide ids",
        tok.decode(&[65, 256, 66, u32::MAX]) == "AB");
    // Brace-flood tool arguments: depth saturates, no
    // panic, call still parses or cleanly does not.
    reset();
    let flood = format!(
        "<tool_call>{{\"name\": \"list_todo\", \"arguments\": {}}}</tool_call>",
        "{".repeat(10000));
    let calls = host::tools::parse_tool_calls(&flood);
    check!("r33fix: brace flood no panic", calls.len() <= 1);
    // Timer saturates at u64::MAX (deadline/kicks too).
    host::drivers::timer::set_elapsed_ms(u64::MAX);
    check!("r33fix: timer saturating",
        host::drivers::timer::ticks() == u64::MAX);
    host::drivers::timer::watchdog_kick();
    check!("r33fix: watchdog kick counts",
        host::drivers::timer::kicks() >= 1);
    reset();

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
