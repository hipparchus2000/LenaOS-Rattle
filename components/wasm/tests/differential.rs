// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-computed from the WebAssembly
// core spec (numeric semantics, validation, instantiation)
// and the source's stated caps (MAX_PAGES 4096,
// MAX_TABLE_ELEMS 10M, fuel 200M, depth 512, nesting 256),
// NOT by echoing the implementation. Modules are encoded by
// hand with the small encoder below. Round 36 (21 Dec
// 2026) fixed the previously pinned FINDINGs in both
// LenaOS and this translation and inverted those pins:
// table.grow operand order and declared maximum,
// table.get on a null entry, active/declarative segment
// dropping, trailing section bytes, nameless custom
// sections, overlong i32.const LEB, negative segment
// offsets, imported memory/table instantiation, exact
// call arguments and converted host results, bulk-op
// fuel, and a branch escaping a mutated function body.
// Memory::new still clamps min to MAX_PAGES by design
// (its contract states the clamp). NOT run against
// Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' \
//     src/lib.rt | sed -E 's/, Drop\)/)/g; s/#\[derive\(Drop\)\]//; s/ \+ Unconditional//' \
//     > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-wasm \
//     && timeout 60 /tmp/diff-wasm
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

// ---- hand encoder ----
fn leb_u(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 { b |= 0x80; }
        out.push(b);
        if v == 0 { break; }
    }
    out
}
fn leb_s(mut v: i64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        let done = (v == 0 && b & 0x40 == 0) || (v == -1 && b & 0x40 != 0);
        if !done { b |= 0x80; }
        out.push(b);
        if done { break; }
    }
    out
}
fn sec(id: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![id];
    out.extend(leb_u(payload.len() as u64));
    out.extend_from_slice(payload);
    out
}
fn name(s: &str) -> Vec<u8> {
    let mut out = leb_u(s.len() as u64);
    out.extend_from_slice(s.as_bytes());
    out
}
fn vec_of(items: &[Vec<u8>]) -> Vec<u8> {
    let mut out = leb_u(items.len() as u64);
    for it in items { out.extend_from_slice(it); }
    out
}
const I32: u8 = 0x7f;
const I64: u8 = 0x7e;
const F32: u8 = 0x7d;
const F64: u8 = 0x7c;
fn typesec(types: &[(&[u8], &[u8])]) -> Vec<u8> {
    let items: Vec<Vec<u8>> = types.iter().map(|(p, r)| {
        let mut t = vec![0x60];
        t.extend(leb_u(p.len() as u64)); t.extend_from_slice(p);
        t.extend(leb_u(r.len() as u64)); t.extend_from_slice(r);
        t
    }).collect();
    sec(1, &vec_of(&items))
}
fn funcsec(type_idxs: &[u32]) -> Vec<u8> {
    let items: Vec<Vec<u8>> = type_idxs.iter().map(|i| leb_u(*i as u64)).collect();
    sec(3, &vec_of(&items))
}
fn limits(min: u32, max: Option<u32>) -> Vec<u8> {
    let mut out = Vec::new();
    match max {
        None => { out.push(0); out.extend(leb_u(min as u64)); }
        Some(m) => { out.push(1); out.extend(leb_u(min as u64)); out.extend(leb_u(m as u64)); }
    }
    out
}
fn tablesec(min: u32, max: Option<u32>) -> Vec<u8> {
    let mut t = vec![0x70];
    t.extend(limits(min, max));
    sec(4, &vec_of(&[t]))
}
fn memsec(min: u32, max: Option<u32>) -> Vec<u8> {
    sec(5, &vec_of(&[limits(min, max)]))
}
fn exportsec(exports: &[(&str, u8, u32)]) -> Vec<u8> {
    let items: Vec<Vec<u8>> = exports.iter().map(|(n, k, i)| {
        let mut e = name(n);
        e.push(*k);
        e.extend(leb_u(*i as u64));
        e
    }).collect();
    sec(7, &vec_of(&items))
}
fn codesec(bodies: &[&[u8]]) -> Vec<u8> {
    codesec_locals(&bodies.iter().map(|b| (Vec::new(), *b)).collect::<Vec<_>>())
}
fn codesec_locals(bodies: &[(Vec<(u32, u8)>, &[u8])]) -> Vec<u8> {
    let items: Vec<Vec<u8>> = bodies.iter().map(|(locals, body)| {
        let mut inner = leb_u(locals.len() as u64);
        for (n, t) in locals {
            inner.extend(leb_u(*n as u64));
            inner.push(*t);
        }
        inner.extend_from_slice(body);
        inner.push(0x0b);
        let mut out = leb_u(inner.len() as u64);
        out.extend(inner);
        out
    }).collect();
    sec(10, &vec_of(&items))
}
fn module(sections: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0x00, 0x61, 0x73, 0x6d, 1, 0, 0, 0];
    for s in sections { out.extend_from_slice(s); }
    out
}
// One defined function, exported as "f", no locals.
fn one(params: &[u8], results: &[u8], body: &[u8]) -> Vec<u8> {
    module(&[
        typesec(&[(params, results)]),
        funcsec(&[0]),
        exportsec(&[("f", 0, 0)]),
        codesec(&[body]),
    ])
}
fn i32c(v: i32) -> Vec<u8> { let mut o = vec![0x41]; o.extend(leb_s(v as i64)); o }
fn i64c(v: i64) -> Vec<u8> { let mut o = vec![0x42]; o.extend(leb_s(v)); o }
fn f32c(v: f32) -> Vec<u8> { let mut o = vec![0x43]; o.extend(v.to_bits().to_le_bytes()); o }
fn f64c(v: f64) -> Vec<u8> { let mut o = vec![0x44]; o.extend(v.to_bits().to_le_bytes()); o }
fn cat(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for p in parts { out.extend_from_slice(p); }
    out
}
fn rt(bytes: &[u8]) -> Runtime {
    Runtime::new(load(bytes).unwrap(), Vec::new()).unwrap()
}
fn call(rt: &mut Runtime, args: Vec<Value>) -> Result<Vec<Value>, BrowserError> {
    let mut host = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
        Err(BrowserError::WasmError)
    };
    rt.call_export("f", args, &mut host)
}
fn run1(bytes: &[u8]) -> Result<Vec<Value>, BrowserError> {
    call(&mut rt(bytes), Vec::new())
}
fn is_i32(r: &Result<Vec<Value>, BrowserError>, want: i32) -> bool {
    matches!(r, Ok(v) if v.len() == 1 && matches!(v[0], Value::I32(x) if x == want))
}
fn is_i64(r: &Result<Vec<Value>, BrowserError>, want: i64) -> bool {
    matches!(r, Ok(v) if v.len() == 1 && matches!(v[0], Value::I64(x) if x == want))
}
fn is_f32bits(r: &Result<Vec<Value>, BrowserError>, want: u32) -> bool {
    matches!(r, Ok(v) if v.len() == 1 && matches!(v[0], Value::F32(x) if x.to_bits() == want))
}
fn is_f64bits(r: &Result<Vec<Value>, BrowserError>, want: u64) -> bool {
    matches!(r, Ok(v) if v.len() == 1 && matches!(v[0], Value::F64(x) if x.to_bits() == want))
}
fn loads(bytes: &[u8]) -> bool { load(bytes).is_ok() }

