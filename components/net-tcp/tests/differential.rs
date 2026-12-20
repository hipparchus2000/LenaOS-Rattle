// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_tcp {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net-tcp && timeout 60 /tmp/diff-net-tcp
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::net_tcp;
use lib::net_tcp::host;
use lib::net_tcp::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::net::{Ipv4Address, NetworkConfig, Port};
fn cfg() -> NetworkConfig {
    NetworkConfig { ip: Ipv4Address::from_octets(192,168,1,10),
        netmask: Ipv4Address::from_octets(255,255,255,0),
        gateway: Ipv4Address::from_octets(192,168,1,1),
        dns: Ipv4Address::unspecified(), dns2: Ipv4Address::unspecified() }
}
fn seg(src_port: u16, dst_port: u16, seq: u32, ack: u32, flags: u8, payload: &[u8]) -> Vec<u8> {
    let h = TcpHeader { src_port, dst_port, seq, ack, data_offset: 0x50, flags,
        window: 65535, checksum: 0, urgent: 0 };
    let mut p = h.to_bytes().to_vec();
    p.extend_from_slice(payload);
    p
}
fn sent_headers() -> Vec<TcpHeader> {
    host::net::ip::sent().iter().map(|s| TcpHeader::from_bytes(&s.2).unwrap()).collect()
}
fn main() {
    host::net::reset(); host::net::ip::reset(); host::drivers::timer::reset();
    let me = Ipv4Address::from_octets(192,168,1,10);
    let peer = Ipv4Address::from_octets(192,168,1,20);
    let h = TcpHeader { src_port: 1, dst_port: 2, seq: 3, ack: 4, data_offset: 0x50,
        flags: TCP_FLAG_SYN | TCP_FLAG_ACK, window: 100, checksum: 0, urgent: 0 };
    check!("header len", h.header_len() == 20);
    check!("has flag", h.has_flag(TCP_FLAG_SYN) && !h.has_flag(TCP_FLAG_FIN));
    check!("roundtrip", TcpHeader::from_bytes(&h.to_bytes()).map(|x| (x.seq, x.ack, x.flags)) == Some((3, 4, 0x12)));
    check!("short none", TcpHeader::from_bytes(&[0u8;19]).is_none());
    check!("connect unconfigured err", connect(peer, Port::new(80)).is_err());
    host::net::set_config(cfg());
    // Client connect -> SYN, predictable ISN/port.
    let id = connect(peer, Port::new(80)).unwrap();
    check!("ephemeral port 49152", id.local_port == Port::new(49152));
    check!("state synsent", state(id) == Some(TcpState::SynSent));
    let hs = sent_headers();
    check!("syn sent", hs.len() == 1 && hs[0].flags == TCP_FLAG_SYN);
    let isn = hs[0].seq;
    check!("send before established err", send(id, b"x").is_err());
    // SYN-ACK -> Established + ACK.
    process_tcp_packet(peer, me, &seg(80, 49152, 5000, isn + 1, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]));
    check!("established", state(id) == Some(TcpState::Established));
    let hs = sent_headers();
    check!("ack sent ack=5001", hs[hs.len()-1].flags == TCP_FLAG_ACK && hs[hs.len()-1].ack == 5001);
    // Data in order.
    process_tcp_packet(peer, me, &seg(80, 49152, 5001, isn + 1, TCP_FLAG_ACK | TCP_FLAG_PSH, b"hello"));
    let mut buf = [0u8; 64];
    check!("receive hello", receive(id, &mut buf) == Ok(5) && &buf[..5] == b"hello");
    check!("receive drained", receive(id, &mut buf) == Ok(0));
    // Out-of-order dropped, then in-order accepted; duplicate dropped.
    process_tcp_packet(peer, me, &seg(80, 49152, 5011, isn + 1, TCP_FLAG_ACK, b"world"));
    check!("out of order dropped finding", receive(id, &mut buf) == Ok(0));
    process_tcp_packet(peer, me, &seg(80, 49152, 5006, isn + 1, TCP_FLAG_ACK, b" worl"));
    process_tcp_packet(peer, me, &seg(80, 49152, 5011, isn + 1, TCP_FLAG_ACK, b"d"));
    let n = receive(id, &mut buf).unwrap();
    check!("retransmit fills gap", &buf[..n] == b" world");
    process_tcp_packet(peer, me, &seg(80, 49152, 5006, isn + 1, TCP_FLAG_ACK, b" worl"));
    check!("duplicate dropped", receive(id, &mut buf) == Ok(0));
    // Send segmentation 2500 -> 1200/1200/100.
    let before = host::net::ip::sent().len();
    check!("send 2500", send(id, &vec![b'x'; 2500]) == Ok(2500));
    let sent = host::net::ip::sent();
    check!("3 segments", sent.len() == before + 3);
    check!("segment sizes", sent[before].2.len() == 1220 && sent[before+1].2.len() == 1220 && sent[before+2].2.len() == 120);
    let hs = sent_headers();
    check!("segment seqs advance", hs[before+1].seq == hs[before].seq + 1200 && hs[before+2].seq == hs[before].seq + 2400);
    check!("send empty ok", send(id, &[]) == Ok(0));
    // Oversize rx segment ACKed but discarded (finding).
    let big = vec![b'y'; 70000];
    process_tcp_packet(peer, me, &seg(80, 49152, 5012, isn + 1, TCP_FLAG_ACK, &big));
    check!("oversize rx discarded finding", receive(id, &mut buf) == Ok(0));
    let hs = sent_headers();
    check!("oversize rx acked finding", hs[hs.len()-1].ack == 5012 + 70000);
    // Peer FIN: straight to LastAck (finding), then ACK -> Closed+removed.
    process_tcp_packet(peer, me, &seg(80, 49152, 5012 + 70000, isn + 1, TCP_FLAG_FIN | TCP_FLAG_ACK, &[]));
    check!("fin to lastack finding", state(id) == Some(TcpState::LastAck));
    process_tcp_packet(peer, me, &seg(80, 49152, 5013 + 70000, isn + 2, TCP_FLAG_ACK, &[]));
    check!("closed and removed", state(id).is_none());
    check!("receive unknown err", receive(id, &mut buf).is_err());
    check!("close unknown err", close(id).is_err());
    // Unknown connection -> RST; even for an RST segment (finding).
    let before = host::net::ip::sent().len();
    process_tcp_packet(peer, me, &seg(1234, 9999, 77, 88, TCP_FLAG_ACK, b"x"));
    let hs = sent_headers();
    check!("unknown gets rst", host::net::ip::sent().len() == before + 1 && hs[hs.len()-1].flags == TCP_FLAG_RST | TCP_FLAG_ACK);
    check!("rst ack+1 seq0", hs[hs.len()-1].ack == 89 && hs[hs.len()-1].seq == 0);
    process_tcp_packet(peer, me, &seg(1234, 9999, 77, 88, TCP_FLAG_RST, &[]));
    check!("rst answered with rst finding", host::net::ip::sent().len() == before + 2);
    // Listen / accept flow.
    check!("listen ok", listen(Port::new(8080)).is_ok());
    check!("accept none yet", accept(Port::new(8080)).is_none());
    process_tcp_packet(peer, me, &seg(40000, 8080, 9000, 0, TCP_FLAG_SYN, &[]));
    let hs = sent_headers();
    check!("syn-ack sent", hs[hs.len()-1].flags == TCP_FLAG_SYN | TCP_FLAG_ACK && hs[hs.len()-1].ack == 9001);
    check!("accept not yet established", accept(Port::new(8080)).is_none());
    let server_isn = hs[hs.len()-1].seq;
    process_tcp_packet(peer, me, &seg(40000, 8080, 9001, server_isn + 1, TCP_FLAG_ACK, &[]));
    let acc = accept(Port::new(8080)).unwrap();
    check!("accept established", state(acc) == Some(TcpState::Established));
    check!("accept same again finding", accept(Port::new(8080)) == Some(acc));
    check!("established_on lists", established_on(Port::new(8080)) == vec![acc]);
    unlisten(Port::new(8080));
    // Close from Established -> FinWait1, FIN-ACK -> TimeWait.
    check!("close ok", close(acc).is_ok());
    check!("finwait1", state(acc) == Some(TcpState::FinWait1));
    check!("close again err", close(acc).is_err());
    process_tcp_packet(peer, me, &seg(40000, 8080, 9001, server_isn + 2, TCP_FLAG_FIN | TCP_FLAG_ACK, &[]));
    check!("timewait", state(acc) == Some(TcpState::TimeWait));
    // Next connect reaps TimeWait.
    let id2 = connect(peer, Port::new(443)).unwrap();
    check!("timewait reaped on connect", state(acc).is_none());
    check!("next ephemeral port", id2.local_port == Port::new(49153));
    // RST on live connection -> Closed (kept until drained/reaped: rx empty, next packet removes).
    process_tcp_packet(peer, me, &seg(443, 49153, 1, 1, TCP_FLAG_RST, &[]));
    check!("rst closes", state(id2) == Some(TcpState::Closed) || state(id2).is_none());
    print_stats();
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
