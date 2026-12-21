// Differential vectors for src/lib.rt. Round 35 (21 Dec 2026):
// the component was stale in its README/tests only -- the body
// already matched current LenaOS (2,325 lines) including the
// protected-path check in check_file_read, so the old
// "file.read grant reads /APPKEY.TXT" pin failed 71/72 before
// this round. Round 35 fixes both copies: session grant no
// longer shadows a later deny; web origin identity includes a
// non-default port; port-declared network.https origins work;
// leading-zero/decimal/hex/IPv6-local/sub.localhost hosts are
// local; service ports (incl. RDP/VNC) block pages but not
// typed user navigation; request() never queues
// never-grantable/mail/file capabilities; effective_capabilities
// only lists what can() authorises; empty/mismatched store code
// hash quarantines to sideloaded and /APPS/ADDED is never
// first-party; capability/field validation stops grant-file
// line forgery; import refuses shell/protected-file grants;
// picker grants refuse web/protected and explicit deny wins;
// actor is a stack; guard_user_write refuses app-data and
// other users' homes; add-only check refuses existing files;
// clear_app_data is recursive; stats are per principal;
// strict URL port/host and canonical-path alias rejection;
// corrupt-key deny/revoke still applies for the session.
// NOT run against Rattle; contract-stripped Rust with the real
// sha256 sibling. One sequential main (global broker statics).
//   { echo 'pub mod sha256 {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       ../sha256/src/lib.rt | sed 's/, Drop)/)/g; s/(Drop, /(/g'; \
//     echo '}'; echo 'pub mod permissions {'; echo 'use crate::sha256;'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       src/lib.rt | sed 's/, Drop)/)/g; s/(Drop, /(/g; s/ + Drop + Unconditional)/)/g; s/ + Drop)/)/g; s/self\.0\.lock()/self.0.lock().unwrap()/g'; \
//     echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on \
//     tests/differential.rs -o /tmp/diff-permissions \
//     && timeout 60 /tmp/diff-permissions
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{permissions, sha256};
use lib::permissions::host;
use lib::permissions::*;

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

