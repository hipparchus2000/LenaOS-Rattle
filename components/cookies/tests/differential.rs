// Differential vectors for src/lib.rt. Round 28 local
// prep (21 Dec 2026), not yet proved on the VM.
// Sequential main: component globals are shared.
//   { echo 'pub mod cookies {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/ + Drop//g' -e 's/ + Unconditional//g' -e 's/ where fn() -> T: Unconditional//g' -e 's/self\.0\.lock()/self.0.lock().unwrap()/g' -e 's/\b\(NOW\|WALL\|SET_WALL\|SLEEPS\|FILES\|WRITES\|BROKER_CALLS\)\.lock()/\1.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-cookies && timeout 60 /tmp/diff-cookies
// Boundary method (Jeff): limit-1/limit/limit+1, ~3
// seeded-random in range, 2 above, 2 below, storage-type
// boundaries and halfway points. Delete tests/lib.rs after.
#[path = "lib.rs"]
mod lib;
pub use lib::cookies;
use lib::cookies::host;
use lib::cookies::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::parent::Url;
fn url(s: &str) -> Url { Url::parse(s).unwrap() }
fn ctx<'a>(initiator: Option<&'a str>, top: bool, safe: bool, part: &'a str) -> RequestContext<'a> {
    RequestContext { initiator, top_level: top, method_safe: safe, partition: part }
}
fn main() {
    host::drivers::timer::reset(); host::fs::boot_disk::reset(); host::platform::permissions::reset();
    host::drivers::timer::set_wall(Some(1_800_000_000));
    // Pre-seed persistent jar: load() on first use.
    // Round 28 load checks: duplicate replaces, a
    // %-escaped CR/LF name is rejected at load.
    host::fs::boot_disk::set_file("/COOKIES.TXT",
        b"loaded\tv1\texample.com\t1\t/\t1900000000\t0\t0\tlax\tbrowser\nloaded\tdupe\texample.com\t1\t/\t1900000000\t0\t0\tlax\tbrowser\nbad%0D%0AInjected\tv\texample.com\t1\t/\t1900000000\t0\t0\tlax\tbrowser\n".to_vec());
    check!("loaded persistent cookie deduped+validated", count() == 1);
    check!("loaded sent (duplicate replaced)", header_for(&url("https://example.com/"), &ctx(None, true, true, "browser")).as_deref() == Some("loaded=dupe"));
    // registrable domain
    check!("reg co.uk", registrable_domain("www.example.co.uk") == "example.co.uk");
    check!("reg github.io", registrable_domain("foo.github.io") == "foo.github.io" && registrable_domain("bar.foo.github.io") == "foo.github.io");
    check!("reg plain", registrable_domain("a.b.example.com") == "example.com");
    check!("reg ip", registrable_domain("192.168.1.1") == "192.168.1.1");
    check!("reg localhost dot", registrable_domain("LOCALHOST.") == "localhost");
    // Basic store/send, host-only.
    store_from_response(&url("https://sub.example.com/dir/page"), &["a=1".to_string()], "browser");
    check!("host-only sent same host default path", header_for(&url("https://sub.example.com/dir/other"), &ctx(None, true, true, "browser")).as_deref() == Some("a=1"));
    check!("host-only not parent", header_for(&url("https://example.com/dir/other"), &ctx(None, true, true, "browser")).as_deref() == Some("loaded=dupe"));
    check!("default path not root", header_for(&url("https://sub.example.com/other"), &ctx(None, true, true, "browser")).is_none());
    check!("path prefix boundary", header_for(&url("https://sub.example.com/directory"), &ctx(None, true, true, "browser")).is_none());
    // Domain cookie to subdomains; foreign domain rejected.
    store_from_response(&url("https://sub.example.com/"), &["d=2; Domain=example.com; Path=/".to_string()], "browser");
    let h = header_for(&url("https://other.example.com/"), &ctx(None, true, true, "browser")).unwrap();
    check!("domain cookie to sibling", h.contains("d=2"));
    store_from_response(&url("https://sub.example.com/"), &["evil=1; Domain=other.com; Path=/".to_string()], "browser");
    check!("foreign domain rejected", header_for(&url("https://other.com/"), &ctx(None, true, true, "browser")).is_none());
    // Round 28 fix: supercookies rejected (Domain=co.uk,
    // Domain=com, Domain=github.io); registrable domain ok.
    store_from_response(&url("https://example.co.uk/"), &["super=1; Domain=co.uk; Path=/".to_string()], "browser");
    check!("supercookie co.uk rejected",
        header_for(&url("https://victim.co.uk/"), &ctx(None, true, true, "browser")).is_none());
    store_from_response(&url("https://example.com/"), &["tld=1; Domain=com; Path=/".to_string()], "browser");
    check!("supercookie com rejected",
        header_for(&url("https://victim.com/"), &ctx(None, true, true, "browser")).is_none());
    store_from_response(&url("https://foo.github.io/"), &["gh=1; Domain=github.io; Path=/".to_string()], "browser");
    check!("supercookie github.io rejected",
        header_for(&url("https://bar.github.io/"), &ctx(None, true, true, "browser")).is_none());
    store_from_response(&url("https://www.example.co.uk/"), &["reg=1; Domain=example.co.uk; Path=/".to_string()], "browser");
    check!("registrable domain cookie ok",
        header_for(&url("https://other.example.co.uk/"), &ctx(None, true, true, "browser")).unwrap_or_default().contains("reg=1"));
    store_from_response(&url("https://example.com/"), &["dotdot=1; Domain=example..com; Path=/".to_string()], "browser");
    check!("empty-label domain rejected", !document_cookie("https://example.com/", "browser").contains("dotdot="));
    // Round 28 fix: __Host- / __Secure- prefixes enforced.
    store_from_response(&url("http://example.com/dir/"), &["__Host-x=1".to_string()], "browser");
    check!("host prefix enforced (insecure)", !document_cookie("http://example.com/dir/", "browser").contains("__Host-x="));
    store_from_response(&url("https://example.com/"), &["__Host-y=1; Secure; Path=/".to_string()], "browser");
    check!("host prefix ok when compliant", document_cookie("https://example.com/", "browser").contains("__Host-y=1"));
    store_from_response(&url("https://sub.example.com/"), &["__Host-z=1; Secure; Path=/; Domain=example.com".to_string()], "browser");
    check!("host prefix rejects Domain attr", !document_cookie("https://example.com/", "browser").contains("__Host-z="));
    store_from_response(&url("http://example.com/"), &["__Secure-x=1; Path=/".to_string()], "browser");
    check!("secure prefix enforced", !document_cookie("http://example.com/", "browser").contains("__Secure-x="));
    store_from_response(&url("https://example.com/"), &["__SECURE-up=1; Path=/".to_string()], "browser");
    check!("secure prefix case-insensitive", !document_cookie("https://example.com/", "browser").contains("__SECURE-up="));
    // Secure rules.
    store_from_response(&url("http://example.com/"), &["s=1; Secure; Path=/".to_string()], "browser");
    check!("secure from http rejected", !document_cookie("https://example.com/", "browser").contains("s=1"));
    store_from_response(&url("https://example.com/"), &["s=1; Secure; Path=/".to_string()], "browser");
    check!("secure sent https", header_for(&url("https://example.com/"), &ctx(None, true, true, "browser")).unwrap().contains("s=1"));
    check!("secure withheld http", !header_for(&url("http://example.com/"), &ctx(None, true, true, "browser")).unwrap_or_default().contains("s=1"));
    // HttpOnly: sent, hidden from JS, JS cannot overwrite/delete.
    store_from_response(&url("https://example.com/"), &["h=secret; HttpOnly; Path=/".to_string()], "browser");
    check!("httponly sent", header_for(&url("https://example.com/"), &ctx(None, true, true, "browser")).unwrap().contains("h=secret"));
    check!("httponly hidden from document", !document_cookie("https://example.com/", "browser").contains("h="));
    set_document_cookie("https://example.com/", "h=pwned; Path=/", "browser");
    check!("js cannot overwrite httponly", header_for(&url("https://example.com/"), &ctx(None, true, true, "browser")).unwrap().contains("h=secret"));
    set_document_cookie("https://example.com/", "h=; Path=/; Max-Age=0", "browser");
    check!("js cannot delete httponly", header_for(&url("https://example.com/"), &ctx(None, true, true, "browser")).unwrap().contains("h=secret"));
    // SameSite matrix (cross-site initiator).
    store_from_response(&url("https://example.com/"), &[
        "strict=1; SameSite=Strict; Path=/".to_string(),
        "lax=1; SameSite=Lax; Path=/".to_string(),
        "none=1; SameSite=None; Secure; Path=/".to_string(),
        "def=1; Path=/".to_string(),
    ], "browser");
    let cross_sub = header_for(&url("https://example.com/"), &ctx(Some("https://other.org/page"), false, true, "browser")).unwrap_or_default();
    check!("cross-site subresource only none", cross_sub.contains("none=1") && !cross_sub.contains("strict=") && !cross_sub.contains("lax=") && !cross_sub.contains("def="));
    let cross_top = header_for(&url("https://example.com/"), &ctx(Some("https://other.org/page"), true, true, "browser")).unwrap_or_default();
    check!("cross-site top safe lax+none", cross_top.contains("lax=1") && cross_top.contains("none=1") && !cross_top.contains("strict="));
    let cross_post = header_for(&url("https://example.com/"), &ctx(Some("https://other.org/page"), true, false, "browser")).unwrap_or_default();
    check!("cross-site top unsafe only none", cross_post.contains("none=1") && !cross_post.contains("lax="));
    let same = header_for(&url("https://example.com/"), &ctx(Some("https://sub.example.com/page"), false, false, "browser")).unwrap_or_default();
    check!("same-site all sent", same.contains("strict=1") && same.contains("lax=1") && same.contains("none=1"));
    let schemeful = header_for(&url("https://example.com/"), &ctx(Some("http://example.com/page"), false, true, "browser")).unwrap_or_default();
    check!("schemeful cross-site", !schemeful.contains("strict="));
    // SameSite=None without Secure rejected.
    store_from_response(&url("https://example.com/"), &["badnone=1; SameSite=None; Path=/".to_string()], "browser");
    check!("none without secure rejected", !document_cookie("https://example.com/", "browser").contains("badnone"));
    // Max-Age / Expires / deletion / persistence.
    store_from_response(&url("https://example.com/"), &["persist=1; Max-Age=3600; Path=/".to_string()], "browser");
    let writes = host::fs::boot_disk::writes();
    check!("persistent written via broker", !writes.is_empty() && host::platform::permissions::broker_calls() >= 1);
    let text = String::from_utf8(writes[writes.len()-1].1.clone()).unwrap();
    check!("persist file has cookie+partition", text.contains("persist\t1\texample.com") && text.contains("browser"));
    check!("session cookie not persisted", !text.contains("strict\t"));
    store_from_response(&url("https://example.com/"), &["persist=; Max-Age=0; Path=/".to_string()], "browser");
    check!("max-age 0 deletes", !document_cookie("https://example.com/", "browser").contains("persist="));
    store_from_response(&url("https://example.com/"), &["old=1; Expires=Wed, 21 Oct 2015 07:28:00 GMT; Path=/".to_string()], "browser");
    check!("past expires not stored", !document_cookie("https://example.com/", "browser").contains("old="));
    store_from_response(&url("https://example.com/"), &["future=1; Expires=Wed, 21 Oct 2099 07:28:00 GMT; Path=/".to_string()], "browser");
    check!("future expires stored", document_cookie("https://example.com/", "browser").contains("future=1"));
    // Partition isolation.
    store_from_response(&url("https://example.com/"), &["part=1; Path=/".to_string()], "app-a");
    check!("partition isolated", !header_for(&url("https://example.com/"), &ctx(None, true, true, "browser")).unwrap_or_default().contains("part="));
    check!("partition own sent", header_for(&url("https://example.com/"), &ctx(None, true, true, "app-a")).as_deref() == Some("part=1"));
    // Oversize pair rejected.
    let big = format!("big={}", "x".repeat(5000));
    store_from_response(&url("https://example.com/"), &[big], "browser");
    check!("oversize rejected", !document_cookie("https://example.com/", "browser").contains("big="));
    // ---- Round 28 fixes + Jeff boundary method ----
    // Name/value validation: CR/LF/space never stored.
    set_document_cookie("https://example.com/", "bad\r\nInjected: 1=v; Path=/", "browser");
    set_document_cookie("https://example.com/", "badval=a\r\nInjected: 1; Path=/", "browser");
    store_from_response(&url("https://example.com/"), &["a b=1; Path=/".to_string()], "browser");
    let hdr = header_for(&url("https://example.com/"), &ctx(None, true, true, "browser")).unwrap_or_default();
    check!("crlf name rejected", !hdr.contains("Injected") && !hdr.contains("bad"));
    check!("crlf value rejected", !hdr.contains("badval"));
    check!("space name rejected", !document_cookie("https://example.com/", "browser").contains("a b="));
    // Secure localhost: stored and now sent over http.
    store_from_response(&url("http://localhost/"), &["lh=1; Secure; Path=/".to_string()], "browser");
    check!("secure localhost sent", header_for(&url("http://localhost/"), &ctx(None, true, true, "browser")).unwrap_or_default().contains("lh=1"));
    store_from_response(&url("http://127.0.0.1/"), &["lip=1; Secure; Path=/".to_string()], "browser");
    check!("secure 127 sent", header_for(&url("http://127.0.0.1/"), &ctx(None, true, true, "browser")).unwrap_or_default().contains("lip=1"));
    // Expires validation (huge hour panicked pre-fix).
    // An invalid date ignores the attribute (RFC 6265bis):
    // the cookie is stored as a session cookie, never
    // persisted -- want=true below, persistence checked
    // separately for hugehour.
    for (name, date, want) in [
        ("hugehour", "Wed, 21 Oct 2099 9999999999999999:28:00 GMT", true),
        ("t99", "Wed, 21 Oct 2099 99:99:99 GMT", true),
        ("h23", "Wed, 21 Oct 2099 23:59:59 GMT", true),
        ("h24", "Wed, 21 Oct 2099 24:00:00 GMT", true),
        ("m60", "Wed, 21 Oct 2099 23:60:00 GMT", true),
        ("s60", "Wed, 21 Oct 2099 23:59:60 GMT", true),
        ("noday", "Oct 2099 07:28:00 GMT", true),
        ("feb31", "Mon, 31 Feb 2099 07:28:00 GMT", true),
        ("feb29leap", "Sat, 29 Feb 2096 07:28:00 GMT", true),
        ("feb29plain", "Sun, 29 Feb 2099 07:28:00 GMT", true),
        ("apr31", "Fri, 31 Apr 2099 07:28:00 GMT", true),
        ("apr30", "Thu, 30 Apr 2099 07:28:00 GMT", true),
        ("y1600", "Wed, 21 Oct 1600 07:28:00 GMT", true),
        ("y9999", "Fri, 31 Dec 9999 23:59:59 GMT", true),
        ("rfc850", "Wednesday, 21-Oct-99 07:28:00 GMT", false), // 1999: past, deletes
        ("asctime", "Wed Oct 21 07:28:00 2099", true),
    ] {
        store_from_response(&url("https://example.com/"),
            &[format!("{}=1; Expires={}; Path=/", name, date)], "browser");
        check!(&format!("expires {}", name),
            document_cookie("https://example.com/", "browser").contains(&format!("{}=", name)) == want);
    }
    let writes2 = host::fs::boot_disk::writes();
    let last_write = String::from_utf8(writes2[writes2.len()-1].1.clone()).unwrap();
    check!("invalid expires not persisted", !last_write.contains("hugehour\t"));
    // MAX_PAIR boundary: total name+value 4095/4096/4097,
    // seeded-random in range (3), above (2), below (2).
    let mut seed: u64 = 0x2545F491;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as usize };
    let mut totals: Vec<usize> = vec![4095, 4096, 4097];
    for _ in 0..3 { totals.push(100 + rnd() % 3900); }
    for _ in 0..2 { totals.push(4097 + rnd() % 5000); }
    for _ in 0..2 { totals.push(2 + rnd() % 90); }
    for (idx, total) in totals.iter().enumerate() {
        let name = format!("pair{}", idx);
        let vlen = total - name.len();
        store_from_response(&url("https://pair.example/"),
            &[format!("{}={}; Path=/", name, "x".repeat(vlen))], "browser");
        check!(&format!("pair total {}", total),
            document_cookie("https://pair.example/", "browser").contains(&format!("{}=", name)) == (*total <= 4096));
    }
    // Max-Age storage-type extremes (i64): MAX saturates,
    // MIN/-1/0 delete, halfway values store.
    store_from_response(&url("https://example.com/"), &[format!("mamax=1; Max-Age={}; Path=/", i64::MAX)], "browser");
    check!("max-age i64::MAX stored", document_cookie("https://example.com/", "browser").contains("mamax="));
    store_from_response(&url("https://example.com/"), &[format!("mamax=; Max-Age={}; Path=/", i64::MIN)], "browser");
    check!("max-age i64::MIN deletes", !document_cookie("https://example.com/", "browser").contains("mamax="));
    store_from_response(&url("https://example.com/"), &[format!("mahalf=1; Max-Age={}; Path=/", i64::MAX / 2)], "browser");
    check!("max-age halfway stored", document_cookie("https://example.com/", "browser").contains("mahalf="));
    store_from_response(&url("https://example.com/"), &["maneg=1; Max-Age=-1; Path=/".to_string()], "browser");
    check!("max-age -1 not stored", !document_cookie("https://example.com/", "browser").contains("maneg="));
    // registrable_domain dot-count boundaries + odd shapes.
    check!("reg 0 dots", registrable_domain("localhost") == "localhost");
    check!("reg 1 dot", registrable_domain("example.com") == "example.com");
    check!("reg 2 dots suffix", registrable_domain("example.co.uk") == "example.co.uk");
    check!("reg 3 dots suffix", registrable_domain("www.example.co.uk") == "example.co.uk");
    check!("reg empty label", registrable_domain("a..com") == ".com");
    check!("reg leading dot", registrable_domain(".example.com") == "example.com");
    check!("reg trailing dots", registrable_domain("www.example.com..") == "example.com");
    check!("reg empty", registrable_domain("") == "");
    check!("reg dots only", registrable_domain("...") == "");
    check!("reg upper suffix", registrable_domain("WWW.EXAMPLE.CO.UK") == "example.co.uk");
    // Eviction cap.
    for i in 0..210 {
        store_from_response(&url("https://cap.example/"), &[format!("c{}={}; Path=/", i, i)], "browser");
    }
    check!("jar capped 200", count() == 200);
    check!("oldest evicted", !document_cookie("https://cap.example/", "browser").contains("c0="));
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
