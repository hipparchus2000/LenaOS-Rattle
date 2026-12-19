// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// reference values are libm/Python math (independent), with
// tolerances matching the source's stated errors (exp ~1e-4
// rel, sin/cos ~1e-6, ln ~1e-7, sqrt ~1e-6 rel; f16 exact).
// NOT yet run against this translation (next VM session).
// Reproduce then:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]' \
//     src/lib.rt > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff && /tmp/diff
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
    check("sin-cos-neg", close(s * s + c * c, 1.0, 1e-5));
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
    println!("{pass} passed");
}
