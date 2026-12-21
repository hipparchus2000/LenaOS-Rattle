// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-worked from the source policy
// (schedule specs, /JOBS.TXT store, coalescing tick,
// allowlisted-tool inference jobs) plus as-is behaviour.
// The D3 host boundary (stub disk, settable wall clock,
// recording broker, canned ask_once) is inside src/lib.rt
// itself. Tests are one sequential main: the job cache,
// RUNNING flag and tick throttle are global, as in the
// source; reload_after_restore is used to re-seed the
// cache from a crafted /JOBS.TXT between phases, and the
// Round 30: bit-7 spec panic, mutate-before-save
// ghosts, id wrap, log-cap wipe and u64 overflows
// fixed both sides; pins updated. The
// ask_once-panic phase runs last because it leaves
// RUNNING set. Findings pinned: handle_command and every
// CRUD/run entry point have no authorisation check;
// add/update/delete/enable/set-model mutate in memory
// before save, so a failed write returns Err yet the
// change stands; run-now runs disabled jobs; a panic in
// execute leaves RUNNING set forever; load() enforces no
// job cap, length caps or id uniqueness (duplicate ids
// load, delete removes all of them); spec() panics on an
// AtTime days mask with bit 7 and emits unparseable
// specs for days=0/Every(0)/hour 25; once-in-the-past and
// once +0s jobs stay enabled with next_run 0 and never
// fire; 2026-02-31 rolls into March; %XX unescaping
// mojibakes non-ASCII bytes; append_log writes without
// the system broker save() uses. NOT run against Rattle.
//   { echo 'pub mod scheduler {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-scheduler \
//     && timeout 60 /tmp/diff-scheduler
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::scheduler;
use lib::scheduler::host;
use lib::scheduler::*;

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

const NOW: u64 = 1797778800; // Sun 2026-12-20 15:00 UTC

fn disk_write(path: &str, text: &str) {
    host::fs::boot_disk::write_file(path, text.as_bytes());
}
fn disk_read(path: &str) -> String {
    host::fs::boot_disk::read_file(path)
        .map(|d| String::from_utf8_lossy(&d).into_owned())
        .unwrap_or_default()
}
fn reseed(jobs_txt: &str) {
    disk_write(JOBS_PATH, jobs_txt);
    reload_after_restore();
}

