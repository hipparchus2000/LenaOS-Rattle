// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Round 26: Jeff test method (boundary limit-1/limit/
// limit+1, seeded random 3 in-range / 2 above / 2 below,
// storage-type boundaries + midpoints) added below.
//   { echo 'pub mod vault {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/#\[derive\(Drop\)\]//g; s/\.lock\(\)/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-vault && timeout 60 /tmp/diff-vault
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::vault;
use lib::vault::host;
use lib::vault::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{:02x}", x)).collect() }
fn main() {
    // PBKDF2-HMAC-SHA256 known vectors (password/salt).
    check!("pbkdf2 iter1 vector", hex(&pbkdf2_sha256(b"password", b"salt", 1)) == "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b");
    check!("pbkdf2 iter2 vector", hex(&pbkdf2_sha256(b"password", b"salt", 2)) == "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43");
    check!("pbkdf2 iter0 clamps to 1 (finding)", pbkdf2_sha256(b"password", b"salt", 0) == pbkdf2_sha256(b"password", b"salt", 1));
    // HChaCha20 determinism / nonce sensitivity.
    let key = [7u8; 32];
    check!("hchacha deterministic", hchacha20(&key, &[1u8; 16]) == hchacha20(&key, &[1u8; 16]));
    check!("hchacha nonce matters", hchacha20(&key, &[1u8; 16]) != hchacha20(&key, &[2u8; 16]));
    // XChaCha round-trip + tamper.
    let nonce = [3u8; 24];
    let mut data = b"hello vault".to_vec();
    let tag = xchacha_encrypt(&key, &nonce, b"aad", &mut data);
    check!("xchacha ciphertext differs", data != b"hello vault");
    let mut bad = data.clone();
    check!("xchacha wrong aad refused", !xchacha_decrypt(&key, &nonce, b"nope", &mut bad, &tag));
    check!("xchacha round-trip", xchacha_decrypt(&key, &nonce, b"aad", &mut data, &tag) && data == b"hello vault");

    // Format / write / read / reopen.
    let salt = [9u8; 16];
    let mut v = Vault::format_with_salt("correct horse", 4, salt, 100);
    check!("v2 magic", &v.image[0..8] == b"LENAULT2");
    check!("image size", v.image.len() == 128 + 4 * 8 + 4 * (512 + 16));
    check!("initial generation 1", v.sector_generation(0) == 1);
    check!("initial zeros", v.read_sector(2) == Some([0u8; 512]));
    let mut sector = [0u8; 512];
    sector[..5].copy_from_slice(b"hello");
    check!("write sector", v.write_sector(1, &sector));
    check!("generation bumped", v.sector_generation(1) == 2);
    check!("read back", v.read_sector(1) == Some(sector));
    let record1 = v.image[128 + 32 + 528..128 + 32 + 2 * 528].to_vec();
    check!("rewrite same plaintext", v.write_sector(1, &sector));
    let record2 = v.image[128 + 32 + 528..128 + 32 + 2 * 528].to_vec();
    check!("fresh nonce per write (ciphertext differs)", record1 != record2);
    check!("out of range write refused", !v.write_sector(4, &sector));
    check!("out of range read none", v.read_sector(4).is_none());
    check!("write counter", v.write_counter == 6);
    let image = v.image.clone();
    check!("wrong passphrase refused", Vault::open("wrong", image.clone()).is_err());
    let mut reopened = Vault::open("correct horse", image.clone()).expect("open");
    check!("reopen reads", reopened.read_sector(1) == Some(sector));
    check!("reopen generation", reopened.sector_generation(1) == 3);
    // Tamper + replay fail closed.
    let mut tampered = image.clone();
    let off = 128 + 32 + 528;
    tampered[off] ^= 1;
    let tv = Vault::open("correct horse", tampered).expect("open tampered");
    check!("tampered sector refused", tv.read_sector(1).is_none());
    let mut replayed = image.clone();
    replayed[off..off + 528].copy_from_slice(&record1);
    let rv = Vault::open("correct horse", replayed).expect("open replayed");
    check!("replayed old record refused", rv.read_sector(1).is_none());
    // Header validation.
    check!("bad magic refused", Vault::open("x", vec![0u8; 256]).is_err());
    check!("truncated refused", Vault::open("correct horse", image[..200].to_vec()).is_err());
    let mut trailing = image.clone();
    trailing.extend_from_slice(b"extra");
    check!("trailing bytes accepted (finding)", Vault::open("correct horse", trailing).is_ok());
    // Round 26 fix (was pinned finding): iterations=0
    // clamps to 1 in header and KDF, image opens.
    let zero_iter = Vault::format_with_salt("pw", 1, salt, 0);
    check!("zero iterations clamped to 1 in header", u32::from_le_bytes(zero_iter.image[24..28].try_into().unwrap()) == 1);
    check!("zero-iteration image now opens", Vault::open("pw", zero_iter.image.clone()).is_ok());
    let empty = Vault::format_with_salt("pw", 0, salt, 10);
    check!("zero sectors accepted (finding)", empty.sector_count == 0 && Vault::open("pw", empty.image.clone()).is_ok());
    // format() with host RNG + default iterations.
    host::crypto::rng::set_seed(42);
    let mut fv = Vault::format("pw123456", 2);
    check!("format default iterations header", u32::from_le_bytes(fv.image[24..28].try_into().unwrap()) == DEFAULT_ITERATIONS);
    check!("format write/read", fv.write_sector(0, &sector) && fv.read_sector(0) == Some(sector));

    // v1 image: craft, open, migrate on first write.
    let key1 = pbkdf2_sha256(b"legacy", &salt, 100);
    let mut img = vec![0u8; 128 + 2 * 528];
    img[0..8].copy_from_slice(b"LENAULT1");
    img[8..24].copy_from_slice(&salt);
    img[24..28].copy_from_slice(&100u32.to_le_bytes());
    img[28..32].copy_from_slice(&2u32.to_le_bytes());
    let mut verifier = b"lenaos-vault-verifier-v1".to_vec();
    let mut vnonce = [0u8; 24];
    vnonce[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
    vnonce[4..8].copy_from_slice(b"lena");
    let vtag = xchacha_encrypt(&key1, &vnonce, b"LENAULT1", &mut verifier);
    img[32..32 + verifier.len()].copy_from_slice(&verifier);
    img[64..80].copy_from_slice(&vtag);
    for s in 0..2u32 {
        let mut buf = [0u8; 512];
        buf[0] = 0xA0 + s as u8;
        let mut nonce = [0u8; 24];
        nonce[0..4].copy_from_slice(&s.to_le_bytes());
        nonce[4..8].copy_from_slice(b"lena");
        let tag = xchacha_encrypt(&key1, &nonce, &s.to_le_bytes(), &mut buf);
        let off = 128 + s as usize * 528;
        img[off..off + 512].copy_from_slice(&buf);
        img[off + 512..off + 528].copy_from_slice(&tag);
    }
    let mut legacy = Vault::open("legacy", img).expect("open v1");
    check!("v1 version", legacy.version == 1);
    check!("v1 read", legacy.read_sector(1).map(|b| b[0]) == Some(0xA1));
    check!("v1 write migrates", legacy.write_sector(0, &sector) && legacy.version == 2);
    check!("migrated data preserved", legacy.read_sector(1).map(|b| b[0]) == Some(0xA1));
    check!("migrated image reopens", Vault::open("legacy", legacy.image.clone()).map(|v| v.version) == Ok(2));
    let _ = &mut reopened;

    // ---- Round 26: Jeff method ----
    // Seeded xorshift64: deterministic samples.
    let mut rng_state: u64 = 0x243F6A8885A308D3;
    let mut rnd = move || { rng_state ^= rng_state << 13; rng_state ^= rng_state >> 7; rng_state ^= rng_state << 17; rng_state };

    // selftest KAT suite inside the component.
    let (sp, sf) = selftest();
    check!("component selftest all pass", sf == 0 && sp >= 10);

    // Host SHA-256/SHA-1 padding boundaries (55/56/57,
    // 63/64/65, 119/120, 128) vs hashlib vectors for
    // pattern byte i -> (i*7+3)%256.
    let sha_vectors: [(usize, &str, &str); 10] = [
        (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
        (55, "e7313d333c272e639f790978283f9eb392e843d0f29b7016828bb1daa4aac70b", "ddf57317ef34bfee3b6df83d359098930eb278bc"),
        (56, "4324d65f3c103567f5589c710bc08f8523f929a9272e3af36fc968e52abc6c27", "a0d492bb0fc889d0eca3bc137066ab6f4f74f369"),
        (57, "35df609437dcfea3279283ab79fd554e2bf78f8f7ae2de532d8ee300b09e8f73", "11a02dcf95859677a62e75024067c22b165d890f"),
        (63, "81c80242132f230c3bd41b3e63bbcff16107339549214a99614ff26664625055", "c55856749bef509bdfe6bfebfc7bf4e793e82132"),
        (64, "39e3d7b6b5d075d37d053ad89b24b41bef4f3c29760c84447cab3f3be1882241", "bede92be29c3874e1b54ddc77988d606fc857a8e"),
        (65, "aacca6ff74fdbb296d165a45cecfa04e5127bc008770fbbdd48006f2d2fae95e", "b05a80522b053d6dc7e0a517d0e70212c7dad11f"),
        (119, "9ce7368e4daf32341631b492e80359dc9f594b48453cd0dd5bf0b19279cc177e", "504e27376a6e0f0dba8295b85cb25dc4dfa17d23"),
        (120, "7836b787757e95e58b3ca5aec90b1b004e8deba1e50e9675af9cabf1a13a04b5", "82134b02fb3f702491be9bed581eeab59334acb2"),
        (128, "d2742f1f4ac6bb7ca2b239ee18402ba8b3f9f8e652d2a72973c2b9ba11c08cf6", "a09133e6730ffe899efb70204cb5646cd5dc24ee"),
    ];
    for (n, want256, want1) in sha_vectors {
        let data: Vec<u8> = (0..n).map(|i| ((i * 7 + 3) % 256) as u8).collect();
        check!("sha256 padding boundary", hex(&host::crypto::sha256::hash(&data)) == want256);
        check!("sha1 padding boundary", hex(&host::crypto::sha1::hash(&data)) == want1);
    }
    check!("sha1 selftest", host::crypto::sha1::selftest());

    // PBKDF2 iterations: boundaries 0/1/2 + 3 seeded
    // in-range small counts (deterministic, distinct).
    let mut prev = pbkdf2_sha256(b"pw", &salt, 1);
    for _ in 0..3 {
        let it = 2 + (rnd() % 50) as u32;
        let a = pbkdf2_sha256(b"pw", &salt, it);
        check!("pbkdf2 seeded deterministic", a == pbkdf2_sha256(b"pw", &salt, it));
        check!("pbkdf2 seeded distinct from iter1", a != prev);
        prev = a;
    }

    // XChaCha lengths: block boundaries 0/1/63/64/65/
    // 127/128/129 + 3 seeded lengths; tamper refused.
    for n in [0usize, 1, 63, 64, 65, 127, 128, 129] {
        let plain: Vec<u8> = (0..n).map(|_| (rnd() >> 32) as u8).collect();
        let mut d = plain.clone();
        let t = xchacha_encrypt(&key, &nonce, b"aad", &mut d);
        check!("xchacha length round-trip", xchacha_decrypt(&key, &nonce, b"aad", &mut d, &t) && d == plain);
    }
    for _ in 0..3 {
        let n = (rnd() % 600) as usize;
        let plain: Vec<u8> = (0..n).map(|_| (rnd() >> 40) as u8).collect();
        let mut d = plain.clone();
        let t = xchacha_encrypt(&key, &nonce, b"", &mut d);
        let mut bad = d.clone();
        if n > 0 { bad[0] ^= 1; }
        check!("xchacha seeded round-trip", xchacha_decrypt(&key, &nonce, b"", &mut d, &t) && d == plain);
        check!("xchacha seeded tamper refused", n == 0 || !xchacha_decrypt(&key, &nonce, b"", &mut bad, &t));
    }
    // HChaCha seeded keys/nonces.
    for _ in 0..3 {
        let mut k = [0u8; 32]; let mut nn = [0u8; 16];
        for b in k.iter_mut() { *b = (rnd() >> 32) as u8; }
        for b in nn.iter_mut() { *b = (rnd() >> 32) as u8; }
        check!("hchacha seeded deterministic", hchacha20(&k, &nn) == hchacha20(&k, &nn));
        nn[0] ^= 1;
        check!("hchacha seeded nonce matters", hchacha20(&k, &nn) != hchacha20(&k, &[nn[0] ^ 1, nn[1], nn[2], nn[3], nn[4], nn[5], nn[6], nn[7], nn[8], nn[9], nn[10], nn[11], nn[12], nn[13], nn[14], nn[15]]));
    }

    // Sector index boundaries on a 4-sector vault:
    // count-1 ok, count/count+1 refused, u32 type
    // boundary + midpoint refused (no panic).
    let mut bv = Vault::format_with_salt("pw", 4, salt, 10);
    check!("write last sector", bv.write_sector(3, &sector));
    check!("write count refused", !bv.write_sector(4, &sector));
    check!("write count+1 refused", !bv.write_sector(5, &sector));
    check!("read count refused", bv.read_sector(4).is_none());
    check!("write u32::MAX sector refused", !bv.write_sector(u32::MAX, &sector));
    check!("read u32::MAX sector refused", bv.read_sector(u32::MAX).is_none());
    check!("write midpoint sector refused", !bv.write_sector(u32::MAX / 2, &sector));
    check!("generation u32::MAX sector is 0", bv.sector_generation(u32::MAX) == 0);
    // 3 seeded in-range writes/reads, 2 above, 2 below
    // (below = in-range low sectors re-read).
    for _ in 0..3 {
        let sidx = (rnd() % 4) as u32;
        let mut data = [0u8; 512]; data[0] = (rnd() >> 32) as u8; data[511] = data[0] ^ 0xFF;
        check!("seeded sector write/read", bv.write_sector(sidx, &data) && bv.read_sector(sidx) == Some(data));
    }
    for _ in 0..2 {
        let above = 4 + (rnd() % 1000) as u32;
        check!("seeded above-range refused", !bv.write_sector(above, &sector) && bv.read_sector(above).is_none());
        let below = (rnd() % 4) as u32;
        check!("seeded below-boundary readable", bv.read_sector(below).is_some());
    }

    // Round 26 fix: truncated pub image / inflated pub
    // sector_count fail closed, never panic (reproduced
    // panicking before the fix).
    let mut tv2 = Vault::format_with_salt("pw", 2, salt, 10);
    tv2.image.truncate(64);
    check!("write truncated image refused", !tv2.write_sector(0, &sector));
    check!("read truncated image none", tv2.read_sector(0).is_none());
    let mut iv = Vault::format_with_salt("pw", 2, salt, 10);
    iv.sector_count = u32::MAX;
    check!("write inflated sector_count refused", !iv.write_sector(100, &sector));
    check!("read inflated sector_count none", iv.read_sector(100).is_none());
    iv.sector_count = u32::MAX / 2;
    check!("write midpoint sector_count refused", !iv.write_sector(100, &sector));

    // open() header boundaries: image length 127/128,
    // expected-1/expected/expected+1, iterations
    // 0 / cap+1 / u32::MAX / seeded above cap rejected
    // pre-KDF, sector_count cap+1 / u32::MAX / seeded
    // above cap rejected.
    let base = Vault::format_with_salt("pw", 2, salt, 10).image;
    check!("open 127 bytes refused", Vault::open("pw", base[..127].to_vec()).is_err());
    check!("open header-only refused", Vault::open("pw", base[..128].to_vec()).is_err());
    check!("open expected-1 refused", Vault::open("pw", base[..base.len() - 1].to_vec()).is_err());
    check!("open expected ok", Vault::open("pw", base.clone()).is_ok());
    let mut plus = base.clone(); plus.push(0);
    check!("open expected+1 trailing ok (finding)", Vault::open("pw", plus).is_ok());
    for it in [0u32, 10_000_001, u32::MAX, u32::MAX / 2] {
        let mut img = base.clone();
        img[24..28].copy_from_slice(&it.to_le_bytes());
        check!("open implausible iterations refused", Vault::open("pw", img).is_err());
    }
    for _ in 0..2 {
        let it = 10_000_001 + (rnd() % 1_000_000) as u32;
        let mut img = base.clone();
        img[24..28].copy_from_slice(&it.to_le_bytes());
        check!("open seeded above-cap iterations refused", Vault::open("pw", img).is_err());
    }
    for sc in [1_000_001u32, u32::MAX, u32::MAX / 2] {
        let mut img = base.clone();
        img[28..32].copy_from_slice(&sc.to_le_bytes());
        check!("open implausible sector_count refused", Vault::open("pw", img).is_err());
    }
    for _ in 0..2 {
        let sc = 1_000_001 + (rnd() % 1_000_000) as u32;
        let mut img = base.clone();
        img[28..32].copy_from_slice(&sc.to_le_bytes());
        check!("open seeded above-cap sectors refused", Vault::open("pw", img).is_err());
    }
    // 3 seeded small iteration counts format+open.
    for _ in 0..3 {
        let it = 1 + (rnd() % 200) as u32;
        let fv2 = Vault::format_with_salt("pw", 1, salt, it);
        check!("seeded iterations round-trip", Vault::open("pw", fv2.image.clone()).is_ok());
    }
    // RNG determinism under seed.
    host::crypto::rng::set_seed(1234);
    let mut r1 = [0u8; 32]; host::crypto::rng::fill_bytes(&mut r1);
    host::crypto::rng::set_seed(1234);
    let mut r2 = [0u8; 32]; host::crypto::rng::fill_bytes(&mut r2);
    check!("rng seeded deterministic", r1 == r2 && r1 != [0u8; 32]);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
