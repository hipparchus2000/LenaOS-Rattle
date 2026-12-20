// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the HID boot-protocol layouts and
// the UK/AltGr/dead-key tables worked by hand, plus as-is
// behaviour. Findings pinned: phantom state overwrites
// pressed_keys before detection (six keycode-1 releases,
// held keys never released), duplicate keycodes press
// twice (Caps Lock toggles twice), release ascii uses
// current shift/caps, absorbed IME keys still release,
// keypad/F-keys ascii 0 with Num Lock having no mapping
// effect, US non-US key emits ascii/unicode 0, GUI bits
// ignored, short/extra report bytes ignored, mouse
// modifiers always 0.
// NOT run against Rattle.
//   { echo 'pub mod hid_report {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-hid-report \
//     && timeout 60 /tmp/diff-hid-report
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::hid_report;
use lib::hid_report::*;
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

type Ev = (HidEventKind, u16, u8, u32, u8);
fn keys(p: &mut HidParser, report: &[u8]) -> Vec<Ev> {
    let mut ev = Vec::new();
    p.process_keyboard_report(report, &mut |e| {
        ev.push((e.kind, e.keycode, e.ascii, e.unicode, e.modifiers));
    });
    ev
}
fn press(p: &mut HidParser, mods: u8, key: u8) -> Vec<Ev> {
    keys(p, &[mods, 0, key, 0, 0, 0, 0, 0])
}
fn release_all(p: &mut HidParser) -> Vec<Ev> {
    keys(p, &[0; 8])
}

