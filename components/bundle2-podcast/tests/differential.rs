// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_podcast {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-podcast && timeout 60 /tmp/diff-bundle2-podcast
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_podcast;
use lib::bundle2_podcast::host;
use lib::bundle2_podcast::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all(); host::bundle2::music::reset(); host::bundle2::notify::reset(); host::drivers::timer::reset();
    let rss=r#"<?xml version="1.0"?><rss><channel><title>Test &amp; Co</title>
<item><title>Episode One</title><guid>ep1</guid><pubDate>Mon, 15 Dec 2026</pubDate>
<itunes:duration>12:34</itunes:duration><enclosure url="http://example.test/ep1.mp3" type="audio/mpeg"/></item>
<item><title>No Audio</title><guid>ep2</guid></item>
</channel></rss>"#;
    let feed=parse_feed(rss);
    check!("rss title unescaped", feed.title=="Test & Co");
    check!("rss episodes skip no-enclosure", feed.episodes.len()==1 && feed.episodes[0].url.ends_with("ep1.mp3") && feed.episodes[0].duration=="12:34");
    let atom=r#"<feed><title>Atom Show</title><entry><title>A1</title><id>urn:1</id>
<updated>2026-12-15</updated><link rel="alternate" href="http://example.test/"/>
<link rel="enclosure" href="http://example.test/a1.mp3"/></entry></feed>"#;
    let feed=parse_feed(atom);
    check!("atom parse", feed.title=="Atom Show" && feed.episodes.len()==1 && feed.episodes[0].url.ends_with("a1.mp3"));
    check!("empty feed", parse_feed("").episodes.is_empty() && parse_feed("").title.is_empty());
    check!("cdata title", parse_feed("<rss><channel><title><![CDATA[My Show]]></title></channel></rss>").title=="My Show");
    check!("numeric entity", parse_feed("<rss><channel><title>A &#38; B</title></channel></rss>").title=="A & B");
    let feeds=vec![Feed{url:"http://example.test/feed.xml?a=1&b=2".into(),title:"Test & Co".into(),episodes:vec![]}];
    let opml=make_opml(&feeds);
    check!("opml roundtrip", parse_opml(&opml)==vec!["http://example.test/feed.xml?a=1&b=2".to_string()]);
    check!("opml dedup", parse_opml("<outline xmlUrl=\"http://x.test/f\"/><outline xmlUrl='http://x.test/f'/>")==vec!["http://x.test/f".to_string()]);
    check!("opml non-http dropped", parse_opml("<outline xmlUrl=\"ftp://x.test/f\"/>").is_empty());
    // add_feed through stub http
    host::net::http::queue(200,&[],rss.as_bytes());
    check!("add feed ok", add_feed("http://example.test/feed.xml").is_ok());
    check!("add feed persisted", String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("http://example.test/feed.xml"));
    host::net::http::queue(404,&[],b"nope");
    check!("add feed http error", add_feed("http://example.test/missing.xml").is_err());
    handle_command("list");
    handle_command("episodes 0");
    // download episode 0
    host::drivers::audio::mp3::set_probe(Some(128));
    host::net::http::queue(200,&[],b"fake mp3 bytes");
    let dl=download(0,0);
    check!("download ok", dl.is_ok());
    check!("download notified", host::bundle2::notify::posts().iter().any(|(a,_,_)|a=="Podcast"));
    check!("download again already", download(0,0).is_ok());
    check!("download bad index", download(9,0).is_err() && download(0,9).is_err());
    play(0,0);
    check!("play via music edge", host::bundle2::music::plays().len()==1);
    handle_command("opml export /OUT.OPML");
    check!("opml export file", host::fs::boot_disk::snapshot("/OUT.OPML").map(|d|String::from_utf8_lossy(&d).contains("xmlUrl")).unwrap_or(false));
    handle_command("remove 0");
    handle_command("list");
    handle_command("bogus");

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
