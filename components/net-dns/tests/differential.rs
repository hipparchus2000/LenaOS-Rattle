// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_dns {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/ where fn() -> T: Unconditional//' -e 's/\.lock()/.lock().unwrap()/g' -e 's/DNS_CACHE\.lock()\.unwrap()/DNS_CACHE.lock()/g' -e 's/))\.lock()\.unwrap()/)).lock()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net-dns && timeout 60 /tmp/diff-net-dns
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::net_dns;
use lib::net_dns::host;
use lib::net_dns::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::net::{Ipv4Address, NetworkConfig, Port};
fn resp(id: u16, qname: &str, answers: &[(u16,u16,u32,Vec<u8>)], rcode: u16) -> Vec<u8> {
    let mut p = Vec::new();
    p.extend_from_slice(&id.to_be_bytes());
    p.extend_from_slice(&(0x8180u16 | rcode).to_be_bytes());
    p.extend_from_slice(&1u16.to_be_bytes());
    p.extend_from_slice(&(answers.len() as u16).to_be_bytes());
    p.extend_from_slice(&0u16.to_be_bytes());
    p.extend_from_slice(&0u16.to_be_bytes());
    for label in qname.split('.') { p.push(label.len() as u8); p.extend_from_slice(label.as_bytes()); }
    p.push(0);
    p.extend_from_slice(&1u16.to_be_bytes());
    p.extend_from_slice(&1u16.to_be_bytes());
    for (rtype, class, ttl, rdata) in answers {
        p.extend_from_slice(&[0xC0, 0x0C]);
        p.extend_from_slice(&rtype.to_be_bytes());
        p.extend_from_slice(&class.to_be_bytes());
        p.extend_from_slice(&ttl.to_be_bytes());
        p.extend_from_slice(&(rdata.len() as u16).to_be_bytes());
        p.extend_from_slice(rdata);
    }
    p
}
fn cfg(dns: [u8;4], dns2: [u8;4]) -> NetworkConfig {
    NetworkConfig { ip: Ipv4Address::from_octets(192,168,1,10),
        netmask: Ipv4Address::from_octets(255,255,255,0),
        gateway: Ipv4Address::from_octets(192,168,1,1),
        dns: Ipv4Address::new(dns), dns2: Ipv4Address::new(dns2) }
}
fn main() {
    host::net::reset(); host::net::udp::reset(); host::drivers::timer::reset(); host::crypto_rng::reset();
    let server = Ipv4Address::from_octets(8,8,8,8);
    check!("literal resolve", resolve("1.2.3.4") == Some(Ipv4Address::from_octets(1,2,3,4)));
    check!("literal leading zeros", resolve("010.0.0.1") == Some(Ipv4Address::from_octets(10,0,0,1)));
    check!("lookup unconfigured", lookup("example.com").is_none());
    host::net::set_config(cfg([8,8,8,8],[8,8,4,4]));
    // Invalid names: no packet sent.
    check!("empty label rejected", query_once(server, "a..b", 100).is_none());
    check!("long label rejected", query_once(server, &"a".repeat(64), 100).is_none());
    check!("empty name rejected", query_once(server, "", 100).is_none());
    check!("no sends for invalid", host::net::udp::sent().is_empty());
    // Happy path: rng script id=0x1234, src port offset 0.
    host::crypto_rng::script(&[0x1234, 0]);
    host::net::udp::queue_rx(server, Port::new(53),
        resp(0x1234, "example.com", &[(1,1,300,vec![93,184,216,34])], 0));
    let ans = query_once(server, "example.com", 1000).unwrap();
    check!("a record ip", ans.ip == Some(Ipv4Address::from_octets(93,184,216,34)));
    check!("no cname", ans.cname.is_none());
    let sent = host::net::udp::sent();
    check!("query id", &sent[0].3[0..2] == &[0x12,0x34]);
    check!("query rd flag", &sent[0].3[2..4] == &[0x01,0x00]);
    check!("query arcount 0 no edns finding", &sent[0].3[10..12] == &[0,0]);
    check!("query exact length no opt", sent[0].3.len() == 12 + 13 + 4);
    check!("bound src port", host::net::udp::bound() == vec![Port::new(49152)]);
    // Wrong source ignored, then timeout (timer advances on sleep).
    host::crypto_rng::script(&[0x2222, 0]);
    host::net::udp::queue_rx(Ipv4Address::from_octets(6,6,6,6), Port::new(53),
        resp(0x2222, "example.com", &[(1,1,300,vec![1,1,1,1])], 0));
    check!("wrong source timeout", query_once(server, "example.com", 100).is_none());
    // Spoofed question name rejected -> timeout.
    host::crypto_rng::script(&[0x3333, 0]);
    host::net::udp::queue_rx(server, Port::new(53),
        resp(0x3333, "evil.com", &[(1,1,300,vec![1,1,1,1])], 0));
    check!("question mismatch timeout", query_once(server, "example.com", 100).is_none());
    // Wrong id rejected.
    host::crypto_rng::script(&[0x4444, 0]);
    host::net::udp::queue_rx(server, Port::new(53),
        resp(0x4445, "example.com", &[(1,1,300,vec![1,1,1,1])], 0));
    check!("id mismatch timeout", query_once(server, "example.com", 100).is_none());
    // rcode: Some with no ip (lookup stops, secondary untried).
    host::crypto_rng::script(&[0x5555, 0]);
    host::net::udp::queue_rx(server, Port::new(53), resp(0x5555, "gone.example", &[], 3));
    let ans = query_once(server, "gone.example", 1000).unwrap();
    check!("rcode some no ip", ans.ip.is_none() && ans.cname.is_none());
    // lookup + cache: first lookup queries, second served from cache.
    let sends_before = host::net::udp::sent().len();
    host::crypto_rng::script(&[0x6666, 0]);
    host::net::udp::queue_rx(server, Port::new(53),
        resp(0x6666, "cached.example", &[(1,1,300,vec![10,0,0,7])], 0));
    check!("lookup ip", lookup("cached.example") == Some(Ipv4Address::from_octets(10,0,0,7)));
    check!("lookup sent once", host::net::udp::sent().len() == sends_before + 1);
    check!("cache hit case-insensitive", lookup("CACHED.EXAMPLE") == Some(Ipv4Address::from_octets(10,0,0,7)));
    check!("cache hit no send", host::net::udp::sent().len() == sends_before + 1);
    // TTL clamp: ttl 1 -> cached at least 10s; after 11s expired.
    host::crypto_rng::script(&[0x7777, 0]);
    host::net::udp::queue_rx(server, Port::new(53),
        resp(0x7777, "short.example", &[(1,1,1,vec![10,0,0,8])], 0));
    check!("short ttl lookup", lookup("short.example") == Some(Ipv4Address::from_octets(10,0,0,8)));
    host::drivers::timer::advance(5_000);
    let s2 = host::net::udp::sent().len();
    check!("ttl clamped min 10s", lookup("short.example") == Some(Ipv4Address::from_octets(10,0,0,8)));
    check!("still cached no send", host::net::udp::sent().len() == s2);
    host::drivers::timer::advance(6_000);
    host::crypto_rng::script(&[0x1111, 0]);
    host::net::udp::queue_rx(server, Port::new(53),
        resp(0x1111, "short.example", &[(1,1,300,vec![10,0,0,9])], 0));
    check!("cache expired requery", lookup("short.example") == Some(Ipv4Address::from_octets(10,0,0,9)));
    // CNAME chase.
    let mut cname_rdata = Vec::new();
    for label in "target.example".split('.') { cname_rdata.push(label.len() as u8); cname_rdata.extend_from_slice(label.as_bytes()); }
    cname_rdata.push(0);
    host::crypto_rng::script(&[0x2220, 0, 0x2221, 0]);
    host::net::udp::queue_rx(server, Port::new(53),
        resp(0x2220, "alias.example", &[(5,1,300,cname_rdata)], 0));
    host::net::udp::queue_rx(server, Port::new(53),
        resp(0x2221, "target.example", &[(1,1,300,vec![10,0,0,10])], 0));
    check!("cname chased", lookup("alias.example") == Some(Ipv4Address::from_octets(10,0,0,10)));
    // Send failure.
    host::net::udp::set_send_fail(true);
    host::crypto_rng::script(&[0x9999, 0]);
    check!("send fail none", query_once(server, "example.com", 100).is_none());
    host::net::udp::set_send_fail(false);
    // Round 14 counted encode_name: 253-char name encodes to
    // exactly 255 bytes; trailing dot stripped; 254 rejected.
    let max_name = format!("{}.{}.{}.{}", "a".repeat(63), "b".repeat(63), "c".repeat(63), "d".repeat(61));
    host::crypto_rng::script(&[0x7777, 0]);
    let sent_before = host::net::udp::sent().len();
    check!("253 name sent, timeout none", query_once(server, &max_name, 100).is_none());
    let sent = host::net::udp::sent();
    check!("253 name query len 12+255+4", sent.len() == sent_before + 1 && sent[sent_before].3.len() == 12 + 255 + 4);
    check!("254 name rejected", query_once(server, &format!("{}e", max_name), 100).is_none());
    host::crypto_rng::script(&[0x7778, 0]);
    check!("trailing dot accepted", query_once(server, "example.com.", 100).is_none()
        && host::net::udp::sent().len() == sent_before + 2);
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