fn main() {
    // ---- pure schedule parsing ----
    check!("every 1h", Schedule::parse("every 1h", NOW) == Ok(Schedule::Every(3600)));
    check!("every 5s floor ok", Schedule::parse("every 5s", NOW) == Ok(Schedule::Every(5)));
    check!("every 4s err", Schedule::parse("every 4s", NOW).is_err());
    check!("every 0s err", Schedule::parse("every 0s", NOW).is_err());
    check!("every 366d ok", Schedule::parse("every 366d", NOW).is_ok());
    check!("every 367d err", Schedule::parse("every 367d", NOW).is_err());
    check!("every bad unit", Schedule::parse("every 1w", NOW).is_err());
    check!("every huge mul", Schedule::parse("every 999999999999999999d", NOW).is_err());
    check!("case/space folded", Schedule::parse("  EVERY 30M ", NOW) == Ok(Schedule::Every(1800)));
    check!("daily", Schedule::parse("daily 07:30", NOW)
        == Ok(Schedule::AtTime { days: 0x7F, hour: 7, minute: 30 }));
    check!("weekdays", Schedule::parse("weekdays 07:30", NOW)
        == Ok(Schedule::AtTime { days: 0x1F, hour: 7, minute: 30 }));
    check!("weekly mon", Schedule::parse("weekly mon 07:30", NOW)
        == Ok(Schedule::AtTime { days: 1, hour: 7, minute: 30 }));
    check!("weekly sun", Schedule::parse("weekly sun 07:30", NOW)
        == Ok(Schedule::AtTime { days: 64, hour: 7, minute: 30 }));
    check!("day set", Schedule::parse("mon,wed,fri 07:30", NOW)
        == Ok(Schedule::AtTime { days: 0b0010101, hour: 7, minute: 30 }));
    check!("day set dup", Schedule::parse("mon,mon 07:30", NOW)
        == Ok(Schedule::AtTime { days: 1, hour: 7, minute: 30 }));
    check!("bad day", Schedule::parse("weekly funday 07:30", NOW).is_err());
    check!("bad hour", Schedule::parse("daily 24:00", NOW).is_err());
    check!("bad minute", Schedule::parse("daily 07:60", NOW).is_err());
    check!("hhmm loose", Schedule::parse("daily 7:5", NOW).is_ok());
    check!("hhmm plus", Schedule::parse("daily +7:05", NOW).is_ok());
    check!("hhmm seconds err", Schedule::parse("daily 07:05:09", NOW).is_err());
    check!("once rel", Schedule::parse("once +2h", NOW) == Ok(Schedule::Once(NOW + 7200)));
    check!("once +0s", Schedule::parse("once +0s", NOW) == Ok(Schedule::Once(NOW)));
    check!("once abs", Schedule::parse("once 2026-12-15 07:30", NOW)
        == Ok(Schedule::Once(1797319800)));
    // 2026-02-31 is accepted and rolls into 3 March.
    check!("feb31 rolls", Schedule::parse("once 2026-02-31 07:30", NOW)
        == Ok(Schedule::Once(1772523000)));
    check!("date extra part ignored", Schedule::parse("once 2026-12-15-99 07:30", NOW).is_ok());
    check!("year range", Schedule::parse("once 2024-12-15 07:30", NOW).is_err());
    check!("month range", Schedule::parse("once 2026-13-15 07:30", NOW).is_err());
    check!("unknown spec", Schedule::parse("whenever", NOW).is_err());
    check!("empty spec", Schedule::parse("", NOW).is_err());

    // ---- spec / describe round-trips and crafted values ----
    for s in ["every 30m", "every 1h", "every 2d", "every 90s",
              "daily 07:30", "weekdays 07:30", "weekly mon 07:30",
              "mon,wed,fri 07:30", "once 2026-12-15 07:30"] {
        let parsed = Schedule::parse(s, NOW).unwrap();
        check!("spec roundtrip", parsed.spec() == s);
        check!("spec reparse", Schedule::parse(&parsed.spec(), NOW) == Ok(parsed));
    }
    check!("relative canonicalises",
        Schedule::parse("once +2h", NOW).unwrap().spec() == "once 2026-12-20 17:00");
    check!("describe 1h", Schedule::Every(3600).describe() == "every 1 hour(s)");
    check!("describe daily", Schedule::parse("daily 07:30", NOW).unwrap().describe() == "daily 07:30");
    // Crafted pub values: unparseable specs, and a panic.
    check!("every0 spec", Schedule::Every(0).spec() == "every 0d");
    check!("every0 unparseable", Schedule::parse(&Schedule::Every(0).spec(), NOW).is_err());
    let days0 = Schedule::AtTime { days: 0, hour: 7, minute: 30 };
    check!("days0 spec", days0.spec() == " 07:30");
    check!("days0 unparseable", Schedule::parse(&days0.spec(), NOW).is_err());
    let hour25 = Schedule::AtTime { days: 0x7F, hour: 25, minute: 0 };
    check!("hour25 unparseable", Schedule::parse(&hour25.spec(), NOW).is_err());
    // Round 30 fix: bit 7 is masked, no DAY_NAMES[7] panic.
    let bit7 = Schedule::AtTime { days: 0x80, hour: 7, minute: 30 };
    check!("bit7 spec masked", bit7.spec() == " 07:30");
    let bit7mon = Schedule::AtTime { days: 0x81, hour: 7, minute: 30 };
    check!("bit7+mon spec", bit7mon.spec() == "weekly mon 07:30");
    // Jeff boundary/type-extreme values (round 30):
    // saturating anchors at u64::MAX, halfway points.
    check!("once rel saturates",
        Schedule::parse("once +2h", u64::MAX) == Ok(Schedule::Once(u64::MAX)));
    check!("once rel max-7199",
        Schedule::parse("once +2h", u64::MAX - 7201) == Ok(Schedule::Once(u64::MAX - 1)));
    check!("every next saturates",
        Schedule::Every(u64::MAX).next_after(NOW) == Some(u64::MAX));
    check!("every next half",
        Schedule::Every(3600).next_after(u64::MAX / 2) == Some(u64::MAX / 2 + 3600));
    check!("daily next at max no panic",
        Schedule::AtTime { days: 0x7F, hour: 23, minute: 59 }.next_after(u64::MAX).is_none());
    check!("civil max capped", civil(u64::MAX).0 <= 10184);
    check!("civil half", civil(u64::MAX / 2).0 <= 10184);
    for (y, m, d) in [(2025, 1, 1), (2026, 2, 28), (2028, 2, 29), (2100, 12, 31)] {
        let s = format!("once {:04}-{:02}-{:02} 07:30", y, m, d);
        check!("date boundary roundtrip",
            Schedule::parse(&s, NOW).unwrap().spec() == s);
    }

    // ---- next_after ----
    check!("every next", Schedule::Every(3600).next_after(NOW) == Some(NOW + 3600));
    check!("once future", Schedule::Once(NOW + 5).next_after(NOW) == Some(NOW + 5));
    check!("once past none", Schedule::Once(NOW - 5).next_after(NOW) == None);
    check!("once == now none", Schedule::Once(NOW).next_after(NOW) == None);
    // Sun 15:00: daily 07:30 -> Mon; daily 16:00 -> today.
    check!("daily next", Schedule::parse("daily 07:30", NOW).unwrap().next_after(NOW)
        == Some(1797838200));
    check!("daily today", Schedule::parse("daily 16:00", NOW).unwrap().next_after(NOW)
        == Some(NOW + 3600));
    check!("weekdays from sun", Schedule::parse("weekdays 07:30", NOW).unwrap().next_after(NOW)
        == Some(1797838200));
    check!("weekly sun past time", Schedule::parse("weekly sun 07:30", NOW).unwrap().next_after(NOW)
        == Some(1798356600));
    check!("dayset next", Schedule::parse("mon,wed,fri 07:30", NOW).unwrap().next_after(NOW)
        == Some(1797838200));
    check!("days0 never", days0.next_after(NOW) == None);

    // ---- civil / fmt_time ----
    check!("civil now", civil(NOW) == (2026, 12, 20, 15, 0));
    check!("civil epoch", civil(0) == (1970, 1, 1, 0, 0));
    check!("fmt never", fmt_time(0) == "never");
    check!("fmt now", fmt_time(NOW) == "2026-12-20 15:00");

    // ---- clock gating ----
    host::fs::boot_disk::reset();
    host::drivers::timer::reset();
    host::platform::permissions::reset();
    host::ai::ask::reset();
    check!("clock none", clock_status().contains("not set"));
    check!("add no clock err", add_job("x", "every 1h", "hi").is_err());
    check!("update no clock err", update_job(1, "x", "every 1h", "hi").is_err());
    host::drivers::timer::set_wall(Some(NOW), false);
    check!("clock untrusted", clock_status().contains("untrusted"));
    host::drivers::timer::set_wall(Some(NOW), true);
    check!("clock trusted", clock_status().contains("(trusted)"));

    // ---- load(): crafted file, first touch of the cache ----
    // dup id 5 twice, id parse-fail -> 0, enabled "yes" -> false,
    // malformed + bad-schedule lines skipped, extra field ignored,
    // %C3%A9 name mojibakes, relative once re-anchors at load.
    let crafted = "# lenaos-jobs v1\n\
        5\tfirst\t1\tevery 1h\t/QWEN.GGUF\t/TOKENS.BIN\tp1\t0\t0\t0\tnever run\t\n\
        5\tsecond\tyes\tdaily 07:30\tm\tt\tp2\t0\t0\t3\tok\tr\textra\n\
        xx\tbadid\t1\tevery 30m\tm\tt\tp3\t0\t0\t0\tnever run\t\n\
        9\tcaf%C3%A9\t1\tonce +2h\tm\tt\tp4\t0\t0\t0\tnever run\t\n\
        short\tline\n\
        10\tbad\t1\twhenever\tm\tt\tp5\t0\t0\t0\tnever run\t\n";
    disk_write(JOBS_PATH, crafted);
    let jobs = list_jobs();
    check!("load count", jobs.len() == 4);
    check!("load dup ids kept", jobs.iter().filter(|j| j.id == 5).count() == 2);
    check!("load bad id 0", jobs.iter().any(|j| j.id == 0 && j.name == "badid"));
    check!("load enabled yes=false",
        jobs.iter().find(|j| j.name == "second").map(|j| j.enabled) == Some(false));
    check!("load mojibake name",
        jobs.iter().any(|j| j.name == "caf\u{c3}\u{a9}"));
    check!("load relative reanchored",
        jobs.iter().find(|j| j.id == 9).map(|j| j.schedule)
            == Some(Schedule::Once(NOW + 7200)));
    // Delete removes BOTH duplicates.
    check!("delete dup ok", delete_job(5).is_ok());
    check!("both dups gone", list_jobs().iter().filter(|j| j.id == 5).count() == 0);
    check!("delete missing err", delete_job(5).is_err());

    // ---- add / caps / clean ----
    reseed("# lenaos-jobs v1\n");
    check!("reseed empty", list_jobs().is_empty());
    let j = add_job("", "every 1h", "  summarise todo  ").unwrap();
    check!("add id 1", j.id == 1);
    check!("add default name", j.name == "job1");
    check!("add prompt trimmed", j.prompt == "summarise todo");
    check!("add next", j.next_run == NOW + 3600);
    check!("add defaults", j.model == DEFAULT_MODEL && j.table == DEFAULT_TABLE);
    check!("add persisted", disk_read(JOBS_PATH).contains("every 1h"));
    check!("save caller system",
        host::fs::boot_disk::last_write_caller()
            == Some(host::fs::boot_disk::WriteCaller::System));
    check!("broker used on save", host::platform::permissions::entries() >= 1);
    check!("add empty prompt err", add_job("x", "every 1h", "  \t ").is_err());
    check!("add bad spec err", add_job("x", "whenever", "hi").is_err());
    let long_name = "n".repeat(60);
    let long_prompt = "p".repeat(600);
    let j2 = add_job(&long_name, "daily 07:30", &long_prompt).unwrap();
    check!("name capped 40", j2.name.chars().count() == 40);
    check!("prompt capped 500", j2.prompt.chars().count() == 500);
    // Past one-off: enabled, next_run 0, never fires.
    let j3 = add_job("past", "once 2026-12-15 07:30", "hi").unwrap();
    check!("past once enabled", j3.enabled && j3.next_run == 0);
    let j4 = add_job("zero", "once +0s", "hi").unwrap();
    check!("once+0 enabled next0", j4.enabled && j4.next_run == 0);

    // ---- save failure: Err returned, NO ghost change
    // (round 30 commit-after-save fix) ----
    host::fs::boot_disk::set_write_ok(false);
    let before = list_jobs().len();
    check!("add save-fail err", add_job("ghost", "every 2h", "hi").is_err());
    check!("no ghost in memory", list_jobs().len() == before
        && !list_jobs().iter().any(|j| j.name == "ghost"));
    check!("delete save-fail err", delete_job(j.id).is_err()
        && list_jobs().iter().any(|x| x.id == j.id));
    check!("disable save-fail err", set_enabled(j.id, false).is_err()
        && list_jobs().iter().find(|x| x.id == j.id).map(|x| x.enabled) == Some(true));
    host::fs::boot_disk::set_write_ok(true);
    check!("next save has no ghost",
        add_job("after", "every 3h", "hi").is_ok()
            && !disk_read(JOBS_PATH).contains("ghost"));

    // ---- update / enable / set-model ----
    let upd = update_job(j.id, "", "every 30m", "new prompt").unwrap();
    check!("update keeps name", upd.name == "job1");
    check!("update next", upd.next_run == NOW + 1800);
    check!("update missing err", update_job(999, "x", "every 1h", "hi").is_err());
    check!("disable ok", set_enabled(j.id, false).is_ok());
    check!("enable ok", set_enabled(j.id, true).is_ok());
    check!("setmodel ok", set_model(j.id, "/M%M.GGUF", "/T.BIN").is_ok());
    check!("model escaped on disk", disk_read(JOBS_PATH).contains("/M%25M.GGUF"));
    check!("setmodel empty ok", set_model(j.id, "", "").is_ok());
    check!("setmodel missing err", set_model(999, "m", "t").is_err());

    // ---- execute / run-now ----
    reseed("# lenaos-jobs v1\n");
    let r = add_job("runner", "every 1h", "do the thing").unwrap();
    // Model file absent -> error, never fabricated.
    let out = run_now(r.id).unwrap();
    check!("model missing error", out.starts_with("error: model not found"));
    disk_write(DEFAULT_MODEL, "gguf");
    let out = run_now(r.id).unwrap();
    check!("table missing error", out.starts_with("error: token table not found"));
    disk_write(DEFAULT_TABLE, "tok");
    host::ai::ask::set_answer(Ok("line1\nline2".to_string()));
    let broker_before = host::platform::permissions::entries();
    let out = run_now(r.id).unwrap();
    check!("run ok cleaned", out == "ok: line1line2");
    check!("ask called with prompt",
        host::ai::ask::calls().last().map(|c| c.2.clone())
            == Some("do the thing".to_string()));
    // save() used the broker once; append_log wrote without it.
    check!("log write no broker",
        host::platform::permissions::entries() == broker_before + 1);
    check!("log appended", read_log().contains("runner ok line1line2"));
    let after = list_jobs().into_iter().find(|j| j.id == r.id).unwrap();
    check!("runs counted", after.runs == 3);
    check!("last_run start", after.last_run == NOW);
    check!("reanchored from start", after.next_run == NOW + 3600);
    // Disabled job still runs via run-now.
    set_enabled(r.id, false).unwrap();
    host::ai::ask::set_answer(Err("model exploded".to_string()));
    let out = run_now(r.id).unwrap();
    check!("disabled runs, error cleaned", out == "error: model exploded");
    let after = list_jobs().into_iter().find(|j| j.id == r.id).unwrap();
    check!("disabled next 0", after.next_run == 0 && !after.enabled);
    check!("run missing err", run_now(999).is_err());
    // One-off disables itself after running.
    let once = add_job("oncejob", "once +1h", "hi").unwrap();
    host::ai::ask::set_answer(Ok("done".to_string()));
    run_now(once.id).unwrap();
    let after = list_jobs().into_iter().find(|j| j.id == once.id).unwrap();
    check!("once self-disables", !after.enabled && after.next_run == 0);

    // ---- tick: throttle, due, coalesce, backfill ----
    reseed("# lenaos-jobs v1\n");
    let t = add_job("ticker", "every 1h", "tick prompt").unwrap();
    host::ai::ask::set_answer(Ok("ticked".to_string()));
    let calls_before = host::ai::ask::calls().len();
    host::drivers::timer::set_elapsed_ms(500);
    tick(); // throttled: <1000ms since LAST_TICK_MS=0
    check!("tick throttled early", host::ai::ask::calls().len() == calls_before);
    host::drivers::timer::set_elapsed_ms(2000);
    tick(); // not due yet (next NOW+3600)
    check!("tick not due", host::ai::ask::calls().len() == calls_before);
    // Jump wall clock 30 days: missed runs coalesce into one.
    host::drivers::timer::set_wall(Some(NOW + 30 * 86400), true);
    host::drivers::timer::set_elapsed_ms(3000);
    tick();
    check!("tick coalesced one run", host::ai::ask::calls().len() == calls_before + 1);
    let after = list_jobs().into_iter().find(|j| j.id == t.id).unwrap();
    check!("tick reanchored", after.next_run == NOW + 30 * 86400 + 3600);
    host::drivers::timer::set_wall(Some(NOW), true);
    // Past one-off enabled with next_run 0: tick leaves it forever.
    let p = add_job("past2", "once 2026-12-15 07:30", "hi").unwrap();
    host::drivers::timer::set_elapsed_ms(5000);
    tick();
    let after = list_jobs().into_iter().find(|j| j.id == p.id).unwrap();
    check!("past once stays enabled", after.enabled && after.next_run == 0);

    // ---- reload_after_restore re-anchors / disables ----
    disk_write(JOBS_PATH,
        "1\told\t1\tevery 1h\tm\tt\tp\t0\t1\t0\tnever run\t\n\
         2\tgone\t1\tonce 2026-12-15 07:30\tm\tt\tp\t0\t1\t0\tnever run\t\n");
    reload_after_restore();
    let jobs = list_jobs();
    check!("reload reanchored",
        jobs.iter().find(|j| j.id == 1).map(|j| j.next_run) == Some(NOW + 3600));
    check!("reload past once disabled",
        jobs.iter().find(|j| j.id == 2).map(|j| (j.enabled, j.next_run))
            == Some((false, 0)));
    // No clock: reload does not re-anchor or save.
    host::drivers::timer::set_wall(None, false);
    disk_write(JOBS_PATH,
        "1\told\t1\tevery 1h\tm\tt\tp\t0\t12345\t0\tnever run\t\n");
    reload_after_restore();
    check!("reload no clock keeps next",
        list_jobs().first().map(|j| j.next_run) == Some(12345));
    check!("reload no clock no save", disk_read(JOBS_PATH).contains("12345"));
    host::drivers::timer::set_wall(Some(NOW), true);

    // ---- job cap: load enforces none, add does ----
    let mut many = String::from("# lenaos-jobs v1\n");
    for i in 1..=40 {
        many.push_str(&format!("{}\tj{}\t1\tevery 1h\tm\tt\tp\t0\t0\t0\tnever run\t\n", i, i));
    }
    reseed(&many);
    check!("load over cap", list_jobs().len() == 40);
    check!("add full err", add_job("x", "every 1h", "hi").is_err());

    // ---- id exhaustion: Err, no wrap to 0 (round 30) ----
    reseed("4294967295\tmax\t1\tevery 1h\tm\tt\tp\t0\t0\t18446744073709551615\tnever run\t\n");
    check!("id exhausted err", add_job("wrap", "every 1h", "hi").is_err());
    check!("max job intact", list_jobs().len() == 1 && list_jobs()[0].id == u32::MAX);
    // runs counter at u64::MAX saturates on run (below,
    // after handle_command reseeds; here via run_now).
    disk_write(DEFAULT_MODEL, "gguf");
    disk_write(DEFAULT_TABLE, "tok");
    host::ai::ask::set_answer(Ok("maxruns".to_string()));
    check!("run at max runs ok", run_now(u32::MAX).is_ok());
    check!("runs saturated", list_jobs()[0].runs == u64::MAX);

    // ---- handle_command surface (no authorisation check) ----
    reseed("# lenaos-jobs v1\n");
    handle_command("add every 1h :: hello model");
    check!("cmd add", list_jobs().len() == 1
        && list_jobs()[0].name == "job1");
    handle_command("ADD every 1h :: nope");
    check!("cmd verb case-sensitive", list_jobs().len() == 1);
    handle_command("edit 1 daily 07:30 :: edited");
    check!("cmd edit", list_jobs()[0].prompt == "edited");
    handle_command("disable 1");
    check!("cmd disable", !list_jobs()[0].enabled);
    handle_command("enable 1");
    check!("cmd enable", list_jobs()[0].enabled);
    handle_command("setmodel 1 /QWEN.GGUF /TOKENS.BIN");
    check!("cmd setmodel", list_jobs()[0].model == DEFAULT_MODEL);
    host::ai::ask::set_answer(Ok("cmd answer".to_string()));
    handle_command("run 1");
    check!("cmd run", list_jobs()[0].last_result == "cmd answer");
    handle_command("show 1");
    handle_command("list");
    handle_command("log");
    handle_command("help");
    handle_command("bogus");
    handle_command("del 1");
    check!("cmd del", list_jobs().is_empty());
    handle_command("del notanid");

    // ---- log cap: oldest lines dropped, huge line stays ----
    reseed("# lenaos-jobs v1\n");
    let l = add_job("logger", "every 1h", "hi").unwrap();
    let mut big = String::new();
    for i in 0..8000 { big.push_str(&format!("old line {}\n", i)); }
    disk_write(JOBS_LOG_PATH, &big);
    host::ai::ask::set_answer(Ok("fresh".to_string()));
    run_now(l.id).unwrap();
    let log = read_log();
    check!("log capped", log.len() <= 65536);
    check!("log newest kept", log.contains("logger ok fresh"));
    check!("log oldest dropped", !log.contains("old line 0\n"));
    disk_write(JOBS_LOG_PATH, &"x".repeat(70000));
    run_now(l.id).unwrap();
    // Round 30: tail kept, new entry survives the cap.
    check!("huge single line tail kept", read_log().len() <= 65536
        && read_log().contains("logger ok fresh"));

    // ---- panic in execute leaves RUNNING set forever ----
    host::ai::ask::set_panic(true);
    let panicked = std::panic::catch_unwind(|| run_now(l.id));
    check!("ask panic propagates", panicked.is_err());
    host::ai::ask::set_panic(false);
    check!("running stuck", run_now(l.id)
        == Err("another job is already running".to_string()));
    host::drivers::timer::set_elapsed_ms(999999);
    let calls_before = host::ai::ask::calls().len();
    tick();
    check!("tick blocked by stuck running",
        host::ai::ask::calls().len() == calls_before);

    unsafe { println!("scheduler differential: {}/{} passed", PASS, PASS + FAIL) };
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
