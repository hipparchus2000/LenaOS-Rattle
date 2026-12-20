// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the RFC 6716 section 4.3.5-4.3.7
// arithmetic (window/exp2/sqrt values, finalisation bit
// accounting) plus as-is behaviour on zero/0xff fixture
// bytes through the real sibling chain, and the FFT IMDCT
// checked against the direct form kept in the same file.
// This component sits in the cyclic CELT sibling graph
// (energy <-> synth, synth -> imdct-fft/pvq), so the strip
// recipe builds all eight CELT siblings as modules (as
// hkdf builds sha256) and re-exports them at the crate
// root so `crate::opus` etc. resolve unchanged. Findings
// pinned: direct entry points validate almost nothing
// (finalise/anti-collapse panic on channels 3 / end 22 /
// lm 4, negative bits_left finalises nothing, imdct_block
// n = 0/7 compute, short out panics, window_rise has no
// bounds check), sqrt_f32(negative) = 0, exp2_f32 clamps
// to +-60, SILK/hybrid packets error by name. NOT run
// against Rattle.
//   { for m in imdct-fft:imdct_fft opus:opus \
//       opus-range:opus_range opus-celt-alloc:opus_celt_alloc \
//       opus-celt-rate:opus_celt_rate \
//       opus-celt-pvq:opus_celt_pvq \
//       opus-celt-energy:opus_celt_energy; do \
//       echo "pub mod ${m#*:} {"; \
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//         ../${m%%:*}/src/lib.rt; echo '}'; done; \
//     echo 'pub mod opus_celt_synth {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus-celt-synth \
//     && timeout 60 /tmp/diff-opus-celt-synth
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{imdct_fft, opus, opus_celt_alloc, opus_celt_energy, opus_celt_pvq,
    opus_celt_rate, opus_celt_synth, opus_range};
