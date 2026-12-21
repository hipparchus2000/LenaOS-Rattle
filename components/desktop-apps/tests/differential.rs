// Differential vectors, UNVERIFIED as Rattle.
// Round 32 (21 Dec 2026): pinned findings updated to the
// FIXED behaviour + Jeff-method boundary/random section.
// { echo 'pub mod desktop_apps {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/\.lock()/\.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
// ~/.cargo/bin/rustc --edition 2021 -C overflow-checks=on tests/differential.rs -o /tmp/diff-desktop-apps && timeout 60 /tmp/diff-desktop-apps
#[path="lib.rs"] mod lib;
pub use lib::desktop_apps;
use lib::desktop_apps::host;
use lib::desktop_apps::*;
static mut PASS:u32=0; static mut FAIL:u32=0;
macro_rules! check{($n:expr,$c:expr)=>{if $c{unsafe{PASS+=1}}else{unsafe{FAIL+=1}println!("FAIL {}",$n);}}}
fn reset(){host::fs::boot_disk::reset();host::users::reset();host::process::reset();host::scheduler::reset();host::platform::permissions::reset();}
fn main(){
 reset();
 check!("from_name",AppKind::from_name("paint")==Some(AppKind::Paint));
 check!("from_name unknown",AppKind::from_name("browser").is_none());
 check!("title key stub",AppKind::Settings.title()=="settings");
 check!("tools 8",PaintTool::all().len()==8 && PaintTool::Fill.label()=="fill");
 check!("geometry",(APP_X,APP_Y,APP_W,APP_H)==(180,60,760,560));
 // Notepad load/save/find/replace
 host::fs::boot_disk::seed("/note.txt",b"hello world\nhello");
 let mut n=AppWindow::new(AppKind::Notepad);
 check!("note loaded",n.note_text=="hello world\nhello" && !n.note_dirty());
 check!("counts",n.note_counts()==(3,17,2));
 n.note_text.push_str("!");
 check!("dirty",n.note_dirty());
 n.save_note();
 check!("saved boundary",host::fs::boot_disk::read_file("/note.txt").unwrap()==b"hello world\nhello!");
 check!("clean after save",!n.note_dirty());
 n.note_prompt=3;n.note_prompt_text="hello".into();n.note_prompt_enter();
 check!("find 2",n.note_status.contains("2 match"));
 n.note_prompt=4;n.note_prompt_text="hello".into();n.note_prompt_enter();
 check!("replace stage",n.note_prompt==5);
 n.note_prompt_text="hi".into();n.note_prompt_enter();
 check!("replaced",n.note_text=="hi world\nhi!" && n.note_status.contains("2 occurrence"));
 n.note_open("missing.txt");
 check!("open missing status",n.note_status=="No such file: /missing.txt");
 // Terminal
 let mut t=AppWindow::new(AppKind::Terminal);
 t.run_terminal_command("echo hi there");
 check!("echo",t.term_lines.last().unwrap()=="hi there");
 t.run_terminal_command("pwd"); check!("pwd",t.term_lines.last().unwrap()=="/");
 host::fs::boot_disk::create_dir("/docs").unwrap();
 host::fs::boot_disk::seed("/docs/a.txt",b"alpha\nbeta");
 t.run_terminal_command("cd docs"); check!("cd relative",t.term_cwd=="/docs");
 t.run_terminal_command("ls"); check!("ls",t.term_lines.iter().any(|l|l=="  a.txt"));
 t.run_terminal_command("cat a.txt"); check!("cat",t.term_lines.iter().any(|l|l=="alpha"));
 check!("resolve embedded dotdot fixed r32",t.term_resolve("x/../y")=="/docs/y");
 t.run_terminal_command("cp a.txt b.txt"); check!("cp",host::fs::boot_disk::read_file("/docs/b.txt").is_some());
 t.run_terminal_command("mv b.txt c.txt"); check!("mv",host::fs::boot_disk::read_file("/docs/c.txt").is_some());
 host::platform::permissions::set_allow(false);
 t.run_terminal_command("rm c.txt"); check!("rm guard",t.term_lines.last().unwrap().contains("protected"));
 host::platform::permissions::set_allow(true);
 t.run_terminal_command("rm c.txt"); check!("rm",host::fs::boot_disk::read_file("/docs/c.txt").is_none());
 t.run_terminal_command("ps"); check!("ps",t.term_lines.iter().any(|l|l.contains("browser")));
 t.run_terminal_command("users"); check!("users",t.term_lines.iter().any(|l|l.contains("jeff (1) admin active")));
 t.run_terminal_command("whoami"); check!("whoami",t.term_lines.last().unwrap()=="jeff");
 t.run_terminal_command("uptime"); check!("uptime",t.term_lines.last().unwrap()=="up 1h 1m 1s");
 t.run_terminal_command("bogus"); check!("unknown",t.term_lines.iter().any(|l|l=="Unknown command: bogus"));
 t.term_input="ec".into();t.term_complete();check!("complete cmd",t.term_input=="echo ");
 check!("term max lines",AppWindow::term_max_lines()==32);
 // Task manager
 let mut tm=AppWindow::new(AppKind::TaskManager);
 check!("sort pid",tm.sorted_processes().iter().map(|p|p.pid).collect::<Vec<_>>()==vec![0,1,2]);
 tm.task_sort=3;check!("sort threads",tm.sorted_processes()[0].pid==2);
 tm.selected_pid=Some(0);tm.kill_selected();check!("pid0 protected",host::process::killed().is_empty());
 tm.selected_pid=Some(999);tm.kill_selected();
 check!("kill absent refused r32",tm.task_status=="Process 999 no longer exists" && host::process::killed().is_empty() && tm.selected_pid.is_none());
 tm.selected_pid=Some(2);tm.kill_selected();
 check!("kill present",tm.task_status=="Killed process 2" && host::process::killed()==vec![2]);
 // User manager, no admin check in file: current nobody still actions work
 host::users::set_current(None);
 let mut um=AppWindow::new(AppKind::UserManager);
 um.selected_user=Some(1);um.toggle_selected_user();
 check!("toggle no-session allowed (boundary mirrors LenaOS)",!host::users::list_users()[0].is_active);
 um.toggle_selected_admin();check!("admin toggle",!host::users::list_users()[0].is_admin);
 um.add_username="amy".into();um.add_password="abc".into();um.add_stage=2;um.finish_add_user();
 check!("short pw cleared r32",um.add_password.is_empty() && um.add_username.is_empty() && um.add_stage==0);
 um.add_username="amy".into();um.add_password="abcd".into();um.finish_add_user();
 check!("add user",host::users::list_users().iter().any(|u|u.username=="amy"&&!u.is_admin));
 check!("password cleared after attempt",um.add_password.is_empty());
 um.selected_user=Some(2);um.delete_selected_user();
 check!("delete confirm first",um.user_confirm_delete && host::users::list_users().len()==2);
 um.delete_selected_user();check!("delete second",host::users::list_users().len()==1);
 // Paint
 let mut p=AppWindow::new(AppKind::Paint);
 check!("paint blank",p.paint_pixels.len()==496*322 && p.paint_status.contains("No saved"));
 p.paint_color=0xFF112233;p.paint_size=1;p.paint_click(10,10);
 check!("brush",p.paint_pixels[10*496+10]==0xFF112233);
 p.paint_undo();check!("undo",p.paint_pixels[10*496+10]==0xFFFFFFFF);
 p.paint_redo();check!("redo",p.paint_pixels[10*496+10]==0xFF112233);
 p.paint_tool=PaintTool::Fill;p.paint_color=0xFF0000FF;p.paint_click(0,0);
 check!("fill",p.paint_pixels[0]==0xFF0000FF);
 p.save_paint();check!("ppm saved",host::fs::boot_disk::read_file("/paint.ppm").unwrap().starts_with(b"P6\n496 322\n255\n"));
 p.save_paint_png();let png=host::fs::boot_disk::read_file("/paint.png").unwrap();
 check!("png magic",png.starts_with(&[137,80,78,71,13,10,26,10]));
 let small=encode_png(&[0xFF112233],1,1);check!("png 1x1",small.len()>40);
 p.paint_resize_cycle();check!("resize", (p.paint_w,p.paint_h)==(744,484) && p.paint_undo.is_empty());
 // Settings
 let mut s=AppWindow::new(AppKind::Settings);
 check!("settings selected",s.set_selected_job==Some(1));
 s.settings_new_job();check!("new form",s.set_edit_stage==1&&s.set_spec=="every 1h");
 s.set_name="x".into();s.settings_edit_enter();check!("stage2",s.set_edit_stage==2);
 s.settings_edit_enter();check!("stage3",s.set_edit_stage==3);
 s.set_prompt="do".into();s.settings_edit_enter();
 check!("job saved",s.set_edit_stage==0&&host::scheduler::list_jobs().len()==2);
 s.settings_toggle_job();check!("toggle job",!host::scheduler::list_jobs()[1].enabled);
 s.settings_run_job();check!("run job",s.set_status.contains("ran"));
 s.settings_delete_job();check!("delete confirm",s.set_confirm_delete);
 s.settings_delete_job();check!("job deleted",host::scheduler::list_jobs().len()==1);
 // ---- Round 32: Jeff method (limit-1/limit/limit+1, ~3 seeded
 // random in-range, 2 above, 2 below, type extremes+midpoints)
 reset();
 let mut seed=0x12345678u32;
 let mut rnd=move||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>16) as usize};
 // term_resolve table
 let mut t=AppWindow::new(AppKind::Terminal);
 for (cwd,path,want) in [
   ("/",".","/"),("/","..","/"),("/","../..","/"),("/docs","..","/"),
   ("/docs","../..","/"),("/docs","x/../y","/docs/y"),("/docs","./a","/docs/a"),
   ("/docs","a//b","/docs/a/b"),("/docs","/etc/../var","/var"),
   ("/docs","","/docs"),("/","a","/a"),("/a/b","../../c","/c"),
   ("/a/b","../../../c","/c"),("/docs",".../x","/docs/.../x"),
   ("/docs","a/.","/docs/a"),("/docs","a/..","/docs"),
 ] { t.term_cwd=cwd.into(); check!("resolve table",t.term_resolve(path)==want); }
 // history move: deltas limit-1/limit/limit+1 + extremes + stale idx
 t.term_history=vec!["a".into(),"b".into(),"c".into()];
 for (idx,delta,want) in [(None,-1isize,Some(2usize)),(Some(0),-1,Some(0)),
   (Some(2),1,None),(Some(0),0,Some(0)),(Some(1),isize::MAX,None),
   (Some(1),isize::MIN,Some(0)),(Some(999),-1,Some(2)),(Some(999),1,None)] {
   t.term_hist_idx=idx; t.term_history_move(delta);
   check!("history move bounds",t.term_hist_idx==want);
 }
 for _ in 0..3 { let d=(rnd()%7) as isize-3; t.term_hist_idx=Some(1);
   t.term_history_move(d); check!("history move random",t.term_hist_idx.map_or(true,|i|i<3)); }
 // scroll: max_scroll at visible limit-1/limit/limit+1, delta extremes
 for (lines,want) in [(0usize,0usize),(31,0),(32,0),(33,1),(300,268)] {
   t.term_lines=vec!["x".into();lines];
   check!("max scroll bounds",t.term_max_scroll()==want);
 }
 t.term_lines=vec!["x".into();100]; t.term_scroll=10;
 t.term_scroll_by(isize::MAX); check!("scroll max delta",t.term_scroll==68);
 t.term_scroll_by(isize::MIN); check!("scroll min delta",t.term_scroll==0);
 t.term_scroll=9999; t.term_scroll_by(1); check!("scroll stale clamp",t.term_scroll==68);
 for _ in 0..3 { t.term_scroll=34; let d=(rnd()%21) as isize-10;
   t.term_scroll_by(d); check!("scroll random",t.term_scroll<=68); }
 let (tx,ty,th,thumb_y,thumb_h)=t.term_scrollbar();
 check!("scrollbar geom",th==448 && thumb_h>=16 && thumb_y>=ty && thumb_y+thumb_h<=ty+th+16 && tx>0);
 t.pos=(i32::MAX,i32::MIN); let sb=t.term_scrollbar();
 check!("scrollbar pos extremes no panic",sb.2==448);
 // history/scrollback caps restored from over-full state
 t.term_history=(0..60).map(|i|format!("h{}",i)).collect();
 t.term_lines=vec!["x".into();400];
 t.run_terminal_command("echo cap");
 check!("history cap 50",t.term_history.len()==50);
 check!("scrollback cap 300",t.term_lines.len()==300);
 // password: 3/4/5 chars, multibyte chars-not-bytes, cleared
 let mut um=AppWindow::new(AppKind::UserManager);
 for (pw,ok) in [("abc",false),("abcd",true),("abcde",true),
                 ("ééé",false),("éééé",true)] {
   reset(); um.add_username="u1".into(); um.add_password=pw.into();
   um.finish_add_user();
   check!("password char bounds",host::users::list_users().len()==(if ok{2}else{1})
     && um.add_password.is_empty());
 }
 // users boundary: logged-in normal user refused, admin allowed
 reset();
 host::users::set_current(Some(host::users::User{id:9,username:"mallory".into(),is_admin:false,is_active:true}));
 um.selected_user=Some(1); um.toggle_selected_user();
 check!("non-admin toggle refused at boundary",host::users::list_users()[0].is_active
   && um.user_status.contains("Failed"));
 um.add_username="eve".into(); um.add_password="abcd".into(); um.finish_add_user();
 check!("non-admin create refused",host::users::list_users().len()==1);
 host::users::set_current(Some(host::users::User{id:1,username:"jeff".into(),is_admin:true,is_active:true}));
 um.selected_user=Some(1); um.toggle_selected_user();
 check!("admin toggle allowed",!host::users::list_users()[0].is_active);
 // stale selections report
 um.selected_user=Some(4242); um.toggle_selected_user();
 check!("stale user toggle",um.user_status=="User no longer exists" && um.selected_user.is_none());
 um.selected_user=Some(4242); um.delete_selected_user();
 check!("stale user delete",um.user_status=="User no longer exists" && !um.user_confirm_delete);
 let mut s=AppWindow::new(AppKind::Settings);
 s.set_selected_job=Some(4242); s.settings_toggle_job();
 check!("stale job toggle",s.set_status=="Job no longer exists" && s.set_selected_job.is_none());
 // paint brush sizes: below/at/above UI range + type extremes
 let mut p=AppWindow::new(AppKind::Paint);
 for size in [i32::MIN,-1,0,1,30,31,32,1000,i32::MAX] {
   p.paint_pixels=vec![0xFFFFFFFF;496*322]; p.paint_size=size;
   p.paint_color=0xFF000000; p.paint_tool=PaintTool::Brush;
   p.paint_click(100,100);
   check!("brush size bounds",p.paint_pixels[100*496+100]==0xFF000000);
 }
 for _ in 0..3 { p.paint_pixels=vec![0xFFFFFFFF;496*322];
   let (x,y)=((rnd()%496) as i32,(rnd()%322) as i32);
   p.paint_size=5; p.paint_click(x,y);
   check!("brush random in-canvas",p.paint_pixels[(y as usize)*496+x as usize]==0xFF000000); }
 for (x,y) in [(-1,0),(496,0),(0,-1),(0,322),(i32::MIN,i32::MAX),(i32::MAX,i32::MIN)] {
   p.paint_click(x,y); check!("brush outside no panic",true);
 }
 // line/rect/ellipse extreme endpoints
 p.paint_pixels=vec![0xFFFFFFFF;496*322]; p.paint_size=1;
 p.paint_tool=PaintTool::Line; p.paint_click(i32::MIN,0); p.paint_click(i32::MAX,0);
 check!("line extremes paints row",p.paint_pixels[10]==0xFF000000);
 p.paint_tool=PaintTool::Ellipse; p.paint_click(i32::MIN,i32::MIN); p.paint_click(i32::MAX,i32::MAX);
 check!("ellipse extremes no panic",true);
 p.paint_tool=PaintTool::Rect; p.paint_click(i32::MAX,i32::MIN); p.paint_click(i32::MIN,i32::MAX);
 check!("rect extremes no panic",true);
 // fill: corners, same colour, short buffer
 p.paint_pixels=vec![0xFFFFFFFF;496*322]; p.paint_tool=PaintTool::Fill;
 p.paint_color=0xFF0000FF; p.paint_click(495,321);
 check!("fill corner",p.paint_pixels[0]==0xFF0000FF && p.paint_pixels[495*1+321*496]==0xFF0000FF);
 p.paint_click(0,0); check!("fill same colour no-op",p.paint_pixels[0]==0xFF0000FF);
 p.paint_pixels=vec![0xFFFFFFFF]; p.paint_color=0; p.paint_click(400,300);
 check!("fill short buffer no panic",p.paint_pixels==vec![0xFFFFFFFF]);
 // eyedropper short buffer
 p.paint_tool=PaintTool::Eyedropper; p.paint_color=0xFF123456; p.paint_click(400,300);
 check!("eyedropper short buffer keeps colour",p.paint_color==0xFF123456);
 // resize short/zero dims
 p.paint_pixels=vec![0xFF000000]; p.paint_w=496; p.paint_h=322; p.paint_resize_cycle();
 check!("resize short buffer pads",p.paint_pixels.len()==744*484);
 p.paint_w=0; p.paint_h=0; p.paint_pixels=Vec::new(); p.paint_resize_cycle();
 check!("resize zero dims",(p.paint_w,p.paint_h)==(744,484) && p.paint_pixels.iter().all(|&v|v==0xFFFFFFFF));
 // undo cap + mismatch status
 p.paint_undo=(0..15).map(|_|vec![0u32;4]).collect(); p.paint_pixels=vec![1;4];
 p.paint_push_undo(); check!("undo cap 10",p.paint_undo.len()==10);
 p.paint_undo=vec![vec![0u32;3]]; p.paint_undo();
 check!("undo mismatch status",p.paint_status.contains("size changed"));
 // save_paint short buffer pads to header; oversized refused
 reset(); p.paint_w=2; p.paint_h=2; p.paint_pixels=vec![0xFF112233];
 p.save_paint();
 let ppm=host::fs::boot_disk::read_file("/paint.ppm").unwrap();
 check!("ppm short buffer padded",ppm.len()=="P6\n2 2\n255\n".len()+12
   && ppm.ends_with(&[255,255,255]));
 p.paint_w=4097; p.paint_h=1; p.save_paint();
 check!("ppm oversized refused",p.paint_status.contains("out of range"));
 p.paint_w=0; p.save_paint();
 check!("ppm zero refused",p.paint_status.contains("out of range"));
 // encode_png dims: 0/1, cap limit+1, type max, short pad, IHDR
 check!("png zero w",encode_png(&[0],0,1).is_empty());
 check!("png zero h",encode_png(&[0],1,0).is_empty());
 check!("png w over cap",encode_png(&[0],16385,1).is_empty());
 check!("png pixels over cap",encode_png(&[0],16384,1025).is_empty());
 check!("png usize max",encode_png(&[0],usize::MAX,usize::MAX).is_empty());
 let png22=encode_png(&[0xFF112233],2,2);
 check!("png short buffer pads",png22.len()==encode_png(&[0xFF112233,0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF],2,2).len()
   && png22[16..20]==[0,0,0,2] && png22[20..24]==[0,0,0,2]);
 for _ in 0..3 { let (w,h)=(1+rnd()%64,1+rnd()%64);
   let v=encode_png(&vec![0xFF010203;w*h],w,h);
   check!("png random dims",v.starts_with(&[137,80,78,71]) && v.ends_with(&[0xAE,0x42,0x60,0x82])); }
 // PPM load via load_paint: bounds + malformed + buffer restore
 reset(); let mut p2=AppWindow::new(AppKind::Paint);
 host::fs::boot_disk::seed("/paint.ppm",b"P6\n# comment\n1 1\n255\n\x01\x02\x03trailing");
 p2.load_paint();
 check!("ppm comment+trailing pinned",p2.paint_pixels==vec![0xFF010203] && (p2.paint_w,p2.paint_h)==(1,1));
 for bad in [&b"P6\n0 1\n255\n"[..],b"P6\n2001 1\n255\n",b"P6\n1 2001\n255\n",
             b"P6\n2 2\n255\n\x01\x02\x03",b"P6\n1 1\n254\n\x01\x02\x03",
             b"P3\n1 1\n255\n\x01\x02\x03",b""] {
   host::fs::boot_disk::seed("/paint.ppm",bad); p2.load_paint();
   check!("ppm malformed refused, canvas kept",p2.paint_status.contains("Could not load")
     && p2.paint_pixels==vec![0xFF010203]);
 }
 let mut big=b"P6\n2000 1\n255\n".to_vec(); big.extend(vec![7u8;6000]);
 host::fs::boot_disk::seed("/paint.ppm",&big); p2.load_paint();
 check!("ppm 2000 wide limit ok",p2.paint_w==2000 && p2.paint_pixels.len()==2000);
 // stamp text overflow-length + extreme origin
 p2.paint_w=496; p2.paint_h=322; p2.paint_pixels=vec![0xFFFFFFFF;496*322];
 p2.paint_text_pos=Some((0,0)); p2.paint_text="A".repeat(100000);
 p2.paint_stamp_text();
 check!("stamp long text stops at edge",p2.paint_status=="Text stamped");
 p2.paint_text_pos=Some((i32::MAX,i32::MIN)); p2.paint_text="AAA".into();
 p2.paint_stamp_text(); check!("stamp extreme origin no panic",true);
 // owned_bytes sanity
 p2.paint_undo.clear(); p2.paint_redo.clear();
 check!("owned bytes",p2.owned_bytes()>=496*322*4);
 // ---- Round 32 attempt2: saturating/masked/get restructures
 reset(); let mut n2=AppWindow::new(AppKind::Notepad);
 n2.note_text="a b\nc\n".into(); check!("counts trailing nl a2",n2.note_counts()==(3,6,3));
 n2.note_text=String::new(); check!("counts empty a2",n2.note_counts()==(0,0,0));
 let mut t2=AppWindow::new(AppKind::Terminal);
 t2.run_terminal_command("echo one"); t2.run_terminal_command("history");
 check!("history numbering a2",t2.term_lines.iter().any(|l|l.trim_start().starts_with("1  echo one")));
 // resize exact sampling 496x322 -> 744x484, source index maths
 let mut p3=AppWindow::new(AppKind::Paint);
 p3.paint_pixels=(0..496*322).map(|i|i as u32).collect(); p3.paint_w=496; p3.paint_h=322;
 p3.paint_resize_cycle();
 check!("resize sample origin a2",p3.paint_pixels[0]==0);
 check!("resize sample x a2",p3.paint_pixels[3]==2); // sx=3*496/744=2
 check!("resize sample y a2",p3.paint_pixels[3*744]==496); // sy=3*322/484=1
 // brush extreme size clamped, centre painted
 p3.paint_w=496; p3.paint_h=322; p3.paint_pixels=vec![0xFFFFFFFF;496*322];
 p3.paint_size=i32::MAX; p3.paint_color=0xFF0000FF; p3.paint_tool=PaintTool::Brush;
 p3.paint_click(100,100); check!("brush max size a2",p3.paint_pixels[100*496+100]==0xFF0000FF);
 p3.paint_size=i32::MIN; p3.paint_click(50,50); check!("brush min size a2",p3.paint_pixels[50*496+50]==0xFF0000FF);
 // PNG exact bytes pin adler/crc/masked casts (1x1 red-ish)
 let png11=encode_png(&[0xFF112233],1,1);
 check!("png 1x1 exact a2",png11.len()==72 && png11[49..53]==[0x11,0x22,0x33,0x00]
   && png11[53..57]==[174,0,103,120]); // adler+crc pinned
 // host id allocation normal path still increments
 reset(); check!("create_user id a2",matches!(host::users::create_user("bob","pw1234",false),Ok(2)));
 check!("add_job id a2",host::scheduler::add_job("j","every 1h","do").map(|j|j.id)==Ok(2));
 println!("PASS {} FAIL {}",unsafe{PASS},unsafe{FAIL});
 if unsafe{FAIL}>0{std::process::exit(1);}
}
