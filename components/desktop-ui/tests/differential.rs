// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global DESKTOP_UI and host stubs shared.
// Strip recipe (round 37: unconfined/targets/ensures lines
// dropped, Drop derive and the Unconditional bound removed,
// std-Mutex lock() unwrapped with the spin-Mutex sites
// reverted -- DESKTOP_UI, vesa driver(), DRIVER, LazyMutex):
//   { echo 'pub mod desktop_ui {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/#\[derive\(Drop\)\]//g; s/, Drop\)/)/g; s/where fn\(\) -> T: Unconditional//g; s/ \+ Drop//g; s/\.lock\(\)/.lock().unwrap()/g; s/DESKTOP_UI\.lock\(\)\.unwrap\(\)/DESKTOP_UI.lock()/g; s/driver\(\)\.lock\(\)\.unwrap\(\)/driver().lock()/g; s/DRIVER\.lock\(\)\.unwrap\(\)/DRIVER.lock()/g; s/\)\)\.lock\(\)\.unwrap\(\)/)).lock()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-desktop-ui && timeout 60 /tmp/diff-desktop-ui
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::desktop_ui;
use lib::desktop_ui::host;
use lib::desktop_ui::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn reset() {
    host::drivers::vesa::reset(); host::drivers::timer::reset(); host::drivers::input::reset();
    host::browser::reset(); host::fs::boot_disk::reset(); host::platform::reset();
    host::platform::accessibility::reset(); host::platform::permissions::reset();
    host::platform::bundle1::reset(); host::bundle2::wallpaper::reset();
    host::bundle2::touch::reset(); host::bundle2::notify::reset(); host::bundle2::drive::reset();
    host::hanglog::reset(); host::ai::wake::reset();
}
fn texts() -> Vec<String> { host::drivers::vesa::driver().lock().texts.clone() }
fn draw(ui: &mut DesktopUI) {
    let mut d = host::drivers::vesa::driver().lock();
    ui.draw(&mut d);
}
fn main() {
    reset();
    // Global surface
    check!("is_active always true finding", is_active());
    check!("overlay inactive initially", !overlay_active());
    check!("open_app unknown", !open_app("bogus"));
    check!("open_app notepad", open_app("notepad"));
    check!("hanglog app-open", host::hanglog::events().iter().any(|e| e.0=="app-open" && e.1=="app=notepad"));
    check!("announce notepad title key", host::platform::accessibility::announced().iter().any(|a| a.1=="notepad"));
    check!("open_app replaces window finding", open_app("terminal"));
    check!("announce terminal after replace", host::platform::accessibility::announced().last().map(|a| a.1.as_str())==Some("terminal"));
    show();
    check!("show drew frame", host::drivers::vesa::driver().lock().frames >= 1);
    check!("menu bar LenaOS drawn", texts().iter().any(|t| t=="LenaOS"));
    refresh_menu_bar_clock();
    check!("clock drawn", texts().iter().any(|t| t.contains("12:34")));

    // Instance basics
    reset();
    let mut ui = DesktopUI::new();
    check!("mouse starts centre", ui.mouse_position()==(640,400));
    ui.update_mouse(-50, 99999);
    check!("mouse unclamped finding", ui.mouse_position()==(-50,99999));
    ui.update_mouse(640,400);
    draw(&mut ui);
    check!("dock labels drawn (stub keys)", texts().iter().any(|t| t=="browser"));
    check!("long dock label truncated", texts().iter().any(|t| t.starts_with("setti") && t.ends_with('\u{2026}')));
    check!("desktop folder labels", texts().iter().any(|t| t=="documents"));

    // Dock: Browser opens hello.html, URL bar focused+selected
    check!("dock browser click", ui.handle_click(352,746));
    check!("browser navigated hello", host::browser::navigations()==vec!["file:///hello.html".to_string()]);
    check!("announce Browser", host::platform::accessibility::announced().iter().any(|a| a.1=="Browser"));
    // Ctrl-C copies selected URL
    check!("ctrl-c consumed", ui.handle_key(3));
    check!("clipboard is url", host::platform::clipboard_get()=="file:///hello.html");
    // Typing replaces selection, Enter navigates
    for c in "example.org".bytes() { ui.handle_key(c); }
    check!("enter navigates typed", ui.handle_key(b'\n'));
    check!("navigated example", host::browser::navigations().last().map(|s| s.as_str())==Some("example.org"));
    // Back button '<' at bx+10..40, by+40..68 (browser at 100,50)
    check!("back click", ui.handle_click(125,104));
    check!("back to hello", host::browser::navigations().last().map(|s| s.as_str())==Some("file:///hello.html"));
    check!("forward click", ui.handle_click(160,104));
    check!("forward to example", host::browser::navigations().last().map(|s| s.as_str())==Some("example.org"));
    draw(&mut ui);
    check!("welcome or url drawn", texts().iter().any(|t| t.contains("example.org")));

    // Permission prompt modal
    reset();
    let mut ui = DesktopUI::new();
    host::platform::permissions::seed_prompt(7,"evil-app","camera");
    check!("modal swallows dock click", ui.handle_click(352,746));
    check!("no navigation under modal", host::browser::navigations().is_empty());
    check!("modal swallows key", ui.handle_key(b'x'));
    check!("prompt still pending", host::platform::permissions::pending_prompts().len()==1);
    check!("escape denies", ui.handle_key(27));
    check!("deny resolved", host::platform::permissions::resolved()==vec![(7,host::platform::permissions::GrantMode::Deny)]);
    // Allow-once button: panel w=580 x=350 y=302, bw=(580-40-30)/4=127, by=302+196-52=446
    host::platform::permissions::seed_prompt(8,"app2","mic");
    check!("allow once click", ui.handle_click(350+20+10,446+10));
    check!("once resolved", host::platform::permissions::resolved().last().map(|r| r.1)==Some(host::platform::permissions::GrantMode::Once));

    // Launcher: Apps dock icon (i=8 of 10, centre 800,746), Enter launches Writer
    reset();
    let mut ui = DesktopUI::new();
    check!("apps dock click", ui.handle_click(800,746));
    check!("launcher announced", host::platform::accessibility::announced().iter().any(|a| a.0=="Launcher" && a.1=="Apps"));
    check!("launcher key modal", ui.handle_key(b'z'));
    check!("launcher enter", ui.handle_key(b'\n'));
    check!("writer launched", host::browser::navigations().last().map(|s| s.as_str())==Some("file:///APPS/richtext-editor.html"));
    // Games launcher, Esc closes (fresh instance: browser window
    // from Writer covers the dock at y=746)
    reset();
    let mut ui = DesktopUI::new();
    check!("games dock click", ui.handle_click(864,746));
    check!("launcher esc", ui.handle_key(27));
    check!("key after esc not consumed by launcher", !ui.handle_key(b'z'));

    // Snip: dock Snip (i=9 centre 928,746), Esc cancels
    reset();
    let mut ui = DesktopUI::new();
    check!("snip dock click", ui.handle_click(928,746));
    check!("snip esc", ui.handle_key(27));

    // File manager via dock Files (416,746); seeded entries drawn
    reset();
    host::fs::boot_disk::seed("/hello.txt", b"hi");
    host::fs::boot_disk::create_dir("/docs").unwrap();
    let mut ui = DesktopUI::new();
    check!("files dock click", ui.handle_click(416,746));
    check!("fm announced", host::platform::accessibility::announced().iter().any(|a| a.1=="Files, /"));
    draw(&mut ui);
    check!("fm entry drawn", texts().iter().any(|t| t.contains("hello.txt")));
    // Desktop Documents icon double-click opens FM there
    reset();
    let mut ui = DesktopUI::new();
    check!("desktop icon single selects", ui.handle_click(56,88));
    check!("desktop icon double opens", ui.handle_double_click(56,88));
    check!("fm documents announced", host::platform::accessibility::announced().iter().any(|a| a.1=="Files, /home/user/documents"));
    check!("empty click clears selection", ui.handle_click(1200,400));
    check!("second empty click no redraw", !ui.handle_click(1200,400));

    // Notepad typing incl non-ASCII char
    reset();
    let mut ui = DesktopUI::new();
    check!("notepad dock", ui.handle_click(480,746));
    for c in "hi".bytes() { ui.handle_key(c); }
    check!("non-ascii char consumed", ui.handle_char('\u{00a3}'));
    draw(&mut ui);
    check!("note text drawn", texts().iter().any(|t| t.contains("hi\u{00a3}")));
    // Ctrl-A + typing replaces
    check!("ctrl-a", ui.handle_key(1));
    ui.handle_key(b'X');
    draw(&mut ui);
    check!("selection replaced", texts().iter().any(|t| t=="X") || texts().iter().any(|t| t.starts_with('X')));
    // One app window only: opening Tasks discards Notepad state
    // (Terminal left the dock 20 Dec; Tasks is i=4, centre 608)
    check!("tasks dock replaces app", ui.handle_click(608,746));
    check!("notepad dock again", ui.handle_click(480,746));
    host::drivers::vesa::reset();
    draw(&mut ui);
    check!("note state discarded finding", !texts().iter().any(|t| t=="X"));

    // Key events: F9 push-to-talk, F10 listen cycle, F12 snip, F6 read window
    reset();
    let mut ui = DesktopUI::new();
    let ev = |keycode:u16| KeyEvent{ch:'\0',ascii:0,keycode,modifiers:0,down:true};
    check!("F9 consumed", ui.handle_key_event(&ev(0x43)));
    check!("wake capture called", host::ai::wake::calls().iter().any(|c| c.contains("F9")));
    check!("F10 consumed", ui.handle_key_event(&ev(0x44)));
    check!("listen mode cycled", host::platform::accessibility::listen_mode()==host::platform::accessibility::ListenMode::PushToTalk);
    check!("F6 consumed", ui.handle_key_event(&ev(0x40)));
    check!("read window announced", host::platform::accessibility::announced().iter().any(|a| a.0=="Desktop"));
    check!("F12 consumed", ui.handle_key_event(&ev(0x58)));
    check!("snip esc after F12", ui.handle_key(27));

    // Wheel / pointer over browser page
    reset();
    let mut ui = DesktopUI::new();
    ui.handle_click(352,746);
    check!("wheel over page", ui.handle_wheel(400,400,120));
    check!("wheel outside page", !ui.handle_wheel(10,400,120));
    check!("right press page", ui.handle_mouse_button_press(400,400,2));
    check!("pointer down recorded", host::browser::pointer_events().iter().any(|e| e.starts_with("down")));

    // open_named
    reset();
    check!("open_named browser", open_named("browser"));
    check!("open_named files", open_named("files"));
    check!("open_named unknown app", !open_named("bogus"));
    check!("open_named paint", open_named("paint"));

    // High contrast draw still works; frame timing path
    reset();
    host::platform::set_high_contrast(true);
    host::drivers::timer::set_elapsed_ms(6000);
    let mut ui = DesktopUI::new();
    draw(&mut ui); draw(&mut ui);
    check!("hc draw frames", host::drivers::vesa::driver().lock().presents>=2);

    // Round 37 boundary shaping: extreme geometry/input
    // must not panic under overflow-checks (saturating
    // arithmetic, clamped casts, guarded denominators).
    reset();
    let mut ui = DesktopUI::new();
    ui.update_mouse(i32::MAX, i32::MIN);
    check!("mouse extreme stored", ui.mouse_position()==(i32::MAX,i32::MIN));
    draw(&mut ui);
    check!("extreme draw frames", host::drivers::vesa::driver().lock().presents>=1);
    ui.handle_click(i32::MAX, i32::MIN);
    ui.handle_click(i32::MIN, i32::MAX);
    ui.handle_double_click(i32::MAX, i32::MAX);
    check!("extreme wheel outside", !ui.handle_wheel(i32::MAX, i32::MIN, i32::MAX));
    ui.update_mouse(640,400);
    draw(&mut ui);
    check!("draw after extremes", host::drivers::vesa::driver().lock().presents>=2);
    {
        let mut d = host::drivers::vesa::driver().lock();
        for loc in host::platform::Locale::ALL {
            draw_flag(&mut d, i32::MAX-4, i32::MIN+4, loc);
            draw_flag(&mut d, -12, -8, loc);
        }
    }
    check!("flag extremes drawn", host::drivers::vesa::driver().lock().rects>0);
    handle_click(i32::MAX, i32::MIN);
    handle_key(27);
    check!("global extremes survived", true);

    // Uninitialised driver: global handlers no-op
    host::drivers::vesa::set_mode(false,1280,800);
    handle_click(352,746); handle_key(b'x'); show();
    check!("uninit no navigation", host::browser::navigations().is_empty());

    unsafe { println!("{}/{} passed", PASS, PASS+FAIL); if FAIL>0 { std::process::exit(1); } }
}
