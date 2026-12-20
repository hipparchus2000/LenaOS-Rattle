// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-worked from the source policy
// (defaults, session guards, /users.txt persistence) plus
// as-is behaviour. The strip recipe builds the sha256
// sibling as a module and re-exports it at the crate root
// so `crate::sha256::Sha256` resolves to the real sibling;
// the D3 host boundary (lazy global, in-memory disk) is
// inside src/lib.rt itself. Tests are one sequential main:
// the manager is a global, as in the source, and
// replace_all_with_admin doubles as the reset between
// phases (which is itself a finding).
// Findings pinned: replace_all_with_admin has no session
// check (a normal user replaces every account); default
// admin/admin + user/user stand with no users.txt; one
// fast SHA-256 + fixed salt, hashes handed out by
// list_users; session mirrors/current_user stale after
// multi-session logout, deleting the current user, and
// (via authenticate-only is_active) deactivation does not
// end a session; username '/' accepted (home path);
// duplicate check precedes validation; save is best-effort
// (write failure still Ok); load skips uppercase-hash,
// colon-in-home and malformed lines, duplicate id last
// wins, bad group ids silently dropped, is_admin only
// "1", empty/non-UTF8 file leaves current users standing.
// NOT run against Rattle.
//   { echo 'pub mod sha256 {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       ../sha256/src/lib.rt; echo '}'; \
//     echo 'pub mod users {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-users \
//     && timeout 60 /tmp/diff-users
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

fn main() {
    host::fs::boot_disk::reset();

    // --- Defaults, no users.txt: well-known accounts stand.
    init();
    check!("defaults-two", names() == vec!["admin", "user"]);
    let us = list_users();
    check!("default-ids", us[0].id == 1000 && us[1].id == 1001);
    check!("default-admin-flag", us[0].is_admin && !us[1].is_admin);
    check!("hash-is-sha256-pw-plus-fixed-salt",
        us[0].password_hash == sha256::hash(b"adminWebbOS"));
    check!("no-session-can-administer", session_can_administer());
    check!("no-session-not-normal", !session_is_normal_user());
    check!("current-none", current_user().is_none());
    check!("login-wrong-password", login("admin", "nope").is_none());
    check!("login-unknown-user", login("ghost", "admin").is_none());

    // --- Normal session: guards block administration.
    let s_user = login("user", "user").unwrap();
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
    check!("own-change-no-old-password",
        change_password(1001, "newpass1").is_ok());
    check!("logout-user", logout(s_user));
    check!("logout-twice-false", !logout(s_user));
    check!("mirrors-cleared", session_can_administer()
        && !session_is_normal_user() && current_user().is_none());
    check!("old-password-dead", login("user", "user").is_none());
    let s_user2 = login("user", "newpass1").unwrap();

    // --- HEADLINE: replace_all_with_admin has no session
    // check, so this normal user replaces every account.
    let root_id = replace_all_with_admin("root", "rootpass").unwrap();
    check!("normal-user-replaced-all-accounts", root_id == 1000
        && names() == vec!["root"]);
    check!("defaults-gone", login("admin", "admin").is_none());
    check!("replace-dropped-sessions", !logout(s_user2));
    check!("replace-cleared-mirrors", session_can_administer());
    check!("replace-persisted",
        disk_text().starts_with("1000:root:")
        && disk_text().contains(":1:1:/home/root:/bin/shell:\n"));
    check!("save-as-system-caller",
        host::fs::boot_disk::last_write_caller()
            == Some(host::fs::boot_disk::WriteCaller::System));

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
    check!("ids-sequential", alice == 1001 && bob == 1002);
    // '/' is accepted: home becomes a nested path.
    let slash = create_user("a/b", "slashpass", false).unwrap();
    check!("slash-username-accepted",
        list_users().iter().find(|u| u.id == slash)
            .map(|u| u.home_directory.as_str())
            == Some("/home/a/b"));
    check!("file-line-format", disk_text().contains(&format!(
        "{}:alice:{}:1:1:/home/alice:/bin/shell:\n",
        alice, hex(&sha256::hash(b"alicepassWebbOS")))));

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
    // current_user id is stale internally, but the user
    // lookup misses, so it reads None while mirrors below
    // still claim a logged-in admin session.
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

    // --- Load from disk: crafted /users.txt via init().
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
    check!("loaded-user-logins", s_dave > 0);
    check!("logout-dave-sessions", logout(s_dave)
        && session_can_administer());
    // next_user_id follows the loaded maximum.
    let gwen = create_user("gwen", "gwenpass", false).unwrap();
    check!("next-id-after-load", gwen == 2001);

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

    // --- replace_all validation still applies.
    check!("replace-bad-name",
        replace_all_with_admin("a:b", "pass1234")
            == Err(UserError::InvalidUsername));
    check!("replace-weak-password",
        replace_all_with_admin("root", "abc")
            == Err(UserError::WeakPassword));

    unsafe {
        println!("users differential: {}/{} passed",
            PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
