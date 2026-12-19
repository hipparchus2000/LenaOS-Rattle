// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// vectors are RFC 5869 Appendix A known answers (SHA-256
// cases 1-3) plus TLS 1.3 label derivations, cross-checked
// 19 Dec 2026 against Python hashlib/hmac (independent
// implementation), NOT yet run against this translation
// (next VM session; offline conversion, no server).
// HKDF depends on components/sha256, so the strip recipe
// builds one lib.rs with that component as `mod sha256`
// and re-exports it at the crate root so the translation's
// `crate::sha256` import resolves unchanged:
//   { echo 'pub mod sha256 {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]' \
//       ../sha256/src/lib.rt; \
//     echo '}'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt; } > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-hkdf && /tmp/diff-hkdf
#[path = "lib.rs"]
mod lib;
pub use lib::sha256;
use lib::*;

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}"); pass += 1; println!("PASS {name}");
    };

    // RFC 5869 Appendix A, Test Case 1 (SHA-256). The source's
    // own #[cfg(test)] used these inputs but asserted only
    // okm.len() == 42; the PRK/OKM below are the RFC values.
    let ikm1 = [0x0bu8; 22];
    let salt1: Vec<u8> = (0x00..=0x0c).collect();
    let info1: Vec<u8> = (0xf0..=0xf9).collect();
    let prk1 = extract(&salt1, &ikm1);
    check("rfc5869-case1-prk", hex(&prk1) ==
        "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5");
    check("rfc5869-case1-okm", hex(&expand(&prk1, &info1, 42)) ==
        "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865");
    check("rfc5869-case1-derive", derive(&salt1, &ikm1, &info1, 42) ==
        expand(&prk1, &info1, 42));

    // RFC 5869 Test Case 2: long salt/IKM/info, L = 82
    // (three expand blocks, truncated).
    let ikm2: Vec<u8> = (0x00..=0x4f).collect();
    let salt2: Vec<u8> = (0x60..=0xaf).collect();
    let info2: Vec<u8> = (0xb0..=0xff).collect();
    let prk2 = extract(&salt2, &ikm2);
    check("rfc5869-case2-prk", hex(&prk2) ==
        "06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244");
    check("rfc5869-case2-okm", hex(&expand(&prk2, &info2, 82)) ==
        "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87");

    // RFC 5869 Test Case 3: zero-length salt and info.
    let prk3 = extract(b"", &ikm1);
    check("rfc5869-case3-prk", hex(&prk3) ==
        "19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04");
    check("rfc5869-case3-okm", hex(&expand(&prk3, b"", 42)) ==
        "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8");
    // Empty salt == RFC's absent salt (HashLen zeros), via
    // HMAC key zero-padding. Pinned, since callers rely on it.
    check("empty-salt-equals-zero-salt", prk3 == extract(&[0u8; 32], &ikm1));

    // Expand boundaries inside the contract domain.
    check("expand-len-0", expand(&prk1, &info1, 0).is_empty());
    check("expand-len-1", hex(&expand(&prk1, &info1, 1)) == "3c");
    check("expand-len-33-crosses-block", hex(&expand(&prk1, &info1, 33)) ==
        "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34");
    // Prefix property: shorter OKM is a prefix of longer OKM.
    check("expand-prefix", expand(&prk1, &info1, 42)[..32] == expand(&prk1, &info1, 32)[..]);
    // Maximum contract length: 255 blocks, counter reaches
    // 255 without wrapping. Head and tail pinned.
    let big = expand(&prk1, &info1, 255 * 32);
    check("expand-max-8160", big.len() == 8160 &&
        hex(&big[..32]) == "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf" &&
        hex(&big[8160 - 32..]) == "76a3f78bcffe95fecf91923c22ad6ee64d48a6d1b981d7e523d5c0f22154ee88");
    // NOTE: out_len > 8160 is outside the contract (counter
    // wraps in the source); deliberately not pinned as
    // behaviour to rely on.

    // TLS 1.3 labels: exact byte strings (RFC 8446 §7.1).
    check("labels", labels::KEY == b"key" && labels::IV == b"iv" &&
        labels::FINISHED == b"finished" && labels::DERIVED == b"derived" &&
        labels::CLIENT_HANDSHAKE_TRAFFIC == b"c hs traffic" &&
        labels::SERVER_APPLICATION_TRAFFIC == b"s ap traffic" &&
        labels::EXTERNAL_PSK_BINDER == b"ext binder" &&
        labels::RESUMPTION_MASTER == b"res master");

    // HKDF-Expand-Label / Derive-Secret with an all-zero
    // secret (the shape LenaOS's kernel testing module uses).
    // Values cross-checked against Python hmac/hashlib with
    // the RFC 8446 HkdfLabel encoding ("tls13 " prefix);
    // e.g. the encoded label for key/empty-context/16 is
    // 0010 09 "tls13 key" 00.
    let zero_secret = [0u8; 32];
    check("expand-label-key-16",
        hex(&expand_label(&zero_secret, labels::KEY, b"", 16)) ==
        "cbee7571c611039ca327a2e879dfcd45");
    check("expand-label-finished-32",
        hex(&expand_label(&zero_secret, labels::FINISHED, b"", 32)) ==
        "355a793ac895ffaf9b70f095563855523d7c44d669ca3be43df6eaa7fa904f68");
    check("derive-secret-derived-empty",
        hex(&derive_secret(&zero_secret, labels::DERIVED, b"")) ==
        "70735bf7c7bab21c1f802d8eab67e6fac3c48974f1c9caf8c99962acd585bbd8");
    check("derive-secret-c-hs-traffic-abc",
        hex(&derive_secret(&zero_secret, labels::CLIENT_HANDSHAKE_TRAFFIC, b"abc")) ==
        "bf062325961f799d69ae6ccba461f698649309901aa12e01c1f9c7b63f0bbcc8");
    // Derive-Secret is Expand-Label over Hash(messages) at
    // HashLen — structural identity, independent of values.
    check("derive-secret-is-expand-label-of-hash",
        derive_secret(&zero_secret, labels::DERIVED, b"abc")[..] ==
        expand_label(&zero_secret, labels::DERIVED, &sha256::hash(b"abc"), 32)[..]);
    // Distinct labels/contexts must not collide (sanity, not
    // a security proof).
    check("label-separation",
        expand_label(&zero_secret, labels::KEY, b"", 16) !=
        expand_label(&zero_secret, labels::IV, b"", 16) &&
        unhex("cbee7571c611039ca327a2e879dfcd45").len() == 16);

    println!("{pass} passed");
}