fn main() {
    // ---- header / sections / parser shape ----
    check!("empty module loads", loads(&module(&[])));
    check!("bad magic", !loads(&[0, 0x61, 0x73, 0x6e, 1, 0, 0, 0]));
    check!("bad version", !loads(&[0, 0x61, 0x73, 0x6d, 2, 0, 0, 0]));
    check!("truncated header", !loads(&[0, 0x61, 0x73]));
    check!("empty input", !loads(&[]));
    let custom = module(&[sec(0, &cat(&[&name("hello"), b"junk"]))]);
    check!("custom section skipped", loads(&custom));
    // Round 36: a custom section must carry a valid name.
    check!("nameless custom section rejected",
        !loads(&module(&[sec(0, &[0xff, 0xff])]))
        && !loads(&module(&[sec(0, &[])]))
        && loads(&module(&[sec(0, &name(""))])));
    check!("custom between sections", loads(&module(&[
        typesec(&[(&[], &[])]), sec(0, &name("x")), funcsec(&[0]),
        codesec(&[&[]]),
    ])));
    check!("duplicate type section", !loads(&module(&[
        typesec(&[(&[], &[])]), typesec(&[(&[], &[])]),
    ])));
    check!("sections out of order", !loads(&module(&[
        funcsec(&[]), typesec(&[(&[], &[])]),
    ])));
    check!("unknown section 13", !loads(&module(&[sec(13, &[])])));
    check!("section size beyond input", !loads(&cat(&[
        &module(&[]), &[1, 10, 0],
    ])));
    // Round 36: trailing bytes inside a section reject.
    let mut type_payload = vec_of(&[cat(&[&[0x60, 0, 0]])]);
    type_payload.extend_from_slice(&[0xde, 0xad]);
    check!("trailing bytes in type section rejected",
        !loads(&module(&[sec(1, &type_payload)])));
    check!("invalid value type", !loads(&module(&[
        typesec(&[(&[0x7b], &[])]),
    ])));
    check!("func without code section", !loads(&module(&[
        typesec(&[(&[], &[])]), funcsec(&[0]),
    ])));
    check!("code count mismatch", !loads(&module(&[
        typesec(&[(&[], &[])]), funcsec(&[0, 0]), codesec(&[&[]]),
    ])));
    check!("export name invalid utf8", !loads(&module(&[
        sec(7, &vec_of(&[cat(&[&[1, 0xff, 0, 0]])])),
    ])));
    check!("duplicate exports invalid", !loads(&module(&[
        typesec(&[(&[], &[])]), funcsec(&[0]),
        exportsec(&[("f", 0, 0), ("f", 0, 0)]), codesec(&[&[]]),
    ])));
    check!("export index oob", !loads(&module(&[
        exportsec(&[("f", 0, 0)]),
    ])));
    check!("limits min>max", !loads(&module(&[memsec(2, Some(1))])));
    check!("shared memory flag rejected", !loads(&module(&[
        sec(5, &vec_of(&[vec![3, 1, 1]])),
    ])));
    check!("memory64 flag rejected", !loads(&module(&[
        sec(5, &vec_of(&[vec![4, 1]])),
    ])));
    check!("two memories rejected", !loads(&module(&[
        sec(5, &vec_of(&[limits(1, None), limits(1, None)])),
    ])));
    check!("two tables rejected", !loads(&module(&[
        sec(4, &vec_of(&[
            cat(&[&[0x70], &limits(1, None)]),
            cat(&[&[0x70], &limits(1, None)]),
        ])),
    ])));
    check!("memory min 65537 invalid at load",
        !loads(&module(&[memsec(65537, None)])));
    check!("memory min 65536 loads (cap is instantiation)",
        loads(&module(&[memsec(65536, None)])));
    check!("memory min 4097 loads, instantiation fails", {
        let m = load(&module(&[memsec(4097, None)])).unwrap();
        Runtime::new(m, Vec::new()).is_err()
    });
    check!("table min over cap loads, instantiation fails", {
        let m = load(&module(&[tablesec(10_000_001, None)])).unwrap();
        Runtime::new(m, Vec::new()).is_err()
    });
    check!("SIMD opcode rejected", !loads(&one(&[], &[], &[0xfd, 0])));
    check!("tail-call opcode rejected", !loads(&one(&[], &[], &[0x12, 0])));
    check!("else outside if rejected", !loads(&one(&[], &[], &[0x05])));
    check!("locals over 100k rejected", !loads(&module(&[
        typesec(&[(&[], &[])]), funcsec(&[0]),
        codesec_locals(&[(vec![(100_001, I32)], &[])]),
    ])));
    // Nesting: 100 blocks fine, 300 rejected (MAX_NESTING 256).
    let nest = |n: usize| {
        let mut body = Vec::new();
        for _ in 0..n { body.extend_from_slice(&[0x02, 0x40]); }
        for _ in 0..n { body.push(0x0b); }
        one(&[], &[], &body)
    };
    check!("100 nested blocks load and run", run1(&nest(100)).is_ok());
    check!("300 nested blocks rejected", !loads(&nest(300)));
    // Round 36: i32.const is a 5-byte-max signed LEB.
    let overlong = cat(&[&[0x41], &[0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00]]);
    check!("overlong i32.const rejected",
        !loads(&one(&[], &[I32], &overlong)));
    // Boundary: 5-byte padded -1 and i32 extremes load;
    // a 5-byte encoding of 2^31 rejects (out of i32 range).
    check!("i32.const LEB boundaries",
        is_i32(&run1(&one(&[], &[I32],
            &[0x41, 0xff, 0xff, 0xff, 0xff, 0x7f])), -1)
        && is_i32(&run1(&one(&[], &[I32], &i32c(i32::MIN))), i32::MIN)
        && !loads(&one(&[], &[I32],
            &[0x41, 0x80, 0x80, 0x80, 0x80, 0x08])));
    // Block type s33: type index 2^32 must not truncate to
    // type 0; negative block types other than -64/-1..-4
    // reject.
    check!("block type s33 boundaries",
        !loads(&one(&[], &[],
            &[0x02, 0x80, 0x80, 0x80, 0x80, 0x10, 0x0b]))
        && !loads(&one(&[], &[], &[0x02, 0x7b, 0x0b])));
    check!("i32.const -1", is_i32(&run1(&one(&[], &[I32], &i32c(-1))), -1));
    check!("i64.const min", is_i64(&run1(&one(&[], &[I64], &i64c(i64::MIN))), i64::MIN));

    // ---- metadata / value helpers ----
    check!("Value::default_for", matches!(Value::default_for(ValueType::F64), Value::F64(x) if x == 0.0));
    check!("Value::value_type", Value::I64(3).value_type() == ValueType::I64);
    check!("ExportKind::as_str", ExportKind::Mem.as_str() == "memory"
        && ExportKind::Func.as_str() == "function");
    check!("MAX_PAGES / MAX_TABLE_ELEMS", MAX_PAGES == 4096 && MAX_TABLE_ELEMS == 10_000_000);
    {
        let m = load(&one(&[I32], &[I64], &cat(&[&[0x20, 0, 0xac]]))).unwrap();
        check!("module metadata", m.version == 1 && m.types.len() == 1
            && m.functions.len() == 1 && m.export_order == vec!["f".to_string()]
            && m.import_count(ExportKind::Func) == 0
            && m.func_type_of(0).map(|t| t.params.len()) == Some(1)
            && m.func_type_of(9).is_none());
    }
    // Memory struct directly.
    {
        let mut mem = Memory::new(1, Some(2));
        check!("Memory pages/grow", mem.pages() == 1 && mem.grow(1) == 1
            && mem.pages() == 2 && mem.grow(1) == -1 && mem.grow(0) == 2);
        // Memory::new clamps min to MAX_PAGES by design; its
        // contract states exactly that (checked via the min
        // field; allocating 256MiB to prove pages() is
        // deliberately not done).
        check!("Memory::new clamps min field (contract)",
            Memory::new(99999, None).min == MAX_PAGES);
    }

    // ---- i32 arithmetic/comparison table ----
    // (op, a, b, expected) hand-computed.
    let i32_bin: &[(u8, i32, i32, i32)] = &[
        (0x6a, 40, 2, 42), (0x6a, i32::MAX, 1, i32::MIN),
        (0x6b, 40, 2, 38), (0x6c, -6, 7, -42),
        (0x6d, -7, 2, -3), (0x6e, -7, 2, 2147483644),
        (0x6f, -7, 2, -1), (0x6f, i32::MIN, -1, 0),
        (0x70, -7, 2, 1),
        (0x71, 0x3c, 0x0f, 0x0c), (0x72, 0x30, 0x0f, 0x3f),
        (0x73, 0x3c, 0x0f, 0x33),
        (0x74, 1, 33, 2), (0x75, -16, 2, -4), (0x76, -16, 2, 0x3fff_fffc),
        (0x77, 0x1234_5678, 8, 0x3456_7812),
        (0x78, 0x1234_5678, 8, 0x7812_3456),
        (0x46, 5, 5, 1), (0x47, 5, 5, 0), (0x48, -1, 1, 1),
        (0x49, -1, 1, 0), (0x4a, -1, 1, 0), (0x4b, -1, 1, 1),
        (0x4c, 5, 5, 1), (0x4d, -1, -1, 1), (0x4e, 5, 6, 0),
        (0x4f, -1, 1, 1),
    ];
    for (op, a, b, want) in i32_bin {
        let body = cat(&[&i32c(*a), &i32c(*b), &[*op]]);
        check!(&format!("i32 op {:#x} {} {}", op, a, b),
            is_i32(&run1(&one(&[], &[I32], &body)), *want));
    }
    for (op, a, want) in [(0x45u8, 0i32, 1i32), (0x45, 9, 0),
        (0x67, 0, 32), (0x67, 0x0f, 28), (0x68, 0, 32), (0x68, 0x18, 3),
        (0x69, 0x0f0f, 8), (0xc0, 0x80, -128), (0xc0, 0x7f, 127),
        (0xc1, 0x8000, -32768)] {
        let body = cat(&[&i32c(a), &[op]]);
        check!(&format!("i32 unop {:#x} {}", op, a),
            is_i32(&run1(&one(&[], &[I32], &body)), want));
    }
    check!("i32.div_s by zero traps",
        run1(&one(&[], &[I32], &cat(&[&i32c(1), &i32c(0), &[0x6d]]))).is_err());
    check!("i32.div_s overflow traps", run1(&one(&[], &[I32],
        &cat(&[&i32c(i32::MIN), &i32c(-1), &[0x6d]]))).is_err());
    check!("i32.rem_u by zero traps",
        run1(&one(&[], &[I32], &cat(&[&i32c(1), &i32c(0), &[0x70]]))).is_err());

    // ---- i64 ----
    let i64_bin: &[(u8, i64, i64, i64)] = &[
        (0x7c, 40, 2, 42), (0x7d, 40, 2, 38), (0x7e, -6, 7, -42),
        (0x7f, -7, 2, -3), (0x81, -7, 2, -1), (0x81, i64::MIN, -1, 0),
        (0x86, 1, 65, 2), (0x87, -16, 2, -4),
        (0x88, -16, 2, 0x3fff_ffff_ffff_fffc),
        (0x89, 1, 63, i64::MIN), (0x8a, 1, 1, i64::MIN),
    ];
    for (op, a, b, want) in i64_bin {
        let body = cat(&[&i64c(*a), &i64c(*b), &[*op]]);
        check!(&format!("i64 op {:#x} {} {}", op, a, b),
            is_i64(&run1(&one(&[], &[I64], &body)), *want));
    }
    for (op, a, b, want) in [(0x50u8, 0i64, 0i64, 1i32), (0x53, -1, 1, 1),
        (0x54, -1, 1, 0), (0x5a, -1, 1, 1)] {
        let body = if op == 0x50 {
            cat(&[&i64c(a), &[op]])
        } else {
            cat(&[&i64c(a), &i64c(b), &[op]])
        };
        check!(&format!("i64 cmp {:#x}", op),
            is_i32(&run1(&one(&[], &[I32], &body)), want));
    }
    for (op, a, want) in [(0x79u8, 0i64, 64i64), (0x7a, 8, 3), (0x7b, 0xff, 8),
        (0xc2, 0x80, -128), (0xc3, 0x8000, -32768), (0xc4, 0x8000_0000, -2147483648)] {
        let body = cat(&[&i64c(a), &[op]]);
        check!(&format!("i64 unop {:#x} {}", op, a),
            is_i64(&run1(&one(&[], &[I64], &body)), want));
    }
    check!("i64.div_s overflow traps", run1(&one(&[], &[I64],
        &cat(&[&i64c(i64::MIN), &i64c(-1), &[0x7f]]))).is_err());

    // ---- floats ----
    let f64_bin: &[(u8, f64, f64, f64)] = &[
        (0xa0, 1.5, 2.25, 3.75), (0xa1, 1.5, 2.25, -0.75),
        (0xa2, -3.0, 7.0, -21.0), (0xa3, 7.0, 2.0, 3.5),
        (0xa4, 2.0, -3.0, -3.0), (0xa5, 2.0, -3.0, 2.0),
    ];
    for (op, a, b, want) in f64_bin {
        let body = cat(&[&f64c(*a), &f64c(*b), &[*op]]);
        check!(&format!("f64 op {:#x}", op),
            is_f64bits(&run1(&one(&[], &[F64], &body)), want.to_bits()));
    }
    check!("f64.min(+0,-0) is -0", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&f64c(0.0), &f64c(-0.0), &[0xa4]]))), (-0.0f64).to_bits()));
    check!("f64.max(+0,-0) is +0", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&f64c(0.0), &f64c(-0.0), &[0xa5]]))), 0.0f64.to_bits()));
    check!("f64.min NaN is NaN", matches!(
        run1(&one(&[], &[F64], &cat(&[&f64c(f64::NAN), &f64c(1.0), &[0xa4]]))),
        Ok(v) if matches!(v[0], Value::F64(x) if x.is_nan())));
    check!("f64.copysign", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&f64c(3.0), &f64c(-1.0), &[0xa6]]))), (-3.0f64).to_bits()));
    for (op, a, want) in [(0x99u8, -2.5f64, 2.5f64), (0x9a, 2.5, -2.5),
        (0x9b, 2.1, 3.0), (0x9b, -2.9, -2.0), (0x9c, 2.9, 2.0),
        (0x9c, -2.1, -3.0), (0x9d, -2.9, -2.0), (0x9d, 2.9, 2.0),
        (0x9e, 2.5, 2.0), (0x9e, 3.5, 4.0), (0x9e, -2.5, -2.0),
        (0x9e, 0.5, 0.0), (0x9f, 144.0, 12.0), (0x9f, 2.0, std::f64::consts::SQRT_2)] {
        let body = cat(&[&f64c(a), &[op]]);
        check!(&format!("f64 unop {:#x} {}", op, a),
            is_f64bits(&run1(&one(&[], &[F64], &body)), want.to_bits()));
    }
    check!("f64.nearest(-0.5) is -0", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&f64c(-0.5), &[0x9e]]))), (-0.0f64).to_bits()));
    check!("f64.sqrt(-1) NaN", matches!(
        run1(&one(&[], &[F64], &cat(&[&f64c(-1.0), &[0x9f]]))),
        Ok(v) if matches!(v[0], Value::F64(x) if x.is_nan())));
    check!("f64.sqrt(-0) is -0", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&f64c(-0.0), &[0x9f]]))), (-0.0f64).to_bits()));
    for (op, a, b, want) in [(0x61u8, 1.0f64, 1.0f64, 1i32), (0x62, f64::NAN, 1.0, 1),
        (0x63, 1.0, 2.0, 1), (0x64, 1.0, 2.0, 0), (0x65, 2.0, 2.0, 1),
        (0x66, 2.0, 3.0, 0)] {
        let body = cat(&[&f64c(a), &f64c(b), &[op]]);
        check!(&format!("f64 cmp {:#x}", op),
            is_i32(&run1(&one(&[], &[I32], &body)), want));
    }
    // f32 spot checks incl. nearest/min/sqrt/abs of -NaN payload.
    check!("f32.add", is_f32bits(&run1(&one(&[], &[F32],
        &cat(&[&f32c(1.5), &f32c(2.25), &[0x92]]))), 3.75f32.to_bits()));
    check!("f32.nearest 2.5->2", is_f32bits(&run1(&one(&[], &[F32],
        &cat(&[&f32c(2.5), &[0x90]]))), 2.0f32.to_bits()));
    check!("f32.sqrt 2", is_f32bits(&run1(&one(&[], &[F32],
        &cat(&[&f32c(2.0), &[0x91]]))), std::f32::consts::SQRT_2.to_bits()));
    check!("f32.min(+0,-0) -0", is_f32bits(&run1(&one(&[], &[F32],
        &cat(&[&f32c(0.0), &f32c(-0.0), &[0x96]]))), (-0.0f32).to_bits()));
    check!("f32.abs clears sign", is_f32bits(&run1(&one(&[], &[F32],
        &cat(&[&f32c(-2.5), &[0x8b]]))), 2.5f32.to_bits()));
    check!("f32 cmp lt", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&f32c(1.0), &f32c(2.0), &[0x5d]]))), 1));

    // ---- conversions ----
    check!("i32.wrap_i64", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&i64c(0x1_0000_0005), &[0xa7]]))), 5));
    check!("i64.extend_i32_s", is_i64(&run1(&one(&[], &[I64],
        &cat(&[&i32c(-5), &[0xac]]))), -5));
    check!("i64.extend_i32_u", is_i64(&run1(&one(&[], &[I64],
        &cat(&[&i32c(-5), &[0xad]]))), 4294967291));
    check!("i32.trunc_f64_s", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&f64c(-3.9), &[0xaa]]))), -3));
    check!("i32.trunc_f64_u -0.9 -> 0", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&f64c(-0.9), &[0xab]]))), 0));
    check!("i32.trunc_f64_s NaN traps", run1(&one(&[], &[I32],
        &cat(&[&f64c(f64::NAN), &[0xaa]]))).is_err());
    check!("i32.trunc_f64_s overflow traps", run1(&one(&[], &[I32],
        &cat(&[&f64c(2147483648.0), &[0xaa]]))).is_err());
    check!("i64.trunc_f32_u", is_i64(&run1(&one(&[], &[I64],
        &cat(&[&f32c(3.9), &[0xaf]]))), 3));
    check!("f32.convert_i32_u", is_f32bits(&run1(&one(&[], &[F32],
        &cat(&[&i32c(-1), &[0xb3]]))), 4294967296.0f32.to_bits()));
    check!("f64.convert_i64_s", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&i64c(-5), &[0xb9]]))), (-5.0f64).to_bits()));
    check!("f32.demote_f64", is_f32bits(&run1(&one(&[], &[F32],
        &cat(&[&f64c(1.5), &[0xb6]]))), 1.5f32.to_bits()));
    check!("f64.promote_f32", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&f32c(1.5), &[0xbb]]))), 1.5f64.to_bits()));
    check!("i32.reinterpret_f32", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&f32c(1.0), &[0xbc]]))), 0x3f80_0000));
    check!("f64.reinterpret_i64", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&i64c(0x3ff0_0000_0000_0000), &[0xbf]]))), 1.0f64.to_bits()));
    // trunc_sat variants 0..=7 (0xFC sub).
    let sat = |sub: u8, operand: &[u8], result: u8| {
        run1(&one(&[], &[result], &cat(&[operand, &[0xfc, sub]])))
    };
    check!("trunc_sat f32->i32_s NaN 0", is_i32(&sat(0, &f32c(f32::NAN), I32), 0));
    check!("trunc_sat f32->i32_u neg 0", is_i32(&sat(1, &f32c(-5.0), I32), 0));
    check!("trunc_sat f64->i32_s saturates hi",
        is_i32(&sat(2, &f64c(1e30), I32), i32::MAX));
    check!("trunc_sat f64->i32_u saturates hi",
        is_i32(&sat(3, &f64c(1e30), I32), -1));
    check!("trunc_sat f32->i64_s saturates lo",
        is_i64(&sat(4, &f32c(-1e30), I64), i64::MIN));
    check!("trunc_sat f32->i64_u 3.9", is_i64(&sat(5, &f32c(3.9), I64), 3));
    check!("trunc_sat f64->i64_s -3.9", is_i64(&sat(6, &f64c(-3.9), I64), -3));
    check!("trunc_sat f64->i64_u saturates hi",
        is_i64(&sat(7, &f64c(1e30), I64), -1));

    // ---- control flow ----
    check!("nop + const", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&[0x01], &i32c(7)]))), 7));
    check!("unreachable traps", run1(&one(&[], &[], &[0x00])).is_err());
    check!("block br value", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&[0x02, I32], &i32c(7), &[0x0c, 0, 0x0b]]))), 7));
    check!("block fallthrough", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&[0x02, I32], &i32c(8), &[0x0b]]))), 8));
    check!("if then", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&i32c(1), &[0x04, I32], &i32c(10), &[0x05], &i32c(20), &[0x0b]]))), 10));
    check!("if else", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&i32c(0), &[0x04, I32], &i32c(10), &[0x05], &i32c(20), &[0x0b]]))), 20));
    check!("if no else preserves param", {
        let m = module(&[
            typesec(&[(&[], &[I32]), (&[I32], &[I32])]),
            funcsec(&[0]), exportsec(&[("f", 0, 0)]),
            codesec(&[&cat(&[&i32c(33), &i32c(0), &[0x04, 1],
                &[0x1a], &i32c(44), &[0x0b]])]),
        ]);
        is_i32(&run1(&m), 33)
    });
    // loop sum 1..=10 = 55 via locals (param-free, 2 locals).
    {
        let body = cat(&[
            &[0x03, 0x40],                    // loop
            &[0x20, 0], &i32c(1), &[0x6a, 0x22, 0], // i = i+1 (tee)
            &[0x20, 1, 0x6a, 0x21, 1],        // sum += i
            &[0x20, 0], &i32c(10), &[0x48, 0x0d, 0], // br_if loop if i<10
            &[0x0b, 0x20, 1],
        ]);
        let m = module(&[typesec(&[(&[], &[I32])]), funcsec(&[0]),
            exportsec(&[("f", 0, 0)]),
            codesec_locals(&[(vec![(2, I32)], &body)])]);
        check!("loop sum 55", is_i32(&run1(&m), 55));
    }
    // br_table: index 0 -> inner end (10), 1 -> middle end
    // (20), anything else -> default outer end (30 preset).
    let br_table_mod = |idx: i32| {
        let body = cat(&[
            &i32c(30), &[0x21, 0],
            &[0x02, 0x40, 0x02, 0x40, 0x02, 0x40],
            &i32c(idx), &[0x0e, 2, 0, 1, 2, 0x0b],
            &i32c(10), &[0x21, 0, 0x0c, 1, 0x0b],
            &i32c(20), &[0x21, 0, 0x0b, 0x20, 0],
        ]);
        module(&[typesec(&[(&[], &[I32])]), funcsec(&[0]),
            exportsec(&[("f", 0, 0)]),
            codesec_locals(&[(vec![(1, I32)], &body)])])
    };
    check!("br_table target 0", is_i32(&run1(&br_table_mod(0)), 10));
    check!("br_table target 1", is_i32(&run1(&br_table_mod(1)), 20));
    check!("br_table default", is_i32(&run1(&br_table_mod(9)), 30));
    check!("return early", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&i32c(5), &[0x0f], &i32c(6)]))), 5));
    check!("select true", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&i32c(10), &i32c(20), &i32c(1), &[0x1b]]))), 10));
    check!("select false", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&i32c(10), &i32c(20), &i32c(0), &[0x1b]]))), 20));
    check!("typed select f64", is_f64bits(&run1(&one(&[], &[F64],
        &cat(&[&f64c(1.5), &f64c(2.5), &i32c(0), &[0x1c, 1, F64]]))),
        2.5f64.to_bits()));
    check!("drop", is_i32(&run1(&one(&[], &[I32],
        &cat(&[&i32c(1), &[0x1a], &i32c(2)]))), 2));
    // Multi-value block type (type 1: (i32)->(i32,i32)).
    check!("multi-value block", {
        let body = cat(&[&i32c(21), &[0x02, 1, 0x20, 0, 0x6a], &[0x0b]]);
        // body: param 21 enters block; local 0 does not exist,
        // so instead duplicate via tee-less path below.
        let _ = body;
        let m = module(&[
            typesec(&[(&[], &[I32, I32]), (&[I32], &[I32, I32])]),
            funcsec(&[0]), exportsec(&[("f", 0, 0)]),
            codesec(&[&cat(&[&i32c(21), &[0x02, 1], &i32c(21), &[0x6a, 0x0b]])]),
        ]);
        // block consumes 21, pushes 21+21=42 as one of two
        // results; stack then has only 42 -> invalid, so this
        // shape must be rejected. (Pin validation, not a run.)
        !loads(&m)
    });
    check!("multi-value block valid run", {
        let m = module(&[
            typesec(&[(&[], &[I32, I32]), (&[I32], &[I32, I32])]),
            funcsec(&[0]), exportsec(&[("f", 0, 0)]),
            codesec(&[&cat(&[&i32c(21), &[0x02, 1], &i32c(1), &[0x6a], &i32c(2), &[0x0b]])]),
        ]);
        // block: in 21, out (22, 2)... wait body pushes 22 then
        // 2: two results above the consumed param. Valid.
        matches!(run1(&m), Ok(v) if v.len() == 2
            && matches!(v[0], Value::I32(22)) && matches!(v[1], Value::I32(2)))
    });

    // ---- locals / globals / calls ----
    check!("params add", {
        let m = one(&[I32, I32], &[I32], &[0x20, 0, 0x20, 1, 0x6a]);
        is_i32(&call(&mut rt(&m), vec![Value::I32(19), Value::I32(23)]), 42)
    });
    check!("declared local default 0 + tee/set", {
        let body = cat(&[&[0x20, 1], &i32c(5), &[0x6a, 0x22, 1]]);
        let m = module(&[typesec(&[(&[], &[I32])]), funcsec(&[0]),
            exportsec(&[("f", 0, 0)]),
            codesec_locals(&[(vec![(2, I32)], &body)])]);
        is_i32(&run1(&m), 5)
    });
    // Round 36: exact argument count and types.
    check!("arg count/type exactness", {
        let m = one(&[I32, I32], &[I32], &[0x20, 0, 0x20, 1, 0x6a]);
        let mut r = rt(&m);
        call(&mut r, vec![Value::I32(1)]).is_err()
            && call(&mut r, vec![Value::F64(1.9), Value::I32(2)]).is_err()
            && call(&mut r, vec![Value::I32(1), Value::I32(2), Value::I32(99)]).is_err()
            && is_i32(&call(&mut r, vec![Value::I32(1), Value::I32(2)]), 3)
    });
    // Globals: mutable defined, init const; get/set/inc.
    let global_mod = |body: &[u8], mutable: u8| {
        let g = cat(&[&[I32, mutable], &i32c(41), &[0x0b]]);
        module(&[typesec(&[(&[], &[I32])]), funcsec(&[0]),
            sec(6, &vec_of(&[g])), exportsec(&[("f", 0, 0), ("g", 3, 0)]),
            codesec(&[body])])
    };
    check!("global get init", is_i32(&run1(&global_mod(&[0x23, 0], 1)), 41));
    check!("global set/get", is_i32(&run1(&global_mod(
        &cat(&[&i32c(7), &[0x24, 0, 0x23, 0]]), 1)), 7));
    check!("global set immutable invalid",
        !loads(&global_mod(&cat(&[&i32c(7), &[0x24, 0], &i32c(0)]), 0)));
    check!("call_export on global export errs", {
        let mut r = rt(&global_mod(&[0x23, 0], 1));
        let mut host = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            Err(BrowserError::WasmError)
        };
        r.call_export("g", Vec::new(), &mut host).is_err()
            && r.call_export("nope", Vec::new(), &mut host).is_err()
    });
    // Direct call + recursion (fib via two functions).
    check!("direct call", {
        let m = module(&[
            typesec(&[(&[I32], &[I32]), (&[], &[I32])]),
            funcsec(&[1, 0]), exportsec(&[("f", 0, 0)]),
            codesec(&[
                &cat(&[&i32c(21), &[0x10, 1]]),
                &cat(&[&[0x20, 0], &i32c(2), &[0x6c]]),
            ]),
        ]);
        is_i32(&run1(&m), 42)
    });
    check!("recursion factorial 10", {
        // fact(n) = if n<2 {1} else {n*fact(n-1)}; f() = fact(10)
        let fact = cat(&[
            &[0x20, 0], &i32c(2), &[0x48, 0x04, I32], &i32c(1), &[0x05],
            &[0x20, 0, 0x20, 0], &i32c(1), &[0x6b, 0x10, 1, 0x6c, 0x0b],
        ]);
        let m = module(&[
            typesec(&[(&[], &[I32]), (&[I32], &[I32])]),
            funcsec(&[0, 1]), exportsec(&[("f", 0, 0)]),
            codesec(&[&cat(&[&i32c(10), &[0x10, 1]]), &fact]),
        ]);
        is_i32(&run1(&m), 3628800)
    });
    check!("call depth limit traps (self recursion)", {
        let m = one(&[], &[], &[0x10, 0]);
        run1(&m).is_err()
    });
    check!("fuel budget traps infinite loop", {
        // loop { br 0 }
        let m = one(&[], &[], &[0x03, 0x40, 0x0c, 0, 0x0b]);
        let mut r = rt(&m);
        r.set_fuel_budget(1000);
        call(&mut r, Vec::new()).is_err()
    });
    check!("fuel 0: empty function still returns, const traps", {
        let mut r = rt(&one(&[], &[], &[]));
        r.set_fuel_budget(0);
        let empty_ok = call(&mut r, Vec::new()).is_ok();
        let mut r2 = rt(&one(&[], &[I32], &i32c(1)));
        r2.set_fuel_budget(0);
        empty_ok && call(&mut r2, Vec::new()).is_err()
    });
    // Host import: env.inc(i32)->i32, f calls it; host sees
    // import-function index 0.
    let host_mod = module(&[
        typesec(&[(&[I32], &[I32]), (&[], &[I32])]),
        sec(2, &vec_of(&[cat(&[&name("env"), &name("inc"), &[0, 0]])])),
        funcsec(&[1]), exportsec(&[("f", 0, 1)]),
        codesec(&[&cat(&[&i32c(41), &[0x10, 0]])]),
    ]);
    check!("host import call", {
        let mut r = rt(&host_mod);
        let mut seen = usize::MAX;
        let mut host = |idx: usize, args: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            seen = idx;
            match args[0] { Value::I32(x) => Ok(vec![Value::I32(x + 1)]), _ => Err(BrowserError::WasmError) }
        };
        let res = r.call_export("f", Vec::new(), &mut host);
        seen == 0 && is_i32(&res, 42)
    });
    check!("host trap propagates", {
        let mut r = rt(&host_mod);
        let mut host = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            Err(BrowserError::WasmError)
        };
        r.call_export("f", Vec::new(), &mut host).is_err()
    });
    // Round 36: host results convert to the declared type
    // (JS ToInt32 for i32) and the count is exact.
    check!("host result converted, count exact", {
        let mut r = rt(&host_mod);
        let mut host = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            Ok(vec![Value::F64(2.5)])
        };
        let converted = is_i32(
            &r.call_export("f", Vec::new(), &mut host), 2);
        let mut host2 = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            Ok(vec![Value::I64(4294967297)])
        };
        let wrapped = is_i32(
            &r.call_export("f", Vec::new(), &mut host2), 1);
        let mut host3 = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            Ok(Vec::new())
        };
        converted && wrapped
            && r.call_export("f", Vec::new(), &mut host3).is_err()
    });
    // Imported global.
    let imp_global = |mutable: u8, init: &[u8]| {
        module(&[
            typesec(&[(&[], &[I32])]),
            sec(2, &vec_of(&[cat(&[&name("env"), &name("g"), &[3, I32, mutable]])])),
            funcsec(&[0]),
            sec(6, &vec_of(&[cat(&[&[I32, 0], init, &[0x0b]])])),
            exportsec(&[("f", 0, 0)]),
            codesec(&[&[0x23, 1]]),
        ])
    };
    check!("imported global + defined init from it", {
        let m = load(&imp_global(0, &[0x23, 0])).unwrap();
        let mut r = Runtime::new(m, vec![Value::I32(77)]).unwrap();
        is_i32(&call(&mut r, Vec::new()), 77)
    });
    check!("imported globals count mismatch", {
        let m = load(&imp_global(0, &[0x23, 0])).unwrap();
        Runtime::new(m, Vec::new()).is_err()
    });
    check!("mutable imported global in const expr invalid",
        !loads(&imp_global(1, &[0x23, 0])));
    check!("defined global in const expr invalid", !loads(&module(&[
        typesec(&[(&[], &[I32])]), funcsec(&[0]),
        sec(6, &vec_of(&[
            cat(&[&[I32, 0], &i32c(1), &[0x0b]]),
            cat(&[&[I32, 0, 0x23, 0, 0x0b]]),
        ])),
        exportsec(&[("f", 0, 0)]), codesec(&[&[0x23, 0]]),
    ])));
    check!("extended-const global init invalid", !loads(&module(&[
        sec(6, &vec_of(&[cat(&[&[I32, 0], &i32c(1), &i32c(2), &[0x6a, 0x0b]])])),
    ])));

    // ---- start function ----
    check!("start runs via run_start, not at new", {
        // global counter; start increments; f reads it.
        let m = module(&[
            typesec(&[(&[], &[]), (&[], &[I32])]),
            funcsec(&[0, 1]),
            sec(6, &vec_of(&[cat(&[&[I32, 1], &i32c(0), &[0x0b]])])),
            exportsec(&[("f", 0, 1)]),
            sec(8, &leb_u(0)),
            codesec(&[
                &cat(&[&[0x23, 0], &i32c(1), &[0x6a, 0x24, 0]]),
                &[0x23, 0],
            ]),
        ]);
        let mut r = rt(&m);
        let before = is_i32(&call(&mut r, Vec::new()), 0);
        let mut host = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            Err(BrowserError::WasmError)
        };
        before && r.run_start(&mut host).is_ok()
            && is_i32(&call(&mut r, Vec::new()), 1)
    });
    check!("start with params invalid", !loads(&module(&[
        typesec(&[(&[I32], &[])]), funcsec(&[0]), sec(8, &leb_u(0)),
        codesec(&[&[]]),
    ])));
    check!("start trap propagates, runtime reusable", {
        let m = module(&[
            typesec(&[(&[], &[]), (&[], &[I32])]),
            funcsec(&[0, 1]), exportsec(&[("f", 0, 1)]), sec(8, &leb_u(0)),
            codesec(&[&[0x00], &i32c(3)]),
        ]);
        let mut r = rt(&m);
        let mut host = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            Err(BrowserError::WasmError)
        };
        r.run_start(&mut host).is_err() && is_i32(&call(&mut r, Vec::new()), 3)
    });

    // ---- memory ----
    let mem_mod = |body: &[u8], results: &[u8]| {
        module(&[typesec(&[(&[], results)]), funcsec(&[0]), memsec(1, Some(2)),
            exportsec(&[("f", 0, 0), ("mem", 2, 0)]), codesec(&[body])])
    };
    check!("memory.size", is_i32(&run1(&mem_mod(&[0x3f, 0], &[I32])), 1));
    check!("memory.grow ok then size", is_i32(&run1(&mem_mod(
        &cat(&[&i32c(1), &[0x40, 0, 0x1a, 0x3f, 0]]), &[I32])), 2));
    check!("memory.grow past max -1", is_i32(&run1(&mem_mod(
        &cat(&[&i32c(2), &[0x40, 0]]), &[I32])), -1));
    check!("memory.grow 0 returns old", is_i32(&run1(&mem_mod(
        &cat(&[&i32c(0), &[0x40, 0]]), &[I32])), 1));
    check!("store/load i32 roundtrip + offset", is_i32(&run1(&mem_mod(&cat(&[
        &i32c(16), &i32c(-12345), &[0x36, 2, 0],
        &i32c(12), &[0x28, 2, 4],
    ]), &[I32])), -12345));
    check!("load8_s sign extends", is_i32(&run1(&mem_mod(&cat(&[
        &i32c(0), &i32c(0x80), &[0x3a, 0, 0], &i32c(0), &[0x2c, 0, 0],
    ]), &[I32])), -128));
    check!("load8_u", is_i32(&run1(&mem_mod(&cat(&[
        &i32c(0), &i32c(0x80), &[0x3a, 0, 0], &i32c(0), &[0x2d, 0, 0],
    ]), &[I32])), 128));
    check!("load16_s / store16", is_i32(&run1(&mem_mod(&cat(&[
        &i32c(0), &i32c(0x8001), &[0x3b, 1, 0], &i32c(0), &[0x2e, 1, 0],
    ]), &[I32])), -32767));
    check!("i64 store/load32_u", is_i64(&run1(&mem_mod(&cat(&[
        &i32c(0), &i64c(-1), &[0x37, 3, 0], &i32c(0), &[0x35, 2, 0],
    ]), &[I64])), 4294967295));
    check!("f64 store/load", is_f64bits(&run1(&mem_mod(&cat(&[
        &i32c(0), &f64c(2.5), &[0x39, 3, 0], &i32c(0), &[0x2b, 3, 0],
    ]), &[F64])), 2.5f64.to_bits()));
    check!("load oob traps", run1(&mem_mod(
        &cat(&[&i32c(65536), &[0x28, 2, 0]]), &[I32])).is_err());
    check!("load at last byte ok", is_i32(&run1(&mem_mod(
        &cat(&[&i32c(65535), &[0x2d, 0, 0]]), &[I32])), 0));
    check!("store oob traps, no partial write visible after", {
        let mut r = rt(&mem_mod(&cat(&[
            &i32c(65534), &i32c(-1), &[0x36, 2, 0], &i32c(0),
        ]), &[I32]));
        call(&mut r, Vec::new()).is_err() && r.memories[0].data[65534] == 0
    });
    check!("align too large invalid", !loads(&mem_mod(
        &cat(&[&i32c(0), &[0x28, 3, 0]]), &[I32])));
    check!("load without memory invalid",
        !loads(&one(&[], &[I32], &cat(&[&i32c(0), &[0x28, 2, 0]]))));
    check!("memory.size without memory invalid",
        !loads(&one(&[], &[I32], &[0x3f, 0])));
    // Active data segment + memory.init on passive + drop.
    let data_mod = |body: &[u8], with_count: bool| {
        let mut secs = vec![
            typesec(&[(&[], &[I32])]), funcsec(&[0]), memsec(1, None),
            exportsec(&[("f", 0, 0)]),
        ];
        if with_count { secs.push(sec(12, &leb_u(2))); }
        secs.push(codesec(&[body]));
        secs.push(sec(11, &vec_of(&[
            cat(&[&[0], &i32c(100), &[0x0b], &leb_u(4), b"ABCD"]),
            cat(&[&[1], &leb_u(4), b"WXYZ"]),
        ])));
        module(&secs)
    };
    check!("active data segment readable", is_i32(&run1(&data_mod(
        &cat(&[&i32c(100), &[0x2d, 0, 0]]), true)), b'A' as i32));
    check!("memory.init passive + data.drop then init traps", {
        // init dst=0 src=0 n=4 from seg1; load byte; drop; init
        // again n=1 -> trap. Two functions would be cleaner;
        // use result of first phase and a second module.
        let phase1 = data_mod(&cat(&[
            &i32c(0), &i32c(0), &i32c(4), &[0xfc, 8, 1, 0],
            &i32c(0), &[0x2d, 0, 0],
        ]), true);
        let phase2 = data_mod(&cat(&[
            &[0xfc, 9, 1],
            &i32c(0), &i32c(0), &i32c(1), &[0xfc, 8, 1, 0],
            &i32c(0),
        ]), true);
        is_i32(&run1(&phase1), b'W' as i32) && run1(&phase2).is_err()
    });
    // Round 36: active segments are dropped at
    // instantiation, so memory.init from one traps (n > 0)
    // while n = 0 at offset 0 stays legal.
    check!("active data segment dropped", run1(&data_mod(&cat(&[
        &i32c(200), &i32c(0), &i32c(4), &[0xfc, 8, 0, 0],
        &i32c(200), &[0x2d, 0, 0],
    ]), true)).is_err()
        && is_i32(&run1(&data_mod(&cat(&[
            &i32c(0), &i32c(0), &i32c(0), &[0xfc, 8, 0, 0],
            &i32c(7),
        ]), true)), 7));
    check!("memory.init without data-count invalid", !loads(&data_mod(&cat(&[
        &i32c(0), &i32c(0), &i32c(0), &[0xfc, 8, 1, 0], &i32c(0),
    ]), false)));
    check!("data-count mismatch invalid", !loads(&module(&[
        memsec(1, None), sec(12, &leb_u(5)),
        sec(11, &vec_of(&[cat(&[&[1], &leb_u(0)])])),
    ])));
    check!("memory.copy/fill", is_i32(&run1(&mem_mod(&cat(&[
        &i32c(10), &i32c(0x41), &i32c(4), &[0xfc, 11, 0],
        &i32c(20), &i32c(10), &i32c(4), &[0xfc, 10, 0, 0],
        &i32c(23), &[0x2d, 0, 0],
    ]), &[I32])), 0x41));
    check!("memory.fill oob traps", run1(&mem_mod(&cat(&[
        &i32c(65535), &i32c(1), &i32c(2), &[0xfc, 11, 0], &i32c(0),
    ]), &[I32])).is_err());
    check!("memory.copy n=0 at end ok", is_i32(&run1(&mem_mod(&cat(&[
        &i32c(65536), &i32c(65536), &i32c(0), &[0xfc, 10, 0, 0], &i32c(9),
    ]), &[I32])), 9));
    check!("active data oob instantiation fails", {
        let m = load(&module(&[memsec(1, None),
            sec(11, &vec_of(&[cat(&[&[0], &i32c(65535), &[0x0b], &leb_u(2), b"AB"])])),
        ])).unwrap();
        Runtime::new(m, Vec::new()).is_err()
    });
    // Round 36: a negative active offset is a large u32
    // address and fails instantiation cleanly, no panic.
    check!("negative data offset fails cleanly", {
        let m = load(&module(&[memsec(1, None),
            sec(11, &vec_of(&[cat(&[&[0], &i32c(-1), &[0x0b], &leb_u(1), b"A"])])),
        ])).unwrap();
        Runtime::new(m, Vec::new()).is_err()
    });

    // ---- table / refs ----
    // f() -> i32; helper function g at index 1; table min 4.
    let table_mod = |body: &[u8], elem: Option<Vec<u8>>| {
        let mut secs = vec![
            typesec(&[(&[], &[I32])]), funcsec(&[0, 0]), tablesec(4, Some(8)),
            exportsec(&[("f", 0, 0), ("g", 0, 1), ("t", 1, 0)]),
        ];
        if let Some(e) = elem { secs.push(e); }
        secs.push(codesec(&[body, &i32c(42)]));
        module(&secs)
    };
    let active_elem = sec(9, &vec_of(&[cat(&[
        &[0], &i32c(1), &[0x0b], &leb_u(1), &leb_u(1),
    ])]));
    check!("table.size", is_i32(&run1(&table_mod(&[0xfc, 15, 0], None)), 4));
    check!("call_indirect through active elem", is_i32(&run1(&table_mod(
        &cat(&[&i32c(1), &[0x11, 0, 0]]), Some(active_elem.clone()))), 42));
    check!("call_indirect null traps", run1(&table_mod(
        &cat(&[&i32c(0), &[0x11, 0, 0]]), None)).is_err());
    check!("call_indirect oob traps", run1(&table_mod(
        &cat(&[&i32c(99), &[0x11, 0, 0]]), None)).is_err());
    check!("call_indirect type mismatch traps", {
        // type 1 is ()->() but table holds ()->i32 function.
        let m = module(&[
            typesec(&[(&[], &[I32]), (&[], &[])]),
            funcsec(&[0, 0]), tablesec(4, None),
            exportsec(&[("f", 0, 0)]),
            sec(9, &vec_of(&[cat(&[&[0], &i32c(0), &[0x0b], &leb_u(1), &leb_u(1)])])),
            codesec(&[&cat(&[&i32c(0), &[0x11, 1, 0], &i32c(0)]), &i32c(42)]),
        ]);
        run1(&m).is_err()
    });
    check!("ref.func + table.set/get + call_indirect", is_i32(&run1(&table_mod(&cat(&[
        &i32c(2), &[0xd2, 1, 0x26, 0],
        &i32c(2), &[0x25, 0, 0x1a],          // get, drop (funcref)
        &i32c(2), &[0x11, 0, 0],
    ]), None)), 42));
    check!("ref.null is_null", is_i32(&run1(&table_mod(
        &[0xd0, 0x70, 0xd1], None)), 1));
    check!("ref.func is_null 0 (declared via export)", is_i32(&run1(&table_mod(
        &[0xd2, 0, 0xd1], None)), 0));
    check!("ref.func undeclared invalid", !loads(&module(&[
        typesec(&[(&[], &[I32])]), funcsec(&[0, 0]),
        exportsec(&[("f", 0, 0)]),
        codesec(&[&[0xd2, 1, 0xd1], &i32c(0)]),
    ])));
    // Round 36: table.get on null returns null.
    check!("table.get null returns null", is_i32(&run1(&table_mod(&cat(&[
        &i32c(0), &[0x25, 0, 0xd1],
    ]), None)), 1));
    check!("table.get oob traps", run1(&table_mod(&cat(&[
        &i32c(99), &[0x25, 0, 0xd1],
    ]), None)).is_err());
    check!("table.set null then call_indirect traps", run1(&table_mod(&cat(&[
        &i32c(1), &[0xd0, 0x70, 0x26, 0],
        &i32c(1), &[0x11, 0, 0],
    ]), Some(active_elem.clone()))).is_err());
    // Round 36: table.grow [funcref delta] in spec order:
    // grow by 2 filling with ref.func 1 returns old size 4,
    // size becomes 6, new entries hold function 1.
    check!("table.grow operand order", {
        let m = table_mod(&cat(&[
            &[0xd2, 1], &i32c(2), &[0xfc, 16, 0],
        ]), None);
        let mut r = rt(&m);
        let res = call(&mut r, Vec::new());
        is_i32(&res, 4) && r.table.len() == 6
            && r.table[4] == Some(1) && r.table[5] == Some(1)
    });
    // Declared maximum (8) honoured at the boundary:
    // grow by 4 reaches exactly 8, grow by 5 fails as -1
    // with the table unchanged; delta -1 (u32 max) fails.
    check!("table.grow declared max boundary", {
        let grow = |delta: i32| {
            let m = table_mod(&cat(&[
                &[0xd0, 0x70], &i32c(delta), &[0xfc, 16, 0],
            ]), None);
            let mut r = rt(&m);
            let res = call(&mut r, Vec::new());
            (res, r.table.len())
        };
        let (at, at_len) = grow(4);
        let (past, past_len) = grow(5);
        let (huge, huge_len) = grow(-1);
        is_i32(&at, 4) && at_len == 8
            && is_i32(&past, -1) && past_len == 4
            && is_i32(&huge, -1) && huge_len == 4
    });
    check!("table.fill + call_indirect", is_i32(&run1(&table_mod(&cat(&[
        &i32c(0), &[0xd2, 1], &i32c(4), &[0xfc, 17, 0],
        &i32c(3), &[0x11, 0, 0],
    ]), None)), 42));
    check!("table.copy", is_i32(&run1(&table_mod(&cat(&[
        &i32c(2), &i32c(1), &i32c(1), &[0xfc, 14, 0, 0],
        &i32c(2), &[0x11, 0, 0],
    ]), Some(active_elem.clone()))), 42));
    check!("table.init passive + elem.drop", {
        let passive = sec(9, &vec_of(&[cat(&[&[1, 0], &leb_u(1), &leb_u(1)])]));
        let ok = table_mod(&cat(&[
            &i32c(0), &i32c(0), &i32c(1), &[0xfc, 12, 0, 0],
            &i32c(0), &[0x11, 0, 0],
        ]), Some(passive.clone()));
        let dropped = table_mod(&cat(&[
            &[0xfc, 13, 0],
            &i32c(0), &i32c(0), &i32c(1), &[0xfc, 12, 0, 0],
            &i32c(0),
        ]), Some(passive));
        is_i32(&run1(&ok), 42) && run1(&dropped).is_err()
    });
    // Round 36: active elem segment dropped, table.init
    // from it traps.
    check!("active elem segment dropped", run1(&table_mod(&cat(&[
        &i32c(3), &i32c(0), &i32c(1), &[0xfc, 12, 0, 0],
        &i32c(3), &[0x11, 0, 0],
    ]), Some(active_elem.clone()))).is_err());
    check!("table.init declarative invalid", !loads(&table_mod(&cat(&[
        &i32c(0), &i32c(0), &i32c(0), &[0xfc, 12, 0, 0], &i32c(0),
    ]), Some(sec(9, &vec_of(&[cat(&[&[3, 0], &leb_u(1), &leb_u(1)])]))))));
    check!("active elem oob instantiation fails", {
        let m = load(&table_mod(&i32c(0), Some(sec(9, &vec_of(&[cat(&[
            &[0], &i32c(4), &[0x0b], &leb_u(1), &leb_u(1),
        ])]))))).unwrap();
        Runtime::new(m, Vec::new()).is_err()
    });
    check!("elem func index oob invalid", !loads(&table_mod(&i32c(0),
        Some(sec(9, &vec_of(&[cat(&[&[0], &i32c(0), &[0x0b], &leb_u(1), &leb_u(99)])]))))));

    // ---- imported memory/table boundary ----
    // Round 36: load accepts (valid module), instantiation
    // fails instead of silently empty memory/table.
    check!("imported memory instantiation fails", {
        let m = module(&[
            typesec(&[(&[], &[I32])]),
            sec(2, &vec_of(&[cat(&[&name("env"), &name("mem"), &[2], &limits(1, None)])])),
            funcsec(&[0]), exportsec(&[("f", 0, 0)]),
            codesec(&[&[0x3f, 0]]),
        ]);
        loads(&m) && Runtime::new(load(&m).unwrap(), Vec::new()).is_err()
    });
    check!("imported table instantiation fails", {
        let m = module(&[
            typesec(&[(&[], &[I32])]),
            sec(2, &vec_of(&[cat(&[&name("env"), &name("t"), &[1, 0x70], &limits(4, None)])])),
            funcsec(&[0]), exportsec(&[("f", 0, 0)]),
            codesec(&[&[0xfc, 15, 0]]),
        ]);
        loads(&m) && Runtime::new(load(&m).unwrap(), Vec::new()).is_err()
    });

    // ---- validation rejections ----
    check!("type mismatch i32.add f64", !loads(&one(&[], &[I32],
        &cat(&[&f64c(1.0), &i32c(1), &[0x6a]]))));
    check!("stack underflow", !loads(&one(&[], &[I32], &[0x6a])));
    check!("extra stack value", !loads(&one(&[], &[I32],
        &cat(&[&i32c(1), &i32c(2)]))));
    check!("wrong result type", !loads(&one(&[], &[I64], &i32c(1))));
    check!("unknown local", !loads(&one(&[], &[I32], &[0x20, 0])));
    check!("unknown global", !loads(&one(&[], &[I32], &[0x23, 0])));
    check!("unknown function call", !loads(&one(&[], &[], &[0x10, 5])));
    check!("br depth oob", !loads(&one(&[], &[], &[0x0c, 1])));
    check!("br_table arity mismatch", !loads(&one(&[], &[], &cat(&[
        &[0x02, I32, 0x02, 0x40], &i32c(0), &[0x0e, 1, 0, 1, 0x0b, 0x0b, 0x1a],
    ]))));
    check!("untyped select funcref invalid", !loads(&table_mod(&cat(&[
        &[0xd2, 0, 0xd0, 0x70], &i32c(1), &[0x1b, 0xd1],
    ]), None)));
    check!("if no else with result invalid", !loads(&one(&[], &[I32], &cat(&[
        &i32c(1), &[0x04, I32], &i32c(2), &[0x0b],
    ]))));
    check!("unreachable polymorphism validates, traps at run", {
        let m = one(&[], &[I32], &[0x00, 0x6a]);
        loads(&m) && run1(&m).is_err()
    });
    check!("dead code after br validates", loads(&one(&[], &[I32], &cat(&[
        &[0x02, I32], &i32c(1), &[0x0c, 0, 0x1a, 0x0b],
    ]))));
    check!("block type index oob", !loads(&one(&[], &[], &[0x02, 9, 0x0b])));
    check!("call arg type mismatch", !loads(&module(&[
        typesec(&[(&[], &[]), (&[I32], &[])]), funcsec(&[0, 1]),
        codesec(&[&cat(&[&f64c(1.0), &[0x10, 1]]), &[]]),
    ])));
    check!("select operand mismatch", !loads(&one(&[], &[I32], &cat(&[
        &i32c(1), &i64c(2), &i32c(1), &[0x1b],
    ]))));
    check!("global init wrong type", !loads(&module(&[
        sec(6, &vec_of(&[cat(&[&[I32, 0], &i64c(1), &[0x0b]])])),
    ])));
    check!("data segment memory index oob (active)", !loads(&module(&[
        memsec(1, None),
        sec(11, &vec_of(&[cat(&[&[2], &leb_u(3), &i32c(0), &[0x0b], &leb_u(0)])])),
    ])));
    check!("call_func oob errs", {
        let mut r = rt(&one(&[], &[I32], &i32c(1)));
        let mut host = |_: usize, _: Vec<Value>| -> Result<Vec<Value>, BrowserError> {
            Err(BrowserError::WasmError)
        };
        r.call_func(99, Vec::new(), &mut host).is_err()
    });
    // Pub-field mutation bypasses load-time validation, but
    // a branch escaping the function now traps (round 36).
    check!("mutated body br escaping traps", {
        let mut m = load(&one(&[], &[], &[])).unwrap();
        m.functions[0].body = vec![Instr::Br(5)];
        let mut r = Runtime::new(m, Vec::new()).unwrap();
        call(&mut r, Vec::new()).is_err()
    });

    // Round 36: bulk work is fuel-charged per byte/element,
    // checked before mutation.
    check!("bulk memory.fill charged per byte", {
        let m = mem_mod(&cat(&[
            &i32c(0), &i32c(0x41), &i32c(65536), &[0xfc, 11, 0],
            &i32c(65535), &[0x2d, 0, 0],
        ]), &[I32]);
        let mut r = rt(&m);
        r.set_fuel_budget(10);
        let trapped = call(&mut r, Vec::new()).is_err();
        let untouched = r.memories[0].data[65535] == 0;
        let mut r2 = rt(&m);
        r2.set_fuel_budget(70000);
        trapped && untouched
            && is_i32(&call(&mut r2, Vec::new()), 0x41)
    });
    // Round 36: negative active elem offset fails cleanly.
    check!("negative elem offset fails cleanly", {
        let m = load(&table_mod(&i32c(0), Some(sec(9, &vec_of(&[cat(&[
            &[0], &i32c(-1), &[0x0b], &leb_u(1), &leb_u(1),
        ])]))))).unwrap();
        Runtime::new(m, Vec::new()).is_err()
    });
    // Imported global of the wrong type fails instantiation.
    check!("imported global type checked", {
        let m = load(&imp_global(0, &[0x23, 0])).unwrap();
        Runtime::new(m, vec![Value::F64(1.0)]).is_err()
    });

    // Attempt 11 (exec goals): wrapping casts at the
    // 2^31 / u32 extremes and the pages() requires guard
    // at the cap boundary. Behaviour pinned bit-identical
    // to the casts: funcrefs wrap to negative i32,
    // negative addresses wrap to high u32 and trap, an
    // oversized mutated memory reports its page count
    // and grow fails as -1 without a fuel trap.
    check!("attempt11 ref.func/table.get wrap extremes", {
        let mut ok = true;
        let mut seed = 0x9e37_79b9u32;
        let mut vals = vec![0, 1, 0x7fff_ffff, 0x8000_0000,
            0xffff_fffe, 0xffff_ffff];
        for _ in 0..32 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            vals.push(seed);
        }
        for f in vals {
            let mut m = load(&table_mod(&i32c(0), None)).unwrap();
            m.functions[0].body = vec![Instr::RefFunc(f)];
            let mut r = Runtime::new(m, Vec::new()).unwrap();
            ok &= is_i32(&call(&mut r, Vec::new()), f as i32);
            let mut m = load(&table_mod(&i32c(0), None)).unwrap();
            m.functions[0].body = vec![
                Instr::Const(Value::I32(0)), Instr::TableGet(0)];
            let mut r = Runtime::new(m, Vec::new()).unwrap();
            r.table[0] = Some(f);
            ok &= is_i32(&call(&mut r, Vec::new()), f as i32);
        }
        ok
    });
    check!("attempt11 load/store addr wrap extremes", {
        let mut ok = true;
        let mut cases = vec![
            (-1, 0), (i32::MIN, 0), (-1, u32::MAX),
            (0, 65535), (0, 65536), (65535, 0),
            (65536, 0), (i32::MAX, 1), (-65536, 65536),
        ];
        let mut seed = 0x2545_f491u32;
        for _ in 0..32 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            cases.push((seed as i32, seed & 0x1_ffff));
        }
        for (addr, off) in cases {
            let base = addr as u32 as u64 + off as u64;
            let mut m = load(&mem_mod(&i32c(0), &[I32])).unwrap();
            m.functions[0].body = vec![
                Instr::Const(Value::I32(addr)),
                Instr::Load(0x2d, 0, off)];
            let mut r = Runtime::new(m, Vec::new()).unwrap();
            let res = call(&mut r, Vec::new());
            ok &= if base < 65536 {
                is_i32(&res, 0)
            } else {
                res.is_err()
            };
            let mut m = load(&mem_mod(&i32c(0), &[I32])).unwrap();
            m.functions[0].body = vec![
                Instr::Const(Value::I32(addr)),
                Instr::Const(Value::I32(-1)),
                Instr::Store(0x36, 2, off),
                Instr::Const(Value::I32(-1))];
            let mut r = Runtime::new(m, Vec::new()).unwrap();
            let res = call(&mut r, Vec::new());
            ok &= if base + 4 <= 65536 {
                is_i32(&res, -1)
                    && r.memories[0].data[base as usize] == 0xff
            } else {
                res.is_err()
                    && r.memories[0].data.iter().all(|b| *b == 0)
            };
        }
        ok
    });
    check!("attempt11 memory.grow delta extremes",
        is_i32(&run1(&mem_mod(&cat(&[&i32c(-1), &[0x40, 0]]), &[I32])), -1)
        && is_i32(&run1(&mem_mod(&cat(&[&i32c(i32::MIN), &[0x40, 0]]), &[I32])), -1)
        && is_i32(&run1(&mem_mod(&cat(&[&i32c(1), &[0x40, 0]]), &[I32])), 1));
    check!("attempt11 memory.size/grow cap boundary", {
        let mut m = load(&mem_mod(&i32c(0), &[I32])).unwrap();
        m.functions[0].body = vec![Instr::MemorySize];
        let mut r = Runtime::new(m, Vec::new()).unwrap();
        r.memories[0].data.resize(268435456, 0);
        let at_cap = is_i32(&call(&mut r, Vec::new()), 4096);
        r.memories[0].data.resize(268435456 + 65536, 0);
        let past_cap = is_i32(&call(&mut r, Vec::new()), 4097);
        r.module.functions[0].body = vec![
            Instr::Const(Value::I32(-1)), Instr::MemoryGrow];
        r.set_fuel_budget(10);
        let grow_huge = is_i32(&call(&mut r, Vec::new()), -1);
        r.module.functions[0].body = vec![
            Instr::Const(Value::I32(1)), Instr::MemoryGrow];
        let grow_one = is_i32(&call(&mut r, Vec::new()), -1);
        at_cap && past_cap && grow_huge && grow_one
            && r.memories[0].data.len() == 268435456 + 65536
    });

    let (pass, fail) = unsafe { (PASS, FAIL) };
    println!("{}/{} passed", pass, pass + fail);
    if fail > 0 { std::process::exit(1); }
}
