// Differential vectors for src/lib.rt. Round 32 prep
// (UNVERIFIED as Rattle until the proved build runs).
// Sequential main: global state shared, order matters.
// Jeff boundary method: limit-1/limit/limit+1, ~3
// seeded-random in-range, 2 above, 2 below, storage-
// type boundaries and halfway points (SHA-256 padding
// 55/56/57 + block 63/64/65 + 119/120, BLAKE2s block
// 63/64/65, HMAC key 63/64/65, TLS record 16383/16384/
// 16385 and legacy_version 0x0302/0x0303/0x0304, policy
// path table incl. case/backslash/.. forms).
// Strip (clauses/unconfined/Drop/targets out, std Mutex
// lock().unwrap()):
//   python3 - src/lib.rt tests/lib.rs <<'PY'
//   import re,sys
//   out=['pub mod bundle2_selftest {']
//   for l in open(sys.argv[1]).read().splitlines():
//       if re.match(r'\s*(ensures|requires) \{',l): continue
//       if re.match(r'\s*#\[(total|unconfined)\]',l): continue
//       if l.startswith('//!') or l.startswith('#![targets'): continue
//       l=l.replace(', Drop)',')').replace('#[derive(Drop)]','')
//       l=re.sub(r'\b(FILES|CALLER|STATE)\.lock\(\)',
//                r'\1.lock().unwrap()',l)
//       out.append(l)
//   out.append('}')
//   open(sys.argv[2],'w').write('\n'.join(out)+'\n')
//   PY
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-bundle2-selftest && timeout 60 /tmp/diff-bundle2-selftest
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_selftest;
use lib::bundle2_selftest::host;
use lib::bundle2_selftest::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
// Seeded xorshift for the random legs (deterministic).
fn rng(state: &mut u64) -> u64 {
    *state ^= *state << 13; *state ^= *state >> 7; *state ^= *state << 17;
    *state
}
fn pat(n: usize) -> Vec<u8> { (0..n).map(|i| ((i * 37 + 11) & 0xff) as u8).collect() }
fn main() {
    use host::fs::boot_disk::{is_system_path, write_allowed_for, WriteCaller};
    host::fs::boot_disk::reset();
    host::crypto::rng::reset();
    // Sibling legs are default stubs in this component, so run()
    // completing without panic is the orchestration check; real
    // sibling behaviour is tested in the sibling components.
    // Crypto/policy/TLS-guard legs use real/stub boundaries.
    host::fs::boot_disk::seed("/users.txt", b"jeff:hash\n");
    run();
    check!("run completed", true);
    // Round 32: the policy leg probes sacrificial paths, so
    // the seeded user config survives and no probe is left.
    check!("users.txt survives run",
        host::fs::boot_disk::snapshot("/users.txt").as_deref() == Some(b"jeff:hash\n".as_slice()));
    check!("no probe left behind",
        host::fs::boot_disk::snapshot("/system/selftest-probe.txt").is_none()
        && host::fs::boot_disk::snapshot("/home/user/app.txt").is_none());
    // Caller guard restores: a System write works after run()
    // (the old stub left the caller switched to App).
    check!("caller restored after run",
        host::fs::boot_disk::write_file("/system/after.txt", b"1"));
    run();
    check!("run repeatable", true);
    check!("users.txt survives rerun",
        host::fs::boot_disk::snapshot("/users.txt").is_some());

    // Caller guard nesting/restore boundaries.
    host::fs::boot_disk::reset();
    {
        let _u = host::fs::boot_disk::as_caller(WriteCaller::User);
        check!("user blocked in guard",
            !host::fs::boot_disk::write_file("/system/x.txt", b"1"));
        {
            let _s = host::fs::boot_disk::as_caller(WriteCaller::System);
            check!("nested system allowed",
                host::fs::boot_disk::write_file("/system/x.txt", b"1"));
        }
        check!("restore to user after nested",
            !host::fs::boot_disk::write_file("/system/y.txt", b"1"));
    }
    check!("restore to system after guard",
        host::fs::boot_disk::write_file("/system/y.txt", b"1"));
    {
        let _a = host::fs::boot_disk::as_caller(WriteCaller::App);
        check!("app webstor+cookies only",
            host::fs::boot_disk::write_file("/WEBSTOR.TXT", b"1")
            && host::fs::boot_disk::write_file("/COOKIES.TXT", b"1")
            && !host::fs::boot_disk::write_file("/home/user/a.txt", b"1"));
    }

    // Policy table: faithful to LenaOS boot_disk (case-
    // insensitive FAT, backslash, lexical .., /data user
    // space, /linux system dirs, root-only config files).
    for p in ["/users.txt", "/USERS.TXT", "/Users.Txt", "/settings.cfg",
              "/EFI/BOOT/BOOTX64.EFI", "/efi/boot/x", "/system", "/system/apps/write.htm",
              "/APPS/ADDED/REG.TXT", "/apps", "/BUNDLE2.TXT", "/home/../users.txt",
              "\\system\\x", "/QWEN.GGUF", "/model.gguf", "/kernel.elf", "/KERNEL",
              "/linux/etc/passwd", "/linux/usr/bin/x", "/linux", "/data",
              "/STORE/CATALOG.TXT", "/vault.img", "/otakey.txt", "/./users.txt",
              "/home/user/../../users.txt"] {
        check!(&format!("system path {}", p), is_system_path(p));
    }
    for p in ["/home/user/notes.txt", "/paint.png", "/data/users.txt",
              "/data/system/x", "/linux/home/jeff/file.txt", "/foo/bar.gguf",
              "/home/model.gguf", "/systemx/y", "/apps2/y", "/users.txt.bak",
              "/home/users.txt", "", "/", "/a/b/c.txt"] {
        check!(&format!("user path {}", p), !is_system_path(p));
    }
    check!("app allowed table",
        write_allowed_for(WriteCaller::App, "/WEBSTOR.TXT")
        && write_allowed_for(WriteCaller::App, "/cookies.txt")
        && write_allowed_for(WriteCaller::App, "\\WEBSTOR.TXT")
        && !write_allowed_for(WriteCaller::App, "/users.txt")
        && !write_allowed_for(WriteCaller::App, "/home/user/a.txt"));
    check!("user/system allowed table",
        write_allowed_for(WriteCaller::User, "/home/user/a.txt")
        && !write_allowed_for(WriteCaller::User, "/USERS.TXT")
        && write_allowed_for(WriteCaller::System, "/USERS.TXT"));

    // SHA-256 / BLAKE2s boundary vectors (hashlib oracle,
    // pattern (i*37+11)&0xff): padding and block edges.
    let vectors: &[(usize, &str, &str)] = &[
        (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            "69217a3079908094e11121d042354a7c1f55b6482ca1a51e1b250dfd1ed0eef9"),
        (1, "e7cf46a078fed4fafd0b5e3aff144802b853f8ae459a4f0c14add3314b7cc3a6",
            "b480c25c1e06eea9e9c3e36754715cf0958e4d14b22a8c2a7bc34ebf75208602"),
        (54, "0b35cded48f546833dc4e93133ffc3d7e05c7e41842f4accc39c6e04204c8dde",
             "e53b4e56d78c34b3c626b6b5695d890338dee94c73226b47ec8097dacceb394f"),
        (55, "2900465fcb533e05a158fd2b3be0e5e3b03740d83060aa3580e0d98a96bf2384",
             "b27d59a6057af55eb60443d9b00dfa4989ce1d875b2e1c161fda2ee8e5c532b6"),
        (56, "31454ff48ef36af2f08fd511bdc37d9d5855ac23e992e5ff5445cb6b7674a674",
             "c21eb3c7c8c0812ec428b73e38f9fe00ab4aaf79e54df3100629251f656d1ba3"),
        (57, "bcc0a5d3791b985b7550e04ca660a6c63a589ba1edd2283c8e110e5b515df124",
             "4039fddecfb09329eb5693db1ca7c72279821b3181e53706dae72de89b25e4f1"),
        (63, "5f6401b96532c36de4e65beec0409b69b1d181864c8009b7a04f43e5d56350d1",
             "6200ac9e33d28b2d2ed08ec902fa53ac4da9a0b469607f6526df92696b29b4d4"),
        (64, "94eb5de4943613fd048dc93393ab06877405faa39c11f53e9386083339833e7e",
             "ea02c165725b42ba04a1e9eb5a12ad5db75d52297b69d83b8ce11895d144a8f4"),
        (65, "fc518669b6eb4b4dd91827ecacef86689c725bd5bab888fd3b26dbb196eec954",
             "ce85d4e6a3820eaca8d06a596b9c8e2dc1564a1f9ff270df917e1c6aad64a019"),
        (119, "b0dc41b1a384e2f1203f0351b38fbeaafceef577ce1191d5bfc25da39f721eae",
              "bbdee2929b010437092d3780da441c790ebffd27442050e8e6c472baab06dd02"),
        (120, "5df24dd802ac26132ce608dcb5f09841eef039ee0f152acf98d26d17fe4e88e6",
              "5bb42eebb343c896397bd54515c04143708aed9be907bb849d06905e5c80ff59"),
        (127, "0fe729ff19257bd6fec853acc2ea355f6b34b58e6c0f684c3e188fcdfcd9baae",
              "ad597347a2770752f8e1698926d0f1d70cdd55cf6d889175c8aff216c05c7e1e"),
        (128, "0aedd4856f8eba0963627336ad5144a9a7dbe12498e6066f0165fc97d8ddee4c",
              "26df1814f244df0be714f13c2249100ccfa495f3494ac8ddf9129160d95573d0"),
        (129, "4f1757ae4bffbae86d775b831765b75af154d52f7deaa46dd378051a2d3ad57f",
              "0016263755d41d676ed40f3ffcf3a2bed30b627dc6838d4fe8aaaa99b4c0cae4"),
        (1000, "57799de80e3dd6e2ac4d40c41a150d1662f7f87d0d994776a2fdc37c39b0ea4e",
               "f024a734ae8e157742ef76f89d18cbfd6ae0149d1f1976b57a4bb14c962431a8"),
    ];
    for (n, sha, blake) in vectors {
        let data = pat(*n);
        check!(&format!("sha256 len {}", n),
            host::bundle2::hex_encode(&host::crypto::sha256::hash(&data)) == *sha);
        check!(&format!("blake2s len {}", n),
            host::bundle2::hex_encode(&host::crypto::blake2s::hash(&data)) == *blake);
        // hash_parts splits at seeded points agree with hash.
        let cut = if *n == 0 { 0 } else { (*n * 7) % (*n + 1) };
        check!(&format!("blake2s parts len {}", n),
            host::crypto::blake2s::hash_parts(&[&data[..cut], &data[cut..]])
                == host::crypto::blake2s::hash(&data));
    }
    // HMAC key-length boundaries (63/64/65) + RFC 4231 case 1.
    check!("hmac rfc4231",
        host::bundle2::hex_encode(&host::crypto::sha256::hmac(&[0x0bu8; 20], b"Hi There"))
            == "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
    for (klen, want) in [(0usize, "e48411262715c8370cd5e7bf8e82bef53bd53712d007f3429351843b77c7bb9b"),
                          (1, "4ba8d7ff5303ea4037e322f685ce82d056ccb6432cdc00456c73ab7398ae63f8"),
                          (63, "60becd3ada41eee378b576c2e0b3cc5d7392ae1f2e70e58b44aa88ab4a562149"),
                          (64, "21cd586aeca0579d99a1c938127c92525a371f807bc5ba6eb78bc825bd4f2be3"),
                          (65, "727b82fba264393c5d67fd6d6ad783e9019a1fa6a857fccb70f5852f04be5d5d"),
                          (100, "2387be3765fbbe963f0f20860a11c0b72bf93b455e5b7efb673dc114e0a8b1ed")] {
        check!(&format!("hmac key len {}", klen),
            host::bundle2::hex_encode(&host::crypto::sha256::hmac(&vec![0x0bu8; klen], b"Hi There")) == want);
    }

    // hex_encode extremes + seeded random vs manual oracle.
    check!("hex empty", host::bundle2::hex_encode(&[]) == "");
    check!("hex extremes", host::bundle2::hex_encode(&[0, 0xff, 0x0f, 0xf0]) == "00ff0ff0");
    let mut st = 0x1234_5678_9abc_def0u64;
    for trial in 0..7 {
        let n = [0usize, 1, 31, 32, 33, 255, 256][trial];
        let data: Vec<u8> = (0..n).map(|_| (rng(&mut st) & 0xff) as u8).collect();
        let want: String = data.iter().map(|b| format!("{:02x}", b)).collect();
        check!(&format!("hex random {}", n), host::bundle2::hex_encode(&data) == want);
    }

    // Fake AEAD/DH/ECDSA boundary consistency (not crypto):
    // round-trip lengths around the 32-byte stream block,
    // tamper rejection, seeded-random keys/messages.
    for n in [0usize, 1, 31, 32, 33, 64, 65, 200] {
        let key = [7u8; 32];
        let mut data = pat(n);
        let orig = data.clone();
        let tag = host::crypto::chacha20::ChaCha20Poly1305::encrypt_in_place(
            &key, &[3u8; 12], b"aad", &mut data);
        check!(&format!("aead roundtrip {}", n),
            host::crypto::chacha20::ChaCha20Poly1305::decrypt_in_place(
                &key, &[3u8; 12], b"aad", &mut data, &tag) && data == orig);
        let mut bad = orig.clone();
        let tag2 = host::crypto::chacha20::ChaCha20Poly1305::encrypt_in_place(
            &key, &[3u8; 12], b"aad", &mut bad);
        if n > 0 { bad[0] ^= 1; }
        check!(&format!("aead tamper {}", n),
            !host::crypto::chacha20::ChaCha20Poly1305::decrypt_in_place(
                &key, &[3u8; 12], b"aad", &mut bad, &tag2) || n == 0);
    }
    for _ in 0..7 {
        let (a_priv, a_pub) = host::crypto::x25519::generate_keypair();
        let (b_priv, b_pub) = host::crypto::x25519::generate_keypair();
        check!("x25519 checked rejects zero peer",
            host::crypto::x25519::shared_secret_checked(&a_priv, &[0u8; 32]).is_none()
            && host::crypto::x25519::shared_secret_checked(&a_priv, &b_pub).is_some());
        check!("x25519 shared symmetry",
            host::crypto::x25519::shared_secret(&a_priv, &b_pub)
                == host::crypto::x25519::shared_secret(&b_priv, &a_pub));
        let (priv_key, qx, qy) = host::crypto::ecdsa::generate_keypair_p256();
        let digest = host::crypto::sha256::hash(&pat((rng(&mut st) % 130) as usize));
        let (r, s_) = host::crypto::ecdsa::sign_p256(&priv_key, &digest).unwrap();
        check!("ecdsa sign/verify random",
            host::crypto::ecdsa::verify(host::crypto::ecdsa::Curve::P256, &qx, &qy, &digest, &r, &s_));
        let mut bad_r = r; bad_r[0] ^= 1;
        check!("ecdsa tamper rejected",
            !host::crypto::ecdsa::verify(host::crypto::ecdsa::Curve::P256, &qx, &qy, &digest, &bad_r, &s_));
    }
    // RNG fill lengths around the 8-byte word + determinism.
    host::crypto::rng::reset();
    let mut a = [0u8; 37];
    host::crypto::rng::fill_bytes(&mut a);
    host::crypto::rng::reset();
    let mut b = [0u8; 37];
    host::crypto::rng::fill_bytes(&mut b);
    check!("rng deterministic", a == b && a != [0u8; 37]);
    for n in [0usize, 1, 7, 8, 9, 16, 17] {
        let mut buf = vec![0u8; n];
        host::crypto::rng::fill_bytes(&mut buf);
        check!(&format!("rng fill {}", n), buf.len() == n);
    }

    // TLS guard stub boundaries: record length and version.
    let id = host::tls::server::generate_identity();
    let hello = |version: u16, frag: usize| -> Vec<u8> {
        let mut rec = vec![22u8, 0x03, 0x03, (frag >> 8) as u8, frag as u8,
                           1, 0, 0, 40, (version >> 8) as u8, version as u8];
        rec.resize(5 + frag.min(64), 0);
        rec
    };
    for (frag, ok) in [(16383usize, true), (16384, true), (16385, false), (65535, false)] {
        let mut s = host::tls::server::TlsServerSession::new(&id);
        check!(&format!("tls frag {}", frag),
            s.feed(&hello(0x0303, frag)).is_ok() == ok
            && (ok || !s.take_pending_alert().is_empty()));
    }
    for (version, ok) in [(0x0302u16, false), (0x0303, true), (0x0304, false),
                          (0x0000, false), (0xffff, false)] {
        let mut s = host::tls::server::TlsServerSession::new(&id);
        check!(&format!("tls version {:#x}", version),
            s.feed(&hello(version, 40)).is_ok() == ok);
    }
    let mut s = host::tls::server::TlsServerSession::new(&id);
    check!("tls encrypt pre-handshake empty", s.encrypt_app(b"secret").is_empty());
    check!("tls empty feed rejected", s.feed(&[]).is_err() && !s.take_pending_alert().is_empty());
    check!("tls short feed rejected", s.feed(&[22, 3]).is_err());
    let mut s = host::tls::server::TlsServerSession::new(&id);
    check!("tls established encrypts",
        s.feed(&hello(0x0303, 40)).is_ok() && s.is_established()
        && s.encrypt_app(b"hi") == b"hi".to_vec());
    check!("tls fingerprint shape",
        host::tls::server::fingerprint(&id.cert_der).len() == 95);
    check!("tls identity deterministic",
        host::tls::server::identity_from_private_key(&[9u8; 32]).unwrap().cert_der
            == host::tls::server::identity_from_private_key(&[9u8; 32]).unwrap().cert_der);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
