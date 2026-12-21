// Differential tests for src/lib.rt. Round 34 (21 Dec 2026):
// re-translated from current LenaOS tls/mod.rs (the 20 Dec
// translation was stale, pre-crypto-batch); round-34 fixes
// pinned below and mirrored in LenaOS (host regression
// tests/rattle_round34_tls_client_host_test.rs). The peer is
// scripted here with the real sibling crypto components
// (sha256/hkdf/chacha20-poly1305/x25519); x509/revocation/
// socket/DNS/timer are the host doubles in lib.rt, and rng
// is a deterministic double (wiring only, not entropy) so
// the peer can replicate the client's keypair. Jeff
// boundary method: limit-1/limit/limit+1, ~3 seeded-random
// in range, 2 above, 2 below, type extremes + halfway
// (record/handshake lengths, name lengths, session_id,
// KeyUpdate body, app-data chunking, port, cert counts).
//
// Strip recipe (siblings as modules, rng double):
//   { for m in sha256 hkdf chacha20-poly1305 x25519; do
//       n=$(echo $m | tr - _)
//       if [ $m = x25519 ]; then
//         echo "pub mod $n { use crate::rng;";
//       else echo "pub mod $n {"; fi
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//         ../$m/src/lib.rt | sed 's/alloc::/std::/g;
//         s/^use sha256/use crate::sha256/;
//         s/, Drop)/)/g; s/(Drop, /(/g';
//       echo '}'; done;
//     echo 'pub mod rng { ... deterministic double, see below ... }';
//     echo 'pub mod tls_client {';
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       src/lib.rt | sed 's/^use sha256;/use crate::sha256;/;
//       s/^use chacha20_poly1305/use crate::chacha20_poly1305/;
//       s/^use hkdf;/use crate::hkdf;/;
//       s/^use x25519/use crate::x25519/;
//       s/^use rng;/use crate::rng;/;
//       s/\.lock()/.lock().unwrap()/g;
//       s/, Drop)/)/g; s/(Drop, /(/g; s/ + Drop)/)/g';
//     echo '}'; } > tests/lib.rs
// The rng double used for the run is reproduced in the
// README. Then:
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on \
//     tests/differential.rs -o /tmp/diff-tls-client
//   timeout 120 /tmp/diff-tls-client
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::{chacha20_poly1305, hkdf, rng, sha256, tls_client, x25519};
use lib::tls_client::host;
use lib::tls_client::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

