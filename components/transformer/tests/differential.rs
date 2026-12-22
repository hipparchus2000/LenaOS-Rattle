// Differential tests for src/lib.rt. UNVERIFIED as Rattle;
// reference values are independent: hand/Python-computed
// constants, a naive f64 reimplementation of the Qwen2
// forward pass below (std libm exp/sin/cos/sqrt, not the
// source's polynomial approximations), and statistical
// checks with stated tolerances. Quirks of the source are
// pinned as-is and labelled FINDING; nothing is fixed here.
// Reproduce:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[(targets|total)' \
//     src/lib.rt | sed -e 's/, Drop)/)/g' > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on \
//     tests/differential.rs -o /tmp/r31_diff && timeout 60 /tmp/r31_diff
// Round 31: sample-empty / rmsnorm-short / model dim
// mismatch pins inverted (fixed both sides); Jeff
// boundary + seeded random + type extremes added at
// the end. Round 37: NaN/inf sample pins inverted
// (fixed both sides), dot saturation, ACT_B/caps/
// non-finite forward checks at the end.
// (delete tests/lib.rs afterwards; it is generated)
#[path = "lib.rs"]
mod lib;
use lib::*;

fn close(a: f32, b: f64, tol: f64) -> bool { (a as f64 - b).abs() <= tol }

// ---------- tiny synthetic model (boundary data) ----------
// embd 8, 2 heads (head_dim 4), 1 KV head (GQA), ff 8,
// vocab 5, 2 layers. Weights are a fixed arithmetic pattern,
// small enough that activations stay O(1).
const EMBD: usize = 8;
const FF: usize = 8;
const VOCAB: usize = 5;
const LAYERS: usize = 2;

fn wpat(seed: usize, n: usize, scale: f32) -> Vec<f32> {
    (0..n)
        .map(|i| (((i * 37 + seed * 11 + 5) % 17) as f32 - 8.0) * scale)
        .collect()
}
fn normw(seed: usize, n: usize) -> Vec<f32> {
    (0..n).map(|i| 1.0 + (((i * 13 + seed * 7) % 9) as f32 - 4.0) * 0.05).collect()
}

fn tensor(name: &str, dims: &[u64], ty: u32) -> TensorInfo {
    TensorInfo { name: name.to_string(), dims: dims.to_vec(), ty, offset: 0 }
}

/// Build header + in-memory f32 data. `tied`: no output.weight.
/// Biases on layer 0 only (layer 1 exercises the None path).
fn make_stream(tied: bool) -> GgufStream {
    let mut tensors: Vec<TensorInfo> = Vec::new();
    let mut data: Vec<Vec<f32>> = Vec::new();
    let mut push = |t: TensorInfo, d: Vec<f32>, tensors: &mut Vec<TensorInfo>, data: &mut Vec<Vec<f32>>| {
        tensors.push(t);
        data.push(d);
    };
    push(tensor("token_embd.weight", &[EMBD as u64, VOCAB as u64], 0),
         wpat(1, EMBD * VOCAB, 0.09), &mut tensors, &mut data);
    if !tied {
        push(tensor("output.weight", &[EMBD as u64, VOCAB as u64], 0),
             wpat(2, EMBD * VOCAB, 0.07), &mut tensors, &mut data);
    }
    push(tensor("output_norm.weight", &[EMBD as u64], 0),
         normw(3, EMBD), &mut tensors, &mut data);
    for l in 0..LAYERS {
        let b = format!("blk.{l}.");
        let s = 10 + l * 20;
        push(tensor(&format!("{b}attn_norm.weight"), &[EMBD as u64], 0), normw(s, EMBD), &mut tensors, &mut data);
        push(tensor(&format!("{b}attn_q.weight"), &[EMBD as u64, EMBD as u64], 0), wpat(s + 1, EMBD * EMBD, 0.05), &mut tensors, &mut data);
        push(tensor(&format!("{b}attn_k.weight"), &[EMBD as u64, 4], 0), wpat(s + 2, EMBD * 4, 0.05), &mut tensors, &mut data);
        push(tensor(&format!("{b}attn_v.weight"), &[EMBD as u64, 4], 0), wpat(s + 3, EMBD * 4, 0.06), &mut tensors, &mut data);
        if l == 0 {
            push(tensor(&format!("{b}attn_q.bias"), &[EMBD as u64], 0), wpat(s + 4, EMBD, 0.02), &mut tensors, &mut data);
            push(tensor(&format!("{b}attn_k.bias"), &[4], 0), wpat(s + 5, 4, 0.02), &mut tensors, &mut data);
            push(tensor(&format!("{b}attn_v.bias"), &[4], 0), wpat(s + 6, 4, 0.02), &mut tensors, &mut data);
        }
        push(tensor(&format!("{b}attn_output.weight"), &[EMBD as u64, EMBD as u64], 0), wpat(s + 7, EMBD * EMBD, 0.05), &mut tensors, &mut data);
        push(tensor(&format!("{b}ffn_norm.weight"), &[EMBD as u64], 0), normw(s + 8, EMBD), &mut tensors, &mut data);
        push(tensor(&format!("{b}ffn_gate.weight"), &[EMBD as u64, FF as u64], 0), wpat(s + 9, EMBD * FF, 0.06), &mut tensors, &mut data);
        push(tensor(&format!("{b}ffn_up.weight"), &[EMBD as u64, FF as u64], 0), wpat(s + 10, EMBD * FF, 0.06), &mut tensors, &mut data);
        push(tensor(&format!("{b}ffn_down.weight"), &[FF as u64, EMBD as u64], 0), wpat(s + 11, FF * EMBD, 0.06), &mut tensors, &mut data);
    }
    let metadata = vec![
        ("general.architecture".to_string(), MetaValue::Str("qwen2".to_string())),
        ("qwen2.embedding_length".to_string(), MetaValue::Uint(EMBD as u64)),
        ("qwen2.block_count".to_string(), MetaValue::Uint(LAYERS as u64)),
        ("qwen2.attention.head_count".to_string(), MetaValue::Uint(2)),
        ("qwen2.attention.head_count_kv".to_string(), MetaValue::Uint(1)),
        ("qwen2.feed_forward_length".to_string(), MetaValue::Uint(FF as u64)),
        ("qwen2.rope.freq_base".to_string(), MetaValue::Float(10000.0)),
    ];
    GgufStream {
        parsed: GgufFile { version: 3, metadata, tensors, alignment: 32, data_offset: 0 },
        data,
    }
}