fn mk(tier: Tier, app_id: &str, declared: &[&str]) -> Principal {
    Principal {
        user: "jeff".to_string(),
        app_id: app_id.to_string(),
        name: app_id.to_string(),
        tier,
        signer: "test-signer".to_string(),
        code_hash: String::new(),
        declared: declared.iter().map(|c| c.to_string()).collect(),
        source_url: String::new(),
        source_path: String::new(),
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    host::fs::boot_disk::reset();
    host::users::set_current_user(None);
    host::drivers::timer::set_ms(1_000);
    host::crypto::rng::reseed(0x1234_5678_9abc_def0);

    // In-source selftest whole under the D3 host stub.
    check!("selftest 33/33 (host stub)", selftest() == (33, 0));
    host::fs::boot_disk::reset();
    invalidate_grant_cache();

    // Capability names: aliases, optional suffix, dedupe,
    // storage.private always present.
    check!("normalize aliases",
        normalize_capability(" Local Storage ") == "storage.private"
        && normalize_capability("internet") == "network.web"
        && normalize_capability("Camera (optional)") == "camera"
        && normalize_capability("PHOTOS") == "photos.read_selected"
        && normalize_capabilities("camera; camera, audio")
            == ["camera", "audio.playback", "storage.private"]
        && normalize_capabilities("") == ["storage.private"]);
    check!("dangerous classification",
        is_dangerous("camera") && is_dangerous("unknown.thing")
        && is_dangerous("file.read:/APPKEY.TXT")
        && !is_dangerous("storage.private")
        && !is_dangerous("clipboard.write")
        && !is_dangerous("network.https:api.example.com")
        && is_dangerous("network.lan:printer.local"));
    check!("describe",
        describe_capability("camera") == "use the camera"
        && describe_capability("network.https:x.io") == "contact x.io"
        && describe_capability("file.read:/A.TXT") == "read /a.txt" // normalise lowercases paths (finding)
        && describe_capability("weird.cap") == "weird cap");
    // Hierarchy via declares(): manage > modify/delete >
    // read_library > read_selected; add is separate.
    let hier = mk(Tier::Store, "hier", &["documents.modify", "photos.delete", "music.manage"]);
    check!("capability hierarchy",
        hier.declares("documents.read_library")
        && hier.declares("documents.add")
        && !hier.declares("documents.delete")
        && hier.declares("photos.read_selected")
        && !hier.declares("photos.add")
        && hier.declares("music.delete")
        && !hier.declares("documents.manage"));

    // can() matrix.
    let fp = mk(Tier::FirstParty, "fp", &["camera", "mail.send", "system.write"]);
    let store = mk(Tier::Store, "store1", &["camera", "storage.private", "mail.send"]);
    let web = mk(Tier::Web, "web1", &[]);
    check!("can first-party declared only",
        fp.can("camera") && fp.can("mail.send")
        && !fp.can("microphone")
        && !fp.can("system.write")); // never grantable
    check!("can store/web normal + dangerous",
        store.can("storage.private") && !store.can("audio.playback")
        && !store.can("camera") // dangerous, no grant yet
        && !store.can("mail.send") // first-party only
        && web.can("storage.private") && web.can("clipboard.write")
        && web.can("network.none") && !web.can("clipboard.read")
        && !web.can("camera"));
    set_grant(&store, "camera", GrantMode::Always);
    check!("can store dangerous with grant", store.can("camera"));
    // Once: can() does not consume, authorize() does.
    set_grant(&store, "microphone", GrantMode::Once);
    // (microphone undeclared for store: can() still false)
    check!("store undeclared dangerous denied despite grant",
        !store.can("microphone"));
    let store2 = mk(Tier::Store, "store2", &["camera"]);
    set_grant(&store2, "camera", GrantMode::Once);
    check!("authorize consumes once",
        store2.can("camera") && store2.authorize("camera")
        && !store2.can("camera") && !store2.authorize("camera"));
    // Round 35: latest decision wins across session/persisted.
    let store3 = mk(Tier::Store, "store3", &["camera"]);
    set_grant(&store3, "camera", GrantMode::WhileUsing);
    set_grant(&store3, "camera", GrantMode::Deny);
    check!("later persisted deny beats session while-using",
        !store3.can("camera"));
    set_grant(&store3, "camera", GrantMode::WhileUsing);
    check!("later while-using beats persisted deny", store3.can("camera"));
    set_grant(&store3, "camera", GrantMode::Deny);
    remove_grant(&store3, "camera");
    check!("remove_grant clears both", !store3.can("camera"));
    // Round 35: never-grantable grants are refused at set time
    // and never present as effective.
    set_grant(&web, "system.write", GrantMode::Always);
    set_grant(&web, "camera", GrantMode::Always);
    check!("effective lists only authorisable grants",
        !web.effective_capabilities().contains(&"system.write".to_string())
        && web.effective_capabilities().contains(&"camera".to_string())
        && !web.can("system.write") && web.can("camera"));
    revoke_all(&web);
    check!("revoke_all", !web.can("camera"));

    // Principal resolution.
    let writer = principal_for_url("file:///APPS/richtext-editor.html");
    check!("writer first-party",
        writer.tier == Tier::FirstParty
        && writer.app_id == "org.lenaos.writer"
        && writer.user == "guest" && writer.can("documents.modify"));
    check!("downloads copy is sideloaded",
        principal_for_url("file:///DOWNLOAD/sheet.html").tier == Tier::Sideloaded);
    check!("root + games first-party, apps game not",
        principal_for_url("file:///CHESS.HTM").app_id == "org.lenaos.game.chess"
        && principal_for_url("file:///GAMES/SNAKE.HTML").tier == Tier::FirstParty
        && principal_for_url("file:///APPS/CHESS.HTM").tier == Tier::Sideloaded);
    // Store identity from registry + catalogue (stub disk).
    host::fs::boot_disk::write_file("/APPS/ADDED/REG.TXT",
        b"com.example.app|1.0|abc123|camera, documents.read_library\n");
    host::fs::boot_disk::write_file("/STORE/CATALOG.TXT",
        b"com.example.app|EXAMPLE.HTM|x|x|x|Example App\n");
    let app = principal_for_url_with_hash("file:///APPS/ADDED/EXAMPLE.HTM", "ABC123");
    check!("store principal from registry",
        app.tier == Tier::Store && app.name == "Example App"
        && app.declares("camera") && app.signer == "lenaos-store");
    check!("store hash mismatch or empty hash quarantined",
        principal_for_url_with_hash("file:///APPS/ADDED/EXAMPLE.HTM", "deadbeef").tier
            == Tier::Sideloaded
        && principal_for_url("file:///APPS/ADDED/EXAMPLE.HTM").tier == Tier::Sideloaded);
    check!("unregistered sheet in ADDED is sideloaded",
        principal_for_url("file:///APPS/ADDED/SHEET.HTML").tier == Tier::Sideloaded);
    // Web identity includes non-default port; sideloaded id
    // is case-insensitive on path.
    check!("web origin includes non-default port only",
        principal_for_url("https://example.com:8443/a").app_id
            != principal_for_url("https://example.com/b").app_id
        && principal_for_url("https://example.com:443/a").app_id
            == principal_for_url("https://example.com/b").app_id
        && principal_for_url("http://example.com:80/a").app_id
            == principal_for_url("http://example.com/b").app_id);
    check!("sideloaded id case-insensitive",
        principal_for_url("file:///DOWNLOAD/Evil.HTM").app_id
            == principal_for_url("file:///download/EVIL.htm").app_id);
    check!("garbage url sideloaded document",
        principal_for_url("not a url").tier == Tier::Sideloaded);

    // URL / path parsing quirks.
    let u = parse_url("HTTPS://Example.COM.:8443/p?q=1").unwrap();
    check!("parse_url host/port/path",
        u.scheme == "https" && u.host == "example.com" && u.port == 8443
        && u.path == "/p");
    check!("parse_url port boundaries",
        parse_url("https://example.com:65535/").map(|u| u.port) == Some(65535)
        && parse_url("https://example.com:65536/").is_none()
        && parse_url("https://example.com:99999/").is_none()
        && parse_url("https://example.com:/").is_none()
        && parse_url("https://[::1]:8443/").map(|u| u.port) == Some(8443)
        && parse_url("https://[::1]junk/").is_none()
        && parse_url("https://[::1]:99999/").is_none());
    check!("parse_url rejects userinfo/underscore/control/space",
        parse_url("https://user@example.com/").is_none()
        && parse_url("https://exa_mple.com/").is_none()
        && parse_url("https://example.com/\r\n").is_none()
        && parse_url("https://exa mple.com/").is_none()
        && parse_url("https://a..b/").is_none()
        && parse_url("1https://example.com/").is_none());
    check!("canonical_path",
        canonical_path("/a/./b/../c").as_deref() == Some("/a/c")
        && canonical_path("/../etc").is_none()
        && canonical_path("C:/windows").is_none()
        && canonical_path("/APPS/EVIL~1.HTM").is_none()
        && canonical_path("/a%2fb").as_deref() == Some("/a/b")
        && canonical_path("/APPKEY.TXT.").is_none()
        && canonical_path("/APPKEY.TXT ").is_none()
        && canonical_path("/a%00b").is_none()
        && canonical_path("/a%5cb").is_none()
        && canonical_path("/.../x").is_none()
        && canonical_path("/").as_deref() == Some("/"));
    check!("protected paths",
        is_protected_path("/APPKEY.TXT") && is_protected_path("/apps/x.htm")
        && is_protected_path("/DATA/secret") && !is_protected_path("/DOWNLOAD/x.htm")
        && is_protected_path("/bad\\path")); // invalid = protected

    // Grant persistence: HMAC file on stub disk, tamper
    // fails closed, restore works.
    let gapp = mk(Tier::Store, "gapp", &["camera"]);
    set_grant(&gapp, "camera", GrantMode::Always);
    let saved = String::from_utf8(
        host::fs::boot_disk::read_file("/APPPERM.TXT").unwrap()).unwrap();
    check!("grant file hmac shape",
        saved.contains("jeff|gapp|test-signer|camera|always")
        && saved.contains("#hmac="));
    host::fs::boot_disk::write_file("/APPPERM.TXT",
        saved.replacen("camera", "microphone", 1).as_bytes());
    invalidate_grant_cache();
    check!("tampered grant file ignored", !gapp.can("camera"));
    host::fs::boot_disk::write_file("/APPPERM.TXT", saved.as_bytes());
    invalidate_grant_cache();
    check!("restored grant file honoured", gapp.can("camera"));

    // Export/import: counts, skips, and the protected-read
    // finding chained through an imported file grant.
    let export = export_grants();
    check!("export has no key/hmac",
        export.starts_with("# LenaOS grants export v1")
        && !export.contains("#hmac="));
    let (imported, skipped) = import_grants(
        "# LenaOS grants export v1\n\
         guest|org.lenaos.writer|lenaos-system|camera|always\n\
         guest|org.lenaos.writer|lenaos-system|shell|always\n\
         guest|org.lenaos.writer|lenaos-system|file.read:/APPKEY.TXT|always\n\
         guest|no.such.app|lenaos-system|camera|always\n\
         guest|org.lenaos.writer|wrong-signer|camera|always\n\
         guest|org.lenaos.writer|lenaos-system|camera|while\n\
         guest|org.lenaos.writer|lenaos-system|camera|bogus\n\
         guest|org.lenaos.writer|lenaos-system|mail.send|always\n\
         guest|com.example.app|lenaos-store|microphone|always\n\
         malformed|line\n");
    check!("import counts", imported == 1 && skipped == 8);
    check!("first-party can/effective ignore imported grant",
        !writer.can("camera") && !writer.can("shell")
        && !writer.effective_capabilities().contains(&"camera".to_string()));
    check!("protected path never picker-readable",
        check_file_read(&writer, "/APPKEY.TXT").is_err()
        && check_file_write(&writer, "/APPKEY.TXT", false).is_err()
        && check_file_delete(&writer, "/APPKEY.TXT").is_err()
        && check_file_read(&writer, "/APPS/SHEET.HTML").is_ok()
        && check_file_read(&app, "/STORE/CATALOG.TXT").is_ok()
        && check_file_read(&app, "/APPS/ADDED/EXAMPLE.HTM").is_ok());

    // Prompts: request queues, dedupes, resolves; even
    // never-grantable caps queue (finding).
    let before = pending_prompts().len();
    check!("request queues prompt",
        !web.request("camera") && pending_prompts().len() == before + 1
        && !web.request("camera") && pending_prompts().len() == before + 1);
    let pid = pending_prompts().last().unwrap().id;
    check!("resolve while-using",
        resolve_prompt(pid, GrantMode::WhileUsing).is_some() && web.can("camera"));
    remove_grant(&web, "camera");
    check!("request never queues never-grantable/mail/file",
        !web.request("system.write") && !web.request("shell")
        && !web.request("mail.send")
        && !web.request("file.read:/APPKEY.TXT")
        && !web.request("file.read:/HOME/12345678/DOCS/X.TXT")
        && pending_prompts().is_empty());
    for q in pending_prompts() { let _ = resolve_prompt(q.id, GrantMode::Deny); }
    check!("prompts drained", pending_prompts().is_empty());

    // File broker: private roots, picker once + grace,
    // collection hierarchy and trash, quotas, leaf rules.
    check!("short_hash/private_root shape",
        short_hash("") == "e3b0c442"
        && writer.private_root().starts_with("/APPDATA/")
        && writer.private_root().len() == "/APPDATA/".len() + 17);
    check!("private broker round-trip + leaf rules",
        private_write(&writer, "note.txt", b"hi").is_ok()
        && private_read(&writer, "NOTE.TXT").unwrap() == b"hi"
        && private_list(&writer) == ["NOTE.TXT"]
        && private_write(&writer, "TOOLONGNAME.TXT", b"x").is_err()
        && private_write(&writer, "../EVIL.TXT", b"x").is_err()
        && private_delete(&writer, "NOTE.TXT").is_ok()
        && private_read(&writer, "NOTE.TXT").is_err());
    check!("private quota",
        private_write(&writer, "BIG.BIN", &vec![0u8; PRIVATE_QUOTA + 1]).is_err());
    host::drivers::timer::set_ms(100_000);
    let side = principal_for_url("file:///DOWNLOAD/EVIL.HTM");
    grant_file_access(&side, "/ONCE.TXT", false, GrantMode::Once);
    check!("picker once + grace window",
        check_file_read(&side, "/ONCE.TXT").is_ok()
        && check_file_read(&side, "/ONCE.TXT").is_ok());
    host::drivers::timer::set_ms(100_000 + ONCE_GRACE_MS_TEST + 1);
    check!("picker once expires after grace",
        check_file_read(&side, "/ONCE.TXT").is_err());
    for q in pending_prompts() { let _ = resolve_prompt(q.id, GrantMode::Deny); }
    // Collection write/trash/delete with writer's modify.
    check!("collection write/read/trash",
        collection_write(&writer, "documents", "DOC1.TXT", b"v1", false).is_ok()
        && collection_read(&writer, "documents", "DOC1.TXT").unwrap() == b"v1"
        && collection_write(&writer, "documents", "DOC1.TXT", b"v2", false).is_ok()
        && host::fs::boot_disk::list_dir(&writer.trash_root())
            .map(|v| v.len()).unwrap_or(0) == 1
        // modify does not imply delete: Writer cannot
        // delete documents through the broker (finding).
        && collection_delete(&writer, "documents", "DOC1.TXT").is_err());
    check!("sideloaded collection denied + prompts",
        collection_read(&side, "photos", "A.JPG").is_err()
        && collection_list(&side, "photos").is_err());
    for q in pending_prompts() { let _ = resolve_prompt(q.id, GrantMode::Deny); }
    // Add-only: check passes on existing file (finding),
    // collection_write refuses.
    let adder = mk(Tier::Store, "adder", &["downloads.add"]);
    set_grant(&adder, "downloads.add", GrantMode::Always);
    let dl = format!("{}/EXIST.TXT", adder.collection_root("downloads").unwrap());
    host::fs::boot_disk::write_file(&dl, b"old");
    check!("add-only check and write refuse existing",
        check_file_write(&adder, &dl, true).is_err()
        && collection_write(&adder, "downloads", "EXIST.TXT", b"new", true).is_err()
        && collection_write(&adder, "downloads", "FRESH.TXT", b"new", true).is_ok());
    // clear_app_data: top-level only, partition recorded.
    private_write(&writer, "TOP.TXT", b"x").unwrap();
    let nested = format!("{}/SUB", writer.private_root());
    host::fs::boot_disk::create_dir(&nested);
    host::fs::boot_disk::write_file(&format!("{}/DEEP.TXT", nested), b"y");
    let cleared = clear_app_data(&writer);
    check!("clear_app_data recursive",
        cleared.starts_with("cleared 2 file(s)")
        && !host::fs::boot_disk::is_file(&format!("{}/DEEP.TXT", nested))
        && host::browser::js::cleared_partitions()
            .contains(&writer.storage_partition()));

    // Drafts: no capability check (finding), FIFO cap 16.
    for i in 0..17 {
        compose_draft(&web, &format!("to{}", i), "s", "b");
    }
    check!("compose_draft unchecked + FIFO (finding)",
        mail_drafts().len() == 16 && mail_drafts()[0].1 == "to1");

    // Network broker.
    let weather = principal_for_url("file:///WEATH.HTM");
    check!("declared origin ok, others denied",
        check_network(&weather, "https://api.open-meteo.com/v1", false).is_ok()
        && check_network(&weather, "https://example.com/", false).is_err()
        && check_network(&weather, "http://api.open-meteo.com/", false).is_err());
    let portapp = mk(Tier::Store, "portapp",
        &["network.https:api.example.com:8443"]);
    check!("port-declared origin usable, other ports not",
        portapp.can("network.https:api.example.com:8443")
        && check_network(&portapp, "https://api.example.com:8443/", false).is_ok()
        && check_network(&portapp, "https://api.example.com/", false).is_err()
        && check_network(&portapp, "https://api.example.com:8444/", false).is_err());
    check!("web local forms",
        check_network(&web, "http://192.168.1.1/", false).is_err()
        && check_network(&web, "http://localhost./", false).is_err()
        && check_network(&web, "http://[::1]/", false).is_err()
        && check_network(&web, "http://0177.0.0.1/", false).is_err()
        && check_network(&web, "http://2130706433/", false).is_err()
        && check_network(&web, "http://0x7f000001/", false).is_err()
        && check_network(&web, "http://127.1/", false).is_err()
        && check_network(&web, "http://[fe80::1]/", false).is_err()
        && check_network(&web, "http://[fd00::1]/", false).is_err()
        && check_network(&web, "http://[::ffff:127.0.0.1]/", false).is_err()
        && check_network(&web, "http://sub.localhost/", false).is_err()
        && check_network(&web, "https://93.184.216.34/", false).is_ok());
    check!("service ports block pages, not typed user navigation",
        check_network(&web, "https://example.com:587/", false).is_err()
        && check_network(&web, "https://example.com:3389/", false).is_err()
        && check_network(&web, "https://example.com:5900/", false).is_err()
        && check_network(&web, "http://192.168.1.1:587/", true).is_ok()
        && check_network(&web, "http://192.168.1.1/", true).is_ok());
    let lan = mk(Tier::Store, "lanapp", &["network.lan:printer.local"]);
    check!("lan needs grant, then http allowed",
        check_network(&lan, "http://printer.local/", false).is_err());
    set_grant(&lan, "network.lan:printer.local", GrantMode::Always);
    check!("lan granted",
        check_network(&lan, "http://printer.local/", false).is_ok()
        && check_resolved_ip(&lan, "printer.local", [192, 168, 1, 5], false).is_ok());
    check!("resolved-ip rebinding net",
        check_resolved_ip(&web, "example.com", [127, 0, 0, 1], false).is_err()
        && check_resolved_ip(&web, "example.com", [127, 0, 0, 1], true).is_ok()
        && check_resolved_ip(&web, "example.com", [93, 184, 216, 34], false).is_ok());

    // Stats: rate, quota, bypass, app_id keying, notify.
    host::drivers::timer::set_ms(1_000_000);
    let stats = mk(Tier::Store, "stats-app", &[]);
    let mut ok = 0;
    for _ in 0..(NETWORK_RATE_PER_MIN + 1) {
        if record_network(&stats, "example.com", 10).is_ok() { ok += 1; }
    }
    check!("network rate limit", ok == NETWORK_RATE_PER_MIN
        && network_stats("stats-app").requests == NETWORK_RATE_PER_MIN as u64);
    host::drivers::timer::set_ms(1_060_000);
    check!("rate window resets",
        record_network(&stats, "example.com", 10).is_ok());
    let quota = mk(Tier::Store, "quota-app", &[]);
    check!("byte quota recorded before refusal (finding)",
        record_network(&quota, "example.com", NETWORK_SESSION_QUOTA + 1).is_err()
        && network_stats("quota-app").bytes == NETWORK_SESSION_QUOTA + 1
        && record_network(&quota, "example.com", 0).is_err());
    record_network_bytes(&quota, 1_000_000); // no check at all
    check!("record_network_bytes bypass (finding)",
        network_stats("quota-app").bytes == NETWORK_SESSION_QUOTA + 1_000_001);
    let dests = mk(Tier::Store, "dest-app", &[]);
    for i in 0..17 {
        let _ = record_network(&dests, &format!("h{}.example", i), 1);
    }
    check!("destinations capped at 16",
        network_stats("dest-app").destinations.len() == 16);
    let clock = principal_for_url("file:///CLOCK.HTM");
    let mut notes = 0;
    for _ in 0..(MAX_NOTIFICATIONS_PER_MIN + 1) {
        if record_notification(&clock) { notes += 1; }
    }
    host::drivers::timer::set_ms(1_120_000);
    check!("notification rate + reset",
        notes == MAX_NOTIFICATIONS_PER_MIN && record_notification(&clock)
        && !record_notification(&web)); // web cannot notify

    // Actor / guards.
    check!("no actor = native, guard passes",
        guard_write("/KERNEL.ELF") && actor().is_none());
    enter_actor(&side);
    enter_actor(&writer); // nested: inner actor guards
    check!("nested enter_actor is a stack",
        actor().map(|a| a.app_id) == Some(writer.app_id.clone())
        && !guard_write("/KERNEL.ELF"));
    exit_actor();
    check!("exit_actor restores outer",
        actor().map(|a| a.app_id) == Some(side.app_id.clone()));
    exit_actor();
    check!("actor cleared", actor().is_none()
        && with_actor(&writer, || guard_write(
            &format!("{}/X.TXT", writer.private_root())))
        && actor().is_none());
    host::users::set_current_user(Some(host::users::User {
        username: "jeff".to_string(), is_admin: false }));
    check!("guard_user_write non-admin scope",
        !guard_user_write("/KERNEL.ELF")
        && !guard_user_write("/APPDATA/aaaaaaaa/bbbbbbbb/SECRET.TXT")
        && !guard_user_write("/APPCACHE/aaaaaaaa/bbbbbbbb/X.TXT")
        && !guard_user_write("/TRASH/aaaaaaaa/X.TXT")
        && !guard_user_write("/HOME/cccccccc/DOCS/X.TXT")
        && guard_user_write(&format!("/HOME/{}/DOCS/X.TXT", short_hash("jeff")))
        && guard_user_write("/DOWNLOAD/X.TXT"));
    host::users::set_current_user(None);
    check!("guard_user_write serial = admin", guard_user_write("/KERNEL.ELF"));
    check!("system broker elevates caller",
        with_system_broker(|| host::fs::boot_disk::caller())
            == host::fs::boot_disk::WriteCaller::System
        && host::fs::boot_disk::caller()
            == host::fs::boot_disk::WriteCaller::User);

    // Settings / serial surface.
    check!("known_apps + find_app",
        known_apps().len() == 16
        && find_app("writer").map(|p| p.app_id)
            == Some("org.lenaos.writer".to_string())
        && find_app("Example App").is_some());
    check!("settings lines",
        settings_lines().iter().any(|l| l.contains("Writer [first-party]"))
        && settings_lines_cached().iter().any(|l| l.contains("Example App")));
    handle_command("check Writer documents.modify");
    handle_command("prompts");
    handle_command("bogus");


    // ---- Round 35 additions: boundary±1, seeded random,
    // type extremes (Jeff's method). ----
    // Grant-file forgery via capability/field separators.
    let forge = mk(Tier::Store, "forge", &["camera"]);
    set_grant(&forge, "camera|always\njeff|forge|test-signer|microphone", GrantMode::Always);
    set_grant(&forge, "camera\nalways", GrantMode::Always);
    let mut bad_user = mk(Tier::Store, "forge2", &["camera"]);
    bad_user.user = "jeff|evil".to_string();
    set_grant(&bad_user, "camera", GrantMode::Always);
    check!("capability/field injection refused",
        !forge.can("camera") && !export_grants().contains("microphone|always")
        && !bad_user.can("camera"));
    // Signer isolation on remove.
    let sig_a = mk(Tier::Store, "sigapp", &["camera"]);
    let mut sig_b = sig_a.clone();
    sig_b.signer = "other-signer".to_string();
    set_grant(&sig_a, "camera", GrantMode::Always);
    set_grant(&sig_b, "camera", GrantMode::Always);
    remove_grant(&sig_a, "camera");
    check!("remove_grant is signer-scoped",
        !sig_a.can("camera") && sig_b.can("camera"));
    // Picker: explicit deny under a broader allow wins; web and
    // protected grants refused; effective lists file grant.
    let picker = mk(Tier::Sideloaded, "picker1", &[]);
    grant_file_access(&picker, "/SHARED", false, GrantMode::Always);
    set_grant(&picker, "file.read:/shared/secret.txt", GrantMode::Deny);
    check!("picker deny wins over broader allow",
        check_file_read(&picker, "/SHARED/OK.TXT").is_ok()
        && check_file_read(&picker, "/SHARED/SECRET.TXT").is_err()
        && picker.can("file.read:/shared")
        && picker.effective_capabilities()
            .contains(&"file.read:/shared".to_string()));
    grant_file_access(&web, "/SHARED/OK.TXT", false, GrantMode::Always);
    grant_file_access(&picker, "/APPKEY.TXT", false, GrantMode::Always);
    check!("web/protected picker grants refused",
        check_file_read(&web, "/SHARED/OK.TXT").is_err()
        && check_file_read(&picker, "/APPKEY.TXT").is_err());
    // file:// authority cannot borrow a system location.
    check!("file authority rejected",
        principal_for_url("file://evil.example/APPS/SHEET.HTML").tier
            == Tier::Sideloaded
        && principal_for_url("file://localhost/APPS/SHEET.HTML").tier
            == Tier::FirstParty);
    // Prompt per-app cap (4) under the global cap (32).
    let spam = mk(Tier::Web, "spam1", &[]);
    for cap in ["camera", "microphone", "location.coarse",
                "contacts.read", "calendar.read", "clipboard.read"] {
        let _ = spam.request(cap);
    }
    check!("prompt per-app cap",
        pending_prompts().iter().filter(|q| q.principal.app_id == "spam1").count() == 4);
    for q in pending_prompts() { let _ = resolve_prompt(q.id, GrantMode::Deny); }
    // Stats per principal: same app_id, different user.
    let mut stats_b = mk(Tier::Store, "quota-app", &[]);
    stats_b.user = "penny".to_string();
    check!("network stats per user",
        record_network(&stats_b, "example.com", 10).is_ok());
    // Extremes: byte quota saturates, never wraps to allowed.
    let huge = mk(Tier::Store, "huge-app", &[]);
    check!("network bytes extreme saturates",
        record_network(&huge, "example.com", u64::MAX).is_err()
        && record_network(&huge, "example.com", 0).is_err()
        && network_stats("huge-app").bytes == u64::MAX);
    // Bounded declared list / import.
    let many_caps = (0..1000).map(|i| format!("cap{}", i))
        .collect::<Vec<_>>().join(",");
    check!("normalize_capabilities bounded",
        normalize_capabilities(&many_caps).len() <= 65);
    let many_lines = "guest|org.lenaos.writer|lenaos-system|camera|always\n"
        .repeat(2000);
    let (imp, _sk) = import_grants(&many_lines);
    check!("import bounded", imp <= 1024);
    // Invalid serial grant mode does not grant.
    handle_command("grant Writer camera bogusmode");
    check!("serial grant invalid mode refused", !writer.can("camera"));
    handle_command("grant Writer shell always");
    check!("serial grant shell refused", !writer.can("shell"));
    // Private quota counts beyond 256 files.
    let qapp = mk(Tier::Store, "qapp", &[]);
    for i in 0..300 {
        host::fs::boot_disk::write_file(
            &format!("{}/F{:03}.TXT", qapp.private_root(), i),
            &vec![0u8; 60_000]);
    }
    check!("private quota counts all files",
        private_write(&qapp, "NEW.TXT", b"x").is_err());
    // Reserved leaf names.
    check!("reserved leaf names refused",
        private_write(&writer, "CON.TXT", b"x").is_err()
        && private_write(&writer, "NUL", b"x").is_err()
        && private_write(&writer, "OK.TXT", b"x").is_ok());
    // Seeded-random invariants: never-grantable always refused,
    // protected reads always refused, ports always in range,
    // local forms always blocked for web.
    let mut rng: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = move || {
        rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng
    };
    let caps = ["shell", "system.write", "credentials.raw",
                "network.raw", "process.launch", "mail.send",
                "camera", "documents.manage", "documents.evil"];
    let paths = ["/APPKEY.TXT", "/APPPERM.TXT", "/KERNEL.ELF",
                 "/USERS.TXT", "/VAULT.IMG", "/SETTINGS.CFG"];
    let mut inv = true;
    for _ in 0..2000 {
        let c = caps[(next() % caps.len() as u64) as usize];
        let path = paths[(next() % paths.len() as u64) as usize];
        let port = next() % 200_000;
        if matches!(c, "shell" | "system.write" | "credentials.raw"
                    | "network.raw" | "process.launch")
            && (web.can(c) || store.can(c) || fp.can(c)) { inv = false; }
        if check_file_read(&web, path).is_ok()
            || check_file_read(&picker, path).is_ok() { inv = false; }
        if let Some(u) = parse_url(&format!("https://example.com:{}/", port)) {
            if u.port as u64 != port { inv = false; }
        } else if port <= 65535 { inv = false; }
        let a = next() % 256;
        if check_network(&web,
            &format!("http://192.168.{}.{}/", a, next() % 256), false).is_ok() {
            inv = false;
        }
    }
    for q in pending_prompts() { let _ = resolve_prompt(q.id, GrantMode::Deny); }
    check!("seeded-random invariants (2000)", inv);
    check!("manage does not imply unknown action",
        !hier.declares("documents.evil") && hier.declares("music.delete"));

    // Corrupt device key: fail closed, silent non-persist.
    host::fs::boot_disk::write_file("/APPKEY.TXT", b"not a key!!");
    invalidate_grant_cache();
    check!("corrupt key fails closed (finding)",
        backup_wrap_key().is_none()
        && export_grants() == "# LenaOS grants export v1\n");
    set_grant(&gapp, "camera", GrantMode::Always);
    check!("unpersisted grant applies for session, logged",
        gapp.can("camera"));
    set_grant(&gapp, "camera", GrantMode::Deny);
    check!("unpersisted deny applies for session", !gapp.can("camera"));
    // Key file embedding 64 hex chars in junk is corrupt.
    host::fs::boot_disk::write_file("/APPKEY.TXT",
        format!("junk {} junk", "a".repeat(64)).as_bytes());
    invalidate_grant_cache();
    check!("embedded-hex key file rejected", backup_wrap_key().is_none());
    host::fs::boot_disk::reset();
    invalidate_grant_cache();
    check!("fresh key minted under stub (deterministic RNG)",
        backup_wrap_key().map(|k| k.len()) == Some(32));

    unsafe {
        println!("{}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 {
            std::process::exit(1);
        }
    }
}

// The source grace constant is private; its value is
// stated in the source (10_000 ms) and pinned here.
const ONCE_GRACE_MS_TEST: u64 = 10_000;
