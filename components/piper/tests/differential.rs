// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// run against the contract-stripped Rust:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//     src/lib.rt | sed -E 's/, Drop\)/)/g' > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on \
//     tests/differential.rs -o /tmp/diff-piper \
//     && timeout 60 /tmp/diff-piper
// (Delete tests/lib.rs afterwards; it is generated.)
//
// Expected values are independent: phoneme/id sequences worked
// out from the ARPAbet->IPA table + standard Piper
// phoneme_id_map, activations/spline from libm values and
// symmetry, conv/conv_transpose/layer_norm from naive loops
// below, and a hand-built tiny synthetic model (hidden 2,
// inter 2, 1 head, 1 encoder layer, 1 SDP ConvFlow, 1
// coupling block, 1 WaveNet layer, one x2 upsample stage, 3
// resblocks) whose zero/bias-only variants have exact
// hand-computed outputs.
//
// Round 35 fixes pinned (were findings): phoneme-map JSON is
// parsed properly (any spacing, no substring injection from
// string values/nested objects, a parseable map is
// authoritative -- no fallback ids mixed into a permuted
// map); stale tts duplicate cafe panic and stale ai-math
// sqrt/ln/exp synced with canonical; sigmoid/tanh NaN guards
// (their fin_le clauses were false for NaN), gelu(-inf/NaN);
// metadata zero/huge/wrong-type/truncating values rejected
// with caps (inter, sample_rate, layers, upsample total);
// tensor-shape trust removed (conv k0/empty dims/surplus,
// conv_transpose stride>k, short/unreadable bias+norm+m,
// embedding OOV, exact stage channel counts);
// read_f32_tensor overflow/non-finite; spline filter 0 /
// non-finite conditioning identity; duration/gain NaN
// errors; cmd piperx prefix rejected; unbounded text/map
// capped. Kept pinned with justification in README:
// internal ?/! -> ".", trailing punctuation loss, zero
// layers/blocks/upsample-stages degenerate-open, gain-0
// silence, speak returning its synth name on play failure.
// Boundary method (Jeff): limit-1/limit/limit+1, seeded
// random in range, 2 above, 2 below, type extremes.
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}
fn ids_of(text: &str) -> Vec<u32> {
    text_to_ids(text, None).unwrap().0
}
fn ph_of(text: &str) -> Vec<&'static str> {
    text_to_ids(text, None).unwrap().1.iter().map(|p| p.0).collect()
}

// ---------- tiny synthetic model ----------
fn tensor(name: &str, dims: &[u64], vals: &[f32]) -> HostTensor {
    let mut bytes = Vec::new();
    for v in vals {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    HostTensor { name: name.to_string(), dims: dims.to_vec(), ty: 0, bytes }
}

/// All tensor shapes the tiny model needs: (name, dims).
fn shapes() -> Vec<(String, Vec<u64>)> {
    let mut s: Vec<(String, Vec<u64>)> = Vec::new();
    fn add(s: &mut Vec<(String, Vec<u64>)>, n: &str, d: &[u64]) {
        s.push((n.to_string(), d.to_vec()));
    }
    add(&mut s, "enc_p.emb.weight", &[2, 128]); // vocab 128 > max id 122
    let a = "enc_p.encoder.attn_layers.0";
    for c in ["conv_q", "conv_k", "conv_v", "conv_o"] {
        add(&mut s, &format!("{a}.{c}.weight"), &[1, 2, 2]);
        add(&mut s, &format!("{a}.{c}.bias"), &[2]);
    }
    add(&mut s, &format!("{a}.emb_rel_k"), &[2, 3]);
    add(&mut s, &format!("{a}.emb_rel_v"), &[2, 3]);
    for n in ["norm_layers_1.0", "norm_layers_2.0"] {
        add(&mut s, &format!("enc_p.encoder.{n}.gamma"), &[2]);
        add(&mut s, &format!("enc_p.encoder.{n}.beta"), &[2]);
    }
    for c in ["conv_1", "conv_2"] {
        add(&mut s, &format!("enc_p.encoder.ffn_layers.0.{c}.weight"), &[1, 2, 2]);
        add(&mut s, &format!("enc_p.encoder.ffn_layers.0.{c}.bias"), &[2]);
    }
    add(&mut s, "enc_p.proj.weight", &[1, 2, 4]);
    add(&mut s, "enc_p.proj.bias", &[4]);
    add(&mut s, "dp.pre.weight", &[1, 2, 2]);
    add(&mut s, "dp.pre.bias", &[2]);
    let dds = |s: &mut Vec<(String, Vec<u64>)>, prefix: &str| {
        for l in 0..3 {
            s.push((format!("{prefix}.convs_sep.{l}.weight"), vec![3, 1, 2]));
            s.push((format!("{prefix}.convs_sep.{l}.bias"), vec![2]));
            s.push((format!("{prefix}.norms_1.{l}.gamma"), vec![2]));
            s.push((format!("{prefix}.norms_1.{l}.beta"), vec![2]));
            s.push((format!("{prefix}.convs_1x1.{l}.weight"), vec![1, 2, 2]));
            s.push((format!("{prefix}.convs_1x1.{l}.bias"), vec![2]));
            s.push((format!("{prefix}.norms_2.{l}.gamma"), vec![2]));
            s.push((format!("{prefix}.norms_2.{l}.beta"), vec![2]));
        }
    };
    dds(&mut s, "dp.convs");
    add(&mut s, "dp.proj.weight", &[1, 2, 2]);
    add(&mut s, "dp.proj.bias", &[2]);
    add(&mut s, "dp.flows.3.pre.weight", &[1, 1, 2]);
    add(&mut s, "dp.flows.3.pre.bias", &[2]);
    dds(&mut s, "dp.flows.3.convs");
    add(&mut s, "dp.flows.3.proj.weight", &[1, 2, 29]);
    add(&mut s, "dp.flows.3.proj.bias", &[29]);
    add(&mut s, "dp.flows.0.m", &[2]);
    add(&mut s, "flow.flows.0.pre.weight", &[1, 1, 2]);
    add(&mut s, "flow.flows.0.pre.bias", &[2]);
    add(&mut s, "flow.flows.0.enc.in_layers.0.weight", &[1, 2, 4]);
    add(&mut s, "flow.flows.0.enc.in_layers.0.bias", &[4]);
    add(&mut s, "flow.flows.0.enc.res_skip_layers.0.weight", &[1, 2, 2]);
    add(&mut s, "flow.flows.0.enc.res_skip_layers.0.bias", &[2]);
    add(&mut s, "flow.flows.0.post.weight", &[1, 2, 1]);
    add(&mut s, "flow.flows.0.post.bias", &[1]);
    add(&mut s, "dec.conv_pre.weight", &[1, 2, 2]);
    add(&mut s, "dec.conv_pre.bias", &[2]);
    add(&mut s, "dec.ups.0.weight", &[4, 2, 2]);
    add(&mut s, "dec.ups.0.bias", &[2]);
    for rb in 0..3 {
        for c in 0..2 {
            add(&mut s, &format!("dec.resblocks.{rb}.convs.{c}.weight"), &[3, 2, 2]);
            add(&mut s, &format!("dec.resblocks.{rb}.convs.{c}.bias"), &[2]);
        }
    }
    add(&mut s, "dec.conv_post.weight", &[1, 2, 1]);
    add(&mut s, "dec.conv_post.bias", &[1]);
    s
}

fn meta(pairs: &[(&str, MetaValue)]) -> Vec<(String, MetaValue)> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}
fn tiny_meta() -> Vec<(String, MetaValue)> {
    use MetaValue::*;
    meta(&[
        ("general.architecture", Str("piper".into())),
        ("piper.hidden_channels", Uint(2)),
        ("piper.inter_channels", Uint(2)),
        ("piper.n_heads", Uint(1)),
        ("piper.n_layers_enc", Uint(1)),
        ("piper.n_flow_blocks", Uint(1)),
        ("piper.n_wn_layers", Uint(1)),
        ("piper.n_upsample_stages", Uint(1)),
        ("piper.upsample_rate.0", Uint(2)),
        ("piper.sample_rate", Uint(22050)),
    ])
}

