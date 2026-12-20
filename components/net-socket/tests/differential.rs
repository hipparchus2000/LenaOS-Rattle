// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global socket table shared, fds monotonic.
//   { echo 'pub mod net_socket {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net-socket && timeout 60 /tmp/diff-net-socket
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::net_socket;
use lib::net_socket::host;
use lib::net_socket::*;
use host::net::Port;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn ip(a: u8, b: u8, c: u8, d: u8) -> host::net::Ipv4Address {
    host::net::Ipv4Address::from_octets(a, b, c, d)
}
fn main() {
    host::net::tcp::reset(); host::net::udp::reset();
    host::drivers::timer::reset(); host::net::reset_polls();
    let any = ip(0, 0, 0, 0);

    // Finding: nonsensical combos accepted.
    let weird = socket(SocketDomain::Inet6, SocketType::Stream, SocketProtocol::Udp);
    check!("inet6+udp-proto stream accepted finding", weird.is_ok());
    check!("first fd 3", weird == Ok(3));
    let s = get_socket(3).unwrap();
    check!("snapshot fields", s.domain == SocketDomain::Inet6
        && s.state == SocketState::Created && s.rx_buffer.is_empty()
        && !s.non_blocking && s.tcp_id.is_none());
    check!("get unknown none", get_socket(999).is_none());
    check!("bind unknown", bind(999, any, Port::new(1)).err()
        == Some(NetError::InvalidSocket));

    // UDP: bind, sendto, recvfrom, connected-send needs bind.
    let u = socket(SocketDomain::Inet, SocketType::Dgram, SocketProtocol::Udp).unwrap();
    check!("udp fd 4", u == 4);
    check!("udp sendto unbound", sendto(u, b"x", 0, ip(8, 8, 8, 8), Port::new(53)).err()
        == Some(NetError::NotBound));
    check!("udp connect unbound ok", connect(u, ip(8, 8, 8, 8), Port::new(53)).is_ok());
    // Finding: connected UDP still cannot send (no ephemeral port).
    check!("udp connected send unbound finding", send(u, b"query", 0).err()
        == Some(NetError::NotBound));
    // State is now Connected, so bind is refused: socket is stuck.
    check!("udp bind after connect invalid state finding",
        bind(u, any, Port::new(5353)).err() == Some(NetError::InvalidState));

    let u2 = socket(SocketDomain::Inet, SocketType::Dgram, SocketProtocol::Udp).unwrap();
    check!("udp bind", bind(u2, any, Port::new(5353)).is_ok());
    check!("udp bind recorded", host::net::udp::binds() == vec![5353]);
    check!("udp rebind invalid", bind(u2, any, Port::new(5354)).err()
        == Some(NetError::InvalidState));
    check!("udp listen not supported", listen(u2, 5).err()
        == Some(NetError::NotSupported));
    check!("udp sendto", sendto(u2, b"query", 0, ip(8, 8, 8, 8), Port::new(53))
        == Ok(5));
    check!("udp sent recorded", host::net::udp::sent()
        == vec![(5353, ip(8, 8, 8, 8), 53, b"query".to_vec())]);
    let mut buf = [0u8; 64];
    check!("udp recv empty wouldblock", recv(u2, &mut buf, 0).err()
        == Some(NetError::WouldBlock));
    host::net::udp::queue_recv(ip(8, 8, 8, 8), Port::new(53), b"answer");
    let (n, from, fport) = recvfrom(u2, &mut buf, 0).unwrap();
    check!("udp recvfrom", n == 6 && &buf[..6] == b"answer"
        && from == ip(8, 8, 8, 8) && fport.as_u16() == 53);
    host::net::udp::set_bind_fail(true);
    let u3 = socket(SocketDomain::Inet, SocketType::Dgram, SocketProtocol::Udp).unwrap();
    check!("udp bind in use", bind(u3, any, Port::new(5353)).err()
        == Some(NetError::AddressInUse));
    host::net::udp::set_bind_fail(false);

    // TCP server: bind (no tcp edge), listen, accept.
    let srv = socket(SocketDomain::Inet, SocketType::Stream, SocketProtocol::Tcp).unwrap();
    check!("tcp listen unbound invalid", listen(srv, 5).err()
        == Some(NetError::InvalidState));
    check!("tcp bind", bind(srv, any, Port::new(8080)).is_ok());
    check!("tcp bind no edge", host::net::tcp::listens().is_empty());
    check!("accept not listening", accept(srv).err() == Some(NetError::InvalidState));
    check!("tcp listen", listen(srv, 5).is_ok());
    check!("listen recorded", host::net::tcp::listens() == vec![8080]);
    check!("accept wouldblock", accept(srv).err() == Some(NetError::WouldBlock));
    host::net::tcp::queue_accept(host::net::tcp::ConnectionId {
        local_addr: ip(192, 168, 1, 2), local_port: Port::new(8080),
        remote_addr: ip(10, 0, 0, 9), remote_port: Port::new(40000),
    });
    let conn = accept(srv).unwrap();
    let cs = get_socket(conn).unwrap();
    check!("accepted socket", cs.state == SocketState::Connected
        && cs.remote_addr == Some(ip(10, 0, 0, 9))
        && cs.remote_port.map(|p| p.as_u16()) == Some(40000)
        && cs.tcp_id.is_some());
    check!("tcp_id accessor", tcp_id(conn).is_some() && tcp_id(u2).is_none()
        && tcp_id(999).is_none());

    // TCP client connect: established immediately via stub state.
    host::net::tcp::set_state(Some(host::net::tcp::TcpState::Established));
    let cli = socket(SocketDomain::Inet, SocketType::Stream, SocketProtocol::Tcp).unwrap();
    check!("tcp connect", connect(cli, ip(93, 184, 216, 34), Port::new(80)).is_ok());
    let clis = get_socket(cli).unwrap();
    check!("client connected local port from conn",
        clis.state == SocketState::Connected
        && clis.local_port.map(|p| p.as_u16()) == Some(49152));
    check!("tcp send", send(cli, b"GET /", 0) == Ok(5));
    check!("tcp sent recorded", host::net::tcp::sent() == b"GET /".to_vec());
    host::net::tcp::queue_recv(b"HTTP/1.1 200");
    let n = recv(cli, &mut buf, 0).unwrap();
    check!("tcp recv", n == 12 && &buf[..12] == b"HTTP/1.1 200");
    // Empty buffer + closing state = EOF Ok(0).
    host::net::tcp::set_state(Some(host::net::tcp::TcpState::CloseWait));
    check!("tcp recv eof", recv(cli, &mut buf, 0) == Ok(0));
    // Empty buffer + established = wait loop until 10s timeout.
    host::net::tcp::set_state(Some(host::net::tcp::TcpState::Established));
    host::drivers::timer::set_elapsed(0);
    check!("tcp recv timeout wouldblock", recv(cli, &mut buf, 0).err()
        == Some(NetError::WouldBlock));
    check!("recv pumped poll", host::net::polls() > 0);
    check!("recv slept in 10ms steps",
        host::drivers::timer::sleeps().iter().all(|&s| s == 10));

    // Connect refused by edge, and connect timeout (state never
    // established): both ConnectionRefused; second leaks tcp conn
    // (no close recorded — finding).
    host::net::tcp::set_connect_fail(true);
    let c2 = socket(SocketDomain::Inet, SocketType::Stream, SocketProtocol::Tcp).unwrap();
    check!("connect refused", connect(c2, ip(1, 2, 3, 4), Port::new(9)).err()
        == Some(NetError::ConnectionRefused));
    host::net::tcp::set_connect_fail(false);
    host::net::tcp::set_state(Some(host::net::tcp::TcpState::SynSent));
    host::drivers::timer::set_elapsed(0);
    let closes_before = host::net::tcp::closes();
    let c3 = socket(SocketDomain::Inet, SocketType::Stream, SocketProtocol::Tcp).unwrap();
    check!("connect timeout refused", connect(c3, ip(1, 2, 3, 4), Port::new(9)).err()
        == Some(NetError::ConnectionRefused));
    check!("connect timeout leaks conn finding",
        host::net::tcp::closes() == closes_before);
    check!("timed-out socket still created",
        get_socket(c3).map(|s| s.state) == Some(SocketState::Created));

    // Send on unconnected stream, sendto on stream.
    check!("send unconnected", send(c3, b"x", 0).err() == Some(NetError::NotConnected));
    check!("sendto stream not supported",
        sendto(cli, b"x", 0, ip(1, 1, 1, 1), Port::new(1)).err()
            == Some(NetError::NotSupported));
    check!("recvfrom stream not supported", recvfrom(cli, &mut buf, 0).err()
        == Some(NetError::NotSupported));

    // Finding: print_sockets panics (copy_from_slice of the 15-byte
    // address format into a 16-byte buffer) once any socket has a
    // local/remote port.
    let panicked = std::panic::catch_unwind(print_sockets).is_err();
    check!("print_sockets panics with bound socket finding", panicked);
    // Close semantics: unknown and double close are Ok (finding);
    // fds are never reused.
    check!("close unknown ok finding", close(999).is_ok());
    check!("close udp", close(u2).is_ok());
    check!("udp close edge", host::net::udp::closes() == vec![5353]);
    check!("double close ok finding", close(u2).is_ok());
    check!("closed socket gone", get_socket(u2).is_none());
    let after = socket(SocketDomain::Inet, SocketType::Dgram, SocketProtocol::Udp).unwrap();
    check!("fd not reused finding", after > conn && after != u2);
    check!("close tcp", close(cli).is_ok());
    check!("tcp close edge", host::net::tcp::closes() == closes_before + 1);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
