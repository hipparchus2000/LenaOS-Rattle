// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global settings/clipboard/spool shared.
// Never calls acpi_shutdown/acpi_suspend with ACPI data,
// init_acpi(nonzero) or thermal_report (host asm/MSR edges).
//   { echo 'pub mod platform {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/#\[derive\(Drop\)\]//g' | awk '/^pub mod host \{/{h=1} {if(h) gsub(/\.lock\(\)/, ".lock().unwrap()"); print}'; echo '}'; } > tests/lib.rs
// (strip also drops Rattle targets/unconfined/Drop and adapts
// host-block std Mutex::lock to its Result; round 10 recipe)
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-platform && timeout 60 /tmp/diff-platform
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::platform;
use lib::platform::host;
use lib::platform::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {
    host::fs::boot_disk::reset();
    host::accessibility::reset();
    host::appstore::reset();
    host::bundle1::reset();
    host::ai::knowledge::reset();
    host::drivers::audio::reset();
    host::ai::piper::reset();
    host::net::socket::reset();

    // Clipboard.
    check!("clipboard set/get", clipboard_set("hello") == 5 && clipboard_get() == "hello" && clipboard_len() == 5);
    let big = "x".repeat(CLIPBOARD_MAX + 10);
    check!("clipboard cap", clipboard_set(&big) == CLIPBOARD_MAX);
    let mut boundary = "x".repeat(CLIPBOARD_MAX - 1);
    boundary.push('é');
    check!("clipboard char boundary", clipboard_set(&boundary) == CLIPBOARD_MAX - 1);
    clipboard_clear();
    check!("clipboard clear", clipboard_len() == 0 && clipboard_get().is_empty());

    // Locale / layout tables.
    check!("locale from_name", Locale::from_name("de-DE") == Some(Locale::DeDe)
        && Locale::from_name("iw") == Some(Locale::HeIl)
        && Locale::from_name("xx") == None);
    check!("locale next wraps", Locale::HeIl.next() == Locale::EnGb);
    check!("locale rtl", Locale::ArEg.is_rtl() && Locale::HeIl.is_rtl() && !Locale::EnGb.is_rtl());
    check!("locale defaults", Locale::DeDe.default_timezone() == "Europe/Berlin"
        && Locale::DeDe.default_keyboard_layout() == KeyboardLayout::De
        && Locale::ZhCn.default_keyboard_layout() == KeyboardLayout::Us);
    check!("layout from_name", KeyboardLayout::from_name("uk") == Some(KeyboardLayout::Uk)
        && KeyboardLayout::from_name("XX") == None);
    check!("layout next wraps", KeyboardLayout::Fr.next() == KeyboardLayout::Uk);

    // Settings load/save round-trip through host disk.
    host::fs::boot_disk::put("/settings.cfg",
        b"contrast=on\ntext_scale=2\nlocale=de-DE\nlayout=DE\nreader=on\nreader_voice=piper\nstore_url=https://example.invalid/s\nmic_muted=on\nwake_armed=on\ndock_labels=off\nai_online=on\ncustom_key=custom_value\n");
    load_settings();
    check!("settings contrast", high_contrast());
    check!("settings text scale", text_scale() == 2);
    check!("settings locale/layout", locale() == Locale::DeDe && keyboard_layout() == KeyboardLayout::De);
    check!("settings reader+voice", screen_reader() && reader_voice_piper());
    check!("settings store url", host::appstore::store_url() == "https://example.invalid/s");
    check!("settings privacy", host::bundle1::mic_muted() && host::bundle1::wake_armed());
    check!("settings dock labels off", !dock_labels());
    check!("settings ai online", host::ai::knowledge::online_enabled());
    check!("settings unknown key to accessibility", host::accessibility::loaded().contains(&("custom_key".to_string(), "custom_value".to_string())));
    // Finding: explicit off does not clear a set true on reload.
    host::fs::boot_disk::put("/settings.cfg", b"contrast=off\nreader=off\nmic_muted=off\n");
    load_settings();
    check!("settings off does not clear (finding)", high_contrast() && screen_reader() && host::bundle1::mic_muted());
    // Setters persist whole file.
    set_high_contrast(false);
    set_locale(Locale::EnGb);
    set_keyboard_layout(KeyboardLayout::Uk);
    set_text_scale(1);
    set_screen_reader(false);
    set_reader_voice_piper(false);
    set_dock_labels(true);
    let saved = String::from_utf8(host::fs::boot_disk::read_file("/settings.cfg").unwrap()).unwrap();
    check!("save persists locale", saved.contains("locale=en-GB"));
    check!("save persists contrast off", saved.contains("contrast=off"));
    check!("save drops unknown keys (finding)", !saved.contains("custom_key"));
    check!("text scale clamped", { set_text_scale(99); text_scale() == 2 });
    set_text_scale(1);
    apply_locale_with_defaults(Locale::FrFr);
    check!("apply defaults fr", locale() == Locale::FrFr && keyboard_layout() == KeyboardLayout::Fr);
    set_locale(Locale::EnGb);
    set_keyboard_layout(KeyboardLayout::Uk);

    // Formatting.
    check!("date gb", format_date(2026, 12, 3) == "03/12/2026");
    check!("int gb", format_int(1234567) == "1,234,567" && format_int(-1234) == "-1,234" && format_int(0) == "0");
    check!("money gb", format_money(123456) == "\u{a3}1,234.56" && format_money(-50) == "-\u{a3}0.50");
    set_locale(Locale::EnUs);
    check!("date us", format_date(2026, 12, 3) == "12/03/2026");
    check!("money us", format_money(123456) == "$1,234.56");
    set_locale(Locale::DeDe);
    check!("date de", format_date(2026, 12, 3) == "03.12.2026");
    check!("int de", format_int(1234567) == "1.234.567");
    check!("money de", format_money(123456) == "1.234,56 \u{20ac}");
    set_locale(Locale::FrFr);
    check!("int fr", format_int(1234567) == "1 234 567");
    set_locale(Locale::ZhCn);
    check!("date zh", format_date(2026, 12, 3) == "2026年12月3日");
    set_locale(Locale::JaJp);
    check!("money ja negative double sign (finding)", format_money(-123) == "-\u{5186}-123");
    set_locale(Locale::EnGb);
    check!("date invalid not validated (finding)", format_date(2026, 13, 0) == "00/13/2026");
    check!("message boundary", message("settings") == "settings");

    // Keyboard layouts + dead keys.
    set_keyboard_layout(KeyboardLayout::Uk);
    check!("uk shift-3 pound", layout_char(0x04, true, b'#') == '\u{a3}');
    check!("uk shift-2 quote", layout_char(0x03, true, b'@') == '"');
    check!("uk hash key", layout_char(0x2B, false, b'\\') == '#');
    set_keyboard_layout(KeyboardLayout::Us);
    check!("us passthrough", layout_char(0x04, true, b'#') == '#');
    set_keyboard_layout(KeyboardLayout::De);
    check!("de y/z swap", layout_char(0x15, false, b'y') == 'z' && layout_char(0x2C, false, b'z') == 'y');
    check!("de dead key absorbed", layout_char(0x29, false, b'^') == '\0');
    check!("de dead compose", layout_char(0x11, false, b'w') == 'ŵ');
    set_keyboard_layout(KeyboardLayout::Es);
    check!("es ntilde", layout_char(0x27, false, b';') == 'ñ');
    set_keyboard_layout(KeyboardLayout::Fr);
    check!("fr azerty", layout_char(0x10, false, b'q') == 'a' && layout_char(0x1E, false, b'a') == 'q');
    set_keyboard_layout(KeyboardLayout::Uk);

    // Speak gating.
    set_screen_reader(false);
    speak("hello");
    check!("speak silent when reader off", host::drivers::audio::spoken().is_empty());
    set_screen_reader(true);
    check!("reader on speaks announcement", host::drivers::audio::spoken().iter().any(|s| s == "Screen reader on"));
    speak("focus: files");
    check!("speak formant + braille", host::drivers::audio::spoken().iter().any(|s| s == "focus: files")
        && host::accessibility::braille().iter().any(|s| s == "focus: files"));
    set_reader_voice_piper(true);
    speak("piper line");
    check!("speak piper", host::ai::piper::spoken().iter().any(|s| s == "piper line"));
    set_reader_voice_piper(false);
    set_screen_reader(false);
    let long = "y".repeat(300);
    set_screen_reader(true);
    speak(&long);
    check!("speak capped 200 chars", host::drivers::audio::spoken().last().map(|s| s.chars().count()) == Some(200));
    set_screen_reader(false);

    // Display modes.
    check!("display none initially supported false", !display_mode_supported(1024, 768));
    init_display(&[DisplayMode { index: 0, width: 1024, height: 768, stride: 1024 },
                   DisplayMode { index: 1, width: 1920, height: 1080, stride: 1920 }], 1);
    check!("display modes recorded", display_modes().len() == 2 && display_current_index() == 1);
    check!("display supported", display_mode_supported(1920, 1080) && !display_mode_supported(800, 600));

    // Power state (no asm paths).
    check!("acpi default empty", !acpi_power().fadt_found && acpi_power().slp_typ_s5.is_none());
    init_acpi(0);
    check!("init_acpi zero no-op", !acpi_power().fadt_found);
    check!("shutdown without acpi false", !acpi_shutdown());
    check!("suspend without acpi unsupported", acpi_suspend() == SuspendOutcome::Unsupported);
    let before = idle_halts();
    note_idle_halt();
    check!("idle halts count", idle_halts() == before + 1);
    check!("not resumed initially", !resumed_from_s3());
    mark_resumed_from_s3();
    check!("resumed flag", resumed_from_s3());

    // IPP build/parse/print.
    let req = ipp_print_job_request("ipp://10.0.2.2:631/ipp/print", "t", "text/plain", b"hi\n");
    check!("ipp request shape", req[0] == 1 && req[1] == 1 && req[2] == 0 && req[3] == 2 && req.ends_with(b"hi\n"));
    check!("ipp request attrs", req.windows(11).any(|w| w == b"printer-uri"));
    let mut resp = vec![0x01, 0x01, 0x00, 0x00, 0, 0, 0, 1, 0x02, 0x21];
    resp.extend_from_slice(&6u16.to_be_bytes());
    resp.extend_from_slice(b"job-id");
    resp.extend_from_slice(&4u16.to_be_bytes());
    resp.extend_from_slice(&42i32.to_be_bytes());
    resp.push(0x03);
    check!("ipp response parse", ipp_parse_response(&resp) == Ok((0, Some(42))));
    check!("ipp short refused", ipp_parse_response(&[1, 1, 0]).is_err());
    check!("ipp truncated attr refused", ipp_parse_response(&[1, 1, 0, 0, 0, 0, 0, 1, 0x21, 0, 9, b'x']).is_err());
    let mut http_resp = b"HTTP/1.1 200 OK\r\nContent-Type: application/ipp\r\n\r\n".to_vec();
    http_resp.extend_from_slice(&resp);
    host::net::socket::set_response(http_resp);
    host::drivers::timer::set_ms(0);
    let line = print_document([10, 0, 2, 2], IPP_PORT, "doc", "text/plain", b"hello printer");
    check!("print sent line", line.contains("sent") && line.contains("job-id 42"));
    check!("spool sent state", spool_jobs().last().map(|j| j.state) == Some("sent"));
    check!("print request on wire", host::net::socket::sent().windows(4).any(|w| w == b"POST"));
    // Error IPP status still counts as sent (finding).
    let mut err_resp = resp.clone();
    err_resp[2] = 0x04; err_resp[3] = 0x00;
    let mut http_err = b"HTTP/1.1 200 OK\r\n\r\n".to_vec();
    http_err.extend_from_slice(&err_resp);
    host::net::socket::set_response(http_err);
    let line = print_document([10, 0, 2, 2], IPP_PORT, "doc2", "text/plain", b"x");
    check!("ipp error status still sent (finding)", line.contains("sent") && spool_jobs().last().map(|j| j.state) == Some("sent"));
    host::net::socket::set_connect_ok(false);
    let line = print_document([10, 0, 2, 2], IPP_PORT, "doc3", "text/plain", b"x");
    check!("print connect failure", line.contains("failed") && spool_jobs().last().map(|j| j.state) == Some("failed"));
    host::net::socket::set_connect_ok(true);
    check!("print too large", print_document([10, 0, 2, 2], IPP_PORT, "big", "text/plain", &vec![0u8; 4 * 1024 * 1024 + 1]).contains("too large"));

    // HCI / L2CAP packets.
    check!("hci reset encode", hci_command(HCI_CMD_RESET, &[]) == vec![0x01, 0x03, 0x0C, 0x00]);
    check!("hci params truncated 255 (finding)", hci_command(0x0C03, &vec![1u8; 300]).len() == 4 + 255);
    check!("hci parse complete", matches!(hci_parse_event(&[0x04, 0x0E, 4, 1, 0x03, 0x0C, 0]),
        Ok(HciEvent::CommandComplete { opcode: HCI_CMD_RESET, status: 0, .. })));
    check!("hci parse le adv", hci_parse_event(&[0x04, 0x3E, 2, 0x02, 3]) == Ok(HciEvent::LeAdvertisingReport { count: 3 }));
    check!("hci parse other", hci_parse_event(&[0x04, 0x99, 0]) == Ok(HciEvent::Other { code: 0x99 }));
    check!("hci truncated", hci_parse_event(&[0x04, 0x0E, 9, 1]).is_err());
    let frame = l2cap_frame(0x0040, L2CAP_CID_ATT, &[0x02, 0x03, 0x00]);
    check!("l2cap round-trip", l2cap_parse(&frame) == Ok((0x0040, L2CAP_CID_ATT, vec![2, 3, 0])));
    check!("l2cap truncated", l2cap_parse(&frame[..6]).is_err());
    let mut bad = frame.clone();
    bad[5] = 99;
    check!("l2cap length past acl refused", l2cap_parse(&bad).is_err());
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
