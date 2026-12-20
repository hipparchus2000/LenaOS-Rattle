// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_smb {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-smb && timeout 60 /tmp/diff-bundle2-smb
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_smb;
use lib::bundle2_smb::host;
use lib::bundle2_smb::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all(); host::drivers::timer::reset();
    init();
    check!("off by default", !enabled());
    check!("status line", status_line().contains("smb"));
    check!("resolve basic", resolve_path("/SHARE","docs\\a.txt").as_deref()==Some("/SHARE/docs/a.txt"));
    check!("resolve dotdot rejected", resolve_path("/SHARE","..\\secret").is_none());
    check!("resolve drive rejected", resolve_path("/SHARE","C:\\secret").is_none());
    check!("resolve absolute rebased finding", resolve_path("/SHARE","\\secret").as_deref()==Some("/SHARE/secret") && resolve_path("/SHARE","/etc/passwd").as_deref()==Some("/SHARE/etc/passwd"));
    check!("resolve empty root", resolve_path("/SHARE","").as_deref()==Some("/SHARE") && resolve_path("/SHARE","\\").as_deref()==Some("/SHARE"));
    check!("test conn fresh", {let mut c=test_conn(); process_message(&mut c,&[]).len()<200});
    // negotiate 3.0.2 (selftest fixture)
    let mut msg=vec![0u8;64+36+4];
    msg[0..4].copy_from_slice(b"\xFESMB");
    msg[4..6].copy_from_slice(&64u16.to_le_bytes());
    let body=64;
    msg[body..body+2].copy_from_slice(&36u16.to_le_bytes());
    msg[body+2..body+4].copy_from_slice(&2u16.to_le_bytes());
    msg[body+36..body+38].copy_from_slice(&0x0210u16.to_le_bytes());
    msg[body+38..body+40].copy_from_slice(&0x0302u16.to_le_bytes());
    let mut conn=test_conn();
    let resp=process_message(&mut conn,&msg);
    check!("negotiate magic", &resp[0..4]==b"\xFESMB");
    check!("negotiate status ok", u32::from_le_bytes(resp[8..12].try_into().unwrap())==0);
    check!("negotiate picks 0302", u16::from_le_bytes(resp[68..70].try_into().unwrap())==0x0302);
    check!("garbage message handled", {let mut c=test_conn(); let r=process_message(&mut c,b"junk"); r.len()<200});
    check!("empty message handled", {let mut c=test_conn(); process_message(&mut c,&[]).len()<200});
    // session setup guest dance + tree connect + echo/unknown
    fn smb_msg(command:u16, body:&[u8])->Vec<u8>{let mut m=vec![0u8;64];m[0..4].copy_from_slice(b"\xFESMB");m[4..6].copy_from_slice(&64u16.to_le_bytes());m[12..14].copy_from_slice(&command.to_le_bytes());m.extend_from_slice(body);m}
    let mut conn2=test_conn();
    let mut sec_body=vec![0u8;24];
    let token=b"NTLMSSP\0\x01\x00\x00\x00";
    sec_body[12..14].copy_from_slice(&88u16.to_le_bytes());
    sec_body[14..16].copy_from_slice(&(token.len() as u16).to_le_bytes());
    sec_body.extend_from_slice(token);
    let r=process_message(&mut conn2,&smb_msg(1,&sec_body));
    check!("smb session challenge more-processing", u32::from_le_bytes(r[8..12].try_into().unwrap())==0xC000_0016);
    let token3=b"NTLMSSP\0\x03\x00\x00\x00";
    let mut sec_body3=vec![0u8;24];
    sec_body3[12..14].copy_from_slice(&88u16.to_le_bytes());
    sec_body3[14..16].copy_from_slice(&(token3.len() as u16).to_le_bytes());
    sec_body3.extend_from_slice(token3);
    let r=process_message(&mut conn2,&smb_msg(1,&sec_body3));
    check!("smb guest session established", u32::from_le_bytes(r[8..12].try_into().unwrap())==0);
    let share="\\\\LENAOS\\LENAOS";
    let mut tree_body=vec![0u8;8];
    let path16:Vec<u8>=share.encode_utf16().flat_map(|u|u.to_le_bytes()).collect();
    tree_body[4..6].copy_from_slice(&72u16.to_le_bytes());
    tree_body[6..8].copy_from_slice(&(path16.len() as u16).to_le_bytes());
    tree_body.extend_from_slice(&path16);
    let r=process_message(&mut conn2,&smb_msg(3,&tree_body));
    check!("smb tree connect share", u32::from_le_bytes(r[8..12].try_into().unwrap())==0);
    let r=process_message(&mut conn2,&smb_msg(13,&[4,0,0,0]));
    check!("smb echo", u32::from_le_bytes(r[8..12].try_into().unwrap())==0);
    let r=process_message(&mut conn2,&smb_msg(99,&[0u8;8]));
    check!("smb unknown not supported", u32::from_le_bytes(r[8..12].try_into().unwrap())==0xC000_00BB);
    poll();
    handle_command("status");
    handle_command("enable");
    check!("enabled after cmd", enabled());
    check!("enable listens 445", host::net::tcp::listening().contains(&PORT));
    handle_command("readonly off");
    handle_command("readonly on");
    handle_command("disable");
    check!("disabled after cmd", !enabled());
    handle_command("bogus");

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
