// Differential tests for src/lib.rt. UNVERIFIED as Rattle;
// reference values are independent: hand/Python-computed
// constants, a naive f64 reimplementation of the Qwen2
// forward pass below (std libm exp/sin/cos/sqrt, not the
// source's polynomial approximations), and statistical
// checks with stated tolerances. Quirks of the source are
// pinned as-is and labelled FINDING; nothing is fixed here.
// Reproduce:
//   grep -v -E '^\s*(ensures|requires) \{|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs \
//     -o /tmp/diff && timeout 60 /tmp/diff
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
        // FINDING: short w / short out panic by indexing (the
        // requires contract excludes this; source has no check).
        check("rmsnorm-short-w-panics-pinned",
              std::panic::catch_unwind(|| { let mut o = [0.0f32; 4]; rmsnorm(&x, &[1.0], &mut o) }).is_err());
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
        // FINDING: any NaN logit (or NaN temp, or +inf/-inf
        // logits) poisons the softmax sum to NaN; the draw
        // loop never fires and sample falls through to the
        // last entry of the sorted list (observed: last
        // index), still consuming the RNG. No guard in source.
        let mut rng = 42u64;
        check("sample-all-nan-pinned",
              sample(&[f32::NAN, f32::NAN, f32::NAN], 1.0, 1.0, &mut rng) == 2 && rng == 0xa95514aaa);
        check("sample-one-nan-poisons-pinned",
              sample(&[f32::NAN, 1.0, 0.0], 1.0, 1.0, &mut 42u64) == 2);
        check("sample-nan-temp-pinned",
              sample(&[1.0, 2.0, 0.0], f32::NAN, 1.0, &mut 42u64) == 2);
        check("sample-inf-logit-pinned",
              sample(&[f32::INFINITY, 1.0], 1.0, 1.0, &mut 42u64) == 1
              && sample(&[f32::NEG_INFINITY, f32::NEG_INFINITY], 1.0, 1.0, &mut 42u64) == 1);
        // top_p NaN: clamp passes NaN through, cutoff test
        // false, so it behaves as keep-everything.
        check("sample-topp-nan-keeps-all-pinned",
              sample(&[2.0, 1.0, 0.0], 1.0, f32::NAN, &mut 42u64)
              == sample(&[2.0, 1.0, 0.0], 1.0, 1.0, &mut 42u64));
        // FINDING: empty logits, temp > 0 panics (probs[keep-1]
        // with keep = 0); temp = 0 returns argmax's 0.
        check("sample-empty-temp-pos-panics-pinned",
              std::panic::catch_unwind(|| sample(&[], 1.0, 1.0, &mut 1u64)).is_err());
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
        // FINDING: u64 -> u32 truncation in get_u32: 2^32+8
        // reads as 8 and is accepted.
        {
            let mut s = make_stream(false);
            s.parsed.metadata[1].1 = MetaValue::Uint((1u64 << 32) + 8);
            check("model-u32-truncation-pinned",
                  Model::from_parsed(&s.parsed, 6).map(|m| m.n_embd) == Ok(8));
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
        // FINDING: no cross-check that tensor dims match the
        // hyper-parameters (e.g. attn_q rows != n_embd) or that
        // n_kv <= n_head / head_dim even for RoPE. Mismatches
        // surface later as boundary BadTensorIndex or, for odd
        // head_dim, a silently unrotated last pair. Pinned at
        // from_parsed level here.
        {
            let mut s = make_stream(false);
            let i = s.parsed.tensors.iter().position(|t| t.name == "blk.0.attn_q.weight").unwrap();
            s.parsed.tensors[i].dims = vec![8, 3];
            check("model-no-dim-crosscheck-pinned", Model::from_parsed(&s.parsed, 6).is_ok());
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
        // FINDING (not run — would wrap/panic on huge allocs):
        // pos0 + batch is unchecked arithmetic; pos0 near
        // usize::MAX wraps in release and slips past the
        // max_pos check. Same shape as other LenaOS parsers;
        // caller-supplied pos0 only. Recorded in README.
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

    println!("{pass} passed");
}
