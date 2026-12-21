// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the SBC frame rules worked by hand
// (header bit layout, frame-length formula, CRC-8 poly 0x1d
// init 0x0f cross-checked in Python, allocation sums) plus
// as-is behaviour. Findings pinned: unvalidated config
// (unknown rate encodes as 48 kHz; blocks/subbands half-used
// -- 4 zero-pads (round 17; was panic), 32 overshoots; bitpool 0/54/255
// encode, mono 255 allocates 36 bits to one subband),
// parse_header verifies no CRC and maps joint/dual to 2
// channels, leftover PCM kept at sample granularity.
// NOT run against Rattle.
//   { echo 'pub mod sbc {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-sbc \
//     && timeout 60 /tmp/diff-sbc
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::sbc;
use lib::sbc::*;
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

fn cfg(rate: u32, ch: ChannelMode, alloc: AllocMethod, bp: u8) -> SbcConfig {
    SbcConfig { sample_rate: rate, channels: ch, blocks: 16,
                subbands: 8, alloc, bitpool: bp }
}

fn main() {
    let stereo49 = cfg(48000, ChannelMode::Stereo, AllocMethod::Loudness, 49);

    // Frame-length formula: 4 + 4*8*ch/8 + ceil(16*bp/8).
    check!("frame lengths 110/86/mono",
        stereo49.frame_length() == 110
        && cfg(44100, ChannelMode::Stereo, AllocMethod::Loudness, 37)
            .frame_length() == 86
        && cfg(48000, ChannelMode::Mono, AllocMethod::Loudness, 31)
            .frame_length() == 70
        && stereo49.samples_per_frame() == 128);

    // Header byte: freq(2) blocks=11 chan(2) alloc subbands=1.
    let mut headers = Vec::new();
    for rate in [16000, 32000, 44100, 48000] {
        let mut e = SbcEncoder::new(
            cfg(rate, ChannelMode::Stereo, AllocMethod::Loudness, 49));
        headers.push(e.encode(&vec![0i16; 256])[1]);
    }
    check!("header freq bits", headers == vec![0x39, 0x79, 0xB9, 0xF9]);
    let mut e = SbcEncoder::new(
        cfg(48000, ChannelMode::Mono, AllocMethod::Snr, 31));
    let f = e.encode(&vec![0i16; 128]);
    check!("header mono+snr, sync, bitpool byte",
        f[0] == 0x9C && f[1] == 0xF3 && f[2] == 31 && f.len() == 70);

    // CRC-8 vectors (Python cross-check, poly 0x1d init 0x0f).
    check!("crc8 vectors",
        crc8(&[]) == 0x0f && crc8(&[0]) == 0xbb
        && crc8(b"123456789") == 0x1e);

    // Silence: zero scale factors, CRC verifies over
    // header bytes 1..3 + scale-factor bytes, frames repeat.
    let mut e = SbcEncoder::new(stereo49);
    let frames = e.encode(&vec![0i16; 256 * 4]);
    let (_, _, _, sf) = parse_header(&frames).unwrap();
    let crc_ok = crc8(&[frames[1], frames[2], frames[4], frames[5],
                        frames[6], frames[7], frames[8], frames[9],
                        frames[10], frames[11]]) == frames[3];
    check!("silence frames/sf/crc/repeat",
        frames.len() == 440 && sf == [[0; 8]; 2] && crc_ok
        && frames[..110] == frames[110..220]);

    // Allocation sums to bitpool across the mandatory range,
    // both methods/channel modes, deterministic pseudo-random
    // scale factors; mono second channel stays zero.
    let mut seed = 0x12345678u32;
    let mut rnd = move || { seed = seed.wrapping_mul(1664525)
        .wrapping_add(1013904223); (seed >> 24) as u8 & 0x0F };
    let mut alloc_ok = true;
    for bp in 2..=53u8 {
        for ch in [ChannelMode::Mono, ChannelMode::Stereo] {
            for alloc in [AllocMethod::Loudness, AllocMethod::Snr] {
                let sf = [[rnd(), rnd(), rnd(), rnd(),
                           rnd(), rnd(), rnd(), rnd()],
                          [rnd(), rnd(), rnd(), rnd(),
                           rnd(), rnd(), rnd(), rnd()]];
                let bits = allocate(&cfg(44100, ch, alloc, bp), &sf);
                let total: u32 =
                    bits.iter().flatten().map(|&v| v as u32).sum();
                if total != bp as u32 { alloc_ok = false; }
                if ch == ChannelMode::Mono && bits[1] != [0; 8] {
                    alloc_ok = false;
                }
            }
        }
    }
    check!("allocation sums sweep 2..=53", alloc_ok);

    // Loudness vs SNR allocation differ where offsets bite:
    // flat scale factors at 48 kHz favour subband 0 under
    // loudness (offset -4) but not under SNR.
    let flat = [[8u8; 8]; 2];
    let loud = allocate(&stereo49, &flat);
    let snr = allocate(&cfg(48000, ChannelMode::Stereo,
                             AllocMethod::Snr, 49), &flat);
    check!("loudness favours subband 0, snr flat-ish",
        loud[0][0] > loud[0][1] && snr[0][0] <= snr[0][1] + 1
        && loud != snr);

    // Tone: nonzero scale factors, parse round-trip, and the
    // allocation the decoder recomputes sums to bitpool.
    let mut e = SbcEncoder::new(stereo49);
    let mut pcm = vec![0i16; 256 * 20];
    for i in 0..128 * 20 {
        let v = ((i as f64 * 2.0 * std::f64::consts::PI
                  * 440.0 / 48000.0).sin() * 12000.0) as i16;
        pcm[i * 2] = v;
        pcm[i * 2 + 1] = v;
    }
    let frames = e.encode(&pcm);
    let (rate, chans, bp, sf) = parse_header(&frames[1100..]).unwrap();
    let total: u32 = allocate(&stereo49, &sf)
        .iter().flatten().map(|&v| v as u32).sum();
    check!("tone round-trip",
        frames.len() == 2200 && rate == 48000 && chans == 2
        && bp == 49 && sf[0].iter().any(|&v| v > 0) && total == 49);

    // Channel independence: loud left, silent right.
    let mut e = SbcEncoder::new(stereo49);
    let mut pcm = vec![0i16; 256 * 4];
    for i in 0..128 * 4 { pcm[i * 2] = if i % 2 == 0 { 16000 } else { -16000 }; }
    let frames = e.encode(&pcm);
    let (_, _, _, sf) = parse_header(&frames[330..]).unwrap();
    check!("silent channel zero sf",
        sf[1] == [0; 8] && sf[0].iter().any(|&v| v > 0));

    // Leftover PCM kept at sample granularity.
    let mut e = SbcEncoder::new(stereo49);
    check!("leftover pending",
        e.encode(&vec![0i16; 255]).is_empty()
        && e.encode(&[0]).len() == 110
        && e.encode(&[]).is_empty());

    // History carries: silence after loud differs from fresh
    // silence (72-sample analysis history).
    let mut e = SbcEncoder::new(stereo49);
    let _ = e.encode(&vec![20000i16; 256]);
    let after = e.encode(&vec![0i16; 256]);
    let mut e2 = SbcEncoder::new(stereo49);
    let fresh = e2.encode(&vec![0i16; 256]);
    check!("history carries across frames", after != fresh);

    // FINDING: unknown sample rate encodes as 48000.
    let mut e = SbcEncoder::new(
        cfg(22050, ChannelMode::Stereo, AllocMethod::Loudness, 49));
    let f = e.encode(&vec![0i16; 256]);
    check!("finding: 22050 encodes as 48k",
        f[1] == 0xF9
        && parse_header(&f).map(|p| p.0) == Some(48000));

    // FINDING: blocks/subbands half-used. 4 panics, 32
    // overshoots frame_length, 0 panics on the empty frame.
    let small = SbcConfig { blocks: 4, ..stereo49 };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        SbcEncoder::new(small).encode(&vec![0i16; 256])
    }));
    // Round 17: short frame zero-padded, no panic:
    // 256 samples / 64 per frame = 4 frames of 110 bytes.
    check!("round17: blocks=4 zero-pads", r.map(|f| f.len()).ok() == Some(440));
    let big = SbcConfig { blocks: 32, ..stereo49 };
    let f = SbcEncoder::new(big).encode(&vec![0i16; 512]);
    check!("finding: blocks=32 frame 110 vs frame_length 208",
        f.len() == 110 && big.frame_length() == 208);
    let zero = SbcConfig { blocks: 0, ..stereo49 };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        SbcEncoder::new(zero).encode(&vec![0i16; 10])
    }));
    check!("round17: blocks=0 yields no frames",
        r.map(|f| f.len()).ok() == Some(0));

    // FINDING: bitpool unchecked (stereo frames still match
    // frame_length); mono 255 allocates 36 bits to a subband.
    let mut bp_ok = true;
    for bp in [0u8, 1, 54, 100, 255] {
        let c = cfg(48000, ChannelMode::Stereo, AllocMethod::Loudness, bp);
        let f = SbcEncoder::new(c).encode(&vec![1000i16; 256]);
        if f.len() != c.frame_length() { bp_ok = false; }
    }
    let mono255 = allocate(
        &cfg(48000, ChannelMode::Mono, AllocMethod::Loudness, 255),
        &[[15; 8]; 2]);
    check!("finding: bitpool unchecked, mono255 max 36 bits",
        bp_ok && *mono255.iter().flatten().max().unwrap() == 36);

    // FINDING: parse_header verifies no CRC, ignores
    // blocks/alloc bits, joint/dual report 2 channels, and
    // header+scale-factors alone parses; one byte short or
    // bad sync is None.
    let mut fr = vec![0x9C, 0b1111_0101, 49, 0x00];
    fr.extend([0xAB; 8]);
    let joint = parse_header(&fr);
    fr[1] = 0b1111_1101; // dual channel
    let dual = parse_header(&fr);
    check!("finding: parse_header lax",
        joint.map(|p| (p.0, p.1, p.2)) == Some((48000, 2, 49))
        && joint.map(|p| p.3) == Some([[10, 11, 10, 11, 10, 11, 10, 11]; 2])
        && dual.map(|p| p.1) == Some(2)
        && parse_header(&fr[..11]).is_none()
        && parse_header(&[0x9D, 0xF9, 49, 0]).is_none()
        && parse_header(&[]).is_none());

    // Round 22 seeded samples (Jeff's testing
    // addition): fixed-seed LCG PCM at i16 storage
    // extremes/midpoints and random in-range values,
    // encoded at boundary bitpools (2, 53) and
    // rates; frame length and header sync must hold
    // and allocation must sum to the bitpool.
    let mut seed = 0x85EBCA6Bu32;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as i32
    };
    let mut seeded_ok = true;
    for (rate, bp) in [(16000u32, 2u8), (44100, 37), (48000, 53)] {
        let c = cfg(rate, ChannelMode::Stereo,
            AllocMethod::Loudness, bp);
        let pcm: Vec<i16> = (0..256 * 4).map(|i| match i % 7 {
            0 => i16::MIN, 1 => i16::MAX, 2 => 0,
            3 => -16384, 4 => 16384,
            _ => (rnd() % 65536 - 32768) as i16,
        }).collect();
        let f = SbcEncoder::new(c).encode(&pcm);
        seeded_ok &= f.len() == c.frame_length() * 4
            && f[0] == 0x9C && f[2] == bp;
        let alloc = allocate(&c, &[[7; 8]; 2]);
        seeded_ok &= alloc.iter().flatten()
            .map(|&v| v as u32).sum::<u32>() == bp as u32;
    }
    // crc8 boundary: empty is the init value, and
    // storage extremes of the byte range encode.
    seeded_ok &= crc8(&[]) == 0x0f
        && crc8(&[0]) != crc8(&[255]);
    check!("seeded-boundary-samples", seeded_ok);

    // Round 23: allocate at scale-factor storage
    // extremes (0 and 255, saturating_sub path)
    // and encode at bitpool boundaries crossing
    // the levels construction seam (n = 24/25).
    let mut r23 = true;
    for sfv in [0u8, 1, 15, 254, 255] {
        let bits = allocate(&stereo49, &[[sfv; 8]; 2]);
        r23 &= bits.iter().flatten()
            .map(|&v| v as u32).sum::<u32>() == 49;
    }
    for bp in [24u8, 25, 49, 53] {
        let c = cfg(48000, ChannelMode::Stereo,
            AllocMethod::Loudness, bp);
        let f = SbcEncoder::new(c)
            .encode(&vec![20000i16; 256]);
        r23 &= f.len() == c.frame_length()
            && f[0] == 0x9C && f[2] == bp;
        let cm = cfg(48000, ChannelMode::Mono,
            AllocMethod::Loudness, bp);
        let fm = SbcEncoder::new(cm)
            .encode(&vec![20000i16; 128]);
        r23 &= fm.len() == cm.frame_length()
            && fm[0] == 0x9C;
    }
    // Mono bitpool 255 concentrates allocation
    // (max 36 bits to one subband, pinned above),
    // which is where levels n > 24 occurs.
    let cm = cfg(48000, ChannelMode::Mono,
        AllocMethod::Loudness, 255);
    let fm = SbcEncoder::new(cm)
        .encode(&vec![20000i16; 128]);
    r23 &= !fm.is_empty() && fm[0] == 0x9C;
    check!("round23-boundary-samples", r23);

    // In-guest selftest, whole.
    check!("selftest 10 pass 0 fail", selftest() == (10, 0));

    unsafe {
        println!("sbc differential: {}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
