// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// adapted strip (round 22): also drop #[unconfined],
// ', Drop)'/' + Drop'/' + Unconditional', and unwrap
// std Mutex lock() where the host stub uses it directly.
// fixtures are hand-built below from the GGUF v3 layout
// (ggml docs/gguf.md: 24-byte header magic "GGUF" + version
// u32 + tensor_count u64 + metadata_kv_count u64, metadata
// key string u64-len+bytes then value_type u32 then value,
// tensor infos name/n_dimensions u32/dims u64[]/type u32/
// offset u64, tensor data at the general.alignment boundary,
// default 32; value types 0 UINT8 .. 12 FLOAT64 as in the
// source header). Expected values are hand-computed from
// that layout and encode as-is behaviour, findings included:
// alignment 7 and u64::MAX accepted, get_u32 truncating,
// bool byte 2 = true, length-0 arrays of unknown element
// type accepted, skipped string arrays not UTF-8-checked,
// capture keyed by name+element-type only, the 16 MiB
// tensor-name cap still applying in 64 MiB capture mode.
// NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-gguf \
//     && timeout 60 /tmp/diff-gguf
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

// ---- independent fixture builder (spec layout, by hand) ----
fn put_str(v: &mut Vec<u8>, s: &[u8]) {
    v.extend_from_slice(&(s.len() as u64).to_le_bytes());
    v.extend_from_slice(s);
}
fn header(tensors: u64, kv: u64) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"GGUF");
    v.extend_from_slice(&3u32.to_le_bytes());
    v.extend_from_slice(&tensors.to_le_bytes());
    v.extend_from_slice(&kv.to_le_bytes());
    v
}
fn meta(v: &mut Vec<u8>, key: &str, ty: u32, payload: &[u8]) {
    put_str(v, key.as_bytes());
    v.extend_from_slice(&ty.to_le_bytes());
    v.extend_from_slice(payload);
}
fn meta_u32(v: &mut Vec<u8>, key: &str, x: u32) { meta(v, key, 4, &x.to_le_bytes()) }
fn meta_str(v: &mut Vec<u8>, key: &str, s: &str) {
    let mut p = Vec::new();
    put_str(&mut p, s.as_bytes());
    meta(v, key, 8, &p);
}
fn meta_array(v: &mut Vec<u8>, key: &str, elem: u32, elems: &[u8], count: u64) {
    let mut p = Vec::new();
    p.extend_from_slice(&elem.to_le_bytes());
    p.extend_from_slice(&count.to_le_bytes());
    p.extend_from_slice(elems);
    meta(v, key, 9, &p);
}
fn str_array_payload(strs: &[&[u8]]) -> Vec<u8> {
    let mut p = Vec::new();
    for s in strs { put_str(&mut p, s); }
    p
}
fn tensor(v: &mut Vec<u8>, name: &str, dims: &[u64], ty: u32, off: u64) {
    put_str(v, name.as_bytes());
    v.extend_from_slice(&(dims.len() as u32).to_le_bytes());
    for d in dims { v.extend_from_slice(&d.to_le_bytes()); }
    v.extend_from_slice(&ty.to_le_bytes());
    v.extend_from_slice(&off.to_le_bytes());
}
fn err(data: &[u8]) -> Option<GgufError> { parse(data).err() }
fn uint(f: &GgufFile, k: &str) -> Option<u64> {
    match f.get(k) { Some(MetaValue::Uint(x)) => Some(*x), _ => None }
}
fn int(f: &GgufFile, k: &str) -> Option<i64> {
    match f.get(k) { Some(MetaValue::Int(x)) => Some(*x), _ => None }
}
fn float(f: &GgufFile, k: &str) -> Option<f64> {
    match f.get(k) { Some(MetaValue::Float(x)) => Some(*x), _ => None }
}

