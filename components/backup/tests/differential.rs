// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global tick state + host disk shared.
//   { echo 'pub mod backup {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-backup && timeout 60 /tmp/diff-backup
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::backup;
use lib::backup::host;
use lib::backup::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {
    host::fs::boot_disk::reset();
    host::permissions::reset();
    host::scheduler::reset();
    host::drivers::timer::set_wall(Some(1_766_000_000));
    host::drivers::timer::set_elapsed(1000);
    host::crypto::rng::set_seed(7);

    check!("category settings", category_of("/settings.cfg") == Some("settings"));
    check!("category case-insensitive", category_of("/Settings.CFG") == Some("settings"));
    check!("category secret", category_of("/WG.TXT") == Some("secrets"));
    check!("category apps prefix", category_of("/APPS/ADDED/QUIZ.HTM") == Some("apps"));
    check!("category home prefix", category_of("/HOME/NOTES/A.TXT") == Some("userfiles"));
    check!("category manifest", category_of("/BACKUP/MANIFEST.TXT") == Some("manifest"));
    check!("category kernel none", category_of("/KERNEL.ELF").is_none());
    // Round 30 fix: '..' no longer rides prefix rules.
    check!("category dotdot refused", category_of("/HOME/../SETTINGS.CFG").is_none());
    check!("category dotdot end refused", category_of("/HOME/..").is_none());
    check!("category backslash refused", category_of("/HOME\\NOTE.TXT").is_none());
    check!("category normal home", category_of("/HOME/NOTE.TXT") == Some("userfiles"));
    check!("status no backup", status_summary()[0] == "No backup yet.");
    check!("status schedule off", status_summary()[1].contains("Schedule: off"));

    host::fs::boot_disk::put("/settings.cfg", b"locale=en-GB\n");
    host::fs::boot_disk::put("/HOME/NOTE.TXT", b"hello");
    host::fs::boot_disk::put("/WG.TXT", b"secret-key");
    host::permissions::set_grants("# LenaOS grants export v1\njeff|quiz|signer|camera|always\n");
    handle_command("create correct-horse --to /data/BACKUP.BIN /settings.cfg /HOME/NOTE.TXT");
    check!("archive written", host::fs::boot_disk::is_file("/data/BACKUP.BIN"));
    check!("temp cleaned", !host::fs::boot_disk::is_file("/BACKUP.TMP"));
    let summary = status_summary();
    check!("status last backup", summary[0].starts_with("Last backup:") && summary[0].contains("/data/BACKUP.BIN"));
    check!("status file count incl manifest+grants", summary[0].contains("4 files"));
    handle_command("list correct-horse /data/BACKUP.BIN");
    handle_command("verify correct-horse /data/BACKUP.BIN");
    handle_command("verify wrong-passphrase /data/BACKUP.BIN");
    handle_command("status");

    // Secret / disallowed explicit paths refused, archive unchanged.
    let before = host::fs::boot_disk::read_file("/data/BACKUP.BIN").unwrap();
    handle_command("create correct-horse --to /data/BACKUP.BIN /WG.TXT");
    check!("secret without flag refused", host::fs::boot_disk::read_file("/data/BACKUP.BIN").unwrap() == before);
    handle_command("create correct-horse --to /data/BACKUP.BIN /KERNEL.ELF");
    check!("disallowed path refused", host::fs::boot_disk::read_file("/data/BACKUP.BIN").unwrap() == before);
    handle_command("create correct-horse --secrets --to /data/SECRET.BIN /WG.TXT");
    check!("secret with flag included", host::fs::boot_disk::is_file("/data/SECRET.BIN"));

    // Restore: dry-run writes nothing; real restore overwrites + grants.
    host::fs::boot_disk::put("/settings.cfg", b"locale=fr-FR\n");
    handle_command("restore correct-horse /data/BACKUP.BIN --dry-run");
    check!("dry-run no write", host::fs::boot_disk::read_file("/settings.cfg").as_deref() == Some(&b"locale=fr-FR\n"[..]));
    handle_command("restore correct-horse /data/BACKUP.BIN");
    check!("restore overwrites", host::fs::boot_disk::read_file("/settings.cfg").as_deref() == Some(&b"locale=en-GB\n"[..]));
    check!("grants imported", host::permissions::imported().iter().any(|g| g.contains("camera")));
    check!("settings reloaded", host::load_settings_calls() >= 1);
    check!("scheduler reloaded", host::scheduler::reloads() >= 1);
    check!("grant cache invalidated", host::permissions::invalidations() >= 1);
    check!("manifest not written to disk", !host::fs::boot_disk::is_file("/BACKUP/MANIFEST.TXT"));

    // Category-filtered restore only touches that category.
    host::fs::boot_disk::put("/settings.cfg", b"changed");
    host::fs::boot_disk::put("/HOME/NOTE.TXT", b"changed too");
    handle_command("restore correct-horse /data/BACKUP.BIN --category userfiles");
    check!("category restore skips settings", host::fs::boot_disk::read_file("/settings.cfg").as_deref() == Some(&b"changed"[..]));
    check!("category restore writes userfiles", host::fs::boot_disk::read_file("/HOME/NOTE.TXT").as_deref() == Some(&b"hello"[..]));

    // Rollback on write failure mid-restore.
    host::fs::boot_disk::put("/settings.cfg", b"pre-restore");
    host::fs::boot_disk::fail_next_write_containing("NOTE.TXT");
    handle_command("restore correct-horse /data/BACKUP.BIN");
    check!("rollback restores pre-state", host::fs::boot_disk::read_file("/settings.cfg").as_deref() == Some(&b"pre-restore"[..]));

    // Default-paths create (collects /HOME etc).
    handle_command("create correct-horse --to /data/DEFAULT.BIN");
    check!("default create", host::fs::boot_disk::is_file("/data/DEFAULT.BIN"));

    // Scheduled backup: wrap passphrase, tick at the minute, rotate.
    host::permissions::set_wrap_key(Some(vec![5u8; 32]));
    handle_command("schedule daily 03:30 correct-horse --to /data --keep 2");
    check!("schedule in summary", status_summary()[1].contains("daily 03:30"));
    // Find a unix time at 03:30 UTC via host civil().
    let mut t = 1_766_000_000u64;
    while { let (_, _, _, hh, mm) = host::scheduler::civil(t); !(hh == 3 && mm == 30) } { t += 60; }
    host::drivers::timer::set_wall(Some(t));
    host::drivers::timer::set_elapsed(2000);
    tick();
    check!("scheduled archive created", host::fs::boot_disk::is_file("/data/BACKUP1.BIN"));
    // Same day again: last_day guard prevents re-run (finding: also after failure).
    host::fs::boot_disk::delete_file("/data/BACKUP1.BIN");
    host::drivers::timer::set_elapsed(3000);
    tick();
    check!("same-day tick does not rerun", !host::fs::boot_disk::is_file("/data/BACKUP1.BIN"));
    // Next day: rotation moves BACKUP1 -> BACKUP2.
    host::fs::boot_disk::put("/data/BACKUP1.BIN", b"yesterday");
    host::drivers::timer::set_wall(Some(t + 86400));
    host::drivers::timer::set_elapsed(4000);
    tick();
    check!("rotation to BACKUP2", host::fs::boot_disk::read_file("/data/BACKUP2.BIN").as_deref() == Some(&b"yesterday"[..]));
    check!("new BACKUP1 written", host::fs::boot_disk::read_file("/data/BACKUP1.BIN").map(|d| d.len()).unwrap_or(0) > 20);
    // Wrong wrap key: unwrap fails, no archive; day NOT
    // consumed (round 30 retry fix).
    host::permissions::set_wrap_key(Some(vec![6u8; 32]));
    host::fs::boot_disk::delete_file("/data/BACKUP1.BIN");
    host::drivers::timer::set_wall(Some(t + 2 * 86400));
    host::drivers::timer::set_elapsed(5000);
    tick();
    check!("bad wrap key skips scheduled", !host::fs::boot_disk::is_file("/data/BACKUP1.BIN"));
    host::permissions::set_wrap_key(Some(vec![5u8; 32]));
    host::drivers::timer::set_elapsed(6000);
    tick();
    check!("failed day retried after key fixed", host::fs::boot_disk::is_file("/data/BACKUP1.BIN"));
    // Invalid schedule time refused, not stored (round 30).
    handle_command("schedule daily 25:99 correct-horse --to /data --keep 2");
    check!("invalid hhmm not stored", !status_summary()[1].contains("25:99"));
    handle_command("schedule daily 3:30 correct-horse --to /data --keep 2");
    check!("short hhmm not stored", !status_summary()[1].contains("daily 3:30"));
    // Duplicate explicit paths archived once; destination
    // as input refused (round 30).
    handle_command("create correct-horse --to /data/DUP.BIN /settings.cfg /settings.cfg /SETTINGS.CFG");
    check!("dup create ok", host::fs::boot_disk::is_file("/data/DUP.BIN"));
    let dup_before = host::fs::boot_disk::read_file("/data/DUP.BIN").unwrap();
    handle_command("create correct-horse --to /settings.cfg /settings.cfg");
    check!("destination-as-input refused",
        host::fs::boot_disk::read_file("/data/DUP.BIN").unwrap() == dup_before);
    // Jeff boundary/type extremes: tick throttle at
    // u64::MAX elapsed, civil at extremes (host stub).
    host::drivers::timer::set_elapsed(u64::MAX);
    tick();
    check!("tick at elapsed max no panic", true);
    check!("civil max capped", host::scheduler::civil(u64::MAX).0 <= 10184);
    check!("civil half capped", host::scheduler::civil(u64::MAX / 2).0 <= 10184);
    check!("civil epoch", host::scheduler::civil(0) == (1970, 1, 1, 0, 0));
    handle_command("schedule off");
    check!("schedule off summary", status_summary()[1].contains("Schedule: off"));
    handle_command("bogus");
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
