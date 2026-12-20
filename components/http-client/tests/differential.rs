// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global client + scripted host edges shared.
//   { echo 'pub mod http_client {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-http-client && timeout 60 /tmp/diff-http-client
// Delete tests/lib.rs afterwards.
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
    // Findings: unknown scheme WITH port accepted (then plaintext);
    // upper-case HTTPS not https; userinfo/IPv6/fragment unparsed.
    let u = Url::parse("ftp://example.com:21/p").unwrap();
    check!("ftp with port accepted finding", u.scheme == "ftp" && !u.is_https());
    let u = Url::parse("HTTPS://example.com:443/p").unwrap();
    check!("uppercase https not https finding", !u.is_https());
    check!("userinfo rejected finding",
        Url::parse("http://user:pass@example.com/p").err()
            == Some(HttpError::InvalidUrl));
    let u = Url::parse("http://example.com/p#frag").unwrap();
    check!("fragment kept in path finding", u.path == "/p#frag");
    let u = Url::parse("http://example.com:0/p").unwrap();
    check!("port zero accepted finding", u.port == 0);
    check!("display default port hidden",
        format!("{}", Url::parse("https://example.com/a?b=c").unwrap())
            == "https://example.com/a?b=c");
    check!("display explicit port",
        format!("{}", Url::parse("http://example.com:8080/a").unwrap())
            == "http://example.com:8080/a");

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

    // Request serialisation.
    let mut req = Request::get("http://example.com:8080/p?q=1").unwrap();
    req.header("X-Test", "yes");
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("request line", bytes.starts_with("GET /p?q=1 HTTP/1.1\r\n"));
    check!("host with port", bytes.contains("Host: example.com:8080\r\n"));
    check!("accept-encoding default", bytes.contains("Accept-Encoding: gzip, deflate, br\r\n"));
    check!("custom header", bytes.contains("X-Test: yes\r\n"));
    check!("no content-length empty body finding", !bytes.contains("Content-Length"));
    let req = Request::post("https://example.com/submit", b"a=b".to_vec()).unwrap();
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("post content length/type", bytes.contains("Content-Length: 3\r\n")
        && bytes.contains("Content-Type: application/x-www-form-urlencoded\r\n")
        && bytes.ends_with("\r\n\r\na=b"));
    // Finding: duplicate Host if caller sets one; CRLF verbatim.
    let mut req = Request::get("http://example.com/").unwrap();
    req.header("Host", "evil.example");
    req.header("X-Inject", "v\r\nInjected: 1");
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("duplicate host finding", bytes.matches("Host:").count() == 2);
    check!("crlf injection verbatim finding", bytes.contains("Injected: 1\r\n"));
    let mut req = Request::get("http://example.com/").unwrap();
    req.header("accept-encoding", "identity");
    let bytes = String::from_utf8(req.to_bytes()).unwrap();
    check!("accept-encoding replaced", bytes.contains("accept-encoding: identity")
        && !bytes.contains("gzip"));

    // Response parsing.
    let (resp, used) = Response::parse(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 5\r\n\r\nhelloEXTRA",
    ).unwrap();
    check!("response basic", resp.status == 200 && resp.status_text == "OK"
        && resp.body == b"hello" && resp.headers.get("content-type")
            == Some(&"text/html".to_string()));
    check!("response used len", used == 68);
    // Finding: incomplete Content-Length body silently empty.
    let (resp, _) = Response::parse(
        b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nshort").unwrap();
    check!("incomplete body empty finding", resp.body.is_empty() && resp.status == 200);
    // Finding: status line without reason phrase rejected.
    check!("no reason phrase rejected finding",
        Response::parse(b"HTTP/1.1 200\r\n\r\n").err()
            == Some(HttpError::InvalidResponse));
    check!("bad version rejected",
        Response::parse(b"HTTP/9.9 200 OK\r\n\r\n").err()
            == Some(HttpError::InvalidResponse));
    let (resp, _) = Response::parse(
        b"HTTP/1.1 302 Found\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\nLocation: /x\r\n\r\n",
    ).unwrap();
    check!("set-cookies preserved", resp.set_cookies == vec!["a=1", "b=2"]
        && resp.headers.get("set-cookie") == Some(&"b=2".to_string()));
    let (resp, used) = Response::parse(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6;ext=1\r\n world\r\n0\r\n\r\n",
    ).unwrap();
    check!("chunked decode", resp.body == b"hello world");
    // Finding: consumed length is header + decoded, not wire length.
    check!("chunked used is decoded finding", used < 90);
    check!("chunked bad size",
        Response::parse(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\nhello\r\n")
            .err() == Some(HttpError::InvalidResponse));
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
    // Redirect with undecodable body: discarded, redirect survives.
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

    // Literal IP: no DNS.
    reset_all();
    host::net::socket::queue_recv(b"HTTP/1.1 404 Nope\r\nContent-Length: 0\r\n\r\n");
    let resp = Client::new().get("http://127.0.0.1:8080/x").unwrap();
    check!("literal ip no dns", resp.status == 404 && host::net::dns::queries().is_empty());

    // Redirect chain: relative Location, cookie recomputed per hop,
    // Authorization stripped cross-host only.
    reset_all();
    host::net::dns::set("a.example", host::net::Ipv4Address::new([1, 1, 1, 1]));
    host::net::dns::set("b.example", host::net::Ipv4Address::new([2, 2, 2, 2]));
    host::net::socket::queue_recv(
        b"HTTP/1.1 302 Found\r\nLocation: http://b.example/final\r\nContent-Length: 0\r\n\r\n");
    host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
    let mut req = Request::get("http://a.example/start").unwrap();
    req.header("Authorization", "Basic secret");
    req.header("Cookie", "stale=1");
    host::cookies::set_header(Some("fresh=2".to_string()));
    let resp = Client::new().request(&req).unwrap();
    check!("redirect followed", resp.status == 200 && resp.body == b"ok");
    let sent = String::from_utf8(host::net::socket::sent()).unwrap();
    check!("auth sent first hop", sent.matches("Authorization: Basic secret").count() == 1);
    check!("stale cookie stripped, fresh sent",
        !sent.contains("stale=1") && sent.matches("Cookie: fresh=2").count() == 2);
    check!("two connects", host::net::socket::connects().len() == 2);

    // 303 converts POST to GET without body; 302 keeps both (finding
    // vs browser behaviour for 301/302).
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::queue_recv(
        b"HTTP/1.1 303 See Other\r\nLocation: /done\r\nContent-Length: 0\r\n\r\n");
    host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    let req = Request::post("http://example.com/submit", b"data".to_vec()).unwrap();
    Client::new().request(&req).unwrap();
    let sent = String::from_utf8(host::net::socket::sent()).unwrap();
    check!("303 to get", sent.contains("GET /done HTTP/1.1")
        && sent.matches("data").count() == 1);

    // Redirect loop bound.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    for _ in 0..15 {
        host::net::socket::queue_recv(
            b"HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\n\r\n");
    }
    check!("redirect loop bound", Client::new().get("http://example.com/loop").err()
        == Some(HttpError::TooManyRedirects));

    // HTTPS round trip through TLS edge; failure is TlsError, never
    // plaintext fallback.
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

    // App principal broker: check/record/resolved-ip on http;
    // finding: https path never calls check_resolved_ip.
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
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([10, 0, 0, 5]));
    host::platform::permissions::set_resolved(Err("private".to_string()));
    host::tls::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
    let mut req = Request::get("https://example.com/").unwrap();
    req.principal = Some(host::platform::permissions::Principal {
        app_id: "app1".to_string(),
    });
    let resp = Client::new().request(&req).unwrap();
    check!("https skips resolved-ip check finding", resp.status == 200
        && host::platform::permissions::resolved_checks().is_empty());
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

    // Partial send is not looped (finding): send_cap truncates the
    // request but the client proceeds to read a response.
    reset_all();
    host::net::dns::set("example.com", host::net::Ipv4Address::new([1, 2, 3, 4]));
    host::net::socket::set_send_cap(Some(4));
    host::net::socket::queue_recv(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    let resp = Client::new().get("http://example.com/").unwrap();
    check!("partial send ignored finding", resp.status == 200
        && host::net::socket::sent().len() == 4);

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
