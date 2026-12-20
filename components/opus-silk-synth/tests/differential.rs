// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the RFC 6716 section 4.2.7.5 NLSF/LPC
// arithmetic (codebook reconstruction, stabilisation, P/Q
// conversion) plus as-is behaviour on zero/0xff fixture
// packets through the real sibling chain. The strip recipe
// builds the opus/opus-range/opus-silk siblings as modules
// (as hkdf builds sha256) and re-exports them at the crate
// root so `crate::opus` etc. resolve unchanged. Findings
// pinned: direct entry points validate almost nothing
// (stage1 >= 32 and order 11/15/17 panic, order 0/1/2/9/10
// compute, extreme residuals still stabilise), synth_packet
// trusts the pub packet/frame fields (crafted sizes/lags
// panic, zero voiced gains give non-finite PCM, intervals
// beyond the coded frames append before erroring), output
// overshoots [-1, 1], and a DTX second frame errors after
// the first frame has been appended. NOT run against Rattle.
//   { for m in opus:opus opus-range:opus_range \
//       opus-silk:opus_silk; do \
//       echo "pub mod ${m#*:} {"; \
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//         ../${m%%:*}/src/lib.rt; echo '}'; done; \
//     echo 'pub mod opus_silk_synth {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus-silk-synth \
//     && timeout 60 /tmp/diff-opus-silk-synth
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{opus, opus_range, opus_silk, opus_silk_synth};
use lib::opus::{Bandwidth, Mode, PacketInfo};
use lib::opus_range::RangeDecoder;
use lib::opus_silk::{SignalType, SilkBandwidth, SilkDecoder, SilkPacket};
use lib::opus_silk_synth::*;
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
fn info(mode: Mode, bw: Bandwidth, stereo: bool, spf: u32) -> PacketInfo {
    PacketInfo { config: 0, mode, bandwidth: bw, stereo, code: 0,
        samples_per_frame: spf, frame_count: 1, frames: [(0, 0); 48] }
}
fn packet(toc: u8, fill: u8, n: usize) -> Vec<u8> {
    let mut v = vec![toc]; v.extend_from_slice(&vec![fill; n]); v
}
fn max_abs(o: &[f32]) -> f32 { o.iter().fold(0f32, |a, &x| a.max(x.abs())) }
fn good_packet() -> SilkPacket {
    SilkDecoder::new()
        .decode_packet(&info(Mode::SilkOnly, Bandwidth::Wide, false, 960), &[0xffu8; 100])
        .unwrap()
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("synth tables sane", synth_table_check() == (129, 129));
    check!("NLSF zero-residual reconstruction exact", {
        reconstruct_nlsf_q15(SilkBandwidth::Narrow, 0, &[0; 16])[..10]
            == [1536, 4480, 7680, 10624, 13824, 16896, 20096, 23040, 26368, 29184]
        && reconstruct_nlsf_q15(SilkBandwidth::Wide, 0, &[0; 16])
            == [896, 2944, 4864, 6912, 8832, 10880, 12800, 14848,
                16768, 18816, 20736, 22784, 24704, 26624, 28544, 30592]
        && reconstruct_nlsf_q15(SilkBandwidth::Wide, 31, &[0; 16])[..4]
            == [1920, 2688, 4480, 6400]
    });
    check!("NLSF sweep: every stage1 strictly increasing in range", {
        let mut ok = true;
        for bw in [SilkBandwidth::Narrow, SilkBandwidth::Medium, SilkBandwidth::Wide] {
            for s in 0..32 {
                let n = reconstruct_nlsf_q15(bw, s, &[0; 16]);
                let o = bw.lpc_order();
                if !n[..o].windows(2).all(|w| w[0] < w[1])
                    || n[0] < 0 || n[o - 1] > 32767 { ok = false; }
            }
        }
        ok
    });
    check!("FINDING stage1 >= 32 panics, extreme residuals stabilise", {
        let mono = |v: i32| {
            let n = reconstruct_nlsf_q15(SilkBandwidth::Wide, 0, &[v; 16]);
            n.windows(2).all(|w| w[0] < w[1]) && n[0] >= 100 && n[15] <= 32421
        };
        panics(|| { reconstruct_nlsf_q15(SilkBandwidth::Wide, 32, &[0; 16]); })
            && mono(10) && mono(-10) && mono(1000) && mono(i32::MAX) && mono(i32::MIN)
    });
    check!("LPC from NLSF exact, WB and NB", {
        let wb = reconstruct_nlsf_q15(SilkBandwidth::Wide, 0, &[0; 16]);
        let nb = reconstruct_nlsf_q15(SilkBandwidth::Narrow, 0, &[0; 16]);
        lpc_from_nlsf_q15(&wb, 16)
            == [2435, 167, 527, -128, 336, -104, 171, -11, 53, 30, 25, 9, 31, 0, -20, 122]
        && lpc_from_nlsf_q15(&nb, 10)[..10]
            == [2681, 30, 471, -120, 288, -82, 268, -184, 234, -164]
    });
    check!("LPC of evenly spread NLSFs is near the identity filter", {
        let spread = [0, 2048, 4096, 6144, 8192, 10240, 12288, 14336,
            16384, 18432, 20480, 22528, 24576, 26624, 28672, 30720];
        lpc_from_nlsf_q15(&spread, 16)
            == [4092, 0, 0, -4, 4, -3, 3, -3, 3, -4, 5, 0, 0, 1, -1, 0]
    });
    check!("FINDING LPC order domain: 0/1/2/9/10 compute, 11/15/17 panic", {
        let n = reconstruct_nlsf_q15(SilkBandwidth::Wide, 0, &[0; 16]);
        lpc_from_nlsf_q15(&n, 0) == [0; 16]
            && lpc_from_nlsf_q15(&n, 1) == [0; 16]
            && lpc_from_nlsf_q15(&n, 2)[..2] == [4081, -15]
            && !panics(|| { lpc_from_nlsf_q15(&n, 9); })
            && !panics(|| { lpc_from_nlsf_q15(&n, 10); })
            && panics(|| { lpc_from_nlsf_q15(&n, 11); })
            && panics(|| { lpc_from_nlsf_q15(&n, 15); })
            && panics(|| { lpc_from_nlsf_q15(&n, 17); })
            && lpc_from_nlsf_q15(&[0; 16], 16)[0] == 9292
            && lpc_from_nlsf_q15(&[i32::MAX; 16], 16)[0] == -9292
    });
    check!("PCM WB 20ms zero packet: 960 near-silence, not silence", {
        let mut p = SilkPcmDecoder::new(); let mut o = Vec::new();
        p.decode_packet(&packet(72, 0, 100), &mut o) == Ok(960)
            && o.len() == 960 && o.iter().all(|x| x.is_finite())
            && max_abs(&o) > 0.0 && max_abs(&o) < 0.001
            && o.iter().filter(|&&x| x != 0.0).count() > 900
    });
    check!("FINDING PCM WB 20ms 0xff overshoots [-1, 1]", {
        let mut p = SilkPcmDecoder::new(); let mut o = Vec::new();
        let r = p.decode_packet(&packet(72, 0xff, 100), &mut o);
        let rms = (o.iter().map(|x| x * x).sum::<f32>() / o.len() as f32).sqrt();
        r == Ok(960) && o.len() == 960 && o.iter().all(|x| x.is_finite())
            && max_abs(&o) > 1.0 && max_abs(&o) < 1.2 && rms > 0.5 && rms < 1.0
    });
    check!("PCM counts across bandwidths/stereo, all finite", {
        let case = |toc: u8, fill: u8, n: usize| {
            let mut p = SilkPcmDecoder::new(); let mut o = Vec::new();
            (p.decode_packet(&packet(toc, fill, n), &mut o), o.len(),
             o.iter().all(|x| x.is_finite()))
        };
        case(76, 0xff, 200) == (Ok(960), 1920, true)   // WB stereo 20ms
            && case(0, 0xff, 50) == (Ok(480), 480, true)   // NB 10ms
            && case(40, 0xff, 100) == (Ok(960), 960, true) // MB 20ms
            && case(24, 0xff, 200) == (Ok(2880), 2880, true) // NB 60ms
            && case(64, 0xff, 50) == (Ok(480), 480, true)  // WB 10ms
    });
    check!("errors by name append nothing", {
        let mut p = SilkPcmDecoder::new(); let mut o: Vec<f32> = vec![9.0];
        p.decode_packet(&[], &mut o) == Err("opus: empty packet")
            && p.decode_packet(&[72], &mut o)
                == Err("opus silk synth: empty frame (DTX), no comfort noise generated")
            && p.decode_packet(&packet(13 << 3, 0, 100), &mut o)
                == Err("opus silk synth: hybrid packet, use OpusPcmDecoder")
            && p.decode_packet(&packet(16 << 3, 0, 100), &mut o)
                == Err("opus silk synth: CELT-only packet, use CeltPcmDecoder")
            && o == vec![9.0]
            && p.decode_frame(&info(Mode::Hybrid, Bandwidth::SuperWide, false, 960),
                    &[0u8; 50], &mut o)
                == Err("opus silk synth: not a SILK-only frame")
    });
    check!("FINDING DTX second frame errors after first appended", {
        let mut p = SilkPcmDecoder::new(); let mut o = Vec::new();
        let mut pk = vec![74u8, 100]; // WB 20ms code 2, first frame 100 bytes
        pk.extend_from_slice(&[0xffu8; 100]);
        p.decode_packet(&pk, &mut o)
            == Err("opus silk synth: empty frame (DTX), no comfort noise generated")
            && o.len() == 960
    });
    check!("hybrid entry leaves range decoder at CELT section", {
        let inf = info(Mode::Hybrid, Bandwidth::SuperWide, false, 960);
        let bytes = [0u8; 100];
        let mut dec = RangeDecoder::new(&bytes);
        let mut p = SilkPcmDecoder::new(); let mut o = Vec::new();
        let r = p.decode_frame_with_decoder(&inf, &mut dec, &mut o);
        let pkt = SilkDecoder::new().decode_packet(&inf, &bytes).unwrap();
        r == Ok(960) && o.len() == 960
            && dec.tell() == pkt.tell_end && dec.tell() == 201
            && dec.tell_frac() == pkt.tell_frac_end && !dec.error()
    });
    check!("FEC: no LBRR errors empty; LBRR/partly/side-missing counted", {
        let wb = info(Mode::SilkOnly, Bandwidth::Wide, false, 960);
        let mut p = SilkPcmDecoder::new(); let mut o = Vec::new();
        let no_lbrr = p.decode_fec_frame(&wb, &[0u8; 100], &mut o);
        let counters0 = (p.fec_intervals, p.fec_missing_intervals, p.fec_side_missing);
        let mut p2 = SilkPcmDecoder::new(); let mut o2 = Vec::new();
        let fec = p2.decode_fec_frame(&wb, &[0xffu8; 100], &mut o2);
        let mut p3 = SilkPcmDecoder::new(); let mut o3 = Vec::new();
        let partly = p3.decode_fec_frame(
            &info(Mode::SilkOnly, Bandwidth::Wide, false, 2880), &[0x55u8; 300], &mut o3);
        let mut p4 = SilkPcmDecoder::new(); let mut o4 = Vec::new();
        let side = p4.decode_fec_frame(
            &info(Mode::SilkOnly, Bandwidth::Wide, true, 960), &[0x40u8; 200], &mut o4);
        no_lbrr == Err("opus fec: no LBRR in next packet") && o.is_empty()
            && counters0 == (0, 0, 0)
            && fec == Ok(960) && o2.len() == 960 && p2.fec_intervals == 1
            && partly == Ok(2880) && o3.len() == 2880
            && (p3.fec_intervals, p3.fec_missing_intervals) == (2, 1)
            && side == Ok(960) && o4.len() == 1920 && p4.fec_side_missing == 1
    });
    check!("synth_packet intervals 0 is Ok(0); extra interval appends then errors", {
        let good = good_packet();
        let mut zero = good.clone(); zero.intervals = 0;
        let mut extra = good.clone(); extra.intervals = 5;
        let mut p = SilkPcmDecoder::new(); let mut o = Vec::new();
        let mut p2 = SilkPcmDecoder::new(); let mut o2 = Vec::new();
        p.synth_packet(&zero, &mut o) == Ok(0) && o.is_empty()
            && p2.synth_packet(&extra, &mut o2)
                == Err("opus silk synth: missing mid frame")
            && o2.len() == 960
    });
    check!("FINDING synth_packet crafted frame fields panic", {
        // frames[1] is the regular frame of the all-0xff packet.
        let crafted = |mutate: fn(&mut lib::opus_silk::SilkFrame)| {
            let mut bad = good_packet();
            if let Some(f) = bad.frames[1].as_mut() { mutate(f); }
            panics(|| {
                let mut s = SilkPcmDecoder::new(); let mut o = Vec::new();
                let _ = s.synth_packet(&bad, &mut o);
            })
        };
        crafted(|f| f.frame_samples = 0)
            && crafted(|f| f.frame_samples = 321)
            && crafted(|f| f.subframes = 0)
            && crafted(|f| f.subframes = 5)
            && crafted(|f| f.nlsf_stage1 = 32)
            && crafted(|f| { f.signal = SignalType::Voiced; f.pitch_lags = [0; 4]; })
            && crafted(|f| { f.signal = SignalType::Voiced; f.pitch_lags = [-1000; 4]; })
            && crafted(|f| { f.signal = SignalType::Voiced; f.pitch_lags = [100000; 4]; })
    });
    check!("FINDING zero voiced gains non-finite; extreme pulses finite", {
        let mut zero_gain = good_packet();
        if let Some(f) = zero_gain.frames[1].as_mut() { f.gains_q16 = [0; 4]; }
        let mut big_pulses = good_packet();
        if let Some(f) = big_pulses.frames[1].as_mut() { f.pulses = [i32::MAX; 320]; }
        let mut interp = good_packet();
        if let Some(f) = interp.frames[1].as_mut() {
            f.lsf_interp_effective = Some(255);
        }
        let run = |pkt: &SilkPacket| {
            let mut s = SilkPcmDecoder::new(); let mut o = Vec::new();
            let r = s.synth_packet(pkt, &mut o);
            (r, o)
        };
        let (r1, o1) = run(&zero_gain);
        let (r2, o2) = run(&big_pulses);
        let (_, o3) = run(&interp);
        let (_, o_good) = run(&good_packet());
        r1 == Ok(960) && !o1.iter().all(|x| x.is_finite())
            && r2 == Ok(960) && o2.iter().all(|x| x.is_finite())
            && o3 == o_good // interp >= 4 means no interpolation, as coded
    });
    check!("note_concealed/prime clamp channels, shrug off NaN/short", {
        let mut p = SilkPcmDecoder::new();
        p.note_concealed(&[0.5f32; 960], 1); // before any frame: no-op
        p.note_concealed(&[f32::NAN, f32::INFINITY], 0);
        p.prime_from_48k(SilkBandwidth::Wide, false, &[0.5f32; 10], 1);
        p.prime_from_48k(SilkBandwidth::Narrow, true, &[f32::NAN; 4800], 99);
        p.prime_from_48k(SilkBandwidth::Medium, false, &[], 0);
        let mut o = Vec::new();
        let r = p.decode_packet(&packet(72, 0xff, 100), &mut o);
        p.note_concealed(&[f32::NAN; 960], 1);
        p.note_concealed(&[10.0f32; 960], 5);
        let mut o2 = Vec::new();
        let r2 = p.decode_packet(&packet(72, 0xff, 100), &mut o2);
        r == Ok(960) && o.iter().all(|x| x.is_finite())
            && r2 == Ok(960) && o2.iter().all(|x| x.is_finite())
    });
    check!("reset restores fresh PCM; state carries between packets", {
        let pk = packet(72, 0xff, 100);
        let mut p = SilkPcmDecoder::new();
        let mut o1 = Vec::new(); p.decode_packet(&pk, &mut o1).unwrap();
        let mut o2 = Vec::new(); p.decode_packet(&pk, &mut o2).unwrap();
        p.reset();
        let mut o3 = Vec::new(); p.decode_packet(&pk, &mut o3).unwrap();
        o1 != o2 && o1 == o3
    });
    check!("bandwidth change mid-stream keeps exact durations", {
        let mut p = SilkPcmDecoder::new(); let mut o = Vec::new();
        p.decode_packet(&packet(72, 0xff, 100), &mut o) == Ok(960) // WB 20ms
            && p.decode_packet(&packet(1 << 3, 0xff, 100), &mut o) == Ok(960) // NB 20ms
            && o.len() == 1920 && o.iter().all(|x| x.is_finite())
    });
    unsafe {
        println!("opus-silk-synth differential: {}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
