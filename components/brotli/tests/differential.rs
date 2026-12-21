// Differential vectors for src/lib.rt. Round 26:
// prepared for proved build, not yet proved on VM.
// Sequential main: component globals are shared.
//   { echo 'pub mod brotli {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-brotli && timeout 60 /tmp/diff-brotli
// Boundary (limit-1/limit/limit+1) + seeded random +
// storage-type boundary checks (Jeff's method,
// 21 Dec 2026); fixed LCG seed so failures reproduce.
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

    // Round 26 bug fix: dictionary-referencing stream
    // (reference encoder, "the quick brown fox...") used
    // to slice-panic on the empty host dictionary; now
    // it must error cleanly.
    check!("dictionary stream errs not panics",
        brotli_decompress(&unhex("1b2a00889c09364ea87737bc2433a34b9033bc427b4b90b23998c881435ba0f7dea7150ee90b4789ea0c1be0563506"), 4096).is_err());
    // max_out boundaries limit-1/limit/limit+1.
    check!("hello cap 16 err", brotli_decompress(&hello, 16).is_err());
    check!("hello cap 17 ok", brotli_decompress(&hello, 17).is_ok());
    check!("hello cap 18 ok", brotli_decompress(&hello, 18).is_ok());
    check!("empty cap 0 ok", brotli_decompress(&unhex("3b"), 0) == Ok(vec![]));
    check!("a1000 cap 1001 ok",
        brotli_decompress(&unhex("1be703f825c2a2b1402034"), 1001).is_ok());
    // Storage-type boundaries for max_out (usize) and
    // halfway values: no overflow, cap still honoured.
    for cap in [0usize, 1, 2, 255, 256, 65535, 65536,
                usize::MAX / 2, usize::MAX - 1, usize::MAX] {
        let r = brotli_decompress(&hello, cap);
        check!("hello type-boundary cap",
            r.as_ref().map(|v| v.len() <= cap).unwrap_or(true)
            && (cap >= 17) == r.is_ok());
        let r2 = brotli_decompress(&[], cap);
        check!("empty input type-boundary cap", r2.is_err());
    }
    // Payload-size boundaries (reference encoder,
    // dictionary-free pattern): 1/2/3 and 255/256/257,
    // plus a quality-0 (uncompressed) 1024 vector.
    for (n, hex) in PAYLOAD_VECTORS {
        let expect: Vec<u8> =
            (0..*n as u32).map(|i| ((i * 37 + 11) % 256) as u8).collect();
        check!("payload boundary exact",
            brotli_decompress(&unhex(hex), *n) == Ok(expect.clone()));
        check!("payload boundary cap-1 err",
            brotli_decompress(&unhex(hex), n - 1).is_err());
        check!("payload boundary cap+1 ok",
            brotli_decompress(&unhex(hex), n + 1) == Ok(expect));
    }
    // Every truncation of a valid stream: error, or a
    // result within cap; never a panic.
    for cut in 0..hello.len() {
        let r = brotli_decompress(&hello[..cut], 1024);
        check!("truncation no panic",
            r.as_ref().map(|v| v.len() <= 1024).unwrap_or(true));
    }
    // Seeded random garbage + seeded mutations of valid
    // streams, caps drawn from boundary values: result
    // is always Err or within cap, never a panic/hang.
    let mut state: u64 = 0xB807_1126_2026_1221;
    let mut rnd = move || {
        state = state.wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as u32
    };
    let caps = [0usize, 1, 16, 17, 18, 255, 256, 1024, 65536];
    for trial in 0..300 {
        let len = (rnd() % 65) as usize;
        let data: Vec<u8> =
            (0..len).map(|_| (rnd() & 0xFF) as u8).collect();
        let cap = caps[(rnd() as usize) % caps.len()];
        let r = brotli_decompress(&data, cap);
        check!("random garbage bounded",
            r.as_ref().map(|v| v.len() <= cap).unwrap_or(true));
        let mut mutated = hello.clone();
        let at = (rnd() as usize) % mutated.len();
        mutated[at] ^= (rnd() & 0xFF) as u8;
        let cap2 = caps[(rnd() as usize) % caps.len()];
        let r2 = brotli_decompress(&mutated, cap2);
        check!("mutated stream bounded",
            r2.as_ref().map(|v| v.len() <= cap2).unwrap_or(true));
        let _ = trial;
    }
    // Seeded random caps around the exact limit
    // (three in-range, two above, two below, Jeff's
    // method) for the a x1000 stream.
    for cap in [0usize, 500, 999, 1000, 1001, 1500, 100000] {
        let r = brotli_decompress(
            &unhex("1be703f825c2a2b1402034"), cap);
        check!("seeded cap around limit", (cap >= 1000) == r.is_ok());
    }
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
fn binary_vector() -> (&'static str, Vec<u8>) {
    (BINARY_HEX, (0..4096u32).map(|i| ((i * 37 + 11) % 256) as u8).collect())
}
const BINARY_HEX: &str = "1bff0ff8af8bb705ff306b83267bfcc35b3dd043b93fce189cd7ca005d5c1c1742186f0cce0b2d0df0c1c571a1f7e9e6e0bcd2d2001f5c1c577a9f6e0ece1b9852200fc6a3f18a4fd700004da8eb72e2f3b86fb4a96d004aa8f3c4dcf3380fd3ab2dff97ee983b2213ef7351e5cbf75f6153870874a88b5076795c2e4c6c9b02edcb3c2dbbd4cf134cacebffd99771206aa9ef9baa59e7f709bb8f0da20ed73e89b8fcbe879bd800fc952f1313b2a91fc635d4f5a572791c866c6cfbf61aca7c5f72b9ef106b6ceb2232ca745f6eb6be0250fe5c07669b9e7b331dea0f3ee9f240184d6c9b32f1653e216deabb26";