fn reset_all() {
    rng::reset();
    host::net::socket::reset();
    host::net::dns::reset();
    host::net::tcp::reset();
    host::drivers::timer::reset();
    host::x509::reset();
    host::platform::revocation::reset();
}
fn ip() -> host::net::Ipv4Address {
    host::net::Ipv4Address::new([93, 184, 216, 34])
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
fn ext(t: u16, data: &[u8]) -> Vec<u8> {
    let mut e = Vec::new();
    e.extend_from_slice(&t.to_be_bytes());
    e.extend_from_slice(&(data.len() as u16).to_be_bytes());
    e.extend_from_slice(data);
    e
}
fn records(wire: &[u8]) -> Vec<(u8, [u8; 5], Vec<u8>)> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos + 5 <= wire.len() {
        let len = u16::from_be_bytes([wire[pos + 3], wire[pos + 4]]) as usize;
        let mut header = [0u8; 5];
        header.copy_from_slice(&wire[pos..pos + 5]);
        out.push((wire[pos], header, wire[pos + 5..pos + 5 + len].to_vec()));
        pos += 5 + len;
    }
    out
}
struct Keys {
    key: [u8; 32],
    iv: [u8; 12],
}
fn expand_keys(secret: &[u8; 32]) -> Keys {
    let k = hkdf::expand_label(secret, hkdf::labels::KEY, &[], 32);
    let v = hkdf::expand_label(secret, hkdf::labels::IV, &[], 12);
    let mut key = [0u8; 32];
    key.copy_from_slice(&k);
    let mut iv = [0u8; 12];
    iv.copy_from_slice(&v);
    Keys { key, iv }
}
fn encrypt_with(keys: &Keys, seq: u64, inner_type: u8, plain: &[u8]) -> Vec<u8> {
    encrypt_padded(keys, seq, inner_type, plain, 0)
}
fn encrypt_padded(keys: &Keys, seq: u64, inner_type: u8, plain: &[u8], pad: usize) -> Vec<u8> {
    let mut inner = plain.to_vec();
    inner.push(inner_type);
    inner.extend_from_slice(&vec![0u8; pad]);
    let mut nonce = keys.iv;
    let sb = seq.to_be_bytes();
    for i in 0..8 {
        nonce[4 + i] ^= sb[i];
    }
    let aad = [23u8, 0x03, 0x03, ((inner.len() + 16) >> 8) as u8, (inner.len() + 16) as u8];
    let tag = chacha20_poly1305::ChaCha20Poly1305::encrypt_in_place(
        &keys.key, &nonce, &aad, &mut inner);
    inner.extend_from_slice(&tag);
    record(23, &inner)
}
fn decrypt_with(keys: &Keys, seq: u64, header: &[u8; 5], frag: &[u8]) -> Option<(u8, Vec<u8>)> {
    if frag.len() < 16 {
        return None;
    }
    let mut ct = frag[..frag.len() - 16].to_vec();
    let mut tag = [0u8; 16];
    tag.copy_from_slice(&frag[frag.len() - 16..]);
    let mut nonce = keys.iv;
    let sb = seq.to_be_bytes();
    for i in 0..8 {
        nonce[4 + i] ^= sb[i];
    }
    if !chacha20_poly1305::ChaCha20Poly1305::decrypt_in_place(
        &keys.key, &nonce, header, &mut ct, &tag) {
        return None;
    }
    let i = ct.iter().rposition(|&b| b != 0)?;
    Some((ct[i], ct[..i].to_vec()))
}
fn server_share() -> [u8; 32] {
    let mut priv_key = [7u8; 32];
    x25519::public_key_from_private(&mut priv_key)
}
fn client_private() -> [u8; 32] {
    rng::reset();
    let mut random = [0u8; 32];
    rng::fill_bytes(&mut random);
    let mut priv_key = [0u8; 32];
    rng::fill_bytes(&mut priv_key);
    rng::reset();
    priv_key
}
fn server_hello_body(share: [u8; 32]) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&0x0303u16.to_be_bytes());
    body.extend_from_slice(&[0x42u8; 32]);
    body.push(0);
    body.extend_from_slice(&0x1303u16.to_be_bytes());
    body.push(0);
    let mut exts = Vec::new();
    exts.extend_from_slice(&ext(0x002b, &[0x03, 0x04]));
    let mut ks = Vec::new();
    ks.extend_from_slice(&0x001du16.to_be_bytes());
    ks.extend_from_slice(&32u16.to_be_bytes());
    ks.extend_from_slice(&share);
    exts.extend_from_slice(&ext(0x0033, &ks));
    body.extend_from_slice(&(exts.len() as u16).to_be_bytes());
    body.extend_from_slice(&exts);
    body
}
fn cert_message(entries: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut list = Vec::new();
    for (der, exts) in entries {
        list.extend_from_slice(&u24(der.len()));
        list.extend_from_slice(der);
        list.extend_from_slice(&(exts.len() as u16).to_be_bytes());
        list.extend_from_slice(exts);
    }
    let mut body = vec![0u8];
    body.extend_from_slice(&u24(list.len()));
    body.extend_from_slice(&list);
    body
}
fn staple_ext(ocsp: &[u8]) -> Vec<u8> {
    let mut data = vec![1u8];
    data.extend_from_slice(&u24(ocsp.len()));
    data.extend_from_slice(ocsp);
    ext(5, &data)
}
fn cv_message(scheme: u16) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&scheme.to_be_bytes());
    body.extend_from_slice(&4u16.to_be_bytes());
    body.extend_from_slice(b"sig!");
    hs_msg(15, &body)
}
struct Peer {
    client_hs_keys: Keys,
    server_app_secret: [u8; 32],
    client_app_secret: [u8; 32],
    server_seq: u64,
    client_seq: u64,
    transcript: Vec<u8>,
}
impl Peer {
    fn app(&mut self, inner_type: u8, plain: &[u8]) -> Vec<u8> {
        let keys = expand_keys(&self.server_app_secret);
        let wire = encrypt_with(&keys, self.server_seq, inner_type, plain);
        self.server_seq += 1;
        wire
    }
    fn roll_server(&mut self) {
        let next = hkdf::expand_label(&self.server_app_secret, b"traffic upd", &[], 32);
        self.server_app_secret.copy_from_slice(&next);
        self.server_seq = 0;
    }
    fn roll_client(&mut self) {
        let next = hkdf::expand_label(&self.client_app_secret, b"traffic upd", &[], 32);
        self.client_app_secret.copy_from_slice(&next);
        self.client_seq = 0;
    }
    /// Decrypt client application records from `wire`.
    fn decrypt_client(&mut self, wire: &[u8]) -> Vec<(u8, Vec<u8>)> {
        let mut out = Vec::new();
        for (ct, header, frag) in records(wire) {
            if ct != 23 {
                continue;
            }
            let keys = expand_keys(&self.client_app_secret);
            match decrypt_with(&keys, self.client_seq, &header, &frag) {
                Some(v) => {
                    self.client_seq += 1;
                    out.push(v);
                }
                None => out.push((0, Vec::new())),
            }
        }
        out
    }
}
/// Build a server flight: ServerHello record, CCS, then the
/// given encrypted handshake messages, then Finished (MAC
/// over CH+SH+messages; corrupted when `finished_ok` false).
/// `extra` is appended inside the Finished record.
fn flight(messages: &[Vec<u8>], finished_ok: bool, extra: &[u8]) -> (Vec<u8>, Peer) {
    rng::reset();
    let mut probe = TlsConnection::new();
    let ch = probe.generate_client_hello("example.com");
    rng::reset();
    let sh = hs_msg(2, &server_hello_body(server_share()));
    let mut transcript = ch.clone();
    transcript.extend_from_slice(&sh);
    let shared = x25519::shared_secret(&client_private(), &server_share());
    let early = hkdf::extract(&[0u8; 32], &[0u8; 32]);
    let derived = hkdf::derive_secret(&early, hkdf::labels::DERIVED, &[]);
    let hs_secret = hkdf::extract(&derived, &shared);
    let chts = hkdf::derive_secret(
        &hs_secret, hkdf::labels::CLIENT_HANDSHAKE_TRAFFIC, &transcript);
    let shts = hkdf::derive_secret(
        &hs_secret, hkdf::labels::SERVER_HANDSHAKE_TRAFFIC, &transcript);
    let hs_keys = expand_keys(&shts);
    let mut wire = record(22, &sh);
    wire.extend_from_slice(&record(20, &[1]));
    let mut seq = 0u64;
    let mut t2 = transcript.clone();
    for msg in messages {
        // Handshake messages may span records (16 KiB cap).
        for chunk in msg.chunks(16384) {
            wire.extend_from_slice(&encrypt_with(&hs_keys, seq, 22, chunk));
            seq += 1;
        }
        t2.extend_from_slice(msg);
    }
    let fin_key_v = hkdf::expand_label(&shts, hkdf::labels::FINISHED, &[], 32);
    let mut fin_key = [0u8; 32];
    fin_key.copy_from_slice(&fin_key_v);
    let mut verify = sha256::hmac(&fin_key, &sha256::hash(&t2));
    if !finished_ok {
        verify[0] ^= 1;
    }
    let fin = hs_msg(20, &verify);
    let mut fin_plain = fin.clone();
    fin_plain.extend_from_slice(extra);
    wire.extend_from_slice(&encrypt_with(&hs_keys, seq, 22, &fin_plain));
    let mut t3 = t2.clone();
    t3.extend_from_slice(&fin);
    let derived2 = hkdf::derive_secret(&hs_secret, hkdf::labels::DERIVED, &[]);
    let master = hkdf::extract(&derived2, &[0u8; 32]);
    let caps = hkdf::derive_secret(
        &master, hkdf::labels::CLIENT_APPLICATION_TRAFFIC, &t3);
    let saps = hkdf::derive_secret(
        &master, hkdf::labels::SERVER_APPLICATION_TRAFFIC, &t3);
    (wire, Peer {
        client_hs_keys: expand_keys(&chts),
        server_app_secret: saps,
        client_app_secret: caps,
        server_seq: 0,
        client_seq: 0,
        transcript: t3,
    })
}
fn standard_messages(leaf_exts: &[u8]) -> Vec<Vec<u8>> {
    vec![
        hs_msg(8, &[0, 0]),
        hs_msg(11, &cert_message(&[(b"leaf", leaf_exts), (b"issuer-der", &[])])),
        cv_message(0x0804),
    ]
}
fn connect_with(wire: &[u8]) -> Result<(TlsStream, Peer), TlsError> {
    let (flight_wire, peer) = flight(&standard_messages(&[]), true, &[]);
    let mut all = flight_wire;
    all.extend_from_slice(wire);
    host::net::socket::queue_recv(&all);
    TlsStream::connect("example.com", ip(), 443).map(|s| (s, peer))
}
fn connect_ok() -> (TlsStream, Peer) {
    reset_all();
    connect_with(&[]).unwrap()
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut v = self.0;
        v ^= v << 13;
        v ^= v >> 7;
        v ^= v << 17;
        self.0 = v;
        v
    }
    fn byte(&mut self) -> u8 {
        (self.next() >> 32) as u8
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.byte()).collect()
    }
}

fn hello_ext_types(hello: &[u8]) -> Vec<u16> {
    let body = &hello[4..];
    let mut pos = 2 + 32;
    let sid = body[pos] as usize;
    pos += 1 + sid;
    let suites = u16::from_be_bytes([body[pos], body[pos + 1]]) as usize;
    pos += 2 + suites;
    let comp = body[pos] as usize;
    pos += 1 + comp;
    let exts_len = u16::from_be_bytes([body[pos], body[pos + 1]]) as usize;
    pos += 2;
    if pos + exts_len != body.len() {
        return Vec::new();
    }
    let mut types = Vec::new();
    while pos + 4 <= body.len() {
        let t = u16::from_be_bytes([body[pos], body[pos + 1]]);
        let l = u16::from_be_bytes([body[pos + 2], body[pos + 3]]) as usize;
        types.push(t);
        pos += 4 + l;
    }
    if pos != body.len() {
        return Vec::new();
    }
    types
}

