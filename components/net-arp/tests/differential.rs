// Differential vectors for src/lib.rt (proved round 13;
// these run the contract-stripped Rust shape).
// Sequential main: component globals are shared. Strip recipe
// (Rattle targets/unconfined/Drop/Unconditional out, std Mutex
// lock() -> lock().unwrap() except the spin LazyMutex guards):
//   { echo 'pub mod net_arp {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\)|unconfined)|^#!\[targets|^//!' src/lib.rt | sed -E 's/, Drop\)/)/g; s/ where fn\(\) -> T: Unconditional//; s/ARP_CACHE\.lock\(\)/ARP_CACHE.lock_guard()/g; s/\.get_or_init\(\|\| Mutex::new\(\(self\.init\)\(\)\)\)\.lock\(\)/.get_or_init(|| Mutex::new((self.init)())).lock_guard()/; s/\.lock\(\)/.lock().unwrap()/g; s/\.lock_guard\(\)/.lock()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net-arp && timeout 60 /tmp/diff-net-arp
// Delete tests/lib.rs afterwards. 34/34 passed 21 Dec 2026.
#[path = "lib.rs"]
mod lib;
pub use lib::net_arp;
use lib::net_arp::host;
use lib::net_arp::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::net::{Ipv4Address, MacAddress, NetworkConfig};
fn cfg() -> NetworkConfig {
    NetworkConfig { ip: Ipv4Address::from_octets(192,168,1,10),
        netmask: Ipv4Address::from_octets(255,255,255,0),
        gateway: Ipv4Address::from_octets(192,168,1,1),
        dns: Ipv4Address::unspecified(), dns2: Ipv4Address::unspecified() }
}
fn arp(op: u16, sender_mac: [u8;6], sender_ip: [u8;4], target_ip: [u8;4]) -> Vec<u8> {
    let mut p = vec![0u8; 28];
    p[0..2].copy_from_slice(&1u16.to_be_bytes());
    p[2..4].copy_from_slice(&0x0800u16.to_be_bytes());
    p[4] = 6; p[5] = 4;
    p[6..8].copy_from_slice(&op.to_be_bytes());
    p[8..14].copy_from_slice(&sender_mac);
    p[14..18].copy_from_slice(&sender_ip);
    p[24..28].copy_from_slice(&target_ip);
    p
}
fn main() {
    host::net::reset(); host::drivers::timer::reset();
    let peer = MacAddress::new([0xAA,0xBB,0xCC,0xDD,0xEE,0xFF]);
    let peer_ip = Ipv4Address::from_octets(192,168,1,20);
    check!("empty lookup", lookup(peer_ip).is_none());
    check!("resolve unconfigured", resolve(peer_ip).is_none());
    host::net::set_config(cfg());
    host::net::set_interface(Some(0));
    host::net::set_mac(Some(MacAddress::new([0x52,0x54,0,0x12,0x34,0x56])));
    // Short / wrong-type packets ignored.
    process_arp_packet(peer, &[0u8; 10]);
    let mut bad = arp(2, [1;6], [192,168,1,20], [192,168,1,10]); bad[4] = 5;
    process_arp_packet(peer, &bad);
    check!("bad packets not cached", lookup(peer_ip).is_none());
    // Reply caches Ethernet source MAC, not ARP sender-MAC field (finding).
    process_arp_packet(peer, &arp(2, [1,2,3,4,5,6], [192,168,1,20], [192,168,1,10]));
    check!("reply cached eth src mac", lookup(peer_ip) == Some(peer));
    check!("resolve cached", resolve(peer_ip) == Some(peer));
    check!("no frame for cached resolve", host::net::sent().is_empty());
    // Request for our IP: reply frame + sender cached.
    let asker = MacAddress::new([0x10,0x20,0x30,0x40,0x50,0x60]);
    process_arp_packet(asker, &arp(1, *asker.as_bytes(), [192,168,1,30], [192,168,1,10]));
    let sent = host::net::sent();
    check!("one reply frame", sent.len() == 1);
    check!("reply dst mac", &sent[0].1[0..6] == asker.as_bytes());
    check!("reply ethertype arp", &sent[0].1[12..14] == &[0x08, 0x06]);
    check!("reply op", &sent[0].1[20..22] == &[0, 2]);
    check!("reply sender ip ours", &sent[0].1[28..32] == &[192,168,1,10]);
    check!("asker cached", lookup(Ipv4Address::from_octets(192,168,1,30)) == Some(asker));
    // Request for someone else: no reply, sender still cached (poisoning surface).
    process_arp_packet(asker, &arp(1, *asker.as_bytes(), [192,168,1,31], [192,168,1,99]));
    check!("no reply for other ip", host::net::sent().len() == 1);
    check!("other sender cached anyway", lookup(Ipv4Address::from_octets(192,168,1,31)) == Some(asker));
    // Unknown op still caches sender.
    process_arp_packet(peer, &arp(99, *peer.as_bytes(), [192,168,1,32], [192,168,1,10]));
    check!("unknown op cached", lookup(Ipv4Address::from_octets(192,168,1,32)) == Some(peer));
    // send_arp_request: pending broadcast visible via lookup (finding).
    let target = Ipv4Address::from_octets(192,168,1,40);
    send_arp_request(target);
    check!("lookup returns pending broadcast", lookup(target) == Some(MacAddress::broadcast()));
    let sent = host::net::sent();
    let frame = &sent[sent.len()-1].1;
    check!("request broadcast dst", &frame[0..6] == &[0xFF;6]);
    check!("request op", &frame[20..22] == &[0,1]);
    check!("request target ip", &frame[38..42] == &[192,168,1,40]);
    check!("frame 42 bytes no padding", frame.len() == 42);
    // resolve timeout: timer advances on sleep, no reply arrives.
    let t2 = Ipv4Address::from_octets(192,168,1,41);
    check!("resolve timeout none", resolve(t2).is_none());
    check!("resolve polled", host::net::polls() > 50);
    // IN_PACKET_PROCESSING: request sent, no wait.
    host::net::IN_PACKET_PROCESSING.store(true, std::sync::atomic::Ordering::SeqCst);
    let polls_before = host::net::polls();
    check!("resolve in-packet none", resolve(Ipv4Address::from_octets(192,168,1,42)).is_none());
    check!("resolve in-packet did not poll", host::net::polls() == polls_before);
    host::net::IN_PACKET_PROCESSING.store(false, std::sync::atomic::Ordering::SeqCst);
    // Off-subnet resolve goes via gateway (cached asker is not gateway; cache gateway first).
    let gw = Ipv4Address::from_octets(192,168,1,1);
    process_arp_packet(peer, &arp(2, *peer.as_bytes(), [192,168,1,1], [192,168,1,10]));
    check!("off-subnet via gateway", resolve(Ipv4Address::from_octets(8,8,8,8)) == Some(peer));
    check!("gateway lookup", lookup(gw) == Some(peer));
    // cleanup: resolved entries expire after 300s, pending never do (finding).
    host::drivers::timer::advance(300_001);
    cleanup_cache();
    check!("resolved expired", lookup(peer_ip).is_none());
    check!("pending survives cleanup", lookup(target) == Some(MacAddress::broadcast()));
    // Round 13: manual Ipv4 format (was format!), space-padded.
    check!("format 192.168.1.20", &peer_ip.format() == b"192.168.1.20   ");
    check!("format broadcast", &Ipv4Address::broadcast().format() == b"255.255.255.255");
    check!("format unspecified", &Ipv4Address::unspecified().format() == b"0.0.0.0        ");
    check!("format mixed widths", &Ipv4Address::from_octets(9,10,100,255).format() == b"9.10.100.255   ");
    // Future timestamp (clock stepped back): cleanup must not
    // underflow or expire the entry (saturating_sub).
    process_arp_packet(peer, &arp(2, *peer.as_bytes(), [192,168,1,20], [192,168,1,10]));
    host::drivers::timer::set_now(0);
    cleanup_cache();
    check!("future timestamp survives cleanup", lookup(peer_ip) == Some(peer));
    // Saturating host timer: advance/sleep past u64::MAX clamp.
    host::drivers::timer::advance(u64::MAX);
    host::drivers::timer::advance(u64::MAX);
    host::drivers::timer::sleep_ms(10);
    check!("timer saturates at max", host::drivers::timer::elapsed_ms() == u64::MAX);
    host::drivers::timer::reset();
    print_cache();
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
