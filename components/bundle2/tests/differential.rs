// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2 {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2 && timeout 60 /tmp/diff-bundle2
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2;
use lib::bundle2::host;
use lib::bundle2::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all(); host::reset_calls();
    check!("hex empty", hex_encode(&[])=="");
    check!("hex encode", hex_encode(&[0x00,0xab,0xff,0x10])=="00abff10");
    check!("hex decode", hex_decode("00ABff10")==Some(vec![0,0xab,0xff,0x10]));
    check!("hex decode trim finding", hex_decode("  ab \n")==Some(vec![0xab]));
    check!("hex decode odd none", hex_decode("abc").is_none());
    check!("hex decode bad none", hex_decode("zz").is_none());
    check!("hex decode empty", hex_decode("")==Some(vec![]));
    check!("b64 encode", b64_encode(b"hello")=="aGVsbG8=" && b64_encode(b"h")=="aA==" && b64_encode(b"")== "");
    check!("b64 decode", b64_decode("aGVsbG8=")==Some(b"hello".to_vec()));
    check!("b64 decode ignores after = finding", b64_decode("aA==GARBAGE")==Some(b"h".to_vec()));
    check!("b64 decode unpadded finding", b64_decode("aGVsbG8")==Some(b"hello".to_vec()));
    check!("b64 decode single char none", b64_decode("a").is_none());
    check!("b64 decode bad char none", b64_decode("a*==").is_none());
    check!("b64 roundtrip 32", b64_decode(&b64_encode(&[7u8;32]))==Some(vec![7u8;32]));
    host::fs::boot_disk::seed("/T.TXT", b"# comment\n a = 1 \nbadline\nb=x=y\na=2\n\n");
    let kv = read_kv("/T.TXT");
    check!("kv parse drops badline", kv.len()==3);
    check!("kv get first duplicate finding", kv_get(&kv,"a")==Some("1"));
    check!("kv value with =", kv_get(&kv,"b")==Some("x=y"));
    check!("kv missing file empty", read_kv("/NOPE.TXT").is_empty());
    check!("kv_set updates first", kv_set("/T.TXT","a","9") && kv_get(&read_kv("/T.TXT"),"a")==Some("9"));
    check!("kv_set appends", kv_set("/T.TXT","c","3") && kv_get(&read_kv("/T.TXT"),"c")==Some("3"));
    check!("write_kv", write_kv("/W.TXT",&[("k".into(),"v".into())]) && host::fs::boot_disk::snapshot("/W.TXT")==Some(b"k=v\n".to_vec()));
    check!("parse ipv4", parse_ipv4("192.168.1.20").map(|i|i.as_bytes())==Some([192,168,1,20]));
    check!("parse ipv4 plus/zero finding", parse_ipv4("+1.02.3.4").map(|i|i.as_bytes())==Some([1,2,3,4]));
    check!("parse ipv4 rejects", parse_ipv4("1.2.3").is_none() && parse_ipv4("1.2.3.4.5").is_none() && parse_ipv4("256.1.1.1").is_none() && parse_ipv4("a.b.c.d").is_none());
    check!("fmt ipv4", fmt_ipv4(host::net::Ipv4Address::new([10,0,0,1]))=="10.0.0.1");
    check!("tcp send chunks", tcp_send_all(host::net::tcp::ConnectionId::new(7),&vec![1u8;2500]) && host::net::tcp::sent().iter().map(|(_,d)|d.len()).collect::<Vec<_>>()==vec![1200,1200,100]);
    host::net::tcp::inject(80,9,b"hello");
    let mut into = Vec::new();
    check!("tcp recv", tcp_recv_available(host::net::tcp::ConnectionId::new(9),&mut into)==5 && into==b"hello".to_vec());
    check!("tcp recv empty", tcp_recv_available(host::net::tcp::ConnectionId::new(9),&mut into)==0);
    check!("ensure network dhcp", !ensure_network()==false && host::net::dhcp::calls()==1);
    host::net::set_ip([192,168,1,2]);
    check!("ensure network configured no dhcp", ensure_network() && host::net::dhcp::calls()==1);
    init();
    let calls1 = host::calls();
    check!("init starts siblings", calls1==vec!["wallpaper::init","touch::init","notify::init","smb::init","vnc::init","wireguard::init","drive::init"]);
    init();
    check!("init one-shot finding", host::calls()==calls1);
    check!("dispatch notify", handle_command("notify status"));
    check!("dispatch wg", handle_command("wg"));
    check!("dispatch osk", handle_command("osk on"));
    check!("dispatch bundle2test", handle_command("bundle2test"));
    check!("dispatch unknown false", !handle_command("frobnicate x"));
    check!("dispatch leading space false finding", !handle_command(" notify status"));
    check!("dispatch empty false", !handle_command(""));
    poll();
    check!("poll pumps services", host::calls().iter().filter(|c|*c=="notify::poll").count()==1 && host::calls().iter().filter(|c|*c=="drive::poll").count()==1);
    help_lines();

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
