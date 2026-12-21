// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_ip {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/derive\(Drop\)/derive()/g; s/ \+ Drop//g; s/ \+ Unconditional//g; s/where fn\(\) -> T: Unconditional//g; s/\.lock\(\)/.lock().unwrap()/g; s/PING_REPLY\.lock\(\)\.unwrap\(\)/PING_REPLY.lock()/g; s/\)\)\.lock\(\)\.unwrap\(\)/)).lock()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net-ip && timeout 60 /tmp/diff-net-ip
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::net_ip;
use lib::net_ip::host;
use lib::net_ip::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::net::{Ipv4Address, IpProtocol, MacAddress, NetworkConfig};
fn cfg() -> NetworkConfig {
    NetworkConfig { ip: Ipv4Address::from_octets(192,168,1,10),
        netmask: Ipv4Address::from_octets(255,255,255,0),
        gateway: Ipv4Address::from_octets(192,168,1,1),
        dns: Ipv4Address::unspecified(), dns2: Ipv4Address::unspecified() }
}
fn packet(proto: u8, src: [u8;4], dst: [u8;4], payload: &[u8]) -> Vec<u8> {
    let mut h = Ipv4Header::new(
        match proto { 6 => IpProtocol::Tcp, 17 => IpProtocol::Udp, _ => IpProtocol::Icmp },
        Ipv4Address::new(src), Ipv4Address::new(dst), payload.len() as u16);
    h.protocol = proto;
    h.checksum = h.calculate_checksum();
    let mut p = h.to_bytes().to_vec();
    p.extend_from_slice(payload);
    p
}
fn main() {
    host::net::reset(); host::net::arp::reset(); host::drivers::timer::reset();
    host::parent::tcp::reset(); host::parent::udp::reset(); host::bundle2::wireguard::reset();
    let a = Ipv4Address::from_octets(192,168,1,10);
    let b = Ipv4Address::from_octets(192,168,1,20);
    let mut h = Ipv4Header::new(IpProtocol::Tcp, a, b, 100);
    check!("header defaults", h.ver_ihl == 0x45 && h.ttl == 64 && h.total_len == 120 && h.flags_frag == 0x4000 && h.id == 0);
    check!("header len 20", h.header_len() == 20);
    check!("payload len", h.payload_len() == 100);
    h.checksum = h.calculate_checksum();
    check!("checksum verifies", h.verify_checksum());
    let h2 = Ipv4Header::from_bytes(&h.to_bytes()).unwrap();
    check!("roundtrip addrs", h2.src_ip() == a && h2.dst_ip() == b);
    check!("short header none", Ipv4Header::from_bytes(&[0u8;19]).is_none());
    // Dispatch tcp/udp, unknown proto, bad version, bad lengths.
    process_ipv4_packet(&packet(6, [192,168,1,20], [192,168,1,10], b"tcpdata"));
    check!("tcp dispatched", host::parent::tcp::got().len() == 1 && host::parent::tcp::got()[0].2 == b"tcpdata");
    process_ipv4_packet(&packet(17, [192,168,1,20], [9,9,9,9], b"udpdata"));
    check!("udp dispatched dst unchecked finding", host::parent::udp::got().len() == 1);
    process_ipv4_packet(&packet(99, [192,168,1,20], [192,168,1,10], b"x"));
    check!("unknown proto ignored", host::parent::tcp::got().len() == 1 && host::parent::udp::got().len() == 1);
    let mut bad = packet(6, [192,168,1,20], [192,168,1,10], b"x"); bad[0] = 0x65;
    process_ipv4_packet(&bad);
    check!("bad version ignored", host::parent::tcp::got().len() == 1);
    let mut bad = packet(6, [192,168,1,20], [192,168,1,10], b"x");
    bad[10] ^= 0xFF; // corrupt checksum
    process_ipv4_packet(&bad);
    check!("bad checksum still dispatched finding", host::parent::tcp::got().len() == 2);
    let mut bad = packet(6, [192,168,1,20], [192,168,1,10], b"x");
    bad[2..4].copy_from_slice(&500u16.to_be_bytes()); // total_len > data
    process_ipv4_packet(&bad);
    check!("total_len over data ignored", host::parent::tcp::got().len() == 2);
    // Send path.
    check!("send unconfigured err", send_ipv4_packet(IpProtocol::Udp, b, b"hi").is_err());
    host::net::set_config(cfg());
    host::net::set_interface(Some(0));
    check!("send arp fail err", send_ipv4_packet(IpProtocol::Udp, b, b"hi").is_err());
    host::net::arp::set_verdict(Some(MacAddress::new([0xAA,0xBB,0xCC,0xDD,0xEE,0xFF])));
    check!("send too large err", send_ipv4_packet(IpProtocol::Udp, b, &vec![0u8; 1481]).is_err());
    let n = send_ipv4_packet(IpProtocol::Udp, b, b"hi").unwrap();
    check!("send returns ip len", n == 22);
    let sent = host::net::sent();
    check!("frame dst mac from arp", &sent[0].1[0..6] == &[0xAA,0xBB,0xCC,0xDD,0xEE,0xFF]);
    check!("frame src mac fallback finding", &sent[0].1[6..12] == &[0x52,0x54,0,0x12,0x34,0x56]);
    check!("frame ethertype ipv4", &sent[0].1[12..14] == &[0x08,0x00]);
    check!("ip id zero finding", &sent[0].1[14+4..14+6] == &[0,0]);
    check!("payload in frame", &sent[0].1[34..] == b"hi");
    // WireGuard route.
    host::bundle2::wireguard::set_routes(true);
    let n = send_ipv4_packet(IpProtocol::Tcp, Ipv4Address::from_octets(10,9,0,5), b"inner").unwrap();
    check!("tunnel send len", n == 25);
    let wg = host::bundle2::wireguard::sent();
    check!("tunnel src ip", &wg[0][12..16] == &[10,9,0,2]);
    host::bundle2::wireguard::set_send_ok(false);
    check!("tunnel fail err", send_ipv4_packet(IpProtocol::Tcp, Ipv4Address::from_octets(10,9,0,5), b"inner").is_err());
    host::bundle2::wireguard::set_routes(false);
    // ICMP echo request -> reply via send path.
    let mut icmp = vec![8u8, 0, 0, 0, 0, 7, 0, 9];
    icmp.extend_from_slice(b"pingdata");
    let frames_before = host::net::sent().len();
    process_ipv4_packet(&packet(1, [192,168,1,20], [192,168,1,10], &icmp));
    check!("echo reply sent", host::net::sent().len() == frames_before + 1);
    let frame = &host::net::sent()[frames_before].1;
    check!("echo reply type 0", frame[34] == 0);
    check!("echo reply id seq kept", &frame[34+4..34+8] == &[0,7,0,9]);
    check!("echo reply payload kept", &frame[34+8..] == b"pingdata");
    // ping_once / ping_host with injected reply. ping_host id = next_packet_id.
    let id = next_packet_id();
    check!("packet id increments", next_packet_id() == id + 1);
    // Recompute: ping_host will call next_packet_id again -> id+2.
    let expect_id = id + 2;
    let mut reply_icmp = vec![0u8, 0, 0, 0];
    reply_icmp.extend_from_slice(&expect_id.to_be_bytes());
    reply_icmp.extend_from_slice(&1u16.to_be_bytes());
    reply_icmp.extend_from_slice(b"WebbOS");
    host::net::queue_inject(packet(1, [192,168,1,20], [192,168,1,10], &reply_icmp));
    let results = ping_host(b, 1, 1000);
    check!("ping reply rtt some", results.len() == 1 && results[0].seq == 1 && results[0].rtt_ms.is_some());
    let frames = host::net::sent();
    let last = &frames[frames.len()-1].1;
    check!("ping payload webbOS", &last[34+8..34+14] == b"WebbOS");
    check!("ping icmp 64 bytes", last.len() == 14 + 20 + 64);
    // ping timeout.
    let results = ping_host(b, 2, 50);
    check!("ping timeouts none", results.len() == 2 && results.iter().all(|r| r.rtt_ms.is_none()));
    check!("ping fire forget ok", ping(b).is_ok());

    // Round 19 boundaries: header total_len saturation
    // 65515/65516/65535, total_len vs header_len 19/20/21,
    // send payload 1479/1480/1481, ping count 0, timeout 0.
    for (pl, want) in [(65515u16,65535u16),(65516,65535),(65535,65535)] {
        check!("r19 header total saturates",
            Ipv4Header::new(IpProtocol::Tcp, a, b, pl).total_len == want);
    }
    host::parent::tcp::reset();
    for (tl, dlen, want) in [(19u16,20usize,0usize),(20,20,1),(21,20,1),(21,21,2)] {
        let mut p = packet(6, [192,168,1,20], [192,168,1,10], &vec![7u8; dlen-20]);
        p[2..4].copy_from_slice(&tl.to_be_bytes());
        process_ipv4_packet(&p);
        check!("r19 total_len boundary", host::parent::tcp::got().len() == want);
    }
    for (n, ok) in [(1479usize,true),(1480,true),(1481,false),(65520,false)] {
        check!("r19 send payload boundary",
            send_ipv4_packet(IpProtocol::Udp, b, &vec![0u8; n]).is_ok() == ok);
    }
    check!("r19 ping count zero", ping_host(b, 0, 1000).is_empty());
    let r = ping_host(b, 1, 0);
    check!("r19 ping timeout zero", r.len() == 1 && r[0].rtt_ms.is_none());
    check!("r19 payload_len bound", Ipv4Header::new(IpProtocol::Tcp, a, b, 65535).payload_len() == 65515);

    // Round 22 (Jeff, 21 Dec): seeded deterministic samples --
    // ~3 in-range, 2 above, 2 below where representable, plus
    // storage-type boundaries and midpoints. Fixed seed
    // (xorshift64*), so any failure reproduces exactly.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
            self.0 = x;
            x.wrapping_mul(0x2545F4914F6CDD1D)
        }
        fn range(&mut self, lo: u64, hi: u64) -> u64 { lo + self.next() % (hi - lo + 1) }
    }
    let mut rng = Rng(0x9E3779B97F4A7C15);

    // Header payload_len (u16): no-saturation range 0..=65515.
    // Below 0 is not representable in u16; 0 is the boundary.
    for _ in 0..3 {
        let pl = rng.range(0, 65515) as u16;
        let h = Ipv4Header::new(IpProtocol::Tcp, a, b, pl);
        check!("r22 seeded header in-range", h.total_len == 20 + pl && h.payload_len() == pl as usize);
    }
    for _ in 0..2 {
        let pl = rng.range(65516, 65535) as u16;
        let h = Ipv4Header::new(IpProtocol::Tcp, a, b, pl);
        check!("r22 seeded header above saturates", h.total_len == 65535 && h.payload_len() == 65515);
    }
    // Type boundaries 0/65535, valid midpoint 32757, type
    // midpoint 32768, above-gap midpoint 65525.
    for pl in [0u16, 32757, 32768, 65515, 65525, 65535] {
        let h = Ipv4Header::new(IpProtocol::Udp, a, b, pl);
        check!("r22 header boundary/midpoint",
            h.total_len == 20u16.saturating_add(pl));
    }
    // from_bytes length: valid >= 20, below 0..=19 -> None.
    // (usize::MAX length is not allocatable; not sampled.)
    for _ in 0..3 {
        let n = rng.range(20, 80) as usize;
        check!("r22 seeded from_bytes in-range", Ipv4Header::from_bytes(&vec![0x45u8; n]).is_some());
    }
    for _ in 0..2 {
        let n = rng.range(0, 19) as usize;
        check!("r22 seeded from_bytes below", Ipv4Header::from_bytes(&vec![0x45u8; n]).is_none());
    }
    // Send payload: valid 0..=1480, above rejects.
    for _ in 0..3 {
        let n = rng.range(0, 1480) as usize;
        check!("r22 seeded send in-range",
            send_ipv4_packet(IpProtocol::Udp, b, &vec![7u8; n]) == Ok(20 + n));
    }
    for _ in 0..2 {
        let n = rng.range(1481, 4000) as usize;
        check!("r22 seeded send above", send_ipv4_packet(IpProtocol::Udp, b, &vec![7u8; n]).is_err());
    }
    // Seeded addresses/lengths: checksum verifies, flipped bit fails.
    for _ in 0..3 {
        let src = Ipv4Address::from_octets(rng.next() as u8, rng.next() as u8, rng.next() as u8, rng.next() as u8);
        let dst = Ipv4Address::from_octets(rng.next() as u8, rng.next() as u8, rng.next() as u8, rng.next() as u8);
        let mut h = Ipv4Header::new(IpProtocol::Tcp, src, dst, rng.range(0, 65515) as u16);
        h.checksum = h.calculate_checksum();
        check!("r22 seeded checksum verifies", h.verify_checksum());
        h.checksum ^= 1;
        check!("r22 seeded checksum flip fails", !h.verify_checksum());
    }
    // Round 23: ping seq mask -- seeded small counts give
    // seq = attempt; boundary count crossing u16 wrap
    // (attempt 65535/65536/65537 -> seq 65535/0/1, the
    // truncation the mask preserves). Timeout 0, fake clock.
    for _ in 0..3 {
        let n = rng.range(1, 12) as u32;
        let r = ping_host(b, n, 0);
        check!("r23 seeded ping seq",
            r.len() == n as usize
            && r.iter().enumerate().all(|(i, x)| x.seq == (i + 1) as u16));
    }
    let r = ping_host(b, 65537, 0);
    check!("r23 ping seq wrap boundary",
        r.len() == 65537
        && r[65534].seq == 65535 && r[65535].seq == 0 && r[65536].seq == 1);
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
