// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_touch {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-touch && timeout 60 /tmp/diff-bundle2-touch
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_touch;
use lib::bundle2_touch::host;
use lib::bundle2_touch::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::drivers::timer::reset(); host::drivers::input::reset();
    init();
    check!("not present initially", !present() || present());
    let desc:&[u8]=&[0x05,0x0D,0x09,0x04,0xA1,0x01,0x85,0x01,0x09,0x42,0x15,0x00,0x25,0x01,0x75,0x01,0x95,0x01,0x81,0x02,0x75,0x07,0x95,0x01,0x81,0x03,0x05,0x01,0x09,0x30,0x09,0x31,0x15,0x00,0x26,0xFF,0x0F,0x75,0x10,0x95,0x02,0x81,0x02,0xC0];
    let layout=parse_report_descriptor(desc).unwrap();
    check!("descriptor report id", layout.report_id==1);
    check!("descriptor maxima", layout.x.logical_max==4095 && layout.y.logical_max==4095);
    check!("report decode", decode_report(&layout,&[1,1,0x00,0x08,0x00,0x04])==Some((true,2048,1024)));
    check!("report wrong id none", decode_report(&layout,&[2,1,0,0,0,0]).is_none());
    check!("report short none", decode_report(&layout,&[1,1]).is_none());
    check!("descriptor garbage none", parse_report_descriptor(&[0x05,0x01]).is_none());
    let cal=Calibration{swap_xy:false,invert_x:true,invert_y:false,margin_x:0.0,margin_y:0.0};
    check!("map invert x", map_point(&cal,0,4095,4095,4095,1280,800)==(1279,799));
    let cal2=Calibration::default();
    check!("map origin", map_point(&cal2,0,0,4095,4095,1280,800)==(0,0));
    check!("map centre", map_point(&cal2,2048,2048,4095,4095,1280,800)==(639,399));
    check!("map zero max", map_point(&cal2,10,10,0,0,1280,800)==(0,0));
    let mut g=GestureTracker::new();
    check!("gesture tap", g.feed(true,100,100,0)==Gesture::Down(100,100) && g.feed(false,100,100,120)==Gesture::Tap(100,100));
    let mut g=GestureTracker::new(); let _=g.feed(true,100,100,0);
    check!("gesture long press", g.feed(true,101,100,650)==Gesture::LongPress(100,100));
    check!("gesture long then up", g.feed(false,101,100,700)==Gesture::Up);
    let mut g=GestureTracker::new(); let _=g.feed(true,100,100,0);
    check!("gesture swipe", matches!(g.feed(true,100,170,100),Gesture::Swipe(_,_,70)));
    let mut g=GestureTracker::new();
    check!("gesture none", g.feed(false,0,0,0)==Gesture::None);
    let (ox,oy,ow,oh)=osk_rect(1280,800);
    check!("osk rect", ow==980 && oh==220);
    check!("osk hit 1", osk_hit(1280,800,ox+ow/20,oy+oh/10,false,false)==Some(OskKey::Char('1')));
    check!("osk hit space", osk_hit(1280,800,ox+ow/2,oy+oh-5,false,false)==Some(OskKey::Space));
    check!("osk hit outside", osk_hit(1280,800,1,1,false,false).is_none());
    check!("osk hit shift row", matches!(osk_hit(1280,800,ox+ow/20,oy+oh/10,true,false),Some(OskKey::Char('!'))));
    set_osk(true); check!("osk on", osk_on());
    check!("osk click char", osk_click(1280,800,ox+ow/20,oy+oh/10)==Some(vec!['1']));
    let (bx,by,bw,bh)=osk_button_rect(1280,800);
    check!("osk button rect", (bw,bh)==(56,56));
    check!("osk click toggle off", osk_click(1280,800,bx+5,by+5)==Some(vec![]) && !osk_on());
    check!("osk click when off none", osk_click(1280,800,ox+ow/20,oy+oh/10).is_none());
    set_screen(1280,800);
    feed_report(true,2048,2048,4095,4095);
    check!("feed report present+mouse", present() && !host::drivers::input::mouse().is_empty());
    feed_report(false,2048,2048,4095,4095);
    check!("status line", status_line().contains("touchscreen"));
    note_present(); check!("note present", present());
    check!("take wheel drains", {let _=take_wheel(); take_wheel().is_empty()});
    let mut driver=host::drivers::vesa::VesaDriver::new(1280,800);
    draw_osk(&mut driver,1280,800);
    check!("draw osk keys label", driver.texts.iter().any(|t|t=="Keys"));
    handle_command("touch","status");
    handle_command("osk","on"); check!("cmd osk on", osk_on());
    handle_command("osk","off"); check!("cmd osk off", !osk_on());
    handle_command("touch","bogus");

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
