// Differential vectors for src/lib.rt. Proved round 27
// (21 Dec 2026); round 29 security slice updates the
// vectors to pin the FIXED behaviour (Jeff's policy):
// no default accounts (first-boot setup asks for the
// admin details), PBKDF2-HMAC-SHA256 with per-password
// salt + stored iterations (legacy credentials upgrade
// on login), credential fields private/Debug-redacted,
// 5-failure 1-hour lockout persisted across reboot,
// replace_all_with_admin only while setup is armed.
// Still pinned as-is: session mirrors/current_user
// stale after multi-session logout, deleting the
// current user, and deactivation not ending a session;
// username '/' accepted; duplicate check precedes
// validation; save is best-effort; load skips
// uppercase-hash, colon-in-home and malformed lines,
// duplicate id last wins, bad group ids dropped,
// is_admin only "1", empty/non-UTF8 file leaves
// current users standing. Round 27 additions kept:
// Jeff boundary method and the id-overflow bug pins.
// The strip recipe builds the sha256 sibling as a
// module and re-exports it at the crate root so
// `crate::sha256` resolves to the real sibling; the
// D3 host boundary (lazy global, in-memory disk, rng,
// time) is inside src/lib.rt itself. Tests are one
// sequential main: the manager is a global, as in the
// source.
//   { echo 'pub mod sha256 {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       ../sha256/src/lib.rt | sed -E 's/, Drop\)/)/g'; echo '}'; \
//     echo 'pub mod users {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       src/lib.rt | sed -E 's/, Drop\)/)/g; s/where fn\(\) -> T: Unconditional//g; s/\.lock\(\)/.lock().unwrap()/g; s/^use sha256;/use crate::sha256;/; s/USER_MANAGER\.lock\(\)\.unwrap\(\)/USER_MANAGER.lock()/g'; \
//     echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on \
//     tests/differential.rs -o /tmp/diff-users \
//     && timeout 120 /tmp/diff-users
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{sha256, users};
use lib::users::host;
use lib::users::*;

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
fn disk_text() -> String {
    String::from_utf8(
        host::fs::boot_disk::read_file("/users.txt").unwrap(),
    ).unwrap()
}
fn names() -> Vec<String> {
    list_users().iter().map(|u| u.username.clone()).collect()
}
fn cred_field(user: &str) -> String {
    for line in disk_text().lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 3 && parts[1] == user {
            return parts[2].to_string();
        }
    }
    String::new()
}

const T0: u64 = 1_767_000_000;

