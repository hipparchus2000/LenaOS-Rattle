// Differential vectors for src/lib.rt. Round 32 prep
// (UNVERIFIED as Rattle until the proved build runs
// on the VM). Expected results are hand-built glyf
// and CFF/Type2 fonts (builders below) with geometry
// worked by hand, plus pinned limits. Round 32 bug
// fixes pinned as regressions in checks 1/4/7/8/9/20:
// sfnt magic + required tables + offsets + units +
// num_glyphs/num_h + loca format validated (before:
// JUNK magic parsed, missing maxp/hhea read header
// bytes, units 0 gave inf advance), cmap gid at/past
// num_glyphs uncovered and cmap-12 gid addition
// saturating, composite scale (uniform/x-y/2x2)
// applied and point matching honoured, px finite
// 0..=8192 (before: NaN px 1x1 at (i32::MAX,
// i32::MAX) with an overflowing width subtraction
// under overflow-checks, negative px mirrored),
// point/contour/component/edge caps, CFF DICT offset
// validation. Limits kept pinned: duplicate tables
// last-wins, cmap 12 preferred + last subtable wins,
// .notdef unreachable, depth caps at 4 composite
// levels, raster over 512 empties but keeps left/top,
// CFF ignored when glyf+loca present, Type2 unknown
// ops clear the stack and seac ends the glyph,
// FDSelect unknown format is FD 0 and FD indices
// clamp, b64_decode ignores padding/invalid bytes,
// and (host boundary) empty font_data + erroring
// unzlib stub + None boot disk mean embedded_*/
// load_font_pack_from_disk find nothing until a pack
// is installed. Check 20 is the Jeff method:
// limit-1/limit/limit+1, seeded-random in-range and
// above/below, storage-type extremes, halfway points.
// Strip (ensures/requires/unconfined/Drop/targets
// out, host spin Mutex lock().unwrap_or_else):
//   python3 - src/lib.rt tests/lib.rs <<'PY'
//   import re,sys
//   out=['pub mod ttf {']
//   for l in open(sys.argv[1]).read().splitlines():
//       if re.match(r'\s*(ensures|requires) \{',l): continue
//       if re.match(r'\s*#\[(total|unconfined)\]',l): continue
//       if l.startswith('//!') or l.startswith('#![targets'): continue
//       l=l.replace(', Drop)',')').replace('#[derive(Drop)]','')
//       l=l.replace('self.0.lock()',
//           'self.0.lock().unwrap_or_else(|e| e.into_inner())')
//       out.append(l)
//   out.append('}')
//   open(sys.argv[2],'w').write('\n'.join(out)+'\n')
//   PY
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-ttf && timeout 60 /tmp/diff-ttf
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::ttf;
use lib::ttf::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check {
    ($name:expr, $cond:expr) => {
        if $cond { unsafe { PASS += 1 } } else {
            unsafe { FAIL += 1 }
            println!("FAIL {}", $name);
        }
    };
}

