// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// fixtures are hand-built below from the TOKT v1 table
// layout in the source header (magic "TOKT" u32, version
// u32 = 1, n_tokens u32, n_merges u32, tokens as u32 len +
// bytes, merges as u32 left/right/merged in rank order,
// all little-endian) and expected encode/decode results
// are hand-computed BPE (start one token per byte,
// repeatedly merge the lowest-rank adjacent pair present,
// all non-overlapping occurrences at once). They encode
// as-is behaviour, findings included: pub merges empty
// after load, last duplicate byte token wins for encode
// while id_of returns the first, merged-token bytes not
// checked against their parts, unknown decode ids silently
// skipped, no pre-tokenizer or special-token handling,
// trailing table bytes ignored, mutating pub tokens after
// load desynchronising encode. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-tokenizer \
//     && timeout 60 /tmp/diff-tokenizer
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;

static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check {
    ($name:expr, $cond:expr) => {
        if $cond {
            unsafe { PASS += 1 }
        } else {
            unsafe { FAIL += 1 }
            println!("FAIL {}", $name);
        }
    };
}

// ---- independent fixture builder (TOKT layout, by hand) ----
fn table(tokens: &[&[u8]], merges: &[(u32, u32, u32)]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"TOKT");
    v.extend_from_slice(&1u32.to_le_bytes());
    v.extend_from_slice(&(tokens.len() as u32).to_le_bytes());
    v.extend_from_slice(&(merges.len() as u32).to_le_bytes());
    for t in tokens {
        v.extend_from_slice(&(t.len() as u32).to_le_bytes());
        v.extend_from_slice(t);
    }
    for (a, b, out) in merges {
        v.extend_from_slice(&a.to_le_bytes());
        v.extend_from_slice(&b.to_le_bytes());
        v.extend_from_slice(&out.to_le_bytes());
    }
    v
}
fn load_ok(tokens: &[&[u8]], merges: &[(u32, u32, u32)]) -> Tokenizer {
    Tokenizer::load(&table(tokens, merges)).unwrap()
}

