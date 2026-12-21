// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod websocket {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/\.lock()/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-websocket && timeout 60 /tmp/diff-websocket
// Round 25: boundary (limit-1/limit/limit+1) + seeded
// random + storage-type boundary checks (Jeff's method,
// 21 Dec 2026); fixed LCG seed so failures reproduce.
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::websocket;
use lib::websocket::host;
use lib::websocket::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::net::Ipv4Address;
use host::parent::HttpError;
// sha1 digest scripted to 0x00..0x13; accept = base64 of that.
const ACCEPT: &str = "AAECAwQFBgcICQoLDA0ODxAREhM=";
fn handshake(status: &str, extra: &str) -> Vec<u8> {
    format!("{}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n{}\r\n",
        status, ACCEPT, extra).into_bytes()
}
fn frame(fin: bool, opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut f = vec![if fin { 0x80 } else { 0 } | opcode];
    if payload.len() < 126 {
        f.push(payload.len() as u8);
    } else if payload.len() <= 0xFFFF {
        f.push(126);
        f.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        f.push(127);
        f.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    f.extend_from_slice(payload);
    f
}
fn unmask(sent: &[u8]) -> (u8, Vec<u8>) {
    let opcode = sent[0] & 0x0F;
    let mut pos = 2usize;
    let mut len = (sent[1] & 0x7F) as usize;
    if len == 126 { len = u16::from_be_bytes([sent[2], sent[3]]) as usize; pos = 4; }
    else if len == 127 { len = u64::from_be_bytes(sent[2..10].try_into().unwrap()) as usize; pos = 10; }
    let mask = &sent[pos..pos+4];
    let payload: Vec<u8> = sent[pos+4..pos+4+len].iter().enumerate()
        .map(|(i, b)| b ^ mask[i % 4]).collect();
    (opcode, payload)
}
fn reset_all() {
    host::net::socket::reset(); host::net::tcp::reset(); host::tls::reset();
    host::crypto_rng::reset(); host::crypto::sha1::reset();
    host::drivers::timer::reset(); host::platform::permissions::reset();
    host::parent::reset();
    host::parent::set_verdict(Some(Ipv4Address::from_octets(93,184,216,34)));
    let mut digest = [0u8; 20];
    for i in 0..20 { digest[i] = i as u8; }
    host::crypto::sha1::set_digest(digest);
    host::crypto_rng::script(&[0x0102030405060708, 0x1112131415161718]);
}
fn connect_ok() -> WsStream {
    host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", ""));
    WsStream::connect("ws://example.com/chat?room=1", &[], None, None).unwrap()
}
fn main() {
    reset_all();
    check!("bad scheme", matches!(WsStream::connect("http://example.com/", &[], None, None), Err(HttpError::InvalidUrl)));
    check!("empty host", matches!(WsStream::connect("ws:///path", &[], None, None), Err(HttpError::InvalidUrl)));
    host::parent::set_verdict(None);
    check!("dns fail", matches!(WsStream::connect("ws://example.com/", &[], None, None), Err(HttpError::ConnectionFailed)));
    host::parent::set_verdict(Some(Ipv4Address::from_octets(93,184,216,34)));
    // Permissions gate before DNS/connect; record with 0 bytes.
    let principal = host::platform::permissions::Principal { name: "app".to_string() };
    host::platform::permissions::set_check_fail(true);
    check!("permission denied", WsStream::connect("ws://example.com/", &[], None, Some(&principal)).is_err());
    host::platform::permissions::set_check_fail(false);
    host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", "Sec-WebSocket-Protocol: chat\r\n"));
    let mut ws = WsStream::connect("ws://example.com:8080/chat?room=1",
        &["chat".to_string(), "super".to_string()], Some("https://example.com"), Some(&principal)).unwrap();
    check!("protocol negotiated", ws.protocol == "chat");
    check!("recorded 0 bytes finding", host::platform::permissions::recorded() == vec![("example.com".to_string(), 0)]);
    let req = String::from_utf8(host::net::socket::sent()[0].clone()).unwrap();
    check!("request line", req.starts_with("GET /chat?room=1 HTTP/1.1\r\n"));
    check!("host header with port", req.contains("Host: example.com:8080\r\n"));
    check!("protocol offer", req.contains("Sec-WebSocket-Protocol: chat, super\r\n"));
    check!("origin header", req.contains("Origin: https://example.com\r\n"));
    check!("key header present", req.contains("Sec-WebSocket-Key: "));
    check!("sha1 input guid", host::crypto::sha1::inputs()[0].ends_with(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"));
    // send_text masked frame; rng script for mask.
    host::crypto_rng::script(&[0xAABBCCDD00000000]);
    ws.send_text("hi").unwrap();
    let sent = host::net::socket::sent();
    let (op, payload) = unmask(&sent[sent.len()-1]);
    check!("send_text frame", op == 1 && payload == b"hi");
    check!("client frame masked", sent[sent.len()-1][1] & 0x80 != 0);
    host::crypto_rng::script(&[0x0102030400000000]);
    ws.send_binary(&vec![7u8; 200]).unwrap();
    let sent = host::net::socket::sent();
    let (op, payload) = unmask(&sent[sent.len()-1]);
    check!("send_binary 126 len", op == 2 && payload.len() == 200 && sent[sent.len()-1][1] & 0x7F == 126);
    // Incoming text/binary/fragmented/ping.
    host::net::tcp::queue_rx(&frame(true, 1, b"hello"));
    check!("poll text", ws.poll_message() == Some(WsMessage::Text("hello".to_string())));
    host::net::tcp::queue_rx(&frame(false, 1, b"fra"));
    host::net::tcp::queue_rx(&frame(true, 0, b"g"));
    // Both fragments already buffered: first poll reassembles.
    check!("poll fragmented", ws.poll_message() == Some(WsMessage::Text("frag".to_string())));
    host::net::tcp::queue_rx(&frame(true, 2, &[1,2,3]));
    check!("poll binary", ws.poll_message() == Some(WsMessage::Binary(vec![1,2,3])));
    let before = host::net::socket::sent().len();
    host::crypto_rng::script(&[0x0506070800000000]);
    host::net::tcp::queue_rx(&frame(true, 9, b"pingdata"));
    host::net::tcp::queue_rx(&frame(true, 1, b"after"));
    check!("ping then text", ws.poll_message() == Some(WsMessage::Text("after".to_string())));
    let sent = host::net::socket::sent();
    check!("pong sent", sent.len() == before + 1 && unmask(&sent[sent.len()-1]) == (10, b"pingdata".to_vec()));
    check!("poll empty none", ws.poll_message().is_none());
    // Protocol errors.
    host::net::tcp::queue_rx(&[0x81, 0x82, 0, 0, 0, 0, b'x', b'y']); // masked server frame
    check!("masked server frame failed", ws.poll_message() == Some(WsMessage::Failed));
    check!("poll after done none", ws.poll_message().is_none());
    check!("socket closed on shutdown", !host::net::socket::closed().is_empty());
    // Fresh stream: invalid UTF-8, continuation w/o frag, unknown opcode, close echo.
    reset_all();
    let mut ws = connect_ok();
    host::net::tcp::queue_rx(&frame(true, 1, &[0xFF, 0xFE]));
    check!("invalid utf8 failed", ws.poll_message() == Some(WsMessage::Failed));
    reset_all();
    let mut ws = connect_ok();
    host::net::tcp::queue_rx(&frame(true, 0, b"orphan"));
    check!("orphan continuation failed", ws.poll_message() == Some(WsMessage::Failed));
    reset_all();
    let mut ws = connect_ok();
    host::net::tcp::queue_rx(&frame(true, 3, b"x"));
    check!("unknown opcode failed", ws.poll_message() == Some(WsMessage::Failed));
    reset_all();
    let mut ws = connect_ok();
    host::crypto_rng::script(&[0x090A0B0C00000000]);
    host::net::tcp::queue_rx(&frame(true, 8, &[0x03, 0xE8, b'b', b'y', b'e']));
    check!("close received", ws.poll_message() == Some(WsMessage::Close(1000, "bye".to_string())));
    let sent = host::net::socket::sent();
    check!("close echoed", unmask(&sent[sent.len()-1]).0 == 8);
    // 1-byte close payload -> protocol error (round 25).
    reset_all();
    let mut ws = connect_ok();
    host::crypto_rng::script(&[0x090A0B0C00000000]);
    host::net::tcp::queue_rx(&frame(true, 8, &[0x03]));
    check!("1-byte close failed r25", ws.poll_message() == Some(WsMessage::Failed));
    // Client close once; send after close refused (r25); EOF completes.
    reset_all();
    let mut ws = connect_ok();
    host::crypto_rng::script(&[0x0101010100000000, 0x0202020200000000]);
    ws.close(1000, "done");
    ws.close(1000, "again");
    let sent = host::net::socket::sent();
    let closes = sent.iter().filter(|s| s[0] & 0x0F == 8).count();
    check!("close sent once", closes == 1);
    check!("close payload code+reason", unmask(&sent[sent.len()-1]).1 == vec![0x03, 0xE8, b'd', b'o', b'n', b'e']);
    host::crypto_rng::script(&[0x0303030300000000]);
    check!("send after close refused r25", ws.send_text("late").is_err() && ws.send_binary(b"late").is_err());
    host::net::tcp::set_state(Some(host::net::tcp::TcpState::Closed));
    check!("eof after close is close 1005", ws.poll_message() == Some(WsMessage::Close(1005, String::new())));
    // EOF without close -> Failed.
    reset_all();
    let mut ws = connect_ok();
    host::net::tcp::set_state(None);
    check!("eof failed", ws.poll_message() == Some(WsMessage::Failed));
    // Handshake rejections / findings.
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 404 Not Found", ""));
    check!("404 rejected", matches!(WsStream::connect("ws://example.com/", &[], None, None), Err(HttpError::InvalidResponse)));
    reset_all();
    host::net::socket::queue_recv(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: bogus\r\n\r\n".to_vec());
    check!("bad accept rejected", WsStream::connect("ws://example.com/", &[], None, None).is_err());
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 404 error 101", ""));
    check!("status contains 101 rejected r25", WsStream::connect("ws://example.com/", &[], None, None).is_err());
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", "Sec-WebSocket-Protocol: unsolicited\r\n"));
    check!("unsolicited protocol rejected r25", WsStream::connect("ws://example.com/", &[], None, None).is_err());
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", "Sec-WebSocket-Protocol: nope\r\n"));
    check!("unoffered protocol rejected", WsStream::connect("ws://example.com/", &["chat".to_string()], None, None).is_err());
    // CRLF injection via origin/protocol/URL rejected (r25).
    reset_all();
    check!("origin crlf rejected r25", WsStream::connect("ws://example.com/", &[], Some("https://x\r\nInjected: 1"), None).is_err());
    check!("protocol crlf rejected r25", WsStream::connect("ws://example.com/", &["chat\r\nInjected: 1".to_string()], None, None).is_err());
    check!("url crlf rejected r25", matches!(WsStream::connect("ws://example.com/\r\nInjected: 1", &[], None, None), Err(HttpError::InvalidUrl)));
    check!("url space rejected r25", matches!(WsStream::connect("ws://exa mple.com/", &[], None, None), Err(HttpError::InvalidUrl)));
    // wss via TLS boundary.
    reset_all();
    host::tls::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", ""));
    let mut ws = WsStream::connect("wss://example.com/secure", &[], None, None).unwrap();
    check!("tls connected 443", host::tls::connected()[0].2 == 443);
    host::tls::queue_try(frame(true, 1, b"secure hello"));
    check!("tls poll text", ws.poll_message() == Some(WsMessage::Text("secure hello".to_string())));

    // ---- Round 25: Jeff boundary + seeded random +
    // type-boundary checks. Ports are u16: 0, 80/443
    // defaults, 65535 ok, 65536 (type max+1) invalid.
    for (url, ok) in [("ws://example.com:0/", true),
                      ("ws://example.com:1/", true),
                      ("ws://example.com:79/", true),
                      ("ws://example.com:80/", true),
                      ("ws://example.com:81/", true),
                      ("ws://example.com:65534/", true),
                      ("ws://example.com:65535/", true),
                      ("ws://example.com:65536/", false),
                      ("ws://example.com:99999/", false),
                      ("ws://example.com:/", true),
                      ("ws://user@example.com/", true),
                      ("ws://example.com/path#frag", true)] {
        reset_all();
        host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", ""));
        check!("port boundary", WsStream::connect(url, &[], None, None).is_ok() == ok);
    }
    // Duplicate Accept / missing Connection rejected;
    // "keep-alive, Upgrade" accepted.
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols",
        &format!("Sec-WebSocket-Accept: {}\r\n", ACCEPT)));
    check!("duplicate accept rejected r25", WsStream::connect("ws://example.com/", &[], None, None).is_err());
    reset_all();
    host::net::socket::queue_recv(format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nSec-WebSocket-Accept: {}\r\n\r\n", ACCEPT).into_bytes());
    check!("missing connection rejected r25", WsStream::connect("ws://example.com/", &[], None, None).is_err());
    reset_all();
    host::net::socket::queue_recv(format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: keep-alive, Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n", ACCEPT).into_bytes());
    check!("connection list accepted", WsStream::connect("ws://example.com/", &[], None, None).is_ok());
    // Partial frame: poll returns None (was: hang forever,
    // reproduced with timeout before the fix), then the
    // rest arrives and the message completes.
    reset_all();
    let mut ws = connect_ok();
    host::net::tcp::queue_rx(&[0x81, 0x05, b'h', b'e']);
    check!("partial frame poll none r25", ws.poll_message().is_none());
    host::net::tcp::queue_rx(b"hello"[2..].as_ref());
    check!("partial frame completes", ws.poll_message() == Some(WsMessage::Text("hello".to_string())));
    // Ping flood: at most 1024 frames per poll.
    reset_all();
    let mut ws = connect_ok();
    let mut flood = Vec::new();
    for _ in 0..1025 { flood.extend_from_slice(&frame(true, 9, b"p")); }
    flood.extend_from_slice(&frame(true, 1, b"end"));
    host::net::tcp::queue_rx(&flood);
    check!("ping flood capped r25", ws.poll_message().is_none());
    check!("ping flood then text", ws.poll_message() == Some(WsMessage::Text("end".to_string())));
    // Send payload length boundaries: 125/126 (short/ext16),
    // 65535/65536 (ext16/ext64), plus 0/1/127.
    reset_all();
    let mut ws = connect_ok();
    for n in [0usize, 1, 124, 125, 126, 127, 65534, 65535, 65536, 65537] {
        let data = vec![0xA5u8; n];
        ws.send_binary(&data).unwrap();
        let sent = host::net::socket::sent();
        let (op, payload) = unmask(&sent[sent.len()-1]);
        let marker = sent[sent.len()-1][1] & 0x7F;
        let want = if n < 126 { n as u8 } else if n <= 0xFFFF { 126 } else { 127 };
        check!("send length boundary", op == 2 && payload == data && marker == want);
    }
    // Incoming length boundaries.
    for n in [0usize, 1, 125, 126, 127, 65535, 65536] {
        host::net::tcp::queue_rx(&frame(true, 2, &vec![0x5Au8; n]));
        check!("recv length boundary", ws.poll_message() == Some(WsMessage::Binary(vec![0x5Au8; n])));
    }
    // Close code type boundaries (u16: 0, 1005, 65535) and
    // reason truncation at 123 (122/123/124/300).
    for (code, reason, want_len) in [(0u16, "", 2usize), (1005, "x", 0),
                                     (65535, "", 2), (1000, &"r".repeat(122), 124),
                                     (1000, &"r".repeat(123), 125),
                                     (1000, &"r".repeat(124), 125),
                                     (1000, &"r".repeat(300), 125)] {
        reset_all();
        let mut ws = connect_ok();
        ws.close(code, reason);
        let sent = host::net::socket::sent();
        let (op, payload) = unmask(&sent[sent.len()-1]);
        check!("close boundary", op == 8 && payload.len() == want_len
            && (want_len < 2 || u16::from_be_bytes([payload[0], payload[1]]) == code));
    }
    // Seeded random (fixed LCG): payloads across the good
    // range, send + receive round-trip.
    reset_all();
    let mut ws = connect_ok();
    let mut seed = 0x2545F4914F6CDD1Du64;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407); (seed >> 33) as u32 };
    for _ in 0..24 {
        let n = (rnd() % 700) as usize;
        let data: Vec<u8> = (0..n).map(|_| (rnd() & 0xff) as u8).collect();
        ws.send_binary(&data).unwrap();
        let sent = host::net::socket::sent();
        check!("seeded send roundtrip", unmask(&sent[sent.len()-1]) == (2, data.clone()));
        host::net::tcp::queue_rx(&frame(true, 2, &data));
        check!("seeded recv roundtrip", ws.poll_message() == Some(WsMessage::Binary(data)));
    }
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
