// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: component globals are shared.
//   { echo 'pub mod brotli {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-brotli && timeout 60 /tmp/diff-brotli
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::brotli;
use lib::brotli::host;
use lib::brotli::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2], 16).unwrap()).collect()
}
fn main() {
    // Reference-encoder vectors (dictionary-free inputs).
    check!("empty stream", brotli_decompress(&unhex("3b"), 1024) == Ok(vec![]));
    check!("hello x3", brotli_decompress(&unhex("1b1000f88d946ede445586966c206f014f1c601c"), 1024)
        == Ok(b"hello hello hello".to_vec()));
    check!("a x1000", brotli_decompress(&unhex("1be703f825c2a2b1402034"), 4096)
        == Ok(vec![b'a'; 1000]));
    check!("empty input err", brotli_decompress(&[], 1024).is_err());
    check!("max_out cap", brotli_decompress(&unhex("1be703f825c2a2b1402034"), 999).is_err());
    check!("max_out exact", brotli_decompress(&unhex("1be703f825c2a2b1402034"), 1000).is_ok());
    let mut trail = unhex("1b1000f88d946ede445586966c206f014f1c601c");
    trail.push(0xFF);
    check!("trailing garbage err", brotli_decompress(&trail, 1024).is_err());
    let hello = unhex("1b1000f88d946ede445586966c206f014f1c601c");
    check!("truncated err", brotli_decompress(&hello[..hello.len()-3], 1024).is_err());
    check!("garbage err", brotli_decompress(&[0xFF; 16], 1024).is_err());
    // Binary pattern roundtrip vector generated at build time below.
    let (hex, expect) = binary_vector();
    check!("binary pattern", brotli_decompress(&unhex(hex), 100000) == Ok(expect));
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
fn binary_vector() -> (&'static str, Vec<u8>) {
    (BINARY_HEX, (0..4096u32).map(|i| ((i * 37 + 11) % 256) as u8).collect())
}
const BINARY_HEX: &str = "1bff0ff8af8bb705ff306b83267bfcc35b3dd043b93fce189cd7ca005d5c1c1742186f0cce0b2d0df0c1c571a1f7e9e6e0bcd2d2001f5c1c577a9f6e0ece1b9852200fc6a3f18a4fd700004da8eb72e2f3b86fb4a96d004aa8f3c4dcf3380fd3ab2dff97ee983b2213ef7351e5cbf75f6153870874a88b5076795c2e4c6c9b02edcb3c2dbbd4cf134cacebffd99771206aa9ef9baa59e7f709bb8f0da20ed73e89b8fcbe879bd800fc952f1313b2a91fc635d4f5a572791c866c6cfbf61aca7c5f72b9ef106b6ceb2232ca745f6eb6be0250fe5c07669b9e7b331dea0f3ee9f240184d6c9b32f1653e216deabb26";
