// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the RFC 6716 section 4.3 header gates
// and 4.3.2.1 prediction arithmetic worked by hand plus
// as-is behaviour on zero/0xff/starved fixture bytes. This
// component depends on the seven other CELT sibling
// components (cyclically, as in the source), so the strip
// recipe builds all of them as modules (as hkdf builds
// sha256) and re-exports them at the crate root so
// `crate::opus` etc. resolve unchanged. Slice 3 landed
// opus-celt-pvq/opus-celt-synth and removed the D3 stub
// block: stage >= 3 checks now pin real PVQ shape/PCM.
// Findings pinned: no parameter validation on direct entry
// points (lm/channels/end/energy_abs panic, start > end
// decodes nothing), laplace_decode assert!s its domain,
// energies never clamped (0xff qi +28..+53, energies to
// +90), starved budgets fall back silently, 0xff frame is
// silence at the -28 floor. NOT run against Rattle.
//   { for m in imdct-fft:imdct_fft opus:opus \
//       opus-range:opus_range opus-celt-alloc:opus_celt_alloc \
//       opus-celt-rate:opus_celt_rate \
//       opus-celt-pvq:opus_celt_pvq \
//       opus-celt-synth:opus_celt_synth; do \
//       echo "pub mod ${m#*:} {"; \
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//         ../${m%%:*}/src/lib.rt; echo '}'; done; \
//     echo 'pub mod opus_celt_energy {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus-celt-energy \
//     && timeout 60 /tmp/diff-opus-celt-energy
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{imdct_fft, opus, opus_celt_alloc, opus_celt_energy, opus_celt_pvq,
    opus_celt_rate, opus_celt_synth, opus_range};