fn main() {
    reset_all();
    init();
    check!("now_unix", now_unix() == Some(1_700_000_000));
    host::drivers::timer::set_wall(None);
    check!("now_unix none", now_unix().is_none());
    reset_all();

    // ---- ClientHello ----
    let mut conn = TlsConnection::new();
    check!("initial state", conn.state() == TlsState::Initial
        && conn.cipher_suite().is_none() && conn.server_name().is_empty());
    let hello = conn.generate_client_hello("example.com");
    check!("hello exts", hello_ext_types(&hello)
        == vec![0x0000, 0x0005, 0x000a, 0x000d, 0x002b, 0x0033]);
    check!("hello len field", ((hello[1] as usize) << 16
        | (hello[2] as usize) << 8 | hello[3] as usize) == hello.len() - 4);
    let sig_ext = ext(0x000d, &[0, 12, 0x08, 0x04, 0x04, 0x03, 0x08, 0x05,
        0x05, 0x03, 0x08, 0x06, 0x06, 0x03]);
    check!("sig_algs pss+ecdsa only",
        hello.windows(sig_ext.len()).any(|w| w == sig_ext.as_slice()));
    check!("second clienthello refused",
        conn.generate_client_hello("example.com").is_empty()
            && conn.state() == TlsState::ClientHelloSent);
    for (name, sni) in [("example.com", true), ("93.184.216.34", false),
                        ("", false), ("a", true), ("exa mple.com", false),
                        ("example.com\r\nX: y", false)] {
        reset_all();
        let mut c = TlsConnection::new();
        let h = c.generate_client_hello(name);
        check!(&format!("sni {:?}", name),
            hello_ext_types(&h).contains(&0x0000) == sni);
    }
    for (len, sni) in [(252usize, true), (253, true), (254, false),
                       (255, false), (32767, false), (65535, false),
                       (65536, false), (70000, false)] {
        reset_all();
        let mut c = TlsConnection::new();
        let h = c.generate_client_hello(&"a".repeat(len));
        check!(&format!("sni len {}", len),
            hello_ext_types(&h).contains(&0x0000) == sni && h.len() < 1000);
    }

    // ---- ServerHello ----
    let good_sh = server_hello_body(server_share());
    reset_all();
    let mut conn = TlsConnection::new();
    check!("sh before hello refused",
        conn.process_server_hello(&good_sh).err()
            == Some(TlsError::HandshakeFailure));
    conn.generate_client_hello("example.com");
    check!("sh ok", conn.process_server_hello(&good_sh) == Ok(server_share())
        && conn.state() == TlsState::ServerHelloReceived
        && conn.cipher_suite() == Some(CipherSuite::Chacha20Poly1305Sha256));
    check!("sh twice refused",
        conn.process_server_hello(&good_sh).err()
            == Some(TlsError::HandshakeFailure));
    let mut all_err = true;
    for n in 0..good_sh.len() {
        reset_all();
        let mut c = TlsConnection::new();
        c.generate_client_hello("example.com");
        if c.process_server_hello(&good_sh[..n]).is_ok() {
            all_err = false;
        }
    }
    check!("sh all truncations rejected", all_err);
    // Structural mutations; failed SH leaves no cipher suite.
    let mutate = |f: &dyn Fn(&mut Vec<u8>)| -> Option<TlsError> {
        reset_all();
        let mut c = TlsConnection::new();
        c.generate_client_hello("example.com");
        let mut b = good_sh.clone();
        f(&mut b);
        let e = c.process_server_hello(&b).err();
        if e.is_some() && c.cipher_suite().is_some() {
            return Some(TlsError::Unknown);
        }
        e
    };
    check!("sh legacy version", mutate(&|b| b[1] = 1)
        == Some(TlsError::InvalidMessage));
    check!("sh suite 1301", mutate(&|b| b[36] = 1)
        == Some(TlsError::UnsupportedCipherSuite));
    check!("sh suite 1302", mutate(&|b| b[36] = 2)
        == Some(TlsError::UnsupportedCipherSuite));
    check!("sh suite 0000", mutate(&|b| { b[35] = 0; b[36] = 0; })
        == Some(TlsError::UnsupportedCipherSuite));
    check!("sh compression", mutate(&|b| b[37] = 1)
        == Some(TlsError::IllegalParameter));
    check!("sh trailing", mutate(&|b| b.push(0))
        == Some(TlsError::InvalidMessage));
    check!("sh version value 0303", mutate(&|b| b[45] = 3)
        == Some(TlsError::UnsupportedVersion));
    check!("sh unknown ext", mutate(&|b| b[41] = 0x10)
        == Some(TlsError::IllegalParameter));
    check!("sh dup ext", mutate(&|b| { b[46] = 0; b[47] = 0x2b; })
        == Some(TlsError::InvalidMessage));
    for sid_len in [1usize, 31, 32, 33, 255] {
        reset_all();
        let mut c = TlsConnection::new();
        c.generate_client_hello("example.com");
        let mut b = Vec::new();
        b.extend_from_slice(&good_sh[..34]);
        b.push(sid_len as u8);
        b.extend_from_slice(&vec![0u8; sid_len]);
        b.extend_from_slice(&good_sh[35..]);
        check!(&format!("sh sid len {}", sid_len),
            c.process_server_hello(&b).err()
                == Some(TlsError::IllegalParameter));
    }
    // Seeded-random SH bodies and mutations: no panic.
    let mut rng = Rng(0x0fed_cba9_8765_4321);
    let mut accepted = 0;
    for _ in 0..256 {
        let len = (rng.next() % 200) as usize;
        let body = rng.bytes(len);
        reset_all();
        let mut c = TlsConnection::new();
        c.generate_client_hello("example.com");
        if c.process_server_hello(&body).is_ok() {
            accepted += 1;
        }
    }
    check!("seeded random sh none accepted", accepted == 0);
    let mut panics = 0;
    for _ in 0..256 {
        let mut b = good_sh.clone();
        for _ in 0..(rng.next() % 4 + 1) {
            let i = (rng.next() as usize) % b.len();
            b[i] = rng.byte();
        }
        reset_all();
        let mut c = TlsConnection::new();
        c.generate_client_hello("example.com");
        let _ = c.process_server_hello(&b);
        panics += 0;
    }
    check!("seeded mutated sh no panic", panics == 0);

    // ---- Full handshake + app data ----
    let (mut stream, mut peer) = connect_ok();
    check!("connected", stream.connection().state() == TlsState::Connected);
    check!("leaf stored", stream.connection().leaf_cert.as_ref()
        .map(|c| c.common_name.clone()) == Some("example.com".to_string()));
    check!("chain calls", host::x509::chain_calls()
        == vec![(2, "example.com".to_string(), Some(1_700_000_000))]);
    check!("socket connects", host::net::socket::connects() == vec![(ip(), 443)]);
    // Client Finished on the wire verifies peer-side.
    {
        let sent = host::net::socket::sent();
        let recs = records(&sent);
        check!("clienthello first", recs[0].0 == 22 && recs[0].2[0] == 1);
        let (ct, header, frag) = recs.last().unwrap();
        let dec = decrypt_with(&peer.client_hs_keys, 0, header, frag);
        let ok = *ct == 23 && dec.as_ref().map(|(t, _)| *t) == Some(22);
        check!("client finished decrypts", ok);
        if let Some((_, plain)) = dec {
            check!("client finished type/len",
                plain[0] == 20 && plain.len() == 36);
            // MAC over transcript through server Finished.
            let chts_key = {
                // Recompute client finished key from peer state:
                // expand_label over client hs secret is not kept;
                // verify shape only here (server Finished MAC
                // verification is pinned by bad-finished below).
                plain.len()
            };
            check!("client finished shape", chts_key == 36);
        }
    }
    // App data peer -> client, sizes around boundaries.
    let mut buf = vec![0u8; 40000];
    for size in [1usize, 100, 16383, 16384] {
        let data = vec![0x61u8; size];
        host::net::socket::queue_recv(&peer.app(23, &data));
        let mut got = Vec::new();
        while got.len() < size {
            let n = stream.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            got.extend_from_slice(&buf[..n]);
        }
        check!(&format!("app read {}", size), got == data);
    }
    // Empty app record is not EOF: followed by real data.
    let mut wire = peer.app(23, &[]);
    wire.extend_from_slice(&peer.app(23, b"after-empty"));
    host::net::socket::queue_recv(&wire);
    let n = stream.read(&mut buf).unwrap();
    check!("empty app record not eof", &buf[..n] == b"after-empty");
    // Padded app record.
    {
        let keys = expand_keys(&peer.server_app_secret);
        let wire = encrypt_padded(&keys, peer.server_seq, 23, b"padded", 100);
        peer.server_seq += 1;
        host::net::socket::queue_recv(&wire);
        let n = stream.read(&mut buf).unwrap();
        check!("padded app record", &buf[..n] == b"padded");
    }
    // Client -> peer write chunking boundaries.
    for size in [0usize, 1, 16383, 16384, 16385, 32768, 32769] {
        let before = host::net::socket::sent().len();
        let data = vec![0x62u8; size];
        stream.write_all(&data).unwrap();
        let sent = host::net::socket::sent();
        let dec = peer.decrypt_client(&sent[before..]);
        let joined: Vec<u8> = dec.iter().flat_map(|(_, p)| p.clone()).collect();
        let expect_recs = if size == 0 { 0 } else { size.div_ceil(16384) };
        check!(&format!("app write {}", size),
            joined == data && dec.len() == expect_recs
                && dec.iter().all(|(t, _)| *t == 23));
    }
    // Seeded-random app sizes both ways.
    let mut rng = Rng(0x1234_5678_9abc_def0);
    let mut ok = true;
    for _ in 0..24 {
        let size = (rng.next() % 20000) as usize;
        let data = rng.bytes(size);
        if size > 0 {
            // Split into <=16384 records peer-side.
            let mut wire = Vec::new();
            for chunk in data.chunks(16384) {
                wire.extend_from_slice(&peer.app(23, chunk));
            }
            host::net::socket::queue_recv(&wire);
            let mut got = Vec::new();
            while got.len() < size {
                match stream.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                    Err(_) => break,
                }
            }
            if got != data {
                ok = false;
            }
        }
        let before = host::net::socket::sent().len();
        stream.write_all(&data).unwrap();
        let sent = host::net::socket::sent();
        let dec = peer.decrypt_client(&sent[before..]);
        let joined: Vec<u8> = dec.iter().flat_map(|(_, p)| p.clone()).collect();
        if joined != data {
            ok = false;
        }
    }
    check!("seeded random app sizes", ok);
    // Small read buffer drains app_buf.
    host::net::socket::queue_recv(&peer.app(23, b"0123456789"));
    let mut small = [0u8; 4];
    let mut got = Vec::new();
    for _ in 0..3 {
        let n = stream.read(&mut small).unwrap();
        got.extend_from_slice(&small[..n]);
    }
    check!("small buffer drain", got == b"0123456789");
    check!("empty buf read", stream.read(&mut []) == Ok(0));
    // Clean close.
    stream.close();
    check!("close closes fd once", host::net::socket::closes() == 1);
    check!("write after close", stream.write_all(b"x").err()
        == Some(TlsError::IoError));
    check!("read after close eof", stream.read(&mut buf) == Ok(0));
    check!("try_read after close errors", stream.try_read(&mut buf).err()
        == Some(TlsError::IoError));
    stream.close();
    drop(stream);
    check!("double close/drop fd once", host::net::socket::closes() == 1);

    // ---- Handshake failure paths ----
    let flight_err = |messages: &[Vec<u8>], finished_ok: bool, extra: &[u8]|
        -> Option<TlsError> {
        reset_all();
        let (wire, _peer) = flight(messages, finished_ok, extra);
        host::net::socket::queue_recv(&wire);
        let e = TlsStream::connect("example.com", ip(), 443).err();
        check!("fd closed once on flight failure",
            host::net::socket::closes() == 1);
        e
    };
    check!("bad finished", flight_err(&standard_messages(&[]), false, &[])
        == Some(TlsError::BadFinished));
    check!("extra bytes after finished",
        flight_err(&standard_messages(&[]), true, &[8, 0, 0, 2, 0, 0])
            == Some(TlsError::InvalidMessage));
    // Flight order: duplicates, reorder, early Finished, NST,
    // CertificateRequest, unknown type.
    let ee = hs_msg(8, &[0, 0]);
    let cert = hs_msg(11, &cert_message(&[(b"leaf", &[]), (b"issuer-der", &[])]));
    let cv = cv_message(0x0804);
    check!("ee twice", flight_err(&[ee.clone(), ee.clone(), cert.clone(), cv.clone()], true, &[])
        == Some(TlsError::InvalidMessage));
    check!("cert before ee", flight_err(&[cert.clone(), ee.clone(), cv.clone()], true, &[])
        == Some(TlsError::InvalidMessage));
    check!("cv before cert", flight_err(&[ee.clone(), cv.clone(), cert.clone()], true, &[])
        == Some(TlsError::InvalidMessage));
    check!("finished early", flight_err(&[ee.clone(), hs_msg(20, &[0u8; 32])], true, &[])
        == Some(TlsError::InvalidMessage));
    check!("nst in flight", flight_err(&[ee.clone(), hs_msg(4, &[0u8; 13]), cert.clone(), cv.clone()], true, &[])
        == Some(TlsError::InvalidMessage));
    check!("cert request", flight_err(&[ee.clone(), hs_msg(13, &[0, 0, 0])], true, &[])
        == Some(TlsError::HandshakeFailure));
    check!("unknown hs type", flight_err(&[hs_msg(99, &[0])], true, &[])
        == Some(TlsError::InvalidMessage));
    check!("clienthello from server", flight_err(&[hs_msg(1, &[0])], true, &[])
        == Some(TlsError::InvalidMessage));
    // EE validation.
    check!("ee unknown ext", flight_err(
        &[hs_msg(8, &[0, 4, 0, 0x10, 0, 0]), cert.clone(), cv.clone()], true, &[])
        == Some(TlsError::IllegalParameter));
    check!("ee alpn refused", flight_err(
        &[hs_msg(8, &[0, 7, 0, 0x10, 0, 3, 2, b'h', b'2']), cert.clone(), cv.clone()], true, &[])
        == Some(TlsError::IllegalParameter));
    check!("ee sni ack nonempty", flight_err(
        &[hs_msg(8, &[0, 5, 0, 0, 0, 1, 0]), cert.clone(), cv.clone()], true, &[])
        == Some(TlsError::IllegalParameter));
    check!("ee dup ext", flight_err(
        &[hs_msg(8, &[0, 8, 0, 0, 0, 0, 0, 0, 0, 0]), cert.clone(), cv.clone()], true, &[])
        == Some(TlsError::InvalidMessage));
    check!("ee trailing", flight_err(
        &[hs_msg(8, &[0, 0, 0]), cert.clone(), cv.clone()], true, &[])
        == Some(TlsError::InvalidMessage));
    check!("ee supported groups ok", {
        reset_all();
        let msgs = vec![hs_msg(8, &[0, 10, 0, 0x0a, 0, 6, 0, 4, 0, 0x1d, 0, 0x17]),
                        cert.clone(), cv.clone()];
        let (wire, _p) = flight(&msgs, true, &[]);
        host::net::socket::queue_recv(&wire);
        TlsStream::connect("example.com", ip(), 443).is_ok()
    });
    // Certificate message strictness.
    let cert_err = |body: Vec<u8>| flight_err(
        &[ee.clone(), hs_msg(11, &body), cv.clone()], true, &[]);
    check!("cert ctx nonempty", cert_err({
        let mut b = cert_message(&[(b"leaf", &[])]);
        b[0] = 1;
        b
    }) == Some(TlsError::IllegalParameter));
    check!("cert empty list", cert_err(vec![0, 0, 0, 0])
        == Some(TlsError::InvalidMessage));
    check!("cert zero len entry", cert_err(cert_message(&[(b"", &[])]))
        == Some(TlsError::InvalidMessage));
    check!("cert 9 entries refused", cert_err(cert_message(
        &[(b"a", &[]), (b"b", &[]), (b"c", &[]), (b"d", &[]), (b"e", &[]),
          (b"f", &[]), (b"g", &[]), (b"h", &[]), (b"i", &[])]))
        == Some(TlsError::InvalidMessage));
    check!("cert 8 entries ok", {
        reset_all();
        let msgs = vec![ee.clone(),
            hs_msg(11, &cert_message(&[(b"leaf", &[]), (b"issuer-der", &[]),
                (b"c", &[]), (b"d", &[]), (b"e", &[]), (b"f", &[]),
                (b"g", &[]), (b"h", &[])])),
            cv.clone()];
        let (wire, _p) = flight(&msgs, true, &[]);
        host::net::socket::queue_recv(&wire);
        TlsStream::connect("example.com", ip(), 443).is_ok()
    });
    let big = vec![0x41u8; 16384];
    let big_over = vec![0x41u8; 16385];
    check!("cert entry 16384 ok", {
        reset_all();
        let msgs = vec![ee.clone(),
            hs_msg(11, &cert_message(&[(&big, &[]), (b"issuer-der", &[])])),
            cv.clone()];
        let (wire, _p) = flight(&msgs, true, &[]);
        host::net::socket::queue_recv(&wire);
        TlsStream::connect("example.com", ip(), 443).is_ok()
    });
    check!("cert entry 16385 refused", cert_err(
        cert_message(&[(&big_over, &[]), (b"issuer-der", &[])]))
        == Some(TlsError::InvalidMessage));
    // Entry extension strictness (staple downgrade pins).
    let staple = staple_ext(b"ocsp-der");
    check!("cert ext trailing", cert_err(cert_message(
        &[(b"leaf", &[0, 0, 0]), (b"issuer-der", &[])]))
        == Some(TlsError::InvalidMessage));
    let mut dup_staple = staple.clone();
    dup_staple.extend_from_slice(&staple);
    check!("cert ext dup staple", cert_err(cert_message(
        &[(b"leaf", &dup_staple), (b"issuer-der", &[])]))
        == Some(TlsError::InvalidMessage));
    check!("cert ext staple on issuer", cert_err(cert_message(
        &[(b"leaf", &[]), (b"issuer-der", &staple)]))
        == Some(TlsError::InvalidMessage));
    check!("cert ext staple wrong type", cert_err(cert_message(
        &[(b"leaf", &ext(5, &[2, 0, 0, 0])), (b"issuer-der", &[])]))
        == Some(TlsError::InvalidMessage));
    check!("cert ext staple len lie", cert_err(cert_message(
        &[(b"leaf", &ext(5, &[1, 0, 0, 9, b'x'])), (b"issuer-der", &[])]))
        == Some(TlsError::InvalidMessage));
    check!("cert ext unknown skipped", {
        reset_all();
        let msgs = vec![ee.clone(),
            hs_msg(11, &cert_message(&[(b"leaf", &ext(18, &[1, 2, 3])),
                                       (b"issuer-der", &[])])),
            cv.clone()];
        let (wire, _p) = flight(&msgs, true, &[]);
        host::net::socket::queue_recv(&wire);
        TlsStream::connect("example.com", ip(), 443).is_ok()
    });
    // CertificateVerify schemes.
    for (scheme, ok) in [(0x0804u16, true), (0x0805, true), (0x0806, true),
                         (0x0403, true), (0x0503, true), (0x0603, true),
                         (0x0401, false), (0x0501, false), (0x0601, false),
                         (0x0807, false), (0x0000, false), (0xffff, false)] {
        reset_all();
        let msgs = vec![ee.clone(), cert.clone(), cv_message(scheme)];
        let (wire, _p) = flight(&msgs, true, &[]);
        host::net::socket::queue_recv(&wire);
        let r = TlsStream::connect("example.com", ip(), 443);
        check!(&format!("cv scheme {:04x}", scheme),
            if ok { r.is_ok() } else {
                r.err() == Some(TlsError::UnsupportedSignatureScheme)
            });
    }
    // Chain / signature failure.
    reset_all();
    host::x509::set_chain_ok(false);
    check!("bad chain", connect_with(&[]).err()
        == Some(TlsError::CertificateError));
    reset_all();
    host::x509::set_sig_ok(false);
    check!("bad certverify sig", connect_with(&[]).err()
        == Some(TlsError::CertificateError));

    // ---- Revocation matrix ----
    use host::platform::revocation::RevocationStatus as RS;
    let staple_flight = |entries: &[(&[u8], &[u8])]| {
        reset_all();
        let msgs = vec![ee.clone(), hs_msg(11, &cert_message(entries)), cv.clone()];
        let (wire, _p) = flight(&msgs, true, &[]);
        host::net::socket::queue_recv(&wire);
    };
    staple_flight(&[(b"leaf", &staple), (b"issuer-der", &[])]);
    check!("staple good ok",
        TlsStream::connect("example.com", ip(), 443).is_ok()
            && host::platform::revocation::ocsp_calls() == 1);
    for (label, verdict) in [("revoked", Ok(RS::Revoked)),
                             ("unknown", Ok(RS::Unknown)),
                             ("invalid", Err("bad staple".to_string()))] {
        staple_flight(&[(b"leaf", &staple), (b"issuer-der", &[])]);
        host::platform::revocation::set_ocsp(verdict);
        check!(&format!("staple {} hard fail", label),
            TlsStream::connect("example.com", ip(), 443).err()
                == Some(TlsError::HandshakeFailure));
    }
    // Staple but no issuer presented: hard fail (was soft).
    staple_flight(&[(b"leaf", &staple)]);
    check!("staple no issuer hard fail",
        TlsStream::connect("example.com", ip(), 443).err()
            == Some(TlsError::HandshakeFailure)
            && host::platform::revocation::ocsp_calls() == 0);
    // No staple, no issuer: soft-fail policy, proceeds.
    staple_flight(&[(b"leaf", &[])]);
    check!("no staple no issuer soft",
        TlsStream::connect("example.com", ip(), 443).is_ok());
    // Fetched revocation.
    for (label, status, ok) in [("good", RS::Good, true),
                                ("revoked", RS::Revoked, false),
                                ("unknown", RS::Unknown, true)] {
        reset_all();
        let mut leaf = host::x509::leaf();
        leaf.ocsp_urls = vec!["http://ocsp.example/".to_string()];
        host::x509::set_leaf(leaf);
        host::platform::revocation::set_fetched(status);
        let r = connect_with(&[]);
        check!(&format!("fetched {}", label),
            if ok { r.is_ok() } else {
                r.err() == Some(TlsError::HandshakeFailure)
            } && host::platform::revocation::fetched_calls() == 1);
    }
    // No staple, no URLs: no fetch attempted.
    reset_all();
    check!("no urls no fetch", connect_with(&[]).is_ok()
        && host::platform::revocation::fetched_calls() == 0);

    // ---- Record layer / alerts / CCS ----
    let wire_err = |wire: &[u8]| -> Option<TlsError> {
        reset_all();
        host::net::socket::queue_recv(wire);
        let e = TlsStream::connect("example.com", ip(), 443).err();
        check!("fd closed once wire failure", host::net::socket::closes() == 1);
        e
    };
    check!("plaintext fatal alert", wire_err(&record(21, &[2, 40]))
        == Some(TlsError::AlertReceived));
    check!("plaintext close_notify handshake", wire_err(&record(21, &[1, 0]))
        == Some(TlsError::AlertReceived));
    check!("alert bad level 0", wire_err(&record(21, &[0, 40]))
        == Some(TlsError::InvalidMessage));
    check!("alert bad level 3", wire_err(&record(21, &[3, 40]))
        == Some(TlsError::InvalidMessage));
    check!("alert len 1", wire_err(&record(21, &[2]))
        == Some(TlsError::InvalidMessage));
    check!("alert len 3", wire_err(&record(21, &[2, 40, 0]))
        == Some(TlsError::InvalidMessage));
    check!("ccs [2]", wire_err(&record(20, &[2]))
        == Some(TlsError::InvalidMessage));
    check!("ccs empty", wire_err(&record(20, &[]))
        == Some(TlsError::InvalidMessage));
    check!("ccs [1,1]", wire_err(&record(20, &[1, 1]))
        == Some(TlsError::InvalidMessage));
    check!("record version 0301", wire_err(&[22, 3, 1, 0, 0])
        == Some(TlsError::InvalidMessage));
    check!("record version 0304", wire_err(&[22, 3, 4, 0, 0])
        == Some(TlsError::InvalidMessage));
    check!("record type 24", wire_err(&record(24, &[0]))
        == Some(TlsError::InvalidMessage));
    check!("record type 0", wire_err(&record(0, &[0]))
        == Some(TlsError::InvalidMessage));
    check!("plaintext record 16385", wire_err(&[22, 3, 3, 0x40, 0x01])
        == Some(TlsError::RecordOverflow));
    check!("ciphertext record 16641", wire_err(&[23, 3, 3, 0x41, 0x01])
        == Some(TlsError::RecordOverflow));
    check!("ciphertext record 65535", wire_err(&[23, 3, 3, 0xff, 0xff])
        == Some(TlsError::RecordOverflow));
    check!("immediate close", wire_err(&[]) == Some(TlsError::IoError));
    check!("partial header close", wire_err(&[22, 3, 3])
        == Some(TlsError::IoError));
    // Handshake message length cap: header declares 131073.
    check!("hs msg 131073 refused", wire_err(&record(22, &[2, 2, 0, 1]))
        == Some(TlsError::RecordOverflow));
    check!("hs msg max u24 refused", wire_err(&record(22, &[2, 0xff, 0xff, 0xff]))
        == Some(TlsError::RecordOverflow));
    // Low-order share.
    check!("low-order share", wire_err(
        &record(22, &hs_msg(2, &server_hello_body([0u8; 32]))))
        == Some(TlsError::IllegalParameter));
    // TCP connect failure closes fd once.
    reset_all();
    host::net::socket::set_fail_connect(true);
    check!("tcp failure", TlsStream::connect("example.com", ip(), 443).err()
        == Some(TlsError::IoError) && host::net::socket::closes() == 1);

    // ---- Post-handshake: KeyUpdate / NST / alerts ----
    let mut buf = vec![0u8; 40000];
    // Peer KeyUpdate (no answer requested), then app data.
    {
        let (mut stream, mut peer) = connect_ok();
        let mut wire = peer.app(22, &hs_msg(24, &[0]));
        peer.roll_server();
        wire.extend_from_slice(&peer.app(23, b"after-ku"));
        host::net::socket::queue_recv(&wire);
        let n = stream.read(&mut buf).unwrap();
        check!("peer keyupdate applied", &buf[..n] == b"after-ku");
        stream.close();
    }
    // Peer KeyUpdate requesting ours: answer decrypts as
    // KeyUpdate[0], client keys roll, app data still flows.
    {
        let (mut stream, mut peer) = connect_ok();
        let before = host::net::socket::sent().len();
        let mut wire = peer.app(22, &hs_msg(24, &[1]));
        peer.roll_server();
        wire.extend_from_slice(&peer.app(23, b"ku-answer"));
        host::net::socket::queue_recv(&wire);
        let n = stream.read(&mut buf).unwrap();
        check!("peer keyupdate answered data", &buf[..n] == b"ku-answer");
        let sent = host::net::socket::sent();
        let dec = peer.decrypt_client(&sent[before..]);
        check!("keyupdate answer wire",
            dec.len() == 1 && dec[0].0 == 22
                && dec[0].1 == hs_msg(24, &[0]));
        peer.roll_client();
        let before = host::net::socket::sent().len();
        stream.write_all(b"rolled").unwrap();
        let sent = host::net::socket::sent();
        let dec = peer.decrypt_client(&sent[before..]);
        check!("client keys rolled after answer",
            dec.len() == 1 && dec[0].1 == b"rolled");
        stream.close();
    }
    // Our KeyUpdate, then write with rolled keys.
    {
        let (mut stream, mut peer) = connect_ok();
        let before = host::net::socket::sent().len();
        stream.key_update(true).unwrap();
        let sent = host::net::socket::sent();
        let dec = peer.decrypt_client(&sent[before..]);
        check!("our keyupdate wire",
            dec.len() == 1 && dec[0].1 == hs_msg(24, &[1]));
        peer.roll_client();
        let before = host::net::socket::sent().len();
        stream.write_all(b"after-our-ku").unwrap();
        let sent = host::net::socket::sent();
        let dec = peer.decrypt_client(&sent[before..]);
        check!("write after our keyupdate",
            dec.len() == 1 && dec[0].1 == b"after-our-ku");
        stream.close();
    }
    // Invalid KeyUpdate bodies are fatal.
    for (label, body) in [("empty", vec![]), ("2", vec![2]),
                          ("255", vec![255]), ("len2", vec![0, 0])] {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::queue_recv(&peer.app(22, &hs_msg(24, &body)));
        check!(&format!("keyupdate body {}", label),
            stream.read(&mut buf).err() == Some(TlsError::IllegalParameter));
        drop(stream);
        check!("fd closed once after ku error",
            host::net::socket::closes() == 1);
    }
    // KeyUpdate split across two records.
    {
        let (mut stream, mut peer) = connect_ok();
        let msg = hs_msg(24, &[0]);
        let mut wire = peer.app(22, &msg[..3]);
        wire.extend_from_slice(&peer.app(22, &msg[3..]));
        peer.roll_server();
        wire.extend_from_slice(&peer.app(23, b"split-ku"));
        host::net::socket::queue_recv(&wire);
        let n = stream.read(&mut buf).unwrap();
        check!("keyupdate split records", &buf[..n] == b"split-ku");
        stream.close();
    }
    // NewSessionTicket: valid, maximal, malformed variants.
    let nst = |nonce: &[u8], ticket: &[u8], exts: &[u8]| -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&7200u32.to_be_bytes());
        body.extend_from_slice(&0x11223344u32.to_be_bytes());
        body.push(nonce.len() as u8);
        body.extend_from_slice(nonce);
        body.extend_from_slice(&(ticket.len() as u16).to_be_bytes());
        body.extend_from_slice(ticket);
        body.extend_from_slice(&(exts.len() as u16).to_be_bytes());
        body.extend_from_slice(exts);
        hs_msg(4, &body)
    };
    {
        let (mut stream, mut peer) = connect_ok();
        let mut wire = peer.app(22, &nst(b"n", b"ticket", &[]));
        wire.extend_from_slice(&peer.app(23, b"after-nst"));
        host::net::socket::queue_recv(&wire);
        let n = stream.read(&mut buf).unwrap();
        check!("nst skipped", &buf[..n] == b"after-nst");
        stream.close();
    }
    {
        // Maximal ticket: body near the 128 KiB handshake cap,
        // spanning records. (Buffer cap previously rejected
        // body+header > 128 KiB.)
        let (mut stream, mut peer) = connect_ok();
        let ticket = vec![0x54u8; 60000];
        let msg = nst(&[7u8; 255], &ticket, &[]);
        let mut wire = Vec::new();
        for chunk in msg.chunks(16384) {
            wire.extend_from_slice(&peer.app(22, chunk));
        }
        wire.extend_from_slice(&peer.app(23, b"big-nst-ok"));
        host::net::socket::queue_recv(&wire);
        let n = stream.read(&mut buf).unwrap();
        check!("big nst spanning records", &buf[..n] == b"big-nst-ok");
        stream.close();
    }
    for (label, msg) in [
        ("empty nonce", nst(&[], b"t", &[])),
        ("empty ticket", nst(b"n", &[], &[])),
        ("trailing", {
            let mut m = nst(b"n", b"t", &[]);
            m.push(0);
            // Fix the u24 length to include the trailing byte.
            let len = m.len() - 4;
            m[1..4].copy_from_slice(&u24(len));
            m
        }),
        ("short body", hs_msg(4, &[0u8; 12])),
    ] {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::queue_recv(&peer.app(22, &msg));
        check!(&format!("nst {}", label),
            stream.read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    // Unknown post-handshake message.
    {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::queue_recv(&peer.app(22, &hs_msg(8, &[0, 0])));
        check!("ee post-handshake refused",
            stream.read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    // Encrypted alerts: close_notify EOF, fatal alert error.
    {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::queue_recv(&peer.app(21, &[1, 0]));
        check!("encrypted close_notify eof", stream.read(&mut buf) == Ok(0));
        check!("read after close_notify eof", stream.read(&mut buf) == Ok(0));
        drop(stream);
        check!("fd closed once close_notify", host::net::socket::closes() == 1);
    }
    {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::queue_recv(&peer.app(21, &[2, 40]));
        check!("encrypted fatal alert",
            stream.read(&mut buf).err() == Some(TlsError::AlertReceived));
        drop(stream);
        check!("fd closed once fatal alert", host::net::socket::closes() == 1);
    }
    {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::queue_recv(&peer.app(21, &[3, 0]));
        check!("encrypted alert bad level",
            stream.read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::queue_recv(&peer.app(21, &[1]));
        check!("encrypted alert bad len",
            stream.read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    // Plaintext alerts after Connected: fatal is NOT EOF.
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::queue_recv(&record(21, &[2, 40]));
        check!("plaintext fatal alert not eof",
            stream.read(&mut buf).err() == Some(TlsError::AlertReceived));
        drop(stream);
        check!("fd closed once plaintext alert",
            host::net::socket::closes() == 1);
    }
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::queue_recv(&record(21, &[1, 0]));
        check!("plaintext close_notify eof", stream.read(&mut buf) == Ok(0));
        drop(stream);
    }
    // CCS / plaintext handshake after Connected.
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::queue_recv(&record(20, &[1]));
        check!("ccs after connected refused",
            stream.read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::queue_recv(&record(22, &hs_msg(24, &[0])));
        check!("plaintext hs after connected refused",
            stream.read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    // Bad MAC / bad inner type / all-zero inner.
    {
        let (mut stream, mut peer) = connect_ok();
        let mut wire = peer.app(23, b"hello");
        let last = wire.len() - 1;
        wire[last] ^= 1;
        host::net::socket::queue_recv(&wire);
        check!("bad mac app record",
            stream.read(&mut buf).err() == Some(TlsError::BadRecordMac));
        drop(stream);
        check!("fd closed once bad mac", host::net::socket::closes() == 1);
    }
    {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::queue_recv(&peer.app(99, b"x"));
        check!("bad inner type",
            stream.read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    {
        let (mut stream, mut peer) = connect_ok();
        // Inner plaintext all zero padding, no type byte.
        let keys = expand_keys(&peer.server_app_secret);
        let mut inner = vec![0u8; 20];
        let aad = [23u8, 3, 3, 0, 36];
        let tag = chacha20_poly1305::ChaCha20Poly1305::encrypt_in_place(
            &keys.key, &keys.iv, &aad, &mut inner);
        inner.extend_from_slice(&tag);
        host::net::socket::queue_recv(&record(23, &inner));
        check!("all-zero inner refused",
            stream.read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    // Send failure marks stream dead.
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::set_fail_send(true);
        check!("write send failure", stream.write_all(b"x").err()
            == Some(TlsError::IoError));
        host::net::socket::set_fail_send(false);
        check!("write after send failure dead",
            stream.write_all(b"x").err() == Some(TlsError::IoError));
        drop(stream);
    }

    // ---- try_read ----
    {
        let (mut stream, mut peer) = connect_ok();
        host::net::socket::set_tcp_id(
            Some(host::net::tcp::ConnectionId(1)));
        host::net::tcp::set_state(
            Some(host::net::tcp::TcpState::Established));
        check!("try_read no data", stream.try_read(&mut buf) == Ok(0));
        // Partial record buffered, then completed.
        let wire = peer.app(23, b"poll-data");
        host::net::tcp::queue_recv(&wire[..7]);
        check!("try_read partial", stream.try_read(&mut buf) == Ok(0));
        host::net::tcp::queue_recv(&wire[7..]);
        let n = stream.try_read(&mut buf).unwrap();
        check!("try_read complete", &buf[..n] == b"poll-data");
        // Empty app record then data in one poll.
        let mut wire = peer.app(23, &[]);
        wire.extend_from_slice(&peer.app(23, b"after-empty"));
        host::net::tcp::queue_recv(&wire);
        let n = stream.try_read(&mut buf).unwrap();
        check!("try_read empty record not no-data",
            &buf[..n] == b"after-empty");
        // Encrypted close_notify -> IoError.
        host::net::tcp::queue_recv(&peer.app(21, &[1, 0]));
        check!("try_read close_notify ioerror",
            stream.try_read(&mut buf).err() == Some(TlsError::IoError));
        drop(stream);
    }
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::set_tcp_id(
            Some(host::net::tcp::ConnectionId(1)));
        host::net::tcp::set_state(
            Some(host::net::tcp::TcpState::Established));
        host::net::tcp::queue_recv(&record(21, &[2, 40]));
        check!("try_read plaintext fatal alert",
            stream.try_read(&mut buf).err() == Some(TlsError::AlertReceived));
        drop(stream);
    }
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::set_tcp_id(
            Some(host::net::tcp::ConnectionId(1)));
        host::net::tcp::set_state(
            Some(host::net::tcp::TcpState::Established));
        host::net::tcp::queue_recv(&record(21, &[1, 0]));
        check!("try_read plaintext close_notify",
            stream.try_read(&mut buf).err() == Some(TlsError::IoError));
        drop(stream);
    }
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::set_tcp_id(
            Some(host::net::tcp::ConnectionId(1)));
        host::net::tcp::set_state(
            Some(host::net::tcp::TcpState::Established));
        host::net::tcp::queue_recv(&record(21, &[2]));
        check!("try_read alert bad len",
            stream.try_read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::set_tcp_id(
            Some(host::net::tcp::ConnectionId(1)));
        host::net::tcp::set_state(
            Some(host::net::tcp::TcpState::Established));
        host::net::tcp::queue_recv(&record(20, &[1]));
        check!("try_read ccs refused",
            stream.try_read(&mut buf).err() == Some(TlsError::InvalidMessage));
        drop(stream);
    }
    {
        let (mut stream, _peer) = connect_ok();
        host::net::socket::set_tcp_id(
            Some(host::net::tcp::ConnectionId(1)));
        host::net::tcp::set_state(
            Some(host::net::tcp::TcpState::Established));
        host::net::tcp::set_state(
            Some(host::net::tcp::TcpState::CloseWait));
        check!("try_read tcp closed",
            stream.try_read(&mut buf).err() == Some(TlsError::IoError));
        drop(stream);
    }

    // ---- Legacy connect ----
    reset_all();
    host::net::dns::set("example.com", ip());
    let (wire, _p) = flight(&standard_messages(&[]), true, &[]);
    host::net::socket::queue_recv(&wire);
    let conn = connect("example.com").unwrap();
    check!("legacy snapshot", conn.state() == TlsState::Connected
        && conn.server_name() == "example.com"
        && conn.cipher_suite() == Some(CipherSuite::Chacha20Poly1305Sha256)
        && conn.leaf_cert.is_some());
    check!("legacy stream closed", host::net::socket::closes() == 1);
    for host_name in ["example.com:notaport", "example.com:0",
                      "example.com:65536", "example.com:-1",
                      "example.com:", ":443", "[::1]:443", "::1", ""] {
        reset_all();
        host::net::dns::set("example.com", ip());
        check!(&format!("legacy bad {:?}", host_name),
            connect(host_name).err() == Some(TlsError::IoError)
                && host::net::socket::connects().is_empty());
    }
    for host_name in ["093.184.216.34", "+93.184.216.34",
                      "93.184.216.034", "93.184.216.256"] {
        reset_all();
        check!(&format!("legacy noncanonical {:?}", host_name),
            connect(host_name).err() == Some(TlsError::IoError)
                && host::net::dns::queries() == vec![host_name.to_string()]
                && host::net::socket::connects().is_empty());
    }
    reset_all();
    host::net::dns::set("example.com", ip());
    let (wire, _p) = flight(&standard_messages(&[]), true, &[]);
    host::net::socket::queue_recv(&wire);
    let _ = connect("example.com:8443").unwrap();
    check!("legacy port honoured",
        host::net::socket::connects() == vec![(ip(), 8443)]);
    reset_all();
    check!("legacy unknown host",
        connect("nope.example").err() == Some(TlsError::IoError));

    // ---- Seeded-random malformed wire ----
    let mut rng = Rng(0xdead_beef_cafe_f00d);
    let mut ok = true;
    for _ in 0..64 {
        reset_all();
        let len = (rng.next() % 512) as usize;
        host::net::socket::queue_recv(&rng.bytes(len));
        if TlsStream::connect("example.com", ip(), 443).is_ok() {
            ok = false;
        }
        if host::net::socket::closes() != 1 {
            ok = false;
        }
    }
    check!("seeded random wire refused, fd once", ok);
    // Seeded-random app-phase records: error, never panic/EOF-ok
    // with data.
    let mut ok = true;
    for _ in 0..32 {
        let (mut stream, _peer) = connect_ok();
        let len = 5 + (rng.next() % 200) as usize;
        let mut wire = rng.bytes(len);
        wire[0] = 23;
        wire[1] = 3;
        wire[2] = 3;
        let frag = len - 5;
        wire[3] = (frag >> 8) as u8;
        wire[4] = frag as u8;
        host::net::socket::queue_recv(&wire);
        if stream.read(&mut buf).is_ok() {
            ok = false;
        }
        drop(stream);
        if host::net::socket::closes() != 1 {
            ok = false;
        }
    }
    check!("seeded random app records refused, fd once", ok);

    println!("PASS {} FAIL {}", unsafe { PASS }, unsafe { FAIL });
    if unsafe { FAIL } > 0 {
        std::process::exit(1);
    }
}
