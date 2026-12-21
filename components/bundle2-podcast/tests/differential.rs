// Differential vectors for src/lib.rt. Round 28 prep
// (UNVERIFIED as Rattle until the proved build runs).
// Sequential main: global state shared, order matters.
// Jeff boundary method: limit-1/limit/limit+1, ~3
// seeded-random in-range, 2 above, 2 below, storage-
// type boundaries and halfway points (resume-seconds
// saturating threshold 4294967, 200-episode caps,
// codepoint 0x10FFFF, feed 4 MiB, episode 64 MiB,
// u32/usize extremes).
// Strip (ensures/unconfined/Drop/targets out, std Mutex
// lock().unwrap() except the podcast STATE spin Mutex):
//   python3 - src/lib.rt tests/lib.rs <<'PY'
//   import re,sys
//   out=['pub mod bundle2_podcast {']; host=False
//   for l in open(sys.argv[1]).read().splitlines():
//       if 'pub mod host' in l: host=True
//       if re.match(r'\s*(ensures|requires) \{',l): continue
//       if re.match(r'\s*#\[(total|unconfined)\]',l): continue
//       if l.startswith('//!') or l.startswith('#![targets'): continue
//       l=l.replace(', Drop)',')').replace('#[derive(Drop)]','')
//       l=l.replace('.lock()','.lock().unwrap()')
//       if not host: l=l.replace('STATE.lock().unwrap()','STATE.lock()')
//       out.append(l)
//   out.append('}')
//   text='\n'.join(out)+'\n'
//   text=re.sub(r'(STATE\s*\.lock\(\))\.unwrap\(\)',r'\1',text)
//   open(sys.argv[2],'w').write(text)
//   PY
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-bundle2-podcast && timeout 60 /tmp/diff-bundle2-podcast
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_podcast;
use lib::bundle2_podcast::host;
use lib::bundle2_podcast::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

fn rss_n(n: usize) -> String {
    let mut s = String::from("<rss><channel><title>R</title>");
    for i in 0..n {
        s.push_str(&format!("<item><title>E{}</title><guid>g{}</guid><enclosure url=\"http://x.test/{}.mp3\"/></item>", i, i, i));
    }
    s.push_str("</channel></rss>");
    s
}
fn atom_n(n: usize) -> String {
    let mut s = String::from("<feed><title>A</title>");
    for i in 0..n {
        s.push_str(&format!("<entry><title>E{}</title><id>urn:{}</id><link rel=\"enclosure\" href=\"http://x.test/{}.mp3\"/></entry>", i, i, i));
    }
    s.push_str("</feed>");
    s
}
fn title_of(entity: &str) -> String {
    parse_feed(&format!("<rss><channel><title>{}</title></channel></rss>", entity)).title
}

