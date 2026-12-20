// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: scripted host edges shared. Host crypto stubs
// are consistent transforms (not the real algorithms), so the
// test scripts a peer using the same stub edges and exercises the
// handshake/record logic in this file end to end.
//   { echo 'pub mod tls_client {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-tls-client && timeout 60 /tmp/diff-tls-client
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::tls_client;
use lib::tls_client::host;
use lib::tls_client::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

fn reset_all() {
    host::crypto::rng::reset();
    host::net::socket::reset(); host::net::dns::reset();
    host::net::tcp::reset(); host::drivers::timer::reset();
    host::x509::reset(); host::platform::revocation::reset();
}
fn u24(len: usize) -> [u8; 3] {
    [((len >> 16) & 0xff) as u8, ((len >> 8) & 0xff) as u8, (len & 0xff) as u8]
}
fn hs_msg(t: u8, body: &[u8]) -> Vec<u8> {
    let mut m = vec![t];
    m.extend_from_slice(&u24(body.len()));
    m.extend_from_slice(body);
    m
}
fn record(ct: u8, frag: &[u8]) -> Vec<u8> {
    let mut r = vec![ct, 0x03, 0x03, (frag.len() >> 8) as u8, frag.len() as u8];
    r.extend_from_slice(frag);
    r
}
fn server_hello(share: [u8; 32], suite: u16, version_ok: bool, hrr: bool) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&0x0303u16.to_be_bytes());
    if hrr {
        body.extend_from_slice(&[
            0xCF, 0x21, 0xAD, 0x74, 0xE5, 0x9C, 0x61, 0x11, 0xBE, 0x1D, 0x8C, 0x02,
            0x1E, 0x65, 0xB8, 0x91, 0xC2, 0xA2, 0x11, 0x16, 0x7A, 0xBB, 0x8C, 0x5E,
            0x07, 0x9E, 0x09, 0xE2, 0xC8, 0xA8, 0x33, 0x9C,
        ]);
    } else {
        body.extend_from_slice(&[0x42u8; 32]);
    }
    body.push(0); // session id
    body.extend_from_slice(&suite.to_be_bytes());
    body.push(0); // compression
    let mut exts = Vec::new();
    if version_ok {
        exts.extend_from_slice(&0x002bu16.to_be_bytes());
        exts.extend_from_slice(&2u16.to_be_bytes());
        exts.extend_from_slice(&0x0304u16.to_be_bytes());
    }
    exts.extend_from_slice(&0x0033u16.to_be_bytes());
    exts.extend_from_slice(&36u16.to_be_bytes());
    exts.extend_from_slice(&0x001du16.to_be_bytes());
    exts.extend_from_slice(&32u16.to_be_bytes());
    exts.extend_from_slice(&share);
    body.extend_from_slice(&(exts.len() as u16).to_be_bytes());
    body.extend_from_slice(&exts);
    body
}
struct Keys { key: [u8; 32], iv: [u8; 12] }
fn expand_keys(secret: &[u8; 32]) -> Keys {
    let k = host::crypto::hkdf::expand_label(secret, host::crypto::hkdf::labels::KEY, &[], 32);
    let v = host::crypto::hkdf::expand_label(secret, host::crypto::hkdf::labels::IV, &[], 12);
    let mut key = [0u8; 32]; key.copy_from_slice(&k);
    let mut iv = [0u8; 12]; iv.copy_from_slice(&v);
    Keys { key, iv }
}
fn encrypt_record(keys: &Keys, seq: u64, inner_type: u8, plain: &[u8]) -> Vec<u8> {
    let mut inner = plain.to_vec();
    inner.push(inner_type);
    let mut nonce = keys.iv;
    let sb = seq.to_be_bytes();
    for i in 0..8 { nonce[4 + i] ^= sb[i]; }
    let aad = [23u8, 0x03, 0x03, ((inner.len() + 16) >> 8) as u8, (inner.len() + 16) as u8];
    let tag = host::crypto::chacha20::ChaCha20Poly1305::encrypt_in_place(
        &keys.key, &nonce, &aad, &mut inner);
    inner.extend_from_slice(&tag);
    record(23, &inner)
}
fn cert_message(ocsp: Option<&[u8]>) -> Vec<u8> {
    let mut entries = Vec::new();
    // Leaf entry, optionally with status_request extension.
    entries.extend_from_slice(&u24(4));
    entries.extend_from_slice(b"leaf");
    if let Some(ocsp) = ocsp {
        let mut ext = Vec::new();
        ext.extend_from_slice(&5u16.to_be_bytes());
        ext.extend_from_slice(&((4 + ocsp.len()) as u16).to_be_bytes());
        ext.push(1);
        ext.extend_from_slice(&u24(ocsp.len()));
        ext.extend_from_slice(ocsp);
        entries.extend_from_slice(&(ext.len() as u16).to_be_bytes());
        entries.extend_from_slice(&ext);
    } else {
        entries.extend_from_slice(&0u16.to_be_bytes());
    }
    entries.extend_from_slice(&u24(10));
    entries.extend_from_slice(b"issuer-der");
    entries.extend_from_slice(&0u16.to_be_bytes());
    let mut body = vec![0u8];
    body.extend_from_slice(&u24(entries.len()));
    body.extend_from_slice(&entries);
    body
}
/// Script a full server flight. Returns wire bytes to queue on the
/// socket stub. `finished_ok` corrupts the Finished MAC when false;
/// `app_data` is sent as one application record after the flight.
fn server_flight(ocsp: Option<&[u8]>, finished_ok: bool, app_data: &[u8]) -> Vec<u8> {
    // Replicate the ClientHello the client will send (deterministic
    // rng stub + keypair stub), then reset rng for the real run.
    host::crypto::rng::reset();
    let mut probe = TlsConnection::new();
    let ch = probe.generate_client_hello("example.com");
    host::crypto::rng::reset();

    let share = [0xABu8; 32];
    let sh_body = server_hello(share, 0x1303, true, false);
    let sh = hs_msg(2, &sh_body);
    let mut transcript = ch.clone();
    transcript.extend_from_slice(&sh);

    let shared = host::crypto::x25519::shared_secret(&[7u8; 32], &share);
    let early = host::crypto::hkdf::extract(&[0u8; 32], &[0u8; 32]);
    let derived = host::crypto::hkdf::derive_secret(
        &early, host::crypto::hkdf::labels::DERIVED, &[]);
    let hs_secret = host::crypto::hkdf::extract(&derived, &shared);
    let shts = host::crypto::hkdf::derive_secret(
        &hs_secret, host::crypto::hkdf::labels::SERVER_HANDSHAKE_TRAFFIC, &transcript);
    let hs_keys = expand_keys(&shts);

    let ee = hs_msg(8, &[0, 0]);
    let cert = hs_msg(11, &cert_message(ocsp));
    let mut cv_body = Vec::new();
    cv_body.extend_from_slice(&0x0804u16.to_be_bytes());
    cv_body.extend_from_slice(&4u16.to_be_bytes());
    cv_body.extend_from_slice(b"sig!");
    let cv = hs_msg(15, &cv_body);

    let mut t2 = transcript.clone();
    t2.extend_from_slice(&ee);
    t2.extend_from_slice(&cert);
    t2.extend_from_slice(&cv);
    let fin_key_v = host::crypto::hkdf::expand_label(
        &shts, host::crypto::hkdf::labels::FINISHED, &[], 32);
    let mut fin_key = [0u8; 32];
    fin_key.copy_from_slice(&fin_key_v);
    let mut verify = host::crypto::sha256::hmac(
        &fin_key, &host::crypto::sha256::hash(&t2));
    if !finished_ok { verify[0] ^= 1; }
    let fin = hs_msg(20, &verify);

    let mut wire = record(22, &sh);
    // ChangeCipherSpec in the middle: must be skipped.
    wire.extend_from_slice(&record(20, &[1]));
    let mut seq = 0u64;
    for msg in [&ee, &cert, &cv, &fin] {
        wire.extend_from_slice(&encrypt_record(&hs_keys, seq, 22, msg));
        seq += 1;
    }
    if !app_data.is_empty() {
        let mut t3 = t2.clone();
        t3.extend_from_slice(&fin);
        let derived2 = host::crypto::hkdf::derive_secret(
            &hs_secret, host::crypto::hkdf::labels::DERIVED, &[]);
        let master = host::crypto::hkdf::extract(&derived2, &[0u8; 32]);
        let saps = host::crypto::hkdf::derive_secret(
            &master, host::crypto::hkdf::labels::SERVER_APPLICATION_TRAFFIC, &t3);
        let app_keys = expand_keys(&saps);
        wire.extend_from_slice(&encrypt_record(&app_keys, 0, 23, app_data));
    }
    wire
}
fn ip() -> host::net::Ipv4Address { host::net::Ipv4Address::new([93, 184, 216, 34]) }

