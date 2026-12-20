// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
//   { echo 'pub mod vault {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-vault && timeout 60 /tmp/diff-vault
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
    let zero_iter = Vault::format_with_salt("pw", 1, salt, 0);
    check!("zero-iteration image unopenable (finding)", Vault::open("pw", zero_iter.image.clone()).is_err());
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
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
