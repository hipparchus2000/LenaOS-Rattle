// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand/Python-computed levels, FNV-1a
// checksums, resample arithmetic and the VAD time constants,
// plus as-is behaviour. The strip recipe builds the ai-math
// sibling as a module (as hkdf builds sha256) and re-exports
// it at the crate root so `crate::ai_math` resolves
// unchanged. Findings pinned: VAD frame size unenforced and
// threshold unchecked (NaN never triggers, negative triggers
// on silence), FIR decimator edge overshoot, deinterleave
// truncation/channel clamp, WAV header
// validation absent (rate 0, byte-rate wrap).
// NOT run against Rattle.
//   { echo 'pub mod ai_math {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       ../ai-math/src/lib.rt; echo '}'; \
//     echo 'pub mod pcm {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-pcm \
//     && timeout 60 /tmp/diff-pcm
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{ai_math, pcm};
use lib::pcm::*;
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
    check!("constants",
        CAPTURE_RATE == 16000 && VAD_FRAME == 1024
        && VAD_THRESHOLD == 160.0);

    // RMS against the f64 definition; peak incl. -32768.
    let samples = [3000i16, -4000, 0, 12000, -12000];
    let expect = (samples.iter().map(|&s| (s as f64) * (s as f64))
        .sum::<f64>() / 5.0).sqrt();
    check!("rms/peak",
        rms(&[]) == 0.0 && (rms(&samples) as f64 - expect).abs() < 0.01
        && rms(&[8000; 100]) > 7999.0 && rms(&[8000; 100]) < 8001.0
        && peak(&[]) == 0 && peak(&[-32768, 5]) == 32768
        && peak(&samples) == 12000);

    // FNV-1a over little-endian bytes (Python cross-check).
    check!("pcm_checksum vectors",
        pcm_checksum(&[]) == 0xcbf2_9ce4_8422_2325
        && pcm_checksum(&[0]) == 0x0832_8807_b4eb_6fed
        && pcm_checksum(&[0, 1, -1, 1000]) == 0x62a8_d102_1eb8_40a7);

    // Linear resample to stereo 48k: lengths, interpolation
    // with truncation toward zero, last-sample hold.
    check!("resample_to_stereo48 values",
        resample_to_stereo48(&[0, 3000, 0], 16000)
            == vec![0, 0, 1000, 1000, 2000, 2000, 3000, 3000,
                    1999, 1999, 999, 999, 0, 0, 0, 0, 0, 0]
        && resample_to_stereo48(&vec![1000i16; 22050], 22050).len()
            == 96000);
    check!("resample_to_stereo48 empty/rate0/downsample",
        resample_to_stereo48(&[], 16000).is_empty()
        && resample_to_stereo48(&[1, 2], 0).is_empty()
        && resample_to_stereo48(&vec![1000i16; 10], 192000).len() == 4);

    // FIR decimation: DC settles to unity mid-buffer, 12 kHz
    // (above output Nyquist) is rejected, not aliased.
    let dc16 = decimate48_stereo_to_16k_mono(&vec![4000i16; 48000 * 2]);
    let mut tone12 = Vec::new();
    for i in 0..48000 {
        let v = ((i as f64 * 2.0 * std::f64::consts::PI
                  * 12000.0 / 48000.0).sin() * 10000.0) as i16;
        tone12.push(v);
        tone12.push(v);
    }
    let alias = decimate48_stereo_to_16k_mono(&tone12);
    check!("decimate dc/alias",
        dc16.len() == 16000
        && (rms(&dc16[4000..12000]) - 4000.0).abs() < 40.0
        && rms(&alias[4000..12000]) < 700.0);
    // FINDING: zero-padded edges overshoot (4000 -> 4495);
    // odd trailing sample ignored; <3 frames yield nothing.
    check!("finding: decimate edge overshoot/short",
        decimate48_stereo_to_16k_mono(&vec![4000i16; 12])
            == vec![2571, 4495]
        && decimate48_stereo_to_16k_mono(&[1000, 1000, 999]).is_empty()
        && decimate48_stereo_to_16k_mono(&[]).is_empty());

    // Deinterleave: channel average, mono pass-through.
    let mut pkt = Vec::new();
    for (l, r) in [(1000i16, 3000i16), (-2000, 2000), (500, 500)] {
        pkt.extend_from_slice(&l.to_le_bytes());
        pkt.extend_from_slice(&r.to_le_bytes());
    }
    check!("deinterleave stereo",
        deinterleave_mono(&pkt, 2) == vec![2000, 0, 500]);
    // FINDING: channels 0 means mono, average truncates
    // toward zero, trailing partial bytes ignored, absurd
    // channel count panics (channels*2 overflow).
    let neg = [(-1i16).to_le_bytes(), 0i16.to_le_bytes()].concat();
    let r = std::panic::catch_unwind(
        || deinterleave_mono(&[0, 0], usize::MAX / 2 + 1));
    // Round 17: absurd channel count yields empty, no panic.
    check!("deinterleave clamp/truncate/partial/absurd-empty",
        deinterleave_mono(&[1, 0, 2, 0], 0) == vec![1, 2]
        && deinterleave_mono(&neg, 2) == vec![0]
        && deinterleave_mono(&[1, 0, 2], 1) == vec![1]
        && r.map(|v| v.len()).ok() == Some(0));

    // Resample mono to 16k: identity, FIR path at 48k,
    // linear at 44.1k, empty/rate-0.
    check!("resample_mono_to_16k",
        resample_mono_to_16k(&vec![3000i16; 16000], 16000)
            == vec![3000i16; 16000]
        && resample_mono_to_16k(&vec![3000i16; 48000], 48000).len()
            == 16000
        && resample_mono_to_16k(&vec![3000i16; 44100], 44100).len()
            == 16000
        && (rms(&resample_mono_to_16k(&vec![3000i16; 44100], 44100))
            - 3000.0).abs() < 30.0
        && resample_mono_to_16k(&[], 44100).is_empty()
        && resample_mono_to_16k(&[1], 0).is_empty());

    // VAD burst: trigger at 2nd loud frame, hangover end,
    // pre-roll + speech + tail = 24 frames.
    let silence = vec![0i16; VAD_FRAME];
    let loud: Vec<i16> = (0..VAD_FRAME)
        .map(|i| if (i / 18) % 2 == 0 { 8000 } else { -8000 })
        .collect();
    let quiet = vec![100i16; VAD_FRAME];
    let mut vad = Vad::new(VAD_THRESHOLD);
    let (mut trigger_at, mut done_at) = (usize::MAX, usize::MAX);
    for i in 0..80 {
        let was = vad.is_recording();
        if vad.push_frame(if (20..30).contains(&i) { &loud } else { &silence }) {
            done_at = i;
            break;
        }
        if !was && vad.is_recording() { trigger_at = i; }
    }
    let utt = vad.take_utterance();
    check!("vad burst timing/utterance",
        trigger_at == 21 && done_at == 43
        && utt.len() == 24 * VAD_FRAME
        && rms(&utt[..6 * VAD_FRAME]) == 0.0
        && rms(&utt[8 * VAD_FRAME..14 * VAD_FRAME]) > 4000.0
        && rms(&utt[17 * VAD_FRAME..]) == 0.0
        && !vad.is_recording() && !vad.is_done());

    // Trigger counter decays by 1 on quiet, not resets.
    let mut vad = Vad::new(VAD_THRESHOLD);
    for f in [&loud, &quiet, &loud, &loud] { vad.push_frame(f); }
    let hover = vad.is_recording();
    let mut vad = Vad::new(VAD_THRESHOLD);
    for f in [&loud, &quiet, &quiet, &loud] { vad.push_frame(f); }
    check!("vad decay", hover && !vad.is_recording());

    // Silence/quiet never trigger; take before done is empty;
    // frames after done are ignored until taken.
    let mut vad = Vad::new(VAD_THRESHOLD);
    for _ in 0..40 { vad.push_frame(&quiet); }
    let mut vad2 = Vad::new(VAD_THRESHOLD);
    for i in 0..80 {
        vad2.push_frame(if (20..30).contains(&i) { &loud } else { &silence });
    }
    let ignored = !vad2.push_frame(&loud) && vad2.is_done();
    check!("vad quiet/no-early-take/ignore-after-done",
        !vad.is_recording() && vad.take_utterance().is_empty()
        && ignored && vad2.take_utterance().len() == 24 * VAD_FRAME);

    // 30 s cap on continuous loud.
    let mut vad = Vad::new(VAD_THRESHOLD);
    let mut capped = false;
    for _ in 0..600 {
        if vad.push_frame(&loud) { capped = true; break; }
    }
    check!("vad cap", capped
        && vad.take_utterance().len() == 469 * VAD_FRAME);

    // FINDING: frame size unenforced, threshold unchecked.
    let mut vad = Vad::new(f32::NAN);
    for _ in 0..5 { vad.push_frame(&loud); }
    let nan_never = !vad.is_recording();
    let mut vad = Vad::new(-1.0);
    vad.push_frame(&[0; 10]);
    vad.push_frame(&[0; 10]);
    let neg_triggers = vad.is_recording();
    let mut vad = Vad::new(VAD_THRESHOLD);
    vad.push_frame(&[8000; 1]);
    vad.push_frame(&[8000; 1]);
    check!("finding: vad frame-size/threshold unchecked",
        nan_never && neg_triggers && vad.is_recording());

    // vad_trim: first utterance only; silence and
    // speech-to-end-of-buffer are None; partial frame ignored.
    let mut buf = Vec::new();
    for i in 0..80 {
        buf.extend_from_slice(
            if (20..30).contains(&i) { &loud } else { &silence });
    }
    check!("vad_trim",
        vad_trim(&buf).map(|t| t.len()) == Some(24 * VAD_FRAME)
        && vad_trim(&vec![0i16; 40 * VAD_FRAME]).is_none()
        && vad_trim(&vec![8000i16; 40 * VAD_FRAME]).is_none()
        && vad_trim(&vec![8000i16; 500]).is_none());

    // WAV: exact 44-byte header + little-endian data.
    let wav = wav_encode_mono(&[1, -1, 32767], 44100);
    check!("wav header/data",
        wav.len() == 50
        && &wav[0..4] == b"RIFF" && &wav[8..12] == b"WAVE"
        && &wav[12..16] == b"fmt " && &wav[36..40] == b"data"
        && u32::from_le_bytes(wav[4..8].try_into().unwrap()) == 42
        && u32::from_le_bytes(wav[24..28].try_into().unwrap()) == 44100
        && u32::from_le_bytes(wav[28..32].try_into().unwrap()) == 88200
        && wav[44..] == [1, 0, 0xFF, 0xFF, 0xFF, 0x7F]);
    // FINDING: no validation -- rate 0, byte-rate wrap.
    let wav0 = wav_encode_mono(&[1], 0);
    let wav_max = wav_encode_mono(&[1], u32::MAX);
    check!("finding: wav rate unchecked",
        u32::from_le_bytes(wav0[24..28].try_into().unwrap()) == 0
        && wav_max[28..32] == [254, 255, 255, 255]);

    // Round 22 seeded samples (Jeff's testing
    // addition): fixed-seed LCG sample buffers at
    // i16 storage extremes/midpoints and random
    // in-range values; rms/peak against the f64
    // definition, resample lengths against the
    // rate formula at boundary rates.
    let mut seed = 0x9E3779B9u32;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as i32
    };
    let mut seeded_ok = true;
    for trial in 0..3 {
        let n = [1usize, 17, 1024][trial];
        let buf: Vec<i16> = (0..n).map(|i| match i % 7 {
            0 => i16::MIN, 1 => i16::MAX, 2 => 0,
            3 => -16384, 4 => 16384,
            _ => (rnd() % 65536 - 32768) as i16,
        }).collect();
        let expect = (buf.iter().map(|&s| (s as f64) * (s as f64))
            .sum::<f64>() / n as f64).sqrt();
        seeded_ok &= (rms(&buf) as f64 - expect).abs() < 0.05;
        seeded_ok &= peak(&buf) == buf.iter()
            .map(|s| (*s as i32).unsigned_abs()).max().unwrap();
    }
    // Rate boundaries: 0, 1, capture, 48k, above cap.
    seeded_ok &= resample_mono_to_16k(&[1000; 100], 0).is_empty()
        && resample_mono_to_16k(&[1000; 16000], 16000).len() == 16000
        && resample_mono_to_16k(&[1000; 48000], 48000).len() == 16000
        && resample_to_stereo48(&[1000; 100], 480000001).is_empty()
        && resample_to_stereo48(&[1000; 48000], 48000).len() == 96000;
    check!("seeded-boundary-samples", seeded_ok);

    // Round 23: rate/index boundaries at the
    // f32 exactness edge (2^24 - 1, 2^24,
    // 2^24 + 1) through the split-cast helpers,
    // and decimate DC at short lengths through
    // the indexed coef normalisation.
    let mut r23 = true;
    for rate in [16777215u32, 16777216, 16777217] {
        // step = rate/48000 > 349: a 48000-sample
        // ramp yields 137 frames, first sample is
        // the ramp start, values stay in range.
        let ramp: Vec<i16> = (0..48000)
            .map(|i| (i % 2000) as i16 - 1000).collect();
        let out = resample_to_stereo48(&ramp, rate);
        r23 &= out.len() == 274 && out[0] == -1000
            && out.iter().all(|&v| (-1000..1000).contains(&v));
        let out16 = resample_mono_to_16k(&ramp, rate);
        r23 &= out16.len() == 45 && out16[0] == -1000;
    }
    r23 &= decimate48_stereo_to_16k_mono(&vec![4000i16; 12])
            == vec![2571, 4495]
        && decimate48_stereo_to_16k_mono(&vec![-4000i16; 12])
            == vec![-2571, -4495];
    check!("round23-boundary-samples", r23);

    // Round 25 (Jeff testing): rate boundaries
    // limit-1/limit/limit+1 at both caps, type
    // boundary u32::MAX, midpoints, seeded random
    // rates in/above/below the good range; lengths
    // against the rate formula, values in range.
    // Decimate/rms at i16 storage extremes.
    let mut r25 = true;
    let mono = vec![1000i16; 48000];
    for rate in [479_999_999u32, 480_000_000, 480_000_001,
                 240_000_000, u32::MAX] {
        let out = resample_to_stereo48(&mono, rate);
        let want = if rate > 480_000_000 { 0 }
            else { (48000u64 * 48000 / rate as u64) as usize * 2 };
        r25 &= out.len() == want
            && out.iter().all(|&v| v == 1000);
    }
    for rate in [159_999_999u32, 160_000_000, 160_000_001,
                 80_000_000, u32::MAX] {
        let out = resample_mono_to_16k(&mono, rate);
        let want = if rate > 160_000_000 { 0 }
            else { (48000u64 * 16000 / rate as u64) as usize };
        r25 &= out.len() == want
            && out.iter().all(|&v| v == 1000);
    }
    let mut seed25 = 0x2545F491u32;
    for _ in 0..7 {
        seed25 = seed25.wrapping_mul(1664525)
            .wrapping_add(1013904223);
        // 3 good-range, 2 above cap, 2 below via mix
        let rate = 1 + seed25 % 500_000_000;
        let out = resample_to_stereo48(&mono, rate);
        let want = if rate > 480_000_000 { 0 }
            else { (48000u64 * 48000 / rate as u64) as usize * 2 };
        r25 &= out.len() == want;
    }
    // Mid-buffer only: zero-padded edges settle
    // from below (see edge-overshoot finding).
    r25 &= decimate48_stereo_to_16k_mono(&vec![i16::MAX; 96000])
            [4000..12000].iter().all(|&v| v > 32000)
        && decimate48_stereo_to_16k_mono(&vec![i16::MIN; 96000])
            [4000..12000].iter().all(|&v| v < -32000)
        && (rms(&[i16::MIN; 100]) - 32768.0).abs() < 1.0
        && (rms(&[i16::MAX; 100]) - 32767.0).abs() < 1.0;
    check!("round25-boundary-seeded", r25);

    // Golden self-test, whole.
    check!("vad_selftest 20/20", vad_selftest() == (20, 20));

    unsafe {
        println!("pcm differential: {}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
