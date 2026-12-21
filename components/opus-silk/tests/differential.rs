// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the RFC 6716 section 4.2 table checks
// (every PDF sums to 256) and gain arithmetic worked from the
// formulas, plus as-is behaviour on zero/0xff fixture bytes
// through the real sibling chain. The strip recipe builds the
// opus/opus-range siblings as modules (as hkdf builds sha256)
// and re-exports them at the crate root so `crate::opus` etc.
// resolve unchanged. Findings pinned: starved/corrupt frames
// decode on with tell far past the frame end and no error
// flag, gain_q16 does not clamp its domain and wraps at the
// i32 extremes, log2lin saturates, and the pub packet/frame
// fields are trusted (frame_count > 12 / crafted LBRR subframes == 0
// panics -- fixed round 30, clamped both sides).
// Strip (ensures/requires/total/unconfined/Drop/
// targets out; sibling paths rewritten to crate::,
// as in opus-silk-synth; updated round 32 -- the
// old recipe no longer compiles the current dialect):
//   for m in opus:opus opus-range:opus_range \
//       opus-silk:opus_silk; do \
//     echo "pub mod ${m#*:} {"; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' \
//       ../${m%%:*}/src/lib.rt | sed -e 's/, Drop)/)/g' \
//       -e 's/#\[derive(Drop)\]//' \
//       -e 's/^use \(opus\|opus_range\|opus_silk\)::/use crate::\1::/' \
//       -e 's/\bopus::parse_packet/crate::opus::parse_packet/'; \
//     echo '}'; done > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-opus-silk \
//     && timeout 60 /tmp/diff-opus-silk
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{opus, opus_range, opus_silk};
use lib::opus::{Bandwidth, Mode, PacketInfo};
use lib::opus_silk::*;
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
fn decode(inf: &PacketInfo, bytes: &[u8]) -> SilkPacket {
    SilkDecoder::new().decode_packet(inf, bytes).unwrap()
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("pdf tables all sum to 256", pdf_table_check() == (170, 170));
    check!("bandwidth rates/orders",
        [SilkBandwidth::Narrow, SilkBandwidth::Medium, SilkBandwidth::Wide]
            .map(|b| (b.internal_rate_hz(), b.lpc_order()))
            == [(8000, 10), (12000, 10), (16000, 16)]);
    check!("log2lin values", log2lin(0) == 1 && log2lin(128) == 2
        && log2lin(2090) == 81920 && log2lin(3966) == 2122317824);
    check!("FINDING log2lin saturates, never errors",
        log2lin(-1) == 0 && log2lin(-100000) == 0
        && log2lin(3967) == i32::MAX && log2lin(i32::MAX) == i32::MAX);
    check!("gain_q16 coded range", gain_q16(0) == 81920
        && gain_q16(16) == 1019904 && gain_q16(32) == 12713984
        && gain_q16(63) == 1686110208
        && (0..63).all(|i| gain_q16(i) < gain_q16(i + 1)));
    check!("FINDING gain_q16 domain unclamped, wraps at extremes",
        gain_q16(-1) == 69632 && gain_q16(64) == 1979711488
        && gain_q16(1000) == i32::MAX && gain_q16(i32::MAX) == 0
        && gain_q16(i32::MIN) == i32::MAX);
    check!("errors by name, not panics", {
        let mut d = SilkDecoder::new();
        d.decode_packet(&info(Mode::SilkOnly, Bandwidth::Narrow, false, 480), &[]).err()
            == Some("opus silk: empty frame (DTX), no SILK layer to parse")
        && d.decode_packet(&info(Mode::CeltOnly, Bandwidth::Full, false, 960), &[0u8; 50]).err()
            == Some("opus silk: CELT-only packet has no SILK layer")
        && d.decode_packet(&info(Mode::SilkOnly, Bandwidth::SuperWide, false, 960), &[0u8; 50]).err()
            == Some("opus silk: bandwidth not a SILK configuration")
        && d.decode_packet(&info(Mode::Hybrid, Bandwidth::SuperWide, false, 1920), &[0u8; 100]).err()
            == Some("opus silk: hybrid frame over 20 ms")
        && d.decode_packet(&info(Mode::SilkOnly, Bandwidth::Narrow, false, 240), &[0u8; 50]).err()
            == Some("opus silk: frame duration has no SILK layer")
    });
    check!("hybrid SILK layer runs at Wide, stops at CELT section", {
        let p = decode(&info(Mode::Hybrid, Bandwidth::SuperWide, false, 960), &[0u8; 100]);
        p.bandwidth == SilkBandwidth::Wide && p.frame_count == 1
            && p.tell_end == 201 && p.tell_frac_end == 1606 && !p.range_error
    });
    check!("NB mono 10ms zero frame", {
        let p = decode(&info(Mode::SilkOnly, Bandwidth::Narrow, false, 480), &[0u8; 50]);
        let f = p.regular(0, 0).unwrap();
        p.frame_count == 1 && p.tell_end == 119 && !p.vad[0][0] && !p.lbrr_flag[0]
            && f.signal == SignalType::Inactive && !f.quant_offset_high
            && f.subframes == 2 && f.log_gains[..2] == [0, 0]
            && f.gains_q16[..2] == [81920, 81920] && f.nlsf_stage1 == 0
            && f.nlsf_stage2[..10] == [-4; 10] && f.lsf_interp_raw.is_none()
            && f.shell_blocks == 5 && f.coded_samples == 80 && f.frame_samples == 80
            && f.pulses.iter().all(|&x| x == 0)
    });
    check!("WB mono 20ms zero frame, interp forced to 4 first frame", {
        let p = decode(&info(Mode::SilkOnly, Bandwidth::Wide, false, 960), &[0u8; 100]);
        let f = p.regular(0, 0).unwrap();
        p.frame_count == 1 && p.tell_end == 201 && f.subframes == 4
            && f.log_gains == [0; 4] && f.nlsf_stage2 == [-4; 16]
            && f.lsf_interp_raw == Some(0) && f.lsf_interp_effective == Some(4)
            && f.shell_blocks == 20 && f.coded_samples == 320 && f.frame_samples == 320
            && f.rate_level == 0 && f.pulse_counts == [0; 20]
    });
    check!("MB mono 10ms codes 128 pulses for 120 samples", {
        let p = decode(&info(Mode::SilkOnly, Bandwidth::Medium, false, 480), &[0u8; 50]);
        let f = p.regular(0, 0).unwrap();
        f.shell_blocks == 8 && f.coded_samples == 128 && f.frame_samples == 120
            && p.tell_end == 122
    });
    check!("WB stereo zero: weights, mid-only false, side coded", {
        let p = decode(&info(Mode::SilkOnly, Bandwidth::Wide, true, 960), &[0u8; 200]);
        let mid = p.regular(0, 0).unwrap();
        p.frame_count == 2 && p.side_uncoded_intervals == 0
            && mid.stereo_weights_q13 == Some([0, -13364])
            && mid.mid_only == Some(false)
            && p.regular(1, 0).unwrap().stereo_weights_q13.is_none()
            && p.tell_end == 414
    });
    check!("mid-only true skips side; LBRR side-missing counted", {
        let inf = info(Mode::SilkOnly, Bandwidth::Wide, true, 960);
        let a = decode(&inf, &[0x80u8; 200]);
        let b = decode(&inf, &[0xc0u8; 200]);
        a.frame_count == 1 && a.side_uncoded_intervals == 1
            && a.regular(0, 0).unwrap().mid_only == Some(true)
            && a.regular(1, 0).is_none()
            && b.frame_count == 2 && b.side_uncoded_intervals == 1
            && b.side_lbrr_missing == 1
    });
    check!("FINDING all-0xff saturates, tell past frame, no error flag", {
        let p = decode(&info(Mode::SilkOnly, Bandwidth::Wide, false, 960), &[0xffu8; 100]);
        let lbrr = p.lbrr(0, 0).unwrap();
        let reg = p.regular(0, 0).unwrap();
        p.frame_count == 2 && p.has_lbrr() && p.tell_end == 2981
            && p.tell_end > 100 * 8 && !p.range_error
            && lbrr.signal == SignalType::Voiced && lbrr.log_gains == [63; 4]
            && lbrr.nlsf_stage1 == 31 && lbrr.nlsf_stage2 == [10; 16]
            && lbrr.pitch_lag_primary == Some(287)
            && lbrr.pitch_lags == [278, 284, 288, 288]
            && lbrr.extra_lsbs[..6] == [10; 6]
            && lbrr.pulses[..8] == [2362, -258, -1122, 1640, 1169, -1732, -1364, 1648]
            && reg.log_gains == [50, 50, 49, 49] && reg.pitch_lag_primary == Some(87)
    });
    check!("FINDING starved 1-byte frames decode on, no error flag", {
        let inf = info(Mode::SilkOnly, Bandwidth::Wide, false, 960);
        let ff = decode(&inf, &[0xffu8; 1]);
        let zero1 = decode(&inf, &[0u8; 1]);
        let zero100 = decode(&inf, &[0u8; 100]);
        ff.frame_count == 2 && ff.tell_end == 688 && !ff.range_error
            && zero1.tell_end == zero100.tell_end
            && zero1.regular(0, 0).unwrap().log_gains
                == zero100.regular(0, 0).unwrap().log_gains
    });
    check!("NB 60ms zero: three intervals, interp forcing only first", {
        let p = decode(&info(Mode::SilkOnly, Bandwidth::Narrow, false, 2880), &[0u8; 200]);
        p.intervals == 3 && p.frame_count == 3 && p.tell_end == 410
            && p.regular(0, 0).unwrap().lsf_interp_effective == Some(4)
            && p.regular(0, 1).unwrap().lsf_interp_effective == Some(0)
            && p.regular(0, 2).unwrap().lsf_interp_effective == Some(0)
    });
    check!("state: gain clamp sequence, reset restores fresh decode", {
        let inf = info(Mode::SilkOnly, Bandwidth::Wide, false, 960);
        let mut d = SilkDecoder::new();
        let g = |d: &mut SilkDecoder, fill: u8| {
            d.decode_packet(&inf, &[fill; 100]).unwrap()
                .regular(0, 0).unwrap().log_gains
        };
        let first = g(&mut d, 0xff);
        let clamped = g(&mut d, 0);
        let decayed = g(&mut d, 0);
        d.reset();
        first == [50, 50, 49, 49] && clamped == [33, 29, 25, 21]
            && decayed == [5, 1, 0, 0] && g(&mut d, 0xff) == first
    });
    check!("stereo weights remembered, cleared by mono transition", {
        let mut d = SilkDecoder::new();
        let p = d.decode_packet(
            &info(Mode::SilkOnly, Bandwidth::Wide, true, 960), &[0xffu8; 200]).unwrap();
        let remembered = d.prev_stereo_weights_q13();
        d.decode_packet(
            &info(Mode::SilkOnly, Bandwidth::Wide, false, 960), &[0u8; 100]).unwrap();
        p.frame_count == 4
            && p.regular(0, 0).unwrap().stereo_weights_q13 == Some([-8325, 11890])
            && remembered == Some([-8325, 11890])
            && d.prev_stereo_weights_q13().is_none()
    });
    check!("accessors out of range are None, not panics", {
        let p = decode(&info(Mode::SilkOnly, Bandwidth::Wide, false, 960), &[0u8; 100]);
        p.regular(5, 9).is_none() && p.lbrr(0, 0).is_none() && !p.has_lbrr()
    });
    check!("round30 crafted pub fields clamped, no panics (Jeff boundaries)", {
        // limit-1/limit/limit+1 + type extreme on both
        // formerly-panicking fields; seeded random fills
        // are in the sweep below.
        let mut ok = true;
        for fc in [11usize, 12, 13, usize::MAX] {
            let mut p = decode(&info(Mode::SilkOnly, Bandwidth::Wide, false, 960), &[0xffu8; 100]);
            p.frame_count = fc;
            ok &= !panics(|| { p.regular(0, 0); p.lbrr(0, 0); p.has_lbrr(); });
        }
        for sf in [0usize, 1, 4, 5, usize::MAX] {
            let mut q = decode(&info(Mode::SilkOnly, Bandwidth::Wide, false, 960), &[0xffu8; 100]);
            if let Some(f) = q.frames[0].as_mut() { f.lbrr = true; f.subframes = sf; }
            ok &= !panics(|| { SilkDecoder::new().note_fec_recovery(&q); });
        }
        ok
    });
    check!("invariant sweep over fills/bandwidths/durations/stereo", {
        let mut ok = true;
        for bw in [Bandwidth::Narrow, Bandwidth::Medium, Bandwidth::Wide] {
            for spf in [480u32, 960, 1920, 2880] {
                for stereo in [false, true] {
                    for fill in [0u8, 0x55, 0x80, 0xff] {
                        let p = decode(&info(Mode::SilkOnly, bw, stereo, spf), &[fill; 400]);
                        if p.frame_count > 12 { ok = false; }
                        for i in 0..p.frame_count {
                            let f = p.frames[i].as_ref().unwrap();
                            if f.log_gains[..f.subframes].iter().any(|&g| !(0..=63).contains(&g))
                                || f.nlsf_stage2[..f.lpc_order].iter().any(|&s| !(-10..=10).contains(&s))
                                || f.nlsf_stage1 > 31 || f.rate_level > 8 || f.lcg_seed > 3
                                || f.coded_samples != f.shell_blocks * 16
                                || f.pulse_counts[..f.shell_blocks].iter().any(|&c| c > 16)
                            { ok = false; }
                            if f.signal == SignalType::Voiced {
                                let (lo, hi) = match p.bandwidth {
                                    SilkBandwidth::Narrow => (16, 144),
                                    SilkBandwidth::Medium => (24, 216),
                                    SilkBandwidth::Wide => (32, 288),
                                };
                                if f.pitch_lags[..f.subframes].iter()
                                    .any(|&l| l < lo || l > hi) { ok = false; }
                            }
                        }
                    }
                }
            }
        }
        ok
    });
    unsafe {
        println!("opus-silk differential: {}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
