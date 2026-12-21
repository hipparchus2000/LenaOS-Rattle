// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_dhcp {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/#\[derive\(Drop\)\]//g; s/\.lock\(\)/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-net-dhcp && timeout 60 /tmp/diff-net-dhcp
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::net_dhcp;
use lib::net_dhcp::host;
use lib::net_dhcp::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::net::{Ipv4Address, MacAddress};
const XID: u32 = 0xAABBCCDD;
fn reply(msg_type: u8, yiaddr: [u8;4], opts: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let mut p = vec![0u8; 300];
    p[0] = 2; p[1] = 1; p[2] = 6;
    p[4..8].copy_from_slice(&XID.to_be_bytes());
    p[16..20].copy_from_slice(&yiaddr);
    p[28..34].copy_from_slice(&[0x52,0x54,0,0x12,0x34,0x56]);
    p[236..240].copy_from_slice(&[0x63,0x82,0x53,0x63]);
    let mut pos = 240;
    p[pos] = 53; p[pos+1] = 1; p[pos+2] = msg_type; pos += 3;
    for (code, val) in opts {
        p[pos] = *code; p[pos+1] = val.len() as u8;
        p[pos+2..pos+2+val.len()].copy_from_slice(val);
        pos += 2 + val.len();
    }
    p[pos] = 255;
    p.truncate(pos + 1);
    p
}
fn offer() -> Vec<u8> {
    reply(2, [192,168,1,50], &[
        (1, vec![255,255,255,0]), (3, vec![192,168,1,1]),
        (6, vec![8,8,8,8, 8,8,4,4]), (54, vec![192,168,1,1]),
    ])
}
fn ack(lease: u32) -> Vec<u8> {
    reply(5, [192,168,1,50], &[
        (1, vec![255,255,255,0]), (3, vec![192,168,1,1]),
        (6, vec![8,8,8,8, 8,8,4,4]), (54, vec![192,168,1,1]),
        (51, lease.to_be_bytes().to_vec()),
    ])
}
fn raw(opts: &[u8]) -> Vec<u8> {
    let mut p = reply(0, [192,168,1,50], &[]);
    p.truncate(240);
    p.extend_from_slice(opts);
    p
}
fn main() {
    host::net::reset(); host::net::udp::reset(); host::drivers::timer::reset(); host::crypto_rng::reset();
    check!("not bound initially", !is_bound());
    check!("client port 68", DHCP_CLIENT_PORT.as_u16() == 68);
    process_dhcp_packet(&offer());
    check!("idle ignores offer", host::net::sent().is_empty());
    process_dhcp_packet(&[0u8; 100]);
    check!("short ignored", host::net::sent().is_empty());
    // No interface: DISCOVER cannot be sent, start fails.
    host::crypto_rng::script(&[XID as u64]);
    check!("start no iface fails", !start_dhcp());
    check!("still not bound", !is_bound());
    // Full exchange via poll injection.
    host::net::set_interface(Some(0));
    host::net::set_mac(Some(MacAddress::new([0x52,0x54,0,0x12,0x34,0x56])));
    host::crypto_rng::script(&[XID as u64]);
    host::net::queue_inject(offer());
    host::net::queue_inject(ack(3600));
    check!("start binds", start_dhcp());
    check!("bound", is_bound());
    let sent = host::net::sent();
    check!("discover+request sent", sent.len() == 2);
    let disc = &sent[0].1;
    check!("discover eth broadcast", &disc[0..6] == &[0xFF;6]);
    check!("discover ip broadcast", &disc[30..34] == &[255,255,255,255]);
    check!("discover udp 68->67", &disc[34..38] == &[0,68,0,67]);
    check!("discover xid", &disc[42+4..42+8] == &XID.to_be_bytes());
    check!("discover magic", &disc[42+236..42+240] == &[0x63,0x82,0x53,0x63]);
    check!("discover msg type", &disc[42+240..42+243] == &[53,1,1]);
    let req = &sent[1].1;
    check!("request msg type", &req[42+240..42+243] == &[53,1,3]);
    check!("request requested ip opt", req.windows(6).any(|w| w == [50,4,192,168,1,50]));
    check!("request server id opt", req.windows(6).any(|w| w == [54,4,192,168,1,1]));
    let cfg = host::net::get_config();
    check!("config ip applied", cfg.ip == Ipv4Address::from_octets(192,168,1,50));
    check!("config gateway", cfg.gateway == Ipv4Address::from_octets(192,168,1,1));
    check!("config dns+dns2", cfg.dns == Ipv4Address::from_octets(8,8,8,8) && cfg.dns2 == Ipv4Address::from_octets(8,8,4,4));
    check!("config netmask", cfg.netmask == Ipv4Address::from_octets(255,255,255,0));
    // Tick before T1: nothing. At T1 (lease/2): renew REQUEST.
    let t0 = host::drivers::timer::elapsed_ms();
    tick();
    check!("tick before t1 noop", host::net::sent().len() == 2);
    host::drivers::timer::advance(1_800_000);
    tick();
    check!("tick t1 renews", host::net::sent().len() == 3);
    check!("renewing not bound", !is_bound());
    // ACK the renewal directly.
    process_dhcp_packet(&ack(3600));
    check!("bound again after renew ack", is_bound());
    // Lease expiry: tick restarts discovery.
    host::drivers::timer::advance(3_600_001);
    host::crypto_rng::script(&[XID as u64]);
    let before = host::net::sent().len();
    tick();
    check!("expiry sends discover", host::net::sent().len() == before + 1);
    check!("expiry unbound", !is_bound());
    // Wrong xid / wrong mac / bad cookie offers ignored in Selecting.
    let mut bad = offer(); bad[4] ^= 0xFF;
    process_dhcp_packet(&bad);
    let mut bad = offer(); bad[28] ^= 0xFF;
    process_dhcp_packet(&bad);
    let mut bad = offer(); bad[236] = 0;
    process_dhcp_packet(&bad);
    let mut bad = offer(); bad[16..20].copy_from_slice(&[0,0,0,0]);
    process_dhcp_packet(&bad);
    check!("invalid offers ignored", host::net::sent().len() == before + 1);
    // Valid offer -> REQUEST; then NAK -> back to Selecting + DISCOVER.
    process_dhcp_packet(&offer());
    check!("offer triggers request", host::net::sent().len() == before + 2);
    host::crypto_rng::script(&[XID as u64]);
    process_dhcp_packet(&reply(6, [192,168,1,50], &[(54, vec![192,168,1,1])]));
    check!("nak restarts discovery", host::net::sent().len() == before + 3);
    check!("nak not bound", !is_bound());
    let _ = t0;
    // ---- Round 26: Jeff boundary + seeded-random + type
    // boundaries. State here: Selecting, xid = XID.
    let mut n = host::net::sent().len();
    // Regression (reproduced first): zero-length message-type
    // option panicked at buffer end, and smuggled the next
    // byte as the type (53,0,2 was accepted as an OFFER).
    process_dhcp_packet(&raw(&[53, 0]));
    check!("zerolen msgtype at end ignored", host::net::sent().len() == n);
    process_dhcp_packet(&raw(&[53, 0, 2, 255]));
    check!("zerolen msgtype smuggle ignored", host::net::sent().len() == n);
    // Message types other than OFFER ignored while Selecting
    // (type boundaries 0/1/3/5/6/7/255 around OFFER=2).
    for t in [0u8, 1, 3, 5, 6, 7, 255] {
        process_dhcp_packet(&reply(t, [192,168,1,50], &[(54, vec![192,168,1,1])]));
        check!("non-offer type ignored selecting", host::net::sent().len() == n);
    }
    // Packet-length boundaries around the 240-byte header and
    // the 3-byte message-type option (239/240/241/242/243).
    for cut in [239usize, 240, 241, 242] {
        process_dhcp_packet(&offer()[..cut]);
        check!("truncated offer ignored", host::net::sent().len() == n);
    }
    process_dhcp_packet(&offer()[..243]);
    n += 1;
    check!("offer at 243 accepted", host::net::sent().len() == n);
    // Requesting: zero-length ACK smuggle / end, non-ACK types
    // (excluding NAK=6, which restarts discovery, tested above).
    process_dhcp_packet(&raw(&[53, 0]));
    check!("zerolen ack at end ignored", !is_bound() && host::net::sent().len() == n);
    process_dhcp_packet(&raw(&[53, 0, 5, 255]));
    check!("zerolen ack smuggle ignored", !is_bound() && host::net::sent().len() == n);
    for t in [0u8, 1, 2, 3, 4, 7, 255] {
        process_dhcp_packet(&reply(t, [192,168,1,50], &[]));
        check!("non-ack type ignored requesting", !is_bound() && host::net::sent().len() == n);
    }
    // Lease boundaries: 1s lease, renew at T1=500ms exactly.
    host::drivers::timer::set_now(0);
    process_dhcp_packet(&ack(1));
    check!("lease 1 binds", is_bound());
    host::drivers::timer::advance(499);
    tick();
    check!("tick at T1-1 noop", host::net::sent().len() == n);
    host::drivers::timer::advance(1);
    tick();
    n += 1;
    check!("tick at T1 renews", host::net::sent().len() == n && !is_bound());
    // Lease 0 ACK binds but does not move the old lease end
    // (T=1000ms), so expiry still fires there (pinned).
    process_dhcp_packet(&ack(0));
    check!("lease 0 binds", is_bound());
    host::drivers::timer::advance(501);
    host::crypto_rng::script(&[XID as u64]);
    tick();
    n += 1;
    check!("old lease end still expires", host::net::sent().len() == n && !is_bound());
    // Seeded-random option fuzz while Selecting: aligned
    // options, message type never OFFER (53 len 0 or first
    // byte != 2), random truncation. No panic, no REQUEST.
    let mut seed: u64 = 0x9E3779B97F4A7C15;
    let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
    for _ in 0..40 {
        let mut opts: Vec<u8> = Vec::new();
        for _ in 0..(rnd() % 6) {
            let code = [0u8, 1, 3, 6, 51, 53, 54, 55, 61, 99][(rnd() % 10) as usize];
            if code == 0 { opts.push(0); continue; }
            let len = (rnd() % 9) as u8;
            opts.push(code); opts.push(len);
            for j in 0..len {
                let mut b = rnd() as u8;
                if code == 53 && j == 0 { b = [0u8, 1, 3, 4, 5, 6, 7, 255][(rnd() % 8) as usize]; }
                opts.push(b);
            }
        }
        opts.push(255);
        let mut pkt = raw(&opts);
        let cut = 240 + (rnd() as usize % (pkt.len() - 239));
        pkt.truncate(cut);
        process_dhcp_packet(&pkt);
        check!("random offer fuzz ignored", host::net::sent().len() == n);
    }
    // Seeded-random garbage with a wrong xid, lengths 0..700.
    for _ in 0..20 {
        let len = (rnd() % 700) as usize;
        let mut pkt: Vec<u8> = (0..len).map(|_| rnd() as u8).collect();
        if len >= 8 { pkt[4..8].copy_from_slice(&(XID ^ 1).to_be_bytes()); }
        process_dhcp_packet(&pkt);
        check!("random garbage ignored", host::net::sent().len() == n);
    }
    // Valid offer, then seeded-random ACK fuzz (type != 5,6).
    process_dhcp_packet(&offer());
    n += 1;
    check!("offer after fuzz", host::net::sent().len() == n);
    for _ in 0..20 {
        let mut opts: Vec<u8> = Vec::new();
        for _ in 0..(rnd() % 6) {
            let code = [0u8, 1, 3, 6, 51, 53, 54, 99][(rnd() % 8) as usize];
            if code == 0 { opts.push(0); continue; }
            let len = (rnd() % 9) as u8;
            opts.push(code); opts.push(len);
            for j in 0..len {
                let mut b = rnd() as u8;
                if code == 53 && j == 0 { b = [0u8, 1, 2, 3, 4, 7, 255][(rnd() % 7) as usize]; }
                opts.push(b);
            }
        }
        opts.push(255);
        let mut pkt = raw(&opts);
        let cut = 240 + (rnd() as usize % (pkt.len() - 239));
        pkt.truncate(cut);
        process_dhcp_packet(&pkt);
        check!("random ack fuzz ignored", !is_bound() && host::net::sent().len() == n);
    }
    // Regression (reproduced first): lease u32::MAX near
    // u64::MAX ms overflowed now + lease*1000. Saturates now.
    host::drivers::timer::set_now(u64::MAX - 1000);
    process_dhcp_packet(&ack(u32::MAX));
    check!("max lease binds no overflow", is_bound());
    tick();
    check!("saturated lease not yet expired", is_bound() && host::net::sent().len() == n);
    host::drivers::timer::set_now(u64::MAX);
    host::crypto_rng::script(&[XID as u64]);
    tick();
    n += 1;
    check!("saturated lease expires at max", host::net::sent().len() == n && !is_bound());
    // XID type boundaries 0 and u32::MAX, full exchange each.
    for xid in [0u32, u32::MAX] {
        let mut o = offer(); o[4..8].copy_from_slice(&xid.to_be_bytes());
        let mut a = ack(3600); a[4..8].copy_from_slice(&xid.to_be_bytes());
        host::crypto_rng::script(&[xid as u64]);
        host::net::queue_inject(o);
        host::net::queue_inject(a);
        check!("xid boundary binds", start_dhcp() && is_bound());
        n = host::net::sent().len();
        host::drivers::timer::set_now(u64::MAX);
        host::crypto_rng::script(&[XID as u64]);
        tick();
        n += 1;
        check!("xid boundary expiry", host::net::sent().len() == n && !is_bound());
    }
    // Lease 2s: renew boundary and expiry boundary.
    host::drivers::timer::set_now(0);
    process_dhcp_packet(&offer());
    n += 1;
    process_dhcp_packet(&ack(2));
    check!("lease 2 binds", is_bound());
    host::drivers::timer::advance(2000);
    host::crypto_rng::script(&[XID as u64]);
    tick();
    n += 1;
    check!("expiry at lease end exactly", host::net::sent().len() == n && !is_bound());
    // Pad options before the message type are skipped.
    process_dhcp_packet(&raw(&[0, 0, 0, 53, 1, 2, 54, 4, 192, 168, 1, 1, 255]));
    n += 1;
    check!("padded offer accepted", host::net::sent().len() == n);
    process_dhcp_packet(&raw(&[0, 0, 53, 1, 5, 51, 4, 0, 0, 14, 16, 255]));
    check!("padded ack binds", is_bound());
    // Host format digit boundaries (1/2/3 digits, 9/10, 99/100).
    check!("fmt 0.0.0.0", &Ipv4Address::from_octets(0,0,0,0).format()[..7] == b"0.0.0.0");
    check!("fmt 255s", &Ipv4Address::from_octets(255,255,255,255).format()[..15] == b"255.255.255.255");
    check!("fmt 9.10.99.100", &Ipv4Address::from_octets(9,10,99,100).format()[..11] == b"9.10.99.100");
    check!("mac fmt zero", &MacAddress::new([0;6]).format() == b"00:00:00:00:00:00");
    check!("mac fmt ff", &MacAddress::new([0xFF;6]).format() == b"FF:FF:FF:FF:FF:FF");
    // Discover frame IP header checksum folds to 0xFFFF.
    let disc = host::net::sent().iter().rev()
        .find(|(_, f)| f.len() > 42 + 243 && f[42 + 242] == 1).unwrap().1.clone();
    let mut sum: u32 = 0;
    for i in (14..34).step_by(2) { sum += u16::from_be_bytes([disc[i], disc[i + 1]]) as u32; }
    while (sum >> 16) != 0 { sum = (sum & 0xFFFF) + (sum >> 16); }
    check!("discover ip checksum valid", sum == 0xFFFF);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
