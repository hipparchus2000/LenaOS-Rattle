// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod testing {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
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
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
