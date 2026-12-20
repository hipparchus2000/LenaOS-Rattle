// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_facepin {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-facepin && timeout 60 /tmp/diff-bundle2-facepin
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_facepin;
use lib::bundle2_facepin::host;
use lib::bundle2_facepin::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all();
    check!("prompts", Challenge::MoveLeft.prompt()=="move your head left" && Challenge::Centre.prompt().contains("nod"));
    check!("similarity dot", (similarity(&[1.0,0.0],&[1.0,0.0])-1.0).abs()<1e-6);
    check!("similarity mismatch zero", similarity(&[1.0],&[1.0,2.0])==0.0 && similarity(&[],&[])==0.0);
    check!("similarity unnormalised finding", similarity(&[2.0],&[2.0])==4.0);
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
    handle_command("verify 1234 sideways a b c");
    handle_command("challenge");
    handle_command("remove");
    check!("remove enrolment", enrolled_user().is_none());
    handle_command("bogus");

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
