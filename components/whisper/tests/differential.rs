// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// reference values are hand-computed / naive-DFT (f64, std
// libm) / a tiny synthetic GGUF-shaped model whose expected
// transcript is derived by hand in the builder comments --
// independent of the translated code. Tolerances stated per
// check (source float helpers: exp ~1e-4 rel, sin/cos ~1e-6,
// ln ~1e-7; mel vs naive f64 DFT 2e-2 absolute on signal bins).
// Reproduce:
//   grep -v -E '^\s*(ensures|requires) \{|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs \
//     -o /tmp/diff && timeout 60 /tmp/diff
//   rm tests/lib.rs
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn close(a: f32, b: f32, tol: f32) -> bool { (a - b).abs() <= tol }

// ---------- WAV builder ----------
fn chunk(id: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(id);
    v.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    v.extend_from_slice(payload);
    if payload.len() % 2 == 1 { v.push(0); }
    v
}
fn riff(chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut v = b"RIFF".to_vec();
    v.extend_from_slice(&0u32.to_le_bytes()); // size field: ignored by source
    v.extend_from_slice(b"WAVE");
    for c in chunks { v.extend_from_slice(c); }
    v
}
fn fmt_payload(format: u16, channels: u16, rate: u32, bits: u16) -> Vec<u8> {
    let mut p = Vec::new();
    p.extend_from_slice(&format.to_le_bytes());
    p.extend_from_slice(&channels.to_le_bytes());
    p.extend_from_slice(&rate.to_le_bytes());
    p.extend_from_slice(&(rate * 2).to_le_bytes());
    p.extend_from_slice(&2u16.to_le_bytes());
    p.extend_from_slice(&bits.to_le_bytes());
    p
}
fn pcm(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}
fn wav(format: u16, channels: u16, rate: u32, bits: u16, samples: &[i16]) -> Vec<u8> {
    riff(&[chunk(b"fmt ", &fmt_payload(format, channels, rate, bits)),
           chunk(b"data", &pcm(samples))])
}

// ---------- tiny synthetic model ----------
// d=4, heads=2, 1+1 layers, ffn=8, mel_bins=2, vocab=8,
// sot=5 transcribe=6 no_timestamps=7 eos=4. All F32, all
// weights zero, norms identity: decoder state x is exactly
// token_embd[token] + pos_emb[pos], logits = token_embd . x
// (after final norm, direction-preserving for our rows).
// token rows: 1=[10,0,0,0], 4(eos)=[-1,0,0,0], 5=[1,0,0,0],
// 7=[1,0,0,0], rest 0. Prompt ends on token 7 -> logits
// favour token 1 by ~17 over the 0-logit field. pos_emb[3]
// =[-20,0,0,0], so the token-1 step has x=[-10,0,0,0] and
// eos logit ~+1.73 wins. Expected: ids=[1], text=" one".
// 1600 samples + 16000 silence pad = 17600 -> mel 110
// frames, encoder (110-1)/2+1 = 55 frames.
type Meta = Vec<(String, MetaValue)>;
type Tensors = Vec<(String, Vec<u64>, Vec<f32>)>;

fn zeros(n: usize) -> Vec<f32> { vec![0.0; n] }
fn set_tensor(t: &mut Tensors, name: &str, dims: Vec<u64>, data: Vec<f32>) {
    if let Some(e) = t.iter_mut().find(|e| e.0 == name) {
        e.1 = dims; e.2 = data;
    } else {
        t.push((name.to_string(), dims, data));
    }
}
fn remove_tensor(t: &mut Tensors, name: &str) { t.retain(|e| e.0 != name); }
fn set_meta(m: &mut Meta, key: &str, v: MetaValue) {
    if let Some(e) = m.iter_mut().find(|e| e.0 == key) { e.1 = v; }
    else { m.push((key.to_string(), v)); }
}
fn remove_meta(m: &mut Meta, key: &str) { m.retain(|e| e.0 != key); }

fn base_meta() -> Meta {
    let u = |k: &str, v: u64| (k.to_string(), MetaValue::Uint(v));
    vec![
        ("general.architecture".into(), MetaValue::Str("whisper".into())),
        u("stt.whisper.encoder.d_model", 4),
        u("stt.whisper.encoder.n_heads", 2),
        u("stt.whisper.encoder.n_layers", 1),
        u("stt.whisper.decoder.n_layers", 1),
        u("stt.whisper.encoder.ffn_dim", 8),
        u("stt.whisper.encoder.num_mel_bins", 2),
        u("stt.whisper.decoder.vocab_size", 8),
        u("stt.whisper.encoder.max_source_positions", 64),
        u("stt.whisper.decoder.max_target_positions", 16),
        u("stt.whisper.sot_token_id", 5),
        u("stt.whisper.transcribe_token_id", 6),
        u("stt.whisper.no_timestamps_token_id", 7),
        u("tokenizer.ggml.eos_token_id", 4),
        ("stt.whisper.suppress_tokens".into(), MetaValue::IntArray(vec![])),
        ("stt.whisper.begin_suppress_tokens".into(), MetaValue::IntArray(vec![])),
        ("tokenizer.ggml.tokens".into(), MetaValue::StrArray(vec![
            "\u{120}zero".into(), "\u{120}one".into(), "\u{120}two".into(),
            "\u{120}three".into(), "<|endoftext|>".into(),
            "<|startoftranscript|>".into(), "<|transcribe|>".into(),
            "<|notimestamps|>".into(),
        ])),
    ]
}

fn add_norm(t: &mut Tensors, prefix: &str) {
    set_tensor(t, &format!("{prefix}.weight"), vec![4], vec![1.0; 4]);
    set_tensor(t, &format!("{prefix}.bias"), vec![4], zeros(4));
}
fn add_linear(t: &mut Tensors, prefix: &str, in_d: u64, out_d: u64, bias: bool) {
    set_tensor(t, &format!("{prefix}.weight"), vec![in_d, out_d],
               zeros((in_d * out_d) as usize));
    if bias {
        set_tensor(t, &format!("{prefix}.bias"), vec![out_d], zeros(out_d as usize));
    }
}
fn add_ffn(t: &mut Tensors, prefix: &str) {
    add_linear(t, &format!("{prefix}.fc1"), 4, 8, true);
    add_linear(t, &format!("{prefix}.fc2"), 8, 4, true);
}

