// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected values are hand/Python-computed from the GGML
// block layouts in the source header (llama.cpp ggml-quants
// transcription) and from an independent per-element
// reference implementation below, not from the component.
// Run against contract-stripped Rust:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[(targets|total)' \
//     src/lib.rt | sed -e 's/, Drop)/)/g' > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-dequant && timeout 60 /tmp/diff-dequant
// (Delete tests/lib.rs afterwards; it is generated.)
// Round 30: short xsums is Err (was a panic pin,
// inverted); BF16 has one message; MAX_COLS boundary
// checks below (Jeff method). Round 31: non-finite
// weights/scales are Err on every path (inf/NaN Ok pins
// inverted), block fns return Result, short block Err.
// Round 37: ACT_B activation bound, NaN x Err on quant
// paths, dot/sum saturation pins at the end.
#[path = "lib.rs"]
mod lib;
use lib::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3 + 1e-5 * b.abs()
}
fn panics<F: FnOnce()>(f: F) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err()
}
// Deterministic pseudo-random bytes / activations.
fn lcg_bytes(n: usize, seed: u32) -> Vec<u8> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 24) as u8
        })
        .collect()
}
fn lcg_x(n: usize, seed: u32) -> Vec<f32> {
    lcg_bytes(n, seed)
        .iter()
        .map(|&b| (b as f32 - 128.0) / 128.0)
        .collect()
}
fn f16b(v: u16) -> [u8; 2] {
    v.to_le_bytes()
}
// Independent reference: value of element i of a row, written
// per-element from the layout spec (no block loops shared
// with lib.rt). Only the types the component implements.
fn ref_elem(ty: u32, data: &[u8], i: usize) -> f32 {
    let rd16 = |o: usize| f16_to_f32(u16::from_le_bytes([data[o], data[o + 1]]));
    match ty {
        0 => f32::from_le_bytes(data[i * 4..i * 4 + 4].try_into().unwrap()),
        1 => rd16(i * 2),
        2 => {
            let (b, l) = (i / 32, i % 32);
            let nib = if l < 16 {
                data[b * 18 + 2 + l] & 0xF
            } else {
                data[b * 18 + 2 + l - 16] >> 4
            };
            rd16(b * 18) * (nib as f32 - 8.0)
        }
        3 | 6 | 7 => {
            let (b, l) = (i / 32, i % 32);
            let (bb, qs_off) = match ty {
                3 => (20, 4),
                6 => (22, 6),
                _ => (24, 8),
            };
            let blk = b * bb;
            let d = rd16(blk);
            let m = if ty == 6 { 0.0 } else { rd16(blk + 2) };
            let qh = if ty == 3 {
                0
            } else {
                let o = if ty == 6 { blk + 2 } else { blk + 4 };
                u32::from_le_bytes(data[o..o + 4].try_into().unwrap())
            };
            let byte = data[blk + qs_off + (l % 16)];
            let nib = if l < 16 { byte & 0xF } else { byte >> 4 } as u32;
            let q = nib | (((qh >> l) & 1) << 4);
            if ty == 6 {
                d * (q as f32 - 16.0)
            } else {
                d * q as f32 + m
            }
        }
        8 => {
            let (b, l) = (i / 32, i % 32);
            rd16(b * 34) * data[b * 34 + 2 + l] as i8 as f32
        }
        12 => {
            let (b, l) = (i / 256, i % 256);
            let blk = b * 144;
            let (d, dmin) = (rd16(blk), rd16(blk + 2));
            let q = &data[blk + 4..blk + 16];
            let j = l / 32;
            let (sc, m) = if j < 4 {
                (q[j] & 63, q[j + 4] & 63)
            } else {
                (
                    (q[j + 4] & 0xF) | ((q[j - 4] >> 6) << 4),
                    (q[j + 4] >> 4) | ((q[j] >> 6) << 4),
                )
            };
            let byte = data[blk + 16 + (l / 64) * 32 + (l % 32)];
            let nib = if (l % 64) < 32 { byte & 0xF } else { byte >> 4 };
            d * sc as f32 * nib as f32 - dmin * m as f32
        }
        14 => {
            let (b, l) = (i / 256, i % 256);
            let blk = b * 210;
            let d = rd16(blk + 208);
            let (half, r) = (l / 128, l % 128);
            let (lane, ll) = (r / 32, r % 32);
            let ql = data[blk + half * 64 + (lane % 2) * 32 + ll];
            let qh = data[blk + 128 + half * 32 + ll];
            let lo = if lane < 2 { ql & 0xF } else { ql >> 4 };
            let hi = (qh >> (lane * 2)) & 3;
            let q = (lo | (hi << 4)) as i32 - 32;
            let scale = data[blk + 192 + half * 8 + lane * 2 + ll / 16] as i8;
            d * scale as f32 * q as f32
        }
        _ => panic!("ref_elem ty {ty}"),
    }
}
fn ref_row(ty: u32, data: &[u8], n: usize) -> Vec<f32> {
    (0..n).map(|i| ref_elem(ty, data, i)).collect()
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok { println!("FAIL {name}"); }
        assert!(ok, "FAIL {name}");
        pass += 1;
        println!("PASS {name}");
    };

    // row_bytes: full ggml_block table as transcribed, plus
    // unknown / non-multiple / zero.
    check("row-bytes-table", row_bytes(0, 10) == Some(40)
        && row_bytes(1, 10) == Some(20) && row_bytes(2, 64) == Some(36)
        && row_bytes(3, 32) == Some(20) && row_bytes(6, 32) == Some(22)
        && row_bytes(7, 32) == Some(24) && row_bytes(8, 32) == Some(34)
        && row_bytes(9, 32) == Some(36) && row_bytes(12, 512) == Some(288)
        && row_bytes(14, 256) == Some(210) && row_bytes(30, 7) == Some(14)
        && row_bytes(27, 3) == Some(24));
    check("row-bytes-none", row_bytes(31, 32).is_none()
        && row_bytes(999, 32).is_none() && row_bytes(12, 255).is_none()
        && row_bytes(2, 33).is_none() && row_bytes(12, 0) == Some(0)
        && row_bytes(0, 0) == Some(0));

    // Q4_0 exact: d=0.5, byte l = ((15-l)<<4)|l.
    let mut blk = vec![0u8; 18];
    blk[0..2].copy_from_slice(&f16b(0x3800));
    for l in 0..16 {
        blk[2 + l] = (((15 - l) as u8) << 4) | l as u8;
    }
    let mut out = [0.0f32; 32];
    dequant_q4_0_block(&blk, &mut out).unwrap();
    check("q4_0-exact", (0..16).all(|l| out[l] == 0.5 * (l as f32 - 8.0)
        && out[16 + l] == 0.5 * (7.0 - l as f32)));

    // Q8_0 exact: d=0.25, qs = -128, 127, then l-16.
    let mut blk = vec![0u8; 34];
    blk[0..2].copy_from_slice(&f16b(0x3400));
    blk[2] = (-128i8) as u8;
    blk[3] = 127;
    for l in 2..32 {
        blk[2 + l] = (l as i8 - 16) as u8;
    }
    let mut out = [0.0f32; 32];
    dequant_q8_0_block(&blk, &mut out).unwrap();
    check("q8_0-exact", out[0] == -32.0 && out[1] == 31.75
        && (2..32).all(|l| out[l] == 0.25 * (l as f32 - 16.0)));

    // Q4_1 exact: d=0.5, m=1.0, nibbles as Q4_0 above.
    let mut blk = vec![0u8; 20];
    blk[0..2].copy_from_slice(&f16b(0x3800));
    blk[2..4].copy_from_slice(&f16b(0x3c00));
    for l in 0..16 {
        blk[4 + l] = (((15 - l) as u8) << 4) | l as u8;
    }
    let mut out = [0.0f32; 32];
    dequant_row(3, &blk, &mut out).unwrap();
    check("q4_1-exact", (0..16).all(|l| out[l] == 0.5 * l as f32 + 1.0
        && out[16 + l] == 0.5 * (15 - l) as f32 + 1.0));

    // Q5_0 exact: d=0.5, qs zero, qh bits 0 and 31 set:
    // out[0] and out[31] get the +16, value 0; rest -8.
    let mut blk = vec![0u8; 22];
    blk[0..2].copy_from_slice(&f16b(0x3800));
    blk[2..6].copy_from_slice(&0x8000_0001u32.to_le_bytes());
    let mut out = [0.0f32; 32];
    dequant_row(6, &blk, &mut out).unwrap();
    check("q5_0-exact", out[0] == 0.0 && out[31] == 0.0
        && out.iter().enumerate().all(|(i, &v)| i == 0 || i == 31 || v == -8.0));

    // Q5_1 exact: d=0.5, m=-1.0, qs zero, qh bits 0 and 16.
    let mut blk = vec![0u8; 24];
    blk[0..2].copy_from_slice(&f16b(0x3800));
    blk[2..4].copy_from_slice(&f16b(0xbc00));
    blk[4..8].copy_from_slice(&0x0001_0001u32.to_le_bytes());
    let mut out = [0.0f32; 32];
    dequant_row(7, &blk, &mut out).unwrap();
    check("q5_1-exact", out[0] == 7.0 && out[16] == 7.0
        && out.iter().enumerate().all(|(i, &v)| i == 0 || i == 16 || v == -1.0));

    // Q4_K crafted: d=1, dmin=0.5, sc=[1,2,3,4,17,34,51,63],
    // m=[8,7,6,5,20,40,60,63] packed per get_scale_min_k4
    // (Python-packed scales bytes below), qs[i]=((i%16)<<4)
    // |((i*7)%16). Spot values Python-computed, exact.
    let mut blk = vec![0u8; 144];
    blk[0..2].copy_from_slice(&f16b(0x3c00));
    blk[2..4].copy_from_slice(&f16b(0x3800));
    blk[4..16].copy_from_slice(&[65, 130, 195, 196, 72, 135, 198, 197, 65, 130, 195, 255]);
    for i in 0..128 {
        blk[16 + i] = (((i % 16) as u8) << 4) | ((i * 7) % 16) as u8;
    }
    let mut out = [0.0f32; 256];
    dequant_q4k_block(&blk, &mut out).unwrap();
    let spots = [(0, -4.0), (1, 3.0), (31, 5.0), (32, -3.5), (33, -1.5),
        (63, 26.5), (64, -3.0), (96, -2.5), (128, -10.0), (160, -20.0),
        (192, -30.0), (224, -31.5), (255, 913.5)];
    check("q4k-crafted-spots", spots.iter().all(|&(i, v)| out[i] == v));
    check("q4k-crafted-sum", out.iter().sum::<f32>() == 38656.0);
    check("q4k-vs-ref", out == ref_row(12, &blk, 256).as_slice());

    // Q6_K: d=0.5 (LAST two bytes), scales[g]=g-4 (incl.
    // negative), ql=qh=0 -> q=-32, out = -16*scale per 16.
    let mut blk = vec![0u8; 210];
    for g in 0..16 {
        blk[192 + g] = (g as i8 - 4) as u8;
    }
    blk[208..210].copy_from_slice(&f16b(0x3800));
    let mut out = [0.0f32; 256];
    dequant_q6k_block(&blk, &mut out).unwrap();
    check("q6k-zero-q", (0..16).all(|g| (0..16).all(|l|
        out[g * 16 + l] == -16.0 * (g as f32 - 4.0))));
    // ql=qh=0xFF -> q=31, out = 15.5*scale.
    for b in blk[0..192].iter_mut() {
        *b = 0xFF;
    }
    dequant_q6k_block(&blk, &mut out).unwrap();
    check("q6k-max-q", (0..16).all(|g| (0..16).all(|l|
        out[g * 16 + l] == 15.5 * (g as f32 - 4.0))));
    // Lane mapping: d=1, scales[g]=g+1, ql[0]=0x21,
    // ql[32]=0x43, qh[0]=0xE4, rest zero (q=-32 elsewhere).
    // Python: out[0]=-31, out[32]=3*-13, out[64]=5*2,
    // out[96]=7*20, out[16]=2*-32 (scale boundary),
    // out[128]=9*-32 (second 128 chunk).
    let mut blk = vec![0u8; 210];
    blk[0] = 0x21;
    blk[32] = 0x43;
    blk[128] = 0xE4;
    for g in 0..16 {
        blk[192 + g] = (g + 1) as u8;
    }
    blk[208..210].copy_from_slice(&f16b(0x3c00));
    dequant_q6k_block(&blk, &mut out).unwrap();
    check("q6k-lanes", out[0] == -31.0 && out[32] == -39.0 && out[64] == 10.0
        && out[96] == 140.0 && out[16] == -64.0 && out[128] == -288.0);
    check("q6k-vs-ref", out == ref_row(14, &blk, 256).as_slice());

    // F32 / F16 rows exact, incl f16 subnormal/-0. Round
    // 31: inf/NaN elements are Err (was Ok pin, inverted),
    // out untouched.
    let data: Vec<u8> = [1.5f32, -0.25, 100.0].iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut out = [0.0f32; 3];
    dequant_row(0, &data, &mut out).unwrap();
    check("f32-row", out == [1.5, -0.25, 100.0]);
    let data: Vec<u8> = [0x3c00u16, 0x0001, 0x8000, 0x7bff, 0xfbff]
        .iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut out = [0.0f32; 5];
    dequant_row(1, &data, &mut out).unwrap();
    check("f16-row", out[0] == 1.0 && out[1] == 5.960464477539063e-8
        && out[2] == 0.0 && out[2].is_sign_negative()
        && out[3] == 65504.0 && out[4] == -65504.0);
    check("f16-row-nonfinite-err", {
        let mut ok = true;
        for bits in [0x7c00u16, 0xfc00, 0x7e00, 0xffff, 0x7d00] {
            let data: Vec<u8> = [0x3c00u16, bits].iter()
                .flat_map(|v| v.to_le_bytes()).collect();
            let mut o = [7.0f32; 2];
            ok &= dequant_row(1, &data, &mut o) == Err("non-finite weight")
                && o == [7.0, 7.0];
        }
        ok
    });

    // Random rows vs independent reference, every implemented
    // type, multi-block where applicable (exact equality:
    // same per-element arithmetic).
    let mut ok = true;
    for (ty, n, bb) in [(0u32, 37usize, 4usize), (1, 37, 2), (2, 64, 18),
        (3, 64, 20), (6, 64, 22), (7, 64, 24), (8, 64, 34),
        (12, 512, 144), (14, 512, 210)] {
        let nbytes = if ty <= 1 { n * bb } else { n / 32 * bb.min(34) };
        let nbytes = if ty >= 12 { n / 256 * bb } else { nbytes };
        let mut data = lcg_bytes(nbytes, 0xC0FFEE + ty);
        if ty == 0 {
            data = (0..n).flat_map(|i| ((i % 13) as f32 * 0.5 - 3.0).to_le_bytes()).collect();
        }
        if ty == 1 {
            data = (0..n).flat_map(|i| f16b(0x3400 + ((i % 32) as u16) * 32)).collect();
        }
        // Keep d/dmin/scales sane: overwrite f16 scale fields
        // with 0.5-ish values so magnitudes stay finite.
        if ty >= 2 {
            let blocks = nbytes / bb;
            for b in 0..blocks {
                let o = if ty == 14 { b * bb + 208 } else { b * bb };
                data[o..o + 2].copy_from_slice(&f16b(0x3800));
                if ty == 12 || ty == 3 || ty == 7 {
                    data[b * bb + 2..b * bb + 4].copy_from_slice(&f16b(0x3400));
                }
            }
        }
        let mut out = vec![0.0f32; n];
        dequant_row(ty, &data, &mut out).unwrap();
        // Bitwise compare (finite data; round 31 rejects
        // non-finite weights, pinned separately).
        let r = ref_row(ty, &data, n);
        ok &= out.iter().zip(&r).all(|(a, b)| a.to_bits() == b.to_bits());
    }
    check("random-rows-vs-ref", ok);

    // Errors: unknown type, known-but-unimplemented, BF16's
    // one message (round 30), length mismatches.
    let mut out = [0.0f32; 32];
    check("err-unknown", dequant_row(31, &[0; 32], &mut out) == Err("unknown ggml type")
        && dequant_dot(999, &[], &[]) == Err("unknown ggml type")
        && dequant_dot_scalar(31, &[], &[]) == Err("unknown ggml type"));
    check("err-known-unimplemented",
        [9u32, 10, 11, 13, 15, 16, 20, 24, 28].iter().all(|&ty| {
            let n = if ty == 20 || ty == 9 { 32 } else if ty >= 24 { 1 } else { 256 };
            let mut o = vec![0.0f32; n];
            let data = vec![0u8; row_bytes(ty, n).unwrap()];
            dequant_row(ty, &data, &mut o)
                == Err("ggml type known but no dequantiser implemented")
        }));
    check("err-bf16-messages", {
        let mut o = [0.0f32; 2];
        dequant_row(30, &[0; 4], &mut o) == Err("BF16 weights not supported")
            && dequant_dot(30, &[0; 4], &[1.0, 1.0])
                == Err("BF16 weights not supported")
            && dequant_dot_scalar(30, &[0; 4], &[1.0, 1.0])
                == Err("BF16 weights not supported")
            && dequant_dot_xsums(30, &[0; 4], &[1.0, 1.0], &[])
                == Err("BF16 weights not supported")
            && dequant_dot_multiacc(30, &[0; 4], &[1.0, 1.0], &[])
                == Err("BF16 weights not supported")
    });
    check("err-lengths", {
        let mut o = [0.0f32; 33];
        dequant_row(2, &[0; 18], &mut o)
            == Err("row length is not a whole number of blocks")
            && dequant_row(2, &[0; 17], &mut [0.0; 32])
                == Err("row byte length does not match element count")
            && dequant_dot(2, &[0; 18], &[0.0; 31]) == Err("row length mismatch")
            && dequant_dot(12, &[0; 144], &[0.0; 255]) == Err("row length mismatch")
            && dequant_dot_multiacc(0, &[0; 4], &[1.0], &[])
                == Err("multiacc: type not implemented")
    });
    check("empty-rows-ok", [0u32, 1, 2, 3, 6, 7, 8, 12, 14].iter().all(|&ty| {
        dequant_row(ty, &[], &mut []).is_ok()
            && dequant_dot(ty, &[], &[]) == Ok(0.0)
            && dequant_dot_scalar(ty, &[], &[]) == Ok(0.0)
    }));

    // Block fns: short input is Err (round 30 no-op,
    // round 31 Err; was a panic), over-long truncated,
    // extra out untouched.
    check("block-short-err", {
        let mut o = [7.0f32; 256];
        dequant_q4k_block(&[0; 143], &mut o) == Err("block too short")
            && dequant_q6k_block(&[0; 210], &mut o[..255]) == Err("block too short")
            && dequant_q4_0_block(&[0; 17], &mut o[..32]) == Err("block too short")
            && dequant_q8_0_block(&[0; 34], &mut o[..31]) == Err("block too short")
            && o.iter().all(|&v| v == 7.0)
    });
    check("block-overlong-truncates", {
        let mut blk = vec![0u8; 200];
        blk[0..2].copy_from_slice(&f16b(0x3c00));
        let mut out = [7.0f32; 300];
        dequant_q4k_block(&blk, &mut out).unwrap();
        out[256..].iter().all(|&v| v == 7.0)
    });

    // Basis vectors: dequant_dot at x=e_k is exactly the
    // dequantised element (all paths), for every type.
    let mut ok = true;
    for (ty, n, bb) in [(0u32, 32usize, 4usize), (1, 32, 2), (2, 32, 18),
        (3, 32, 20), (6, 32, 22), (7, 32, 24), (8, 32, 34),
        (12, 256, 144), (14, 256, 210)] {
        let nbytes = if ty <= 1 { n * bb } else { bb };
        let mut data = lcg_bytes(nbytes, 0xBEEF + ty);
        if ty == 0 {
            data = (0..n).flat_map(|i| (i as f32 * 0.5 - 8.0).to_le_bytes()).collect();
        }
        if ty == 1 {
            data = (0..n).flat_map(|i| f16b(0x3800 + (i as u16) * 16)).collect();
        }
        if ty >= 2 {
            let o = if ty == 14 { 208 } else { 0 };
            data[o..o + 2].copy_from_slice(&f16b(0x3800));
            if ty == 12 || ty == 3 || ty == 7 {
                data[2..4].copy_from_slice(&f16b(0x3400));
            }
        }
        let row = ref_row(ty, &data, n);
        for k in [0, 1, 15, 16, 31, n - 1] {
            if k >= n {
                continue;
            }
            let mut x = vec![0.0f32; n];
            x[k] = 1.0;
            ok &= dequant_dot(ty, &data, &x) == Ok(row[k]);
            ok &= dequant_dot_scalar(ty, &data, &x) == Ok(row[k]);
            if matches!(ty, 2 | 3 | 6 | 7 | 8 | 12 | 14) {
                let xsums: Vec<f32> = x.chunks_exact(32).map(|c| c.iter().sum()).collect();
                ok &= dequant_dot_multiacc(ty, &data, &x, &xsums) == Ok(row[k]);
            }
        }
    }
    check("basis-vector-exact", ok);

    // Consistency on random activations: dot / scalar /
    // multiacc / xsums vs reference row + naive dot, to
    // float rounding (summation orders differ by design).
    let mut ok = true;
    for (ty, n, bb) in [(0u32, 96usize, 4usize), (1, 96, 2), (2, 96, 18),
        (3, 96, 20), (6, 96, 22), (7, 96, 24), (8, 96, 34),
        (12, 512, 144), (14, 512, 210)] {
        let nbytes = if ty <= 1 { n * bb } else if ty >= 12 { n / 256 * bb } else { n / 32 * bb };
        let mut data = lcg_bytes(nbytes, 0xF00D + ty);
        if ty == 0 {
            data = (0..n).flat_map(|i| ((i % 17) as f32 * 0.25 - 2.0).to_le_bytes()).collect();
        }
        if ty == 1 {
            data = (0..n).flat_map(|i| f16b(0x3400 + ((i % 32) as u16) * 32)).collect();
        }
        if ty >= 2 {
            for b in 0..nbytes / bb {
                let o = if ty == 14 { b * bb + 208 } else { b * bb };
                data[o..o + 2].copy_from_slice(&f16b(0x3800));
                if ty == 12 || ty == 3 || ty == 7 {
                    data[b * bb + 2..b * bb + 4].copy_from_slice(&f16b(0x3400));
                }
            }
        }
        let x = lcg_x(n, 0xABCD + ty);
        let row = ref_row(ty, &data, n);
        let expect: f32 = row.iter().zip(&x).map(|(a, b)| a * b).sum();
        ok &= close(dequant_dot(ty, &data, &x).unwrap(), expect);
        ok &= close(dequant_dot_scalar(ty, &data, &x).unwrap(), expect);
        let xsums: Vec<f32> = x.chunks_exact(32).map(|c| sum_f32(c)).collect();
        ok &= close(dequant_dot_xsums(ty, &data, &x, &xsums).unwrap(), expect);
        if matches!(ty, 2 | 3 | 6 | 7 | 8 | 12 | 14) {
            ok &= close(dequant_dot_multiacc(ty, &data, &x, &xsums).unwrap(), expect);
        }
    }
    check("dot-paths-consistent", ok);

    // xsums contract: too short is Err (round 30; was a
    // panic); ignored for types without a min/base term;
    // wrong values used as given (caller contract).
    check("xsums-short-err",
        dequant_dot_xsums(2, &[0; 18], &[1.0; 32], &[]) == Err("xsums too short")
        && dequant_dot_xsums(12, &[0; 144], &[1.0; 256], &[0.0; 7]) == Err("xsums too short")
        && dequant_dot_xsums(12, &[0; 144], &[1.0; 256], &[0.0; 8]).is_ok()
        && dequant_dot_multiacc(3, &[0; 20], &[1.0; 32], &[]) == Err("xsums too short"));
    check("xsums-ignored-types",
        dequant_dot_xsums(8, &[0; 34], &[1.0; 32], &[]).is_ok()
        && dequant_dot_xsums(14, &[0; 210], &[1.0; 256], &[]).is_ok()
        && dequant_dot_xsums(0, &[0; 128], &[1.0; 32], &[]).is_ok());
    check("xsums-wrong-used-as-given", {
        // Q4_0 d=0.5, all nibbles 8 -> true dot 0 with x=ones;
        // xsums=[100] gives d*(8*32 - 8*100) = -272 exactly.
        let mut blk = vec![0x88u8; 18];
        blk[0..2].copy_from_slice(&f16b(0x3800));
        dequant_dot_xsums(2, &blk, &[1.0; 32], &[100.0]) == Ok(-272.0)
            && dequant_dot(2, &blk, &[1.0; 32]) == Ok(0.0)
    });

    // Duplicated helpers: dot/sum vs naive on exact integer
    // data, all lengths 0..=17; summation-order pin where
    // scalar / SSE2-lane / NEON-lane groupings all differ
    // (Python f32: scalar 1, SSE2 4, NEON/multiacc 0).
    check("dot-sum-naive", (0..=17).all(|n| {
        let a: Vec<f32> = (0..n).map(|i| i as f32 - 5.0).collect();
        let b: Vec<f32> = (0..n).map(|i| (n - i) as f32).collect();
        dot(&a, &b) == dot_scalar(&a, &b)
            && sum_f32(&a) == a.iter().sum::<f32>()
    }));
    check("dot-sum-order-pin", {
        let a = [1e20f32, 1.0, -1e20, 1.0, 1e20, 1.0, -1e20, 1.0];
        let ones = [1.0f32; 8];
        #[cfg(target_arch = "x86_64")]
        let expect = 4.0;
        #[cfg(not(target_arch = "x86_64"))]
        let expect = 0.0;
        dot_scalar(&a, &ones) == 1.0 && dot(&a, &ones) == expect
            && sum_f32(&a) == expect
    });
    // Round 30 Jeff boundary method: MAX_COLS = 1048576
    // limit-1/limit/limit+1 (row_bytes, no big allocs),
    // seeded-random in-range, 2 above/2 below in spirit
    // (0, 1, MAX-1, MAX, MAX+1, 2*MAX, usize::MAX type
    // extreme + halfway 524288), ty extremes 0/30/31/
    // u32::MAX, dot length mismatch, f16 extremes.
    check("max-cols-boundary",
        row_bytes(0, 1048575) == Some(4194300)
        && row_bytes(0, 1048576) == Some(4194304)
        && row_bytes(0, 1048577).is_none()
        && row_bytes(0, 2097152).is_none()
        && row_bytes(0, usize::MAX).is_none()
        && row_bytes(0, 524288) == Some(2097152)
        && row_bytes(12, 1048576) == Some(589824)
        && row_bytes(12, 1048832).is_none()
        && row_bytes(u32::MAX, 32).is_none()
        && row_bytes(0, 0) == Some(0) && row_bytes(0, 1) == Some(4));
    check("max-cols-seeded-random", {
        let mut s = 0x12345678u32;
        let mut ok = true;
        for _ in 0..64 {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let cols = ((s >> 8) as usize) % 1048577;
            ok &= row_bytes(0, cols) == Some(cols * 4);
            ok &= row_bytes(2, cols - cols % 32)
                == Some((cols - cols % 32) / 32 * 18);
        }
        ok
    });
    check("dot-mismatch-prefix",
        dot(&[1.0, 2.0, 3.0], &[10.0, 20.0]) == 50.0
        && dot_scalar(&[1.0], &[10.0, 20.0]) == 10.0
        && dot(&[], &[1.0]) == 0.0 && dot(&[1.0], &[]) == 0.0);
    check("f16-extremes",
        f16_to_f32(0x0001) == 5.960464477539063e-8
        && f16_to_f32(0x03FF) > 0.0 && f16_to_f32(0x03FF) < 0.00006104
        && f16_to_f32(0x7BFF) == 65504.0
        && f16_to_f32(0x7C00) == f32::INFINITY
        && f16_to_f32(0xFC00) == f32::NEG_INFINITY
        && f16_to_f32(0x7E00).is_nan()
        && f16_to_f32(0x8000).to_bits() == 0x80000000
        && f16_to_f32(0xFFFF).is_nan());
    check("helper-spots", f16_to_f32(0x3c00) == 1.0
        && ggml_block(12) == Some((256, 144))
        && ggml_block(31).is_none());


    // Round 31 (Jeff decision): non-finite weight/scale
    // is Err on every path, never clamp-to-zero. Every
    // quant type, scale and min, NaN/+inf/-inf; second
    // block bad leaves out untouched (validate-first).
    check("nonfinite-scale-err-all-types", {
        let mut ok = true;
        for (ty, n, bb, d_off) in [(2u32, 64usize, 18usize, 0usize),
            (3, 64, 20, 0), (6, 64, 22, 0), (7, 64, 24, 0),
            (8, 64, 34, 0), (12, 512, 144, 0), (14, 512, 210, 208)] {
            for bits in [0x7e00u16, 0x7c00, 0xfc00] {
                // Bad scale in second block only.
                let mut data = vec![0u8; n / 32 * bb.min(34)];
                if ty >= 12 { data = vec![0u8; n / 256 * bb]; }
                let blk2 = if ty >= 12 { bb } else { bb };
                data[blk2 + d_off..blk2 + d_off + 2]
                    .copy_from_slice(&f16b(bits));
                let mut o = vec![7.0f32; n];
                ok &= dequant_row(ty, &data, &mut o)
                    == Err("non-finite weight")
                    && o.iter().all(|&v| v == 7.0);
                let x = vec![1.0f32; n];
                ok &= dequant_dot(ty, &data, &x)
                    == Err("non-finite weight");
                ok &= dequant_dot_scalar(ty, &data, &x)
                    == Err("non-finite weight");
                let xsums = vec![32.0f32; n / 32];
                ok &= dequant_dot_xsums(ty, &data, &x, &xsums)
                    == Err("non-finite weight");
                if matches!(ty, 2 | 3 | 6 | 7 | 8 | 12 | 14) {
                    ok &= dequant_dot_multiacc(ty, &data, &x, &xsums)
                        == Err("non-finite weight");
                }
            }
            // Bad min (Q4_1/Q5_1 dmin, Q4_K dmin at +2).
            if matches!(ty, 3 | 7 | 12) {
                let mut data = vec![0u8; if ty >= 12 { bb } else { bb }];
                data[2..4].copy_from_slice(&f16b(0x7e00));
                let nn = if ty >= 12 { 256 } else { 32 };
                let mut o = vec![7.0f32; nn];
                ok &= dequant_row(ty, &data, &mut o)
                    == Err("non-finite weight")
                    && o.iter().all(|&v| v == 7.0);
                ok &= dequant_dot(ty, &data, &vec![1.0; nn])
                    == Err("non-finite weight");
            }
        }
        ok
    });
    check("nonfinite-f32-f16-dot-err", {
        let mut ok = true;
        for w in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let data = w.to_le_bytes();
            let mut o = [7.0f32; 1];
            ok &= dequant_row(0, &data, &mut o)
                == Err("non-finite weight") && o == [7.0];
            ok &= dequant_dot(0, &data, &[1.0])
                == Err("non-finite weight");
            ok &= dequant_dot_scalar(0, &data, &[1.0])
                == Err("non-finite weight");
            ok &= dequant_dot_xsums(0, &data, &[1.0], &[])
                == Err("non-finite weight");
        }
        for bits in [0x7e00u16, 0x7c00, 0xfc00] {
            let data = f16b(bits);
            ok &= dequant_dot(1, &data, &[1.0])
                == Err("non-finite weight");
            ok &= dequant_dot_scalar(1, &data, &[1.0])
                == Err("non-finite weight");
        }
        ok
    });
    // Non-finite activation / xsums / overflow: total
    // check makes it Err, not Ok(NaN/inf). Includes the
    // 0 * inf counterexample (zero weight, inf x).
    check("nonfinite-x-and-overflow-err", {
        let blk = [0u8; 34]; // Q8_0 d=0, qs=0
        dequant_dot(8, &blk, &[f32::INFINITY; 32])
            == Err("non-finite dot result")
            && dequant_dot_scalar(8, &blk, &[f32::NAN; 32])
                == Err("non-finite dot result")
            && dequant_dot_xsums(2, &[0; 18], &[1.0; 32], &[f32::NAN])
                == Err("non-finite dot result")
            && dequant_dot_multiacc(2, &[0; 18], &[1.0; 32],
                    &[f32::INFINITY])
                == Err("non-finite dot result")
            // Finite inputs, overflowing total: Err.
            && dequant_dot(0, &f32::MAX.to_le_bytes(), &[2.0])
                == Err("non-finite dot result")
            && dequant_dot(0, &f32::MAX.to_le_bytes(), &[1.0])
                == Ok(f32::MAX)
            && dequant_dot(0, &(-f32::MAX).to_le_bytes(), &[1.0])
                == Ok(-f32::MAX)
    });
    // Boundary scales: +-65504 (f16 max finite) Ok,
    // subnormal and -0 scales Ok, seeded random finite
    // f16 scales Ok / non-finite patterns Err (Jeff:
    // boundary + seeded random + type extremes).
    check("scale-boundary-and-seeded", {
        let mut ok = true;
        for bits in [0x7bffu16, 0xfbff, 0x0001, 0x8001, 0x8000,
                     0x0000, 0x03ff, 0x7bfe] {
            let mut blk = [0u8; 34];
            blk[0..2].copy_from_slice(&f16b(bits));
            blk[2] = 1;
            let mut o = [0.0f32; 32];
            ok &= dequant_q8_0_block(&blk, &mut o).is_ok()
                && o.iter().all(|v| v.is_finite());
        }
        let mut s = 0x31DEADu32;
        for _ in 0..256 {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let bits = (s >> 16) as u16;
            let mut blk = [0u8; 34];
            blk[0..2].copy_from_slice(&f16b(bits));
            blk[2] = 3;
            let mut o = [7.0f32; 32];
            let r = dequant_q8_0_block(&blk, &mut o);
            if (bits >> 10) & 0x1f == 0x1f {
                ok &= r == Err("non-finite weight")
                    && o.iter().all(|&v| v == 7.0);
            } else {
                ok &= r.is_ok() && o.iter().all(|v| v.is_finite());
            }
        }
        ok
    });

    // Round 37 Jeff boundary: ACT_B = 2^60 activation
    // bound on quant dot paths (limit-1/limit/limit+1
    // in f32 steps: spacing at 2^60 is 2^37), NaN/inf x
    // Err on EVERY path incl. quant scalar/multiacc
    // (the whisper-copy sat_act-first bug), xsums past
    // ACT_B Err, F32 exact MAX retained, dot/sum
    // saturation pin (no Err channel).
    check("r37-act-boundary", {
        let act = 1152921504606846976.0f32; // 2^60
        let below = f32::from_bits(act.to_bits() - 1);
        let above = f32::from_bits(act.to_bits() + 1);
        let mut blk = [0u8; 34]; // Q8_0, d=0, qs=0
        blk[2] = 1;
        // d=0: term 0 whatever x (within bound).
        dequant_dot_scalar(8, &blk, &[below; 32]).is_ok()
            && dequant_dot_scalar(8, &blk, &[act; 32]).is_ok()
            && dequant_dot_scalar(8, &blk, &[above; 32])
                == Err("non-finite dot result")
            && dequant_dot_scalar(8, &blk, &[-above; 32])
                == Err("non-finite dot result")
            && dequant_dot_multiacc(8, &blk, &[above; 32], &[])
                == Err("non-finite dot result")
            && dequant_dot(8, &blk, &[f32::NAN; 32])
                == Err("non-finite dot result")
            && dequant_dot_multiacc(2, &[0; 18], &[f32::NAN; 32], &[0.0])
                == Err("non-finite dot result")
            && dequant_dot_xsums(2, &[0; 18], &[1.0; 32], &[above])
                == Err("non-finite dot result")
            && dequant_dot_xsums(2, &[0; 18], &[1.0; 32], &[f32::INFINITY])
                == Err("non-finite dot result")
            // F32 exact: MAX Ok, MAX*2 Err (round-31 pin).
            && dequant_dot_xsums(0, &f32::MAX.to_le_bytes(), &[1.0], &[])
                == Ok(f32::MAX)
            && dequant_dot_multiacc(0, &[0; 4], &[1.0], &[])
                == Err("multiacc: type not implemented")
            // dot/sum saturation: NaN -> -2^60 operand.
            && dot_scalar(&[f32::NAN], &[1.0]) == -act
            && sum_f32(&[f32::INFINITY]) == act
            && dot(&[f32::MAX], &[f32::MAX]) == act
    });
    check("r37-seeded-finite-vs-ref", {
        // Seeded random finite scales/activations, all
        // quant types, every dot path vs reference row.
        let mut ok = true;
        for (ty, n, bb) in [(2u32, 64usize, 18usize), (3, 64, 20),
            (6, 64, 22), (7, 64, 24), (8, 64, 34),
            (12, 256, 144), (14, 256, 210)] {
            let nbytes = n / 32 * bb / if ty >= 12 { 8 } else { 1 };
            let mut data = lcg_bytes(nbytes, 0x3700 + ty);
            for b in 0..nbytes / bb {
                let o = if ty == 14 { b * bb + 208 } else { b * bb };
                data[o..o + 2].copy_from_slice(&f16b(0x3400));
                if ty == 12 || ty == 3 || ty == 7 {
                    data[b * bb + 2..b * bb + 4].copy_from_slice(&f16b(0x3000));
                }
            }
            let x = lcg_x(n, 0xBEEF + ty);
            let row = ref_row(ty, &data, n);
            let expect: f32 = row.iter().zip(&x).map(|(a, b)| a * b).sum();
            let xsums: Vec<f32> =
                x.chunks_exact(32).map(|c| sum_f32(c)).collect();
            ok &= close(dequant_dot(ty, &data, &x).unwrap(), expect)
                && close(dequant_dot_scalar(ty, &data, &x).unwrap(), expect)
                && close(dequant_dot_xsums(ty, &data, &x, &xsums).unwrap(), expect)
                && close(dequant_dot_multiacc(ty, &data, &x, &xsums).unwrap(), expect);
        }
        ok
    });

    println!("{pass} passed");
}
