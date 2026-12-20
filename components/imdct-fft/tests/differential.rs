// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are the DFT/DCT-IV definitions computed
// directly in this file with std f64 sin/cos (independent of
// the mixed-radix recursion and the Taylor sin_cos_f64), NOT
// by echoing the implementation. Findings pinned: FftPlan::new
// does not enforce fft_smooth in release (new(0) twiddle
// panics, new(7) computes via the direct fallback), short
// buffers panic instead of erroring, odd-plan dct4 truncates
// N. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-imdct-fft \
//     && timeout 60 /tmp/diff-imdct-fft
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
fn close(a: f32, b: f64, tol: f64) -> bool { (a as f64 - b).abs() <= tol }
fn cclose(a: C32, b: (f64, f64), tol: f64) -> bool { close(a.0, b.0, tol) && close(a.1, b.1, tol) }
fn panics<F: FnOnce()>(f: F) -> bool { catch_unwind(AssertUnwindSafe(f)).is_err() }
// Direct DFT, + sign convention, from the definition.
fn direct_dft(x: &[C32]) -> Vec<(f64, f64)> {
    let m = x.len();
    (0..m).map(|k| {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for t in 0..m {
            let a = 2.0 * std::f64::consts::PI * (k * t) as f64 / m as f64;
            re += x[t].0 as f64 * a.cos() - x[t].1 as f64 * a.sin();
            im += x[t].0 as f64 * a.sin() + x[t].1 as f64 * a.cos();
        }
        (re, im)
    }).collect()
}
fn fft_matches(m: usize) -> bool {
    let plan = FftPlan::new(m);
    let x: Vec<C32> = (0..m).map(|i| (((i * 37 % 11) as f32) - 5.0, ((i * 17 % 7) as f32) - 3.0)).collect();
    let want = direct_dft(&x);
    let mut data = x.clone();
    let mut scratch = vec![(0.0, 0.0); m];
    fft_plus(&plan, &mut data, &mut scratch);
    data.iter().zip(&want).all(|(a, b)| cclose(*a, *b, 1e-3 * (m as f64).sqrt()))
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    check!("smooth table", [1,2,3,4,5,6,8,9,10,12,15,25,30,120,240,480,960,1920,2048].iter().all(|&m| fft_smooth(m))
        && [0,7,11,14,21,22,49,1001].iter().all(|&m| !fft_smooth(m)));
    check!("cmul", cmul((1.0, 2.0), (3.0, 4.0)) == (-5.0, 10.0) && cmul((0.0, 1.0), (0.0, 1.0)) == (-1.0, 0.0));
    check!("sin_cos vs std", [0.0, 0.3, 1.0, 1.5707963, 3.1415927, 4.0, 6.0, 6.2831855].iter().all(|&x| {
        let (s, c) = sin_cos_f64(x);
        (s - x.sin()).abs() < 1e-9 && (c - x.cos()).abs() < 1e-9
    }));
    let plan = FftPlan::new(4);
    check!("plan size", plan.size() == 4);
    check!("twiddles m=4", cclose(plan.twiddle(0), (1.0, 0.0), 1e-6)
        && cclose(plan.twiddle(2), (0.70710678, 0.70710678), 1e-6)
        && cclose(plan.twiddle(4), (0.0, 1.0), 1e-6)
        && cclose(plan.twiddle(16), (1.0, 0.0), 1e-6)); // wraps mod 4m
    check!("fft delta m=4", {
        let mut d = vec![(1.0,0.0),(0.0,0.0),(0.0,0.0),(0.0,0.0)];
        let mut s = vec![(0.0,0.0); 4];
        fft_plus(&plan, &mut d, &mut s);
        d.iter().all(|&v| cclose(v, (1.0, 0.0), 1e-6))
    });
    check!("fft shift +sign m=4", {
        // x = delta at t=1 => X[k] = exp(+2 pi i k/4) = 1, i, -1, -i.
        let mut d = vec![(0.0,0.0),(1.0,0.0),(0.0,0.0),(0.0,0.0)];
        let mut s = vec![(0.0,0.0); 4];
        fft_plus(&plan, &mut d, &mut s);
        cclose(d[0], (1.0,0.0), 1e-6) && cclose(d[1], (0.0,1.0), 1e-6)
            && cclose(d[2], (-1.0,0.0), 1e-6) && cclose(d[3], (0.0,-1.0), 1e-6)
    });
    check!("fft vs direct m=1,2,3,5,6,10,30", [1,2,3,5,6,10,30].iter().all(|&m| fft_matches(m)));
    check!("fft vs direct m=120 (CELT 2.5ms DFT)", fft_matches(120));
    check!("fft vs direct m=240", fft_matches(240));
    check!("FINDING non-smooth m=7 computes via direct fallback", fft_matches(7));
    check!("fft constant is DC only m=8", {
        let p = FftPlan::new(8);
        let mut d = vec![(1.0,0.0); 8];
        let mut s = vec![(0.0,0.0); 8];
        fft_plus(&p, &mut d, &mut s);
        cclose(d[0], (8.0,0.0), 1e-5) && d[1..].iter().all(|&v| cclose(v, (0.0,0.0), 1e-5))
    });
    check!("oversized data/scratch accepted, tail untouched", {
        let mut d = vec![(1.0,0.0),(0.0,0.0),(0.0,0.0),(0.0,0.0),(9.0,9.0)];
        let mut s = vec![(0.0,0.0); 9];
        fft_plus(&plan, &mut d, &mut s);
        d[4] == (9.0, 9.0) && cclose(d[0], (1.0,0.0), 1e-6)
    });
    // DCT-IV vs its definition, N=4 (plan 8) and N=60 (plan 120).
    for (n, x) in [(4usize, vec![1.0f32,2.0,3.0,4.0]),
                   (60usize, (0..60).map(|i| ((i * 13 % 9) as f32) - 4.0).collect())] {
        let p = FftPlan::new(2 * n);
        let mut d = vec![(0.0,0.0); 2 * n];
        let mut s = vec![(0.0,0.0); 2 * n];
        let mut out = vec![0.0f32; n];
        dct4_via_fft(&p, &x, &mut d, &mut s, &mut out);
        let ok = (0..n).all(|mm| {
            let want: f64 = (0..n).map(|k| x[k] as f64
                * (std::f64::consts::PI / n as f64 * (mm as f64 + 0.5) * (k as f64 + 0.5)).cos()).sum();
            close(out[mm], want, 1e-3)
        });
        check!(&format!("dct4 vs direct N={n}"), ok);
    }
    check!("FINDING odd plan dct4 truncates N", {
        let p = FftPlan::new(5);
        let mut d = vec![(0.0,0.0); 5];
        let mut s = vec![(0.0,0.0); 5];
        let mut out = [0.0f32; 2];
        dct4_via_fft(&p, &[1.0, 2.0], &mut d, &mut s, &mut out);
        close(out[0], 2.126627, 1e-5) && close(out[1], -1.3143278, 1e-5)
    });
    check!("FINDING plan0 twiddle panics", panics(|| { let p = FftPlan::new(0); let _ = p.twiddle(0); }));
    check!("plan0 size is 0, no panic to build", FftPlan::new(0).size() == 0);
    check!("FINDING short scratch panics", panics(|| {
        let mut d = vec![(1.0,0.0); 4];
        let mut s = vec![(0.0,0.0); 2];
        fft_plus(&plan, &mut d, &mut s);
    }));
    check!("FINDING short data panics", panics(|| {
        let mut d = vec![(1.0,0.0); 2];
        let mut s = vec![(0.0,0.0); 4];
        fft_plus(&plan, &mut d, &mut s);
    }));
    check!("FINDING dct4 short out panics", panics(|| {
        let p = FftPlan::new(8);
        let mut d = vec![(0.0,0.0); 8];
        let mut s = vec![(0.0,0.0); 8];
        let mut out = [0.0f32; 2];
        dct4_via_fft(&p, &[1.0,2.0,3.0,4.0], &mut d, &mut s, &mut out);
    }));
    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
