// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// vectors are FIPS 180-1 known answers, cross-checked
// 19 Dec 2026 against Python hashlib (independent
// implementation), NOT yet run against this translation
// (no rustc on this machine; compile later, offline first).
// Reproduce then:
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
    // The source selftest() vectors.
    check("empty", hex(&hash(b"")) ==
        "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    check("abc", hex(&hash(b"abc")) ==
        "a9993e364706816aba3e25717850c26c9cd0d89d");
    check("fips-56byte", hex(&hash(
        b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")) ==
        "84983e441c3bd26ebaae4aa1f95129e5e54670f1");
    // Padding boundaries: 55 (fits), 56 (spills), 63/64/65.
    check("a55", hex(&hash(&[b'a'; 55])) ==
        "c1c8bbdc22796e28c0e15163d20899b65621d65a");
    check("a56", hex(&hash(&[b'a'; 56])) ==
        "c2db330f6083854c99d4b5bfb6e8f29f201be699");
    check("a63", hex(&hash(&[b'a'; 63])) ==
        "03f09f5b158a7a8cdad920bddc29b81c18a551f5");
    check("a64", hex(&hash(&[b'a'; 64])) ==
        "0098ba824b5c16427bd7a1122a5a442a25ec644d");
    check("a65", hex(&hash(&[b'a'; 65])) ==
        "11655326c708d70319be2610e8a57d9a5b959d3b");
    // Streaming in odd chunks == one-shot (buffer path);
    // the source selftest's 0..200 sequence, in 7-byte chunks.
    let data: Vec<u8> = (0..200u8).collect();
    let mut h = Sha1::new();
    for chunk in data.chunks(7) { h.update(chunk); }
    check("streaming-7byte-chunks", h.finalize() == hash(&data));
    check("seq200", hex(&hash(&data)) ==
        "54d11e99127d159799dbce10f51a75e697780478");
    let mut h = Sha1::new();
    h.update(b""); h.update(b"abc"); h.update(b"");
    check("streaming-empty-updates", h.finalize() == hash(b"abc"));
    // FIPS million-a (streamed; the source selftest skipped
    // it for speed, here it is cheap enough to keep).
    let mut h = Sha1::new();
    for _ in 0..1000 { h.update(&[b'a'; 1000]); }
    check("million-a", hex(&h.finalize()) ==
        "34aa973cd4c4daa4f61eeb2bdbad27316534016f");
    println!("{pass} passed");
}
