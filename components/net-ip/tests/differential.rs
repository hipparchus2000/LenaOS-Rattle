// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_ip {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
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
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