fn main() {
    // ---- pure parsing (original 18-check vectors first) ----
    let rss = r#"<?xml version="1.0"?><rss><channel><title>Test &amp; Co</title>
<item><title>Episode One</title><guid>ep1</guid><pubDate>Mon, 15 Dec 2026</pubDate>
<itunes:duration>12:34</itunes:duration><enclosure url="http://example.test/ep1.mp3" type="audio/mpeg"/></item>
<item><title>No Audio</title><guid>ep2</guid></item>
</channel></rss>"#;
    let feed = parse_feed(rss);
    check!("rss title unescaped", feed.title == "Test & Co");
    check!("rss episodes skip no-enclosure", feed.episodes.len() == 1 && feed.episodes[0].url.ends_with("ep1.mp3") && feed.episodes[0].duration == "12:34");
    let atom = r#"<feed><title>Atom Show</title><entry><title>A1</title><id>urn:1</id>
<updated>2026-12-15</updated><link rel="alternate" href="http://example.test/"/>
<link rel="enclosure" href="http://example.test/a1.mp3"/></entry></feed>"#;
    let feed = parse_feed(atom);
    check!("atom parse", feed.title == "Atom Show" && feed.episodes.len() == 1 && feed.episodes[0].url.ends_with("a1.mp3"));
    check!("empty feed", parse_feed("").episodes.is_empty() && parse_feed("").title.is_empty());
    check!("cdata title", parse_feed("<rss><channel><title><![CDATA[My Show]]></title></channel></rss>").title == "My Show");
    check!("numeric entity", title_of("A &#38; B") == "A & B");
    let feeds = vec![Feed { url: "http://example.test/feed.xml?a=1&b=2".into(), title: "Test & Co".into(), episodes: vec![] }];
    let opml = make_opml(&feeds);
    check!("opml roundtrip", parse_opml(&opml) == vec!["http://example.test/feed.xml?a=1&b=2".to_string()]);
    check!("opml dedup", parse_opml("<outline xmlUrl=\"http://x.test/f\"/><outline xmlUrl='http://x.test/f'/>") == vec!["http://x.test/f".to_string()]);
    check!("opml non-http dropped", parse_opml("<outline xmlUrl=\"ftp://x.test/f\"/>").is_empty());

    // ---- round 28 bugs: attr shadowing, phantoms ----
    let shadow = r#"<rss><channel><title>T</title><item><title>E</title><guid>g1</guid><enclosure data-url="http://bad.test/x.mp3" url="http://good.test/x.mp3"/></item></channel></rss>"#;
    check!("enclosure data-url does not shadow url", parse_feed(shadow).episodes[0].url == "http://good.test/x.mp3");
    check!("opml data-xmlUrl does not shadow", parse_opml(r#"<outline data-xmlUrl="http://bad.test/f" xmlUrl="http://good.test/f"/>"#) == vec!["http://good.test/f".to_string()]);
    let shadow_atom = r#"<feed><title>T</title><entry><title>E</title><id>u1</id><link data-rel="enclosure" rel="alternate" href="http://bad.test/x.mp3"/><link rel="enclosure" data-href="http://bad.test/y.mp3" href="http://good.test/y.mp3"/></entry></feed>"#;
    check!("atom data-rel/data-href do not shadow", parse_feed(shadow_atom).episodes[0].url == "http://good.test/y.mp3");
    check!("phantom itemized", parse_feed(r#"<rss><channel><title>T</title><itemized><title>X</title><enclosure url="http://x.test/e.mp3"/></itemized></channel></rss>"#).episodes.is_empty());
    check!("phantom entrypoint", parse_feed(r#"<feed><title>T</title><entrypoint><title>X</title><link rel="enclosure" href="http://x.test/e.mp3"/></entrypoint></feed>"#).episodes.is_empty());
    check!("phantom enclosurex then real", parse_feed(r#"<rss><channel><title>T</title><item><title>E</title><guid>g</guid><enclosurex url="http://bad.test/e.mp3"/><enclosure url="http://good.test/e.mp3"/></item></channel></rss>"#).episodes[0].url == "http://good.test/e.mp3");
    check!("phantom linkfoo then real", parse_feed(r#"<feed><title>T</title><entry><title>E</title><id>u</id><linkfoo rel="enclosure" href="http://bad.test/e.mp3"/><link rel="enclosure" href="http://good.test/e.mp3"/></entry></feed>"#).episodes[0].url == "http://good.test/e.mp3");
    check!("phantom titlex then real", parse_feed("<rss><channel><titlex>Bad</titlex><title>Good</title></channel></rss>").title == "Good");
    check!("self-closing title empty (pinned)", parse_feed("<rss><channel><title/><title>Later</title></channel></rss>").title.is_empty());
    check!("guid falls back to url", parse_feed(r#"<rss><channel><title>T</title><item><title>E</title><enclosure url="http://x.test/e.mp3"/></item></channel></rss>"#).episodes[0].guid == "http://x.test/e.mp3");
    check!("opml httpevil dropped", parse_opml(r#"<outline xmlUrl="httpevil://x.test/f"/>"#).is_empty());
    check!("opml https kept", parse_opml(r#"<outline xmlUrl="https://x.test/f"/>"#) == vec!["https://x.test/f".to_string()]);
    check!("opml spaces around = not parsed (pinned)", parse_opml(r#"<outline xmlUrl = "http://x.test/f"/>"#).is_empty());
    let esc = vec![Feed { url: "http://x.test/f?a=<b>".into(), title: "A <B> & \"C\"".into(), episodes: vec![] }];
    let esc_opml = make_opml(&esc);
    check!("make_opml escapes <>&\"", esc_opml.contains("A &lt;B&gt; &amp; &quot;C&quot;") && esc_opml.contains("a=&lt;b&gt;"));
    check!("make_opml escape roundtrip", parse_opml(&esc_opml) == vec!["http://x.test/f?a=<b>".to_string()]);
    check!("make_opml empty non-empty", !make_opml(&[]).is_empty() && parse_opml(&make_opml(&[])).is_empty());

    // ---- entities: codepoint boundaries (Jeff) ----
    check!("entity hex", title_of("&#x26;") == "&" && title_of("&#X26;") == "&");
    check!("entity unknown preserved", title_of("&foo;") == "&foo;");
    check!("entity no semi preserved", title_of("a &amp b") == "a &amp b");
    check!("entity limit-1/limit", title_of("&#x10FFFE;").chars().count() == 1 && title_of("&#x10FFFF;") == "\u{10FFFF}");
    check!("entity limit+1 dropped", title_of("&#x110000;").is_empty() && title_of("&#1114112;").is_empty());
    check!("entity surrogate dropped", title_of("&#xD800;").is_empty() && title_of("&#xDFFF;").is_empty());
    check!("entity u32 type boundaries", title_of("&#4294967295;").is_empty() && title_of("&#4294967296;").is_empty() && title_of("&#-1;").is_empty());
    check!("entity zero", title_of("&#0;") == "\0");
    // Seeded random: 3 in-range codepoints, 2 above, 2 below-range forms.
    let mut rng: u64 = 0x1234_5678_9abc_def0;
    let mut next = move || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
    for _ in 0..3 {
        let cp = 0x20 + (next() % 0x2FE0) as u32; // printable-ish, no surrogates
        let expect = char::from_u32(cp).unwrap().to_string();
        check!("entity seeded in-range", title_of(&format!("&#{};", cp)) == expect);
    }
    for _ in 0..2 {
        let cp = 0x110000 + (next() % 0x100000) as u32;
        check!("entity seeded above", title_of(&format!("&#{};", cp)).is_empty());
    }
    check!("entity below-range forms", title_of("&#;").is_empty() && title_of("&#x;").is_empty());

    // ---- episode caps: 199/200/201 + seeded (Jeff) ----
    for (n, want) in [(0usize, 0usize), (1, 1), (199, 199), (200, 200), (201, 200), (300, 200)] {
        check!("rss cap boundary", parse_feed(&rss_n(n)).episodes.len() == want);
        check!("atom cap boundary", parse_feed(&atom_n(n)).episodes.len() == want);
    }
    for (lo, hi) in [(1usize, 199usize), (1, 199), (1, 199), (201, 400), (201, 400), (0, 0), (0, 1)] {
        let n = lo + (next() % ((hi - lo + 1) as u64)) as usize;
        check!("cap seeded rss", parse_feed(&rss_n(n)).episodes.len() == n.min(200));
        check!("cap seeded atom", parse_feed(&atom_n(n)).episodes.len() == n.min(200));
    }

    // ---- state: seeded config (duplicates, resume boundaries) ----
    host::fs::boot_disk::reset(); host::net::reset_all(); host::bundle2::music::reset();
    host::bundle2::notify::reset(); host::drivers::timer::reset(); host::drivers::audio::mp3::reset();
    // Resume seconds: saturating_mul(1000) threshold is
    // 4294967 (limit), with limit-1/limit+1, type max,
    // max-1, halfway max/2, 0, 3 in-range, 2 above.
    let resumes: [u32; 11] = [4294966, 4294967, 4294968, u32::MAX, u32::MAX / 2, 0, 12345, 999999, 4000000, 5000000, u32::MAX - 1];
    let key = |guid: &str| host::bundle2::hex_encode(&host::crypto::sha256::hash(guid.as_bytes())[..8]);
    let mut cfg = String::from("http://example.test/feed.xml\nhttp://example.test/feed.xml\nftp://junk.test/f\nnot a url\n");
    for (i, secs) in resumes.iter().enumerate() {
        cfg.push_str(&format!("pos={}:{}\n", key(&format!("ep{}", i)), secs));
    }
    cfg.push_str(&format!("pos={}:777\n", key("ep5"))); // duplicate: first (0) wins
    cfg.push_str("pos=deadbeef:notanumber\npos=nocolon\n");
    host::fs::boot_disk::seed(CONFIG, cfg.as_bytes());
    let mut feed_xml = String::from("<rss><channel><title>Seeded</title>");
    for i in 0..resumes.len() {
        feed_xml.push_str(&format!("<item><title>Ep{}</title><guid>ep{}</guid><enclosure url=\"http://x.test/ep{}.mp3\"/></item>", i, i, i));
    }
    feed_xml.push_str("</channel></rss>");
    host::net::http::queue(200, feed_xml.as_bytes());
    refresh();
    handle_command("list");
    handle_command("episodes 0");
    host::drivers::audio::mp3::set_probe(Some(128));
    for (i, secs) in resumes.iter().enumerate() {
        host::net::http::queue(200, b"fake mp3 bytes");
        check!("download seeded ep", download(0, i).is_ok());
        play(0, i);
        let plays = host::bundle2::music::plays();
        check!("resume offset saturating", plays.last().map(|(_, off)| *off) == Some(secs.saturating_mul(1000)));
    }
    check!("download notified", host::bundle2::notify::posts().iter().any(|(a, _, _)| a == "Podcast"));
    check!("download again already", download(0, 0).is_ok());
    check!("download bad index", download(9, 0).is_err() && download(0, 99).is_err());
    check!("download usize max index", download(usize::MAX, 0).is_err() && download(0, usize::MAX).is_err());
    let plays_before = host::bundle2::music::plays().len();
    play(usize::MAX, usize::MAX);
    check!("play usize max no panic/no play", host::bundle2::music::plays().len() == plays_before);
    // Config after saves: duplicate feed/pos lines gone.
    let saved = String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("config dedup feed", saved.matches("http://example.test/feed.xml").count() == 1);
    check!("config dedup pos first wins", saved.matches(&format!("pos={}:", key("ep5"))).count() == 1 && saved.contains(&format!("pos={}:0\n", key("ep5"))));
    check!("config pos max kept", saved.contains(&format!("pos={}:4294967295\n", key("ep3"))));
    // Played-time addition: 2.5s of playback on ep5 (resume 0).
    host::bundle2::music::set_advance_ms(2500);
    play(0, 5);
    let saved = String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("played seconds recorded", saved.contains(&format!("pos={}:2\n", key("ep5"))));
    // Huge played time on ep3 (resume MAX): saturates, stays MAX.
    host::bundle2::music::set_advance_ms((u32::MAX as u64 + 10) * 1000);
    play(0, 3);
    let saved = String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("played saturates at max", saved.contains(&format!("pos={}:4294967295\n", key("ep3"))));
    host::bundle2::music::set_advance_ms(0);

    // ---- add_feed validation + size boundaries ----
    check!("add newline url rejected", add_feed("http://x.test/feed.xml\npos=deadbeef:999999").is_err());
    check!("add space url rejected", add_feed("http://x.test/feed .xml").is_err());
    check!("add ftp rejected", add_feed("ftp://x.test/feed.xml").is_err());
    check!("add httpevil rejected", add_feed("httpevil://x.test/feed.xml").is_err());
    check!("add empty rejected", add_feed("").is_err());
    check!("add duplicate rejected", add_feed("http://example.test/feed.xml").is_err());
    host::net::http::queue(200, rss.as_bytes());
    check!("add feed ok", add_feed("http://example.test/other.xml").is_ok());
    host::net::http::queue(404, b"nope");
    check!("add feed http error", add_feed("http://example.test/missing.xml").is_err());
    host::net::http::queue_err("boom");
    check!("add feed net error", add_feed("http://example.test/down.xml").is_err());
    // Feed size cap 4 MiB: limit-1 / limit / limit+1.
    for (pad_to, ok) in [(4 * 1024 * 1024 - 1usize, true), (4 * 1024 * 1024, true), (4 * 1024 * 1024 + 1, false)] {
        let mut body = rss.as_bytes().to_vec();
        body.resize(pad_to, b' ');
        host::net::http::queue(200, &body);
        check!("feed size boundary", add_feed(&format!("http://example.test/pad{}.xml", pad_to)).is_ok() == ok);
    }
    // Episode size cap 64 MiB: limit+1 rejected (exact
    // limit would write a 64 MiB in-memory file; the
    // comparison is the same <= as the feed cap above).
    // Fresh feed/episode (seeded eps already downloaded):
    let cap_rss = rss.replace("<guid>ep1</guid>", "<guid>cap-ep</guid>");
    host::net::http::queue(200, cap_rss.as_bytes());
    check!("add for episode cap", add_feed("http://example.test/cap.xml").is_ok());
    let cap_feed = 2 + 2; // seeded, other, pad limit-1, pad limit, cap = index 4
    host::net::http::queue(200, &vec![0u8; 64 * 1024 * 1024 + 1]);
    check!("episode too large", download(cap_feed, 0).is_err());
    host::drivers::audio::mp3::set_probe(None);
    host::net::http::queue(200, b"not mp3");
    check!("episode not mp3", download(cap_feed, 0).is_err());
    host::drivers::audio::mp3::set_probe(Some(128));

    // ---- handle_command index parsing ----
    let plays_before = host::bundle2::music::plays().len();
    handle_command("play 99999999999999999999999999 0");
    handle_command("download 0 xyz");
    handle_command("episodes 99999999999999999999999999");
    handle_command("episodes -1");
    check!("bad indices do not play feed 0", host::bundle2::music::plays().len() == plays_before);
    handle_command("opml export /OUT.OPML");
    check!("opml export file", host::fs::boot_disk::snapshot("/OUT.OPML").map(|d| String::from_utf8_lossy(&d).contains("xmlUrl")).unwrap_or(false));
    host::fs::boot_disk::seed("/IN.OPML", b"<opml><body><outline xmlUrl=\"http://example.test/imported.xml\"/><outline xmlUrl=\"httpevil://x.test/f\"/></body></opml>");
    host::net::http::queue(200, rss.as_bytes());
    handle_command("opml import /IN.OPML");
    let saved = String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("opml import added, httpevil skipped", saved.contains("http://example.test/imported.xml") && !saved.contains("httpevil"));
    handle_command("remove 99999999999999999999999999");
    handle_command("remove 0");
    handle_command("list");
    handle_command("bogus");
    handle_command("");

    println!("PASS {} FAIL {}", unsafe { PASS }, unsafe { FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