fn main() {
    host::fs::boot_disk::reset();
    host::rng::reset();
    host::time::set(T0, 0);

    // --- Round 29: NO defaults. Empty manager, setup
    // required; well-known credentials are dead.
    init();
    check!("no-default-accounts", names().is_empty() && !has_users());
    check!("admin-admin-dead", login("admin", "admin").is_none());
    check!("user-user-dead", login("user", "user").is_none());
    check!("no-session-can-administer", session_can_administer());
    check!("no-session-not-normal", !session_is_normal_user());
    check!("current-none", current_user().is_none());

    // --- replace_all refused until setup is armed,
    // and refused again once setup has completed.
    check!("replace-unarmed-refused",
        replace_all_with_admin("root", "rootpass")
            == Err(UserError::PermissionDenied));
    check!("begin-setup-no-session", begin_setup());
    let root_id = replace_all_with_admin("root", "rootpass").unwrap();
    check!("setup-admin-created", root_id == 1000
        && names() == vec!["root"] && has_users());
    check!("replace-after-setup-refused",
        replace_all_with_admin("mallory", "mallorypass")
            == Err(UserError::PermissionDenied));
    check!("replace-persisted",
        disk_text().starts_with("1000:root:v2$")
        && disk_text().contains(":1:1:/home/root:/bin/shell::0:0\n"));
    check!("save-as-system-caller",
        host::fs::boot_disk::last_write_caller()
            == Some(host::fs::boot_disk::WriteCaller::System));

    // --- Credential format: v2 PBKDF2, salt 16 bytes,
    // iterations stored; Debug redacts hash and salt.
    let cred = cred_field("root");
    let f: Vec<&str> = cred.split('$').collect();
    check!("cred-v2-shape", f.len() == 4 && f[0] == "v2");
    check!("cred-iterations", f[1] == PASSWORD_ITERATIONS.to_string());
    check!("cred-salt-16", f[2].len() == 32);
    check!("cred-hash-32", f[3].len() == 64);
    check!("cred-not-legacy",
        cred != hex(&sha256::hash(b"rootpassWebbOS")));
    let dbg = format!("{:?}", list_users());
    check!("debug-no-hash", !dbg.contains(f[3]));
    check!("debug-no-salt", !dbg.contains(f[2]));

    // --- Normal session: guards block administration,
    // including arming setup / replacing all accounts.
    let user_id = create_user("user", "userpass", false).unwrap();
    check!("login-wrong-password", login("root", "nope").is_none());
    check!("login-unknown-user", login("ghost", "rootpass").is_none());
    let s_user = login("user", "userpass").unwrap();
    check!("normal-mirror", session_is_normal_user());
    check!("normal-cannot-administer", !session_can_administer());
    check!("current-is-user",
        current_user().map(|u| u.username).as_deref() == Some("user"));
    check!("normal-create-blocked",
        create_user("mallory", "pass1234", true)
            == Err(UserError::PermissionDenied));
    check!("normal-delete-blocked",
        delete_user(1000) == Err(UserError::PermissionDenied));
    check!("normal-change-other-blocked",
        change_password(1000, "newpass1")
            == Err(UserError::PermissionDenied));
    check!("normal-begin-setup-refused", !begin_setup());
    check!("normal-replace-refused",
        replace_all_with_admin("mallory", "mallorypass")
            == Err(UserError::PermissionDenied));
    check!("accounts-unchanged", names() == vec!["root", "user"]);
    check!("own-change-no-old-password",
        change_password(user_id, "newpass1").is_ok());
    check!("logout-user", logout(s_user));
    check!("logout-twice-false", !logout(s_user));
    check!("mirrors-cleared", session_can_administer()
        && !session_is_normal_user() && current_user().is_none());
    check!("old-password-dead", login("user", "userpass").is_none());

    // --- Same password, different salts.
    create_user("twin1", "samepass", false).unwrap();
    create_user("twin2", "samepass", false).unwrap();
    check!("salts-differ", cred_field("twin1") != cred_field("twin2"));

    // --- Lockout: 4 failures ok, 5th locks 1 hour,
    // correct password refused, persisted, survives
    // reload, expires at exactly 3600s.
    for _ in 0..4 {
        check!("fail-under-limit", login("twin2", "wrongpass").is_none());
    }
    check!("not-locked-at-4", lockout_remaining_secs("twin2") == 0);
    check!("correct-at-4",
        login("twin2", "samepass").map(|s| logout(s)) == Some(true));
    for _ in 0..5 {
        check!("fail-to-limit", login("twin2", "wrongpass").is_none());
    }
    let r = lockout_remaining_secs("twin2");
    check!("locked-at-5", r > 0 && r <= LOCKOUT_SECS);
    check!("correct-refused-locked", login("twin2", "samepass").is_none());
    check!("lock-persisted", disk_text().contains(
        &format!(":5:{}\n", T0 + LOCKOUT_SECS)));
    init();
    check!("locked-after-reload", lockout_remaining_secs("twin2") > 0);
    host::time::advance_secs(LOCKOUT_SECS - 1);
    check!("locked-at-3599", login("twin2", "samepass").is_none());
    host::time::advance_secs(1);
    check!("unlocked-at-3600",
        login("twin2", "samepass").map(|s| logout(s)) == Some(true));

    // --- No wall clock: monotonic lock, reboot
    // re-runs the hour instead of clearing it.
    host::time::set(0, 0);
    for _ in 0..5 {
        let _ = login("twin2", "wrongpass");
    }
    check!("locked-no-clock", lockout_remaining_secs("twin2") > 0);
    host::time::set(0, 0);
    init();
    check!("locked-reboot-no-clock", lockout_remaining_secs("twin2") > 0);
    host::time::advance_secs(LOCKOUT_SECS);
    check!("unlocked-no-clock",
        login("twin2", "samepass").map(|s| logout(s)) == Some(true));
    host::time::set(T0 + 100_000, 0);

    // --- Validation (no session = administer).
    check!("empty-username",
        create_user("", "pass1234", false)
            == Err(UserError::InvalidUsername));
    check!("long-username",
        create_user(&"a".repeat(33), "pass1234", false)
            == Err(UserError::InvalidUsername));
    check!("colon-username",
        create_user("a:b", "pass1234", false)
            == Err(UserError::InvalidUsername));
    check!("newline-username",
        create_user("a\nb", "pass1234", false)
            == Err(UserError::InvalidUsername));
    check!("weak-password",
        create_user("alice", "abc", false)
            == Err(UserError::WeakPassword));
    check!("duplicate-before-validation",
        create_user("root", "abc", false)
            == Err(UserError::UsernameExists));
    let alice = create_user("alice", "alicepass", true).unwrap();
    let bob = create_user("bob", "bobpass", false).unwrap();
    check!("ids-sequential", bob == alice + 1);
    // '/' is accepted: home becomes a nested path.
    let slash = create_user("a/b", "slashpass", false).unwrap();
    check!("slash-username-accepted",
        list_users().iter().find(|u| u.id == slash)
            .map(|u| u.home_directory.as_str())
            == Some("/home/a/b"));
    check!("file-line-format-v2",
        cred_field("alice").starts_with("v2$")
        && disk_text().contains(":1:1:/home/alice:/bin/shell::0:0\n"));

    // --- Best-effort save: write failure, change stands.
    host::fs::boot_disk::set_write_ok(false);
    let carol = create_user("carol", "carolpass", true).unwrap();
    host::fs::boot_disk::set_write_ok(true);
    check!("save-failure-still-ok", names().contains(&"carol".into()));
    check!("save-failure-not-persisted", !disk_text().contains("carol"));

    // --- Multi-session logout leaves stale current/mirrors.
    let s_alice = login("alice", "alicepass").unwrap();
    let s_bob = login("bob", "bobpass").unwrap();
    check!("current-is-last-login",
        current_user().map(|u| u.username).as_deref() == Some("bob"));
    check!("logout-bob", logout(s_bob));
    check!("stale-current-after-logout",
        current_user().map(|u| u.username).as_deref() == Some("bob"));
    check!("stale-normal-mirror", session_is_normal_user());
    check!("logout-alice-clears", logout(s_alice)
        && current_user().is_none() && session_can_administer());

    // --- Deactivation blocks login, not existing session.
    let s_bob2 = login("bob", "bobpass").unwrap();
    check!("normal-set-active-blocked",
        set_user_active(bob, false)
            == Err(UserError::PermissionDenied));
    check!("logout-bob2", logout(s_bob2));
    check!("deactivate-bob", set_user_active(bob, false).is_ok());
    check!("inactive-cannot-login", login("bob", "bobpass").is_none());
    check!("reactivate-bob", set_user_active(bob, true).is_ok());
    check!("set-active-unknown",
        set_user_active(9999, true) == Err(UserError::UserNotFound));

    // --- Deleting the current (admin) user: stale mirrors.
    let s_carol = login("carol", "carolpass").unwrap();
    check!("delete-self-admin", delete_user(carol).is_ok());
    check!("deleted-session-gone", !logout(s_carol));
    check!("stale-current-deleted-user", current_user().is_none());
    check!("stale-admin-mirror", session_can_administer()
        && !session_is_normal_user());
    let s_root = login("root", "rootpass").unwrap();
    check!("logout-root-clears", logout(s_root)
        && current_user().is_none());

    // --- Last-admin protection (root+alice are admins).
    check!("delete-alice-admin", delete_user(alice).is_ok());
    check!("delete-last-admin",
        delete_user(root_id)
            == Err(UserError::CannotDeleteLastAdmin));
    check!("demote-last-admin-same-error",
        set_user_admin(root_id, false)
            == Err(UserError::CannotDeleteLastAdmin));
    check!("delete-unknown",
        delete_user(9999) == Err(UserError::UserNotFound));
    check!("change-unknown",
        change_password(9999, "pass1234")
            == Err(UserError::UserNotFound));
    print_users();
    print_sessions();

    // --- Load from disk: crafted legacy /users.txt.
    // Legacy credentials log in and upgrade to v2.
    let dave_hash = hex(&sha256::hash(b"davepassWebbOS"));
    let erin_hash = hex(&sha256::hash(b"erinpassWebbOS"))
        .to_uppercase();
    let crafted = format!(
        "2000:dave:{}:1:1:/home/dave:/bin/shell:1000,abc,1001\n\
         2001:erin:{}:0:1:/home/erin:/bin/shell:\n\
         not-a-user-line\n\
         xx:badid:{}:0:1:/home/bad:/bin/shell:\n\
         2002:frank:{}:0:1:/home/fr:ank:/bin/shell:\n\
         2000:dave2:{}:yes:1:/home/dave2:/bin/shell:\n",
        dave_hash, erin_hash, dave_hash, dave_hash, dave_hash);
    host::fs::boot_disk::write_file("/users.txt", crafted.as_bytes());
    init();
    check!("load-keeps-only-valid", names() == vec!["dave2"]);
    let dave2 = &list_users()[0];
    check!("load-duplicate-id-last-wins", dave2.id == 2000);
    check!("load-is-admin-only-1", !dave2.is_admin);
    check!("load-duplicate-overwrites-groups", dave2.groups.is_empty());
    let s_dave = login("dave2", "davepass").unwrap();
    check!("loaded-legacy-logins", s_dave > 0);
    check!("logout-dave-sessions", logout(s_dave)
        && session_can_administer());
    check!("legacy-upgraded-to-v2",
        cred_field("dave2").starts_with("v2$"));
    check!("legacy-login-after-upgrade",
        login("dave2", "davepass").map(|s| logout(s)) == Some(true));
    let gwen = create_user("gwen", "gwenpass", false).unwrap();
    check!("next-id-after-load", gwen == 2001);

    // --- Corrupt v2 iterations: line skipped.
    for (name, iters) in [("zero", "0"), ("absurd", "10000001"),
                          ("max", "4294967295")] {
        let line = format!(
            "2001:{}:v2${}${}${}:0:1:/home/{}:/bin/shell::0:0\n",
            name, iters, "00".repeat(16), "00".repeat(32), name);
        host::fs::boot_disk::write_file("/users.txt", line.as_bytes());
        init();
        check!(&format!("corrupt-iters-{}-skipped", name),
            names().contains(&"dave2".into()));
    }

    // --- Empty / non-UTF8 file: current users stand.
    host::fs::boot_disk::write_file("/users.txt", b"");
    init();
    check!("empty-file-keeps-users", names().contains(&"dave2".into()));
    host::fs::boot_disk::write_file("/users.txt", &[0xff, 0xfe]);
    init();
    check!("nonutf8-keeps-users", names().contains(&"dave2".into()));

    // --- Bad group ids in the file are silently dropped.
    let hank = format!(
        "3000:hank:{}:1:1:/home/hank:/bin/shell:1000,abc,1001\n",
        hex(&sha256::hash(b"hankpassWebbOS")));
    host::fs::boot_disk::write_file("/users.txt", hank.as_bytes());
    init();
    check!("load-groups-drop-bad",
        list_users()[0].groups == vec![1000, 1001]);

    // --- replace_all validation applies while armed;
    // a validation failure leaves setup armed.
    check!("begin-setup-again", begin_setup());
    check!("replace-bad-name",
        replace_all_with_admin("a:b", "pass1234")
            == Err(UserError::InvalidUsername));
    check!("replace-weak-password",
        replace_all_with_admin("root", "abc")
            == Err(UserError::WeakPassword));
    check!("replace-still-armed-after-validation",
        replace_all_with_admin("hank2", "hankpass").is_ok()
        && names() == vec!["hank2"]);
    check!("replace-disarmed-after-success",
        replace_all_with_admin("mallory", "mallorypass")
            == Err(UserError::PermissionDenied));

    // --- Round 27 boundary method (state: hank2 admin,
    // no session). Username 31/32/33, password 3/4/5,
    // long-password logins, seeded random, extremes.
    check!("r27-no-session", session_can_administer());
    let u31 = "a".repeat(31);
    let u32 = "b".repeat(32);
    let u33 = "c".repeat(33);
    check!("r27-username-31-ok", create_user(&u31, "pass1234", false).is_ok());
    check!("r27-username-32-ok", create_user(&u32, "pass1234", false).is_ok());
    check!("r27-username-33-err",
        create_user(&u33, "pass1234", false) == Err(UserError::InvalidUsername));
    check!("r27-username-1-ok", create_user("x", "pass1234", false).is_ok());
    check!("r27-password-3-err",
        create_user("pw3", "abc", false) == Err(UserError::WeakPassword));
    check!("r27-password-4-ok", create_user("pw4", "abcd", false).is_ok());
    check!("r27-password-5-ok", create_user("pw5", "abcde", false).is_ok());
    check!("r27-login-pw4", login("pw4", "abcd").map(|sid| logout(sid)) == Some(true));
    check!("r27-login-pw4-wrong", login("pw4", "abc").is_none());
    for (i, plen) in [49usize, 50, 58, 59].iter().enumerate() {
        let name = format!("pad{}", i);
        let pw = "p".repeat(*plen);
        create_user(&name, &pw, false).unwrap();
        check!(&format!("r27-cred-v2-pad-{}", plen),
            cred_field(&name).starts_with("v2$"));
        check!(&format!("r27-login-pad-{}", plen),
            login(&name, &pw).map(|sid| logout(sid)) == Some(true));
    }
    let mut seed: u64 = 0x27_2026_1221;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as u32 };
    for i in 0..3 {
        let ulen = 1 + (rnd() % 32) as usize;
        let plen = 4 + (rnd() % 40) as usize;
        let name = format!("r{}{}", i, "u".repeat(ulen.saturating_sub(2)));
        let pw = "q".repeat(plen);
        check!(&format!("r27-random-good-{}", i),
            create_user(&name, &pw, false).is_ok());
        check!(&format!("r27-random-login-{}", i),
            login(&name, &pw).map(|sid| logout(sid)) == Some(true));
        check!(&format!("r27-random-wrong-{}", i), login(&name, "wrongpass").is_none());
    }
    for i in 0..2 {
        let ulen = 33 + (rnd() % 100) as usize;
        check!(&format!("r27-random-above-username-{}", i),
            create_user(&"z".repeat(ulen), "pass1234", false)
                == Err(UserError::InvalidUsername));
        let plen = (rnd() % 4) as usize;
        check!(&format!("r27-random-below-password-{}", i),
            create_user(&format!("below{}", i), &"q".repeat(plen), false)
                == Err(UserError::WeakPassword));
    }
    check!("r27-delete-id-0", delete_user(0) == Err(UserError::UserNotFound));
    check!("r27-delete-id-half", delete_user(u32::MAX / 2) == Err(UserError::UserNotFound));
    check!("r27-delete-id-max", delete_user(u32::MAX) == Err(UserError::UserNotFound));
    check!("r27-change-id-max",
        change_password(u32::MAX, "pass1234") == Err(UserError::UserNotFound));
    check!("r27-active-id-0", set_user_active(0, true) == Err(UserError::UserNotFound));
    check!("r27-admin-id-max", set_user_admin(u32::MAX, true) == Err(UserError::UserNotFound));
    check!("r27-logout-0", !logout(0));
    check!("r27-logout-half", !logout(u64::MAX / 2));
    check!("r27-logout-max", !logout(u64::MAX));

    // --- Round 27 id-overflow pins (saturating).
    let max_hash = hex(&sha256::hash(b"maxpassWebbOS"));
    let load_one = |id: u64, name: &str, groups: &str| {
        let line = format!("{}:{}:{}:1:1:/home/{}:/bin/shell:{}\n",
            id, name, max_hash, name, groups);
        host::fs::boot_disk::write_file("/users.txt", line.as_bytes());
        init();
    };
    load_one(u32::MAX as u64, "maxuser", "0,2147483647,4294967295,4294967296");
    check!("r27-load-id-max-no-panic", names() == vec!["maxuser"]
        && list_users()[0].id == u32::MAX);
    check!("r27-load-groups-extremes",
        list_users()[0].groups == vec![0, u32::MAX / 2, u32::MAX]);
    check!("r27-login-maxuser",
        login("maxuser", "maxpass").map(|sid| logout(sid)) == Some(true));
    let over = create_user("overflow", "overpass", false).unwrap();
    check!("r27-create-after-max-repeats-max", over == u32::MAX
        && names() == vec!["overflow"]);
    load_one((u32::MAX - 1) as u64, "near", "");
    check!("r27-load-id-max-minus-1", list_users()[0].id == u32::MAX - 1);
    let at_max = create_user("atmax", "atmaxpass", false).unwrap();
    check!("r27-create-to-max-no-panic", at_max == u32::MAX
        && names() == vec!["near", "atmax"]);
    let again = create_user("again", "againpass", false).unwrap();
    check!("r27-create-at-max-repeats", again == u32::MAX
        && names() == vec!["near", "again"]);
    load_one(0, "zero", "");
    check!("r27-load-id-0", list_users()[0].id == 0);
    check!("r27-next-after-0-is-1000",
        create_user("afterzero", "zeropass", false) == Ok(1000));
    load_one(1, "one", "");
    check!("r27-load-id-1", list_users()[0].id == 1);
    load_one((u32::MAX / 2) as u64, "half", "");
    check!("r27-next-after-half",
        create_user("afterhalf", "halfpass", false) == Ok(u32::MAX / 2 + 1));
    let before = names();
    load_one(u32::MAX as u64 + 1, "toobig", "");
    check!("r27-load-id-above-max-skipped", names() == before);
    let neg = format!("-1:neg:{}:1:1:/home/neg:/bin/shell:\n", max_hash);
    host::fs::boot_disk::write_file("/users.txt", neg.as_bytes());
    init();
    check!("r27-load-id-negative-skipped", names() == before);
    let flags = format!(
        "4000:flaggy:{}:2::/home/flaggy:/bin/shell:\n", max_hash);
    host::fs::boot_disk::write_file("/users.txt", flags.as_bytes());
    init();
    check!("r27-flags-not-1-false", !list_users()[0].is_admin
        && !list_users()[0].is_active);
    check!("r27-inactive-loaded-cannot-login", login("flaggy", "maxpass").is_none());
    // replace_all boundaries while armed.
    check!("r29-begin-setup-final", begin_setup());
    check!("r27-replace-33-err",
        replace_all_with_admin(&u33, "pass1234") == Err(UserError::InvalidUsername)
        && names() == vec!["flaggy"]);
    check!("r27-replace-32-pw4-ok",
        replace_all_with_admin(&u32, "abcd") == Ok(1000)
        && names() == vec![u32.clone()]);
    check!("r27-replace-login",
        login(&u32, "abcd").map(|sid| logout(sid)) == Some(true));

    unsafe {
        println!("users differential: {}/{} passed",
            PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
