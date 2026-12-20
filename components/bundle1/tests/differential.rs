// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global privacy state + host disk shared.
//   { echo 'pub mod bundle1 {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle1 && timeout 60 /tmp/diff-bundle1
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle1;
use lib::bundle1::host;
use lib::bundle1::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {
    host::fs::boot_disk::reset();
    host::accessibility::reset();
    host::net::http::reset();
    host::tls::reset();
    host::crypto::rng::set_seed(11);
    load_privacy(false, false);

    // Privacy gate.
    check!("explicit allowed", capture_allowed(true).is_ok());
    check!("background refused by default", capture_allowed(false).is_err());
    set_wake_armed(true);
    check!("accessibility wake mode set", host::accessibility::listen_mode() == host::accessibility::ListenMode::WakeWord);
    check!("wake_armed flag not set by setter (finding)", !wake_armed());
    check!("background still refused (finding)", capture_allowed(false).is_err());
    load_privacy(false, true);
    check!("background allowed when both flags", capture_allowed(false).is_ok());
    set_mic_muted(true);
    check!("mute beats explicit", capture_allowed(true).is_err());
    check!("mute beats wake", capture_allowed(false).is_err());
    check!("report muted", privacy_report().contains("MUTED"));
    set_mic_muted(false);
    note_capture_start();
    check!("capture active", capture_active());
    note_capture_stop();
    check!("capture stopped", !capture_active());
    host::accessibility::set_fail(true);
    set_wake_armed(true);
    check!("wake arm failure clears flag", !wake_armed());
    host::accessibility::set_fail(false);
    load_privacy(false, false);
    host::accessibility::reset();
    handle_privacy_command("status");
    handle_privacy_command("bogus");

    // WiFi assessment logic.
    check!("chip 43455", wifi_chip_from_id(0x43455) == WifiChip::Bcm43455);
    check!("chip unknown", wifi_chip_from_id(0x12345) == WifiChip::Unknown(0x12345));
    check!("chip stem", WifiChip::Bcm43430.firmware_stem() == Some("brcmfmac43430-sdio"));
    check!("chip unknown no stem", WifiChip::Unknown(1).firmware_stem().is_none());
    check!("nvram ok", validate_nvram(b"macaddr=00:11:22:33:44:55\nboardtype=0x6e4\n") == Ok(2));
    check!("nvram no mac", validate_nvram(b"boardtype=0x6e4\n").is_err());
    check!("nvram junk line", validate_nvram(b"not a param\n").is_err());
    check!("nvram nul", validate_nvram(b"macaddr=00:11:22:33:44:55\0\n").is_err());
    check!("nvram later bad mac clears (finding)", validate_nvram(b"macaddr=00:11:22:33:44:55\nmacaddr=zz\n").is_err());
    check!("mac parse", parse_mac("00:11:22:33:44:55") == Some([0, 0x11, 0x22, 0x33, 0x44, 0x55]));
    check!("mac 1-digit refused", parse_mac("0:11:22:33:44:55").is_none());
    check!("firmware erased refused", validate_firmware(&vec![0xFFu8; 128 * 1024], None).is_err());
    check!("firmware plausible", validate_firmware(&vec![0x5Au8; 128 * 1024], Some(&vec![1u8; 4096])).is_ok());
    check!("firmware small clm refused", validate_firmware(&vec![0x5Au8; 128 * 1024], Some(&vec![1u8; 10])).is_err());
    check!("assessment honest", wifi_assessment().iter().any(|l| l.contains("NO radio driver")));
    handle_wifi_command();

    // Helpers.
    check!("hex", hex(&[0xAB, 0x01]) == "ab01");
    check!("base64", base64_encode(b"user:pass") == "dXNlcjpwYXNz" && base64_encode(b"a") == "YQ==" && base64_encode(b"ab") == "YWI=");
    check!("xml unescape", xml_unescape("a &amp; b &#65; &#x42; &unknown;") == "a & b A B &unknown;");

    // CalDAV parse/merge/index.
    let ical = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:ev1\r\nSUMMARY:Quiz \\, chips\r\nDTSTART:20261217T200000Z\r\nSEQUENCE:2\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:ev2\r\nSUMMARY:Cancelled\r\nSTATUS:CANCELLED\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:no uid\r\nEND:VEVENT\r\nEND:VCALENDAR";
    let events = parse_icalendar(ical, "/cal/ev.ics", "etag1");
    check!("ical two events (no-uid dropped)", events.len() == 2);
    check!("ical unescape", events[0].summary == "Quiz , chips" && events[0].sequence == 2);
    check!("ical cancelled deleted", events[1].deleted);
    let xml = "<D:multistatus><D:response><D:href>/cal/ev1.ics</D:href><D:getetag>\"abc\"</D:getetag><C:calendar-data>BEGIN:VEVENT\nUID:ev1\nEND:VEVENT</C:calendar-data></D:response><D:response><D:href>/cal/ev2.ics</D:href></D:response></D:multistatus>";
    let triples = parse_caldav_multistatus(xml);
    check!("multistatus triples", triples.len() == 2 && triples[0].1 == "abc" && triples[1].2.is_empty());
    check!("query body xml injection unescaped (finding)", caldav_query_body("x\"/><evil", "y").contains("<evil"));
    let mut local = Vec::new();
    check!("merge add", merge_cal_events(&mut local, events.clone()) == (1, 0, 0));
    check!("merge idempotent", merge_cal_events(&mut local, events.clone()) == (0, 0, 0));
    let mut newer = events[0].clone();
    newer.sequence = 3; newer.summary = "Moved".into();
    check!("merge sequence wins", merge_cal_events(&mut local, vec![newer]) == (0, 1, 0) && local[0].summary == "Moved");
    let mut older = events[0].clone();
    older.sequence = 1; older.summary = "Old".into();
    check!("merge older loses", merge_cal_events(&mut local, vec![older]) == (0, 0, 0));
    let round = cal_index_parse(&cal_index_serialise(&local));
    check!("cal index round-trip", round == local);
    let mut pipe = local[0].clone();
    pipe.uid = "a|b".into();
    check!("cal index pipe in uid corrupts (finding)", cal_index_parse(&cal_index_serialise(&[pipe])).len() != 1 || cal_index_parse(&cal_index_serialise(&[local[0].clone()]))[0].uid != "a|b");

    // IMAP parse/merge/index.
    check!("imap quote", imap_quote("a\"b\\c").as_deref() == Some("\"a\\\"b\\\\c\""));
    check!("imap quote crlf refused", imap_quote("a\r\nA999 LOGOUT").is_none());
    let header = "From: Penny <p@example.invalid>\r\nSubject: Walk | Sunday\r\nDate: Tue, 15 Dec 2026\r\n\r\n";
    let fetch = format!("* 3 FETCH (UID 103 FLAGS (\\Seen \\Flagged) RFC822.SIZE 2048 BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{}}}\r\n{} )\r\nA003 OK done\r\n", header.len(), header);
    let mail = parse_imap_fetch(fetch.as_bytes());
    check!("imap fetch parsed", mail.len() == 1 && mail[0].uid == 103 && mail[0].size == 2048 && mail[0].subject == "Walk | Sunday");
    let mut mlocal = Vec::new();
    check!("mail merge add", merge_mail_headers(&mut mlocal, mail.clone()) == (1, 0));
    let (validity, mround) = mail_index_parse(&mail_index_serialise(4242, &mlocal));
    check!("mail index round-trip", validity == 4242 && mround == mlocal);

    // Maps.
    check!("tile aberystwyth z12", tile_for(52.414, -4.081, 12) == (2001, 1345));
    check!("tile origin", tile_for(0.0, 0.0, 0) == (0, 0));
    check!("tile zoom clamped", tile_for(0.0, 0.0, 25) == tile_for(0.0, 0.0, 19));
    let (nw_lat, nw_lon) = tile_nw_corner(2001, 1345, 12);
    check!("nw corner brackets", nw_lat >= 52.414 && nw_lat < 52.50 && nw_lon <= -4.081 && nw_lon > -4.17);
    check!("png dims", png_dimensions(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\x01\0\0\0\x01\0") == Some((256, 256)));
    check!("png junk none", png_dimensions(b"not a png at all......").is_none());
    {
        let mut png = Vec::new();
        png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        png.extend_from_slice(&13u32.to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&256u32.to_be_bytes());
        png.extend_from_slice(&256u32.to_be_bytes());
        png.extend_from_slice(&[8, 2, 0, 0, 0]);
        let attribution = "© OpenStreetMap contributors";
        let offset = 8 + 2 + attribution.len() + 4 + 53;
        let mut pack = Vec::new();
        pack.extend_from_slice(b"LENAMAP1");
        pack.extend_from_slice(&(attribution.len() as u16).to_le_bytes());
        pack.extend_from_slice(attribution.as_bytes());
        pack.extend_from_slice(&1u32.to_le_bytes());
        pack.push(12u8);
        pack.extend_from_slice(&2001u32.to_le_bytes());
        pack.extend_from_slice(&1345u32.to_le_bytes());
        pack.extend_from_slice(&(offset as u64).to_le_bytes());
        pack.extend_from_slice(&(png.len() as u32).to_le_bytes());
        pack.extend_from_slice(&host::crypto::sha256::hash(&png));
        pack.extend_from_slice(&png);
        let parsed = map_pack_parse(pack.clone()).expect("pack");
        check!("pack lookup", parsed.tile_count() == 1 && parsed.tile(12, 2001, 1345).is_some() && parsed.tile(12, 2002, 1345).is_none());
        check!("pack zoom range", parsed.zoom_range() == Some((12, 12)));
        let mut tampered = pack.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0xFF;
        check!("pack tampered tile refused", map_pack_parse(tampered).map(|p| p.tile(12, 2001, 1345).is_none()).unwrap_or(false));
        let mut no_attr = pack;
        no_attr[8] = 0; no_attr[9] = 0;
        check!("pack no attribution refused", map_pack_parse(no_attr).is_err());
    }
    handle_maps_command("tile 52.414 -4.081 12");
    handle_maps_command("");

    // LENABAK1 backup container.
    let files = vec![
        ("/settings.cfg".to_string(), b"locale=en-GB\n".to_vec()),
        ("/SYNC/CAL.TXT".to_string(), vec![7u8; 70_000]),
    ];
    let blob = backup_create("correct horse battery", &files).expect("create");
    check!("backup magic", &blob[..8] == b"LENABAK1");
    check!("backup round-trip", backup_open("correct horse battery", &blob).map(|f| f == files).unwrap_or(false));
    check!("backup wrong pass", backup_open("wrong passphrase!", &blob).is_err());
    let mut tampered = blob.clone();
    let mid = tampered.len() / 2;
    tampered[mid] ^= 1;
    check!("backup tamper refused", backup_open("correct horse battery", &tampered).is_err());
    let mut truncated = blob.clone();
    truncated.truncate(blob.len() - 10);
    check!("backup truncation refused", backup_open("correct horse battery", &truncated).is_err());
    let mut trailing = blob.clone();
    trailing.push(0);
    check!("backup trailing refused", backup_open("correct horse battery", &trailing).is_err());
    check!("backup short pass refused", backup_create("short", &files).is_err());
    check!("backup empty refused", backup_create("correct horse", &[]).is_err());
    check!("backup duplicate refused", backup_create("correct horse", &[files[0].clone(), files[0].clone()]).is_err());
    check!("path policy", backup_path_allowed("/SYNC/CAL.TXT") && !backup_path_allowed("/OTAKEY.TXT")
        && !backup_path_allowed("/../etc/passwd") && !backup_path_allowed("/KERNEL.ELF")
        && !backup_path_allowed("/HOME/VERYLONGFILENAME.TXT") && backup_path_allowed("/WG.TXT"));
    host::fs::boot_disk::put("/settings.cfg", b"locale=en-GB\n");
    handle_backup_command("create correct-horse /settings.cfg");
    check!("backup command wrote", host::fs::boot_disk::is_file("/BACKUP.BIN"));
    handle_backup_command("list correct-horse");
    host::fs::boot_disk::put("/settings.cfg", b"changed");
    handle_backup_command("restore correct-horse");
    check!("backup command restore", host::fs::boot_disk::read_file("/settings.cfg").as_deref() == Some(&b"locale=en-GB\n"[..]));

    // UVC.
    let mut cfg = Vec::new();
    cfg.extend_from_slice(&[9, 0x04, 1, 1, 1, 0x0E, 0x02, 0x00, 0]);
    cfg.extend_from_slice(&[11, 0x24, 0x06, 1, 1, 0, 1, 0, 0, 0, 0]);
    let mut frame = vec![26u8, 0x24, 0x07, 1, 0];
    frame.extend_from_slice(&640u16.to_le_bytes());
    frame.extend_from_slice(&480u16.to_le_bytes());
    frame.extend_from_slice(&1_000_000u32.to_le_bytes());
    frame.extend_from_slice(&10_000_000u32.to_le_bytes());
    frame.extend_from_slice(&200_000u32.to_le_bytes());
    frame.extend_from_slice(&333_333u32.to_le_bytes());
    frame.push(0);
    cfg.extend_from_slice(&frame);
    cfg.extend_from_slice(&[27, 0x24, 0x04, 2, 1, b'Y', b'U', b'Y', b'2', 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let formats = parse_uvc_descriptors(&cfg);
    check!("uvc mjpeg parsed", formats.mjpeg.len() == 1 && formats.mjpeg[0].width == 640 && formats.other_formats == 1);
    let pc = UvcProbeCommit { format_index: 1, frame_index: 1, frame_interval_100ns: 333_333, max_frame_size: 200_000, max_payload_transfer_size: 1024 };
    check!("uvc probe/commit round-trip", UvcProbeCommit::from_bytes(&pc.to_bytes()) == Some(pc));
    check!("uvc probe short none", UvcProbeCommit::from_bytes(&[0u8; 10]).is_none());
    let mut asm = UvcAssembler::new(200_000);
    check!("uvc waits eof", asm.feed(&[2, 0x80, 0xFF, 0xD8, 1, 2]).is_none());
    check!("uvc completes", asm.feed(&[2, 0x82, 3, 0xFF, 0xD9]).map(|f| f.len()) == Some(7));
    check!("uvc err dropped", asm.feed(&[2, 0xC3, 0xFF, 0xD8, 0xFF, 0xD9]).is_none() && asm.frames_dropped == 1);
    check!("uvc bad header poison", asm.feed(&[9, 0x80, 1]).is_none());

    // Power policy.
    check!("power unknown", power_advice(None, 0).state == ThermalState::Unknown);
    check!("power normal", power_advice(Some(45_000), 0).state == ThermalState::Normal);
    check!("power warm", power_advice(Some(72_000), 0).max_inference_jobs == 1);
    check!("power hot", power_advice(Some(81_000), 0).defer_background);
    check!("power critical temp", power_advice(Some(90_000), 0).state == ThermalState::Critical);
    check!("power undervoltage", power_advice(Some(45_000), 0x1).state == ThermalState::Critical);
    check!("power freq-capped alone normal (finding)", power_advice(Some(45_000), 0x2).state == ThermalState::Normal);
    check!("throttled report", throttled_report(0x50005).contains("throttled NOW") && throttled_report(0) == "none");
    check!("idle report", idle_report(10, 5000).contains("5s"));
    check!("note thermal", note_thermal_sample(Some(45_000), 0).state == ThermalState::Normal);

    // CalDAV sync over host HTTP.
    check!("caldav plain http non-local refused",
        caldav_sync("http://example.invalid/cal", "user", "pass", "20260101T000000Z", "20270101T000000Z").is_err());
    host::net::http::set_response(207, xml.as_bytes().to_vec());
    let msg = caldav_sync("https://example.invalid/cal", "user", "pass", "20260101T000000Z", "20270101T000000Z").expect("caldav");
    check!("caldav sync msg", msg.contains("1 events local"));
    check!("caldav index written", host::fs::boot_disk::is_file("/SYNC/CAL.TXT"));
    let req = host::net::http::last_request().unwrap();
    check!("caldav basic auth header", req.headers.iter().any(|(k, v)| k == "Authorization" && v == "Basic dXNlcjpwYXNz"));
    check!("caldav no cookies", req.no_cookies && !req.top_level);
    // Finding: 127.0.0.1.evil counts as local for plain-HTTP auth.
    host::net::http::set_response(207, xml.as_bytes().to_vec());
    check!("caldav local-host parse flaw (finding)",
        caldav_sync("http://127.0.0.1.evil.invalid/cal", "user", "pass", "20260101T000000Z", "20270101T000000Z").is_ok());
    host::net::http::set_response(500, Vec::new());
    check!("caldav http error", caldav_sync("https://example.invalid/cal", "u", "p", "20260101T000000Z", "20270101T000000Z").is_err());

    // IMAP sync over scripted TLS.
    host::net::dns::set_result(Some([93, 184, 216, 34]));
    let header2 = "From: Penny\r\nSubject: Walk\r\nDate: Tue, 15 Dec 2026\r\n\r\n";
    let fetch2 = format!("* 1 FETCH (UID 104 FLAGS (\\Seen) RFC822.SIZE 123 BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{}}}\r\n{} )\r\nA003 OK done\r\n", header2.len(), header2);
    host::tls::queue_reads(vec![
        b"* OK IMAP ready\r\n".to_vec(),
        b"A001 OK LOGIN done\r\n".to_vec(),
        b"* OK [UIDVALIDITY 42] ok\r\n* OK [UIDNEXT 105] ok\r\nA002 OK SELECT done\r\n".to_vec(),
        fetch2.into_bytes(),
        b"A004 OK LOGOUT done\r\n".to_vec(),
    ]);
    let msg = imap_sync("mail.example.invalid", 993, "user", "pass", "INBOX", 50).expect("imap");
    check!("imap sync msg", msg.contains("1 headers local") && msg.contains("uidvalidity 42"));
    check!("imap index written", host::fs::boot_disk::is_file("/SYNC/MAIL.TXT"));
    let writes = String::from_utf8(host::tls::writes()).unwrap();
    check!("imap login quoted", writes.contains("A001 LOGIN \"user\" \"pass\""));
    check!("imap fetch uid range", writes.contains("UID FETCH 55:*"));
    host::net::dns::set_result(None);
    check!("imap dns failure", imap_sync("nope.invalid", 993, "u", "p", "INBOX", 10).is_err());
    handle_sync_command("status");

    let (pass, fail) = selftest();
    check!("in-source selftest all pass", fail == 0 && pass >= 40);
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
