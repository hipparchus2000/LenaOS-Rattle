// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// vectors are FIPS 180-4 / RFC 4231 known answers, cross-
// checked 19 Dec 2026 against Python hashlib/hmac (indepen-
// dent implementation), NOT yet run against this translation
// (next VM session). Reproduce then:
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
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    // The source init() self-test vector.
    check("abc", hex(&hash(b"abc")) ==
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    check("fips-56byte", hex(&hash(
        b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")) ==
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    // Padding boundaries: 55 (fits), 56 (spills), 64, 65.
    check("a55", hex(&hash(&[b'a'; 55])) ==
        "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318");
    check("a56", hex(&hash(&[b'a'; 56])) ==
        "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a");
    check("a64", hex(&hash(&[b'a'; 64])) ==
        "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb");
    check("a65", hex(&hash(&[b'a'; 65])) ==
        "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0");
    // Streaming in awkward chunks == one-shot (buffer path).
    let data = [b'x'; 200];
    let mut h = Sha256::new();
    for chunk in data.chunks(7) { h.update(chunk); }
    check("streaming-7byte-chunks", h.finalize() == hash(&data));
    let mut h = Sha256::new();
    h.update(b""); h.update(b"abc"); h.update(b"");
    check("streaming-empty-updates", h.finalize() == hash(b"abc"));
    // FIPS million-a (streamed, so no big buffer needed).
    let mut h = Sha256::new();
    for _ in 0..1000 { h.update(&[b'a'; 1000]); }
    check("million-a", hex(&h.finalize()) ==
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    // RFC 4231 HMAC cases 1 and 6 (long key hashed first).
    check("hmac-rfc4231-1", hex(&hmac(&[0x0b; 20], b"Hi There")) ==
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
    check("hmac-rfc4231-6-long-key", hex(&hmac(&[0xaa; 131],
        b"Test Using Larger Than Block-Size Key - Hash Key First")) ==
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54");
    check("hmac-empty-key-data", hmac(b"", b"") == hmac(&[0u8; 64], b""));
    println!("{pass} passed");
}
