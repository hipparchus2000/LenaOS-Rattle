// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the RFC 6716 section 4.3.4 codebook
// arithmetic worked by hand (V(N,K) recurrence values,
// get_pulses table, pulse-cache round-trips) plus as-is
// behaviour on zero/0xff fixture bytes through the real
// sibling chain. This component sits in the cyclic CELT
// sibling graph (energy -> pvq -> energy/rate, synth ->
// imdct-fft), so the strip recipe builds all eight CELT
// siblings as modules (as hkdf builds sha256) and
// re-exports them at the crate root so `crate::opus` etc.
// resolve unchanged. Findings pinned: decode_shape
// validates almost nothing (lm/end panic, channels 0/3,
// spread 9, coded_bands > end do not), zero-pulse bands
// fill with noise (800 non-zero bins, norm ~sqrt(21)),
// helper domains unchecked (get_pulses(-5) = -5,
// pvq_codebook_size saturates, log2_frac(0) = -8,
// bitexact_cos(32767) outside Q15, decode_pulses n/k = 0
// no panic, short iy panics). NOT run against Rattle.
//   { for m in imdct-fft:imdct_fft opus:opus \
//       opus-range:opus_range opus-celt-alloc:opus_celt_alloc \
//       opus-celt-rate:opus_celt_rate \
//       opus-celt-synth:opus_celt_synth \
//       opus-celt-energy:opus_celt_energy; do \
//       echo "pub mod ${m#*:} {"; \
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//         ../${m%%:*}/src/lib.rt; echo '}'; done; \
//     echo 'pub mod opus_celt_pvq {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus-celt-pvq \
//     && timeout 60 /tmp/diff-opus-celt-pvq
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{imdct_fft, opus, opus_celt_alloc, opus_celt_energy, opus_celt_pvq,
    opus_celt_rate, opus_celt_synth, opus_range};
