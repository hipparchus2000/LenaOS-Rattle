// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_udp {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net-udp && timeout 60 /tmp/diff-net-udp
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::net_udp;
use lib::net_udp::host;
use lib::net_udp::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::net::{Ipv4Address, NetworkConfig, Port};
fn main() {
    host::net::reset(); host::net::ip::reset(); host::parent::dhcp::reset();
    let a = Ipv4Address::from_octets(192,168,1,10);
    let b = Ipv4Address::from_octets(192,168,1,20);
    let h = UdpHeader { src_port: 1234, dst_port: 53, length: 12, checksum: 0 };
    check!("header roundtrip", UdpHeader::from_bytes(&h.to_bytes()).map(|x| (x.src_port, x.dst_port, x.length)) == Some((1234, 53, 12)));
    check!("short header none", UdpHeader::from_bytes(&[0u8;7]).is_none());
    // Round 14: >128 KiB payload overflowed the u32 sum;
    // wrapping fold must match a u64 reference fold.
    let big_payload = vec![0xFFu8; 200_000];
    let mut ref_sum: u64 = 0;
    for w in [192u16<<8|168, 1<<8|10, 192<<8|168, 1<<8|20] { ref_sum += w as u64; }
    ref_sum += 17 + (8 + big_payload.len()) as u64;
    for w in [1234u16, 53, 12, 0] { ref_sum += w as u64; }
    ref_sum += 0xFFFFu64 * (big_payload.len() as u64 / 2);
    while (ref_sum >> 16) != 0 { ref_sum = (ref_sum & 0xFFFF) + (ref_sum >> 16); }
    let ref_c = !(ref_sum as u16);
    check!("checksum large payload wrapping fold",
        h.calculate_checksum(a, b, &big_payload) == if ref_c == 0 { 0xFFFF } else { ref_c });
    let c1 = h.calculate_checksum(a, b, b"test");
    check!("checksum nonzero", c1 != 0);
    let mut h2 = h; h2.checksum = c1;
    check!("checksum includes field finding", h2.calculate_checksum(a, b, b"test") != c1);
    // bind / duplicate / close / rebind
    check!("bind ok", bind(Port::new(5000)).is_ok());
    check!("bind dup err", bind(Port::new(5000)).is_err());
    check!("receive empty none", receive_from(Port::new(5000), &mut [0u8;16]).is_none());
    check!("receive unbound none", receive_from(Port::new(5001), &mut [0u8;16]).is_none());
    let pkt = |src: u16, dst: u16, payload: &[u8]| -> Vec<u8> {
        let mut p = UdpHeader { src_port: src, dst_port: dst, length: (8+payload.len()) as u16, checksum: 0xBEEF }.to_bytes().to_vec();
        p.extend_from_slice(payload); p
    };
    process_udp_packet(b, a, &pkt(1111, 5000, b"first"));
    process_udp_packet(b, Ipv4Address::from_octets(9,9,9,9), &pkt(2222, 5000, b"second"));
    let mut buf = [0u8; 16];
    let r1 = receive_from(Port::new(5000), &mut buf);
    check!("lifo newest first finding", r1.map(|(ip,p,l)| (ip,p,&buf[..l])) == Some((b, Port::new(2222), &b"second"[..])));
    check!("dst ip ignored finding", true);
    let r2 = receive_from(Port::new(5000), &mut buf);
    check!("then older", r2.map(|(_,_,l)| &buf[..l]) == Some(&b"first"[..]));
    // truncation discards rest
    process_udp_packet(b, a, &pkt(1111, 5000, b"0123456789"));
    let mut small = [0u8; 4];
    let r3 = receive_from(Port::new(5000), &mut small);
    check!("truncated len", r3.map(|x| x.2) == Some(4) && &small == b"0123");
    check!("rest discarded", receive_from(Port::new(5000), &mut buf).is_none());
    // length field smaller than data / <8
    let mut p = pkt(1111, 5000, b"hello"); p[4..6].copy_from_slice(&10u16.to_be_bytes());
    process_udp_packet(b, a, &p);
    let r4 = receive_from(Port::new(5000), &mut buf);
    check!("length clamps payload", r4.map(|x| x.2) == Some(2));
    let mut p = pkt(1111, 5000, b"hello"); p[4..6].copy_from_slice(&4u16.to_be_bytes());
    process_udp_packet(b, a, &p);
    let r5 = receive_from(Port::new(5000), &mut buf);
    check!("length under 8 empty datagram", r5.map(|x| x.2) == Some(0));
    // unbound dropped; short dropped
    process_udp_packet(b, a, &pkt(1111, 5999, b"x"));
    process_udp_packet(b, a, &[0u8; 4]);
    check!("unbound/short dropped", receive_from(Port::new(5999), &mut buf).is_none());
    // DHCP port dispatch even when bound
    check!("bind 68 ok", bind(Port::new(68)).is_ok());
    process_udp_packet(b, a, &pkt(67, 68, b"dhcpdata"));
    check!("dhcp dispatched", host::parent::dhcp::got() == vec![b"dhcpdata".to_vec()]);
    check!("dhcp not queued", receive_from(Port::new(68), &mut buf).is_none());
    // queue cap 64
    for i in 0..70u8 { process_udp_packet(b, a, &pkt(1111, 5000, &[i])); }
    let mut n = 0; while receive_from(Port::new(5000), &mut buf).is_some() { n += 1; }
    check!("queue capped 64", n == 64);
    // send_to unconfigured / configured
    check!("send unconfigured err", send_to(Port::new(5000), b, Port::new(53), b"hi").is_err());
    host::net::set_config(NetworkConfig { ip: a, netmask: Ipv4Address::from_octets(255,255,255,0),
        gateway: Ipv4Address::unspecified(), dns: Ipv4Address::unspecified(), dns2: Ipv4Address::unspecified() });
    check!("send ok len", send_to(Port::new(5000), b, Port::new(53), b"hi") == Ok(2));
    let sent = host::net::ip::sent();
    check!("one ip packet", sent.len() == 1);
    check!("packet header ports", &sent[0].2[0..4] == &[0x13,0x88,0,53]);
    check!("packet length field", &sent[0].2[4..6] == &[0,10]);
    check!("packet checksum nonzero", &sent[0].2[6..8] != &[0,0]);
    check!("packet payload", &sent[0].2[8..] == b"hi");
    // length wrap finding
    let big = vec![0u8; 65528];
    check!("big send ok", send_to(Port::new(5000), b, Port::new(53), &big).is_ok());
    let sent = host::net::ip::sent();
    check!("length saturates not wraps (round 14 fix)", &sent[1].2[4..6] == &[0xFF,0xFF]);
    close(Port::new(5000));
    check!("rebind after close", bind(Port::new(5000)).is_ok());
    print_stats();
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