use lib::opus::{Bandwidth, Mode, PacketInfo};
use lib::opus_celt_energy::CeltEnergyDecoder;
use lib::opus_celt_pvq::decode_shape;
use lib::opus_celt_synth::*;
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
fn info(mode: Mode) -> PacketInfo {
    PacketInfo { config: 0, mode, bandwidth: Bandwidth::Full, stereo: false,
        code: 0, samples_per_frame: 960, frame_count: 1, frames: [(0, 0); 48] }
}
fn zero_shape() -> lib::opus_celt_pvq::CeltShape {
    let tf = [0i32; 21]; let pulses = [0i32; 21];
    let mut d = RangeDecoder::new(&[0u8; 100]); let mut seed = 0u32;
    decode_shape(&mut d, 0, 21, 3, 1, false, 2, &tf, false, 0, 21,
        &pulses, 0, 8000, &mut seed)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("constants", OVERLAP == 120 && MAX_FRAME_SAMPLES == 960);
    check!("sqrt_f32", sqrt_f32(4.0) == 2.0 && sqrt_f32(0.0) == 0.0
        && (sqrt_f32(2.0) - std::f32::consts::SQRT_2).abs() < 1e-6);
    check!("FINDING sqrt_f32 negative is 0", sqrt_f32(-1.0) == 0.0);
    check!("exp2_f32", (exp2_f32(0.0) - 1.0).abs() < 1e-6
        && (exp2_f32(1.0) - 2.0).abs() < 1e-6
        && (exp2_f32(-28.0) - 2f32.powi(-28)).abs() < 1e-12);
    check!("FINDING exp2_f32 clamps exponent", exp2_f32(100.0) == exp2_f32(60.0)
        && exp2_f32(-100.0) == exp2_f32(-60.0));
    check!("window_rise", window_rise(119) == 1.0
        && (window_rise(60) - 0.7143387).abs() < 1e-6
        && window_rise(0) > 0.0 && window_rise(0) < 0.001);
    check!("FINDING window_rise no bounds check",
        !panics(|| { window_rise(120); }) && !panics(|| { window_rise(10000); }));
    check!("finalise_energy ff/negative bits", {
        let ebits = [1i32; 21]; let prio = [0i32; 21];
        let mut d = RangeDecoder::new(&[0xffu8; 50]);
        let mut er = [[0.0f32; 21]; 2];
        let used = finalise_energy(&mut d, 0, 21, 1, &ebits, &prio, 100, &mut er);
        let mut d = RangeDecoder::new(&[0u8; 50]);
        let mut er2 = [[0.0f32; 21]; 2];
        let used2 = finalise_energy(&mut d, 0, 21, 1, &ebits, &prio, -5, &mut er2);
        used == 21 && er[0][..4] == [0.125, 0.125, 0.125, 0.125]
            && used2 == 0 && er2[0].iter().all(|&x| x == 0.0)
    });
    check!("FINDING finalise/anti-collapse validation gaps", {
        let ebits = [1i32; 21]; let prio = [0i32; 21];
        let loge = [[0.0f32; 21]; 2]; let pulses = [0i32; 21];
        panics(|| { let mut d = RangeDecoder::new(&[0u8; 50]);
            let mut er = [[0.0f32; 21]; 2];
            finalise_energy(&mut d, 0, 21, 3, &ebits, &prio, 100, &mut er); })
        && panics(|| { let mut d = RangeDecoder::new(&[0u8; 50]);
            let mut er = [[0.0f32; 21]; 2];
            finalise_energy(&mut d, 0, 22, 1, &ebits, &prio, 100, &mut er); })
        && panics(|| { let mut sh = zero_shape(); let mut sd = 1;
            anti_collapse(&mut sh, 0, 21, 4, 1, &pulses, &loge, &loge, &loge, &mut sd); })
        && panics(|| { let mut sh = zero_shape(); let mut sd = 1;
            anti_collapse(&mut sh, 0, 21, 3, 3, &pulses, &loge, &loge, &loge, &mut sd); })
    });
    check!("anti_collapse fills collapsed bands", {
        let loge = [[0.0f32; 21]; 2]; let pulses = [0i32; 21];
        let mut sh = zero_shape(); let mut seed = 1u32;
        anti_collapse(&mut sh, 0, 21, 3, 1, &pulses, &loge, &loge, &loge, &mut seed) == 700
            && seed == 839630909
    });
    check!("denormalise zero-energy shape", {
        let loge = [[0.0f32; 21]; 2];
        let mut freq = [0.0f32; 960];
        denormalise(&zero_shape(), 0, 0, 21, 3, false, &loge, &mut freq);
        let max = freq.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        (max - 36.878372).abs() < 0.01
    });
    check!("imdct zero and FFT-vs-direct impulse", {
        let inp = [0.0f32; 960]; let mut out = [0.0f32; 1080];
        imdct_block(&inp, 0, 1, 960, &mut out);
        let zero = out.iter().all(|&x| x == 0.0);
        let mut inp2 = [0.0f32; 960]; inp2[0] = 32768.0;
        let (mut o1, mut o2) = ([0.0f32; 1080], [0.0f32; 1080]);
        imdct_block(&inp2, 0, 1, 960, &mut o1);
        imdct_block_direct(&inp2, 0, 1, 960, &mut o2);
        let diff = o1.iter().zip(&o2).map(|(a, b)| (a - b).abs())
            .fold(0.0f32, |a, x| a.max(x));
        zero && diff < 1e-6
    });
    check!("FINDING imdct_block n unchecked, short out panics", {
        let inp = [0.0f32; 960];
        !panics(|| { let mut o = [0.0f32; 1080]; imdct_block(&inp, 0, 1, 0, &mut o); })
        && !panics(|| { let mut o = [0.0f32; 1080]; imdct_block(&inp, 0, 1, 7, &mut o); })
        && panics(|| { let mut o = [0.0f32; 10]; imdct_block(&inp, 0, 1, 960, &mut o); })
    });
    check!("real chain: PCM on zero mono frame", {
        let mut d = CeltEnergyDecoder::new(); let mut synth = CeltSynth::new();
        let pcm = d.decode_frame_pcm(&info(Mode::CeltOnly), &[0u8; 100], &mut synth).unwrap();
        let max = pcm.pcm[0][..pcm.samples].iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        pcm.samples == 960 && pcm.channels == 1 && pcm.tell == 132 && !pcm.error
            && pcm.anti_collapse_filled == 0 && pcm.finalise_bits == 20
            && (max - 0.058708154).abs() < 1e-6
    });
    check!("hybrid entry on live decoder is real PCM", {
        let mut d = CeltEnergyDecoder::new();
        let mut rd = RangeDecoder::new(&[0u8; 100]); let mut synth = CeltSynth::new();
        let wrong = d.decode_hybrid_frame_pcm(&info(Mode::CeltOnly), &mut rd, 800, &mut synth);
        let mut rd = RangeDecoder::new(&[0u8; 100]);
        let r = d.decode_hybrid_frame_pcm(&info(Mode::Hybrid), &mut rd, 800, &mut synth).unwrap();
        wrong.unwrap_err().contains("not a hybrid")
            && r.samples == 960 && r.tell == 102 && !r.error
    });
    check!("CeltPcmDecoder packet + SILK named error", {
        let mut pd = CeltPcmDecoder::new(); let mut out: Vec<f32> = Vec::new();
        let mut pkt = vec![0u8; 101]; pkt[0] = 0xf8;
        let n = pd.decode_packet(&pkt, &mut out).unwrap();
        let mut pd = CeltPcmDecoder::new(); let mut out2: Vec<f32> = Vec::new();
        n == 960 && out.len() == 960
            && pd.decode_packet(&[0x08, 0, 0], &mut out2).unwrap_err()
                == "opus: SILK-only packet, use OpusPcmDecoder"
    });
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
