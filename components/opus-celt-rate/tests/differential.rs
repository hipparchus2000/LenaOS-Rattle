// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the RFC 6716 sections 4.3.3/4.3.2.2
// tables and fine-energy correction formula worked by hand,
// plus as-is behaviour on zero/0xff/starved fixture bytes and
// a 1,728-combination invariant sweep over the valid domain.
// This component depends on the sibling components
// opus-celt-alloc, opus-celt-energy and opus-range (cyclically,
// as in the source; energy in turn needs opus), so the strip
// recipe builds all of them as modules (as hkdf builds sha256)
// and re-exports them at the crate root so `crate::opus` etc.
// resolve unchanged. Findings pinned: compute_allocation
// validates almost nothing (lm >= 4, channels == 3 and
// alloc_trim = 99 do not panic; start > end panics in stereo
// but not mono; start == end, channels == 0 and end > 21
// panic; zero/negative caps still yield fine bits), negative
// total clamps to the starved shape, decode_fine_energy does
// not validate ebits (31/32/33 wrap/error as pinned). NOT run
// against Rattle.
//   { for m in imdct-fft:imdct_fft opus:opus \
//       opus-range:opus_range \
//       opus-celt-pvq:opus_celt_pvq \
//       opus-celt-synth:opus_celt_synth \
//       opus-celt-alloc:opus_celt_alloc \
//       opus-celt-energy:opus_celt_energy; do \
//       echo "pub mod ${m#*:} {"; \
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//         ../${m%%:*}/src/lib.rt; echo '}'; done; \
//     echo 'pub mod opus_celt_rate {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus-celt-rate \
//     && timeout 60 /tmp/diff-opus-celt-rate
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{imdct_fft, opus, opus_celt_alloc, opus_celt_energy, opus_celt_pvq,
    opus_celt_rate, opus_celt_synth, opus_range};