fn main() {
    check!("constants",
        MOD_SHIFT == 0x01 && MOD_CTRL == 0x02 && MOD_ALT == 0x04
        && MOD_CAPS == 0x08 && MOD_NUM == 0x10 && MOD_ALTGR == 0x20
        && KEY_UP == 0x81 && KEY_END == 0x88);

    // Basic press/release; num lock defaults on (MOD_NUM).
    let mut p = HidParser::new();
    let ev = press(&mut p, 0, 0x04);
    let rel = release_all(&mut p);
    check!("basic a press/release",
        ev == vec![(HidEventKind::KeyPress, 4, b'a', 97, MOD_NUM)]
        && rel == vec![(HidEventKind::KeyRelease, 4, b'a', 0, MOD_NUM)]
        && p.keyboard_state() == (false, false, false, false, true));

    // Held key does not repeat; second key joins.
    let mut p = HidParser::new();
    let _ = press(&mut p, 0, 0x04);
    let again = press(&mut p, 0, 0x04);
    let both = keys(&mut p, &[0, 0, 0x04, 0x05, 0, 0, 0, 0]);
    check!("no repeat, chord adds",
        again.is_empty()
        && both == vec![(HidEventKind::KeyPress, 5, b'b', 98, MOD_NUM)]);

    // Shift (either side), caps letters-only, caps+shift xor.
    let mut p = HidParser::new();
    let mut seq = Vec::new();
    for rep in [[0x20, 0, 0x04, 0, 0, 0, 0, 0],   // right shift a
                [0, 0, 0x39, 0, 0, 0, 0, 0],      // caps on
                [0, 0, 0x04, 0, 0, 0, 0, 0],      // caps a
                [0x02, 0, 0x04, 0, 0, 0, 0, 0],   // caps+shift a
                [0, 0, 0x1E, 0, 0, 0, 0, 0],      // caps 1
                [0x02, 0, 0x1E, 0, 0, 0, 0, 0]] { // caps+shift 1
        seq.extend(keys(&mut p, &rep).iter()
            .filter(|e| e.0 == HidEventKind::KeyPress)
            .map(|e| e.2).collect::<Vec<_>>());
        release_all(&mut p);
    }
    check!("shift/caps sequence", seq == vec![b'A', 0, b'A', b'a', b'1', b'!']);

    // FINDING: extended/navigation codes (0x81..=0x88) are
    // >= 0x20, so they take the text/IME branch and land in
    // unicode with ascii 0 -- the documented ascii delivery
    // never happens. Delete/Enter/Esc/Space are as expected.
    let mut p = HidParser::new();
    let ev = keys(&mut p, &[0, 0, 0x52, 0x4A, 0x4C, 0x28, 0x29, 0x2C]);
    let ascii: Vec<u8> = ev.iter().map(|e| e.2).collect();
    let unicode: Vec<u32> = ev.iter().map(|e| e.3).collect();
    check!("finding: extended keys in unicode not ascii",
        ascii == vec![0, 0, 127, 10, 27, b' ']
        && unicode == vec![KEY_UP as u32, KEY_HOME as u32, 0, 0, 0, 32]);

    // UK layout: shift-3 pound (unicode, ascii 0), shift-2
    // quote. FINDING: 0x32 #/~ is unreachable -- its table
    // ascii is 0, so the layout branch never runs; UK and US
    // both emit ascii/unicode 0 for it.
    let mut p = HidParser::new();
    let pound = press(&mut p, 0x02, 0x20);
    release_all(&mut p);
    let quote = press(&mut p, 0x02, 0x1F);
    release_all(&mut p);
    let hash = press(&mut p, 0, 0x32);
    release_all(&mut p);
    let tilde = press(&mut p, 0x02, 0x32);
    check!("uk layout, finding: 0x32 #/~ unreachable",
        pound[0].2 == 0 && pound[0].3 == 0xA3
        && quote[0].2 == b'"'
        && hash[0].2 == 0 && hash[0].3 == 0
        && tilde[0].2 == 0 && tilde[0].3 == 0);
    let mut p = HidParser::new();
    p.set_layout_uk(false);
    let us3 = press(&mut p, 0x02, 0x20);
    release_all(&mut p);
    let us32 = press(&mut p, 0, 0x32);
    check!("us layout, finding: 0x32 zero event",
        us3[0].2 == b'#'
        && us32 == vec![(HidEventKind::KeyPress, 0x32, 0, 0, MOD_NUM)]);

    // Ctrl+letter is a control code; Ctrl+non-letter keeps
    // ascii; GUI bits ignored; right Alt is AltGr not Alt.
    let mut p = HidParser::new();
    let ctrl_c = press(&mut p, 0x01, 0x06);
    release_all(&mut p);
    let gui_a = press(&mut p, 0x88, 0x04);
    release_all(&mut p);
    let altgr_e = press(&mut p, 0x40, 0x08);
    check!("ctrl/gui/altgr",
        ctrl_c[0].2 == 3 && ctrl_c[0].4 == MOD_CTRL | MOD_NUM
        && gui_a[0].2 == b'a' && gui_a[0].4 == MOD_NUM
        && altgr_e[0].2 == 0 && altgr_e[0].3 == 0xE9
        && altgr_e[0].4 == MOD_ALTGR | MOD_NUM);

    // AltGr direct combos and dead keys through the parser:
    // AltGr+' then e gives e-acute, absorbed press, but the
    // releases still emit.
    let mut p = HidParser::new();
    let dead = press(&mut p, 0x40, 0x34); // AltGr+' (usage 0x34)
    let dead_rel = release_all(&mut p);
    let combined = press(&mut p, 0, 0x08); // e
    check!("dead key via parser",
        dead.is_empty() && dead_rel.len() == 1
        && combined.len() == 1 && combined[0].3 == 0xE9
        && combined[0].2 == 0);

    // Ctrl+Shift+U hex entry: trigger and digits absorbed,
    // Enter emits the codepoint; releases still emit.
    let mut p = HidParser::new();
    let mut ev = Vec::new();
    ev.extend(press(&mut p, 0x03, 0x18)); // ctrl+shift+u
    ev.extend(release_all(&mut p));
    for k in [0x1F, 0x27, 0x04, 0x06] {   // 2 0 a c
        ev.extend(press(&mut p, 0, k));
        ev.extend(release_all(&mut p));
    }
    ev.extend(press(&mut p, 0, 0x28));    // enter
    let presses: Vec<&Ev> = ev.iter()
        .filter(|e| e.0 == HidEventKind::KeyPress).collect();
    check!("ctrl+shift+u euro",
        presses.len() == 1 && presses[0].3 == 0x20AC
        && presses[0].2 == 0
        && ev.iter().filter(|e| e.0 == HidEventKind::KeyRelease)
            .count() == 5);

    // Ime directly: dead+space, dead+non-combining drops the
    // current char, hex cap/surrogate/cancel, start clears.
    let mut im = Ime::new();
    let r1 = (im.feed('\'', true), im.feed(' ', false));
    let mut im = Ime::new();
    im.feed('\'', true);
    let r2 = (im.feed('b', false), im.feed('b', false));
    let mut im = Ime::new();
    im.start_unicode();
    for c in "d800".chars() { im.feed(c, false); }
    let r3 = im.feed('\n', false);
    let mut im = Ime::new();
    im.start_unicode();
    for c in "1234567".chars() { im.feed(c, false); }
    let r4 = im.feed(' ', false);
    let mut im = Ime::new();
    im.start_unicode();
    im.feed('4', false);
    im.feed('1', false);
    let r5 = im.feed('g', false);
    check!("ime direct cases",
        r1 == (None, Some('\''))
        && r2 == (Some('\''), Some('b'))
        && r3.is_none() && r4.is_none() && r5 == Some('g')
        && !im.pending());

    // FINDING: phantom overwrites pressed_keys first: held
    // key never released, next report releases keycode 1 six
    // times.
    let mut p = HidParser::new();
    let _ = press(&mut p, 0, 0x04);
    let phantom = keys(&mut p, &[0, 0, 1, 1, 1, 1, 1, 1]);
    let after = release_all(&mut p);
    check!("finding: phantom releases",
        phantom.is_empty() && after.len() == 6
        && after.iter().all(|e| e.0 == HidEventKind::KeyRelease
                            && e.1 == 1 && e.2 == 0));

    // FINDING: duplicates press twice; duplicated Caps Lock
    // toggles twice (back off).
    let mut p = HidParser::new();
    let ev = keys(&mut p, &[0, 0, 0x04, 0x04, 0x39, 0x39, 0, 0]);
    check!("finding: duplicate presses/caps",
        ev.len() == 4 && !p.keyboard_state().3);

    // FINDING: release ascii uses current shift state.
    let mut p = HidParser::new();
    let down = press(&mut p, 0x02, 0x04);
    let _ = press(&mut p, 0, 0x04);
    let up = release_all(&mut p);
    check!("finding: release ascii current-state",
        down[0].2 == b'A'
        && up == vec![(HidEventKind::KeyRelease, 4, b'a', 0, MOD_NUM)]);

    // FINDING: keypad/F-keys ascii 0, Num Lock toggle has no
    // mapping effect (but MOD_NUM follows it).
    let mut p = HidParser::new();
    let ev = keys(&mut p, &[0, 0, 0x54, 0x3A, 0, 0, 0, 0]);
    release_all(&mut p);
    let _ = press(&mut p, 0, 0x53); // num lock off
    release_all(&mut p);
    let ev2 = press(&mut p, 0, 0x54);
    check!("finding: keypad/fkey zero, numlock inert",
        ev.iter().all(|e| e.2 == 0 && e.3 == 0)
        && ev2[0].2 == 0 && ev2[0].4 == 0
        && !p.keyboard_state().4);

    // Short reports ignored, extra/reserved bytes ignored.
    let mut p = HidParser::new();
    let short = keys(&mut p, &[0, 0, 0x04]);
    let extra = keys(&mut p, &[0, 0xFF, 0x04, 0, 0, 0, 0, 0, 0x05]);
    let mut mouse_ev = Vec::new();
    p.process_mouse_report(&[1, 5], &mut |e| mouse_ev.push(e.kind));
    check!("short/extra reports",
        short.is_empty() && extra.len() == 1 && extra[0].2 == b'a'
        && mouse_ev.is_empty());

    // Mouse: move+wheel then button, high button bits masked,
    // modifiers 0, position tracked from (400,300).
    let mut p = HidParser::new();
    let mut ev = Vec::new();
    p.process_mouse_report(&[0xF9, 10, (-5i8) as u8, 1],
        &mut |e| ev.push((e.kind, e.x, e.y, e.button, e.scroll,
                          e.modifiers)));
    let pos = p.mouse_position();
    let mut ev2 = Vec::new();
    p.process_mouse_report(&[0, 0, 0],
        &mut |e| ev2.push((e.kind, e.button)));
    check!("mouse move/button/release",
        ev == vec![(HidEventKind::MouseMove, 410, 295, 1, 1, 0),
                   (HidEventKind::MouseButtonPress, 410, 295, 0, 0, 0)]
        && pos == (410, 295) && p.mouse_buttons() == 0
        && ev2 == vec![(HidEventKind::MouseButtonRelease, 0)]);

    // Mouse clamping, screen dims, invalid dims ignored.
    let mut p = HidParser::new();
    p.process_mouse_report(&[0, 127, 127],
        &mut |_| {});
    let clamped = p.mouse_position();
    p.set_screen_dimensions(0, -5);
    let after_invalid = p.mouse_position();
    p.set_screen_dimensions(100, 50);
    let after_resize = p.mouse_position();
    p.set_mouse_position(9999, -3);
    check!("mouse clamp/dims",
        clamped == (527, 427) && after_invalid == (527, 427)
        && after_resize == (99, 49)
        && p.mouse_position() == (99, 0));

    unsafe {
        println!("hid-report differential: {}/{} passed",
                 PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
