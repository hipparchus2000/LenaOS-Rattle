// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod net_ntp {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net-ntp && timeout 60 /tmp/diff-net-ntp
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::net_ntp;
use lib::net_ntp::host;
use lib::net_ntp::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::net::{Ipv4Address, Port};
const OFFSET: u64 = 2_208_988_800;
fn reply(nonce: u64, unix: u64, mode: u8, stratum: u8, leap: u8) -> Vec<u8> {
    let mut p = vec![0u8; 48];
    p[0] = (leap << 6) | (4 << 3) | mode;
    p[1] = stratum;
    p[24..28].copy_from_slice(&((nonce >> 16) as u32).to_be_bytes());
    p[28..32].copy_from_slice(&((nonce as u32) << 16).to_be_bytes());
    p[40..44].copy_from_slice(&((unix + OFFSET) as u32).to_be_bytes());
    p
}
fn main() {
    host::net::reset(); host::net::udp::reset(); host::drivers::timer::reset();
    host::crypto_rng::reset(); host::parent::dns::reset();
    let server = Ipv4Address::from_octets(129,6,15,28);
    // DNS failure: no bind/send.
    check!("dns fail none", sync(None).is_none());
    check!("asked pool", host::parent::dns::asked() == vec!["pool.ntp.org".to_string()]);
    check!("no send on dns fail", host::net::udp::sent().is_empty());
    // Happy path: nonce = elapsed at send.
    host::drivers::timer::set_now(0x1234_5678);
    host::crypto_rng::script(&[0]);
    host::net::udp::queue_rx(server, Port::new(123), reply(0x1234_5678, 1_800_000_000, 4, 2, 0));
    check!("sync returns unix", sync(Some(server)) == Some(1_800_000_000));
    check!("wall clock set synced", host::drivers::timer::wall_sets() == vec![(1_800_000_000, true)]);
    let sent = host::net::udp::sent();
    check!("request 48 bytes mode3", sent[0].3.len() == 48 && sent[0].3[0] == 0x23);
    check!("request dst port 123", sent[0].2 == Port::new(123));
    // Wrong source ignored, then valid accepted.
    host::drivers::timer::set_now(1000);
    host::crypto_rng::script(&[1]);
    host::net::udp::queue_rx(Ipv4Address::from_octets(6,6,6,6), Port::new(123), reply(1000, 1_800_000_100, 4, 1, 0));
    host::net::udp::queue_rx(server, Port::new(123), reply(1000, 1_800_000_100, 4, 1, 0));
    check!("wrong source skipped", sync(Some(server)) == Some(1_800_000_100));
    // Bad mode aborts immediately even though a good reply follows (finding).
    host::drivers::timer::set_now(2000);
    host::crypto_rng::script(&[2]);
    host::net::udp::queue_rx(server, Port::new(123), reply(2000, 1_800_000_200, 3, 1, 0));
    host::net::udp::queue_rx(server, Port::new(123), reply(2000, 1_800_000_200, 4, 1, 0));
    check!("bad mode aborts finding", sync(Some(server)).is_none());
    // Stratum 0 / leap 3 rejected.
    for (mode, stratum, leap) in [(4u8,0u8,0u8),(4,16,0),(4,1,3)] {
        host::drivers::timer::set_now(3000);
        host::crypto_rng::script(&[3]);
        host::net::udp::queue_rx(server, Port::new(123), reply(3000, 1_800_000_300, mode, stratum, leap));
        check!("bad stratum/leap rejected", sync(Some(server)).is_none());
        // drain any leftover
        let mut b=[0u8;64]; while host::net::udp::receive_from(Port::new(0), &mut b).is_some() {}
    }
    // Originate mismatch keeps waiting, then timeout.
    host::drivers::timer::set_now(4000);
    host::crypto_rng::script(&[4]);
    host::net::udp::queue_rx(server, Port::new(123), reply(9999, 1_800_000_400, 4, 1, 0));
    check!("originate mismatch timeout", sync(Some(server)).is_none());
    // Out-of-range time rejected (before 2025).
    host::drivers::timer::set_now(5000);
    host::crypto_rng::script(&[5]);
    host::net::udp::queue_rx(server, Port::new(123), reply(5000, 1_600_000_000, 4, 1, 0));
    check!("old time rejected", sync(Some(server)).is_none());
    // Send failure.
    host::net::udp::set_send_fail(true);
    host::crypto_rng::script(&[6]);
    check!("send fail none", sync(Some(server)).is_none());
    host::net::udp::set_send_fail(false);
    // Bind failure ignored, sync still works.
    host::net::udp::set_bind_fail(true);
    host::drivers::timer::set_now(6000);
    host::crypto_rng::script(&[7]);
    host::net::udp::queue_rx(server, Port::new(123), reply(6000, 1_800_000_600, 4, 1, 0));
    check!("bind fail ignored finding", sync(Some(server)) == Some(1_800_000_600));
    host::net::udp::set_bind_fail(false);
    // Via DNS.
    host::parent::dns::set_verdict(Some(server));
    host::drivers::timer::set_now(7000);
    host::crypto_rng::script(&[8]);
    host::net::udp::queue_rx(server, Port::new(123), reply(7000, 1_800_000_700, 4, 1, 0));
    check!("sync via dns", sync(None) == Some(1_800_000_700));
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
