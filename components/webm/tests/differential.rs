// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// adapted strip (round 22): also drop #[unconfined],
// ', Drop)'/' + Drop'/' + Unconditional', and unwrap
// std Mutex lock() where the host stub uses it directly.
// expected results are hand-built EBML fixtures (element IDs
// and vint sizes worked from the Matroska layout the source
// documents) plus as-is error behaviour. No siblings: webm
// has no cross-file dependencies, so the strip recipe is
// just this component. Findings pinned: truncation errors
// by the first missing piece, keyframe_at_or_before assumes
// timestamp order, frame_bytes trusts pub FrameRef fields
// (crafted out-of-range ref yields empty, not an error).
// NOT run against Rattle.
//   { echo 'pub mod webm {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-webm \
//     && timeout 60 /tmp/diff-webm
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::webm;
use lib::webm::*;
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
fn el(id: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut v = id.to_vec();
    assert!(payload.len() < 127);
    v.push(0x80 | payload.len() as u8);
    v.extend(payload);
    v
}
fn uint_el(id: &[u8], val: u64) -> Vec<u8> {
    let b = val.to_be_bytes();
    let s = b.iter().position(|&x| x != 0).unwrap_or(7);
    el(id, &b[s..])
}
fn track(num: u64, typ: u64, codec: &str) -> Vec<u8> {
    let mut p = uint_el(&[0xD7], num);
    p.extend(uint_el(&[0x83], typ));
    p.extend(el(&[0x86], codec.as_bytes()));
    if typ == 1 {
        let mut v = uint_el(&[0xB0], 320);
        v.extend(uint_el(&[0xBA], 240));
        p.extend(el(&[0xE0], &v));
    }
    el(&[0xAE], &p)
}
fn block(track: u8, ts: i16, flags: u8, payload: &[u8]) -> Vec<u8> {
    let mut p = vec![0x80 | track];
    p.extend(ts.to_be_bytes());
    p.push(flags);
    p.extend(payload);
    el(&[0xA3], &p)
}
fn make(codec: &str, blocks: Vec<Vec<u8>>) -> Vec<u8> {
    let mut f = el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], b"webm"));
    let mut seg = el(&[0x16, 0x54, 0xAE, 0x6B], &track(1, 1, codec));
    let mut cl = uint_el(&[0xE7], 100);
    for b in blocks { cl.extend(b); }
    seg.extend(el(&[0x1F, 0x43, 0xB6, 0x75], &cl));
    f.extend(el(&[0x18, 0x53, 0x80, 0x67], &seg));
    f
}
fn el_big(id: &[u8], payload: &[u8]) -> Vec<u8> {
    // 2-byte vint size for payloads up to 16383
    let mut v = id.to_vec();
    assert!(payload.len() < 16384);
    v.push(0x40 | (payload.len() >> 8) as u8);
    v.push((payload.len() & 0xff) as u8);
    v.extend(payload);
    v
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("caps", MAX_WEBM_BYTES == 64 * 1024 * 1024
        && MAX_FRAMES == 200_000 && MAX_TRACKS == 16
        && MAX_CODEC_PRIVATE_BYTES == 1024 * 1024);
    let f = make("V_VP8", vec![block(1, 0, 0x80, b"frame0"),
                                block(1, 33, 0, b"frame1!")]);
    check!("is_webm magic", is_webm(&f) && !is_webm(&[0, 1, 2, 3])
        && !is_webm(&[]));
    let w = demux(&f).unwrap();
    check!("vp8 demux dims/duration/frames",
        w.width == 320 && w.height == 240 && w.duration_ms == 133
        && w.frames.len() == 2 && w.video_codec == "V_VP8"
        && w.audio_codec.is_none());
    check!("frame timestamps/keyframe/bytes",
        w.frames[0].timestamp_ms == 100 && w.frames[0].keyframe
        && w.frames[1].timestamp_ms == 133 && !w.frames[1].keyframe
        && w.frame_bytes(&f, &w.frames[0]) == b"frame0"
        && w.frame_bytes(&f, &w.frames[1]) == b"frame1!");
    check!("keyframe_at_or_before",
        w.keyframe_at_or_before(-5) == 0
        && w.keyframe_at_or_before(100) == 0
        && w.keyframe_at_or_before(10_000) == 0);
    // Xiph lacing: flags 0x82, 2 laces, first size 3.
    let mut p = vec![0x81, 0, 0, 0x82, 1, 3];
    p.extend(b"aabbcc");
    let f2 = make("V_VP8", vec![el(&[0xA3], &p)]);
    check!("xiph lacing splits frames", demux(&f2)
        .map(|w| w.frames.iter().map(|fr| fr.len).collect::<Vec<_>>())
        == Ok(vec![3, 3]));
    // Fixed lacing: flags 0x84, 2 laces over 6 bytes.
    let mut p = vec![0x81, 0, 0, 0x84, 1];
    p.extend(b"aabbcc");
    let f3 = make("V_VP8", vec![el(&[0xA3], &p)]);
    check!("fixed lacing splits frames", demux(&f3)
        .map(|w| w.frames.iter().map(|fr| fr.len).collect::<Vec<_>>())
        == Ok(vec![3, 3]));
    // Named errors, no partial demux.
    check!("empty/bad magic", demux(&[]).err() == Some("webm: not an EBML file")
        && demux(&[0, 1, 2, 3]).err() == Some("webm: not an EBML file"));
    check!("vp9 named", demux(&make("V_VP9", vec![block(1, 0, 0x80, b"x")]))
        .err() == Some("webm: VP9 video not supported (VP8 only)"));
    check!("av1 named", demux(&make("V_AV1", vec![block(1, 0, 0x80, b"x")]))
        .err() == Some("webm: AV1 video not supported (VP8 only)"));
    check!("h264 named",
        demux(&make("V_MPEG4/ISO/AVC", vec![block(1, 0, 0x80, b"x")])).err()
        == Some("webm: H.264 video not supported (royalty-free VP8 only)"));
    check!("no frames named", demux(&make("V_VP8", vec![])).err()
        == Some("webm: no video frames"));
    check!("FINDING truncation errors by first missing piece",
        demux(&f[..f.len() - 3]).err() == Some("webm: no Segment"));
    check!("FINDING frame_bytes trusts pub fields", {
        let mut w = demux(&f).unwrap();
        w.frames[0].start = usize::MAX - 1;
        w.frames[0].len = 10;
        w.frame_bytes(&f, &w.frames[0]).is_empty()
    });
    // ---- round 20 boundaries (limit-1/limit/limit+1) ----
    check!("r20 is_webm len 3/4/5", !is_webm(&[0x1A, 0x45, 0xDF])
        && is_webm(&[0x1A, 0x45, 0xDF, 0xA3])
        && is_webm(&[0x1A, 0x45, 0xDF, 0xA3, 0]));
    // frame_bytes exact-end / one-past / overflow (was panic
    // with overflow checks, wrap in release)
    let w = demux(&f).unwrap();
    let mk = |start: usize, len: usize| FrameRef {
        track: 1, timestamp_ms: 0, keyframe: true, invisible: false,
        start, len, discard_padding_ns: 0,
    };
    check!("r20 frame_bytes end boundaries",
        w.frame_bytes(&f, &mk(f.len() - 1, 1)).len() == 1
        && w.frame_bytes(&f, &mk(f.len(), 0)).is_empty()
        && w.frame_bytes(&f, &mk(f.len(), 1)).is_empty()
        && w.frame_bytes(&f, &mk(usize::MAX - 1, 1)).is_empty()
        && w.frame_bytes(&f, &mk(usize::MAX - 1, 10)).is_empty()
        && w.frame_bytes(&f, &mk(usize::MAX, usize::MAX)).is_empty());
    // keyframe empty / single
    let mut w0 = demux(&f).unwrap();
    w0.frames.clear();
    check!("r20 keyframe empty", w0.keyframe_at_or_before(i64::MAX) == 0);
    // huge cluster timestamp saturates instead of overflowing
    // (was panic: i64::MAX + 32767, then * scale)
    let mut seg = el(&[0x16, 0x54, 0xAE, 0x6B], &track(1, 1, "V_VP8"));
    let mut cl = uint_el(&[0xE7], i64::MAX as u64);
    cl.extend(block(1, 32767, 0x80, b"x"));
    seg.extend(el(&[0x1F, 0x43, 0xB6, 0x75], &cl));
    let mut fh = el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], b"webm"));
    fh.extend(el(&[0x18, 0x53, 0x80, 0x67], &seg));
    check!("r20 huge cluster_ts saturates",
        demux(&fh).map(|w| w.frames[0].timestamp_ms)
            == Ok(i64::MAX / 1_000_000));
    // EBML lacing with huge first size + deltas: no panic,
    // block dropped (no frames -> named error)
    // flags 0x86 = keyframe + EBML lacing, 3 laces,
    // first = width-8 vint near 2^56, delta = width-8 max
    let mut p = vec![0x81, 0, 0, 0x86, 2];
    p.extend([0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE]);
    p.extend([0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    p.extend(b"payload");
    let mut seg = el(&[0x16, 0x54, 0xAE, 0x6B], &track(1, 1, "V_VP8"));
    let mut cl = uint_el(&[0xE7], 0);
    cl.extend(el(&[0xA3], &p));
    seg.extend(el(&[0x1F, 0x43, 0xB6, 0x75], &cl));
    let mut fl = el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], b"webm"));
    fl.extend(el(&[0x18, 0x53, 0x80, 0x67], &seg));
    check!("r20 ebml lace huge sizes no panic",
        demux(&fl).err() == Some("webm: no video frames"));
    // many laces with near-max sizes: saturating sum, no panic
    let mut p = vec![0x81, 0, 0, 0x86, 255];
    p.extend([0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE]);
    for _ in 0..254 {
        // signed vint width 8, value = bias (delta 0):
        // raw 2^55 -> bytes 01 80 00 00 00 00 00 00
        p.extend([0x01, 0x80, 0, 0, 0, 0, 0, 0]);
    }
    p.extend(b"x");
    let mut seg = el(&[0x16, 0x54, 0xAE, 0x6B], &track(1, 1, "V_VP8"));
    let mut cl = uint_el(&[0xE7], 0);
    cl.extend(el_big(&[0xA3], &p));
    seg.extend(el_big(&[0x1F, 0x43, 0xB6, 0x75], &cl));
    let mut fl2 = el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], b"webm"));
    fl2.extend(el_big(&[0x18, 0x53, 0x80, 0x67], &seg));
    check!("r20 ebml lace sum saturates no panic",
        demux(&fl2).err() == Some("webm: no video frames"));
    // pixel width clamp at u32::MAX (was wrap to small)
    let mut tp = uint_el(&[0xD7], 1);
    tp.extend(uint_el(&[0x83], 1));
    tp.extend(el(&[0x86], b"V_VP8"));
    let mut vid = uint_el(&[0xB0], u32::MAX as u64 + 1);
    vid.extend(uint_el(&[0xBA], u32::MAX as u64));
    tp.extend(el(&[0xE0], &vid));
    let mut seg = el(&[0x16, 0x54, 0xAE, 0x6B], &el(&[0xAE], &tp));
    let mut cl = uint_el(&[0xE7], 0);
    cl.extend(block(1, 0, 0x80, b"x"));
    seg.extend(el(&[0x1F, 0x43, 0xB6, 0x75], &cl));
    let mut fw = el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], b"webm"));
    fw.extend(el(&[0x18, 0x53, 0x80, 0x67], &seg));
    check!("r20 width clamp u32 max",
        demux(&fw).map(|w| (w.width, w.height)) == Ok((u32::MAX, u32::MAX)));
    
    // r22 seeded/boundary: seeded truncations never
    // panic; keyframe ms at i64 boundaries/midpoints
    // and seeded in-range values.
    {
        let mut seed = 0x85EBCA6Bu32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        let mut seg = el(&[0x16, 0x54, 0xAE, 0x6B], &track(1, 1, "V_VP8"));
        let mut cl = uint_el(&[0xE7], 0);
        cl.extend(block(1, 0, 0x80, b"frame"));
        seg.extend(el(&[0x1F, 0x43, 0xB6, 0x75], &cl));
        let mut full = el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], b"webm"));
        full.extend(el(&[0x18, 0x53, 0x80, 0x67], &seg));
        check!("r22 seeded fixture demuxes", demux(&full).is_ok());
        for _ in 0..3 {
            let cut = (rnd() as usize) % (full.len() + 1);
            let _ = demux(&full[..cut]);
            check!("r22 seeded truncation no panic", true);
        }
        for cut in [0usize, 1, 3, 4, 5] {
            check!("r22 truncation below magic", demux(&full[..cut]).is_err() == (cut < full.len()));
        }
        let w = demux(&full).unwrap();
        for ms in [i64::MIN, -1, 0, 1, i64::MAX / 2, i64::MAX] {
            check!("r22 keyframe ms boundary", w.keyframe_at_or_before(ms) < w.frames.len().max(1));
        }
        for _ in 0..3 {
            let ms = (rnd() % 2000) as i64 - 1000;
            check!("r22 seeded keyframe ms", w.keyframe_at_or_before(ms) == 0);
        }
    }


    // r23 boundary: sampling-freq cast staging and
    // duration cast staging at their bounds, plus
    // seeded in-range rates.
    {
        let mut seed = 0x27D4EB2Fu32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        let audio_file = |sr: f64| -> Vec<u8> {
            let mut tp = uint_el(&[0xD7], 2);
            tp.extend(uint_el(&[0x83], 2));
            tp.extend(el(&[0x86], b"A_OPUS"));
            let aud = el(&[0xB5], &sr.to_be_bytes());
            tp.extend(el(&[0xE1], &aud));
            let mut tracks = track(1, 1, "V_VP8");
            tracks.extend(el(&[0xAE], &tp));
            let mut seg = el(&[0x16, 0x54, 0xAE, 0x6B], &tracks);
            let mut cl = uint_el(&[0xE7], 0);
            cl.extend(block(1, 0, 0x80, b"x"));
            seg.extend(el(&[0x1F, 0x43, 0xB6, 0x75], &cl));
            let mut f = el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], b"webm"));
            f.extend(el(&[0x18, 0x53, 0x80, 0x67], &seg));
            f
        };
        for (sr, want) in [(48000.9f64, 48000u32), (0.0, 0), (-1.0, 0),
                           (f64::NAN, 0), (f64::INFINITY, u32::MAX),
                           (4294967295.5, u32::MAX), (4294967296.0, u32::MAX)] {
            check!("r23 sample_rate cast boundary",
                demux(&audio_file(sr)).map(|w| w.audio_track.map(|t| t.sample_rate))
                    == Ok(Some(want)));
        }
        for _ in 0..3 {
            let sr = 8000.0 + (rnd() % 40000) as f64;
            check!("r23 seeded sample_rate",
                demux(&audio_file(sr)).map(|w| w.audio_track.map(|t| t.sample_rate))
                    == Ok(Some(sr as u32)));
        }
        let dur_file = |units: f64| -> Vec<u8> {
            let mut info = uint_el(&[0x2A, 0xD7, 0xB1], 1_000_000);
            info.extend(el(&[0x44, 0x89], &units.to_be_bytes()));
            let mut seg = el(&[0x15, 0x49, 0xA9, 0x66], &info);
            seg.extend(el(&[0x16, 0x54, 0xAE, 0x6B], &track(1, 1, "V_VP8")));
            let mut cl = uint_el(&[0xE7], 0);
            cl.extend(block(1, 0, 0x80, b"x"));
            seg.extend(el(&[0x1F, 0x43, 0xB6, 0x75], &cl));
            let mut f = el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], b"webm"));
            f.extend(el(&[0x18, 0x53, 0x80, 0x67], &seg));
            f
        };
        for (units, want) in [(2500.0f64, 2500u64), (1.0e30, u64::MAX),
                              (f64::INFINITY, u64::MAX)] {
            check!("r23 duration cast boundary",
                demux(&dur_file(units)).map(|w| w.duration_ms) == Ok(want));
        }
        // FINDING: EBML lacing with n_laces == 1
        // still reads a first lace size and appends
        // a final lace, yielding 2 frames.
        let mut p = vec![0x81, 0, 0, 0x86, 0, 0x83];
        p.extend(b"aabbcc");
        check!("r23 FINDING ebml n_laces=1 yields 2 laces",
            demux(&make("V_VP8", vec![el(&[0xA3], &p)]))
                .map(|w| w.frames.iter().map(|fr| fr.len).collect::<Vec<_>>())
                == Ok(vec![3, 3]));
        for _ in 0..3 {
            let units = (rnd() % 100000) as f64;
            check!("r23 seeded duration",
                demux(&dur_file(units)).map(|w| w.duration_ms) == Ok(units as u64));
        }
    }

    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
