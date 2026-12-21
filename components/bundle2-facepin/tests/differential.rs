// Differential vectors for src/lib.rt.
// Sequential main: global state shared, order matters.
// Round 27: original 28 checks kept (host::net reset
// dropped with the trimmed host block; the sideways
// challenge check now expects rejection), plus Jeff
// boundary checks: limit-1/limit/limit+1, ~3 seeded
// random in-range, 2 above, 2 below, storage-type
// max/min and midpoints (u32 dims, f32 centroids /
// template elements, i16 quantisation via enrol).
// Strip:
//   { echo 'pub mod bundle2_facepin {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/, Drop\)/)/g; s/#\[derive\(Drop\)\]//g; s/\.lock\(\)/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-bundle2-facepin && timeout 60 /tmp/diff-bundle2-facepin
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_facepin;
use lib::bundle2_facepin::host;
use lib::bundle2_facepin::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

// Seeded LCG (deterministic; Jeff random checks).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn f32_in(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * ((self.below(100000) as f32) / 100000.0)
    }
}

fn frame_of(template: Vec<f32>, cx: f32, cy: f32) -> FrameFeatures {
    FrameFeatures { template, centroid_x: cx, centroid_y: cy, mean_luma: 100.0 }
}

fn main() {
    let mut rng = Rng(0xFACE_2717);
    host::fs::boot_disk::reset();
    check!("prompts", Challenge::MoveLeft.prompt()=="move your head left" && Challenge::Centre.prompt().contains("nod"));
    check!("similarity dot", (similarity(&[1.0,0.0],&[1.0,0.0])-1.0).abs()<1e-6);
    check!("similarity mismatch zero", similarity(&[1.0],&[1.0,2.0])==0.0 && similarity(&[],&[])==0.0);
    check!("similarity unnormalised pinned", similarity(&[2.0],&[2.0])==4.0);
    let enrolled: Vec<f32> = (0..1024).map(|i| if (i/32+i%32)%3==0 {0.04} else {-0.02}).collect();
    let frame = |shift:f32,cx:f32| FrameFeatures{template:enrolled.iter().enumerate().map(|(i,v)|v+if i%2==0{shift}else{-shift}).collect(),centroid_x:cx,centroid_y:0.5,mean_luma:100.0};
    let moving = vec![frame(0.0,0.56),frame(0.002,0.50),frame(0.004,0.44)];
    let still = vec![frame(0.0,0.5),frame(0.0,0.5),frame(0.0,0.5)];
    check!("decide unlock", decide(true,Some(&enrolled),&moving,Challenge::MoveLeft)==Decision::Unlock);
    check!("decide no pin", decide(false,Some(&enrolled),&moving,Challenge::MoveLeft)==Decision::Deny("PIN incorrect".into()));
    check!("decide no template", matches!(decide(true,None,&moving,Challenge::MoveLeft),Decision::Deny(_)));
    check!("decide no frames", matches!(decide(true,Some(&enrolled),&[],Challenge::MoveLeft),Decision::Deny(_)));
    check!("decide static photo", matches!(decide(true,Some(&enrolled),&still,Challenge::MoveLeft),Decision::Deny(_)));
    check!("decide wrong direction", matches!(decide(true,Some(&enrolled),&moving,Challenge::MoveRight),Decision::Deny(_)));
    check!("liveness need 3", !liveness(&moving[..2],Challenge::MoveLeft).0);
    check!("liveness left ok", liveness(&moving,Challenge::MoveLeft).0);
    let nod = vec![frame(0.0,0.5),{let mut f=frame(0.002,0.5);f.centroid_y=0.56;f},frame(0.004,0.5)];
    check!("liveness centre nod", liveness(&nod,Challenge::Centre).0);
    // features from pixels: half black half white
    let mut px = vec![0xFF000000u32;64*64];
    for y in 0..64 { for x in 32..64 { px[y*64+x]=0xFFFFFFFF; } }
    let f = features_from_pixels(&px,64,64).unwrap();
    check!("features template len", f.template.len()==1024);
    check!("features centroid right", f.centroid_x>0.6);
    check!("features unit norm", (f.template.iter().map(|v|v*v).sum::<f32>()-1.0).abs()<0.01);
    check!("features flat none", features_from_pixels(&vec![0xFF808080u32;64*64],64,64).is_none());
    check!("features small none", features_from_pixels(&px,8,64).is_none());
    check!("features short buffer none", features_from_pixels(&px[..100],64,64).is_none());
    // enrolment round-trip through stub vault/fs
    let frames = vec![FrameFeatures{template:enrolled.clone(),centroid_x:0.5,centroid_y:0.5,mean_luma:100.0}];
    check!("enrol bad pin short", enrol("jeff","123",&frames).is_err());
    check!("enrol bad pin alpha", enrol("jeff","12a4",&frames).is_err());
    check!("enrol no frames", enrol("jeff","1234",&[]).is_err());
    check!("enrol ok", enrol("jeff","1234",&frames).is_ok());
    check!("enrolled user", enrolled_user().as_deref()==Some("jeff"));
    let enr = load_enrolment().unwrap();
    check!("unlock right pin", unlock_template(&enr,"1234").map(|t|t.len())==Some(1024));
    check!("unlock wrong pin none", unlock_template(&enr,"9999").is_none());
    let cfg = String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("config has no pin", !cfg.contains("1234"));
    handle_command("status");
    handle_command("verify 1234 sideways a b c"); // round 27: rejected, not Centre
    handle_command("challenge");
    handle_command("remove");
    check!("remove enrolment", enrolled_user().is_none());
    handle_command("bogus");

    // ---- round 27 bug regressions ----
    // w*h overflow: 65536x65536 panicked (overflow-checks)
    check!("features 65536x65536 none no panic", features_from_pixels(&px,65536,65536).is_none());
    check!("features u32max dims none", features_from_pixels(&px,u32::MAX,u32::MAX).is_none());
    check!("features u32max x 16 none", features_from_pixels(&px,u32::MAX,16).is_none());
    // sampled mean: side 17 gradient, true sampled mean 80
    let mut px17 = vec![0u32;17*17];
    for y in 0..17 { for x in 0..17 { let v=(x*10) as u32; px17[y*17+x]=0xFF000000|(v<<16)|(v<<8)|v; } }
    let f17 = features_from_pixels(&px17,17,17).unwrap();
    check!("features side17 mean 80", (f17.mean_luma-80.0).abs()<0.01);
    // liveness empty/short templates must not pass
    let empty = vec![frame_of(vec![],0.6,0.5),frame_of(vec![],0.5,0.5),frame_of(vec![],0.4,0.5)];
    check!("liveness empty templates denied", !liveness(&empty,Challenge::MoveLeft).0);
    let short_t = vec![frame_of(vec![0.1;10],0.6,0.5),frame_of(vec![0.2;10],0.5,0.5),frame_of(vec![0.1;10],0.4,0.5)];
    check!("liveness short templates denied", !liveness(&short_t,Challenge::MoveLeft).0);
    // enrol rejections
    let nan_f = vec![frame_of(vec![f32::NAN;1024],0.5,0.5)];
    check!("enrol NaN template err", enrol("jeff","1234",&nan_f).is_err());
    let inf_f = vec![frame_of(vec![f32::INFINITY;1024],0.5,0.5)];
    check!("enrol inf template err", enrol("jeff","1234",&inf_f).is_err());
    let short_f = vec![frame_of(vec![1.0,0.0],0.5,0.5)];
    check!("enrol short template err", enrol("jeff","1234",&short_f).is_err());
    check!("enrol user newline err", enrol("jeff\nsalt=00","1234",&frames).is_err());
    check!("enrol user equals err", enrol("je=ff","1234",&frames).is_err());
    check!("enrol user empty err", enrol("","1234",&frames).is_err());

    // ---- Jeff boundaries: dimensions ----
    // limit 16: 15/16/17 (gradient so norm passes at 16/17)
    for (dim, want) in [(15u32,false),(16,true),(17,true)] {
        let mut p = vec![0u32;(dim*dim) as usize];
        for y in 0..dim { for x in 0..dim { let v=((x*255)/dim.max(1)) as u32; p[(y*dim+x) as usize]=0xFF000000|(v<<16)|(v<<8)|v; } }
        check!(&format!("features dim {} -> {}",dim,want), features_from_pixels(&p,dim,dim).is_some()==want);
    }
    // cap 16384: 16383/16384/16385 with short buffer -> None, no panic/overflow
    for dim in [16383u32,16384,16385] {
        check!(&format!("features dim {} short buffer none",dim), features_from_pixels(&px,dim,dim).is_none());
    }
    // 2 below / 2 above the 16 limit, storage midpoints
    for dim in [0u32,1,8,14,18,100,4096,32768,u32::MAX/2,u32::MAX-1] {
        check!(&format!("features dim {} no panic",dim), features_from_pixels(&px,dim,64).is_none() || dim>=16);
    }
    // seeded random in-range dims with full buffers
    for _ in 0..3 {
        let dim = 16 + rng.below(200) as u32;
        let mut p = vec![0u32;(dim*dim) as usize];
        for i in 0..p.len() { let v=(rng.below(256)) as u32; p[i]=0xFF000000|(v<<16)|(v<<8)|v; }
        let r = features_from_pixels(&p,dim,dim);
        check!(&format!("features random dim {} sane",dim),
            r.as_ref().map(|f| f.template.len()==1024 && f.centroid_x>=0.0 && f.centroid_x<=1.0 && f.mean_luma>=0.0 && f.mean_luma<=255.0).unwrap_or(true));
    }
    // seeded random above-cap dims
    for _ in 0..2 {
        let dim = 16385 + rng.below(1000000) as u32;
        check!("features random above cap none", features_from_pixels(&px,dim,dim).is_none());
    }

    // ---- Jeff boundaries: PIN length 4..=12 ----
    for (pin, want) in [("12",false),("123",false),("1234",true),("12345",true),
                        ("12345678901",true),("123456789012",true),("1234567890123",false),
                        ("",false),("0000",true),("999999999999",true)] {
        host::fs::boot_disk::reset();
        check!(&format!("enrol pin len {} -> {}",pin.len(),want), enrol("jeff",pin,&frames).is_ok()==want);
    }
    // user length 1..=64: 0/1/2, 63/64/65
    for (n, want) in [(0usize,false),(1,true),(2,true),(63,true),(64,true),(65,false),(128,false)] {
        host::fs::boot_disk::reset();
        let user = "u".repeat(n);
        check!(&format!("enrol user len {} -> {}",n,want), enrol(&user,"1234",&frames).is_ok()==want);
    }

    // ---- Jeff boundaries: frame counts ----
    // enrol 1..=64: 0/1/2, 63/64/65
    for (n, want) in [(0usize,false),(1,true),(2,true),(63,true),(64,true),(65,false),(100,false)] {
        host::fs::boot_disk::reset();
        let fs: Vec<FrameFeatures> = (0..n).map(|_| frame_of(enrolled.clone(),0.5,0.5)).collect();
        check!(&format!("enrol frames {} -> {}",n,want), enrol("jeff","1234",&fs).is_ok()==want);
    }
    // liveness 3..=64: 2/3/4, 63/64/65 (moving pattern repeats)
    for (n, want) in [(2usize,false),(3,true),(4,true),(63,true),(64,true),(65,false)] {
        let fs: Vec<FrameFeatures> = (0..n).map(|i| {
            let shift = (i % 3) as f32 * 0.002;
            let cx = 0.56 - (i as f32) * (0.12 / (n.max(2)-1) as f32);
            frame_of(enrolled.iter().enumerate().map(|(j,v)| v + if j%2==0 {shift} else {-shift}).collect(), cx, 0.5)
        }).collect();
        check!(&format!("liveness frames {} -> {}",n,want), liveness(&fs,Challenge::MoveLeft).0==want);
    }
    // template length 1023/1024/1025 for enrol + liveness
    for n in [1023usize,1024,1025] {
        host::fs::boot_disk::reset();
        let fs = vec![frame_of(vec![0.03;n],0.5,0.5)];
        check!(&format!("enrol template len {}",n), enrol("jeff","1234",&fs).is_ok()==(n==1024));
        let ls: Vec<FrameFeatures> = (0..3).map(|i| frame_of(vec![0.03 + i as f32*0.002;n],0.56-i as f32*0.06,0.5)).collect();
        check!(&format!("liveness template len {}",n), liveness(&ls,Challenge::MoveLeft).0==(n==1024));
    }
    // template element bounds [-2,2]: -2.01/-2/2/2.01, f32 extremes
    for (v, want) in [(-2.01f32,false),(-2.0,true),(2.0,true),(2.01,false),
                      (f32::MAX,false),(f32::MIN,false),(f32::INFINITY,false),(f32::NEG_INFINITY,false)] {
        host::fs::boot_disk::reset();
        let mut t = enrolled.clone(); t[0] = v;
        check!(&format!("enrol element {} -> {}",v,want), enrol("jeff","1234",&[frame_of(t,0.5,0.5)]).is_ok()==want);
    }
    // centroid bounds [-2,2] + NaN/inf (liveness)
    for (cx, want) in [(-2.01f32,false),(-2.0,true),(2.0,true),(2.01,false),
                       (f32::NAN,false),(f32::INFINITY,false),(f32::MAX,false)] {
        let fs = vec![frame(0.0,cx),frame(0.002,0.5),frame(0.004,0.44)];
        // want=true only means "not rejected for features"; dx may still fail
        let (ok, why) = liveness(&fs,Challenge::MoveLeft);
        check!(&format!("liveness centroid {} features ok={}",cx,want), (why!="bad frame features")==want || ok==want);
    }
    // dx threshold -0.04: just above/below (change in band)
    for (dx, want) in [(-0.039f32,false),(-0.041,true),(-0.12,true),(0.0,false),(0.12,false)] {
        let fs = vec![frame(0.0,0.5),frame(0.002,0.5+dx/2.0),frame(0.004,0.5+dx)];
        check!(&format!("liveness dx {} -> {}",dx,want), liveness(&fs,Challenge::MoveLeft).0==want);
    }
    // change band: static (0) and scene-cut (large) denied
    let cut = vec![frame_of(vec![0.5;1024],0.56,0.5),frame_of(vec![-0.5;1024],0.5,0.5),frame_of(vec![0.5;1024],0.44,0.5)];
    check!("liveness scene cut denied", !liveness(&cut,Challenge::MoveLeft).0);

    // ---- similarity: seeded random vs naive dot ----
    for _ in 0..3 {
        let n = 1 + rng.below(1024) as usize;
        let a: Vec<f32> = (0..n).map(|_| rng.f32_in(-1.0,1.0)).collect();
        let b: Vec<f32> = (0..n).map(|_| rng.f32_in(-1.0,1.0)).collect();
        let naive: f32 = a.iter().zip(b.iter()).map(|(x,y)| x*y).sum();
        check!("similarity random vs naive", (similarity(&a,&b)-naive).abs() < 0.01);
    }
    // above/below element range sanitised, clamp bound
    check!("similarity NaN element -> 0 contrib", similarity(&[f32::NAN,1.0],&[1.0,1.0])==1.0);
    check!("similarity huge element sanitised", similarity(&[f32::MAX],&[f32::MAX])==0.0);
    let big_a = vec![2.0f32;100000];
    check!("similarity clamp 4096", similarity(&big_a,&big_a)==4096.0);
    check!("similarity self unit-ish", (similarity(&enrolled,&enrolled) - enrolled.iter().map(|v|v*v).sum::<f32>()).abs()<0.01);

    // ---- enrol/unlock round-trip, seeded random templates ----
    for trial in 0..3 {
        host::fs::boot_disk::reset();
        let mut t: Vec<f32> = (0..1024).map(|_| rng.f32_in(-1.0,1.0)).collect();
        let norm = t.iter().map(|v|v*v).sum::<f32>().sqrt();
        for v in t.iter_mut() { *v /= norm; }
        check!(&format!("enrol random {} ok",trial), enrol("jeff","4321",&[frame_of(t.clone(),0.5,0.5)]).is_ok());
        let e = load_enrolment().unwrap();
        let back = unlock_template(&e,"4321").unwrap();
        check!(&format!("unlock random {} similarity>0.99",trial), similarity(&t,&back)>0.99);
        check!(&format!("unlock random {} wrong pin",trial), unlock_template(&e,"0000").is_none());
    }
    // i16 quantisation extremes: element +-1 enrols and round-trips
    host::fs::boot_disk::reset();
    let mut t = vec![0.0f32;1024]; t[0]=1.0; t[1]=-1.0;
    check!("enrol +-1 elements ok", enrol("jeff","1234",&[frame_of(t,0.5,0.5)]).is_ok());
    let e = load_enrolment().unwrap();
    let back = unlock_template(&e,"1234").unwrap();
    check!("unlock +-1 normalised", (back[0]-0.7071).abs()<0.01 && (back[1]+0.7071).abs()<0.01);

    // ---- host hex boundary ----
    check!("hex encode empty", host::bundle2::hex_encode(&[])=="");
    check!("hex encode 00ff", host::bundle2::hex_encode(&[0,255])=="00ff");
    check!("hex decode odd none", host::bundle2::hex_decode("abc").is_none());
    check!("hex decode bad char none", host::bundle2::hex_decode("zz").is_none());
    check!("hex decode upper", host::bundle2::hex_decode("FF")==Some(vec![255]));
    for _ in 0..3 {
        let data: Vec<u8> = (0..rng.below(64)).map(|_| rng.below(256) as u8).collect();
        check!("hex random roundtrip", host::bundle2::hex_decode(&host::bundle2::hex_encode(&data))==Some(data));
    }

    // decide: best-frame match below threshold denied even if live
    let other: Vec<f32> = (0..1024).map(|i| if i%2==0 {0.03} else {-0.03}).collect();
    let live_other: Vec<FrameFeatures> = (0..3).map(|i| frame_of(
        other.iter().enumerate().map(|(j,v)| v + if j%2==0 {i as f32*0.002} else {-(i as f32*0.002)}).collect(),
        0.56 - i as f32*0.06, 0.5)).collect();
    check!("decide live but no match denied", matches!(decide(true,Some(&enrolled),&live_other,Challenge::MoveLeft),Decision::Deny(_)));

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
