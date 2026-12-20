// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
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
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
