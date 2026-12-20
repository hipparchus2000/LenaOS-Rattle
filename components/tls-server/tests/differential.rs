// Differential tests for src/lib.rt. UNVERIFIED as Rattle;
// run against the contract-stripped Rust. The test side is a
// small TLS 1.3 client written from RFC 8446 (key schedule,
// transcript, Finished and CertificateVerify verification,
// record protection) using the sibling crypto components, so
// the server state machine is checked against an independent
// construction of the protocol, not against its own outputs.
// The certificate for private scalar 1 is additionally pinned
// to values verified 20 Dec 2026 with OpenSSL 3.0.13
// (x509 subject/issuer/dates/extensions, SHA-256 fingerprint,
// SPKI pin via `openssl pkey -outform DER` + Python hashlib,
// and `openssl dgst -sha256 -verify` on the TBS: Verified
// OK). A full OpenSSL-client handshake against the stripped
// server (openssl s_client over a local socket bridge,
// TLS 1.3 + ChaCha20-Poly1305 + X25519 +
// ecdsa_secp256r1_sha256, app data both ways, client
// close_notify)
// was also run 20 Dec 2026 and passed; see README. Findings
// are pinned as-is, not fixed.
//
// Strip recipe (sibling components as modules; a
// DETERMINISTIC TEST DOUBLE for crate::rng -- wiring only,
// not entropy; alloc:: rewritten to std:: as in ecdsa):
//   { for m in bignum sha256 hkdf chacha20-poly1305 ecdsa x25519; do
//       n=$(echo $m | tr - _); echo "pub mod $n {";
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]' \
//         ../$m/src/lib.rt | sed 's/alloc::/std::/g'; echo '}'; done;
//     echo 'pub mod rng { use std::sync::atomic::{AtomicU64, Ordering}; static S: AtomicU64 = AtomicU64::new(0x12345678); pub fn fill_bytes(b: &mut [u8]) { for x in b.iter_mut() { let mut v=S.load(Ordering::SeqCst); v^=v<<13; v^=v>>7; v^=v<<17; S.store(v,Ordering::SeqCst); *x=(v>>32) as u8; } } }';
//     echo 'pub mod tls_server {';
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt | sed 's/alloc::/std::/g'; echo '}'; } > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-tls-server
//   /tmp/diff-tls-server
// (rustc on this machine: ~/.cargo/bin/rustc.) Server log
// lines ([tls-server] ...) on stdout are the component's own
// println! calls, kept verbatim. Rattle verification is
// still outstanding (next VM session) -- a stripped-Rust
// pass proves the bodies, not the contracts.
#[path = "lib.rs"]
mod lib;
pub use lib::{bignum, chacha20_poly1305, ecdsa, hkdf, rng, sha256, x25519};
use lib::tls_server::*;
use chacha20_poly1305::ChaCha20Poly1305;

// ---------- helpers ----------
fn record(ct: u8, version: [u8; 2], fragment: &[u8]) -> Vec<u8> {
    let mut out = vec![ct, version[0], version[1]];
    out.extend_from_slice(&(fragment.len() as u16).to_be_bytes());
    out.extend_from_slice(fragment);
    out
}
fn hs_msg(t: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![t, (body.len() >> 16) as u8, (body.len() >> 8) as u8, body.len() as u8];
    out.extend_from_slice(body);
    out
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
    assert_eq!(pos, wire.len(), "trailing wire bytes");
    out
}
fn nonce(iv: &[u8; 12], seq: u64) -> [u8; 12] {
    let mut n = *iv;
    for i in 0..8 { n[4 + i] ^= seq.to_be_bytes()[i]; }
    n
}
fn expand_key(secret: &[u8; 32]) -> [u8; 32] {
    let v = hkdf::expand_label(secret, hkdf::labels::KEY, &[], 32);
    let mut out = [0u8; 32]; out.copy_from_slice(&v); out
}
fn expand_iv(secret: &[u8; 32]) -> [u8; 12] {
    let v = hkdf::expand_label(secret, hkdf::labels::IV, &[], 12);
    let mut out = [0u8; 12]; out.copy_from_slice(&v); out
}
fn encrypt_record(key: &[u8; 32], iv: &[u8; 12], seq: u64, inner_type: u8, content: &[u8]) -> Vec<u8> {
    encrypt_record_pad(key, iv, seq, inner_type, content, 0)
}
fn encrypt_record_pad(key: &[u8; 32], iv: &[u8; 12], seq: u64, inner_type: u8, content: &[u8], pad: usize) -> Vec<u8> {
    let mut inner = content.to_vec();
    inner.push(inner_type);
    inner.extend(std::iter::repeat(0u8).take(pad));
    let header = [23u8, 0x03, 0x03, ((inner.len() + 16) >> 8) as u8, (inner.len() + 16) as u8];
    let tag = ChaCha20Poly1305::encrypt_in_place(key, &nonce(iv, seq), &header, &mut inner);
    let mut out = header.to_vec();
    out.extend_from_slice(&inner);
    out.extend_from_slice(&tag);
    out
}
fn decrypt_record(key: &[u8; 32], iv: &[u8; 12], seq: u64, header: &[u8; 5], fragment: &[u8]) -> Option<(u8, Vec<u8>)> {
    if fragment.len() < 16 { return None; }
    let (ct, tag) = fragment.split_at(fragment.len() - 16);
    let mut buf = ct.to_vec();
    let mut tag_arr = [0u8; 16]; tag_arr.copy_from_slice(tag);
    if !ChaCha20Poly1305::decrypt_in_place(key, &nonce(iv, seq), header, &mut buf, &tag_arr) {
        return None;
    }
    let mut end = buf.len();
    while end > 0 && buf[end - 1] == 0 { end -= 1; }
    if end == 0 { return None; }
    Some((buf[end - 1], buf[..end - 1].to_vec()))
}

