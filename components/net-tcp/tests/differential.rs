// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_tcp {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/#\[derive\(Drop\)\]//g; s/ \+ Drop//g; s/ \+ Unconditional//g; s/where fn\(\) -> T: Unconditional//g; s/\.lock\(\)/.lock().unwrap()/g; s/(CONNECTIONS|LISTENING_SOCKETS|NEXT_EPHEMERAL_PORT)\.lock\(\)\.unwrap\(\)/\1.lock()/g; s/\)\)\.lock\(\)\.unwrap\(\)/)).lock()/g; s/^([[:space:]]*)\.lock\(\)\.unwrap\(\)$/\1.lock()/'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-net-tcp && timeout 60 /tmp/diff-net-tcp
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
    // --- Round 25: Jeff boundary + seeded random + type-boundary ---
    // header_len: valid data_offset high nibble 5..15 (20..60),
    // boundaries 4/5/6 and 14/15, type boundaries 0x00/0xFF,
    // halfway 0x80, seeded random u8s.
    let mut rng: u64 = 0x2545F4914F6CDD1D;
    let mut next = move || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
    for off in [0x00u8, 0x40, 0x50, 0x60, 0xE0, 0xF0, 0xFF, 0x80, 0x4F, 0x5F] {
        let hh = TcpHeader { data_offset: off, ..h };
        check!("header_len boundary", hh.header_len() == (((off >> 4) & 0xF) as usize) * 4 && hh.header_len() <= 60);
    }
    for _ in 0..24 {
        let off = (next() & 0xFF) as u8;
        let hh = TcpHeader { data_offset: off, ..h };
        check!("header_len seeded", hh.header_len() == (((off >> 4) & 0xF) as usize) * 4);
    }
    // from_bytes lengths 0/19/20/21 + seeded random roundtrip.
    check!("from_bytes 0/21", TcpHeader::from_bytes(&[]).is_none()
        && TcpHeader::from_bytes(&[7u8; 21]).is_some());
    for _ in 0..16 {
        let hh = TcpHeader { src_port: next() as u16, dst_port: next() as u16,
            seq: next() as u32, ack: next() as u32, data_offset: next() as u8,
            flags: next() as u8, window: next() as u16, checksum: next() as u16,
            urgent: next() as u16 };
        let rt = TcpHeader::from_bytes(&hh.to_bytes()).unwrap();
        check!("roundtrip seeded", rt.src_port == hh.src_port && rt.seq == hh.seq
            && rt.ack == hh.ack && rt.flags == hh.flags && rt.window == hh.window);
    }
    // Checksum vs independent u64 reference: lengths
    // 0/1/2/3, 1199/1200/1201, seeded random, and 200_000
    // bytes of 0xFF (round 25: u32 sum overflowed/panicked).
    fn ref_checksum(hdr: &TcpHeader, src: Ipv4Address, dst: Ipv4Address, data: &[u8]) -> u16 {
        let mut words: Vec<u64> = Vec::new();
        for a in [src.as_bytes(), dst.as_bytes()] {
            words.push(u16::from_be_bytes([a[0], a[1]]) as u64);
            words.push(u16::from_be_bytes([a[2], a[3]]) as u64);
        }
        words.push(6);
        words.push(20 + data.len() as u64);
        let hb = hdr.to_bytes();
        for i in 0..10 { words.push(u16::from_be_bytes([hb[i*2], hb[i*2+1]]) as u64); }
        let mut i = 0;
        while i < data.len() {
            if i + 1 < data.len() { words.push(u16::from_be_bytes([data[i], data[i+1]]) as u64); }
            else { words.push((data[i] as u64) << 8); }
            i += 2;
        }
        let mut sum: u64 = words.iter().sum();
        while (sum >> 16) != 0 { sum = (sum & 0xFFFF) + (sum >> 16); }
        !(sum as u16)
    }
    for len in [0usize, 1, 2, 3, 1199, 1200, 1201] {
        let data: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
        check!("checksum boundary len", h.calculate_checksum(me, peer, &data) == ref_checksum(&h, me, peer, &data));
    }
    for _ in 0..16 {
        let len = (next() % 3000) as usize;
        let data: Vec<u8> = (0..len).map(|_| next() as u8).collect();
        check!("checksum seeded", h.calculate_checksum(me, peer, &data) == ref_checksum(&h, me, peer, &data));
    }
    let big_ff = vec![0xFFu8; 200_000];
    check!("checksum 200k ff no overflow", h.calculate_checksum(me, peer, &big_ff) == ref_checksum(&h, me, peer, &big_ff));
    check!("checksum 200001 odd", h.calculate_checksum(me, peer, &vec![0xFFu8; 200_001]) == ref_checksum(&h, me, peer, &vec![0xFFu8; 200_001]));
    // header_len < 20 dropped (round 25 fix): no RST for an
    // unknown connection, nothing queued on a live one.
    let before = host::net::ip::sent().len();
    let mut bad = seg(1234, 9999, 77, 88, TCP_FLAG_ACK, b"x");
    bad[12] = 0x40; // header_len 16
    process_tcp_packet(peer, me, &bad);
    check!("header_len 16 dropped no rst", host::net::ip::sent().len() == before);
    let mut bad0 = seg(1234, 9999, 77, 88, TCP_FLAG_ACK, b"x");
    bad0[12] = 0x00; // header_len 0
    process_tcp_packet(peer, me, &bad0);
    check!("header_len 0 dropped no rst", host::net::ip::sent().len() == before);
    // Fresh connection: segmentation boundaries 1199/1200/1201,
    // 2400/2401 and seeded random sizes; receive buf 0/1/exact.
    let id3 = connect(peer, Port::new(81)).unwrap();
    let hs = sent_headers();
    let isn3 = hs[hs.len()-1].seq;
    let lp3 = id3.local_port.as_u16();
    process_tcp_packet(peer, me, &seg(81, lp3, 7000, isn3 + 1, TCP_FLAG_SYN | TCP_FLAG_ACK, &[]));
    check!("id3 established", state(id3) == Some(TcpState::Established));
    for len in [1199usize, 1200, 1201, 2400, 2401] {
        let before = host::net::ip::sent().len();
        check!("send boundary len", send(id3, &vec![b'z'; len]) == Ok(len));
        let want = (len + 1199) / 1200;
        check!("send boundary segments", host::net::ip::sent().len() == before + want);
    }
    for _ in 0..8 {
        let len = (next() % 5000) as usize;
        let before = host::net::ip::sent().len();
        check!("send seeded len", send(id3, &vec![b'q'; len]) == Ok(len)
            && host::net::ip::sent().len() == before + (len + 1199) / 1200);
    }
    process_tcp_packet(peer, me, &seg(81, lp3, 7001, isn3 + 1, TCP_FLAG_ACK | TCP_FLAG_PSH, b"abcde"));
    let mut buf0: [u8; 0] = [];
    check!("receive buf0", receive(id3, &mut buf0) == Ok(0));
    let mut buf1 = [0u8; 1];
    check!("receive buf1", receive(id3, &mut buf1) == Ok(1) && buf1[0] == b'a');
    let mut buf4 = [0u8; 4];
    check!("receive exact", receive(id3, &mut buf4) == Ok(4) && &buf4 == b"bcde");
    // Type-boundary ports: listen 0 and 65535, accept none.
    check!("listen port 0/65535", listen(Port::new(0)).is_ok() && listen(Port::new(65535)).is_ok()
        && accept(Port::new(0)).is_none() && accept(Port::new(65535)).is_none());
    unlisten(Port::new(0)); unlisten(Port::new(65535));
    print_stats();
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
