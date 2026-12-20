// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod cookies {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-cookies && timeout 60 /tmp/diff-cookies
// Delete tests/lib.rs afterwards.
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
    host::fs::boot_disk::set_file("/COOKIES.TXT",
        b"loaded\tv1\texample.com\t1\t/\t1900000000\t0\t0\tlax\tbrowser\n".to_vec());
    check!("loaded persistent cookie", count() == 1);
    check!("loaded sent", header_for(&url("https://example.com/"), &ctx(None, true, true, "browser")).as_deref() == Some("loaded=v1"));
    // registrable domain
    check!("reg co.uk", registrable_domain("www.example.co.uk") == "example.co.uk");
    check!("reg github.io", registrable_domain("foo.github.io") == "foo.github.io" && registrable_domain("bar.foo.github.io") == "foo.github.io");
    check!("reg plain", registrable_domain("a.b.example.com") == "example.com");
    check!("reg ip", registrable_domain("192.168.1.1") == "192.168.1.1");
    check!("reg localhost dot", registrable_domain("LOCALHOST.") == "localhost");
    // Basic store/send, host-only.
    store_from_response(&url("https://sub.example.com/dir/page"), &["a=1".to_string()], "browser");
    check!("host-only sent same host default path", header_for(&url("https://sub.example.com/dir/other"), &ctx(None, true, true, "browser")).as_deref() == Some("a=1"));
    check!("host-only not parent", header_for(&url("https://example.com/dir/other"), &ctx(None, true, true, "browser")).as_deref() == Some("loaded=v1"));
    check!("default path not root", header_for(&url("https://sub.example.com/other"), &ctx(None, true, true, "browser")).is_none());
    check!("path prefix boundary", header_for(&url("https://sub.example.com/directory"), &ctx(None, true, true, "browser")).is_none());
    // Domain cookie to subdomains; foreign domain rejected.
    store_from_response(&url("https://sub.example.com/"), &["d=2; Domain=example.com; Path=/".to_string()], "browser");
    let h = header_for(&url("https://other.example.com/"), &ctx(None, true, true, "browser")).unwrap();
    check!("domain cookie to sibling", h.contains("d=2"));
    store_from_response(&url("https://sub.example.com/"), &["evil=1; Domain=other.com; Path=/".to_string()], "browser");
    check!("foreign domain rejected", header_for(&url("https://other.com/"), &ctx(None, true, true, "browser")).is_none());
    // Supercookie finding: Domain=co.uk accepted.
    store_from_response(&url("https://example.co.uk/"), &["super=1; Domain=co.uk; Path=/".to_string()], "browser");
    check!("supercookie sent to sibling finding",
        header_for(&url("https://victim.co.uk/"), &ctx(None, true, true, "browser")).as_deref() == Some("super=1"));
    // __Host- prefix not enforced (finding): set without Secure/Path=/.
    store_from_response(&url("http://example.com/dir/"), &["__Host-x=1".to_string()], "browser");
    check!("host prefix unenforced finding", document_cookie("http://example.com/dir/", "browser").contains("__Host-x=1"));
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
    // Eviction cap.
    for i in 0..210 {
        store_from_response(&url("https://cap.example/"), &[format!("c{}={}; Path=/", i, i)], "browser");
    }
    check!("jar capped 200", count() == 200);
    check!("oldest evicted", !document_cookie("https://cap.example/", "browser").contains("c0="));
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
