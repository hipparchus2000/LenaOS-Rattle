// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// vectors are RFC 7693 known answers, cross-checked 19 Dec
// 2026 against Python hashlib.blake2s (independent imple-
// mentation), NOT yet run against this translation (next VM
// session). Reproduce then:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]' \
//     src/lib.rt > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff && /tmp/diff
#[path = "lib.rs"]
mod lib;
use lib::*;

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}"); pass += 1; println!("PASS {name}");
    };
    check("empty", hex(&hash(b"")) ==
        "69217a3079908094e11121d042354a7c1f55b6482ca1a51e1b250dfd1ed0eef9");
    // RFC 7693 Appendix B.
    check("abc", hex(&hash(b"abc")) ==
        "508c5e8c327c14e2e1a72ba34eeb452f37458b209ed63a294d999b4c86675982");
    check("fips-56byte", hex(&hash(
        b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")) ==
        "6f4df5116a6f332edab1d9e10ee87df6557beab6259d7663f3bcd5722c13f189");
    // Block boundaries: 55/56/64 (full buffer held for
    // finalize)/65 (forces compress of the held block).
    check("a55", hex(&hash(&[b'a'; 55])) ==
        "8265e9235687e0db03e94d2827d2c44f5bcb2c9a51e3cd3198078500bc58e5f1");
    check("a56", hex(&hash(&[b'a'; 56])) ==
        "9d5b6436d9c8ae3b397f25afece0afe865b26748ae4986360bf2fd0ae0b28dd6");
    check("a64", hex(&hash(&[b'a'; 64])) ==
        "651d2f5f20952eacaea2fba2f2af2bcd633e511ea2d2e4c9ae2ac0d9ffb7b252");
    check("a65", hex(&hash(&[b'a'; 65])) ==
        "045f8ae18932119bd051ac7ba5c73db59892055fad5c32f82d79a6543d92a497");
    let data = [b'x'; 200];
    let mut h = Blake2s::new();
    for chunk in data.chunks(7) { h.update(chunk); }
    check("streaming-7byte-chunks", h.finalize() == hash(&data));
    check("hash-parts", hash_parts(&[b"ab", b"", b"c"]) == hash(b"abc"));
    check("hash-parts-none", hash_parts(&[]) == hash(b""));
    let mut h = Blake2s::new();
    for _ in 0..1000 { h.update(&[b'a'; 1000]); }
    check("million-a", hex(&h.finalize()) ==
        "bec0c0e6cde5b67acb73b81f79a67a4079ae1c60dac9d2661af18e9f8b50dfa5");
    println!("{pass} passed");
}
