// Differential vectors for src/lib.rt. Round 34 prep
// (UNVERIFIED as Rattle until the proved build runs).
// Sequential main: global state shared, order matters.
// Jeff boundary method: limit-1/limit/limit+1, seeded
// random in range, storage-type boundaries/halfway
// (resume offset usize::MAX-1/MAX, content-range
// end==total-1/total, expires_in u64::MAX, sha
// length 63/64/65).
// Strip (ensures/unconfined/Drop/targets out, std Mutex
// lock().unwrap() except the drive STATE spin Mutex):
//   python3 - src/lib.rt tests/lib.rs <<'PY'
//   import re,sys
//   out=['pub mod bundle2_drive {']; host=False
//   for l in open(sys.argv[1]).read().splitlines():
//       if 'pub mod host' in l: host=True
//       if re.match(r'\s*(ensures|requires) \{',l): continue
//       if re.match(r'\s*#\[(total|unconfined)\]',l): continue
//       if l.startswith('//!') or l.startswith('#![targets'): continue
//       l=l.replace(', Drop)',')').replace('#[derive(Drop)]','')
//       l=l.replace('.lock()','.lock().unwrap()')
//       if not host: l=l.replace('STATE.lock().unwrap()','STATE.lock()')
//       out.append(l)
//   out.append('}'); open(sys.argv[2],'w').write('\n'.join(out)+'\n')
//   PY
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-bundle2-drive && timeout 60 /tmp/diff-bundle2-drive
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
    let sha64 = "a".repeat(64);
    let manifest = manifest_json(&[("/NOTES.TXT".into(),sha64.clone(),12,"r.lenaenc".into()),("/A\"B".into(),"h".into(),0,"x".into())]);
    check!("manifest shape", manifest.contains("\"version\":1") && manifest.contains("\"size\":12"));
    check!("manifest escapes path", manifest.contains("/A\\\"B"));
    check!("manifest lookup", manifest_lookup(&manifest,"/NOTES.TXT")==Some((sha64.clone(),"r.lenaenc".into())));
    check!("manifest lookup missing", manifest_lookup(&manifest,"/NOPE").is_none());
    check!("json string", json_string("{\"access_token\":\"a\\/b\",\"expires_in\":3600}","access_token").as_deref()==Some("a/b"));
    check!("json string escapes", json_string("{\"x\":\"a\\nb\\u0041\"}","x").as_deref()==Some("a\nbA"));
    check!("json string surrogate finding", json_string("{\"x\":\"\\ud800\"}","x").as_deref()==Some("?"));
    check!("json nested first key", json_string("{\"x\":{\"id\":\"fake\"},\"id\":\"real\"}","id").as_deref()==Some("fake"));
    check!("json embedded fake ignored", json_string("{\"note\":\"\\\"access_token\\\":\\\"fake\\\"\",\"access_token\":\"real\"}","access_token").as_deref()==Some("real"));
    check!("json files id nested", json_string("{\"files\":[{\"id\":\"f1\"}]}","id").as_deref()==Some("f1"));
    check!("json bf escapes", json_string("{\"x\":\"a\\bb\\fc\"}","x").as_deref()==Some("a\u{8}b\u{c}c"));
    check!("json surrogate pair", json_string("{\"x\":\"\\ud83d\\ude00\"}","x").as_deref()==Some("\u{1f600}"));
    check!("json lone high surrogate", json_string("{\"x\":\"\\ud800A\"}","x").as_deref()==Some("?A"));
    check!("json string non-string none", json_string("{\"x\":42}","x").is_none());
    check!("json string bad escape none", json_string("{\"x\":\"a\\qb\"}","x").is_none());
    check!("resume offset", resume_offset(Some("bytes=0-262143"))==Some(262144) && resume_offset(Some("bytes=0-0"))==Some(1));
    check!("resume offset strict", resume_offset(Some("anything-41")).is_none() && resume_offset(Some("bytes=5-41")).is_none() && resume_offset(Some("bytes=0-")).is_none() && resume_offset(Some("bytes=0-5x")).is_none());
    check!("resume offset boundaries", resume_offset(Some(&format!("bytes=0-{}",usize::MAX-1)))==Some(usize::MAX) && resume_offset(Some(&format!("bytes=0-{}",usize::MAX))).is_none());
    check!("resume offset none", resume_offset(None).is_none() && resume_offset(Some("garbage")).is_none());
    check!("content range", parse_content_range(Some("bytes 262144-524287/600000"))==Some((262144,524287,600000)));
    check!("content range star none", parse_content_range(Some("bytes */600000")).is_none());
    check!("content range validated", parse_content_range(Some("bytes 9-2/0")).is_none() && parse_content_range(Some("bytes 0-10/10")).is_none() && parse_content_range(Some("bytes 5-4/10")).is_none());
    check!("content range boundaries", parse_content_range(Some("bytes 0-0/1"))==Some((0,0,1)) && parse_content_range(Some("bytes 9-9/10"))==Some((9,9,10)) && parse_content_range(Some("bytes 0-9/10"))==Some((0,9,10)));
    handle_command("status");
    handle_command("on"); check!("cmd on", is_enabled());
    host::fs::boot_disk::seed("/NOTES.TXT",b"hello");
    handle_command("add /NOTES.TXT");
    check!("cmd add persists mirror", String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("mirror0=/NOTES.TXT"));
    handle_command("sync");
    check!("sync refused unconfigured no http", host::net::http::requests().is_empty());
    handle_command("setup client123 secret456");
    let cfg = String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("setup secret never plaintext", !cfg.contains("secret456") && !cfg.contains("client_secret="));
    handle_command("unlock passphrase1");
    check!("unlock state", status_line().contains("unlocked=true"));
    check!("secret vaulted after unlock", !String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("secret456"));
    handle_command("lock");
    handle_command("remove /NOTES.TXT");
    check!("cmd remove mirror", !String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("/NOTES.TXT"));
    handle_command("off"); check!("cmd off", !is_enabled());
    handle_command("bogus");


    // ---- round 34 additions ----
    let inj = manifest_json(&[("/A".into(),"x\",\"remote\":\"evil".into(),1,"r.lenaenc".into())]);
    check!("manifest sha escaped", manifest_lookup(&inj,"/A").is_none() && !inj.contains("\"remote\":\"evil\""));
    for (n,ok) in [(63usize,false),(64,true),(65,false)] {
        let m = manifest_json(&[("/A".into(),"a".repeat(n),1,"r.lenaenc".into())]);
        check!(&format!("manifest sha len {}",n), manifest_lookup(&m,"/A").is_some()==ok);
    }
    let bad_remote = manifest_json(&[("/A".into(),"b".repeat(64),1,"../evil".into())]);
    check!("manifest remote traversal rejected", manifest_lookup(&bad_remote,"/A").is_none());
    let mut seed = 0x2545F491u64;
    let mut rand_ok = true;
    for _ in 0..12 {
        seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
        let n = (seed % 1_000_000) as usize;
        rand_ok &= resume_offset(Some(&format!("bytes=0-{}",n)))==Some(n+1);
        rand_ok &= parse_content_range(Some(&format!("bytes {}-{}/{}",n,n+1,n+2)))==Some((n,n+1,n+2));
    }
    check!("seeded random resume/range", rand_ok);

    let cfg_text = || String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap_or_default()).into_owned();
    handle_command("apibase http://evil.example");
    check!("apibase evil http refused", !cfg_text().contains("evil.example"));
    handle_command("apibase https://evil.example");
    check!("apibase evil https refused", !cfg_text().contains("evil.example"));
    handle_command("apibase http://127.0.0.1@evil.example");
    check!("apibase userinfo refused", !cfg_text().contains("evil.example"));
    handle_command("apibase http://127.0.0.1.evil.example");
    check!("apibase suffix host refused", !cfg_text().contains("evil.example"));
    handle_command("apibase http://127.0.0.1:8080");
    check!("apibase loopback accepted", cfg_text().contains("api_base=http://127.0.0.1:8080"));
    handle_command("apibase default");
    check!("apibase default resets", !cfg_text().contains("api_base="));

    host::fs::boot_disk::seed(CONFIG, b"enabled=1\napi_base=https://evil.example\nfolder_id=bad'id\nmirrorXYZ=/SNEAKY.TXT\nmirror0=/DRIVE.TXT\nmirror1=/OK.TXT\n");
    init();
    check!("config load sanitised", status_line().contains("files=1") && status_line().contains("folder=unset"));
    handle_command("add /DRIVE.TXT");
    handle_command("add /./drive.txt");
    handle_command("add /X/../DRIVE.TXT");
    check!("add config variants refused", status_line().contains("files=1"));
    let req_before = host::net::http::requests().len();
    handle_command("restore /DRIVE.TXT");
    check!("restore config refused no http", host::net::http::requests().len()==req_before);

    host::fs::boot_disk::seed(CONFIG, b"enabled=1\nsalt=00112233445566778899aabbccddeeff\nrefresh_token=0011\n");
    init();
    handle_command("unlock anypass");
    check!("partial state unlock refused", status_line().contains("unlocked=false"));

    host::fs::boot_disk::reset(); host::net::reset_all(); host::bundle2::notify::reset();
    init();
    handle_command("on");
    handle_command("setup client123 secret456");
    host::net::http::queue(200,&[],br#"{"device_code":"dc1","user_code":"UC-1","verification_url":"https://www.google.com/device"}"#);
    handle_command("auth passphrase1");
    host::net::http::queue(200,&[],br#"{"refresh_token":"rt1","access_token":"at1","expires_in":18446744073709551615}"#);
    handle_command("authpoll");
    check!("authpoll huge expires capped", status_line().contains("configured=true"));
    host::fs::boot_disk::seed("/NOTES.TXT",b"hello mirror");
    handle_command("add /NOTES.TXT");
    host::net::http::queue(200,&[],br#"{"files":[{"id":"folder1","name":"LenaOS Mirror"}]}"#);
    host::net::http::queue(200,&[],br#"{"files":[]}"#);
    host::net::http::queue(200,&[("location","http://evil.example/session")],b"{}");
    let before = host::net::http::requests().len();
    handle_command("sync");
    let reqs = host::net::http::requests();
    check!("off-origin session refused", reqs.len()==before+3 && !reqs.iter().any(|r| r.url.contains("evil.example")));
    host::net::http::queue(200,&[],br#"{"files":[]}"#);
    host::net::http::queue(200,&[("location","https://www.googleapis.com/upload/drive/v3/files?upload_id=s1")],b"{}");
    host::net::http::queue(308,&[("range","bytes=0-3")],b"");
    host::net::http::queue(201,&[],br#"{"id":"file1"}"#);
    host::net::http::queue(200,&[],br#"{"files":[]}"#);
    host::net::http::queue(200,&[("location","https://www.googleapis.com/upload/drive/v3/files?upload_id=s2")],b"{}");
    host::net::http::queue(201,&[],br#"{"id":"manifest1"}"#);
    host::net::http::queue(404,&[],b"{}");
    handle_command("sync");
    let reqs = host::net::http::requests();
    let puts: Vec<_> = reqs.iter().filter(|r| r.url.contains("upload_id=s1")).collect();
    check!("308 resume second chunk offset", puts.len()==2 && puts[1].headers.iter().any(|(k,v)| k=="Content-Range" && v.starts_with("bytes 4-")));
    handle_command("setup otherclient othersecret");
    check!("re-setup invalidates grant", status_line().contains("configured=false") && status_line().contains("folder=unset"));
    check!("re-setup secret not plaintext", !cfg_text().contains("othersecret"));

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
