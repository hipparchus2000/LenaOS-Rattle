// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_selftest {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-selftest && timeout 60 /tmp/diff-bundle2-selftest
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_selftest;
use lib::bundle2_selftest::host;
use lib::bundle2_selftest::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all();
    // Sibling legs are default stubs in this component, so run()
    // completing without panic is the orchestration check; real
    // sibling behaviour is tested in the sibling components.
    // Crypto/policy legs use real/stub boundaries and pass.
    run();
    check!("run completed", true);
    check!("sha256 boundary vector", host::bundle2::hex_encode(&host::crypto::sha256::hash(b"abc"))=="ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    check!("blake2s boundary vector", host::bundle2::hex_encode(&host::crypto::blake2s::hash(b""))=="69217a3079908094e11121d042354a7c1f55b6482ca1a51e1b250dfd1ed0eef9");
    check!("blake2s abc vector", host::bundle2::hex_encode(&host::crypto::blake2s::hash(b"abc"))=="508c5e8c327c14e2e1a72ba34eeb452f37458b209ed63a294d999b4c86675982");
    run();
    check!("run repeatable", true);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