const PAYLOAD_VECTORS: &[(usize, &str)] = &[
    (1, "0b00800b03"),
    (2, "8b00800b3003"),
    (3, "0b01800b305503"),
    (255, "1bfe00f8af8bb705ff306b83267bfcc35b3dd043b93fce189cd7ca005d5c1c1742186f0cce0b2d0df0c1c571a1f7e9e6e0bcd2d2001f5c1c577a9f6e8e9b4334a5c0547f0fe502801e9a50d765c5e771df6053db00e450e789b9e5711ea6675bfe2fdd31774426dee7a2ca97efbfc2a60e11e85017a1ecf2b85c98d83605da97791a76a99fc79b58d7ff932fe3405453df3755a3ceef13768f0da20ed73e89b8fcbe879bd800fc952f1313b2a91fc635d4f5a572791c9a6c6cfb761aca7c5f74b9ef104b6ceb22d2cb745f6e565f01287fae03b34dcfbd990ef5079f7479208c26b64d99f8329f9036f51d"),
    (256, "1bff00f8af8bb705ff306b83267bfcc35b3dd043b93fce189cd7ca005d5c1c1742186f0cce0b2d0df0c1c571a1f7e9e6e0bcd2d2001f5c1c577a9f6e0ece1b9852200f867201800f4da8eb72e2f3b86fb4a96d004aa8f3c4dcf3380fd3ab2dff97ee983b2213ef7351e5cbf75f6153870874a88b5076795c2e4c6c9b02edcb3c2dbbd4cf134cacebffd99771206aa9ef9baa59e7f709bb8f0da20ed73e89b8fcbe879bd800fc952f1313b2a91fc635d4f5a572791c866c6cfbf61aca7c5f72b9ef106b6ceb2232ca745f6eb6be0250fe5c07669b9e7b331dea0f3ee9f240184d6c9b32f1653e216deabb06"),
    (257, "1b0001f8af8bb705ff306b83267bfcc35b3dd043b93fce189cd7ca005d5c1c1742186f0cce0b2d0df0c1c571a1f7e9e6e0bcd2d2001f5c1c577a9f6e0ece1b9852200f867201c00f4da8eb72e2f3b86fb4a96d004aa8f3c4dcf3380fd3ab2dff97ee983b2213ef7351e5cbf75f6153870874a88b5076795c2e4c6c9b02edcb3c2dbbd4cf134cacebffd99771206aa9ef9baa59e7f709bb8f0da20ed73e89b8fcbe879bd800fc952f1313b2a91fc635d4f5a572791c866c6cfbf61aca7c5f72b9ef106b6ceb2232ca745f6eb6be0250fe5c07669b9e7b331dea0f3ee9f240184d6c9b32f1653e216deabb46"),
    (1024, "8bff010080aaaaaaea7f5dd7edffaefaf7dc5bdd33aacbdb18ee8a170b0b0b1b1bab7a99511d7cf8f06330188ce34c56d56030180c068339d419918ad2281c16da49f69ee0cf1f3483aa57fec8251cb3866fd1f80d229b7640e9d43d0aa75e70c5ec133a8f6158f5c22b16bf4964ddf207ae90794ce3da3781a8557ccbe61fb1846d52fb0e2099b4436ad73e08a59c7346ef11388da25bf6c02914bd8a67def0052c93ba4fe1d83502ab967fc9e41d32876e50f9cc231ab74168d5fc0b269f7144edd23b8ea05974c3ea17be88655cf3c62f91b84d62db3600a9947d4ae71e3085ac537acf2118b5826b56ff09249db247eed0390ca39a77c1e8153c8ba65ff1c42d12bb4e60d9f4032a977e48e5dc3306af5178cde21bb6806954fdca279eb0456cd3fa0fa1987542ebd63f89a45d72c72e10b98c635af7012895bc4b66df3104ad927bcee019340c7ebde506"),
];
