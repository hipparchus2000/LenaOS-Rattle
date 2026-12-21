// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
// Strip (round 25): drop clauses/unconfined/Drop/targets,
// unwrap std Mutex lock() except spin STATE.lock().
//   python3 strip script in SESSION2 round-25 notes, or:
//   { echo 'pub mod bundle2_wallpaper {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g'; echo '}'; } > tests/lib.rs
//   (then replace .lock() with .lock().unwrap() except STATE.lock())
//   ~/.cargo/bin/rustc --edition 2021 -C overflow-checks=on -O tests/differential.rs -o /tmp/diff-bundle2-wallpaper && timeout 60 /tmp/diff-bundle2-wallpaper
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_wallpaper;
use lib::bundle2_wallpaper::host;
use lib::bundle2_wallpaper::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::browser::image::reset();
    init();
    check!("default coastal", describe()=="coastal" && choice()==Wallpaper::Preset("coastal".into()));
    check!("default icon theme", icon_theme()==IconTheme::Coastal);
    check!("presets list", PRESETS.len()==8 && PRESETS[0]=="coastal");
    check!("preset pixel alpha", preset_pixel("dusk",0.1,0.1)>>24==0xFF);
    check!("presets differ", preset_pixel("dusk",0.1,0.1)!=preset_pixel("ocean",0.1,0.1) && preset_pixel("coastal",0.1,0.1)!=preset_pixel("glass",0.1,0.1));
    check!("unknown preset is dusk finding", preset_pixel("bogus",0.3,0.3)==preset_pixel("dusk",0.3,0.3));
    check!("preset gradient varies", preset_pixel("coastal",0.1,0.1)!=preset_pixel("coastal",0.9,0.9));
    let src=vec![0xFF000000,0xFFFFFFFF,0xFFFFFFFF,0xFF000000];
    let scaled=scale_cover(&src,2,2,4,4);
    check!("scale cover", scaled.len()==16 && scaled[0]==0xFF000000 && scaled[15]==0xFF000000);
    check!("scale cover bad dims", scale_cover(&src,0,2,4,4).is_empty() && scale_cover(&src,2,2,0,4).is_empty() && scale_cover(&src[..2],2,2,4,4).is_empty());
    check!("icon theme cycle", IconTheme::Coastal.next()==IconTheme::DarkGlass && IconTheme::DarkGlass.next()==IconTheme::WarmPaper && IconTheme::WarmPaper.next()==IconTheme::Coastal);
    check!("icon theme names", IconTheme::from_name("dark-glass")==Some(IconTheme::DarkGlass) && IconTheme::from_name("paper")==Some(IconTheme::WarmPaper) && IconTheme::from_name("bogus").is_none());
    check!("set preset", set_preset("ocean") && describe()=="ocean");
    check!("set preset invalid", !set_preset("bogus") && describe()=="ocean");
    check!("preset persisted", String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).contains("wallpaper=preset:ocean"));
    set_icon_theme(IconTheme::DarkGlass);
    check!("icon theme persisted preserves wallpaper", {let c=String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned(); c.contains("icon_theme=darkglass") && c.contains("wallpaper=preset:ocean")});
    cycle_icon_theme(); check!("cycle icon theme", icon_theme()==IconTheme::WarmPaper);
    set_off(); check!("set off", describe()=="off" && choice()==Wallpaper::Off);
    cycle(); check!("cycle from off to first preset", describe()=="coastal");
    // custom file via stub image decode
    host::fs::boot_disk::seed("/PIC.PNG",b"pngbytes");
    host::browser::image::set_next(Ok(host::browser::image::Image{width:4,height:2,pixels:vec![0xFF112233;8]}));
    check!("set file ok", set_file("/PIC.PNG")==Ok((4,2)) && describe()=="file /PIC.PNG");
    check!("set file missing", set_file("/NOPE.PNG").is_err());
    host::browser::image::set_next(Err("bad".into()));
    check!("set file undecodable rejected", set_file("/PIC.PNG").is_err());
    let mut driver=host::drivers::vesa::VesaDriver::new(64,48);
    set_preset("coastal");
    check!("draw preset", draw(&mut driver) && driver.blits.len()==1);
    check!("draw cached second", draw(&mut driver) && driver.blits.len()==2);
    set_off();
    check!("draw off false", !draw(&mut driver));
    let mut tiny=host::drivers::vesa::VesaDriver::new(0,0);
    set_preset("dusk");
    check!("draw zero size false", !draw(&mut tiny));
    handle_command("list");
    handle_command("set ocean"); check!("cmd set", describe()=="ocean");
    handle_command("icons darkglass"); check!("cmd icons", icon_theme()==IconTheme::DarkGlass);
    handle_command("off"); check!("cmd off", describe()=="off");
    handle_command("bogus");
    // init from persisted config with typo preset falls back coastal
    host::fs::boot_disk::seed(CONFIG,b"wallpaper=preset:bogus\nicon_theme=warmpaper\n");
    init();
    check!("init typo preset coastal finding", describe()=="coastal" && icon_theme()==IconTheme::WarmPaper);

    // ---- Round 25: Jeff boundary + seeded random +
    // type-boundary checks. Valid preset coords are
    // [0,1] f32; type boundaries are +-inf/NaN and
    // halfway values are large finite magnitudes.
    // Dims valid 1..=16384, area <= 67108864; type
    // boundary u32::MAX, halfway ~2^31.
    for name in PRESETS.iter().chain(["dusk","bogus",""].iter()) {
        for v in [f32::NEG_INFINITY,-1e30,-2.0,-1.0,-0.5,0.0,0.25,0.5,0.75,1.0,1.5,2.0,1e30,f32::INFINITY,f32::NAN] {
            check!("preset alpha extreme", preset_pixel(name,v,v)>>24==0xFF);
            check!("preset alpha extreme rev", preset_pixel(name,v,1.0-v)>>24==0xFF);
        }
        // clamped coords: outside equals the edge
        check!("preset clamp lo", preset_pixel(name,-3.0,-3.0)==preset_pixel(name,0.0,0.0));
        check!("preset clamp hi", preset_pixel(name,4.0,4.0)==preset_pixel(name,1.0,1.0));
        check!("preset clamp nan", preset_pixel(name,f32::NAN,f32::NAN)==preset_pixel(name,0.0,0.0));
    }
    // seeded random coords in [-2,3] (LCG, fixed seed)
    let mut seed: u64 = 0x1234_5678_9abc_def0;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as u32 };
    for _ in 0..200 {
        let x = (rnd() % 5001) as f32 / 1000.0 - 2.0;
        let y = (rnd() % 5001) as f32 / 1000.0 - 2.0;
        let name = PRESETS[(rnd() % 8) as usize];
        check!("preset alpha seeded", preset_pixel(name,x,y)>>24==0xFF);
    }
    // scale_cover dim boundaries: limit-1/limit/limit+1
    // around MAX_DIM 16384 and area cap, type bounds.
    let one = vec![0xFF336699u32];
    check!("scale 1x1", scale_cover(&one,1,1,1,1)==vec![0xFF336699]);
    check!("scale dst wrap bug", scale_cover(&one,1,1,65536,65536).is_empty());
    check!("scale src wrap bug", scale_cover(&one,65536,65536,4,4).is_empty());
    check!("scale dim limit+1", scale_cover(&one,1,1,16385,1).is_empty() && scale_cover(&one,16385,1,4,4).is_empty());
    check!("scale area over cap", scale_cover(&one,1,1,8193,8192).is_empty());
    check!("scale type boundary", scale_cover(&one,u32::MAX,u32::MAX,4,4).is_empty() && scale_cover(&one,1,1,u32::MAX,u32::MAX).is_empty());
    check!("scale halfway type", scale_cover(&one,1,1,1<<31,2).is_empty() && scale_cover(&one,1<<31,2,4,4).is_empty());
    check!("scale src short by one", scale_cover(&src[..3],2,2,4,4).is_empty());
    check!("scale zero dims", scale_cover(&one,1,0,4,4).is_empty() && scale_cover(&one,1,1,4,0).is_empty());
    // seeded random small scales: length + alpha
    for _ in 0..100 {
        let sw = rnd() % 17 + 1; let sh = rnd() % 17 + 1;
        let dw = rnd() % 33 + 1; let dh = rnd() % 33 + 1;
        let img: Vec<u32> = (0..sw*sh).map(|i| 0xFF000000 | (i.wrapping_mul(2654435761) & 0xFFFFFF)).collect();
        let out = scale_cover(&img,sw,sh,dw,dh);
        check!("scale seeded len", out.len()==(dw*dh) as usize);
        check!("scale seeded alpha", out.iter().all(|p| p>>24==0xFF));
    }
    // identity scale is exact
    let img: Vec<u32> = (0..64).map(|i| 0xFF000000 | i*3).collect();
    check!("scale identity", scale_cover(&img,8,8,8,8)==img);
    // draw oversize screens: wrap bug + caps
    set_preset("coastal");
    let mut huge = host::drivers::vesa::VesaDriver::new(65536,65536);
    check!("draw wrap bug false", !draw(&mut huge));
    let mut over = host::drivers::vesa::VesaDriver::new(8193,8192);
    check!("draw area over cap false", !draw(&mut over));
    let mut wide = host::drivers::vesa::VesaDriver::new(16385,10);
    check!("draw dim over cap false", !draw(&mut wide));
    let mut maxd = host::drivers::vesa::VesaDriver::new(u32::MAX,u32::MAX);
    check!("draw type boundary false", !draw(&mut maxd));
    // odd width not multiple of 8: chunk remainder
    let mut odd = host::drivers::vesa::VesaDriver::new(13,7);
    check!("draw odd size", draw(&mut odd) && odd.blits.len()==1 && odd.blits[0].2==91);
    // cycle through every preset then off then coastal
    set_off();
    let mut seen = Vec::new();
    for _ in 0..9 { cycle(); seen.push(describe()); }
    check!("cycle all presets", seen==vec!["coastal","glass","dusk","ocean","forest","sunset","slate","rose","off"]);
    cycle(); check!("cycle wraps coastal", describe()=="coastal");
    // set_preset boundaries
    check!("set preset empty/case", !set_preset("") && !set_preset("Coastal") && !set_preset("coastal ") && describe()=="coastal");
    // icon theme aliases boundary
    check!("icon aliases", IconTheme::from_name("coastal")==Some(IconTheme::Coastal) && IconTheme::from_name("glass")==Some(IconTheme::DarkGlass) && IconTheme::from_name("warm-paper")==Some(IconTheme::WarmPaper) && IconTheme::from_name("").is_none());
    // init from file:/off config
    host::fs::boot_disk::seed(CONFIG,b"wallpaper=file:/PIC.PNG\nicon_theme=bogus\n");
    init();
    check!("init file choice", describe()=="file /PIC.PNG" && icon_theme()==IconTheme::Coastal);
    host::fs::boot_disk::seed(CONFIG,b"wallpaper=off\n");
    init();
    check!("init off choice", describe()=="off");
    host::fs::boot_disk::seed(CONFIG,b"wallpaper=preset:rose\n");
    init();
    check!("init preset rose", describe()=="rose");
    // file draw fallback when image unreadable now
    host::fs::boot_disk::seed(CONFIG,b"wallpaper=file:/GONE.PNG\n");
    init();
    host::browser::image::reset();
    let mut fb = host::drivers::vesa::VesaDriver::new(20,3);
    check!("draw file fallback rects", draw(&mut fb) && fb.rects.len()==9);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
