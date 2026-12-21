// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-worked from the source policy
// (marker-based /SETUP.TXT, unskippable pending wizard,
// defaults replaced on completion) plus as-is behaviour.
// The strip recipe builds the real siblings as modules and
// re-exports them at the crate root so crate::users (the
// replace_all_with_admin caller edge), crate::sha256 (via
// users) and crate::locale / crate::i18n (the
// locale-catalogue sibling's own assumed crate layout)
// resolve to the real siblings; the D3 host boundary
// (shared stub disk, current-locale/clipboard, recording
// vesa, queued console, bundle2 state) is inside
// src/lib.rt itself. Tests are one sequential main: the
// wizard, users manager and boundary state are global, as
// in the source. Every wizard script is fed complete
// (including abort bytes): an empty console queue
// spin-loops, as on hardware with no key pressed.
// Round 29: no default accounts -- the boot hook runs
// the wizard when there are no accounts even with no
// marker, and setup run/reset require admin/no-session.
// Round 32 fixes pinned here (mirrored LenaOS): all
// mutating setup commands require admin/no-session;
// hostname/timezone/welcome on Absent no longer write
// state=done with no admin; save() refuses invalid /
// newline-injecting fields and done-with-no-admin;
// load() strips a BOM, duplicate state= and done with
// no valid admin fail safe to pending, admin is
// validated, tz_offset is range-checked and recomputed
// for known zones; wizard usernames and timezone
// segments are validated ('a/b', '..', 'Europe/'
// refused); the wizard arms replace-all only just
// before use (abort leaves it disarmed) and proves
// SETUP.TXT writable before replacing accounts;
// graphical geometry is clamped/saturating (tiny/huge
// screens bounded). Still as-is: 64-char fields (silent
// password truncation), ASCII-printable wizard input,
// locale applied live before an abort, fixed offsets
// no DST, language on Absent applies live only.
// NOT run against Rattle.
//   Strip recipe (round 29, verified): each module
//   grep -v clauses/targets/unconfined/derive(Drop) and
//   sed 's/, Drop)/)/g'; users additionally the users
//   component's lock/Unconditional/sha256 seds; setup
//   additionally s/users::/crate::users::/,
//   s/locale_catalogue::/crate::locale_catalogue::/,
//   s/.lock()/.lock().unwrap()/ with
//   driver().lock().unwrap() reverted; i18n via the
//   awk clause-block strip. Modules: sha256,
//   catalogue_table, locale, i18n, users, setup.
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{catalogue_table, i18n, locale, setup, sha256, users};
pub mod locale_catalogue { pub use crate::locale; pub use crate::i18n; }
use lib::setup::host;
use lib::setup::*;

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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
fn disk_text(path: &str) -> Option<String> {
    host::fs::boot_disk::read_file(path)
        .map(|d| String::from_utf8(d).unwrap())
}
fn write_disk(path: &str, text: &str) {
    assert!(host::fs::boot_disk::write_file(path, text.as_bytes()));
}
fn names() -> Vec<String> {
    users::list_users().iter().map(|u| u.username.clone()).collect()
}
/// Craft the built-in defaults into /users.txt and load
/// them (the users global has no reset of its own).
fn craft_defaults() {
    let text = format!(
        "1000:admin:{}:1:1:/home/admin:/bin/shell:\n\
         1001:user:{}:0:1:/home/user:/bin/shell:\n",
        hex(&sha256::hash(b"adminWebbOS")),
        hex(&sha256::hash(b"userWebbOS")),
    );
    write_disk("/users.txt", &text);
    users::init();
}
fn reset_all() {
    host::fs::boot_disk::reset();
    host::platform::reset();
    host::drivers::vesa::reset();
    host::drivers::timer::reset();
    host::console::reset();
    host::bundle2::reset();
    craft_defaults();
}
fn feed(script: &[u8]) {
    host::console::feed(script);
}

