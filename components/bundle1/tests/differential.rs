// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Round 36: pinned findings fixed both sides (wake-arm flag,
// strict host_is_local, XML-escaped query body, all-field
// index escaping, IMAP literal-spoof/truncation/greeting/
// tagged-line/EXISTS fetch, MapPack grid/dup/offset/UTF-8,
// UVC poison/queue/header-length, power bits 1/3 and
// implausible temperature, NVRAM duplicate/invalid MAC,
// backup passphrase characters/KDF floor/exact length).
// Sequential main: global privacy state + host disk shared.
// Strip recipe updated round 36 (targets/unconfined/Drop and
// the host spin-Mutex lock unwrap; the old recipe no longer
// compiled at all):
//   { echo 'pub mod bundle1 {'; sed -E -e '/^#!\[targets/d' -e '/^\s*(ensures|requires) \{/d' -e '/^\s*#\[(total|derive\(Drop\)|unconfined)\]/d' -e 's/, Drop\)/)/g' -e 's/\(Drop, /(/g' -e 's/self\.0\.lock\(\)/self.0.lock().unwrap()/g' -e '/^\/\//!/d' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-bundle1 && timeout 60 /tmp/diff-bundle1
// Delete tests/lib.rs afterwards. Boundary method (Jeff):
// limit-1/limit/limit+1, seeded random, type extremes.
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
    check!("wake_armed flag set by setter", wake_armed());
    check!("background allowed after arm", capture_allowed(false).is_ok());
    check!("report says wake armed", privacy_report().contains("wake-word armed"));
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
    check!("nvram later bad mac refused", validate_nvram(b"macaddr=00:11:22:33:44:55\nmacaddr=zz\n").is_err());
    check!("nvram duplicate key refused", validate_nvram(b"macaddr=00:11:22:33:44:55\nboardtype=1\nboardtype=2\n").is_err());
    check!("nvram multicast mac refused", validate_nvram(b"macaddr=01:11:22:33:44:55\n").is_err());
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
    check!("query body xml injection escaped", !caldav_query_body("x\"/><evil", "y").contains("<evil") && caldav_query_body("x\"/><evil", "y").contains("&quot;"));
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
    check!("cal index pipe in uid round-trips", cal_index_parse(&cal_index_serialise(&[pipe.clone()]))[0].uid == "a|b");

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
    check!("power freq-capped alone warm", power_advice(Some(45_000), 0x2).state == ThermalState::Warm);
    check!("power soft-temp alone hot", power_advice(Some(45_000), 0x8).state == ThermalState::Hot);
    check!("power implausible temp unknown", power_advice(Some(-100_000), 0).state == ThermalState::Unknown && power_advice(Some(i32::MAX), 0).state == ThermalState::Unknown);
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
    // Round 36: 127.0.0.1.evil is not local; plain-HTTP
    // Basic auth to it is refused.
    host::net::http::set_response(207, xml.as_bytes().to_vec());
    check!("caldav local-host parse flaw fixed",
        caldav_sync("http://127.0.0.1.evil.invalid/cal", "user", "pass", "20260101T000000Z", "20270101T000000Z").is_err());
    host::net::http::set_response(207, xml.as_bytes().to_vec());
    check!("caldav loopback plain http allowed",
        caldav_sync("http://127.0.0.1/cal", "user", "pass", "20260101T000000Z", "20270101T000000Z").is_ok());
    host::net::http::set_response(500, Vec::new());
    check!("caldav http error", caldav_sync("https://example.invalid/cal", "u", "p", "20260101T000000Z", "20270101T000000Z").is_err());

    // IMAP sync over scripted TLS.
    host::net::dns::set_result(Some([93, 184, 216, 34]));
    let header2 = "From: Penny\r\nSubject: Walk\r\nDate: Tue, 15 Dec 2026\r\n\r\n";
    let fetch2 = format!("* 1 FETCH (UID 104 FLAGS (\\Seen) RFC822.SIZE 123 BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{}}}\r\n{} )\r\nA003 OK done\r\n", header2.len(), header2);
    host::tls::queue_reads(vec![
        b"* OK IMAP ready\r\n".to_vec(),
        b"A001 OK LOGIN done\r\n".to_vec(),
        b"* 7 EXISTS\r\n* OK [UIDVALIDITY 42] ok\r\n* OK [UIDNEXT 105] ok\r\nA002 OK SELECT done\r\n".to_vec(),
        fetch2.into_bytes(),
        b"A004 OK LOGOUT done\r\n".to_vec(),
    ]);
    let msg = imap_sync("mail.example.invalid", 993, "user", "pass", "INBOX", 50).expect("imap");
    check!("imap sync msg", msg.contains("1 headers local") && msg.contains("uidvalidity 42"));
    check!("imap index written", host::fs::boot_disk::is_file("/SYNC/MAIL.TXT"));
    let writes = String::from_utf8(host::tls::writes()).unwrap();
    check!("imap login quoted", writes.contains("A001 LOGIN \"user\" \"pass\""));
    check!("imap fetch seq range most recent", writes.contains("FETCH 1:7") && !writes.contains("UID FETCH"));
    host::net::dns::set_result(None);
    check!("imap dns failure", imap_sync("nope.invalid", 993, "u", "p", "INBOX", 10).is_err());
    handle_sync_command("status");

    // ---- Round 36 expanded: Jeff boundary method ----
    // limit-1/limit/limit+1, seeded random, type extremes.
    // Helpers at extremes.
    check!("hex empty", hex(&[]).is_empty());
    check!("hex all bytes len", hex(&(0u8..=255).collect::<Vec<_>>()).len() == 512);
    check!("base64 empty", base64_encode(&[]).is_empty());
    check!("base64 len boundaries", base64_encode(&[1]).len() == 4 && base64_encode(&[1,2]).len() == 4
        && base64_encode(&[1,2,3]).len() == 4 && base64_encode(&[1,2,3,4]).len() == 8);
    check!("xml entity nul dropped", xml_unescape("a&#0;b&#x1f;c") == "abc");
    check!("xml entity tab kept", xml_unescape("a&#9;b") == "a\tb");
    check!("wifi assessment 8 lines", wifi_assessment().len() == 8);
    check!("chip extremes", wifi_chip_from_id(0) == WifiChip::Unknown(0)
        && wifi_chip_from_id(u32::MAX) == WifiChip::Unknown(u32::MAX));
    check!("mac extremes refused", parse_mac("00:00:00:00:00:00").is_none()
        && parse_mac("ff:ff:ff:ff:ff:ff").is_none()
        && parse_mac("02:00:00:00:00:01") == Some([2,0,0,0,0,1]));
    check!("nvram empty/huge", validate_nvram(&[]).is_err() && validate_nvram(&vec![b'a'; 64*1024+1]).is_err());
    check!("firmware size boundaries", validate_firmware(&vec![0x5Au8; 64*1024-1], None).is_err()
        && validate_firmware(&vec![0x5Au8; 64*1024], None).is_ok());
    // Power boundaries 69.999/70/79.999/80/84.999/85, bits latched only.
    check!("power temp boundaries",
        power_advice(Some(69_999),0).state == ThermalState::Normal
        && power_advice(Some(70_000),0).state == ThermalState::Warm
        && power_advice(Some(79_999),0).state == ThermalState::Warm
        && power_advice(Some(80_000),0).state == ThermalState::Hot
        && power_advice(Some(84_999),0).state == ThermalState::Hot
        && power_advice(Some(85_000),0).state == ThermalState::Critical
        && power_advice(Some(-40_000),0).state == ThermalState::Normal
        && power_advice(Some(-40_001),0).state == ThermalState::Unknown
        && power_advice(Some(150_000),0).state == ThermalState::Critical
        && power_advice(Some(150_001),0).state == ThermalState::Unknown);
    check!("power latched bits alone normal", power_advice(Some(45_000), 0xF0000).state == ThermalState::Normal);
    check!("power bits beat no sensor", power_advice(None, 0x8).state == ThermalState::Hot
        && power_advice(None, 0x2).state == ThermalState::Warm
        && power_advice(None, u32::MAX).state == ThermalState::Critical);
    check!("throttled extremes", throttled_report(u32::MAX).contains("occurred") && throttled_report(0xF0000).contains("occurred"));
    check!("idle extremes", idle_report(u64::MAX, u64::MAX).contains("uptime"));
    // Tiles at extremes / NaN.
    check!("tile nan/inf finite tile", tile_for(f32::NAN, f32::INFINITY, 12) == tile_for(0.0, 0.0, 12));
    check!("tile corners z19", tile_for(85.05112878, 179.99999, 19).0 == (1<<19)-1
        && tile_for(-85.05112878, -180.0, 19) == (0, (1<<19)-1));
    check!("nw corner clamps", tile_nw_corner(u32::MAX, u32::MAX, 0) == tile_nw_corner(0, 0, 0));
    check!("png zero dims refused", png_dimensions(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\0\0\0\0\x10").is_none());
    // Index escaping: every field, CR/LF/pipe/backslash.
    {
        let mut e = local[0].clone();
        e.uid = "u|1\n2\r3\\4".into(); e.etag = "e|t".into(); e.href = "/h|1\n".into();
        e.summary = "s|\\n\r\n".into(); e.dtstart = "2026|01".into();
        let r = cal_index_parse(&cal_index_serialise(&[e.clone()]));
        check!("cal index all-field round-trip", r.len() == 1 && r[0] == e);
        let m = MailHeader { uid: 9, flags: "\\Seen|\\Flagged".into(), size: u32::MAX,
            from: "a|b\r\nc".into(), subject: "x\ny|z\\".into(), date: "d|1".into() };
        let (v, r) = mail_index_parse(&mail_index_serialise(u32::MAX, &[m.clone()]));
        check!("mail index all-field round-trip", v == u32::MAX && r == vec![m]);
        check!("mail index uid0 skipped", mail_index_parse("0|f|1|d|a|s\n").1.is_empty());
        check!("cal index empty uid skipped", cal_index_parse("|a|b|0|e|h|s\n").is_empty());
    }
    // IMAP literal spoofing + truncation + first-header-wins.
    {
        let hdr = "Subject: UID 999 FLAGS (\\Deleted) RFC822.SIZE 1\r\nFrom: real@example.invalid\r\nFrom: spoof@example.invalid\r\n\r\n";
        let f = format!("* 1 FETCH (UID 42 FLAGS (\\Seen) RFC822.SIZE 777 BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{}}}\r\n{} )\r\nA003 OK done\r\n", hdr.len(), hdr);
        let m = parse_imap_fetch(f.as_bytes());
        check!("imap literal cannot spoof fields", m.len() == 1 && m[0].uid == 42 && m[0].size == 777
            && m[0].flags == "\\Seen" && m[0].from == "real@example.invalid");
        let trunc = format!("* 1 FETCH (UID 42 BODY[] {{{}}}\r\nshort", hdr.len() + 100);
        check!("imap truncated literal no partial", parse_imap_fetch(trunc.as_bytes()).is_empty());
        check!("imap empty/garbage", parse_imap_fetch(&[]).is_empty() && parse_imap_fetch(b"FETCH (UID 0)").is_empty());
        check!("imap quote controls refused", imap_quote("a\x01b").is_none() && imap_quote("").as_deref() == Some("\"\""));
    }
    // MapPack validation: out-of-grid, duplicate, offset into index, bad UTF-8.
    {
        let png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\x01\0\0\0\x01\0".to_vec();
        let mk = |entries: &[(u8,u32,u32)], attr: &[u8], offset_delta: i64| -> Vec<u8> {
            let mut pack = Vec::new();
            pack.extend_from_slice(b"LENAMAP1");
            pack.extend_from_slice(&(attr.len() as u16).to_le_bytes());
            pack.extend_from_slice(attr);
            pack.extend_from_slice(&(entries.len() as u32).to_le_bytes());
            let index_end = 8 + 2 + attr.len() + 4 + entries.len()*53;
            for (z,x,y) in entries {
                pack.push(*z);
                pack.extend_from_slice(&x.to_le_bytes());
                pack.extend_from_slice(&y.to_le_bytes());
                pack.extend_from_slice(&((index_end as i64 + offset_delta) as u64).to_le_bytes());
                pack.extend_from_slice(&(png.len() as u32).to_le_bytes());
                pack.extend_from_slice(&host::crypto::sha256::hash(&png));
            }
            pack.extend_from_slice(&png);
            pack
        };
        check!("pack in-grid ok", map_pack_parse(mk(&[(0,0,0)], b"credit", 0)).is_ok());
        check!("pack out-of-grid refused", map_pack_parse(mk(&[(0,1,0)], b"credit", 0)).is_err()
            && map_pack_parse(mk(&[(12,4096,0)], b"credit", 0)).is_err()
            && map_pack_parse(mk(&[(12,4095,4095)], b"credit", 0)).is_ok());
        check!("pack duplicate refused", map_pack_parse(mk(&[(1,0,0),(1,0,0)], b"credit", 0)).is_err());
        check!("pack offset into index refused", map_pack_parse(mk(&[(0,0,0)], b"credit", -10)).is_err());
        check!("pack bad utf8 attribution refused", map_pack_parse(mk(&[(0,0,0)], &[0xFF,0xFE], 0)).is_err());
        check!("pack empty refused", map_pack_parse(mk(&[], b"credit", 0)).is_err());
    }
    // UVC: poison discards rest, two frames one feed queued, PTS header length.
    {
        let mut a = UvcAssembler::new(1024);
        // Oversize first payload, then a valid-looking tail: whole frame dropped.
        let big = { let mut v = vec![2u8, 0x80]; v.extend_from_slice(&[0xFF,0xD8]); v.resize(2000, 1); v };
        check!("uvc oversize no frame", a.feed(&big).is_none());
        check!("uvc poisoned tail discarded", a.feed(&[2, 0x82, 0xFF, 0xD9]).is_none() && a.frames_dropped == 1);
        check!("uvc recovers next frame", a.feed(&[2, 0x83, 0xFF, 0xD8, 0xFF, 0xD9]).is_some());
        // FID toggle + EOF in one feed completes two frames; second is queued.
        let mut b = UvcAssembler::new(1024);
        check!("uvc first frame waits", b.feed(&[2, 0x80, 0xFF, 0xD8, 1, 0xFF, 0xD9]).is_none());
        let f1 = b.feed(&[2, 0x83, 0xFF, 0xD8, 2, 0xFF, 0xD9]);
        check!("uvc toggle+eof first returned", f1.map(|f| f[2]) == Some(1));
        check!("uvc second frame queued not lost", b.take_ready().map(|f| f[2]) == Some(2) && b.frames_done == 2);
        // PTS flag with a 2-byte header poisons.
        let mut c = UvcAssembler::new(1024);
        check!("uvc short pts header poisoned", c.feed(&[2, 0x84, 0xFF, 0xD8, 0xFF, 0xD9]).is_none()
            && c.feed(&[2, 0x82, 0xFF, 0xD9]).is_none() && c.frames_dropped == 1);
        check!("uvc empty feed drains/none", c.feed(&[]).is_none());
    }
    // Backup boundaries: passphrase characters, exact length, KDF floor.
    check!("backup 7-char multibyte refused", backup_create("ééééééé", &files).is_err());
    check!("backup 8-char multibyte ok", backup_create("éééééééé", &files[..1]).is_ok());
    {
        let mut low = blob.clone();
        low[24..28].copy_from_slice(&1u32.to_le_bytes());
        check!("backup low iterations refused", backup_open("correct horse battery", &low).is_err());
        let mut padded = blob.clone(); padded.push(0);
        check!("backup padded refused pre-kdf", backup_open("correct horse battery", &padded).is_err());
        check!("backup empty/garbage refused", backup_open("correct horse battery", &[]).is_err()
            && backup_open("correct horse battery", &[0xFF; 200]).is_err());
    }
    // Seeded random round-trips (xorshift, fixed seed): index
    // escaping, base64 length, hex length, merge idempotence.
    {
        let mut s: u64 = 0x243F6A8885A308D3;
        let mut rnd = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
        let alphabet: Vec<char> = "ab|\\\n\r é09".chars().collect();
        let mut ok = true;
        for _ in 0..200 {
            let mkstr = |rnd: &mut dyn FnMut() -> u64| -> String {
                let n = (rnd() % 24) as usize;
                (0..n).map(|_| alphabet[(rnd() as usize) % alphabet.len()]).collect()
            };
            let e = CalEvent { uid: format!("u{}", mkstr(&mut rnd)), summary: mkstr(&mut rnd),
                dtstart: mkstr(&mut rnd), dtend: mkstr(&mut rnd), sequence: rnd() as u32,
                etag: mkstr(&mut rnd), href: mkstr(&mut rnd), deleted: false };
            if cal_index_parse(&cal_index_serialise(&[e.clone()])) != vec![e] { ok = false; break; }
            let m = MailHeader { uid: (rnd() % 100000 + 1) as u32, flags: mkstr(&mut rnd),
                size: rnd() as u32, from: mkstr(&mut rnd), subject: mkstr(&mut rnd), date: mkstr(&mut rnd) };
            if mail_index_parse(&mail_index_serialise(7, &[m.clone()])).1 != vec![m] { ok = false; break; }
            let data: Vec<u8> = (0..(rnd() % 65) as usize).map(|_| rnd() as u8).collect();
            if base64_encode(&data).len() != 4 * ((data.len() + 2) / 3) { ok = false; break; }
            if hex(&data).len() != data.len() * 2 { ok = false; break; }
            // Parsers must never panic on random bytes.
            let _ = parse_imap_fetch(&data);
            let _ = parse_uvc_descriptors(&data);
            let _ = map_pack_parse(data.clone());
            let _ = validate_nvram(&data);
            let _ = parse_icalendar(&String::from_utf8_lossy(&data), "/h", "e");
            let _ = parse_caldav_multistatus(&String::from_utf8_lossy(&data));
            let _ = backup_open("correct horse battery", &data);
        }
        check!("seeded random round-trips + parser no-panic x200", ok);
    }
    // IMAP split greeting + literal containing fake tagged OK.
    {
        host::net::dns::set_result(Some([93, 184, 216, 34]));
        let hdr = "Subject: hi\r\n\r\nA003 OK fake\r\n";
        let fetch3 = format!("* 1 FETCH (UID 55 FLAGS (\\Seen) RFC822.SIZE 9 BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{}}}\r\n{} )\r\nA003 OK done\r\n", hdr.len(), hdr);
        host::tls::queue_reads(vec![
            b"* O".to_vec(),
            b"K IMAP ready\r\n".to_vec(),
            b"A001 OK LOGIN done\r\n".to_vec(),
            b"* 3 EXISTS\r\n* OK [UIDVALIDITY 43] ok\r\nA002 OK SELECT done\r\n".to_vec(),
            fetch3.into_bytes(),
            b"A004 OK LOGOUT done\r\n".to_vec(),
        ]);
        let msg = imap_sync("mail.example.invalid", 993, "user", "pass", "INBOX", 2);
        check!("imap split greeting + fake tagged ok in literal", msg.map(|m| m.contains("uidvalidity 43")).unwrap_or(false));
        let writes = String::from_utf8(host::tls::writes()).unwrap();
        check!("imap fetch last 2 by seq", writes.contains("FETCH 2:3"));
    }

    let (pass, fail) = selftest();
    check!("in-source selftest all pass", fail == 0 && pass >= 40);
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
