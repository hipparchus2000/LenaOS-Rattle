// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
//   { echo 'pub mod bluetooth {'; sed -E -e '/^#!\[targets/d' -e '/^\s*(ensures|requires) \{/d' -e '/^\s*#\[(total|derive\(Drop\)|unconfined)\]/d' -e 's/, Drop\)/)/g' -e 's/ \+ Drop//g' -e 's/ \+ Unconditional//g' -e 's/self\.0\.lock\(\)/self.0.lock().unwrap()/g' -e 's/TICKS\.lock\(\)/TICKS.lock().unwrap()/g' -e '/^\/\//!/d' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-bluetooth && timeout 60 /tmp/diff-bluetooth
// Delete tests/lib.rs afterwards. Boundary method (Jeff):
// limit-1/limit/limit+1, seeded random, type extremes,
// halfway values.
#[path = "lib.rs"]
mod lib;
pub use lib::bluetooth;
use lib::bluetooth::host;
use lib::bluetooth::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {
    let a = parse_addr("11:22:33:44:55:66").unwrap();
    check!("addr wire order", a == [0x66, 0x55, 0x44, 0x33, 0x22, 0x11]);
    check!("addr fmt round-trip", fmt_addr(&a) == "11:22:33:44:55:66");
    check!("addr lowercase ok", parse_addr("aa:bb:cc:dd:ee:ff").is_some());
    check!("addr short refused", parse_addr("11:22:33").is_none());
    check!("addr junk refused", parse_addr("zz:22:33:44:55:66").is_none());
    check!("addr 1-digit refused", parse_addr("1:2:3:4:5:6").is_none());

    // HCI event parsing.
    check!("event not h4", parse_event(&[0x01, 0x0E, 0]).is_err());
    check!("event truncated", parse_event(&[0x04, 0x0E, 9, 1]).is_err());
    check!("command complete", parse_event(&[0x04, 0x0E, 4, 1, 0x03, 0x0C, 0]) ==
        Ok(BtEvent::CommandComplete { opcode: 0x0C03, status: 0, params: vec![] }));
    check!("command status", parse_event(&[0x04, 0x0F, 4, 0, 1, 0x01, 0x04]) ==
        Ok(BtEvent::CommandStatus { opcode: 0x0401, status: 0 }));
    check!("inquiry complete", parse_event(&[0x04, 0x01, 1, 0]) == Ok(BtEvent::InquiryComplete { status: 0 }));
    check!("unknown event other", parse_event(&[0x04, 0x99, 0]) == Ok(BtEvent::Other { code: 0x99 }));
    check!("short params err", parse_event(&[0x04, 0x03, 2, 0, 1]).is_err());
    let mut conn = vec![0x04, 0x03, 11, 0, 0x40, 0x20];
    conn.extend_from_slice(&a);
    conn.extend_from_slice(&[1, 0]);
    check!("connection complete handle masked", matches!(parse_event(&conn),
        Ok(BtEvent::ConnectionComplete { handle: 0x40, link_type: 1, .. })));
    let mut name = vec![0x04, 0x07, 0, 0];
    name.extend_from_slice(&a);
    name.extend_from_slice(b"Speaker\0junk");
    name[2] = (name.len() - 3) as u8;
    check!("remote name nul-terminated", matches!(parse_event(&name),
        Ok(BtEvent::RemoteName { name, .. }) if name == "Speaker"));
    // Inquiry results: two responses.
    let mut inq = vec![0x04, 0x02, 0, 2];
    for i in 0..2u8 {
        inq.extend_from_slice(&[i, 2, 3, 4, 5, 6, 1, 0, 0, 0x14, 0x04, 0x24, 0, 0]);
    }
    inq[2] = (inq.len() - 3) as u8;
    let results = parse_inquiry_results(&inq);
    check!("inquiry two results", results.len() == 2 && results[0].1 == 0x240414);
    check!("inquiry wrong code empty", parse_inquiry_results(&[0x04, 0x01, 1, 0]).is_empty());

    // H4 parser.
    let mut h4 = H4Parser::new();
    let pkt = host::hci_command(host::HCI_CMD_RESET, &[]);
    let mut got = h4.feed(&[0xFF, 0x00]);
    got.extend(h4.feed(&pkt[..2]));
    check!("h4 waits for full packet", got.is_empty());
    got.extend(h4.feed(&pkt[2..]));
    check!("h4 resync + split", got == vec![pkt.clone()]);
    let acl = host::l2cap_frame(0x40, 0x41, &[1, 2, 3]);
    check!("h4 acl packet", h4.feed(&acl) == vec![acl]);
    check!("h4 oversize dropped/resync", h4.feed(&[0x02, 0x40, 0x20, 0xFF, 0xFF]).is_empty());

    // L2CAP signalling.
    let sig = sig_encode(L2CAP_CONN_REQ, 7, &[0x19, 0x00, 0x40, 0x00]);
    check!("sig conn req round-trip", sig_parse(&sig) == Ok(Sig::ConnReq { id: 7, psm: PSM_AVDTP, scid: 0x40 }));
    check!("sig truncated", sig_parse(&[0x02, 1, 9, 0, 1]).is_err());
    let cfg = sig_encode(L2CAP_CONFIG_REQ, 3, &config_req_body(0x50, 672));
    check!("sig config mtu", sig_parse(&cfg) == Ok(Sig::ConfigReq { id: 3, dcid: 0x50, mtu: Some(672) }));
    check!("sig reject", matches!(sig_parse(&sig_encode(0x01, 2, &[0, 0])), Ok(Sig::CommandReject { .. })));
    check!("sig other", sig_parse(&sig_encode(0x77, 2, &[])) == Ok(Sig::Other { code: 0x77, id: 2 }));

    // SDP.
    let req = sdp_search_audio_sink(0x101);
    check!("sdp request shape", req[0] == 0x06 && req[1] == 0x01 && req[2] == 0x01);
    check!("sdp bad response", sdp_parse_response(&[0x06, 0, 1, 0, 0]).is_err());

    // SBC caps.
    let caps = SbcCaps::decode(&[0x3A, 0x17, 2, 53]).unwrap();
    check!("caps decode", caps.freq_mask == 0x3 && caps.channel_mask == 0xA && caps.max_bitpool == 53);
    check!("caps encode round-trip", SbcCaps::decode(&caps.encode()) == Some(caps));
    check!("caps short none", SbcCaps::decode(&[1, 2]).is_none());
    let cfg = caps.negotiate().unwrap();
    check!("negotiate 48k stereo bp49", cfg.sample_rate == 48000 && cfg.bitpool == 49 && cfg.channels == host::sbc::ChannelMode::Stereo);
    let mono = SbcCaps { freq_mask: 0x2, channel_mask: 0x8, block_mask: 0x1, subband_mask: 0x1, alloc_mask: 0x1, min_bitpool: 2, max_bitpool: 20 };
    let mcfg = mono.negotiate().unwrap();
    check!("negotiate 44.1 mono loudness clamp", mcfg.sample_rate == 44100 && mcfg.bitpool == 20 && mcfg.alloc == host::sbc::AllocMethod::Loudness);
    let none = SbcCaps { freq_mask: 0, ..mono };
    check!("negotiate no freq none", none.negotiate().is_none());
    let joint_only = SbcCaps { channel_mask: 0x1, ..caps };
    check!("negotiate joint-only none", joint_only.negotiate().is_none());
    check!("from_config round-trip", SbcCaps::from_config(&cfg).freq_mask == 0x1);

    // AVDTP / media / AVRCP.
    let msg = avdtp_encode(5, false, AVDTP_DISCOVER, &[]);
    check!("avdtp encode/parse", avdtp_parse(&msg).map(|m| (m.transaction, m.is_response, m.signal)) == Ok((5, false, AVDTP_DISCOVER)));
    check!("avdtp reject flag", avdtp_parse(&[0x53, AVDTP_OPEN]).map(|m| m.is_reject) == Ok(true));
    check!("avdtp discover parse", avdtp_parse_discover(&[0x04, 0x08, 0x08, 0x00]) == vec![(1, true, 0), (2, false, 0)]);
    let mut caps_body = vec![0x01, 0x00, 0x07, 0x06, 0x00, 0x00];
    caps_body.extend_from_slice(&caps.encode());
    check!("avdtp sbc caps parse", avdtp_parse_sbc_caps(&caps_body) == Some(caps));
    check!("avdtp set config body", avdtp_set_config_body(1, 1, &caps).len() == 12);
    let pkt = a2dp_media_packet(5, 1024, 0x4C454E41, &[0x9C, 0xF9], 1);
    check!("media packet header", pkt[0] == 0x80 && pkt[1] == 0x60 && pkt[12] == 1 && pkt[13] == 0x9C);
    let cmd = avrcp_passthrough(3, AVRCP_PLAY, true);
    let mut resp = cmd.clone();
    resp[0] |= 0x02; resp[3] = 0x09;
    check!("avrcp parse", matches!(avrcp_parse_response(&resp), Ok(r) if r.op == AVRCP_PLAY && r.pressed && r.ctype == 0x09));
    check!("avrcp release bit", avrcp_passthrough(3, AVRCP_PLAY, false)[6] == AVRCP_PLAY | 0x80);
    check!("avrcp junk refused", avrcp_parse_response(&[0u8; 8]).is_err());

    // Device describe / audio class.
    let dev = Device { addr: a, name: "Spk".into(), class: 0x240414, state: DeviceState::Discovered, handle: None, link_key: None, has_audio_sink: false };
    check!("device is audio", dev.is_audio() && dev.describe().contains("audio"));

    // Full fake-peer sequence.
    let mut peer = FakePeer::new();
    let mut stack = BtStack::new();
    check!("status before init", stack.status_line(false).contains("absent"));
    check!("fake init", stack.init(&mut peer).is_ok());
    check!("fake local addr", stack.local_addr.map(|x| fmt_addr(&x)).as_deref() == Some("06:05:04:03:02:01"));
    check!("fake scan", stack.scan(&mut peer) == Ok(1));
    check!("fake scan name", stack.devices[0].name == "Test Speaker");
    let addr = stack.devices[0].addr;
    check!("fake connect+pair", stack.connect(&mut peer, addr).is_ok() && stack.devices[0].link_key.is_some());
    check!("connect again returns handle", stack.connect(&mut peer, addr) == Ok(0x40));
    let sdp = stack.sdp_audio_sink(&mut peer, addr).expect("sdp");
    check!("fake sdp", sdp.has_audio_sink && sdp.has_avrcp_target && sdp.psms.contains(&PSM_AVDTP));
    let cfg = stack.avdtp_open_stream(&mut peer, addr).expect("avdtp");
    check!("fake stream open", cfg.sample_rate == 48000 && stack.streaming);
    let pcm = vec![100i16; 4800 * 2];
    let sent = stack.stream_pcm(&mut peer, addr, &pcm).expect("stream");
    check!("fake media sent", sent >= 30 && peer.media_packets > 0 && peer.media_sbc_sync_ok && peer.media_frames >= 30);
    check!("fake avrcp", stack.avrcp(&mut peer, addr, AVRCP_PAUSE).is_ok());
    check!("fake suspend", stack.suspend(&mut peer, addr).is_ok() && !stack.streaming);
    check!("fake disconnect", stack.disconnect(&mut peer, addr).is_ok());
    check!("disconnected state paired", stack.devices[0].handle.is_none() && stack.devices[0].state == DeviceState::Paired);

    // In-source selftest + service glue without controller.
    let (pass, fail) = selftest();
    check!("in-source selftest all pass", fail == 0 && pass >= 20);
    check!("action status no controller", action("status", None).contains("absent"));
    check!("action unknown", action("bogus", None).contains("unknown action"));
    let (present, _line, _devs) = snapshot();
    check!("snapshot absent", !present);

    // ---- round 35: boundary / parser-injection / gates ----
    check!("addr +sign/space refused", parse_addr("+1:22:33:44:55:66").is_none()
        && parse_addr("11:22:33:44:55:6 ").is_none());
    check!("addr extremes", parse_addr("00:00:00:00:00:00") == Some([0; 6])
        && parse_addr("FF:FF:FF:FF:FF:FF") == Some([0xFF; 6])
        && parse_addr("7F:80:7F:80:7F:80").is_some());
    // Seeded random round-trip + parser fuzz (no panics).
    let mut rng: u64 = 0x12345678;
    let mut next = move || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
    let mut rt_ok = true;
    for _ in 0..512 {
        let a: BdAddr = [(next() >> 32) as u8, (next() >> 32) as u8, (next() >> 32) as u8,
            (next() >> 32) as u8, (next() >> 32) as u8, (next() >> 32) as u8];
        if parse_addr(&fmt_addr(&a)) != Some(a) { rt_ok = false; }
    }
    check!("addr random roundtrip x512", rt_ok);
    let mut fuzz_ok = true;
    for _ in 0..4000 {
        let n = (next() % 80) as usize;
        let buf: Vec<u8> = (0..n).map(|_| (next() >> 32) as u8).collect();
        let _ = parse_event(&buf); let _ = parse_inquiry_results(&buf);
        let _ = sig_parse(&buf); let _ = sdp_parse_response(&buf);
        let _ = avdtp_parse(&buf); let _ = avdtp_parse_discover(&buf);
        let _ = avdtp_parse_sbc_caps(&buf); let _ = avrcp_parse_response(&buf);
    }
    check!("parsers random no-panic x4000", fuzz_ok);
    check!("event trailing refused", parse_event(&[0x04, 0x01, 1, 0, 0xFF]).is_err());
    check!("event fixed extra refused", parse_event(&[0x04, 0x01, 2, 0, 0]).is_err());
    check!("inquiry num mismatch refused", { let mut p = vec![0x04, 0x02, 15, 2];
        p.extend_from_slice(&[1; 14]); parse_event(&p).is_err() && parse_inquiry_results(&p).is_empty() });
    check!("extended inquiry class offset", {
        let mut p = vec![0x04, 0x2F, 0, 1]; p.extend_from_slice(&[6, 5, 4, 3, 2, 1]);
        p.extend_from_slice(&[1, 0, 0x14, 0x04, 0x24, 0x34, 0x12, 0xC0]);
        p.extend_from_slice(&[0u8; 240]); p[2] = (p.len() - 3) as u8;
        matches!(parse_event(&p), Ok(BtEvent::InquiryResult { class: 0x240414, clock_offset: 0x1234, .. }))
            && parse_inquiry_results(&p).len() == 1 });
    check!("remote name control sanitised", {
        let mut p = vec![0x04, 0x07, 0, 0]; p.extend_from_slice(&[1; 6]);
        p.extend_from_slice(b"Evil\n\x1b[31mName\0"); p[2] = (p.len() - 3) as u8;
        matches!(parse_event(&p), Ok(BtEvent::RemoteName { name, .. })
            if !name.contains('\n') && !name.contains('\x1b')) });
    check!("h4 many packets one feed", { let mut h = H4Parser::new();
        h.feed(&vec![0x04, 0x01, 1, 0].repeat(3000)).len() == 3000 });
    check!("sig trailing refused", { let mut v = sig_encode(L2CAP_CONN_REQ, 7, &[0x19, 0, 0x40, 0]);
        v.push(0); sig_parse(&v).is_err() });
    check!("sig reserved cid/even psm refused",
        sig_parse(&sig_encode(L2CAP_CONN_REQ, 1, &[0x19, 0, 2, 0])).is_err()
        && sig_parse(&sig_encode(L2CAP_CONN_REQ, 1, &[0x18, 0, 0x40, 0])).is_err());
    check!("sig config mtu0/dup/malformed refused",
        sig_parse(&sig_encode(L2CAP_CONFIG_REQ, 3, &config_req_body(0x50, 0))).is_err()
        && { let mut b = config_req_body(0x50, 672); b.extend_from_slice(&[1, 2, 0x40, 0]);
             sig_parse(&sig_encode(L2CAP_CONFIG_REQ, 3, &b)).is_err() }
        && { let mut b = config_req_body(0x50, 672); b.extend_from_slice(&[2, 9, 1]);
             sig_parse(&sig_encode(L2CAP_CONFIG_REQ, 3, &b)).is_err() });
    check!("sig encode oversize clean", { let v = sig_encode(2, 1, &vec![0u8; 70000]);
        v.len() == 4 + 65535 && u16::from_le_bytes([v[2], v[3]]) == 65535 });
    // SDP: UUID outside the class list must not count.
    fn seq_e(i: &[u8]) -> Vec<u8> { let mut v = vec![0x35, i.len() as u8]; v.extend_from_slice(i); v }
    fn uuid_e(u: u16) -> Vec<u8> { let mut v = vec![0x19]; v.extend_from_slice(&u.to_be_bytes()); v }
    fn u16_e(u: u16) -> Vec<u8> { let mut v = vec![0x09]; v.extend_from_slice(&u.to_be_bytes()); v }
    fn sdp_resp(attrs: &[u8], cont: u8) -> Vec<u8> {
        let list = seq_e(attrs);
        let mut resp = vec![0x07, 0x01, 0x00];
        let mut params = Vec::new();
        params.extend_from_slice(&(list.len() as u16).to_be_bytes());
        params.extend_from_slice(&list); params.push(cont);
        resp.extend_from_slice(&(params.len() as u16).to_be_bytes());
        resp.extend_from_slice(&params); resp
    }
    check!("sdp uuid outside class list ignored", {
        let mut attrs = u16_e(0x9999); attrs.extend_from_slice(&seq_e(&uuid_e(UUID_AUDIO_SINK)));
        matches!(sdp_parse_response(&sdp_resp(&attrs, 0)), Ok(i) if !i.has_audio_sink) });
    check!("sdp continuation/trailing refused", {
        let mut attrs = u16_e(1); attrs.extend_from_slice(&seq_e(&uuid_e(UUID_AUDIO_SINK)));
        sdp_parse_response(&sdp_resp(&attrs, 1)).is_err()
            && sdp_parse_response(&[sdp_resp(&attrs, 0), vec![0]].concat()).is_err() });
    // SDP attribute-pair loop boundaries (attempt 3):
    // empty list parses, id without value refused.
    check!("sdp empty attrs parse", matches!(sdp_parse_response(&sdp_resp(&[], 0)),
        Ok(i) if !i.has_audio_sink && i.psms.is_empty()));
    check!("sdp attr id without value refused",
        sdp_parse_response(&sdp_resp(&u16_e(1), 0)).is_err());
    check!("negotiate min>max none", SbcCaps { min_bitpool: 60, max_bitpool: 53, ..caps }.negotiate().is_none());
    check!("negotiate range outside ours none",
        SbcCaps { min_bitpool: 54, max_bitpool: 60, ..caps }.negotiate().is_none()
        && SbcCaps { min_bitpool: 0, max_bitpool: 1, ..caps }.negotiate().is_none());
    check!("negotiate clamp boundaries",
        SbcCaps { min_bitpool: 50, max_bitpool: 53, ..caps }.negotiate().unwrap().bitpool == 50
        && SbcCaps { min_bitpool: 2, max_bitpool: 48, ..caps }.negotiate().unwrap().bitpool == 48);
    check!("avdtp general reject/fragmented",
        avdtp_parse(&[0x51, AVDTP_DISCOVER, 0x31]).map(|m| m.is_reject) == Ok(true)
        && avdtp_parse(&[0x54, AVDTP_DISCOVER]).is_err()
        && avdtp_parse(&[0x50, 0]).is_err());
    check!("discover invalid seid filtered",
        avdtp_parse_discover(&[0x00, 0x08, 0x04, 0x08, 0xFC, 0x08]) == vec![(1, true, 0)]);
    check!("avrcp command not response",
        avrcp_parse_response(&avrcp_passthrough(3, AVRCP_PLAY, true)).is_err());
    // Pairing gates with the fake peer as command recorder:
    // unsolicited requests must not be auto-confirmed.
    check!("pin/confirm/incoming unknown declined", {
        let mut st = BtStack::new(); let mut peer = FakePeer::new();
        st.handle_event(&mut peer, BtEvent::PinCodeRequest { addr: [9; 6] });
        st.handle_event(&mut peer, BtEvent::UserConfirmationRequest { addr: [9; 6], value: 1 });
        st.handle_event(&mut peer, BtEvent::ConnectionRequest { addr: [9; 6], class: 0, link_type: 1 });
        st.handle_event(&mut peer, BtEvent::LinkKeyNotification { addr: [9; 6], key: [1; 16], key_type: 4 });
        st.devices.is_empty() });
    check!("devices bounded flood", {
        let mut st = BtStack::new(); let mut peer = FakePeer::new();
        for i in 0..5000u32 {
            st.handle_event(&mut peer, BtEvent::InquiryResult {
                addr: [(i & 0xFF) as u8, (i >> 8) as u8, 1, 2, 3, 4], class: 0, clock_offset: 0 });
        }
        st.devices.len() <= 64 });
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
