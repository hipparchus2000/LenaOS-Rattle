// Differential vectors for src/lib.rt. Round 36
// (r36l 1 error): take_audio 6 goals shaped --
// saturating dropped/adv/avail subtractions and
// base+c index, fmul_or_zero gain/sample products
// (exact except NaN -> 0, silence preserved);
// gain/volume extremes + seeded clamp-oracle +
// drop/sink boundaries (68 checks). Round 36
// (r36k 2 errors): ms_to_sample u64 result clamped
// to i64::MAX, ensures result <= i64::MAX (was
// `0 ≤ result` on i64, ℕ literal vs ℤ); boundary
// (T=i64::MAX/48, T±1, MAX-1, seek MAX) + seeded
// positions exact vs the old i64 saturating_mul
// oracle via dropped_frames (65 checks then). Round 36
// (r36i 12 errors): crafted-scale timeline overflow,
// infinite controls click, huge seek ratio, poll
// tick extremes, vorbis rate boundaries (63 checks then;
// new checks failed 3/5 pre-fix, 60/63). Round 33 prep
// (21 Dec 2026), UNVERIFIED as Rattle; hand-built
// WebM/EBML fixtures with the vp8 suite's 64x48
// key+inter frames, synthetic Opus packets and a
// minimal Vorbis CodecPrivate. Findings pinned:
// track-header dims, future/inter first frame,
// invisible timing, file-order display, zero-duration
// never ends, one-shot Opus pre-skip/gain/channels,
// empty-track Some(Ok), corrupt-framing resume,
// Vorbis warmup/no-flush/bad-private, NaN box/volume,
// clock regression. Round 33 fixes pinned: far/late
// gap pads only to target, huge Duration saturates,
// sink extremes hold, Vorbis rate extremes refused,
// Seek fraction finite (Jeff boundary + seeded
// random + type extremes).
// Strip (ensures/requires/total/unconfined/Drop/
// targets out; sibling paths rewritten to crate::;
// CELT/image/vp8 shims are alias modules over the
// merged siblings, whose submodules are re-exported
// at the crate root below): build tests/lib.rs with
// the strip script in the round-33 report (modules
// imdct-fft opus opus-range opus-celt-merged
// opus-silk opus-silk-synth opus-hybrid vorbis
// image-merged webm video, then alias modules
// opus_celt_{alloc,rate,pvq,energy,synth}, image,
// vp8), then:
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-video \
//     && timeout 120 /tmp/diff-video
// No overflow-checks: vp8 sibling loop filter
// overflows on the fixture key frame (pre-existing).
// Delete tests/lib.rs afterwards (generated).
#[path = "lib.rs"]
mod lib;
pub use lib::opus_celt_merged::{alloc, energy, pvq, rate, synth};
pub use lib::{imdct_fft, opus, opus_range, opus_celt_alloc,
    opus_celt_rate, opus_celt_pvq, opus_celt_energy,
    opus_celt_synth, opus_silk, opus_silk_synth, opus_hybrid,
    vorbis, image, image_merged, opus_celt_merged, vp8, webm,
    video};
use lib::video::*;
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

// Hand-built EBML/WebM builder + Opus/Vorbis fixtures.
fn el(id: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut v = id.to_vec();
    let n = payload.len();
    if n < 127 { v.push(0x80 | n as u8); }
    else if n < 16383 { v.extend((0x4000 | n as u16).to_be_bytes()); }
    else { v.extend((0x200000 | n as u32).to_be_bytes()[1..].iter()); }
    v.extend(payload); v
}
fn uint_el(id: &[u8], val: u64) -> Vec<u8> {
    let b = val.to_be_bytes();
    let s = b.iter().position(|&x| x != 0).unwrap_or(7);
    el(id, &b[s..])
}
fn track(num: u64, typ: u64, codec: &str, priv_: Option<&[u8]>, w: u64, h: u64) -> Vec<u8> {
    let mut p = uint_el(&[0xD7], num);
    p.extend(uint_el(&[0x83], typ));
    p.extend(el(&[0x86], codec.as_bytes()));
    if let Some(pr) = priv_ { p.extend(el(&[0x63, 0xA2], pr)); }
    if typ == 1 {
        let mut v = uint_el(&[0xB0], w); v.extend(uint_el(&[0xBA], h));
        p.extend(el(&[0xE0], &v));
    }
    el(&[0xAE], &p)
}
fn block(track: u8, ts: i16, flags: u8, payload: &[u8]) -> Vec<u8> {
    let mut p = vec![0x80 | track];
    p.extend(ts.to_be_bytes()); p.push(flags); p.extend(payload);
    el(&[0xA3], &p)
}
fn make(duration_ms: Option<f64>, tracks: Vec<Vec<u8>>, cluster_ts: u64, blocks: Vec<Vec<u8>>) -> Vec<u8> {
    let mut f = el(&[0x1A,0x45,0xDF,0xA3], &el(&[0x42,0x82], b"webm"));
    let mut seg = Vec::new();
    if let Some(d) = duration_ms {
        seg.extend(el(&[0x15,0x49,0xA9,0x66], &el(&[0x44,0x89], &d.to_be_bytes())));
    }
    let mut tr = Vec::new(); for t in tracks { tr.extend(t); }
    seg.extend(el(&[0x16,0x54,0xAE,0x6B], &tr));
    let mut cl = uint_el(&[0xE7], cluster_ts);
    for b in blocks { cl.extend(b); }
    seg.extend(el(&[0x1F,0x43,0xB6,0x75], &cl));
    f.extend(el(&[0x18,0x53,0x80,0x67], &seg)); f
}

fn make_scaled(scale: u64, duration_ms: f64, tracks: Vec<Vec<u8>>,
               blocks: Vec<Vec<u8>>) -> Vec<u8> {
    let mut f = el(&[0x1A,0x45,0xDF,0xA3], &el(&[0x42,0x82], b"webm"));
    let mut seg = Vec::new();
    let mut info = uint_el(&[0x2A,0xD7,0xB1], scale);
    info.extend(el(&[0x44,0x89], &duration_ms.to_be_bytes()));
    seg.extend(el(&[0x15,0x49,0xA9,0x66], &info));
    let mut tr = Vec::new(); for t in tracks { tr.extend(t); }
    seg.extend(el(&[0x16,0x54,0xAE,0x6B], &tr));
    let mut cl = uint_el(&[0xE7], 0);
    for b in blocks { cl.extend(b); }
    seg.extend(el(&[0x1F,0x43,0xB6,0x75], &cl));
    f.extend(el(&[0x18,0x53,0x80,0x67], &seg)); f
}
fn vtrack(w: u64, h: u64) -> Vec<u8> { track(1, 1, "V_VP8", None, w, h) }
fn opus_head(channels: u8, pre_skip: u16, gain_q8: i16) -> Vec<u8> {
    let mut v = b"OpusHead".to_vec();
    v.push(1); v.push(channels);
    v.extend(pre_skip.to_le_bytes());
    v.extend(48000u32.to_le_bytes());
    v.extend(gain_q8.to_le_bytes());
    v.push(0); v
}
fn pkt(cfg: u8, stereo: bool, fill: u8, len: usize) -> Vec<u8> {
    let mut v = vec![(cfg << 3) | if stereo { 4 } else { 0 }];
    v.extend(vec![fill; len]); v
}
struct BW { bytes: Vec<u8>, pos: usize }
impl BW {
    fn new() -> Self { BW { bytes: Vec::new(), pos: 0 } }
    fn w(&mut self, val: u32, bits: u32) {
        for i in 0..bits {
            let p = self.pos + i as usize;
            if p / 8 >= self.bytes.len() { self.bytes.push(0); }
            if (val >> i) & 1 == 1 { self.bytes[p / 8] |= 1 << (p % 8); }
        }
        self.pos += bits as usize;
    }
    fn bytes(mut self) -> Vec<u8> { if self.bytes.is_empty() { self.bytes.push(0); } self.bytes }
}
fn vorbis_private(rate: u32) -> Vec<u8> {
    let mut id = vec![1u8]; id.extend(b"vorbis");
    id.extend(0u32.to_le_bytes()); id.push(1);
    id.extend(rate.to_le_bytes());
    id.extend(128000i32.to_le_bytes()); id.extend(96000i32.to_le_bytes());
    id.extend((-1i32).to_le_bytes()); id.push((6 << 4) | 6); id.push(1);
    let mut cm = vec![3u8]; cm.extend(b"vorbis");
    cm.extend(4u32.to_le_bytes()); cm.extend(b"test");
    cm.extend(0u32.to_le_bytes()); cm.push(1);
    let mut bw = BW::new();
    bw.w(5, 8); for b in b"vorbis" { bw.w(*b as u32, 8); }
    bw.w(0, 8); bw.w(0x56_43_42, 24); bw.w(1, 16); bw.w(1, 24);
    bw.w(0, 1); bw.w(0, 1); bw.w(0, 5); bw.w(2, 4);
    bw.w((788 << 21) | 1, 32); bw.w(788 << 21, 32);
    bw.w(0, 4); bw.w(0, 1); bw.w(0, 1);
    bw.w(0, 6); bw.w(0, 16);
    bw.w(0, 6); bw.w(1, 16); bw.w(0, 5); bw.w(0, 2); bw.w(5, 4);
    bw.w(0, 6); bw.w(1, 16); bw.w(0, 24); bw.w(32, 24); bw.w(31, 24);
    bw.w(0, 6); bw.w(0, 8); bw.w(1, 3); bw.w(0, 1); bw.w(0, 8);
    bw.w(0, 6); bw.w(0, 16); bw.w(0, 1); bw.w(0, 1); bw.w(0, 2);
    bw.w(0, 8); bw.w(0, 8); bw.w(0, 8);
    bw.w(0, 6); bw.w(0, 1); bw.w(0, 16); bw.w(0, 16); bw.w(0, 8);
    bw.w(1, 1);
    let setup = bw.bytes();
    let mut v = vec![2u8];
    for part in [&id, &cm] {
        let mut n = part.len();
        while n >= 255 { v.push(255); n -= 255; }
        v.push(n as u8);
    }
    v.extend(&id); v.extend(&cm); v.extend(&setup); v
}
fn vorbis_packet() -> Vec<u8> { vec![0u8] }

