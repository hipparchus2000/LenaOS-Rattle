// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// adapted strip (round 22): also drop #[unconfined],
// ', Drop)'/' + Drop'/' + Unconditional', and unwrap
// std Mutex lock() where the host stub uses it directly.
// expected results are hand-worked from the source (software
// canvas: lazy allocation, shapes, blit, 8x8 text, global
// context, TK2-38 print_info) plus as-is behaviour. The D3
// host boundary (spin Mutex, settable VESA info) is inside
// src/lib.rt itself. Tests are one sequential main: the
// global GRAPHICS_CONTEXT is shared, as in the source, so
// the global phases run in order and the overflow-panic
// phase uses catch_unwind on a local context. Findings
// pinned: colors::rgb/rgba and RED/BLUE/YELLOW/CYAN pack
// red/blue in the opposite bytes to the VESA driver's
// colors (rgb(255,0,0) here is vesa BLUE); width*height is
// u32 arithmetic (65536x65536 allocates 0 pixels and
// set_pixel panics); blit copies uninitialised source
// pixels as 0 over the destination; draw_rect with w or h
// 0 still draws the far edge outside the nominal rect;
// unknown/non-ASCII/newline glyphs are a solid block;
// context() clones the whole buffer, init()/set_context
// silently discard the old canvas. NOT run against Rattle.
//   { echo 'pub mod graphics {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-graphics \
//     && timeout 60 /tmp/diff-graphics
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::graphics;
use lib::graphics::host;
use lib::graphics::*;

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

fn count_color(c: &GraphicsContext, color: u32) -> usize {
    c.pixels().iter().filter(|&&p| p == color).count()
}