fn main() {
    // ---- header basics and malformed headers ----
    check!("empty-truncated", err(&[]) == Some(GgufError::Truncated));
    check!("3-bytes-truncated", err(b"GGU") == Some(GgufError::Truncated));
    check!("bad-magic-only-4-bytes", err(b"GGUX") == Some(GgufError::BadMagic));
    check!("bad-magic-lowercase", err(b"gguf") == Some(GgufError::BadMagic));
    let mut v = header(0, 0);
    v[4..8].copy_from_slice(&2u32.to_le_bytes());
    check!("version-2", err(&v) == Some(GgufError::UnsupportedVersion));
    v[4..8].copy_from_slice(&4u32.to_le_bytes());
    check!("version-4", err(&v) == Some(GgufError::UnsupportedVersion));
    // version is checked before the counts
    let mut v = header(u64::MAX, u64::MAX);
    v[4..8].copy_from_slice(&2u32.to_le_bytes());
    check!("version-before-counts", err(&v) == Some(GgufError::UnsupportedVersion));
    check!("truncated-after-version", err(&header(0, 0)[..8]) == Some(GgufError::Truncated));
    check!("truncated-in-counts", err(&header(0, 0)[..20]) == Some(GgufError::Truncated));
    let f = parse(&header(0, 0)).unwrap();
    check!("empty-file-ok", f.version == 3 && f.metadata.is_empty() && f.tensors.is_empty());
    check!("empty-default-alignment", f.alignment == 32);
    check!("empty-data-offset-24-to-32", f.data_offset == 32);
    check!("empty-total-bytes", f.total_tensor_bytes() == Some(0));
    check!("count-tensors-100001", err(&header(100_001, 0)) == Some(GgufError::CountTooLarge));
    check!("count-kv-100001", err(&header(0, 100_001)) == Some(GgufError::CountTooLarge));
    check!("count-kv-100000-truncated-not-capped",
        err(&header(0, 100_000)) == Some(GgufError::Truncated));
    check!("count-tensors-100000-truncated-not-capped",
        err(&header(100_000, 0)) == Some(GgufError::Truncated));
    let mut v = header(0, 0);
    v.extend_from_slice(b"trailing garbage, ignored");
    check!("trailing-bytes-ignored", parse(&v).is_ok());

    // ---- every scalar metadata type ----
    let mut v = header(0, 13);
    meta(&mut v, "u8", 0, &[200]);
    meta(&mut v, "i8", 1, &[(-5i8) as u8]);
    meta(&mut v, "u16", 2, &60000u16.to_le_bytes());
    meta(&mut v, "i16", 3, &(-30000i16).to_le_bytes());
    meta_u32(&mut v, "u32", 4_000_000_000);
    meta(&mut v, "i32", 5, &(-2_000_000_000i32).to_le_bytes());
    meta(&mut v, "f32", 6, &1.5f32.to_le_bytes());
    meta(&mut v, "bool0", 7, &[0]);
    meta(&mut v, "bool2", 7, &[2]); // finding: any nonzero byte is true
    meta_str(&mut v, "str", "hello");
    meta(&mut v, "u64", 10, &u64::MAX.to_le_bytes());
    meta(&mut v, "i64", 11, &i64::MIN.to_le_bytes());
    meta(&mut v, "f64", 12, &(-0.25f64).to_le_bytes());
    let f = parse(&v).unwrap();
    check!("scalar-count-order", f.metadata.len() == 13 && f.metadata[0].0 == "u8"
        && f.metadata[12].0 == "f64");
    check!("scalar-uints", uint(&f, "u8") == Some(200) && uint(&f, "u16") == Some(60000)
        && uint(&f, "u32") == Some(4_000_000_000) && uint(&f, "u64") == Some(u64::MAX));
    check!("scalar-ints-sign-extended", int(&f, "i8") == Some(-5)
        && int(&f, "i16") == Some(-30000) && int(&f, "i32") == Some(-2_000_000_000)
        && int(&f, "i64") == Some(i64::MIN));
    check!("scalar-floats", float(&f, "f32") == Some(1.5) && float(&f, "f64") == Some(-0.25));
    check!("scalar-bools-nonzero-true",
        matches!(f.get("bool0"), Some(MetaValue::Bool(false)))
        && matches!(f.get("bool2"), Some(MetaValue::Bool(true))));
    check!("scalar-string", f.get_string("str") == Some("hello"));
    check!("get-missing", f.get("nope").is_none() && f.get_u32("nope").is_none()
        && f.get_string("nope").is_none());
    check!("get-wrong-type", f.get_u32("str").is_none() && f.get_string("u32").is_none()
        && f.get_u32("i32").is_none());
    // f32 NaN / -0 widen to f64 as-is
    let mut v = header(0, 2);
    meta(&mut v, "nan", 6, &f32::NAN.to_le_bytes());
    meta(&mut v, "negzero", 6, &(-0.0f32).to_le_bytes());
    let f = parse(&v).unwrap();
    check!("f32-nan-negzero", float(&f, "nan").map(|x| x.is_nan()) == Some(true)
        && float(&f, "negzero").map(|x| x == 0.0 && x.is_sign_negative()) == Some(true));

    // duplicate keys: first wins everywhere
    let mut v = header(0, 2);
    meta_u32(&mut v, "dup", 111);
    meta_u32(&mut v, "dup", 222);
    let f = parse(&v).unwrap();
    check!("duplicate-key-first-wins", uint(&f, "dup") == Some(111) && f.metadata.len() == 2);
    // get_u32 truncation finding
    let mut v = header(0, 1);
    meta(&mut v, "big", 10, &0x1_0000_0005u64.to_le_bytes());
    let f = parse(&v).unwrap();
    check!("get-u32-truncates", f.get_u32("big") == Some(5));
    // empty key is fine
    let mut v = header(0, 1);
    meta_u32(&mut v, "", 7);
    check!("empty-key", uint(&parse(&v).unwrap(), "") == Some(7));

    // ---- malformed metadata ----
    let mut v = header(0, 1);
    meta(&mut v, "x", 13, &[]);
    check!("value-type-13", err(&v) == Some(GgufError::BadValueType));
    let mut v = header(0, 1);
    meta(&mut v, "x", 99, &[]);
    check!("value-type-99", err(&v) == Some(GgufError::BadValueType));
    let mut v = header(0, 1);
    put_str(&mut v, &[0xFF, 0xFE]);
    v.extend_from_slice(&4u32.to_le_bytes());
    v.extend_from_slice(&1u32.to_le_bytes());
    check!("key-bad-utf8", err(&v) == Some(GgufError::BadUtf8));
    let mut v = header(0, 1);
    let mut p = Vec::new();
    put_str(&mut p, &[0xC3, 0x28]);
    meta(&mut v, "x", 8, &p);
    check!("string-value-bad-utf8", err(&v) == Some(GgufError::BadUtf8));
    let mut v = header(0, 1);
    meta(&mut v, "x", 4, &[1, 2]); // u32 payload cut short
    check!("value-truncated", err(&v) == Some(GgufError::Truncated));
    // string length cap: checked before the bytes are read
    let mut v = header(0, 1);
    put_str(&mut v, b"x");
    v.extend_from_slice(&8u32.to_le_bytes());
    v.extend_from_slice(&1_000_001u64.to_le_bytes());
    check!("string-len-1000001-capped", err(&v) == Some(GgufError::CountTooLarge));
    let mut v = header(0, 1);
    meta_str(&mut v, "x", &"a".repeat(1_000_000));
    check!("string-len-1000000-ok",
        parse(&v).map(|f| f.get_string("x").map(|s| s.len())) == Ok(Some(1_000_000)));

    // ---- arrays: counted, not stored (capture off) ----
    let cases: [(u32, Vec<u8>); 11] = [
        (0, vec![1, 2]), (1, vec![1, 2]), (7, vec![0, 1]),
        (2, [1u16, 2].iter().flat_map(|x| x.to_le_bytes()).collect()),
        (3, [1i16, 2].iter().flat_map(|x| x.to_le_bytes()).collect()),
        (4, [1u32, 2].iter().flat_map(|x| x.to_le_bytes()).collect()),
        (5, [1i32, 2].iter().flat_map(|x| x.to_le_bytes()).collect()),
        (6, [1.0f32, 2.0].iter().flat_map(|x| x.to_le_bytes()).collect()),
        (10, [1u64, 2].iter().flat_map(|x| x.to_le_bytes()).collect()),
        (11, [1i64, 2].iter().flat_map(|x| x.to_le_bytes()).collect()),
        (12, [1.0f64, 2.0].iter().flat_map(|x| x.to_le_bytes()).collect()),
    ];
    for (elem, payload) in &cases {
        let mut v = header(0, 1);
        meta_array(&mut v, "arr", *elem, payload, 2);
        let ok = matches!(parse(&v).map(|f| f.metadata[0].1.clone()),
            Ok(MetaValue::Array { elem_type, len }) if elem_type == *elem && len == 2);
        check!(&format!("array-elem-{}-counted", elem), ok);
    }
    let mut v = header(0, 1);
    meta_array(&mut v, "arr", 8, &str_array_payload(&[b"one", b"two!"]), 2);
    check!("array-strings-counted", matches!(parse(&v).unwrap().get("arr"),
        Some(MetaValue::Array { elem_type: 8, len: 2 })));
    // skipped string elements are not UTF-8 validated (finding)
    let mut v = header(0, 1);
    meta_array(&mut v, "arr", 8, &str_array_payload(&[&[0xFF], &[0xFE, 0xFD]]), 2);
    check!("array-skipped-strings-not-utf8-checked", parse(&v).is_ok());
    // ...but their length cap still applies
    let mut v = header(0, 1);
    let mut p = Vec::new();
    p.extend_from_slice(&1_000_001u64.to_le_bytes());
    meta_array(&mut v, "arr", 8, &p, 1);
    check!("array-skipped-string-len-capped", err(&v) == Some(GgufError::CountTooLarge));
    // element type only checked per element (finding)
    for elem in [9u32, 99] {
        let mut v = header(0, 1);
        meta_array(&mut v, "arr", elem, &[], 0);
        check!(&format!("array-elem-{}-len0-accepted", elem), parse(&v).is_ok());
        let mut v = header(0, 1);
        meta_array(&mut v, "arr", elem, &[0; 8], 1);
        check!(&format!("array-elem-{}-len1-bad-type", elem),
            err(&v) == Some(GgufError::BadValueType));
    }
    let mut v = header(0, 1);
    meta_array(&mut v, "arr", 0, &[], 10_000_001);
    check!("array-len-10000001-capped", err(&v) == Some(GgufError::CountTooLarge));
    let mut v = header(0, 1);
    meta_array(&mut v, "arr", 0, &[1], 10_000_000);
    check!("array-len-10000000-truncated", err(&v) == Some(GgufError::Truncated));
    let mut v = header(0, 1);
    meta_array(&mut v, "arr", 4, &[1, 2, 3], 1);
    check!("array-element-truncated", err(&v) == Some(GgufError::Truncated));

    // ---- capture mode ----
    let build = |key: &str, elem: u32, payload: &[u8], count: u64| {
        let mut v = header(0, 1);
        meta_array(&mut v, key, elem, payload, count);
        v
    };
    let v = build("tokenizer.ggml.tokens", 8, &str_array_payload(&[b"<unk>", b"hi"]), 2);
    check!("capture-off-tokens-counted",
        matches!(parse(&v).unwrap().get("tokenizer.ggml.tokens"),
            Some(MetaValue::Array { elem_type: 8, len: 2 })));
    let f = parse_from_opts(&mut SliceSource::new(&v), true).unwrap();
    check!("capture-on-tokens-strarray",
        matches!(f.get("tokenizer.ggml.tokens"),
            Some(MetaValue::StrArray(s)) if s == &vec!["<unk>".to_string(), "hi".to_string()]));
    let ints: Vec<u8> = [5u32, 4_000_000_000].iter().flat_map(|x| x.to_le_bytes()).collect();
    let v = build("stt.whisper.suppress_tokens", 4, &ints, 2);
    let f = parse_from_opts(&mut SliceSource::new(&v), true).unwrap();
    check!("capture-suppress-u32-intarray",
        matches!(f.get("stt.whisper.suppress_tokens"),
            Some(MetaValue::IntArray(a)) if a == &vec![5i64, 4_000_000_000]));
    let ints: Vec<u8> = [-1i32, 7].iter().flat_map(|x| x.to_le_bytes()).collect();
    let v = build("stt.whisper.begin_suppress_tokens", 5, &ints, 2);
    let f = parse_from_opts(&mut SliceSource::new(&v), true).unwrap();
    check!("capture-begin-suppress-i32-intarray",
        matches!(f.get("stt.whisper.begin_suppress_tokens"),
            Some(MetaValue::IntArray(a)) if a == &vec![-1i64, 7]));
    // capture is name+element-type only (findings)
    let ints: Vec<u8> = [9u32].iter().flat_map(|x| x.to_le_bytes()).collect();
    let v = build("tokenizer.ggml.tokens", 4, &ints, 1);
    let f = parse_from_opts(&mut SliceSource::new(&v), true).unwrap();
    check!("capture-tokens-as-u32-is-intarray",
        matches!(f.get("tokenizer.ggml.tokens"), Some(MetaValue::IntArray(a)) if a == &vec![9i64]));
    let v = build("stt.whisper.suppress_tokens", 8, &str_array_payload(&[b"x"]), 1);
    let f = parse_from_opts(&mut SliceSource::new(&v), true).unwrap();
    check!("capture-suppress-as-strings-is-strarray",
        matches!(f.get("stt.whisper.suppress_tokens"), Some(MetaValue::StrArray(_))));
    let v = build("some.other.key", 8, &str_array_payload(&[b"x"]), 1);
    let f = parse_from_opts(&mut SliceSource::new(&v), true).unwrap();
    check!("capture-other-key-stays-counted",
        matches!(f.get("some.other.key"), Some(MetaValue::Array { elem_type: 8, len: 1 })));
    let v = build("tokenizer.ggml.tokens", 8, &str_array_payload(&[&[0xFF]]), 1);
    check!("capture-strings-utf8-checked",
        parse_from_opts(&mut SliceSource::new(&v), true).err() == Some(GgufError::BadUtf8));
    let v = build("tokenizer.ggml.tokens", 8, &[], 10_000_001);
    check!("capture-array-len-capped",
        parse_from_opts(&mut SliceSource::new(&v), true).err() == Some(GgufError::CountTooLarge));

    // ---- tensor table ----
    // hand-computed: 24 header + name "w" (8+1) + n_dims 4 +
    // one dim 8 + type 4 + offset 8 = 57 bytes; align 32 -> 64
    let mut v = header(1, 0);
    tensor(&mut v, "w", &[4], 0, 0);
    check!("fixture-header-len-57", v.len() == 57);
    let f = parse(&v).unwrap();
    check!("tensor-basic", f.tensors.len() == 1 && f.tensors[0].name == "w"
        && f.tensors[0].dims == vec![4] && f.tensors[0].ty == 0 && f.tensors[0].offset == 0);
    check!("tensor-data-offset-64", f.data_offset == 64);
    // dims stored innermost-first, preserved as stored
    let mut v = header(1, 0);
    tensor(&mut v, "blk.0.attn_q.weight", &[64, 128], 12, 1024);
    let f = parse(&v).unwrap();
    check!("tensor-dims-order-preserved", f.tensors[0].dims == vec![64, 128]
        && f.tensors[0].n_elements() == 8192 && f.tensors[0].offset == 1024);
    let mut v = header(2, 0);
    tensor(&mut v, "scalar", &[], 0, 0);
    tensor(&mut v, "", &[0, 5], 8, u64::MAX);
    let f = parse(&v).unwrap();
    check!("tensor-zero-dims-empty-product", f.tensors[0].n_elements() == 1
        && f.tensors[0].size_bytes() == Some(4));
    check!("tensor-zero-dim-and-huge-offset-accepted", f.tensors[1].n_elements() == 0
        && f.tensors[1].size_bytes() == Some(0) && f.tensors[1].name.is_empty());
    let mut v = header(1, 0);
    tensor(&mut v, "t", &[1; 8], 0, 0);
    check!("tensor-8-dims-ok", parse(&v).is_ok());
    let mut v = header(1, 0);
    put_str(&mut v, b"t");
    v.extend_from_slice(&9u32.to_le_bytes());
    check!("tensor-9-dims-capped", err(&v) == Some(GgufError::CountTooLarge));
    let mut v = header(1, 0);
    tensor(&mut v, "t", &[2, 2], 0, 0);
    v.truncate(v.len() - 4);
    check!("tensor-truncated", err(&v) == Some(GgufError::Truncated));
    let mut v = header(1, 0);
    put_str(&mut v, &[0xFF]);
    check!("tensor-name-bad-utf8", err(&v) == Some(GgufError::BadUtf8));
    // unknown / reserved types parse; only sizes become None
    let mut v = header(3, 0);
    tensor(&mut v, "a", &[4], 0, 0);
    tensor(&mut v, "b", &[4], 4, 16);
    tensor(&mut v, "c", &[4], 31, 32);
    let f = parse(&v).unwrap();
    check!("tensor-unknown-types-parse", f.tensors.len() == 3
        && f.tensors[1].size_bytes().is_none() && f.tensors[2].size_bytes().is_none());
    check!("total-none-if-any-unknown", f.total_tensor_bytes().is_none());

    // ---- alignment ----
    // hand-computed: 24 + key "general.alignment" (8+17) +
    // type 4 + u32 4 = 57; alignment 64 -> data_offset 64
    let mut v = header(0, 1);
    meta_u32(&mut v, "general.alignment", 64);
    check!("alignment-fixture-len-57", v.len() == 57);
    let f = parse(&v).unwrap();
    check!("alignment-64", f.alignment == 64 && f.data_offset == 64);
    let mut v = header(0, 1);
    meta_u32(&mut v, "general.alignment", 0);
    let f = parse(&v).unwrap();
    check!("alignment-0-becomes-32", f.alignment == 32 && f.data_offset == 64);
    let mut v = header(0, 1);
    meta_u32(&mut v, "general.alignment", 7);
    let f = parse(&v).unwrap();
    check!("alignment-7-accepted", f.alignment == 7 && f.data_offset == 63); // ceil(57/7)*7
    let mut v = header(0, 1);
    meta(&mut v, "general.alignment", 5, &64i32.to_le_bytes());
    check!("alignment-signed-ignored", parse(&v).unwrap().alignment == 32);
    let mut v = header(0, 1);
    meta_str(&mut v, "general.alignment", "64");
    check!("alignment-string-ignored", parse(&v).unwrap().alignment == 32);
    let mut v = header(0, 2);
    meta_u32(&mut v, "general.alignment", 64);
    meta_u32(&mut v, "general.alignment", 128);
    check!("alignment-first-duplicate-wins", parse(&v).unwrap().alignment == 64);
    let mut v = header(0, 1);
    meta(&mut v, "general.alignment", 10, &u64::MAX.to_le_bytes());
    let f = parse(&v).unwrap();
    check!("alignment-u64max-accepted", f.alignment == u64::MAX && f.data_offset == u64::MAX);
    // wrapping multiply: pos 57, alignment 2^63 -> ceil = 1,
    // 1 * 2^63 fits; alignment just under 2^64 with pos > it
    // cannot occur here since pos < alignment for huge values,
    // so the checked-mul error needs pos >= 2: use alignment
    // (2^64-1)/2+1 with a longer header is still pos<alignment.
    // The error path is unreachable from a small header; the
    // u64::MAX case above pins the reachable behaviour.

    // ---- ggml type table (llama.cpp ids, reserved 4/5) ----
    let table: [(u32, Option<(u64, u64)>, &str); 33] = [
        (0, Some((1, 4)), "F32"), (1, Some((1, 2)), "F16"),
        (2, Some((32, 18)), "Q4_0"), (3, Some((32, 20)), "Q4_1"),
        (4, None, "UNKNOWN(4)"), (5, None, "UNKNOWN(5)"),
        (6, Some((32, 22)), "Q5_0"), (7, Some((32, 24)), "Q5_1"),
        (8, Some((32, 34)), "Q8_0"), (9, Some((32, 36)), "Q8_1"),
        (10, Some((256, 84)), "Q2_K"), (11, Some((256, 110)), "Q3_K"),
        (12, Some((256, 144)), "Q4_K"), (13, Some((256, 176)), "Q5_K"),
        (14, Some((256, 210)), "Q6_K"), (15, Some((256, 292)), "Q8_K"),
        (16, Some((256, 66)), "IQ2_XXS"), (17, Some((256, 74)), "IQ2_XS"),
        (18, Some((256, 98)), "IQ3_XXS"), (19, Some((256, 50)), "IQ1_S"),
        (20, Some((32, 18)), "IQ4_NL"), (21, Some((256, 110)), "IQ3_S"),
        (22, Some((256, 82)), "IQ2_S"), (23, Some((256, 136)), "IQ4_XS"),
        (24, Some((1, 1)), "I8"), (25, Some((1, 2)), "I16"),
        (26, Some((1, 4)), "I32"), (27, Some((1, 8)), "I64"),
        (28, Some((1, 8)), "F64"), (29, Some((256, 56)), "IQ1_M"),
        (30, Some((1, 2)), "BF16"), (31, None, "UNKNOWN(31)"),
        (999, None, "UNKNOWN(999)"),
    ];
    for (ty, block, name) in table {
        check!(&format!("ggml-block-{}", ty), ggml_block(ty) == block);
        check!(&format!("ggml-name-{}", ty), ggml_type_name(ty) == name);
    }

    // ---- sizes ----
    let t = |dims: Vec<u64>, ty: u32| TensorInfo { name: "t".into(), dims, ty, offset: 0 };
    check!("n-elements", t(vec![3, 4], 0).n_elements() == 12
        && t(vec![], 0).n_elements() == 1 && t(vec![0], 0).n_elements() == 0);
    check!("n-elements-saturates", t(vec![u64::MAX, 2], 0).n_elements() == u64::MAX);
    check!("size-f32", t(vec![3], 0).size_bytes() == Some(12));
    check!("size-q4_0-block-rounding", t(vec![32], 2).size_bytes() == Some(18)
        && t(vec![33], 2).size_bytes() == Some(36) && t(vec![1], 2).size_bytes() == Some(18));
    check!("size-q6_k", t(vec![256], 14).size_bytes() == Some(210)
        && t(vec![257], 14).size_bytes() == Some(420));
    check!("size-zero-elements", t(vec![0], 2).size_bytes() == Some(0));
    check!("size-saturates", t(vec![u64::MAX], 0).size_bytes() == Some(u64::MAX));
    check!("size-unknown-none", t(vec![4], 4).size_bytes().is_none());
    let f = GgufFile { version: 3, metadata: vec![],
        tensors: vec![t(vec![4], 0), t(vec![32], 2)], alignment: 32, data_offset: 0 };
    check!("total-sums-known", f.total_tensor_bytes() == Some(16 + 18));

    // ---- short() and Display ----
    check!("short-variants",
        MetaValue::Uint(42).short() == "42"
        && MetaValue::Int(-3).short() == "-3"
        && MetaValue::Float(1.5).short() == "1.5"
        && MetaValue::Bool(true).short() == "true"
        && MetaValue::Str("hi".into()).short() == "\"hi\""
        && MetaValue::Array { elem_type: 8, len: 151936 }.short() == "<array of 8 x 151936>"
        && MetaValue::StrArray(vec!["a".into(), "b".into()]).short() == "<2 strings>"
        && MetaValue::IntArray(vec![1, 2, 3]).short() == "<3 ints>");
    check!("error-display",
        format!("{}", GgufError::Truncated) == "truncated file"
        && format!("{}", GgufError::BadMagic) == "not a GGUF file (bad magic)"
        && format!("{}", GgufError::UnsupportedVersion) == "unsupported GGUF version (want 3)"
        && format!("{}", GgufError::BadValueType) == "unknown metadata value type"
        && format!("{}", GgufError::BadUtf8) == "string is not valid UTF-8"
        && format!("{}", GgufError::CountTooLarge) == "count field too large");

    // ---- ByteSource boundary ----
    struct Counting<'a> { data: &'a [u8], off: usize, fail_after: usize }
    impl ByteSource for Counting<'_> {
        fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), GgufError> {
            if self.off + buf.len() > self.fail_after || self.off + buf.len() > self.data.len() {
                return Err(GgufError::Truncated);
            }
            buf.copy_from_slice(&self.data[self.off..self.off + buf.len()]);
            self.off += buf.len();
            Ok(())
        }
        fn skip(&mut self, n: u64) -> Result<(), GgufError> {
            let n = n as usize;
            if self.off + n > self.fail_after || self.off + n > self.data.len() {
                return Err(GgufError::Truncated);
            }
            self.off += n;
            Ok(())
        }
    }
    let mut v = header(1, 1);
    meta_array(&mut v, "arr", 8, &str_array_payload(&[b"skipme", b"andme"]), 2);
    tensor(&mut v, "w", &[4], 0, 0);
    let header_len = v.len();
    v.extend_from_slice(&[0u8; 512]); // padding + tensor data, must not be consumed
    let mut src = Counting { data: &v, off: 0, fail_after: usize::MAX };
    let f = parse_from(&mut src).unwrap();
    check!("source-consumes-header-only", src.off == header_len && f.tensors.len() == 1);
    // &mut S blanket impl: caller keeps the source afterwards
    fn via_blanket<S: ByteSource>(mut s: &mut S) -> Result<GgufFile, GgufError> {
        parse_from(&mut s)
    }
    let mut src = Counting { data: &v, off: 0, fail_after: usize::MAX };
    check!("source-blanket-mut-ref", via_blanket(&mut src).is_ok() && src.off == header_len);
    let mut src = Counting { data: &v, off: 0, fail_after: 30 };
    check!("source-failure-is-truncated",
        parse_from(&mut src).err() == Some(GgufError::Truncated));
    // parse() and parse_from() agree on the same bytes
    check!("parse-eq-parse-from", parse(&v).unwrap().data_offset
        == parse_from(&mut SliceSource::new(&v)).unwrap().data_offset);

    // ---- stored-bytes caps (post-hoc, asymmetric) ----
    let big = "a".repeat(1_000_000);
    let mut v = header(0, 17);
    for _ in 0..17 { meta_str(&mut v, "k", &big); }
    check!("stored-cap-17mb-metadata", err(&v) == Some(GgufError::CountTooLarge));
    let mut v = header(0, 16);
    for _ in 0..16 { meta_str(&mut v, "k", &big); }
    check!("stored-16mb-metadata-ok", parse(&v).is_ok());
    // capture mode: 17 MiB of captured strings is under the
    // 64 MiB metadata cap and parses with zero tensors...
    let strs: Vec<&[u8]> = (0..17).map(|_| big.as_bytes()).collect();
    let mut v = header(0, 1);
    meta_array(&mut v, "tokenizer.ggml.tokens", 8, &str_array_payload(&strs), 17);
    check!("capture-17mb-zero-tensors-ok",
        parse_from_opts(&mut SliceSource::new(&v), true).is_ok());
    // ...but the tensor-name check still uses 16 MiB, so one
    // tensor (even with an empty name) then fails (finding)
    let mut v = header(1, 1);
    meta_array(&mut v, "tokenizer.ggml.tokens", 8, &str_array_payload(&strs), 17);
    tensor(&mut v, "", &[1], 0, 0);
    check!("capture-17mb-one-tensor-fails-16mb-cap",
        parse_from_opts(&mut SliceSource::new(&v), true).err()
            == Some(GgufError::CountTooLarge));

    // ---- round 20 boundaries (limit-1/limit/limit+1) ----
    check!("r20 count 99999 truncated", err(&header(99_999, 0)) == Some(GgufError::Truncated)
        && err(&header(0, 99_999)) == Some(GgufError::Truncated));
    // string length cap: 999999/1000000 truncated (bytes absent),
    // 1000001 rejected before reading
    for (n, want) in [(999_999u64, GgufError::Truncated),
                      (1_000_000, GgufError::Truncated),
                      (1_000_001, GgufError::CountTooLarge)] {
        let mut v = header(0, 1);
        v.extend_from_slice(&n.to_le_bytes());
        check!("r20 string len boundary", err(&v) == Some(want));
    }
    // array element cap 9999999/10000000/10000001 (u8 elems absent)
    for (n, want) in [(9_999_999u64, GgufError::Truncated),
                      (10_000_000, GgufError::Truncated),
                      (10_000_001, GgufError::CountTooLarge)] {
        let mut v = header(0, 1);
        meta_array(&mut v, "a", 0, &[], n);
        check!("r20 array len boundary", err(&v) == Some(want));
    }
    // n_dims 7/8 ok, 9 rejected
    for (nd, ok) in [(7usize, true), (8, true), (9, false)] {
        let mut v = header(1, 0);
        tensor(&mut v, "w", &vec![1u64; nd], 0, 0);
        check!("r20 n_dims boundary", parse(&v).is_ok() == ok);
    }
    // counted n_elements/get/total boundaries
    let t0 = TensorInfo { name: "a".into(), dims: vec![], ty: 0, offset: 0 };
    let t1 = TensorInfo { name: "b".into(), dims: vec![u64::MAX], ty: 24, offset: 0 };
    let t2 = TensorInfo { name: "c".into(), dims: vec![u64::MAX, 2], ty: 24, offset: 0 };
    check!("r20 n_elements 0/1/2 dims saturating",
        t0.n_elements() == 1 && t1.n_elements() == u64::MAX
        && t2.n_elements() == u64::MAX && t2.size_bytes() == Some(u64::MAX));
    let mut v = header(2, 2);
    meta_u32(&mut v, "first", 1);
    meta_u32(&mut v, "last", 2);
    tensor(&mut v, "a", &[3], 0, 0);
    tensor(&mut v, "b", &[1], 24, 0);
    let f = parse(&v).unwrap();
    check!("r20 get first/last/missing + total 2 tensors",
        f.get_u32("first") == Some(1) && f.get_u32("last") == Some(2)
        && f.get_u32("missing").is_none() && f.total_tensor_bytes() == Some(13));
    // alignment 1/2 boundary (0 -> 32 pinned earlier)
    for (al, want_off) in [(1u32, 24 + 8 + 17 + 4 + 4), (2, 24 + 8 + 17 + 4 + 4)] {
        let mut v = header(0, 1);
        meta_u32(&mut v, "general.alignment", al);
        let f = parse(&v).unwrap();
        check!("r20 alignment 1/2", f.alignment == al as u64
            && f.data_offset % f.alignment == 0 && f.data_offset >= want_off as u64 - 1);
    }
    check!("r20 ggml name lengths", ggml_type_name(0).len() == 3
        && ggml_type_name(30) == "BF16" && ggml_type_name(31).len() > 3);

    
    // r22 seeded/boundary (Jeff pattern): ggml ty valid
    // range 0..=30 in u32 -- 3 seeded in-range, 2 above,
    // type boundaries 0/u32::MAX and midpoints.
    {
        let mut seed = 0x2545F491u32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        let known = [0u32,1,2,3,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30];
        for _ in 0..3 {
            let ty = rnd() % 31;
            check!("r22 seeded ty in range", ggml_block(ty).is_some() == known.contains(&ty));
        }
        for ty in [31u32, 32, 1000, u32::MAX, u32::MAX / 2, u32::MAX / 2 + 15] {
            check!("r22 ty above range/type boundary", ggml_block(ty).is_none()
                && ggml_type_name(ty).starts_with("UNKNOWN("));
        }
        check!("r22 ty type min", ggml_block(0) == Some((1, 4)));
    }


    // r23 seeded/boundary (Jeff pattern): dims
    // product vs a saturating reference fold --
    // seeded in-range, above-range saturating,
    // type boundaries 0/u64::MAX and midpoints;
    // short() length; f32 metadata at the cast
    // guard boundaries (max/NaN/inf).
    {
        let mut seed = 0x9E3779B9u32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        for _ in 0..3 {
            let dims: Vec<u64> = (0..(rnd() % 5)).map(|_| (rnd() % 1000) as u64).collect();
            let want = dims.iter().fold(1u64, |a, &d| a.saturating_mul(d));
            let ti = TensorInfo { name: "s".into(), dims, ty: 0, offset: 0 };
            check!("r23 seeded n_elements", ti.n_elements() == want);
        }
        for dims in [vec![0], vec![u64::MAX], vec![u64::MAX / 2, 3], vec![u64::MAX / 2, 2]] {
            let want = dims.iter().fold(1u64, |a, &d| a.saturating_mul(d));
            let ti = TensorInfo { name: "s".into(), dims, ty: 5, offset: 0 };
            check!("r23 n_elements boundary", ti.n_elements() == want
                && ti.size_bytes().is_none());
        }
        for _ in 0..3 {
            check!("r23 seeded short nonempty",
                MetaValue::Uint(rnd() as u64).short().len() >= 1
                && MetaValue::Int(rnd() as i32 as i64).short().len() >= 1
                && MetaValue::Str(String::new()).short().len() >= 1);
        }
        for (v, ok) in [(1.5f32, true), (f32::MAX, true), (f32::MIN, true),
                        (f32::INFINITY, true), (f32::NEG_INFINITY, true), (f32::NAN, true)] {
            let mut vfile = header(0, 1);
            meta(&mut vfile, "x", 6, &v.to_le_bytes());
            let f = parse(&vfile).unwrap();
            let got = match f.get("x") { Some(MetaValue::Float(g)) => *g, _ => 0.0 };
            check!("r23 f32 metadata cast boundary", ok
                && (got == v as f64 || (got.is_nan() && v.is_nan())));
        }
    }

    println!("gguf: {}/{} passed", unsafe { std::ptr::addr_of!(PASS).read() }, unsafe { std::ptr::addr_of!(PASS).read() + std::ptr::addr_of!(FAIL).read() });
    if unsafe { std::ptr::addr_of!(FAIL).read() } > 0 { std::process::exit(1); }
}