// ---------- independent naive forward (f64, std libm) ----------
// Same architecture maths, written from the Qwen2 description,
// not transliterated: exact exp/sin/cos/sqrt/silu, KV kept in
// plain per-layer vectors. Tolerance vs the source therefore
// covers its polynomial approximations (exp ~1e-4 rel,
// sin/cos ~1e-6, sqrt ~1e-6 rel) accumulated over 2 layers.
struct Naive {
    kv_k: Vec<Vec<Vec<f64>>>, // [layer][pos][kv_dim]
    kv_v: Vec<Vec<Vec<f64>>>,
}
impl Naive {
    fn new(m: &Model) -> Naive {
        Naive { kv_k: vec![Vec::new(); m.n_layer], kv_v: vec![Vec::new(); m.n_layer] }
    }
    fn forward(&mut self, s: &GgufStream, m: &Model, token: usize, pos: usize) -> Vec<f64> {
        let d = |idx: usize| -> Vec<f64> { s.data[idx].iter().map(|&v| v as f64).collect() };
        let gemv = |idx: usize, x: &[f64]| -> Vec<f64> {
            let t = &s.parsed.tensors[idx];
            let (cols, rows) = (t.dims[0] as usize, t.dims[1] as usize);
            let w = d(idx);
            (0..rows).map(|r| (0..cols).map(|c| w[r * cols + c] * x[c]).sum()).collect()
        };
        let rms = |x: &[f64], w: &[f64]| -> Vec<f64> {
            let ms = x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64;
            let inv = 1.0 / (ms + 1e-6).sqrt();
            x.iter().zip(w).map(|(a, b)| a * inv * b).collect()
        };
        let rope = |v: &mut [f64], head_dim: usize| {
            let half = head_dim / 2;
            for h in 0..v.len() / head_dim {
                for i in 0..half {
                    let freq = (m.rope_base as f64).powf(-2.0 * i as f64 / head_dim as f64);
                    let (sn, cs) = (pos as f64 * freq).sin_cos();
                    let (x0, x1) = (v[h * head_dim + i], v[h * head_dim + half + i]);
                    v[h * head_dim + i] = x0 * cs - x1 * sn;
                    v[h * head_dim + half + i] = x0 * sn + x1 * cs;
                }
            }
        };
        let emb = d(m.tok_embd);
        let mut x: Vec<f64> = emb[token * m.n_embd..(token + 1) * m.n_embd].to_vec();
        for l in 0..m.n_layer {
            let h = rms(&x, &d(m.attn_norm[l]));
            let mut q = gemv(m.attn_q[l], &h);
            let mut k = gemv(m.attn_k[l], &h);
            let mut v = gemv(m.attn_v[l], &h);
            for (bias, dst) in [(m.attn_q_bias[l], &mut q), (m.attn_k_bias[l], &mut k), (m.attn_v_bias[l], &mut v)] {
                if let Some(bi) = bias {
                    for (a, b) in dst.iter_mut().zip(d(bi)) { *a += b; }
                }
            }
            rope(&mut q, m.head_dim);
            rope(&mut k, m.head_dim);
            while self.kv_k[l].len() <= pos { self.kv_k[l].push(vec![0.0; m.kv_dim]); self.kv_v[l].push(vec![0.0; m.kv_dim]); }
            self.kv_k[l][pos] = k;
            self.kv_v[l][pos] = v;
            let scale = 1.0 / (m.head_dim as f64).sqrt();
            let mut attn = vec![0.0; m.n_embd];
            for hq in 0..m.n_head {
                let hkv = hq * m.n_kv / m.n_head;
                let scores: Vec<f64> = (0..=pos).map(|p| {
                    (0..m.head_dim).map(|i| q[hq * m.head_dim + i] * self.kv_k[l][p][hkv * m.head_dim + i]).sum::<f64>() * scale
                }).collect();
                let mx = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                let exps: Vec<f64> = scores.iter().map(|s| (s - mx).exp()).collect();
                let sum: f64 = exps.iter().sum();
                for i in 0..m.head_dim {
                    attn[hq * m.head_dim + i] = (0..=pos)
                        .map(|p| exps[p] / sum * self.kv_v[l][p][hkv * m.head_dim + i]).sum();
                }
            }
            let o = gemv(m.attn_out[l], &attn);
            for i in 0..m.n_embd { x[i] += o[i]; }
            let h = rms(&x, &d(m.ffn_norm[l]));
            let gate = gemv(m.ffn_gate[l], &h);
            let up = gemv(m.ffn_up[l], &h);
            let act: Vec<f64> = gate.iter().zip(&up)
                .map(|(g, u)| g / (1.0 + (-g).exp()) * u).collect();
            let dn = gemv(m.ffn_down[l], &act);
            for i in 0..m.n_embd { x[i] += dn[i]; }
        }
        let h = rms(&x, &d(m.output_norm));
        gemv(m.output.unwrap_or(m.tok_embd), &h)
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {})); // pinned panics stay quiet
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}");
        pass += 1;
        println!("PASS {name}");
    };

    // ---- rmsnorm vs f64 reference ----
    {
        let x = [1.0f32, 2.0, 3.0, 4.0];
        let w = [1.0f32, 0.5, 2.0, -1.0];
        let mut out = [0.0f32; 4];
        rmsnorm(&x, &w, &mut out);
        let ms = (1.0 + 4.0 + 9.0 + 16.0) / 4.0;
        let inv = 1.0 / (ms + 1e-6f64).sqrt();
        check("rmsnorm-values", (0..4).all(|i| close(out[i], x[i] as f64 * inv * w[i] as f64, 1e-6)));
        let mut out0 = [9.0f32; 4];
        rmsnorm(&[0.0; 4], &w, &mut out0);
        check("rmsnorm-zero", out0.iter().all(|&v| v == 0.0));
        // scale invariance up to the eps term
        let mut out10 = [0.0f32; 4];
        rmsnorm(&[10.0, 20.0, 30.0, 40.0], &w, &mut out10);
        check("rmsnorm-scale-invariant", (0..4).all(|i| close(out10[i], out[i] as f64, 1e-5)));
        // FINDING: empty x divides 0/0 for inv but the loop is
        // empty, so it silently does nothing (out untouched).
        let mut sentinel = [7.0f32; 2];
        rmsnorm(&[], &[], &mut sentinel[..0]);
        check("rmsnorm-empty-noop-pinned", sentinel == [7.0, 7.0]);
        // Round 31 fix: short w / short out normalise the
        // common prefix instead of panicking.
        check("rmsnorm-short-w-no-panic",
              std::panic::catch_unwind(|| { let mut o = [0.0f32; 4]; rmsnorm(&x, &[1.0], &mut o) }).is_ok());
        check("rmsnorm-short-out-no-panic",
              std::panic::catch_unwind(|| { let mut o = [0.0f32; 1]; rmsnorm(&x, &[1.0; 4], &mut o) }).is_ok());
    }

    // ---- argmax ----
    check("argmax-basic", argmax(&[1.0, 3.0, 2.0]) == 1 && argmax(&[-5.0, -1.0]) == 1);
    check("argmax-tie-first", argmax(&[2.0, 2.0, 2.0]) == 0);
    // FINDING: empty returns 0 (contract requires non-empty);
    // a leading NaN sticks (nothing is > NaN); later NaN ignored.
    check("argmax-empty-nan-pinned",
          argmax(&[]) == 0 && argmax(&[f32::NAN, 1.0]) == 0
          && argmax(&[1.0, f32::NAN, 2.0]) == 2 && argmax(&[f32::NAN, f32::NAN]) == 0);

    // ---- xorshift64 / rand_f32 (Python-computed constants) ----
    {
        let mut s = 1u64;
        let seq: Vec<u64> = (0..4).map(|_| xorshift64(&mut s)).collect();
        check("xorshift-seed1", seq == vec![0x40822041, 0x100041060c011441, 0x9b1e842f6e862629, 0xf554f503555d8025]);
        let mut s = 42u64;
        check("xorshift-seed42", xorshift64(&mut s) == 0xa95514aaa && xorshift64(&mut s) == 0xa00aaafdf80202bf);
        // zero state reseeds to the golden-gamma constant
        let mut s = 0u64;
        check("xorshift-zero-reseed", xorshift64(&mut s) == 0xdc1b77ae0bf34dad);
        let mut s = 0u64;
        check("rand-f32-seed0-value", close(rand_f32(&mut s), 0.8597940802574158, 1e-7));
        let mut s = 0xDEADBEEFu64;
        check("rand-f32-range", (0..10000).all(|_| { let r = rand_f32(&mut s); (0.0..1.0).contains(&r) }));
    }

    // ---- sample ----
    {
        let logits = [1.0f32, 3.0, 2.0];
        let mut rng = 99u64;
        check("sample-temp0-greedy-rng-untouched",
              sample(&logits, 0.0, 0.9, &mut rng) == 1 && rng == 99);
        check("sample-temp-negative-greedy",
              sample(&logits, -1.0, 1.0, &mut rng) == 1 && rng == 99);
        check("sample-single", sample(&[5.0], 1.0, 1.0, &mut rng) == 0);
        check("sample-tiny-temp-argmax",
              (0..50).all(|seed| sample(&logits, 1e-4, 1.0, &mut (seed as u64 + 1)) == 1));
        // top-p cutoff: p = [0.909, 0.045, 0.045]
        let lp = [3.0f32, 0.0, 0.0];
        check("sample-topp-keeps-one",
              (1..100u64).all(|seed| sample(&lp, 1.0, 0.9, &mut { seed.wrapping_mul(0x9E3779B97F4A7C15) | 1 }) == 0));
        check("sample-topp-keeps-two",
              (1..200u64).all(|seed| sample(&lp, 1.0, 0.95, &mut { seed.wrapping_mul(0x9E3779B97F4A7C15) | 1 }) != 2)
              && (1..200u64).any(|seed| sample(&lp, 1.0, 0.95, &mut { seed.wrapping_mul(0x9E3779B97F4A7C15) | 1 }) == 1));
        // top_p <= 0 or >= 1 keeps everything (doc + clamp)
        for tp in [0.0f32, -1.0, 1.0, 2.0] {
            check(&format!("sample-topp-{tp}-keeps-all"),
                  (1..500u64).any(|seed| sample(&lp, 1.0, tp, &mut { seed.wrapping_mul(0x9E3779B97F4A7C15) | 1 }) == 2));
        }
        // FINDING (RNG property): first rand_f32 from a small
        // seed is near 0 (xorshift needs warm-up), so sampling
        // once per small seed always picks the top token.
        // Callers must seed widely / keep state across tokens.
        check("sample-small-seed-first-draw-pinned",
              (1..200u64).all(|seed| sample(&lp, 1.0, 1.0, &mut { seed }) == 0));
        // distribution vs exact softmax [2,1,0] -> [.665,.245,.090]
        let mut rng = 12345u64;
        let mut counts = [0usize; 3];
        for _ in 0..4000 { counts[sample(&[2.0, 1.0, 0.0], 1.0, 1.0, &mut rng)] += 1; }
        let freq: Vec<f64> = counts.iter().map(|&c| c as f64 / 4000.0).collect();
        check("sample-distribution", close(freq[0] as f32, 0.6652, 0.03)
              && close(freq[1] as f32, 0.2447, 0.03) && close(freq[2] as f32, 0.0900, 0.02));
        // deterministic draw vs independent reimplementation
        // (std exp, own xorshift), margin precondition asserted
        {
            let logits = [0.3f32, 1.7, -0.5, 0.9];
            let (temp, top_p, seed) = (0.8f32, 0.95f32, 424242u64);
            let mx = 1.7f64;
            let mut probs: Vec<(usize, f64)> = logits.iter().enumerate()
                .map(|(i, v)| (i, ((*v as f64 - mx) / temp as f64).exp())).collect();
            let sum: f64 = probs.iter().map(|p| p.1).sum();
            for p in &mut probs { p.1 /= sum; }
            probs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            let (mut cum, mut keep) = (0.0, probs.len());
            for (i, p) in probs.iter().enumerate() { cum += p.1; if cum >= top_p as f64 { keep = i + 1; break; } }
            let total: f64 = probs[..keep].iter().map(|p| p.1).sum();
            let mut st = seed;
            let draw0 = {
                let mut x = st; x ^= x << 13; x ^= x >> 7; x ^= x << 17; st = x;
                ((x >> 40) as f64) / 16777216.0
            };
            let mut draw = draw0 * total;
            let mut expect = probs[keep - 1].0;
            let mut margin = f64::MAX;
            for (id, p) in &probs[..keep] {
                margin = margin.min((draw - p).abs());
                draw -= p;
                if draw <= 0.0 { expect = *id; break; }
            }
            let mut rng = seed;
            check("sample-deterministic-vs-naive",
                  margin > 1e-3 && sample(&logits, temp, top_p, &mut rng) == expect && rng == st);
        }
        // Round 37 fix (was FINDING pin): NaN logits
        // excluded, +inf wins first, all-non-finite
        // and non-finite temp greedy, RNG untouched.
        let mut rng = 42u64;
        check("sample-all-nan-greedy",
              sample(&[f32::NAN, f32::NAN, f32::NAN], 1.0, 1.0, &mut rng) == 0
              && rng == 42);
        check("sample-one-nan-excluded",
              sample(&[f32::NAN, 1.0, 0.0], 1.0, 1.0, &mut 42u64) != 0);
        check("sample-nan-temp-greedy",
              sample(&[1.0, 2.0, 0.0], f32::NAN, 1.0, &mut 42u64) == 1
              && sample(&[1.0, 2.0, 0.0], f32::INFINITY, 1.0, &mut 42u64) == 1);
        check("sample-inf-logit-wins",
              sample(&[f32::INFINITY, 1.0], 1.0, 1.0, &mut 42u64) == 0
              && sample(&[1.0, f32::INFINITY, f32::INFINITY], 1.0, 1.0, &mut 42u64) == 1
              && sample(&[f32::NEG_INFINITY, f32::NEG_INFINITY], 1.0, 1.0, &mut 42u64) == 0);
        // top_p NaN: clamp passes NaN through, cutoff test
        // false, so it behaves as keep-everything.
        check("sample-topp-nan-keeps-all-pinned",
              sample(&[2.0, 1.0, 0.0], 1.0, f32::NAN, &mut 42u64)
              == sample(&[2.0, 1.0, 0.0], 1.0, 1.0, &mut 42u64));
        // Round 31 fix: empty logits returns 0 at any temp
        // (was probs[keep-1] panic at temp > 0).
        check("sample-empty-temp-pos-no-panic",
              std::panic::catch_unwind(|| sample(&[], 1.0, 1.0, &mut 1u64)).ok() == Some(0));
        let mut rng = 7u64;
        check("sample-empty-temp0-pinned", sample(&[], 0.0, 1.0, &mut rng) == 0 && rng == 7);
    }

    // ---- Model::from_parsed ----
    {
        let s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        check("model-valid", m.n_embd == 8 && m.n_layer == 2 && m.n_head == 2 && m.n_kv == 1
              && m.head_dim == 4 && m.kv_dim == 4 && m.n_ff == FF && m.vocab == VOCAB
              && m.output.is_some() && m.attn_q_bias[0].is_some() && m.attn_q_bias[1].is_none()
              && close(m.rope_base, 10000.0, 0.0) && close(m.rope_ln_base, 10000f64.ln(), 1e-5));
        check("model-kv-bytes", m.kv_bytes() == 2 * 6 * 4 * 2 * 4);
        let st = RunState::new(&m);
        check("runstate-sizes", st.x.len() == 8 && st.logits.len() == VOCAB && st.scores.len() == 6
              && st.kv_k.len() == 2 * 6 * 4 && st.tmp.len() == 8 && st.gate.len() == FF);
        // tied: vocab from token_embd, output None
        let s = make_stream(true);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        check("model-tied", m.output.is_none() && m.vocab == VOCAB);
        // rope_base: missing -> 10000; Uint/Int accepted by meta_f32
        for (val, expect) in [(None, 10000.0f64), (Some(MetaValue::Uint(500000)), 500000.0),
                              (Some(MetaValue::Int(12345)), 12345.0), (Some(MetaValue::Str("x".into())), 10000.0)] {
            let mut s = make_stream(false);
            s.parsed.metadata.retain(|(k, _)| k != "qwen2.rope.freq_base");
            if let Some(v) = val { s.parsed.metadata.push(("qwen2.rope.freq_base".into(), v)); }
            let m = Model::from_parsed(&s.parsed, 6).unwrap();
            check(&format!("model-rope-base-{expect}"), close(m.rope_base, expect, 0.0));
        }
        // errors
        let err = |mutate: &dyn Fn(&mut GgufStream)| -> String {
            let mut s = make_stream(false);
            mutate(&mut s);
            Model::from_parsed(&s.parsed, 6).err().unwrap_or_else(|| "<ok>".into())
        };
        check("model-no-arch", err(&|s| s.parsed.metadata.retain(|(k, _)| k != "general.architecture"))
              == "no general.architecture metadata");
        check("model-wrong-arch", err(&|s| s.parsed.metadata[0].1 = MetaValue::Str("llama".into()))
              == "unsupported architecture: llama");
        for key in ["qwen2.embedding_length", "qwen2.block_count", "qwen2.attention.head_count",
                    "qwen2.attention.head_count_kv", "qwen2.feed_forward_length"] {
            check(&format!("model-missing-{key}"),
                  err(&|s| s.parsed.metadata.retain(|(k, _)| k != key)) == format!("missing {key}"));
        }
        check("model-zero-param", err(&|s| s.parsed.metadata[2].1 = MetaValue::Uint(0))
              == "zero hyper-parameter in metadata");
        check("model-indivisible", err(&|s| s.parsed.metadata[1].1 = MetaValue::Uint(7))
              == "embedding_length not divisible by head_count");
        // FINDING: get_u32 only accepts Uint — an Int-encoded
        // hyper-parameter reads as missing, though meta_f32
        // (rope) accepts Int. Asymmetric, pinned.
        check("model-int-hyperparam-missing-pinned",
              err(&|s| s.parsed.metadata[1].1 = MetaValue::Int(8)) == "missing qwen2.embedding_length");
        // Round 37 fix: u64 -> u32 truncation refused
        // (2^32+8 read as 8; kernel gguf flagged).
        {
            let mut s = make_stream(false);
            s.parsed.metadata[1].1 = MetaValue::Uint((1u64 << 32) + 8);
            check("model-u32-truncation-err",
                  Model::from_parsed(&s.parsed, 6).is_err());
        }
        check("model-missing-tensor", err(&|s| s.parsed.tensors.retain(|t| t.name != "blk.1.ffn_down.weight"))
              == "missing tensor blk.1.ffn_down.weight");
        check("model-missing-embd", err(&|s| s.parsed.tensors.retain(|t| t.name != "token_embd.weight"))
              == "missing token_embd.weight");
        // vocab 0: output dims [8, 0]; and dims too short
        check("model-vocab-zero", err(&|s| {
                  let i = s.parsed.tensors.iter().position(|t| t.name == "output.weight").unwrap();
                  s.parsed.tensors[i].dims = vec![8, 0];
              }) == "cannot determine vocab size");
        check("model-vocab-dims-short", err(&|s| {
                  let i = s.parsed.tensors.iter().position(|t| t.name == "output.weight").unwrap();
                  s.parsed.tensors[i].dims = vec![8];
              }) == "cannot determine vocab size");
        // duplicate metadata / tensor names: first wins
        {
            let mut s = make_stream(false);
            s.parsed.metadata.push(("qwen2.embedding_length".into(), MetaValue::Uint(16)));
            check("model-duplicate-meta-first-wins",
                  Model::from_parsed(&s.parsed, 6).map(|m| m.n_embd) == Ok(8));
        }
        // max_pos = 0 accepted (KV empty; forward then always errs)
        {
            let s = make_stream(false);
            let m = Model::from_parsed(&s.parsed, 0).unwrap();
            check("model-maxpos0-accepted-pinned", m.kv_bytes() == 0);
        }
        // Round 31 fix: tensor dims are cross-checked
        // against the hyper-parameters at parse time.
        {
            let mut s = make_stream(false);
            let i = s.parsed.tensors.iter().position(|t| t.name == "blk.0.attn_q.weight").unwrap();
            s.parsed.tensors[i].dims = vec![8, 3];
            check("model-dim-crosscheck-err", Model::from_parsed(&s.parsed, 6).is_err());
        }
    }

    // ---- end-to-end forward vs naive f64 ----
    // Tolerance 1e-2 absolute on logits: source exp ~1e-4 rel
    // (silu/softmax), sin/cos ~1e-6, sqrt ~1e-6 rel, compounding
    // over 2 layers; weights O(0.05..0.7), logits O(1).
    // Observed max diff printed (5.9e-3 on 20 Dec 2026) — a
    // RoPE-layout or GQA-mapping error would be O(0.1+).
    {
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        let mut st = RunState::new(&m);
        let mut naive = Naive::new(&m);
        let mut maxdiff = 0.0f64;
        for (pos, tok) in [1usize, 3, 0, 4].iter().enumerate() {
            forward(&mut s, &m, &mut st, *tok, pos).unwrap();
            let expect = naive.forward(&s, &m, *tok, pos);
            for i in 0..VOCAB {
                maxdiff = maxdiff.max((st.logits[i] as f64 - expect[i]).abs());
            }
        }
        println!("forward-vs-naive max |diff| = {maxdiff:.3e}");
        check("forward-vs-naive-f64", maxdiff <= 1e-2);
        // tied embeddings end-to-end
        let mut s = make_stream(true);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        let mut st = RunState::new(&m);
        let mut naive = Naive::new(&m);
        forward(&mut s, &m, &mut st, 2, 0).unwrap();
        let expect = naive.forward(&s, &m, 2, 0);
        check("forward-tied-vs-naive",
              (0..VOCAB).all(|i| close(st.logits[i], expect[i], 1e-2)));
    }

    // ---- KV cache / position edges ----
    {
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        let mut st = RunState::new(&m);
        check("forward-pos-beyond-max",
              forward(&mut s, &m, &mut st, 1, 6) == Err(StreamError::BadTensorIndex));
        check("forward-token-beyond-vocab",
              forward(&mut s, &m, &mut st, VOCAB, 0) == Err(StreamError::BadTensorIndex));
        // repeated forward at same pos idempotent (doc contract
        // the timing loop relies on) — bit-exact here
        forward(&mut s, &m, &mut st, 1, 0).unwrap();
        forward(&mut s, &m, &mut st, 3, 1).unwrap();
        let first = st.logits.clone();
        forward(&mut s, &m, &mut st, 3, 1).unwrap();
        check("forward-repeat-pos-idempotent", st.logits == first);
        // earlier token matters (KV actually read): same token
        // at pos 1 after a different pos-0 token differs
        let mut st2 = RunState::new(&m);
        forward(&mut s, &m, &mut st2, 2, 0).unwrap();
        forward(&mut s, &m, &mut st2, 3, 1).unwrap();
        check("forward-kv-context-matters",
              st2.logits.iter().zip(&first).any(|(a, b)| (a - b).abs() > 1e-4));
        // want_logits=false: logits untouched, KV still written
        // (next position matches the full sequential run)
        let mut st3 = RunState::new(&m);
        st3.logits.iter_mut().for_each(|v| *v = 123.0);
        forward_logits(&mut s, &m, &mut st3, 1, 0, false).unwrap();
        check("forward-prefill-skips-logits", st3.logits.iter().all(|&v| v == 123.0));
        forward(&mut s, &m, &mut st3, 3, 1).unwrap();
        check("forward-prefill-kv-written",
              st3.logits.iter().zip(&first).all(|(a, b)| close(*a, *b as f64, 1e-6)));
        // NOTE (pinned by construction, not run): positions
        // need not be filled in order — forward at pos 2 with
        // pos 0/1 never written attends over zero KV rows.
        // No guard in source; caller discipline only.
        let mut st4 = RunState::new(&m);
        check("forward-gap-pos-accepted-pinned",
              forward(&mut s, &m, &mut st4, 1, 2).is_ok());
    }

    // ---- forward_batch ----
    {
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        // batch == sequential, last-token logits (same maths;
        // scalar dot both paths here, so near bit-exact)
        let mut st_seq = RunState::new(&m);
        for (pos, tok) in [1usize, 3, 0, 4].iter().enumerate() {
            forward(&mut s, &m, &mut st_seq, *tok, pos).unwrap();
        }
        let mut st_batch = RunState::new(&m);
        forward_batch(&mut s, &m, &mut st_batch, &[1, 3, 0, 4], 0, true).unwrap();
        check("batch-vs-sequential-logits",
              st_batch.logits.iter().zip(&st_seq.logits).all(|(a, b)| close(*a, *b as f64, 1e-6)));
        check("batch-kv-matches-sequential",
              st_batch.kv_k.iter().zip(&st_seq.kv_k).all(|(a, b)| close(*a, *b as f64, 1e-6))
              && st_batch.kv_v.iter().zip(&st_seq.kv_v).all(|(a, b)| close(*a, *b as f64, 1e-6)));
        // batch prefill without logits, then continue singly
        let mut st_b2 = RunState::new(&m);
        st_b2.logits.iter_mut().for_each(|v| *v = 55.0);
        forward_batch(&mut s, &m, &mut st_b2, &[1, 3], 0, false).unwrap();
        let untouched = st_b2.logits.iter().all(|&v| v == 55.0);
        forward(&mut s, &m, &mut st_b2, 0, 2).unwrap();
        forward(&mut s, &m, &mut st_b2, 4, 3).unwrap();
        check("batch-prefill-then-single",
              untouched && st_b2.logits.iter().zip(&st_seq.logits)
                  .all(|(a, b)| close(*a, *b as f64, 1e-6)));
        // batch at nonzero pos0, exactly filling max_pos
        let mut st_b3 = RunState::new(&m);
        check("batch-fills-to-maxpos",
              forward_batch(&mut s, &m, &mut st_b3, &[1, 3], 4, true).is_ok());
        check("batch-empty-err",
              forward_batch(&mut s, &m, &mut st_b3, &[], 0, true) == Err(StreamError::BadTensorIndex));
        check("batch-overflow-maxpos-err",
              forward_batch(&mut s, &m, &mut st_b3, &[1, 3], 5, true) == Err(StreamError::BadTensorIndex));
        check("batch-bad-token-err",
              forward_batch(&mut s, &m, &mut st_b3, &[1, VOCAB], 0, true) == Err(StreamError::BadTensorIndex));
        // Round 31 fix: pos0 + batch is checked; extremes
        // are Err, not overflow panic / wrap bypass.
        for pos0 in [usize::MAX, usize::MAX - 1, usize::MAX / 2] {
            check(&format!("batch-pos0-{pos0}-err"),
                  forward_batch(&mut s, &m, &mut st_b3, &[1], pos0, true)
                  == Err(StreamError::BadTensorIndex));
        }
    }

    // ---- boundary error surface (shim, for the record) ----
    {
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        let mut row_buf = Vec::new();
        let mut deq = Vec::new();
        let mut out = vec![0.0f32; EMBD];
        check("boundary-row-past-end",
              read_dequant_row(&mut s, m.tok_embd, VOCAB, &mut out, &mut row_buf)
              == Err(StreamError::TensorTruncated));
        check("boundary-bad-index",
              read_dequant_row(&mut s, 9999, 0, &mut out, &mut row_buf)
              == Err(StreamError::BadTensorIndex));
        let mut y = vec![0.0f32; 3];
        check("boundary-gemv-dim-mismatch",
              gemv(&mut s, m.attn_q[0], &[1.0; EMBD], &mut y, &mut row_buf, &mut deq)
              == Err(StreamError::BadTensorIndex));
        // quantised norm tensor rejected by read_f32_tensor
        s.parsed.tensors[m.output_norm].ty = 12;
        let mut st = RunState::new(&m);
        check("boundary-quantised-norm-rejected",
              forward(&mut s, &m, &mut st, 1, 0) == Err(StreamError::UnknownTensorType));
    }

    // ---- round 31 Jeff boundary / seeded / extremes ----
    {
        // valid range sample/argmax len 1..=256: boundary
        // 0,1,2,255,256,257 + seeded random 3 in / 2 above
        // / 2 below (len 0 handled: returns 0), type
        // extremes for rng state, NaN/inf logits/temp.
        let mut seed = 0x9E3779B97F4A7C15u64;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
        let mut ok = true;
        for len in [1usize, 2, 3, 17, 255, 256, 257] {
            for _ in 0..30 {
                let logits: Vec<f32> = (0..len)
                    .map(|_| (rnd() % 4000) as f32 * 0.005 - 10.0).collect();
                ok &= argmax(&logits) < len;
                ok &= sample(&logits, 0.7, 0.9, &mut seed) < len;
                ok &= sample(&logits, f32::INFINITY, f32::NAN, &mut seed) < len;
            }
        }
        check("jeff-argmax-sample-boundary-seeded", ok);
        let mut ok = true;
        for s0 in [0u64, 1, 2, u64::MAX, u64::MAX - 1, u64::MAX / 2] {
            let mut s = s0;
            for _ in 0..500 {
                ok &= xorshift64(&mut s) != 0;
                let r = rand_f32(&mut s);
                ok &= (0.0..1.0).contains(&r);
            }
        }
        check("jeff-rng-extremes", ok);
        // rope_base boundary: 0 / negative / NaN / inf
        // Err, tiny positive Ok, cap 1e9 (round 37:
        // 1e30 was Ok, now Err past the cap)
        for (val, expect_ok) in [(0.0f64, false), (-1.0, false), (f64::NAN, false),
                                 (f64::INFINITY, false), (1e-30, true), (1.0, true),
                                 (1e9, true), (1.0000001e9, false), (1e30, false)] {
            let mut s = make_stream(false);
            let i = s.parsed.metadata.iter()
                .position(|(k, _)| k == "qwen2.rope.freq_base").unwrap();
            s.parsed.metadata[i].1 = MetaValue::Float(val);
            check(&format!("jeff-rope-base-{val}"),
                  Model::from_parsed(&s.parsed, 6).is_ok() == expect_ok);
        }
        // f64 -> f32 by bits (meta_f32): bit-identical
        // to the cast, incl. inexact and subnormal
        for val in [0.1f64, 123456.789, 1e-40, 999999999.0, 500000.5] {
            let mut s = make_stream(false);
            let i = s.parsed.metadata.iter()
                .position(|(k, _)| k == "qwen2.rope.freq_base").unwrap();
            s.parsed.metadata[i].1 = MetaValue::Float(val);
            let m = Model::from_parsed(&s.parsed, 6).unwrap();
            check(&format!("r37-rope-f64-f32-bits-{val}"),
                  m.rope_base.to_bits() == (val as f32).to_bits());
        }
        // odd head_dim Err; kv_bytes saturates at extremes
        let mut s = make_stream(false);
        s.parsed.metadata[1].1 = MetaValue::Uint(6);
        check("jeff-odd-head-dim-err", Model::from_parsed(&s.parsed, 6).is_err());
        let s = make_stream(false);
        let mut m = Model::from_parsed(&s.parsed, 6).unwrap();
        m.n_layer = usize::MAX;
        check("jeff-kv-bytes-saturates", m.kv_bytes() == usize::MAX);
        // intermediate overflow then zero factor: exact
        // product 0, not MAX (attempt 8 counterexample)
        m.n_layer = 1usize << 32;
        m.max_pos = 1usize << 32;
        m.kv_dim = 0;
        check("r37-kv-bytes-overflow-then-zero", m.kv_bytes() == 0);
        // mismatched RunState Err not panic; dot prefix
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        let mut st = RunState::new(&m);
        st.kv_k.truncate(2);
        check("jeff-mismatched-runstate-err",
              forward(&mut s, &m, &mut st, 1, 0) == Err(StreamError::BadTensorIndex));
        check("jeff-dot-prefix", dot(&[1.0, 2.0, 3.0], &[4.0, 5.0]) == 14.0
              && dot(&[], &[1.0]) == 0.0
              && dot(&[f32::NAN], &[1.0]) == -1152921504606846976.0);
        // boundary shim checked products
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        let mut row_buf = Vec::new();
        let mut deq = Vec::new();
        let mut ys = vec![0.0f32; 4];
        check("jeff-gemv-batch-huge-batch-err",
              gemv_batch(&mut s, m.attn_q[0], &[1.0; 8], &mut ys, usize::MAX,
                         &mut row_buf, &mut deq) == Err(StreamError::BadTensorIndex));
    }

    // ---- round 37: non-finite loud Err + caps ----
    {
        // NaN norm weight -> forward Err, not NaN logits
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        s.data[m.attn_norm[0]][0] = f32::NAN;
        let mut st = RunState::new(&m);
        check("r37-nan-norm-forward-err",
              forward(&mut s, &m, &mut st, 1, 0)
              == Err(StreamError::NonFiniteWeight));
        // inf embedding -> Err
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        s.data[m.tok_embd][0] = f32::INFINITY;
        let mut st = RunState::new(&m);
        check("r37-inf-embd-forward-err",
              forward(&mut s, &m, &mut st, 0, 0)
              == Err(StreamError::NonFiniteWeight));
        // huge finite weight past ACT_B -> Err
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        s.data[m.attn_q[0]][0] = 1e30;
        let mut st = RunState::new(&m);
        check("r37-huge-weight-forward-err",
              forward(&mut s, &m, &mut st, 1, 0)
              == Err(StreamError::NonFiniteWeight));
        // batch path same
        let mut s = make_stream(false);
        let m = Model::from_parsed(&s.parsed, 6).unwrap();
        s.data[m.ffn_gate[0]][0] = f32::NAN;
        let mut st = RunState::new(&m);
        check("r37-nan-batch-forward-err",
              forward_batch(&mut s, &m, &mut st, &[1, 2], 0, true)
              == Err(StreamError::NonFiniteWeight));
        // caps: embd past cap, max_pos past cap
        let mut s = make_stream(false);
        s.parsed.metadata[1].1 = MetaValue::Uint(16392);
        check("r37-embd-cap-err", Model::from_parsed(&s.parsed, 6).is_err());
        let s = make_stream(false);
        check("r37-maxpos-cap-err",
              Model::from_parsed(&s.parsed, 1048577).is_err());
        // sample seeded: NaN sprinkled never selected,
        // result always a finite-logit index
        let mut seed = 0x12345678u64;
        let mut ok = true;
        for _ in 0..200 {
            let mut logits = [0.0f32; 6];
            for v in logits.iter_mut() {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                *v = ((seed >> 40) % 200) as f32 * 0.05 - 5.0;
            }
            logits[2] = f32::NAN;
            let id = sample(&logits, 0.8, 0.95, &mut seed);
            ok &= id != 2 && logits[id].is_finite();
        }
        check("r37-sample-seeded-nan-never", ok);
    }

    println!("{pass} passed");
}
