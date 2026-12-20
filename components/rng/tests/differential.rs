// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global DRBG/last-source state. Host ChaCha20
// edge is a stub stream, so byte values are not pinned; lengths,
// rekey change, source reporting and arch paths are.
//   { echo 'pub mod rng {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-rng && timeout 60 /tmp/diff-rng
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::rng;
use lib::rng::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {
    // Finding: last_source claims Rdrand before any fill.
    check!("initial last_source rdrand finding", last_source() == RngSource::Rdrand);
    init();
    let hr = has_rdrand();
    println!("host has_rdrand={}", hr);

    let mut a = [0u8; 32];
    fill_bytes(&mut a);
    check!("fill 32 not all zero", a.iter().any(|&b| b != 0));
    check!("source matches hardware", (last_source() == RngSource::Rdrand) == hr);

    let mut b = [0u8; 32];
    fill_bytes(&mut b);
    check!("rekey changes stream", a != b);

    let mut c = [0u8; 1];
    fill_bytes(&mut c);
    let mut d = [0u8; 100];
    fill_bytes(&mut d);
    check!("fill 100 not constant", d.iter().any(|&x| x != d[0]));

    // Empty fill still rekeys: next 32 differ from a fresh repeat
    // pattern is not directly observable, but stream must advance.
    let mut e = [0u8; 32];
    fill_bytes(&mut e);
    fill_bytes(&mut []);
    let mut f = [0u8; 32];
    fill_bytes(&mut f);
    check!("empty fill advances stream", e != f);

    let x = random_u64();
    let y = random_u64();
    check!("random_u64 advances", x != y);
    // Source reporting is seed-time only: still whatever seeding set.
    check!("source stable after fills", (last_source() == RngSource::Rdrand) == hr);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
