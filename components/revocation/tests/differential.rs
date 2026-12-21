// Differential vectors for src/lib.rt. Round 31
// (21 Dec 2026). Host x509 verify_signature accepts
// signatures starting 0xAA (or a forced verdict); DER
// structures are crafted here.
//   { echo 'pub mod revocation {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/\.lock()/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-revocation && timeout 60 /tmp/diff-revocation
// Boundary method (Jeff): limit-1/limit/limit+1, ~3
// seeded-random in range, 2 above, 2 below, storage-type
// boundaries and halfway points. Delete tests/lib.rs after.
#[path = "lib.rs"]
mod lib;
pub use lib::revocation;
use lib::revocation::host;
use lib::revocation::*;
use host::tls::x509::{Certificate, PublicKey};
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn tlv(tag: u8, value: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    if value.len() < 128 { out.push(value.len() as u8); }
    else if value.len() < 256 { out.extend_from_slice(&[0x81, value.len() as u8]); }
    else { out.extend_from_slice(&[0x82, (value.len() >> 8) as u8, value.len() as u8]); }
    out.extend_from_slice(value);
    out
}
fn seq(parts: &[Vec<u8>]) -> Vec<u8> { tlv(0x30, &parts.concat()) }
fn int(v: &[u8]) -> Vec<u8> { tlv(0x02, v) }
fn utc(s: &str) -> Vec<u8> { tlv(0x17, s.as_bytes()) }
fn gen(s: &str) -> Vec<u8> { tlv(0x18, s.as_bytes()) }
fn alg() -> Vec<u8> { seq(&[tlv(0x06, &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0b]), tlv(0x05, &[])]) }
fn bitstring(sig: &[u8]) -> Vec<u8> { let mut v = vec![0u8]; v.extend_from_slice(sig); tlv(0x03, &v) }
fn name_contents() -> Vec<u8> { tlv(0x31, &seq(&[tlv(0x06, &[0x55, 0x04, 0x03]), tlv(0x0c, b"Test CA")])) }
fn issuer() -> Certificate {
    Certificate {
        subject: name_contents(),
        issuer: name_contents(),
        serial: vec![0x01],
        public_key: PublicKey::Rsa(vec![1, 2, 3]),
        spki_bits: vec![9, 8, 7, 6],
        is_ca: Some(true),
        not_before: 0,
        not_after: u64::MAX,
        ..Default::default()
    }
}
fn leaf(serial: &[u8]) -> Certificate {
    Certificate { serial: serial.to_vec(), issuer: name_contents(), ..Default::default() }
}
fn make_crl(sig: &[u8], issuer_name: &[u8]) -> Vec<u8> {
    let entry = |s: &[u8]| seq(&[int(s), utc("261201000000Z")]);
    let tbs = seq(&[
        int(&[1]),
        alg(),
        tlv(0x30, issuer_name),
        utc("261220000000Z"),
        utc("270120000000Z"),
        seq(&[entry(&[0x10, 0x01]), entry(&[0x00, 0xAB])]),
    ]);
    seq(&[tbs, alg(), bitstring(sig)])
}
fn make_ocsp(status_tag: u8, serial: &[u8], this: &str, next: Option<&str>, sig: &[u8], good_hashes: bool) -> Vec<u8> {
    let iss = issuer();
    let mut name_tlv = vec![0x30u8];
    name_tlv.push(iss.subject.len() as u8);
    name_tlv.extend_from_slice(&iss.subject);
    let name_hash = if good_hashes { host::crypto::sha1::hash(&name_tlv).to_vec() } else { vec![0u8; 20] };
    let key_hash = host::crypto::sha1::hash(&iss.spki_bits).to_vec();
    let cert_id = seq(&[
        seq(&[tlv(0x06, &[0x2b, 0x0e, 0x03, 0x02, 0x1a]), tlv(0x05, &[])]),
        tlv(0x04, &name_hash),
        tlv(0x04, &key_hash),
        int(serial),
    ]);
    let status = if status_tag == 0xA1 { tlv(0xA1, &gen("20261201000000Z")) } else { tlv(status_tag, &[]) };
    let mut single_parts = vec![cert_id, status, gen(this)];
    if let Some(n) = next { single_parts.push(tlv(0xA0, &gen(n))); }
    let single = seq(&single_parts);
    let tbs = seq(&[
        tlv(0xA1, &tlv(0x30, &iss.subject)),
        gen("20261220000000Z"),
        seq(&[single]),
    ]);
    let basic = seq(&[tbs, alg(), bitstring(sig)]);
    let rb = seq(&[tlv(0x06, &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x30, 0x01, 0x01]), tlv(0x04, &basic)]);
    seq(&[tlv(0x0A, &[0]), tlv(0xA0, &rb)])
}
fn main() {
    host::tls::x509::set_verdict(None);
    host::net::reset();
    let iss = issuer();

    // CRL verify + status.
    let crl_der = make_crl(&[0xAA, 1, 2, 3], &iss.subject);
    let crl = verify_crl(&crl_der, &iss).expect("crl");
    check!("crl issuer recorded", crl.issuer == iss.subject);
    check!("crl serials parsed", crl.revoked_serials.len() == 2);
    check!("crl this_update parsed", crl.this_update > 1_700_000_000);
    check!("crl revoked", crl_status(&crl, &[0x10, 0x01], Some(crl.this_update)) == Ok(RevocationStatus::Revoked));
    check!("crl serial leading zero equal", crl_status(&crl, &[0xAB], Some(crl.this_update)) == Ok(RevocationStatus::Revoked));
    check!("crl good", crl_status(&crl, &[0x10, 0x02], Some(crl.this_update)) == Ok(RevocationStatus::Good));
    let after_next = crl.next_update.unwrap() + 1;
    check!("crl stale refused", crl_status(&crl, &[0x10, 0x02], Some(after_next)).is_err());
    check!("crl stale accepted without clock (finding)", crl_status(&crl, &[0x10, 0x02], None) == Ok(RevocationStatus::Good));
    check!("crl bad signature refused", verify_crl(&make_crl(&[0xAB, 1, 2, 3], &iss.subject), &iss).is_err());
    check!("crl issuer mismatch refused", verify_crl(&make_crl(&[0xAA, 1], b"other"), &iss).is_err());
    let mut trailing = crl_der.clone();
    trailing.push(0);
    check!("crl trailing refused", verify_crl(&trailing, &iss).is_err());
    check!("crl junk refused", verify_crl(&[0x30, 0x03, 0x02, 0x01, 0x05], &iss).is_err());
    check!("crl empty refused", verify_crl(&[], &iss).is_err());

    // OCSP verify: good / revoked / unknown.
    let good = make_ocsp(0x80, &[0x10, 0x02], "20261220000000Z", Some("20261227000000Z"), &[0xAA, 9], true);
    let verdict = verify_ocsp_response(&good, &leaf(&[0x10, 0x02]), &iss, None).expect("ocsp good");
    check!("ocsp good", verdict.status == RevocationStatus::Good);
    let now = verdict.this_update;
    check!("ocsp fresh at this_update", verify_ocsp_response(&good, &leaf(&[0x10, 0x02]), &iss, Some(now)).is_ok());
    check!("ocsp stale refused", verify_ocsp_response(&good, &leaf(&[0x10, 0x02]), &iss, Some(now + 8 * 86400)).is_err());
    check!("ocsp future refused", verify_ocsp_response(&good, &leaf(&[0x10, 0x02]), &iss, Some(now - 7200)).is_err());
    let revoked = make_ocsp(0xA1, &[0x10, 0x01], "20261220000000Z", None, &[0xAA, 9], true);
    check!("ocsp revoked", verify_ocsp_response(&revoked, &leaf(&[0x10, 0x01]), &iss, Some(now)).map(|v| v.status) == Ok(RevocationStatus::Revoked));
    check!("ocsp no-nextupdate 7d cap", verify_ocsp_response(&revoked, &leaf(&[0x10, 0x01]), &iss, Some(now + 8 * 86400)).is_err());
    let unknown = make_ocsp(0x82, &[0x10, 0x03], "20261220000000Z", None, &[0xAA, 9], true);
    check!("ocsp unknown status", verify_ocsp_response(&unknown, &leaf(&[0x10, 0x03]), &iss, Some(now)).map(|v| v.status) == Ok(RevocationStatus::Unknown));
    check!("ocsp wrong serial no response", verify_ocsp_response(&good, &leaf(&[0x99]), &iss, Some(now)).is_err());
    check!("ocsp bad signature refused", verify_ocsp_response(&make_ocsp(0x80, &[0x10, 0x02], "20261220000000Z", None, &[0xAB, 9], true), &leaf(&[0x10, 0x02]), &iss, Some(now)).is_err());
    check!("ocsp certid hash mismatch refused", verify_ocsp_response(&make_ocsp(0x80, &[0x10, 0x02], "20261220000000Z", None, &[0xAA, 9], false), &leaf(&[0x10, 0x02]), &iss, Some(now)).is_err());
    let mut trailing = good.clone();
    trailing.extend_from_slice(&[0x30, 0x00]);
    check!("ocsp trailing refused", verify_ocsp_response(&trailing, &leaf(&[0x10, 0x02]), &iss, Some(now)).is_err());
    check!("ocsp junk refused", verify_ocsp_response(&[0x30, 0x00], &leaf(&[1]), &iss, None).is_err());

    // OCSP request builder.
    let req = build_ocsp_request(&leaf(&[0x10, 0x02]), &iss);
    let mut name_tlv = vec![0x30u8, iss.subject.len() as u8];
    name_tlv.extend_from_slice(&iss.subject);
    check!("ocsp request shape", req[0] == 0x30 && req.len() > 40);
    check!("ocsp request name hash", req.windows(20).any(|w| w == host::crypto::sha1::hash(&name_tlv).as_slice()));
    check!("ocsp request key hash", req.windows(20).any(|w| w == host::crypto::sha1::hash(&iss.spki_bits).as_slice()));
    check!("sha1 host vector", host::crypto::sha1::selftest());

    // Fetching.
    check!("fetch https refused", fetch_crl("https://example.invalid/ca.crl").is_err());
    host::net::set_config(host::net::NetworkConfig {
        ip: host::net::Ipv4Address::from_octets(10, 0, 2, 15),
        netmask: host::net::Ipv4Address::from_octets(255, 255, 255, 0),
        gateway: host::net::Ipv4Address::from_octets(10, 0, 2, 2),
        dns: host::net::Ipv4Address::from_octets(8, 8, 8, 8),
        dns2: host::net::Ipv4Address::unspecified(),
    });
    host::net::http::set_response(200, crl_der.clone());
    check!("fetch crl ok", fetch_crl("http://example.invalid/ca.crl").map(|d| d == crl_der).unwrap_or(false));
    let last = host::net::http::last_request().unwrap();
    check!("fetch no cookies", last.no_cookies && !last.top_level);
    host::net::http::set_response(404, Vec::new());
    check!("fetch 404 refused", fetch_crl("http://example.invalid/ca.crl").is_err());
    host::net::http::set_response(200, vec![0u8; 300 * 1024]);
    check!("fetch ocsp oversize refused", fetch_ocsp("http://example.invalid/ocsp", &leaf(&[1]), &iss).is_err());

    // check_fetched: OCSP first, soft-fail to Unknown.
    let mut leaf2 = leaf(&[0x10, 0x02]);
    leaf2.ocsp_urls = vec!["http://example.invalid/ocsp".to_string()];
    leaf2.crl_urls = vec!["http://example.invalid/ca.crl".to_string()];
    host::net::http::set_response(200, good.clone());
    check!("check_fetched ocsp good", check_fetched(&leaf2, &iss, Some(now)) == RevocationStatus::Good);
    host::net::http::set_response(500, Vec::new());
    // OCSP fetch fails; CRL fetch then has no queued response -> Unknown.
    check!("check_fetched soft-fail unknown", check_fetched(&leaf2, &iss, Some(now)) == RevocationStatus::Unknown);
    let leaf3 = leaf(&[0x10, 0x01]);
    check!("check_fetched no urls unknown", check_fetched(&leaf3, &iss, Some(now)) == RevocationStatus::Unknown);
    // ---- Round 31 security validation ----
    // Strict parse_time via CRL thisUpdate (boundaries).
    let crl_at = |t: Vec<u8>| {
        let tbs = seq(&[int(&[1]), alg(), tlv(0x30, &iss.subject), t]);
        seq(&[tbs, alg(), bitstring(&[0xAA, 1])])
    };
    for (label, t, ok) in [
        ("epoch", utc("700101000000Z"), true),
        ("pre-epoch", utc("691231235959Z"), false),
        ("feb29-leap", utc("240229000000Z"), true),
        ("feb29-nonleap", utc("230229000000Z"), false),
        ("feb31", utc("260231000000Z"), false),
        ("hour24", utc("261220240000Z"), false),
        ("min60", utc("261220006000Z"), false),
        ("sec60", utc("261220000060Z"), false),
        ("fractional", gen("20261220000000.5Z"), false),
        ("offset", utc("261220000000+0000"), false),
        ("gen-no-seconds", gen("202612200000Z"), false),
    ] {
        check!(&format!("r31-time-{label}"), verify_crl(&crl_at(t), &iss).is_ok() == ok);
    }
    // CRL version / extensions / entries.
    let ext = |oid: &[u8], crit: bool| {
        let mut parts = vec![tlv(0x06, oid)];
        if crit { parts.push(tlv(0x01, &[0xFF])); }
        parts.push(tlv(0x04, &[0x02, 0x01, 0x05]));
        seq(&parts)
    };
    let crl_tail = |version: Option<&[u8]>, tail: Vec<Vec<u8>>| {
        let mut parts: Vec<Vec<u8>> = Vec::new();
        if let Some(v) = version { parts.push(int(v)); }
        parts.push(alg());
        parts.push(tlv(0x30, &iss.subject));
        parts.push(utc("261220000000Z"));
        parts.extend(tail);
        seq(&[seq(&parts), alg(), bitstring(&[0xAA, 1])])
    };
    let entry = |s: &[u8]| seq(&[int(s), utc("261201000000Z")]);
    for (label, der, ok) in [
        ("version-v3", crl_tail(Some(&[2]), vec![]), false),
        ("version-absent", crl_tail(None, vec![]), true),
        ("delta-ext", crl_tail(Some(&[1]), vec![tlv(0xA0, &seq(&[ext(&[0x55,0x1d,0x1b], true)]))]), false),
        ("idp-ext", crl_tail(Some(&[1]), vec![tlv(0xA0, &seq(&[ext(&[0x55,0x1d,0x1c], true)]))]), false),
        ("aki-ext", crl_tail(Some(&[1]), vec![tlv(0xA0, &seq(&[ext(&[0x55,0x1d,0x23], false)]))]), true),
        ("unknown-critical", crl_tail(Some(&[1]), vec![tlv(0xA0, &seq(&[ext(&[0x2a,0x03,0x04], true)]))]), false),
        ("ext-no-v2", crl_tail(None, vec![tlv(0xA0, &seq(&[ext(&[0x55,0x1d,0x23], false)]))]), false),
        ("dup-next", crl_tail(Some(&[1]), vec![utc("270120000000Z"), utc("270220000000Z")]), false),
        ("next-before-this", crl_tail(Some(&[1]), vec![utc("261219000000Z")]), false),
        ("entry-bad-date", crl_tail(Some(&[1]), vec![seq(&[seq(&[int(&[1]), utc("261231990000Z")])])]), false),
        ("entry-certissuer", crl_tail(Some(&[1]), vec![seq(&[seq(&[int(&[1]), utc("261201000000Z"), seq(&[ext(&[0x55,0x1d,0x1d], false)])])])]), false),
        ("entry-ok", crl_tail(Some(&[1]), vec![seq(&[entry(&[0x10,0x01])])]), true),
    ] {
        check!(&format!("r31-crl-{label}"), verify_crl(&der, &iss).is_ok() == ok);
    }
    // CRL future thisUpdate (skew boundary) + extremes.
    let crl31 = verify_crl(&crl_der, &iss).expect("crl31");
    check!("r31-crl-future-skew-eq", crl_status(&crl31, &[2], Some(crl31.this_update - 3600)).is_ok());
    check!("r31-crl-future-skew-plus1", crl_status(&crl31, &[2], Some(crl31.this_update - 3601)).is_err());
    check!("r31-crl-now-max", crl_status(&crl31, &[2], Some(u64::MAX)).is_err());
    check!("r31-ocsp-now-max", verify_ocsp_response(&good, &leaf(&[0x10, 0x02]), &iss, Some(u64::MAX)).is_err());
    check!("r31-ocsp-now-half-max", verify_ocsp_response(&good, &leaf(&[0x10, 0x02]), &iss, Some(u64::MAX / 2)).is_err());
    // Seeded random: valid OCSP serials, trailing junk refused.
    let mut seed = 0x2545F491u64;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); (seed >> 33) as usize };
    for i in 0..6 {
        let serial: Vec<u8> = (0..1 + rnd() % 8).map(|_| (rnd() % 256) as u8).collect();
        let der = make_ocsp(0x80, &serial, "20261220000000Z", None, &[0xAA, 9], true);
        check!(&format!("r31-ocsp-random-{i}"), verify_ocsp_response(&der, &leaf(&serial), &iss, Some(now)).is_ok());
        let mut junk = der.clone();
        junk.push((rnd() % 256) as u8);
        check!(&format!("r31-ocsp-random-trailing-{i}"), verify_ocsp_response(&junk, &leaf(&serial), &iss, Some(now)).is_err());
    }
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