use lib::opus_celt_alloc::band_cap;
use lib::opus_celt_rate::*;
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
fn caps(lm: usize, ch: usize) -> [i32; 21] {
    let mut c = [0; 21];
    for b in 0..21 { c[b] = band_cap(lm, ch, b); }
    c
}
fn alloc(bytes: &[u8], total: i32, trim: usize, start: usize, end: usize,
         lm: usize, ch: usize, cap: [i32; 21]) -> CeltAllocation {
    let mut d = RangeDecoder::new(bytes);
    compute_allocation(&mut d, total, &[0; 21], &cap, trim, start, end, lm, ch)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("tables", BITRES == 3 && MAX_FINE_BITS == 8
        && LOG2_FRAC_TABLE.len() == 24 && LOG2_FRAC_TABLE[21] == 36
        && LOG_N == [0, 0, 0, 0, 0, 0, 0, 0, 8, 8, 8, 8, 16, 16, 16, 21, 21, 24, 29, 34, 36]
        && BAND_ALLOCATION.len() == 11 && BAND_ALLOCATION[0] == [0; 21]
        && BAND_ALLOCATION[10][20] > BAND_ALLOCATION[1][20]);
    check!("zero input LM3 stereo skips to coded_bands=1, balance parked", {
        let a = alloc(&[0u8; 100], 8000, 5, 0, 21, 3, 2, caps(3, 2));
        a.coded_bands == 1 && a.intensity == 0 && !a.dual_stereo
            && a.balance == 6432 && a.tell == 21 && !a.error
            && a.ebits[0] == 8 && a.ebits[1..] == [1; 20]
            && a.pvq_bits[0] == 960 && a.pvq_bits[1..] == [0; 20]
    });
    check!("zero input LM0 mono", {
        let a = alloc(&[0u8; 100], 800, 5, 0, 21, 0, 1, caps(0, 1));
        a.coded_bands == 1 && a.balance == 424 && a.tell == 20 && !a.error
            && a.ebits[0] == 8 && a.ebits[20] == 0 && a.pvq_bits[0] == 8
    });
    check!("0xff input LM3 stereo keeps bands, intensity/dual signalled", {
        let a = alloc(&[0xffu8; 100], 8000, 5, 0, 21, 3, 2, caps(3, 2));
        a.coded_bands == 20 && a.intensity == 20 && a.dual_stereo
            && a.balance == 0 && a.tell == 8 && !a.error
            && a.ebits[..4] == [2, 3, 2, 2] && a.pvq_bits[20] == 0
    });
    check!("starved/negative total clamps to starved shape, no error", {
        let a = alloc(&[0u8; 100], 0, 5, 0, 21, 3, 2, caps(3, 2));
        let b = alloc(&[0u8; 100], -100, 5, 0, 21, 3, 2, caps(3, 2));
        a.coded_bands == 1 && a.ebits == [0; 21] && a.pvq_bits == [0; 21]
            && a.balance == 0 && a.tell == 1 && !a.error
            && b.coded_bands == a.coded_bands && b.ebits == a.ebits && !b.error
    });
    check!("FINDING lm>=4 / channels=3 / trim=99 do not panic", {
        let a = alloc(&[0u8; 100], 8000, 5, 0, 21, 4, 2, caps(3, 2));
        let b = alloc(&[0u8; 100], 8000, 5, 0, 21, 3, 3, caps(3, 2));
        let c = alloc(&[0u8; 100], 8000, 99, 0, 21, 3, 2, caps(3, 2));
        a.coded_bands == 1 && a.balance == 6496 && a.ebits[16..] == [0; 5]
            && b.coded_bands == 1 && b.balance == 6288 && b.intensity == 0
            && c.coded_bands == 1 && c.balance == 6480 && c.ebits[0] == 8
    });
    check!("FINDING start>end panics stereo, returns coded=end mono; start==end panics",
        panics(|| { alloc(&[0u8; 100], 8000, 5, 10, 5, 3, 2, caps(3, 2)); })
        && { let a = alloc(&[0u8; 100], 8000, 5, 10, 5, 3, 1, caps(3, 1));
             a.coded_bands == 5 && a.tell == 1 && a.ebits == [0; 21] }
        && panics(|| { alloc(&[0u8; 100], 8000, 5, 5, 5, 3, 1, caps(3, 1)); })
        && panics(|| { alloc(&[0u8; 100], 8000, 5, 5, 5, 3, 2, caps(3, 2)); }));
    check!("FINDING zero/negative caps still yield fine bits", {
        let a = alloc(&[0u8; 100], 8000, 5, 0, 21, 3, 2, [0; 21]);
        let b = alloc(&[0u8; 100], 8000, 5, 0, 21, 3, 2, [-100; 21]);
        a.coded_bands == 1 && a.ebits[0] == 8 && a.ebits[1..] == [1; 20]
            && a.pvq_bits == [0; 21] && a.balance == 7384
            && b.ebits[0] == 8 && b.pvq_bits[0] == 12 && b.balance == 7372
    });
    check!("FINDING channels=0 / end>21 panic",
        panics(|| { alloc(&[0u8; 100], 8000, 5, 0, 21, 3, 0, caps(3, 2)); })
        && panics(|| { alloc(&[0u8; 100], 8000, 5, 0, 22, 3, 2, caps(3, 2)); }));
    check!("invariant sweep 1728 combos valid domain", {
        let mut n = 0;
        let mut ok = true;
        for total in [0, 8, 80, 800, 8000, 80000] {
            for lm in 0..4 {
                for ch in 1..=2 {
                    for trim in [0, 5, 10] {
                        for (s, e) in [(0, 21), (0, 13), (17, 21)] {
                            for pat in [0u8, 0xff, 0x55, 0xaa] {
                                let bytes = [pat; 200];
                                let a = alloc(&bytes, total, trim, s, e, lm, ch, caps(lm, ch));
                                n += 1;
                                ok &= a.coded_bands >= s + 1 && a.coded_bands <= e
                                    && a.ebits.iter().all(|&x| (0..=8).contains(&x))
                                    && a.pvq_bits.iter().all(|&x| x >= 0)
                                    && a.fine_priority.iter().all(|&x| x == 0 || x == 1);
                            }
                        }
                    }
                }
            }
        }
        n == 1728 && ok
    });
    // Fine energy by hand: correction (q + 0.5)/2^ebits - 0.5.
    // ebits [2,1], stereo: zero bytes q=0 => -0.375 / -0.25;
    // 0xff bytes q=3/1 => +0.375 / +0.25. Base 1.0.
    check!("fine energy zero bytes by hand", {
        let mut e = [0i32; 21]; e[0] = 2; e[1] = 1;
        let mut er = [[1.0f32; 21]; 2];
        let mut d = RangeDecoder::new(&[0u8; 10]);
        let f = decode_fine_energy(&mut d, 0, 21, 2, &e, &mut er);
        f.f[0][..3] == [0, 0, 0] && (f.energy_rel[0][0] - 0.625).abs() < 1e-6
            && (f.energy_rel[0][1] - 0.75).abs() < 1e-6
            && (f.energy_rel[1][0] - 0.625).abs() < 1e-6
            && f.tell == 7 && !f.error
    });
    check!("fine energy 0xff bytes by hand", {
        let mut e = [0i32; 21]; e[0] = 2; e[1] = 1;
        let mut er = [[1.0f32; 21]; 2];
        let mut d = RangeDecoder::new(&[0xffu8; 10]);
        let f = decode_fine_energy(&mut d, 0, 21, 2, &e, &mut er);
        f.f[0][..3] == [3, 1, 0] && f.f[1][..3] == [3, 1, 0]
            && (f.energy_rel[0][0] - 1.375).abs() < 1e-6
            && (f.energy_rel[0][1] - 1.25).abs() < 1e-6
            && f.tell == 7 && !f.error
    });
    check!("fine energy ebits<=0 skipped, consumes nothing", {
        let run = |eb: i32| {
            let mut e = [0i32; 21]; e[0] = eb;
            let mut er = [[0.0f32; 21]; 2];
            let mut d = RangeDecoder::new(&[0xffu8; 10]);
            decode_fine_energy(&mut d, 0, 21, 1, &e, &mut er)
        };
        let a = run(-1);
        let b = run(0);
        a.f[0][0] == 0 && a.energy_rel[0][0] == 0.0 && a.tell == 1 && !a.error
            && b.f == a.f && b.tell == a.tell
    });
    check!("FINDING fine ebits 31/32 wrap, 33 errors but still corrects", {
        let run = |eb: i32| {
            let mut e = [0i32; 21]; e[0] = eb;
            let mut er = [[0.0f32; 21]; 2];
            let mut d = RangeDecoder::new(&[0xffu8; 100]);
            decode_fine_energy(&mut d, 0, 21, 1, &e, &mut er)
        };
        let a = run(31);
        let b = run(32);
        let c = run(33);
        a.f[0][0] == 2147483647 && (a.energy_rel[0][0] - -1.5).abs() < 1e-6 && !a.error
            && b.f[0][0] == -1 && (b.energy_rel[0][0] - -1.0).abs() < 1e-6 && !b.error
            && c.f[0][0] == 0 && (c.energy_rel[0][0] - -0.25).abs() < 1e-6 && c.error
    });
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
