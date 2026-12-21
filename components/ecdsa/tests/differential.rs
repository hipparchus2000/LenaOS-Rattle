// Differential vectors for src/lib.rt. Proved as Rattle
// round 16 (//ecdsa/proved:ecdsa exit 0); these vectors
// pin the bodies, which the weak limb-length contracts
// do not. Expected values cross-checked 20 Dec 2026
// against an independent pure-Python ECDSA/RFC 6979
// implementation (which reproduced the RFC 6979
// Appendix A.2.5 "sample" k/r/s before low-s
// normalisation), then run against the contract-stripped
// Rust (26/26; bignum divmod is binary long division, so
// P-521 verify is slow -- that is the source's cost, kept).
//
// Dependencies: components/sha256 and components/bignum
// (both proved), rng is a boundary supplied as a
// DETERMINISTIC TEST DOUBLE for crate::rng (wiring only,
// not entropy). Strip recipe (from components/ecdsa):
//   { echo 'pub mod sha256 {';
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       ../sha256/src/lib.rt;
//     echo '}';
//     echo 'pub mod bignum {';
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' \
//       ../bignum/src/lib.rt | sed -E 's/derive\(([^)]*), Drop\)/derive(\1)/; s/alloc::/std::/g';
//     echo '}';
//     echo 'pub mod rng { pub fn fill_bytes(b: &mut [u8]) {';
//     echo '  for (i, x) in b.iter_mut().enumerate() { *x = (i as u8) + 1; } } }';
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' \
//       src/lib.rt | sed -E 's/derive\(([^)]*), Drop\)/derive(\1)/; s/#\[derive\(Drop\)\]//; s/alloc::/std::/g'; } > tests/lib.rs
//   rustc --edition 2021 -C overflow-checks=on tests/differential.rs -o /tmp/diff-ecdsa && /tmp/diff-ecdsa
// Round 16: overflow checks ON is now the recipe --
// verify()'s excess computation is saturating, so the
// short-digest / SHA-512-on-P-521 cases that panicked
// in debug builds before round 16 pass (26/26, ~22 s
// on the VM). Generated tests/lib.rs is not kept.
#[path = "lib.rs"]
mod lib;
pub use lib::sha256;
use lib::*;

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}
fn unhex32(s: &str) -> [u8; 32] { unhex(s).try_into().unwrap() }

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}"); pass += 1; println!("PASS {name}");
    };

    check("coord-len", Curve::P256.coord_len() == 32
        && Curve::P384.coord_len() == 48 && Curve::P521.coord_len() == 66);

    // P-256, private scalar 2, digest = SHA-256("abc"),
    // signature from Python with fixed k = 123456789.
    let qx256 = unhex("7cf27b188d034f7e8a52380304b51ac3c08969e277f21b35a60b48fc47669978");
    let qy256 = unhex("07775510db8ed040293d9ac69f7430dbba7dade63ce982299e04b79d227873d1");
    let dig256 = unhex("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    let r256 = unhex("fb50388f29498d0a93ad25ec4c34037b9d3cc3cca4787eb6fedabe2b3003eac8");
    let s256 = unhex("f6e1379d0653b0849df7b3be3f250d9bfa49b5d0e22bcaa0c0a3642f419a9a01");
    check("p256-verify", verify(Curve::P256, &qx256, &qy256, &dig256, &r256, &s256));
    // High-s form also verifies (verify does not demand low-s).
    let mut s_tamper = s256.clone(); s_tamper[31] ^= 1;
    check("p256-verify-tampered-s", !verify(Curve::P256, &qx256, &qy256, &dig256, &r256, &s_tamper));
    check("p256-verify-r-zero", !verify(Curve::P256, &qx256, &qy256, &dig256, &[0u8; 32], &s256));
    check("p256-verify-s-zero", !verify(Curve::P256, &qx256, &qy256, &dig256, &r256, &[0u8; 32]));
    let n256 = unhex("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551");
    check("p256-verify-s-eq-n", !verify(Curve::P256, &qx256, &qy256, &dig256, &r256, &n256));
    let mut qy_off = qy256.clone(); qy_off[31] = qy_off[31].wrapping_add(1);
    check("p256-verify-q-off-curve", !verify(Curve::P256, &qx256, &qy_off, &dig256, &r256, &s256));
    let p256 = unhex("ffffffff00000001000000000000000000000000ffffffffffffffffffffffff");
    check("p256-verify-qx-eq-p", !verify(Curve::P256, &p256, &qy256, &dig256, &r256, &s256));
    // Quirk pin: coordinate/signature lengths are not
    // checked -- a leading zero byte on r still verifies.
    let mut r_padded = vec![0u8]; r_padded.extend_from_slice(&r256);
    check("p256-verify-r-leading-zero", verify(Curve::P256, &qx256, &qy256, &dig256, &r_padded, &s256));
    // Long digest (SHA-512("abc"), 64 bytes) truncates to
    // the leftmost 256 bits; Python signature, same k.
    let dig512 = unhex("ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
    let s_long = unhex("496c79ab48a0cfc29e1cad34f617c10ff7089eeb4d2d966d674cb1a7db25338c");
    check("p256-verify-long-digest-truncation",
        verify(Curve::P256, &qx256, &qy256, &dig512, &r256, &s_long));

    // P-384, scalar 2, digest = SHA-384("abc"), k = 987654321.
    check("p384-verify", verify(Curve::P384,
        &unhex("08d999057ba3d2d969260045c55b97f089025959a6f434d651d207d19fb96e9e4fe0e86ebe0e64f85b96a9c75295df61"),
        &unhex("8e80f1fa5b1b3cedb7bfe8dffd6dba74b275d875bc6cc43e904e505f256ab4255ffd43e94d39e22d61501e700a940e80"),
        &unhex("cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"),
        &unhex("0ce818753960c6c09910ab6f007ec1b79176cba552f407cfa943772f9d3c30f86bb8a76aed636f3da58e11dee1ae1e61"),
        &unhex("c0a4615ed120e60a0af86693a900806ac976f12a1c214d6801659e3bc070138c6d8c4423acd40abfc3bc7976a7353182")));

    // P-521, scalar 2, digest = SHA-512("abc"), k = 555555555.
    let qx521 = unhex("00433c219024277e7e682fcb288148c282747403279b1ccc06352c6e5505d769be97b3b204da6ef55507aa104a3a35c5af41cf2fa364d60fd967f43e3933ba6d783d");
    let qy521 = unhex("00f4bb8cc7f86db26700a7f3eceeeed3f0b5c6b5107c4da97740ab21a29906c42dbbb3e377de9f251f6b93937fa99a3248f4eafcbe95edc0f4f71be356d661f41b02");
    check("p521-verify", verify(Curve::P521, &qx521, &qy521, &dig512,
        &unhex("0027699f53495f322428f63d59681191ac1e432a4f37444bff2dd6d5eb0c9d80c9634292afa52ebfedaa0d1538f11b0696328eed0a9f4e3ffb8563dda9e7e8e01869"),
        &unhex("00fb6295c53be35e19f9dc39716ac361c5ea6be9472fbfef9193d3bd4d45b7c4ac79cbb73fc7575df26887dd06e103200c016cd50dc0271b4e088b8c44d70065d76b")));
    // FINDING pin (release only, see header): a 32-byte
    // digest on P-521 underflows the excess computation;
    // with overflow checks off it wraps, short-circuits,
    // and verifies correctly. Python signature, k = 424242.
    check("p521-verify-short-digest-release", verify(Curve::P521, &qx521, &qy521, &dig256,
        &unhex("00d4c5cf5800a43d5edee6e107aacef3d69bcdf9a80d025d275f4f1c5e75f0c3d1a379482b3dc1984b1eec8b67ee09f63771e9dc49c84ecbd1a1d73e645414bb0b7e"),
        &unhex("006cb39752f96e5acd492d2ea792d2867d15f9f68b03e3298168c0dae9d30d6514d1c4e242ad500ca189195817bc9195ac39399f9fa79242a68b2bbbb53605698d0b")));

    // public_from_private_p256: 1 -> generator, 2 -> the
    // point above, 0 and n -> None.
    let mut one = [0u8; 32]; one[31] = 1;
    let (gx, gy) = public_from_private_p256(&one).unwrap();
    check("p256-public-of-1-is-generator",
        hex(&gx) == "6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296"
        && hex(&gy) == "4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5");
    let mut two = [0u8; 32]; two[31] = 2;
    let (qx, qy) = public_from_private_p256(&two).unwrap();
    check("p256-public-of-2", qx[..] == qx256[..] && qy[..] == qy256[..]);
    check("p256-public-of-0-none", public_from_private_p256(&[0u8; 32]).is_none());
    check("p256-public-of-n-none",
        public_from_private_p256(&unhex32("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551")).is_none());

    // RFC 6979 Appendix A.2.5 key; digests are SHA-256 of
    // "sample" / "test" (precomputed; sign takes a digest).
    let d = unhex32("c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721");
    let dig_sample = unhex32("af2bdbe1aa9b6ec1e2ade1d694f41fc71a831d0268e9891562113d8a62add1bf");
    let (r, s) = sign_p256(&d, &dig_sample).unwrap();
    // r is the RFC value; s is n - (RFC s) because the
    // source low-s normalises (RFC s starts 0xf7.. > n/2).
    check("rfc6979-sample-r", hex(&r) ==
        "efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716");
    check("rfc6979-sample-s-low-s", hex(&s) ==
        "0834e36ad29a83bf2bc9385e491d6099c8fdf9d1ed67aa7ea5f51f93782857a9");
    let dig_test = unhex32("9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08");
    let (r2, s2) = sign_p256(&d, &dig_test).unwrap();
    check("rfc6979-test", hex(&r2) ==
        "f1abb023518351cd71d881567b1ea663ed3efcf6c5132b354f28d3b0b7d38367"
        && hex(&s2) == "019f4113742a2b14bd25926b49c649155f267e60d3814b4c0cc84250e46f0083");
    // Deterministic: signing again is byte-identical (the
    // property the VNC certificate fingerprint relies on).
    check("sign-deterministic", sign_p256(&d, &dig_sample) == Some((r, s)));
    // Round-trip through verify with the RFC key's point.
    check("sign-verify-roundtrip", verify(Curve::P256,
        &unhex("60fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6"),
        &unhex("7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299"),
        &dig_sample, &r, &s));
    check("sign-low-s", s[0] < 0x80 && s2[0] < 0x80);
    check("sign-zero-key-none", sign_p256(&[0u8; 32], &dig_sample).is_none());
    check("sign-n-key-none", sign_p256(
        &unhex32("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551"),
        &dig_sample).is_none());

    // generate_keypair_p256 against the deterministic rng
    // double (bytes 1..=32, a valid scalar): wiring only.
    let (priv_key, qx, qy) = generate_keypair_p256();
    check("generate-keypair-wiring",
        priv_key[0] == 1 && priv_key[31] == 32
        && public_from_private_p256(&priv_key) == Some((qx, qy)));

    println!("{pass} passed");
}
