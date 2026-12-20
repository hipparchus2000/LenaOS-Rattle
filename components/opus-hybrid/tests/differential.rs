// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are exact TOC durations/counters and
// as-is behaviour on zero/0xff fixture packets through the
// real SILK+CELT sibling chains (the hybrid join this slice
// lands). The strip recipe builds the ten siblings as
// modules (as hkdf builds sha256) and re-exports them at
// the crate root so `crate::opus` etc. resolve unchanged.
// Findings pinned: starved 1-byte hybrid frames decode the
// full duration with no error flag, all-0xff hybrid PCM
// peaks outside [-1, 1], decode_plc silently clamps
// channels to 1..=2, PLC without history is counted
// silence, DTX is comfort/silence not a transition, FEC
// errors by name appending nothing. NOT run against Rattle.
//   { for m in imdct-fft:imdct_fft opus:opus \
//       opus-range:opus_range opus-celt-alloc:opus_celt_alloc \
//       opus-celt-rate:opus_celt_rate \
//       opus-celt-pvq:opus_celt_pvq \
//       opus-celt-energy:opus_celt_energy \
//       opus-celt-synth:opus_celt_synth \
//       opus-silk:opus_silk \
//       opus-silk-synth:opus_silk_synth; do \
//       echo "pub mod ${m#*:} {"; \
//       grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//         ../${m%%:*}/src/lib.rt; echo '}'; done; \
//     echo 'pub mod opus_hybrid {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus-hybrid \
//     && timeout 60 /tmp/diff-opus-hybrid
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{imdct_fft, opus, opus_celt_alloc, opus_celt_energy,
    opus_celt_pvq, opus_celt_rate, opus_celt_synth, opus_hybrid,
    opus_range, opus_silk, opus_silk_synth};