// ---------- ClientHello builder ----------
struct Hello {
    session_id: Vec<u8>,
    suites_raw: Vec<u8>,
    compression: Vec<u8>,
    legacy_version: u16,
    record_version: [u8; 2],
    versions: Vec<u16>,
    share: Option<[u8; 32]>,
    extra_share_ext: bool,
    sigalgs: Vec<u16>,
    extra_exts: Vec<u8>,
    ext_trailing: Vec<u8>,
    body_trailing: Vec<u8>,
}
impl Default for Hello {
    fn default() -> Self {
        Hello {
            session_id: vec![0xABu8; 32],
            suites_raw: vec![0x13, 0x03],
            compression: vec![0],
            legacy_version: 0x0303,
            record_version: [0x03, 0x01],
            versions: vec![0x0304],
            share: None, // filled by caller with the client public key
            extra_share_ext: false,
            sigalgs: vec![0x0403],
            extra_exts: Vec::new(),
            ext_trailing: Vec::new(),
            body_trailing: Vec::new(),
        }
    }
}
fn ext(t: u16, data: &[u8]) -> Vec<u8> {
    let mut out = t.to_be_bytes().to_vec();
    out.extend_from_slice(&(data.len() as u16).to_be_bytes());
    out.extend_from_slice(data);
    out
}
fn key_share_ext(share: &[u8; 32]) -> Vec<u8> {
    let mut data = 36u16.to_be_bytes().to_vec();
    data.extend_from_slice(&0x001Du16.to_be_bytes());
    data.extend_from_slice(&32u16.to_be_bytes());
    data.extend_from_slice(share);
    ext(0x0033, &data)
}
fn hello_body(h: &Hello, client_public: &[u8; 32]) -> Vec<u8> {
    let mut body = h.legacy_version.to_be_bytes().to_vec();
    body.extend_from_slice(&[0x42u8; 32]); // client random
    body.push(h.session_id.len() as u8);
    body.extend_from_slice(&h.session_id);
    body.extend_from_slice(&(h.suites_raw.len() as u16).to_be_bytes());
    body.extend_from_slice(&h.suites_raw);
    body.push(h.compression.len() as u8);
    body.extend_from_slice(&h.compression);
    let mut exts = Vec::new();
    if !h.versions.is_empty() {
        let mut data = vec![(h.versions.len() * 2) as u8];
        for v in &h.versions { data.extend_from_slice(&v.to_be_bytes()); }
        exts.extend_from_slice(&ext(0x002B, &data));
    }
    if let Some(share) = &h.share {
        exts.extend_from_slice(&key_share_ext(share));
    } else {
        exts.extend_from_slice(&key_share_ext(client_public));
    }
    if h.extra_share_ext {
        // A second key_share extension: duplicate, last wins.
        exts.extend_from_slice(&key_share_ext(client_public));
    }
    if !h.sigalgs.is_empty() {
        let mut data = ((h.sigalgs.len() * 2) as u16).to_be_bytes().to_vec();
        for s in &h.sigalgs { data.extend_from_slice(&s.to_be_bytes()); }
        exts.extend_from_slice(&ext(0x000D, &data));
    }
    exts.extend_from_slice(&h.extra_exts);
    exts.extend_from_slice(&h.ext_trailing);
    body.extend_from_slice(&(exts.len() as u16).to_be_bytes());
    body.extend_from_slice(&exts);
    body.extend_from_slice(&h.body_trailing);
    body
}

