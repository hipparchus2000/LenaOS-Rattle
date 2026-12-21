// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// adapted strip (round 22): also drop #[unconfined],
// ', Drop)'/' + Drop'/' + Unconditional', and unwrap
// std Mutex lock() where the host stub uses it directly.
// Sequential main: global store URL + host disk shared.
//   { echo 'pub mod appstore {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-appstore && timeout 60 /tmp/diff-appstore
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::appstore;
use lib::appstore::host;
use lib::appstore::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{:02x}", x)).collect() }
fn main() {
    host::fs::boot_disk::reset();
    host::permissions::reset();
    host::crypto::ecdsa::reset();
    check!("default url", store_url() == DEFAULT_STORE_URL);
    set_store_url("  https://example.invalid/store  ");
    check!("url trimmed", store_url() == "https://example.invalid/store");
    check!("save_settings called", host::save_settings_calls() >= 1);
    handle_command("url");
    handle_command("url file:///STORE/STORE.HTM");
    check!("url via command", store_url() == DEFAULT_STORE_URL);

    // Unsigned catalog install flow.
    let app = b"<html>quiz</html>";
    let digest = hex(&host::crypto::sha256::hash(app));
    let catalog = format!("quiz|QUIZ.HTM|1.0|{}|storage|Quiz App\nbad id!|X.HTM|1|{}|storage|Bad\nshort|Y.HTM|1|abcd|storage|Short\n", digest, digest);
    host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog.as_bytes());
    host::fs::boot_disk::put("/STORE/QUIZ.HTM", app);
    handle_command("list");
    handle_command("verify");
    check!("unknown app refused", install("nope").is_err());
    check!("bad-entry app not in catalog", install("short").is_err());
    let msg = install("quiz").expect("install");
    check!("install msg", msg.contains("installed Quiz App v1.0"));
    check!("app copied", host::fs::boot_disk::read_file("/APPS/ADDED/QUIZ.HTM").as_deref() == Some(&app[..]));
    let reg = String::from_utf8(host::fs::boot_disk::read_file("/APPS/ADDED/REG.TXT").unwrap()).unwrap();
    check!("registry line", reg == format!("quiz|1.0|{}|storage.private\n", digest));
    handle_command("installed");
    check!("reinstall same perms ok", install("quiz").is_ok());

    // Hash mismatch refused.
    host::fs::boot_disk::put("/STORE/QUIZ.HTM", b"tampered");
    let e = install("quiz").unwrap_err();
    check!("hash mismatch refused", e.contains("hash mismatch"));
    host::fs::boot_disk::put("/STORE/QUIZ.HTM", app);

    // Update adding dangerous permission needs approval.
    let catalog2 = format!("quiz|QUIZ.HTM|2.0|{}|camera|Quiz App\n", digest);
    host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog2.as_bytes());
    let e = install("quiz").unwrap_err();
    check!("dangerous update gated", e.contains("update adds permission"));
    check!("dangerous update approved", install_approved("quiz", true).is_ok());
    let reg = String::from_utf8(host::fs::boot_disk::read_file("/APPS/ADDED/REG.TXT").unwrap()).unwrap();
    check!("registry updated perms", reg.contains("camera,storage.private"));

    // Signed catalog: key provisioned, signature missing/invalid/valid.
    let key_hex = "ab".repeat(64);
    let sig_hex = "cd".repeat(64);
    host::fs::boot_disk::put("/STOREKEY.TXT", key_hex.as_bytes());
    check!("missing sig refused", install("quiz").unwrap_err().contains("signature required"));
    host::fs::boot_disk::put("/STORE/CATALOG.SIG", sig_hex.as_bytes());
    host::crypto::ecdsa::set_verdict(false);
    check!("invalid sig refused", install("quiz").unwrap_err().contains("signature INVALID"));
    host::crypto::ecdsa::set_verdict(true);
    check!("valid sig installs", install("quiz").is_ok());
    // Digest passed to ECDSA is SHA-256(domain || catalog).
    let calls = host::crypto::ecdsa::calls();
    let mut expect_input = b"LenaOS store catalog v1\0".to_vec();
    expect_input.extend_from_slice(catalog2.as_bytes());
    check!("ecdsa digest domain-separated", calls.last().map(|c| c.1.clone()) == Some(host::crypto::sha256::hash(&expect_input).to_vec()));
    check!("verify sig bad key len", !verify_catalog_signature(b"x", "abcd", &sig_hex));
    check!("verify sig bad hex", !verify_catalog_signature(b"x", &"zz".repeat(64), &sig_hex));
    check!("verify sig whitespace tolerated", verify_catalog_signature(b"x", &format!("{} {}", &key_hex[..64], &key_hex[64..]), &sig_hex));

    // Anti-rollback.
    let catalog3 = format!("#version=5\nquiz|QUIZ.HTM|3.0|{}|camera|Quiz App\n", digest);
    host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog3.as_bytes());
    check!("signed v5 installs", install("quiz").is_ok());
    check!("storever recorded", host::fs::boot_disk::read_file("/STOREVER.TXT").as_deref() == Some(&b"5\n"[..]));
    let catalog4 = format!("#version=3\nquiz|QUIZ.HTM|3.0|{}|camera|Quiz App\n", digest);
    host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog4.as_bytes());
    check!("rollback refused", install("quiz").unwrap_err().contains("rollback refused"));
    // Finding: unparsable version -> None, anti-rollback skipped.
    let catalog5 = format!("#version=banana\nquiz|QUIZ.HTM|3.0|{}|camera|Quiz App\n", digest);
    host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog5.as_bytes());
    check!("unparsable version skips rollback (finding)", install("quiz").is_ok());

    // Removal revokes grants + clears data, ungated by signature.
    host::crypto::ecdsa::set_verdict(false);
    host::permissions::set_known_apps(&["quiz"]);
    check!("remove works despite bad sig", remove("quiz").is_ok());
    check!("revoke recorded", host::permissions::revoked() == vec!["quiz".to_string()]);
    check!("clear recorded", host::permissions::cleared() == vec!["quiz".to_string()]);
    check!("app file gone", !host::fs::boot_disk::is_file("/APPS/ADDED/QUIZ.HTM"));
    check!("remove again errors", remove("quiz").unwrap_err().contains("was not installed"));
    check!("remove unknown errors", remove("nope").is_err());
    handle_command("bogus");
    handle_command("");
    // ---- round 20 boundaries (limit-1/limit/limit+1) ----
    host::fs::boot_disk::reset();
    host::permissions::reset();
    host::crypto::ecdsa::reset();
    // id length 31/32 ok, 33 refused; sha len 63/64/65
    let app = b"<html>b</html>";
    let digest = hex(&host::crypto::sha256::hash(app));
    for (idlen, ok) in [(31usize, true), (32, true), (33, false)] {
        let id = "a".repeat(idlen);
        let catalog = format!("{}|B.HTM|1|{}|storage|B\n", id, digest);
        host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog.as_bytes());
        host::fs::boot_disk::put("/STORE/B.HTM", app);
        check!("r20 id length boundary", install(&id).is_ok() == ok);
    }
    for shalen in [63usize, 65] {
        let catalog = format!("b|B.HTM|1|{}|storage|B\n", "a".repeat(shalen));
        host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog.as_bytes());
        check!("r20 sha length boundary", install("b").is_err());
    }
    // catalog cap 255/256/257 entries: entry 256 (257th) dropped
    let mut catalog = String::new();
    for i in 0..257 {
        catalog.push_str(&format!("app{:03}|B.HTM|1|{}|storage|B{}\n", i, digest, i));
    }
    host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog.as_bytes());
    host::fs::boot_disk::put("/STORE/B.HTM", app);
    check!("r20 catalog cap 256th ok 257th dropped",
        install("app255").is_ok() && install("app256").is_err());
    // key/sig hex length 126/128/130 chars (63/64/65 bytes)
    host::crypto::ecdsa::set_verdict(true);
    for (n, ok) in [(126usize, false), (128, true), (130, false)] {
        check!("r20 key hex length boundary",
            verify_catalog_signature(b"x", &"ab".repeat(n / 2), &"cd".repeat(64)) == ok);
        check!("r20 sig hex length boundary",
            verify_catalog_signature(b"x", &"ab".repeat(64), &"cd".repeat(n / 2)) == ok);
    }
    check!("r20 odd hex refused",
        !verify_catalog_signature(b"x", &"a".repeat(127), &"cd".repeat(64)));
    // empty store url falls back to default
    set_store_url("   ");
    check!("r20 empty url default", store_url() == DEFAULT_STORE_URL);
    
    // r22 seeded/boundary: id length cap 32 (31/32/33),
    // seeded catalog ids in range, key/sig hex either
    // side of 128 chars.
    {
        let mut seed = 0x27D4EB2Fu32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        host::fs::boot_disk::reset();
        host::permissions::reset();
        host::crypto::ecdsa::reset();
        let app = b"<html>r22</html>";
        let digest = hex(&host::crypto::sha256::hash(app));
        host::fs::boot_disk::put("/STORE/R22.HTM", app);
        for len in [31usize, 32, 33] {
            let id = "a".repeat(len);
            let catalog = format!("{}|R22.HTM|1|{}|storage|R22\n", id, digest);
            host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog.as_bytes());
            check!("r22 id length boundary", install(&id).is_ok() == (len <= 32));
        }
        for _ in 0..3 {
            let len = 1 + (rnd() % 32) as usize;
            let id = "b".repeat(len);
            let catalog = format!("{}|R22.HTM|1|{}|storage|R22\n", id, digest);
            host::fs::boot_disk::put("/STORE/CATALOG.TXT", catalog.as_bytes());
            check!("r22 seeded id in range", install(&id).is_ok());
        }
        host::crypto::ecdsa::set_verdict(true);
        for n in [124usize, 126, 130, 132] {
            check!("r22 hex length either side",
                !verify_catalog_signature(b"x", &"ab".repeat(n / 2), &"cd".repeat(64)));
        }
    }


    // r23 boundary: host SHA-256/SHA-1 known
    // answers at block/padding boundaries
    // (55/56/57, 63/64/65, 119/120, 127/128/129
    // bytes of 'a'; vectors from hashlib), plus
    // seeded lengths checked for determinism.
    {
        for (n, want256, want1) in [
            (0usize, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
            (55, "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318", "c1c8bbdc22796e28c0e15163d20899b65621d65a"),
            (56, "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a", "c2db330f6083854c99d4b5bfb6e8f29f201be699"),
            (57, "f13b2d724659eb3bf47f2dd6af1accc87b81f09f59f2b75e5c0bed6589dfe8c6", "f08f24908d682555111be7ff6f004e78283d989a"),
            (64, "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb", "0098ba824b5c16427bd7a1122a5a442a25ec644d"),
            (65, "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0", "11655326c708d70319be2610e8a57d9a5b959d3b"),
            (119, "31eba51c313a5c08226adf18d4a359cfdfd8d2e816b13f4af952f7ea6584dcfb", "ee971065aaa017e0632a8ca6c77bb3bf8b1dfc56"),
            (120, "2f3d335432c70b580af0e8e1b3674a7c020d683aa5f73aaaedfdc55af904c21c", "f34c1488385346a55709ba056ddd08280dd4c6d6"),
            (128, "6836cf13bac400e9105071cd6af47084dfacad4e5e302c94bfed24e013afb73e", "ad5b3fdbcb526778c2839d2f151ea753995e26a0"),
        ] {
            let data = vec![b'a'; n];
            check!("r23 sha boundary known answer",
                hex(&host::crypto::sha256::hash(&data)) == want256
                && hex(&host::crypto::sha1::hash(&data)) == want1);
        }
        let mut seed = 0x165667B1u32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        for _ in 0..3 {
            let n = (rnd() % 300) as usize;
            let data: Vec<u8> = (0..n).map(|_| rnd() as u8).collect();
            let mut h = host::crypto::sha256::Sha256::new();
            h.update(&data);
            check!("r23 seeded sha256 deterministic",
                h.finalize() == host::crypto::sha256::hash(&data));
        }
    }

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
