// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_drive {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-drive && timeout 60 /tmp/diff-bundle2-drive
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_drive;
use lib::bundle2_drive::host;
use lib::bundle2_drive::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all(); host::bundle2::notify::reset();
    init();
    check!("default off", !default_enabled() && !is_enabled());
    check!("status off", status_line().contains("drive off") && status_line().contains("configured=false"));
    check!("settings off", settings_value()=="Off");
    check!("poll noop", { poll(); true });
    check!("set enabled persists", set_enabled(true) && is_enabled() && String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("enabled=1"));
    check!("settings on setup", settings_value()=="On (setup)");
    check!("toggle off", !toggle_enabled() && !is_enabled());
    let key = derive_key("correct horse",&[9u8;16]);
    let wrong = derive_key("wrong horse",&[9u8;16]);
    check!("derive deterministic differs", key==derive_key("correct horse",&[9u8;16]) && key!=wrong);
    let blob = encrypt_blob_with_nonce(&key,&[3u8;24],b"/NOTES.TXT",b"secret notes");
    check!("blob layout len", blob.len()==40+12 && &blob[..24]==&[3u8;24]);
    check!("roundtrip", decrypt_blob(&key,b"/NOTES.TXT",&blob).as_deref()==Some(b"secret notes".as_slice()));
    check!("no plaintext in blob", !blob.windows(6).any(|w|w==b"secret"));
    check!("wrong key none", decrypt_blob(&wrong,b"/NOTES.TXT",&blob).is_none());
    check!("wrong aad none", decrypt_blob(&key,b"/OTHER.TXT",&blob).is_none());
    let mut tampered = blob.clone(); tampered[45]^=1;
    check!("tamper none", decrypt_blob(&key,b"/NOTES.TXT",&tampered).is_none());
    check!("short blob none", decrypt_blob(&key,b"x",&blob[..39]).is_none());
    check!("empty plaintext roundtrip", decrypt_blob(&key,b"a",&encrypt_blob(&key,b"a",b"")).as_deref()==Some(b"".as_slice()));
    let manifest = manifest_json(&[("/NOTES.TXT".into(),"abc123".into(),12,"r.lenaenc".into()),("/A\"B".into(),"h".into(),0,"x".into())]);
    check!("manifest shape", manifest.contains("\"version\":1") && manifest.contains("\"size\":12"));
    check!("manifest escapes path", manifest.contains("/A\\\"B"));
    check!("manifest lookup", manifest_lookup(&manifest,"/NOTES.TXT")==Some(("abc123".into(),"r.lenaenc".into())));
    check!("manifest lookup missing", manifest_lookup(&manifest,"/NOPE").is_none());
    check!("json string", json_string("{\"access_token\":\"a\\/b\",\"expires_in\":3600}","access_token").as_deref()==Some("a/b"));
    check!("json string escapes", json_string("{\"x\":\"a\\nb\\u0041\"}","x").as_deref()==Some("a\nbA"));
    check!("json string surrogate finding", json_string("{\"x\":\"\\ud800\"}","x").as_deref()==Some("?"));
    check!("json string first occurrence finding", json_string("{\"x\":{\"id\":\"fake\"},\"id\":\"real\"}","id").as_deref()==Some("fake"));
    check!("json string non-string none", json_string("{\"x\":42}","x").is_none());
    check!("json string bad escape none", json_string("{\"x\":\"a\\qb\"}","x").is_none());
    check!("resume offset", resume_offset(Some("bytes=0-262143"))==Some(262144) && resume_offset(Some("bytes=0-0"))==Some(1));
    check!("resume offset lax finding", resume_offset(Some("anything-41"))==Some(42));
    check!("resume offset none", resume_offset(None).is_none() && resume_offset(Some("garbage")).is_none());
    check!("content range", parse_content_range(Some("bytes 262144-524287/600000"))==Some((262144,524287,600000)));
    check!("content range star none", parse_content_range(Some("bytes */600000")).is_none());
    check!("content range unvalidated finding", parse_content_range(Some("bytes 9-2/0"))==Some((9,2,0)));
    handle_command("status");
    handle_command("on"); check!("cmd on", is_enabled());
    host::fs::boot_disk::seed("/NOTES.TXT",b"hello");
    handle_command("add /NOTES.TXT");
    check!("cmd add persists mirror", String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("mirror0=/NOTES.TXT"));
    handle_command("sync");
    check!("sync refused unconfigured no http", host::net::http::requests().is_empty());
    handle_command("setup client123 secret456");
    let cfg = String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("setup plaintext secret finding", cfg.contains("client_secret=secret456"));
    handle_command("unlock passphrase1");
    check!("unlock state", status_line().contains("unlocked=true"));
    check!("secret vaulted after unlock", !String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("secret456"));
    handle_command("lock");
    handle_command("remove /NOTES.TXT");
    check!("cmd remove mirror", !String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("/NOTES.TXT"));
    handle_command("off"); check!("cmd off", !is_enabled());
    handle_command("bogus");

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
