// Differential vectors for src/lib.rt. Proved as Rattle
// round 16 (//x25519/proved:x25519 exit 0); these vectors
// pin the bodies, which the weak shape/clamp contracts do not.
// vectors are RFC 7748 known answers (section 5.2 pairs,
// section 6.1 Alice, iterated ladder) cross-checked
// 20 Dec 2026 against an independent pure-Python RFC 7748
// implementation (which reproduced the RFC values), then
// run against the contract-stripped Rust (see README for
// the count). generate_keypair needs the rng boundary, so
// the strip recipe supplies a DETERMINISTIC TEST DOUBLE
// for crate::rng -- it tests wiring/clamping only and is
// not entropy, not part of the component:
//   { echo 'pub mod rng { pub fn fill_bytes(b: &mut [u8]) {';
//     echo '  for (i, x) in b.iter_mut().enumerate() {';
//     echo '    *x = (i as u8).wrapping_mul(37).wrapping_add(11); } } }';
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' \
//       src/lib.rt; } > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-x25519 && /tmp/diff-x25519
#[path = "lib.rs"]
mod lib;
use lib::*;

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn unhex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for i in 0..32 { out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap(); }
    out
}

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}"); pass += 1; println!("PASS {name}");
    };

    // RFC 7748 section 5.2, first pair.
    check("rfc7748-5.2-1", hex(&shared_secret(
        &unhex("a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4"),
        &unhex("e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c"))) ==
        "c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552");
    // RFC 7748 section 5.2, second pair.
    check("rfc7748-5.2-2", hex(&shared_secret(
        &unhex("4b66e9d4d1b4673c5ad22691957d6af5c11b6421e0ea01d42ca4b1d8e6f5c5c0"),
        &unhex("e5210f12786811d3f4b7959d0538ae2c31dbe7106fc03c3efc4cd549c715a493"))) ==
        "3824312ed2bed12aa5535d702bd8ffebaf79d0ea1991a3a34f50c08bc388f278");

    // RFC 7748 section 6.1: Alice's public key, via both the
    // public-key path and shared_secret against the base point.
    let alice = unhex("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let alice_pub = "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a";
    let mut alice_mut = alice;
    check("rfc7748-alice-public", hex(&public_key_from_private(&mut alice_mut)) == alice_pub);
    let mut base = [0u8; 32]; base[0] = 9;
    check("shared-with-base-is-public", hex(&shared_secret(&alice, &base)) == alice_pub);

    // Quirk pin: public_key_from_private clamps IN PLACE
    // (0x77 & 248 = 0x70, 0x2a & 127 | 64 = 0x6a), while
    // shared_secret leaves its private key untouched.
    check("clamp-mutates-caller-key",
        alice_mut[0] == 0x70 && alice_mut[31] == 0x6a && alice_mut != alice);
    let before = alice;
    let _ = shared_secret(&alice, &base);
    check("shared-secret-does-not-mutate", alice == before);

    // DH symmetry with a second (non-RFC) keypair.
    let mut bob = unhex("5dab087ebb8a30e8753c15a25c83fcdd669ecc81db9676b6f0b3594d1a2c2c2a");
    let bob_pub = public_key_from_private(&mut bob);
    let alice_pub_bytes = unhex(alice_pub);
    check("dh-symmetry",
        shared_secret(&alice, &bob_pub) == shared_secret(&bob, &alice_pub_bytes)
        && shared_secret(&alice, &bob_pub) != [0u8; 32]);

    // Iterated ladder (RFC 7748 section 5.2 shape): start
    // k = u = base point, each round (k, u) := (X25519(k, u), k).
    let mut k = base;
    let mut u = base;
    let mut after1 = [0u8; 32];
    for i in 1..=1000 {
        let next = shared_secret(&k, &u);
        u = k; k = next;
        if i == 1 { after1 = k; }
    }
    check("iterated-1", hex(&after1) ==
        "422c8e7a6227d7bca1350b3e2bb7279f7897b87bb6854b783c60e80311ae3079");
    check("iterated-1000", hex(&k) ==
        "684cf59ba83309552800ef566f2f4d3c1c3887c49360e3875f2eb94d99532c51");

    // FINDING pin: no contributory check -- a low-order
    // (all-zero) public key yields the all-zero secret,
    // which the CALLER must reject (TLS 1.3 requires it).
    check("zero-public-key-zero-secret",
        shared_secret(&alice, &[0u8; 32]) == [0u8; 32]);

    // Non-canonical u-coordinates are masked/reduced per
    // RFC 7748 decoding: bit 255 set, and u = p + 9, both
    // behave as u = 9.
    let mut u_top = base; u_top[31] |= 0x80;
    check("u-bit255-masked", hex(&shared_secret(&alice, &u_top)) == alice_pub);
    let mut u_noncanon = [0xffu8; 32];
    u_noncanon[0] = 0xf6; u_noncanon[31] = 0x7f; // p + 9, little-endian
    check("u-noncanonical-reduced", hex(&shared_secret(&alice, &u_noncanon)) == alice_pub);

    // generate_keypair against the deterministic rng double:
    // returned private key is already clamped and its public
    // key is consistent. (Wiring only; the double is not
    // entropy and this says nothing about the real rng.)
    let (priv_key, pub_key) = generate_keypair();
    let mut priv_copy = priv_key;
    check("generate-keypair-wiring",
        priv_key[0] & 7 == 0 && (64..128).contains(&priv_key[31])
        && public_key_from_private(&mut priv_copy) == pub_key);

    println!("{pass} passed");
}