fn main() {
    reset_all();
    init();
    check!("now_unix from timer edge", now_unix() == Some(1_700_000_000));
    host::drivers::timer::set_wall(None);
    check!("now_unix none", now_unix().is_none());
    host::drivers::timer::set_wall(Some(1_700_000_000));

    // ClientHello structure.
    let mut conn = TlsConnection::new();
    check!("initial state", conn.state() == TlsState::Initial
        && conn.cipher_suite().is_none() && conn.server_name().is_empty());
    let hello = conn.generate_client_hello("example.com");
    check!("hello type/len", hello[0] == 1
        && ((hello[1] as usize) << 16 | (hello[2] as usize) << 8 | hello[3] as usize)
            == hello.len() - 4);
    check!("hello state/name", conn.state() == TlsState::ClientHelloSent
        && conn.server_name() == "example.com");
    let body = &hello[4..];
    check!("hello legacy version", &body[..2] == &[0x03, 0x03]);
    check!("hello random from rng stub", body[2] == 1 && body[33] == 32);
    check!("hello empty session", body[34] == 0);
    check!("hello only chacha suite", &body[35..39] == &[0, 2, 0x13, 0x03]);
    check!("hello sni present",
        hello.windows(11).any(|w| w == b"example.com"));
    check!("hello key share stub pubkey",
        hello.windows(32).any(|w| w == [9u8; 32].as_slice()));

    // ServerHello parsing.
    let mut conn = TlsConnection::new();
    conn.generate_client_hello("example.com");
    let share = conn.process_server_hello(&server_hello([0xAB; 32], 0x1303, true, false));
    check!("serverhello ok", share == Ok([0xAB; 32])
        && conn.state() == TlsState::ServerHelloReceived
        && conn.cipher_suite() == Some(CipherSuite::Chacha20Poly1305Sha256));
    let mut conn = TlsConnection::new();
    check!("hrr rejected", conn.process_server_hello(
        &server_hello([0xAB; 32], 0x1303, true, true)).err()
        == Some(TlsError::HelloRetryRequest));
    let mut conn = TlsConnection::new();
    check!("wrong suite rejected", conn.process_server_hello(
        &server_hello([0xAB; 32], 0x1301, true, false)).err()
        == Some(TlsError::UnsupportedCipherSuite));
    let mut conn = TlsConnection::new();
    check!("no tls13 version rejected", conn.process_server_hello(
        &server_hello([0xAB; 32], 0x1303, false, false)).err()
        == Some(TlsError::UnsupportedVersion));
    let mut conn = TlsConnection::new();
    check!("truncated serverhello", conn.process_server_hello(&[0x03, 0x03, 1]).err()
        == Some(TlsError::InvalidMessage));

    // Full handshake + app data through scripted socket.
    reset_all();
    host::net::socket::queue_recv(&server_flight(None, true, b"hello tls"));
    let mut stream = TlsStream::connect("example.com", ip(), 443).unwrap();
    check!("handshake connected", stream.connection().state() == TlsState::Connected);
    check!("leaf cert stored", stream.connection().leaf_cert.as_ref()
        .map(|c| c.common_name.clone()) == Some("example.com".to_string()));
    check!("chain verified with clock", host::x509::chain_calls()
        == vec![(2, "example.com".to_string(), Some(1_700_000_000))]);
    check!("socket connected", host::net::socket::connects() == vec![(ip(), 443)]);
    let sent = host::net::socket::sent();
    check!("clienthello sent first", sent[0] == 22 && sent[5] == 1);
    let mut buf = [0u8; 64];
    let n = stream.read(&mut buf).unwrap();
    check!("app data read", &buf[..n] == b"hello tls");
    stream.write_all(b"ping").unwrap();
    let sent2 = host::net::socket::sent();
    check!("app data written as record 23", sent2.len() > sent.len());
    stream.close();
    check!("close closes socket", host::net::socket::closes() == 1);
    check!("write after close ioerror", stream.write_all(b"x").err()
        == Some(TlsError::IoError));
    check!("read after close eof", stream.read(&mut buf) == Ok(0));
    // Finding: try_read after close errors where read() returns EOF.
    check!("try_read after close errors finding", stream.try_read(&mut buf).err()
        == Some(TlsError::IoError));
    drop(stream);
    check!("drop does not double close", host::net::socket::closes() == 1);

    // Bad Finished MAC.
    reset_all();
    host::net::socket::queue_recv(&server_flight(None, false, b""));
    check!("bad finished rejected",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::BadFinished));
    // Finding: fd closed twice on handshake failure (stream Drop
    // plus connect()'s error path).
    check!("socket double-closed on failure finding",
        host::net::socket::closes() == 2);

    // Certificate chain failure.
    reset_all();
    host::x509::set_chain_ok(false);
    host::net::socket::queue_recv(&server_flight(None, true, b""));
    check!("bad chain rejected",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::CertificateError));

    // CertificateVerify signature failure.
    reset_all();
    host::x509::set_sig_ok(false);
    host::net::socket::queue_recv(&server_flight(None, true, b""));
    check!("bad certverify rejected",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::CertificateError));

    // Stapled OCSP revoked: hard fail. Invalid staple: hard fail.
    reset_all();
    host::platform::revocation::set_ocsp(
        Ok(host::platform::revocation::RevocationStatus::Revoked));
    host::net::socket::queue_recv(&server_flight(Some(b"ocsp-der"), true, b""));
    check!("stapled revoked rejected",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::HandshakeFailure));
    check!("ocsp verified", host::platform::revocation::ocsp_calls() == 1);
    reset_all();
    host::platform::revocation::set_ocsp(Err("bad staple".to_string()));
    host::net::socket::queue_recv(&server_flight(Some(b"ocsp-der"), true, b""));
    check!("invalid staple rejected",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::HandshakeFailure));

    // No staple, leaf has OCSP URL, fetched Revoked: hard fail;
    // fetched Unknown: soft-fail (finding, by design comment).
    reset_all();
    let mut leaf = host::x509::leaf();
    leaf.ocsp_urls = vec!["http://ocsp.example/".to_string()];
    host::x509::set_leaf(leaf);
    host::platform::revocation::set_fetched(
        host::platform::revocation::RevocationStatus::Revoked);
    host::net::socket::queue_recv(&server_flight(None, true, b""));
    check!("fetched revoked rejected",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::HandshakeFailure));
    reset_all();
    let mut leaf = host::x509::leaf();
    leaf.ocsp_urls = vec!["http://ocsp.example/".to_string()];
    host::x509::set_leaf(leaf);
    host::platform::revocation::set_fetched(
        host::platform::revocation::RevocationStatus::Unknown);
    host::net::socket::queue_recv(&server_flight(None, true, b"ok"));
    let mut stream = TlsStream::connect("example.com", ip(), 443).unwrap();
    check!("fetched unknown soft-fail finding",
        stream.connection().state() == TlsState::Connected);
    stream.close();

    // Plaintext alert instead of ServerHello.
    reset_all();
    host::net::socket::queue_recv(&record(21, &[2, 40]));
    check!("alert received",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::AlertReceived));

    // Oversized record rejected.
    reset_all();
    host::net::socket::queue_recv(&[22, 0x03, 0x03, 0xFF, 0xFF]);
    check!("oversized record rejected",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::InvalidMessage));

    // Peer closes immediately.
    reset_all();
    check!("immediate close ioerror",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::IoError));

    // Legacy connect(): DNS + snapshot of closed stream (finding).
    reset_all();
    host::net::dns::set("example.com", ip());
    host::net::socket::queue_recv(&server_flight(None, true, b""));
    let conn = connect("example.com").unwrap();
    check!("legacy connect snapshot", conn.state() == TlsState::Connected
        && conn.server_name() == "example.com");
    check!("legacy connect stream already closed finding",
        host::net::socket::closes() == 1);
    reset_all();
    check!("legacy connect unknown host",
        connect("nope.example").err() == Some(TlsError::IoError));
    // Finding: garbage port silently defaults to 443.
    reset_all();
    host::net::dns::set("example.com", ip());
    host::net::socket::queue_recv(&server_flight(None, true, b""));
    let _ = connect("example.com:notaport").unwrap();
    check!("garbage port defaults 443 finding",
        host::net::socket::connects() == vec![(ip(), 443)]);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
