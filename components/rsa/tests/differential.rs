// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// signatures generated 20 Dec 2026 with OpenSSL 3.0.13
// (genrsa 2048, dgst -sign, PKCS#1 v1.5 and PSS/MGF1 with
// salt length = hash length, plus one PSS salt-16) over the
// message "LenaOS RSA differential test message" (no
// newline), cross-checked with Python pow()/hashlib EMSA
// decoding, NOT from this translation. The 521-bit key and
// its PSS signature were constructed with Python (seeded
// prime search, EMSA-PSS-ENCODE, sign with d) to pin the
// emLen misalignment finding. The 1024-bit vectors are the
// source's own in-kernel test vectors (testing/mod.rs).
// RSA depends on components/{bignum,sha256,sha384}, so the
// strip recipe builds one lib.rs with each component as a
// module; the translation's crate:: imports resolve via the
// re-exports below:
//   { for m in bignum sha256 sha384; do
//       echo "pub mod $m {";
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]' \
//         ../$m/src/lib.rt; echo '}'; done;
//     echo 'pub mod rsa {';
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-rsa && /tmp/diff-rsa
// (rustc on this machine: ~/.cargo/bin/rustc.) Rattle
// verification is still outstanding (next VM session) — a
// stripped-Rust pass proves the bodies, not the contracts.
#[path = "lib.rs"]
mod lib;
pub use lib::{bignum, sha256, sha384};
use lib::rsa::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}
fn key(n_hex: &str, e: &[u8]) -> RsaPublicKey {
    RsaPublicKey::from_be_bytes(&unhex(n_hex), e)
}