/// fill(name, index) -> value; overrides replace whole tensors.
fn tiny_model(
    fill: &dyn Fn(&str, usize) -> f32,
    overrides: &HashMap<String, Vec<f32>>,
) -> HostModel {
    let tensors: Vec<HostTensor> = shapes()
        .iter()
        .map(|(name, dims)| {
            let n: u64 = dims.iter().product();
            let vals: Vec<f32> = match overrides.get(name) {
                Some(v) => v.clone(),
                None => (0..n as usize).map(|i| fill(name, i)).collect(),
            };
            tensor(name, dims, &vals)
        })
        .collect();
    let file_size = tensors.iter().map(|t| t.bytes.len() as u64).sum::<u64>() + 1000;
    HostModel { metadata: tiny_meta(), tensors, file_size }
}
fn zero_model() -> HostModel {
    tiny_model(&|_, _| 0.0, &HashMap::new())
}
fn pattern_model() -> HostModel {
    // Deterministic small weights; gamma tensors get 1.0 so
    // LayerNorm does not zero the signal path.
    tiny_model(
        &|name, i| {
            if name.ends_with(".gamma") {
                1.0
            } else {
                ((i * 7 + name.len()) % 11) as f32 * 0.02 - 0.1
            }
        },
        &HashMap::new(),
    )
}
fn set_meta(m: &mut HostModel, key: &str, v: MetaValue) {
    m.metadata.retain(|(k, _)| k != key);
    m.metadata.push((key.to_string(), v));
}
fn set_tensor(m: &mut HostModel, name: &str, dims: &[u64], vals: &[f32]) {
    let t = m.tensors.iter_mut().find(|t| t.name == name).unwrap();
    *t = tensor(name, dims, vals);
}

