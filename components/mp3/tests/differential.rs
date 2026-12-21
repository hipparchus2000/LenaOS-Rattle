// Differential vectors for src/lib.rt. Round 33 prep
// (UNVERIFIED as Rattle until the proved build runs on the
// VM). Expected results are the MPEG Layer III header/frame-
// length rules worked by hand (sync/version/layer/bitrate/
// sample-rate tables, 144/72 coefficients, side-info sizes,
// 1152/576 samples per frame) on hand-built zeroed and
// bit-crafted frames. Round 33 bug fixes pinned below:
// probe format from the first audio frame (was: a skipped
// Xing frame's), per-frame duration + byte-weighted average
// bitrate (was: first-header pricing, per-frame mean),
// oversized ID3v2 claims the file (was: scan tag payload
// from byte 0), trailing ID3v1 stripped (was: syncs in tag
// text counted as frames), part2_3_length past the available
// main data is a silent granule (was: invented zero bits
// decoded as loud audio), Decoder believing after an info
// frame like probe. Limits kept pinned: later mono/stereo/
// MPEG-2 frames map onto the first format, info-frame main
// data feeds the reservoir, over-reaching back-pointer is
// silence, reserved Huffman tables 4/14 as table 0, CRC/
// private/emphasis bits ignored (CRC validation is source-
// documented as unsupported), junk after the first frame
// gets that frame rejected by the confirming-sync check.
// Boundary method (Jeff): limit-1/limit/limit+1, ~3 seeded-
// random in range, 2 above, 2 below, storage-type extremes
// and halfway points (bitrate/rate indices, ID3 sizes,
// reservoir back-pointer, part2_3_length, header space).
//   { echo 'pub mod mp3 {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-mp3 && timeout 60 /tmp/diff-mp3
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::mp3;
use lib::mp3::*;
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

// Zeroed frame: version 3=MPEG-1, 2=MPEG-2, 0=MPEG-2.5;
// mode 0 stereo, 1 joint, 2 dual, 3 mono.
fn frame(ver: u32, br: u32, kbps: u32, sr: u32, rate: u32,
         mode: u32) -> Vec<u8> {
    frame_ext(ver, br, kbps, sr, rate, mode, 0, 0, false)
}
fn frame_ext(ver: u32, br: u32, kbps: u32, sr: u32, rate: u32,
             mode: u32, ext: u32, pad: u32, crc: bool) -> Vec<u8> {
    let coeff = if ver == 3 { 144 } else { 72 };
    let len = (coeff * kbps * 1000 / rate) as usize + pad as usize;
    let h: u32 = (0x7ff << 21) | (ver << 19) | (1 << 17)
        | ((!crc as u32) << 16) | (br << 12) | (sr << 10)
        | (pad << 9) | (mode << 6) | (ext << 4);
    let mut f = vec![0u8; len];
    f[..4].copy_from_slice(&h.to_be_bytes());
    f
}
fn st() -> Vec<u8> { frame(3, 9, 128, 0, 44100, 0) } // 417 bytes
fn mono() -> Vec<u8> { frame(3, 9, 128, 0, 44100, 3) }
fn info_of(f: &[u8]) -> (u32, u32, u32, u32) {
    let i = probe(f).unwrap();
    (i.sample_rate, i.channels, i.bitrate_kbps, i.duration_ms)
}
fn nz(s: &[i16]) -> usize { s.iter().filter(|&&x| x != 0).count() }
fn sum(s: &[i16]) -> i64 { s.iter().map(|&x| x as i64).sum() }

