// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-worked from the source (login
// card state machine, key handling, attempt_login) plus
// as-is behaviour. The D3 host boundary (recording VESA
// driver, settable wallpaper/message/clipboard/desktop
// login) is inside src/lib.rt itself; message() returns
// the key itself, so labels appear as "username:" etc.
// Tests are one sequential main: the global LOGIN_SCREEN
// is shared, as in the source; show() re-seeds it between
// phases. The x86_64 test host takes the wallpaper branch
// of draw() (the riscv64 flat branch is carried verbatim,
// not exercised). Findings pinned: no attempt limit in
// this file; Ctrl-X clears the password without copying;
// Enter carries a Ctrl-A selection from username into
// password; Escape leaves login_failed/selected_all
// standing; printable/paste clear the error even on the
// Button; ASCII-only 32-char fields, username untrimmed;
// redraw_fields draws direct with no begin_frame/present
// (TK2-15). NOT run against Rattle.
//   { echo 'pub mod login_screen {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-login-screen \
//     && timeout 60 /tmp/diff-login-screen
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::login_screen;
use lib::login_screen::host;
use lib::login_screen::*;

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

fn log() -> Vec<String> { host::drivers::vesa::take_log() }
fn has(log: &[String], needle: &str) -> bool {
    log.iter().any(|l| l.contains(needle))
}
fn type_str(s: &str) {
    for b in s.bytes() { handle_key(b); }
}
fn reset_all() {
    host::drivers::vesa::reset();
    host::drivers::vesa::set_mode(true, 800, 600);
    host::bundle2::wallpaper::reset();
    host::platform::reset_clipboard();
    host::desktop::reset();
    let _ = log();
}
// 800x600: card at (200,150) 400x300; input x=320 w=240;
// username field y=275, password y=315, button (350,360),
// error strip y=394, hint y=410.

