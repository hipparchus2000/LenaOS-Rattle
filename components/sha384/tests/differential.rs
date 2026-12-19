// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// vectors are FIPS 180-4 known answers for BOTH hashes the
// source module carries (SHA-384 via `hash`, SHA-512 via
// `hash512`), cross-checked 19 Dec 2026 against Python
// hashlib (independent implementation), NOT yet run against
// this translation (no rustc on this machine; compile
// later, offline first). Reproduce then:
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
    // SHA-384 (hash): FIPS 180-4 "", "abc", 112-byte.
    check("sha384-empty", hex(&hash(b"")) ==
        "38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1da274edebfe76f65fbd51ad2f14898b95b");
    check("sha384-abc", hex(&hash(b"abc")) ==
        "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7");
    check("sha384-fips-112byte", hex(&hash(
        b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu")) ==
        "09330c33f71147e83d192fc782cd1b4753111b173b3b05d22fa08086e3b0f712fcc7c71a557e2db966c3e9fa91746039");
    // Padding boundaries for the 128-byte block: 111 (fits:
    // 111+1+16=128), 112 (spills), 127/128/129.
    check("sha384-a111", hex(&hash(&[b'a'; 111])) ==
        "3c37955051cb5c3026f94d551d5b5e2ac38d572ae4e07172085fed81f8466b8f90dc23a8ffcdea0b8d8e58e8fdacc80a");
    check("sha384-a112", hex(&hash(&[b'a'; 112])) ==
        "187d4e07cb306103c69967bf544d0dfbe9042577599c73c330abc0cb64c61236d5ed565ee19119d8c31779a38f791fcd");
    check("sha384-a127", hex(&hash(&[b'a'; 127])) ==
        "9bd06b1763c2cf7aef40e795dc65bc96d59c41b537f3ad72ebdefd485476b5717c1aeb37c327fe9c1831b12b9efd08ae");
    check("sha384-a128", hex(&hash(&[b'a'; 128])) ==
        "edb12730a366098b3b2beac75a3bef1b0969b15c48e2163c23d96994f8d1bef760c7e27f3c464d3829f56c0d53808b0b");
    check("sha384-a129", hex(&hash(&[b'a'; 129])) ==
        "39b6f5a7b0e781dbc419f72e49b30eaac10f2c98c4403bc610da31067fd1b48f324138c8615d2b496d08d73d5e865326");
    // Streaming in awkward chunks == one-shot (buffer path).
    let data = [b'x'; 300];
    let mut h = Sha384::new();
    for chunk in data.chunks(7) { h.update(chunk); }
    check("sha384-streaming-7byte-chunks", h.finalize() == hash(&data));
    let mut h = Sha384::new();
    h.update(b""); h.update(b"abc"); h.update(b"");
    check("sha384-streaming-empty-updates", h.finalize() == hash(b"abc"));
    // FIPS million-a (streamed, so no big buffer needed).
    let mut h = Sha384::new();
    for _ in 0..1000 { h.update(&[b'a'; 1000]); }
    check("sha384-million-a", hex(&h.finalize()) ==
        "9d0e1809716474cb086e834e310a4a1ced149e9c00f248527972cec5704c2a5b07b8b3dc38ecc4ebae97ddd87f3d8985");
    // SHA-512 (hash512): FIPS 180-4 "", "abc", 112-byte,
    // one padding boundary, million-a, streaming.
    check("sha512-empty", hex(&hash512(b"")) ==
        "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e");
    check("sha512-abc", hex(&hash512(b"abc")) ==
        "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
    check("sha512-fips-112byte", hex(&hash512(
        b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu")) ==
        "8e959b75dae313da8cf4f72814fc143f8f7779c6eb9f7fa17299aeadb6889018501d289e4900f7e4331b99dec4b5433ac7d329eeb6dd26545e96e55b874be909");
    check("sha512-a112", hex(&hash512(&[b'a'; 112])) ==
        "c01d080efd492776a1c43bd23dd99d0a2e626d481e16782e75d54c2503b5dc32bd05f0f1ba33e568b88fd2d970929b719ecbb152f58f130a407c8830604b70ca");
    let mut h = Sha512::new();
    for chunk in data.chunks(7) { h.update(chunk); }
    check("sha512-streaming-7byte-chunks", h.finalize() == hash512(&data));
    let mut h = Sha512::new();
    for _ in 0..1000 { h.update(&[b'a'; 1000]); }
    check("sha512-million-a", hex(&h.finalize()) ==
        "e718483d0ce769644e2e42c7bc15b4638e1f98b13b2044285632a803afa973ebde0ff244877ea60a4cb0432ce577c31beb009c5c2c49aa2e4eadb217ad8cc09b");
    // SHA-384 is not a truncation of SHA-512 (different IV):
    // guard against the wrapper silently using H512.
    check("sha384-not-truncated-sha512",
        hash(b"abc")[..] != hash512(b"abc")[..DIGEST_SIZE]);
    println!("{pass} passed");
}
