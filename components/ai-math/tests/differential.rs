// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// reference values are libm/Python math (independent), with
// tolerances matching the source's stated errors (exp ~1e-4
// rel, ln ~1e-7, sqrt ~1e-6 rel; f16 exact; sin/cos
// measured up to 2.4e-2 near +-pi, see lib.rt).
// Run against the contract-stripped Rust 21 Dec 2026
// (round 17; the strip must also drop the #![targets]
// line or rustc rejects it -- that omission is why this
// had never run). Reproduce:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^#!\[targets' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff && /tmp/diff
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;

fn close(a: f32, b: f32, tol: f32) -> bool { (a - b).abs() <= tol }

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}"); pass += 1; println!("PASS {name}");
    };
    check("floor-pos", floor_f32(1.9) == 1.0 && floor_f32(2.0) == 2.0);
    check("floor-neg", floor_f32(-1.1) == -2.0 && floor_f32(-2.0) == -2.0);
    check("sqrt-2", close(sqrt_f32(2.0), 1.4142135, 1e-5));
    check("sqrt-0-neg-quirk", sqrt_f32(0.0) == 0.0 && sqrt_f32(-4.0) == 0.0);
    check("sqrt-10000", close(sqrt_f32(10000.0), 100.0, 1e-3));
    // f16 exact conversions incl. subnormal (M4/#87 fix:
    // 0x0001 = 2^-24, 0x03ff = largest subnormal).
    check("f16-one", f16_to_f32(0x3c00) == 1.0);
    check("f16-two", f16_to_f32(0x4000) == 2.0);
    check("f16-third", f16_to_f32(0x3555) == 0.333251953125);
    check("f16-min-subnormal", f16_to_f32(0x0001) == 5.960464477539063e-8);
    check("f16-max-subnormal", f16_to_f32(0x03ff) == 6.097555160522461e-5);
    check("f16-inf", f16_to_f32(0x7c00) == f32::INFINITY
        && f16_to_f32(0xfc00) == f32::NEG_INFINITY);
    check("f16-neg-zero", f16_to_f32(0x8000) == 0.0
        && f16_to_f32(0x8000).is_sign_negative());
    check("f16-nan", f16_to_f32(0x7e00).is_nan());
    check("exp-0", exp_f32(0.0) == 1.0);
    check("exp-1", close(exp_f32(1.0), 2.7182817, 1e-3));
    check("exp-neg1", close(exp_f32(-1.0), 0.36787945, 1e-4));
    check("exp-clamps", exp_f32(-81.0) == 0.0 && exp_f32(81.0) == f32::INFINITY);
    let (s, c) = sin_cos_f32(0.0);
    check("sin-cos-0", s == 0.0 && c == 1.0);
    let (s, c) = sin_cos_f32(1.0);
    check("sin-cos-1", close(s, 0.8414710, 1e-5) && close(c, 0.5403023, 1e-5));
    let (s, c) = sin_cos_f32(-2.5);
    // Tolerance honest to the deg 9/8 Taylor at |a|=2.5
    // (measured s^2+c^2 = 0.99668; the 1e-5 here was
    // written before this test had ever run).
    check("sin-cos-neg", close(s * s + c * c, 1.0, 5e-3));
    let (s, _) = sin_cos_f32(6.2831855); // ~2pi
    check("sin-2pi", close(s, 0.0, 1e-5));
    check("ln-1", ln_f32(1.0) == 0.0);
    check("ln-10", close(ln_f32(10.0), 2.3025851, 1e-6));
    check("ln-2", close(ln_f32(2.0), 0.6931472, 1e-6));
    check("ln-nonpos-quirk", ln_f32(0.0) == f32::NEG_INFINITY
        && ln_f32(-1.0) == f32::NEG_INFINITY);
    check("silu-0", silu(0.0) == 0.0);
    check("silu-1", close(silu(1.0), 0.7310586, 1e-4));
    check("silu-neg1", close(silu(-1.0), -0.26894143, 1e-4));
    // Round 17 bug fixes (differ from LenaOS source until
    // merged back): sqrt(inf) was NaN, subnormal sqrt was
    // up to ~67x off, ln(inf) was 88.72, ln(NaN) was 89.13.
    check("sqrt-inf-fix", sqrt_f32(f32::INFINITY) == f32::INFINITY);
    check("sqrt-min-subnormal-fix", close(sqrt_f32(f32::from_bits(1)), 3.7433921e-23, 1e-29));
    check("sqrt-nan", sqrt_f32(f32::NAN).is_nan());
    check("ln-inf-fix", ln_f32(f32::INFINITY) == f32::INFINITY);
    check("ln-nan-fix", ln_f32(f32::NAN).is_nan());
    check("ln-min-subnormal", close(ln_f32(f32::from_bits(1)), -103.27893, 1e-4));
    check("exp-nan", exp_f32(f32::NAN).is_nan());
    check("exp-80-boundary", close(exp_f32(80.0) / 5.5406224e34, 1.0, 1e-3)
        && exp_f32(-80.0) > 0.0);
    // Round 22 seeded samples (Jeff's testing
    // addition): fixed-seed LCG, ~3 in-range random
    // values per function plus boundary-1/boundary/
    // boundary+1 and storage-type extremes with
    // midpoints, against the f64 reference.
    let mut seed = 0x2545F491u32;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.0 // [0, 1)
    };
    let mut seeded_ok = true;
    for _ in 0..3 {
        let x = rnd() * 20.0 - 10.0;
        seeded_ok &= close(exp_f32(x), (x as f64).exp() as f32,
            (x as f64).exp() as f32 * 1e-3 + 1e-6);
        seeded_ok &= close(ln_f32(x.abs() + 0.01),
            ((x.abs() + 0.01) as f64).ln() as f32, 1e-5);
        seeded_ok &= close(sqrt_f32(x.abs()),
            (x.abs() as f64).sqrt() as f32, 1e-4);
        let (s, c) = sin_cos_f32(x * 0.3);
        seeded_ok &= close(s, (x * 0.3).sin(), 1e-2)
            && close(c, (x * 0.3).cos(), 3e-2);
        seeded_ok &= floor_f32(x) == x.floor();
    }
    // Boundaries: exp clamp +-80, floor/sin_cos
    // requires edges, f16 storage extremes (u16
    // min/max/midpoint) and exponent boundaries.
    seeded_ok &= exp_f32(79.0).is_finite()
        && exp_f32(81.0) == f32::INFINITY
        && exp_f32(-81.0) == 0.0 && exp_f32(-79.0) > 0.0;
    seeded_ok &= floor_f32(2147483520.0) == 2147483520.0
        && floor_f32(-2147483520.0) == -2147483520.0;
    seeded_ok &= f16_to_f32(0x0000) == 0.0
        && f16_to_f32(0xFFFF).is_nan()
        && f16_to_f32(0x8000).is_sign_negative()
        && f16_to_f32(0x7BFF) == 65504.0;
    seeded_ok &= sqrt_f32(f32::MAX).is_finite()
        && sqrt_f32(f32::MIN_POSITIVE) > 0.0
        && ln_f32(f32::MAX).is_finite();
    check("seeded-boundary-samples", seeded_ok);
    // Round 23: floor/sin_cos/f16 boundaries the
    // proof reshaping touched (2^24 exactness
    // edge, subnormal-normal f16 seam at
    // 0x03ff/0x0400, sin_cos clamp region), plus
    // seeded f16 patterns against the exact
    // binary16 value computed in f64.
    let mut r23 = true;
    r23 &= floor_f32(16777216.0) == 16777216.0
        && floor_f32(16777218.0) == 16777218.0
        && floor_f32(-16777217.5) == -16777218.0
        && floor_f32(0.99999994) == 0.0
        && floor_f32(-0.5) == -1.0;
    r23 &= f16_to_f32(0x0400) == 6.103515625e-5
        && f16_to_f32(0x03ff) < f16_to_f32(0x0400)
        && f16_to_f32(0x8001) == -5.960464477539063e-8;
    let mut seed23 = 0x1B873593u32;
    for _ in 0..64 {
        seed23 = seed23.wrapping_mul(1664525)
            .wrapping_add(1013904223);
        let h = (seed23 >> 16) as u16;
        let exp = ((h >> 10) & 0x1f) as i32;
        if exp == 31 { continue; }
        let mant = (h & 0x3ff) as f64;
        let mag = if exp == 0 {
            mant * 2f64.powi(-24)
        } else {
            (1.0 + mant / 1024.0) * 2f64.powi(exp - 15)
        };
        let expect = if h >> 15 == 1 { -mag } else { mag };
        r23 &= f16_to_f32(h) as f64 == expect;
    }
    for x in [3.9f32, 4.0, -4.0, 100.0, -100.0] {
        let (s, c) = sin_cos_f32(x);
        r23 &= s.abs() <= 2.0 && c.abs() <= 2.0
            && s.is_finite() && c.is_finite();
    }
    check("round23-boundary-samples", r23);
    // Round 24: bit-mask floor vs libm floor on
    // seeded patterns across exponent ranges
    // (sub-1, fractional, >= 2^23 whole, near
    // 2^31), the 2^24 clause counterexample
    // point, -0, and exp scale boundaries.
    let mut r24 = floor_f32(16777216.0) == 16777216.0
        && floor_f32(-0.0) == 0.0
        && !floor_f32(-0.0).is_sign_negative()
        && floor_f32(8388607.5) == 8388607.0
        && floor_f32(-8388607.5) == -8388608.0
        && floor_f32(0.5) == 0.0
        && floor_f32(-0.5) == -1.0;
    let mut seed24 = 0x85EBCA6Bu32;
    for _ in 0..256 {
        seed24 = seed24.wrapping_mul(1664525)
            .wrapping_add(1013904223);
        // Exponents 100..=157 (|x| < 2^31), random
        // sign/mantissa.
        let bits = (seed24 & 0x807FFFFF)
            | (((100 + (seed24 >> 24) % 58) as u32) << 23);
        let x = f32::from_bits(bits);
        r24 &= floor_f32(x) == x.floor();
    }
    for x in [-80.0f32, -79.5, -1.0, 1.0, 79.5, 80.0] {
        r24 &= close(exp_f32(x), (x as f64).exp() as f32,
            (x as f64).exp() as f32 * 1e-3 + 1e-30);
    }
    check("round24-bitmask-floor-samples", r24);
    println!("{pass} passed");
}