const MSG: &[u8] = b"LenaOS RSA differential test message";
const N2048: &str = "9b384cdaac0821e872c9b1df984befe672a56d86044208aaafac54d80bfacd58f86ab50fe3f21790359e74427a8eb1c8327ac487ab4e67874fe014eb3d34dade3bc07bbc77ba4e046262c2b532a3c684eaf42dbae34d4ef3f6b46ff22eb099d23c2d27a5c8c1d3fb64f4eac417f3821e9269603ae7263965f43e4cdf42cbbb5acef7562b7035e7a60d9be9908f25d3251ae9b4516f1845b0e0a0d9b5e470945e291b8e1c4c25d86a55dda198113c0fc81e2fbf2742a8f1383689b05c1f431ec4b5768e4966057840cffe677c5faf14a12dae14b93ef6a6b5636c1b0b09cbe5d9ed950482427ed2189023d45bd363469e0f0106b561190a4d2508f5d23df2d09f";
const D256: &str = "8a719e930d9d7c50ec1f4bc8e0b7ddf44c6f68539ecc2e38cef0370fc11fec20";
const D384: &str = "61fdf2b21788b6d35fab13f3f5ce84230f2cd9e2c12298c8e7307e777457c92d1269b59947b959067805954e526ce2ea";
const D512: &str = "d58ce4afec1323ae7d2cc8ae9bec98e7a502dd985b5932ed7c573196233d6d5561af8766a4c3efea60943e5cd490f4e8f81bc87d059951f9f244ef9bfcca8396";
const PKCS256: &str = "84d846dcbb553c02f5e2618eebb77566ff8dcc3d201878574511778d62226ed1d3390125499beaf58fb45febbdbdc1f7f7738de7591df0adcaf091051fd18a75692ec8606d0e71cf92dbe3b49b4ce0d4fff3dbf6b890831f014b7988b884c06f8c13ea2f00cff72bac94c892a215a9f4c79459efee5316963adab607feae2ab27d720f15b44f687d701ea6f2c542da5c2fbc01a2acd151a745913741840d9aa01c37b681575030c77abefdc64a336d36647599f9368cb3514a1b66796f07859d229197208ef01b62f38cc384e8266609399fc23efcb3e45ef2c84439cfd06dbc770ee82fec75f60941753ab906a3a3bafd3bc86e0b2372c44f6abf8801cec356";
const PKCS384: &str = "4ccbb42277e87b6d7de0a4b50430a56751d1f5e36e60ed274de163698719af91c842399f6edd3270a0616401a59cc8763894efcea6ebac5e4f6ca90468d71737c91f48160fd16dc861d0b2d20d42187e173f94e30cb9f3f32d8f009b5b3b17e9d4650104e5847e2e428fc008736be987ed79ba39db4eaa2eded1b9167e04d8ae38e9d6fae0cfa27e2d73bccd0820519654fe5702e2307c3afccadd2c825a0bad6af38f91c70e69a03c0600b98de102043ba3e73899369d0c699a72cb2d34b80bad99af7950e3e52df2841b429b7bf94c8ca005c6075b3f1c257a9c7efe078e9773c69bab27f3a7a2284385f91ccbaaacd877bdc5005bf6e5c7cecc3580cd9ac5";
const PKCS512: &str = "93b64e3f3e1074ffa3371bd3cc1716056fdb922924fb462f250fb75c499e93e902fc4ad3baa32730f9cc4c348fca7efc10650cfad465ee947ef6d248e5a663533f82c36383d95a15a18bf76d8ad884ce2041b450423b780b46e22b6200a3da74894df1084b5a0912db35984c2dcf221f031d002f8734b3839a4e5c417f412b21b5b3450a8d55a24bda92fd97e5c8a87228c20a679e5b7b80a93d5abd8aa53e9561fdb17ad03d1259349a520269e65c34c7b897e69a3ae80ff6bd6fadc09aad45e1c4e83e3cfb7341850cd0328cdcc66a7677d10c91134c51bdaf4683216fe6b42365cf7156207ea15fca7356ed51850e4ff0212bf8ee41bd4f2911426620557f";
const PSS256: &str = "4e29280c5f3e1f69dd7e7c57a7d3fb51753c9cee88a1d279b7cf302bf1aa878a746d1c8fb798a60dfe00542c82b938b765418077283c0abdda11cf63dfaf0072668dc3775acfeba7d27c9cb27355258f9bd291374cdfb775e9a2bcd52c1496bd598a86c0121e4014a2e3021a9ff2becaee3353f59691c1c9c615892f2055c37c5a97d0d80163b3f619eeac9d95cfa70a0cba4465b3f7b0cd2c309a69ae548d26e2a2972293c02493ecf15196f2adb0ad942080e82c1f52f83d52e75465caeb368c0bb4e1301895d27960b186f37802b0bdb630f3fa199c2eb24b25646886076b203918bfaa252501ba3afdf2e86b6206932ca5c06104442928efb7b203d95d9d";
const PSS384: &str = "324d6683c94ff0bd413c0c5ed7051b2e2d112fd5808c1bec8ea2f8109c081f73ad2526622c9b8dc30d897df58ec211b22c8814b904e8c729c225f6801f2ba044b13095a6cc016dc561d91f11f4ab7c3111c2652e24b506dcc67f4b30385120b430ef0ed61f808eb1f0d626f7eddec5f0a04af3613061126acbc0eaa1b751d6c5cfed8755699721e4af3cb522e4e85f77a024555d76b5d8138368f0133fe60781f27733db8a6c7c5ead88a1043c276b1695232c88436280fe56c7ad1b245b047fbc4e4d9bca1805f46ecad64ef0436a81a87f3be042e14e9a59b0ea96502402f874d8d1f8f8616d7fbb98aeea604c42455d7a5031fa7dfc50f39100cf19ea1119";
const PSS512: &str = "198ccf36ec83fb62837f8b0c6efa95beb99bff229b3b6030b35fbbbeeda0a18f783f8b35754221f88ab3c19eb0b747cdb6173f1437ed8692d30ce616ab3644e072d3bf7c7a96464ffdd55846d285da80522eb19ffa6fcdabc9a676ee8a5ff1f2ae2bce2310f06a4c84e69f5b8d314432c684a10303c7f96a691e996f75684310a7a0d4a3e95636341350534f66948e4cd36c0b05c2862392bcea38966c8b0166f7ced3b05b88ab353292b6b2794b07d490b81002854957f3758d3429a7dc4b921f953776acb891e22c9dfffae6fe56466641509b52b4dd3233a19d8b6634e72ed62db9a12e802496872d659c11eeb69b7098da0a2b477e15e1ea1922ca0ceabd";
const PSS256_SALT16: &str = "7beeb4c526dd1d4b3fa5ae8811927df5374a65f45502c13ed3582333edbe22ded3dd58edf410d774ca04fe618fdd92eb384f072a19f19d2449e6ef69e1d463d342b5c3ddeb3c2413a17f36eb1b252a360d375838166de1ecb0c15125d653a5b788f9f70da2168b0e5b75e4cd2d07a56029ecb23eba06f6213877b7c06510da53e13b160f9cf7f13373396c0b692dc5c0e424f012290aa982fb1917d70fb4ebed85fa65bc4ddc079a8df336c7b341cdb93d1d19870100ba0c64d0a6b6a65b277ed894916c81d9fc7ea5c62d1547187b0a7758d4d0fdc197fefdb0da99410bf6629f189752be46e717b2b8bfb0fd8e079806aa5e52d2f41859702fcbc77843ec67";
// Modulus bit_len 521 (1 mod 8): k = 66, emLen = 65.
const N521: &str = "017aa5a01adeabf842d8393511c8e6acdb7b4af0c6565a3cc71cb1400fff8713d8fd04013244cd6a6841c32876746443a2a28044daefeb2d9331fabd0f784f4a37e9";
const PSS521_SIG: &str = "00a019a07e717877c86bc92ef6199e87e474822f90098cbe117fb145c59d6a1a6947d92aad70bd96629b800448f7d4302961f44379fd3a5f0544743a522753aa3344";
const PSS521_EM: &str = "47d2c7c50af5b921190b749a3e9e74764acda614af7957db64b0d883233098eeac1f66914cd270faa324ff759c7b549e13b130c45137bf4598e7d350fa38481abc";
// Source's own 1024-bit test key/vectors (testing/mod.rs).
const N1024: &str = "e81e4c6ca6b4b1b06f9f7dc83c268a4a45088a0c9eb08563ef6421b6b894b0b7d9d7f00e807cb3b7624a7beab9c4769560573b17593f82f019368afa939682c8c6fee9461a0aa403a043488f1daafb330cd75e5bfa5ceb0a8351ea5018f54319ddd1fe1aa1c3b14603d3df39718e3b89acb9aa9b74fb5978bc468f28ad85ee61";
const D1024: &str = "a3d796b1cf6ae4c6c6c53a3f0f02d06c63192fb205b36482b6f3d621567994ce";
const PKCS1024: &str = "1a560b51d903a011b0b857f510065de5e21604fef958dabec9406640779a42c5985087e5e3d8b2ecd0bde1b73694a04ac4f01bdcbf31d9f4b39b5fb40c417cfcb1febcc57a21cdb01dcb97ae8af89864c4affd6d26cf433ccb6b88e86e303361b67ff42a8854d1464bc69d0ef7cadcc786e5d8842b846600c6065c83512b31f5";
const PSS1024: &str = "0b3b720ebed19be1b4239c216197782a0fd10b281844a9331f30df2a4957631818153273f8474c09430337f115bd662540725b8308a88da2456fa79c21f68a574828a74ef0e8fdc71899b607d73eb1f055014bdaa8dfff1589bdd063a7065a8d0a6f39577d3179e682174aa84ac74f55082f66abc304aa325e2108e7d84e2a72";

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}"); pass += 1; println!("PASS {name}");
    };
    let k2048 = key(N2048, &[0x01, 0x00, 0x01]);
    let (d256, d384, d512) = (unhex(D256), unhex(D384), unhex(D512));

    check("digest-len-and-hash", RsaHash::Sha256.digest_len() == 32
        && RsaHash::Sha384.digest_len() == 48
        && RsaHash::Sha512.digest_len() == 64
        && RsaHash::Sha256.hash(MSG) == d256
        && RsaHash::Sha384.hash(MSG) == d384
        && RsaHash::Sha512.hash(MSG) == d512);
    check("constant-time-eq", constant_time_eq(&d256, &d256.clone())
        && !constant_time_eq(&d256, &d384)
        && !constant_time_eq(&d256, &[0u8; 32]));

    check("pkcs1-sha256-openssl", pkcs1_v15_verify(&k2048,
        RsaHash::Sha256, &d256, &unhex(PKCS256)));
    check("pkcs1-sha384-openssl", pkcs1_v15_verify(&k2048,
        RsaHash::Sha384, &d384, &unhex(PKCS384)));
    check("pkcs1-sha512-openssl", pkcs1_v15_verify(&k2048,
        RsaHash::Sha512, &d512, &unhex(PKCS512)));
    let mut bad_digest = d256.clone(); bad_digest[0] ^= 1;
    let mut bad_sig = unhex(PKCS256); bad_sig[100] ^= 1;
    check("pkcs1-tamper-rejects",
        !pkcs1_v15_verify(&k2048, RsaHash::Sha256, &bad_digest, &unhex(PKCS256))
        && !pkcs1_v15_verify(&k2048, RsaHash::Sha256, &d256, &bad_sig)
        && !pkcs1_v15_verify(&k2048, RsaHash::Sha384, &d384, &unhex(PKCS256)));
    check("pkcs1-shape-rejects",
        !pkcs1_v15_verify(&k2048, RsaHash::Sha256, &d256[..31], &unhex(PKCS256))
        && !pkcs1_v15_verify(&k2048, RsaHash::Sha256, &d256, &unhex(PKCS256)[..255])
        && !pkcs1_v15_verify(&k2048, RsaHash::Sha256, &d256, &[0xffu8; 256]));

    check("pss-sha256-openssl-none-and-some",
        pss_verify(&k2048, RsaHash::Sha256, &d256, &unhex(PSS256), None)
        && pss_verify(&k2048, RsaHash::Sha256, &d256, &unhex(PSS256), Some(32)));
    check("pss-sha384-openssl", pss_verify(&k2048,
        RsaHash::Sha384, &d384, &unhex(PSS384), None));
    check("pss-sha512-openssl", pss_verify(&k2048,
        RsaHash::Sha512, &d512, &unhex(PSS512), None));
    // Salt length is not discovered: the caller must state
    // it (None means hash length, the TLS 1.3 profile).
    check("pss-salt16-needs-explicit-salt-len",
        pss_verify(&k2048, RsaHash::Sha256, &d256, &unhex(PSS256_SALT16), Some(16))
        && !pss_verify(&k2048, RsaHash::Sha256, &d256, &unhex(PSS256_SALT16), None)
        && !pss_verify(&k2048, RsaHash::Sha256, &d256, &unhex(PSS256_SALT16), Some(32)));
    let mut bad_pss = unhex(PSS256); bad_pss[200] ^= 1;
    check("pss-tamper-rejects",
        !pss_verify(&k2048, RsaHash::Sha256, &bad_digest, &unhex(PSS256), None)
        && !pss_verify(&k2048, RsaHash::Sha256, &d256, &bad_pss, None)
        && !pss_verify(&k2048, RsaHash::Sha256, &d256[..31], &unhex(PSS256), None));

    // The source's own in-kernel vectors (testing/mod.rs).
    let k1024 = key(N1024, &[0x01, 0x00, 0x01]);
    let mut bad1024 = unhex(PKCS1024); bad1024[0] ^= 1;
    check("source-1024-vectors",
        pkcs1_v15_verify(&k1024, RsaHash::Sha256, &unhex(D1024), &unhex(PKCS1024))
        && !pkcs1_v15_verify(&k1024, RsaHash::Sha256, &unhex(D1024), &bad1024)
        && pss_verify(&k1024, RsaHash::Sha256, &unhex(D1024), &unhex(PSS1024), Some(32)));

    let em = k2048.raw_verify(&unhex(PKCS256)).unwrap();
    check("raw-verify-em-shape", em.len() == 256
        && em[0] == 0x00 && em[1] == 0x01 && em[2] == 0xff
        && em[256 - 32..] == d256[..]
        && k2048.key_len() == 256);
    check("raw-verify-rejects", k2048.raw_verify(&unhex(PKCS256)[..255]).is_none()
        && k2048.raw_verify(&[0xffu8; 256]).is_none()
        && key("00", &[0x01, 0x00, 0x01]).raw_verify(&[]).is_none()
        && key("00", &[0x01, 0x00, 0x01]).key_len() == 0);
    // Leading zero bytes in the modulus encoding shrink
    // key_len (value-derived), so the 128-byte signature
    // is still expected, not a 130-byte one.
    let padded = RsaPublicKey::from_be_bytes(
        &[&[0u8, 0][..], &unhex(N1024)[..]].concat(), &[0x01, 0x00, 0x01]);
    check("key-len-from-value-not-encoding", padded.key_len() == 128
        && pkcs1_v15_verify(&padded, RsaHash::Sha256, &unhex(D1024), &unhex(PKCS1024))
        && padded.raw_verify(&[&[0u8, 0][..], &unhex(PKCS1024)[..]].concat()).is_none());

    // No key validation: e = 1 makes raw_verify the identity,
    // so a hand-built EM "verifies" — and e = 0 maps every
    // signature to 00..01. Both accepted as keys.
    let k_e1 = key(N2048, &[1]);
    let k_e0 = key(N2048, &[0]);
    check("e1-identity-e0-accepted",
        k_e1.raw_verify(&em).unwrap() == em
        && k_e0.raw_verify(&unhex(PKCS256)).unwrap()[255] == 1
        && !pkcs1_v15_verify(&k_e0, RsaHash::Sha256, &d256, &unhex(PKCS256)));
    // Strict PKCS#1 parsing, isolated via the e = 1 key:
    // each single-byte structural corruption must reject.
    let mut em_ps = em.clone(); em_ps[10] = 0xfe;
    let mut em_sep = em.clone(); em_sep[256 - 32 - 19 - 1] = 0x01;
    let mut em_prefix = em.clone(); em_prefix[256 - 32 - 19] ^= 1;
    let mut em_type = em.clone(); em_type[1] = 0x02;
    let mut em_digest = em.clone(); em_digest[255] ^= 1;
    check("pkcs1-strict-parsing-e1",
        pkcs1_v15_verify(&k_e1, RsaHash::Sha256, &d256, &em)
        && !pkcs1_v15_verify(&k_e1, RsaHash::Sha256, &d256, &em_ps)
        && !pkcs1_v15_verify(&k_e1, RsaHash::Sha256, &d256, &em_sep)
        && !pkcs1_v15_verify(&k_e1, RsaHash::Sha256, &d256, &em_prefix)
        && !pkcs1_v15_verify(&k_e1, RsaHash::Sha256, &d256, &em_type)
        && !pkcs1_v15_verify(&k_e1, RsaHash::Sha256, &d256, &em_digest));

    // PSS structure isolated via e = 1 on the real EM, plus
    // the top-bits check isolated under an all-ones modulus
    // (so s < n still holds with the top bit set).
    let pss_em = k2048.raw_verify(&unhex(PSS256)).unwrap();
    let mut pss_em_trailer = pss_em.clone(); pss_em_trailer[255] = 0xbd;
    let mut pss_em_db = pss_em.clone(); pss_em_db[5] ^= 1;
    let k_ones = RsaPublicKey::from_be_bytes(&[0xffu8; 256], &[1]);
    let mut pss_em_top = pss_em.clone(); pss_em_top[0] |= 0x80;
    check("pss-structure-e1",
        pss_verify(&k_e1, RsaHash::Sha256, &d256, &pss_em, None)
        && !pss_verify(&k_e1, RsaHash::Sha256, &d256, &pss_em_trailer, None)
        && !pss_verify(&k_e1, RsaHash::Sha256, &d256, &pss_em_db, None)
        && !pss_verify(&k_ones, RsaHash::Sha256, &d256, &pss_em_top, None));

    // FINDING pin: modulus bit_len 521 (1 mod 8). The raw
    // operation recovers 00 || EM exactly as RFC 8017
    // requires, yet pss_verify rejects the valid signature
    // because it slices maskedDB/H from the start of the
    // 66-byte buffer instead of dropping the leading zero.
    let k521 = key(N521, &[0x01, 0x00, 0x01]);
    check("pss-521-raw-em-is-correct", k521.key_len() == 66
        && k521.raw_verify(&unhex(PSS521_SIG)).unwrap()
            == [&[0u8][..], &unhex(PSS521_EM)[..]].concat());
    check("pss-521-valid-signature-rejected-finding",
        !pss_verify(&k521, RsaHash::Sha256, &d256, &unhex(PSS521_SIG), Some(16)));

    // FINDING pins: pss_verify panics (not false) when
    // salt_len == masked_db_len (223 for this key/hash;
    // ps_len underflows) and when the key is too small for
    // the hash (512-bit key, SHA-512; masked_db_len
    // underflows). Certificate-supplied parameters reach
    // both via the x509 caller.
    let k2048c = k2048.clone(); let d256c = d256.clone();
    check("pss-salt-len-eq-masked-db-panics-finding",
        catch_unwind(AssertUnwindSafe(move || {
            pss_verify(&k2048c, RsaHash::Sha256, &d256c, &unhex(PSS256), Some(223))
        })).is_err());
    let mut n512 = vec![0x80u8]; n512.extend_from_slice(&[0u8; 62]); n512.push(1);
    let k512 = RsaPublicKey::from_be_bytes(&n512, &[1]);
    let mut sig512 = vec![0u8; 63]; sig512.push(0xbc);
    check("pss-512bit-sha512-panics-finding",
        catch_unwind(AssertUnwindSafe(move || {
            pss_verify(&k512, RsaHash::Sha512, &[0u8; 64], &sig512, None)
        })).is_err());
    // By contrast PKCS#1 with a too-small key fails closed.
    let k512b = RsaPublicKey::from_be_bytes(&n512, &[1]);
    check("pkcs1-too-small-key-fails-closed",
        !pkcs1_v15_verify(&k512b, RsaHash::Sha512, &d512, &[0u8; 64]));

    println!("{pass} passed");
}