struct Bw { bytes: Vec<u8>, pos: usize }
impl Bw {
    fn bits(&mut self, v: u32, n: u32) {
        for i in (0..n).rev() {
            if (v >> i) & 1 == 1 {
                self.bytes[self.pos / 8] |= 1 << (7 - self.pos % 8);
            }
            self.pos += 1;
        }
    }
}
// MPEG-1 frame with crafted side info (uniform granules,
// scalefac_compress 0 so no scalefactor bits) and filled main.
fn crafted(mode: u32, ext: u32, mdb: u32, part: u32, big: u32,
           gain: u32, table: u32, winsw: bool, block: u32,
           mixed: bool, fill: u8) -> Vec<u8> {
    let ch = if mode == 3 { 1 } else { 2 };
    let side_len = if ch == 1 { 17 } else { 32 };
    let mut f = vec![fill; 417];
    f[..4].copy_from_slice(&st()[..4]);
    f[3] = ((mode as u8) << 6) | ((ext as u8) << 4);
    let mut bw = Bw { bytes: vec![0; side_len], pos: 0 };
    bw.bits(mdb, 9);
    bw.bits(0, if ch == 1 { 5 } else { 3 });
    for _ in 0..ch { for _ in 0..4 { bw.bits(0, 1); } } // scfsi
    for _ in 0..2 {
        for _ in 0..ch {
            bw.bits(part, 12);
            bw.bits(big, 9);
            bw.bits(gain, 8);
            bw.bits(0, 4);
            bw.bits(winsw as u32, 1);
            if winsw {
                bw.bits(block, 2);
                bw.bits(mixed as u32, 1);
                bw.bits(table, 5);
                bw.bits(table, 5);
                for _ in 0..3 { bw.bits(0, 3); }
            } else {
                bw.bits(table, 5);
                bw.bits(table, 5);
                bw.bits(table, 5);
                bw.bits(7, 4);
                bw.bits(7, 3);
            }
            bw.bits(0, 1); // preflag
            bw.bits(0, 1); // scalefac_scale
            bw.bits(0, 1); // count1_table_b
        }
    }
    f[4..4 + side_len].copy_from_slice(&bw.bytes);
    f
}
fn loud() -> Vec<u8> {
    crafted(0, 0, 0, 200, 100, 210, 1, false, 0, false, 0xa5)
}