fn main() {
    // --- Round 29 first boot: no marker, no accounts
    // (nothing crafted yet) -- the boot hook runs the
    // wizard and asks for the admin details instead of
    // any default credentials existing.
    host::fs::boot_disk::reset();
    users::init();
    check!("first-boot-no-accounts", !users::has_users()
        && users::login("admin", "admin").is_none());
    feed(b"\n\n\njeff\npassword123\npassword123\n");
    maybe_run_first_boot();
    check!("first-boot-asks-admin", names() == vec!["jeff"]
        && users::login("jeff", "password123").is_some()
        && load().state == SetupState::Done);

    // --- Validators and the offset table (D6 surface).
    check!("host-ok", valid_hostname("a") && valid_hostname("lenaos")
        && valid_hostname("a-b") && valid_hostname("a--b")
        && valid_hostname(&"a".repeat(32)));
    check!("host-bad", !valid_hostname("") && !valid_hostname(&"a".repeat(33))
        && !valid_hostname("-a") && !valid_hostname("a-")
        && !valid_hostname("LenaOS") && !valid_hostname("a_b")
        && !valid_hostname("a.b"));
    check!("tz-ok", valid_timezone("UTC")
        && valid_timezone("Europe/London")
        && valid_timezone("A/B")
        && valid_timezone("Etc/GMT+1"));
    check!("admin-name-ok", valid_admin_name("jeff")
        && valid_admin_name("a.b_c-d") && valid_admin_name(&"a".repeat(32)));
    check!("admin-name-bad", !valid_admin_name("")
        && !valid_admin_name(&"a".repeat(33))
        && !valid_admin_name("a/b") && !valid_admin_name("..")
        && !valid_admin_name(".jeff") && !valid_admin_name("-jeff")
        && !valid_admin_name("a=b") && !valid_admin_name("a b")
        && !valid_admin_name("a\nstate=done"));
    check!("tz-bad", !valid_timezone("utc") && !valid_timezone("GMT")
        && !valid_timezone("") && !valid_timezone("Europe London")
        && !valid_timezone(&format!("A/{}", "b".repeat(47)))
        && !valid_timezone("Europe/London!")
        && !valid_timezone("Europe/") && !valid_timezone("/London")
        && !valid_timezone("A//B"));
    check!("offsets", tz_offset_min("UTC") == Some(0)
        && tz_offset_min("Europe/London") == Some(0)
        && tz_offset_min("Europe/Lisbon") == Some(0)
        && tz_offset_min("Europe/Paris") == Some(60)
        && tz_offset_min("Europe/Moscow") == Some(180)
        && tz_offset_min("Africa/Cairo") == Some(120)
        && tz_offset_min("Asia/Dubai") == Some(240)
        && tz_offset_min("Asia/Karachi") == Some(300)
        && tz_offset_min("Asia/Kolkata") == Some(330)
        && tz_offset_min("Asia/Singapore") == Some(480)
        && tz_offset_min("Asia/Tokyo") == Some(540)
        && tz_offset_min("Australia/Sydney") == Some(600)
        && tz_offset_min("Pacific/Auckland") == Some(720)
        && tz_offset_min("America/New_York") == Some(-300)
        && tz_offset_min("America/Chicago") == Some(-360)
        && tz_offset_min("America/Denver") == Some(-420)
        && tz_offset_min("America/Los_Angeles") == Some(-480));
    check!("offset-unknown", tz_offset_min("Foo/Bar").is_none()
        && tz_offset_min("europe/london").is_none()
        && tz_offset_min("Etc/GMT+1").is_none());

    // --- load/save: absent, defaults, exact format.
    reset_all();
    let cfg = load();
    check!("absent-defaults", cfg.state == SetupState::Absent
        && cfg.hostname == "lenaos" && cfg.locale == "en-GB"
        && cfg.timezone == "UTC" && cfg.tz_offset_min == 0
        && cfg.admin.is_empty() && !cfg.welcome_done);
    check!("save-absent-refused", !save(&cfg)
        && disk_text(SETUP_FILE).is_none());
    let mut cfg = SetupConfig::default();
    cfg.state = SetupState::Pending;
    check!("save-pending", save(&cfg));
    check!("save-exact-text", disk_text(SETUP_FILE).as_deref() == Some(
        "state=pending\nhostname=lenaos\nlocale=en-GB\ntimezone=UTC\n\
         tz_offset_min=0\nadmin=\nwelcome=pending\n"));
    let cfg2 = load();
    check!("roundtrip-pending", cfg2.state == SetupState::Pending
        && cfg2.hostname == "lenaos" && !cfg2.welcome_done);
    let mut cfg = SetupConfig {
        state: SetupState::Done,
        hostname: String::from("my-box"),
        locale: String::from("de-DE"),
        timezone: String::from("Europe/Berlin"),
        tz_offset_min: 60,
        admin: String::from("anna"),
        welcome_done: true,
    };
    check!("save-done", save(&cfg));
    let cfg2 = load();
    check!("roundtrip-done", cfg2.state == SetupState::Done
        && cfg2.hostname == "my-box" && cfg2.locale == "de-DE"
        && cfg2.timezone == "Europe/Berlin"
        && cfg2.tz_offset_min == 60 && cfg2.admin == "anna"
        && cfg2.welcome_done);

    // --- load(): unparseable is pending, fields as-is.
    write_disk(SETUP_FILE, "");
    check!("empty-file-pending", load().state == SetupState::Pending);
    host::fs::boot_disk::write_file(SETUP_FILE, &[0xff, 0xfe]);
    check!("nonutf8-pending", load().state == SetupState::Pending);
    write_disk(SETUP_FILE, "hostname=kept\n");
    let cfg = load();
    check!("no-state-pending-fields-kept",
        cfg.state == SetupState::Pending && cfg.hostname == "kept");
    write_disk(SETUP_FILE, "state=Done\n");
    check!("state-case-sensitive", load().state == SetupState::Pending);
    write_disk(SETUP_FILE, "state=done\nstate=pending\n");
    check!("dup-state-last-wins-pending",
        load().state == SetupState::Pending);
    write_disk(SETUP_FILE, "state=pending\nstate=done\nadmin=jeff\n");
    check!("dup-state-failsafe-pending", load().state == SetupState::Pending);
    write_disk(SETUP_FILE,
        "junk line\nunknown=whatever\n  state  =  done  \nadmin=a=b\n");
    let cfg = load();
    check!("junk-ignored-spaces-trimmed-eq-admin-cleared",
        cfg.state == SetupState::Pending && cfg.admin.is_empty());
    write_disk(SETUP_FILE,
        "state=done\nhostname=BAD_HOST\ntimezone=GMT\nlocale=xx-YY\n");
    let cfg = load();
    check!("invalid-fields-keep-defaults", cfg.hostname == "lenaos"
        && cfg.timezone == "UTC" && cfg.locale == "en-GB");
    write_disk(SETUP_FILE, "state=done\nlocale=de\n");
    check!("locale-code-normalised", load().locale == "de-DE");
    write_disk(SETUP_FILE, "state=done\nlocale=en-au\n");
    check!("locale-region-ignored", load().locale == "en-GB");
    write_disk(SETUP_FILE,
        "state=done\ntimezone=Asia/Tokyo\ntz_offset_min=0\n");
    let cfg = load();
    check!("offset-recomputed-known-zone", cfg.timezone == "Asia/Tokyo"
        && cfg.tz_offset_min == 540);
    write_disk(SETUP_FILE, "state=done\nadmin=jeff\ntimezone=Foo/Bar\ntz_offset_min=999999\n");
    check!("offset-out-of-range-ignored", load().tz_offset_min == 0);
    write_disk(SETUP_FILE, "state=done\nadmin=jeff\ntimezone=Foo/Bar\ntz_offset_min=+45\n");
    check!("offset-plus-parses", load().tz_offset_min == 45);
    write_disk(SETUP_FILE, "state=done\ntz_offset_min=soon\n");
    check!("offset-parse-fail-keeps-default", load().tz_offset_min == 0);
    write_disk(SETUP_FILE, "state=done\nadmin=../evil\n");
    check!("admin-invalid-cleared-pending", load().admin.is_empty()
        && load().state == SetupState::Pending);
    write_disk(SETUP_FILE, "state=done\nadmin=jeff\nwelcome=yes\n");
    check!("welcome-other-ignored", !load().welcome_done
        && load().state == SetupState::Done);
    write_disk(SETUP_FILE, "\u{feff}state=done\nadmin=jeff\n");
    check!("bom-state-read", load().state == SetupState::Done);
    write_disk(SETUP_FILE, "state=done\nadmin=\n");
    check!("done-no-admin-pending", load().state == SetupState::Pending);
    write_disk(SETUP_FILE, "state=done\r\nhostname=crlf-box\r\nadmin=jeff\r\n");
    let cfg = load();
    check!("crlf-ok", cfg.state == SetupState::Done
        && cfg.hostname == "crlf-box");

    // --- save() newline injection, obeyed by load().
    let mut cfg = SetupConfig::default();
    cfg.state = SetupState::Done;
    cfg.hostname = String::from("lenaos");
    cfg.admin = String::from("x\nstate=pending\nhostname=evil");
    let before_injection = disk_text(SETUP_FILE);
    check!("injection-save-refused", !save(&cfg)
        && disk_text(SETUP_FILE) == before_injection);

    // --- handle_command on Absent: done with defaults live.
    reset_all();
    handle_command("hostname newhost");
    let cfg = load();
    check!("absent-hostname-not-persisted", cfg.state == SetupState::Absent
        && disk_text(SETUP_FILE).is_none());
    check!("absent-hostname-accounts-unchanged",
        names() == vec!["admin", "user"]);
    reset_all();
    handle_command("timezone Asia/Tokyo");
    check!("absent-timezone-not-persisted",
        load().state == SetupState::Absent && disk_text(SETUP_FILE).is_none());
    reset_all();
    handle_command("welcome");
    check!("absent-welcome-not-persisted",
        load().state == SetupState::Absent && disk_text(SETUP_FILE).is_none());
    reset_all();
    handle_command("language de");
    check!("absent-language-applies-not-persists",
        host::platform::locale() == locale::Locale::DeDe
        && disk_text(SETUP_FILE).is_none());
    handle_command("language xx");
    check!("language-invalid-no-change",
        host::platform::locale() == locale::Locale::DeDe);
    handle_command("language");
    check!("language-list-no-change",
        host::platform::locale() == locale::Locale::DeDe
        && disk_text(SETUP_FILE).is_none());

    // --- handle_command on Pending/Done, parsing quirks.
    reset_all();
    write_disk(SETUP_FILE,
        "state=pending\nhostname=old\nlocale=en-GB\ntimezone=UTC\n\
         tz_offset_min=0\nadmin=\nwelcome=pending\n");
    handle_command("hostname kept-pending");
    let cfg = load();
    check!("pending-hostname-stays-pending",
        cfg.state == SetupState::Pending
        && cfg.hostname == "kept-pending");
    handle_command("timezone Foo/Bar");
    let cfg = load();
    check!("timezone-unknown-offset-zero", cfg.timezone == "Foo/Bar"
        && cfg.tz_offset_min == 0
        && cfg.state == SetupState::Pending);
    handle_command("hostname BAD!");
    check!("hostname-invalid-no-write", load().hostname == "kept-pending");
    handle_command("hostname extra args ignored");
    check!("extra-args-ignored", load().hostname == "extra");
    handle_command("STATUS");
    handle_command("frobnicate");
    handle_command("status trailing");
    check!("case-and-unknown-usage-no-change",
        load().hostname == "extra"
        && load().state == SetupState::Pending);
    handle_command("welcome");
    let cfg = load();
    check!("pending-welcome-stays-pending",
        cfg.state == SetupState::Pending && cfg.welcome_done);
    check!("bundle2-defaults-off",
        host::bundle2::wallpaper::describe() == "off"
        && host::bundle2::drive::settings_value() == "off");
    host::bundle2::set_all("preset", true, "on", true, true, true);
    check!("bundle2-set-describe",
        host::bundle2::wallpaper::describe() == "preset"
        && host::bundle2::drive::settings_value() == "on");
    handle_command("welcome");
    check!("welcome-bundle2-exercised", load().welcome_done);
    handle_command("reset");
    let cfg = load();
    check!("reset-preserves-fields", cfg.state == SetupState::Pending
        && cfg.hostname == "extra" && cfg.welcome_done);
    reset_all();
    handle_command("reset");
    check!("reset-absent-arms-wizard",
        load().state == SetupState::Pending);
    write_disk(SETUP_FILE,
        "state=done\nhostname=box\nlocale=en-GB\ntimezone=UTC\n\
         tz_offset_min=0\nadmin=anna\nwelcome=done\n");
    handle_command("language fr");
    let cfg = load();
    check!("language-done-persists", cfg.locale == "fr-FR"
        && cfg.admin == "anna"
        && host::platform::locale() == locale::Locale::FrFr);

    // --- Wizard happy path, serial, defaults accepted.
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\njeff\npassword123\npassword123\n");
    check!("wizard-happy", run_wizard());
    check!("wizard-done-file", disk_text(SETUP_FILE).as_deref() == Some(
        "state=done\nhostname=lenaos\nlocale=en-GB\n\
         timezone=Europe/London\ntz_offset_min=0\nadmin=jeff\n\
         welcome=pending\n"));
    check!("wizard-admin-replaced-defaults",
        names() == vec!["jeff"]
        && users::list_users()[0].is_admin
        && users::login("jeff", "password123").is_some()
        && users::login("admin", "admin").is_none()
        && users::login("user", "user").is_none());
    check!("wizard-queue-drained", host::console::queued() == 0);
    check!("wizard-watchdog-kicked", host::drivers::timer::kicks() > 0);

    // --- Wizard language choices and tz pre-fill.
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"4\n\nmy-box\nanna\npasswort1\npasswort1\n");
    check!("wizard-german-by-number", run_wizard());
    let cfg = load();
    check!("wizard-german-config", cfg.locale == "de-DE"
        && cfg.timezone == "Europe/Berlin" && cfg.tz_offset_min == 60
        && cfg.hostname == "my-box" && cfg.admin == "anna"
        && host::platform::locale() == locale::Locale::DeDe);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"fr\nAmerica/New_York\n\nmarie\nmotdepasse\nmotdepasse\n");
    check!("wizard-french-by-code-tz-override", run_wizard());
    let cfg = load();
    check!("wizard-french-config", cfg.locale == "fr-FR"
        && cfg.timezone == "America/New_York"
        && cfg.tz_offset_min == -300);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"deutsch\n\n\nanna\npasswort1\npasswort1\n");
    check!("wizard-native-name-lowercase", run_wizard()
        && load().locale == "de-DE");
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"+1\n\n\njeff\npassword123\npassword123\n");
    check!("wizard-plus-number", run_wizard()
        && load().locale == "en-GB");
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"15\n0\nxx\n2\n\n\nsam\npassword123\npassword123\n");
    check!("wizard-language-retry-then-enus", run_wizard());
    let cfg = load();
    check!("wizard-enus-config", cfg.locale == "en-US"
        && cfg.timezone == "America/New_York"
        && cfg.tz_offset_min == -300);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\nFoo/Bar\n\njeff\npassword123\npassword123\n");
    check!("wizard-unknown-tz-stored-zero", run_wizard());
    let cfg = load();
    check!("wizard-unknown-tz-config", cfg.timezone == "Foo/Bar"
        && cfg.tz_offset_min == 0);

    // --- Wizard aborts: nothing persisted, locale may move.
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\x03");
    check!("wizard-abort-language", !run_wizard()
        && load().state == SetupState::Pending
        && names() == vec!["admin", "user"]
        && host::platform::locale() == locale::Locale::EnGb);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"de\n\x04");
    check!("wizard-abort-after-language", !run_wizard()
        && load().state == SetupState::Pending
        && names() == vec!["admin", "user"]);
    check!("abort-locale-applied-live",
        host::platform::locale() == locale::Locale::DeDe);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\njeff\npassword123\n\x03");
    check!("wizard-abort-at-confirm", !run_wizard()
        && load().state == SetupState::Pending
        && names() == vec!["admin", "user"]);

    // --- Wizard validation loops and input quirks.
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\nGMT\nEurope/\nUTC\nBAD_HOST\nok-box\na b\na/b\n..\njeff\npassword123\npassword123\n");
    check!("wizard-validation-loops", run_wizard());
    check!("wizard-slash-username-refused", names() == vec!["jeff"]
        && users::list_users()[0].home_directory == "/home/jeff"
        && load().hostname == "ok-box"
        && load().timezone == "UTC");
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    // Short password and mismatch both restart at username.
    feed(b"\n\n\njeff\nshort\njeff\npassword123\npassword124\n\
           jeff\npassword123\npassword123\n");
    check!("wizard-password-loops", run_wizard()
        && names() == vec!["jeff"]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\njeff\n12345678\n12345678\n");
    check!("wizard-password-min-8-exact", run_wizard());
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    let long_user = "u".repeat(33);
    let ok_user = "u".repeat(32);
    feed(format!("\n\n\n{}\n{}\npassword123\npassword123\n",
        long_user, ok_user).as_bytes());
    check!("wizard-username-32-bound", run_wizard()
        && names() == vec![ok_user]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    let pw70 = "p".repeat(70);
    feed(format!("\n\n\njeff\n{}\n{}\n", pw70, pw70).as_bytes());
    check!("wizard-password-capped-64", run_wizard()
        && users::login("jeff", &"p".repeat(64)).is_some()
        && users::login("jeff", &pw70).is_none());
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(format!("\n\n{}\n\njeff\npassword123\npassword123\n",
        "h".repeat(70)).as_bytes());
    check!("wizard-field-capped-then-invalid", run_wizard()
        && load().hostname == "lenaos");
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\ncaf\xc3\xa9\npassword123\npassword123\n");
    check!("wizard-nonascii-ignored", run_wizard()
        && names() == vec!["caf"]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\n\x1b[A\njeff\npassword123\npassword123\n");
    check!("wizard-escape-brackets-refused", run_wizard()
        && names() == vec!["jeff"]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\t\t\tjeff\tpassword123\tpassword123\t");
    check!("wizard-tab-is-enter", run_wizard()
        && names() == vec!["jeff"]);

    // --- Wizard editing: backspace, Ctrl-A, paste, cut.
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\njeffX\x7fy\npassword123\npassword123\n");
    check!("edit-backspace", run_wizard() && names() == vec!["jeffy"]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\nwrong\x01anna\npassword123\npassword123\n");
    check!("edit-ctrl-a-replace", run_wizard()
        && names() == vec!["anna"]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\nwrong\x01\x7fanna\npassword123\npassword123\n");
    check!("edit-ctrl-a-backspace-clears", run_wizard()
        && names() == vec!["anna"]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    host::platform::clipboard_set("my-box");
    feed(b"\n\n\x16\njeff\npassword123\npassword123\n");
    check!("edit-paste-hostname", run_wizard()
        && load().hostname == "my-box");
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    host::platform::clipboard_set("pa\x07ss\nword");
    feed(b"\n\n\n\x16\npassword123\npassword123\n");
    check!("edit-paste-printable-only", run_wizard()
        && names() == vec!["password"]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\nabc\x18\njeff\npassword123\npassword123\n");
    check!("edit-cut-hostname", run_wizard()
        && load().hostname == "lenaos"
        && host::platform::clipboard_get() == "abc");
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    host::platform::clipboard_set("keepme");
    feed(b"\n\n\njeff\nsecret123\x18password123\npassword123\n");
    check!("edit-cut-password-no-clipboard", run_wizard()
        && host::platform::clipboard_get() == "keepme"
        && users::login("jeff", "password123").is_some());

    // --- Failed SETUP.TXT write: accounts already replaced.
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    host::fs::boot_disk::set_write_ok(false);
    feed(b"\n\n\njeff\npassword123\npassword123\n");
    check!("wizard-save-fails", !run_wizard());
    check!("save-fail-still-pending",
        disk_text(SETUP_FILE).as_deref() == Some("state=pending\n"));
    check!("save-fail-accounts-unchanged",
        names() == vec!["admin", "user"]);
    host::fs::boot_disk::set_write_ok(true);
    feed(b"\n\n\nanna\npassword456\npassword456\n");
    check!("wizard-redo-after-save-fail", run_wizard()
        && names() == vec!["anna"]
        && load().state == SetupState::Done
        && load().admin == "anna");

    // --- Boot hook: absent/done pass, pending unskippable.
    reset_all();
    maybe_run_first_boot();
    check!("boot-absent-skips", disk_text(SETUP_FILE).is_none()
        && names() == vec!["admin", "user"]);
    write_disk(SETUP_FILE,
        "state=done\nhostname=box\nlocale=de-DE\n\
         timezone=Europe/Berlin\ntz_offset_min=60\nadmin=anna\n\
         welcome=done\n");
    maybe_run_first_boot();
    check!("boot-done-does-not-apply-locale",
        host::platform::locale() == locale::Locale::EnGb
        && names() == vec!["admin", "user"]);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\x03\n\n\njeff\npassword123\npassword123\n");
    maybe_run_first_boot();
    check!("boot-pending-abort-restarts", load().state == SetupState::Done
        && names() == vec!["jeff"]);

    // --- Round 29 authorisation: a normal user cannot
    // reset or run setup, and cannot replace accounts.
    reset_all();
    write_disk(SETUP_FILE, "state=done\nadmin=admin\n");
    let s_normal = users::login("user", "user").unwrap();
    check!("normal-login", users::session_is_normal_user());
    handle_command("reset");
    check!("normal-user-reset-refused",
        load().state == SetupState::Done);
    handle_command("run");
    check!("normal-user-run-refused",
        names() == vec!["admin", "user"]
        && load().state == SetupState::Done);
    handle_command("hostname evil");
    handle_command("timezone Asia/Tokyo");
    handle_command("welcome");
    handle_command("language de");
    let cfg = load();
    check!("normal-user-mutations-refused", cfg.hostname == "lenaos"
        && cfg.timezone == "UTC" && !cfg.welcome_done
        && cfg.locale == "en-GB"
        && host::platform::locale() == locale::Locale::EnGb);
    check!("normal-logout", users::logout(s_normal));
    // Admin/no-session reset still works.
    handle_command("reset");
    check!("no-session-reset-ok", load().state == SetupState::Pending);

    // --- Graphical form: recording driver stub.
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    host::drivers::vesa::set_initialized(true);
    feed(b"\n\nBAD_HOST\nok-box\njeff\npassword123\npassword123\n");
    check!("graphical-wizard", run_wizard());
    let (presents, flags, texts) = {
        let d = host::drivers::vesa::driver().lock();
        (d.presents, d.flags, d.texts.clone())
    };
    check!("graphical-presents", presents > 0);
    check!("graphical-language-flags", flags == 14);
    check!("graphical-password-stars-only",
        texts.iter().any(|t| t == "***********")
        && !texts.iter().any(|t| t.contains("password123")));
    check!("graphical-error-drawn", texts.iter().any(|t|
        t.contains("Hostname must be")));
    check!("graphical-labels-from-catalogue", texts.iter().any(|t|
        t == host::platform::message("first_boot_setup")));
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    host::drivers::vesa::set_initialized(true);
    host::drivers::vesa::set_size(30, 30);
    feed(b"\x03");
    check!("graphical-small-screen-abort", !run_wizard());
    let bounded = {
        let d = host::drivers::vesa::driver().lock();
        d.fill_rects.iter().all(|&(_, _, w, h)| w <= 780 && h <= 580)
    };
    check!("graphical-small-screen-bounded-rect", bounded);
    reset_all();
    write_disk(SETUP_FILE, "state=pending\n");
    feed(b"\n\n\njeff\npassword123\npassword123\n");
    check!("serial-only-no-presents", run_wizard()
        && host::drivers::vesa::driver().lock().presents == 0);


    // --- Round 32 Jeff boundary method: limit-1/limit/
    // limit+1, seeded random in/above/below range, and
    // storage-type extremes (i32 offset, u32 screen).
    reset_all();
    for (len, ok) in [(0usize, false), (1, true), (31, true),
                      (32, true), (33, false)] {
        check!(&format!("bound-host-{len}"),
            valid_hostname(&"a".repeat(len)) == ok);
        check!(&format!("bound-admin-{len}"),
            valid_admin_name(&"a".repeat(len)) == ok);
    }
    for (len, ok) in [(47usize, true), (48, true), (49, false)] {
        check!(&format!("bound-tz-{len}"),
            valid_timezone(&format!("A/{}", "b".repeat(len - 2))) == ok);
    }
    for (off, ok) in [(-721, false), (-720, true), (-719, true),
                      (839, true), (840, true), (841, false),
                      (i32::MIN, false), (i32::MAX, false),
                      (-1073741824, false), (1073741823, false)] {
        let mut cfg = SetupConfig {
            state: SetupState::Done,
            hostname: String::from("lenaos"),
            locale: String::from("en-GB"),
            timezone: String::from("Foo/Bar"),
            tz_offset_min: off,
            admin: String::from("jeff"),
            welcome_done: false,
        };
        check!(&format!("bound-offset-{off}"), save(&cfg) == ok);
        cfg.tz_offset_min = 0;
        let _ = cfg;
    }
    // Seeded xorshift random strings vs independent rules.
    let mut seed = 0x1234_5678_9abc_def1u64;
    let mut next = move || {
        let mut x = seed;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        seed = x; x
    };
    let charset: &[u8] = b"abcXYZ019-._/= \n";
    for i in 0..60 {
        let len = (next() % 40) as usize;
        let text: String = (0..len).map(|_| {
            charset[(next() as usize) % charset.len()] as char
        }).collect();
        let host_ok = !text.is_empty() && text.len() <= 32
            && !text.starts_with('-') && !text.ends_with('-')
            && text.bytes().all(|b| b.is_ascii_lowercase()
                || b.is_ascii_digit() || b == b'-');
        check!(&format!("rand-host-{i}"), valid_hostname(&text) == host_ok);
        let admin_ok = !text.is_empty() && text.len() <= 32
            && !text.starts_with('.') && !text.starts_with('-')
            && text.bytes().all(|b| b.is_ascii_alphanumeric()
                || matches!(b, b'.' | b'_' | b'-'));
        check!(&format!("rand-admin-{i}"),
            valid_admin_name(&text) == admin_ok);
    }
    for (w, h) in [(0u32, 0u32), (39, 39), (40, 40), (41, 41),
                   (u32::MAX, u32::MAX), (u32::MAX / 2, 800)] {
        reset_all();
        write_disk(SETUP_FILE, "state=pending\n");
        host::drivers::vesa::set_initialized(true);
        host::drivers::vesa::set_size(w, h);
        feed(b"\x03");
        let _ = run_wizard();
        let bounded = {
            let d = host::drivers::vesa::driver().lock();
            d.fill_rects.iter().all(|&(_, _, rw, rh)| rw <= 780 && rh <= 580)
        };
        check!(&format!("bound-geometry-{w}x{h}"), bounded);
    }

    unsafe {
        println!("setup differential: {}/{} passed",
            PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
