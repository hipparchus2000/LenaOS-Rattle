// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-derived from RFC 6716 section 4.1
// (fresh rng 2^31 / tell 1, raw bits LSB-first from the frame
// end, symbol 0 absorbing truncation) and the documented
// error-flag-and-continue shape. Findings pinned: icdf does
// not validate ftb (ftb 32 shift masked in the -O build),
// bits(32) leaves the raw-bit window uncleared so the next
// raw read repeats bytes, bit_logp(0) is always true and
// free. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-opus-range \
//     && timeout 60 /tmp/diff-opus-range
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;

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
    check!("ilog", ilog(0) == 0 && ilog(1) == 1 && ilog(2) == 2 && ilog(3) == 2
        && ilog(255) == 8 && ilog(256) == 9 && ilog(1 << 31) == 32 && ilog(u32::MAX) == 32);
    // Fresh decoder: rng 2^31, tell 1, tell_frac 8, no error,
    // whatever the first byte (it only sets val).
    for buf in [&[][..], &[0][..], &[0xff][..], &[0x80, 1, 2, 3][..]] {
        let d = RangeDecoder::new(buf);
        check!(&format!("fresh {buf:?}"), d.rng() == 1 << 31 && d.tell() == 1
            && d.tell_frac() == 8 && !d.error());
    }
    // decode() peeks without consuming; value follows val:
    // zero frame fs 0, 0xff frame fs ft-1, 0x80 frame mid.
    check!("decode peek zero/ff/mid", {
        let mut a = RangeDecoder::new(&[0u8; 16]);
        let mut b = RangeDecoder::new(&[0xffu8; 16]);
        let mut c = RangeDecoder::new(&[0x80u8; 16]);
        a.decode(4) == 0 && b.decode(4) == 3 && c.decode(4) == 2
            && a.decode(10) == 0 && b.decode(10) == 9 && c.decode(10) == 5
            && a.rng() == 1 << 31 && a.tell() == 1
    });
    check!("decode_bin peek", {
        let mut a = RangeDecoder::new(&[0u8; 16]);
        let mut b = RangeDecoder::new(&[0xffu8; 16]);
        a.decode_bin(3) == 0 && b.decode_bin(3) == 7 && a.decode_bin(0) == 0
    });
    check!("decode+dec_update narrows rng, tell 3", {
        let mut d = RangeDecoder::new(&[0u8; 16]);
        let fs = d.decode(4);
        d.dec_update(fs, fs + 1, 4);
        fs == 0 && d.rng() == 536_870_912 && d.tell() == 3 && d.tell_frac() == 24 && !d.error()
    });
    check!("invalid decode/dec_update flag, consume nothing", {
        let mut d = RangeDecoder::new(&[0u8; 16]);
        let r0 = d.rng();
        d.decode(0) == 0 && d.error() && d.rng() == r0 && {
            let mut e = RangeDecoder::new(&[0u8; 16]);
            e.dec_update(2, 2, 4); // fl >= fh
            e.error() && e.rng() == r0 && e.tell() == 1
        } && {
            let mut e = RangeDecoder::new(&[0u8; 16]);
            e.dec_update(0, 5, 4); // fh > ft
            e.error() && e.rng() == r0
        } && {
            let mut e = RangeDecoder::new(&[0u8; 16]);
            e.decode(65_536) == 0 && e.error() && e.decode_bin(17) == 0
        }
    });
    check!("bit_logp zero/ff frames", {
        let mut a = RangeDecoder::new(&[0u8; 16]);
        let mut b = RangeDecoder::new(&[0xffu8; 16]);
        !a.bit_logp(2) && a.rng() == 1_610_612_736 && a.tell() == 2
            && b.bit_logp(2) && b.rng() == 536_870_912 && b.tell() == 3
    });
    check!("FINDING bit_logp(0) always true, free", {
        let mut d = RangeDecoder::new(&[0u8; 16]);
        d.bit_logp(0) && d.bit_logp(0) && d.rng() == 1 << 31 && d.tell() == 1 && !d.error()
    });
    check!("bit_logp(17) flags, false", {
        let mut d = RangeDecoder::new(&[0xffu8; 16]);
        !d.bit_logp(17) && d.error() && d.rng() == 1 << 31
    });
    check!("icdf spread table zero/ff", {
        let mut a = RangeDecoder::new(&[0u8; 16]);
        let mut b = RangeDecoder::new(&[0xffu8; 16]);
        a.icdf(&[25, 23, 2, 0], 5) == 0 && a.rng() == 469_762_048 && a.tell() == 4
            && b.icdf(&[25, 23, 2, 0], 5) == 3 && b.rng() == 134_217_728 && b.tell() == 5
    });
    check!("icdf16 zero/ff/mid", {
        let t = [60000u16, 40000, 1000, 0];
        RangeDecoder::new(&[0u8; 16]).icdf16(&t, 16) == 0
            && RangeDecoder::new(&[0xffu8; 16]).icdf16(&t, 16) == 3
            && RangeDecoder::new(&[0x80u8; 16]).icdf16(&t, 16) == 2
    });
    check!("icdf empty table flags, returns 0", {
        let mut d = RangeDecoder::new(&[0u8; 8]);
        d.icdf(&[], 5) == 0 && d.error() && d.rng() == 1 << 31 && d.tell() == 1
    });
    check!("icdf unterminated flags, last index", {
        let mut d = RangeDecoder::new(&[0xffu8; 8]);
        d.icdf(&[25, 23], 5) == 1 && d.error()
    });
    check!("icdf ftb=32 rejected (round 14 fix)", {
        let mut d = RangeDecoder::new(&[0u8; 8]);
        d.icdf(&[25, 23, 2, 0], 32) == 0 && d.error() && d.rng() == 1 << 31
    });
    check!("raw bits LSB-first from frame end", {
        let mut d = RangeDecoder::new(&[0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc]);
        d.bits(8) == 0xbc && d.bits(8) == 0x9a && d.bits(4) == 0x8 && !d.error() && d.tell() == 21
    });
    check!("bits(0) free, bits(33) flags", {
        let mut d = RangeDecoder::new(&[0u8; 8]);
        d.bits(0) == 0 && !d.error() && d.tell() == 1 && d.bits(33) == 0 && d.error()
    });
    check!("bits(32) window cleared (round 14 fix)", {
        let mut d = RangeDecoder::new(&[0, 0, 0, 0, 0x78, 0x56, 0x34, 0x12]);
        d.bits(32) == 0x7856_3412 && d.bits(8) == 0x00 && d.bits(8) == 0x00 && !d.error()
    });
    check!("raw over-read flags, zero-fills", {
        let mut d = RangeDecoder::new(&[0xabu8]);
        d.bits(8) == 0xab && !d.error() && d.bits(8) == 0 && d.error()
    });
    check!("uint small", {
        RangeDecoder::new(&[0u8; 16]).uint(10) == 0
            && RangeDecoder::new(&[0xffu8; 16]).uint(10) == 9
            && RangeDecoder::new(&[0x80u8; 16]).uint(10) == 5
            && RangeDecoder::new(&[0xffu8; 16]).uint(3) == 2
    });
    check!("uint(1) free no error, uint(0) flags", {
        let mut d = RangeDecoder::new(&[0u8; 16]);
        d.uint(1) == 0 && !d.error() && d.tell() == 1 && d.uint(0) == 0 && d.error()
    });
    check!("uint large splits range+raw", {
        let mut a = RangeDecoder::new(&[0u8; 16]);
        let v = a.uint(1000);
        v == 0 && !a.error() && a.tell() == 11
    });
    check!("advance_tell_to forward only", {
        let mut d = RangeDecoder::new(&[0u8; 16]);
        d.advance_tell_to(40);
        let t = d.tell();
        d.advance_tell_to(10); // backwards: no-op
        t == 40 && d.tell() == 40 && d.rng() == 1 << 31
    });
    check!("rng invariant and tell monotonic over symbols", {
        let buf: Vec<u8> = (0..64u8).map(|i| i.wrapping_mul(37)).collect();
        let mut d = RangeDecoder::new(&buf);
        let mut last = d.tell();
        let mut ok = true;
        for i in 0..200 {
            match i % 4 {
                0 => { d.bit_logp(3); }
                1 => { d.icdf(&[25, 23, 2, 0], 5); }
                2 => { d.uint(17); }
                _ => { d.bits(3); }
            }
            ok &= d.rng() > (1 << 23) && d.tell() >= last;
            last = d.tell();
        }
        ok
    });
    check!("empty frame decodes zero bits, no panic", {
        let mut d = RangeDecoder::new(&[]);
        !d.bit_logp(2) && d.bits(4) == 0 && d.error() // raw over-read flags
    });
    check!("icdf16 ftb=17 rejected (round 14 fix)", {
        let mut d = RangeDecoder::new(&[0u8; 8]);
        d.icdf16(&[25, 23, 2, 0], 17) == 0 && d.error()
    });
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