fn main() {
    // Header tables: every sample rate, both bitrate tables.
    let rates_ok = [(3, 9, 128, [44100, 48000, 32000]),
                    (2, 8, 64, [22050, 24000, 16000]),
                    (0, 8, 64, [11025, 12000, 8000])]
        .iter().all(|&(ver, br, kbps, rates)| {
            rates.iter().enumerate().all(|(sr, &rate)| {
                let f = frame(ver, br, kbps, sr as u32, rate, 0);
                probe(&f).map(|i| (i.sample_rate, i.bitrate_kbps))
                    == Some((rate, kbps))
            })
        });
    let m1 = [32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192,
              224, 256, 320];
    let lsf = [8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128,
               144, 160];
    check!("rate/bitrate tables", rates_ok
        && m1.iter().enumerate().all(|(i, &k)| {
            probe(&frame(3, i as u32 + 1, k, 0, 44100, 0))
                .map(|x| x.bitrate_kbps) == Some(k) })
        && lsf.iter().enumerate().all(|(i, &k)| {
            probe(&frame(2, i as u32 + 1, k, 0, 22050, 0))
                .map(|x| x.bitrate_kbps) == Some(k) }));

    // Zeroed frames decode to exact silence, right lengths:
    // MPEG-1 1152/ch, MPEG-2/2.5 576/ch, mono/stereo/dual.
    let d = decode(&st()).unwrap();
    let dm = decode(&mono()).unwrap();
    let d2 = decode(&frame(2, 8, 64, 0, 22050, 0)).unwrap();
    let d25 = decode(&frame(0, 1, 8, 2, 8000, 3)).unwrap();
    check!("silent frames", st().len() == 417
        && (d.0.len(), d.1, d.2, nz(&d.0)) == (2304, 44100, 2, 0)
        && (dm.0.len(), dm.2, nz(&dm.0)) == (1152, 1, 0)
        && (d2.0.len(), d2.1, d2.2) == (1152, 22050, 2)
        && (d25.0.len(), d25.1, d25.2) == (576, 8000, 1)
        && info_of(&frame(3, 9, 128, 0, 44100, 2)).1 == 2
        && frame_ext(3, 9, 128, 0, 44100, 0, 0, 1, false).len()
            == 418
        && probe(&frame_ext(3, 9, 128, 0, 44100, 0, 0, 1, false))
            .is_some());

    // Probe arithmetic: duration truncates to ms; average
    // bitrate is byte-weighted, rounded (round 33).
    let two = [st(), st()].concat();
    let vbr = [st(), frame(3, 2, 40, 0, 44100, 0),
               frame(3, 2, 40, 0, 44100, 0)].concat();
    let hundred: Vec<u8> = std::iter::repeat(st()).take(100)
        .flatten().collect();
    check!("probe arithmetic", info_of(&st())
            == (44100, 2, 128, 26)
        && info_of(&two) == (44100, 2, 128, 52)
        && info_of(&vbr) == (44100, 2, 69, 78)
        && info_of(&hundred).3 == 2612);

    // Rejected headers and empty/junk input.
    let bad = |h: u32| {
        let mut f = vec![0u8; 500];
        f[..4].copy_from_slice(&h.to_be_bytes());
        probe(&f).is_none()
    };
    let base: u32 = (0x7ff << 21) | (3 << 19) | (1 << 17)
        | (1 << 16) | (9 << 12);
    check!("bad headers", bad(base & !(3 << 19) | (1 << 19))
        && bad(base & !(3 << 17) | (2 << 17)) // Layer II
        && bad(base & !(0xf << 12))           // free format
        && bad(base | (0xf << 12))            // bad bitrate idx
        && bad(base | (3 << 10))              // bad rate idx
        && probe(&[]).is_none() && probe(b"no frames here....")
            .is_none()
        && decode(&[]).unwrap_err()
            == "no MPEG Layer III frames found");

    // ID3v2: normal, footer flag, masked synchsafe high bits;
    // round 33: an oversized tag claims the file (no scan of
    // the tag payload from byte 0).
    let mut id3 = b"ID3\x04\x00\x00\x00\x00\x00\x05hello".to_vec();
    id3.extend(&two);
    let mut id3f = b"ID3\x04\x00\x10\x00\x00\x00\x05hello0123456789"
        .to_vec();
    id3f.extend(&two);
    let mut id3hi = b"ID3\x04\x00\x00\x80\x80\x80\x85hello".to_vec();
    id3hi.extend(&two);
    let mut id3big = b"ID3\x04\x00\x00\x7f\x7f\x7f\x7f".to_vec();
    id3big.extend(&two);
    let mut junk = b"hello world junk".to_vec();
    junk.extend(&two);
    let mut tag = two.clone();
    let mut id3v1 = vec![0u8; 128];
    id3v1[..3].copy_from_slice(b"TAG");
    tag.extend(id3v1);
    check!("id3/junk prefix", info_of(&id3).3 == 52
        && decode(&id3).unwrap().0.len() == 4608
        && info_of(&id3f).3 == 52 && info_of(&id3hi).3 == 52
        && probe(&id3big).is_none() && decode(&id3big).is_err()
        && info_of(&junk).3 == 52 && info_of(&tag).3 == 52);

    // Xing/Info/VBRI skipped (mono Xing at offset 21, VBRI at
    // fixed 36); a lone info frame is no stream at all.
    let with_tag = |mut f: Vec<u8>, off: usize, t: &[u8; 4]| {
        f[off..off + 4].copy_from_slice(t);
        f
    };
    check!("info frames",
        [b"Xing", b"Info"].iter().all(|t| {
            let d = [with_tag(st(), 36, t), st()].concat();
            info_of(&d).3 == 26
                && decode(&d).unwrap().0.len() == 2304 })
        && info_of(&[with_tag(st(), 36, b"VBRI"), st()].concat()).3
            == 26
        && info_of(&[with_tag(mono(), 21, b"Xing"), mono()].concat())
            == (44100, 1, 128, 26)
        && info_of(&[with_tag(mono(), 36, b"VBRI"), mono()].concat())
            .3 == 26
        && probe(&with_tag(st(), 36, b"Xing")).is_none()
        && decode(&with_tag(st(), 36, b"Xing")).is_err());

    // Round 33: probe reports the first audio frame's format,
    // agreeing with decode (was: the skipped Xing frame's).
    let d = [with_tag(st(), 36, b"Xing"), mono()].concat();
    let dec = decode(&d).unwrap();
    check!("round33: xing format agrees with decode",
        info_of(&d) == (44100, 1, 128, 26)
        && (dec.0.len(), dec.1, dec.2) == (1152, 44100, 1));

    // Finding: later frames map onto the first frame's format.
    let sm = decode(&[st(), mono()].concat()).unwrap();
    let ms = decode(&[mono(), st()].concat()).unwrap();
    let mixed = [st(), frame(2, 8, 64, 0, 22050, 0)].concat();
    let mx = decode(&mixed).unwrap();
    check!("finding: first-frame format lock",
        (sm.0.len(), sm.2) == (4608, 2)
        && (ms.0.len(), ms.2) == (2304, 1)
        && (mx.0.len(), mx.1, mx.2) == (3456, 44100, 2)
        && info_of(&mixed) == (44100, 2, 96, 52));

    // Confirming sync: lone header + junk rejected; junk after
    // the first frame rejects that frame; two frames then junk
    // keeps all; truncated tail dropped; single frame at EOF
    // accepted (silent-frames check above).
    let mut lone = st()[..4].to_vec();
    lone.extend(vec![0u8; 100]);
    lone.extend(&two);
    let mut junk_mid = st();
    junk_mid.extend(b"junkjunk");
    junk_mid.extend(&st());
    let mut junk_late = two.clone();
    junk_late.extend(b"junkjunk");
    junk_late.extend(&st());
    let mut trunc = st();
    trunc.extend_from_slice(&st()[..200]);
    check!("finding: confirming sync / truncation",
        info_of(&lone).3 == 52
        && decode(&lone).unwrap().0.len() == 4608
        && info_of(&junk_mid).3 == 26
        && decode(&junk_mid).unwrap().0.len() == 2304
        && info_of(&junk_late).3 == 78
        && decode(&junk_late).unwrap().0.len() == 6912
        && info_of(&trunc).3 == 26
        && decode(&trunc).unwrap().0.len() == 2304
        && probe(&st()[..200]).is_none());

    // Crafted loud frame: deterministic, clipped, exact sums;
    // block types and joint-stereo MS change the output.
    let loud1 = decode(&loud()).unwrap().0;
    let short = decode(&crafted(0, 0, 0, 200, 100, 210, 1,
                                 true, 2, false, 0xa5)).unwrap().0;
    let short_mixed = decode(&crafted(0, 0, 0, 200, 100, 210, 1,
                                       true, 2, true, 0xa5))
        .unwrap().0;
    let ms_stereo = decode(&crafted(1, 2, 0, 200, 100, 210, 1,
                                     false, 0, false, 0xa5))
        .unwrap().0;
    check!("crafted decode", nz(&loud1) == 2230
        && sum(&loud1) == 2025250
        && loud1.iter().any(|&x| x == -32768)
        && decode(&loud()).unwrap().0 == loud1
        && (nz(&short), sum(&short)) == (1872, -933566)
        && (nz(&short_mixed), sum(&short_mixed))
            == (2210, 3523738)
        && (nz(&ms_stereo), sum(&ms_stereo)) == (1119, 1259287));

    // Reserved Huffman tables 4/14 decode exactly as table 0
    // (count1 region still sounds); extremes never panic.
    let t0 = decode(&crafted(0, 0, 0, 200, 100, 210, 0,
                              false, 0, false, 0xa5)).unwrap().0;
    let extremes = crafted(0, 0, 0, 4095, 511, 255, 31,
                           true, 2, true, 0xff);
    check!("finding: reserved tables / extremes",
        nz(&t0) == 2246
        && [4, 14].iter().all(|&t| {
            decode(&crafted(0, 0, 0, 200, 100, 210, t,
                            false, 0, false, 0xa5)).unwrap().0
                == t0 })
        // Round 33: part2_3_length 4095 past the 3048 main
        // bits is a silent granule, not invented zero bits.
        && decode(&[extremes.clone(), extremes].concat())
            .map(|x| (x.0.len(), nz(&x.0))) == Ok((4608, 0)));

    // Reservoir: back-pointer into the previous frame's main
    // data (and into a Xing frame's), over-reach is silence.
    let prev = crafted(0, 0, 0, 0, 0, 0, 0, false, 0, false,
                       0xa5);
    let back = crafted(0, 0, 100, 200, 100, 210, 1,
                       false, 0, false, 0x00);
    let no_back = crafted(0, 0, 0, 200, 100, 210, 1,
                          false, 0, false, 0x00);
    let mut xing = vec![0xa5u8; 417];
    xing[..4].copy_from_slice(&st()[..4]);
    xing[36..40].copy_from_slice(b"Xing");
    let over = crafted(0, 0, 511, 200, 100, 210, 1,
                       false, 0, false, 0xa5);
    let over_d = decode(&over).unwrap().0;
    check!("reservoir",
        sum(&decode(&[prev.clone(), back.clone()].concat())
            .unwrap().0) == 2025250
        && sum(&decode(&[prev.clone(), no_back].concat()).unwrap().0)
            == 4063438
        && sum(&decode(&[xing, back].concat()).unwrap().0)
            == 2025250
        && over_d.len() == 2304 && nz(&over_d) == 0);

    // CRC bytes and private/copyright/original/emphasis bits
    // are ignored: identical PCM.
    let mut crc_frame = vec![0u8; 417];
    crc_frame[..4].copy_from_slice(
        &frame_ext(3, 9, 128, 0, 44100, 0, 0, 0, true)[..4]);
    crc_frame[4] = 0xde;
    crc_frame[5] = 0xad;
    crc_frame[6..].copy_from_slice(&loud()[4..415]);
    let mut emph = loud();
    emph[3] |= 0x0f;
    check!("finding: crc/emphasis ignored",
        decode(&crc_frame).unwrap().0 == loud1
        && decode(&emph).unwrap().0 == loud1);

    // Streaming Decoder: per-frame yields, iterator, exhaustion.
    let mut dec = Decoder::new(&two);
    let f1 = dec.next_frame().unwrap();
    let f2 = dec.next().unwrap();
    check!("streaming decoder",
        (f1.0.len(), f1.1, f1.2) == (2304, 44100, 2)
        && f2.0.len() == 2304
        && dec.next_frame().is_none() && dec.next().is_none());

    // Garbage never panics: pseudo-random bytes and 0xff main
    // data (main_data_begin 511, so silent frames).
    let mut seed = 12345u32;
    let data: Vec<u8> = (0..100000).map(|_| {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        (seed >> 16) as u8
    }).collect();
    let mut ff = st();
    for b in &mut ff[36..] { *b = 0xff; }
    check!("garbage robustness", probe(&data).is_none()
        && decode(&data).is_err()
        && decode(&[ff.clone(), ff].concat())
            .map(|x| (x.0.len(), nz(&x.0))) == Ok((4608, 0)));

    // ---- Round 33 additions (Jeff boundary method) ----
    // Mixed-rate duration priced per frame: 1152/32000 =
    // 36 ms + 1152/48000 = 24 ms = 60 (first-header pricing
    // gave 72); byte-weighted average stays 128 kbps.
    let mixed_rate = [frame(3, 9, 128, 2, 32000, 0),
                      frame(3, 9, 128, 1, 48000, 0)].concat();
    check!("round33: mixed-rate duration",
        info_of(&mixed_rate) == (32000, 2, 128, 60));
    // Xing then audio then junk: probe and Decoder both
    // believe after the info frame (Decoder used to reject
    // the audio frame on the confirming-sync check).
    let mut xaj = with_tag(st(), 36, b"Xing");
    xaj.extend(&st());
    xaj.extend(b"junkjunk");
    check!("round33: xing+audio+junk believed",
        info_of(&xaj).3 == 26
        && decode(&xaj).map(|x| x.0.len()) == Ok(2304));
    // ID3v1 tag text containing a whole small frame: stripped,
    // not counted (was: +72 ms and +576 samples).
    let small = frame(0, 1, 8, 2, 8000, 3); // 72 bytes
    let mut tag2 = two.clone();
    let mut id3v1b = vec![0u8; 128];
    id3v1b[..3].copy_from_slice(b"TAG");
    id3v1b[3..3 + small.len()].copy_from_slice(&small);
    tag2.extend(id3v1b);
    check!("round33: id3v1 frame not counted",
        info_of(&tag2).3 == 52
        && decode(&tag2).map(|x| x.0.len()) == Ok(4608));
    // ID3v2 size boundaries: 0/1/127/128/16383-byte tags skip
    // exactly; a tag claiming exactly the rest, or one byte
    // more, leaves no audio.
    let id3_of = |size: usize, audio: bool| {
        let mut v = b"ID3\x04\x00\x00".to_vec();
        v.push(((size >> 21) & 0x7f) as u8);
        v.push(((size >> 14) & 0x7f) as u8);
        v.push(((size >> 7) & 0x7f) as u8);
        v.push((size & 0x7f) as u8);
        v.extend(vec![0u8; size]);
        if audio { v.extend(&two); }
        v
    };
    check!("round33: id3v2 size boundaries",
        [0usize, 1, 127, 128, 16383].iter().all(|&n| {
            info_of(&id3_of(n, true)).3 == 52 })
        && probe(&id3_of(834, false)).is_none()
        && probe(&id3_of(835, false)).is_none());
    // Reservoir back-pointer boundary: previous main data is
    // 381 bytes, so 380/381 reach, 382 over-reaches to
    // silence for that frame; 511 is the field maximum.
    let back_at = |mdb: u32| {
        let b = crafted(0, 0, mdb, 200, 100, 210, 1,
                        false, 0, false, 0x00);
        nz(&decode(&[prev.clone(), b].concat()).unwrap().0)
    };
    check!("round33: reservoir boundary",
        back_at(380) > 0 && back_at(381) > 0
        && back_at(382) == nz(&decode(&prev).unwrap().0)
        && back_at(511) == nz(&decode(&prev).unwrap().0));
    // part2_3_length boundary (mono: 396 main bytes = 3168
    // bits, two granules): 1584+1584 fits exactly and
    // sounds; 3169 in the first granule overruns to silence.
    let mono_part = |part: u32| {
        decode(&crafted(3, 0, 0, part, 100, 210, 1,
                        false, 0, false, 0xa5)).unwrap().0
    };
    check!("round33: part2_3 boundary",
        nz(&mono_part(1584)) > 0
        && nz(&mono_part(3168)) > 0
        && nz(&mono_part(3169)) == 0
        && nz(&mono_part(4095)) == 0);
    // Whole header space: every version/bitrate/rate/mode
    // single zeroed frame probes and decodes to silence at
    // the exact length (504 combinations).
    let mut hdr_ok = true;
    for &(ver, table) in &[(3u32, &m1[..]), (2, &lsf[..]),
                           (0, &lsf[..])] {
        let rates: [u32; 3] = match ver {
            3 => [44100, 48000, 32000],
            2 => [22050, 24000, 16000],
            _ => [11025, 12000, 8000],
        };
        for (i, &kbps) in table.iter().enumerate() {
            for sr in 0..3u32 {
                for mode in 0..4u32 {
                    let f = frame(ver, i as u32 + 1, kbps, sr,
                                  rates[sr as usize], mode);
                    let spf = if ver == 3 { 1152 } else { 576 };
                    let ch = if mode == 3 { 1 } else { 2 };
                    hdr_ok &= probe(&f).map(|x| (x.sample_rate,
                        x.channels, x.bitrate_kbps))
                        == Some((rates[sr as usize], ch, kbps))
                        && decode(&f).map(|x| (x.0.len(), nz(&x.0)))
                            == Ok((spf * ch as usize, 0));
                }
            }
        }
    }
    check!("round33: whole header space", hdr_ok);
    // Seeded-random mutated streams: never panic (overflow
    // checks on in the recipe), and whenever both probe and
    // decode succeed their formats agree.
    let mut seed2 = 0x9e3779b9u32;
    let mut rnd = move || {
        seed2 ^= seed2 << 13; seed2 ^= seed2 >> 17;
        seed2 ^= seed2 << 5; seed2
    };
    let mut fuzz_ok = true;
    for trial in 0..2000u32 {
        let mut data = Vec::new();
        for _ in 0..(1 + rnd() % 4) {
            let ver = [0u32, 2, 3][(rnd() % 3) as usize];
            let br = 1 + rnd() % 14;
            let sr = rnd() % 3;
            let kbps = if ver == 3 { m1[(br - 1) as usize] }
                       else { lsf[(br - 1) as usize] };
            let rate = match ver {
                3 => [44100, 48000, 32000][sr as usize],
                2 => [22050, 24000, 16000][sr as usize],
                _ => [11025, 12000, 8000][sr as usize],
            };
            let mut f = frame(ver, br, kbps, sr, rate, rnd() % 4);
            for b in f.iter_mut().skip(4) { *b = rnd() as u8; }
            if trial % 11 == 0 && f.len() > 40 {
                f[36..40].copy_from_slice(b"Xing");
            }
            data.extend_from_slice(&f);
        }
        if trial % 5 == 0 {
            for _ in 0..rnd() % 200 { data.push(rnd() as u8); }
        }
        if let (Some(p), Ok(d)) = (probe(&data), decode(&data)) {
            fuzz_ok &= p.sample_rate == d.1 && p.channels == d.2
                && !d.0.is_empty();
        }
    }
    check!("round33: seeded fuzz format agreement", fuzz_ok);
    // Round 33 goal-shape pins: extreme gain (255/0),
    // linbits table 31, joint MS+intensity and short
    // blocks decode deterministically without panic
    // under overflow checks (saturating gain maths,
    // bounded DSP helpers); PCM is clipped i16.
    let extreme = [
        crafted(1, 3, 0, 700, 100, 255, 1, false, 0,
                false, 0xa5),
        crafted(1, 3, 0, 700, 100, 0, 1, false, 0,
                false, 0xa5),
        crafted(3, 0, 0, 1584, 100, 255, 1, true, 2,
                false, 0xa5),
    ]
    .concat();
    let d1 = decode(&extreme).unwrap().0;
    let d2 = decode(&extreme).unwrap().0;
    check!("round33: extreme gain deterministic",
        d1 == d2 && d1.len() == 3 * 2304 && nz(&d1) > 0);
    // Long-stream probe arithmetic: 500 CBR frames,
    // duration 500 * 26122 us, byte-weighted average
    // rounds back to the nominal 128 kbps.
    let long: Vec<u8> = (0..500).flat_map(|_| st()).collect();
    check!("round33: long stream probe",
        info_of(&long) == (44100, 2, 128, 13061));

    unsafe {
        println!("mp3 differential: {}/{} passed",
                 PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