fn base_tensors() -> Tensors {
    let mut t: Tensors = Vec::new();
    set_tensor(&mut t, "frontend.mel_filterbank", vec![201, 2], zeros(402));
    set_tensor(&mut t, "frontend.window", vec![400], zeros(400));
    set_tensor(&mut t, "enc.conv.0.weight", vec![3, 2, 4], zeros(24));
    set_tensor(&mut t, "enc.conv.0.bias", vec![4], zeros(4));
    set_tensor(&mut t, "enc.conv.1.weight", vec![3, 4, 4], zeros(48));
    set_tensor(&mut t, "enc.conv.1.bias", vec![4], zeros(4));
    set_tensor(&mut t, "enc.pos_emb.weight", vec![4, 64], zeros(256));
    add_norm(&mut t, "enc.blocks.0.norm_attn");
    add_linear(&mut t, "enc.blocks.0.attn.q", 4, 4, true);
    add_linear(&mut t, "enc.blocks.0.attn.k", 4, 4, false);
    add_linear(&mut t, "enc.blocks.0.attn.v", 4, 4, true);
    add_linear(&mut t, "enc.blocks.0.attn.out", 4, 4, true);
    add_norm(&mut t, "enc.blocks.0.norm_ffn");
    add_ffn(&mut t, "enc.blocks.0.ffn");
    add_norm(&mut t, "enc.final_norm");
    let mut emb = zeros(32);
    emb[4] = 10.0;   // token 1
    emb[16] = -1.0;  // token 4 (eos)
    emb[20] = 1.0;   // token 5 (sot)
    emb[28] = 1.0;   // token 7 (no_timestamps)
    set_tensor(&mut t, "dec.token_embd.weight", vec![4, 8], emb);
    let mut pos = zeros(64);
    pos[12] = -20.0; // position 3
    set_tensor(&mut t, "dec.pos_emb.weight", vec![4, 16], pos);
    add_norm(&mut t, "dec.blocks.0.norm_self");
    add_linear(&mut t, "dec.blocks.0.self_attn.q", 4, 4, true);
    add_linear(&mut t, "dec.blocks.0.self_attn.k", 4, 4, false);
    add_linear(&mut t, "dec.blocks.0.self_attn.v", 4, 4, true);
    add_linear(&mut t, "dec.blocks.0.self_attn.out", 4, 4, true);
    add_norm(&mut t, "dec.blocks.0.norm_cross");
    add_linear(&mut t, "dec.blocks.0.cross_attn.q", 4, 4, true);
    add_linear(&mut t, "dec.blocks.0.cross_attn.k", 4, 4, false);
    add_linear(&mut t, "dec.blocks.0.cross_attn.v", 4, 4, true);
    add_linear(&mut t, "dec.blocks.0.cross_attn.out", 4, 4, true);
    add_norm(&mut t, "dec.blocks.0.norm_ffn");
    add_ffn(&mut t, "dec.blocks.0.ffn");
    add_norm(&mut t, "dec.final_norm");
    t
}

fn assemble(meta: Meta, tensors: Tensors) -> GgufStream {
    let mut data: Vec<u8> = Vec::new();
    let mut infos = Vec::new();
    for (name, dims, vals) in &tensors {
        infos.push(TensorInfo { name: name.clone(), dims: dims.clone(),
                                ty: 0, offset: data.len() as u64 });
        for v in vals { data.extend_from_slice(&v.to_le_bytes()); }
    }
    GgufStream::new(GgufFile { version: 3, metadata: meta, tensors: infos,
                               alignment: 32, data_offset: 0 }, data)
}
fn model() -> GgufStream { assemble(base_meta(), base_tensors()) }
fn model_with(f: impl FnOnce(&mut Meta, &mut Tensors)) -> GgufStream {
    let (mut m, mut t) = (base_meta(), base_tensors());
    f(&mut m, &mut t);
    assemble(m, t)
}
fn loud(n: usize) -> Vec<i16> { vec![10000; n] }