fn main() {
    // ---- malformed tables: exact error strings ----
    check!("empty", Tokenizer::load(&[]).err() == Some("table too short for magic"));
    check!("3-bytes", Tokenizer::load(b"TOK").err() == Some("table too short for magic"));
    check!("bad-magic", Tokenizer::load(b"TOKU").err()
        == Some("bad token-table magic (want TOKT)"));
    check!("short-version", Tokenizer::load(b"TOKT").err()
        == Some("table too short for version"));
    let mut v = table(&[], &[]);
    v[4..8].copy_from_slice(&2u32.to_le_bytes());
    check!("version-2", Tokenizer::load(&v).err()
        == Some("unsupported token-table version (want 1)"));
    check!("short-counts", Tokenizer::load(&table(&[], &[])[..12]).err()
        == Some("table too short for count"));
    let mut v = table(&[], &[]);
    v[8..12].copy_from_slice(&1_000_001u32.to_le_bytes());
    check!("tokens-1000001-absurd", Tokenizer::load(&v).err()
        == Some("token/merge count absurd"));
    let mut v = table(&[], &[]);
    v[12..16].copy_from_slice(&1_000_001u32.to_le_bytes());
    check!("merges-1000001-absurd", Tokenizer::load(&v).err()
        == Some("token/merge count absurd"));
    // at the cap the count is accepted and the (missing)
    // first token is what errors
    let mut v = table(&[], &[]);
    v[8..12].copy_from_slice(&1_000_000u32.to_le_bytes());
    check!("tokens-1000000-truncated-not-absurd", Tokenizer::load(&v).err()
        == Some("truncated token"));
    check!("truncated-token-len-field",
        Tokenizer::load(&table(&[b"a"], &[])[..18]).err() == Some("truncated token"));
    let mut v = table(&[b"abc"], &[]);
    v.truncate(v.len() - 1);
    check!("truncated-token-bytes", Tokenizer::load(&v).err()
        == Some("truncated token bytes"));
    // a token over 1024 bytes gets the same message even
    // when all its bytes are present (finding)
    let big = vec![b'x'; 1025];
    check!("token-1025-bytes-same-error",
        Tokenizer::load(&table(&[&big], &[])).err() == Some("truncated token bytes"));
    let big = vec![b'x'; 1024];
    check!("token-1024-bytes-ok", Tokenizer::load(&table(&[&big], &[])).is_ok());
    let mut v = table(&[b"a", b"b", b"ab"], &[(0, 1, 2)]);
    v.truncate(v.len() - 4);
    check!("truncated-merge", Tokenizer::load(&v).err() == Some("truncated merge"));
    check!("merge-left-oob", Tokenizer::load(&table(&[b"a", b"b"], &[(2, 1, 0)])).err()
        == Some("merge references a token id out of range"));
    check!("merge-right-oob", Tokenizer::load(&table(&[b"a", b"b"], &[(0, 2, 0)])).err()
        == Some("merge references a token id out of range"));
    check!("merge-out-oob", Tokenizer::load(&table(&[b"a", b"b"], &[(0, 1, 2)])).err()
        == Some("merge references a token id out of range"));
    // trailing bytes after the merges are ignored (finding)
    let mut v = table(&[b"a"], &[]);
    v.extend_from_slice(b"garbage");
    check!("trailing-bytes-ignored", Tokenizer::load(&v).is_ok());

    // ---- empty table ----
    let t = load_ok(&[], &[]);
    check!("empty-table", t.tokens.is_empty() && t.merges.is_empty());
    check!("empty-encode-empty", t.encode(b"") == Ok(vec![]));
    check!("empty-encode-byte-errors", t.encode(b"a").err()
        == Some("byte has no single-byte token in the table"));
    check!("empty-decode", t.decode(&[]) == "" && t.decode(&[0, 99]) == "");
    check!("empty-id-of", t.id_of(b"a").is_none() && t.id_of(b"").is_none());

    // ---- basic byte table, no merges ----
    let t = load_ok(&[b"a", b"b", b"c"], &[]);
    check!("basic-encode", t.encode(b"cba") == Ok(vec![2, 1, 0]));
    check!("basic-decode", t.decode(&[2, 1, 0]) == "cba");
    check!("basic-id-of", t.id_of(b"b") == Some(1) && t.id_of(b"ab").is_none()
        && t.id_of(b"").is_none());
    check!("unknown-byte-errors", t.encode(b"abz").err()
        == Some("byte has no single-byte token in the table"));
    // pub merges is cleared by load even when the file had
    // merges (finding); tokens are preserved
    let t = load_ok(&[b"a", b"b", b"ab"], &[(0, 1, 2)]);
    check!("merges-cleared-after-load", t.merges.is_empty() && t.tokens.len() == 3);
    check!("single-merge", t.encode(b"ab") == Ok(vec![2])
        && t.encode(b"aab") == Ok(vec![0, 2]) && t.encode(b"aba") == Ok(vec![2, 0]));

    // ---- rank order beats position ----
    // tokens 0:a 1:b 2:c 3:ab 4:bc 5:abc
    // merges rank0 (b,c)->bc, rank1 (a,b)->ab, rank2 (a,bc)->abc
    // "abc": lowest rank present is (b,c), so a+bc, then abc.
    // Left-to-right greedy would give ab+c and stop.
    let t = load_ok(&[b"a", b"b", b"c", b"ab", b"bc", b"abc"],
        &[(1, 2, 4), (0, 1, 3), (0, 4, 5)]);
    check!("rank-beats-position", t.encode(b"abc") == Ok(vec![5]));
    check!("rank-partials", t.encode(b"ab") == Ok(vec![3])
        && t.encode(b"bc") == Ok(vec![4]) && t.encode(b"aabc") == Ok(vec![0, 5]));
    // chained merges: (a,b)->ab then (ab,c)->abc
    let t = load_ok(&[b"a", b"b", b"c", b"ab", b"abc"], &[(0, 1, 3), (3, 2, 4)]);
    check!("chained-merges", t.encode(b"abc") == Ok(vec![4])
        && t.encode(b"abcabc") == Ok(vec![4, 4]));
    // all non-overlapping occurrences merge in one pass,
    // left to right: aaa -> [aa, a], aaaa -> [aa, aa] -> [aaaa]
    let t = load_ok(&[b"a", b"aa", b"aaaa"], &[(0, 0, 1), (1, 1, 2)]);
    check!("all-occurrences-one-pass", t.encode(b"aaa") == Ok(vec![1, 0])
        && t.encode(b"aaaa") == Ok(vec![2]) && t.encode(b"aaaaa") == Ok(vec![2, 0])
        && t.encode(b"aaaaaaaa") == Ok(vec![2, 2]));
    // textbook-ish: l o w e r, lo, low, lower
    // merges (l,o)->lo rank0, (lo,w)->low rank1, (low,e)->lowe
    // rank2, (lowe,r)->lower rank3; "lower" -> [lower],
    // "low" -> [low], "lowe" -> [lowe]
    let t = load_ok(&[b"l", b"o", b"w", b"e", b"r", b"lo", b"low", b"lowe", b"lower"],
        &[(0, 1, 5), (5, 2, 6), (6, 3, 7), (7, 4, 8)]);
    check!("textbook-bpe", t.encode(b"lower") == Ok(vec![8])
        && t.encode(b"low") == Ok(vec![6]) && t.encode(b"lowe") == Ok(vec![7])
        && t.decode(&[8]) == "lower");
    // long input, doubling merges: 64 a's -> one token
    let t = load_ok(&[b"a", b"aa", b"aaaa", b"aaaaaaaa",
        b"aaaaaaaaaaaaaaaa", b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        &[b'a'; 64]], &[(0, 0, 1), (1, 1, 2), (2, 2, 3), (3, 3, 4), (4, 4, 5), (5, 5, 6)]);
    check!("doubling-64", t.encode(&[b'a'; 64]) == Ok(vec![6]));
    check!("doubling-63", t.encode(&[b'a'; 63]) == Ok(vec![5, 4, 3, 2, 1, 0]));
    // merge whose output is its own left input still
    // terminates (each pass shrinks the symbol count)
    let t = load_ok(&[b"a", b"b"], &[(0, 1, 0)]);
    check!("merge-output-is-left", t.encode(b"ab") == Ok(vec![0])
        && t.encode(b"abb") == Ok(vec![0]) && t.encode(b"bab") == Ok(vec![1, 0]));

    // ---- duplicate entries (findings) ----
    // duplicate merge pair: lowest rank wins, later dropped
    let t = load_ok(&[b"a", b"b", b"ab", b"XY"], &[(0, 1, 2), (0, 1, 3)]);
    check!("duplicate-merge-first-wins", t.encode(b"ab") == Ok(vec![2]));
    // duplicate single-byte tokens: encode uses the LAST id,
    // id_of returns the FIRST
    let t = load_ok(&[b"a", b"b", b"a"], &[]);
    check!("duplicate-byte-last-wins-encode", t.encode(b"a") == Ok(vec![2]));
    check!("duplicate-byte-first-wins-id-of", t.id_of(b"a") == Some(0));
    check!("duplicate-byte-both-decode", t.decode(&[0]) == "a" && t.decode(&[2]) == "a");

    // ---- inconsistent tables are accepted (findings) ----
    // merged token bytes need not be left++right
    let t = load_ok(&[b"a", b"b", b"ZZ"], &[(0, 1, 2)]);
    check!("merged-bytes-unchecked", t.encode(b"ab") == Ok(vec![2])
        && t.decode(&t.encode(b"ab").unwrap()) == "ZZ");
    // empty tokens allowed; merge into an empty token
    let t = load_ok(&[b"a", b"b", b""], &[(0, 1, 2)]);
    check!("empty-token", t.id_of(b"") == Some(2) && t.encode(b"ab") == Ok(vec![2])
        && t.decode(&[2]) == "");
    // token bytes are arbitrary, not UTF-8 checked at load
    let t = load_ok(&[&[0xFF], &[0xFE]], &[]);
    check!("non-utf8-token-bytes-load", t.tokens.len() == 2);
    check!("non-utf8-decode-lossy", t.decode(&[0]) == "\u{FFFD}");
    check!("non-utf8-encode-by-byte", t.encode(&[0xFF, 0xFE]) == Ok(vec![0, 1]));

    // ---- decode quirks ----
    let t = load_ok(&[b"a", b"b"], &[]);
    check!("decode-unknown-ids-skipped", t.decode(&[0, 99, 1, u32::MAX]) == "ab");
    check!("decode-repeated", t.decode(&[1, 1, 0]) == "bba");
    // a UTF-8 character split across tokens decodes cleanly
    // (bytes are concatenated before lossy conversion)
    let t = load_ok(&[&[0xC3], &[0xA9]], &[]);
    check!("decode-split-utf8", t.decode(&[0, 1]) == "é");
    check!("decode-lone-half-lossy", t.decode(&[0]) == "\u{FFFD}"
        && t.decode(&[1]) == "\u{FFFD}");

    // ---- byte fallback over the full byte range ----
    let all: Vec<Vec<u8>> = (0..256u32).map(|i| vec![i as u8]).collect();
    let refs: Vec<&[u8]> = all.iter().map(|v| v.as_slice()).collect();
    let t = load_ok(&refs, &[]);
    let bytes: Vec<u8> = (0..256u32).map(|i| i as u8).collect();
    check!("byte-fallback-all-256",
        t.encode(&bytes) == Ok((0..256u32).collect::<Vec<_>>()));
    check!("byte-fallback-utf8", t.encode("é".as_bytes()) == Ok(vec![0xC3, 0xA9])
        && t.decode(&[0xC3, 0xA9]) == "é");

    // ---- no pre-tokenizer, no special tokens ----
    // merges apply across the space
    let t = load_ok(&[b" ", b"a", b" a"], &[(0, 1, 2)]);
    check!("merge-across-space", t.encode(b" a") == Ok(vec![2])
        && t.encode(b"a a") == Ok(vec![1, 2]));
    // a special token in the table is only reachable via
    // id_of; encode goes byte by byte
    let t = load_ok(&[b"<", b"|", b"i", b"m", b"_", b"s", b"t", b"a", b"r", b">",
        b"<|im_start|>"], &[]);
    check!("special-token-id-of", t.id_of(b"<|im_start|>") == Some(10));
    check!("special-token-not-encoded",
        t.encode(b"<|im_start|>") == Ok(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 6, 1, 9]));

    // ---- mutating pub tokens desynchronises (finding) ----
    let mut t = load_ok(&[b"a", b"b", b"ab"], &[(0, 1, 2)]);
    t.tokens.push(b"z".to_vec());
    check!("pushed-token-id-of-and-decode", t.id_of(b"z") == Some(3)
        && t.decode(&[3]) == "z");
    check!("pushed-token-encode-still-errors", t.encode(b"z").err()
        == Some("byte has no single-byte token in the table"));
    t.tokens.truncate(1);
    check!("truncated-tokens-encode-unchanged", t.encode(b"ab") == Ok(vec![2]));
    check!("truncated-tokens-decode-skips", t.decode(&[2]) == "");

    // ---- round trip on a consistent table ----
    let t = load_ok(&[b"t", b"h", b"e", b" ", b"c", b"a", b"th", b"the", b"ca", b"cat"],
        &[(0, 1, 6), (6, 2, 7), (4, 5, 8), (8, 0, 9)]);
    // "the cat": th+e -> the; ca+t -> cat; space untouched
    check!("roundtrip-encode", t.encode(b"the cat") == Ok(vec![7, 3, 9]));
    check!("roundtrip-decode",
        t.decode(&t.encode(b"the cat the").unwrap()) == "the cat the");

    println!("tokenizer: {}/{} passed", unsafe { std::ptr::addr_of!(PASS).read() }, unsafe { std::ptr::addr_of!(PASS).read() + std::ptr::addr_of!(FAIL).read() });
    if unsafe { std::ptr::addr_of!(FAIL).read() } > 0 { std::process::exit(1); }
}
