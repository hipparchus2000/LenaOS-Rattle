// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-built Vorbis headers (bit writer
// below; minimal 1-codebook/floor-1/residue-1/mapping/mode
// setup worked from the layout the source parses) plus the
// direct IMDCT/window definitions computed in f64 here, and
// as-is error behaviour. The strip recipe builds the
// imdct-fft sibling as a module (as hkdf builds sha256) and
// re-exports it at the crate root so `crate::imdct_fft`
// resolves unchanged. Findings pinned: a 1-6 byte setup
// header starting 0x05 panics instead of erroring, PCM is
// never clipped to [-1, 1], trailing bytes are ignored,
// a sparse-unused codebook parses, residue ranges clamp /
// oversized partitions silently skip, floor-1 y above the
// range is accepted, floor 0 errors by name at decode.
// NOT run against Rattle.
//   { echo 'pub mod imdct_fft {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       ../imdct-fft/src/lib.rt; echo '}'; \
//     echo 'pub mod vorbis {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-vorbis \
//     && timeout 60 /tmp/diff-vorbis
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{imdct_fft, vorbis};
use lib::vorbis::*;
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
    fn bytes(mut self) -> Vec<u8> {
        if self.bytes.is_empty() { self.bytes.push(0); }
        self.bytes
    }
}
fn id_header(channels: u8, rate: u32, short_exp: u8, long_exp: u8) -> Vec<u8> {
    let mut v = vec![1u8];
    v.extend(b"vorbis");
    v.extend(0u32.to_le_bytes());
    v.push(channels);
    v.extend(rate.to_le_bytes());
    v.extend(128000i32.to_le_bytes());
    v.extend(96000i32.to_le_bytes());
    v.extend((-1i32).to_le_bytes());
    v.push((long_exp << 4) | short_exp);
    v.push(1);
    v
}
fn comment_header(vendor: &[u8], comments: &[&[u8]]) -> Vec<u8> {
    let mut v = vec![3u8];
    v.extend(b"vorbis");
    v.extend((vendor.len() as u32).to_le_bytes());
    v.extend(vendor);
    v.extend((comments.len() as u32).to_le_bytes());
    for c in comments {
        v.extend((c.len() as u32).to_le_bytes());
        v.extend(*c);
    }
    v.push(1);
    v
}
fn f32_pack(exp: u32, mantissa: u32) -> u32 { (exp << 21) | mantissa }

