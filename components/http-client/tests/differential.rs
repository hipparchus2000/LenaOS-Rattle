// Differential vectors for src/lib.rt. Round 32 local prep
// (21 Dec 2026), not yet proved on the VM. Sequential main:
// global client + scripted host edges shared.
//   { echo 'pub mod http_client {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/ + Drop//g' -e 's/ + Unconditional//g' -e 's/ where fn() -> T: Unconditional//g' | sed -E 's/(self\.0|[A-Z_]+)\.lock\(\)/\1.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-http-client && timeout 60 /tmp/diff-http-client
// Delete tests/lib.rs afterwards.
// Boundary method (Jeff): limit-1/limit/limit+1, ~3
// seeded-random in range, 2 above, 2 below, storage-type
// boundaries and halfway points (port u16, status, header
// count/bytes, Content-Length u64, chunk hex, redirects).
#[path = "lib.rs"]
mod lib;
pub use lib::http_client;
use lib::http_client::host;
use lib::http_client::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn reset_all() {
    host::net::socket::reset(); host::net::dns::reset();
    host::tls::reset(); host::platform::permissions::reset();
    host::browser::image::reset(); host::brotli::reset();
    host::cookies::reset();
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x; x
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
}
fn main() {
    check!("methods", Method::Get.as_str() == "GET"
        && Method::Propfind.as_str() == "PROPFIND"
        && Method::Report.as_str() == "REPORT");
    check!("versions", Version::Http11.as_str() == "HTTP/1.1"
        && Version::Http2.as_str() == "HTTP/2");

    // URL parsing.
    let u = Url::parse("https://example.com/a/b?x=1").unwrap();
    check!("url https", u.scheme == "https" && u.host == "example.com"
        && u.port == 443 && u.path == "/a/b" && u.query == "x=1" && u.is_https());
    let u = Url::parse("http://example.com").unwrap();
    check!("url default path/port", u.port == 80 && u.path == "/" && !u.is_https());
    let u = Url::parse("http://example.com:8080/p").unwrap();
    check!("url explicit port", u.port == 8080);
    check!("url no scheme err", Url::parse("example.com/p").err()
        == Some(HttpError::InvalidUrl));
    check!("url unknown scheme no port err", Url::parse("ftp://example.com/p").err()
        == Some(HttpError::InvalidUrl));
    // Round 32 fixes: non-http(s) scheme is rejected even with
    // a port (used to go plaintext); scheme/host case is
    // normalised so HTTPS is https, never plaintext.
    check!("ftp with port rejected", Url::parse("ftp://example.com:21/p").err()
        == Some(HttpError::InvalidUrl));
    check!("ws scheme rejected", Url::parse("ws://example.com:80/p").err()
        == Some(HttpError::InvalidUrl));
    let u = Url::parse("HTTPS://EXAMPLE.COM:443/p").unwrap();
    check!("uppercase https normalised", u.is_https() && u.scheme == "https"
        && u.host == "example.com" && u.port == 443);
    let u = Url::parse("HtTp://Example.Com/p").unwrap();
    check!("mixed case http normalised", u.scheme == "http" && u.port == 80);
    check!("userinfo rejected",
        Url::parse("http://user:pass@example.com/p").err()
            == Some(HttpError::InvalidUrl));
    check!("userinfo no password rejected",
        Url::parse("http://user@example.com/p").err()
            == Some(HttpError::InvalidUrl));
    let u = Url::parse("http://example.com/p#frag").unwrap();
    check!("fragment stripped", u.path == "/p");
    let u = Url::parse("http://example.com/p?q=1#frag").unwrap();
    check!("fragment stripped after query", u.path == "/p" && u.query == "q=1");
    check!("port zero rejected", Url::parse("http://example.com:0/p").err()
        == Some(HttpError::InvalidUrl));
    check!("empty host rejected", Url::parse("http:///p").err()
        == Some(HttpError::InvalidUrl));
    check!("space in path rejected", Url::parse("http://example.com/p q").err()
        == Some(HttpError::InvalidUrl));
    check!("control in url rejected", Url::parse("http://example.com/p\r\nX: y").err()
        == Some(HttpError::InvalidUrl));
    check!("signed port rejected", Url::parse("http://example.com:+80/p").err()
        == Some(HttpError::InvalidUrl));
    check!("empty port rejected", Url::parse("http://example.com:/p").err()
        == Some(HttpError::InvalidUrl));
    let u = Url::parse("http://example.com?q=1").unwrap();
    check!("query without path", u.host == "example.com" && u.path == "/"
        && u.query == "q=1");
    let u = Url::parse("http://[::1]:8080/p").unwrap();
    check!("ipv6 literal parsed", u.host == "::1" && u.port == 8080
        && format!("{}", u) == "http://[::1]:8080/p");
    let u = Url::parse("https://[2001:db8::1]/p").unwrap();
    check!("ipv6 default port display", u.port == 443
        && format!("{}", u) == "https://[2001:db8::1]/p");
    check!("ipv6 bad group rejected", Url::parse("http://[12345::1]/p").err()
        == Some(HttpError::InvalidUrl));
    check!("display default port hidden",
        format!("{}", Url::parse("https://example.com/a?b=c").unwrap())
            == "https://example.com/a?b=c");
    check!("display explicit port",
        format!("{}", Url::parse("http://example.com:8080/a").unwrap())
            == "http://example.com:8080/a");
    check!("display https port 80 shown",
        format!("{}", Url::parse("https://example.com:80/a").unwrap())
            == "https://example.com:80/a");

    // Port boundaries: 0/1/2, halfway 32768, 65534/65535/65536,
    // storage-type extremes and seeded random in range.
    for (p, ok) in [(0u32, false), (1, true), (2, true), (32767, true),
                    (32768, true), (65534, true), (65535, true),
                    (65536, false), (99999, false)] {
        check!("port boundary", Url::parse(&format!("http://h:{}/", p)).is_ok() == ok);
    }
    let mut rng = Rng(0x32_2026_1221);
    for _ in 0..3 {
        let p = 1 + rng.below(65535);
        check!("port seeded random", Url::parse(&format!("http://h:{}/", p))
            .map(|u| u.port as u64) == Ok(p));
    }
    // Host label/total boundaries.
    let label63 = "a".repeat(63);
    let label64 = "a".repeat(64);
    check!("host label 63 ok", Url::parse(&format!("http://{}.com/", label63)).is_ok());
    check!("host label 64 rejected", Url::parse(&format!("http://{}.com/", label64)).is_err());
    let host253 = format!("{}.{}.{}.{}", "a".repeat(63), "b".repeat(63),
                          "c".repeat(63), "d".repeat(61));
    check!("host 253 ok", host253.len() == 253
        && Url::parse(&format!("http://{}/", host253)).is_ok());
    check!("host 254 rejected", Url::parse(&format!("http://{}e/", host253)).is_err());
    check!("host underscore ok", Url::parse("http://my_host.local/").is_ok());
    check!("host trailing dot ok", Url::parse("http://example.com./").is_ok());
    check!("host double dot rejected", Url::parse("http://example..com/").is_err());
    check!("validate hand-built bad scheme", !Url {
        scheme: "ftp".into(), host: "h".into(), port: 21,
        path: "/".into(), query: String::new() }.validate());
    check!("validate hand-built good", Url::parse("http://h/").unwrap().validate());

    // Redirect resolution.
    let base = Url::parse("http://example.com/a/b/page.html?old=1").unwrap();
    check!("resolve absolute path",
        base.resolve("/x/y").map(|u| u.path) == Ok("/x/y".to_string()));
    check!("resolve relative",
        base.resolve("other.html").map(|u| u.path) == Ok("/a/b/other.html".to_string()));
    check!("resolve dotdot",
        base.resolve("../up.html").map(|u| u.path) == Ok("/a/up.html".to_string()));
    check!("resolve scheme-relative",
        base.resolve("//other.com/p").map(|u| (u.host, u.port))
            == Ok(("other.com".to_string(), 80)));
    check!("resolve query only",
        base.resolve("?new=2").map(|u| (u.path, u.query))
            == Ok(("/a/b/page.html".to_string(), "new=2".to_string())));
    check!("resolve fragment stripped",
        base.resolve("/p#sec").map(|u| u.path) == Ok("/p".to_string()));
    check!("resolve empty err", base.resolve("").err() == Some(HttpError::InvalidUrl));
    check!("resolve dot segments",
        base.resolve("/a/./b/../c/").map(|u| u.path) == Ok("/a/c/".to_string()));
    check!("resolve to ftp rejected", base.resolve("ftp://other.com:21/p").err()
        == Some(HttpError::InvalidUrl));

    // Request serialisation.
    let mut req = Request::get("http://example.com:8080/p?q=1").unwrap();
    req.header("X-Test", "yes");
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("request line", bytes.starts_with("GET /p?q=1 HTTP/1.1\r\n"));
    check!("host with port", bytes.contains("Host: example.com:8080\r\n"));
    check!("accept-encoding default", bytes.contains("Accept-Encoding: gzip, deflate, br\r\n"));
    check!("custom header", bytes.contains("X-Test: yes\r\n"));
    check!("no content-length empty get", !bytes.contains("Content-Length"));
    let req = Request::post("https://example.com/submit", b"a=b".to_vec()).unwrap();
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("post content length/type", bytes.contains("Content-Length: 3\r\n")
        && bytes.contains("Content-Type: application/x-www-form-urlencoded\r\n")
        && bytes.ends_with("\r\n\r\na=b"));
    let req = Request::post("https://example.com/submit", Vec::new()).unwrap();
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("empty post content-length zero", bytes.contains("Content-Length: 0\r\n"));
    // Round 32: caller Host/Content-Length/Cookie and CRLF
    // injection are refused at header() and skipped in
    // to_bytes even when inserted directly into the map.
    let mut req = Request::get("http://example.com/").unwrap();
    req.header("Host", "evil.example");
    req.header("Content-Length", "999");
    req.header("Cookie", "stolen=1");
    req.header("X-Inject", "v\r\nInjected: 1");
    req.header("Bad Name", "v");
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("single host header", bytes.matches("Host:").count() == 1
        && bytes.contains("Host: example.com\r\n"));
    check!("no injected header", !bytes.contains("Injected"));
    check!("no caller content-length/cookie", !bytes.contains("999")
        && !bytes.contains("stolen"));
    req.headers.insert("Host".into(), "evil.example".into());
    req.headers.insert("X-Direct".into(), "v\r\nInjected: 2".into());
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("direct map injection skipped", bytes.matches("Host:").count() == 1
        && !bytes.contains("Injected") && !bytes.contains("evil"));
    let mut req = Request::get("http://example.com/").unwrap();
    req.header("accept-encoding", "identity");
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("accept-encoding replaced", bytes.contains("accept-encoding: identity")
        && !bytes.contains("gzip"));
    let mut req = Request::get("http://example.com/").unwrap();
    req.header("User-Agent", "Custom/2.0");
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("user-agent replaced not duplicated",
        bytes.matches("User-Agent:").count() == 1 && bytes.contains("Custom/2.0"));
    let req = Request::get("https://example.com:80/p").unwrap();
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("host header https port 80 shown", bytes.contains("Host: example.com:80\r\n"));
    let req = Request::get("http://[::1]:8080/p").unwrap();
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("host header ipv6 bracketed", bytes.contains("Host: [::1]:8080\r\n"));
    let mut req = Request::get("http://example.com/p").unwrap();
    req.version = Version::Http2;
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("http2 version not emitted on wire", bytes.starts_with("GET /p HTTP/1.1\r\n"));

    // Response parsing.
    let (resp, used) = Response::parse(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 5\r\n\r\nhelloEXTRA",
    ).unwrap();
    check!("response basic", resp.status == 200 && resp.status_text == "OK"
        && resp.body == b"hello" && resp.headers.get("content-type")
            == Some(&"text/html".to_string()));
    check!("response used len", used == 68);
    // Round 32: truncated Content-Length body is an error.
    check!("incomplete body error",
        Response::parse(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nshort").err()
            == Some(HttpError::InvalidResponse));
    check!("huge content-length no overflow",
        Response::parse(b"HTTP/1.1 200 OK\r\nContent-Length: 18446744073709551615\r\n\r\nx").err()
            == Some(HttpError::InvalidResponse));
    check!("content-length over cap",
        Response::parse(b"HTTP/1.1 200 OK\r\nContent-Length: 33554433\r\n\r\nx").err()
            == Some(HttpError::InvalidResponse));
    // Reason phrase optional; zero headers allowed.
    let (resp, used) = Response::parse(b"HTTP/1.1 200\r\n\r\n").unwrap();
    check!("no reason phrase ok", resp.status == 200 && resp.status_text.is_empty()
        && used == 16);
    let (resp, _) = Response::parse(b"HTTP/1.1 204 No Content\r\n\r\n").unwrap();
    check!("zero headers ok", resp.status == 204);
    check!("bad version rejected",
        Response::parse(b"HTTP/9.9 200 OK\r\n\r\n").err()
            == Some(HttpError::InvalidResponse));
    // Status boundaries: 099/100(+final)/599/600/999 + random.
    check!("status 099 rejected",
        Response::parse(b"HTTP/1.1 099 Weird\r\n\r\n").err()
            == Some(HttpError::InvalidResponse));
    check!("status 600 rejected",
        Response::parse(b"HTTP/1.1 600 Weird\r\n\r\n").err()
            == Some(HttpError::InvalidResponse));
    check!("status 999 rejected",
        Response::parse(b"HTTP/1.1 999 Weird\r\n\r\n").err()
            == Some(HttpError::InvalidResponse));
    check!("status 1000 rejected",
        Response::parse(b"HTTP/1.1 1000 Weird\r\n\r\n").err()
            == Some(HttpError::InvalidResponse));
    let (resp, _) = Response::parse(b"HTTP/1.1 599 Edge\r\nContent-Length: 0\r\n\r\n").unwrap();
    check!("status 599 ok", resp.status == 599);
    for _ in 0..3 {
        let code = 200 + rng.below(400);
        let wire = format!("HTTP/1.1 {} R\r\nContent-Length: 0\r\n\r\n", code);
        check!("status seeded random", Response::parse(wire.as_bytes())
            .map(|(r, _)| r.status as u64) == Ok(code));
    }
    // Interim 1xx skipped to the final response.
    let (resp, used) = Response::parse(
        b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi")
        .unwrap();
    check!("100 continue skipped", resp.status == 200 && resp.body == b"hi"
        && used == 65);
    check!("interim then eof error",
        Response::parse(b"HTTP/1.1 100 Continue\r\n\r\n").err()
            == Some(HttpError::InvalidResponse));
    // Malformed header lines rejected, not skipped.
    check!("header without colon rejected",
        Response::parse(b"HTTP/1.1 200 OK\r\nBadLine\r\n\r\nx").err()
            == Some(HttpError::InvalidResponse));
    check!("header space before colon rejected",
        Response::parse(b"HTTP/1.1 200 OK\r\nX-Test : v\r\n\r\nx").err()
            == Some(HttpError::InvalidResponse));
    // Duplicate Content-Length must agree.
    check!("duplicate differing CL rejected",
        Response::parse(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Length: 2\r\n\r\nhello").err()
            == Some(HttpError::InvalidResponse));
    let (resp, _) = Response::parse(
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nhello").unwrap();
    check!("duplicate agreeing CL ok", resp.body == b"hello");
    let (resp, _) = Response::parse(
        b"HTTP/1.1 200 OK\r\nContent-Length: 5, 5\r\n\r\nhello").unwrap();
    check!("comma CL agreeing ok", resp.body == b"hello"
        && resp.headers.get("content-length") == Some(&"5".to_string()));
    check!("comma CL differing rejected",
        Response::parse(b"HTTP/1.1 200 OK\r\nContent-Length: 5, 2\r\n\r\nhello").err()
            == Some(HttpError::InvalidResponse));
    check!("signed CL rejected",
        Response::parse(b"HTTP/1.1 200 OK\r\nContent-Length: +5\r\n\r\nhello").err()
            == Some(HttpError::InvalidResponse));
    // 204/304 carry no body whatever CL says.
    let (resp, used) = Response::parse(
        b"HTTP/1.1 204 No Content\r\nContent-Length: 5\r\n\r\n").unwrap();
    check!("204 ignores CL body", resp.body.is_empty() && used == 46);
    let (resp, _) = Response::parse(
        b"HTTP/1.1 304 Not Modified\r\nContent-Length: 5\r\n\r\n").unwrap();
    check!("304 ignores CL body", resp.body.is_empty());
    // Header count boundaries 255/256/257.
    for (n, ok) in [(255usize, true), (256, true), (257, false)] {
        let mut wire = String::from("HTTP/1.1 200 OK\r\n");
        for i in 0..n { wire.push_str(&format!("X-H{}: v\r\n", i)); }
        wire.push_str("\r\n");
        check!("header count boundary", Response::parse(wire.as_bytes()).is_ok() == ok);
    }
    // Header block byte cap: pad one value to straddle 64KiB.
    for (pad, ok) in [(65000usize, true), (66000, false)] {
        let wire = format!("HTTP/1.1 200 OK\r\nX-Pad: {}\r\n\r\n", "a".repeat(pad));
        check!("header bytes cap", Response::parse(wire.as_bytes()).is_ok() == ok);
    }
    let (resp, _) = Response::parse(
        b"HTTP/1.1 302 Found\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\nLocation: /x\r\n\r\n",
    ).unwrap();
    check!("set-cookies preserved", resp.set_cookies == vec!["a=1", "b=2"]
        && resp.headers.get("set-cookie") == Some(&"b=2".to_string()));
    // Chunked: consumed length is the wire length, trailers
    // included; terminal chunk required.
    let wire = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6;ext=1\r\n world\r\n0\r\nX-Trailer: t\r\n\r\nNEXT";
    let (resp, used) = Response::parse(wire).unwrap();
    check!("chunked decode", resp.body == b"hello world");
    check!("chunked used is wire len", used == wire.len() - 4);
    check!("chunked bad size",
        Response::parse(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\nhello\r\n")
            .err() == Some(HttpError::InvalidResponse));
    check!("chunked missing terminal rejected",
        Response::parse(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n")
            .err() == Some(HttpError::InvalidResponse));
    check!("chunked truncated data rejected",
        Response::parse(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhel")
            .err() == Some(HttpError::InvalidResponse));
    check!("chunked huge size no overflow",
        Response::parse(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\nx")
            .err() == Some(HttpError::InvalidResponse));
    let (resp, _) = Response::parse(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n").unwrap();
    check!("chunked eof after terminal ok", resp.body.is_empty());
    // TE + CL: chunked framing wins, CL removed downstream.
    let (resp, _) = Response::parse(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Length: 999\r\n\r\n2\r\nhi\r\n0\r\n\r\n").unwrap();
    check!("te chunked wins over CL", resp.body == b"hi"
        && !resp.headers.contains_key("content-length"));
    // Seeded-random chunked bodies round-trip.
    for _ in 0..3 {
        let total = 1 + rng.below(500) as usize;
        let body: Vec<u8> = (0..total).map(|_| (rng.below(26) as u8) + b'a').collect();
        let mut wire = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec();
        let mut at = 0;
        while at < total {
            let n = (1 + rng.below(37) as usize).min(total - at);
            wire.extend_from_slice(format!("{:x}\r\n", n).as_bytes());
            wire.extend_from_slice(&body[at..at + n]);
            wire.extend_from_slice(b"\r\n");
            at += n;
        }
        wire.extend_from_slice(b"0\r\n\r\n");
        let (resp, used) = Response::parse(&wire).unwrap();
        check!("chunked seeded random", resp.body == body && used == wire.len());
    }
    // LF-only response tolerated.
    let (resp, _) = Response::parse(b"HTTP/1.1 200 OK\nContent-Length: 2\n\nhi").unwrap();
    check!("lf-only response", resp.body == b"hi");
    // Content-Encoding via host edges.
    reset_all();
    host::browser::image::set_gunzip(Ok(b"unzipped".to_vec()));
    let (resp, _) = Response::parse(
        b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 4\r\n\r\nXXXX",
    ).unwrap();
    check!("gzip decoded via edge", resp.body == b"unzipped"
        && host::browser::image::calls() == vec![("gunzip", 4, 16 * 1024 * 1024)]);
    host::brotli::set_result(Ok(b"brotli-out".to_vec()));
    let (resp, _) = Response::parse(
        b"HTTP/1.1 200 OK\r\nContent-Encoding: br\r\n\r\nYYYY").unwrap();
    check!("br decoded via edge", resp.body == b"brotli-out");
    check!("unknown coding error",
        Response::parse(b"HTTP/1.1 200 OK\r\nContent-Encoding: zstd\r\n\r\nZZZZ")
            .err() == Some(HttpError::DecompressionFailed));
    host::browser::image::set_gunzip(Err("corrupt".to_string()));
    let (resp, _) = Response::parse(
        b"HTTP/1.1 302 Found\r\nContent-Encoding: gzip\r\nLocation: /x\r\n\r\nXXXX",
    ).unwrap();
    check!("redirect bad body discarded", resp.status == 302 && resp.body.is_empty());

    // Plain HTTP round trip through scripted socket + DNS.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([93, 184, 216, 34]));
    host::net::socket::queue_recv(
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nSet-Cookie: s=1\r\n\r\nhi");
    let resp = Client::new().get("http://example.com/").unwrap();
    check!("http roundtrip", resp.status == 200 && resp.body == b"hi");
    check!("dns queried", host::net::dns::queries() == vec!["example.com"]);
    check!("socket connected", host::net::socket::connects()
        == vec![(host::net::Ipv4Address::new([93, 184, 216, 34]), 80)]);
    let sent = String::from_utf8(host::net::socket::sent()).unwrap();
    check!("sent request", sent.starts_with("GET / HTTP/1.1\r\nHost: example.com\r\n"));
    check!("socket closed", host::net::socket::closes() == 1);
    check!("cookie stored", host::cookies::stored().len() == 1
        && host::cookies::stored()[0].1 == vec!["s=1"]);
    check!("cookie header consulted", host::cookies::header_calls().len() == 1
        && host::cookies::header_calls()[0].4 == "browser");

    // Literal IP: no DNS. Strict dotted-quad: leading zeros
    // are not an IP literal and fall through to DNS.
    reset_all();
    host::net::socket::queue_recv(b"HTTP/1.1 404 Nope\r\nContent-Length: 0\r\n\r\n");
    let resp = Client::new().get("http://127.0.0.1:8080/x").unwrap();
    check!("literal ip no dns", resp.status == 404 && host::net::dns::queries().is_empty());
    reset_all();
    check!("leading-zero ip not literal",
        Client::new().get("http://0177.0.0.1/x").err()
            == Some(HttpError::ConnectionFailed)
            && host::net::dns::queries() == vec!["0177.0.0.1"]);

    // HEAD: CL describes the would-be body; none is read.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 1234\r\n\r\n");
    let mut req = Request::get("http://example.com/").unwrap();
    req.method = Method::Head;
    let resp = Client::new().request(&req).unwrap();
    check!("head response no body", resp.status == 200 && resp.body.is_empty());

    // Redirect chain: relative Location, cookie recomputed per
    // hop, Authorization stripped cross-origin only.
    reset_all();
    host::net::dns::set("a.example", host::net::Ipv4Address::new([1, 1, 1, 1]));
    host::net::dns::set("b.example", host::net::Ipv4Address::new([2, 2, 2, 2]));
    host::net::socket::queue_recv(
        b"HTTP/1.1 302 Found\r\nLocation: http://b.example/final\r\nContent-Length: 0\r\n\r\n");
    host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
    let mut req = Request::get("http://a.example/start").unwrap();
    req.header("Authorization", "Basic secret");
    req.headers.insert("Cookie".into(), "stale=1".into());
    host::cookies::set_header(Some("fresh=2".to_string()));
    let resp = Client::new().request(&req).unwrap();
    check!("redirect followed", resp.status == 200 && resp.body == b"ok");
    let sent = String::from_utf8(host::net::socket::sent()).unwrap();
    check!("auth sent first hop only", sent.matches("Authorization: Basic secret").count() == 1);
    check!("stale cookie stripped, fresh sent",
        !sent.contains("stale=1") && sent.matches("Cookie: fresh=2").count() == 2);
    check!("two connects", host::net::socket::connects().len() == 2);

    // 303 and 301/302 convert POST to GET without body or
    // Content-Type; 307 keeps both.
    for (code, converts) in [(301u16, true), (302, true), (303, true), (307, false), (308, false)] {
        reset_all();
        host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
        host::net::socket::queue_recv(format!(
            "HTTP/1.1 {} R\r\nLocation: /done\r\nContent-Length: 0\r\n\r\n", code).as_bytes());
        host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
        let req = Request::post("http://example.com/submit", b"data".to_vec()).unwrap();
        Client::new().request(&req).unwrap();
        let sent = String::from_utf8(host::net::socket::sent()).unwrap();
        if converts {
            check!("redirect converts post to get", sent.contains("GET /done HTTP/1.1")
                && sent.matches("data").count() == 1
                && sent.matches("Content-Type").count() == 1);
        } else {
            check!("redirect keeps post body", sent.contains("POST /done HTTP/1.1")
                && sent.matches("data").count() == 2);
        }
    }
    // Downgrade https -> http same host strips Authorization.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::tls::queue_recv(
        b"HTTP/1.1 302 Found\r\nLocation: http://example.com/plain\r\nContent-Length: 0\r\n\r\n");
    host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    let mut req = Request::get("https://example.com/start").unwrap();
    req.header("Authorization", "Basic secret");
    Client::new().request(&req).unwrap();
    let plain = String::from_utf8(host::net::socket::sent()).unwrap();
    check!("auth stripped on downgrade", !plain.contains("Authorization"));
    check!("auth was sent over tls",
        String::from_utf8(host::tls::sent()).unwrap().contains("Authorization: Basic secret"));

    // Redirect loop bound and configurability.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    for _ in 0..15 {
        host::net::socket::queue_recv(
            b"HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\n\r\n");
    }
    check!("redirect loop bound", Client::new().get("http://example.com/loop").err()
        == Some(HttpError::TooManyRedirects));
    let mut client = Client::new();
    check!("client defaults", client.follow_redirects() && client.max_redirects() == 10);
    client.set_max_redirects(u32::MAX);
    check!("max redirects clamped", client.max_redirects() == 100);
    client.set_max_redirects(0);
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::queue_recv(
        b"HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\n\r\n");
    check!("max redirects zero", client.get("http://example.com/loop").err()
        == Some(HttpError::TooManyRedirects));
    let mut client = Client::new();
    client.set_follow_redirects(false);
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::queue_recv(
        b"HTTP/1.1 302 Found\r\nLocation: /elsewhere\r\nContent-Length: 0\r\n\r\n");
    let resp = client.get("http://example.com/").unwrap();
    check!("follow redirects off", resp.status == 302
        && host::net::socket::connects().len() == 1);

    // HTTPS round trip; failure is TlsError, never plaintext.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([93, 184, 216, 34]));
    host::tls::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nsecure");
    let resp = Client::new().get("https://example.com/").unwrap();
    check!("https roundtrip", resp.body == b"secure");
    check!("tls connect sni/port", host::tls::connects()
        == vec![("example.com".to_string(),
                 host::net::Ipv4Address::new([93, 184, 216, 34]), 443)]);
    check!("no plaintext socket used", host::net::socket::connects().is_empty());
    check!("tls closed", host::tls::closes() == 1);
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([93, 184, 216, 34]));
    host::tls::set_fail_connect(true);
    check!("tls failure hard error", Client::new().get("https://example.com/").err()
        == Some(HttpError::TlsError));
    check!("tls failure no fallback", host::net::socket::connects().is_empty());
    // TLS read error is not EOF: partial response not parsed.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::tls::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi");
    host::tls::set_fail_read(true);
    check!("tls read error not eof", Client::new().get("https://example.com/").err()
        == Some(HttpError::TlsError) && host::tls::closes() == 1);

    // App principal broker: resolved-IP check on BOTH paths.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([10, 0, 0, 5]));
    host::platform::permissions::set_resolved(Err("private".to_string()));
    let mut req = Request::get("http://example.com/").unwrap();
    req.principal = Some(host::platform::permissions::Principal {
        app_id: "app1".to_string(),
    });
    check!("http private ip blocked", Client::new().request(&req).err()
        == Some(HttpError::ConnectionFailed));
    check!("broker checked", host::platform::permissions::checks().len() == 1
        && host::platform::permissions::resolved_checks().len() == 1);
    check!("http blocked before socket", host::net::socket::connects().is_empty());
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([10, 0, 0, 5]));
    host::platform::permissions::set_resolved(Err("private".to_string()));
    host::tls::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
    let mut req = Request::get("https://example.com/").unwrap();
    req.principal = Some(host::platform::permissions::Principal {
        app_id: "app1".to_string(),
    });
    check!("https private ip blocked", Client::new().request(&req).err()
        == Some(HttpError::ConnectionFailed)
        && host::platform::permissions::resolved_checks().len() == 1
        && host::tls::connects().is_empty());
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([93, 184, 216, 34]));
    host::tls::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
    let mut req = Request::get("https://example.com/").unwrap();
    req.principal = Some(host::platform::permissions::Principal {
        app_id: "app1".to_string(),
    });
    let resp = Client::new().request(&req).unwrap();
    check!("https public ip allowed", resp.status == 200);
    check!("bytes recorded", host::platform::permissions::bytes()
        == vec![("app1".to_string(), 2)]);
    check!("partition from principal",
        host::cookies::header_calls()[0].4 == "app:app1");

    // Broker denial before any network.
    reset_all();
    host::platform::permissions::set_check(Err("denied".to_string()));
    let mut req = Request::get("http://example.com/").unwrap();
    req.principal = Some(host::platform::permissions::Principal {
        app_id: "app1".to_string(),
    });
    check!("broker denial", Client::new().request(&req).err()
        == Some(HttpError::ConnectionFailed)
        && host::net::dns::queries().is_empty());

    // Partial sends are looped until the whole request is out;
    // zero progress and send errors fail, socket closed.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::set_send_cap(Some(4));
    host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    let resp = Client::new().get("http://example.com/").unwrap();
    let sent = host::net::socket::sent();
    check!("partial send looped", resp.status == 200 && sent.len() > 100
        && sent.ends_with(b"\r\n\r\n"));
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::set_send_cap(Some(0));
    check!("zero send progress error", Client::new().get("http://example.com/").err()
        == Some(HttpError::ConnectionFailed) && host::net::socket::closes() == 1);
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::set_fail_send(true);
    check!("send error closes socket", Client::new().get("http://example.com/").err()
        == Some(HttpError::ConnectionFailed) && host::net::socket::closes() == 1);
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::set_fail_connect(true);
    check!("connect error closes socket", Client::new().get("http://example.com/").err()
        == Some(HttpError::ConnectionFailed) && host::net::socket::closes() == 1);
    // Recv error is not EOF.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi");
    host::net::socket::set_fail_recv(true);
    check!("recv error not eof", Client::new().get("http://example.com/").err()
        == Some(HttpError::ConnectionFailed) && host::net::socket::closes() == 1);
    // Wire response cap: 32MiB + a header is refused.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    let mut big = b"HTTP/1.1 200 OK\r\n\r\n".to_vec();
    big.resize(32 * 1024 * 1024 + 4096, b'x');
    host::net::socket::queue_recv(&big);
    check!("response wire cap", Client::new().get("http://example.com/").err()
        == Some(HttpError::InvalidResponse) && host::net::socket::closes() == 1);

    // no_cookies: jar neither consulted nor stored.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::queue_recv(
        b"HTTP/1.1 200 OK\r\nSet-Cookie: s=1\r\nContent-Length: 0\r\n\r\n");
    let mut req = Request::get("http://example.com/ocsp").unwrap();
    req.no_cookies = true;
    Client::new().request(&req).unwrap();
    check!("no_cookies honoured", host::cookies::header_calls().is_empty()
        && host::cookies::stored().is_empty());

    init();
    print_response(&Response {
        version: Version::Http11, status: 200, status_text: "OK".to_string(),
        headers: std::collections::BTreeMap::new(), set_cookies: Vec::new(),
        body: b"preview".to_vec(),
    });

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