use lib::opus::{Bandwidth, Mode, PacketInfo};
use lib::opus_celt_energy::CeltEnergyDecoder;
use lib::opus_celt_pvq::*;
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
fn shape(lm: usize, ch: usize, end: usize, coded: usize, spread: usize, bytes: &[u8])
    -> CeltShape {
    let tf = [0i32; 21]; let pulses = [0i32; 21];
    let mut d = RangeDecoder::new(bytes); let mut seed = 0u32;
    decode_shape(&mut d, 0, end, lm, ch, false, spread, &tf, false, 0, coded,
        &pulses, 0, 8000, &mut seed)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("codebook sizes V(N,K)", pvq_codebook_size(1, 1) == 2
        && pvq_codebook_size(2, 1) == 4 && pvq_codebook_size(2, 2) == 8
        && pvq_codebook_size(3, 2) == 18 && pvq_codebook_size(0, 0) == 1
        && pvq_codebook_size(2, 0) == 1);
    check!("FINDING codebook saturation/negative", pvq_codebook_size(176, 40) == u32::MAX
        && pvq_codebook_size(-1, 1) == 0);
    check!("get_pulses table", get_pulses(0) == 0 && get_pulses(8) == 8
        && get_pulses(40) == 128 && get_pulses(41) == 144);
    check!("FINDING get_pulses negative passes through", get_pulses(-5) == -5);
    check!("pulse cache bits", pulses2bits(2, 1) == 16 && pulses2bits(8, 4) == 92
        && pulses2bits(2, 0) == 0 && pulses2bits(1, 1) == 8
        && bits2pulses(2, 24) == 2 && bits2pulses(8, 80) == 3
        && bits2pulses(2, 0) == 0 && bits2pulses(2, -100) == 0);
    check!("log2_frac", log2_frac(1, 3) == 0 && log2_frac(8, 3) == 24);
    check!("FINDING log2_frac(0) is -8", log2_frac(0, 3) == -8);
    check!("bitexact cos/log2tan in domain", bitexact_cos(0) == 32768
        && bitexact_cos(16384) == 0 && bitexact_log2tan(0, 32767) == -34007
        && bitexact_log2tan(32767, 0) == 34007);
    check!("FINDING bitexact_cos out of domain leaves Q15",
        bitexact_cos(32767) == -36540);
    check!("compute_qn", compute_qn(8, 100, 0, 10, false) == 2
        && compute_qn(2, 8, 0, 10, true) == 1
        && compute_qn(8, -50, 0, 10, false) == 1);
    check!("decode_pulses zero/ff unranking", {
        let case = |bytes: &[u8], n: i32, k: i32| {
            let mut d = RangeDecoder::new(bytes); let mut iy = [0i32; 16];
            let r = decode_pulses(&mut d, n, k, &mut iy);
            (r, iy, d.tell())
        };
        let (r, iy, t) = case(&[0u8; 50], 2, 1);
        let (r2, iy2, t2) = case(&[0xffu8; 50], 2, 2);
        let (r3, iy3, t3) = case(&[0u8; 50], 8, 3);
        r == 1 && iy[..2] == [1, 0] && t == 3
            && r2 == 2 && iy2[..2] == [-1, -1] && t2 == 4
            && r3 == 9 && iy3[..8] == [3, 0, 0, 0, 0, 0, 0, 0] && t3 == 11
    });
    check!("decode_pulses L1 norm invariant sweep", {
        let mut ok = true;
        for n in 1..=8i32 { for k in 1..=4i32 {
            for fill in [0u8, 0x55, 0xff] {
                let bytes = [fill; 50]; let mut d = RangeDecoder::new(&bytes);
                let mut iy = [0i32; 16];
                decode_pulses(&mut d, n, k, &mut iy);
                if iy[..n as usize].iter().map(|x| x.abs()).sum::<i32>() != k { ok = false; }
            }
        } }
        ok
    });
    check!("FINDING decode_pulses n/k zero no panic, short iy panics",
        !panics(|| { let mut d = RangeDecoder::new(&[0u8; 50]);
            let mut iy = [0i32; 4]; decode_pulses(&mut d, 0, 1, &mut iy); })
        && !panics(|| { let mut d = RangeDecoder::new(&[0u8; 50]);
            let mut iy = [0i32; 4]; decode_pulses(&mut d, 2, 0, &mut iy); })
        && panics(|| { let mut d = RangeDecoder::new(&[0u8; 50]);
            let mut iy = [0i32; 1]; decode_pulses(&mut d, 4, 2, &mut iy); }));
    check!("zero-bit shape is noise-filled, not silence", {
        let s = shape(3, 1, 21, 21, 2, &[0u8; 100]);
        let nz = s.coeffs[0].iter().filter(|&&x| x != 0.0).count();
        let norm: f32 = s.coeffs[0].iter().map(|x| x * x).sum::<f32>().sqrt();
        s.tell == 1 && !s.error && nz == 800 && (norm - 21f32.sqrt()).abs() < 0.01
            && s.collapse_masks[0][..5] == [1, 1, 1, 1, 1]
    });
    check!("shape stereo/ff fixtures", {
        let s = shape(3, 2, 21, 21, 2, &[0u8; 100]);
        let f = shape(0, 1, 21, 21, 2, &[0xffu8; 100]);
        s.tell == 1 && !s.error
            && s.coeffs[1].iter().filter(|&&x| x != 0.0).count() == 800
            && f.tell == 9 && !f.error
    });
    check!("FINDING decode_shape validation gaps",
        panics(|| { shape(4, 1, 21, 21, 2, &[0u8; 100]); })
        && panics(|| { shape(3, 1, 22, 21, 2, &[0u8; 100]); })
        && !panics(|| { shape(3, 0, 21, 21, 2, &[0u8; 100]); })
        && !panics(|| { shape(3, 3, 21, 21, 2, &[0u8; 100]); })
        && !panics(|| { shape(3, 1, 21, 21, 9, &[0u8; 100]); })
        && !panics(|| { shape(3, 1, 21, 22, 2, &[0u8; 100]); }));
    check!("real chain: energy stage 3 shape on zero mono frame", {
        let info = PacketInfo { config: 0, mode: Mode::CeltOnly,
            bandwidth: Bandwidth::Full, stereo: false, code: 0,
            samples_per_frame: 960, frame_count: 1, frames: [(0, 0); 48] };
        let mut d = CeltEnergyDecoder::new();
        let (_, _, _, _, s) = d.decode_frame_with_shape(&info, &[0u8; 100]).unwrap();
        s.tell == 112 && !s.error
            && s.coeffs[0].iter().filter(|&&x| x != 0.0).count() == 793
    });
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
