// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_vnc {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-vnc && timeout 60 /tmp/diff-bundle2-vnc
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_vnc;
use lib::bundle2_vnc::host;
use lib::bundle2_vnc::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all(); host::drivers::timer::reset(); host::platform::reset_clipboard();
    check!("off by default", !enabled());
    check!("status line", status_line().contains("vnc") || status_line().contains("5900") || !status_line().is_empty());
    let cipher=des_encrypt_block(&[0x01,0x23,0x45,0x67,0x89,0xAB,0xCD,0xEF],b"Now is t");
    check!("des fips vector", host::bundle2::hex_encode(&cipher)=="3fa40e8a984d4815");
    let key=vnc_key(b"pw");
    check!("vnc key bit reversed", key[0]==0x70u8.reverse_bits() && key[1]==0x77u8.reverse_bits() && key[2]==0);
    check!("vnc key truncates 8 finding", vnc_key(b"password123")==vnc_key(b"passwordXYZ"));
    check!("server format", {let f=server_format(); f.bpp==32 && f.depth==24 && f.red_shift==16});
    let mut out=Vec::new(); convert_pixels(&[0xFFFF0000],&server_format(),&mut out);
    check!("convert server format", out==vec![0,0,255,255]);
    let fmt565=PixelFormat{bpp:16,depth:16,big_endian:true,true_colour:true,red_max:31,green_max:63,blue_max:31,red_shift:11,green_shift:5,blue_shift:0};
    let mut out565=Vec::new(); convert_pixels(&[0xFFFF0000],&fmt565,&mut out565);
    check!("convert rgb565 be", out565==vec![0xF8,0x00]);
    let a=keysym_to_event(b'a' as u32,true,0).unwrap();
    check!("keysym a", a.ascii==b'a');
    let ctrl_c=keysym_to_event(b'c' as u32,true,host::drivers::input::MOD_CTRL).unwrap();
    check!("keysym ctrl-c", ctrl_c.ascii==3);
    let up=keysym_to_event(0xFF52,true,0).unwrap();
    check!("keysym up", up.ascii==host::drivers::input::KEY_UP);
    let pound=keysym_to_event(0xA3,true,0).unwrap();
    check!("keysym pound unicode", pound.unicode==0xA3);
    check!("keysym dead none", keysym_to_event(0xFE50,true,0).is_none());
    check!("keysym release ascii 0", keysym_to_event(b'a' as u32,false,0).unwrap().ascii==0);
    let prev=vec![0u32;128*64]; let mut cur=prev.clone(); cur[0]=1;
    let tiles=changed_tiles(&prev,&cur,128,64,(0,0,128,64));
    check!("changed tiles one", tiles.len()==1 && tiles[0]==(0,0,64,64));
    check!("changed tiles none", changed_tiles(&prev,&prev,128,64,(0,0,128,64)).is_empty());
    init();
    check!("init stays off no auth", !enabled());
    handle_command("enable");
    check!("enable refused no auth", !enabled());
    handle_command("password hunter2x");
    handle_command("enable");
    check!("enable with password", enabled());
    check!("enable listens 5900", host::net::tcp::listening().contains(&PORT));
    handle_command("status");
    handle_command("fingerprint");
    handle_command("kick");
    handle_command("disable");
    check!("disable", !enabled());
    handle_command("password clear");
    handle_command("none on");
    handle_command("enable");
    check!("enable none-auth explicit", enabled());
    handle_command("disable");
    handle_command("none off");
    handle_command("gencert");
    poll();
    handle_command("bogus");

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
