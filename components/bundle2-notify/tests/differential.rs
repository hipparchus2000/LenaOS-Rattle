// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_notify {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-notify && timeout 60 /tmp/diff-bundle2-notify
// Delete tests/lib.rs afterwards.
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

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
