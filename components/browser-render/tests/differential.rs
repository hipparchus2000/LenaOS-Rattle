// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: VIDEO_OVERLAYS global shared.
//   { echo 'pub mod browser_render {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-browser-render && timeout 60 /tmp/diff-browser-render
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::browser_render;
use lib::browser_render::host::browser::layout::*;
use lib::browser_render::host::browser::{image, js};
use lib::browser_render::*;
use std::collections::BTreeMap;
use std::sync::Arc;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn tree(root: LayoutBox) -> LayoutTree {
    LayoutTree { root, viewport_width: 200.0, viewport_height: 200.0 }
}
fn bg_box(tag: &str, x: f32, y: f32, w: f32, h: f32, c: Color) -> LayoutBox {
    let mut b = LayoutBox::new(tag, w, h);
    b.x = x; b.y = y;
    b.styles.background_color = Some(c);
    b
}
fn main() {
    init();
    // Framebuffer basics
    let mut fb = Framebuffer::new(10, 10);
    check!("fb new white", fb.width == 10 && fb.data.len() == 100 && fb.get_pixel(0, 0) == 0xFFFFFFFF);
    fb.clear(0xFF000000);
    check!("fb clear", fb.get_pixel(9, 9) == 0xFF000000);
    fb.set_pixel(2, 3, 0xFFFF0000);
    check!("set/get pixel", fb.get_pixel(2, 3) == 0xFFFF0000);
    fb.set_pixel(-1, 0, 0xFF00FF00);
    fb.set_pixel(10, 0, 0xFF00FF00);
    check!("set pixel clipped", fb.get_pixel(0, 0) == 0xFF000000 && fb.get_pixel(9, 0) == 0xFF000000);
    check!("get pixel oob zero", fb.get_pixel(-1, -1) == 0 && fb.get_pixel(10, 10) == 0);
    fb.fill_rect(5, 5, 100, 100, 0xFF0000FF);
    check!("fill rect clipped", fb.get_pixel(9, 9) == 0xFF0000FF && fb.get_pixel(4, 9) == 0xFF000000);
    fb.fill_rect(-5, -5, 6, 6, 0xFFFFFF00);
    check!("fill rect negative origin", fb.get_pixel(0, 0) == 0xFFFFFF00 && fb.get_pixel(1, 1) == 0xFF000000);
    let mut fb2 = Framebuffer::new(10, 10);
    fb2.draw_rect(1, 1, 5, 4, 0xFF000000);
    check!("draw rect border", fb2.get_pixel(1, 1) == 0xFF000000 && fb2.get_pixel(5, 4) == 0xFF000000
        && fb2.get_pixel(3, 2) == 0xFFFFFFFF);
    // Finding: zero-height draw_rect paints row y-1.
    let mut fb3 = Framebuffer::new(10, 10);
    fb3.draw_rect(2, 5, 3, 0, 0xFF000000);
    check!("draw rect zero height paints y-1 finding", fb3.get_pixel(2, 4) == 0xFF000000);
    let mut fb4 = Framebuffer::new(10, 10);
    fb4.draw_line(0, 0, 9, 0, 0xFF000000);
    fb4.draw_line(0, 2, 0, 9, 0xFF000000);
    fb4.draw_line(2, 9, 9, 2, 0xFFFF0000);
    check!("draw lines", fb4.get_pixel(5, 0) == 0xFF000000 && fb4.get_pixel(0, 5) == 0xFF000000
        && fb4.get_pixel(5, 6) == 0xFFFF0000);
    // Blend
    let mut fb5 = Framebuffer::new(4, 4);
    fb5.clear(0xFF000000);
    fb5.blend_pixel(0, 0, 0xFFFFFFFF, 128);
    check!("blend half white on black", fb5.get_pixel(0, 0) == 0xFF808080);
    fb5.blend_pixel(1, 0, 0x00FFFFFF, 255);
    check!("blend transparent noop", fb5.get_pixel(1, 0) == 0xFF000000);
    fb5.blend_pixel(2, 0, 0xFFFF0000, 255);
    check!("blend opaque", fb5.get_pixel(2, 0) == 0xFFFF0000);
    fb5.blend_pixel(3, 0, 0xFFFFFFFF, 0);
    check!("blend alpha0 noop", fb5.get_pixel(3, 0) == 0xFF000000);
    // Finding: alpha >255 saturates to opaque.
    fb5.blend_pixel(3, 1, 0xFF00FF00, 1000);
    check!("blend alpha>255 opaque finding", fb5.get_pixel(3, 1) == 0xFF00FF00);
    // Translucent destination source-over
    let mut fb6 = Framebuffer::new(2, 2);
    fb6.clear(0x00000000);
    fb6.blend_pixel(0, 0, 0x80FF0000, 255);
    check!("blend onto transparent keeps alpha", fb6.get_pixel(0, 0) >> 24 == 0x80);

    // RenderContext
    let mut ctx = RenderContext::new();
    check!("ctx defaults", ctx.viewport_width == 800 && ctx.viewport_height == 600
        && ctx.framebuffer.is_none() && ctx.scroll_y == 0.0);
    ctx.init_framebuffer(100, 50);
    check!("ctx init fb", ctx.framebuffer.as_ref().map(|f| (f.width, f.height)) == Some((100, 50)));
    ctx.init_framebuffer(200, 80);
    // Finding: viewport updates, framebuffer keeps old size.
    check!("ctx reinit viewport/fb mismatch finding", ctx.viewport_width == 200
        && ctx.framebuffer.as_ref().map(|f| f.width) == Some(100));

    // render(): canvas background from body, else root, else white
    let mut root = LayoutBox::new("html", 100.0, 100.0);
    let mut body = bg_box("body", 0.0, 0.0, 100.0, 100.0, Color::rgb(0, 0, 255));
    body.children.push(bg_box("div", 10.0, 10.0, 20.0, 20.0, Color::rgb(255, 0, 0)));
    root.children.push(body);
    let mut fb = Framebuffer::new(100, 100);
    check!("render ok", render(&tree(root), &mut fb, 0.0).is_ok());
    check!("body bg canvas", fb.get_pixel(90, 90) == 0xFF0000FF);
    check!("child bg", fb.get_pixel(15, 15) == 0xFFFF0000);
    check!("child edge", fb.get_pixel(29, 29) == 0xFFFF0000 && fb.get_pixel(30, 30) == 0xFF0000FF);
    // Scroll shifts content up
    let mut root = LayoutBox::new("html", 100.0, 200.0);
    root.children.push(bg_box("div", 0.0, 50.0, 10.0, 10.0, Color::rgb(255, 0, 0)));
    let mut fb = Framebuffer::new(100, 100);
    render(&tree(root), &mut fb, 50.0).unwrap();
    check!("scroll_y shifts", fb.get_pixel(5, 5) == 0xFFFF0000 && fb.get_pixel(5, 55) == 0xFFFFFFFF);
    // display:none and opacity 0 skip subtree; visibility hidden own only
    let mut root = LayoutBox::new("html", 100.0, 100.0);
    let mut none = bg_box("div", 0.0, 0.0, 10.0, 10.0, Color::rgb(255, 0, 0));
    none.box_type = BoxType::None;
    let mut op0 = bg_box("div", 20.0, 0.0, 10.0, 10.0, Color::rgb(255, 0, 0));
    op0.styles.opacity = 0.0;
    op0.children.push(bg_box("div", 0.0, 0.0, 10.0, 10.0, Color::rgb(0, 255, 0)));
    let mut hid = bg_box("div", 40.0, 0.0, 10.0, 10.0, Color::rgb(255, 0, 0));
    hid.styles.visibility_hidden = true;
    hid.children.push(bg_box("div", 0.0, 0.0, 10.0, 10.0, Color::rgb(0, 0, 255)));
    root.children = vec![none, op0, hid];
    let mut fb = Framebuffer::new(100, 100);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("display none skipped", fb.get_pixel(5, 5) == 0xFFFFFFFF);
    check!("opacity0 subtree skipped", fb.get_pixel(25, 5) == 0xFFFFFFFF);
    check!("visibility hidden child paints", fb.get_pixel(45, 5) == 0xFF0000FF);
    // Half opacity blends
    let mut root = LayoutBox::new("html", 50.0, 50.0);
    let mut half = bg_box("div", 0.0, 0.0, 10.0, 10.0, Color::rgb(0, 0, 0));
    half.styles.opacity = 0.5;
    root.children.push(half);
    let mut fb = Framebuffer::new(50, 50);
    render(&tree(root), &mut fb, 0.0).unwrap();
    let p = fb.get_pixel(5, 5);
    check!("half opacity grey", (p >> 16) & 0xff > 100 && (p >> 16) & 0xff < 160);
    // Border
    let mut root = LayoutBox::new("html", 50.0, 50.0);
    let mut b = bg_box("div", 5.0, 5.0, 20.0, 20.0, Color::white());
    b.border = Edge::uniform(2.0);
    b.styles.border_color = [Some(Color::rgb(255, 0, 0)); 4];
    b.styles.border_style = ["solid".into(), "solid".into(), "solid".into(), "solid".into()];
    root.children.push(b);
    let mut fb = Framebuffer::new(50, 50);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("border painted", fb.get_pixel(5, 5) == 0xFFFF0000 && fb.get_pixel(15, 15) == 0xFFFFFFFF);
    // Overflow hidden clips child
    let mut root = LayoutBox::new("html", 100.0, 100.0);
    let mut clipper = LayoutBox::new("div", 20.0, 20.0);
    clipper.styles.overflow_x = Overflow::Hidden;
    clipper.styles.overflow_y = Overflow::Hidden;
    clipper.children.push(bg_box("div", 10.0, 10.0, 30.0, 30.0, Color::rgb(255, 0, 0)));
    root.children.push(clipper);
    let mut fb = Framebuffer::new(100, 100);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("overflow clip inside", fb.get_pixel(15, 15) == 0xFFFF0000);
    check!("overflow clip outside", fb.get_pixel(25, 25) == 0xFFFFFFFF);
    // Text paints ink (host bitmap glyph)
    let mut root = LayoutBox::new("html", 100.0, 50.0);
    let mut t = LayoutBox::new("span", 50.0, 20.0);
    t.text = Some("Hi".into());
    t.styles.color = Some(Color::black());
    root.children.push(t);
    let mut fb = Framebuffer::new(100, 50);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("text ink present", fb.data.iter().any(|&p| p == 0xFF000000));
    // Image blit
    let mut root = LayoutBox::new("html", 50.0, 50.0);
    let mut im = LayoutBox::new("img", 10.0, 10.0);
    im.image = Some(Arc::new(image::Image::solid(2, 2, 0xFF00FF00)));
    root.children.push(im);
    let mut fb = Framebuffer::new(50, 50);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("image blit scaled", fb.get_pixel(5, 5) == 0xFF00FF00);
    // Gradient background layer
    let mut root = LayoutBox::new("html", 50.0, 50.0);
    let mut g = LayoutBox::new("div", 40.0, 10.0);
    g.styles.background_layers.push(BgLayer::new(BgImage::Linear(Gradient {
        from: Color::rgb(255, 0, 0), to: Color::rgb(0, 0, 255), angle: 90.0,
        stops: vec![], repeating: false, corner: None })));
    root.children.push(g);
    let mut fb = Framebuffer::new(50, 50);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("gradient left red-ish", ((fb.get_pixel(1, 5) >> 16) & 0xff) > 200);
    check!("gradient right blue-ish", (fb.get_pixel(38, 5) & 0xff) > 200);
    // List marker bullet
    let mut root = LayoutBox::new("html", 50.0, 50.0);
    let mut li = LayoutBox::new("li", 40.0, 20.0);
    li.x = 10.0;
    li.list_marker = Some(ListMarker::Bullet);
    root.children.push(li);
    let mut fb = Framebuffer::new(50, 50);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("bullet marker ink", fb.data.iter().any(|&p| p == 0xFF000000));
    // Focus outline via render_focus
    let mut root = LayoutBox::new("html", 100.0, 100.0);
    let mut inp = bg_box("input", 10.0, 10.0, 40.0, 20.0, Color::white());
    inp.dom_path = Some("0/1".into());
    root.children.push(inp);
    let mut fb = Framebuffer::new(100, 100);
    render_focus(&tree(root), &mut fb, 0.0, Some("0/1"), &BTreeMap::new()).unwrap();
    check!("focus outline magenta", fb.get_pixel(10, 8) == 0xFFFF00FF);
    // Canvas ops fillRect
    let mut root = LayoutBox::new("html", 100.0, 100.0);
    let mut cv = LayoutBox::new("canvas", 100.0, 100.0);
    cv.dom_path = Some("0/2".into());
    cv.attrs = vec![("width".into(), "100".into()), ("height".into(), "100".into())];
    root.children.push(cv);
    let mut canvas: BTreeMap<String, Vec<js::CanvasOp>> = BTreeMap::new();
    canvas.insert("0/2".into(), vec![
        js::CanvasOp::new("fillRect", &[10.0, 10.0, 20.0, 20.0], "#ff0000"),
        js::CanvasOp::new("fillRect", &[50.0, 50.0, 10.0, 10.0], "#0000ff"),
    ]);
    let mut fb = Framebuffer::new(100, 100);
    render_focus(&tree(root), &mut fb, 0.0, None, &canvas).unwrap();
    check!("canvas fillRect red", fb.get_pixel(15, 15) == 0xFFFF0000);
    check!("canvas fillRect blue", fb.get_pixel(55, 55) == 0xFF0000FF);
    // Video overlay controls
    let mut overlays = BTreeMap::new();
    overlays.insert("0/3".to_string(), VideoOverlay {
        paused: true, seek_fraction: 0.5, label: "0:10".into(), controls: true });
    set_video_overlays(overlays);
    let mut root = LayoutBox::new("html", 120.0, 100.0);
    let mut vid = bg_box("video", 0.0, 0.0, 120.0, 100.0, Color::black());
    vid.dom_path = Some("0/3".into());
    root.children.push(vid);
    let mut fb = Framebuffer::new(120, 100);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("video controls bar painted", fb.get_pixel(60, 90) != 0xFF000000);
    set_video_overlays(BTreeMap::new());
    // Control checkbox checked
    let mut root = LayoutBox::new("html", 50.0, 50.0);
    let mut cb = LayoutBox::new("input", 20.0, 20.0);
    cb.control = Some(Control { kind: "checkbox".into(), value: String::new(),
        placeholder: String::new(), checked: true, disabled: false, options: vec![] });
    root.children.push(cb);
    let mut fb = Framebuffer::new(50, 50);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("checkbox ink", fb.data.iter().any(|&p| p != 0xFFFFFFFF));
    // SVG rect
    let mut root = LayoutBox::new("html", 100.0, 100.0);
    let mut svg_box = LayoutBox::new("svg", 100.0, 100.0);
    svg_box.svg = Some(SvgNode { tag: "svg".into(),
        attrs: vec![("viewBox".into(), "0 0 100 100".into())],
        children: vec![SvgNode { tag: "rect".into(),
            attrs: vec![("x".into(), "10".into()), ("y".into(), "10".into()),
                ("width".into(), "30".into()), ("height".into(), "30".into()),
                ("fill".into(), "#ff0000".into())],
            children: vec![], text: String::new(), styles: vec![] }],
        text: String::new(), styles: vec![] });
    root.children.push(svg_box);
    let mut fb = Framebuffer::new(100, 100);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("svg rect red", fb.get_pixel(20, 20) == 0xFFFF0000);
    // Z-index: positive paints above later sibling
    let mut root = LayoutBox::new("html", 50.0, 50.0);
    let mut a = bg_box("div", 0.0, 0.0, 20.0, 20.0, Color::rgb(255, 0, 0));
    a.styles.position = Position::Absolute;
    a.styles.z_auto = false;
    a.styles.z_index = 5;
    let b = bg_box("div", 0.0, 0.0, 20.0, 20.0, Color::rgb(0, 0, 255));
    root.children = vec![a, b];
    let mut fb = Framebuffer::new(50, 50);
    render(&tree(root), &mut fb, 0.0).unwrap();
    check!("z-index above", fb.get_pixel(10, 10) == 0xFFFF0000);
    // test_pattern
    let mut fb = Framebuffer::new(400, 300);
    test_pattern(&mut fb);
    check!("test pattern rects", fb.get_pixel(60, 60) == 0xFFFF0000
        && fb.get_pixel(160, 160) == 0xFF0000FF);
    // Finding: render never errors (BrowserError dead in this file).
    let empty = tree(LayoutBox::new("html", 0.0, 0.0));
    let mut fb = Framebuffer::new(1, 1);
    check!("render empty ok finding", render(&empty, &mut fb, 0.0).is_ok());

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
