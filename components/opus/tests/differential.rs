// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are RFC 6716 section 3 / Table 2 and
// RFC 7845 section 5.1 worked by hand (TOC layout, frame-size
// encoding, packing codes, 120 ms cap). Findings pinned: a
// code 3 frame count of 49..=63 panics instead of erroring,
// OpusHead trailing bytes / duplicate mappings / stream
// counts above the channel count are accepted, zero-length
// frames parse, decode_packet always errors. NOT run
// against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus \
//     && timeout 60 /tmp/diff-opus
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;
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
fn head(version: u8, channels: u8, family: u8, extra: &[u8]) -> Vec<u8> {
    let mut h = b"OpusHead".to_vec();
    h.extend([version, channels, 0x38, 0x01]); // pre-skip 312
    h.extend(48000u32.to_le_bytes());
    h.extend((-256i16).to_le_bytes()); // -1 dB
    h.push(family);
    h.extend_from_slice(extra);
    h
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("constants", MAX_FRAME_BYTES == 1275 && MAX_PACKET_SAMPLES_48K == 5760
        && MAX_FRAMES_PER_PACKET == 48);
    check!("bandwidth hz", Bandwidth::Narrow.audio_hz() == 4000
        && Bandwidth::Medium.audio_hz() == 6000 && Bandwidth::Wide.audio_hz() == 8000
        && Bandwidth::SuperWide.audio_hz() == 12000 && Bandwidth::Full.audio_hz() == 20000);
    // Table 2 spot rows across all mode/bandwidth groups.
    check!("config_info table", [
        (0, Mode::SilkOnly, Bandwidth::Narrow, 480), (3, Mode::SilkOnly, Bandwidth::Narrow, 2880),
        (5, Mode::SilkOnly, Bandwidth::Medium, 960), (10, Mode::SilkOnly, Bandwidth::Wide, 1920),
        (12, Mode::Hybrid, Bandwidth::SuperWide, 480), (15, Mode::Hybrid, Bandwidth::Full, 960),
        (16, Mode::CeltOnly, Bandwidth::Narrow, 120), (22, Mode::CeltOnly, Bandwidth::Wide, 480),
        (27, Mode::CeltOnly, Bandwidth::SuperWide, 960), (31, Mode::CeltOnly, Bandwidth::Full, 960),
    ].iter().all(|&(c, m, b, s)| config_info(c) == (m, b, s)));
    check!("config_info(32) clamps, no panic (round 16 fix)",
        config_info(32) == (Mode::CeltOnly, Bandwidth::Full, 960));
    check!("read_frame_size", read_frame_size(&[0], 0) == Ok((0, 1))
        && read_frame_size(&[250], 0) == Ok((250, 1))
        && read_frame_size(&[251, 0], 0) == Ok((251, 2))
        && read_frame_size(&[255, 255], 0) == Ok((1275, 2))
        && read_frame_size(&[], 0).is_err() && read_frame_size(&[251], 0).is_err());
    check!("empty packet errors", parse_packet(&[]).err() == Some("opus: empty packet"));
    check!("code0 single frame + stereo flag", {
        let p = [0xfcu8, 1, 2, 3, 4]; // config 31, stereo, code 0
        let i = parse_packet(&p).unwrap();
        i.config == 31 && i.mode == Mode::CeltOnly && i.stereo && i.code == 0
            && i.frame_count == 1 && i.frames[0] == (1, 4)
            && i.frame_bytes(&p, 0) == [1, 2, 3, 4] && i.frame_bytes(&p, 1).is_empty()
            && i.total_samples() == 960
    });
    check!("code0 TOC-only DTX zero frame", {
        let i = parse_packet(&[0x80]).unwrap();
        i.frame_count == 1 && i.frames[0] == (1, 0)
    });
    check!("code0 over 1275 errors", {
        let mut p = vec![0x80u8];
        p.extend([0u8; 1276]);
        parse_packet(&p).err() == Some("opus: frame over 1275 bytes")
    });
    check!("code1 equal frames", {
        let i = parse_packet(&[0x81, 1, 2, 3, 4]).unwrap();
        i.frame_count == 2 && i.frames[0] == (1, 2) && i.frames[1] == (3, 2)
    });
    check!("code1 odd length errors, empty body two zero frames",
        parse_packet(&[0x81, 1, 2, 3]).err() == Some("opus: code 1 packet has odd length")
        && parse_packet(&[0x81]).unwrap().frames[1] == (1, 0));
    check!("code2 signalled first frame", {
        let i = parse_packet(&[0x82, 2, 9, 9, 8, 8, 8]).unwrap();
        i.frames[0] == (2, 2) && i.frames[1] == (4, 3)
    });
    check!("code2 two-byte size 1275", {
        let mut p = vec![0x82u8, 255, 255];
        p.extend([0u8; 1275]);
        p.extend([1u8; 10]);
        let i = parse_packet(&p).unwrap();
        i.frames[0] == (3, 1275) && i.frames[1] == (1278, 10)
    });
    check!("code2 overrun/truncated errors",
        parse_packet(&[0x82, 251, 1, 9]).err() == Some("opus: code 2 first frame overruns packet")
        && parse_packet(&[0x82]).err() == Some("opus: truncated frame size"));
    check!("code3 CBR", {
        let i = parse_packet(&[0x83, 3, 1, 2, 3, 4, 5, 6]).unwrap();
        i.frame_count == 3 && i.frames[0] == (2, 2) && i.frames[2] == (6, 2)
    });
    check!("code3 CBR indivisible errors",
        parse_packet(&[0x83, 3, 1, 2, 3, 4]).err()
            == Some("opus: code 3 CBR payload does not divide by frame count"));
    check!("code3 VBR", {
        let i = parse_packet(&[0x83, 0x82, 2, 9, 9, 8, 8, 8]).unwrap();
        i.frame_count == 2 && i.frames[0] == (3, 2) && i.frames[1] == (5, 3)
    });
    check!("code3 padding", {
        let i = parse_packet(&[0x83, 0x41, 3, 9, 9, 9, 0, 0, 0]).unwrap();
        i.frame_count == 1 && i.frames[0] == (3, 3)
    });
    check!("code3 padding 255-continuation", {
        // padding length bytes 255,1 => 254+1 = 255 padding bytes.
        let mut p = vec![0x83u8, 0x41, 255, 1, 7, 7];
        p.extend([0u8; 255]);
        let i = parse_packet(&p).unwrap();
        i.frames[0] == (4, 2)
    });
    check!("code3 malformed headers error", parse_packet(&[0x83]).err()
            == Some("opus: truncated code 3 header")
        && parse_packet(&[0x83, 0]).err() == Some("opus: code 3 frame count is zero")
        && parse_packet(&[0x83, 0x41]).err() == Some("opus: truncated padding length")
        && parse_packet(&[0x83, 0x41, 10, 1]).err() == Some("opus: padding overruns packet"));
    check!("duration cap: 48x2.5ms ok, 3x60ms errors", {
        let mut p = vec![(16 << 3) | 3, 48u8];
        p.extend([0u8; 48]);
        parse_packet(&p).unwrap().total_samples() == 5760
            && parse_packet(&[(3 << 3) | 3, 3, 1, 2, 3]).err()
                == Some("opus: packet duration over 120 ms")
            && parse_packet(&[(3 << 3) | 1, 1, 2]).unwrap().total_samples() == 5760
    });
    check!("code3 count 49..=63 CBR errors, no panic (round 16 fix)", {
        let mut p = vec![(16 << 3) | 3, 49u8];
        p.extend([0u8; 49]);
        let mut q = vec![(16 << 3) | 3, 63u8];
        q.extend([0u8; 63]);
        parse_packet(&p).err() == Some("opus: code 3 frame count over 48")
            && parse_packet(&q).err() == Some("opus: code 3 frame count over 48")
    });
    check!("code3 count 63 VBR errors, no panic (round 16 fix)", {
        let mut p = vec![(16 << 3) | 3, 0x80 | 63u8];
        p.extend([0u8; 100]);
        parse_packet(&p).err() == Some("opus: code 3 frame count over 48")
    });
    check!("OpusHead family 0 stereo", {
        let h = parse_opus_head(&head(1, 2, 0, &[])).unwrap();
        h.version == 1 && h.channels == 2 && h.pre_skip == 312
            && h.input_sample_rate == 48000 && h.output_gain_q8 == -256
            && h.output_gain_db() == -1.0 && h.stream_count == 1 && h.coupled_count == 1
            && h.channel_mapping[0] == 0 && h.channel_mapping[1] == 1
    });
    check!("OpusHead family 1", {
        let h = parse_opus_head(&head(1, 3, 1, &[2, 1, 0, 1, 2])).unwrap();
        h.stream_count == 2 && h.coupled_count == 1
            && h.channel_mapping[..3] == [0, 1, 2]
    });
    check!("OpusHead rejections", parse_opus_head(b"OpusHead").is_err()
        && parse_opus_head(&head(0, 2, 0, &[])).err() == Some("opus: unsupported OpusHead version")
        && parse_opus_head(&head(16, 2, 0, &[])).is_err()
        && parse_opus_head(&head(1, 0, 0, &[])).is_err()
        && parse_opus_head(&head(1, 3, 0, &[])).err()
            == Some("opus: mapping family 0 is mono/stereo only")
        && parse_opus_head(&head(1, 2, 2, &[])).err()
            == Some("opus: unsupported channel mapping family")
        && parse_opus_head(&head(1, 3, 1, &[1, 0, 0])).err()
            == Some("opus: truncated OpusHead channel mapping")
        && parse_opus_head(&head(1, 2, 1, &[0, 0, 0, 1])).err()
            == Some("opus: bad OpusHead stream counts")
        && parse_opus_head(&head(1, 2, 1, &[1, 0, 0, 5])).err()
            == Some("opus: OpusHead mapping names a missing stream"));
    check!("FINDING OpusHead lenient: minor version, trailing, duplicates, excess streams",
        parse_opus_head(&head(15, 2, 0, &[9, 9, 9])).is_ok()
        && parse_opus_head(&head(1, 3, 1, &[5, 1, 0, 255, 0])).is_ok());
    check!("inventory totals, errors not counted", {
        let mut inv = OpusInventory::new();
        inv.feed(&[0xf8, 1, 2]).unwrap();          // CELT 20ms mono (config 31)
        inv.feed(&[0xfc, 1]).unwrap();              // CELT 20ms stereo (config31+stereo, code0)
        inv.feed(&[0x00, 1, 2, 3]).unwrap();        // SILK 10ms
        let bad = inv.feed(&[]);
        inv.packets == 3 && inv.frames == 3 && inv.celt_packets == 2
            && inv.silk_packets == 1 && inv.hybrid_packets == 0
            && inv.stereo_packets == 1 && inv.max_frame_bytes == 3
            && inv.total_samples_48k == 960 + 960 + 480 && inv.duration_ms() == 50
            && bad.is_err() && inv.packets == 3
    });
    check!("FINDING decode_packet always errors", decode_packet(&[0x80, 1]).err()
            == Some("opus: PCM decode is stateful, use OpusPcmDecoder (CELT, SILK and hybrid)")
        && decode_packet(&[]).err() == Some("opus: empty packet"));
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
