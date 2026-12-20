// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global desktop manager shared.
//   { echo 'pub mod desktop {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-desktop && timeout 60 /tmp/diff-desktop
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
    check!("browser title WebbBrowser", apps[7].title=="WebbBrowser");
    check!("notepad content present", apps[1].html_content.contains("textarea") && apps[1].js_scripts.contains("postMessage"));
    check!("browser sandbox finding", apps[7].html_content.contains("sandbox=\"allow-scripts allow-same-origin\""));
    check!("browser http default finding", apps[7].js_scripts.contains("'http://' + url"));
    check!("filemanager innerHTML finding", apps[0].js_scripts.contains("list.innerHTML"));
    check!("taskmanager innerHTML finding", apps[3].js_scripts.contains("tbody.innerHTML"));
    check!("usermanager innerHTML finding", apps[4].js_scripts.contains("tbody.innerHTML"));

    let html = generate_html();
    check!("starts login page", html.contains("Welcome to LenaOS"));
    check!("default credential hint finding", html.contains("Admin: <code>admin</code> / <code>admin</code>"));
    check!("default user hint finding", html.contains("User: <code>user</code> / <code>user</code>"));
    check!("postMessage star finding", html.contains("postMessage({ type: 'login', username, password }, '*')"));
    check!("no current user", current_user().is_none());
    check!("login fails boundary none", !login("jeff","wrong"));
    check!("attempt recorded exact", host::users::attempts()==vec![("jeff".to_string(),"wrong".to_string())]);
    check!("still login after fail", generate_html().contains("Welcome to LenaOS"));

    host::users::set_verdict(Some(42));
    host::users::set_current(Some(host::users::User{username:"jeff".to_string(),is_admin:true}));
    check!("login succeeds", login("jeff","secret"));
    check!("current user jeff admin", current_user().map(|u|(u.username,u.is_admin))==Some(("jeff".to_string(),true)));
    let desk = generate_html();
    check!("desktop page", desk.contains("LenaOS Desktop"));
    check!("desktop icons", desk.contains("Home") && desk.contains("Documents") && desk.contains("Trash"));
    check!("app menu", desk.contains("File Manager") && desk.contains("WebbBrowser"));
    check!("no window element rendered finding", !desk.contains("class=\"window\""));
    check!("settings action present", desk.contains("data-action=\"settings\""));

    check!("unknown app none", launch_app("nope").is_none());
    check!("unknown does not open ui", host::ui::opened().is_empty());
    let n1 = launch_app("notepad");
    let n2 = launch_app("notepad");
    check!("non-singleton two windows", n1.is_some() && n2.is_some() && n1!=n2);
    check!("ui opened twice", host::ui::opened()==vec!["notepad".to_string(),"notepad".to_string()]);
    let desk2 = generate_html();
    check!("taskbar has notepad twice", desk2.matches("taskbar-item").count()>=2 && desk2.matches("Notepad").count()>=3);
    check!("window content still not rendered", !desk2.contains("id=\"editor\""));
    let t1 = launch_app("taskmanager");
    let t2 = launch_app("taskmanager");
    check!("singleton same window", t1.is_some() && t1==t2);
    check!("close existing", close_window(n1.unwrap()));
    check!("close again false", !close_window(n1.unwrap()));
    check!("close unknown false", !close_window(9999));
    print_info();
    logout();
    check!("logout returns login", generate_html().contains("Welcome to LenaOS"));
    check!("logout clears current", current_user().is_none());
    // users boundary current still set: desktop logout made no users-edge call (by reading/API absence)
    check!("users edge still has current finding", host::users::current_user().is_some());
    let n3 = launch_app("notepad");
    check!("launch after logout still works finding", n3.is_some());
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