// ---------- host harness ----------
#[derive(Default)]
struct State {
    logs: Vec<String>,
    writes: Vec<(String, Vec<u8>)>,
    plays: Vec<(Vec<i16>, u32)>,
    loads: Vec<String>,
    formant_calls: Vec<String>,
    tick: u64,
}
struct Harness {
    state: Rc<RefCell<State>>,
    load: Box<dyn Fn(&str) -> Result<HostModel, String>>,
    now: Box<dyn Fn() -> u64>,
    log: Box<dyn Fn(&str)>,
    write: Box<dyn Fn(&str, &[u8]) -> bool>,
    play: Box<dyn Fn(&[i16], u32) -> Result<String, String>>,
    formant: Box<dyn Fn(&str) -> Vec<i16>>,
    heap_free: u64,
}
impl Harness {
    fn new(model: HostModel) -> Harness {
        Harness::with(model, true, false, 1 << 30)
    }
    fn with(model: HostModel, write_ok: bool, play_err: bool, heap_free: u64) -> Harness {
        let state = Rc::new(RefCell::new(State::default()));
        let (s1, s2, s3, s4, s5, s6) = (
            state.clone(), state.clone(), state.clone(),
            state.clone(), state.clone(), state.clone(),
        );
        Harness {
            state,
            load: Box::new(move |path: &str| {
                s1.borrow_mut().loads.push(path.to_string());
                if path == "bad" {
                    Err("no such file".to_string())
                } else {
                    Ok(model.clone())
                }
            }),
            now: Box::new(move || {
                let mut st = s2.borrow_mut();
                st.tick += 7;
                st.tick
            }),
            log: Box::new(move |line: &str| s3.borrow_mut().logs.push(line.to_string())),
            write: Box::new(move |path: &str, data: &[u8]| {
                s4.borrow_mut().writes.push((path.to_string(), data.to_vec()));
                write_ok
            }),
            play: Box::new(move |pcm: &[i16], rate: u32| {
                s5.borrow_mut().plays.push((pcm.to_vec(), rate));
                if play_err {
                    Err("no device".to_string())
                } else {
                    Ok("testdev".to_string())
                }
            }),
            formant: Box::new(move |text: &str| {
                s6.borrow_mut().formant_calls.push(text.to_string());
                vec![100, -100, 0]
            }),
            heap_free,
        }
    }
    fn host(&self) -> Host<'_> {
        Host {
            load_model: &*self.load,
            heap_free: self.heap_free,
            now: &*self.now,
            log: &*self.log,
            write_file: &*self.write,
            play_pcm: &*self.play,
            formant_synth: &*self.formant,
        }
    }
}
fn open(model: HostModel) -> Result<Piper, String> {
    let h = Harness::new(model.clone());
    Piper::from_host("m.gguf", model, h.heap_free, &h.host())
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}");
        pass += 1;
        println!("PASS {name}");
    };

    // ---- text_to_ids: framing, stress, R absorption ----
    check("ids-hello-world", ids_of("hello world.") == vec![
        1,0,20,0,120,0,102,0,24,0,59,0,100,0,3,0,35,0,120,0,62,0,122,0,24,0,17,0,10,0,2]);
    check("ids-father-r-absorbed", ids_of("father.") == vec![
        1,0,19,0,120,0,51,0,122,0,41,0,59,0,10,0,2]);
    check("ids-car-r-absorbed-final", ids_of("car") == vec![1,0,23,0,120,0,51,0,122,0,2]);
    // R before a word gap is absorbed even if next word is vowel-initial.
    check("ids-far-away", ids_of("far away") == vec![
        1,0,19,0,120,0,51,0,122,0,3,0,120,0,54,0,122,0,18,0,74,0,2]);
    check("ids-the-cat-function-unstressed", ids_of("the cat") == vec![
        1,0,41,0,59,0,3,0,23,0,120,0,39,0,32,0,2]);
    check("ids-single-a", ids_of("a") == vec![1, 0, 59, 0, 2]);
    check("ids-uppercase-same", ids_of("HELLO") == ids_of("hello"));
    check("ids-comma-pause", ids_of("hello, world") == vec![
        1,0,20,0,120,0,102,0,24,0,59,0,100,0,8,0,3,0,35,0,120,0,62,0,122,0,24,0,17,0,2]);
    // Finding: internal ?/! pauses become "." (SIL run), not ?/!.
    check("ids-internal-question-becomes-dot",
        ids_of("hello? world") == ids_of("hello! world")
        && ids_of("hello? world").contains(&10)
        && !ids_of("hello? world").contains(&13));
    check("ids-final-question", ids_of("hello?").ends_with(&[13, 0, 2]));
    check("ids-final-bang", ids_of("hello!").ends_with(&[4, 0, 2]));
    // Finding: punctuation not at trim_end is lost (trailing SIL trimmed).
    check("ids-hello-paren-dot-lost", ids_of("hello.)") == ids_of("hello"));
    check("ids-double-dot-single", ids_of("hello..") == ids_of("hello."));
    check("ids-empty-err", text_to_ids("", None).is_err()
        && text_to_ids("   ", None).is_err()
        && text_to_ids("☃", None).is_err());
    check("ids-unknown-char-ignored", ids_of("hello ☃ world") == ids_of("hello world"));
    check("ids-apostrophe", ph_of("don't") == vec!["D", "OW", "N", "T"]);
    check("ids-hyphen", ph_of("well-known") == vec!["W", "EH", "L", "SIL", "N", "AW", "N"]);
    // ---- numbers (phonemiser expansion) ----
    check("ids-42", ids_of("42") == vec![
        1,0,19,0,120,0,54,0,122,0,32,0,21,0,122,0,3,0,32,0,33,0,122,0,2]);
    check("ph-3.14", ph_of("3.14") == vec![
        "TH","R","IY","SIL","P","OY","N","T","SIL","W","AH","N","SIL","F","AO","R"]);
    check("ph-pounds", ph_of("£5") == vec!["F","AY","V","SIL","P","AW","N","D","Z"]);
    check("ph-percent", ph_of("50%").contains(&"ER"));
    check("ph-007-digit-by-digit", ph_of("007") == vec![
        "Z","ER","OW","SIL","Z","ER","OW","SIL","S","EH","V","EH","N"]);
    check("ph-42nd-ordinal", ph_of("42nd") == vec![
        "F","AO","R","T","IY","SIL","S","EH","K","AH","N","D"]);
    check("ph-minus", ph_of("-5")[..5] == ["M","IH","N","AH","Z"]);
    check("ids-too-long-err", {
        let e = text_to_ids(&"hello ".repeat(40), None).err().unwrap();
        e.contains("text too long") && e.contains("220")
    });
    // ---- phoneme map handling ----
    check("map-permuted-used-no-fallback-mixing", {
        let m = "{\"^\": [7], \"_\": [8], \"$\": [9], \"h\": [99]}";
        let ids = text_to_ids("hello", Some(m)).unwrap().0;
        // Round 35: symbols the permuted map lacks are
        // dropped, never mixed with standard ids (120).
        ids == vec![7, 8, 99, 8, 9]
    });
    // Round 35: any JSON spacing parses.
    check("map-nospace-used", map_id(Some("{\"h\":[99]}"), "h") == Some(99));
    check("map-space-used", map_id(Some("{ \"h\" : [ 99 ] }"), "h") == Some(99));
    check("map-empty-neg-big-invalid-none",
        map_id(Some("{\"h\": []}"), "h").is_none()
        && map_id(Some("{\"h\": [-1]}"), "h").is_none()
        && map_id(Some("{\"h\": [99999999999]}"), "h").is_none()
        && map_id(Some("{\"h\": [1.5]}"), "h").is_none()
        && map_id(Some("{\"h\": \"99\"}"), "h").is_none()
        && map_id(Some("{}"), "h").is_none()
        && map_id(Some("{\"x\": [1]}"), "h").is_none());
    check("map-substring-injection-rejected",
        // String value / nested object containing the old
        // needle must not inject an id.
        map_id(Some("{\"note\": \"\\\"h\\\": [99]\", \"h\": [20]}"), "h") == Some(20)
        && map_id(Some("{\"x\": {\"h\": [99]}, \"h\": [20]}"), "h") == Some(20)
        && map_id(Some("{\"ah\": [99], \"h\": [20]}"), "h") == Some(20)
        && map_id(Some("{\"h\": [20], \"h\": [99]}"), "h") == Some(20)
        && map_id(Some("{\"\\u0068\": [42]}"), "h") == Some(42)
        && map_id(Some("{\"h\": [20]} trailing"), "h") == Some(20)
        && map_id(Some("not json"), "h") == Some(20)
        && map_id(None, "h") == Some(20));
    check("map-unknown-symbol-from-map", map_id(Some("{\"o\": [7]}"), "o") == Some(7));
    check("fallback-missing-symbol", fallback_id("o").is_none() && fallback_id("ɐ").is_none());
    check("ipa-table", ipa_for("CH", false, false) == ["t", "ʃ"]
        && ipa_for("JH", false, false) == ["d", "ʒ"]
        && ipa_for("AH", true, false) == ["ʌ"]
        && ipa_for("AH", false, false) == ["ə"]
        && ipa_for("AH", true, true) == ["ɜ", "ː"]
        && ipa_for("EY", true, true) == ["ɛ", "ə"]
        && ipa_for("OW", false, true) == ["ɔ", "ː"]
        && ipa_for("XX", true, false).is_empty());

    // ---- small maths vs libm ----
    check("sigmoid", sigmoid(0.0) == 0.5
        && close(sigmoid(1.0), 0.7310586, 1e-5)
        && close(sigmoid(-20.0), 2.0611536e-9, 1e-10)
        && sigmoid(20.0) == 1.0);
    check("tanh", tanh_f32(0.0) == 0.0
        && close(tanh_f32(1.0), 0.7615942, 1e-5)
        && tanh_f32(11.0) == 1.0 && tanh_f32(-11.0) == -1.0);
    check("gelu", gelu(0.0) == 0.0
        && close(gelu(1.0), 0.8413447, 2e-3)
        && close(gelu(-1.0), -0.1586553, 2e-3));
    check("leaky", leaky(2.0) == 2.0 && leaky(-2.0) == -0.2);
    check("softplus", close(softplus(0.0), std::f32::consts::LN_2, 1e-5)
        && softplus(21.0) == 21.0
        && close(softplus(-21.0), (-21.0f32).exp(), 1e-12)
        && close(softplus(20.0), 20.0, 1e-3));
    // Spline: zero conditioning is the identity (symmetric
    // bins, unit derivatives); tails are identity by design.
    check("spline-zero-identity", [-5.0f32, -2.5, -1.0, 0.0, 1.0, 2.5, 5.0]
        .iter().all(|&u| close(spline_inverse(u, &[0.0; 29], 192), u, 1e-4)));
    check("spline-tails-short-nan", spline_inverse(7.0, &[0.0; 29], 192) == 7.0
        && spline_inverse(-7.0, &[0.0; 29], 192) == -7.0
        && spline_inverse(1.0, &[0.0; 3], 192) == 1.0
        && spline_inverse(f32::NAN, &[0.0; 29], 192).is_nan()
        && spline_inverse(1.0, &[0.0; 29], 0) == 1.0);
    check("spline-nonzero-monotonic-finite", {
        let mut h = [0.0f32; 29];
        h[0] = 30.0; h[10] = -30.0; h[20] = 5.0;
        let ys: Vec<f32> = (-4..=4).map(|i| spline_inverse(i as f32, &h, 192)).collect();
        ys.iter().all(|y| y.is_finite() && *y >= -5.0 && *y <= 5.0)
            && ys.windows(2).all(|w| w[1] >= w[0])
    });

    // ---- duplicated pcm helpers ----
    check("pcm-rms-peak", close(pcm::rms(&[3, 4]), (12.5f32).sqrt(), 1e-5)
        && pcm::rms(&[]) == 0.0 && pcm::peak(&[-5, 3]) == 5 && pcm::peak(&[]) == 0);
    check("pcm-checksum-fnv", {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for &s in &[1i16, -2, 300] {
            for b in (s as u16).to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        pcm::pcm_checksum(&[1, -2, 300]) == h
    });
    check("pcm-wav-header", {
        let w = pcm::wav_encode_mono(&[1, -1], 22050);
        w.len() == 48 && &w[0..4] == b"RIFF" && &w[8..12] == b"WAVE"
            && u32::from_le_bytes(w[24..28].try_into().unwrap()) == 22050
            && u32::from_le_bytes(w[40..44].try_into().unwrap()) == 4
    });

    // ---- read_f32_tensor boundary ----
    check("read-f32-f16", {
        let f32t = tensor("a", &[2], &[1.5, -2.5]);
        let mut f16t = tensor("b", &[2], &[]);
        f16t.ty = 1;
        f16t.bytes = [0x3c00u16, 0x0001].iter().flat_map(|v| v.to_le_bytes()).collect();
        let ts = vec![f32t, f16t];
        let mut out = Vec::new();
        read_f32_tensor(&ts, 0, &mut out).is_ok() && out == vec![1.5, -2.5]
            && read_f32_tensor(&ts, 1, &mut out).is_ok()
            && out[0] == 1.0 && out[1] == 5.960464477539063e-8
    });
    check("read-errors", {
        let mut q = tensor("q", &[2], &[1.0, 2.0]);
        q.ty = 8;
        let mut trunc = tensor("t", &[4], &[1.0]);
        trunc.bytes.truncate(4);
        let mut extra = tensor("e", &[1], &[9.0, 8.0, 7.0]);
        extra.dims = vec![1];
        let empty_dims = tensor("z", &[], &[3.0]);
        let ts = vec![q, trunc, extra, empty_dims];
        let mut out = Vec::new();
        read_f32_tensor(&ts, 0, &mut out) == Err(StreamError::UnknownTensorType)
            && read_f32_tensor(&ts, 1, &mut out) == Err(StreamError::TensorTruncated)
            && read_f32_tensor(&ts, 99, &mut out) == Err(StreamError::BadTensorIndex)
            // Extra bytes ignored; empty dims = 1 element.
            && read_f32_tensor(&ts, 2, &mut out).is_ok() && out == vec![9.0]
            && read_f32_tensor(&ts, 3, &mut out).is_ok() && out == vec![3.0]
    });

    // ---- from_host metadata handling ----
    check("open-arch-rejected", {
        let mut m = zero_model();
        set_meta(&mut m, "general.architecture", MetaValue::Str("llama".into()));
        open(m).is_err()
    });
    check("open-dims-validated-thinly", {
        let bad = |key: &str, v: u64| {
            let mut m = zero_model();
            set_meta(&mut m, key, MetaValue::Uint(v));
            open(m).is_err()
        };
        bad("piper.hidden_channels", 0) && bad("piper.n_heads", 0)
            && bad("piper.n_heads", 3) && bad("piper.inter_channels", 3)
            // Round 35: inter 0 rejected; zero layers /
            // upsample stages stay degenerate-but-open.
            && bad("piper.inter_channels", 0)
            && { let mut m = zero_model();
                 set_meta(&mut m, "piper.n_layers_enc", MetaValue::Uint(0));
                 set_meta(&mut m, "piper.n_upsample_stages", MetaValue::Uint(0));
                 open(m).is_ok() }
    });
    check("open-defaults-and-truncation", {
        // Only arch + one ConvFlow tensor: all dims default.
        let m = HostModel {
            metadata: meta(&[("general.architecture", MetaValue::Str("piper".into()))]),
            tensors: vec![tensor("dp.flows.3.pre.weight", &[1], &[0.0])],
            file_size: 10,
        };
        let p = open(m).unwrap();
        p.hidden == 192 && p.inter == 192 && p.heads == 2 && p.enc_layers == 6
            && p.ups_rates == vec![8, 8, 4] && p.res_kernels == vec![3, 5, 7]
            && p.sample_rate == 22050 && p.sdp_flows == vec![3]
    });
    check("open-meta-truncate-str-rejected-dup-first", {
        // Round 35: truncating u64->u32 metadata and
        // wrong-type values are rejected, not wrapped /
        // silently defaulted. Duplicate keys: first wins.
        let mut m = zero_model();
        set_meta(&mut m, "piper.hidden_channels", MetaValue::Uint((1u64 << 32) + 2));
        let trunc_err = open(m.clone()).is_err();
        set_meta(&mut m, "piper.hidden_channels", MetaValue::Str("2".into()));
        let str_err = open(m.clone()).is_err();
        m.metadata.insert(0, ("piper.hidden_channels".into(), MetaValue::Uint(4)));
        let dup_first = open(m).map(|p| p.hidden) == Ok(4);
        trunc_err && str_err && dup_first
    });
    check("open-sdp-flow-discovery", {
        let mut m = zero_model();
        m.tensors.push(tensor("dp.flows.7.pre.weight", &[1], &[0.0]));
        m.tensors.push(tensor("dp.flows.7.pre.weight", &[1], &[0.0]));
        m.tensors.push(tensor("dp.flows.x.pre.weight", &[1], &[0.0]));
        // Finding: dp.flows.0 with a pre.weight is treated as a
        // ConvFlow despite the affine comment.
        m.tensors.push(tensor("dp.flows.0.pre.weight", &[1], &[0.0]));
        open(m).map(|p| p.sdp_flows) == Ok(vec![0, 3, 7])
    });
    check("open-no-sdp-flows-err", {
        let mut m = zero_model();
        m.tensors.retain(|t| t.name != "dp.flows.3.pre.weight");
        open(m).is_err()
    });
    check("open-ups-default-rates", {
        let mut m = zero_model();
        set_meta(&mut m, "piper.n_upsample_stages", MetaValue::Uint(4));
        m.metadata.retain(|(k, _)| k != "piper.upsample_rate.0");
        // 8*8*4*4 = 1024, exactly at the round-35 cap.
        open(m).map(|p| p.ups_rates) == Ok(vec![8, 8, 4, 4])
    });

    // ---- conv primitives vs naive ----
    check("conv-naive-k3", {
        let mut m = zero_model();
        // weight [cout][cin][k] = 0..12 scaled, bias [10, 20]
        let w: Vec<f32> = (0..12).map(|i| i as f32 * 0.1).collect();
        set_tensor(&mut m, "dec.resblocks.0.convs.0.weight", &[3, 2, 2], &w);
        set_tensor(&mut m, "dec.resblocks.0.convs.0.bias", &[2], &[10.0, 20.0]);
        let mut p = open(m).unwrap();
        let x: Vec<f32> = vec![1.0, 2.0, 3.0, 4.0, -1.0, 0.5, 2.0, -2.0]; // [2][4]
        let (out, cout) = p.conv(&x, 2, 4, "dec.resblocks.0.convs.0", 1, false).unwrap();
        let mut want = vec![0.0f32; 8];
        for o in 0..2 {
            for t in 0..4 {
                let mut acc = [10.0, 20.0][o];
                for i in 0..2 {
                    for k in 0..3 {
                        let src = t as isize + k as isize - 1;
                        if (0..4).contains(&src) {
                            acc += w[(o * 2 + i) * 3 + k] * x[i * 4 + src as usize];
                        }
                    }
                }
                want[o * 4 + t] = acc;
            }
        }
        cout == 2 && out.iter().zip(&want).all(|(a, b)| close(*a, *b, 1e-5))
    });
    check("conv-even-kernel-asymmetric-pad", {
        // Finding: k=2, dilation 1 -> pad 0, output shifted.
        let mut m = zero_model();
        set_tensor(&mut m, "dec.resblocks.0.convs.0.weight", &[2, 2, 2],
                   &[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        set_tensor(&mut m, "dec.resblocks.0.convs.0.bias", &[2], &[0.0, 0.0]);
        let mut p = open(m).unwrap();
        let (out, _) = p.conv(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0], 2, 3,
                              "dec.resblocks.0.convs.0", 1, false).unwrap();
        out[..3] == [1.0, 2.0, 3.0]
    });
    check("conv-short-and-unreadable-bias-err", {
        // Round 35: short bias zero-fill and silently
        // dropped unreadable bias are errors now.
        let mut m = zero_model();
        set_tensor(&mut m, "dec.conv_pre.weight", &[1, 2, 2], &[1.0, 0.0, 0.0, 1.0]);
        set_tensor(&mut m, "dec.conv_pre.bias", &[1], &[5.0]);
        let mut p = open(m.clone()).unwrap();
        let short_err = p.conv(&[1.0, 1.0], 2, 1, "dec.conv_pre", 1, false).is_err();
        m.tensors.iter_mut().find(|t| t.name == "dec.conv_pre.bias").unwrap().ty = 8;
        let mut p = open(m).unwrap();
        short_err && p.conv(&[1.0, 1.0], 2, 1, "dec.conv_pre", 1, false).is_err()
    });
    check("conv-missing-and-shape-err", {
        let mut p = open(zero_model()).unwrap();
        p.conv(&[0.0; 4], 2, 2, "nope", 1, false).is_err()
            && p.conv(&[0.0; 6], 3, 2, "dec.conv_pre", 1, false).is_err()
    });
    check("conv-empty-dims-and-k0-err", {
        // Round 35: were panics (dims[0] index, div by k=0).
        let mut m = zero_model();
        set_tensor(&mut m, "dec.conv_pre.weight", &[], &[1.0]);
        let mut p = open(m).unwrap();
        let e1 = p.conv(&[0.0; 1], 1, 1, "dec.conv_pre", 1, false).is_err();
        let mut m = zero_model();
        set_tensor(&mut m, "dec.conv_pre.weight", &[0, 2, 2], &[]);
        let mut p = open(m).unwrap();
        let e2 = p.conv(&[0.0; 2], 2, 1, "dec.conv_pre", 1, false).is_err();
        // Surplus weights, cin 0, dilation 0.
        let mut m = zero_model();
        set_tensor(&mut m, "dec.conv_pre.weight", &[3, 1, 1], &[1.0; 3]);
        set_tensor(&mut m, "dec.conv_pre.bias", &[1], &[0.0]);
        let mut p = open(m).unwrap();
        let e3 = p.conv(&[0.0; 2], 2, 1, "dec.conv_pre", 1, false).is_err();
        let e4 = p.conv(&[], 0, 1, "dec.conv_pre", 1, false).is_err();
        let e5 = p.conv(&[0.0; 2], 2, 1, "dec.conv_pre", 0, false).is_err();
        e1 && e2 && e3 && e4 && e5
    });
    check("conv-transpose-naive", {
        let mut m = zero_model();
        // cin1 cout1 k2 stride2 pad0: out[2t]=w0*x[t], out[2t+1]=w1*x[t]
        set_tensor(&mut m, "dec.ups.0.weight", &[2, 1, 1], &[3.0, -1.0]);
        set_tensor(&mut m, "dec.ups.0.bias", &[1], &[10.0]);
        let mut p = open(m).unwrap();
        let (out, cout, t) = p.conv_transpose(&[1.0, 2.0], 1, 2, "dec.ups.0", 2).unwrap();
        cout == 1 && t == 4 && out == vec![13.0, 9.0, 16.0, 8.0]
    });
    check("conv-transpose-stride-gt-k-err", {
        // Round 35: pad (k-stride)/2 underflowed (wrap in
        // release, panic overflow-checked). Stride == k is
        // the boundary and still works; stride 0 errors.
        let mut m = zero_model();
        set_tensor(&mut m, "dec.ups.0.weight", &[2, 1, 1], &[3.0, -1.0]);
        set_tensor(&mut m, "dec.ups.0.bias", &[1], &[10.0]);
        let mut p = open(m).unwrap();
        p.conv_transpose(&[1.0, 2.0], 1, 2, "dec.ups.0", 4).is_err()
            && p.conv_transpose(&[1.0, 2.0], 1, 2, "dec.ups.0", 0).is_err()
            && p.conv_transpose(&[1.0, 2.0], 1, 2, "dec.ups.0", 2).is_ok()
    });
    check("layer-norm-known-and-short-gamma-err", {
        let mut m = zero_model();
        set_tensor(&mut m, "enc_p.encoder.norm_layers_1.0.gamma", &[2], &[2.0, 1.0]);
        set_tensor(&mut m, "enc_p.encoder.norm_layers_1.0.beta", &[2], &[0.5, -0.5]);
        let mut p = open(m.clone()).unwrap();
        let mut x = vec![1.0f32, 3.0]; // [2][1]: mean2 var1
        p.layer_norm(&mut x, 2, 1, "enc_p.encoder.norm_layers_1.0").unwrap();
        let inv = 1.0 / (1.0f32 + 1e-5).sqrt();
        let ok = close(x[0], -inv * 2.0 + 0.5, 1e-5) && close(x[1], inv - 0.5, 1e-5);
        set_tensor(&mut m, "enc_p.encoder.norm_layers_1.0.gamma", &[1], &[2.0]);
        set_tensor(&mut m, "enc_p.encoder.norm_layers_1.0.beta", &[1], &[0.5]);
        let mut p = open(m).unwrap();
        let mut x = vec![1.0f32, 3.0];
        // Round 35: short gamma/beta error, no defaults.
        ok && p.layer_norm(&mut x, 2, 1, "enc_p.encoder.norm_layers_1.0").is_err()
            && p.layer_norm(&mut x, 0, 1, "enc_p.encoder.norm_layers_1.0").is_err()
    });
    check("text-encoder-id-oov-err", {
        // Round 35: ids clamp-to-last-row is now an error;
        // the last valid id (127 of 128) still works.
        let mut p = open(pattern_model()).unwrap();
        p.text_encoder(&[127]).is_ok()
            && p.text_encoder(&[128]).is_err()
            && p.text_encoder(&[9999]).is_err()
            && p.text_encoder(&[u32::MAX]).is_err()
    });
    check("text-encoder-empty-emb-err", {
        let mut m = zero_model();
        set_tensor(&mut m, "enc_p.emb.weight", &[2, 0], &[]);
        let mut p = open(m).unwrap();
        p.text_encoder(&[1]).is_err()
    });

    // ---- end-to-end synthetic synthesis ----
    check("synth-zero-exact", {
        let h = Harness::new(zero_model());
        let mut st = PiperState::new();
        let out = st.synthesise(&h.host(), "m.gguf", "a").unwrap();
        out.ids == vec![1, 0, 59, 0, 2] && out.durations == vec![1; 5]
            && out.frames == 5 && out.pcm.len() == 10
            && out.pcm.iter().all(|v| *v == 0)
            && out.raw_peak == 0.0 && out.raw_rms == 0.0 && out.gain == 0.0
            && out.sample_rate == 22050
            && out.enc_ms == 7 && out.sdp_ms == 7 && out.flow_ms == 7 && out.dec_ms == 7
    });
    check("synth-post-bias-normalised", {
        let mut ov = HashMap::new();
        ov.insert("dec.conv_post.bias".to_string(), vec![0.5]);
        let h = Harness::new(tiny_model(&|_, _| 0.0, &ov));
        let mut st = PiperState::new();
        let out = st.synthesise(&h.host(), "m.gguf", "a").unwrap();
        let raw = 0.5f32.tanh();
        close(out.raw_peak, raw, 1e-5) && close(out.raw_rms, raw, 1e-5)
            && close(out.gain, 0.89 / raw, 1e-3)
            && out.pcm.iter().all(|v| (*v as i32 - 29163).abs() <= 1)
    });
    check("synth-duration-from-affine-m", {
        // logw = 0 - (-0.5) = 0.5, ceil(exp(0.5)) = 2 per id.
        let mut ov = HashMap::new();
        ov.insert("dp.flows.0.m".to_string(), vec![-0.5, 0.0]);
        let h = Harness::new(tiny_model(&|_, _| 0.0, &ov));
        let mut st = PiperState::new();
        let out = st.synthesise(&h.host(), "m.gguf", "a").unwrap();
        out.durations == vec![2; 5] && out.frames == 10 && out.pcm.len() == 20
    });
    check("synth-unreadable-or-short-m-err", {
        // Round 35: present-but-unreadable/short affine m
        // errors instead of silently meaning m = 0.
        let mut m = zero_model();
        set_tensor(&mut m, "dp.flows.0.m", &[2], &[-0.5, 0.0]);
        m.tensors.iter_mut().find(|t| t.name == "dp.flows.0.m").unwrap().ty = 8;
        let h = Harness::new(m);
        let mut st = PiperState::new();
        let unreadable = st.synthesise(&h.host(), "m.gguf", "a").is_err();
        let mut m = zero_model();
        set_tensor(&mut m, "dp.flows.0.m", &[1], &[-0.5]);
        let h = Harness::new(m);
        let mut st = PiperState::new();
        unreadable && st.synthesise(&h.host(), "m.gguf", "a").is_err()
    });
    check("synth-pattern-deterministic-normalised", {
        let h = Harness::new(pattern_model());
        let mut st = PiperState::new();
        let a = st.synthesise(&h.host(), "m.gguf", "hello world.").unwrap();
        let b = st.synthesise(&h.host(), "m.gguf", "hello world.").unwrap();
        a.pcm == b.pcm && a.frames >= a.ids.len()
            && a.pcm.len() == a.frames * 2
            && a.raw_peak.is_finite() && a.raw_peak > 1e-6
            && (a.pcm.iter().map(|v| (*v as i32).abs()).max().unwrap() - 29163).abs() <= 1
    });
    check("synth-frames-cap-err", {
        let mut ov = HashMap::new();
        ov.insert("dp.flows.0.m".to_string(), vec![-4.0, 0.0]); // 55 frames/id
        let h = Harness::new(tiny_model(&|_, _| 0.0, &ov));
        let mut st = PiperState::new();
        let e = st.synthesise(&h.host(), "m.gguf", "hello world").err().unwrap();
        e.contains("latent frames")
    });
    check("synth-sample-rate-zero-err", {
        // Round 35: was an integer-divide panic in
        // synthesise; rejected at open now.
        let mut m = zero_model();
        set_meta(&mut m, "piper.sample_rate", MetaValue::Uint(0));
        let h = Harness::new(m);
        let mut st = PiperState::new();
        st.synthesise(&h.host(), "m.gguf", "a").is_err()
    });
    check("synth-no-upsample-stage", {
        let mut m = zero_model();
        set_meta(&mut m, "piper.n_upsample_stages", MetaValue::Uint(0));
        let h = Harness::new(m);
        let mut st = PiperState::new();
        let out = st.synthesise(&h.host(), "m.gguf", "a").unwrap();
        out.pcm.len() == out.frames
    });
    check("synth-resblock-kernel-meta-ignored", {
        let mut m = pattern_model();
        let h1 = Harness::new(m.clone());
        let mut st = PiperState::new();
        let a = st.synthesise(&h1.host(), "m.gguf", "hello").unwrap();
        set_meta(&mut m, "piper.resblock_kernel.0", MetaValue::Uint(31));
        set_meta(&mut m, "piper.resblock_kernel.1", MetaValue::Uint(1));
        let h2 = Harness::new(m);
        let mut st = PiperState::new();
        let b = st.synthesise(&h2.host(), "m.gguf", "hello").unwrap();
        a.pcm == b.pcm
    });
    check("synth-missing-tensor-err", {
        let mut m = zero_model();
        m.tensors.retain(|t| t.name != "dec.conv_post.weight");
        let h = Harness::new(m);
        let mut st = PiperState::new();
        st.synthesise(&h.host(), "m.gguf", "a").err().unwrap()
            .contains("missing tensor dec.conv_post.weight")
    });

    // ---- cache / state semantics ----
    check("cache-hit-replace-failed-load-keeps", {
        let h = Harness::new(zero_model());
        let mut st = PiperState::new();
        st.synthesise(&h.host(), "m.gguf", "a").unwrap();
        st.synthesise(&h.host(), "m.gguf", "a").unwrap();
        let one = h.state.borrow().loads.len() == 1;
        st.synthesise(&h.host(), "other.gguf", "a").unwrap();
        let two = h.state.borrow().loads.len() == 2;
        let failed = st.synthesise(&h.host(), "bad", "a").is_err();
        // Previous cache survived the failed load: hit, no reload.
        st.synthesise(&h.host(), "other.gguf", "a").unwrap();
        one && two && failed && h.state.borrow().loads.len() == 3
    });
    check("preload-resident-evict", {
        let model = zero_model();
        let fs = model.file_size;
        let h = Harness::new(model);
        let mut st = PiperState::new();
        st.preload(&h.host(), "m.gguf").unwrap();
        let resident = st.resident_bytes() == fs;
        st.preload(&h.host(), "m.gguf").unwrap();
        let no_reload = h.state.borrow().loads.len() == 1;
        st.evict_cache(&h.host());
        resident && no_reload && st.resident_bytes() == 0
    });
    check("resident-zero-when-heap-small", {
        // Budget is heap_free - 24MiB saturating; model still works.
        let h = Harness::with(zero_model(), true, false, 1024);
        let mut st = PiperState::new();
        st.preload(&h.host(), "m.gguf").unwrap();
        st.resident_bytes() == 0
            && st.synthesise(&h.host(), "m.gguf", "a").is_ok()
    });

    // ---- speak / commands shell ----
    check("speak-piper-writes-and-plays", {
        let h = Harness::new(zero_model());
        let mut st = PiperState::new();
        let who = st.speak(&h.host(), "m.gguf", "a");
        let s = h.state.borrow();
        who == "piper" && s.writes.len() == 1 && s.writes[0].0 == "/PIPER.WAV"
            && &s.writes[0].1[0..4] == b"RIFF"
            && s.plays.len() == 1 && s.plays[0].1 == 22050 && s.plays[0].0.len() == 10
    });
    check("speak-write-and-play-failure-still-piper", {
        let h = Harness::with(zero_model(), false, true, 1 << 30);
        let mut st = PiperState::new();
        st.speak(&h.host(), "m.gguf", "a") == "piper"
            && h.state.borrow().plays.len() == 1
    });
    check("speak-fallback-formant", {
        let h = Harness::new(zero_model());
        let mut st = PiperState::new();
        let who = st.speak(&h.host(), "bad", "hello");
        let s = h.state.borrow();
        who == "formant" && s.formant_calls == vec!["hello".to_string()]
            && s.plays[0].0 == vec![100, -100, 0] && s.plays[0].1 == tts::SYNTH_RATE
            && s.writes.is_empty()
    });
    check("voice-toggle-and-reply", {
        let h = Harness::new(zero_model());
        let mut st = PiperState::new();
        st.speak_reply_if_enabled(&h.host(), "a");
        let off_quiet = h.state.borrow().plays.is_empty();
        st.set_voice_model(Some("m.gguf".into()));
        st.speak_reply_if_enabled(&h.host(), "   ");
        let blank_quiet = h.state.borrow().plays.is_empty();
        st.speak_reply_if_enabled(&h.host(), "a");
        off_quiet && blank_quiet && h.state.borrow().plays.len() == 1
            && st.voice_model().as_deref() == Some("m.gguf")
    });
    check("cmd-pipervoice", {
        let h = Harness::new(zero_model());
        let mut st = PiperState::new();
        st.cmd_pipervoice(&h.host(), "pipervoice m.gguf");
        let on = st.voice_model().as_deref() == Some("m.gguf");
        st.cmd_pipervoice(&h.host(), "pipervoice");
        st.cmd_pipervoice(&h.host(), "pipervoice off");
        on && st.voice_model().is_none()
            && h.state.borrow().logs.iter().any(|l| l.contains("pipervoice on: m.gguf"))
    });
    check("cmd-piper-usage-and-prefix-boundary", {
        let h = Harness::new(zero_model());
        let mut st = PiperState::new();
        st.cmd_piper(&h.host(), "piper");
        st.cmd_piper(&h.host(), "piper onlymodel");
        let usage = h.state.borrow().logs.iter()
            .filter(|l| l.contains("Usage: ai piper")).count() == 2;
        // Round 35: "piperx" no longer loads model "x".
        st.cmd_piper(&h.host(), "piperx m.gguf a");
        st.cmd_pipervoice(&h.host(), "pipervoicex m.gguf");
        let rejected = h.state.borrow().loads.is_empty()
            && h.state.borrow().plays.is_empty()
            && st.voice_model().is_none();
        st.cmd_piper(&h.host(), "piper m.gguf a");
        usage && rejected && h.state.borrow().loads == vec!["m.gguf".to_string()]
            && h.state.borrow().plays.len() == 1
    });
    check("cmd-pipertest-golden-legs", {
        let h = Harness::new(zero_model());
        cmd_pipertest(&h.host());
        let logs = h.state.borrow().logs.clone();
        logs.iter().any(|l| l.contains("pipertest done: 4/4 PASS"))
    });


    // ---- round 35 expanded: boundary / seeded / extremes ----
    check("r35-cafe-no-panic", {
        // Stale tts duplicate panicked mid-char on café.
        text_to_ids("café", None).is_ok()
            && text_to_ids("naïve résumé", None).is_ok()
            && text_to_ids("cafe\u{301}", None).is_ok()
            && !tts::phonemise("café").is_empty()
    });
    check("r35-unbounded-text-and-map", {
        let at_cap = "a ".repeat(2048); // 4096 bytes
        let over_cap = format!("{}a", at_cap); // 4097
        let e1 = text_to_ids(&over_cap, None).err().unwrap();
        let e2 = text_to_ids("hello", Some(&"x".repeat(65537))).err().unwrap();
        e1.contains("4096") && e2.contains("too large")
            && text_to_ids(&at_cap, None).err().unwrap().contains("220")
            && map_id(Some(&"x".repeat(65537)), "h").is_none()
    });
    check("r35-maths-extremes", {
        sigmoid(f32::NAN) == 0.5 && sigmoid(f32::INFINITY) == 1.0
            && sigmoid(f32::NEG_INFINITY) == 0.0
            && tanh_f32(f32::NAN) == 0.0 && tanh_f32(f32::INFINITY) == 1.0
            && gelu(f32::NEG_INFINITY) == 0.0 && gelu(f32::NAN) == 0.0
            && gelu(f32::INFINITY) == f32::INFINITY
            && gelu(-10.0) == 0.0 && gelu(10.0) == 10.0
            && gelu(-9.0).abs() < 1e-15 && close(gelu(9.0), 9.0, 1e-6)
            && leaky(f32::NAN) == 0.0 && leaky(f32::INFINITY) == f32::INFINITY
            && softplus(f32::NAN) == 0.0 && softplus(f32::INFINITY) == f32::INFINITY
            && softplus(f32::NEG_INFINITY) == 0.0
    });
    check("r35-stale-math-sync", {
        // Canonical ai-math round 17 behaviour.
        sqrt_f32(f32::INFINITY) == f32::INFINITY
            && sqrt_f32(f32::NAN).is_nan() && sqrt_f32(0.0) == 0.0
            && close(sqrt_f32(1e-42), 1e-21, 1e-24)
            && close(sqrt_f32(2.0), std::f32::consts::SQRT_2, 1e-5)
            && exp_f32(f32::NAN).is_nan() && exp_f32(f32::INFINITY) == f32::INFINITY
            && exp_f32(f32::NEG_INFINITY) == 0.0
            && ln_f32(f32::INFINITY) == f32::INFINITY && ln_f32(f32::NAN).is_nan()
            && ln_f32(0.0) == f32::NEG_INFINITY && close(ln_f32(1.0), 0.0, 1e-6)
    });
    check("r35-spline-guards", {
        let mut nan_h = [0.0f32; 29];
        nan_h[3] = f32::NAN;
        let mut inf_h = [0.0f32; 29];
        inf_h[25] = f32::INFINITY;
        let mut huge_h = [0.0f32; 29];
        huge_h[0] = 1.0e7;
        spline_inverse(1.5, &nan_h, 192) == 1.5
            && spline_inverse(-1.5, &inf_h, 192) == -1.5
            && spline_inverse(0.5, &huge_h, 192) == 0.5
            && spline_inverse(0.5, &[0.0; 29], 0) == 0.5
            && spline_inverse(f32::INFINITY, &[0.0; 29], 192) == f32::INFINITY
    });
    check("r35-duration-gain-boundaries", {
        duration_for_logw(-4.0) == Some(1)
            && duration_for_logw(0.0) == Some(1)
            && duration_for_logw(0.5) == Some(2)
            && duration_for_logw(4.0) == Some(55)
            && duration_for_logw(100.0) == Some(55)
            && duration_for_logw(-100.0) == Some(1)
            && duration_for_logw(f32::NAN).is_none()
            && duration_for_logw(f32::INFINITY).is_none()
            && duration_for_logw(f32::NEG_INFINITY).is_none()
            && gain_for_peak(0.0) == Some(0.0)
            && gain_for_peak(1e-6) == Some(0.0)
            && gain_for_peak(0.89) == Some(1.0)
            && gain_for_peak(1.0).map(|g| close(g, 0.89, 1e-7)) == Some(true)
            && gain_for_peak(f32::NAN).is_none()
            && gain_for_peak(f32::INFINITY).is_none()
            && gain_for_peak(-1.0).is_none()
    });
    check("r35-read-f32-overflow-nonfinite", {
        let mut huge = tensor("huge", &[u64::MAX], &[1.0]);
        let mut huge2 = tensor("huge2", &[1 << 62, 4], &[1.0]);
        let over_cap = tensor("cap", &[16_777_217], &[1.0]);
        let nan_t = tensor("nan", &[1], &[f32::NAN]);
        let inf_t = tensor("inf", &[1], &[f32::INFINITY]);
        let mut f16inf = tensor("f16inf", &[1], &[]);
        f16inf.ty = 1;
        f16inf.bytes = 0x7c00u16.to_le_bytes().to_vec();
        huge.bytes = vec![0; 16];
        huge2.bytes = vec![0; 16];
        let ts = vec![huge, huge2, over_cap, nan_t, inf_t, f16inf];
        let mut out = Vec::new();
        read_f32_tensor(&ts, 0, &mut out).is_err()
            && read_f32_tensor(&ts, 1, &mut out).is_err()
            && read_f32_tensor(&ts, 2, &mut out).is_err()
            && read_f32_tensor(&ts, 3, &mut out) == Err(StreamError::NonFiniteWeight)
            && read_f32_tensor(&ts, 4, &mut out) == Err(StreamError::NonFiniteWeight)
            && read_f32_tensor(&ts, 5, &mut out) == Err(StreamError::NonFiniteWeight)
    });
    check("r35-metadata-caps", {
        let bad = |key: &str, v: u64| {
            let mut m = zero_model();
            set_meta(&mut m, key, MetaValue::Uint(v));
            open(m).is_err()
        };
        let good = |key: &str, v: u64| {
            let mut m = zero_model();
            set_meta(&mut m, key, MetaValue::Uint(v));
            open(m).is_ok()
        };
        // sample_rate limit-1/limit/limit+1 both ends + truncating huge
        bad("piper.sample_rate", 3999) && good("piper.sample_rate", 4000)
            && good("piper.sample_rate", 192000) && bad("piper.sample_rate", 192001)
            && bad("piper.sample_rate", (1u64 << 32) + 22050)
            && bad("piper.hidden_channels", 2049) && bad("piper.inter_channels", 2050)
            && bad("piper.n_layers_enc", 33) && good("piper.n_layers_enc", 32)
            && bad("piper.n_flow_blocks", 33) && bad("piper.n_wn_layers", 33)
            && bad("piper.n_upsample_stages", 9)
            && bad("piper.upsample_rate.0", 0) && bad("piper.upsample_rate.0", 65)
            && good("piper.upsample_rate.0", 64)
            && bad("piper.resblock_kernel.0", 0) && bad("piper.resblock_kernel.0", 32)
            && bad("piper.filter_channels", 8193)
            && { // upsample total over cap: 64*64
                let mut m = zero_model();
                set_meta(&mut m, "piper.n_upsample_stages", MetaValue::Uint(2));
                set_meta(&mut m, "piper.upsample_rate.0", MetaValue::Uint(64));
                set_meta(&mut m, "piper.upsample_rate.1", MetaValue::Uint(64));
                open(m).is_err()
            }
            && { // dp.flows index over cap
                let mut m = zero_model();
                m.tensors.push(tensor("dp.flows.65.pre.weight", &[1], &[0.0]));
                open(m).is_err()
            }
    });
    check("r35-synth-malformed-models-err", {
        // Non-finite bias, OOV map id, short stage bias:
        // errors (formant fallback), never panics/NaN PCM.
        let mut ov = HashMap::new();
        ov.insert("dec.conv_post.bias".to_string(), vec![f32::NAN]);
        let h = Harness::new(tiny_model(&|_, _| 0.0, &ov));
        let mut st = PiperState::new();
        let nan_err = st.synthesise(&h.host(), "m.gguf", "a").is_err();
        let mut m = zero_model();
        m.metadata.push((
            "piper.phoneme_id_map".into(),
            MetaValue::Str("{\"h\": [9999]}".into()),
        ));
        let h = Harness::new(m);
        let mut st = PiperState::new();
        let oov_err = st.synthesise(&h.host(), "m.gguf", "hello").is_err();
        let mut m = zero_model();
        set_tensor(&mut m, "dec.conv_pre.bias", &[1], &[0.0]);
        let h = Harness::new(m);
        let mut st = PiperState::new();
        nan_err && oov_err && st.synthesise(&h.host(), "m.gguf", "a").is_err()
    });
    check("r35-seeded-random-no-panic-bounded", {
        // Seeded LCG: activations bounded on random finite
        // extremes; map parser and phonemiser never panic
        // on mutated inputs.
        let mut seed: u64 = 0x1234_5678_9abc_def0;
        let mut next = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as u32
        };
        let mut ok = true;
        for _ in 0..2000 {
            let x = (next() % 20001) as f32 / 100.0 - 100.0;
            let s = sigmoid(x);
            let th = tanh_f32(x);
            ok &= (0.0..=1.0).contains(&s) && (-1.0..=1.0).contains(&th)
                && gelu(x).is_finite() && softplus(x).is_finite();
            let mut h = [0.0f32; 29];
            for v in h.iter_mut() {
                *v = (next() % 2001) as f32 / 10.0 - 100.0;
            }
            let u = (next() % 1001) as f32 / 100.0 - 5.0;
            ok &= spline_inverse(u, &h, 192).is_finite();
        }
        let alphabet: Vec<char> = "{}[]\",:0123456789truefalsn\\u h^_$é☃".chars().collect();
        for _ in 0..500 {
            let len = (next() % 60) as usize;
            let s: String = (0..len)
                .map(|_| alphabet[(next() as usize) % alphabet.len()])
                .collect();
            let _ = map_id(Some(&s), "h");
            let _ = text_to_ids(&s, Some(&s));
        }
        ok
    });

    println!("{pass} passed");
}