// ---------- test-side client state ----------
struct Client {
    transcript: Vec<u8>,
    client_hs_secret: [u8; 32],
    server_hs_secret: [u8; 32],
    client_app_secret: [u8; 32],
    server_app_secret: [u8; 32],
    client_hs_seq: u64,
    client_app_seq: u64,
    server_app_seq: u64,
    // parsed server flight, for assertions
    sh_session_id: Vec<u8>,
    sh_suite: u16,
    ee_body: Vec<u8>,
    cert_entry: Vec<u8>,
    cv_scheme: u16,
    cv_sig: Vec<u8>,
    cv_ok: bool,
    server_finished_ok: bool,
    flight_types: Vec<u8>,
    ccs_fragment: Vec<u8>,
}
impl Client {
    fn finished_record(&mut self) -> Vec<u8> {
        let key_v = hkdf::expand_label(&self.client_hs_secret, hkdf::labels::FINISHED, &[], 32);
        let mut key = [0u8; 32]; key.copy_from_slice(&key_v);
        let verify = sha256::hmac(&key, &sha256::hash(&self.transcript));
        let msg = hs_msg(20, &verify);
        let rec = encrypt_record(&expand_key(&self.client_hs_secret),
            &expand_iv(&self.client_hs_secret), self.client_hs_seq, 22, &msg);
        self.client_hs_seq += 1;
        rec
    }
    fn app_record(&mut self, content: &[u8]) -> Vec<u8> {
        let rec = encrypt_record(&expand_key(&self.client_app_secret),
            &expand_iv(&self.client_app_secret), self.client_app_seq, 23, content);
        self.client_app_seq += 1;
        rec
    }
    fn handshake_record_app_keys(&mut self, msg: &[u8]) -> Vec<u8> {
        let rec = encrypt_record(&expand_key(&self.client_app_secret),
            &expand_iv(&self.client_app_secret), self.client_app_seq, 22, msg);
        self.client_app_seq += 1;
        rec
    }
    fn decrypt_server_app(&mut self, wire: &[u8]) -> Vec<(u8, Vec<u8>)> {
        let mut out = Vec::new();
        for (ct, header, fragment) in records(wire) {
            assert_eq!(ct, 23);
            let (inner, content) = decrypt_record(&expand_key(&self.server_app_secret),
                &expand_iv(&self.server_app_secret), self.server_app_seq, &header, &fragment)
                .expect("server app record decrypts");
            self.server_app_seq += 1;
            out.push((inner, content));
        }
        out
    }
    fn roll_client_app_secret(&mut self) {
        let next = hkdf::expand_label(&self.client_app_secret, b"traffic upd", &[], 32);
        self.client_app_secret.copy_from_slice(&next);
        self.client_app_seq = 0;
    }
}

fn identity() -> ServerIdentity {
    let mut k = [0u8; 32];
    k[31] = 1;
    identity_from_private_key(&k).expect("scalar 1 is valid")
}