// VP8 key+inter frames copied from components/vp8 tests
// (ffmpeg/libvpx 64x48 testsrc2 stream, IVF stripped).
const FRAME0: &[u8] = &[
    0x50,0x25,0x00,0x9d,0x01,0x2a,0x40,0x00,0x30,0x00,0x00,0x47,0x08,0x85,0x85,0x88,
    0x85,0x84,0x88,0x02,0x02,0x02,0x75,0xba,0x24,0xca,0x7e,0x03,0xf8,0x75,0xfb,0x2f,
    0xfe,0x6b,0xe4,0x26,0x84,0xfc,0x7b,0xee,0x87,0xec,0x97,0xf6,0xbc,0xb0,0x9e,0x09,
    0xfe,0x75,0xfc,0x53,0xf5,0xd3,0xfa,0xd7,0xb8,0x1f,0xe9,0x3f,0x89,0xbd,0x80,0x3f,
    0xdf,0x3f,0x94,0xff,0x80,0xfc,0x4f,0xe0,0x03,0xfc,0x4b,0xf8,0xd7,0xf2,0xcf,0xe5,
    0x7e,0xea,0x7f,0xc0,0x7f,0x9f,0x7f,0x92,0xec,0x01,0xfe,0x53,0xfc,0x7b,0xd5,0x47,
    0xf8,0xa7,0x58,0x0f,0xf2,0xff,0xe8,0xde,0x83,0x1f,0xd7,0xff,0xba,0x7d,0xff,0xfe,
    0x02,0xfe,0xa7,0xff,0x84,0xff,0x57,0xf0,0x03,0xfc,0xdf,0xf9,0x37,0xde,0x97,0xef,
    0xff,0x28,0x0f,0x70,0x7f,0x4a,0xff,0x80,0xfe,0x19,0xf7,0xc5,0xfd,0x8b,0xa1,0x07,
    0xae,0x3e,0xa5,0xee,0x02,0xfe,0x4b,0xf8,0x57,0xe1,0x21,0xe6,0x1f,0x86,0x3f,0x93,
    0x9e,0xfb,0xff,0x2f,0xfc,0x39,0xfc,0x80,0xe3,0x03,0xfc,0x3b,0xf2,0x13,0xf2,0xd7,
    0x2e,0x1f,0x74,0x07,0xf0,0x07,0xdc,0x07,0xfa,0x87,0xe5,0x1f,0xaa,0x07,0xf5,0x5e,
    0x40,0x6f,0xe0,0x3f,0xd5,0x7f,0x93,0xfe,0xca,0x7b,0x2b,0x7e,0xe5,0xfc,0xf7,0xf9,
    0xb7,0xf9,0xdf,0xea,0x3e,0xd8,0xbe,0x01,0xfe,0xe1,0xf9,0x57,0xf4,0x09,0xfc,0x87,
    0xf8,0xdf,0xf4,0x6f,0xe7,0x1f,0xda,0xbf,0xca,0xff,0x46,0xff,0xff,0xff,0x47,0xec,
    0xaf,0xa9,0x63,0xf4,0x7f,0xda,0xfd,0xd8,0x85,0x5f,0x4a,0x81,0xa5,0xfa,0x58,0xe7,
    0x43,0x26,0x29,0xee,0x88,0x30,0x35,0xcf,0x8a,0xa5,0xbe,0x9e,0x5f,0x24,0x47,0xda,
    0x1a,0xc8,0x7a,0x6f,0xfe,0x78,0xf5,0x91,0x30,0xb7,0xa0,0x23,0x26,0xe7,0xe4,0x24,
    0x8a,0x8e,0xbf,0x44,0xfc,0x89,0x0f,0x73,0x0c,0xb1,0x42,0x80,0x1b,0x7b,0x56,0xa1,
    0xd2,0x03,0x78,0x00,0xfe,0xcb,0x75,0xb1,0xc3,0xf7,0x71,0xa7,0xd3,0xcc,0x52,0xf7,
    0xaa,0x4c,0xed,0x2e,0xe8,0x2d,0x3c,0x77,0x67,0x1b,0xbd,0x34,0x0c,0xf0,0x86,0xc1,
    0xcf,0xeb,0xc3,0xe4,0x3b,0x39,0x5a,0x05,0x60,0x1c,0x65,0xe7,0x28,0x31,0xcb,0xeb,
    0x83,0x73,0x3f,0xf0,0x74,0x0a,0x9e,0xb3,0xb1,0xc6,0xed,0x75,0x7d,0x1e,0xe3,0xaa,
    0xaf,0x8f,0x6c,0xae,0x66,0x73,0x0c,0x74,0x58,0x42,0xf9,0xbe,0x39,0xf5,0x5d,0x3f,
    0xfd,0x54,0x13,0x47,0x1d,0xb4,0xac,0xe6,0x88,0x6a,0x65,0x97,0x1c,0xec,0x8b,0xe1,
    0x3f,0x30,0x07,0x57,0xf3,0x59,0x1e,0x57,0xcf,0xa7,0x2c,0xa9,0x31,0x5f,0x9a,0x6c,
    0x53,0x75,0x29,0x3b,0xa1,0x5a,0x97,0x1c,0xf5,0xd9,0xb2,0xe5,0x01,0x2a,0x83,0x29,
    0xd6,0xd6,0x65,0x0d,0x92,0x7f,0xff,0xf4,0xbf,0xb4,0x20,0xd9,0x48,0x64,0xe9,0x1b,
    0x08,0x13,0x2e,0x4f,0xd8,0x2a,0x68,0x4c,0xde,0x5b,0x81,0xee,0xf6,0xd2,0xb6,0x29,
    0xfa,0x46,0xbf,0xfe,0x7f,0x3d,0xaa,0x3a,0xee,0xfc,0xd1,0x20,0xcd,0xf9,0x8e,0x50,
    0x11,0x5c,0xd7,0x90,0x83,0x1f,0xfd,0x93,0xb8,0x42,0x74,0xd9,0x51,0x56,0x7f,0xbc,
    0xba,0x7e,0x41,0xd1,0x49,0x3c,0xf6,0x2f,0x65,0xb0,0x66,0xba,0x84,0x5f,0x75,0xd9,
    0x62,0xdf,0xf3,0x41,0x5f,0x91,0xbc,0x15,0xaf,0x2e,0x7d,0x5b,0x2b,0x73,0xfe,0x6b,
    0x63,0x41,0x0d,0xe2,0x8b,0x45,0xac,0xa5,0x31,0x59,0x3e,0xb7,0xd2,0xc0,0x1b,0xe9,
    0xf9,0x3b,0x0e,0xf0,0xbe,0x71,0x4b,0xad,0xfb,0x84,0xf8,0xf2,0x3a,0xce,0xd8,0x3e,
    0xf4,0xc0,0xce,0xb9,0xd9,0xff,0xfc,0xd6,0x7e,0x30,0xfd,0xe6,0x5a,0xd0,0xe9,0xbc,
    0x1c,0xba,0x2f,0x0e,0x8a,0x69,0x31,0xcf,0xe6,0x87,0x5c,0xdb,0xbd,0x7f,0x18,0x39,
    0xb6,0x87,0x40,0x33,0xbf,0xe5,0x0b,0xe7,0xf0,0x28,0xe6,0xaa,0x62,0x47,0xf9,0x00,
    0x53,0xd4,0xac,0xd8,0x39,0x1b,0x85,0xfd,0x2c,0xf4,0xfa,0xe4,0xae,0xc8,0x77,0x4f,
    0xac,0x6b,0x9d,0x92,0xe8,0x3c,0xa3,0xff,0x5a,0xf2,0xd6,0x0a,0xe2,0x02,0x10,0xe6,
    0x8b,0xbf,0x0b,0x0c,0xde,0x09,0x63,0x38,0xec,0x97,0x48,0x69,0x84,0xb0,0x80,0xc9,
    0xe9,0x14,0xaf,0xb0,0xbf,0xf5,0xae,0x5c,0xdc,0xc9,0x43,0x7e,0xe1,0xda,0x45,0x01,
    0x9c,0xe0,0xe0,0xc1,0x68,0x5f,0xb5,0x83,0xbf,0xff,0x38,0xdb,0x8f,0xff,0xe6,0x70,
    0x55,0x16,0xb5,0x8b,0xc0,0x26,0xaf,0xd3,0xa5,0x69,0xf9,0x65,0xa0,0x34,0x55,0xbb,
    0xd9,0x53,0x6f,0xe6,0x4c,0x7e,0xb7,0x95,0xb2,0x52,0x53,0x1a,0xf1,0xff,0xa4,0x6b,
    0xad,0x7f,0x9c,0xbb,0x3f,0x84,0x21,0x25,0xea,0x92,0x1f,0xfc,0x01,0x86,0xd8,0xd8,
    0x6e,0x68,0x96,0x4e,0x8f,0xe3,0xc1,0x85,0xdc,0x71,0xff,0xba,0x50,0x4e,0xba,0xef,
    0x3a,0x2f,0xc6,0x0a,0x6b,0x2e,0x11,0x6a,0x80,0xda,0xee,0xb6,0x14,0xee,0x44,0x15,
    0xcf,0x36,0xf4,0xea,0xf6,0xd6,0x9f,0xf0,0xb0,0x38,0x60,0xa1,0xc6,0x0f,0x3a,0xac,
    0x36,0x13,0x20,0xc6,0x08,0x3b,0xef,0xcc,0x56,0x68,0x7c,0x6b,0xe4,0xc3,0x3e,0x7b,
    0x4a,0x30,0x7d,0x5b,0x49,0xa4,0x5d,0xfa,0x5e,0xaf,0xce,0xa7,0x78,0xf0,0xa9,0x55,
    0x36,0x82,0x57,0x85,0x1c,0x3e,0xcb,0xf1,0x32,0x45,0x44,0x4e,0xad,0x7e,0x8b,0xa2,
    0xb9,0x96,0xcd,0xdd,0xbf,0x58,0xe4,0x6f,0xff,0xe4,0x53,0xe2,0x48,0x2f,0x1f,0x69,
    0xe9,0xf0,0xdd,0x33,0xf6,0xc2,0x8c,0x20,0xa1,0x29,0x20,0x4d,0x52,0x67,0x07,0xe9,
    0x5f,0x8a,0xa4,0x87,0xe3,0x2b,0x08,0x81,0xee,0xe8,0xf3,0x10,0x56,0xb6,0xa0,0x2f,
    0x46,0xad,0x86,0xff,0xee,0xc3,0xa7,0xff,0xe3,0xc8,0x0f,0xff,0xb0,0xac,0xe9,0x11,
    0x44,0x2a,0xb1,0xf4,0xf5,0x60,0x66,0x0f,0xd3,0xd5,0x9f,0xb1,0x66,0x7f,0xfb,0xc7,
    0x1c,0x1c,0xc0,0xcd,0x48,0xc2,0xfe,0xa1,0x99,0x55,0x78,0xd2,0x23,0xde,0x10,0x87,
    0x17,0x42,0x66,0x49,0x5c,0x99,0xee,0xba,0x97,0x38,0x0c,0x08,0x41,0x8a,0xe8,0xce,
    0xc9,0x83,0xa1,0x61,0x9f,0x0d,0xff,0xff,0x9d,0xbb,0x8b,0x76,0x0e,0x06,0xf0,0xe7,
    0x14,0xc2,0xd8,0xc0,0xc4,0x9c,0xaa,0xf4,0xf7,0xfd,0xbe,0xb9,0xba,0xeb,0x54,0x16,
    0xe7,0x01,0xe1,0x38,0xc3,0xab,0x09,0x2b,0x27,0x2b,0x66,0xf7,0x5d,0x4f,0x16,0x00,
    0x2c,0x06,0x1d,0x5e,0xc1,0x6f,0x66,0xb7,0xe0,0xea,0xbb,0x2a,0x9a,0x42,0x0f,0xca,
    0x12,0xe7,0x19,0x86,0x54,0xee,0x3b,0x7a,0x44,0x2b,0x54,0x7f,0xfd,0xd3,0x31,0x50,
    0x67,0x39,0xa5,0xf3,0xc9,0x2e,0x91,0x94,0x7f,0xfc,0xdd,0x72,0x11,0x0f,0x13,0x07,
    0x96,0xbf,0xa0,0xd8,0xab,0x87,0x14,0x92,0x6a,0x94,0x56,0xce,0xba,0xc6,0x90,0x2b,
    0x5a,0xcc,0x5e,0x5a,0xc7,0x13,0x4e,0x55,0xb8,0xc4,0x9c,0xd1,0x49,0x58,0xfd,0x63,
    0x9d,0xf1,0x20,0x4d,0x54,0xda,0x7f,0xfb,0x09,0x2e,0xf9,0x95,0x6d,0xe4,0xc9,0xfa,
    0xd6,0xdf,0x5a,0x22,0x95,0x01,0x21,0x0d,0x42,0x93,0xbb,0xda,0xd6,0x85,0xa7,0xf6,
    0x22,0xd6,0x88,0xad,0x72,0xa7,0xee,0x8b,0x4f,0xcd,0x11,0x91,0x69,0xa1,0x52,0xfe,
    0x09,0x1e,0x12,0x1e,0x6e,0xf7,0xb8,0xbf,0x7f,0xe5,0x09,0x62,0x2f,0x06,0xdf,0x80,
    0xde,0xb9,0xc0,0x7b,0x40,0xe3,0xbc,0x46,0xf5,0xa2,0x0b,0x41,0xfa,0xd2,0x31,0xd5,
    0x77,0xc5,0xb6,0x5c,0xbe,0xb4,0x28,0xd3,0xe0,0x9a,0x93,0xa1,0xee,0x56,0x8b,0xae,
    0x2d,0xd6,0x25,0xf3,0xad,0x69,0xc2,0xa9,0xb9,0x05,0xb6,0x66,0xab,0x90,0x51,0x8e,
    0x2c,0xd9,0x98,0x83,0x96,0x97,0xcf,0x56,0xfb,0x5c,0xa2,0xa8,0x23,0x64,0xd4,0x74,
    0x05,0xea,0x7f,0xe1,0x60,0x7a,0xea,0x80,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,
    0x02,0x1b,0x66,0x32,0xc2,0xbb,0xb6,0xf6,0xa4,0xa9,0x99,0x22,0xe2,0xae,0xed,0xbd,
    0xa9,0x17,0x8c,0x9c,0xfa,0x90,0x64,0xb6,0x7a,0x74,0xa5,0x0b,0x7b,0x9e,0x0f,0xae,
    0x83,0x40,0xb7,0x50,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x0d,0x78,0xea,
    0xe0,0x78,0x1a,0xf1,0xd5,0xc0,0xf0,0x42,0x2e,0xb1,0x7c,0x17,0x21,0x08,0xba,0xc5,
    0xf0,0x5c,0x87,0xff,0xcd,0x06,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x03,
    0x70,0x69,0xb1,0x26,0x2d,0xa6,0xe0,0xd3,0x62,0x4c,0x5b,0x46,0x7d,0x8f,0x21,0xcf,
    0x80,0xcf,0xb1,0xe4,0x39,0xf0,0x1f,0x4c,0x84,0x79,0x7a,0x00,0x00,0x00,0x00,0x00,
    0x00,0x00,0x00,0x00,0x00,0x01,0x17,0x69,0xc2,0x23,0x62,0x2e,0xd3,0x84,0x46,0xcf,
    0xeb,0x0e,0x10,0xd4,0x35,0xfc,0x8f,0xeb,0x0e,0x10,0xd4,0x35,0xfc,0x80,0x00,0x00,
    0x01,0xcb,0xaf,0xa0,0x44,0x8d,0x87,0xda,0x25,0xba,0x1b,0xfc,0x22,0xc4,0x20,0x00,
    0x00,0x00,0x00,0x00,0x04,0x6b,0x7f,0x20,0xbf,0x91,0x6e,0xdc,0xb6,0x28,0x80,0x71,
    0xa2,0x3d,0x61,0x06,0x34,0x30,0x05,0x50,0xb3,0xa4,0xe7,0x9b,0x86,0x03,0x02,0x30,
    0x74,0x6a,0x67,0xb9,0xf6,0x5d,0xd6,0xbf,0x03,0x64,0xd4,0xc0,0x88,0x55,0xe4,0x7e,
    0x2c,0x17,0x46,0x1d,0x66,0x64,0x78,0x92,0x5a,0x53,0xc1,0x93,0x00,0x00,0x00,0x02,
    0x01,0x9c,0xb8,0x67,0x18,0x4e,0x93,0xd0,0xac,0x25,0x00,0x22,0xf4,0x00,0x00,0x00,
    0x16,0xd1,0xab,0xac,0x51,0xad,0x0d,0x9e,0xdc,0xd2,0xc6,0xde,0x74,0x31,0xba,0xa8,
    0x05,0x2e,0x97,0x18,0x60,0xfd,0x64,0x0f,0x63,0x62,0xf2,0xc9,0x76,0x1a,0x46,0x32,
    0x21,0x91,0x67,0x54,0x1e,0x02,0xfb,0x91,0xb7,0x52,0xd0,0x00,0x00,0x00,0x0c,0x6c,
    0x13,0xd8,0x9c,0x01,0xc5,0xfc,0x27,0xfa,0x00,0x00,0x00,0x00,0x00,0x00,0x9f,0x87,
    0x37,0x11,0xd1,0xb1,0x20,0xbf,0x47,0x17,0xb6,0xd7,0x32,0xef,0x54,0x38,0x3d,0x0e,
    0x37,0x5b,0xcd,0xa8,0xb2,0xb0,0x2f,0x64,0x0c,0xde,0x52,0x8b,0x55,0x8e,0x38,0x52,
    0x32,0x2f,0x10,0x7a,0xab,0xa3,0xc6,0x3d,0x7f,0x00,0x00,0x00,0x01,0x00,0xce,0x5c,
    0x33,0x8d,0x84,0xd2,0x75,0x80,0x00,0x64,0x00,0x00,0x04,0x67,0xa0,0x5a,0x4e,0xf9,
    0x5a,0x0d,0xe9,0xb3,0x49,0x77,0x68,0x63,0x56,0x0a,0x00,0xb5,0xc4,0xf2,0x61,0xe9,
    0x96,0xe3,0xde,0x9d,0x15,0xd1,0xab,0x62,0x38,0x23,0xca,0x5d,0x91,0x84,0xc1,0xa2,
    0x19,0xa7,0xc4,0xae,0xe2,0x7c,0x3e,0x29,0x28,0x00,
];
const FRAME1: &[u8] = &[
    0x31,0x03,0x00,0x05,0x10,0x10,0x00,0x1e,0x96,0x55,0x85,0x25,0x06,0xb5,0xd7,0xb4,
    0xe1,0x13,0x2b,0x0b,0x3e,0xcb,0xbd,0x10,0x08,0x1d,0xc9,0x00,0xe1,0x42,0xbd,0xb9,
    0x3a,0x25,0xce,0xc8,0x6f,0x8c,0x6f,0xe3,0x87,0xcc,0x50,0xdb,0x6a,0xc7,0x2d,0x96,
    0x82,0x83,0xff,0xf7,0xbb,0x76,0xd1,0x0c,0xfd,0xf5,0x24,0xad,0xe0,0x10,0x3d,0x30,
    0x36,0xf5,0x5c,0x73,0x4e,0x6e,0xbf,0xff,0xd0,0x43,0x2d,0xd6,0xb6,0x6a,0x11,0xd4,
    0xdd,0x35,0x12,0xbc,0x93,0xb1,0x6a,0x05,0xf5,0xa9,0x72,0xbf,0x48,0xa0,0xac,0xb0,
    0x36,0x41,0x44,0xc2,0x1d,0x64,0x00,0x40,0xb4,0x40,0x1c,0xb1,0x35,0x20,0x4b,0xc7,
    0xef,0xc2,0x9f,0x33,0x3d,0x80,0x53,0x75,0xe0,0x14,0x96,0x92,0x73,0xf5,0x83,0x95,
    0x02,0x06,0x2c,0x00,
];
const FRAME2: &[u8] = &[
    0xf1,0x01,0x00,0x05,0x10,0x10,0x00,0x18,0x00,0x24,0x40,0x2f,0xf4,0x00,0x10,0x42,
    0x62,0xd8,0xe4,0x38,0x4d,0xd0,0xe2,0xc2,0x89,0xbe,0xce,0x7d,0xa8,0x03,0x5d,0xb3,
    0xb9,0x5b,0xf2,0x47,0xcc,0x48,0xba,0x54,0x2b,0x2f,0x80,0x5b,0x01,0xff,0xfd,0x9f,
    0xef,0x65,0x84,0xd3,0xed,0x87,0x40,0xf7,0x79,0x1f,0xb8,0x81,0xd1,0xad,0x39,0x7f,
    0x6a,0xdf,0xf0,0x85,0xb4,0x0b,0xca,0x8b,0x55,0x8d,0x53,0xaf,0xb6,0x2d,0x23,0x48,
    0x4f,0x14,0xc4,0xb9,0x24,0x6b,0x3e,0x3c,0x6a,0xf4,0x84,0x84,0xab,0xff,0xfe,0x39,
    0x5d,0x62,0x72,0x84,0x21,0x77,0xc2,0x67,0x20,0x64,0x70,0xe0,0xbb,0x5a,0x7f,0x1c,
    0x99,0xeb,0x68,0x98,0xf8,0x93,0x2c,0xdb,0x51,0xcf,0x06,0x58,0x11,0xdc,0x50,0xf8,
    0x19,0xf6,0x58,0x0c,0xd7,0xda,0x22,0x00,0x88,0xab,0x92,0x58,0xa0,0x02,0x16,0x00,
    0x5d,0x32,0xd3,0x00,0x18,0xc0,0x00,0x00,
];
const FRAME3: &[u8] = &[
    0xf1,0x01,0x00,0x05,0x10,0x10,0x00,0x18,0x00,0x20,0x38,0x2f,0xf4,0x00,0x0a,0x14,
    0x3b,0x80,0xcc,0xd8,0x3e,0x12,0x56,0xc3,0xe0,0xac,0xeb,0x4a,0xb7,0x27,0xf9,0x8f,
    0xff,0x52,0xcc,0xff,0xf2,0xe0,0x3a,0x58,0xfe,0xb3,0x6a,0xe6,0x0b,0xb6,0xfb,0x7f,
    0x9a,0x9c,0x6a,0x16,0x9c,0x5e,0x30,0xba,0x73,0xe3,0x62,0xe3,0x45,0x4a,0x9c,0x16,
    0xbd,0x76,0xba,0x25,0xc5,0x7f,0xdf,0x31,0xff,0x77,0x75,0x97,0xea,0x66,0xae,0xc7,
    0xa8,0x90,0x0b,0x33,0xdd,0x84,0xd5,0xee,0x67,0xa0,0xc3,0xe8,0xc3,0xbe,0x6b,0xca,
    0x26,0x9e,0x08,0x97,0x13,0xfb,0x48,0x01,0xc9,0xeb,0x81,0x00,0x20,0x00,0x00,
];
const FRAME4: &[u8] = &[
    0x31,0x02,0x00,0x05,0x10,0x10,0x00,0x18,0x07,0x6f,0xf0,0x43,0xef,0x65,0xe6,0x80,
    0x14,0x2b,0x3e,0xa0,0xc8,0x53,0xe3,0xcd,0x75,0xc5,0x41,0x86,0x3e,0xe5,0xd1,0x3d,
    0x5c,0x62,0xfd,0xe8,0x13,0x84,0xa9,0x16,0x78,0x6a,0x3e,0xb8,0xf7,0xd4,0xbe,0xfd,
    0x65,0xb0,0x5a,0xad,0x19,0xcd,0xc2,0xfe,0xfe,0xfd,0x5d,0xad,0x66,0x08,0xa7,0xf7,
    0x5a,0x07,0xfa,0x07,0xf8,0x06,0x9a,0x71,0x32,0x5b,0x7f,0xf4,0x05,0x06,0xd9,0xd2,
    0x55,0x3c,0x7c,0xb6,0xd3,0xa0,0x2a,0xc6,0xd7,0x6d,0xf8,0xe9,0x65,0x53,0x19,0x24,
    0xff,0x92,0xe0,0x0a,0x11,0x83,0x05,0xb1,0xc0,0x00,
];
const FRAME5: &[u8] = &[
    0x71,0x02,0x00,0x05,0x10,0x10,0x00,0x18,0x02,0x3c,0x07,0x9e,0x78,0x43,0x44,0xe4,
    0xe6,0xc0,0x14,0x29,0xa0,0x40,0xca,0xe9,0x58,0xfd,0xb5,0x2a,0xb6,0x03,0xbf,0x7e,
    0xfe,0x57,0xff,0x1c,0x58,0xd7,0x3d,0x68,0xfc,0xff,0xd2,0xec,0x8b,0x65,0x32,0xc2,
    0x2e,0xe2,0x0e,0x75,0x97,0xc0,0xf8,0x50,0xf4,0x00,0xd9,0x44,0x25,0x41,0xee,0x58,
    0xa2,0xe8,0x32,0xb4,0xa6,0x93,0xaa,0xf3,0x35,0xee,0x6a,0xff,0x46,0xb3,0x9c,0x2e,
    0xe3,0xb0,0x66,0x3a,0xe2,0x18,0x53,0x90,0x82,0xc7,0xa3,0x3f,0xa1,0xf6,0xdf,0xfc,
    0x06,0xf5,0xf0,0x02,0xd8,0x82,0x61,0x95,0x40,0x00,0x00,
];


