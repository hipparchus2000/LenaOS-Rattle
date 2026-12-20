// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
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
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
