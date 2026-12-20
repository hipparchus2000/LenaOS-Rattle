// Differential vectors, UNVERIFIED as Rattle.
// { echo 'pub mod desktop_apps {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
// ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-desktop-apps && timeout 60 /tmp/diff-desktop-apps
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
 check!("resolve embedded dotdot finding",t.term_resolve("x/../y")=="/docs/x/../y");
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
 check!("kill absent reported finding",tm.task_status=="Killed process 999" && host::process::killed()==vec![999]);
 // User manager, no admin check in file: current nobody still actions work
 host::users::set_current(None);
 let mut um=AppWindow::new(AppKind::UserManager);
 um.selected_user=Some(1);um.toggle_selected_user();
 check!("toggle without admin check finding",!host::users::list_users()[0].is_active);
 um.toggle_selected_admin();check!("admin toggle",!host::users::list_users()[0].is_admin);
 um.add_username="amy".into();um.add_password="abc".into();um.add_stage=2;um.finish_add_user();
 check!("short pw retained finding",um.add_password=="abc" && um.add_stage==0);
 um.add_password="abcd".into();um.finish_add_user();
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
 println!("PASS {} FAIL {}",unsafe{PASS},unsafe{FAIL});
 if unsafe{FAIL}>0{std::process::exit(1);}
}