fn main() {
    // ---- hidden start, init is print-only ----
    reset_all();
    check!("starts hidden", !is_visible());
    check!("key while hidden is None", handle_key(b'a') == LoginAction::None);
    redraw();
    check!("redraw while hidden draws nothing", log().is_empty());
    init();
    check!("init does not show", !is_visible());

    // ---- show with driver down, then full draw ----
    host::drivers::vesa::set_mode(false, 0, 0);
    show();
    check!("show makes visible", is_visible());
    check!("show with vesa down draws nothing", log().is_empty());
    reset_all();
    show();
    let l = log();
    check!("draw begins frame", l.first().map(|s| s.as_str()) == Some("begin_frame"));
    check!("draw presents last", l.last().map(|s| s.as_str()) == Some("present"));
    check!("wallpaper consulted once", host::bundle2::wallpaper::calls() == 1);
    check!("wallpaper false -> flat BG_TOP clear", has(&l, "clear 0xff667eea"));
    check!("card white at centre", has(&l, "fill_rect 200 150 400 300 0xffffffff"));
    check!("title", has(&l, "text \"LenaOS Login\" 220 180"));
    check!("username label (key stub)", has(&l, "text \"username:\" 220 280"));
    check!("password label (key stub)", has(&l, "text \"password:\" 220 320"));
    check!("username field focused border", has(&l, "draw_rect 320 275 240 24 0xff667eea"));
    check!("password field unfocused border", has(&l, "draw_rect 320 315 240 24 0xffe0e0e0"));
    check!("username cursor at start", has(&l, "fill_rect 328 278 2 18"));
    check!("button unfocused colour", has(&l, "fill_rect 350 360 100 32 0xff667eea"));
    check!("button label", has(&l, "text \"login\" 375 370"));
    check!("no error initially", !has(&l, "incorrect_login"));
    check!("hint text", has(&l, "Tab: switch field"));
    check!("no credentials hint (TK-21)", !has(&l, "admin") && !has(&l, "password123"));

    // wallpaper true: no flat clear
    host::bundle2::wallpaper::set_draws(true);
    redraw();
    let l = log();
    check!("wallpaper true -> no clear", !has(&l, "clear"));
    host::bundle2::wallpaper::set_draws(false);

    // ---- typing, Tab, bullets, failed login ----
    reset_all();
    show();
    let _ = log();
    type_str("jeff");
    let l = log();
    check!("redraw_fields: no begin_frame", !has(&l, "begin_frame"));
    check!("redraw_fields: no present (TK2-15)", !has(&l, "present"));
    check!("username text drawn", has(&l, "text \"jeff\" 328 282"));
    check!("cursor after 4 chars at 8px each", has(&l, "fill_rect 360 278 2 18"));
    check!("tab is None", handle_key(b'\t') == LoginAction::None);
    let l = log();
    check!("tab focuses password", has(&l, "draw_rect 320 315 240 24 0xff667eea"));
    check!("tab unfocuses username", has(&l, "draw_rect 320 275 240 24 0xffe0e0e0"));
    type_str("secret");
    let l = log();
    check!("password drawn as bullets", has(&l, "text \"••••••\" 328 322"));
    check!("password plaintext never drawn", !has(&l, "secret"));
    host::desktop::set_verdict(false);
    check!("enter in password submits, fails",
        handle_key(b'\n') == LoginAction::LoginFailed);
    check!("attempt recorded exact", host::desktop::attempts()
        == vec![("jeff".to_string(), "secret".to_string())]);
    let l = log();
    check!("failure full redraw with flip", has(&l, "begin_frame") && has(&l, "present"));
    check!("failure shows error (TK-13)", has(&l, "text \"incorrect_login\" 220 396"));
    check!("failure clears password, focus password",
        has(&l, "text \"\" 328 322") && has(&l, "draw_rect 320 315 240 24 0xff667eea"));
    check!("still visible after failure", is_visible());
    // typing clears the error
    handle_key(b'x');
    let l = log();
    check!("typing clears error strip", !has(&l, "incorrect_login"));
    handle_key(8);
    let l = log();
    check!("backspace empties password", has(&l, "text \"\" 328 322"));

    // ---- Escape leaves error standing (finding) ----
    handle_key(b'\n'); // fail again (empty password)
    let _ = log();
    handle_key(27); // Escape in password field
    let l = log();
    check!("escape leaves login_failed standing (finding)",
        has(&l, "incorrect_login"));
    // Tab to Button; printable there clears error, changes nothing
    handle_key(b'\t');
    let l = log();
    check!("tab to button hover colour", has(&l, "fill_rect 350 360 100 32 0xff465ac8"));
    check!("error survives tab", has(&l, "incorrect_login"));
    handle_key(b'z');
    let l = log();
    check!("printable on button clears error (finding)",
        !has(&l, "incorrect_login"));
    check!("printable on button changes no field",
        has(&l, "text \"jeff\" 328 282"));
    handle_key(b'\t'); // back to username
    let l = log();
    check!("tab cycles to username", has(&l, "draw_rect 320 275 240 24 0xff667eea"));

    // ---- Enter from username carries selection (finding) ----
    reset_all();
    show();
    type_str("alice");
    handle_key(b'\t');
    type_str("pw123");
    handle_key(b'\t');
    handle_key(b'\t'); // username again
    handle_key(1); // Ctrl-A select username
    let l = log();
    check!("ctrl-a selects username (highlight)",
        has(&l, "fill_rect 320 275 240 24 0xffcce5ff"));
    let before = host::desktop::attempts().len();
    check!("enter in username only moves focus",
        handle_key(b'\r') == LoginAction::None
        && host::desktop::attempts().len() == before);
    let _ = log();
    handle_key(b'X');
    let l = log();
    check!("carried selection: typing replaces password (finding)",
        has(&l, "text \"•\" 328 322") && !has(&l, "••••••"));
    // Ctrl-A + typing replaces in the same field (intended path)
    handle_key(1);
    type_str("newpw");
    host::desktop::set_verdict(true);
    check!("login success", handle_key(b'\n') == LoginAction::LoginSuccess);
    check!("success hides screen", !is_visible());
    check!("success attempt exact", host::desktop::attempts().last()
        == Some(&("alice".to_string(), "newpw".to_string())));
    check!("keys inert while hidden", handle_key(b'a') == LoginAction::None);
    show();
    let l = log();
    check!("show clears fields and focus",
        has(&l, "text \"\" 328 282") && has(&l, "draw_rect 320 275 240 24 0xff667eea"));

    // ---- clipboard: Ctrl-C/X, password never copied ----
    reset_all();
    show();
    type_str("bob");
    handle_key(3); // Ctrl-C
    check!("ctrl-c copies username", host::platform::clipboard_get() == "bob");
    let l = log();
    check!("ctrl-c keeps field", has(&l, "text \"bob\" 328 282"));
    handle_key(24); // Ctrl-X
    check!("ctrl-x copies then clears username",
        host::platform::clipboard_get() == "bob");
    let l = log();
    check!("ctrl-x cleared username", has(&l, "text \"\" 328 282"));
    type_str("bob");
    handle_key(b'\t');
    type_str("pw");
    handle_key(3); // Ctrl-C in password
    check!("ctrl-c in password copies nothing",
        host::platform::clipboard_get() == "bob");
    handle_key(24); // Ctrl-X in password
    check!("ctrl-x in password still copies nothing (finding)",
        host::platform::clipboard_get() == "bob");
    let l = log();
    check!("ctrl-x cleared password anyway (finding)",
        has(&l, "text \"\" 328 322"));

    // ---- paste: filtering, cap, selection, button ----
    reset_all();
    show();
    host::platform::clipboard_set("  hi\tthereé!");
    handle_key(22); // Ctrl-V
    handle_key(b'\t');
    host::desktop::set_verdict(true);
    handle_key(b'\n');
    check!("paste filters tab/non-ASCII, keeps spaces/! (untrimmed)",
        host::desktop::attempts().last()
            == Some(&("  hithere!".to_string(), String::new())));
    reset_all();
    show();
    host::platform::clipboard_set(&"a".repeat(40));
    handle_key(22);
    handle_key(b'\t');
    handle_key(b'\n');
    check!("paste caps at 32", host::desktop::attempts().last()
        .map(|a| a.0.len()) == Some(32));
    reset_all();
    show();
    type_str("oldname");
    handle_key(1);
    host::platform::clipboard_set("zz");
    handle_key(22);
    handle_key(b'\t');
    handle_key(b'\n');
    check!("paste replaces selection",
        host::desktop::attempts().last().map(|a| a.0.as_str()) == Some("zz"));
    // paste on Button clears a shown error
    reset_all();
    show();
    handle_key(b'\t');
    handle_key(b'\n'); // fail, error shown, focus password
    handle_key(b'\t'); // button
    host::platform::clipboard_set("x");
    let _ = log();
    handle_key(22);
    let l = log();
    check!("paste on button clears error (finding)",
        !has(&l, "incorrect_login"));

    // ---- caps, ASCII-only, untrimmed, unlimited attempts ----
    reset_all();
    show();
    type_str(&"u".repeat(40));
    handle_key(200); // non-ASCII byte ignored
    handle_key(0);
    handle_key(7); // bell ignored
    handle_key(b'\t');
    type_str(&"p".repeat(40));
    host::desktop::set_verdict(false);
    check!("capped attempt fails as set",
        handle_key(b'\n') == LoginAction::LoginFailed);
    check!("typing caps both fields at 32",
        host::desktop::attempts().last()
            == Some(&("u".repeat(32), "p".repeat(32))));
    let mut all_failed = true;
    for _ in 0..20 {
        type_str("guess");
        if handle_key(b'\n') != LoginAction::LoginFailed { all_failed = false; }
    }
    check!("no attempt limit/lockout in this file (finding)", all_failed);
    check!("every guess reached desktop edge",
        host::desktop::attempts().len() == 21);
    reset_all();
    show();
    type_str(" jeff ");
    handle_key(b'\t');
    handle_key(b'\t'); // button
    host::desktop::set_verdict(true);
    check!("button enter submits", handle_key(b'\n') == LoginAction::LoginSuccess);
    check!("username passed untrimmed, spaces kept",
        host::desktop::attempts().last()
            == Some(&(" jeff ".to_string(), String::new())));

    // ---- backspace selection, empty-field keys, small screen ----
    reset_all();
    show();
    type_str("gone");
    handle_key(1);
    handle_key(127);
    let l = log();
    check!("backspace with selection clears whole field",
        has(&l, "text \"\" 328 282"));
    handle_key(8);
    let l = log();
    check!("backspace on empty is no-op", has(&l, "text \"\" 328 282"));
    handle_key(1); // Ctrl-A on empty: no selection highlight
    let l = log();
    check!("ctrl-a on empty selects nothing",
        !has(&l, "0xffcce5ff"));
    hide();
    check!("hide works", !is_visible());
    host::drivers::vesa::set_mode(true, 320, 240);
    show();
    let l = log();
    check!("small screen: card origin goes negative (driver clips)",
        has(&l, "fill_rect -40 -30 400 300 0xffffffff"));
    host::drivers::vesa::set_mode(false, 0, 0);
    let _ = log();
    redraw();
    check!("redraw with vesa down draws nothing", log().is_empty());
    check!("still visible with vesa down", is_visible());
    hide();

    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
