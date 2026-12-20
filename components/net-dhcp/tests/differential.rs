// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_dhcp {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net-dhcp && timeout 60 /tmp/diff-net-dhcp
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
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
