// Differential vectors for src/lib.rt. Round 29 prep
// (UNVERIFIED as Rattle until the proved build runs).
// Sequential main: global state shared, order matters.
// Jeff boundary method: limit-1/limit/limit+1, seeded-
// random in-range, 2 above/2 below, storage-type
// boundaries and halfway points.
// Strip (ensures/requires/total/unconfined/Drop/targets
// out, std Mutex lock().unwrap() except the STATE spin
// Mutex; strip.py as in bundle2-podcast header):
//   python3 strip.py bundle2_notify STATE src/lib.rt tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O
//     -C overflow-checks=on tests/differential.rs
//     -o /tmp/diff-bundle2-notify && timeout 60 it.
// Delete tests/lib.rs afterwards (generated).
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_notify;
use lib::bundle2_notify::host;
use lib::bundle2_notify::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all(); host::drivers::timer::reset(); host::platform::accessibility::reset();
    init();
    check!("not paired initially", !paired());
    poll();
    check!("poll unpaired noop", host::net::udp::sent().is_empty());
    let token=[7u8;16];
    let msg="NOTIFY\n42\nMail\nHello\nWorld";
    let good=host::bundle2::hex_encode(&host::crypto::sha256::hmac(&token,msg.as_bytes()));
    check!("verify accepts", verify_inbound(&token,41,42,&good,"Mail","Hello","World").is_ok());
    check!("verify uppercase hmac", verify_inbound(&token,41,42,&good.to_ascii_uppercase(),"Mail","Hello","World").is_ok());
    check!("verify replay", verify_inbound(&token,42,42,&good,"Mail","Hello","World")==Err("replayed or stale counter"));
    check!("verify bad hmac", verify_inbound(&token,41,42,&"00".repeat(32),"Mail","Hello","World")==Err("bad hmac"));
    check!("verify field too long", verify_inbound(&token,41,42,&good,&"a".repeat(65),"Hello","World")==Err("field too long"));
    check!("verify counter checked first finding", verify_inbound(&token,42,42,"zz","Mail","Hello","World")==Err("replayed or stale counter"));
    check!("toast rects", toast_rects(1280,2)==vec![(924,36,340,68),(924,112,340,68)]);
    check!("toast rects narrow finding", toast_rects(300,1)[0].0<0);
    check!("toast rects zero", toast_rects(1280,0).is_empty());
    post("Drive","Sync done","3 files");
    check!("post unpaired works finding", toasts().len()==1 && toasts()[0].outbound);
    check!("post announced", host::platform::accessibility::said().len()==1);
    host::drivers::timer::advance_ms(9000);
    check!("toast expires at 9s", toasts().is_empty());
    post("A","T","B"); dismiss_toasts();
    check!("dismiss toasts", toasts().is_empty());
    // pair via config + init path is one-shot state; use command pair
    host::net::set_ip([192,168,1,5]);
    handle_command("pair");
    check!("paired after pair cmd", paired());
    check!("pair binds ports", host::net::udp::bound().contains(&UDP_PORT) && host::net::tcp::listening().contains(&HTTP_PORT));
    let cfg=String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("token persisted plaintext finding", cfg.contains("token=") && cfg.contains("enabled=1"));
    handle_command("list");
    handle_command("send Title :: Body text");
    handle_command("clear");
    handle_command("status");
    handle_command("unpair");
    check!("unpaired", !paired());
    check!("unpair persists off", String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("enabled=0"));
    let mut driver=host::drivers::vesa::VesaDriver::new(1280,800);
    post("X","Hello","World");
    draw_toasts(&mut driver,1280);
    check!("draw toasts records", driver.texts.iter().any(|t|t.contains("Hello")));
    // UDP inbound with known token via config re-init
    host::fs::boot_disk::seed(CONFIG, format!("enabled=1\ntoken={}\ncounter=0\n", host::bundle2::hex_encode(&token)).as_bytes());
    init();
    check!("re-paired from config", paired());
    let h=host::bundle2::hex_encode(&host::crypto::sha256::hmac(&token,b"NOTIFY\n1\nMail\nHi\nBody"));
    host::net::udp::inject(UDP_PORT,[192,168,1,9],5000,format!("LENA1 NOTIFY 1 {} Mail\tHi\tBody",h).as_bytes());
    poll();
    check!("udp notify accepted toast", toasts().iter().any(|n|n.app=="Mail" && n.title=="Hi"));
    check!("udp notify reply sent", !host::net::udp::sent().is_empty());
    host::net::udp::inject(UDP_PORT,[192,168,1,9],5000,format!("LENA1 NOTIFY 1 {} Mail\tHi\tBody",h).as_bytes());
    poll();
    check!("udp replay rejected count", toasts().iter().filter(|n|n.title=="Hi").count()==1);
    handle_command("bogus");


    // Round 29 Jeff boundaries + seeded random + extremes.
    check!("toast rects width boundaries", {
        toast_rects(355,1)[0].0==-1 && toast_rects(356,1)[0].0==0
            && toast_rects(357,1)[0].0==1
            && toast_rects(i32::MIN,1)[0].0==i32::MIN
            && toast_rects(i32::MAX,2).len()==2
    });
    check!("verify field length boundaries", {
        let tok=[7u8;16];
        let mk=|app:&str,title:&str,body:&str| {
            let m=format!("NOTIFY\n9\n{}\n{}\n{}",app,title,body);
            host::bundle2::hex_encode(&host::crypto::sha256::hmac(&tok,m.as_bytes()))
        };
        let (a64,t200,b1000)=("a".repeat(64),"t".repeat(200),"b".repeat(1000));
        verify_inbound(&tok,8,9,&mk(&a64,&t200,&b1000),&a64,&t200,&b1000).is_ok()
            && verify_inbound(&tok,8,9,&mk(&"a".repeat(65),&t200,&b1000),&"a".repeat(65),&t200,&b1000)==Err("field too long")
            && verify_inbound(&tok,8,9,&mk(&a64,&"t".repeat(201),&b1000),&a64,&"t".repeat(201),&b1000)==Err("field too long")
            && verify_inbound(&tok,8,9,&mk(&a64,&t200,&"b".repeat(1001)),&a64,&t200,&"b".repeat(1001))==Err("field too long")
    });
    check!("verify counter boundaries/extremes", {
        let tok=[7u8;16];
        let m="NOTIFY\n1\nA\nT\nB";
        let h=host::bundle2::hex_encode(&host::crypto::sha256::hmac(&tok,m.as_bytes()));
        verify_inbound(&tok,0,0,&h,"A","T","B")==Err("replayed or stale counter")
            && verify_inbound(&tok,0,1,&h,"A","T","B").is_ok()
            && verify_inbound(&tok,u64::MAX,u64::MAX,&h,"A","T","B")==Err("replayed or stale counter")
            && verify_inbound(&tok,u64::MAX-1,u64::MAX,&h,"A","T","B")==Err("bad hmac")
    });
    check!("sha256/hmac/hex vectors and boundaries", {
        host::bundle2::hex_encode(&host::crypto::sha256::hash(b""))
            =="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
            && host::bundle2::hex_encode(&host::crypto::sha256::hash(b"abc"))
            =="ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            && host::bundle2::hex_decode("").unwrap().is_empty()
            && host::bundle2::hex_decode("0").is_none()
            && host::bundle2::hex_decode("FF").unwrap()==vec![255]
            && host::bundle2::hex_decode("zz").is_none()
            && host::bundle2::hex_encode(&[]).is_empty()
    });
    check!("content-length u64 MAX poll no panic", {
        host::net::tcp::inject(HTTP_PORT,77,
            b"POST /notify HTTP/1.1\r\nContent-Length: 18446744073709551615\r\n\r\nx");
        poll(); true
    });
    check!("post caps toasts at 4", {
        for i in 0..70 { post("A",&format!("T{}",i),"B"); }
        toasts().len()<=4
    });
    check!("seeded random verify/toast no panic", {
        let mut st=0x9e3779b9u32; let mut ok=true;
        let mut rnd=move||{ st=st.wrapping_mul(1664525).wrapping_add(1013904223); st>>8 };
        let tok=[3u8;16];
        for _ in 0..200 {
            let counter=(rnd() as u64)<<20 | (rnd() as u64);
            let h=format!("{:064x}",rnd());
            if verify_inbound(&tok,counter,counter.saturating_add(1),&h,"A","T","B").is_ok() { ok=false; }
            let n=(rnd()%65) as usize;
            if toast_rects((rnd()%4000) as i32-1000,n).len()!=n { ok=false; }
        }
        ok
    });

    // Round 29 fix slice: counted/host helper
    // extremes (fill_bytes stream, hex masks,
    // tcp chunking, constant-time compare).
    check!("fill_bytes deterministic stream", {
        host::crypto::rng::reset();
        let mut a=[0u8;20]; host::crypto::rng::fill_bytes(&mut a);
        host::crypto::rng::reset();
        let mut b=[0u8;20]; host::crypto::rng::fill_bytes(&mut b);
        a==b && a.iter().any(|&x|x!=0)
    });
    check!("hex_decode masks and cases",
        host::bundle2::hex_decode("aF").unwrap()==vec![0xaf]
            && host::bundle2::hex_decode("0123456789abcdef").unwrap().len()==8
            && host::bundle2::hex_decode("gg").is_none());
    check!("constant_time_eq boundaries",
        host::crypto::constant_time_eq(b"",b"")
            && host::crypto::constant_time_eq(b"abc",b"abc")
            && !host::crypto::constant_time_eq(b"abc",b"abd")
            && !host::crypto::constant_time_eq(b"abc",b"ab"));
    check!("tcp_send_all chunk boundaries", {
        host::net::reset_all();
        let id=host::net::tcp::ConnectionId::new(1);
        let ok0=host::bundle2::tcp_send_all(id,&[]);
        let n0=host::net::tcp::sent().len();
        let ok1=host::bundle2::tcp_send_all(id,&vec![7u8;1200]);
        let n1=host::net::tcp::sent().len();
        let ok2=host::bundle2::tcp_send_all(id,&vec![7u8;1201]);
        ok0 && ok1 && ok2 && n0==0 && n1==1
            && host::net::tcp::sent().len()==3
    });
    check!("toast rects count boundaries",
        toast_rects(1280,0).is_empty()
            && toast_rects(1280,1).len()==1
            && toast_rects(1280,65).len()==65
            && toast_rects(i32::MIN,4)[3].1==36+3*76);

    check!("poll json escapes quote/newline/backslash/utf8", {
        let tok=[7u8;16];
        host::fs::boot_disk::seed(CONFIG,
            format!("enabled=1\ntoken={}\ncounter=0\n",
                host::bundle2::hex_encode(&tok)).as_bytes());
        init();
        post("A\"B", "T\nX", "caf\u{e9}\\end");
        let h=host::bundle2::hex_encode(
            &host::crypto::sha256::hmac(&tok, b"POLL\n1"));
        host::net::udp::inject(UDP_PORT,[192,168,1,9],5000,
            format!("LENA1 POLL 1 {}",h).as_bytes());
        poll();
        let sent=host::net::udp::sent();
        let reply=sent.last()
            .map(|(_,_,_,d)| String::from_utf8_lossy(d).into_owned())
            .unwrap_or_default();
        reply.contains("A\\\"B")
            && reply.contains("T\\nX")
            && reply.contains("caf\u{e9}\\\\end")
    });

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
