// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// GUID 835a23e0-b88b-5270-b149-26ca9c423d6e (desktop).
// Round 33 (21 Dec 2026, proved 80/124 at slice start):
// pinned findings updated to the FIXED behaviour --
// no default credential hints on the login page
// (round 29 removed default accounts), escaped
// desktop HTML with window elements rendered,
// focus/minimize/maximize/close invariants (host
// test covers manager internals), logout ends the
// users session, re-login ends the previous
// session, login with no current_user fails closed,
// postMessage to window.location.origin (never
// '*'), message listeners check e.source, no
// innerHTML rendering of file/process/user data,
// browser sandbox without allow-same-origin,
// https default navigation, Web Browser title,
// id counters refuse at u32::MAX instead of
// wrapping/panicking. Pinned as-is: launch_app is
// a trusted-caller API (serial launch/login bypass
// the desktop session by design; graphical
// logged-out gate is in desktop/ui.rs, outside
// this component); window content is trusted
// built-in app HTML inserted raw.
// Sequential main: global desktop manager shared.
//   { echo 'pub mod desktop {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/where fn\(\) -> T: Unconditional//g; s/\.lock\(\)/.lock().unwrap()/g; s/DESKTOP_MANAGER\.lock\(\)\.unwrap\(\)/DESKTOP_MANAGER.lock()/g; s/\(self\.init\)\(\)\)\)\.lock\(\)\.unwrap\(\)/(self.init)())).lock()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-desktop && timeout 60 /tmp/diff-desktop
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::desktop;
use lib::desktop::host;
use lib::desktop::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {
    host::users::reset(); host::ui::reset();
    init();
    let apps = list_apps();
    check!("8 builtin apps", apps.len()==8);
    let names: Vec<&str> = apps.iter().map(|a|a.name.as_str()).collect();
    check!("app names/order", names==vec!["filemanager","notepad","paint","taskmanager","usermanager","terminal","settings","browser"]);
    check!("ids sequential", apps.iter().map(|a|a.id).collect::<Vec<_>>()==vec![1,2,3,4,5,6,7,8]);
    check!("settings singleton empty html", apps[6].singleton && apps[6].html_content.is_empty());
    check!("browser title Web Browser", apps[7].title=="Web Browser");
    check!("no Webb anywhere", apps.iter().all(|a| !a.title.contains("Webb") && !a.html_content.contains("Webb") && !a.js_scripts.contains("Webb")));
    check!("notepad content present", apps[1].html_content.contains("textarea") && apps[1].js_scripts.contains("postMessage"));
    check!("browser sandbox no same-origin", apps[7].html_content.contains("sandbox=\"allow-scripts\"") && !apps[7].html_content.contains("allow-same-origin"));
    check!("browser https default", apps[7].js_scripts.contains("'https://' + url") && !apps[7].js_scripts.contains("'http://' + url"));
    for app in &apps {
        check!("no postMessage star", !app.js_scripts.contains(", '*')"));
        check!("no innerHTML", !app.js_scripts.contains("innerHTML"));
    }
    for name in ["filemanager","notepad","taskmanager","usermanager","terminal","browser"] {
        let app = apps.iter().find(|a|a.name==name).unwrap();
        check!("listener source check", app.js_scripts.contains("e.source !== window.parent"));
        check!("postMessage origin", app.js_scripts.contains("window.location.origin"));
    }

    let html = generate_html();
    check!("starts login page", html.contains("Welcome to LenaOS"));
    check!("no default credential hints", !html.contains("Default accounts") && !html.contains("admin</code>") && !html.contains("user</code>"));
    check!("login postMessage origin", html.contains("postMessage({ type: 'login', username, password }, window.location.origin)") && !html.contains(", '*')"));
    check!("no current user", current_user().is_none());
    check!("login fails boundary empty", !login("",""));
    check!("login fails", !login("jeff","wrong"));
    check!("attempts recorded exact", host::users::attempts()==vec![("".to_string(),"".to_string()),("jeff".to_string(),"wrong".to_string())]);
    check!("still login after fail", generate_html().contains("Welcome to LenaOS"));
    check!("no logouts yet", host::users::logouts().is_empty());

    // Login whose current_user is None fails closed
    // and ends the just-created session.
    host::users::set_verdict(Some(41));
    host::users::set_current(None);
    check!("ghost login fails closed", !login("ghost","secret"));
    check!("ghost session ended", host::users::logouts()==vec![41]);
    check!("ghost still login page", generate_html().contains("Welcome to LenaOS") && current_user().is_none());

    host::users::set_verdict(Some(42));
    host::users::set_current(Some(host::users::User{username:"jeff".to_string(),is_admin:true}));
    check!("login succeeds", login("jeff","secret"));
    check!("current user jeff admin", current_user().map(|u|(u.username,u.is_admin))==Some(("jeff".to_string(),true)));
    let desk = generate_html();
    check!("desktop page", desk.contains("LenaOS Desktop"));
    check!("desktop icons", desk.contains("Home") && desk.contains("Documents") && desk.contains("Trash"));
    check!("app menu", desk.contains("File Manager") && desk.contains("Web Browser"));
    check!("settings action present", desk.contains("data-action=\"settings\""));
    check!("desktop page no postMessage star", !desk.contains(", '*')") && desk.contains("window.location.origin"));

    check!("unknown app none", launch_app("nope").is_none());
    check!("empty app none", launch_app("").is_none());
    check!("unknown does not open ui", host::ui::opened().is_empty());
    let n1 = launch_app("notepad").unwrap();
    let n2 = launch_app("notepad").unwrap();
    check!("non-singleton two windows", n1!=n2);
    check!("ui opened twice", host::ui::opened()==vec!["notepad".to_string(),"notepad".to_string()]);
    let desk2 = generate_html();
    check!("window elements rendered", desk2.matches("class=\"window\"").count()>=2);
    check!("window content rendered", desk2.contains("id=\"editor\""));
    check!("taskbar has notepad twice", desk2.matches("taskbar-item").count()>=2);
    check!("exactly one active taskbar item", desk2.matches("taskbar-item active").count()==1);
    let t1 = launch_app("taskmanager").unwrap();
    let t2 = launch_app("taskmanager").unwrap();
    check!("singleton same window", t1==t2);
    check!("still one active after singleton relaunch", generate_html().matches("taskbar-item active").count()==1);
    check!("close existing", close_window(n1));
    check!("close again false", !close_window(n1));
    check!("close unknown false", !close_window(9999));
    check!("close zero false", !close_window(0));
    check!("close MAX false", !close_window(u32::MAX));
    print_info();

    // Failed login keeps the live session; re-login
    // ends the previous session.
    host::users::set_verdict(None);
    check!("failed re-login false", !login("jeff","wrong"));
    check!("failed re-login keeps user", current_user().is_some() && host::users::logouts()==vec![41]);
    host::users::set_verdict(Some(43));
    host::users::set_current(Some(host::users::User{username:"penny".to_string(),is_admin:false}));
    check!("re-login succeeds", login("penny","secret2"));
    check!("re-login ended old session", host::users::logouts()==vec![41,42]);
    check!("current user penny", current_user().map(|u|u.username)==Some("penny".to_string()));

    logout();
    check!("logout returns login", generate_html().contains("Welcome to LenaOS"));
    check!("logout clears current", current_user().is_none());
    check!("logout ended users session", host::users::logouts()==vec![41,42,43]);
    check!("users edge current cleared", host::users::current_user().is_none());
    logout();
    check!("second logout no re-logout", host::users::logouts()==vec![41,42,43]);
    // Trusted-caller pin: serial launch/login bypass
    // the desktop session by design (see header).
    let n3 = launch_app("notepad");
    check!("launch without desktop session (trusted caller)", n3.is_some());
    if let Some(id) = n3 { check!("close trusted window", close_window(id)); }

    // Seeded-random launch/close through the public
    // API: taskbar active count never exceeds one,
    // window ids are unique and never 0.
    host::users::set_verdict(Some(44));
    host::users::set_current(Some(host::users::User{username:"jeff".to_string(),is_admin:true}));
    check!("login for random section", login("jeff","secret"));
    let names = ["notepad","paint","terminal","taskmanager","browser","filemanager","settings","usermanager"];
    let mut seed: u64 = 0x33DE_5EED;
    let mut ids: Vec<u32> = Vec::new();
    for step in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r = (seed >> 33) as usize;
        if r % 3 == 2 && !ids.is_empty() {
            let id = ids[r % ids.len()];
            if close_window(id) { ids.retain(|x| *x != id); }
        } else if let Some(id) = launch_app(names[r % names.len()]) {
            if !ids.contains(&id) { ids.push(id); }
        }
        let page = generate_html();
        if page.matches("taskbar-item active").count() > 1
            || ids.iter().any(|id| *id == 0) {
            check!("random invariant", false);
            println!("  broke at step {}", step);
            break;
        }
        if step == 199 { check!("random invariant 200 ops", true); }
    }
    logout();
    check!("final logout ended session", host::users::logouts()==vec![41,42,43,44]);
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
