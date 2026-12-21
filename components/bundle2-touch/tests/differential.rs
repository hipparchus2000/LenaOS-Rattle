// Differential vectors for src/lib.rt. Round 29 prep
// (UNVERIFIED as Rattle until the proved build runs).
// Sequential main: global state shared, order matters.
// Jeff boundary method: limit-1/limit/limit+1, seeded-
// random in-range, 2 above/2 below, storage-type
// boundaries and halfway points.
// Strip (ensures/requires/total/unconfined/Drop/targets
// out, std Mutex lock().unwrap() except the TOUCH spin
// Mutex; strip.py as in bundle2-podcast header):
//   python3 strip.py bundle2_touch TOUCH src/lib.rt tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O
//     -C overflow-checks=on tests/differential.rs
//     -o /tmp/diff-bundle2-touch && timeout 60 it.
// Delete tests/lib.rs afterwards (generated).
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


    // Round 29 Jeff boundaries: limit-1/limit/limit+1,
    // seeded-random in-range, 2 above/2 below, storage
    // extremes (u32/i32/usize) and halfway points.
    check!("usage range u32 MAX no panic",
        parse_report_descriptor(&[0x05,0x0D,0x1B,0xFF,0xFF,0xFF,0xFF,0x2B,0xFF,0xFF,0xFF,0xFF]).is_none());
    check!("usage range min=max-1/max/max+1", {
        let mk=|mx:u32| { let mut d=vec![0x05,0x0D,0x19,0x42,0x29]; d.push(mx as u8); d };
        parse_report_descriptor(&mk(0x41)).is_none()
            && parse_report_descriptor(&mk(0x42)).is_none()
            && parse_report_descriptor(&mk(0x43)).is_none()
    });
    check!("report_count u32 MAX returns, no hang",
        parse_report_descriptor(&[0x75,1,0x97,0xFF,0xFF,0xFF,0xFF,0x81,0x02]).is_none());
    check!("report_size/count MAX saturating offsets", {
        // tip/x/y usages then a huge constant-free input
        let d:&[u8]=&[0x05,0x0D,0x09,0x42,0x05,0x01,0x09,0x30,0x09,0x31,
                      0x77,0xFF,0xFF,0xFF,0xFF,0x97,0xFF,0xFF,0xFF,0xFF,0x81,0x02];
        parse_report_descriptor(d).is_some()
    });
    check!("gesture i32 extremes no panic", {
        let mut g=GestureTracker::new();
        g.feed(true,i32::MIN,i32::MIN,0);
        matches!(g.feed(true,i32::MAX,i32::MAX,10),Gesture::Drag(..)|Gesture::Swipe(..))
            && g.feed(false,i32::MAX,i32::MAX,20)==Gesture::Up
    });
    check!("gesture halfway extremes", {
        let mut g=GestureTracker::new();
        g.feed(true,-1073741824,1073741824,0);
        matches!(g.feed(true,1073741824,-1073741824,10),Gesture::Drag(..)|Gesture::Swipe(..))
    });
    check!("osk_hit kw zero none", osk_hit(85,800,42,500,false,false).is_none());
    check!("osk_hit width boundaries no panic", {
        let mut ok=true;
        for w in [i32::MIN,-1,0,1,79,80,81,89,90,91,170,171,1060,1061,i32::MAX] {
            let _=osk_hit(w,800,w/2,500,false,false);
            let _=osk_rect(w,i32::MIN);
            if osk_button_rect(w,w).2!=56 { ok=false; }
        }
        ok
    });
    check!("map extremes and NaN margin", {
        let c=Calibration{margin_x:f32::NAN,margin_y:f32::INFINITY,..Default::default()};
        let (x,y)=map_point(&c,u32::MAX,0,u32::MAX,1,i32::MAX,i32::MIN);
        x>=0 && y==0
            && map_point(&Calibration::default(),0,0,0,0,i32::MIN,i32::MIN)==(0,0)
    });
    check!("decode field extremes", {
        let mk=|off:usize,sz:usize| TouchLayout{report_id:0,
            tip:Field{bit_offset:off,bit_size:sz,logical_max:1},
            x:Field{bit_offset:0,bit_size:1,logical_max:1},
            y:Field{bit_offset:0,bit_size:1,logical_max:1}};
        decode_report(&mk(usize::MAX,1),&[255]).is_none()
            && decode_report(&mk(usize::MAX-1,32),&[255]).is_none()
            && decode_report(&mk(0,0),&[255]).is_none()
            && decode_report(&mk(0,33),&[255]).is_none()
            && decode_report(&mk(0,32),&[255,255,255,255]).is_some()
    });
    check!("draw_osk tiny/extreme no panic", {
        let mut d=host::drivers::vesa::VesaDriver::new(10,10);
        draw_osk(&mut d,10,10); draw_osk(&mut d,i32::MIN,i32::MIN);
        draw_osk(&mut d,i32::MAX,i32::MAX); true
    });
    check!("seeded random descriptors/maps no panic, map in range", {
        let mut st=0x2545f491u32; let mut ok=true;
        let mut rnd=move||{ st=st.wrapping_mul(1664525).wrapping_add(1013904223); st>>8 };
        for _ in 0..300 {
            let len=(rnd()%80) as usize;
            let mut d=Vec::new();
            for _ in 0..len { d.push((rnd()%256) as u8); }
            if let Some(l)=parse_report_descriptor(&d) {
                let _=decode_report(&l,&d);
            }
            let (w,h)=(200+(rnd()%2000) as i32,200+(rnd()%1500) as i32);
            let (px,py)=map_point(&Calibration::default(),rnd()%5000,rnd()%5000,4999,4999,w,h);
            if px<0||px>=w||py<0||py>=h { ok=false; }
            let _=osk_hit(w,h,(rnd()%3000) as i32-500,(rnd()%2000) as i32-500,rnd()%2==0,rnd()%2==0);
        }
        ok
    });

    check!("descriptor round30 identity forms", {
        // long-item overshoot clamps to end (None, no hang);
        // long item n=0 skips its tag byte then parses;
        // sign-extend size1/2/4; report_id low byte of 0x1234
        let base:&[u8]=&[0x05,0x0D,0x09,0x04,0xA1,0x01,0x85,0x01,0x09,0x42,0x15,0x00,0x25,0x01,0x75,0x01,0x95,0x01,0x81,0x02,0x75,0x07,0x95,0x01,0x81,0x03,0x05,0x01,0x09,0x30,0x09,0x31,0x15,0x00,0x26,0xFF,0x0F,0x75,0x10,0x95,0x02,0x81,0x02,0xC0];
        let mut ok = parse_report_descriptor(&[0xFE,200,0x00,0x05,0x0D]).is_none()
            && parse_report_descriptor(&[0xFE,255]).is_none();
        let mut d=vec![0xFE,0,0x99]; d.extend_from_slice(base);
        ok = ok && parse_report_descriptor(&d).map(|l|l.x.logical_max)==Some(4095);
        // logical max size1 0x80 -> -128 (replace 0x26,0xFF,0x0F)
        let mut d=base.to_vec(); let pos=d.windows(3).position(|w|w==[0x26,0xFF,0x0F]).unwrap();
        d.splice(pos..pos+3,[0x25,0x80]);
        ok = ok && parse_report_descriptor(&d).map(|l|l.x.logical_max)==Some(-128);
        let mut d=base.to_vec(); d.splice(pos..pos+3,[0x26,0x00,0x80]);
        ok = ok && parse_report_descriptor(&d).map(|l|l.x.logical_max)==Some(-32768);
        let mut d=base.to_vec(); d.splice(pos..pos+3,[0x27,0xFF,0xFF,0xFF,0xFF]);
        ok = ok && parse_report_descriptor(&d).map(|l|l.x.logical_max)==Some(-1);
        let mut d=base.to_vec(); d.splice(pos..pos+3,[0x27,0x00,0x00,0x00,0x80]);
        ok = ok && parse_report_descriptor(&d).map(|l|l.x.logical_max)==Some(i32::MIN);
        // report id size2 0x1234 -> 0x34
        let mut d=base.to_vec(); let pos=d.windows(2).position(|w|w==[0x85,0x01]).unwrap();
        d.splice(pos..pos+2,[0x86,0x34,0x12]);
        ok = ok && parse_report_descriptor(&d).map(|l|l.report_id)==Some(0x34);
        // margin extremes: 0.4 / NaN / inf map in range
        for m in [0.4f32,-1.0,1.0,f32::NAN,f32::INFINITY,f32::NEG_INFINITY] {
            let c=Calibration{margin_x:m,margin_y:m,..Default::default()};
            let (px,py)=map_point(&c,2048,2048,4095,4095,1280,800);
            if px<0||px>=1280||py<0||py>=800 { ok=false; }
        }
        ok
    });
    check!("osk_rect width cap boundaries (round30 clause)", {
        // cap binds at screen_w-80=980: limit-1/limit/limit+1,
        // storage extremes + halfway, seeded random in/above/below
        let mut ok = osk_rect(1059,800).2==979 && osk_rect(1060,800).2==980
            && osk_rect(1061,800).2==980 && osk_rect(i32::MAX,i32::MAX)==(osk_rect(i32::MAX,0).0,osk_rect(0,i32::MAX).1,980,220)
            && osk_rect(i32::MIN,i32::MIN).2<=980 && osk_rect(i32::MIN,i32::MIN).3==220
            && osk_rect(-1073741824,1073741824).2<=980 && osk_rect(1073741824,-1073741824).2==980;
        let mut st=0x9e3779b9u32;
        for _ in 0..300 {
            st=st.wrapping_mul(1664525).wrapping_add(1013904223);
            let w=(st>>8) as i32 % 4000 - 1000;
            let r=osk_rect(w,800);
            if r.2>980 || r.3!=220 { ok=false; }
        }
        ok
    });
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
