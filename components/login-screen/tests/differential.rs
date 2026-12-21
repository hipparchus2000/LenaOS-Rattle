// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-worked from the source (login
// card state machine, key handling, attempt_login) plus
// as-is behaviour. The D3 host boundary (recording VESA
// driver, settable wallpaper/message/clipboard/desktop
// login) is inside src/lib.rt itself; message() returns
// the key itself, so labels appear as "username:" etc.
// Log colours are decimal (round 28 host stub).
// Tests are one sequential main: the global LOGIN_SCREEN
// is shared, as in the source; show() re-seeds it between
// phases. The x86_64 target takes the wallpaper branch
// of draw() (the riscv64 flat branch is not in this
// target). Findings pinned: no attempt limit in
// this file; Ctrl-X clears the password without copying;
// Enter carries a Ctrl-A selection from username into
// password; Escape leaves login_failed/selected_all
// standing; printable/paste clear the error even on the
// Button; ASCII-only 32-char fields, username untrimmed;
// redraw_fields draws direct with no begin_frame/present
// (TK2-15). NOT run against Rattle.
// Round 28 additions: Jeff boundary method (card dims
// 399/400/401 x 299/300/301, field lengths 31/32/33
// typing and paste, key codes 31/32/126/127/128/255 and
// the ignored control codes, seeded-random lengths in
// the good range / above the cap and a seeded-random
// key sequence checked against a model, storage-type
// extremes for screen dims u32 0 / 2^30 / 2^31-1 / 2^31 /
// 3*2^30 / u32::MAX and the stub mode size). The
// extreme-dims origin subtraction and the stub size
// multiplication panicked pre-fix under overflow-checks
// (reproduced); saturating now, both sides for the
// origin. The wallpaper-true clear was a translation
// bug (77/78 pre-fix), fixed in lib.rt only.
//   { echo 'pub mod login_screen {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       src/lib.rt | sed -E 's/, Drop\)/)/g; s/self\.0\.lock\(\)/self.0.lock().unwrap()/g; s/(DRAWS|CALLS|CLIPBOARD|VERDICT|ATTEMPTS|LOCKOUT)\.lock\(\)/\1.lock().unwrap()/g'; \
//     echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on \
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
    host::users::reset();
    let _ = log();
}
// 801536: card at (200,150) 40768; input x=320 w=240;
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
    check!("wallpaper false -> flat BG_TOP clear", has(&l, "clear 4284907242"));
    check!("card white at centre", has(&l, "fill_rect 200 150 400 300 4294967295"));
    check!("title", has(&l, "text \"LenaOS Login\" 220 180"));
    check!("username label (key stub)", has(&l, "text \"username:\" 220 280"));
    check!("password label (key stub)", has(&l, "text \"password:\" 220 320"));
    check!("username field focused border", has(&l, "draw_rect 320 275 240 24 4284907242"));
    check!("password field unfocused border", has(&l, "draw_rect 320 315 240 24 4292927712"));
    check!("username cursor at start", has(&l, "fill_rect 328 278 2 18"));
    check!("button unfocused colour", has(&l, "fill_rect 350 360 100 32 4284907242"));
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
    check!("tab focuses password", has(&l, "draw_rect 320 315 240 24 4284907242"));
    check!("tab unfocuses username", has(&l, "draw_rect 320 275 240 24 4292927712"));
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
        has(&l, "text \"\" 328 322") && has(&l, "draw_rect 320 315 240 24 4284907242"));
    check!("still visible after failure", is_visible());
    // Round 29: locked account shows the retry wait
    // instead of the bare failure.
    host::users::set_lockout_secs(1800);
    type_str("secret");
    let _ = log();
    check!("locked attempt fails",
        handle_key(b'\n') == LoginAction::LoginFailed);
    let l = log();
    check!("lockout message shown",
        has(&l, "Account locked: try again in 30 min")
        && !has(&l, "incorrect_login"));
    host::users::reset();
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
    check!("tab to button hover colour", has(&l, "fill_rect 350 360 100 32 4282800840"));
    check!("error survives tab", has(&l, "incorrect_login"));
    handle_key(b'z');
    let l = log();
    check!("printable on button clears error (finding)",
        !has(&l, "incorrect_login"));
    check!("printable on button changes no field",
        has(&l, "text \"jeff\" 328 282"));
    handle_key(b'\t'); // back to username
    let l = log();
    check!("tab cycles to username", has(&l, "draw_rect 320 275 240 24 4284907242"));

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
        has(&l, "fill_rect 320 275 240 24 4291618303"));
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
        has(&l, "text \"\" 328 282") && has(&l, "draw_rect 320 275 240 24 4284907242"));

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
        !has(&l, "4291618303"));
    hide();
    check!("hide works", !is_visible());
    host::drivers::vesa::set_mode(true, 320, 240);
    show();
    let l = log();
    check!("small screen: card origin goes negative (driver clips)",
        has(&l, "fill_rect -40 -30 400 300 4294967295"));
    host::drivers::vesa::set_mode(false, 0, 0);
    let _ = log();
    redraw();
    check!("redraw with vesa down draws nothing", log().is_empty());
    check!("still visible with vesa down", is_visible());
    hide();


    // ---- round 28: Jeff boundary values ----
    // Card dims limit-1/limit/limit+1 (origin truncates
    // toward zero, so 399x299 and 401x301 both sit at 0,0).
    for (w, h, ox, oy) in [(399u32, 299u32, 0, 0), (400, 300, 0, 0),
                            (401, 301, 0, 0), (402, 302, 1, 1),
                            (398, 298, -1, -1), (0, 0, -200, -150),
                            (1, 1, -199, -149)] {
        reset_all();
        host::drivers::vesa::set_mode(true, w, h);
        show();
        let l = log();
        check!("card origin boundary dims",
            has(&l, &format!("fill_rect {} {} 400 300 4294967295", ox, oy)));
        hide();
    }
    // Storage-type extremes: dims saturate at
    // i32::MAX (round 28 fix iteration; pre-fix the
    // cast wrapped negative at >= 2^31 and the origin
    // subtraction panicked). Halfway points included.
    for (w, h, ox, oy) in [(2147483647u32, 2147483647u32, 1073741623, 1073741673),
                            (2147483648, 600, 1073741623, 150),
                            (800, 2147483648, 200, 1073741673),
                            (4294967295, 4294967295, 1073741623, 1073741673),
                            (1073741824, 1073741824, 536870712, 536870762),
                            (3221225472, 3221225472, 1073741623, 1073741673)] {
        reset_all();
        host::drivers::vesa::set_mode(true, w, h);
        show();
        let l = log();
        check!("card origin extreme dims saturate",
            has(&l, &format!("fill_rect {} {} 400 300 4294967295", ox, oy)));
        hide();
    }
    // Stub mode size saturates (pre-fix multiply panic).
    host::drivers::vesa::set_mode(true, u32::MAX, u32::MAX);
    check!("stub mode size saturates",
        host::drivers::vesa::driver().lock().info().size == usize::MAX);
    host::drivers::vesa::set_mode(true, 800, 600);
    check!("stub mode size exact in range",
        host::drivers::vesa::driver().lock().info().size == 800 * 600 * 4);
    // Wallpaper declined: exactly one clear.
    reset_all();
    show();
    let l = log();
    check!("wallpaper false -> exactly one clear",
        l.iter().filter(|x| x.starts_with("clear")).count() == 1);
    hide();

    // Field lengths 31/32/33, typing and paste.
    for n in [31usize, 32, 33] {
        reset_all();
        show();
        type_str(&"u".repeat(n));
        handle_key(b'\t');
        type_str(&"p".repeat(n));
        host::desktop::set_verdict(true);
        handle_key(b'\n');
        let want = n.min(32);
        check!("typing length boundary",
            host::desktop::attempts().last()
                == Some(&("u".repeat(want), "p".repeat(want))));
        reset_all();
        show();
        host::platform::clipboard_set(&"v".repeat(n));
        handle_key(22);
        handle_key(b'\t');
        host::platform::clipboard_set(&"w".repeat(n));
        handle_key(22);
        host::desktop::set_verdict(true);
        handle_key(b'\n');
        check!("paste length boundary",
            host::desktop::attempts().last()
                == Some(&("v".repeat(want), "w".repeat(want))));
    }
    // Seeded-random lengths: 3 in the good range, 2 above
    // the cap (typing), deterministic LCG.
    let mut seed: u64 = 0x5eed_28;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407); (seed >> 33) as u32 };
    for _ in 0..3 {
        let n = (rnd() % 33) as usize;
        reset_all();
        show();
        type_str(&"g".repeat(n));
        handle_key(b'\t');
        host::desktop::set_verdict(true);
        handle_key(b'\n');
        check!("seeded-random good length",
            host::desktop::attempts().last().map(|a| a.0.len()) == Some(n));
    }
    for _ in 0..2 {
        let n = 33 + (rnd() % 64) as usize;
        reset_all();
        show();
        type_str(&"g".repeat(n));
        handle_key(b'\t');
        host::desktop::set_verdict(true);
        handle_key(b'\n');
        check!("seeded-random above-cap length",
            host::desktop::attempts().last().map(|a| a.0.len()) == Some(32));
    }

    // Key-code boundaries: 31 ignored, 32/126 printable,
    // 127 backspace, 128/255 ignored; ignored control
    // codes draw nothing and leave a shown error standing.
    reset_all();
    show();
    let _ = log();
    handle_key(31);
    check!("key 31 ignored, no redraw", log().is_empty());
    handle_key(32);
    handle_key(126);
    handle_key(128);
    handle_key(255);
    let l = log();
    check!("keys 32/126 typed, 128/255 ignored",
        has(&l, "text \" ~\" 328 282"));
    handle_key(127);
    let l = log();
    check!("key 127 is backspace", has(&l, "text \" \" 328 282"));
    handle_key(b'\t');
    host::desktop::set_verdict(false);
    handle_key(b'\n'); // fail, error shown
    let _ = log();
    for k in [0u8, 2, 4, 5, 6, 7, 11, 12, 14, 15, 16, 17, 18, 19,
              20, 21, 23, 25, 26, 28, 29, 30, 31] {
        handle_key(k);
    }
    check!("ignored control keys draw nothing", log().is_empty());
    redraw();
    let l = log();
    check!("ignored control keys leave error standing",
        has(&l, "incorrect_login"));
    hide();

    // Seeded-random key sequence against a model of the
    // as-is semantics (printable, backspace, tab, escape,
    // ctrl-a, ctrl-x, ctrl-v with a fixed clipboard;
    // selection and caps included, Enter only at the end).
    reset_all();
    show();
    host::platform::clipboard_set("Pasted-9!");
    let mut clipboard = "Pasted-9!".to_string();
    let mut fields = [String::new(), String::new()];
    let mut focus = 0usize; // 0 username, 1 password, 2 button
    let mut selected = false;
    let mut seed2: u64 = 0x10_61_28;
    for _ in 0..400 {
        seed2 = seed2.wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let r = (seed2 >> 33) as u32;
        let key = match r % 10 {
            0 => b'\t',
            1 => 8,
            2 => 27,
            3 => 1,
            4 => 24,
            5 => 22,
            _ => 32 + ((r >> 8) % 95) as u8,
        };
        handle_key(key);
        match key {
            b'\t' => { selected = false; focus = (focus + 1) % 3; }
            1 => selected = focus < 2 && !fields[focus].is_empty(),
            24 => {
                if focus == 0 && !fields[0].is_empty() {
                    clipboard = fields[0].clone();
                }
                if focus < 2 { fields[focus].clear(); }
                selected = false;
            }
            22 => {
                if focus < 2 {
                    if selected { fields[focus].clear(); }
                    for ch in clipboard.clone().chars() {
                        if fields[focus].len() >= 32 { break; }
                        fields[focus].push(ch);
                    }
                }
                selected = false;
            }
            27 => { if focus < 2 { fields[focus].clear(); } }
            8 => {
                if selected {
                    if focus < 2 { fields[focus].clear(); }
                    selected = false;
                } else if focus < 2 {
                    fields[focus].pop();
                }
            }
            c => {
                if selected {
                    if focus < 2 { fields[focus].clear(); }
                    selected = false;
                }
                if focus < 2 && fields[focus].len() < 32 {
                    fields[focus].push(c as char);
                }
            }
        }
    }
    let _ = log();
    while focus != 1 {
        handle_key(b'\t');
        focus = (focus + 1) % 3;
    }
    host::desktop::set_verdict(true);
    check!("random sequence submits", handle_key(b'\n') == LoginAction::LoginSuccess);
    check!("random sequence matches model",
        host::desktop::attempts().last()
            == Some(&(fields[0].clone(), fields[1].clone())));
    hide();

    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
