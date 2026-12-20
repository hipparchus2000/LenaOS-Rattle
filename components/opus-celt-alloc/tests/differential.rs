// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the RFC 6716 section 4.3 tables and
// formulas worked by hand (band_cap = (caps+64)*C*N/4,
// boost_quanta clamp, TF table) plus budget-gate defaults on
// starved frames. This component depends on the sibling
// components/opus-range, so the strip recipe builds that
// component as `mod opus_range` (as hkdf builds sha256) and
// re-exports it at the crate root so `crate::opus_range`
// resolves unchanged. Findings pinned: no parameter
// validation (band/lm/end/channels=0 panic, channels=3 reads
// the next caps row), start > end still decodes spread/trim,
// starved frames default with negative bits_remaining and no
// error. NOT run against Rattle.
//   { echo 'pub mod opus_range {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       ../opus-range/src/lib.rt; \
//     echo '}'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus-celt-alloc \
//     && timeout 60 /tmp/diff-opus-celt-alloc
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::opus_range;
use lib::*;
use lib::opus_range::RangeDecoder;
use std::panic::{catch_unwind, AssertUnwindSafe};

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
fn panics<F: FnOnce()>(f: F) -> bool { catch_unwind(AssertUnwindSafe(f)).is_err() }

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("NB_EBANDS boundary", NB_EBANDS == 21);
    check!("EBANDS edges", EBANDS.len() == 22 && EBANDS[0] == 0 && EBANDS[21] == 100
        && EBANDS.windows(2).all(|w| w[1] > w[0]));
    check!("tables shape", TF_SELECT_TABLE.len() == 4 && SPREAD_ICDF == [25, 23, 2, 0]
        && TRIM_ICDF == [126, 124, 119, 109, 87, 41, 19, 9, 4, 2, 0]
        && CACHE_CAPS.len() == 168
        && (SPREAD_NONE, SPREAD_LIGHT, SPREAD_NORMAL, SPREAD_AGGRESSIVE) == (0, 1, 2, 3));
    // band_cap by hand: LM0 mono band0 N=1 caps224 => 288*1*1/4=72;
    // band20 N=22 caps37 => 101*22/4 = 555 (integer shift).
    check!("band_cap LM0 mono row", (0..21).map(|b| band_cap(0, 1, b)).collect::<Vec<_>>()
        == vec![72,72,72,72,72,72,72,72,112,112,112,112,249,249,249,363,363,464,594,562,555]);
    check!("band_cap LM3 stereo row", (0..21).map(|b| band_cap(3, 2, b)).collect::<Vec<_>>()
        == vec![1072,1072,1072,1072,1072,1072,1072,1072,2120,2120,2120,2120,
                4192,4192,4192,6024,6024,7648,9792,9360,9152]);
    check!("boost_quanta LM0 mono / LM3 stereo",
        (0..21).map(|b| boost_quanta(0, 1, b)).collect::<Vec<_>>()
            == vec![8,8,8,8,8,8,8,8,16,16,16,16,32,32,32,48,48,48,48,48,48]
        && (0..21).map(|b| boost_quanta(3, 2, b)).collect::<Vec<_>>()
            == vec![48,48,48,48,48,48,48,48,48,48,48,48,64,64,64,96,96,128,192,288,352]);
    check!("caps/quanta positive in domain", (0..4).all(|lm| (1..=2).all(|ch|
        (0..21).all(|b| band_cap(lm, ch, b) > 0 && boost_quanta(lm, ch, b) >= 8))));
    check!("starved frame defaults, negative bits, no error", {
        let mut d = RangeDecoder::new(&[]);
        let h = decode_alloc_header(&mut d, 0, 0, 21, 0, 1, false);
        h.spread == SPREAD_NORMAL && h.alloc_trim == 5 && h.total_boost == 0
            && h.tf_res == [0; 21] && h.offsets == [0; 21] && h.anti_collapse_rsv == 0
            && h.bits_remaining == -9 && h.tell == 1 && !h.error
    });
    check!("zero frame LM0 mono small budget", {
        let mut d = RangeDecoder::new(&[0u8; 4]);
        let h = decode_alloc_header(&mut d, 32, 0, 21, 0, 1, false);
        h.tf_res == [0; 21] && h.spread == 0 && h.total_boost == 0
            && h.alloc_trim == 0 && h.bits_remaining == 169 && h.tell == 11 && !h.error
    });
    check!("FINDING zero frame LM3 transient tf_res=3 via select bit", {
        let mut d = RangeDecoder::new(&[0u8; 100]);
        let h = decode_alloc_header(&mut d, 800, 0, 21, 3, 2, true);
        h.tf_res == [3; 21] && h.spread == 0 && h.alloc_trim == 0
            && h.anti_collapse_rsv == 8 && h.bits_remaining == 6287 && !h.error
    });
    check!("0xff frame boosts capped, trim defaults after boost spend", {
        let mut d = RangeDecoder::new(&[0xffu8; 100]);
        let h = decode_alloc_header(&mut d, 800, 0, 21, 3, 2, true);
        h.spread == SPREAD_AGGRESSIVE && h.total_boost == 4800
            && h.offsets[0] == 1104 && h.offsets[4] == 384 && h.offsets[5] == 0
            && h.alloc_trim == 5 && h.anti_collapse_rsv == 8 && !h.error
            && h.offsets.iter().zip(&h.cap).all(|(o, c)| o <= c || *o == 1104)
    });
    check!("hybrid start band: only bands 17..21 touched", {
        let mut d = RangeDecoder::new(&[0u8; 100]);
        let h = decode_alloc_header(&mut d, 800, 17, 21, 3, 2, false);
        h.tf_res[..17] == [0; 17] && h.spread == 0 && h.alloc_trim == 0
            && h.bits_remaining == 6322 && h.cap[0] == 1072
    });
    check!("FINDING start > end still decodes spread/trim", {
        let mut d = RangeDecoder::new(&[0u8; 100]);
        let h = decode_alloc_header(&mut d, 800, 10, 5, 0, 1, false);
        h.spread == 0 && h.alloc_trim == 0 && h.total_boost == 0 && h.bits_remaining == 6325
    });
    check!("FINDING channels=3 reads next caps row, no panic", {
        let mut d = RangeDecoder::new(&[0u8; 100]);
        let h = decode_alloc_header(&mut d, 800, 0, 21, 0, 3, false);
        h.cap[0] == 168 && band_cap(0, 3, 0) == 168
    });
    check!("FINDING invalid params panic", panics(|| { let _ = band_cap(4, 1, 0); })
        && panics(|| { let _ = band_cap(0, 0, 0); })
        && panics(|| { let _ = band_cap(0, 1, 21); })
        && panics(|| { let _ = boost_quanta(0, 1, 21); })
        && panics(|| {
            let mut d = RangeDecoder::new(&[0u8; 100]);
            let _ = decode_alloc_header(&mut d, 800, 0, 21, 4, 1, false);
        })
        && panics(|| {
            let mut d = RangeDecoder::new(&[0u8; 100]);
            let _ = decode_alloc_header(&mut d, 800, 0, 22, 0, 1, false);
        })
        && panics(|| {
            let mut d = RangeDecoder::new(&[0u8; 100]);
            let _ = decode_alloc_header(&mut d, 800, 0, 21, 0, 0, false);
        }));
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