fn main() {
    std::panic::set_hook(Box::new(|_| {})); // panic pins below
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok { println!("FAIL {name}"); panic!("FAIL {name}"); }
        pass += 1; println!("PASS {name}");
    };

    // ---------- DSP helpers ----------
    check("tanh-values", tanh_f32(0.0) == 0.0
        && close(tanh_f32(1.0), 0.76159416, 1e-4)
        && close(tanh_f32(-2.0), -0.96402758, 1e-4));
    check("tanh-clamp", tanh_f32(20.0) == 1.0 && tanh_f32(-20.0) == -1.0
        && tanh_f32(10.0) == 1.0 && tanh_f32(5.0) < 1.0 && tanh_f32(5.0) > 0.9999);
    // exact-erf GELU reference; tanh approx differs < 2e-3 (source claim)
    check("gelu-values", gelu(0.0) == 0.0
        && close(gelu(1.0), 0.84134475, 0.002)
        && close(gelu(-1.0), -0.15865525, 0.002)
        && close(gelu(2.0), 1.95449974, 0.002));
    {
        let x = [1.0f32, 2.0, 3.0, 4.0];
        let mut y = [0.0f32; 4];
        layernorm_rows(&x, 1, 4, &[1.0; 4], &[0.0; 4], &mut y);
        // mean 2.5, biased var 1.25: y = (x-2.5)/sqrt(1.25+1e-5)
        check("layernorm-hand", close(y[0], -1.341635, 1e-4)
            && close(y[3], 1.341635, 1e-4)
            && close(y.iter().sum::<f32>(), 0.0, 1e-5));
        let mut y2 = [0.0f32; 8];
        layernorm_rows(&[5.0, 5.0, 5.0, 5.0, 0.0, 0.0, 2.0, 2.0], 2, 4,
                       &[2.0, 1.0, 1.0, 1.0], &[0.5, 0.0, 0.0, -0.5], &mut y2);
        // constant row -> exactly bias; second row mean1 var1
        check("layernorm-const-and-rows", y2[0] == 0.5 && y2[3] == -0.5
            && close(y2[4], -1.5, 1e-4) && close(y2[7], 0.5, 1e-4));
    }
    check("reflect-table", reflect_idx(0, 100) == 0 && reflect_idx(99, 100) == 99
        && reflect_idx(-1, 100) == 1 && reflect_idx(100, 100) == 98
        && reflect_idx(-200, 61600) == 200
        && reflect_idx(61600, 61600) == 61598
        && reflect_idx(-61600, 61600) == 61598
        && reflect_idx(123198, 61600) == 0
        && reflect_idx(-5, 1) == 0 && reflect_idx(7, 0) == 0);
    {
        let cfg = Config { d: 2, heads: 1, head_dim: 2, enc_layers: 0,
            dec_layers: 0, ffn: 0, mel_bins: 0, vocab: 0, max_src: 0,
            max_tgt: 0, sot: 0, transcribe: 0, no_timestamps: 0, eos: 0,
            lang_detect: false };
        // scores [1/sqrt2, 0], softmax w=[0.66976, 0.33024]
        let out = attn_core(&[1.0, 0.0], &[1.0, 0.0, 0.0, 1.0],
                            &[10.0, 20.0, 30.0, 40.0], 1, 2, &cfg);
        check("attn-core-hand", close(out[0], 16.6048, 2e-3)
            && close(out[1], 26.6048, 2e-3));
        let out0 = attn_core(&[1.0, 0.0], &[], &[], 1, 0, &cfg);
        check("attn-core-no-keys-zeros", out0 == vec![0.0, 0.0]);
    }
    check("trigram-ban", trigram_forbidden(&[1, 2, 3, 1, 2]) == vec![3]
        && trigram_forbidden(&[1, 2]) == Vec::<u32>::new()
        && trigram_forbidden(&[]) == Vec::<u32>::new()
        && trigram_forbidden(&[5, 5, 5, 5]) == vec![5]
        && trigram_forbidden(&[1, 2, 9, 1, 2, 7, 1, 2]) == vec![9, 7]);
    {
        let tb = byte_table();
        check("byte-table-spots", tb[0x41] == Some(b'A') && tb[288] == Some(32)
            && tb[256] == Some(0) && tb[323] == Some(0xad)
            && tb[324] == None && tb[160] == None && tb[0xa1] == Some(0xa1)
            && tb[511] == None);
    }
    {
        let toks: Vec<String> = ["\u{120}Hello", "\u{120}world", "!",
            "\u{c3}\u{a9}", "<|endoftext|>", "\u{600}"]
            .iter().map(|s| s.to_string()).collect();
        check("detokenize-basic",
            detokenize(&toks, &[0, 1, 2, 3]) == " Hello world!\u{e9}");
        // special + unmapped (cp 0x600 >= 512) + unknown id: silently dropped
        check("detokenize-drops", detokenize(&toks, &[4, 5, 99, 2]) == "!");
        // lone 0xc3 byte -> invalid UTF-8 -> lossy replacement char
        let lone = vec!["\u{c3}".to_string()];
        check("detokenize-lossy", detokenize(&lone, &[0]) == "\u{fffd}");
    }
    check("rms-peak", rms(&[]) == 0.0 && close(rms(&[3000, 4000]), 3535.53, 1.0)
        && rms(&[160; 100]) == 160.0 && peak(&[-32768, 5]) == 32768
        && peak(&[]) == 0);
    {
        // 48k stereo DC 9000/3000 -> mono 6000, FIR unity DC gain
        let stereo: Vec<i16> = (0..4800).flat_map(|_| [9000, 3000]).collect();
        let out = decimate48_stereo_to_16k_mono(&stereo);
        check("decimate48-dc", out.len() == 1600
            && (out[800] as i32 - 6000).abs() <= 2
            && out[0] > 0 && out[0] < 6000); // zero-padded FIR edge
        check("decimate48-short", decimate48_stereo_to_16k_mono(&[1, 2, 3]).is_empty()
            && decimate48_stereo_to_16k_mono(&[]).is_empty());
    }
    {
        let mut out = [0.0f32; 32];
        let mut block = vec![0u8; 34];
        block[0] = 0x00; block[1] = 0x38; // f16 0.5
        for b in block.iter_mut().skip(2) { *b = 2; }
        check("dequant-q8", dequant_row(8, &block, &mut out).is_ok()
            && out.iter().all(|v| *v == 1.0)
            && row_bytes(8, 32) == Some(34) && row_bytes(8, 33) == None
            && row_bytes(99, 32) == None);
        let mut f = [0.0f32; 2];
        check("dequant-f32-f16",
            dequant_row(0, &[0, 0, 0x80, 0x3f, 0, 0, 0, 0xc0], &mut f).is_ok()
            && f == [1.0, -2.0]
            && dequant_row(1, &[0x00, 0x3c, 0x00, 0x40], &mut f).is_ok()
            && f == [1.0, 2.0]
            && dequant_row(30, &[0, 0, 0, 0], &mut f).is_err()); // BF16 refused
    }
    check("dot-axpy", dot(&[1.0, 2.0, 3.0, 4.0, 5.0], &[5.0, 4.0, 3.0, 2.0, 1.0]) == 35.0
        && { let mut d = [1.0f32, 2.0]; axpy(&mut d, 3.0, &[10.0, 20.0]); d == [31.0, 62.0] });

    // ---------- log-mel vs naive f64 DFT ----------
    {
        let mut host = MemoryHost::new();
        let window: Vec<f32> = (0..400).map(|i| {
            let c = (2.0 * std::f64::consts::PI * i as f64 / 400.0).cos();
            (0.5 - 0.5 * c) as f32
        }).collect();
        let samples: Vec<f32> = (0..1600).map(|i| {
            let t = i as f64 / 16000.0;
            (0.4 * (2.0 * std::f64::consts::PI * 440.0 * t).sin()
                + 0.2 * (2.0 * std::f64::consts::PI * 1230.0 * t).sin()) as f32
        }).collect();
        let mel_bins = 4;
        let mut fb = vec![0.0f32; mel_bins * 201];
        for m in 0..mel_bins {
            for b in 0..201 {
                let d = b as f64 - (20.0 + 40.0 * m as f64);
                fb[m * 201 + b] = (-d * d / 200.0).exp() as f32;
            }
        }
        let mel = log_mel(&mut host, &samples, &fb, &window, mel_bins);
        // naive reference: reflect pad, direct DFT, log10, clamp, scale
        let n = samples.len();
        let reflect = |i: i64| -> usize {
            let p = 2 * n as i64 - 2;
            let mut j = i.rem_euclid(p);
            if j >= n as i64 { j = p - j; }
            j as usize
        };
        let frames = n / 160;
        let mut expect = vec![0.0f64; frames * mel_bins];
        let mut gmax = f64::NEG_INFINITY;
        for f in 0..frames {
            let mut power = [0.0f64; 201];
            for (bin, p) in power.iter_mut().enumerate() {
                let (mut re, mut im) = (0.0f64, 0.0f64);
                for k in 0..400 {
                    let idx = reflect(f as i64 * 160 - 200 + k as i64);
                    let x = samples[idx] as f64 * window[k] as f64;
                    let a = 2.0 * std::f64::consts::PI * bin as f64 * k as f64 / 400.0;
                    re += x * a.cos();
                    im -= x * a.sin();
                }
                *p = re * re + im * im;
            }
            for m in 0..mel_bins {
                let e: f64 = (0..201).map(|b| fb[m * 201 + b] as f64 * power[b]).sum();
                let lm = e.max(1e-10).log10();
                expect[f * mel_bins + m] = lm;
                if lm > gmax { gmax = lm; }
            }
        }
        // Bins near/above the signal level match the naive DFT;
        // quiet bins sit on the f32 direct-DFT noise floor
        // (log10 power ~-3 where f64 says -7..-9), above the
        // max-8 clamp, so they are bounded, not matched -- a
        // pinned source property, see README.
        let mut max_diff = 0.0f32;
        let mut compared = 0;
        for (i, v) in mel.iter().enumerate() {
            if expect[i] > gmax - 3.0 {
                let e = ((expect[i] + 4.0) / 4.0) as f32;
                max_diff = max_diff.max((v - e).abs());
                compared += 1;
            }
        }
        let floor_scaled = ((gmax - 8.0 + 4.0) / 4.0) as f32;
        check("log-mel-vs-naive-dft", mel.len() == frames * mel_bins
            && compared >= 20 && max_diff < 2e-2
            && mel.iter().all(|v| *v >= floor_scaled - 0.01));
        // silence: log10(1e-10) = -10 -> (-10+4)/4 = -1.5 exactly-ish
        let sil = log_mel(&mut host, &vec![0.0f32; 16000], &vec![0.0f32; 80 * 201],
                          &window, 80);
        check("log-mel-silence", sil.len() == 100 * 80
            && sil.iter().all(|v| (*v + 1.5).abs() < 0.01));
        check("log-mel-empty-and-short",
            log_mel(&mut host, &[], &fb, &window, mel_bins).is_empty()
            && log_mel(&mut host, &vec![0.5f32; 159], &fb, &window, mel_bins).is_empty()
            && log_mel(&mut host, &vec![0.5f32; 160], &fb, &window, mel_bins).len() == mel_bins);
        // 1 kHz sine, delta filterbank: bin 25 (=1000/40) wins mid-frame
        let mut fb_delta = vec![0.0f32; 80 * 201];
        for m in 0..80 { fb_delta[m * 201 + m] = 1.0; }
        let sine: Vec<f32> = (0..16000).map(|i|
            (0.5 * (2.0 * std::f64::consts::PI * 1000.0 * i as f64 / 16000.0).sin()) as f32
        ).collect();
        let mel = log_mel(&mut host, &sine, &fb_delta, &window, 80);
        let mid = &mel[50 * 80..51 * 80];
        let argmax = mid.iter().enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(i, _)| i).unwrap();
        check("log-mel-dft-1khz-bin25", argmax == 25);
        // short window / filterbank: index panic, pinned as-is
        let w2 = window.clone(); let s2 = samples.clone(); let fb2 = fb.clone();
        check("log-mel-short-window-panics", catch_unwind(AssertUnwindSafe(|| {
            let mut h = MemoryHost::new();
            log_mel(&mut h, &s2, &fb2, &w2[..399], mel_bins)
        })).is_err());
        check("log-mel-short-filterbank-panics", catch_unwind(AssertUnwindSafe(|| {
            let mut h = MemoryHost::new();
            log_mel(&mut h, &s2, &fb2[..100], &w2, mel_bins)
        })).is_err());
    }

    // ---------- WAV parse ----------
    check("wav-mono16-exact",
        parse_wav_16k_mono(&wav(1, 1, 16000, 16, &[-32768, -1, 0, 1, 32767])).unwrap()
            == vec![-32768, -1, 0, 1, 32767]);
    check("wav-stereo16-average-trunc",
        parse_wav_16k_mono(&wav(1, 2, 16000, 16,
            &[100, 101, -100, -101, 32767, -32768])).unwrap() == vec![100, -100, 0]);
    check("wav-8k-upsample",
        parse_wav_16k_mono(&wav(1, 1, 8000, 16, &[0, 1600, 3200])).unwrap()
            == vec![0, 800, 1600, 2400, 3200, 3200]);
    {
        let ramp: Vec<i16> = (0..4410).map(|i| i as i16).collect();
        let out = parse_wav_16k_mono(&wav(1, 1, 44100, 16, &ramp)).unwrap();
        check("wav-44100-resample", out.len() == 1600 && out[0] == 0 && out[100] == 275);
    }
    {
        let out = parse_wav_16k_mono(&wav(1, 1, 48000, 16, &vec![9000; 4800])).unwrap();
        check("wav-48k-mono-fir", out.len() == 1600
            && (out[800] as i32 - 9000).abs() <= 2 && out[0] > 0 && out[0] < 9000);
        let st: Vec<i16> = (0..4800).flat_map(|_| [9000, 3000]).collect();
        let out = parse_wav_16k_mono(&wav(1, 2, 48000, 16, &st)).unwrap();
        check("wav-48k-stereo-fir", out.len() == 1600
            && (out[800] as i32 - 6000).abs() <= 2);
    }
    check("wav-reject-format-bits-channels",
        parse_wav_16k_mono(&wav(3, 1, 16000, 16, &[0])).unwrap_err()
            .contains("format 3 channels 1 bits 16")
        && parse_wav_16k_mono(&wav(1, 1, 16000, 8, &[0])).is_err()
        && parse_wav_16k_mono(&wav(1, 0, 16000, 16, &[0])).is_err()
        && parse_wav_16k_mono(&wav(1, 3, 16000, 16, &[0, 0, 0])).is_err()
        && parse_wav_16k_mono(&wav(65534, 1, 16000, 16, &[0])).is_err());
    check("wav-reject-rate-outside-8-48k",
        parse_wav_16k_mono(&wav(1, 1, 7999, 16, &[0])).unwrap_err()
            .contains("sample rate 7999")
        && parse_wav_16k_mono(&wav(1, 1, 48001, 16, &[0])).is_err()
        && parse_wav_16k_mono(&wav(1, 1, 8000, 16, &[7])).is_ok());
    check("wav-reject-not-riff",
        parse_wav_16k_mono(&[]).unwrap_err() == "not a RIFF/WAVE file"
        && parse_wav_16k_mono(&vec![0u8; 43]).is_err()
        && { let mut w = wav(1, 1, 16000, 16, &[1]); w[8] = b'X';
             parse_wav_16k_mono(&w).is_err() });
    check("wav-no-fmt-no-data",
        parse_wav_16k_mono(&riff(&[chunk(b"JUNK", &[0; 16]), chunk(b"data", &pcm(&[1]))])).unwrap_err()
            == "WAV has no fmt chunk"
        && parse_wav_16k_mono(&riff(&[chunk(b"fmt ",
            &fmt_payload(1, 1, 16000, 16)), chunk(b"JUNK", &[0; 16])]))
            .unwrap_err() == "WAV has no data chunk");
    {
        // fmt chunk smaller than 16 bytes is ignored, not an error in itself
        let w = riff(&[chunk(b"JUNK", &[0; 16]), chunk(b"fmt ", &[1, 0, 1, 0]), chunk(b"data", &pcm(&[5]))]);
        check("wav-fmt-too-small-ignored",
            parse_wav_16k_mono(&w).unwrap_err() == "WAV has no fmt chunk");
        // fmt sizes 17 (odd, padded) and 18 both accepted
        let mut p17 = fmt_payload(1, 1, 16000, 16); p17.push(0);
        let mut p18 = fmt_payload(1, 1, 16000, 16); p18.extend_from_slice(&[0, 0]);
        check("wav-fmt-17-18-ok",
            parse_wav_16k_mono(&riff(&[chunk(b"fmt ", &p17),
                chunk(b"data", &pcm(&[5]))])).unwrap() == vec![5]
            && parse_wav_16k_mono(&riff(&[chunk(b"fmt ", &p18),
                chunk(b"data", &pcm(&[6]))])).unwrap() == vec![6]);
    }
    check("wav-extra-chunks-and-order",
        // odd-sized JUNK before fmt, LIST between fmt and data
        parse_wav_16k_mono(&riff(&[chunk(b"JUNK", &[1, 2, 3]),
            chunk(b"fmt ", &fmt_payload(1, 1, 16000, 16)),
            chunk(b"LIST", &[9, 9]), chunk(b"data", &pcm(&[42]))])).unwrap()
            == vec![42]
        // data before fmt is accepted (order-independent scan)
        && parse_wav_16k_mono(&riff(&[chunk(b"data", &pcm(&[43])),
            chunk(b"fmt ", &fmt_payload(1, 1, 16000, 16))])).unwrap() == vec![43]);
    check("wav-duplicate-chunks-last-wins",
        parse_wav_16k_mono(&riff(&[chunk(b"fmt ", &fmt_payload(1, 1, 16000, 16)),
            chunk(b"data", &pcm(&[1, 2])), chunk(b"data", &pcm(&[3]))])).unwrap()
            == vec![3]
        && parse_wav_16k_mono(&riff(&[chunk(b"fmt ", &fmt_payload(1, 2, 16000, 16)),
            chunk(b"fmt ", &fmt_payload(1, 1, 16000, 16)),
            chunk(b"data", &pcm(&[7, 8]))])).unwrap() == vec![7, 8]);
    {
        // data chunk claims 100 bytes, only 4 present: clamped, accepted
        let mut d = b"data".to_vec();
        d.extend_from_slice(&100u32.to_le_bytes());
        d.extend_from_slice(&pcm(&[11, 22]));
        let w = riff(&[chunk(b"fmt ", &fmt_payload(1, 1, 16000, 16)), d]);
        check("wav-truncated-data-clamped",
            parse_wav_16k_mono(&w).unwrap() == vec![11, 22]);
        // odd trailing byte dropped
        let mut payload = pcm(&[33]); payload.push(0x7f);
        let w = riff(&[chunk(b"fmt ", &fmt_payload(1, 1, 16000, 16)),
                       chunk(b"data", &payload)]);
        check("wav-odd-trailing-byte", parse_wav_16k_mono(&w).unwrap() == vec![33]);
        // fmt claims 1000 bytes but only 16 present (data first): accepted
        let mut f = b"fmt ".to_vec();
        f.extend_from_slice(&1000u32.to_le_bytes());
        f.extend_from_slice(&fmt_payload(1, 1, 16000, 16));
        let w = riff(&[chunk(b"data", &pcm(&[44])), f]);
        check("wav-fmt-claimed-huge-clamped",
            parse_wav_16k_mono(&w).unwrap() == vec![44]);
    }
    check("wav-empty-and-one-frame",
        parse_wav_16k_mono(&wav(1, 1, 16000, 16, &[])).unwrap().is_empty()
        && parse_wav_16k_mono(&wav(1, 1, 8000, 16, &[])).unwrap().is_empty()
        && parse_wav_16k_mono(&wav(1, 1, 8000, 16, &[1234])).unwrap()
            == vec![1234, 1234]);
    {
        let pcm_in: Vec<i16> = (0..1600).map(|i| (i as i32 * 7 % 20000 - 10000) as i16).collect();
        check("wav-encode-roundtrip",
            parse_wav_16k_mono(&wav_encode_mono(&pcm_in, 16000)).unwrap() == pcm_in);
    }

    // ---------- synthetic-model transcription ----------
    {
        let mut host = MemoryHost::new();
        let mut stream = model();
        let tr = transcribe_pcm(&mut host, &mut stream, &loud(1600)).unwrap();
        check("synthetic-transcribe", tr.ids == vec![1] && tr.text == " one"
            && tr.mel_frames == 110 && tr.enc_frames == 55 && !tr.truncated);
        check("synthetic-logs-and-watchdog", host.watchdog_kicks > 0
            && host.logs.iter().any(|l| l.contains("beam width 3 -> 1 tokens")));
        // determinism: fresh host + model, identical result
        let mut host2 = MemoryHost::new();
        let mut stream2 = model();
        let tr2 = transcribe_pcm(&mut host2, &mut stream2, &loud(1600)).unwrap();
        check("synthetic-determinism", tr2.ids == tr.ids && tr2.text == tr.text
            && tr2.mel_frames == tr.mel_frames && tr2.enc_frames == tr.enc_frames);
    }
    check("transcribe-too-short",
        transcribe_pcm(&mut MemoryHost::new(), &mut model(), &loud(1599))
            .unwrap_err().contains("audio too short: 1599"));
    check("transcribe-wrong-arch",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| set_meta(m, "general.architecture",
                MetaValue::Str("llama".into()))), &loud(1600))
            .unwrap_err().contains("unsupported architecture: llama"));
    check("transcribe-missing-metadata",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| remove_meta(m, "stt.whisper.encoder.d_model")),
            &loud(1600)).unwrap_err().contains("missing metadata"));
    check("transcribe-bad-heads",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| set_meta(m, "stt.whisper.encoder.n_heads",
                MetaValue::Uint(3))), &loud(1600))
            .unwrap_err().contains("bad d_model/heads 4/3"));
    check("transcribe-missing-tensor",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|_, t| remove_tensor(t, "frontend.window")), &loud(1600))
            .unwrap_err().contains("missing tensor frontend.window"));
    check("transcribe-window-size-mismatch",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|_, t| set_tensor(t, "frontend.window",
                vec![399], zeros(399))), &loud(1600))
            .unwrap_err().contains("frontend.window: 399 elements, want 400"));
    check("transcribe-linear-dims-mismatch",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|_, t| set_tensor(t, "enc.blocks.0.attn.q.weight",
                vec![2, 8], zeros(16))), &loud(1600))
            .unwrap_err().contains("want [4, 4]"));
    check("transcribe-enc-frames-exceed-max-src",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, t| {
                set_meta(m, "stt.whisper.encoder.max_source_positions", MetaValue::Uint(10));
                set_tensor(t, "enc.pos_emb.weight", vec![4, 10], zeros(40));
            }), &loud(1600)).unwrap_err().contains("exceed positional limit 10"));
    check("transcribe-sot-out-of-range",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| set_meta(m, "stt.whisper.sot_token_id",
                MetaValue::Uint(99))), &loud(1600))
            .unwrap_err().contains("dec.token_embd.weight row 99"));
    check("transcribe-tokens-not-captured",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| remove_meta(m, "tokenizer.ggml.tokens")),
            &loud(1600)).unwrap_err().contains("open_with_arrays required"));
    check("transcribe-all-suppressed",
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| set_meta(m, "stt.whisper.suppress_tokens",
                MetaValue::IntArray(vec![0, 1, 2, 3, 4]))), &loud(1600))
            .unwrap_err().contains("no candidate token"));
    {
        // suppress/begin-suppress the winner: 0/2/3 tie at logit 0,
        // beam tie-break leaves ids=[3] (last maximum wins in max_by)
        let tr = transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| set_meta(m, "stt.whisper.suppress_tokens",
                MetaValue::IntArray(vec![1]))), &loud(1600)).unwrap();
        check("beam-suppress-winner-tie", tr.ids == vec![3] && tr.text == " three");
        let tr = transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| set_meta(m, "stt.whisper.begin_suppress_tokens",
                MetaValue::IntArray(vec![1]))), &loud(1600)).unwrap();
        check("beam-begin-suppress-winner", tr.ids == vec![3]);
        // negative / out-of-range suppress ids are ignored
        let tr = transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| set_meta(m, "stt.whisper.suppress_tokens",
                MetaValue::IntArray(vec![-1, 999]))), &loud(1600)).unwrap();
        check("beam-suppress-out-of-range-ignored", tr.ids == vec![1]);
        // Token 6 (> eos) can never be emitted (candidate filter
        // id > eos), but its huge logit still enters the full-vocab
        // log-sum-exp, so every allowed token's log-prob is ~-100
        // and length normalisation then favours long hypotheses:
        // the transcript garbles instead of stopping at [1].
        // Pinned exactly as the source behaves.
        let tr = transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|_, t| {
                let e = t.iter_mut().find(|e| e.0 == "dec.token_embd.weight").unwrap();
                e.2[24] = 100.0; // token 6 row
            }), &loud(1600)).unwrap();
        check("beam-token-above-eos-poisons-lse",
            tr.ids == vec![1, 0, 0, 0, 2, 0, 0, 3, 0, 0] && !tr.ids.contains(&6));
    }
    {
        // max_tgt == prompt length: max_new = 0, truncated, empty
        let tr = transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, t| {
                set_meta(m, "stt.whisper.decoder.max_target_positions", MetaValue::Uint(3));
                set_tensor(t, "dec.pos_emb.weight", vec![4, 3], zeros(12));
            }), &loud(1600)).unwrap();
        check("transcribe-max-tgt-eq-prompt", tr.ids.is_empty()
            && tr.text.is_empty() && tr.truncated);
        // zero encoder/decoder layers is accepted
        let tr = transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, _| {
                set_meta(m, "stt.whisper.encoder.n_layers", MetaValue::Uint(0));
                set_meta(m, "stt.whisper.decoder.n_layers", MetaValue::Uint(0));
            }), &loud(1600)).unwrap();
        check("transcribe-zero-layers", tr.ids == vec![1]);
    }
    {
        // lang-detect: prompt gains <|en|> (id 8, vocab 9), so the
        // -20 pos row moves to position 4
        let tr = transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, t| {
                set_meta(m, "stt.capability.lang_detect", MetaValue::Bool(true));
                set_meta(m, "stt.whisper.decoder.vocab_size", MetaValue::Uint(9));
                if let Some((_, MetaValue::StrArray(toks))) =
                    m.iter_mut().find(|e| e.0 == "tokenizer.ggml.tokens") {
                    toks.push("<|en|>".into());
                }
                let mut emb = zeros(36);
                emb[4] = 10.0; emb[16] = -1.0; emb[20] = 1.0; emb[28] = 1.0;
                emb[32] = 1.0; // <|en|> row
                set_tensor(t, "dec.token_embd.weight", vec![4, 9], emb);
                let mut pos = zeros(64);
                pos[16] = -20.0; // position 4
                set_tensor(t, "dec.pos_emb.weight", vec![4, 16], pos);
            }), &loud(1600)).unwrap();
        check("transcribe-lang-detect-en", tr.ids == vec![1] && tr.text == " one");
        check("transcribe-lang-detect-no-en-token",
            transcribe_pcm(&mut MemoryHost::new(),
                &mut model_with(|m, _| set_meta(m, "stt.capability.lang_detect",
                    MetaValue::Bool(true))), &loud(1600))
                .unwrap_err().contains("without <|en|>"));
    }
    check("transcribe-mel-bins-zero-panics", catch_unwind(AssertUnwindSafe(|| {
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, t| {
                set_meta(m, "stt.whisper.encoder.num_mel_bins", MetaValue::Uint(0));
                set_tensor(t, "frontend.mel_filterbank", vec![201, 0], zeros(0));
            }), &loud(1600))
    })).is_err()); // mel.len() / mel_bins division by zero
    check("transcribe-nan-logits-panic", catch_unwind(AssertUnwindSafe(|| {
        // vocab 16 / eos 15: >8 candidates, NaN logits reach the
        // top-8 min_by partial_cmp unwrap
        transcribe_pcm(&mut MemoryHost::new(),
            &mut model_with(|m, t| {
                set_meta(m, "stt.whisper.decoder.vocab_size", MetaValue::Uint(16));
                set_meta(m, "tokenizer.ggml.eos_token_id", MetaValue::Uint(15));
                set_meta(m, "stt.whisper.suppress_tokens",
                    MetaValue::IntArray(vec![5, 6, 7]));
                let mut emb = zeros(64);
                emb[28] = f32::NAN; // no_timestamps row
                set_tensor(t, "dec.token_embd.weight", vec![4, 16], emb);
            }), &loud(1600))
    })).is_err());

    // ---------- long-form segmentation ----------
    {
        // >29 s of silence: segments skipped before Config is even
        // read -- a bogus stream still returns Ok(empty)
        let bogus = GgufStream::new(GgufFile { version: 3, metadata: vec![],
            tensors: vec![], alignment: 32, data_offset: 0 }, vec![]);
        let tr = transcribe_pcm(&mut MemoryHost::new(), &mut bogus.clone(),
                                &vec![0i16; 480_000]).unwrap();
        check("longform-silence-skips-model", tr.text.is_empty()
            && tr.ids.is_empty() && tr.mel_frames == 0 && !tr.truncated);
        // 20-segment cap: ~8M silent samples -> truncated flag set,
        // final oversized segment still silence-skipped
        let tr = transcribe_pcm(&mut MemoryHost::new(), &mut bogus.clone(),
                                &vec![0i16; 8_000_000]).unwrap();
        check("longform-segment-cap-truncated", tr.truncated && tr.text.is_empty());
    }
    {
        // 30 s loud, quietest cut at 388000 (all-equal energy, first
        // frame wins): segments 388000 + 92000 samples
        let big = model_with(|m, t| {
            set_meta(m, "stt.whisper.encoder.max_source_positions", MetaValue::Uint(2000));
            set_tensor(t, "enc.pos_emb.weight", vec![4, 2000], zeros(8000));
        });
        let tr = transcribe_pcm(&mut MemoryHost::new(), &mut big.clone(),
                                &loud(480_000)).unwrap();
        check("longform-two-segments", tr.ids == vec![1, 1]
            && tr.text == "one one" && tr.mel_frames == 2525 + 675
            && tr.enc_frames == 1263 + 338 && !tr.truncated);
        // second segment silence: skipped, one transcript
        let mut samples = loud(480_000);
        for s in samples.iter_mut().skip(400_000) { *s = 0; }
        let tr = transcribe_pcm(&mut MemoryHost::new(), &mut big.clone(),
                                &samples).unwrap();
        check("longform-silence-segment-skipped", tr.ids == vec![1]
            && tr.mel_frames == 2625);
        // NB the segment < 0.1 s skip in transcribe_pcm is
        // unreachable: cuts land in [start+388000, start+460000]
        // and segmentation only runs while >464000 remain, so
        // every segment exceeds 4000 samples (code-reading
        // finding, README). A 5500-sample silent tail segment
        // is skipped by the silence gate instead:
        let mut samples = loud(853_500);
        for s in samples.iter_mut().skip(848_000) { *s = 0; }
        let tr = transcribe_pcm(&mut MemoryHost::new(), &mut big.clone(),
                                &samples).unwrap();
        check("longform-silent-tail-skipped", tr.ids == vec![1, 1]
            && tr.mel_frames == 2525 + 2975);
    }

    // ---------- state / host shell ----------
    {
        let mut host = MemoryHost::new();
        host.models.push(("m.gguf".into(), model()));
        let mut state = WhisperState::new();
        check("state-initial", state.cached_path().is_none()
            && state.resident_bytes() == 0);
        state.preload(&mut host, "m.gguf").unwrap();
        let resident = state.resident_bytes();
        check("state-preload-resident", resident > 0
            && state.cached_path() == Some("m.gguf") && host.open_count == 1);
        state.preload(&mut host, "m.gguf").unwrap();
        check("state-preload-path-hit", host.open_count == 1);
        state.evict_cache(&mut host);
        check("state-evict", state.cached_path().is_none()
            && state.resident_bytes() == 0
            && host.logs.iter().any(|l| l == "[whisper] model cache evicted"));
        let n_logs = host.logs.len();
        state.evict_cache(&mut host);
        check("state-evict-empty-no-log", host.logs.len() == n_logs);
        check("state-preload-missing",
            state.preload(&mut host, "nope.gguf").unwrap_err()
                .contains("open nope.gguf failed: cannot open file")
            && state.cached_path().is_none());
    }
    {
        // heap budget 0: stream cached by path, 0 resident bytes,
        // transcription still works through the slice image
        let mut host = MemoryHost::new();
        host.heap_free_bytes = 0;
        host.models.push(("m.gguf".into(), model()));
        let mut state = WhisperState::new();
        state.preload(&mut host, "m.gguf").unwrap();
        check("state-preload-no-ram-cache", state.resident_bytes() == 0
            && state.cached_path() == Some("m.gguf")
            && host.logs.iter().any(|l| l.contains("ram_cache=false")));
        check("state-transcribe-uncached",
            state.transcribe_samples(&mut host, "m.gguf", &loud(1600))
                == Some("one".to_string()));
    }
    {
        let mut host = MemoryHost::new();
        host.models.push(("m.gguf".into(), model()));
        let mut state = WhisperState::new();
        // silence gate fires before the model is opened
        check("samples-silence-gate-first",
            state.transcribe_samples(&mut host, "m.gguf", &vec![0i16; 1600])
                == Some(String::new()) && host.open_count == 0);
        check("samples-loud-trimmed",
            state.transcribe_samples(&mut host, "m.gguf", &loud(1600))
                == Some("one".to_string()));
        check("samples-missing-model-none",
            state.transcribe_samples(&mut host, "nope.gguf", &loud(1600)).is_none());
    }
    {
        let mut host = MemoryHost::new();
        host.capture = Ok(loud(1600));
        check("load-source-record-variants",
            load_source(&mut host, "record").unwrap().len() == 1600
            && load_source(&mut host, "record:250").unwrap().len() == 1600
            && load_source(&mut host, "record:abc").unwrap().len() == 1600
            && load_source(&mut host, "record:0").unwrap().len() == 1600
            && host.capture_requests == vec![5000, 250, 5000, 0]);
        host.capture = Err("no mic".into());
        check("load-source-capture-error",
            load_source(&mut host, "record").unwrap_err()
                == "capture failed: no mic");
        host.files.push(("a.wav".into(), wav(1, 1, 16000, 16, &loud(1600))));
        check("load-source-wav-file",
            load_source(&mut host, "a.wav").unwrap() == loud(1600)
            && host.logs.iter().any(|l| l.contains("a.wav: 1600 samples")));
        check("load-source-missing-file",
            load_source(&mut host, "nope.wav").unwrap_err() == "cannot read nope.wav");
    }
    {
        let mut host = MemoryHost::new();
        host.models.push(("m.gguf".into(), model()));
        host.files.push(("a.wav".into(), wav(1, 1, 16000, 16, &loud(1600))));
        host.capture = Ok(loud(1600));
        let mut state = WhisperState::new();
        state.cmd_transcribe(&mut host, "transcribe m.gguf a.wav");
        check("cmd-transcribe", host.logs.iter()
            .any(|l| l == "[whisper] transcript: one"));
        state.cmd_transcribe(&mut host, "transcribe m.gguf");
        // first token is always discarded as the command word
        state.cmd_transcribe(&mut host, "m.gguf a.wav");
        check("cmd-transcribe-usage", host.logs.iter()
            .filter(|l| l.contains("Usage: ai transcribe")).count() == 2);
        state.cmd_listen(&mut host, "listen m.gguf 250");
        check("cmd-listen", host.capture_requests == vec![250]);
        state.cmd_listen(&mut host, "listen");
        check("cmd-listen-usage", host.logs.iter()
            .any(|l| l.contains("Usage: ai listen")));
        check("transcribe-source",
            state.transcribe_source(&mut host, "m.gguf", "a.wav")
                == Some("one".to_string()));
    }
    {
        let mut host = MemoryHost::new();
        host.models.push(("m.gguf".into(), model()));
        host.files.push(("a.wav".into(), wav(1, 1, 16000, 16, &loud(1600))));
        let mut state = WhisperState::new();
        state.cmd_voiceask(&mut host, "voiceask m.gguf a.wav llm.gguf table");
        check("cmd-voiceask", host.asks == vec!["ask llm.gguf table one".to_string()]
            && state.cached_path().is_none()); // evicted before ask
        // silence: no ask, model never opened
        host.files.push(("sil.wav".into(), wav(1, 1, 16000, 16, &vec![0i16; 1600])));
        state.cmd_voiceask(&mut host, "voiceask m.gguf sil.wav llm.gguf table");
        check("cmd-voiceask-silence-no-ask", host.asks.len() == 1
            && host.logs.iter().any(|l| l.contains("empty transcript, not asking")));
        state.cmd_voiceask(&mut host, "voiceask m.gguf");
        check("cmd-voiceask-usage", host.logs.iter()
            .any(|l| l.contains("Usage: ai voiceask")));
    }
    {
        let mut host = MemoryHost::new();
        cmd_whispertest(&mut host);
        check("cmd-whispertest-9-of-9",
            host.logs.last().map(|l| l.as_str()) == Some("[whispertest] 9/9 passed"));
    }

    println!("{pass} passed");
}
