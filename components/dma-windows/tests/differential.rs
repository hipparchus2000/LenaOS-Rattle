// LENAOS-LINK: ea7def97-5b4a-5fbb-bf22-924de80ffba8 component=dma-windows area=dma-windows
// Differential vectors for src/lib.rt bounds model.
// UNVERIFIED as Rattle; expected results are the
// mathematical definition (iova + len <= limit in
// u128, so no wrapping) computed independently here.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!|^#!\[targets' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on \
//     tests/differential.rs -o /tmp/diff-dma-windows \
//     && timeout 60 /tmp/diff-dma-windows
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;

static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check {
    ($name:expr, $cond:expr) => {
        if $cond { unsafe { PASS += 1 } } else {
            unsafe { FAIL += 1 }
            println!("FAIL {}", $name);
        }
    };
}

fn main() {
    const MAX: u64 = u64::MAX;
    // The wrapping corner: iova + len wraps to 0, so a
    // wrapping reading of (iova + len <= limit) is true
    // here; the window does not fit and must say so.
    check!("window_fits wrapping corner (MAX,1,MAX)",
        !window_fits(MAX, 1, MAX));
    check!("window_fits just inside (MAX-1,1,MAX)",
        window_fits(MAX - 1, 1, MAX));
    check!("window_fits full range (0,MAX,MAX)",
        window_fits(0, MAX, MAX));
    check!("window_fits one past full (1,MAX,MAX)",
        !window_fits(1, MAX, MAX));
    check!("window_fits empty limit (0,1,0)",
        !window_fits(0, 1, 0));
    check!("window_fits exact (5,5,10)", window_fits(5, 5, 10));
    check!("window_fits one over (5,6,10)", !window_fits(5, 6, 10));
    check!("window_fits at limit (10,1,10)", !window_fits(10, 1, 10));
    check!("window_fits past limit (11,1,10)",
        !window_fits(11, 1, 10));
    check!("window_count_ok boundaries",
        window_count_ok(0) && window_count_ok(16)
            && !window_count_ok(17));
    check!("generation_current",
        generation_current(7, 7) && !generation_current(7, 8)
            && generation_current(MAX, MAX));
    // Seeded random vs the u128 mathematical definition
    // (len >= 1, the requires; boundary-biased values).
    let mut seed = 0x9FB21C65u32;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut ok = true;
    for _ in 0..10000 {
        let pick = |r: u32| -> u64 {
            match r % 4 {
                0 => (r >> 8) as u64,
                1 => MAX - (r >> 8) as u64,
                2 => ((r as u64) << 32) | (r as u64),
                _ => (r >> 16) as u64,
            }
        };
        let iova = pick(rnd());
        let len = pick(rnd()).max(1);
        let limit = pick(rnd());
        let want = iova as u128 + len as u128 <= limit as u128;
        if window_fits(iova, len, limit) != want {
            ok = false;
            println!("FAIL seeded iova={iova} len={len} limit={limit}");
            break;
        }
    }
    check!("window_fits seeded vs u128 definition", ok);

    let (pass, fail) = unsafe { (PASS, FAIL) };
    println!("{}/{} passed", pass, pass + fail);
    if fail > 0 { std::process::exit(1); }
}
