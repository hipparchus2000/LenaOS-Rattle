// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod websocket {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-websocket && timeout 60 /tmp/diff-websocket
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
    format!("{}\r\nUpgrade: websocket\r\nSec-WebSocket-Accept: {}\r\n{}\r\n",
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
    // 1-byte close payload -> 1005 (finding).
    reset_all();
    let mut ws = connect_ok();
    host::crypto_rng::script(&[0x090A0B0C00000000]);
    host::net::tcp::queue_rx(&frame(true, 8, &[0x03]));
    check!("1-byte close 1005 finding", ws.poll_message() == Some(WsMessage::Close(1005, String::new())));
    // Client close once; send after close still sends (finding); EOF completes.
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
    check!("send after close still sends finding", ws.send_text("late").is_ok());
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
    host::net::socket::queue_recv(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nSec-WebSocket-Accept: bogus\r\n\r\n".to_vec());
    check!("bad accept rejected", WsStream::connect("ws://example.com/", &[], None, None).is_err());
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 404 error 101", ""));
    check!("status contains 101 passes finding", WsStream::connect("ws://example.com/", &[], None, None).is_ok());
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", "Sec-WebSocket-Protocol: unsolicited\r\n"));
    let ws = WsStream::connect("ws://example.com/", &[], None, None).unwrap();
    check!("unsolicited protocol ignored finding", ws.protocol.is_empty());
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", "Sec-WebSocket-Protocol: nope\r\n"));
    check!("unoffered protocol rejected", WsStream::connect("ws://example.com/", &["chat".to_string()], None, None).is_err());
    // CRLF injection via origin (finding).
    reset_all();
    host::net::socket::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", ""));
    let _ws = WsStream::connect("ws://example.com/", &[], Some("https://x\r\nInjected: 1"), None).unwrap();
    let req = String::from_utf8(host::net::socket::sent()[0].clone()).unwrap();
    check!("origin crlf injection finding", req.contains("\r\nInjected: 1\r\n"));
    // wss via TLS boundary.
    reset_all();
    host::tls::queue_recv(handshake("HTTP/1.1 101 Switching Protocols", ""));
    let mut ws = WsStream::connect("wss://example.com/secure", &[], None, None).unwrap();
    check!("tls connected 443", host::tls::connected()[0].2 == 443);
    host::tls::queue_try(frame(true, 1, b"secure hello"));
    check!("tls poll text", ws.poll_message() == Some(WsMessage::Text("secure hello".to_string())));
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