fn basic() -> Vec<u8> {
    let frames = [FRAME0, FRAME1, FRAME2, FRAME3, FRAME4, FRAME5];
    let blocks = (0..6).map(|i| block(1, (i * 33) as i16,
        if i == 0 { 0x80 } else { 0 }, frames[i])).collect();
    // Track header deliberately lies: 320x240, frames are 64x48.
    make(Some(200.0), vec![vtrack(320, 240)], 0, blocks)
}
fn opus_file(packets: Vec<(i16, Vec<u8>)>, head: Option<Vec<u8>>,
             dur: f64) -> Vec<u8> {
    let mut blocks = vec![block(1, 0, 0x80, FRAME0),
                          block(1, 33, 0, FRAME1)];
    for (ts, p) in &packets { blocks.push(block(2, *ts, 0x80, p)); }
    make(Some(dur), vec![vtrack(64, 48),
        track(2, 2, "A_OPUS", head.as_deref(), 0, 0)], 0, blocks)
}
fn opus_stream(n: i16, fill: u8) -> Vec<(i16, Vec<u8>)> {
    (0..n).map(|i| (i * 20, pkt(13, false, fill, 100))).collect()
}
fn vorbis_file(rate: u32, n: i16, step: i16) -> Vec<u8> {
    let priv_ = vorbis_private(rate);
    let mut blocks = vec![block(1, 0, 0x80, FRAME0)];
    for i in 0..n {
        blocks.push(block(2, i * step, 0x80, &vorbis_packet()));
    }
    make(Some(1000.0), vec![vtrack(64, 48),
        track(2, 2, "A_VORBIS", Some(&priv_), 0, 0)], 0, blocks)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("audio constants", AUDIO_RATE == 48_000
        && AUDIO_TARGET_BUFFER_MS == 240
        && AUDIO_MAX_BUFFER_MS == 400
        && AUDIO_DROP_LATE_MS == 120
        && CONTROLS_H == 28.0 && PLAY_BTN_W == 36.0);

    // Construction: first frame decoded/displayed, paused.
    let mut p = VideoPlayer::new(basic()).unwrap();
    check!("new decodes first frame, track dims reported (finding)",
        p.width() == 320 && p.height() == 240
        && p.current_image.as_ref().map(|i| (i.width, i.height))
            == Some((64, 48))
        && p.current_image.as_ref().unwrap().pixels[0] == 0xff8000ff
        && p.duration_ms() == 200 && p.frame_count() == 6
        && p.keyframe_count() == 1 && p.position_ms() == 0
        && p.state() == PlayState::Paused && p.is_paused()
        && p.keyframes_decoded == 1 && p.inter_decoded == 0
        && p.error.is_none() && p.audio_codec().is_none()
        && !p.has_audio() && p.audio_packet_count() == 0);
    check!("status lines exact",
        p.status_line() == "320x240 paused pos=0ms dur=200ms \
            frames=6 keyframes=1 decoded=1 inter_decoded=0 \
            invisible=0 audio=none"
        && p.audio_status_line() == "audio sub=0 drop=0 pad=0 \
            celt=0 silk=0 hybrid=0 vorbis=0 fec=0/0 plc=0/0+0 \
            redx=0 under=0 holds=0 flush=0 cursor_ms=0 eof=false");
    check!("new errors by name (webm sibling)",
        VideoPlayer::new(vec![]).map(|_| ()).err()
            == Some("webm: not an EBML file")
        && VideoPlayer::new(make(Some(1.0),
            vec![track(1, 1, "V_VP9", None, 64, 48)], 0,
            vec![block(1, 0, 0x80, b"x")])).map(|_| ()).err()
            == Some("webm: VP9 video not supported (VP8 only)"));

    // Play/poll/pause/toggle, clock regression credited.
    check!("poll while paused does nothing", !p.poll(1000)
        && p.position_ms() == 0);
    p.play(1000);
    check!("play flushes audio once", p.state() == PlayState::Playing
        && p.audio_generation == 1 && p.audio_stats.flushes == 1);
    check!("poll advances and displays inter frame", p.poll(1033)
        && p.position_ms() == 33 && p.inter_decoded == 1
        && p.current_image.as_ref().unwrap().pixels[1536]
            == 0xfffe0000);
    check!("FINDING clock regression credited on next poll",
        !p.poll(1033) && !p.poll(500) && p.position_ms() == 33
        && p.poll(533) && p.position_ms() == 66);
    p.pause();
    let g = p.audio_generation;
    p.pause();
    check!("pause flushes once, repeat pause does not",
        p.state() == PlayState::Paused && g == 2
        && p.audio_generation == 2);
    p.toggle(2000);
    check!("toggle plays", p.state() == PlayState::Playing
        && p.audio_generation == 3);
    p.toggle(2000);
    check!("toggle pauses", p.state() == PlayState::Paused);

    // Exact seek both ways; clamps; same-position flush.
    check!("seek back exact", p.seek_ms(0, 3000)
        && p.position_ms() == 0 && p.keyframes_decoded == 2);
    check!("seek forward decodes through", p.seek_ms(165, 3000)
        && p.position_ms() == 165
        && p.current_image.as_ref().unwrap().pixels[1536]
            == 0xfffd0000);
    let g = p.audio_generation;
    check!("seek clamps and always flushes",
        !p.seek_ms(99_999, 3000) && p.position_ms() == 200
        && p.seek_ms(-50, 3000) && p.position_ms() == 0
        && p.audio_generation == g + 2);
    check!("seek same position flushes, no image change", {
        let g = p.audio_generation;
        !p.seek_ms(0, 3000) && p.audio_generation == g + 1
    });

    // End, is_paused(Ended), seek out of Ended, loop modulo.
    p.play(4000);
    check!("poll to end", p.poll(4300) && p.position_ms() == 200
        && p.state() == PlayState::Ended && p.is_paused());
    check!("seek in Ended: to dur stays, back pauses",
        !p.seek_ms(200, 4400) && p.state() == PlayState::Ended
        && p.seek_ms(100, 4400) && p.state() == PlayState::Paused);
    p.loop_playback = true;
    p.play(5000);
    check!("loop wraps by modulo, one flush per poll",
        p.poll(5250) && p.position_ms() == 150
        && p.state() == PlayState::Playing
        && p.poll(15250) && p.position_ms() == 150);
    check!("FINDING zero duration never ends or loops", {
        let f = make(None, vec![vtrack(64, 48)], 0,
                     vec![block(1, 0, 0x80, FRAME0)]);
        let mut p = VideoPlayer::new(f).unwrap();
        p.loop_playback = true;
        p.play(0);
        p.duration_ms() == 0 && !p.poll(100_000)
            && p.position_ms() == 100_000
            && p.state() == PlayState::Playing
    });
    check!("play while playing resets tick, no flush", {
        let mut p = VideoPlayer::new(basic()).unwrap();
        p.play(0);
        let g = p.audio_generation;
        p.play(100);
        p.audio_generation == g && p.poll(150)
            && p.position_ms() == 50
    });

    // Frame-selection findings.
    check!("FINDING future first frame displayed at position 0", {
        let f = make(Some(1000.0), vec![vtrack(64, 48)], 500,
            vec![block(1, 0, 0x80, FRAME0), block(1, 33, 0, FRAME1)]);
        let p = VideoPlayer::new(f).unwrap();
        p.position_ms() == 0 && p.current_image.is_some()
            && p.keyframes_decoded == 1
    });
    check!("FINDING inter-first constructs Ok, error, no image", {
        let f = make(Some(1000.0), vec![vtrack(0, 0)], 0,
            vec![block(1, 0, 0x80, FRAME1),
                 block(1, 33, 0x80, FRAME0)]);
        let mut p = VideoPlayer::new(f).unwrap();
        p.width() == 0 && p.current_image.is_none()
            && p.error == Some("vp8: inter frame before key frame")
            && p.seek_ms(33, 0) && p.current_image.is_some()
            && p.error.is_none()
    });
    check!("FINDING invisible decodes only when next shown due", {
        let mut inv = FRAME1.to_vec();
        inv[0] &= !0x10;
        let f = make(Some(200.0), vec![vtrack(64, 48)], 0,
            vec![block(1, 0, 0x80, FRAME0),
                 block(1, 33, 0x08, &inv),
                 block(1, 66, 0, FRAME2)]);
        let mut p = VideoPlayer::new(f).unwrap();
        p.play(0);
        !p.poll(33) && p.invisible_decoded == 0
            && p.poll(66) && p.invisible_decoded == 1
            && p.inter_decoded == 2
    });
    check!("FINDING out-of-order timestamps display by file order", {
        let f = make(Some(200.0), vec![vtrack(64, 48)], 0,
            vec![block(1, 0, 0x80, FRAME0),
                 block(1, 100, 0, FRAME1),
                 block(1, 50, 0, FRAME2)]);
        let mut p = VideoPlayer::new(f).unwrap();
        p.seek_ms(60, 0) && p.inter_decoded == 2
            && !p.seek_ms(100, 0) && p.position_ms() == 100
    });

    // Controls geometry + seek fraction.
    check!("controls_hit button/track/edges",
        controls_hit(200.0, 100.0, 10.0, 90.0)
            == ControlHit::PlayPause
        && controls_hit(200.0, 100.0, 44.0, 90.0)
            == ControlHit::Seek(0.0)
        && controls_hit(200.0, 100.0, 192.0, 90.0)
            == ControlHit::Seek(1.0)
        && controls_hit(200.0, 100.0, 193.0, 90.0) == ControlHit::None
        && controls_hit(200.0, 28.0, 10.0, 27.0) == ControlHit::None
        && controls_hit(200.0, 100.0, 10.0, 71.0) == ControlHit::None
        && controls_hit(200.0, 100.0, 10.0, 100.0) == ControlHit::None
        && controls_hit(30.0, 100.0, 29.0, 90.0)
            == ControlHit::PlayPause);
    check!("FINDING controls_hit NaN box is PlayPause, NaN x None",
        controls_hit(f32::NAN, 100.0, 10.0, 90.0)
            == ControlHit::PlayPause
        && controls_hit(200.0, f32::NAN, 10.0, 90.0)
            == ControlHit::PlayPause
        && controls_hit(200.0, 100.0, f32::NAN, 90.0)
            == ControlHit::None);
    check!("seek_fraction clamps, zero duration 0",
        seek_fraction(50, 200) == 0.25
        && seek_fraction(-5, 200) == 0.0
        && seek_fraction(300, 200) == 1.0
        && seek_fraction(50, 0) == 0.0
        && (seek_fraction(i64::MAX, u64::MAX) - 0.5).abs() < 1.0e-6);

    // Opus inventory/head/one-shot.
    let packets = vec![(0, pkt(13, false, 0, 100)),
                       (20, pkt(31, false, 0, 100)),
                       (40, pkt(0, false, 0, 100))];
    let p = VideoPlayer::new(opus_file(packets,
        Some(opus_head(1, 312, 0)), 1000.0)).unwrap();
    check!("opus head/inventory/one-shot all modes",
        p.audio_codec() == Some("A_OPUS") && p.audio_packet_count() == 3
        && p.has_opus_audio() && !p.has_vorbis_audio()
        && p.opus_head().map(|h| (h.channels, h.pre_skip,
            h.output_gain_q8)) == Some((1, 312, 0))
        && p.opus_inventory().map(|r| r.map(|i|
            (i.packets, i.frames, i.total_samples_48k)))
            == Some(Ok((3, 3, 2400)))
        && p.decode_opus_pcm().map(|r| r.map(|o|
            (o.channels, o.sample_rate, o.samples_per_channel,
             o.pcm.len(), o.celt_packets, o.silk_packets,
             o.hybrid_packets, o.dtx_frames)))
            == Some(Ok((1, 48_000, 2400, 2400, 1, 1, 1, 0)))
        && p.decode_vorbis_pcm().is_none());
    check!("FINDING one-shot channels = last packet, DTX counted", {
        let packets = vec![(0, pkt(31, true, 0, 100)),
                           (20, pkt(31, false, 0, 100)),
                           (40, vec![13 << 3])];
        let p = VideoPlayer::new(opus_file(packets,
            Some(opus_head(2, 0, 0)), 1000.0)).unwrap();
        p.decode_opus_pcm().map(|r| r.map(|o|
            (o.channels, o.samples_per_channel, o.pcm.len(),
             o.celt_packets, o.hybrid_packets, o.dtx_frames)))
            == Some(Ok((1, 2880, 3840, 2, 1, 1)))
    });
    check!("FINDING empty Opus refs: has=false, Some(Ok) 0ch", {
        let p = VideoPlayer::new(opus_file(vec![],
            Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
        !p.has_opus_audio() && !p.has_audio()
            && p.opus_inventory().map(|r| r.map(|i| i.packets))
                == Some(Ok(0))
            && p.decode_opus_pcm().map(|r| r.map(|o|
                (o.channels, o.samples_per_channel, o.pcm.len())))
                == Some(Ok((0, 0, 0)))
    });
    check!("bad Opus packet/head named, head None", {
        let p = VideoPlayer::new(opus_file(
            vec![(0, vec![0xff, 0, 0])], None, 1000.0)).unwrap();
        p.opus_head().is_none()
            && p.opus_inventory().map(|r| r.map(|_| ()))
                == Some(Err("opus: code 3 frame count is zero"))
            && p.decode_opus_pcm().map(|r| r.map(|_| ()))
                == Some(Err("opus: code 3 frame count is zero"))
    });
    check!("FINDING one-shot ignores OpusHead pre-skip", {
        let p = VideoPlayer::new(opus_file(opus_stream(5, 0xff),
            Some(opus_head(1, 960, 0)), 1000.0)).unwrap();
        p.decode_opus_pcm().map(|r| r.map(|o|
            o.samples_per_channel)) == Some(Ok(4800))
    });

    // Streaming take_audio policy.
    let mut p = VideoPlayer::new(opus_file(opus_stream(20, 0xff),
        Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
    check!("take_audio paused returns empty, submits nothing",
        p.take_audio(0).is_empty()
        && p.audio_stats.submitted_frames == 0);
    p.play(0);
    let a = p.take_audio(0);
    check!("take_audio fills 240ms target, stereo i16",
        a.len() == 23_040 && p.audio_stats.submitted_frames == 11_520
        && p.audio_stats.hybrid_packets == 12
        && p.audio_status_line().contains("cursor_ms=240"));
    check!("take_audio sink at/over target and max",
        p.take_audio(11_520).is_empty()
        && p.audio_stats.holds == 0
        && p.take_audio(19_200).is_empty()
        && p.audio_stats.holds == 0
        && p.take_audio(19_201).is_empty()
        && p.audio_stats.holds == 1);
    p.poll(240);
    let a = p.take_audio(0);
    check!("take_audio after poll tops up, samples clamp",
        a.len() == 15_360 && p.audio_stats.submitted_frames == 19_200
        && a.iter().map(|x| x.abs()).max() == Some(32767));
    check!("muted submits counted silence; NaN volume silence", {
        let mut p = VideoPlayer::new(opus_file(opus_stream(20, 0xff),
            Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
        p.muted = true;
        p.play(0);
        let a = p.take_audio(0);
        let muted_ok = a.len() == 23_040
            && a.iter().all(|&x| x == 0)
            && p.audio_stats.submitted_frames == 11_520;
        let mut p = VideoPlayer::new(opus_file(opus_stream(20, 0xff),
            Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
        p.volume = f32::NAN;
        p.play(0);
        let a = p.take_audio(0);
        muted_ok && a.len() == 23_040 && a.iter().all(|&x| x == 0)
    });
    check!("volume clamps to 0..=1", {
        let peak = |vol: f32| {
            let mut p = VideoPlayer::new(opus_file(
                opus_stream(20, 0xff), Some(opus_head(1, 0, 0)),
                1000.0)).unwrap();
            p.volume = vol;
            p.play(0);
            p.take_audio(0).iter().map(|x| x.abs()).max().unwrap_or(0)
        };
        peak(2.0) == 32767 && peak(-1.0) == 0 && peak(1.0) == 32767
    });
    check!("streaming pre-skip drains and silence-pads", {
        let mut p = VideoPlayer::new(opus_file(opus_stream(5, 0xff),
            Some(opus_head(1, 960, 0)), 1000.0)).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 9_600 && p.audio_stats.silence_frames == 960
            && p.audio_stats.hybrid_packets == 5
    });
    check!("missing packet: PLC head + LBRR FEC tail", {
        let packets = vec![(0, pkt(13, false, 0xff, 100)),
                           (60, pkt(13, false, 0xff, 100)),
                           (80, pkt(13, false, 0xff, 100))];
        let mut p = VideoPlayer::new(opus_file(packets,
            Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 9_600 && p.audio_stats.plc_calls == 1
            && p.audio_stats.plc_frames == 960
            && p.audio_stats.fec_packets == 1
            && p.audio_stats.fec_recovered_frames == 960
            && p.audio_error.is_none()
    });
    check!("DTX streaming comfort counted, no error", {
        let packets = vec![(0, pkt(13, false, 0xff, 100)),
                           (20, vec![13 << 3]),
                           (40, pkt(13, false, 0xff, 100))];
        let mut p = VideoPlayer::new(opus_file(packets,
            Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 5_760 && p.audio_error.is_none()
            && p.audio_stats.plc_comfort_frames == 960
    });
    check!("far-future packet pads only to target (round 33)", {
        let packets = vec![(0, pkt(13, false, 0, 100)),
                           (10_000, pkt(13, false, 0, 100))];
        let mut p = VideoPlayer::new(opus_file(packets,
            Some(opus_head(1, 0, 0)), 20_000.0)).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        // Only the 240 ms target is padded/counted; the
        // far packet is not consumed (or allocated for)
        // until playback reaches it.
        // Gap is PLC-concealed to the target: 2880
        // extrapolated (60 ms cap) + 7680 counted
        // silence, not 476,160 allocated frames.
        let first = a.len() == 23_040
            && p.audio_stats.plc_comfort_frames == 2_880
            && p.audio_stats.silence_frames == 7_680
            && p.audio_stats.submitted_frames == 11_520
            && p.audio_stats.hybrid_packets == 1;
        p.poll(10_000);
        let b = p.take_audio(0);
        first && b.len() == 1_920
            && p.audio_stats.hybrid_packets == 2
            && p.audio_stats.dropped_frames == 468_480
    });
    check!("late first audio silence-pads from position", {
        let packets = vec![(500, pkt(13, false, 0, 100)),
                           (520, pkt(13, false, 0, 100))];
        let mut p = VideoPlayer::new(opus_file(packets,
            Some(opus_head(1, 0, 0)), 2000.0)).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 23_040 && p.audio_stats.silence_frames == 11_520
            && p.audio_stats.hybrid_packets == 0
    });
    check!("FINDING corrupt framing resumes, error retained", {
        let packets = vec![(0, pkt(13, false, 0, 100)),
                           (20, vec![0xff]),
                           (40, pkt(13, false, 0, 100)),
                           (60, pkt(13, false, 0, 100))];
        let mut p = VideoPlayer::new(opus_file(packets,
            Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        let first = a.len() == 1_920
            && p.audio_error == Some("opus: truncated code 3 header")
            && p.audio_stats.underruns == 0;
        let b = p.take_audio(0);
        first && b.len() == 5_760
            && p.audio_stats.hybrid_packets == 3
            && p.audio_stats.silence_frames == 0
            && p.audio_stats.plc_comfort_frames == 960
            && p.audio_error == Some("opus: truncated code 3 header")
            && p.take_audio(0).is_empty()
    });
    check!("duplicate timestamp decoded but not double-played", {
        let packets = vec![(0, pkt(13, false, 0xff, 100)),
                           (0, pkt(13, false, 0xff, 100)),
                           (20, pkt(13, false, 0xff, 100))];
        let mut p = VideoPlayer::new(opus_file(packets,
            Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 3_840 && p.audio_stats.hybrid_packets == 3
            && p.audio_stats.silence_frames == 0
    });
    check!("drop-late re-aligns; hold still drops", {
        let mut p = VideoPlayer::new(opus_file(opus_stream(100, 0),
            Some(opus_head(1, 0, 0)), 4000.0)).unwrap();
        p.play(0);
        let _ = p.take_audio(0);
        p.poll(1000);
        let a = p.take_audio(0);
        let dropped_ok = a.len() == 23_040
            && p.audio_stats.dropped_frames == 36_480;
        let mut p = VideoPlayer::new(opus_file(opus_stream(100, 0),
            Some(opus_head(1, 0, 0)), 4000.0)).unwrap();
        p.play(0);
        let _ = p.take_audio(0);
        p.poll(1000);
        dropped_ok && p.take_audio(99_999).is_empty()
            && p.audio_stats.holds == 1
            && p.audio_stats.dropped_frames == 36_480
    });
    check!("EOF take returns remainder then empty, no pad", {
        let mut p = VideoPlayer::new(opus_file(
            vec![(0, pkt(13, false, 0, 100))],
            Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 1_920 && p.audio_stats.submitted_frames == 960
            && p.audio_stats.silence_frames == 0
            && p.take_audio(0).is_empty()
            && p.audio_stats.submitted_frames == 960
    });
    check!("seek re-aligns audio with warmup, stats not reset", {
        let mut p = VideoPlayer::new(opus_file(opus_stream(100, 0),
            Some(opus_head(1, 0, 0)), 4000.0)).unwrap();
        p.seek_ms(500, 0);
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 23_040 && p.position_ms() == 500
            && p.audio_stats.hybrid_packets == 12
            && p.audio_status_line().contains("cursor_ms=740")
    });

    // Vorbis one-shot + streaming.
    let mut p = VideoPlayer::new(vorbis_file(8000, 10, 8)).unwrap();
    check!("vorbis one-shot native rate with flush tail",
        p.audio_codec() == Some("A_VORBIS") && p.has_vorbis_audio()
        && p.decode_opus_pcm().is_none()
        && p.opus_head().is_none() && p.opus_inventory().is_none()
        && p.decode_vorbis_pcm().map(|r| r.map(|v|
            (v.channels, v.sample_rate, v.samples_per_channel,
             v.pcm.len(), v.packets, v.short_blocks, v.long_blocks)))
            == Some(Ok((1, 8000, 320, 320, 10, 10, 0))));
    check!("FINDING vorbis streaming warmup packet + no flush", {
        let mut p = VideoPlayer::new(vorbis_file(48000, 40, 1))
            .unwrap();
        let one_shot = p.decode_vorbis_pcm()
            .map(|r| r.map(|v| v.samples_per_channel));
        p.play(0);
        let a = p.take_audio(0);
        // One-shot 1280; streaming submits 1248 (32-sample
        // flush tail never produced), 39 packets counted
        // (packet at position consumed as warmup).
        one_shot == Some(Ok(1280)) && a.len() == 2_496
            && p.audio_stats.submitted_frames == 1_248
            && p.audio_stats.vorbis_packets == 39
            && p.audio_error.is_none()
    });
    check!("vorbis resampled 8kHz stream submits, silent", {
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 3_444 && a.iter().all(|&x| x == 0)
            && p.audio_stats.vorbis_packets == 9
            && p.audio_error.is_none()
    });
    check!("FINDING bad Vorbis private: has=true, stream empty", {
        let f = make(Some(1000.0), vec![vtrack(64, 48),
            track(2, 2, "A_VORBIS", Some(b"junk"), 0, 0)], 0,
            vec![block(1, 0, 0x80, FRAME0),
                 block(2, 0, 0x80, &vorbis_packet())]);
        let mut p = VideoPlayer::new(f).unwrap();
        let one_shot = p.decode_vorbis_pcm().map(|r| r.map(|_| ()));
        p.play(0);
        one_shot
            == Some(Err("vorbis: CodecPrivate header count is not 3"))
            && p.has_vorbis_audio() && p.take_audio(0).is_empty()
            && p.audio_error
                == Some("vorbis: CodecPrivate header count is not 3")
            && p.audio_stats.submitted_frames == 0
            && p.audio_stats.underruns == 0
    });
    check!("unknown audio codec inventoried, never played", {
        let f = make(Some(1000.0), vec![vtrack(64, 48),
            track(2, 2, "A_AAC", None, 0, 0)], 0,
            vec![block(1, 0, 0x80, FRAME0),
                 block(2, 0, 0x80, b"xx")]);
        let mut p = VideoPlayer::new(f).unwrap();
        p.play(0);
        p.audio_codec() == Some("A_AAC") && !p.has_audio()
            && p.take_audio(0).is_empty()
            && p.decode_opus_pcm().is_none()
            && p.decode_vorbis_pcm().is_none()
    });


    // Round 33 probes: crafted extremes (Jeff method:
    // boundary-1/boundary/+1, seeded random, type extremes
    // and halfway points).
    check!("huge duration seek/poll/take saturates, no wrap", {
        let mut p = VideoPlayer::new(opus_file(opus_stream(5, 0),
            Some(opus_head(1, 0, 0)), 1.0e30)).unwrap();
        let dur_ok = p.duration_ms() == u64::MAX;
        p.seek_ms(i64::MAX, 0);
        let seek_ok = p.position_ms() == i64::MAX;
        p.play(0);
        let a = p.take_audio(0);
        dur_ok && seek_ok && a.is_empty()
            && p.position_ms() == i64::MAX
    });
    check!("sink_buffered extremes hold, boundary exact", {
        let mut p = VideoPlayer::new(opus_file(opus_stream(100, 0),
            Some(opus_head(1, 0, 0)), 4000.0)).unwrap();
        p.play(0);
        let at_max = p.take_audio(19_200);
        let over = p.take_audio(19_201);
        let extreme = p.take_audio(usize::MAX);
        at_max.is_empty() && over.is_empty() && extreme.is_empty()
            && p.audio_stats.holds == 2
            && p.audio_stats.submitted_frames == 0
    });
    check!("vorbis rate extremes refused, boundaries play", {
        let mut lo = VideoPlayer::new(vorbis_file(1, 10, 8)).unwrap();
        lo.play(0);
        let lo_a = lo.take_audio(0);
        let mut hi = VideoPlayer::new(vorbis_file(u32::MAX, 10, 8))
            .unwrap();
        hi.play(0);
        let hi_a = hi.take_audio(0);
        let mut edge = VideoPlayer::new(vorbis_file(4000, 10, 8))
            .unwrap();
        edge.play(0);
        let edge_a = edge.take_audio(0);
        lo_a.is_empty() && hi_a.is_empty()
            && lo.audio_error.is_some() && hi.audio_error.is_some()
            && !edge_a.is_empty() && edge.audio_error.is_none()
    });
    check!("controls_hit/seek_fraction extremes finite 0..=1", {
        let inf_hit = controls_hit(f32::INFINITY, 100.0,
                                   f32::INFINITY, 90.0);
        let nan_frac_ok = match inf_hit {
            ControlHit::Seek(f) => f >= 0.0 && f <= 1.0,
            _ => true,
        };
        let mut seed = 0x1234_5678_9abc_def0u64;
        let mut ok = nan_frac_ok;
        for _ in 0..64 {
            seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
            let pos = (seed % 4001) as i64 - 1000;
            let dur = (seed >> 20) % 3000;
            let f = seek_fraction(pos, dur);
            if !(f >= 0.0 && f <= 1.0) { ok = false; }
            let bw = 50.0 + (seed % 950) as f32;
            let x = (seed >> 30) as f32 % (bw + 20.0);
            if let ControlHit::Seek(g) = controls_hit(bw, 100.0, x, 90.0) {
                if !(g >= 0.0 && g <= 1.0) { ok = false; }
            }
        }
        ok && seek_fraction(i64::MIN, u64::MAX) == 0.0
            && seek_fraction(i64::MAX, 1) == 1.0
            && seek_fraction(0, 0) == 0.0
            && seek_fraction(100, 200) == 0.5
    });
    check!("poll tick extremes saturate position", {
        let mut p = VideoPlayer::new(opus_file(opus_stream(5, 0),
            Some(opus_head(1, 0, 0)), 1.0e30)).unwrap();
        p.seek_ms(i64::MAX - 10, 0);
        p.play(0);
        p.poll(100);
        p.position_ms() == i64::MAX && p.state() == PlayState::Ended
    });


    // Round 36 probes (r36i log): crafted-scale timeline
    // overflow, non-finite controls, huge seek ratio.
    check!("crafted scale negative packet no PLC wrap", {
        let f = make_scaled(u64::MAX, 2000.0,
            vec![vtrack(64, 48),
                 track(2, 2, "A_OPUS",
                       Some(&opus_head(1, 0, 0)), 0, 0)],
            vec![block(1, 0, 0x80, FRAME0),
                 block(2, 0, 0x80, &pkt(13, false, 0, 100)),
                 block(2, -32768, 0x80, &pkt(13, false, 0, 100))]);
        let mut p = VideoPlayer::new(f).unwrap();
        p.play(0);
        let a = p.take_audio(0);
        a.len() == 1_920 && p.audio_stats.plc_calls == 0
            && p.audio_stats.hybrid_packets == 2
    });
    check!("controls_hit infinite click is None, NaN pin kept",
        controls_hit(f32::INFINITY, 100.0, f32::INFINITY, 90.0)
            == ControlHit::None
        && controls_hit(200.0, 100.0, f32::INFINITY, 90.0)
            == ControlHit::None
        && controls_hit(f32::NAN, 100.0, 10.0, 90.0)
            == ControlHit::PlayPause);
    check!("seek_fraction huge ratio below 1, seeded vs f64", {
        let near = seek_fraction(i64::MAX - 1, i64::MAX as u64);
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut ok = near < 1.0 && near > 0.999_999;
        for _ in 0..64 {
            seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
            let dur = (seed >> 11) | 1;
            let pos = ((seed % dur) as i64).max(0);
            let expect = pos as f64 / dur as f64;
            let got = seek_fraction(pos, dur) as f64;
            if (got - expect).abs() > 1.0e-6 { ok = false; }
        }
        ok && seek_fraction(16_777_215, 16_777_216) < 1.0
            && seek_fraction(16_777_216, 16_777_217) < 1.0
            && seek_fraction(1, u64::MAX) == 0.0
    });
    check!("poll tick jump extremes no advance, then credit", {
        let mut p = VideoPlayer::new(basic()).unwrap();
        p.play(0);
        let a = !p.poll(u64::MAX) && p.position_ms() == 0;
        // Wrapping diff u64::MAX -> 32 is 33 ms: the
        // inter frame is due (regression credit pin).
        a && p.poll(32) && p.position_ms() == 33
    });
    check!("vorbis resample rate boundaries submit silent", {
        let mut ok = true;
        for rate in [4000u32, 47999, 48001, 384_000] {
            let mut p = VideoPlayer::new(vorbis_file(rate, 40, 1))
                .unwrap();
            p.play(0);
            let a = p.take_audio(0);
            if a.is_empty() || a.len() % 2 != 0
                || !a.iter().all(|&x| x == 0)
                || p.audio_error.is_some() { ok = false; }
        }
        ok
    });

    // Round 36 (r36k log): ms_to_sample returns u64
    // clamped to i64::MAX (ensures result <= MAX;
    // `0 ≤ result` on i64 typed ℕ against ℤ). Values
    // must stay identical to the old i64
    // saturating_mul. Exact sample value is
    // observable as dropped_frames: hold the cursor
    // at 0 (sink-full take), poll to position P
    // (duration i64::MAX, so P < MAX does not end
    // playback), then take_audio drops the stale
    // cursor to ms_to_sample(P). T = i64::MAX / 48
    // is the last ms whose product fits; T+1..
    // saturate at i64::MAX (31 past T*48), neither
    // wrapping (u64 saturate then cast) nor
    // clamping to T*48.
    check!("ms_to_sample saturation boundary exact", {
        let t = i64::MAX / 48;
        let mut ok = true;
        for pos in [121i64, 1000, t - 1, t, t + 1, t + 2,
                    i64::MAX - 1] {
            let mut p = VideoPlayer::new(opus_file(
                opus_stream(5, 0),
                Some(opus_head(1, 0, 0)), 1.0e30)).unwrap();
            p.play(0);
            let held = p.take_audio(usize::MAX).is_empty();
            p.poll(pos as u64);
            let a = p.take_audio(0);
            let expect = pos.saturating_mul(48) as u64;
            if !held || !a.is_empty()
                || p.position_ms() != pos
                || p.audio_stats.dropped_frames != expect
                || !p.audio_status_line().contains(
                    &format!("cursor_ms={}", expect / 48))
            { ok = false; }
        }
        // Seek path at the extreme itself (poll to
        // MAX would end playback): cursor saturates
        // at i64::MAX, cursor_ms = MAX / 48 = T,
        // nothing submitted, nothing dropped.
        let mut p = VideoPlayer::new(opus_file(
            opus_stream(5, 0),
            Some(opus_head(1, 0, 0)), 1.0e30)).unwrap();
        p.seek_ms(i64::MAX, 0);
        p.play(0);
        ok && p.take_audio(0).is_empty()
            && p.audio_status_line().contains(
                &format!("cursor_ms={}", t))
            && p.audio_stats.dropped_frames == 0
    });
    check!("ms_to_sample seeded positions vs i64 oracle", {
        let mut seed = 0x366b_1921_5358_4101u64;
        let mut ok = true;
        for _ in 0..32 {
            seed ^= seed << 13; seed ^= seed >> 7;
            seed ^= seed << 17;
            // 121..i64::MAX-1, spanning the
            // saturation threshold T above.
            let pos = 121 + (seed % ((i64::MAX - 121) as u64))
                as i64;
            let mut p = VideoPlayer::new(opus_file(
                opus_stream(5, 0),
                Some(opus_head(1, 0, 0)), 1.0e30)).unwrap();
            p.play(0);
            let held = p.take_audio(usize::MAX).is_empty();
            p.poll(pos as u64);
            let a = p.take_audio(0);
            let expect = pos.saturating_mul(48) as u64;
            if !held || !a.is_empty()
                || p.position_ms() != pos
                || p.audio_stats.dropped_frames != expect
            { ok = false; }
        }
        ok
    });

    // Round 36 (r36l log): take_audio's 6 tactic
    // goals -- overflow_sub dropped/adv/avail,
    // not_nan_mul gain/sample, overflow_add base+c.
    // Reachable state never overflows (cursor and
    // queue_start >= 0, gain = exp2 of a bounded
    // OpusHead dB value), but the tactic sees only
    // i64/f32 field ranges, over which the old
    // forms do overflow / make NaN (probe: old
    // forms panic under overflow-checks at
    // MAX-MIN etc). Shaping is identity reachable:
    // saturating timeline subtractions and index,
    // fmul_or_zero (exact IEEE product except
    // NaN -> 0, preserving NaN-volume/muted
    // silence; 500k seeded bit patterns + specials
    // exact vs the old product downstream).
    check!("take_audio gain/volume extremes boundary", {
        let run = |gain_q8: i16, vol: f32, muted: bool| {
            let mut p = VideoPlayer::new(opus_file(
                opus_stream(20, 0xff),
                Some(opus_head(1, 0, gain_q8)), 1000.0)).unwrap();
            p.volume = vol;
            p.muted = muted;
            p.play(0);
            let a = p.take_audio(0);
            (a.len(), a.iter().map(|x| x.abs()).max().unwrap_or(0),
             p.audio_stats.submitted_frames)
        };
        let mut ok = true;
        for gain_q8 in [i16::MIN, -256, -1, 0, 1, 256, i16::MAX] {
            for vol in [f32::NAN, f32::NEG_INFINITY, -1.0, 0.0] {
                let (len, peak, sub) = run(gain_q8, vol, false);
                if len != 23_040 || peak != 0 || sub != 11_520 {
                    ok = false;
                }
            }
            // Muted silence whatever the volume/gain.
            let (len, peak, _) = run(gain_q8, f32::INFINITY, true);
            if len != 23_040 || peak != 0 { ok = false; }
        }
        // Max OpusHead gain (~+128 dB) clamps loud;
        // min gain (~-128 dB) is inaudible; a
        // subnormal volume times max gain is still
        // silence (exact product, not bound-clamped).
        ok && run(i16::MAX, 1.0, false).1 == 32767
            && run(i16::MAX, f32::INFINITY, false).1 == 32767
            && run(i16::MAX, 2.0, false).1 == 32767
            && run(i16::MIN, 1.0, false).1 <= 1
            && run(i16::MAX, 1.0e-45, false).1 == 0
            && run(0, 1.0, false).1 == 32767
    });
    check!("take_audio seeded volume/gain vs clamp oracle", {
        let mut seed = 0x7236_6c5f_7461_6b65u64;
        let mut ok = true;
        for i in 0..32 {
            seed ^= seed << 13; seed ^= seed >> 7;
            seed ^= seed << 17;
            let gain_q8 = (seed >> 16) as i16;
            let vol = if i % 8 == 7 {
                [f32::INFINITY, f32::NEG_INFINITY, f32::NAN,
                 -0.0][(i / 8) % 4]
            } else {
                (seed % 4001) as f32 / 1000.0 - 2.0
            };
            let oracle = if vol >= 0.0 && vol <= 1.0 { vol }
                else if vol > 1.0 { 1.0 } else { 0.0 };
            let run = |v: f32| {
                let mut p = VideoPlayer::new(opus_file(
                    opus_stream(20, 0xff),
                    Some(opus_head(1, 0, gain_q8)), 1000.0)).unwrap();
                p.volume = v;
                p.play(0);
                (p.take_audio(0), p.audio_stats.submitted_frames,
                 p.audio_stats.dropped_frames)
            };
            if run(vol) != run(oracle) { ok = false; }
        }
        ok
    });
    check!("take_audio drop/sink boundaries exact", {
        let mut ok = true;
        // Drop-late boundary: cursor held at 0;
        // 119/120 ms late drops nothing, 121 drops
        // exactly 121*48 (120 ms threshold, strict <).
        for (pos, expect_drop) in [(119u64, 0u64), (120, 0),
                                   (121, 5_808)] {
            let mut p = VideoPlayer::new(opus_file(
                opus_stream(20, 0),
                Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
            p.play(0);
            let held = p.take_audio(usize::MAX).is_empty();
            p.poll(pos);
            let a = p.take_audio(0);
            if !held || a.len() != 23_040
                || p.audio_stats.dropped_frames != expect_drop
                || p.audio_stats.submitted_frames != 11_520
            { ok = false; }
        }
        // Sink boundary around the 240 ms target
        // (11_520) and 400 ms hold (19_200).
        for (sink, expect_len, expect_sub, expect_holds) in
            [(11_519usize, 2usize, 1u64, 0u64),
             (11_520, 0, 0, 0), (11_521, 0, 0, 0),
             (19_200, 0, 0, 0), (19_201, 0, 0, 1)] {
            let mut p = VideoPlayer::new(opus_file(
                opus_stream(20, 0),
                Some(opus_head(1, 0, 0)), 1000.0)).unwrap();
            p.play(0);
            let a = p.take_audio(sink);
            if a.len() != expect_len
                || p.audio_stats.submitted_frames != expect_sub
                || p.audio_stats.holds != expect_holds
            { ok = false; }
        }
        ok
    });
    println!("{}/{} passed", unsafe { PASS },
             unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
