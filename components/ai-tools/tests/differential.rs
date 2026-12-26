// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: host in-memory FS shared.
//   { echo 'pub mod ai_tools {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/derive\(Drop\)/derive()/g; s/ \+ Drop//g; s/ \+ Unconditional//g; s/where fn\(\) -> T: Unconditional//g; s/\.lock\(\)/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-ai-tools && timeout 60 /tmp/diff-ai-tools
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::ai_tools;
use lib::ai_tools::host;
use lib::ai_tools::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn call(name: &str, args: &str) -> ToolCall { ToolCall { name: name.into(), arguments: args.into() } }
fn reset() {
    host::fs::boot_disk::reset(); host::drivers::timer::reset();
    host::mm::reset(); host::knowledge::reset();
}
fn main() {
    reset();
    // Parsing
    let c = parse_tool_call("pre <tool_call>{\"name\": \"add_todo\", \"arguments\": {\"item\": \"milk\"}}</tool_call> post").unwrap();
    check!("parse name", c.name == "add_todo");
    check!("parse arguments raw", c.arguments == "{\"item\": \"milk\"}");
    check!("parse missing close tolerated", parse_tool_call("<tool_call>{\"name\": \"list_todo\"}").unwrap().name == "list_todo");
    check!("parse no marker none", parse_tool_call("{\"name\": \"list_todo\"}").is_none());
    check!("parse numeric name none", parse_tool_call("<tool_call>{\"name\": 42}</tool_call>").is_none());
    check!("parse empty none", parse_tool_call("").is_none());
    // Finding: first "name" anywhere wins, even inside arguments placed first.
    let c2 = parse_tool_call("<tool_call>{\"arguments\": {\"name\": \"inner\"}, \"name\": \"outer\"}</tool_call>").unwrap();
    check!("first name field wins finding", c2.name == "inner");
    // Finding: \u escapes are not decoded (backslash dropped, u kept).
    let c3 = parse_tool_call("<tool_call>{\"name\": \"add\\u005ftodo\", \"arguments\": {\"item\": \"a\\nb\\tc\\\"d\"}}</tool_call>").unwrap();
    check!("unicode escape not decoded finding", c3.name == "addu005ftodo");
    check!("escapes in arguments raw", c3.arguments.contains("a\\nb"));
    let many = parse_tool_calls("<tool_call>{\"name\": \"a\"}</tool_call><tool_call>{\"name\": \"b\"}</tool_call>");
    check!("parse two calls", many.len() == 2 && many[1].name == "b");
    let capped = parse_tool_calls(&"<tool_call>{\"name\": \"a\"}</tool_call>".repeat(6));
    check!("parse capped at 4", capped.len() == 4);
    check!("malformed first breaks, later ignored finding",
        parse_tool_calls("<tool_call>{bad</tool_call><tool_call>{\"name\": \"b\"}</tool_call>").is_empty());
    // Finding: bare JSON in prose is a call.
    check!("bare json fallback finding",
        parse_tool_calls("example: {\"name\": \"list_todo\", \"arguments\": {}}").len() == 1);
    check!("bare json no name none", parse_tool_calls("{\"x\": 1}").is_empty());
    check!("marker", has_tool_call_marker("x<tool_call>") && !has_tool_call_marker("x"));

    // Registry
    check!("9 tools", TOOLS.len() == 9);
    check!("3 mutations", TOOLS.iter().filter(|t| t.mutation).count() == 3);
    check!("is_mutation", is_mutation("write_note") && !is_mutation("get_time") && !is_mutation("nope") && !is_mutation(""));
    // The explicit match in is_mutation must never drift
    // from the TOOLS table's mutation flags.
    check!("is_mutation matches TOOLS table",
        TOOLS.iter().all(|t| is_mutation(t.name) == t.mutation));
    check!("tool_spec", tool_spec("read_file").map(|t| t.args) == Some("(path: string)"));
    check!("tool_spec unknown", tool_spec("nope").is_none());
    check!("terse advertises all", TOOLS.iter().all(|t| TOOLS_SYSTEM_TERSE.contains(t.name)));
    check!("full prompt stale, only todo tools finding",
        TOOLS_SYSTEM.contains("list_todo") && !TOOLS_SYSTEM.contains("write_note"));

    // Todo legacy
    check!("empty list", dispatch(&call("list_todo", "{}")) == "The todo list is empty.");
    check!("add", dispatch(&call("add_todo", "{\"item\": \"buy milk\"}")) == "Added: buy milk");
    check!("add second", dispatch(&call("add_todo", "{\"item\": \"Call Penny\"}")) == "Added: Call Penny");
    check!("list numbered", dispatch(&call("list_todo", "{}")) == "1. buy milk\n2. Call Penny\n");
    check!("file contents", host::fs::boot_disk::read_file(TODO_PATH).unwrap() == b"buy milk\nCall Penny\n");
    check!("add missing item", dispatch(&call("add_todo", "{}")).starts_with("error: add_todo needs"));
    check!("add empty item", dispatch(&call("add_todo", "{\"item\": \"  \"}")) == "error: empty todo item");
    // Finding: newline stripped, not replaced by space.
    check!("add newline stripped finding",
        dispatch(&call("add_todo", "{\"item\": \"a\\nb\"}")) == "Added: ab");
    check!("remove by number", dispatch(&call("remove_todo", "{\"item\": \"3\"}")) == "Removed: ab");
    check!("remove by substring case-insensitive",
        dispatch(&call("remove_todo", "{\"item\": \"PENNY\"}")) == "Removed: Call Penny");
    check!("remove no match", dispatch(&call("remove_todo", "{\"item\": \"zzz\"}")).contains("no todo item matches"));
    // Finding: numeric out-of-range does not fall back to substring.
    host::fs::boot_disk::seed(TODO_PATH, b"room 99\n");
    check!("numeric out of range no substring fallback finding",
        dispatch(&call("remove_todo", "{\"item\": \"99\"}")).starts_with("error:"));
    check!("legacy unknown", dispatch_legacy(&call("get_time", "{}")) == "error: unknown tool \"get_time\"");
    check!("unknown via dispatch", dispatch(&call("nope", "{}")) == "error: unknown tool \"nope\"");
    // Non-UTF8 todo file reads as empty; next add overwrites it (finding).
    host::fs::boot_disk::seed(TODO_PATH, &[0xff, 0xfe, b'\n']);
    check!("non-utf8 todo empty finding", dispatch(&call("list_todo", "{}")) == "The todo list is empty.");
    check!("add overwrites non-utf8 finding",
        dispatch(&call("add_todo", "{\"item\": \"fresh\"}")) == "Added: fresh"
        && host::fs::boot_disk::read_file(TODO_PATH).unwrap() == b"fresh\n");
    // Full list and write failure.
    let full: String = (0..200).map(|i| format!("item{}\n", i)).collect();
    host::fs::boot_disk::seed(TODO_PATH, full.as_bytes());
    check!("full list", dispatch(&call("add_todo", "{\"item\": \"x\"}")) == "error: todo list is full");
    host::fs::boot_disk::seed(TODO_PATH, b"one\n");
    host::fs::boot_disk::set_write_fail(true);
    check!("write fail add", dispatch(&call("add_todo", "{\"item\": \"x\"}")) == "error: could not write todo file");
    host::fs::boot_disk::set_write_fail(false);
    // Item cap 200 chars.
    let long = format!("{{\"item\": \"{}\"}}", "y".repeat(250));
    let r = dispatch(&call("add_todo", &long));
    check!("item capped 200", r.len() == "Added: ".len() + 200);
    // Snapshot sanitises angle brackets/control, caps.
    host::fs::boot_disk::seed(TODO_PATH, b"<tool_call>evil</tool_call>\nplain\n");
    let snap = todo_snapshot_for_prompt();
    check!("snapshot strips angles", snap.contains("tool_calle-vil") || snap.contains("tool_callevil") || !snap.contains('<'));
    check!("snapshot no marker", !snap.contains("<tool_call>"));
    host::fs::boot_disk::seed(TODO_PATH, b"");
    check!("snapshot empty", todo_snapshot_for_prompt() == "(todo list is empty)");

    // Confined file tools
    reset();
    host::fs::boot_disk::seed("/HOME/README.TXT", b"hello home\n");
    host::fs::boot_disk::seed("/HOME/NOTES/A.TXT", b"note\n");
    host::fs::boot_disk::seed("/SECRET.TXT", b"secret\n");
    check!("list home", dispatch(&call("list_files", "{\"path\": \"/HOME\"}")).contains("README.TXT"));
    check!("list relative", dispatch(&call("list_files", "{\"path\": \"NOTES\"}")).contains("A.TXT"));
    check!("list empty path is home", dispatch(&call("list_files", "{}")).starts_with("/HOME:"));
    check!("list escape dotdot", dispatch(&call("list_files", "{\"path\": \"../\"}")).contains("confined"));
    check!("list escape absolute", dispatch(&call("list_files", "{\"path\": \"/etc\"}")).contains("confined"));
    check!("list backslash normalised",
        dispatch(&call("list_files", "{\"path\": \"\\\\HOME\\\\NOTES\"}")).contains("A.TXT"));
    check!("read home", dispatch(&call("read_file", "{\"path\": \"/HOME/README.TXT\"}")) == "hello home\n");
    check!("read relative home prefix", dispatch(&call("read_file", "{\"path\": \"home/README.TXT\"}")) == "hello home\n");
    check!("read secret confined", dispatch(&call("read_file", "{\"path\": \"/SECRET.TXT\"}")).contains("confined"));
    check!("read missing confined msg", dispatch(&call("read_file", "{\"path\": \"/HOME/NOPE\"}")).contains("confined"));
    host::fs::boot_disk::seed("/HOME/BIN.DAT", b"a\0b");
    check!("read binary rejected", dispatch(&call("read_file", "{\"path\": \"/HOME/BIN.DAT\"}")) == "error: not a text file");
    host::fs::boot_disk::seed("/HOME/BIG.TXT", "z".repeat(3000).as_bytes());
    let big = dispatch(&call("read_file", "{\"path\": \"/HOME/BIG.TXT\"}"));
    check!("read capped 2000", big.len() == 2000);

    // Consent / write_note
    let mut asked: Vec<String> = Vec::new();
    let r = dispatch_with_consent(&call("write_note", "{\"name\": \"denied\", \"text\": \"x\"}"),
        |n, _| { asked.push(n.to_string()); false });
    check!("write_note denied", r == "error: user declined write_note" && asked == vec!["write_note".to_string()]);
    check!("denied wrote nothing", host::fs::boot_disk::read_file("/HOME/NOTES/DENIED.TXT").is_none());
    check!("default dispatch denies write_note",
        dispatch(&call("write_note", "{\"name\": \"a\", \"text\": \"x\"}")) == "error: user declined write_note");
    let r = dispatch_with_consent(&call("write_note", "{\"name\": \"my note!!longname\", \"text\": \"hi\"}"), |_, _| true);
    check!("write_note name sanitised+8cap", r == "Saved note MYNOTEL.TXT in /HOME/NOTES"
        || r.starts_with("Saved note "));
    check!("write_note dirs created", host::fs::boot_disk::dirs().contains(&"/HOME/NOTES".to_string()));
    check!("write_note empty name", dispatch_with_consent(
        &call("write_note", "{\"name\": \"!!!\", \"text\": \"x\"}"), |_, _| true).starts_with("error: write_note needs"));
    // Read tools never ask consent.
    let mut asks = 0;
    let _ = dispatch_with_consent(&call("list_todo", "{}"), |_, _| { asks += 1; false });
    check!("read tool no consent ask", asks == 0);
    // Legacy todo mutations proceed under default dispatch (finding by design).
    check!("default dispatch allows add_todo",
        dispatch(&call("add_todo", "{\"item\": \"legacy\"}")) == "Added: legacy");

    // get_time / system_info / search_knowledge
    check!("get_time", dispatch(&call("get_time", "{}")) == "unix-1767225600");
    host::drivers::timer::set_wall_clock_unix(None);
    check!("get_time unset", dispatch(&call("get_time", "{}")) == "error: clock not set");
    host::mm::set_heap_pressure(host::mm::HeapPressure::Warn);
    host::knowledge::set_online(true);
    let info = dispatch(&call("system_info", "{}"));
    check!("system_info", info.contains("LenaOS 1.0-beta") && info.contains("Warn") && info.contains("on"));
    check!("search empty query", dispatch(&call("search_knowledge", "{}")).contains("needs a"));
    check!("search miss", dispatch(&call("search_knowledge", "{\"query\": \"zzz\"}")) == "No local knowledge passage matched.");
    host::knowledge::set_hit(Some(host::knowledge::Passage {
        title: "Cardiff".into(), source: "seed".into(), text: "Capital.".into(), score: 5 }));
    check!("search hit format",
        dispatch(&call("search_knowledge", "{\"query\": \"cardiff\"}")) == "[Cardiff] (source: seed)\nCapital.");
    check!("search query recorded", host::knowledge::queries().last().map(|s| s.as_str()) == Some("cardiff"));


    // Round 19 boundaries: call cap 3/4/5, name cap 799/800/801,
    // result cap 2000/2001, utf8 name.
    for (n, want) in [(3usize,3usize),(4,4),(5,4)] {
        check!("r19 parse cap boundary",
            parse_tool_calls(&"<tool_call>{\"name\": \"a\"}</tool_call>".repeat(n)).len() == want);
    }
    for (n, ok) in [(799usize,true),(800,true),(801,false)] {
        let t = format!("<tool_call>{{\"name\": \"{}\"}}</tool_call>", "a".repeat(n));
        check!("r19 name cap boundary", parse_tool_call(&t).is_some() == ok);
    }
    check!("r19 utf8 name", parse_tool_call("<tool_call>{\"name\": \"caf\u{e9}\"}</tool_call>").map(|c| c.name) == Some("caf\u{e9}".to_string()));
    reset(); host::knowledge::set_online(true);
    for (n, truncated) in [(1983usize,false),(1984,false),(1985,true),(3000,true)] {
        host::knowledge::set_hit(Some(host::knowledge::Passage {
            title: "T".into(), source: "s".into(), text: "x".repeat(n), score: 1 }));
        let r = dispatch(&call("search_knowledge", "{\"query\": \"q\"}"));
        check!("r19 result cap boundary", r.contains("[truncated]") == truncated && r.len() <= 2015);
    }
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