use lib::opus::{Bandwidth, Mode, PacketInfo};
use lib::opus_celt_energy::*;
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
fn info(mode: Mode, bw: Bandwidth, spf: u32, stereo: bool) -> PacketInfo {
    PacketInfo { config: 0, mode, bandwidth: bw, stereo, code: 0,
        samples_per_frame: spf, frame_count: 1, frames: [(0, 0); 48] }
}
fn celt(spf: u32, stereo: bool) -> PacketInfo {
    info(Mode::CeltOnly, Bandwidth::Full, spf, stereo)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("tables", NB_EBANDS == 21
        && BAND_EDGES_HZ == [0, 200, 400, 600, 800, 1000, 1200, 1400, 1600, 2000,
            2400, 2800, 3200, 4000, 4800, 5600, 6800, 8000, 9600, 12000, 15600, 20000]
        && E_MEANS_Q4[0] == 103 && E_MEANS_Q4[20] == 60
        && E_PROB_MODEL.len() == 4 && E_PROB_MODEL[3][1][0] == 22
        && E_PROB_MODEL.iter().all(|lm| lm.iter().all(|m| m.len() == 42)));
    check!("laplace zero/ff/empty", {
        let mut d = RangeDecoder::new(&[0u8; 50]);
        let a = laplace_decode(&mut d, 72 << 7, 127 << 6);
        let mut d = RangeDecoder::new(&[0xffu8; 50]);
        let b = laplace_decode(&mut d, 72 << 7, 127 << 6);
        let mut d = RangeDecoder::new(&[]);
        let c = laplace_decode(&mut d, 72 << 7, 127 << 6);
        a == 0 && b == 30 && c == 0 && !d.error()
    });
    check!("laplace domain assert panics",
        panics(|| { let mut d = RangeDecoder::new(&[0u8; 10]); laplace_decode(&mut d, 0, 100); })
        && panics(|| { let mut d = RangeDecoder::new(&[0u8; 10]); laplace_decode(&mut d, 32768, 100); })
        && panics(|| { let mut d = RangeDecoder::new(&[0u8; 10]); laplace_decode(&mut d, 1000, 0); })
        && panics(|| { let mut d = RangeDecoder::new(&[0u8; 10]); laplace_decode(&mut d, 1000, 11457); }));
    check!("coarse starved budgets fall back silently", {
        let run = |budget: i32| {
            let mut d = RangeDecoder::new(&[0u8; 100]);
            let (mut old, mut qi) = ([[0.0f32; 21]; 2], [[0i32; 21]; 2]);
            decode_coarse_energy(&mut d, budget, 0, 21, 3, 1, false, &mut old, &mut qi);
            (qi, old, d.tell(), d.error())
        };
        let (q0, o0, t0, e0) = run(0);
        let (q1, _, _, _) = run(1);
        let (q2, _, t2, _) = run(2);
        let (q14, _, t14, _) = run(14);
        q0[0] == [-1; 21] && q1 == q0 && t0 == 1 && !e0
            && (o0[0][0] - -1.0).abs() < 1e-6 && (o0[0][1] - -1.8).abs() < 1e-4
            && q2[0][0] == 0 && q2[0][1] == -1 && t2 == 2
            && q14[0][..13] == [0; 13] && q14[0][13..] == [-1; 8] && t14 == 14
    });
    check!("intra starved prediction by hand (coef 0, beta 4915/32768)", {
        let mut d = RangeDecoder::new(&[0u8; 10]);
        let (mut old, mut qi) = ([[5.0f32; 21]; 2], [[0i32; 21]; 2]);
        decode_coarse_energy(&mut d, 0, 0, 3, 3, 1, true, &mut old, &mut qi);
        qi[0][..3] == [-1, -1, -1]
            && (old[0][0] - -1.0).abs() < 1e-6
            && (old[0][1] - -1.8500061).abs() < 1e-5
            && (old[0][2] - -2.7000122).abs() < 1e-5
    });
    check!("FINDING 0xff coarse energies unclamped", {
        let mut d = RangeDecoder::new(&[0xffu8; 100]);
        let (mut old, mut qi) = ([[1.0f32; 21]; 2], [[0i32; 21]; 2]);
        decode_coarse_energy(&mut d, 800, 0, 21, 3, 2, false, &mut old, &mut qi);
        qi[0][..4] == [28, 20, 19, 20] && old[0][2] > 57.0 && !d.error()
    });
    check!("FINDING coarse invalid params panic, start > end decodes nothing",
        panics(|| { let mut d = RangeDecoder::new(&[0u8; 100]);
            let (mut o, mut q) = ([[0.0; 21]; 2], [[0; 21]; 2]);
            decode_coarse_energy(&mut d, 800, 0, 21, 4, 1, false, &mut o, &mut q); })
        && panics(|| { let mut d = RangeDecoder::new(&[0u8; 100]);
            let (mut o, mut q) = ([[0.0; 21]; 2], [[0; 21]; 2]);
            decode_coarse_energy(&mut d, 800, 0, 21, 3, 3, false, &mut o, &mut q); })
        && panics(|| { let mut d = RangeDecoder::new(&[0u8; 100]);
            let (mut o, mut q) = ([[0.0; 21]; 2], [[0; 21]; 2]);
            decode_coarse_energy(&mut d, 800, 0, 22, 3, 1, false, &mut o, &mut q); })
        && { let mut d = RangeDecoder::new(&[0u8; 100]);
            let (mut o, mut q) = ([[0.0; 21]; 2], [[7; 21]; 2]);
            decode_coarse_energy(&mut d, 800, 10, 5, 3, 1, false, &mut o, &mut q);
            q[0][0] == 7 && d.tell() == 1 });
    check!("zero FB 20ms mono frame", {
        let mut d = CeltEnergyDecoder::new();
        let f = d.decode_frame(&celt(960, false), &[0u8; 100]).unwrap();
        !f.silence && f.postfilter.is_none() && !f.transient && !f.intra
            && f.lm == 3 && f.end == 21 && f.channels == 1
            && f.qi[0] == [0; 21] && f.energy_rel[0] == [0.0; 21]
            && f.energy_rel[1] == f.energy_rel[0]
            && f.tell == 23 && !f.error && (f.energy_abs(0, 0) - 6.4375).abs() < 1e-6
    });
    check!("NB 2.5ms frame ends at band 13", {
        let mut d = CeltEnergyDecoder::new();
        let f = d.decode_frame(&info(Mode::CeltOnly, Bandwidth::Narrow, 120, false),
            &[0u8; 10]).unwrap();
        f.lm == 0 && f.end == 13 && f.tell == 26 && !f.error
    });
    check!("FINDING 0xff frame is silence at -28 floor, next predicts -4.5", {
        let mut d = CeltEnergyDecoder::new();
        let f = d.decode_frame(&celt(960, true), &[0xffu8; 100]).unwrap();
        let g = d.decode_frame(&celt(960, false), &[0u8; 100]).unwrap();
        f.silence && f.qi[0] == [-1; 21] && f.energy_rel[0] == [-28.0; 21]
            && f.tell == 800 && !f.error
            && (g.energy_rel[0][0] - -4.5).abs() < 1e-6 && g.qi[0][0] == 0
    });
    check!("postfilter/transient/intra reachable on crafted bytes", {
        let run = |b0: u8, b1: u8| {
            let mut frame = [0u8; 100]; frame[0] = b0; frame[1] = b1;
            CeltEnergyDecoder::new().decode_frame(&celt(960, false), &frame).unwrap()
        };
        let pf = run(127, 255);
        pf.postfilter == Some(Postfilter { pitch: 15, gain: 0.09375, tapset: 0 })
            && pf.tell == 34 && run(112, 0).transient && run(98, 0).intra
    });
    check!("rejections by name, not panics", {
        let mut d = CeltEnergyDecoder::new();
        d.decode_frame(&info(Mode::Hybrid, Bandwidth::Full, 960, false), &[0u8; 100])
            .unwrap_err().contains("hybrid")
        && d.decode_frame(&info(Mode::SilkOnly, Bandwidth::Narrow, 960, false), &[0u8; 100])
            .unwrap_err().contains("SILK-only")
        && d.decode_frame(&info(Mode::CeltOnly, Bandwidth::Medium, 960, false), &[0u8; 100])
            .unwrap_err().contains("medium")
        && d.decode_frame(&celt(1920, false), &[0u8; 100])
            .unwrap_err().contains("duration")
        && d.decode_frame(&celt(960, false), &[0u8; 1])
            .unwrap_err().contains("too short")
        && d.decode_frame(&celt(960, false), &[])
            .unwrap_err().contains("too short")
    });
    check!("note_concealed decays to floor, reset restores", {
        let mut d = CeltEnergyDecoder::new();
        let f = d.decode_frame(&celt(960, false), &[0u8; 100]).unwrap();
        d.note_concealed(100_000);
        let g = d.decode_frame(&celt(960, false), &[0u8; 100]).unwrap();
        d.reset();
        let h = d.decode_frame(&celt(960, false), &[0u8; 100]).unwrap();
        (g.energy_rel[0][0] - -4.5).abs() < 1e-6
            && h.tell == f.tell && h.energy_rel[0][0] == 0.0
    });
    check!("alloc/fine stage chain on zero stereo frame", {
        let mut d = CeltEnergyDecoder::new();
        let (c, a) = d.decode_frame_with_alloc(&celt(960, true), &[0u8; 100]).unwrap();
        let mut d = CeltEnergyDecoder::new();
        let (c2, a2, al, f) =
            d.decode_frame_with_fine(&celt(960, true), &[0u8; 100]).unwrap();
        c.tell == 44 && a.tell == 53 && a.bits_remaining == 5975
            && c2.tell == 44 && a2.bits_remaining == 5975
            && al.coded_bands == 1 && al.ebits[0] == 8 && f.tell == 129 && !f.error
    });
    check!("stage >= 3 real shape/PCM (slice 3, stubs removed)", {
        let mut d = CeltEnergyDecoder::new();
        let (_, _, _, _, s) =
            d.decode_frame_with_shape(&celt(960, false), &[0u8; 100]).unwrap();
        let mut synth = opus_celt_synth::CeltSynth::new();
        let mut d = CeltEnergyDecoder::new();
        let pcm = d.decode_frame_pcm(&celt(960, false), &[0u8; 100], &mut synth).unwrap();
        s.coeffs[0].iter().filter(|&&x| x != 0.0).count() == 793 && s.tell == 112
            && pcm.samples == 960 && pcm.channels == 1 && pcm.tell == 132
    });
    check!("hybrid entry: wrong mode errors, real PCM on live decoder", {
        let mut d = CeltEnergyDecoder::new();
        let mut rd = RangeDecoder::new(&[0u8; 100]);
        let mut synth = opus_celt_synth::CeltSynth::new();
        let wrong = d.decode_hybrid_frame_pcm(&celt(960, false), &mut rd, 800, &mut synth);
        let mut rd = RangeDecoder::new(&[0u8; 100]);
        let r = d.decode_hybrid_frame_pcm(
            &info(Mode::Hybrid, Bandwidth::Full, 960, false), &mut rd, 800, &mut synth)
            .unwrap();
        wrong.unwrap_err().contains("not a hybrid")
            && r.samples == 960 && r.tell == 102 && !r.error
    });
    check!("FINDING energy_abs out-of-range panics",
        panics(|| { let f = CeltEnergyDecoder::new()
            .decode_frame(&celt(960, false), &[0u8; 100]).unwrap(); f.energy_abs(2, 0); })
        && panics(|| { let f = CeltEnergyDecoder::new()
            .decode_frame(&celt(960, false), &[0u8; 100]).unwrap(); f.energy_abs(0, 21); }));
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
