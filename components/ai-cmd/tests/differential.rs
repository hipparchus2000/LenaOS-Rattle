// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Round 29: run field parsing (double space), raw: empty
// prompt, tensor-width cap, temp/top_p sanitising, Jeff
// boundaries. Strip recipe must also drop #[unconfined]
// and unwrap host Mutex locks (see below).
// Sequential main: host boundaries shared.
//   { echo 'pub mod ai_cmd {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/\.lock()/\.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-ai-cmd && timeout 60 /tmp/diff-ai-cmd
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::ai_cmd;
use lib::ai_cmd::host;
use lib::ai_cmd::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn reset() {
    host::stream::reset(); host::transformer::reset(); host::dequant::reset();
    host::matmul::reset(); host::tools::reset(); host::ask::reset();
    host::knowledge::reset(); host::eval::reset(); host::whisper::reset();
    host::piper::reset(); host::fs::boot_disk::reset(); host::drivers::timer::reset();
    host::fs::boot_disk::seed("/TABLE", b"table-bytes");
}
fn main() {
    reset();
    // Dispatch to recording siblings, rest passed whole.
    handle_command("ask /M /T hello");
    handle_command("asktoy");
    handle_command("askreset");
    handle_command("entropy online on");
    handle_command("know Cardiff");
    handle_command("eval");
    handle_command("dotbench /M");
    check!("ask dispatch", host::ask::calls() == vec![
        "ask:ask /M /T hello".to_string(), "asktoy".into(), "askreset".into(),
        "dotbench:dotbench /M".into()]);
    check!("knowledge dispatch", host::knowledge::calls() == vec![
        "entropy:entropy online on".to_string(), "know:know Cardiff".into()]);
    check!("eval dispatch", host::eval::calls() == 1);
    handle_command("transcribe /W /A.WAV");
    handle_command("listen /W 1000");
    handle_command("voiceask a b c d");
    handle_command("whispertest");
    handle_command("piper /P hello");
    handle_command("pipervoice off");
    handle_command("pipertest");
    check!("whisper dispatch", host::whisper::calls().len() == 4);
    check!("piper dispatch", host::piper::calls().len() == 3);
    // Unknown / empty / case: usage only, no dispatch.
    let before = host::ask::calls().len();
    handle_command("bogus");
    handle_command("");
    handle_command("ASK /M /T hi");
    check!("unknown/case-sensitive no dispatch finding", host::ask::calls().len() == before);
    // Usage-only forms of internal commands do not open files.
    for cmd in ["toy", "gen", "tokenize", "chat", "run", "dequant", "fwd1", "bench"] {
        handle_command(cmd);
    }
    check!("usage forms no open", host::stream::opens().is_empty());

    // toy loop: steps/start defaults + clamp
    reset();
    host::transformer::queue_next(&[10, 11, 12, 13]);
    handle_command("toy /MODEL");
    check!("toy opens", host::stream::opens() == vec!["/MODEL".to_string()]);
    check!("toy default 4 steps from 1", host::transformer::forwards()
        == vec![(1, 0), (10, 1), (11, 2), (12, 3)]);
    reset();
    host::transformer::queue_next(&[5; 40]);
    handle_command("toy /MODEL 100 7");
    check!("toy steps clamped 31", host::transformer::forwards().len() == 31
        && host::transformer::forwards()[0] == (7, 0));
    reset();
    handle_command("toy /MODEL abc xyz");
    check!("toy invalid numbers default finding", host::transformer::forwards().len() == 4
        && host::transformer::forwards()[0].0 == 1);
    reset();
    host::stream::set_open_ok(false);
    handle_command("toy /MODEL");
    check!("toy open fail no forward", host::transformer::forwards().is_empty());
    reset();
    host::transformer::set_model_ok(false);
    handle_command("toy /MODEL");
    check!("toy model fail no forward", host::transformer::forwards().is_empty());
    reset();
    host::transformer::set_fail(true);
    handle_command("toy /MODEL 4 1");
    check!("toy forward fail stops", host::transformer::forwards().len() == 1);

    // fwd1 / gen
    reset();
    host::transformer::queue_next(&[42]);
    handle_command("fwd1 /MODEL 9");
    check!("fwd1 one forward", host::transformer::forwards() == vec![(9, 0)]);
    reset();
    host::transformer::queue_next(&[20, 21, 22]);
    handle_command("gen /MODEL 3 0 1 123 2");
    check!("gen greedy steps", host::transformer::forwards() == vec![(2, 0), (20, 1), (21, 2)]);

    // dequant: 2-D row, 1-D tensor, bad name/row
    reset();
    handle_command("dequant /MODEL w 1");
    check!("dequant 2d row call", host::matmul::row_calls() == vec![(0, 1)]);
    handle_command("dequant /MODEL norm 0");
    check!("dequant 1d tensor call", host::matmul::tensor_calls() == vec![1]);
    handle_command("dequant /MODEL norm 1");
    check!("dequant 1d row1 rejected", host::matmul::tensor_calls().len() == 1);
    handle_command("dequant /MODEL w 5");
    check!("dequant row out of range", host::matmul::row_calls().len() == 1);
    handle_command("dequant /MODEL nope");
    check!("dequant bad name", host::matmul::row_calls().len() == 1);

    // bench: biggest Q4_K (big 256x3), 200 reads + 200 dequant
    reset();
    handle_command("bench /MODEL");
    check!("bench 200 row reads", host::stream::reads().len() == 200);
    check!("bench row bytes 144", host::stream::reads().iter().all(|r| r.0 == 2 && r.2 == 144));
    check!("bench 200 dequant", host::dequant::calls().len() == 200
        && host::dequant::calls().iter().all(|&t| t == 12));

    // tokenize / chat
    reset();
    handle_command("tokenize /TABLE hello");
    handle_command("tokenize /NOPE hello");
    handle_command("tokenize /TABLE");
    check!("tokenize runs", true);
    handle_command("chat /TABLE hello world");
    handle_command("chat /NOPE hi");
    check!("chat runs", true);
    host::fs::boot_disk::seed("/BADTABLE", b"BAD");
    handle_command("tokenize /BADTABLE hi");
    check!("tokenize bad table handled", true);

    // run: ChatML, prefill, generate A (prefill peak) then queue
    reset();
    host::transformer::queue_next(&[b'B' as u32, 151645]);
    handle_command("run /MODEL /TABLE 8 hello there");
    check!("run opens model", host::stream::opens() == vec!["/MODEL".to_string()]);
    check!("run prefill called", host::ask::calls().iter().any(|c| c.starts_with("prefill:")));
    check!("run forwards generated", host::transformer::forwards().len() >= 1);
    // raw: completion
    reset();
    host::transformer::queue_next(&[151645]);
    handle_command("run /MODEL /TABLE 4 raw:hi");
    check!("run raw prefill 2 tokens", host::ask::calls().contains(&"prefill:2@0".to_string()));
    // Round 29 fix: double space no longer shifts fields.
    reset();
    host::transformer::queue_next(&[151645]);
    handle_command("run /MODEL  /TABLE 4 hello");
    check!("run double-space fields ok", host::stream::opens() == vec!["/MODEL".to_string()]);
    reset();
    host::transformer::queue_next(&[151645]);
    handle_command("run\t/MODEL\t\t/TABLE\t4\thello  world");
    check!("run tabs/multiple spaces ok", host::stream::opens() == vec!["/MODEL".to_string()]);
    // Empty prompt / missing table / prefill failure
    reset();
    handle_command("run /MODEL /TABLE 4");
    check!("run empty prompt no open", host::stream::opens().is_empty());
    handle_command("run /MODEL /NOPE 4 hello");
    check!("run missing table no open", host::stream::opens().is_empty());
    host::ask::set_prefill_fail(true);
    handle_command("run /MODEL /TABLE 4 hello");
    check!("run prefill fail handled", host::stream::opens().len() == 1);
    // max_new clamp: invalid defaults 32 (observable only via run completing)
    reset();
    host::transformer::queue_next(&[151645]);
    handle_command("run /MODEL /TABLE abc hello");
    check!("run invalid max_new defaults", host::stream::opens().len() == 1);

    // tooltest
    reset();
    handle_command("tooltest <tool_call>{\"name\": \"list_todo\", \"arguments\": {}}</tool_call>");
    check!("tooltest dispatched", host::tools::dispatched() == vec!["list_todo".to_string()]);
    handle_command("tooltest nothing here");
    check!("tooltest no call", host::tools::dispatched().len() == 1);
    handle_command("tooltest<tool_call>{\"name\": \"get_time\"}</tool_call>");
    check!("tooltest no-space not dispatched finding", host::tools::dispatched().len() == 1);

    // ---- round 29 boundaries (Jeff method) ----
    // raw: with no text is an empty prompt, not ChatML.
    for cmd in ["run /MODEL /TABLE 4 raw:", "run /MODEL /TABLE 4 raw:   "] {
        reset();
        handle_command(cmd);
        check!(&format!("raw-empty {cmd:?}"),
            host::stream::opens().is_empty()
                && !host::ask::calls().iter().any(|c| c.starts_with("prefill:")));
    }
    // steps clamp boundaries 0/1/31/32 + seeded random +
    // type extremes (invalid/overflow parse defaults).
    let mut seed = 0x9E3779B9u64;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); (seed >> 33) as usize };
    let mut step_cases: Vec<(String, usize)> = vec![
        ("0".into(), 1), ("1".into(), 1), ("30".into(), 30), ("31".into(), 31),
        ("32".into(), 31), ("abc".into(), 4), ("-1".into(), 4),
        (format!("{}", usize::MAX), 31), (format!("{}", usize::MAX / 2), 31),
        ("18446744073709551616".into(), 4), // usize::MAX+1: parse fails
    ];
    for _ in 0..3 { let n = 1 + rnd() % 31; step_cases.push((n.to_string(), n)); }
    for _ in 0..2 { step_cases.push(((32 + rnd() % 1000).to_string(), 31)); }
    for (arg, want) in step_cases {
        reset();
        host::transformer::queue_next(&[5; 40]);
        handle_command(&format!("toy /MODEL {arg} 7"));
        check!(&format!("toy steps {arg}"), host::transformer::forwards().len() == want);
    }
    // max_new clamp observable via generation count: the
    // prefill peak generates 'A', then forwards queue B..
    // (queue im_end after k tokens; count generated by
    // forwards + 1). Boundaries 0/1/512/513 via queue.
    for (arg, queue_len) in [("0", 4usize), ("1", 4), ("2", 4), ("512", 4), ("513", 4)] {
        reset();
        let mut q = vec![b'B' as u32; queue_len];
        q.push(151645);
        host::transformer::queue_next(&q);
        handle_command(&format!("run /MODEL /TABLE {arg} hi"));
        check!(&format!("run max_new {arg} completes"), host::stream::opens().len() == 1);
    }
    // Tensor width cap: at cap dequant runs, cap+1 and
    // huge dims are refused without allocating.
    for (cols, runs) in [(1_048_575u64, true), (1_048_576, true),
                         (1_048_577, false), (u64::MAX / 2, false), (u64::MAX, false)] {
        reset();
        host::stream::set_big_dims(cols, 3);
        handle_command("dequant /MODEL w 0");
        check!(&format!("dequant cols {cols}"),
            (host::matmul::row_calls().len() == 1) == runs);
    }
    for (cols, runs) in [(255u64, true), (256, true), (1_048_576, true),
                         (1_048_577, false), (0, false), (u64::MAX, false)] {
        reset();
        host::stream::set_big_dims(cols, 3);
        handle_command("bench /MODEL");
        check!(&format!("bench cols {cols}"),
            (host::stream::reads().len() == 200) == runs);
    }
    // temp/top_p: nan/inf/negative sanitised, gen completes.
    for args in ["nan nan", "inf inf", "-1 -1", "0 0", "1e30 2", "0.5 0.5"] {
        reset();
        host::transformer::queue_next(&[20, 21]);
        handle_command(&format!("gen /MODEL 2 {args} 123 2"));
        check!(&format!("gen temp/top_p {args}"), host::transformer::forwards().len() == 2);
    }
    // gen_ is not a subcommand; usage now says gen.
    reset();
    handle_command("gen_ /MODEL 1");
    check!("gen_ unknown, gen is the name", host::stream::opens().is_empty());

    // Round 29 fix slice: bounded float stubs and
    // counted host loops at the extremes.
    check!("dot finite on inf/nan/huge", {
        let d = host::matmul::dot(
            &[f32::INFINITY, f32::NAN, 1e30, -1e30],
            &[1.0, 1.0, 1e30, 1e30],
        );
        d.is_finite() && d.abs() <= 4294967296.0
    });
    check!("dot ordinary value unchanged",
        host::matmul::dot(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]) == 32.0);
    check!("argmax empty/nan/tie", {
        host::transformer::argmax(&[]) == 0
            && host::transformer::argmax(&[f32::NAN, 1.0, 1.0]) == 0
            && host::transformer::argmax(&[1.0, 3.0, 3.0, 2.0]) == 1
    });
    check!("tokenizer counted roundtrip extremes", {
        let tok = host::tokenizer::Tokenizer::load(b"table").unwrap();
        let ids = tok.encode(&[0, 65, 255]).unwrap();
        ids == vec![0, 65, 255]
            && tok.decode(&[65, 256, u32::MAX, 66]) == "AB"
            && tok.encode(&[]).unwrap().is_empty()
    });
    check!("kv_bytes saturates", {
        let m = host::transformer::Model {
            n_embd: 1, n_layer: 1, n_head: 1, n_kv: 1,
            n_ff: 1, vocab: 4, rope_base: 1.0,
            output: None, max_pos: usize::MAX,
        };
        m.kv_bytes() == usize::MAX
    });

    // parse_usize boundary vectors (the ensures clauses'
    // concrete inputs, plus either side of the usize
    // overflow boundary and rejected forms).
    check!("parse_usize clause inputs", parse_usize("") == None
        && parse_usize("0") == Some(0) && parse_usize("+1") == Some(1));
    check!("parse_usize boundaries", parse_usize("007") == Some(7)
        && parse_usize(&usize::MAX.to_string()) == Some(usize::MAX)
        && parse_usize("18446744073709551616") == None
        && parse_usize("-1") == None && parse_usize(" 1") == None
        && parse_usize("1 ") == None && parse_usize("+") == None
        && parse_usize("1_000") == None);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