// Hand-built font builders.
fn p16(v:&mut Vec<u8>,x:u16){v.extend(x.to_be_bytes());}
fn p32(v:&mut Vec<u8>,x:u32){v.extend(x.to_be_bytes());}
fn s16(v:&mut Vec<u8>,x:i16){v.extend(x.to_be_bytes());}
fn table_font(tables:Vec<(&[u8;4],Vec<u8>)>)->Vec<u8>{
    let n=tables.len(); let mut out=Vec::new(); p32(&mut out,0x00010000); p16(&mut out,n as u16);
    out.extend([0u8;6]); let mut off=12+n*16;
    for (tag,data) in &tables { out.extend(*tag); p32(&mut out,0); p32(&mut out,off as u32); p32(&mut out,data.len() as u32); off+=data.len(); }
    for (_,data) in &tables { out.extend(data); } out
}
fn head(units:u16,loca_fmt:i16)->Vec<u8>{let mut v=vec![0u8;54]; v[18..20].copy_from_slice(&units.to_be_bytes()); v[50..52].copy_from_slice(&loca_fmt.to_be_bytes()); v}
fn hhea(num_h:u16)->Vec<u8>{let mut v=vec![0u8;36]; v[34..36].copy_from_slice(&num_h.to_be_bytes()); v}
fn maxp(n:u16)->Vec<u8>{let mut v=vec![0u8;6]; v[4..6].copy_from_slice(&n.to_be_bytes()); v}
fn hmtx(advs:&[u16])->Vec<u8>{let mut v=Vec::new(); for a in advs{p16(&mut v,*a); s16(&mut v,0);} v}
fn cmap_wrap(subs:Vec<Vec<u8>>)->Vec<u8>{
    let mut v=Vec::new(); p16(&mut v,0); p16(&mut v,subs.len() as u16);
    let mut off=4+subs.len()*8;
    for s in &subs{p16(&mut v,3);p16(&mut v,1);p32(&mut v,off as u32);off+=s.len();}
    for s in &subs{v.extend(s);} v
}
fn cmap4(segs:&[(u16,u16,i16,Option<Vec<u16>> )])->Vec<u8>{
    let n=segs.len(); let mut v=Vec::new(); p16(&mut v,4); p16(&mut v,0); p16(&mut v,0);
    p16(&mut v,(n*2) as u16); v.extend([0u8;6]);
    for s in segs{p16(&mut v,s.1);} p16(&mut v,0);
    for s in segs{p16(&mut v,s.0);}
    for s in segs{s16(&mut v,s.2);}
    let range_pos=v.len(); let glyph_pos=range_pos+n*2; let mut gpos=glyph_pos;
    for (i,s) in segs.iter().enumerate(){
        match &s.3{None=>p16(&mut v,0),Some(g)=>{p16(&mut v,(gpos-(range_pos+i*2)) as u16); gpos+=g.len()*2;}}
    }
    for s in segs{if let Some(g)=&s.3{for x in g{p16(&mut v,*x);}}}
    v
}
fn cmap12(groups:&[(u32,u32,u32)])->Vec<u8>{
    let mut v=Vec::new(); p16(&mut v,12); p16(&mut v,0); p32(&mut v,0); p32(&mut v,0); p32(&mut v,groups.len() as u32);
    for g in groups{p32(&mut v,g.0);p32(&mut v,g.1);p32(&mut v,g.2);} v
}
fn simple(contours:Vec<Vec<(i32,i32,bool)>>)->Vec<u8>{
    let mut v=Vec::new(); s16(&mut v,contours.len() as i16); v.extend([0u8;8]);
    let mut end=0usize; for c in &contours{end+=c.len(); p16(&mut v,(end-1) as u16);}
    p16(&mut v,0);
    let mut pts:Vec<(i32,i32,bool)>=Vec::new(); for c in &contours{pts.extend(c);}
    for p in &pts{v.push(if p.2{1}else{0});}
    let mut x=0; for p in &pts{s16(&mut v,(p.0-x) as i16); x=p.0;}
    let mut y=0; for p in &pts{s16(&mut v,(p.1-y) as i16); y=p.1;}
    v
}
fn rect(x0:i32,y0:i32,x1:i32,y1:i32)->Vec<u8>{simple(vec![vec![(x0,y0,true),(x1,y0,true),(x1,y1,true),(x0,y1,true)]])}
// components: (gid, flags_without_more, arg_bytes, scale_bytes)
fn composite(comps:&[(u16,u16,Vec<u8>,Vec<u8>)])->Vec<u8>{
    let mut v=Vec::new(); s16(&mut v,-1); v.extend([0u8;8]);
    for (i,c) in comps.iter().enumerate(){
        let mut f=c.1; if i+1<comps.len(){f|=0x0020;}
        p16(&mut v,f); p16(&mut v,c.0); v.extend(&c.2); v.extend(&c.3);
    } v
}
fn comp_xy(gid:u16,dx:i16,dy:i16)->(u16,u16,Vec<u8>,Vec<u8>){
    let mut a=Vec::new(); s16(&mut a,dx); s16(&mut a,dy); (gid,0x0001|0x0002,a,vec![])
}
fn glyf_font(glyphs:Vec<Vec<u8>>,advs:&[u16],cmap:Vec<u8>,units:u16,loca_fmt:i16)->Vec<u8>{
    glyf_font_ex(glyphs,advs,cmap,units,loca_fmt,None,None)
}
fn glyf_font_ex(glyphs:Vec<Vec<u8>>,advs:&[u16],cmap:Vec<u8>,units:u16,loca_fmt:i16,num_h:Option<u16>,num_glyphs:Option<u16>)->Vec<u8>{
    let mut glyf=Vec::new(); let mut offs=Vec::new();
    for g in &glyphs{offs.push(glyf.len()); glyf.extend(g); if glyf.len()%2==1{glyf.push(0);}}
    offs.push(glyf.len());
    // Pad loca to num_glyphs+1 entries (round 32 parse
    // validates loca size against num_glyphs).
    let ng=num_glyphs.unwrap_or(glyphs.len() as u16) as usize;
    while offs.len()<ng+1{offs.push(glyf.len());}
    let mut loca=Vec::new();
    for o in &offs{if loca_fmt==0{p16(&mut loca,(o/2) as u16);}else{p32(&mut loca,*o as u32);}}
    table_font(vec![(b"head",head(units,loca_fmt)),(b"hhea",hhea(num_h.unwrap_or(advs.len() as u16))),
        (b"maxp",maxp(num_glyphs.unwrap_or(glyphs.len() as u16))),(b"cmap",cmap),
        (b"glyf",glyf),(b"loca",loca),(b"hmtx",hmtx(advs))])
}
fn std_glyf()->Vec<u8>{
    // gid0 notdef rect, gid1 'A' rect 0,0-500,700,
    // gid2 'B' triangle, gid3 space (empty)
    glyf_font(vec![rect(0,0,400,600),rect(0,0,500,700),
        simple(vec![vec![(0,0,true),(500,0,true),(0,700,true)]]),vec![]],
        &[600,600,550,300],cmap_wrap(vec![cmap4(&[(0x20,0x20,-29,None),(0x41,0x42,-64,None),(0xFFFF,0xFFFF,1,None)])]),1000,0)
}
// CFF
fn cff_index(items:&[Vec<u8>])->Vec<u8>{
    if items.is_empty(){return vec![0,0];}
    let mut v=Vec::new(); p16(&mut v,items.len() as u16); v.push(2);
    let mut off=1usize; p16(&mut v,off as u16);
    for it in items{off+=it.len(); p16(&mut v,off as u16);}
    for it in items{v.extend(it);} v
}
fn dict_op(v:&mut Vec<u8>,operands:&[i32],op:&[u8]){for x in operands{v.push(29); v.extend(x.to_be_bytes());} v.extend(op);}
fn cs_nums(v:&mut Vec<u8>,nums:&[i32]){for x in nums{v.push(28); s16(v,*x as i16);}}
fn cs_rect(x:i32,y:i32,w:i32,h:i32)->Vec<u8>{let mut v=Vec::new(); cs_nums(&mut v,&[x,y]); v.push(21); cs_nums(&mut v,&[w,0,0,h,-w,0]); v.push(5); v.push(14); v}
// privates: Vec<local_subrs>; fdselect None=plain (1 private), Some(bytes)=CID
fn cff_table(charstrings:Vec<Vec<u8>>,gsubr:Vec<Vec<u8>>,privates:Vec<Vec<Vec<u8>>>,fdselect:Option<Vec<u8>>)->Vec<u8>{
    cff_table_major(1,charstrings,gsubr,privates,fdselect)
}
fn cff_table_major(major:u8,charstrings:Vec<Vec<u8>>,gsubr:Vec<Vec<u8>>,privates:Vec<Vec<Vec<u8>>>,fdselect:Option<Vec<u8>>)->Vec<u8>{
    let cid=fdselect.is_some();
    // private dicts
    let priv_dicts:Vec<Vec<u8>>=privates.iter().map(|subs|{
        if subs.is_empty(){vec![]}else{let mut d=Vec::new(); dict_op(&mut d,&[6],&[19]); d}
    }).collect();
    let priv_blobs:Vec<Vec<u8>>=privates.iter().zip(&priv_dicts).map(|(subs,d)|{
        let mut b=d.clone(); if !subs.is_empty(){b.extend(cff_index(subs));} b
    }).collect();
    // sizes
    let top_len=if cid{(5+1)+(5+2)+(5+2)}else{(5+1)+(10+1)};
    let top_index_len=cff_index(&[vec![0u8;top_len]]).len();
    let gsubr_len=cff_index(&gsubr).len();
    let cs_len=cff_index(&charstrings).len();
    let fdarray_len=if cid{cff_index(&privates.iter().map(|_|vec![0u8;11]).collect::<Vec<_>>()).len()}else{0};
    let mut pos=4+2+top_index_len+2+gsubr_len;
    let cs_off=pos; pos+=cs_len;
    let mut priv_offs=Vec::new();
    for b in &priv_blobs{priv_offs.push(pos); pos+=b.len();}
    let fdarray_off=pos; pos+=fdarray_len;
    let fdselect_off=pos; // pos+=fds_len;
    let mut top=Vec::new();
    dict_op(&mut top,&[cs_off as i32],&[17]);
    if cid{dict_op(&mut top,&[fdarray_off as i32],&[12,36]); dict_op(&mut top,&[fdselect_off as i32],&[12,37]);}
    else{dict_op(&mut top,&[priv_dicts[0].len() as i32,priv_offs[0] as i32],&[18]);}
    assert_eq!(top.len(),top_len);
    let mut out=vec![major,0,4,4];
    out.extend(cff_index(&[]));
    out.extend(cff_index(&[top]));
    out.extend(cff_index(&[]));
    out.extend(cff_index(&gsubr));
    assert_eq!(out.len(),cs_off);
    out.extend(cff_index(&charstrings));
    for b in &priv_blobs{out.extend(b);}
    if cid{
        let fds:Vec<Vec<u8>>=privates.iter().enumerate().map(|(i,_)|{
            let mut d=Vec::new(); dict_op(&mut d,&[priv_dicts[i].len() as i32,priv_offs[i] as i32],&[18]); d
        }).collect();
        out.extend(cff_index(&fds));
        out.extend(fdselect.unwrap());
    }
    out
}
fn cff_font(cff:Vec<u8>,advs:&[u16],cmap:Vec<u8>,num_glyphs:u16)->Vec<u8>{
    table_font(vec![(b"head",head(1000,0)),(b"hhea",hhea(advs.len() as u16)),(b"maxp",maxp(num_glyphs)),
        (b"cmap",cmap),(b"hmtx",hmtx(advs)),(b"CFF ",cff)])
}
fn std_cff()->Vec<u8>{
    cff_font(cff_table(vec![cs_rect(0,0,400,600),cs_rect(0,0,500,700),vec![14]],vec![],vec![vec![]],None),
        &[600,600,300],cmap_wrap(vec![cmap4(&[(0x20,0x20,-30,None),(0x41,0x41,-64,None),(0xFFFF,0xFFFF,1,None)])]),3)
}