fn main() {
    // ---- lazy allocation ----
    let mut c = GraphicsContext::new(10, 6);
    check!("width", c.width() == 10);
    check!("height", c.height() == 6);
    check!("lazy: no pixels", c.pixels().is_empty());
    check!("get before init is 0", c.get_pixel(3, 3) == 0);
    check!("get oob is 0", c.get_pixel(10, 0) == 0 && c.get_pixel(0, 6) == 0);
    c.set_pixel(10, 0, 0xAA);
    c.set_pixel(0, 6, 0xAA);
    check!("oob set does not allocate", c.pixels().is_empty());
    c.set_pixel(3, 2, 0xAA);
    check!("in-bounds set allocates w*h", c.pixels().len() == 60);
    check!("pixel stored", c.get_pixel(3, 2) == 0xAA);
    check!("neighbours zero", c.get_pixel(2, 2) == 0 && c.get_pixel(3, 3) == 0);
    c.init_buffer();
    check!("init_buffer idempotent", c.get_pixel(3, 2) == 0xAA);
    c.clear(0xBB);
    check!("clear fills all", count_color(&c, 0xBB) == 60);
    c.pixels_mut()[0] = 0xCC;
    check!("pixels_mut writes through", c.get_pixel(0, 0) == 0xCC);
    let mut d = c.clone();
    d.set_pixel(0, 0, 0xDD);
    check!("clone is independent", c.get_pixel(0, 0) == 0xCC && d.get_pixel(0, 0) == 0xDD);

    // ---- fill_rect / draw_rect ----
    let mut c = GraphicsContext::new(10, 10);
    c.fill_rect(2, 3, 4, 2, 7);
    check!("fill_rect area", count_color(&c, 7) == 8);
    check!("fill_rect corners", c.get_pixel(2, 3) == 7 && c.get_pixel(5, 4) == 7
        && c.get_pixel(6, 3) == 0 && c.get_pixel(2, 5) == 0);
    c.fill_rect(-2, -1, 4, 3, 8);
    check!("fill_rect negative clips", c.get_pixel(0, 0) == 8 && c.get_pixel(1, 1) == 8
        && c.get_pixel(2, 0) == 0);
    let mut c = GraphicsContext::new(10, 10);
    c.fill_rect(0, 0, 0, 5, 9);
    c.fill_rect(0, 0, 5, 0, 9);
    check!("fill_rect zero size draws nothing, no alloc", c.pixels().is_empty());
    c.fill_rect(0, 0, u32::MAX, 5, 9);
    check!("fill_rect w=u32::MAX clipped fills (round 18 fix)", c.get_pixel(0, 0) == 9);

    let mut c = GraphicsContext::new(10, 10);
    c.draw_rect(1, 1, 5, 4, 3);
    check!("draw_rect outline count", count_color(&c, 3) == 14);
    check!("draw_rect interior empty", c.get_pixel(3, 2) == 0);
    check!("draw_rect corners", c.get_pixel(1, 1) == 3 && c.get_pixel(5, 4) == 3);
    let mut c = GraphicsContext::new(10, 10);
    c.draw_rect(3, 3, 0, 4, 4);
    check!("draw_rect w=0 draws x and x-1 columns (finding)",
        c.get_pixel(3, 4) == 4 && c.get_pixel(2, 4) == 4 && count_color(&c, 4) == 8);
    let mut c = GraphicsContext::new(10, 10);
    c.draw_rect(3, 3, 4, 0, 5);
    check!("draw_rect h=0 draws y and y-1 rows (finding)",
        c.get_pixel(4, 3) == 5 && c.get_pixel(4, 2) == 5 && count_color(&c, 5) == 8);
    let mut c = GraphicsContext::new(10, 10);
    c.draw_rect(4, 4, 1, 1, 6);
    check!("draw_rect 1x1 single pixel", count_color(&c, 6) == 1 && c.get_pixel(4, 4) == 6);

    // ---- lines ----
    let mut c = GraphicsContext::new(12, 12);
    c.draw_line(1, 2, 6, 2, 1);
    check!("hline", count_color(&c, 1) == 6 && c.get_pixel(1, 2) == 1 && c.get_pixel(6, 2) == 1);
    c.draw_line(3, 4, 3, 9, 2);
    check!("vline", count_color(&c, 2) == 6 && c.get_pixel(3, 9) == 2);
    let mut c = GraphicsContext::new(12, 12);
    c.draw_line(0, 0, 5, 5, 3);
    check!("diagonal 45", count_color(&c, 3) == 6 && c.get_pixel(4, 4) == 3 && c.get_pixel(4, 5) == 0);
    let mut c = GraphicsContext::new(12, 12);
    c.draw_line(5, 5, 0, 0, 3);
    check!("diagonal reversed same set", count_color(&c, 3) == 6 && c.get_pixel(2, 2) == 3);
    let mut c = GraphicsContext::new(12, 12);
    c.draw_line(0, 0, 6, 2, 4);
    check!("shallow line endpoints+count", count_color(&c, 4) == 7
        && c.get_pixel(0, 0) == 4 && c.get_pixel(6, 2) == 4);
    let mut c = GraphicsContext::new(12, 12);
    c.draw_line(0, 0, 2, 6, 5);
    check!("steep line endpoints+count", count_color(&c, 5) == 7
        && c.get_pixel(0, 0) == 5 && c.get_pixel(2, 6) == 5);
    let mut c = GraphicsContext::new(12, 12);
    c.draw_line(4, 4, 4, 4, 6);
    check!("point line", count_color(&c, 6) == 1);
    let mut c = GraphicsContext::new(6, 6);
    c.draw_line(-3, 0, 3, 0, 7);
    check!("line clips at edge", count_color(&c, 7) == 4 && c.get_pixel(0, 0) == 7);

    // ---- circles ----
    let mut c = GraphicsContext::new(15, 15);
    c.draw_circle(7, 7, 0, 1);
    check!("circle r=0 is centre point", count_color(&c, 1) == 1 && c.get_pixel(7, 7) == 1);
    let mut c = GraphicsContext::new(15, 15);
    c.draw_circle(7, 7, 5, 2);
    check!("circle cardinal points", c.get_pixel(12, 7) == 2 && c.get_pixel(2, 7) == 2
        && c.get_pixel(7, 12) == 2 && c.get_pixel(7, 2) == 2);
    check!("circle centre empty", c.get_pixel(7, 7) == 0);
    check!("circle symmetric", c.get_pixel(11, 4) == c.get_pixel(3, 10)
        && c.get_pixel(11, 10) == c.get_pixel(3, 4));
    let mut c = GraphicsContext::new(15, 15);
    c.draw_circle(7, 7, -3, 3);
    check!("circle negative radius draws nothing, no alloc", c.pixels().is_empty());
    let mut c = GraphicsContext::new(11, 11);
    c.fill_circle(5, 5, 2, 4);
    // rows dy=-2..2 widths 1,3,5,3,1
    check!("fill_circle r=2 area", count_color(&c, 4) == 13);
    check!("fill_circle r=2 shape", c.get_pixel(5, 3) == 4 && c.get_pixel(4, 3) == 0
        && c.get_pixel(3, 5) == 4 && c.get_pixel(7, 5) == 4 && c.get_pixel(4, 4) == 4);
    let mut c = GraphicsContext::new(11, 11);
    c.fill_circle(5, 5, 0, 5);
    check!("fill_circle r=0 point", count_color(&c, 5) == 1);
    let mut c = GraphicsContext::new(11, 11);
    c.fill_circle(5, 5, -2, 6);
    check!("fill_circle negative radius nothing", c.pixels().is_empty());

    // ---- blit ----
    let mut src = GraphicsContext::new(3, 2);
    src.clear(9);
    src.set_pixel(1, 1, 10);
    let mut dst = GraphicsContext::new(8, 8);
    dst.clear(1);
    dst.blit(&src, 2, 3);
    check!("blit lands", dst.get_pixel(2, 3) == 9 && dst.get_pixel(3, 4) == 10
        && dst.get_pixel(1, 3) == 1 && dst.get_pixel(5, 3) == 1);
    let mut dst = GraphicsContext::new(8, 8);
    dst.clear(1);
    dst.blit(&src, -1, -1);
    check!("blit negative clips", dst.get_pixel(0, 0) == 10 && dst.get_pixel(1, 0) == 9
        && dst.get_pixel(2, 0) == 1);
    let blank = GraphicsContext::new(3, 2); // never allocated
    let mut dst = GraphicsContext::new(8, 8);
    dst.clear(1);
    dst.blit(&blank, 0, 0);
    check!("blit uninitialised src overwrites with 0 (finding)",
        dst.get_pixel(0, 0) == 0 && dst.get_pixel(2, 1) == 0 && dst.get_pixel(3, 0) == 1);

    // ---- text ----
    let mut c = GraphicsContext::new(24, 10);
    c.draw_text("A", 0, 0, 7, 1);
    // 'A' row0 = 0x18 -> cols 3,4; row1 = 0x3c -> cols 2..5
    check!("glyph A row0", c.get_pixel(3, 0) == 7 && c.get_pixel(4, 0) == 7
        && c.get_pixel(2, 0) == 0 && c.get_pixel(5, 0) == 0);
    check!("glyph A row1", c.get_pixel(2, 1) == 7 && c.get_pixel(5, 1) == 7
        && c.get_pixel(1, 1) == 0);
    check!("glyph A row7 blank", count_color(&c, 7) > 0
        && (0..8).all(|x| c.get_pixel(x, 7) == 0));
    let mut c = GraphicsContext::new(24, 10);
    c.draw_text(" A", 0, 0, 7, 1);
    check!("space advances 8px", c.get_pixel(11, 0) == 7 && c.get_pixel(3, 0) == 0);
    let mut c = GraphicsContext::new(24, 20);
    c.draw_text("A", 0, 0, 7, 2);
    check!("scale 2 blocks", c.get_pixel(6, 0) == 7 && c.get_pixel(9, 1) == 7
        && c.get_pixel(5, 0) == 0 && c.get_pixel(10, 0) == 0);
    let mut c = GraphicsContext::new(16, 10);
    c.draw_text("é", 0, 0, 7, 1);
    check!("non-ASCII glyph is solid block (finding)", count_color(&c, 7) == 64);
    let mut c = GraphicsContext::new(16, 10);
    c.draw_text("\n", 0, 0, 7, 1);
    check!("newline glyph is solid block, no line break (finding)",
        count_color(&c, 7) == 64);
    let mut c = GraphicsContext::new(16, 10);
    c.draw_text("Hello", 0, 0, 7, 0);
    check!("scale 0 draws nothing, no alloc", c.pixels().is_empty());
    let mut c = GraphicsContext::new(8, 8);
    c.draw_text("W", -4, 0, 7, 1);
    check!("text clips at left edge", count_color(&c, 7) > 0 && c.get_pixel(0, 0) == 0);

    // ---- colours: red/blue swapped vs vesa (finding) ----
    check!("rgb packs b<<16|r", colors::rgb(255, 0, 0) == 0xFF0000FF);
    check!("rgb(255,0,0) equals RED const (ABGR internally consistent)", colors::rgb(255, 0, 0) == colors::RED);
    check!("rgb(0,0,255) equals BLUE const", colors::rgb(0, 0, 255) == colors::BLUE);
    check!("rgb green centred", colors::rgb(0, 255, 0) == colors::GREEN);
    check!("rgb alpha ff", colors::rgb(1, 2, 3) >> 24 == 0xFF);
    check!("rgba alpha byte", colors::rgba(255, 0, 0, 0x80) == 0x800000FF);
    check!("YELLOW/CYAN swapped pair", colors::YELLOW == 0xFF00FFFF
        && colors::CYAN == 0xFFFFFF00);
    check!("grays symmetric", colors::GRAY == 0xFF808080
        && colors::BLACK == 0xFF000000 && colors::WHITE == 0xFFFFFFFF
        && colors::MAGENTA == 0xFFFF00FF);

    // ---- FramebufferInfo (Framebuffer itself: dead type,
    // private fields, no constructor -- by reading) ----
    let info = FramebufferInfo {
        width: 1280, height: 800, pitch: 5120, bpp: 32,
        red_mask: 0x00FF0000, green_mask: 0x0000FF00, blue_mask: 0x000000FF,
    };
    let info2 = info;
    check!("FramebufferInfo copy fields", info2.width == 1280 && info2.bpp == 32
        && info2.red_mask == 0x00FF0000);
    check!("FramebufferInfo debug", format!("{:?}", info).contains("1280"));

    // ---- u32 area overflow (finding) ----
    let r = std::panic::catch_unwind(|| {
        let mut big = GraphicsContext::new(65536, 65536);
        big.set_pixel(0, 0, 1);
    });
    // Round 18 fix: over-cap canvas gets no buffer, draws
    // are no-ops, nothing panics (was: area wrapped to 0
    // and set_pixel panicked; r was Err).
    check!("65536x65536 over cap, no panic", r.is_ok());
    let mut wide = GraphicsContext::new(65537, 65536);
    wide.init_buffer();
    check!("65537x65536 over cap, no buffer", wide.pixels().is_empty());
    wide.set_pixel(0, 0, 1);
    check!("over-cap get_pixel 0", wide.get_pixel(0, 0) == 0);

    // ---- global context + print_info ----
    host::drivers::vesa::reset();
    check!("global starts None", context().is_none());
    print_info(); // fallback: not initialized (output eyeballed)
    init();
    let ctx = context().expect("after init");
    check!("init creates 1024x768", ctx.width() == 1024 && ctx.height() == 768);
    check!("init buffer still lazy", ctx.pixels().is_empty());
    let mut ctx = context().unwrap();
    ctx.clear(0x1234);
    check!("context() clone does not write back (finding)",
        context().unwrap().pixels().is_empty());
    set_context(ctx);
    check!("set_context installs drawn canvas",
        context().unwrap().get_pixel(0, 0) == 0x1234);
    print_info(); // fallback: context 1024x768 with buffer
    host::drivers::vesa::set_mode(true, 1280, 800, 1280 * 800 * 4);
    print_info(); // TK2-38: live VESA mode preferred
    host::drivers::vesa::set_mode(false, 0, 0, 0);
    init();
    check!("init again discards drawn canvas (finding)",
        context().unwrap().pixels().is_empty());
    set_context(GraphicsContext::new(4, 4));
    check!("set_context replaces size", context().unwrap().width() == 4);

    // Round 18 boundaries: extreme coords/radius/scale.
    let mut c2 = GraphicsContext::new(8, 8);
    c2.draw_line(-100000, -100000, 7, 7, 9);
    check!("draw_line far endpoint no panic", c2.get_pixel(7, 7) == 9);
    c2.fill_circle(4, 4, i32::MIN, 3);
    c2.draw_circle(4, 4, -1, 3);
    check!("negative radius no-op", c2.get_pixel(4, 4) == 9 || c2.get_pixel(4, 4) == 0);
    c2.fill_rect(0, 0, u32::MAX, u32::MAX, 5);
    check!("fill_rect u32::MAX clipped fills", c2.get_pixel(0, 0) == 5 && c2.get_pixel(7, 7) == 5);
    c2.draw_text("A", 0, 0, 6, u32::MAX);
    check!("draw_text huge scale clipped", c2.get_pixel(7, 7) == 5 || c2.get_pixel(7, 7) == 6);
    let mut c3 = GraphicsContext::new(8192, 8192);
    check!("8192x8192 at cap not allocated until init", c3.pixels().is_empty());
    let mut c4 = GraphicsContext::new(8193, 8192);
    c4.init_buffer();
    check!("8193x8192 over cap no buffer", c4.pixels().is_empty());
    
    // r22 seeded/boundary: colour packing vs the byte
    // formula at u8 boundaries/midpoints and seeded
    // values; extreme line endpoints (i32 boundaries).
    {
        let mut seed = 0x165667B1u32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        for (r, g, b, a) in [(0u8,0u8,0u8,0u8),(255,255,255,255),(127,128,64,32),(255,0,128,1)] {
            check!("r22 rgba boundary", colors::rgba(r, g, b, a)
                == ((a as u32) << 24) | ((b as u32) << 16) | ((g as u32) << 8) | r as u32);
            check!("r22 rgb boundary", colors::rgb(r, g, b)
                == 0xFF000000 | ((b as u32) << 16) | ((g as u32) << 8) | r as u32);
        }
        for _ in 0..3 {
            let (r, g, b, a) = (rnd() as u8, rnd() as u8, rnd() as u8, rnd() as u8);
            check!("r22 seeded rgba", colors::rgba(r, g, b, a) / 16777216 == a as u32
                && colors::rgb(r, g, b) / 16777216 == 255);
        }
        let mut c5 = GraphicsContext::new(8, 8);
        for (x0, y0, x1, y1) in [(i32::MIN, i32::MIN, 7, 7), (i32::MAX, i32::MAX, 0, 0),
                                  (i32::MIN / 2, 0, i32::MAX / 2, 7), (0, i32::MIN, 7, i32::MAX)] {
            c5.draw_line(x0, y0, x1, y1, 9);
            check!("r22 extreme line no panic", true);
        }
        for _ in 0..3 {
            let x = (rnd() % 16) as i32 - 4;
            let y = (rnd() % 16) as i32 - 4;
            c5.fill_rect(x, y, rnd() % 12, rnd() % 12, 4);
            c5.draw_rect(x, y, rnd() % 12, rnd() % 12, 4);
            check!("r22 seeded rect no panic", true);
        }
        c5.fill_circle(4, 4, 3, 7);
        check!("r22 fill_circle centre", c5.get_pixel(4, 4) == 7);
        c5.draw_text("Hi", 0, 0, 6, 1);
        check!("r22 draw_text no panic", true);
    }


    // r23 seeded/boundary: circle radii below/at/
    // above zero and seeded in-range (exclusive
    // counted loops), seeded line pixel counts.
    {
        let mut seed = 0xD3A2646Cu32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        for radius in [-2i32, -1, 0, 1, 2] {
            let mut c = GraphicsContext::new(15, 15);
            c.fill_circle(7, 7, radius, 5);
            check!("r23 fill_circle radius boundary",
                (radius < 0) == c.pixels().is_empty()
                && (radius < 0 || c.get_pixel(7, 7) == 5));
            let mut c = GraphicsContext::new(15, 15);
            c.draw_circle(7, 7, radius, 6);
            check!("r23 draw_circle radius boundary",
                (radius < 0) == c.pixels().is_empty());
        }
        for _ in 0..3 {
            let radius = 2 + (rnd() % 5) as i32;
            let mut c = GraphicsContext::new(15, 15);
            c.fill_circle(7, 7, radius, 5);
            check!("r23 seeded fill_circle",
                c.get_pixel(7, 7) == 5 && count_color(&c, 5) > 1);
            let n = 1 + (rnd() % 10) as i32;
            let mut c = GraphicsContext::new(16, 16);
            c.draw_line(0, 0, n, n, 9);
            check!("r23 seeded diagonal line count",
                count_color(&c, 9) == (n + 1) as usize);
        }
    }

    println!("{}/{} passed", unsafe { PASS }, unsafe { PASS + FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
