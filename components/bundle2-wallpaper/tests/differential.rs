// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_wallpaper {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-wallpaper && timeout 60 /tmp/diff-bundle2-wallpaper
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

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