/// Feed a ClientHello, parse and verify the server flight.
/// Returns the session (in ClientFinished) and client state.
fn start(h: &Hello) -> (TlsServerSession, Client) { start_suffix(h, &[]) }
fn start_suffix(h: &Hello, fragment_suffix: &[u8]) -> (TlsServerSession, Client) {
    let mut client_private = [0x11u8; 32];
    let client_public = x25519::public_key_from_private(&mut client_private);
    let body = hello_body(h, &client_public);
    let ch_msg = hs_msg(1, &body);
    let mut fragment = ch_msg.clone();
    fragment.extend_from_slice(fragment_suffix);
    let ch_record = record(22, h.record_version, &fragment);
    let mut session = TlsServerSession::new(&identity());
    let (wire, plain) = session.feed(&ch_record).expect("ClientHello accepted");
    assert!(plain.is_empty());
    let recs = records(&wire);
    let flight_types: Vec<u8> = recs.iter().map(|r| r.0).collect();
    assert_eq!(flight_types, vec![22, 20, 23], "SH, CCS, encrypted flight");
    let sh = &recs[0].2;
    assert_eq!(sh[0], 2, "ServerHello type");
    let sh_body = &sh[4..];
    let sid_len = sh_body[34] as usize;
    let sh_session_id = sh_body[35..35 + sid_len].to_vec();
    let mut pos = 35 + sid_len;
    let sh_suite = u16::from_be_bytes([sh_body[pos], sh_body[pos + 1]]);
    pos += 2 + 1; // suite + compression
    let exts_len = u16::from_be_bytes([sh_body[pos], sh_body[pos + 1]]) as usize;
    pos += 2;
    let exts_end = pos + exts_len;
    let mut server_share = [0u8; 32];
    let mut saw_versions = false;
    while pos + 4 <= exts_end {
        let t = u16::from_be_bytes([sh_body[pos], sh_body[pos + 1]]);
        let l = u16::from_be_bytes([sh_body[pos + 2], sh_body[pos + 3]]) as usize;
        let data = &sh_body[pos + 4..pos + 4 + l];
        if t == 0x002B { saw_versions = data == [0x03, 0x04]; }
        if t == 0x0033 {
            assert_eq!(&data[0..2], &[0x00, 0x1D]);
            server_share.copy_from_slice(&data[4..36]);
        }
        pos += 4 + l;
    }
    assert!(saw_versions, "supported_versions 0x0304 in ServerHello");

    let mut transcript = ch_msg.clone();
    transcript.extend_from_slice(sh);
    let shared = x25519::shared_secret(&client_private, &server_share);
    let early = hkdf::extract(&[0u8; 32], &[0u8; 32]);
    let derived = hkdf::derive_secret(&early, hkdf::labels::DERIVED, &[]);
    let hs_secret = hkdf::extract(&derived, &shared);
    let client_hs_secret = hkdf::derive_secret(&hs_secret, hkdf::labels::CLIENT_HANDSHAKE_TRAFFIC, &transcript);
    let server_hs_secret = hkdf::derive_secret(&hs_secret, hkdf::labels::SERVER_HANDSHAKE_TRAFFIC, &transcript);

    let (inner, flight_plain) = decrypt_record(&expand_key(&server_hs_secret),
        &expand_iv(&server_hs_secret), 0, &recs[2].1, &recs[2].2)
        .expect("encrypted flight decrypts");
    assert_eq!(inner, 22);
    // Parse EE, Certificate, CertificateVerify, Finished.
    let mut msgs: Vec<(u8, Vec<u8>, Vec<u8>)> = Vec::new();
    let mut p = 0;
    while p + 4 <= flight_plain.len() {
        let len = ((flight_plain[p + 1] as usize) << 16)
            | ((flight_plain[p + 2] as usize) << 8) | flight_plain[p + 3] as usize;
        msgs.push((flight_plain[p], flight_plain[p + 4..p + 4 + len].to_vec(),
                   flight_plain[p..p + 4 + len].to_vec()));
        p += 4 + len;
    }
    assert_eq!(p, flight_plain.len());
    assert_eq!(msgs.iter().map(|m| m.0).collect::<Vec<_>>(), vec![8, 11, 15, 20]);
    let ee_body = msgs[0].1.clone();
    transcript.extend_from_slice(&msgs[0].2);
    // Certificate: context len, list len, entry len, cert, ext len.
    let cert_body = &msgs[1].1;
    assert_eq!(cert_body[0], 0, "empty certificate_request_context");
    let entry_len = ((cert_body[4] as usize) << 16)
        | ((cert_body[5] as usize) << 8) | cert_body[6] as usize;
    let cert_entry = cert_body[7..7 + entry_len].to_vec();
    assert_eq!(&cert_body[7 + entry_len..7 + entry_len + 2], &[0, 0]);
    transcript.extend_from_slice(&msgs[1].2);
    // CertificateVerify over CH..Certificate.
    let cv_body = &msgs[2].1;
    let cv_scheme = u16::from_be_bytes([cv_body[0], cv_body[1]]);
    let cv_sig_len = u16::from_be_bytes([cv_body[2], cv_body[3]]) as usize;
    let cv_sig = cv_body[4..4 + cv_sig_len].to_vec();
    let mut signed = vec![0x20u8; 64];
    signed.extend_from_slice(b"TLS 1.3, server CertificateVerify");
    signed.push(0);
    signed.extend_from_slice(&sha256::hash(&transcript));
    let digest = sha256::hash(&signed);
    // Public point from the certificate (uncompressed 0x04||x||y;
    // scalar 1, so this is the generator, but parse it anyway).
    let cert = &cert_entry;
    let point_at = cert.windows(3).position(|w| w == [0x03, 0x42, 0x00]).unwrap() + 3;
    assert_eq!(cert[point_at], 0x04);
    let qx = &cert[point_at + 1..point_at + 33];
    let qy = &cert[point_at + 33..point_at + 65];
    // DER ECDSA sig: SEQ { INT r, INT s }.
    let (r, s) = parse_der_sig(&cv_sig);
    let cv_ok = ecdsa::verify(ecdsa::Curve::P256, qx, qy, &digest, &r, &s);
    transcript.extend_from_slice(&msgs[2].2);
    // Server Finished over CH..CertificateVerify.
    let fin_key_v = hkdf::expand_label(&server_hs_secret, hkdf::labels::FINISHED, &[], 32);
    let mut fin_key = [0u8; 32]; fin_key.copy_from_slice(&fin_key_v);
    let expected = sha256::hmac(&fin_key, &sha256::hash(&transcript));
    let server_finished_ok = expected[..] == msgs[3].1[..];
    transcript.extend_from_slice(&msgs[3].2);
    // Application secrets.
    let derived = hkdf::derive_secret(&hs_secret, hkdf::labels::DERIVED, &[]);
    let master = hkdf::extract(&derived, &[0u8; 32]);
    let client_app_secret = hkdf::derive_secret(&master, hkdf::labels::CLIENT_APPLICATION_TRAFFIC, &transcript);
    let server_app_secret = hkdf::derive_secret(&master, hkdf::labels::SERVER_APPLICATION_TRAFFIC, &transcript);

    (session, Client {
        transcript, client_hs_secret, server_hs_secret,
        client_app_secret, server_app_secret,
        client_hs_seq: 0, client_app_seq: 0, server_app_seq: 0,
        sh_session_id, sh_suite, ee_body, cert_entry,
        cv_scheme, cv_sig, cv_ok, server_finished_ok,
        flight_types, ccs_fragment: recs[1].2.clone(),
    })
}
fn parse_der_sig(sig: &[u8]) -> (Vec<u8>, Vec<u8>) {
    assert_eq!(sig[0], 0x30);
    let mut pos = 2;
    if sig[1] & 0x80 != 0 { pos += (sig[1] & 0x7f) as usize; }
    let read_int = |pos: &mut usize| -> Vec<u8> {
        assert_eq!(sig[*pos], 0x02);
        let len = sig[*pos + 1] as usize;
        let mut v = sig[*pos + 2..*pos + 2 + len].to_vec();
        *pos += 2 + len;
        while v.len() > 1 && v[0] == 0 { v.remove(0); }
        v
    };
    let r = read_int(&mut pos);
    let s = read_int(&mut pos);
    (r, s)
}
fn established() -> (TlsServerSession, Client) {
    let (mut session, mut client) = start(&Hello::default());
    let fin = client.finished_record();
    let (wire, plain) = session.feed(&fin).expect("client Finished accepted");
    assert!(wire.is_empty() && plain.is_empty());
    assert!(session.is_established());
    (session, client)
}
fn hello_record(h: &Hello) -> Vec<u8> {
    let mut client_private = [0x11u8; 32];
    let client_public = x25519::public_key_from_private(&mut client_private);
    record(22, h.record_version, &hs_msg(1, &hello_body(h, &client_public)))
}
fn expect_hello_error(h: &Hello) -> (TlsError, Vec<u8>) {
    let mut session = TlsServerSession::new(&identity());
    let err = session.feed(&hello_record(h)).unwrap_err();
    assert!(session.is_closed());
    let alert = session.take_pending_alert();
    (err, alert)
}

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}");
        pass += 1;
        println!("PASS {name}");
    };

    // ----- certificate identity (OpenSSL-verified pins) -----
    let id = identity();
    check("cert-scalar1-openssl-pins", id.cert_der.len() == 363
        && id.spki_pin == "XNJS+wzokyQ2+vjM0QQJgbie5K1rn+niorfnGqyyfNM="
        && fingerprint(&id.cert_der)
            == "7C:37:48:AD:85:1C:11:38:13:F5:28:D8:F2:4F:CA:14:7E:FE:93:C3:C0:84:B5:F6:E1:3A:D2:53:18:64:91:09");
    let id_again = identity();
    check("cert-deterministic", id_again.cert_der == id.cert_der
        && id_again.spki_pin == id.spki_pin
        && fingerprint(&id.cert_der).len() == 95);
    check("cert-fields-present",
        id.cert_der.windows(6).any(|w| w == b"lenaos")
        && id.cert_der.windows(13).any(|w| w == b"200101000000Z")
        && id.cert_der.windows(13).any(|w| w == b"491231235959Z"));
    check("identity-invalid-scalars-none",
        identity_from_private_key(&[0u8; 32]).is_none()
        && identity_from_private_key(&[0xFFu8; 32]).is_none());
    let generated = generate_identity();
    check("generate-identity", generated.cert_der.len() > 300
        && generated.spki_pin.len() == 44
        && identity_from_private_key(&generated.private_key).unwrap().cert_der
            == generated.cert_der);

    // ----- full handshake, verified by the test client -----
    let (mut session, mut client) = start(&Hello::default());
    check("flight-shape", client.flight_types == vec![22, 20, 23]
        && client.ccs_fragment == vec![1]
        && client.sh_suite == 0x1303
        && client.sh_session_id == vec![0xABu8; 32]
        && client.ee_body == vec![0, 0]);
    check("flight-cert-is-identity", client.cert_entry == id.cert_der);
    check("certificate-verify-valid", client.cv_scheme == 0x0403
        && client.cv_ok && !client.cv_sig.is_empty());
    check("server-finished-valid", client.server_finished_ok);
    check("not-established-before-client-finished",
        !session.is_established() && !session.is_closed());
    let fin = client.finished_record();
    let (wire, plain) = session.feed(&fin).unwrap();
    check("client-finished-establishes", session.is_established()
        && wire.is_empty() && plain.is_empty());

    // Application data both ways, padding, empty, chunking.
    let rec = client.app_record(b"hello server");
    let (wire, plain) = session.feed(&rec).unwrap();
    check("app-data-client-to-server", plain == b"hello server" && wire.is_empty());
    let wire = session.encrypt_app(b"hello client");
    check("app-data-server-to-client",
        client.decrypt_server_app(&wire) == vec![(23, b"hello client".to_vec())]);
    let mut padded = encrypt_record_pad(&expand_key(&client.client_app_secret),
        &expand_iv(&client.client_app_secret), client.client_app_seq, 23, b"padded", 100);
    client.client_app_seq += 1;
    let (_, plain) = session.feed(&padded).unwrap();
    padded.clear();
    check("app-data-padding-accepted", plain == b"padded");
    let wire = session.encrypt_app(&[]);
    check("encrypt-app-empty-emits-record",
        client.decrypt_server_app(&wire) == vec![(23, Vec::new())]);
    let big = vec![0x5Au8; 40000];
    let wire = session.encrypt_app(&big);
    let parts = client.decrypt_server_app(&wire);
    check("encrypt-app-chunks-16k", parts.len() == 3
        && parts[0].1.len() == 16384 && parts[1].1.len() == 16384
        && parts[2].1.len() == 40000 - 32768
        && parts.iter().all(|p| p.0 == 23));
    let wire = session.encrypt_app(&vec![1u8; 16384]);
    check("encrypt-app-exact-16k-one-record", records(&wire).len() == 1
        && client.decrypt_server_app(&wire)[0].1.len() == 16384);

    // close_notify from the server, then the session is dead.
    let wire = session.close_notify();
    check("close-notify-encrypted", session.is_closed()
        && client.decrypt_server_app(&wire) == vec![(21, vec![1, 0])]);
    check("feed-after-close-io-error",
        session.feed(b"x").unwrap_err() == TlsError::IoError);

    // Encrypted client alert: Ok with plaintext so far, closed.
    let (mut session, mut client) = established();
    let app = client.app_record(b"before alert");
    let alert = encrypt_record(&expand_key(&client.client_app_secret),
        &expand_iv(&client.client_app_secret), client.client_app_seq, 21, &[1, 0]);
    let mut both = app.clone();
    both.extend_from_slice(&alert);
    let (_, plain) = session.feed(&both).unwrap();
    check("client-alert-delivers-plain-then-closed",
        plain == b"before alert" && session.is_closed());

    // ----- split / coalesced feeding -----
    // ClientHello byte by byte.
    let mut session = TlsServerSession::new(&identity());
    let ch = hello_record(&Hello::default());
    let mut flight = Vec::new();
    for (i, b) in ch.iter().enumerate() {
        let (wire, _) = session.feed(&[*b]).unwrap();
        if i + 1 < ch.len() { assert!(wire.is_empty()); }
        flight.extend_from_slice(&wire);
    }
    check("clienthello-byte-by-byte", records(&flight).len() == 3);
    // ClientHello split across two handshake records.
    let mut session = TlsServerSession::new(&identity());
    let msg = hs_msg(1, &hello_body(&Hello::default(), &{
        let mut p = [0x11u8; 32]; x25519::public_key_from_private(&mut p)
    }));
    let (wire, _) = session.feed(&record(22, [3, 1], &msg[..50])).unwrap();
    let (wire2, _) = session.feed(&record(22, [3, 1], &msg[50..])).unwrap();
    check("clienthello-split-records", wire.is_empty() && records(&wire2).len() == 3);
    // CCS + Finished + app data coalesced in one feed.
    let (mut session, mut client) = start(&Hello::default());
    let mut coalesced = record(20, [3, 3], &[1]);
    coalesced.extend_from_slice(&client.finished_record());
    coalesced.extend_from_slice(&client.app_record(b"coalesced"));
    let (_, plain) = session.feed(&coalesced).unwrap();
    check("ccs-finished-app-coalesced",
        plain == b"coalesced" && session.is_established());
    // Incomplete record waits, does not error.
    let mut session = TlsServerSession::new(&identity());
    let (wire, plain) = session.feed(&[22, 3, 1, 0]).unwrap();
    check("incomplete-record-waits", wire.is_empty() && plain.is_empty()
        && !session.is_closed());

    // ----- KeyUpdate -----
    let (mut session, mut client) = established();
    let ku = client.handshake_record_app_keys(&hs_msg(24, &[0]));
    let (wire, plain) = session.feed(&ku).unwrap();
    client.roll_client_app_secret();
    let rec = client.app_record(b"after key update");
    let (_, plain2) = session.feed(&rec).unwrap();
    check("keyupdate-rolls-client-keys", wire.is_empty() && plain.is_empty()
        && plain2 == b"after key update");
    // FINDING pin: update_requested=1 gets no KeyUpdate back;
    // the next server record is application data under the
    // old keys (RFC 8446 4.6.3 says MUST send KeyUpdate).
    let (mut session, mut client) = established();
    let ku = client.handshake_record_app_keys(&hs_msg(24, &[1]));
    let (wire, _) = session.feed(&ku).unwrap();
    client.roll_client_app_secret();
    let server_wire = session.encrypt_app(b"still old keys");
    check("keyupdate-requested-ignored-finding", wire.is_empty()
        && client.decrypt_server_app(&server_wire)
            == vec![(23, b"still old keys".to_vec())]);
    // FINDING pin: KeyUpdate body is never read -- empty body
    // (and any byte) rolls the keys just the same.
    let (mut session, mut client) = established();
    let ku = client.handshake_record_app_keys(&hs_msg(24, &[]));
    session.feed(&ku).unwrap();
    client.roll_client_app_secret();
    let rec = client.app_record(b"empty keyupdate body");
    let (_, plain) = session.feed(&rec).unwrap();
    check("keyupdate-empty-body-accepted-finding", plain == b"empty keyupdate body");

    // ----- malformed / refused ClientHellos (alerts) -----
    let mut h = Hello::default();
    h.suites_raw = vec![0x13, 0x01]; // AES-128-GCM only
    let (err, alert) = expect_hello_error(&h);
    check("no-chacha-suite-alert", err == TlsError::UnsupportedCipherSuite
        && alert == vec![21, 3, 3, 0, 2, 2, 40]);
    let mut h = Hello::default();
    h.versions = vec![0x0303];
    let (err, alert) = expect_hello_error(&h);
    check("no-tls13-alert-70", err == TlsError::UnsupportedVersion
        && alert == vec![21, 3, 3, 0, 2, 2, 70]);
    let mut h = Hello::default();
    h.share = Some([0u8; 32]); // small-order: shared secret zero
    let (err, alert) = expect_hello_error(&h);
    check("small-order-share-refused", err == TlsError::HandshakeFailure
        && alert == vec![21, 3, 3, 0, 2, 2, 40]);
    let mut h = Hello::default();
    h.sigalgs = vec![0x0804]; // rsa_pss_rsae_sha256 only
    let (err, _) = expect_hello_error(&h);
    check("no-ecdsa-sigalg-refused", err == TlsError::UnsupportedSignatureScheme);
    // No key_share extension at all (no HelloRetryRequest).
    let mut h = Hello::default();
    h.share = Some([0u8; 32]);
    h.extra_exts = Vec::new();
    // Build by hand: default hello minus key_share is easier
    // via a share of the wrong group -- use extra_exts trick:
    // instead send a hello whose only share is secp256r1.
    let mut body = hello_body(&Hello::default(), &{
        let mut p = [0x11u8; 32]; x25519::public_key_from_private(&mut p)
    });
    // Patch group 0x001D -> 0x0017 in the key_share extension.
    let at = body.windows(2).position(|w| w == [0x00, 0x1D]).unwrap();
    body[at + 1] = 0x17;
    let mut session = TlsServerSession::new(&identity());
    let err = session.feed(&record(22, [3, 1], &hs_msg(1, &body))).unwrap_err();
    check("no-x25519-share-refused", err == TlsError::HandshakeFailure
        && session.take_pending_alert() == vec![21, 3, 3, 0, 2, 2, 40]
        && session.take_pending_alert().is_empty());
    // Truncated / garbage ClientHello body: parse error maps
    // to handshake_failure (40), not decode_error (50).
    let mut session = TlsServerSession::new(&identity());
    let err = session.feed(&record(22, [3, 1], &hs_msg(1, &[0x03, 0x03, 1, 2]))).unwrap_err();
    check("truncated-hello-alert-40-finding", err == TlsError::InvalidMessage
        && session.take_pending_alert() == vec![21, 3, 3, 0, 2, 2, 40]);

    // ----- record-layer rejects -----
    let mut session = TlsServerSession::new(&identity());
    check("unknown-record-type-rejects",
        session.feed(&record(99, [3, 3], &[1, 2, 3])).unwrap_err()
            == TlsError::InvalidMessage && session.is_closed());
    let mut session = TlsServerSession::new(&identity());
    let mut oversized = vec![22u8, 3, 1];
    oversized.extend_from_slice(&((16384 + 1025) as u16).to_be_bytes());
    check("oversized-record-rejects",
        session.feed(&oversized).unwrap_err() == TlsError::InvalidMessage);
    let mut session = TlsServerSession::new(&identity());
    check("plaintext-alert-pre-handshake",
        session.feed(&record(21, [3, 3], &[2, 40])).unwrap_err()
            == TlsError::AlertReceived && session.is_closed());
    let mut session = TlsServerSession::new(&identity());
    check("encrypted-record-before-hello-rejects",
        session.feed(&record(23, [3, 3], &[0u8; 32])).unwrap_err()
            == TlsError::InvalidMessage);
    let mut session = TlsServerSession::new(&identity());
    check("wrong-handshake-type-rejects",
        session.feed(&record(22, [3, 1], &hs_msg(2, &[0u8; 40]))).unwrap_err()
            == TlsError::InvalidMessage);
    // Declared handshake length over the 64 KiB cap.
    let mut session = TlsServerSession::new(&identity());
    let mut big_msg = vec![1u8, 0x01, 0x00, 0x01]; // 65537
    big_msg.extend_from_slice(&[0u8; 100]);
    check("handshake-over-64k-rejects",
        session.feed(&record(22, [3, 1], &big_msg)).unwrap_err()
            == TlsError::InvalidMessage);

    // Bad Finished: error, closed, and NO alert to send.
    let (mut session, mut client) = start(&Hello::default());
    let bad_fin = encrypt_record(&expand_key(&client.client_hs_secret),
        &expand_iv(&client.client_hs_secret), 0, 22, &hs_msg(20, &[0u8; 32]));
    let err = session.feed(&bad_fin).unwrap_err();
    check("bad-finished-no-alert-finding", err == TlsError::BadFinished
        && session.is_closed() && session.take_pending_alert().is_empty());
    // App data before Finished (inner type 23 under hs keys).
    let (mut session, client) = start(&Hello::default());
    let early_app = encrypt_record(&expand_key(&client.client_hs_secret),
        &expand_iv(&client.client_hs_secret), 0, 23, b"too soon");
    check("app-data-before-finished-rejects",
        session.feed(&early_app).unwrap_err() == TlsError::InvalidMessage);
    // Tampered app record: BadRecordMac, no alert; plaintext
    // from a good record coalesced before it is lost.
    let (mut session, mut client) = established();
    let good = client.app_record(b"lost plaintext");
    let mut bad = client.app_record(b"tampered");
    let n = bad.len();
    bad[n - 1] ^= 1;
    let mut both = good;
    both.extend_from_slice(&bad);
    let err = session.feed(&both).unwrap_err();
    check("tampered-record-no-alert-plain-lost-finding",
        err == TlsError::BadRecordMac && session.is_closed()
        && session.take_pending_alert().is_empty());
    // Unknown inner content type.
    let (mut session, mut client) = established();
    let weird = encrypt_record(&expand_key(&client.client_app_secret),
        &expand_iv(&client.client_app_secret), client.client_app_seq, 99, b"?");
    check("unknown-inner-type-rejects",
        session.feed(&weird).unwrap_err() == TlsError::InvalidMessage);
    // Plaintext handshake record after Established.
    let (mut session, _client) = established();
    check("plaintext-handshake-after-established-rejects",
        session.feed(&record(22, [3, 3], &hs_msg(1, &[0u8; 40]))).unwrap_err()
            == TlsError::InvalidMessage);

    // ----- permissive-validation findings -----
    // FINDING: CCS skipped in any phase, any content; also
    // zero-length handshake/CCS records ignored.
    let mut session = TlsServerSession::new(&identity());
    let mut junk = record(20, [3, 3], &[9, 9, 9]);
    junk.extend_from_slice(&record(22, [3, 1], &[]));
    junk.extend_from_slice(&record(20, [3, 3], &[]));
    junk.extend_from_slice(&hello_record(&Hello::default()));
    let (wire, _) = session.feed(&junk).unwrap();
    check("ccs-any-content-any-phase-finding", records(&wire).len() == 3);
    let (mut session, mut client) = established();
    let (wire, plain) = session.feed(&record(20, [3, 3], &[7, 7])).unwrap();
    let rec = client.app_record(b"still alive");
    let (_, plain2) = session.feed(&rec).unwrap();
    check("ccs-after-established-ignored-finding",
        wire.is_empty() && plain.is_empty() && plain2 == b"still alive");
    // FINDING: plaintext alert kills an Established session.
    let (mut session, _client) = established();
    check("plaintext-alert-after-established-finding",
        session.feed(&record(21, [3, 3], &[1, 0])).unwrap_err()
            == TlsError::AlertReceived && session.is_closed());
    // FINDING: legacy/record versions and compression never
    // checked; session_id over 32 bytes echoed.
    let mut h = Hello::default();
    h.legacy_version = 0x1234;
    h.record_version = [0x00, 0x00];
    h.compression = vec![0x63, 0x64]; // no null compression
    h.session_id = vec![0xCDu8; 40];
    let (_session, client) = start(&h);
    check("versions-compression-sessionid-unchecked-finding",
        client.sh_session_id == vec![0xCDu8; 40] && client.server_finished_ok);
    // FINDING: duplicate key_share extension (last wins --
    // here the duplicate is the real share, the first is
    // garbage), trailing extension bytes and trailing body
    // bytes all accepted.
    let mut h = Hello::default();
    h.share = Some([0x77u8; 32]);
    h.extra_share_ext = true;
    h.ext_trailing = vec![0x00]; // truncated extension header
    h.body_trailing = vec![0xDE, 0xAD, 0xBE, 0xEF];
    let (_session, client) = start(&h);
    check("duplicate-ext-trailing-garbage-finding", client.server_finished_ok);
    // FINDING: odd-length cipher-suite list false-positives
    // ChaCha by reading the compression-length byte (0x03)
    // as the low half of suite 0x1303.
    let mut h = Hello::default();
    h.suites_raw = vec![0x13]; // one byte; compression len 3 follows
    h.compression = vec![0, 0, 0];
    let (_session, client) = start(&h);
    check("odd-suites-false-positive-finding", client.server_finished_ok);
    // FINDING: extra plaintext handshake bytes coalesced
    // after the ClientHello poison the Finished parse: the
    // flight is sent, but the leftover second hello is parsed
    // before the (valid) client Finished and kills it.
    let (mut session, mut client) = start_suffix(&Hello::default(), &hs_msg(1, &[0u8; 40]));
    let fin = client.finished_record();
    check("coalesced-extra-hello-poisons-finished-finding",
        session.feed(&fin).unwrap_err() == TlsError::InvalidMessage
        && session.is_closed());

    // FINDING: encrypt_app before the handshake encrypts
    // under the all-zero key/IV and burns sequence numbers.
    let mut session = TlsServerSession::new(&identity());
    let wire = session.encrypt_app(b"zero key");
    let recs = records(&wire);
    let decrypted = decrypt_record(&[0u8; 32], &[0u8; 12], 0, &recs[0].1, &recs[0].2);
    check("encrypt-app-before-handshake-zero-key-finding",
        decrypted == Some((23, b"zero key".to_vec())) && !session.is_established());
    // close_notify before Established: empty, closed, no alert.
    let mut session = TlsServerSession::new(&identity());
    check("close-notify-before-established-empty",
        session.close_notify().is_empty() && session.is_closed());

    // Empty session_id: server still sends CCS (middlebox
    // compat is for non-empty ids) -- pinned.
    let mut h = Hello::default();
    h.session_id = Vec::new();
    let (_session, client) = start(&h);
    check("ccs-sent-for-empty-session-id", client.flight_types == vec![22, 20, 23]
        && client.sh_session_id.is_empty() && client.server_finished_ok);

    println!("{pass} checks passed");
}