use lib::opus_hybrid::*;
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
fn pkt(cfg: u8, stereo: bool, fill: u8, len: usize) -> Vec<u8> {
    let mut v = vec![(cfg << 3) | if stereo { 4 } else { 0 }];
    v.extend(vec![fill; len]);
    v
}
fn peak(v: &[f32]) -> f32 { v.iter().map(|x| x.abs()).fold(0.0, f32::max) }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("plc cap constant", PLC_MAX_CONSECUTIVE == 2880);
    // Hybrid join: SILK low band + CELT high band, exact length.
    let mut d = OpusPcmDecoder::new();
    let mut out = Vec::new();
    check!("hybrid SWB 20ms zeros exact 960",
        d.decode_packet(&pkt(13, false, 0, 100), &mut out) == Ok(960)
        && out.len() == 960 && d.hybrid_frames == 1
        && peak(&out) < 0.01);
    let mut d = OpusPcmDecoder::new();
    let mut out = Vec::new();
    check!("hybrid FB 20ms stereo interleaved 1920",
        d.decode_packet(&pkt(15, true, 0, 100), &mut out) == Ok(960)
        && out.len() == 1920 && d.hybrid_frames == 1);
    check!("FINDING starved 1-byte hybrid decodes full, no error", {
        let mut d = OpusPcmDecoder::new();
        let mut out = Vec::new();
        d.decode_packet(&[13 << 3, 0], &mut out) == Ok(960)
            && out.len() == 960
    });
    check!("FINDING all-0xff hybrid peaks outside [-1,1]", {
        let mut d = OpusPcmDecoder::new();
        let mut out = Vec::new();
        d.decode_packet(&pkt(15, false, 0xff, 100), &mut out) == Ok(960)
            && peak(&out) > 1.0 && peak(&out) < 1.2
    });
    // Single modes through the same decoder.
    let mut d = OpusPcmDecoder::new();
    let mut out = Vec::new();
    check!("silk NB 10ms exact 480",
        d.decode_packet(&pkt(0, false, 0, 100), &mut out) == Ok(480)
        && d.silk_frames == 1);
    check!("celt FB 20ms exact 960",
        d.decode_packet(&pkt(31, false, 0, 100), &mut out) == Ok(960)
        && d.celt_frames == 1);
    check!("code-1 hybrid packet is two frames", {
        let mut p = vec![(13 << 3) | 1];
        p.extend([0u8; 100]);
        let mut d = OpusPcmDecoder::new();
        let mut out = Vec::new();
        d.decode_packet(&p, &mut out) == Ok(1920) && d.hybrid_frames == 2
    });
    // DTX / empty.
    let mut d = OpusPcmDecoder::new();
    let mut out = Vec::new();
    check!("DTX empty frame comfort/silence, no transition",
        d.decode_packet(&[13 << 3], &mut out) == Ok(960)
        && out.len() == 960 && peak(&out) == 0.0
        && d.dtx_frames == 1 && d.mode_transitions == 0);
    check!("empty packet errors by name",
        OpusPcmDecoder::new().decode_packet(&[], &mut Vec::new())
            == Err("opus: empty packet"));
    check!("decode_frame empty errors by name", {
        let info = lib::opus::parse_packet(&[13 << 3, 0]).unwrap();
        OpusPcmDecoder::new().decode_frame(&info, &[], &mut Vec::new())
            == Err("opus: empty frame (DTX), use decode_packet")
    });
    // Transitions silk->hybrid->celt->silk->hybrid, then steady.
    let mut d = OpusPcmDecoder::new();
    let mut out = Vec::new();
    for cfg in [0u8, 13, 31, 0, 13, 13] {
        let _ = d.decode_packet(&pkt(cfg, false, 0, 80), &mut out);
    }
    check!("mode transitions/resets counted",
        d.mode_transitions == 4 && d.transition_resets == 3);
    // PLC.
    let mut d = OpusPcmDecoder::new();
    let mut out = Vec::new();
    check!("plc no history counted silence exact length",
        d.decode_plc(960, 1, &mut out) == 960 && out.len() == 960
        && peak(&out) == 0.0 && d.plc_last_kind == PlcKind::Silence);
    check!("FINDING plc channels silently clamped 1..=2", {
        let mut d = OpusPcmDecoder::new();
        let mut out = Vec::new();
        d.decode_plc(100, 3, &mut out) == 100 && out.len() == 200
            && d.decode_plc(100, 0, &mut out) == 100 && out.len() == 300
    });
    check!("plc after loud hybrid conceals, bounded peak", {
        let mut d = OpusPcmDecoder::new();
        let mut out = Vec::new();
        let _ = d.decode_packet(&pkt(13, false, 0xff, 100), &mut out);
        out.clear();
        d.decode_plc(960, 1, &mut out) == 960
            && d.plc_last_kind != PlcKind::Silence && peak(&out) <= 1.1
    });
    // FEC errors append nothing.
    for (name, p, err) in [
        ("celt", pkt(31, false, 0, 2),
         "opus fec: CELT-only packet carries no LBRR"),
        ("empty", vec![13 << 3],
         "opus fec: empty frame (DTX) carries no LBRR"),
        ("no-lbrr hybrid", pkt(13, false, 0, 50),
         "opus fec: no LBRR in next packet"),
        ("no-lbrr silk", pkt(0, false, 0, 50),
         "opus fec: no LBRR in next packet"),
    ] {
        let mut d = OpusPcmDecoder::new();
        let mut out = Vec::new();
        check!(name, d.decode_fec_packet(&p, &mut out) == Err(err)
            && out.is_empty() && d.fec_packets == 0);
    }
    // Invariant sweep: every config, fills, exact TOC duration.
    let mut ok = true;
    for cfg in 0..32u8 {
        for fill in [0u8, 0xff] {
            let p = pkt(cfg, false, fill, 60);
            let info = lib::opus::parse_packet(&p).unwrap();
            let mut d = OpusPcmDecoder::new();
            let mut out = Vec::new();
            match d.decode_packet(&p, &mut out) {
                Ok(n) if n == info.samples_per_frame as usize
                    && out.len() == n
                    && out.iter().all(|x| x.is_finite()) => {}
                _ => ok = false,
            }
        }
    }
    check!("sweep all 32 configs exact finite PCM", ok);
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
