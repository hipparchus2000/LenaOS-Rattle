// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected values are naive triple-loop / per-element
// reference computations below on synthetic in-memory
// tensors (SliceStream + a stub TensorSource), plus
// hand-computed exact values. The duplicated dequant body
// is anchored by components/dequant's tests; here it is
// checked for consistency (gemv vs dequant_row + naive dot)
// and one crafted Q4_K spot value pins the copy in sync.
// Run against contract-stripped Rust:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[(targets|total)' \
//     src/lib.rt | sed -e 's/, Drop)/)/g' > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-matmul && timeout 60 /tmp/diff-matmul
// (Delete tests/lib.rs afterwards; it is generated.)
// Round 37: re-synced to kernel rounds 30/31/37;
// mismatch/huge-dims/hang pins inverted (fixed),
// non-finite Err + ACT_B boundary checks at the end.
#[path = "lib.rs"]
mod lib;
use lib::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3 + 1e-5 * b.abs()
}
fn panics<F: FnOnce()>(f: F) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err()
}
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
fn tensor(dims: &[u64], ty: u32, offset: u64) -> TensorInfo {
    TensorInfo {
        name: String::new(),
        dims: dims.to_vec(),
        ty,
        offset,
    }
}
fn stream(tensors: Vec<TensorInfo>, data: Vec<u8>, cached: bool) -> SliceStream {
    SliceStream {
        tensors,
        data,
        data_offset: 0,
        cached,
        kicks: 0,
    }
}
// Quantised matrix bytes with sane scale fields (d=0.5,
// dmin/m=0.25) over pseudo-random payload.
fn quant_matrix(ty: u32, cols: usize, rows: usize, seed: u32) -> Vec<u8> {
    let rb = row_bytes(ty, cols).unwrap();
    let bb = match ty {
        2 => 18,
        3 => 20,
        6 => 22,
        7 => 24,
        8 => 34,
        12 => 144,
        14 => 210,
        _ => panic!("ty {ty}"),
    };
    let mut data = lcg_bytes(rb * rows, seed);
    for blk in 0..data.len() / bb {
        let o = if ty == 14 { blk * bb + 208 } else { blk * bb };
        data[o..o + 2].copy_from_slice(&0x3800u16.to_le_bytes());
        if matches!(ty, 3 | 7 | 12) {
            data[blk * bb + 2..blk * bb + 4].copy_from_slice(&0x3400u16.to_le_bytes());
        }
    }
    data
}
// Naive y = W x via dequant_row + scalar triple loop.
fn naive_gemv(ty: u32, data: &[u8], cols: usize, rows: usize, x: &[f32]) -> Vec<f32> {
    let rb = row_bytes(ty, cols).unwrap();
    let mut y = vec![0.0f32; rows];
    let mut row = vec![0.0f32; cols];
    for r in 0..rows {
        dequant_row(ty, &data[r * rb..(r + 1) * rb], &mut row).unwrap();
        let mut s = 0.0f32;
        for c in 0..cols {
            s += row[c] * x[c];
        }
        y[r] = s;
    }
    y
}
// Stub source: short reads, and a cached view that must
// bypass read_tensor entirely.
struct Stub {
    tensors: Vec<TensorInfo>,
    cached: Option<Vec<u8>>,
    reads: usize,
}
impl TensorSource for Stub {
    fn tensors(&self) -> &[TensorInfo] {
        &self.tensors
    }
    fn cached_range(&self, _i: usize, offset: u64, len: usize) -> Option<&[u8]> {
        let c = self.cached.as_ref()?;
        c.get(offset as usize..offset as usize + len)
    }
    fn read_tensor(&mut self, _i: usize, _o: u64, buf: &mut [u8]) -> Result<usize, StreamError> {
        self.reads += 1;
        if buf.len() > 1 {
            buf[0] = 0;
            Ok(1) // short read
        } else {
            Ok(buf.len())
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok {
            println!("FAIL {name}");
        }
        assert!(ok, "FAIL {name}");
        pass += 1;
        println!("PASS {name}");
    };

    // dot / sum / axpy vs naive, exact on integer data.
    check("dot-sum-axpy-naive", (0..=17).all(|n| {
        let a: Vec<f32> = (0..n).map(|i| i as f32 - 5.0).collect();
        let b: Vec<f32> = (0..n).map(|i| (n - i) as f32).collect();
        let mut dst = a.clone();
        axpy(&mut dst, 2.0, &b);
        dot(&a, &b) == dot_scalar(&a, &b)
            && sum_f32(&a) == a.iter().sum::<f32>()
            && dst.iter().zip(&a).zip(&b).all(|((d, x), y)| *d == x + 2.0 * y)
    }));
    // Summation-order pin: scalar 1, SSE2-lane 4, NEON-lane /
    // multiacc 0 (Python f32). The safe lane rewrite must
    // keep its arch's grouping, not collapse to scalar.
    check("dot-sum-order-pin", {
        let a = [1e20f32, 1.0, -1e20, 1.0, 1e20, 1.0, -1e20, 1.0];
        #[cfg(target_arch = "x86_64")]
        let expect = 4.0;
        #[cfg(not(target_arch = "x86_64"))]
        let expect = 0.0;
        dot_scalar(&a, &[1.0; 8]) == 1.0 && dot(&a, &[1.0; 8]) == expect
            && sum_f32(&a) == expect
    });
    check("axpy-exact-fractional", {
        let mut dst = [1.0f32, 2.0, 3.0, 4.0, 5.0];
        axpy(&mut dst, 0.5, &[2.0, 4.0, 6.0, 8.0, 10.0]);
        dst == [2.0, 4.0, 6.0, 8.0, 10.0]
    });
    // Length mismatches: common prefix only (round
    // 30 dot, round 37 axpy; was panic / SIMD OOB).
    check("dot-axpy-length-mismatch", {
        let a = [1.0f32, 2.0, 3.0];
        let b_long = [4.0f32, 5.0, 6.0, 100.0];
        let mut dst = [0.0f32; 2];
        axpy(&mut dst, 1.0, &b_long);
        let mut d = [10.0f32; 4];
        axpy(&mut d, 1.0, &[1.0, 2.0]);
        dot(&a, &b_long) == 32.0 && dot_scalar(&a, &b_long) == 32.0
            && dst == [4.0, 5.0]
            && dot(&a, &[1.0, 2.0]) == 5.0
            && dot_scalar(&a, &[1.0]) == 1.0
            && d == [11.0, 12.0, 10.0, 10.0]
    });

    // gemv on synthetic matrices vs naive triple loop:
    // F32 (cols not multiple of 32), F16, Q8_0, Q4_0, Q5_0,
    // Q4_K, Q6_K; cached and uncached must agree bitwise.
    let mut ok = true;
    for (ty, cols, rows) in [(2u32, 64usize, 3usize), (3, 64, 3), (6, 96, 2),
        (7, 32, 4), (8, 64, 3), (12, 256, 3), (14, 256, 2)] {
        let data = quant_matrix(ty, cols, rows, 0x1234 + ty);
        let x = lcg_x(cols, 0x99 + ty);
        let expect = naive_gemv(ty, &data, cols, rows, &x);
        for cached in [false, true] {
            let mut s = stream(vec![tensor(&[cols as u64, rows as u64], ty, 0)],
                data.clone(), cached);
            let (mut y, mut rb, mut deq) = (vec![0.0; rows], Vec::new(), Vec::new());
            gemv(&mut s, 0, &x, &mut y, &mut rb, &mut deq).unwrap();
            ok &= y.iter().zip(&expect).all(|(a, b)| close(*a, *b));
            ok &= s.kicks == 1; // r=0 kick, even for tiny matrices
        }
    }
    check("gemv-quant-vs-naive", ok);
    check("gemv-f32-f16-exact", {
        // W = [[1,2,3,4,5],[0.5,-1,2,-0.5,1],[3,0,0,0,-2]], x = ones..:
        let w = [1.0f32, 2.0, 3.0, 4.0, 5.0, 0.5, -1.0, 2.0, -0.5, 1.0,
            3.0, 0.0, 0.0, 0.0, -2.0];
        let data: Vec<u8> = w.iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut s = stream(vec![tensor(&[5, 3], 0, 0)], data, false);
        let (mut y, mut rb, mut deq) = (vec![0.0; 3], Vec::new(), Vec::new());
        gemv(&mut s, 0, &[1.0, 2.0, 3.0, 4.0, 5.0], &mut y, &mut rb, &mut deq).unwrap();
        // 1+4+9+16+25=55; .5-2+6-2+5=7.5; 3+0+0+0-10=-7.
        let f32_ok = y == [55.0, 7.5, -7.0];
        let data: Vec<u8> = [0x3c00u16, 0x4000, 0x3800, 0xbc00]
            .iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut s = stream(vec![tensor(&[4, 1], 1, 0)], data, true);
        let (mut y, mut rb, mut deq) = (vec![0.0; 1], Vec::new(), Vec::new());
        gemv(&mut s, 0, &[1.0, 1.0, 1.0, 1.0], &mut y, &mut rb, &mut deq).unwrap();
        f32_ok && y == [2.5] // 1 + 2 + 0.5 - 1
    });
    check("gemv-offset-and-second-tensor", {
        // data_offset + per-tensor offset honoured.
        let mut data = vec![0xEEu8; 16];
        let w: Vec<u8> = [2.0f32, 3.0].iter().flat_map(|v| v.to_le_bytes()).collect();
        data.extend_from_slice(&w);
        let mut s = stream(vec![tensor(&[2, 1], 0, 0)], data, true);
        s.data_offset = 16;
        let (mut y, mut rb, mut deq) = (vec![0.0; 1], Vec::new(), Vec::new());
        gemv(&mut s, 0, &[4.0, 5.0], &mut y, &mut rb, &mut deq).unwrap();
        y == [23.0]
    });
    check("gemv-scratch-reuse", {
        // Oversized scratch is not shrunk; deq tail beyond
        // nblocks untouched.
        let data = quant_matrix(8, 32, 2, 7);
        let mut s = stream(vec![tensor(&[32, 2], 8, 0)], data, false);
        let (mut y, mut rb) = (vec![0.0; 2], vec![0xAAu8; 100]);
        let mut deq = vec![9.0f32; 10];
        gemv(&mut s, 0, &[1.0; 32], &mut y, &mut rb, &mut deq).unwrap();
        rb.len() == 100 && deq.len() == 10 && deq[1..].iter().all(|&v| v == 9.0)
    });

    // gemv_batch vs per-vector gemv and naive.
    check("gemv-batch-vs-naive", {
        let (ty, cols, rows, batch) = (6u32, 64usize, 3usize, 3usize);
        let data = quant_matrix(ty, cols, rows, 0x77);
        let xs = lcg_x(batch * cols, 0x55);
        let mut s = stream(vec![tensor(&[cols as u64, rows as u64], ty, 0)],
            data.clone(), true);
        let (mut ys, mut rb, mut deq) =
            (vec![0.0; batch * rows], Vec::new(), Vec::new());
        gemv_batch(&mut s, 0, &xs, &mut ys, batch, &mut rb, &mut deq).unwrap();
        (0..batch).all(|b| {
            let expect = naive_gemv(ty, &data, cols, rows, &xs[b * cols..(b + 1) * cols]);
            ys[b * rows..(b + 1) * rows].iter().zip(&expect)
                .all(|(a, e)| close(*a, *e))
        }) && s.kicks == 1
    });
    check("gemv-batch-q4k-uncached", {
        let (cols, rows, batch) = (256usize, 2usize, 2usize);
        let data = quant_matrix(12, cols, rows, 0x31);
        let xs = lcg_x(batch * cols, 0x32);
        let mut s = stream(vec![tensor(&[256, 2], 12, 0)], data.clone(), false);
        let (mut ys, mut rb, mut deq) = (vec![0.0; 4], Vec::new(), Vec::new());
        gemv_batch(&mut s, 0, &xs, &mut ys, batch, &mut rb, &mut deq).unwrap();
        (0..batch).all(|b| {
            let expect = naive_gemv(12, &data, cols, rows, &xs[b * cols..(b + 1) * cols]);
            ys[b * rows..(b + 1) * rows].iter().zip(&expect)
                .all(|(a, e)| close(*a, *e))
        })
    });

    // read_dequant_row / read_f32_tensor exact values.
    check("read-dequant-row-exact", {
        let data = quant_matrix(8, 32, 2, 0x42);
        let mut expect = vec![0.0f32; 32];
        dequant_row(8, &data[34..68], &mut expect).unwrap();
        [false, true].iter().all(|&cached| {
            let mut s = stream(vec![tensor(&[32, 2], 8, 0)], data.clone(), cached);
            let (mut out, mut rb) = (vec![0.0; 32], Vec::new());
            read_dequant_row(&mut s, 0, 1, &mut out, &mut rb).unwrap();
            out == expect
        })
    });
    check("read-f32-tensor-exact", {
        let data: Vec<u8> = [1.5f32, -2.5, 3.0].iter()
            .flat_map(|v| v.to_le_bytes()).collect();
        let mut s = stream(vec![tensor(&[3], 0, 0)], data, false);
        let mut out = vec![9.0f32; 5];
        read_f32_tensor(&mut s, 0, &mut out).unwrap();
        let a = out == [1.5, -2.5, 3.0];
        let data: Vec<u8> = [0x3c00u16, 0x4000].iter()
            .flat_map(|v| v.to_le_bytes()).collect();
        let mut s = stream(vec![tensor(&[2, 1], 1, 0)], data, false);
        read_f32_tensor(&mut s, 0, &mut out).unwrap();
        a && out == [1.0, 2.0]
    });
    check("read-f32-0d-and-multidim", {
        // 0-d tensor: n_elements fold gives 1. 3-d: all dims
        // multiplied (unlike gemv, which ignores dims[2..]).
        let data: Vec<u8> = [7.0f32, 8.0, 9.0, 10.0, 11.0, 12.0].iter()
            .flat_map(|v| v.to_le_bytes()).collect();
        let mut s = stream(vec![tensor(&[], 0, 0), tensor(&[2, 3, 1], 0, 0)],
            data, false);
        let mut out = Vec::new();
        read_f32_tensor(&mut s, 0, &mut out).unwrap();
        let a = out == [7.0];
        read_f32_tensor(&mut s, 1, &mut out).unwrap();
        a && out == [7.0, 8.0, 9.0, 10.0, 11.0, 12.0]
    });

    // Error mapping pins (as-is): dequantiser failures all
    // collapse to UnknownTensorType, incl. known types.
    check("err-bad-index-and-dims", {
        let mut s = stream(vec![tensor(&[32], 8, 0)], vec![0; 34], false);
        let (mut out, mut rb, mut deq) = (vec![0.0; 32], Vec::new(), Vec::new());
        read_dequant_row(&mut s, 5, 0, &mut out, &mut rb)
            == Err(StreamError::BadTensorIndex)
            && read_dequant_row(&mut s, 0, 0, &mut out, &mut rb)
                == Err(StreamError::BadTensorIndex) // dims.len() < 2
            && gemv(&mut s, 0, &[0.0; 32], &mut [0.0; 1], &mut rb, &mut deq)
                == Err(StreamError::BadTensorIndex)
            && read_f32_tensor(&mut s, 9, &mut Vec::new())
                == Err(StreamError::BadTensorIndex)
    });
    check("err-shape-mismatch", {
        let data = quant_matrix(8, 32, 2, 3);
        let mut s = stream(vec![tensor(&[32, 2], 8, 0)], data, false);
        let (mut rb, mut deq) = (Vec::new(), Vec::new());
        read_dequant_row(&mut s, 0, 0, &mut [0.0; 31], &mut rb)
            == Err(StreamError::BadTensorIndex)
            && gemv(&mut s, 0, &[0.0; 31], &mut [0.0; 2], &mut rb, &mut deq)
                == Err(StreamError::BadTensorIndex)
            && gemv(&mut s, 0, &[0.0; 32], &mut [0.0; 3], &mut rb, &mut deq)
                == Err(StreamError::BadTensorIndex)
            && gemv_batch(&mut s, 0, &[0.0; 64], &mut [0.0; 4], 0, &mut rb, &mut deq)
                == Err(StreamError::BadTensorIndex)
            && gemv_batch(&mut s, 0, &[0.0; 63], &mut [0.0; 4], 2, &mut rb, &mut deq)
                == Err(StreamError::BadTensorIndex)
            && gemv_batch(&mut s, 0, &[0.0; 64], &mut [0.0; 3], 2, &mut rb, &mut deq)
                == Err(StreamError::BadTensorIndex)
    });
    check("err-unknown-and-unsupported-type", {
        // ty 31 unknown; ty 9 (Q8_1) known to ggml_block but
        // no dequantiser: both surface as UnknownTensorType.
        // ty 12 with cols=32: row_bytes None, same error.
        let mut rb = Vec::new();
        let mut deq = Vec::new();
        let mut s = stream(vec![tensor(&[32, 1], 31, 0)], vec![0; 64], false);
        let a = gemv(&mut s, 0, &[0.0; 32], &mut [0.0; 1], &mut rb, &mut deq)
            == Err(StreamError::UnknownTensorType);
        let mut s = stream(vec![tensor(&[32, 1], 9, 0)], vec![0; 36], false);
        let b = gemv(&mut s, 0, &[0.0; 32], &mut [0.0; 1], &mut rb, &mut deq)
            == Err(StreamError::UnknownTensorType)
            && read_dequant_row(&mut s, 0, 0, &mut [0.0; 32], &mut rb)
                == Err(StreamError::UnknownTensorType);
        let mut s = stream(vec![tensor(&[32, 1], 12, 0)], vec![0; 144], false);
        let c = gemv(&mut s, 0, &[0.0; 32], &mut [0.0; 1], &mut rb, &mut deq)
            == Err(StreamError::UnknownTensorType);
        let mut s = stream(vec![tensor(&[32, 1], 8, 0)], vec![0; 34], false);
        let d = read_f32_tensor(&mut s, 0, &mut Vec::new())
            == Err(StreamError::UnknownTensorType);
        a && b && c && d
    });
    check("err-truncated-and-row-oob", {
        // No row bound check: row 99 of a 2-row tensor is
        // caught only by the stream (TensorTruncated here).
        let data = quant_matrix(8, 32, 2, 5);
        let mut rb = Vec::new();
        let mut deq = Vec::new();
        let mut s = stream(vec![tensor(&[32, 2], 8, 0)], data.clone(), false);
        let a = read_dequant_row(&mut s, 0, 99, &mut [0.0; 32], &mut rb)
            == Err(StreamError::TensorTruncated);
        // Image shorter than the tensor claims.
        let mut s = stream(vec![tensor(&[32, 2], 8, 0)], data[..40].to_vec(), false);
        let mut y = [0.0f32; 2];
        let b = gemv(&mut s, 0, &[1.0; 32], &mut y, &mut rb, &mut deq)
            == Err(StreamError::TensorTruncated);
        // Row 0 was already written before row 1 failed.
        let expect0 = naive_gemv(8, &data, 32, 2, &[1.0; 32])[0];
        a && b && close(y[0], expect0)
    });
    check("stub-short-read-truncated", {
        let mut stub = Stub {
            tensors: vec![tensor(&[32, 2], 8, 0), tensor(&[4], 0, 0)],
            cached: None,
            reads: 0,
        };
        let (mut rb, mut deq) = (Vec::new(), Vec::new());
        gemv(&mut stub, 0, &[1.0; 32], &mut [0.0; 2], &mut rb, &mut deq)
            == Err(StreamError::TensorTruncated)
            && read_dequant_row(&mut stub, 0, 0, &mut [0.0; 32], &mut rb)
                == Err(StreamError::TensorTruncated)
            && read_f32_tensor(&mut stub, 1, &mut Vec::new())
                == Err(StreamError::TensorTruncated)
    });
    check("stub-cached-bypasses-read", {
        let data = quant_matrix(8, 32, 1, 11);
        let mut stub = Stub {
            tensors: vec![tensor(&[32, 1], 8, 0)],
            cached: Some(data),
            reads: 0,
        };
        let (mut y, mut rb, mut deq) = (vec![0.0; 1], Vec::new(), Vec::new());
        gemv(&mut stub, 0, &[1.0; 32], &mut y, &mut rb, &mut deq).unwrap();
        stub.reads == 0
    });

    // Shape quirks pinned as-is.
    check("gemv-3d-dims-ignored", {
        let data = quant_matrix(8, 32, 2, 13);
        let mut s = stream(vec![tensor(&[32, 2, 99], 8, 0)], data, false);
        let (mut y, mut rb, mut deq) = (vec![0.0; 2], Vec::new(), Vec::new());
        gemv(&mut s, 0, &[1.0; 32], &mut y, &mut rb, &mut deq).is_ok()
    });
    check("gemv-zero-rows-cols", {
        let (mut rb, mut deq) = (Vec::new(), Vec::new());
        let mut s = stream(vec![tensor(&[32, 0], 8, 0)], vec![], false);
        let a = gemv(&mut s, 0, &[1.0; 32], &mut [], &mut rb, &mut deq).is_ok()
            && s.kicks == 0;
        let mut s = stream(vec![tensor(&[0, 3], 0, 0)], vec![], true);
        let mut y = [9.0f32; 3];
        let b = gemv(&mut s, 0, &[], &mut y, &mut rb, &mut deq).is_ok()
            && y == [0.0, 0.0, 0.0];
        a && b
    });
    // Round 37: huge batch is a checked-product Err,
    // not a wrap-to-zero hang (pin inverted, now run).
    check("gemv-batch-huge-batch-err", {
        let mut s = stream(vec![tensor(&[2, 0], 0, 0)], vec![], false);
        let (mut rb, mut deq) = (Vec::new(), Vec::new());
        gemv_batch(&mut s, 0, &[], &mut [], 1usize << 63, &mut rb, &mut deq)
            == Err(StreamError::BadTensorIndex)
    });
    check("read-f32-huge-dims-err", {
        // n = 2^62: element cap Err, was reserve panic.
        let mut s = stream(vec![tensor(&[1u64 << 62], 0, 0)], vec![], false);
        let mut out = Vec::new();
        read_f32_tensor(&mut s, 0, &mut out)
            == Err(StreamError::TensorTruncated)
            && out.is_empty()
    });
    check("watchdog-kick-cadence", {
        // 5000 rows: kicks at r=0 and r=4096.
        let (cols, rows) = (4usize, 5000usize);
        let data = vec![0u8; cols * rows * 4];
        let mut s = stream(vec![tensor(&[4, 5000], 0, 0)], data, true);
        let (mut y, mut rb, mut deq) = (vec![0.0; rows], Vec::new(), Vec::new());
        gemv(&mut s, 0, &[1.0; 4], &mut y, &mut rb, &mut deq).unwrap();
        s.kicks == 2 && y.iter().all(|&v| v == 0.0)
    });
    check("slice-stream-semantics", {
        let mut s = stream(vec![tensor(&[4], 0, 0), tensor(&[4], 31, 0)],
            vec![0u8; 16], false);
        let mut buf = [0u8; 8];
        s.read_tensor(0, 16, &mut buf) == Ok(0) // at end
            && s.read_tensor(0, 0, &mut []) == Ok(0) // empty buf
            && s.read_tensor(9, 0, &mut buf) == Err(StreamError::BadTensorIndex)
            && s.read_tensor(1, 0, &mut buf) == Err(StreamError::UnknownTensorType)
            && s.cached_range(0, 0, 4).is_none() // not cached
            && {
                s.cached = true;
                s.cached_range(0, 0, 16).is_some()
                    && s.cached_range(0, 8, 16).is_none() // past tensor size
                    && s.cached_range(9, 0, 4).is_none()
            }
    });
    check("duplicated-dequant-spot", {
        // Same crafted Q4_K block as components/dequant's
        // q4k-crafted-spots (d=1, dmin=0.5): pins this
        // component's duplicated dequant copy in sync.
        let mut blk = vec![0u8; 144];
        blk[0..2].copy_from_slice(&0x3c00u16.to_le_bytes());
        blk[2..4].copy_from_slice(&0x3800u16.to_le_bytes());
        blk[4..16].copy_from_slice(
            &[65, 130, 195, 196, 72, 135, 198, 197, 65, 130, 195, 255]);
        for i in 0..128 {
            blk[16 + i] = (((i % 16) as u8) << 4) | ((i * 7) % 16) as u8;
        }
        let mut out = [0.0f32; 256];
        dequant_q4k_block(&blk, &mut out).unwrap();
        out[0] == -4.0 && out[255] == 913.5
            && dequant_dot(12, &blk, &[1.0; 256]) == Ok(38656.0)
    });


    // Round 37 Jeff boundary: non-finite weights/x are
    // NonFiniteWeight (distinct from UnknownTensorType),
    // ACT_B limit-1/limit/limit+1 on quant gemv,
    // read_f32 cap boundary, axpy saturation, seeded
    // random gemv vs naive.
    check("r37-nonfinite-and-boundary", {
        let act = 1152921504606846976.0f32;
        let above = f32::from_bits(act.to_bits() + 1);
        // NaN scale Q8_0 gemv -> NonFiniteWeight.
        let mut data = vec![0u8; 34];
        data[0..2].copy_from_slice(&0x7e00u16.to_le_bytes());
        data[2] = 1;
        let mut s = stream(vec![tensor(&[32, 1], 8, 0)], data.clone(), true);
        let (mut y, mut rb, mut deq) = (vec![0.0; 1], Vec::new(), Vec::new());
        let nan_scale = gemv(&mut s, 0, &[1.0; 32], &mut y, &mut rb, &mut deq)
            == Err(StreamError::NonFiniteWeight);
        // Finite zero scale, x at/above ACT_B.
        let mut data0 = vec![0u8; 34];
        data0[2] = 1;
        let mut s = stream(vec![tensor(&[32, 1], 8, 0)], data0, true);
        let at = gemv(&mut s, 0, &[act; 32], &mut y, &mut rb, &mut deq).is_ok();
        let over = gemv(&mut s, 0, &[above; 32], &mut y, &mut rb, &mut deq)
            == Err(StreamError::NonFiniteWeight);
        let nan_x = gemv(&mut s, 0, &[f32::NAN; 32], &mut y, &mut rb, &mut deq)
            == Err(StreamError::NonFiniteWeight);
        // read_f32: NaN element Err + out cleared; cap+1 Err.
        let nan_data: Vec<u8> = [1.0f32, f32::NAN]
            .iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut s = stream(vec![tensor(&[2], 0, 0)], nan_data, false);
        let mut out = vec![9.0];
        let nan_read = read_f32_tensor(&mut s, 0, &mut out)
            == Err(StreamError::NonFiniteWeight) && out.is_empty();
        let mut s = stream(vec![tensor(&[67_108_865], 0, 0)], vec![], false);
        let cap = read_f32_tensor(&mut s, 0, &mut out)
            == Err(StreamError::TensorTruncated);
        // axpy: NaN a leaves dst; NaN src element skipped.
        let mut d = [1.0f32, 2.0];
        axpy(&mut d, f32::NAN, &[1.0, 1.0]);
        let ax_nan_a = d == [1.0, 2.0];
        axpy(&mut d, 1.0, &[f32::NAN, 10.0]);
        nan_scale && at && over && nan_x && nan_read && cap
            && ax_nan_a && d == [1.0, 12.0]
    });
    check("r37-seeded-gemv-batch-vs-naive", {
        let mut ok = true;
        for (ty, cols, rows) in [(2u32, 64usize, 3usize), (8, 64, 3),
            (12, 256, 2), (14, 256, 2)] {
            let data = quant_matrix(ty, cols, rows, 0x3700 + ty);
            let batch = 3usize;
            let xs = lcg_x(batch * cols, 0x99 + ty);
            let mut s = stream(
                vec![tensor(&[cols as u64, rows as u64], ty, 0)],
                data.clone(), false);
            let (mut ys, mut rb, mut deq) =
                (vec![0.0; batch * rows], Vec::new(), Vec::new());
            gemv_batch(&mut s, 0, &xs, &mut ys, batch, &mut rb, &mut deq).unwrap();
            for b in 0..batch {
                let expect = naive_gemv(ty, &data, cols, rows,
                    &xs[b * cols..(b + 1) * cols]);
                ok &= ys[b * rows..(b + 1) * rows].iter()
                    .zip(&expect).all(|(a, e)| close(*a, *e));
            }
        }
        ok
    });

    println!("{pass} passed");
}
