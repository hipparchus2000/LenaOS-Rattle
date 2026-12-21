// Differential vectors for src/lib.rt. Round 36:
// bounded-helper float shaping in plc_tail_rms /
// plc_pitch_period / plc_conceal / decode_hybrid_frame
// (r36h 5 errors) + regression checks below; round 29 prep
// (UNVERIFIED as Rattle until the proved build runs);
// expected results are exact TOC durations/counters and
// as-is behaviour on zero/0xff fixture packets through
// the real SILK+CELT sibling chains. Findings pinned:
// starved 1-byte hybrid frames decode full duration
// with no error flag, all-0xff hybrid PCM peaks
// outside [-1, 1], decode_plc silently clamps channels
// to 1..=2, PLC without history is counted silence,
// DTX is comfort/silence not a transition, FEC errors
// by name appending nothing. Jeff boundary method:
// limit-1/limit/limit+1, seeded-random packets, type
// extremes (channels usize::MAX, PLC cap 2880).
// Strip (ensures/requires/total/unconfined/Drop/targets
// out; sibling paths rewritten to crate::; the five
// CELT shims are generated alias modules over
// opus-celt-merged, whose submodules are re-exported
// at the crate root below):
//   python3 strip.py <mod> "" <src> tests/lib.rs append
//   for imdct-fft opus opus-range opus-celt-merged
//   opus-silk opus-silk-synth opus-hybrid (strip.py as
//   in bundle2-podcast header, plus sibling rewrite),
//   then append the two opus_celt_* alias modules.
//   ~/.cargo/bin/rustc --edition 2021 -O
//     -C overflow-checks=on tests/differential.rs
//     -o /tmp/diff-opus-hybrid && timeout 60 it.
// Delete tests/lib.rs afterwards (generated).
#[path = "lib.rs"]
mod lib;
pub use lib::opus_celt_merged::{alloc, energy, pvq, rate, synth};
pub use lib::{imdct_fft, opus, opus_celt_energy, opus_celt_merged,
    opus_celt_synth, opus_hybrid, opus_range, opus_silk, opus_silk_synth};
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

    // Round 29 Jeff boundaries + seeded random + extremes.
    check!("plc sample boundaries 0/1/cap-1/cap/cap+1", {
        let mut ok = true;
        for n in [0usize, 1, 2879, 2880, 2881, 5760] {
            let mut d = OpusPcmDecoder::new();
            let mut out = Vec::new();
            if d.decode_plc(n, 1, &mut out) != n || out.len() != n { ok = false; }
        }
        ok
    });
    check!("plc channel clamp boundaries 0/1/2/3/MAX", {
        let mut ok = true;
        for (ch, want) in [(0usize,100usize),(1,100),(2,200),(3,200),(usize::MAX,200)] {
            let mut d = OpusPcmDecoder::new();
            let mut out = Vec::new();
            if d.decode_plc(100, ch, &mut out) != 100 || out.len() != want { ok = false; }
        }
        ok
    });
    check!("plc cap then silence", {
        let mut d = OpusPcmDecoder::new();
        let mut out = Vec::new();
        let _ = d.decode_packet(&pkt(13, false, 0xff, 100), &mut out);
        out.clear();
        let _ = d.decode_plc(2880, 1, &mut out);
        out.clear();
        d.decode_plc(960, 1, &mut out) == 960
            && d.plc_last_kind == PlcKind::Silence && peak(&out) == 0.0
    });
    check!("dtx boundaries 0/1/960/9600", {
        let mut ok = true;
        for n in [0usize, 1, 960, 9600] {
            let mut d = OpusPcmDecoder::new();
            let mut out = Vec::new();
            if d.decode_plc_dtx(n, 2, &mut out) != n || out.len() != n * 2 { ok = false; }
        }
        ok
    });
    check!("seeded random packets finite or named error", {
        let mut st = 0x2545f491u32; let mut ok = true;
        let mut rnd = move || { st = st.wrapping_mul(1664525).wrapping_add(1013904223); st >> 8 };
        for _ in 0..200 {
            let cfg = (rnd() % 32) as u8;
            let len = (rnd() % 200) as usize;
            let fill = (rnd() % 256) as u8;
            let stereo = rnd() % 2 == 0;
            let p = pkt(cfg, stereo, fill, len);
            let mut d = OpusPcmDecoder::new();
            let mut out = Vec::new();
            match d.decode_packet(&p, &mut out) {
                Ok(n) => {
                    let ch = if stereo { 2 } else { 1 };
                    if out.len() != n * ch || !out.iter().all(|x| x.is_finite()) { ok = false; }
                }
                Err(_) => {}
            }
            let mut out2 = Vec::new();
            let _ = d.decode_fec_packet(&p, &mut out2);
        }
        ok
    });
    // Round 36 regression: float ops in plc_tail_rms /
    // plc_pitch_period / plc_conceal / decode_hybrid_frame
    // route through bounded helpers (NaN/inf PCM elements
    // no longer propagate); genuine output stays finite
    // and bounded on every PLC kind + DTX comfort.
    check!("r36 plc/dtx after loud hybrid finite bounded", {
        let mut ok = true;
        for stereo in [false, true] {
            let ch = if stereo { 2 } else { 1 };
            let mut d = OpusPcmDecoder::new();
            let mut out = Vec::new();
            let _ = d.decode_packet(&pkt(15, stereo, 0xff, 100), &mut out);
            if !out.iter().all(|x| x.is_finite()) { ok = false; }
            for n in [0usize, 1, 119, 120, 121, 959, 960, 961, 2879, 2880, 2881] {
                out.clear();
                if d.decode_plc(n, ch, &mut out) != n || out.len() != n * ch
                    || !out.iter().all(|x| x.is_finite() && x.abs() <= 1.0) { ok = false; }
            }
            let mut d = OpusPcmDecoder::new();
            let mut out = Vec::new();
            let _ = d.decode_packet(&pkt(15, stereo, 0xff, 100), &mut out);
            out.clear();
            if d.decode_plc_dtx(9600, ch, &mut out) != 9600
                || !out.iter().all(|x| x.is_finite() && x.abs() <= 1.0) { ok = false; }
        }
        ok
    });
    check!("r36 seeded hybrid+plc finite", {
        let mut st = 0x9e3779b9u32; let mut ok = true;
        let mut rnd = move || { st = st.wrapping_mul(1664525).wrapping_add(1013904223); st >> 8 };
        for _ in 0..100 {
            let cfg = 12 + (rnd() % 4) as u8;
            let len = (rnd() % 200) as usize;
            let fill = (rnd() % 256) as u8;
            let stereo = rnd() % 2 == 0;
            let mut d = OpusPcmDecoder::new();
            let mut out = Vec::new();
            let _ = d.decode_packet(&pkt(cfg, stereo, fill, len), &mut out);
            if !out.iter().all(|x| x.is_finite()) { ok = false; }
            out.clear();
            let _ = d.decode_plc(960, if stereo { 2 } else { 1 }, &mut out);
            if !out.iter().all(|x| x.is_finite() && x.abs() <= 1.0) { ok = false; }
        }
        ok
    });
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
