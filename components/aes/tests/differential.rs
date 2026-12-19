// Differential vectors for src/lib.rt. UNVERIFIED as Rattle,
// and — read this first — the component is NOT AES-GCM (see
// src/lib.rt header): the LenaOS source is a repeating-key
// XOR placeholder with an unkeyed XOR-fold tag, nonce/AAD
// ignored, and a decrypt path that rejects its own
// ciphertext. So this file does two jobs:
//   1. Pins the stub's actual behaviour (values computed
//      with Python 19 Dec 2026 from the source algorithm),
//      so the translation can be checked verbatim.
//   2. Pins NON-conformance to the real standards: FIPS 197
//      AES block vectors (cross-checked 19 Dec 2026 against
//      OpenSSL 3.0.13 `enc -aes-{128,256}-ecb`) and NIST /
//      McGrew-Viega GCM vectors (cross-checked against an
//      independent Python AES+GHASH implementation first
//      validated on those FIPS/OpenSSL outputs; the
//      `cryptography` package was not available). The stub
//      must NOT match them; if a future real AES-GCM
//      replaces this component, these checks invert into
//      the pass criteria and job 1 is deleted.
// NOT yet run against this translation (next VM session;
// offline conversion, no server). Reproduce then:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]' \
//     src/lib.rt > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-aes && /tmp/diff-aes
#[path = "lib.rs"]
mod lib;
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

    // ---- Job 2: real AES / AES-GCM vectors it must not match
    // FIPS 197 Appendix C: AES-128, key 000102..0f,
    // plaintext 00112233..ff -> 69c4e0d8..; AES-256 key
    // 000102..1f, same plaintext -> 8ea2b7ca...
    // Zero key/block: AES-128 -> 66e94bd4.., AES-256 ->
    // dc95c078... (OpenSSL cross-checked, see header.)
    // NIST GCM (McGrew-Viega cases 1-2 and the 256-bit
    // analogues): zero key, zero 96-bit nonce; empty
    // plaintext tags 58e2fcce.. (128) / 530f8afb.. (256);
    // 16 zero bytes -> ct 0388dace.. tag ab6e47d4.. (128),
    // ct cea7403d.. tag d0d1c8a7.. (256).
    let fips_pt = unhex("00112233445566778899aabbccddeeff");
    let key128: [u8; 16] = core::array::from_fn(|i| i as u8);
    let key256: [u8; 32] = core::array::from_fn(|i| i as u8);

    let mut buf = fips_pt.clone();
    let tag = AesGcm::new_128(&key128).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("not-fips197-aes128", hex(&buf) != "69c4e0d86a7b0430d8cdb78070b4c55a");
    // Job 1 pin for the same input: pt XOR key, tag = fold.
    check("stub-fips-input-128", hex(&buf) == "00102030405060708090a0b0c0d0e0f0" &&
        hex(&tag) == "00102030405060708090a0b0c0d0e0f0");

    let mut buf = fips_pt.clone();
    let _ = AesGcm::new_256(&key256).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("not-fips197-aes256", hex(&buf) != "8ea2b7ca516745bfeafc49904b496089");
    check("stub-fips-input-256-first16-same-as-128",
        hex(&buf) == "00102030405060708090a0b0c0d0e0f0");

    let mut buf = [0u8; 16];
    let tag = AesGcm::new_128(&[0u8; 16]).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("not-gcm128-16zero", hex(&buf) != "0388dace60b6a392f328c2b971b2fe78" &&
        hex(&tag) != "ab6e47d42cec13bdf53a67b21257bddf");
    check("stub-zero-key-is-identity", buf == [0u8; 16] && tag == [0u8; 16]);

    let mut buf: [u8; 0] = [];
    let tag = AesGcm::new_128(&[0u8; 16]).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("not-gcm128-empty-tag", hex(&tag) != "58e2fccefa7e3061367f1d57a4e7455a");
    check("stub-empty-tag-zero", tag == [0u8; 16]);

    let mut buf: [u8; 0] = [];
    let tag = AesGcm::new_256(&[0u8; 32]).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("not-gcm256-empty-tag", hex(&tag) != "530f8afbc74536b9a963b4f1c4cb738b");

    let mut buf = [0u8; 16];
    let tag = AesGcm::new_256(&[0u8; 32]).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("not-gcm256-16zero", hex(&buf) != "cea7403d4d606b6e074ec5d3baf39d18" &&
        hex(&tag) != "d0d1c8a799996bf0265b98b5d48ab919");

    // ---- Job 1: stub behaviour pins
    // Nonce and AAD are ignored entirely.
    let mut a = *b"hello world hello world!";
    let mut b = a;
    let ta = AesGcm::new_128(&key128).encrypt_in_place(&[0u8; 12], b"", &mut a);
    let tb = AesGcm::new_128(&key128).encrypt_in_place(&[9u8; 12], b"aad", &mut b);
    check("nonce-aad-ignored", a == b && ta == tb);
    check("stub-hello24", hex(&a) == "68646e6f6b2571687a656e2b646862636f21756c76696226" &&
        hex(&ta) == "07451b031d4c134e7a656e2b64686263");

    // Key repeats every key_len bytes: 32 zero bytes under a
    // 16-byte key give key||key and a zero fold tag.
    let mut buf = [0u8; 32];
    let tag = AesGcm::new_128(&key128).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("key-repeats-128", hex(&buf) ==
        "000102030405060708090a0b0c0d0e0f000102030405060708090a0b0c0d0e0f" &&
        tag == [0u8; 16]);
    // 256: no repeat within 32 bytes; fold tag is 0x10 * 16.
    let mut buf = [0u8; 32];
    let tag = AesGcm::new_256(&key256).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("key256-32zero", hex(&buf) ==
        "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f" &&
        hex(&tag) == "10101010101010101010101010101010");

    // Broken round-trip (the decrypt tag bug): legitimate
    // ciphertext is rejected and left byte-for-byte intact.
    let cipher = AesGcm::new_128(&key128);
    let mut buf = fips_pt.clone();
    let tag = cipher.encrypt_in_place(&[0u8; 12], b"", &mut buf);
    let ct = buf.clone();
    check("roundtrip-rejected", !cipher.decrypt_in_place(&[0u8; 12], b"", &mut buf, &tag) &&
        buf == ct);
    // Supplying the plaintext fold as the tag is accepted —
    // decrypt checks fold(plaintext), encrypt returned
    // fold(ciphertext). This is the bug, pinned.
    let pt_tag: [u8; 16] = fips_pt.clone().try_into().unwrap();
    check("decrypt-accepts-plaintext-fold-tag",
        cipher.decrypt_in_place(&[0u8; 12], b"", &mut buf, &pt_tag) && buf == fips_pt);
    // All-zero key is the degenerate case where it round-trips.
    let cipher0 = AesGcm::new_128(&[0u8; 16]);
    let mut buf = *b"hello";
    let tag = cipher0.encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("zero-key-roundtrip", hex(&buf) == "68656c6c6f" &&
        hex(&tag) == "68656c6c6f0000000000000000000000" &&
        cipher0.decrypt_in_place(&[0u8; 12], b"", &mut buf, &tag) && &buf == b"hello");
    // Empty input round-trips under any key (both folds zero).
    let mut buf: [u8; 0] = [];
    let tag = cipher.encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("empty-roundtrip", cipher.decrypt_in_place(&[0u8; 12], b"", &mut buf, &tag));
    // A tampered tag is rejected (the one true contract).
    let mut buf = *b"hello";
    let mut tag = cipher0.encrypt_in_place(&[0u8; 12], b"", &mut buf);
    tag[0] ^= 1;
    let before = buf;
    check("tampered-tag-rejected",
        !cipher0.decrypt_in_place(&[0u8; 12], b"", &mut buf, &tag) && buf == before);

    println!("{pass} passed");
}
