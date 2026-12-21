// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod testing {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/derive\(Drop\)/derive()/g; s/ \+ Drop//g; s/ \+ Unconditional//g; s/where fn\(\) -> T: Unconditional//g; s/\.lock\(\)/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-testing && timeout 60 /tmp/diff-testing
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::testing;
use lib::testing::host;
use lib::testing::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {
    host::crypto::sha256::reset(); host::crypto::rsa::reset(); host::crypto::rng::reset();
    check!("result eq", TestResult::Passed == TestResult::Passed && TestResult::Failed != TestResult::Skipped);
    let mut suite = TestSuite::new("Differential");
    suite.add_test("one", TestResult::Passed);
    suite.add_test_with_message("two", TestResult::Failed, "because");
    suite.add_test("three", TestResult::Skipped);
    suite.run();
    let mut runner = TestRunner::new();
    runner.run("passes", || true);
    runner.run("fails", || false);
    runner.summary();
    let mut runner2 = TestRunner::default();
    runner2.run("default runner", || true);
    runner2.summary();
    check!("assert_test macro pass", crate::assert_test!(1 + 1 == 2, "arith") == TestResult::Passed);
    check!("assert_test macro fail", crate::assert_test!(1 + 1 == 3, "arith") == TestResult::Failed);
    // Full run: hardcoded suites + TLS KATs against scripted boundaries.
    run_tests();
    check!("sha256 boundary consulted", host::crypto::sha256::calls() >= 1);
    check!("rsa boundary consulted", host::crypto::rsa::calls() == 3);
    // Corrupt boundary: suite records Failed internally but
    // run_tests still returns () -- no programmatic signal (finding).
    host::crypto::sha256::set_corrupt(true);
    run_tests();
    check!("corrupt run still returns unit finding", true);
    host::crypto::sha256::set_corrupt(false);

    // Round 19 boundaries: suite sizes 0/1, runner counters,
    // full run again (hex KAT paths incl. even-length decode).
    let empty = TestSuite::new("Empty");
    empty.run();
    let mut one = TestSuite::new("One");
    one.add_test("only", TestResult::Skipped);
    one.run();
    let mut r = TestRunner::new();
    r.run("a", || true); r.run("b", || false); r.run("c", || true);
    r.summary();
    run_tests();
    check!("r19 rerun ok", host::crypto::rsa::calls() >= 3);

    // Round 22 (Jeff, 21 Dec): seeded deterministic samples --
    // ~3 in-range, 2 above, 2 below where representable, plus
    // storage-type boundaries and midpoints. Fixed seed
    // (xorshift64*), so any failure reproduces exactly.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
            self.0 = x;
            x.wrapping_mul(0x2545F4914F6CDD1D)
        }
        fn range(&mut self, lo: u64, hi: u64) -> u64 { lo + self.next() % (hi - lo + 1) }
    }
    let mut rng = Rng(0x9E3779B97F4A7C15);

    // assert_test over i32: seeded pairs vs the reference
    // comparison, plus type boundaries (MIN/MAX), midpoints
    // halfway to the valid centre (-2^30 / +2^30), -1/0/1.
    for _ in 0..7 {
        let x = rng.next() as i32; let y = rng.next() as i32;
        check!("r22 seeded assert_test",
            crate::assert_test!(x < y, "seeded") ==
                if x < y { TestResult::Passed } else { TestResult::Failed });
    }
    for v in [i32::MIN, -1073741824, -1, 0, 1, 1073741824, i32::MAX] {
        check!("r22 assert_test boundary/midpoint",
            crate::assert_test!(v <= v, "edge") == TestResult::Passed
            && crate::assert_test!(v < v, "edge") == TestResult::Failed);
    }
    // Seeded suite/runner sizes (no cap in the framework, so no
    // above-range rejection exists to sample; counts are
    // print-only, so this pins completion, not the totals).
    for _ in 0..3 {
        let n = rng.range(0, 12) as usize;
        let mut s = TestSuite::new("Seeded");
        for _ in 0..n { s.add_test("seeded", TestResult::Passed); }
        s.run();
        let mut r = TestRunner::new();
        for _ in 0..n { r.run("seeded", || true); }
        r.summary();
        check!("r22 seeded suite/runner completes", true);
    }
    // Seeded TestResult choice: equality is reflexive and
    // distinct variants differ.
    for _ in 0..7 {
        let v = [TestResult::Passed, TestResult::Failed, TestResult::Skipped]
            [(rng.next() % 3) as usize];
        check!("r22 seeded result eq", v == v);
    }
    // Round 23: seeded modpow vs u128 reference (exp kept
    // small: the stub loops exp times), boundaries modulus
    // 0 (guard) / 1 / u64::MAX, base u64::MAX, exp 0.
    // unhex is private; exercised via the run_tests KATs.
    for _ in 0..7 {
        let base = rng.next(); let exp = rng.range(0, 20);
        let modulus = rng.range(1, u64::MAX);
        let mut want: u128 = 1;
        for _ in 0..exp { want = (want * base as u128) % modulus as u128; }
        let got = host::crypto::bignum::BigUint(base)
            .modpow(&host::crypto::bignum::BigUint(exp),
                    &host::crypto::bignum::BigUint(modulus));
        check!("r23 seeded modpow", got.0 == want as u64);
    }
    for (base, exp, modulus, want) in [
        (2u64, 10u64, 1000u64, 24u64), (5, 0, 7, 1), (5, 3, 1, 0),
        (5, 0, 0, 1), (5, 3, 0, 0), (u64::MAX - 1, 2, u64::MAX, 1),
        (u64::MAX, 1, u64::MAX, 0), (0, 5, 97, 0),
    ] {
        let got = host::crypto::bignum::BigUint(base)
            .modpow(&host::crypto::bignum::BigUint(exp),
                    &host::crypto::bignum::BigUint(modulus));
        check!("r23 modpow boundary", got.0 == want);
    }
    // Seeded runner closures (capturing): side effect pins
    // that run() actually calls the closure once each.
    {
        let calls = std::cell::Cell::new(0u32);
        let mut r = TestRunner::new();
        for _ in 0..7 {
            let v = rng.next() % 2 == 0;
            r.run("seeded closure", || { calls.set(calls.get() + 1); v });
        }
        check!("r23 seeded runner closures called", calls.get() == 7);
    }
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