fn cmap_a() -> Vec<u8> {
    cmap_wrap(vec![cmap4(&[(0x41, 0x41, -64, None),
        (0xFFFF, 0xFFFF, 1, None)])])
}
fn cff1(cs: Vec<u8>) -> Vec<u8> {
    cff_font(cff_table(vec![vec![14], cs], vec![], vec![vec![]], None),
        &[600, 600], cmap_a(), 2)
}
fn summ(b: &Option<GlyphBitmap>) -> (u32, u32, i32, i32, u32, usize) {
    match b {
        None => (0, 0, 0, 0, 0, 0),
        Some(g) => (g.w, g.h, g.left, g.top,
            g.alpha.iter().map(|x| *x as u32).sum(), g.alpha.len()),
    }
}
fn rect_sum() -> (u32, u32, i32, i32, u32, usize) { (5, 7, 0, -7, 8925, 35) }

fn main() {
    // 1. Parse rejects, and what parse does not check.
    let f = std_glyf();
    let mut junk_magic = f.clone();
    junk_magic[0..4].copy_from_slice(b"JUNK");
    let no_maxp_hhea = table_font(vec![
        (b"head", head(1000, 0)),
        (b"cmap", cmap_a()),
        (b"glyf", rect(0, 0, 500, 700)),
        (b"loca", { let mut v = Vec::new();
            p16(&mut v, 0); p16(&mut v, 0); p16(&mut v, 20); v }),
        (b"hmtx", hmtx(&[600, 700]))]);
    check!("parse rejects / magic+maxp+hhea required (r32)",
        Face::parse(&[]).is_none() && Face::parse(&[0u8; 11]).is_none()
        && glyph_count(&[]) == 0 && !is_cff(&[])
        && glyph_count(&f) == 4 && !is_cff(&f)
        // Round 32: sfnt magic is validated.
        && glyph_count(&junk_magic) == 0
        && Face::parse(&junk_magic).is_none()
        // Round 32: missing maxp/hhea rejected (before:
        // num_glyphs/num_h were read from header/record
        // bytes and the face parsed).
        && glyph_count(&no_maxp_hhea) == 0
        && Face::parse(&no_maxp_hhea).is_none());

    // 2. cmap format 4: delta, range-offset, boundaries.
    let fc = Face::parse(&f).unwrap();
    let range_font = glyf_font_ex(vec![vec![]], &[600],
        cmap_wrap(vec![cmap4(&[(0x41, 0x43, 10, Some(vec![1, 0, 5])),
            (0xFFFF, 0xFFFF, 1, None)])]), 1000, 0, Some(1), Some(100));
    let fr = Face::parse(&range_font).unwrap();
    check!("cmap4 delta/range/boundaries",
        fc.glyph_id(0x41) == 1 && fc.glyph_id(0x42) == 2
        && fc.glyph_id(0x20) == 3 && fc.glyph_id(0x43) == 0
        && fc.glyph_id(0) == 0 && fc.glyph_id(0x1F600) == 0
        && fc.has_glyph(0x41) && !fc.has_glyph(0x43)
        // Range-offset glyphs still get the delta added;
        // a 0 glyph-array entry stays 0 (no delta).
        && fr.glyph_id(0x41) == 11 && fr.glyph_id(0x42) == 0
        && fr.glyph_id(0x43) == 15);

    // 3. cmap format 12 preferred; last subtable wins.
    let pref = glyf_font_ex(vec![vec![]], &[600],
        cmap_wrap(vec![cmap12(&[(0x41, 0x41, 7), (0x1F600, 0x1F600, 9)]),
            cmap4(&[(0x41, 0x41, 0, None), (0xFFFF, 0xFFFF, 1, None)])]),
        1000, 0, Some(1), Some(100));
    let last = glyf_font_ex(vec![vec![]], &[600],
        cmap_wrap(vec![cmap12(&[(0x41, 0x41, 7)]),
            cmap12(&[(0x41, 0x41, 8)])]), 1000, 0, Some(1), Some(100));
    let fp = Face::parse(&pref).unwrap();
    check!("cmap12 preferred, last wins",
        fp.glyph_id(0x41) == 7 && fp.glyph_id(0x1F600) == 9
        && Face::parse(&last).unwrap().glyph_id(0x41) == 8);

    // 4. Advance: hmtx clamp, gid past num_glyphs,
    //    units 0 rejected, px validated (round 32).
    let gid99 = glyf_font_ex(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 700], cmap_wrap(vec![cmap12(&[(0x41, 0x41, 99)])]),
        1000, 0, Some(1), Some(2));
    let f99 = Face::parse(&gid99).unwrap();
    let units0 = glyf_font(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 600], cmap_a(), 0, 0);
    check!("advance clamp / gid99 / units0 / px validated (r32)",
        fc.advance_px(0x41, 10.0) == Some(6.0)
        && fc.advance_px(0x20, 10.0) == Some(3.0)
        && fc.advance_px(0x43, 10.0).is_none()
        // Round 32: gid 99 of 2 glyphs is uncovered
        // (before: has_glyph true, clamped advance).
        && f99.glyph_id(0x41) == 0 && !f99.has_glyph(0x41)
        && f99.advance_px(0x41, 10.0).is_none()
        && f99.rasterise(0x41, 10.0).is_none()
        // Round 32: unitsPerEm 0 rejected at parse
        // (before: infinite advance).
        && Face::parse(&units0).is_none()
        // Round 32: px must be finite in 0..=8192.
        && fc.advance_px(0x41, -10.0).is_none()
        && fc.advance_px(0x41, f32::NAN).is_none()
        && fc.advance_px(0x41, f32::INFINITY).is_none()
        && fc.advance_px(0x41, 8192.0).is_some()
        && fc.advance_px(0x41, 8193.0).is_none());

    // 5. Glyf rectangle / triangle / space / .notdef.
    let a = fc.rasterise(0x41, 10.0).unwrap();
    let a2 = fc.rasterise(0x41, 10.0).unwrap();
    check!("glyf rect/triangle/space/notdef",
        summ(&Some(a.clone())) == rect_sum()
        && a.alpha.iter().all(|&x| x == 255)
        && a.advance == 6.0 && a.alpha == a2.alpha
        && summ(&fc.rasterise(0x42, 10.0)) == (5, 7, 0, -7, 4457, 35)
        // Space: Some, empty, advance kept. Missing cp and
        // cp mapping to gid 0 (.notdef) are None.
        && summ(&fc.rasterise(0x20, 10.0)) == (0, 0, 0, 0, 0, 0)
        && fc.rasterise(0x20, 10.0).unwrap().advance == 3.0
        && fc.rasterise(0x43, 10.0).is_none()
        && fc.rasterise(0, 10.0).is_none());

    // 6. Curves, winding, repeat flags.
    let hole_same = simple(vec![
        vec![(0, 0, true), (500, 0, true), (500, 700, true), (0, 700, true)],
        vec![(100, 100, true), (400, 100, true), (400, 600, true), (100, 600, true)]]);
    let hole_opp = simple(vec![
        vec![(0, 0, true), (500, 0, true), (500, 700, true), (0, 700, true)],
        vec![(100, 100, true), (100, 600, true), (400, 600, true), (400, 100, true)]]);
    let offcurve = simple(vec![vec![(0, 0, true), (250, 700, false),
        (500, 0, true), (250, 0, false)]]);
    let alloff = simple(vec![vec![(0, 350, false), (250, 700, false),
        (500, 350, false), (250, 0, false)]]);
    let mut repeat = Vec::new();
    s16(&mut repeat, 1); repeat.extend([0u8; 8]);
    p16(&mut repeat, 3); p16(&mut repeat, 0);
    repeat.push(0x09); repeat.push(3);
    for dx in [0, 500, 0, -500] { s16(&mut repeat, dx); }
    for dy in [0, 0, 700, 0] { s16(&mut repeat, dy); }
    let curves = glyf_font(vec![vec![], hole_same, hole_opp, offcurve,
        alloff, repeat], &[600; 6],
        cmap_wrap(vec![cmap4(&[(0x41, 0x45, -64, None),
            (0xFFFF, 0xFFFF, 1, None)])]), 1000, 1);
    let fv = Face::parse(&curves).unwrap();
    check!("glyf curves/winding/repeat flags",
        // Same-direction inner contour fills (nonzero
        // winding); opposite direction cuts the hole.
        summ(&fv.rasterise(0x41, 10.0)) == rect_sum()
        && summ(&fv.rasterise(0x42, 10.0)) == (5, 7, 0, -7, 5100, 35)
        && summ(&fv.rasterise(0x43, 10.0)) == (5, 4, 0, -4, 2789, 20)
        // All-off-curve contour renders via implied points.
        && summ(&fv.rasterise(0x44, 10.0)) == (5, 7, 0, -7, 3323, 35)
        && summ(&fv.rasterise(0x45, 10.0)) == rect_sum());

    // 7. Composite glyphs: scale skipped, point-match,
    //    byte args, depth cap, self-reference.
    let comp = |gid: u16, flags: u16, args: Vec<u8>, scale: Vec<u8>|
        composite(&[(gid, flags, args, scale)]);
    let xy = |dx: i16, dy: i16| { let mut a = Vec::new();
        s16(&mut a, dx); s16(&mut a, dy); a };
    let comps = glyf_font(vec![vec![], rect(0, 0, 500, 700),
        comp(1, 0x0001 | 0x0002 | 0x0008, xy(100, 0), vec![0x20, 0x00]),
        comp(1, 0x0001, xy(3, 4), vec![]),
        comp(1, 0x0002, vec![100, 50], vec![]),
        comp(5, 0x0001 | 0x0002, xy(0, 0), vec![]),
        // E: rect + rect point-matched parent pt2
        // (500,700) to component pt0 (0,0).
        composite(&[(1, 0x0001 | 0x0002, xy(0, 0), vec![]),
            (1, 0x0001, xy(2, 0), vec![])])],
        &[600; 7],
        cmap_wrap(vec![cmap4(&[(0x41, 0x45, -63, None),
            (0xFFFF, 0xFFFF, 1, None)])]), 1000, 0);
    let fo = Face::parse(&comps).unwrap();
    let chain = |n: u16| {
        let mut glyphs = vec![vec![], rect(0, 0, 500, 700)];
        for i in 0..n {
            glyphs.push(comp(3 + i, 0x0001 | 0x0002, xy(0, 0), vec![]));
        }
        glyphs.push(rect(0, 0, 500, 700));
        let advs = vec![600u16; glyphs.len()];
        glyf_font(glyphs, &advs,
            cmap_wrap(vec![cmap4(&[(0x41, 0x41, -63, None),
                (0xFFFF, 0xFFFF, 1, None)])]), 1000, 0)
    };
    check!("composite scale/point/byte/depth/self (r32)",
        // Round 32: uniform scale 0.5 applied (before:
        // skipped, full-size). Rect 100..350 x 0..350
        // units at 10px: left 1, top -4, 3x4.
        summ(&fo.rasterise(0x41, 10.0)) == (3, 4, 1, -4, 2228, 12)
        // Point-match with no accumulated parent
        // points: zero offset (invalid glyph).
        && summ(&fo.rasterise(0x42, 10.0)) == rect_sum()
        // Round 32: point matching honoured: second
        // rect at (500,700)..(1000,1400).
        && summ(&fo.rasterise(0x45, 10.0)) == (10, 14, 0, -14, 17850, 140)
        // Byte args are signed offsets.
        && summ(&fo.rasterise(0x43, 10.0)) == (5, 8, 1, -8, 8920, 40)
        // Self-composite terminates empty (depth cap).
        && summ(&fo.rasterise(0x44, 10.0)) == (0, 0, 0, 0, 0, 0)
        // 4 composite levels reach the rect; 5 do not.
        && summ(&Face::parse(&chain(4)).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        && summ(&Face::parse(&chain(5)).unwrap().rasterise(0x41, 10.0))
            == (0, 0, 0, 0, 0, 0));

    // 8. Raster caps and px edges.
    let square = glyf_font(vec![vec![], rect(0, 0, 500, 500)],
        &[600, 600], cmap_a(), 1000, 0);
    let fs = Face::parse(&square).unwrap();
    let at_cap = fs.rasterise(0x41, 1024.0).unwrap();
    let over_cap = fs.rasterise(0x41, 1026.0).unwrap();
    let nan_b = fc.rasterise(0x41, f32::NAN);
    check!("raster caps / px 0, negative, NaN, small",
        (at_cap.w, at_cap.h, at_cap.left, at_cap.top) == (512, 512, 0, -512)
        && at_cap.alpha.iter().map(|x| *x as u32).sum::<u32>() == 66846720
        // Over the 512 cap: empty bitmap, left/top still set.
        && (over_cap.w, over_cap.h, over_cap.left, over_cap.top)
            == (0, 0, 0, -513)
        && summ(&fc.rasterise(0x41, 0.0)) == (0, 0, 0, 0, 0, 0)
        // Round 32: negative/NaN/inf px rejected
        // (before: negative mirrored; NaN gave a 1x1
        // bitmap at (i32::MAX, i32::MAX) and the width
        // subtraction overflowed with checks on).
        && fc.rasterise(0x41, -10.0).is_none()
        && nan_b.is_none()
        && fc.rasterise(0x41, f32::INFINITY).is_none()
        && fc.rasterise(0x41, 8193.0).is_none()
        && summ(&fs.rasterise(0x41, 1.0)) == (1, 1, 0, -1, 63, 1)
        && summ(&fs.rasterise(0x41, 9.0)) == (5, 5, 0, -5, 5159, 25));

    // 9. loca formats and reversed loca.
    let long_loca = glyf_font(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 600], cmap_a(), 1000, 1);
    let mut fmt7 = long_loca.clone();
    // head is the first table: header 12 + 7 records*16,
    // loca_fmt at head+50.
    fmt7[124 + 50..124 + 52].copy_from_slice(&7i16.to_be_bytes());
    let reversed = table_font(vec![
        (b"head", head(1000, 0)), (b"hhea", hhea(2)), (b"maxp", maxp(2)),
        (b"cmap", cmap_a()), (b"glyf", rect(0, 0, 500, 700)),
        (b"loca", { let mut v = Vec::new();
            p16(&mut v, 0); p16(&mut v, 20); p16(&mut v, 0); v }),
        (b"hmtx", hmtx(&[600, 600]))]);
    check!("loca short/long/fmt7/reversed",
        summ(&Face::parse(&long_loca).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        // Round 32: loca format other than 0/1 rejected
        // (before: any nonzero treated as long).
        && Face::parse(&fmt7).is_none()
        && summ(&Face::parse(&reversed).unwrap().rasterise(0x41, 10.0))
            == (0, 0, 0, 0, 0, 0));

    // 10. CFF plain, precedence over/under glyf, rejects.
    let cf = std_cff();
    let fcf = Face::parse(&cf).unwrap();
    let both = {
        let glyf = rect(0, 0, 200, 700);
        let mut loca = Vec::new();
        for o in [0, 0, glyf.len()] { p16(&mut loca, (o / 2) as u16); }
        table_font(vec![(b"head", head(1000, 0)), (b"hhea", hhea(2)),
            (b"maxp", maxp(2)), (b"cmap", cmap_a()),
            (b"hmtx", hmtx(&[600, 600])), (b"glyf", glyf), (b"loca", loca),
            (b"CFF ", cff_table(vec![vec![14], cs_rect(0, 0, 500, 700)],
                vec![], vec![vec![]], None))])
    };
    let glyf_no_loca = table_font(vec![
        (b"head", head(1000, 0)), (b"hhea", hhea(2)), (b"maxp", maxp(2)),
        (b"cmap", cmap_a()), (b"hmtx", hmtx(&[600, 600])),
        (b"glyf", rect(0, 0, 200, 700)),
        (b"CFF ", cff_table(vec![vec![14], cs_rect(0, 0, 500, 700)],
            vec![], vec![vec![]], None))]);
    let cff2 = cff_font(cff_table_major(2,
        vec![vec![14], cs_rect(0, 0, 500, 700)], vec![], vec![vec![]], None),
        &[600, 600], cmap_a(), 2);
    let cff_empty = cff_font(cff_table(vec![], vec![], vec![vec![]], None),
        &[600], cmap_a(), 1);
    check!("cff plain/precedence/rejects",
        is_cff(&cf) && glyph_count(&cf) == 3
        && summ(&fcf.rasterise(0x41, 10.0)) == rect_sum()
        && summ(&fcf.rasterise(0x20, 10.0)) == (0, 0, 0, 0, 0, 0)
        // glyf+loca present: CFF table ignored entirely.
        && !is_cff(&both)
        && summ(&Face::parse(&both).unwrap().rasterise(0x41, 10.0))
            == (2, 7, 0, -7, 3570, 14)
        // glyf without loca: falls through to CFF.
        && is_cff(&glyf_no_loca)
        && summ(&Face::parse(&glyf_no_loca).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        && Face::parse(&cff2).is_none() && glyph_count(&cff2) == 0
        && Face::parse(&cff_empty).is_none());

    // 11. Type2 width, hints, unknown op, seac/endchar.
    let mut width_cs = Vec::new();
    cs_nums(&mut width_cs, &[999, 0, 0]); width_cs.push(21);
    cs_nums(&mut width_cs, &[500, 0, 0, 700, -500, 0]);
    width_cs.push(5); width_cs.push(14);
    let mut width_hstem = Vec::new();
    cs_nums(&mut width_hstem, &[999, 0, 10]); width_hstem.push(1);
    cs_nums(&mut width_hstem, &[0, 0]); width_hstem.push(21);
    cs_nums(&mut width_hstem, &[500, 0, 0, 700, -500, 0]);
    width_hstem.push(5); width_hstem.push(14);
    let mut hintmask = Vec::new();
    cs_nums(&mut hintmask, &[0, 10, 100, 10]); hintmask.push(18);
    hintmask.push(19); hintmask.push(0xC0);
    cs_nums(&mut hintmask, &[0, 0]); hintmask.push(21);
    cs_nums(&mut hintmask, &[500, 0, 0, 700, -500, 0]);
    hintmask.push(5); hintmask.push(14);
    let mut unknown = Vec::new();
    cs_nums(&mut unknown, &[400, 400]); unknown.push(2);
    unknown.push(21);
    cs_nums(&mut unknown, &[500, 0, 0, 700, -500, 0]);
    unknown.push(5); unknown.push(14);
    let mut seac = cs_rect(0, 0, 500, 700);
    seac.pop();
    cs_nums(&mut seac, &[0, 0, 65, 66]); seac.push(14);
    cs_nums(&mut seac, &[0, 0]); seac.push(21);
    cs_nums(&mut seac, &[900, 900]); seac.push(5);
    check!("type2 width/hintmask/unknown/seac",
        summ(&Face::parse(&cff1(width_cs)).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        && summ(&Face::parse(&cff1(width_hstem)).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        && summ(&Face::parse(&cff1(hintmask)).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        // Unknown operator clears the stack, so the
        // following rmoveto moves to (0,0).
        && summ(&Face::parse(&cff1(unknown)).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        // seac-form endchar ends the glyph; later ops ignored.
        && summ(&Face::parse(&cff1(seac)).unwrap().rasterise(0x41, 10.0))
            == rect_sum());

    // 12. Type2 lines, curves and flex family.
    let t2 = |args: &[i32], op: u8| {
        let mut cs = Vec::new();
        cs_nums(&mut cs, &[0, 0]); cs.push(21);
        cs_nums(&mut cs, args); cs.push(op); cs.push(14);
        summ(&Face::parse(&cff1(cs)).unwrap().rasterise(0x41, 10.0))
    };
    let t2flex = |args: &[i32], op: u8| {
        let mut cs = Vec::new();
        cs_nums(&mut cs, &[0, 0]); cs.push(21);
        cs_nums(&mut cs, args); cs.push(12); cs.push(op); cs.push(14);
        summ(&Face::parse(&cff1(cs)).unwrap().rasterise(0x41, 10.0))
    };
    check!("type2 lines/curves/flex",
        t2(&[500, 700, -500, -700], 6) == rect_sum()
        && t2(&[0, 700, 500, -700, 0, 0], 8) == (5, 4, 0, -4, 2655, 20)
        && t2(&[700, 100, 100, -700], 26) == (1, 6, 0, -6, 1066, 6)
        && t2(&[500, 100, -100, -500], 27) == (5, 1, 0, 0, 791, 5)
        && t2(&[700, 100, 100, 400], 30) == (5, 8, 0, -8, 4051, 40)
        && t2(&[500, 100, -100, -700], 31) == (6, 8, 0, 0, 4930, 48)
        && t2(&[0, 700, 500, 0, 0, -700, -500, 0], 24)
            == (5, 6, 0, -6, 5342, 30)
        && t2(&[500, 0, 0, 700, -500, 0, 0, -700], 25)
            == (5, 6, 0, -6, 5342, 30)
        && t2flex(&[100, 100, 100, 100, 100, -100, 100], 34)
            == (4, 1, 0, -1, 508, 4)
        && t2flex(&[100, 0, 100, 100, 100, 0, 100, 0, 100, -100, 100, 0, 50], 35)
            == (6, 1, 0, -1, 762, 6)
        && t2flex(&[100, 100, 100, 100, 100, 100, -100, -100, 100], 36)
            == (4, 2, 0, -2, 1251, 8)
        && t2flex(&[100, 0, 100, 100, 100, 0, 100, 0, 100, -100, 100], 37)
            == (6, 1, 0, -1, 762, 6));

    // 13. Type2 subrs, number encodings, stack cap.
    let mut sub = Vec::new();
    cs_nums(&mut sub, &[500, 0, 0, 700, -500, 0]);
    sub.push(5); sub.push(11);
    let call = |idx: i32, op: u8| {
        let mut cs = Vec::new();
        cs_nums(&mut cs, &[0, 0]); cs.push(21);
        cs_nums(&mut cs, &[idx]); cs.push(op); cs.push(14); cs
    };
    let local = cff_font(cff_table(vec![vec![14], call(-107, 10)],
        vec![], vec![vec![sub.clone()]], None), &[600, 600], cmap_a(), 2);
    let global = cff_font(cff_table(vec![vec![14], call(-107, 29)],
        vec![sub.clone()], vec![vec![]], None), &[600, 600], cmap_a(), 2);
    let mut bad_subr = Vec::new();
    cs_nums(&mut bad_subr, &[0, 0]); bad_subr.push(21);
    cs_nums(&mut bad_subr, &[0]); bad_subr.push(10);
    cs_nums(&mut bad_subr, &[500, 0, 0, 700, -500, 0]);
    bad_subr.push(5); bad_subr.push(14);
    let bad = cff_font(cff_table(vec![vec![14], bad_subr],
        vec![], vec![vec![sub.clone()]], None), &[600, 600], cmap_a(), 2);
    let mut num_enc = Vec::new();
    num_enc.push(139); num_enc.push(139); num_enc.push(21);
    num_enc.push(255); num_enc.extend((500i32 << 16).to_be_bytes());
    num_enc.push(139); num_enc.push(139); num_enc.push(255);
    num_enc.extend((700i32 << 16).to_be_bytes());
    cs_nums(&mut num_enc, &[-500, 0]);
    num_enc.push(5); num_enc.push(14);
    let stack = |n: usize| {
        let mut cs = Vec::new();
        for _ in 0..n { cs_nums(&mut cs, &[400]); }
        cs.push(21);
        cs_nums(&mut cs, &[500, 0, 0, 700, -500, 0]);
        cs.push(5); cs.push(14); cs
    };
    check!("type2 subrs/numbers/stack cap",
        summ(&Face::parse(&local).unwrap().rasterise(0x41, 10.0)) == rect_sum()
        && summ(&Face::parse(&global).unwrap().rasterise(0x41, 10.0)) == rect_sum()
        // Out-of-range subr index is a no-op.
        && summ(&Face::parse(&bad).unwrap().rasterise(0x41, 10.0)) == rect_sum()
        && summ(&Face::parse(&cff1(num_enc)).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        // 129 operands: stack cleared, rmoveto to (0,0).
        // 128: width dropped, rmoveto to (400,400).
        && summ(&Face::parse(&cff1(stack(129))).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        && summ(&Face::parse(&cff1(stack(128))).unwrap().rasterise(0x41, 10.0))
            == (5, 7, 4, -11, 8925, 35));

    // 14. CID-keyed FDSelect formats.
    let sub_w = |w: i32| {
        let mut s = Vec::new();
        cs_nums(&mut s, &[w, 0, 0, 700, -w, 0]);
        s.push(5); s.push(11); s
    };
    let mut cs_call = Vec::new();
    cs_nums(&mut cs_call, &[0, 0]); cs_call.push(21);
    cs_nums(&mut cs_call, &[-107]); cs_call.push(10); cs_call.push(14);
    let cid = |fds: Vec<u8>| {
        cff_font(cff_table(
            vec![cs_call.clone(), cs_call.clone(), cs_call.clone()],
            vec![], vec![vec![sub_w(200)], vec![sub_w(500)]], Some(fds)),
            &[600, 600, 600],
            cmap_wrap(vec![cmap4(&[(0x41, 0x42, -64, None),
                (0xFFFF, 0xFFFF, 1, None)])]), 3)
    };
    let mut fds3 = vec![3u8];
    p16(&mut fds3, 2); p16(&mut fds3, 0); fds3.push(0);
    p16(&mut fds3, 2); fds3.push(1); p16(&mut fds3, 3);
    let cid0_font = cid(vec![0, 0, 0, 1]);
    let cid3_font = cid(fds3);
    let cid9_font = cid(vec![9, 0, 0]);
    let cid99_font = cid(vec![0, 0, 0, 99]);
    let cid0 = Face::parse(&cid0_font).unwrap();
    let cid3 = Face::parse(&cid3_font).unwrap();
    let cid9 = Face::parse(&cid9_font).unwrap();
    let cid99 = Face::parse(&cid99_font).unwrap();
    check!("cid fdselect fmt0/3/other/clamp",
        is_cff(&cid(vec![0, 0, 0, 1]))
        && summ(&cid0.rasterise(0x41, 10.0)) == (2, 7, 0, -7, 3570, 14)
        && summ(&cid0.rasterise(0x42, 10.0)) == rect_sum()
        && summ(&cid3.rasterise(0x41, 10.0)) == (2, 7, 0, -7, 3570, 14)
        && summ(&cid3.rasterise(0x42, 10.0)) == rect_sum()
        // Unknown FDSelect format: FD 0 for every glyph.
        && summ(&cid9.rasterise(0x42, 10.0)) == (2, 7, 0, -7, 3570, 14)
        // FD index past the FDArray clamps to the last FD.
        && summ(&cid99.rasterise(0x42, 10.0)) == rect_sum());

    // 15. TTC, duplicate tables, offset-0 sentinel.
    let dup_cmap = {
        let glyf = rect(0, 0, 500, 700);
        let mut loca = Vec::new();
        for o in [0, 0, glyf.len(), glyf.len()] {
            p16(&mut loca, (o / 2) as u16);
        }
        table_font(vec![(b"head", head(1000, 0)), (b"hhea", hhea(3)),
            (b"maxp", maxp(3)), (b"cmap", cmap_a()),
            (b"cmap", cmap_wrap(vec![cmap4(&[(0x41, 0x41, -63, None),
                (0xFFFF, 0xFFFF, 1, None)])])),
            (b"glyf", glyf), (b"loca", loca), (b"hmtx", hmtx(&[600; 3]))])
    };
    let mut head_off0 = std_cff();
    head_off0[20..24].copy_from_slice(&0u32.to_be_bytes());
    let ttc = {
        let face = std_glyf();
        let shift = 16u32;
        let mut out = Vec::new();
        out.extend(b"ttcf"); p32(&mut out, 0x00010000);
        p32(&mut out, 1); p32(&mut out, shift);
        let mut face2 = face.clone();
        let n = u16::from_be_bytes([face[4], face[5]]) as usize;
        for i in 0..n {
            let rec = 12 + i * 16;
            let off = u32::from_be_bytes(
                face[rec + 8..rec + 12].try_into().unwrap()) + shift;
            face2[rec + 8..rec + 12].copy_from_slice(&off.to_be_bytes());
        }
        out.extend(&face2); out
    };
    let mut ttcf_trunc = b"ttcf".to_vec();
    ttcf_trunc.extend([0u8; 8]);
    check!("ttc first face / duplicate last / offset0 missing",
        Face::parse(&dup_cmap).unwrap().glyph_id(0x41) == 2
        && Face::parse(&head_off0).is_none()
        && glyph_count(&ttc) == 4
        && summ(&Face::parse(&ttc).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        && Face::parse(&ttcf_trunc).is_none()
        && glyph_count(&ttcf_trunc) == 0);

    // 16. b64_decode: padding/invalid ignored, partial dropped.
    check!("b64 decode leniency",
        b64_decode("") == Vec::<u8>::new()
        && b64_decode("QQ==") == vec![65]
        && b64_decode("QQ") == vec![65]
        && b64_decode("Q") == Vec::<u8>::new()
        && b64_decode("QUE=") == vec![65, 65]
        && b64_decode("QUJD") == vec![65, 66, 67]
        && b64_decode("####") == Vec::<u8>::new()
        && b64_decode("-_") == Vec::<u8>::new()
        && b64_decode("/w==") == vec![255]);

    // 17. Embedded stub boundary (before any pack install):
    //     no embedded face, no boot disk.
    check!("embedded stub / paths / no pack yet",
        !embedded_has(0x41) && embedded_advance(0x41, 10.0).is_none()
        && embedded_rasterise(0x41, 10.0).is_none()
        && !use_vector(0x41, 100.0, false)
        && font_pack_status().is_none()
        && load_font_pack_from_disk().is_none()
        && FONT_PACK_PATHS == ["/fonts/cjk.otf", "/fonts/cjk.ttf",
            "/fonts/cjk.ttc", "/fonts/pack.otf", "/fonts/pack.ttf",
            "/fonts/pack.ttc"]);

    // 18. Robustness sweep: every truncation and single-byte
    //     0x00/0x80/0xff flip of the glyf and CFF fixtures.
    let mut panics = 0u32;
    let mut runs = 0u32;
    for font in [std_glyf(), std_cff()] {
        for len in 0..=font.len() {
            runs += 1;
            let r = std::panic::catch_unwind(|| {
                let d = &font[..len];
                if let Some(face) = Face::parse(d) {
                    for cp in [0x20, 0x41, 0x42, 0x1F600] {
                        let _ = face.rasterise(cp, 16.0);
                        let _ = face.advance_px(cp, 16.0);
                    }
                }
                let _ = glyph_count(d); let _ = is_cff(d);
            });
            if r.is_err() { panics += 1; }
        }
        for i in 0..font.len() {
            for val in [0u8, 0x80, 0xFF] {
                let mut d = font.clone();
                d[i] = val;
                runs += 1;
                let r = std::panic::catch_unwind(|| {
                    if let Some(face) = Face::parse(&d) {
                        for cp in [0x20, 0x41, 0x42, 0x1F600] {
                            let _ = face.rasterise(cp, 16.0);
                        }
                    }
                });
                if r.is_err() { panics += 1; }
            }
        }
    }
    check!("truncation/flip sweep no panics", panics == 0 && runs > 3000);

    // 19. Font pack install/replace/status/generation and
    //     use_vector thresholds. Last: global state.
    let gen0 = pack_generation();
    let junk = install_font_pack(vec![1, 2, 3]);
    let installed = install_font_pack(std_glyf());
    let status1 = font_pack_status();
    let gen1 = pack_generation();
    let embedded_before = (embedded_has(0x41),
        embedded_advance(0x41, 10.0),
        summ(&embedded_rasterise(0x41, 10.0)),
        use_vector(0x41, 24.0, true), use_vector(0x41, 23.9, true),
        use_vector(0x41, 9.0, false), use_vector(0x41, 8.9, false),
        use_vector(0x41, f32::NAN, false));
    let replaced = install_font_pack(std_cff());
    let oversize = install_font_pack(vec![0u8; 64 * 1024 * 1024 + 1]);
    check!("font pack install/replace/use_vector",
        junk == Err("not a glyf/CFF sfnt face")
        && installed == Ok(4) && status1 == Some((4, false))
        && gen1 == gen0 + 1
        && embedded_before == (true, Some(6.0), rect_sum(),
            true, false, true, false, false)
        // Replacing the pack: CFF pack has no 'B', status
        // and generation move; oversize is rejected and
        // leaves the installed pack in place.
        && replaced == Ok(3)
        && font_pack_status() == Some((3, true))
        && pack_generation() == gen0 + 2
        && embedded_has(0x41) && !embedded_has(0x42)
        && oversize == Err("font pack over 64 MiB cap")
        && font_pack_status() == Some((3, true))
        && pack_generation() == gen0 + 2);


    // 20. Round 32 regressions + Jeff method:
    //     limit-1/limit/limit+1 (px 8191/8192/8193,
    //     num_h, gid at num_glyphs), seeded-random
    //     in-range + above/below, storage-type
    //     extremes (u32::MAX gid/cp, i32 px bounds),
    //     halfway points (px 4096, units 32768).
    let mut magic_true = std_glyf();
    magic_true[0..4].copy_from_slice(b"true");
    let mut magic_otto = std_glyf();
    magic_otto[0..4].copy_from_slice(b"OTTO");
    let mut head_past_eof = std_glyf();
    head_past_eof[20..24].copy_from_slice(&0x00FF_FFFFu32.to_be_bytes());
    let units1 = glyf_font(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 600], cmap_a(), 1, 0);
    let units_max = glyf_font(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 600], cmap_a(), 65535, 0);
    let numh0 = glyf_font_ex(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 600], cmap_a(), 1000, 0, Some(0), Some(2));
    let numh_over = glyf_font_ex(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 600], cmap_a(), 1000, 0, Some(3), Some(2));
    let gid_overflow = glyf_font_ex(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 600],
        cmap_wrap(vec![cmap12(&[(0x41, 0x43, u32::MAX - 1)])]),
        1000, 0, Some(2), Some(2));
    let gid_at_limit = glyf_font_ex(vec![vec![], rect(0, 0, 500, 700)],
        &[600, 600],
        cmap_wrap(vec![cmap12(&[(0x41, 0x41, 2), (0x42, 0x42, 1)])]),
        1000, 0, Some(2), Some(2));
    // x/y scale (0.5, 0.25) and 2x2 scale (0.5 diag).
    let xy_scale = glyf_font(vec![vec![], rect(0, 0, 500, 700),
        composite(&[(1, 0x0001 | 0x0002 | 0x0040, xy(0, 0),
            vec![0x20, 0x00, 0x10, 0x00])]),
        composite(&[(1, 0x0001 | 0x0002 | 0x0080, xy(0, 0),
            vec![0x20, 0x00, 0, 0, 0, 0, 0x20, 0x00])])],
        &[600; 4],
        cmap_wrap(vec![cmap4(&[(0x41, 0x42, -63, None),
            (0xFFFF, 0xFFFF, 1, None)])]), 1000, 0);
    let fxy = Face::parse(&xy_scale).unwrap();
    // Composite branching cap: 2000 components.
    let many_comps: Vec<(u16, u16, Vec<u8>, Vec<u8>)> =
        (0..2000).map(|_| comp_xy(1, 0, 0)).collect();
    let branch = glyf_font(vec![vec![], rect(0, 0, 500, 700),
        composite(&many_comps)], &[600; 3],
        cmap_wrap(vec![cmap4(&[(0x41, 0x41, -63, None),
            (0xFFFF, 0xFFFF, 1, None)])]), 1000, 0);
    // Type2 point cap: 40000 rlineto ops.
    let mut many_lines = Vec::new();
    cs_nums(&mut many_lines, &[0, 0]); many_lines.push(21);
    for _ in 0..40000 {
        cs_nums(&mut many_lines, &[10, 0]); many_lines.push(5);
    }
    many_lines.push(14);
    let lines_font = cff1(many_lines);
    let lines_bmp = Face::parse(&lines_font).unwrap().rasterise(0x41, 10.0);
    // Seeded random: mutated fonts, random cp/px.
    let mut seed = 0x1234_5678u32;
    let mut rnd = move || {
        seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed
    };
    let mut random_ok = true;
    for _ in 0..500 {
        let mut font = if rnd() % 2 == 0 { std_glyf() } else { std_cff() };
        let flips = rnd() % 8;
        for _ in 0..flips {
            let at = (rnd() as usize) % font.len().max(1);
            if at < font.len() { font[at] = rnd() as u8; }
        }
        let cp = [0, 0x20, 0x41, 0x10FFFF, 0x110000, u32::MAX,
            rnd() % 0x110000][(rnd() % 7) as usize];
        let px = [0.0, -0.0, 1.0, 4096.0, 8191.0, 8192.0, 8193.0,
            -1.0, f32::NAN, f32::INFINITY,
            (rnd() % 20000) as f32 / 100.0][(rnd() % 11) as usize];
        let r = std::panic::catch_unwind(|| {
            if let Some(face) = Face::parse(&font) {
                if let Some(a) = face.advance_px(cp, px) {
                    if !a.is_finite() { return false; }
                }
                if let Some(b) = face.rasterise(cp, px) {
                    return b.w <= 512 && b.h <= 512
                        && b.alpha.len() == (b.w * b.h) as usize
                        && b.advance.is_finite();
                }
            }
            true
        });
        if !matches!(r, Ok(true)) { random_ok = false; break; }
    }
    check!("r32 validation/caps/jeff boundaries+random+extremes",
        Face::parse(&magic_true).is_some()
        && Face::parse(&magic_otto).is_some()
        && Face::parse(&head_past_eof).is_none()
        && Face::parse(&units1).is_some()
        && Face::parse(&units_max).is_some()
        && Face::parse(&numh0).is_none()
        && Face::parse(&numh_over).is_none()
        // cmap-12 gid addition saturates, then the
        // num_glyphs gate makes it uncovered.
        && Face::parse(&gid_overflow).unwrap().glyph_id(0x43) == 0
        && Face::parse(&gid_at_limit).unwrap().glyph_id(0x41) == 0
        && Face::parse(&gid_at_limit).unwrap().glyph_id(0x42) == 1
        && fc.glyph_id(u32::MAX) == 0
        && fc.glyph_id(0x10FFFF) == 0
        && fc.advance_px(0x41, 8191.0).is_some()
        && fc.advance_px(0x41, 4096.0) == Some(2457.6)
        // x/y and 2x2 composite scales applied.
        && summ(&fxy.rasterise(0x41, 10.0)) == (3, 2, 0, -2, 1114, 6)
        && summ(&fxy.rasterise(0x42, 10.0)) == (3, 4, 0, -4, 2228, 12)
        // Caps: branching composite still renders the
        // rect; 40000 Type2 lines stay bounded.
        && summ(&Face::parse(&branch).unwrap().rasterise(0x41, 10.0))
            == rect_sum()
        && lines_bmp.map(|b| b.w <= 512 && b.h <= 512
            && b.alpha.len() == (b.w * b.h) as usize) == Some(true)
        && random_ok);

    // Round 33: curve_to unit_step bound-after-max +
    // scanline y-bound identity. Jeff method on px:
    // limit-1/limit/limit+1 at 0 and 8192, seeded
    // random in-range, 2 above, 2 below, type
    // extremes + midpoints; bitmap invariants hold
    // and valid px still renders the rect glyph.
    check!("r33 curve/scanline bounds identity, jeff px", {
        let mut ok = summ(&fc.rasterise(0x41, 10.0)) == rect_sum();
        let mut seed = 0x33u32;
        let mut rnd = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed };
        let mut pxs = vec![-1.0f32, 0.0, 1.0, 8191.0, 8192.0, 8193.0,
            -8192.0, 16384.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY,
            f32::MAX, f32::MIN, 4096.0, -4096.0];
        for _ in 0..3 { pxs.push((rnd() % 8193) as f32); }
        for _ in 0..2 { pxs.push(8193.0 + (rnd() % 100000) as f32); }
        for _ in 0..2 { pxs.push(-1.0 - (rnd() % 100000) as f32); }
        for px in pxs {
            match fc.rasterise(0x41, px) {
                Some(b) => ok &= px >= 0.0 && px <= 8192.0
                    && b.w <= 512 && b.h <= 512
                    && b.alpha.len() == (b.w * b.h) as usize
                    && b.advance.is_finite(),
                None => ok &= !(px >= 0.0 && px <= 8192.0),
            }
        }
        ok
    });
    unsafe {
        println!("{}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 { std::process::exit(1); }
    }
}