// Minimal setup: 1 codebook (dim 1, len 1, lookup 2 with
// the given minimum, so every residue sample is that
// minimum), floor 1 with no partitions, residue type 1,
// 1 mapping, the given modes.
struct Cfg {
    min_pack: u32,
    floor_kind: u32,
    residue_end: u32,
    partition: u32, // written value; actual size is +1
    modes: Vec<bool>,
    multiplier_bits: u32,
    rangebits: u32,
    codebook_entries: u32,
    sparse_unused: bool,
}
impl Default for Cfg {
    fn default() -> Self {
        Cfg { min_pack: f32_pack(788, 1), floor_kind: 1,
              residue_end: 32, partition: 31, modes: vec![false],
              multiplier_bits: 0, rangebits: 5,
              codebook_entries: 1, sparse_unused: false }
    }
}
fn setup(cfg: &Cfg) -> Vec<u8> {
    let mut bw = BW::new();
    bw.w(5, 8);
    for b in b"vorbis" { bw.w(*b as u32, 8); }
    bw.w(0, 8); // 1 codebook
    bw.w(0x56_43_42, 24);
    bw.w(1, 16); // dimensions
    bw.w(cfg.codebook_entries, 24);
    bw.w(0, 1); // not ordered
    if cfg.sparse_unused {
        bw.w(1, 1);
        for _ in 0..cfg.codebook_entries { bw.w(0, 1); }
    } else {
        bw.w(0, 1); // not sparse
        for _ in 0..cfg.codebook_entries { bw.w(0, 5); } // length 1
    }
    bw.w(2, 4); // lookup type 2
    bw.w(cfg.min_pack, 32);
    bw.w(f32_pack(788, 0), 32); // delta 0
    bw.w(0, 4); // value_bits 1
    bw.w(0, 1); // sequence
    for _ in 0..cfg.codebook_entries { bw.w(0, 1); }
    bw.w(0, 6); // 1 time transform
    bw.w(0, 16);
    bw.w(0, 6); // 1 floor
    if cfg.floor_kind == 0 {
        bw.w(0, 16); bw.w(10, 8); bw.w(8000, 16); bw.w(100, 16);
        bw.w(6, 6); bw.w(0, 8); bw.w(0, 4); bw.w(0, 8);
    } else {
        bw.w(1, 16);
        bw.w(0, 5); // 0 partitions
        bw.w(cfg.multiplier_bits, 2);
        bw.w(cfg.rangebits, 4);
    }
    bw.w(0, 6); // 1 residue
    bw.w(1, 16); // type 1
    bw.w(0, 24); // begin
    bw.w(cfg.residue_end, 24);
    bw.w(cfg.partition, 24);
    bw.w(0, 6); // 1 classification
    bw.w(0, 8); // classbook 0
    bw.w(1, 3); // cascade: stage 0
    bw.w(0, 1);
    bw.w(0, 8); // stage-0 book 0
    bw.w(0, 6); // 1 mapping
    bw.w(0, 16);
    bw.w(0, 1); // 1 submap
    bw.w(0, 1); // no coupling
    bw.w(0, 2); // reserved
    bw.w(0, 8); bw.w(0, 8); bw.w(0, 8);
    bw.w((cfg.modes.len() - 1) as u32, 6);
    for &bf in &cfg.modes {
        bw.w(bf as u32, 1); bw.w(0, 16); bw.w(0, 16); bw.w(0, 8);
    }
    bw.w(1, 1); // framing
    bw.bytes()
}
fn decoder(cfg: &Cfg) -> Result<VorbisDecoder, &'static str> {
    VorbisDecoder::from_headers(&id_header(1, 8000, 6, 6),
        &comment_header(b"testvendor", &[b"title=x"]), &setup(cfg))
}
// type bit, mode, [prev/next flags if long], floor bit,
// y0/y1, then zero tail bytes (residue codewords are 0).
fn packet(mode: u32, mode_bits: u32, long: bool,
          floor_nonzero: bool, y: u32, ybits: u32,
          tail_bytes: usize) -> Vec<u8> {
    let mut bw = BW::new();
    bw.w(0, 1);
    bw.w(mode, mode_bits);
    if long { bw.w(1, 1); bw.w(1, 1); }
    bw.w(floor_nonzero as u32, 1);
    if floor_nonzero { bw.w(y, ybits); bw.w(y, ybits); }
    let mut v = bw.bytes();
    v.extend(vec![0u8; tail_bytes]);
    v
}
fn peak(v: &[f32]) -> f32 { v.iter().map(|x| x.abs()).fold(0.0, f32::max) }
// Direct-formula windowed IMDCT tail (second half) for a
// flat unit spectrum, block n, from the spec definitions.
fn flat_tail_maxdiff(tail: &[f32], n: usize) -> f64 {
    let half = n / 2;
    let mut maxdiff = 0f64;
    for s in 0..half {
        let i = half + s;
        let mut acc = 0f64;
        for k in 0..half {
            acc += (std::f64::consts::PI / (2.0 * n as f64)
                * (2 * i + half + 1) as f64 * (2 * k + 1) as f64).cos();
        }
        let sn = (std::f64::consts::PI / n as f64 * (i - half) as f64
            + std::f64::consts::PI / (2.0 * n as f64)
            + std::f64::consts::PI / 2.0).sin();
        let w = (std::f64::consts::PI / 2.0 * sn * sn).sin();
        maxdiff = maxdiff.max((acc * w - tail[s] as f64).abs());
    }
    maxdiff
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("ilog values", ilog(0) == 0 && ilog(1) == 1 && ilog(2) == 2
        && ilog(3) == 2 && ilog(4) == 3 && ilog(255) == 8
        && ilog(256) == 9 && ilog(u32::MAX) == 32);

    let cfg = Cfg::default();
    let mut d = decoder(&cfg).unwrap();
    check!("info fields", d.info().channels == 1
        && d.info().sample_rate == 8000
        && d.info().bitrate_maximum == 128000
        && d.info().bitrate_nominal == 96000
        && d.info().bitrate_minimum == -1
        && d.info().blocksize_short == 64
        && d.info().blocksize_long == 64
        && d.info().vendor == "testvendor" && d.info().comments == 1);
    check!("setup_summary exact", d.setup_summary() ==
        "codebooks=1 (1 entries) floors=1 (floor1=1 floor0=0) [f1x1] \
         residues=1 (type0=0 type1=1 type2=0) [r1:0-32p32c1g1] \
         mappings=1 coupling=mux[0]sub[(0, 0)]coup[] modes=1 blocks=64/64");

    // Silent floor: first packet yields nothing (overlap),
    // second yields 32 exact zeros, flush the last 32.
    let mut out = Vec::new();
    check!("silent first packet zero output",
        d.decode_packet(&[0], &mut out) == Ok(0) && out.is_empty());
    check!("silent second packet 32 zeros",
        d.decode_packet(&[0], &mut out) == Ok(32)
        && out.len() == 32 && peak(&out) == 0.0
        && d.packets == 2 && d.short_blocks == 2 && d.long_blocks == 0);
    let mut tail = Vec::new();
    check!("flush tail then empty", d.flush(&mut tail) == 32
        && peak(&tail) == 0.0 && d.flush(&mut tail) == 0);

    // Nonzero floor at max y over unit residue: flat unit
    // spectrum, direct IMDCT (block 64 < 128), no clipping.
    let mut d = decoder(&cfg).unwrap();
    let p = packet(0, 0, false, true, 255, 8, 8);
    let mut out = Vec::new();
    d.decode_packet(&p, &mut out).unwrap();
    let r = d.decode_packet(&p, &mut out);
    check!("nonzero floor decodes 32, peak outside [-1,1] unclipped",
        r == Ok(32) && peak(&out) > 15.0 && peak(&out) < 15.6);
    let mut tail = Vec::new();
    check!("direct IMDCT tail matches spec formula",
        d.flush(&mut tail) == 32 && flat_tail_maxdiff(&tail, 64) < 2e-6);
    // Large codebook minimum: peak in the thousands.
    let cfg_big = Cfg { min_pack: f32_pack(788 + 7, 1), ..Cfg::default() };
    let mut d = decoder(&cfg_big).unwrap();
    let mut out = Vec::new();
    d.decode_packet(&p, &mut out).unwrap();
    d.decode_packet(&p, &mut out).unwrap();
    check!("FINDING no PCM clipping (min 128 peaks ~1957)",
        peak(&out) > 1000.0);

    // Packet errors name themselves and advance nothing.
    let mut d = decoder(&cfg).unwrap();
    let mut out = Vec::new();
    check!("packet errors named, counters/overlap untouched",
        d.decode_packet(&[], &mut out)
            == Err("vorbis: audio packet truncated")
        && d.decode_packet(&[1], &mut out)
            == Err("vorbis: audio packet type bit set")
        && d.decode_packet(&[0b10], &mut out)
            == Err("vorbis: audio packet truncated")
        && d.packets == 0
        && d.decode_packet(&[0], &mut out) == Ok(0));
    let mut p_bad = packet(0, 0, false, true, 255, 8, 0);
    p_bad.extend([0xff]);
    check!("invalid residue codeword named",
        d.decode_packet(&p_bad, &mut out)
            == Err("vorbis: residue decode failed"));
    check!("FINDING trailing packet garbage ignored",
        d.decode_packet(&[0, 0xff, 0xff], &mut out) == Ok(32));

    // Floor 0 parses/summarises, errors by name at decode.
    let cfg_f0 = Cfg { floor_kind: 0, ..Cfg::default() };
    let mut d = decoder(&cfg_f0).unwrap();
    let mut out = Vec::new();
    check!("floor0 setup ok, packet errors by name",
        d.setup_summary().contains("[f0]")
        && d.decode_packet(&[0], &mut out)
            == Err("vorbis: floor 0 not decoded yet")
        && d.packets == 0);

    // FINDING: short setup header starting 0x05 panics.
    let short_panics = [b"\x05".as_slice(), b"\x05vo".as_slice(),
                        b"\x05vorb".as_slice()].iter().all(|data| {
        std::panic::catch_unwind(|| {
            let _ = VorbisDecoder::from_headers(&id_header(1, 8000, 6, 6),
                &comment_header(b"v", &[]), data);
        }).is_err()
    });
    check!("FINDING 1-6 byte setup header starting 0x05 panics",
        short_panics
        && VorbisDecoder::from_headers(&id_header(1, 8000, 6, 6),
            &comment_header(b"v", &[]), b"").err()
            == Some("vorbis: setup header signature missing")
        && VorbisDecoder::from_headers(&id_header(1, 8000, 6, 6),
            &comment_header(b"v", &[]), b"\x04vorbis").err()
            == Some("vorbis: setup header signature missing")
        && VorbisDecoder::from_headers(&id_header(1, 8000, 6, 6),
            &comment_header(b"v", &[]), b"\x05vorbis").err()
            == Some("vorbis: setup truncated"));

    // ID header validation; trailing bytes ignored.
    let bad_ids = [id_header(0, 8000, 6, 6), id_header(9, 8000, 6, 6),
                   id_header(1, 0, 6, 6), id_header(1, 8000, 8, 6),
                   id_header(1, 8000, 5, 6), id_header(1, 8000, 6, 14)];
    check!("id header channel/rate/blocksize validation",
        bad_ids.iter().all(|id| VorbisDecoder::from_headers(id,
            &comment_header(b"v", &[]), &setup(&cfg)).is_err()));
    let mut id = id_header(1, 8000, 6, 6);
    id.extend([9, 9, 9]);
    let mut cm = comment_header(&[0xff, 0xfe], &[]);
    cm.extend([7, 7]);
    let d = VorbisDecoder::from_headers(&id, &cm, &setup(&cfg)).unwrap();
    check!("FINDING header trailing bytes ignored, vendor lossy",
        d.info().vendor == "\u{fffd}\u{fffd}");

    // CodecPrivate splitting and round-trip.
    check!("split_codec_private errors and empty parts",
        split_codec_private(&[]).err()
            == Some("vorbis: CodecPrivate header count is not 3")
        && split_codec_private(&[3, 0, 0]).err()
            == Some("vorbis: CodecPrivate header count is not 3")
        && split_codec_private(&[2]).err()
            == Some("vorbis: CodecPrivate truncated")
        && split_codec_private(&[2, 10, 10, 1, 2]).err()
            == Some("vorbis: CodecPrivate header sizes overrun")
        && split_codec_private(&[2, 0, 0])
            .map(|(a, b, c)| (a.len(), b.len(), c.len())) == Ok((0, 0, 0)));
    let (id, cm, st) = (id_header(1, 8000, 6, 6),
                        comment_header(b"v", &[]), setup(&cfg));
    let mut cp = vec![2u8, id.len() as u8, cm.len() as u8];
    cp.extend(&id); cp.extend(&cm); cp.extend(&st);
    let mut d = VorbisDecoder::from_codec_private(&cp).unwrap();
    let mut out = Vec::new();
    check!("from_codec_private round-trip decodes",
        d.decode_packet(&[0], &mut out) == Ok(0)
        && d.decode_packet(&[0], &mut out) == Ok(32));

    // Sparse-unused codebook parses; nonzero floor fails.
    let cfg_sparse = Cfg { sparse_unused: true, ..Cfg::default() };
    let mut d = decoder(&cfg_sparse).unwrap();
    let mut out = Vec::new();
    check!("FINDING sparse-unused codebook parses, decode fails",
        d.decode_packet(&[0], &mut out) == Ok(0)
        && d.decode_packet(&packet(0, 0, false, true, 255, 8, 4), &mut out)
            == Err("vorbis: residue classbook decode failed"));
    // Overpopulated codebook rejected at setup.
    let cfg_over = Cfg { codebook_entries: 3, ..Cfg::default() };
    let cfg_2 = Cfg { codebook_entries: 2, ..Cfg::default() };
    check!("overpopulated codebook rejected, 2x len1 ok",
        decoder(&cfg_over).err() == Some("vorbis: codebook overpopulated")
        && decoder(&cfg_2).is_ok());

    // Residue range clamping / oversized partition skip.
    let cfg_tail = Cfg { residue_end: 30, partition: 31, ..Cfg::default() };
    let mut d = decoder(&cfg_tail).unwrap();
    let mut out = Vec::new();
    let p_nz = packet(0, 0, false, true, 255, 8, 0);
    check!("FINDING partition larger than range silently skips residue",
        d.decode_packet(&p_nz, &mut out) == Ok(0)
        && d.decode_packet(&p_nz, &mut out) == Ok(32)
        && peak(&out) == 0.0);
    let cfg_end = Cfg { residue_end: 1000, ..Cfg::default() };
    let mut d = decoder(&cfg_end).unwrap();
    let mut out = Vec::new();
    check!("residue end beyond half-block clamped",
        d.decode_packet(&packet(0, 0, false, true, 255, 8, 8), &mut out)
            == Ok(0));

    // Multiplier 3 (range 86): y=127 accepted, curve clamps.
    let cfg_m3 = Cfg { multiplier_bits: 2, ..Cfg::default() };
    let mut d = decoder(&cfg_m3).unwrap();
    let mut out = Vec::new();
    let p = packet(0, 0, false, true, 127, 7, 8);
    d.decode_packet(&p, &mut out).unwrap();
    check!("FINDING floor1 y above range accepted",
        d.decode_packet(&p, &mut out) == Ok(32) && peak(&out) > 15.0);

    // Mixed short/long modes: overlap count (64+256)/4.
    let cfg_mix = Cfg { modes: vec![false, true], residue_end: 128,
                        partition: 127, rangebits: 7, ..Cfg::default() };
    let mut d = VorbisDecoder::from_headers(&id_header(1, 8000, 6, 8),
        &comment_header(b"v", &[]), &setup(&cfg_mix)).unwrap();
    let mut out = Vec::new();
    let r1 = d.decode_packet(&packet(0, 1, false, false, 0, 8, 0), &mut out);
    let r2 = d.decode_packet(&packet(1, 1, true, false, 0, 8, 0), &mut out);
    let mut tail = Vec::new();
    check!("mixed short/long overlap counts",
        r1 == Ok(0) && r2 == Ok(80) && out.len() == 80
        && d.packets == 2 && d.short_blocks == 1 && d.long_blocks == 1
        && d.flush(&mut tail) == 128);
    // Mode number out of range (3 modes, mode 3).
    let cfg_3m = Cfg { modes: vec![false, false, false], ..Cfg::default() };
    let mut d = decoder(&cfg_3m).unwrap();
    let mut out = Vec::new();
    check!("mode number out of range named",
        d.decode_packet(&packet(3, 2, false, false, 0, 8, 0), &mut out)
            == Err("vorbis: mode number out of range"));

    // reset drops overlap, keeps counters.
    let mut d = decoder(&cfg).unwrap();
    let mut out = Vec::new();
    d.decode_packet(&[0], &mut out).unwrap();
    d.reset();
    check!("reset drops overlap, keeps counters",
        d.decode_packet(&[0], &mut out) == Ok(0) && d.packets == 2);

    // Stereo silent: interleaved output doubles.
    let mut d = VorbisDecoder::from_headers(&id_header(2, 44100, 6, 6),
        &comment_header(b"v", &[]), &setup(&cfg)).unwrap();
    let mut out = Vec::new();
    check!("stereo silent interleaved",
        d.decode_packet(&[0], &mut out) == Ok(0)
        && d.decode_packet(&[0], &mut out) == Ok(32)
        && out.len() == 64 && peak(&out) == 0.0);

    // Long block 256: FFT IMDCT path via imdct-fft sibling
    // matches the direct formula to float rounding.
    let cfg_long = Cfg { modes: vec![true], residue_end: 128,
                         partition: 127, rangebits: 7, ..Cfg::default() };
    let mut d = VorbisDecoder::from_headers(&id_header(1, 8000, 8, 8),
        &comment_header(b"v", &[]), &setup(&cfg_long)).unwrap();
    let p = packet(0, 0, true, true, 255, 8, 24);
    let mut out = Vec::new();
    d.decode_packet(&p, &mut out).unwrap();
    let mut tail = Vec::new();
    check!("FFT IMDCT tail matches direct formula",
        d.flush(&mut tail) == 128 && flat_tail_maxdiff(&tail, 256) < 1e-5);

    unsafe {
        println!("vorbis differential: {}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
