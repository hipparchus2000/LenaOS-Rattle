// Differential vectors for src/lib.rt: real AES-GCM
// (FIPS 197 + NIST SP 800-38D), replacing the previous
// non-conformance pins for the XOR placeholder that used
// to live here (see src/lib.rt header for the history).
// Expected values: NIST/McGrew-Viega GCM vectors for the
// zero key/nonce cases, and an independent Python
// AES+GHASH reference (AES block via OpenSSL 3.0.13 ECB,
// GHASH from SP 800-38D Algorithm 1, validated on the
// NIST vectors) for the nonce-length boundary cases --
// 0/8/11/12/13/16-byte nonces, i.e. limit-1/limit/limit+1
// around the 96-bit J0 special case. The 8/11/13/16 cases
// pin the J0 length-block-half bug found in the LenaOS
// source during translation (26 Dec 2026): with the nonce
// passed as AAD to ghash, every non-96-bit nonce gave
// non-standard ciphertext; these vectors fail on that
// body and pass on the fixed one. NOT generated from this
// translation.
// Stripped-Rust run recipe:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^#!\[targets' \
//     src/lib.rt | sed 's/, Drop)\]/)]/' > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-aes && /tmp/diff-aes
// A stripped-Rust pass proves the bodies against the
// vectors, not the Rattle contracts (UNVERIFIED as Rattle).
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
    let key128: [u8; 16] = core::array::from_fn(|i| i as u8);
    let key256: [u8; 32] = core::array::from_fn(|i| i as u8);
    let nonce12: [u8; 12] = core::array::from_fn(|i| i as u8);

    // ---- NIST / McGrew-Viega vectors, zero key+nonce.
    let mut buf: [u8; 0] = [];
    let tag = AesGcm::new_128(&[0u8; 16]).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("gcm128-empty", hex(&tag) == "58e2fccefa7e3061367f1d57a4e7455a");
    let mut buf: [u8; 0] = [];
    let tag = AesGcm::new_256(&[0u8; 32]).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("gcm256-empty", hex(&tag) == "530f8afbc74536b9a963b4f1c4cb738b");

    let mut buf = [0u8; 16];
    let tag = AesGcm::new_128(&[0u8; 16]).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("gcm128-16zero", hex(&buf) == "0388dace60b6a392f328c2b971b2fe78"
        && hex(&tag) == "ab6e47d42cec13bdf53a67b21257bddf");
    let mut buf = [0u8; 16];
    let tag = AesGcm::new_256(&[0u8; 32]).encrypt_in_place(&[0u8; 12], b"", &mut buf);
    check("gcm256-16zero", hex(&buf) == "cea7403d4d606b6e074ec5d3baf39d18"
        && hex(&tag) == "d0d1c8a799996bf0265b98b5d48ab919");

    // ---- Nonce-length boundaries (zero key, 16 zero
    // plaintext bytes, AAD "aad!"): 11/12/13 around the
    // 96-bit special case, plus 0/8/16.
    let nonce_cases: [(usize, &str, &str, &str, &str); 6] = [
        (0, "58e2fccefa7e3061367f1d57a4e7455a", "a132abab73494de62ff8353e2b750e53",
            "530f8afbc74536b9a963b4f1c4cb738b", "e29465bebe9818aaafb06ea7482abcde"),
        (8, "7d70bb45c218c8c98b2635f5eef09ce9", "a9e05604f83f92642b3f1354ce245f21",
            "961e202b5ed1b96fc621d70cd89c6780", "71653a384d4f5e885b495125a4ba317c"),
        (11, "9166be338108f412d5b90d9bfc229d71", "ce5a894a965082b6c0811e88854285af",
            "5561a79022de0122a09f148c5a5204dc", "87954a5a78866ff76d538340c52f1ec9"),
        (12, "0388dace60b6a392f328c2b971b2fe78", "d67bd9ede02b52b10b70d86ec1e46ace",
            "cea7403d4d606b6e074ec5d3baf39d18", "a40ea5e7e943087f0ff21b0507a62dc4"),
        (13, "3fe95bef64662ddcf19a96cc584d2146", "710579ba12a91b530aae7d9e673dfc4f",
            "d1013c8f57179d9fb2888b636b800722", "86c3545221217b7ed7737310ca3bb91f"),
        (16, "a3b22b8449afafbcd6c09f2cfa9de2be", "a5adbe837593fc1ab992161f068730b2",
            "df53c00d30173e8b9cde3ddd2ca3c6bf", "44d70f5a006b03f04b54f4b3f008a42c"),
    ];
    for (nl, ct128, tag128, ct256, tag256) in nonce_cases {
        let nonce = vec![0u8; nl];
        let mut buf = [0u8; 16];
        let tag = AesGcm::new_128(&[0u8; 16]).encrypt_in_place(&nonce, b"aad!", &mut buf);
        check(&format!("gcm128-nonce{nl}"), hex(&buf) == ct128 && hex(&tag) == tag128);
        let ok = AesGcm::new_128(&[0u8; 16]).decrypt_in_place(&nonce, b"aad!", &mut buf, &tag);
        check(&format!("gcm128-nonce{nl}-roundtrip"), ok && buf == [0u8; 16]);
        let mut buf = [0u8; 16];
        let tag = AesGcm::new_256(&[0u8; 32]).encrypt_in_place(&nonce, b"aad!", &mut buf);
        check(&format!("gcm256-nonce{nl}"), hex(&buf) == ct256 && hex(&tag) == tag256);
    }

    // ---- Sequential key/nonce, AAD, partial final block.
    let cipher = AesGcm::new_128(&key128);
    let mut buf = *b"hello world hello world!";
    let tag = cipher.encrypt_in_place(&nonce12, b"header", &mut buf);
    check("gcm128-seq24", hex(&buf) == "fb09cba2093b803b39be05aa5ec61c64dc066d89218199d7"
        && hex(&tag) == "bf6f0855fdcc09c206410ac72abf51c6");
    check("gcm128-seq24-roundtrip",
        cipher.decrypt_in_place(&nonce12, b"header", &mut buf, &tag)
        && &buf == b"hello world hello world!");

    let cipher256 = AesGcm::new_256(&key256);
    let mut buf = *b"hello world hello world!";
    let tag = cipher256.encrypt_in_place(&nonce12, b"header", &mut buf);
    check("gcm256-seq24", hex(&buf) == "2f67ba77aac5b574ff2df3abd98c1401ecf6f05b82173b5d"
        && hex(&tag) == "fcf22a553e4d000aa20607c0b9514579");
    check("gcm256-seq24-roundtrip",
        cipher256.decrypt_in_place(&nonce12, b"header", &mut buf, &tag)
        && &buf == b"hello world hello world!");

    let pt60: Vec<u8> = (0..60u8).collect();
    let mut buf = pt60.clone();
    let tag = cipher.encrypt_in_place(&nonce12, b"header-data", &mut buf);
    check("gcm128-seq60", hex(&buf) ==
        "936da5cd621ef15343db6b813aae7e07a33708f547f8ebe1fe38eb360859bc73a585f9d4d0a591c468dd23cceca4f9bdfcae26c330b2004c167748e9"
        && hex(&tag) == "a990f3a08852e573e00bee5d4eebe62e");
    check("gcm128-seq60-roundtrip",
        cipher.decrypt_in_place(&nonce12, b"header-data", &mut buf, &tag) && buf == pt60);

    // ---- Plaintext/AAD length boundaries round-trip.
    for len in [0usize, 1, 15, 16, 17, 31, 32, 33, 64] {
        let pt: Vec<u8> = (0..len).map(|i| (i * 7 + 1) as u8).collect();
        let mut buf = pt.clone();
        let tag = cipher.encrypt_in_place(&nonce12, b"aad", &mut buf);
        let ct = buf.clone();
        let ok = cipher.decrypt_in_place(&nonce12, b"aad", &mut buf, &tag);
        check(&format!("roundtrip-len{len}"), ok && buf == pt && (len == 0 || ct != pt));
    }
    for len in [0usize, 1, 15, 16, 17] {
        let aad = vec![0xa5u8; len];
        let mut buf = *b"hello world hello world!";
        let tag = cipher.encrypt_in_place(&nonce12, &aad, &mut buf);
        let ok = cipher.decrypt_in_place(&nonce12, &aad, &mut buf, &tag);
        check(&format!("roundtrip-aadlen{len}"), ok && &buf == b"hello world hello world!");
    }

    // ---- Authentication failures: false AND zeroed.
    let mut buf = *b"hello world hello world!";
    let tag = cipher.encrypt_in_place(&nonce12, b"header", &mut buf);
    let ct = buf;
    let mut bad_tag = tag; bad_tag[0] ^= 1;
    let mut work = ct;
    check("tampered-tag-rejected-zeroed",
        !cipher.decrypt_in_place(&nonce12, b"header", &mut work, &bad_tag)
        && work == [0u8; 24]);
    let mut work = ct; work[5] ^= 1;
    check("tampered-ct-rejected-zeroed",
        !cipher.decrypt_in_place(&nonce12, b"header", &mut work, &tag)
        && work == [0u8; 24]);
    let mut work = ct;
    check("wrong-aad-rejected-zeroed",
        !cipher.decrypt_in_place(&nonce12, b"Header", &mut work, &tag)
        && work == [0u8; 24]);
    let mut work = ct;
    check("empty-aad-rejected-zeroed",
        !cipher.decrypt_in_place(&nonce12, b"", &mut work, &tag)
        && work == [0u8; 24]);
    let mut bad_nonce = nonce12; bad_nonce[11] ^= 1;
    let mut work = ct;
    check("wrong-nonce-rejected-zeroed",
        !cipher.decrypt_in_place(&bad_nonce, b"header", &mut work, &tag)
        && work == [0u8; 24]);
    let wrong_key = AesGcm::new_128(&[0u8; 16]);
    let mut work = ct;
    check("wrong-key-rejected-zeroed",
        !wrong_key.decrypt_in_place(&nonce12, b"header", &mut work, &tag)
        && work == [0u8; 24]);

    // Nonce/AAD actually matter now (placeholder ignored both).
    let mut a = *b"hello world hello world!";
    let mut b = a;
    let ta = cipher.encrypt_in_place(&nonce12, b"", &mut a);
    let tb = cipher.encrypt_in_place(&bad_nonce, b"", &mut b);
    check("nonce-matters", a != b && ta != tb);
    let mut c = *b"hello world hello world!";
    let tc = cipher.encrypt_in_place(&nonce12, b"aad", &mut c);
    check("aad-matters-tag-only", c == a && tc != ta);

    // Placeholder outputs are gone.
    let mut buf = [0u8; 32];
    let _ = AesGcm::new_128(&key128).encrypt_in_place(&nonce12, b"", &mut buf);
    check("not-xor-placeholder", buf[..16] != key128 && buf[..16] != buf[16..]);
    let fips_pt = unhex("00112233445566778899aabbccddeeff");
    let mut buf = fips_pt.clone();
    let _ = cipher.encrypt_in_place(&nonce12, b"", &mut buf);
    check("not-stub-fips-input", hex(&buf) != "00102030405060708090a0b0c0d0e0f0");

    check("constant-time-eq", constant_time_eq(&tag, &tag)
        && !constant_time_eq(&tag, &bad_tag)
        && !constant_time_eq(&tag, &[0u8; 15]));

    println!("{pass} passed");
}
