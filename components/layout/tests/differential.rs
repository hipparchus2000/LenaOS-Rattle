// Differential vectors for src/lib.rt (layout slices 1-12,
// source lines 1-35048, the whole file). UNVERIFIED as Rattle; expected
// values are hand-computed from CSS rules as this engine
// implements them plus as-is finding pins (labelled
// FINDING): round_f32/rem_euclid_f32 edge rounding,
// parse_angle grad broken, quirks-mode substring logic,
// overflow propagation, caption-side not inherited,
// counter/content quirks, table fixup shapes, UA defaults,
// first-family-only monospace/Ahem, sizing_keyword quirks,
// degenerate image intrinsic sizes, canvas ratio default,
// NBSP collapse, MathML token tags missing, mroot index
// ignored. Geometry: calculate_layout (slice 3), block
// and vertical-writing layout (slice 4) and multi-column
// layout + margin-collapse/BFC helpers + text splitting/
// sanitisation (slice 5), inline fragmentation /
// line breaking (slice 6) and flex layout + baselines +
// natural height (slice 7) are real, so in-flow block
// children stack, floats/clearance place, BFCs contain
// floats, empty/collapse-through margins collapse,
// multicol fragments content into columns, and
// horizontal inline runs wrap/align/fragment decorated
// spans, and flex items grow/shrink/wrap/align incl.
// baseline alignment (coordinates parent-relative: body
// at x=8,y=8 under its UA margin inside the root BFC).
// layout_grid itself (23845-27503, slice 9) is real, so
// grid items are placed/sized/aligned; slice 10
// (27506-30785) adds lane track sizing, lanes intrinsic
// width and the subgrid helpers, so subgrid items
// inherit parent tracks in layout and intrinsic sizing;
// slice 11 (30787-33602) adds the remaining lanes
// placement helpers and layout_grid_lanes, completing
// the grid programme -- masonry placement, fit-tolerance,
// dense packing, track/fill-reverse and row lanes all
// compute; slice 12 (33603-35048) adds table layout +
// collapsing borders + MathML layout, completing the
// layout programme -- no D3 stubs remain. Font metrics
// are the D2 boundary (0.525em per char; slice 6 adds
// atom_class/visual_atom_order boundary stubs over the
// common ranges), so measurement/line-breaking vectors
// pin arithmetic against that boundary, not real glyph
// advances or real bidi tables. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//     src/lib.rt | sed -E 's/, Drop\)/)/g; s/\(Drop, /(/g; s/ \+ Drop//g; \
//     s/ \+ Unconditional//g; s/self\.0\.lock\(\)/self.0.lock().unwrap()/g' \
//     > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on \
//     tests/differential.rs -o /tmp/diff-layout \
//     && timeout 60 /tmp/diff-layout
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::css::{Document, Element, Node, StylesheetRef};
use lib::*;

static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check {
    ($name:expr, $cond:expr) => {
        if $cond {
            unsafe { PASS += 1 }
        } else {
            unsafe { FAIL += 1 }
            println!("FAIL {}", $name);
        }
    };
}

// ---- independent fixture helpers ----
fn el(tag: &str, attrs: &[(&str, &str)], kids: Vec<Node>) -> Element {
    let mut e = Element::new(tag);
    e.attributes = attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    e.children = kids;
    e
}
fn txt(s: &str) -> Node {
    Node::Text(s.to_string())
}
fn doc(css: &str, body: Vec<Node>) -> Document {
    Document {
        doctype: Some("DOCTYPE html".into()),
        root: el("html", &[], vec![Node::Element(el("body", &[], body))]),
        stylesheets: vec![StylesheetRef { href: None, content: css.into() }],
        fetched_images: vec![],
    }
}
fn find<'a>(b: &'a LayoutBox, tag: &str) -> Option<&'a LayoutBox> {
    if b.tag == tag {
        return Some(b);
    }
    for c in &b.children {
        if let Some(x) = find(c, tag) {
            return Some(x);
        }
    }
    None
}
fn texts(b: &LayoutBox, out: &mut Vec<String>) {
    if let Some(t) = &b.text {
        out.push(t.clone());
    }
    for c in &b.children {
        texts(c, out);
    }
}
fn tree(css: &str, body: Vec<Node>) -> LayoutTree {
    layout(&doc(css, body), 800, 600).unwrap()
}
/// Computed styles of a lone <div> under the given sheet.
fn styled(css: &str) -> LayoutStyles {
    let t = tree(css, vec![Node::Element(el("div", &[], vec![txt("x")]))]);
    find(&t.root, "div").unwrap().styles.clone()
}
fn content_texts(css: &str, attrs: &[(&str, &str)]) -> Vec<String> {
    let t = tree(css, vec![Node::Element(el("p", attrs, vec![txt("body")]))]);
    let mut v = Vec::new();
    texts(&t.root, &mut v);
    v
}
fn rgba(c: Option<Color>) -> Option<(u8, u8, u8, u8)> {
    c.map(|c| (c.r, c.g, c.b, c.a))
}

fn main() {
    // ---- float helpers ----
    check!("trunc", trunc_f32(1.9) == 1.0 && trunc_f32(-1.9) == -1.0);
    check!("trunc-signed-zero",
        trunc_f32(-0.999).to_bits() == 0x8000_0000 && trunc_f32(0.999) == 0.0);
    check!("trunc-subnormal", trunc_f32(-1e-45).to_bits() == 0x8000_0000);
    check!("trunc-inf-nan", trunc_f32(f32::INFINITY).is_infinite() && trunc_f32(f32::NAN).is_nan());
    check!("floor-ceil", floor_f32(-1.1) == -2.0 && ceil_f32(-1.9) == -1.0
        && floor_f32(1.9) == 1.0 && ceil_f32(0.1) == 1.0);
    check!("ceil-neg-zero", ceil_f32(-0.1).to_bits() == 0x8000_0000);
    check!("round-halves", round_f32(0.5) == 1.0 && round_f32(-0.5) == -1.0
        && round_f32(2.5) == 3.0 && round_f32(-2.5) == -3.0);
    // FINDING: x+0.5 in f32 rounds the largest f32 below 0.5 up.
    check!("round-below-half-finding", round_f32(f32::from_bits(0x3eff_ffff)) == 1.0);
    check!("round-large-int-finding", round_f32(16777215.0) == 16777216.0);
    check!("rem-euclid", rem_euclid_f32(5.0, 3.0) == 2.0 && rem_euclid_f32(-5.0, 3.0) == 1.0
        && rem_euclid_f32(5.0, -3.0) == 2.0 && rem_euclid_f32(-5.0, -3.0) == 1.0);
    // Round 37 shaping: frem by zero saturates to 0, not NaN.
    check!("rem-euclid-zero-divisor", rem_euclid_f32(5.0, 0.0) == 0.0
        && rem_euclid_f32(f32::NAN, 3.0).is_finite());
    check!("round-inf-nan-clamp", round_f32(f32::INFINITY) == 1.0e18
        && round_f32(f32::NAN).is_finite());
    // FINDING: result can equal |y|.
    check!("rem-euclid-eq-divisor-finding", rem_euclid_f32(-1.0, 33554432.0) == 33554432.0);

    // ---- defaults ----
    let s = LayoutStyles::default();
    check!("styles-default", s.display == BoxType::Block && s.position == Position::Static
        && s.font_size == 16.0 && s.font_weight == FontWeight::Normal
        && rgba(s.color) == Some((0, 0, 0, 255)) && s.background_color.is_none()
        && s.margin == ["0", "0", "0", "0"] && s.opacity == 1.0 && s.z_auto
        && s.flex_grow == 0.0 && s.flex_shrink == 1.0 && s.order == 0
        && s.text_align == TextAlign::Start && s.white_space == WhiteSpace::Normal);
    check!("transform-identity", s.transform.is_identity() && s.transform.sx == 1.0
        && s.transform.origin_x == 0.5);
    // FINDING: derived Transform::default is not identity.
    check!("transform-default-finding", !Transform::default().is_identity()
        && Transform::default().sx == 0.0);
    let e = Edge::uniform(3.0);
    check!("edge-uniform", e.top == 3.0 && e.horizontal() == 6.0 && e.vertical() == 6.0);
    check!("color-ctors", rgba(Some(Color::white())) == Some((255, 255, 255, 255))
        && rgba(Some(Color::gray())) == Some((128, 128, 128, 255)));

    // ---- parse_color / parse_angle / urls ----
    check!("parse-color-hex", rgba(parse_color("#0f08")) == Some((0, 255, 0, 136)));
    check!("parse-color-name", rgba(parse_color("rebeccapurple")) == Some((102, 51, 153, 255)));
    check!("parse-color-bad", parse_color("banana").is_none());
    check!("parse-angle", parse_angle("90deg") == 90.0 && parse_angle("0.5turn") == 180.0
        && parse_angle("banana") == 0.0);
    // FINDING: grad suffix is shadowed by rad ("100grad" -> "100g").
    check!("parse-angle-grad-finding", parse_angle("100grad") == 0.0);
    check!("extract-urls",
        extract_css_urls("a{background:url( x.png )} b{background:URL('y.jpg')} \
                          c{background:url(data:image/png;base64,AA)} d{background:url(x.png)}")
            == vec!["x.png".to_string(), "y.jpg".to_string()]);

    // ---- background image registry ----
    clear_background_images();
    check!("registry-empty", !background_image_attempted("x.png"));
    register_background_image("x.png", None);
    check!("registry-none-recorded", background_image_attempted("x.png"));
    clear_background_images();
    check!("registry-cleared", !background_image_attempted("x.png"));

    // ---- layout() entry: styled tree; block + inline
    // geometry real (slices 4-6) ----
    let t = tree("div{color:#f00;font-size:20px;width:50%} p{margin:1px 2px}",
        vec![Node::Element(el("div", &[], vec![txt("hi "),
            Node::Element(el("p", &[], vec![txt("para")]))]))]);
    check!("layout-viewport", t.viewport_width == 800.0 && t.viewport_height == 600.0);
    let div = find(&t.root, "div").unwrap();
    check!("layout-div-styles", rgba(div.styles.color) == Some((255, 0, 0, 255))
        && div.styles.font_size == 20.0 && div.styles.width.as_deref() == Some("50%"));
    // Slice 6: inline runs real -- div is one 24px line
    // (20px font) + p (1px margins + 24px line) = 49; root
    // BFC height adds body's 8px UA margins = 65.
    check!("layout-root-geometry-block", div.width == 392.0 && div.height == 49.0
        && t.root.width == 800.0 && t.root.height == 65.0
        && find(&t.root, "body").unwrap().width == 784.0);
    let p = find(&t.root, "p").unwrap();
    check!("layout-inheritance", p.styles.font_size == 20.0
        && rgba(p.styles.color) == Some((255, 0, 0, 255))
        && p.styles.margin == ["1px", "2px", "1px", "2px"]);
    check!("layout-body-ua-margin",
        find(&t.root, "body").unwrap().styles.margin == ["8px", "8px", "8px", "8px"]);
    check!("layout-root-flow-root", t.root.styles.flow_root);
    // Inline flattening: text boxes carry parent tag/path;
    // slice 5 split_text_children splits "hi " into atoms.
    check!("layout-text-box", div.children[0].text.as_deref() == Some("hi")
        && div.children[1].text.as_deref() == Some(" ")
        && div.children[0].tag == "div");
    // display:none subtree dropped; inline style wins.
    let t = tree("div{font-size:2em} .gone{display:none}",
        vec![Node::Element(el("div", &[("style", "width:10px")],
            vec![txt("x"), Node::Element(el("span", &[("class", "gone")], vec![txt("y")]))]))]);
    let div = find(&t.root, "div").unwrap();
    check!("layout-display-none-dropped", div.children.len() == 1
        && div.styles.width.as_deref() == Some("10px") && div.styles.font_size == 32.0);
    // Overflow propagation: root hidden -> visible, body kept;
    // root visible -> body scroll erased to visible.
    let t = tree("html{overflow:hidden} body{overflow:scroll}", vec![txt("x")]);
    check!("overflow-prop-hidden", t.root.styles.overflow_x == Overflow::Visible
        && find(&t.root, "body").unwrap().styles.overflow_x == Overflow::Scroll);
    let t = tree("body{overflow:scroll}", vec![txt("x")]);
    check!("overflow-prop-visible-erases",
        find(&t.root, "body").unwrap().styles.overflow_x == Overflow::Visible);

    // ---- counters / content / quotes ----
    let t = tree("ol{counter-reset:item} li{counter-increment:item} \
                  li::before{content:counter(item, upper-roman) '. '}",
        vec![Node::Element(el("ol", &[], vec![
            Node::Element(el("li", &[], vec![txt("a")])),
            Node::Element(el("li", &[], vec![txt("b")])),
            Node::Element(el("li", &[], vec![txt("c")]))]))]);
    let mut v = Vec::new();
    texts(&t.root, &mut v);
    check!("counter-roman-content", v == vec!["I.", " ", "a", "II.", " ", "b", "III.", " ", "c"]);
    for (style, want) in [("decimal", "26"), ("lower-alpha", "z"), ("upper-roman", "XXVI"),
        ("lower-greek", "αβ"), ("cjk-decimal", "二六"), ("hiragana", "は"),
        ("disc", "•"), ("Decimal", "26"), ("symbols(cyclic 'a' 'b')", "b")] {
        let v = content_texts(
            &format!("p{{counter-reset:c 26}} p::before{{content:counter(c, {})}}", style), &[]);
        check!(&format!("counter-style-{}", style), v.first().map(|s| s.as_str()) == Some(want));
    }
    // FINDING: counter style "none" yields empty content text.
    check!("counter-none-finding",
        content_texts("p{counter-reset:c 5} p::before{content:counter(c, none)}", &[])
            == vec!["body"]);
    check!("content-attr", content_texts(
        "p::before{content:attr(title)} p::after{content:attr(missing, 'fb')}",
        &[("title", "Hi")]) == vec!["Hi", "body", "fb"]);
    check!("content-none-normal",
        content_texts("p::before{content:none} p::after{content:normal}", &[]) == vec!["body"]);
    // FINDING: unknown content still generates an (empty) pseudo box.
    check!("content-unknown-finding",
        content_texts("p::before{content:foo} p::after{content:url(x.png)}", &[]) == vec!["body"]);
    check!("content-quotes", content_texts(
        "p::before{content:open-quote} p::after{content:close-quote}", &[])
        == vec!["“", "body", "”"]);
    check!("content-quotes-custom", content_texts(
        "p{quotes:'<' '>' '<<' '>>'} p::before{content:open-quote open-quote} \
         p::after{content:close-quote close-quote}", &[]) == vec!["<<<", "body", ">>>"]);
    // Nested counters() with separator.
    let t = tree("div{counter-reset:c} span{counter-increment:c} \
                  span::before{content:counters(c,'.') ' '}",
        vec![Node::Element(el("div", &[], vec![
            Node::Element(el("span", &[], vec![txt("a")])),
            Node::Element(el("span", &[], vec![txt("b")]))]))]);
    let mut v = Vec::new();
    texts(&t.root, &mut v);
    check!("counters-nested", v == vec!["1", " ", "a", "2", " ", "b"]);

    // ---- first-letter ----
    let t = tree("p::first-letter{font-size:32px;color:red}",
        vec![Node::Element(el("p", &[], vec![txt("Hello world")]))]);
    let p = find(&t.root, "p").unwrap();
    // Slice 5: remainder split into word/space atoms.
    check!("first-letter", p.children.len() == 4
        && p.children[0].text.as_deref() == Some("H")
        && p.children[0].styles.font_size == 32.0
        && rgba(p.children[0].styles.color) == Some((255, 0, 0, 255))
        && p.children[1].text.as_deref() == Some("ello")
        && p.children[3].text.as_deref() == Some("world"));

    // ---- list markers ----
    let t = tree("", vec![
        Node::Element(el("ol", &[("reversed", ""), ("start", "5")], vec![
            Node::Element(el("li", &[], vec![txt("a")])),
            Node::Element(el("li", &[("value", "2")], vec![txt("b")])),
            Node::Element(el("li", &[], vec![txt("c")]))])),
        Node::Element(el("ul", &[], vec![Node::Element(el("li", &[], vec![txt("u")]))]))]);
    let ol = find(&t.root, "ol").unwrap();
    let markers: Vec<Option<ListMarker>> =
        ol.children.iter().map(|c| c.list_marker.clone()).collect();
    check!("markers-reversed-value", markers == vec![
        Some(ListMarker::Text("5.".into(), Some(Color::black()))),
        Some(ListMarker::Text("2.".into(), Some(Color::black()))),
        Some(ListMarker::Text("1.".into(), Some(Color::black())))]);
    check!("marker-padding-rewrite", ol.children[0].styles.padding[3] == "18px");
    check!("marker-bullet",
        find(&t.root, "ul").unwrap().children[0].list_marker == Some(ListMarker::Bullet));

    // ---- controls / svg / img ----
    let t = tree("", vec![
        Node::Element(el("input", &[("type", "CHECKBOX"), ("checked", "false"),
            ("value", "v")], vec![txt("ignored")])),
        Node::Element(el("select", &[("value", "attr")], vec![
            Node::Element(el("option", &[("label", ""), ("selected", "")], vec![txt("A")])),
            Node::Element(el("option", &[("selected", "")], vec![txt("B")]))])),
        Node::Element(el("textarea", &[("value", "")], vec![txt("hello")]))]);
    let input = find(&t.root, "input").unwrap();
    check!("control-input", input.children.is_empty()
        && input.control.as_ref().map(|c| (c.kind.as_str(), c.checked))
            == Some(("checkbox", true)));
    let select = find(&t.root, "select").unwrap();
    check!("control-select", select.control.as_ref().map(|c| c.value.as_str()) == Some("B")
        && select.control.as_ref().map(|c| c.options.clone())
            == Some(vec!["".to_string(), "B".to_string()]));
    check!("control-textarea-value-wins",
        find(&t.root, "textarea").unwrap().control.as_ref().map(|c| c.value.as_str())
            == Some(""));
    let t = tree("rect{fill:red}", vec![Node::Element(el("svg",
        &[("width", "100"), ("height", "50")],
        vec![Node::Element(el("rect", &[("x", "1")], vec![]))]))]);
    let svg = find(&t.root, "svg").unwrap();
    check!("svg-tree", svg.styles.width.as_deref() == Some("100px")
        && svg.svg.as_ref().map(|s| s.children.len()) == Some(1)
        && svg.svg.as_ref().map(|s| s.children[0].styles.clone())
            == Some(vec![("fill".to_string(), "red".to_string())]));
    let t = tree("", vec![Node::Element(el("img", &[("alt", "cat")], vec![]))]);
    check!("img-alt", find(&t.root, "img").unwrap().children.len() == 1);

    // ---- table fixup ----
    let t = tree("", vec![Node::Element(el("div", &[], vec![
        Node::Element(el("td", &[], vec![txt("A")])),
        Node::Element(el("td", &[], vec![txt("B")]))]))]);
    let div = find(&t.root, "div").unwrap();
    check!("table-fixup-stray-cells", div.children.len() == 1
        && div.children[0].box_type == BoxType::Table
        && div.children[0].children[0].tag == "tr"
        && div.children[0].children[0].children.len() == 2
        && div.children[0].children[0].children[0].styles.table_cell);
    let t = tree("", vec![Node::Element(el("table", &[], vec![
        txt("stray"), Node::Element(el("td", &[], vec![txt("cell")]))]))]);
    let table = find(&t.root, "table").unwrap();
    check!("table-fixup-stray-text", table.children.len() == 1
        && table.children[0].tag == "tr" && table.children[0].children.len() == 2);
    // FINDING: caption-side:bottom is not inherited by caption.
    let t = tree("table{caption-side:bottom}", vec![Node::Element(el("table", &[],
        vec![Node::Element(el("caption", &[], vec![txt("cap")]))]))]);
    check!("caption-side-not-inherited-finding",
        find(&t.root, "table").unwrap().styles.caption_bottom
            && !find(&t.root, "caption").unwrap().styles.caption_bottom);

    // ---- split block in inline ----
    let t = tree("span{padding:0 5px;background:red}",
        vec![Node::Element(el("div", &[], vec![Node::Element(el("span", &[],
            vec![txt("A"), Node::Element(el("div", &[], vec![txt("B")])), txt("C")]))]))]);
    let div = find(&t.root, "div").unwrap();
    check!("split-block-in-inline", div.children.len() == 3
        && div.children[0].box_type == BoxType::InlineBlock
        && div.children[0].styles.padding == ["0", "0", "0", "5px"]
        && div.children[1].tag == "div"
        && div.children[2].styles.padding == ["0", "5px", "0", "0"]);

    // ---- UA defaults / presentational attrs ----
    let t = tree("a{padding:0 1px}", vec![
        Node::Element(el("h1", &[], vec![txt("H")])),
        Node::Element(el("a", &[("href", "x")], vec![txt("L")])),
        Node::Element(el("button", &[], vec![txt("B")]))]);
    let h1 = find(&t.root, "h1").unwrap();
    check!("ua-h1", h1.styles.font_size == 32.0 && h1.styles.font_weight == FontWeight::Bold
        && h1.styles.margin == ["0.67em", "0", "0.67em", "0"]);
    let a = find(&t.root, "a").unwrap();
    check!("ua-link", rgba(a.styles.color) == Some((0, 0, 238, 255))
        && a.styles.text_underline);
    let button = find(&t.root, "button").unwrap();
    check!("ua-button", button.styles.border_radius.as_deref() == Some("3px")
        && rgba(button.styles.background_color) == Some((239, 239, 239, 255)));
    // FINDING: hidden="false" still hides (presence test).
    let t = tree("", vec![Node::Element(el("div", &[("hidden", "false")], vec![txt("gone")]))]);
    check!("hidden-presence-finding", find(&t.root, "div").is_none());
    // FINDING: width="10em" -> "10empx".
    let t = tree("", vec![Node::Element(el("img", &[("width", "10em")], vec![]))]);
    check!("attr-length-finding",
        find(&t.root, "img").unwrap().styles.width.as_deref() == Some("10empx"));

    // ---- style computation / value parsing ----
    let s = styled("div{display:flex;flex-direction:column-reverse;\
        justify-content:space-between;align-items:center;gap:4px 8px;flex-grow:2;order:3}");
    check!("style-flex", s.display == BoxType::Flex
        && s.flex_direction == FlexDirection::ColumnReverse
        && s.justify_content == Justify::SpaceBetween && s.align_items == Align::Center
        && s.row_gap.as_deref() == Some("4px") && s.column_gap.as_deref() == Some("8px")
        && s.flex_grow == 2.0 && s.order == 3);
    let s = styled("div{display:grid;grid-template-columns:1fr 2fr;grid-column:2 / span 3}");
    check!("style-grid", s.display == BoxType::Grid
        && s.grid_template_columns.as_deref() == Some("1fr 2fr")
        && s.grid_column_start.as_deref() == Some("2")
        && s.grid_column_end.as_deref() == Some("span 3"));
    let s = styled("div{position:absolute;top:5px;left:10%;z-index:7;opacity:0.5;\
        overflow:hidden auto;float:right;clear:both}");
    check!("style-position", s.position == Position::Absolute
        && s.top.as_deref() == Some("5px") && s.z_index == 7 && !s.z_auto
        && s.opacity == 0.5 && s.overflow_x == Overflow::Hidden
        && s.overflow_y == Overflow::Auto && s.float == Float::Right
        && s.clear == "both" && s.display == BoxType::Block);
    let s = styled("div{background:linear-gradient(to right, red 0%, blue 100%)}");
    check!("style-linear-gradient", s.background_layers.len() == 1
        && matches!(&s.background_layers[0].image, BgImage::Linear(g)
            if g.angle == 90.0 && g.stops.len() == 2 && !g.repeating
                && rgba(Some(g.from)) == Some((255, 0, 0, 255))
                && rgba(Some(g.to)) == Some((0, 0, 255, 255))));
    let s = styled("div{background:url(a.png) no-repeat center / cover, \
        radial-gradient(circle, red, blue)}");
    check!("style-bg-layers", s.background_layers.len() == 2
        && matches!(&s.background_layers[0].image, BgImage::Url(_, Some(u)) if u == "a.png")
        && s.background_layers[0].repeat == (BgRepeat::NoRepeat, BgRepeat::NoRepeat)
        && matches!(s.background_layers[0].size, BgSize::Cover)
        && matches!(&s.background_layers[1].image, BgImage::Radial(r) if r.stops.len() == 2));
    let s = styled("div{background:red}");
    check!("style-bg-colour", rgba(s.background_color) == Some((255, 0, 0, 255)));
    let s = styled("div{background:repeating-conic-gradient(from 45deg, \
        red 0deg 90deg, blue 90deg 180deg)}");
    check!("style-conic", matches!(&s.background_layers[0].image, BgImage::Conic(c)
        if c.from_angle == 45.0 && c.stops.len() == 4 && c.repeating));
    let s = styled("div{transform:translate(10px, 20%) rotate(45deg) scale(2, 3);\
        box-shadow:2px 3px 4px red inset}");
    check!("style-transform-shadow", s.transform.tx.as_deref() == Some("10px")
        && s.transform.ty.as_deref() == Some("20%") && s.transform.sx == 2.0
        && s.transform.sy == 3.0 && s.transform.rotate == 45.0
        && s.box_shadow.map(|sh| (sh.dx, sh.dy, sh.blur, sh.inset))
            == Some((2.0, 3.0, 4.0, true)));
    let s = styled("div{font-size:150%;line-height:1.5;letter-spacing:2px;\
        text-align:justify;white-space:pre-wrap;visibility:hidden}");
    check!("style-font", s.font_size == 24.0 && s.line_height_factor == Some(1.5)
        && s.letter_spacing == 2.0 && s.text_align == TextAlign::Justify
        && s.white_space == WhiteSpace::PreWrap && s.visibility_hidden);
    check!("style-font-keywords", styled("div{font-size:small}").font_size == 13.0
        && styled("div{font-size:xx-large}").font_size == 32.0
        && styled("div{font-weight:700}").font_weight == FontWeight::Bold);
    let s = styled("div{border:2px dashed rgb(1,2,3);border-radius:4px;\
        box-sizing:border-box}");
    check!("style-border", s.border_width == ["2px", "2px", "2px", "2px"]
        && s.border_style == ["dashed", "dashed", "dashed", "dashed"]
        && rgba(s.border_color[0]) == Some((1, 2, 3, 255))
        && s.border_radius.as_deref() == Some("4px") && s.box_sizing_border);
    let s = styled("div{direction:rtl;margin-inline-start:5px;\
        padding-block-end:7px;inline-size:30px}");
    check!("style-logical-rtl", s.direction_rtl && s.margin[1] == "5px"
        && s.padding[2] == "7px" && s.width.as_deref() == Some("30px"));
    let s = styled("div{writing-mode:vertical-rl;inline-size:30px;block-size:40px}");
    check!("style-logical-vertical", s.writing_mode == WritingMode::VerticalRl
        && s.width.as_deref() == Some("40px") && s.height.as_deref() == Some("30px"));
    let s = styled("div{display:flex;justify-content:safe center;\
        align-items:unsafe end;align-content:space-evenly}");
    check!("style-align-safe-unsafe", s.justify_content == Justify::Center
        && s.justify_content_safe && s.align_items == Align::End
        && !s.align_items_safe && s.align_content == Justify::SpaceEvenly);
    // FINDING: unknown justify/align keywords fall back, not ignored.
    let s = styled("div{justify-content:banana;align-items:banana;overflow:banana}");
    check!("style-align-bad-finding", s.justify_content == Justify::Start
        && s.align_items == Align::Stretch && s.overflow_x == Overflow::Visible);
    // Ahem ch rewrite (is_ahem_family real body, slice 2).
    let s = styled("div{font-family:Ahem;width:2ch;margin-left:1ch}");
    check!("style-ahem-ch", s.width.as_deref() == Some("2em") && s.margin[3] == "1em");
    // CSS-wide keywords.
    let s = styled("div{width:inherit;height:initial;color:unset}");
    check!("style-css-wide", s.width.is_none() && s.height.is_none()
        && rgba(s.color) == Some((0, 0, 0, 255)));

    // ---- more finding pins ----
    // FINDING: ::after box is tagged "::before" too.
    let t = tree("p::after{content:'!'}", vec![Node::Element(el("p", &[], vec![txt("x")]))]);
    check!("pseudo-after-tag-finding", find(&t.root, "::before").is_some()
        && find(&t.root, "::after").is_none());
    // FINDING: punctuation-only first text stops first-letter search.
    let t = tree("p::first-letter{font-size:32px}",
        vec![Node::Element(el("p", &[], vec![txt("..."), txt("Hello")]))]);
    check!("first-letter-punct-finding",
        find(&t.root, "p").unwrap().children.iter().all(|c| c.styles.font_size == 16.0));
    // FINDING: counter-reset with `none` anywhere discards the list.
    check!("counter-reset-none-finding", content_texts(
        "p{counter-reset:a 1 none b 2} p::before{content:counter(a) counter(b)}", &[])
        == vec!["00", "body"]);
    // Round 37 shaping: cjk-decimal at i32::MIN saturates
    // (saturating_abs) instead of panicking on abs overflow.
    check!("counter-cjk-min-saturates", content_texts(
        "p{counter-reset:c -2147483648} p::before{content:counter(c, cjk-decimal)}", &[])
        .iter().any(|t| t.starts_with('-') && t.chars().count() > 2));
    // Slice 8: named grid-column start synthesises its end
    // (grid_shorthand_end real); numeric/span/auto do not.
    let s = styled("div{display:grid;grid-column:main}");
    check!("grid-shorthand-end", s.grid_column_start.as_deref() == Some("main")
        && s.grid_column_end.as_deref() == Some("main")
        && styled("div{display:grid;grid-column:2}").grid_column_end.is_none()
        && styled("div{display:grid;grid-column:span 2}").grid_column_end.is_none());
    // Background longhands.
    let s = styled("div{background-image:linear-gradient(45deg, red, green 50%, blue);        background-repeat:repeat-x;background-position:right bottom;        background-size:50% auto}");
    check!("style-bg-longhands", s.background_layers.len() == 1
        && s.background_layers[0].repeat == (BgRepeat::Repeat, BgRepeat::NoRepeat)
        && matches!(s.background_layers[0].position,
            (BgPos::Fraction(x), BgPos::Fraction(y)) if x == 1.0 && y == 1.0));
    // Shadow: only first shadow kept; none -> None.
    let s = styled("div{box-shadow:1px 1px red, 5px 5px blue}");
    check!("style-shadow-first-only", s.box_shadow.map(|sh| sh.dx) == Some(1.0));
    check!("style-shadow-none", styled("div{box-shadow:none}").box_shadow.is_none());
    // text_content is public.
    check!("text-content", text_content(&el("div", &[],
        vec![txt("a"), Node::Element(el("span", &[], vec![txt("b")])), txt("c")])) == "abc");
    // is_ahem_family surface.
    check!("ahem-family-basic", is_ahem_family("Ahem, sans-serif")
        && !is_ahem_family("sans-serif"));

    // FINDING: transform functions do not compose; last wins.
    check!("transform-no-compose-finding",
        styled("div{transform:rotate(45deg) rotate(45deg)}").transform.rotate == 45.0);
    // FINDING: background size mode blindly consumes two tokens.
    let s = styled("div{background:url(a.png) center / 10px no-repeat}");
    check!("bg-size-consumes-repeat-finding",
        matches!(&s.background_layers[0].size,
            BgSize::Explicit(Some(w), Some(h)) if w == "10px" && h == "no-repeat")
            && s.background_layers[0].repeat == (BgRepeat::Repeat, BgRepeat::Repeat));
    // FINDING: radial prelude is greedy; "red circle" loses red.
    let s = styled("div{background:radial-gradient(red circle, blue)}");
    check!("radial-prelude-greedy-finding",
        matches!(&s.background_layers[0].image, BgImage::Radial(r)
            if r.stops.len() == 1 && rgba(Some(r.stops[0].color)) == Some((0, 0, 255, 255))));
    // FINDING: extract_css_urls has no word boundary / string awareness.
    check!("extract-urls-no-boundary-finding",
        extract_css_urls("e{content:\"xurl(c.png)\"} f{background:my-url(d.png)}")
            == vec!["c.png".to_string(), "d.png".to_string()]);
    // FINDING: grid shorthand splits at first slash, even in calc().
    let s = styled("div{display:grid;grid:calc(100% / 3) / 1fr}");
    check!("grid-calc-slash-finding",
        s.grid_template_rows.as_deref() == Some("calc(100%")
            && s.grid_template_columns.as_deref() == Some("3) / 1fr"));
    // FINDING: background-position:initial clears all layers.
    let s = styled("div{background:url(a.png)} div{background-position:initial}");
    check!("bg-position-initial-clears-finding", s.background_layers.is_empty());

    // ---- slice 2: measurement + intrinsic sizing ----
    // BOUNDARY font metrics: prop_advance 7 for every glyph, no
    // atlas/vector face, shape_arabic identity, so stripped
    // measure_text_width = chars * 0.525em. Values below pin
    // the translated arithmetic against that boundary, not
    // real glyph advances.
    let ctx = Ctx { vw: 800.0, vh: 600.0, root_font: 16.0, quirks: false };
    let approx = |a: f32, b: f32| (a - b).abs() < 0.01;
    check!("measure-boundary", approx(measure_text_width("hello", 16.0), 42.0)
        && measure_text_width("", 16.0) == 0.0
        && approx(measure_text_width("ab", 10.0), 10.5));
    // FINDING: no guard on font size sign. Round 37
    // shaping: NaN font size maps to the low bound, so
    // the measure is finite (huge negative), not NaN.
    check!("measure-negative-nan-finding", measure_text_width("a", -16.0) < 0.0
        && measure_text_width("a", f32::NAN).is_finite());
    check!("monospace-family", is_monospace_family("Courier New, serif")
        && is_monospace_family("'Consolas'")
        && is_monospace_family(" ui-monospace ")
        && !is_monospace_family("serif"));
    // FINDING: only the first family is consulted; a generic
    // fallback later in the list does not count.
    check!("monospace-first-only-finding", !is_monospace_family("Foo, monospace")
        && !is_ahem_family("Foo, Ahem"));
    check!("ahem-family", is_ahem_family("\"Ahem\", sans-serif")
        && !is_ahem_family("Ahemx"));
    let mut st = LayoutStyles::default();
    check!("font-factors-default", font_ascent_factor(&st) == 0.92
        && font_normal_lh_factor(&st) == 1.2);
    st.font_family = "Ahem".into();
    check!("font-factors-ahem", font_ascent_factor(&st) == 0.8
        && font_normal_lh_factor(&st) == 1.0);
    // text_width: Ahem 1em/char; letter-spacing added per char
    // including the last.
    let t = tree("div{font-family:Ahem;letter-spacing:2px}", vec![
        Node::Element(el("div", &[], vec![txt("abc")]))]);
    let div = find(&t.root, "div").unwrap();
    check!("text-width-ahem-spacing", approx(text_width(div, "abc"), 54.0));
    let t = tree("", vec![Node::Element(el("div", &[], vec![txt("abc")]))]);
    let div = find(&t.root, "div").unwrap();
    check!("text-width-boundary", approx(text_width(div, "abc"), 25.2));

    // sizing_keyword (real body now, was D3 stub).
    check!("sizing-kw-basic", sizing_keyword("max-content") == Some(SizingKw::MaxContent)
        && sizing_keyword(" MIN-CONTENT ") == Some(SizingKw::MinContent)
        && sizing_keyword("fit-content") == Some(SizingKw::FitContent(None))
        && sizing_keyword("stretch") == Some(SizingKw::Stretch(None))
        && sizing_keyword("auto").is_none());
    check!("sizing-kw-fit-limit",
        sizing_keyword("fit-content( 50% )")
            == Some(SizingKw::FitContent(Some("50%".into())))
        && sizing_keyword("fit-content(calc(100% - 10px))")
            == Some(SizingKw::FitContent(Some("calc(100% - 10px)".into()))));
    // FINDING: empty limit is Some(""), trailing junk rejects,
    // and stretch(<limit>) is accepted though non-standard.
    check!("sizing-kw-quirks-finding",
        sizing_keyword("fit-content()") == Some(SizingKw::FitContent(Some("".into())))
        && sizing_keyword("fit-content(50%)junk").is_none()
        && sizing_keyword("stretch(10px)") == Some(SizingKw::Stretch(Some("10px".into())))
        && sizing_keyword("max -content").is_none());

    // Image intrinsic sizing.
    let img = |w: u32, h: u32, iw: Option<f32>, ih: Option<f32>, r: Option<f32>| Image {
        width: w, height: h, pixels: vec![], intrinsic_width: iw,
        intrinsic_height: ih, intrinsic_ratio: r, svg_meet: false,
    };
    check!("img-intrinsic-raster", img_intrinsic_width(&img(40, 20, None, None, None)) == 40.0
        && img_intrinsic_height(&img(40, 20, None, None, None)) == 20.0);
    check!("img-intrinsic-ratio-only",
        img_intrinsic_width(&img(0, 0, None, None, Some(4.0))) == 300.0
        && img_intrinsic_height(&img(0, 0, None, None, Some(4.0))) == 75.0
        && img_intrinsic_width(&img(0, 0, None, None, Some(0.5))) == 75.0
        && img_intrinsic_height(&img(0, 0, None, None, Some(0.5))) == 150.0);
    check!("img-intrinsic-one-dim",
        img_intrinsic_width(&img(0, 0, None, Some(50.0), None)) == 300.0
        && img_intrinsic_height(&img(0, 0, Some(50.0), None, None)) == 150.0
        && img_intrinsic_width(&img(0, 0, None, Some(50.0), Some(2.0))) == 100.0);
    // FINDING: negative intrinsic width passes through; zero
    // ratio yields 0 width / 150 height via the fit branch.
    check!("img-intrinsic-degenerate-finding",
        img_intrinsic_width(&img(0, 0, Some(-5.0), None, None)) == -5.0
        && img_intrinsic_width(&img(0, 0, None, None, Some(0.0))) == 0.0
        && img_intrinsic_height(&img(0, 0, None, None, Some(0.0))) == 150.0);

    // intrinsic_ratio via styled boxes.
    let ratio_of = |css: &str, tag: &str, attrs: &[(&str, &str)]| {
        let t = tree(css, vec![Node::Element(el(tag, attrs, vec![]))]);
        intrinsic_ratio(find(&t.root, tag).unwrap(), &ctx)
    };
    check!("ratio-aspect-ratio", ratio_of("div{aspect-ratio:2/1}", "div", &[]) == Some(2.0));
    check!("ratio-img-attrs", ratio_of("", "img", &[("width", "100px"), ("height", "50")]) == Some(2.0));
    // FINDING: canvas/video default to 300x150, so a bare
    // canvas always has ratio 2; non-numeric attrs fall back too.
    check!("ratio-canvas-default-finding", ratio_of("", "canvas", &[]) == Some(2.0)
        && ratio_of("", "canvas", &[("width", "200px")]) == Some(2.0));
    check!("ratio-svg-viewbox",
        ratio_of("", "svg", &[("viewBox", "0 0 200 100")]) == Some(2.0)
        && ratio_of("", "svg", &[]).is_none()
        && ratio_of("", "svg", &[("viewBox", "0 0 -200 100")]).is_none());

    // collapse_ws / whitespace / math tags.
    check!("collapse-ws", collapse_ws("  a \t\n b  ") == "a b"
        && collapse_ws("") == "" && collapse_ws("   ") == "");
    // FINDING: NBSP is not CSS space, preserved by collapse.
    check!("collapse-ws-nbsp-finding", collapse_ws("a\u{a0}\u{a0}b") == "a\u{a0}\u{a0}b");
    let t = tree("", vec![Node::Element(el("div", &[], vec![txt(" \t\n")]))]);
    let div = find(&t.root, "div").unwrap();
    check!("whitespace-text", div.children.iter().any(|c| is_whitespace_text(c)));
    check!("math-tags", is_math_tag("mfrac") && is_math_tag("math") && !is_math_tag("div"));
    // FINDING: MathML token elements are not in the list.
    check!("math-tags-token-finding", !is_math_tag("mi") && !is_math_tag("mo")
        && !is_math_tag("mn") && !is_math_tag("mtext") && !is_math_tag("annotation-xml"));

    // Natural / min-content widths (boundary char = 8.4px at 16px).
    let nat = |css: &str, body: Vec<Node>| {
        let t = tree(css, body);
        natural_width(find(&t.root, "div").unwrap(), &ctx)
    };
    let minc = |css: &str, body: Vec<Node>| {
        let t = tree(css, body);
        min_content_width(find(&t.root, "div").unwrap(), &ctx)
    };
    let hello = || vec![Node::Element(el("div", &[], vec![txt("hello world")]))];
    check!("natural-text", approx(nat("", hello()), 92.4));
    check!("min-content-text", approx(minc("", hello()), 42.0));
    check!("natural-padding-border",
        approx(nat("div{padding:0 10px;border:5px solid red}", hello()), 122.4));
    check!("natural-specified-width", nat("div{width:100px}", hello()) == 100.0
        && nat("div{width:100px;padding:0 10px}", hello()) == 120.0
        && nat("div{width:100px;padding:0 10px;box-sizing:border-box}", hello()) == 100.0);
    // Percentage width has no basis in intrinsic sizing: content wins.
    check!("natural-pct-width-content", approx(nat("div{width:50%}", hello()), 92.4));
    check!("natural-min-max-clamp", nat("div{min-width:200px}", hello()) == 200.0
        && approx(nat("div{max-width:50px}", hello()), 50.0));
    check!("natural-width-keywords", approx(nat("div{width:min-content}", hello()), 42.0)
        && approx(nat("div{width:max-content}", hello()), 92.4));
    check!("natural-ahem", approx(nat("div{font-family:Ahem}", hello()), 176.0));
    check!("natural-nowrap-min", approx(minc("div{white-space:nowrap}", hello()), 92.4));
    check!("natural-pre-lines", approx(nat("div{white-space:pre}",
        vec![Node::Element(el("div", &[], vec![txt("ab\nabcdef")]))]), 50.4));
    // Block children: widest wins; inline runs sum.
    check!("natural-block-children", approx(nat("", vec![
        Node::Element(el("div", &[], vec![
            Node::Element(el("p", &[], vec![txt("aaaa")])),
            Node::Element(el("p", &[], vec![txt("aaaaaaaa")]))]))]), 67.2));
    check!("natural-flex-row-gap", approx(nat("div{display:flex;column-gap:10px}", vec![
        Node::Element(el("div", &[], vec![
            Node::Element(el("span", &[], vec![txt("aaaa")])),
            Node::Element(el("span", &[], vec![txt("aa")]))]))]), 60.4));
    // Slice 8: grid intrinsic width real (bare grid = the
    // item's 92.4 max-content; grid as-is at 91.5%, not
    // improved); slice 12 re-pins the table half real: an
    // anonymous tr/td wraps the text, natural width 92.4.
    check!("natural-grid-table-real",
        approx(nat("div{display:grid}", hello()), 92.4)
        && approx(nat("div{display:table}", hello()), 92.4));
    // contain:size with contain-intrinsic-width.
    check!("natural-contain-size",
        nat("div{contain:size;contain-intrinsic-width:50px}", hello()) == 50.0);
    // Broken img (no image, no width attr) is 0 wide; canvas
    // defaults 300; bare input tag 170.
    let nat_tag = |tag: &str, attrs: &[(&str, &str)]| {
        let t = tree("", vec![Node::Element(el("div", &[], vec![
            Node::Element(el(tag, attrs, vec![]))]))]);
        natural_width(find(&t.root, "div").unwrap(), &ctx)
    };
    check!("natural-replaced-defaults", nat_tag("img", &[]) == 0.0
        && nat_tag("img", &[("width", "80")]) == 80.0
        && nat_tag("canvas", &[]) == 300.0
        && nat_tag("canvas", &[("width", "200px")]) == 300.0);

    // clamp_width: max applied before min, so min wins.
    let t = tree("div{min-width:200px;max-width:100px}", hello());
    check!("clamp-min-wins", clamp_width(find(&t.root, "div").unwrap(), 150.0, 800.0, &ctx) == 200.0);
    let t = tree("div{max-width:50%}", hello());
    check!("clamp-pct", clamp_width(find(&t.root, "div").unwrap(), 600.0, 800.0, &ctx) == 400.0);
    let t = tree("div{min-width:max-content}", hello());
    check!("clamp-kw", approx(clamp_width(find(&t.root, "div").unwrap(), 10.0, 800.0, &ctx), 92.4));

    // resolve_edges: auto margins, negative padding clamped,
    // border none zeroed, empty style keeps width.
    let mut t = tree("div{margin:0 auto;padding:-5px 10px;border-width:3px}", hello());
    fn find_mut<'a>(b: &'a mut LayoutBox, tag: &str) -> Option<&'a mut LayoutBox> {
        if b.tag == tag { return Some(b); }
        for c in &mut b.children {
            if let Some(x) = find_mut(c, tag) { return Some(x); }
        }
        None
    }
    let div = find_mut(&mut t.root, "div").unwrap();
    resolve_edges(div, 800.0, &ctx);
    check!("resolve-edges", div.margin_auto_left && div.margin_auto_right
        && div.padding.left == 10.0 && div.padding.top == 0.0
        && div.border.left == 3.0);
    let mut t = tree("div{border:4px none red}", hello());
    let div = find_mut(&mut t.root, "div").unwrap();
    resolve_edges(div, 800.0, &ctx);
    check!("resolve-edges-border-none", div.border.left == 0.0);

    // specified_width: content-box adds extras (resolved edges).
    let mut t = tree("div{width:50%;padding:0 10px}", hello());
    let div = find_mut(&mut t.root, "div").unwrap();
    resolve_edges(div, 800.0, &ctx);
    check!("specified-width-pct", specified_width(div, 800.0, &ctx) == Some(420.0));

    // scrollbar_thickness: only overflow:scroll reserves 10px.
    let thick = |css: &str| {
        let t = tree(css, hello());
        scrollbar_thickness(find(&t.root, "div").unwrap())
    };
    check!("scrollbar-thickness", thick("div{overflow:scroll}") == (10.0, 10.0)
        && thick("div{overflow:auto}") == (0.0, 0.0)
        && thick("div{overflow-x:scroll;overflow-y:hidden}") == (10.0, 0.0)
        && thick("") == (0.0, 0.0));

    // Controls.
    let ctl = |kind: &str, value: &str, options: Vec<String>| Control {
        kind: kind.into(), value: value.into(), placeholder: String::new(),
        checked: false, disabled: false, options,
    };
    let t = tree("", vec![Node::Element(el("div", &[], vec![txt("x")]))]);
    let div = find(&t.root, "div").unwrap();
    check!("control-fixed", control_natural_width(div, &ctl("checkbox", "", vec![]), &ctx) == 13.0
        && control_natural_width(div, &ctl("range", "", vec![]), &ctx) == 129.0
        && control_natural_width(div, &ctl("hidden", "", vec![]), &ctx) == 0.0
        && control_natural_width(div, &ctl("file", "", vec![]), &ctx) == 220.0);
    check!("control-select-textarea",
        approx(control_natural_width(div,
            &ctl("select", "", vec!["aa".into(), "aaaaa".into()]), &ctx), 70.0)
        && approx(control_natural_width(div, &ctl("textarea", "", vec![]), &ctx), 200.0));
    // FINDING: text input size caps at 320 total; default
    // size 20 at 16px font is 200.
    check!("control-text-size", approx(control_natural_width(div, &ctl("text", "", vec![]), &ctx), 200.0));

    // SVG intrinsic.
    let svg_of = |attrs: &[(&str, &str)]| {
        let t = tree("", vec![Node::Element(el("svg", attrs, vec![]))]);
        svg_intrinsic(find(&t.root, "svg").unwrap(), &ctx)
    };
    check!("svg-intrinsic", svg_of(&[]) == (300.0, 150.0)
        && svg_of(&[("width", "100"), ("height", "50")]) == (100.0, 50.0)
        && svg_of(&[("viewBox", "0 0 200 100")]) == (300.0, 150.0)
        && svg_of(&[("viewBox", "0 0 100 200")]) == (75.0, 150.0)
        && svg_of(&[("width", "100"), ("viewBox", "0 0 200 100")]) == (100.0, 50.0)
        && svg_of(&[("width", "50%")]) == (300.0, 150.0));

    // Math natural width: mfrac max+8, msqrt sum+0.7em,
    // mroot base only +0.9em (index ignored -- FINDING).
    let math_of = |tag: &str, kids: Vec<Node>| {
        let t = tree("", vec![Node::Element(el(tag, &[], kids))]);
        math_natural_width(find(&t.root, tag).unwrap(), &ctx)
    };
    let mrow = |s: &str| Node::Element(el("mrow", &[], vec![txt(s)]));
    check!("math-natural", approx(math_of("mfrac", vec![mrow("aa"), mrow("aaaa")]), 41.6)
        && approx(math_of("msqrt", vec![mrow("aa")]), 28.0)
        && approx(math_of("mroot", vec![mrow("aa"), mrow("aaaaaaaa")]), 31.2));

    check!("min-content-hyphen", approx(minc("", vec![
        Node::Element(el("div", &[], vec![txt("well-known")]))]), 42.0));
    check!("natural-aspect-transfer",
        approx(nat("div{aspect-ratio:2;height:50px}", vec![
            Node::Element(el("div", &[], vec![txt("aa")]))]), 100.0));
    check!("natural-flex-column", approx(nat("div{display:flex;flex-direction:column}", vec![
        Node::Element(el("div", &[], vec![
            Node::Element(el("span", &[], vec![txt("aaaa")])),
            Node::Element(el("span", &[], vec![txt("aa")]))]))]), 33.6));
    check!("natural-letter-spacing",
        approx(nat("div{letter-spacing:1px}", vec![
            Node::Element(el("div", &[], vec![txt("abc")]))]), 28.2));


    // ---- slice 3: core dispatch (9665-12775) ----
    // computed_overflow: visible->auto / clip->hidden only
    // when the other axis is a scroll container.
    let co = |css: &str| {
        let t = tree(css, vec![Node::Element(el("div", &[], vec![txt("x")]))]);
        computed_overflow(find(&t.root, "div").unwrap())
    };
    check!("computed-overflow-visible", co("div{overflow:visible}")
        == (Overflow::Visible, Overflow::Visible));
    check!("computed-overflow-vis-auto", co("div{overflow-x:visible;overflow-y:hidden}")
        == (Overflow::Auto, Overflow::Hidden));
    check!("computed-overflow-clip-kept", co("div{overflow-x:clip;overflow-y:visible}")
        == (Overflow::Clip, Overflow::Visible));
    check!("computed-overflow-clip-hidden", co("div{overflow-x:clip;overflow-y:scroll}")
        == (Overflow::Hidden, Overflow::Scroll));
    check!("computed-overflow-both-clip", co("div{overflow:clip}")
        == (Overflow::Clip, Overflow::Clip));

    // Root-box sizing through layout(): html is the box
    // calculate_layout runs on; body/p in-flow block
    // children (slice 4), coordinates parent-relative.
    let root_of = |css: &str| {
        tree(css, vec![Node::Element(el("p", &[], vec![txt("x")]))]).root
    };
    let r = root_of("");
    // Slice 6: p's text line is 19.2; its 16px UA margins
    // collapse through body inside the root BFC: 51.2.
    check!("root-fill-width", r.width == 800.0 && r.content_width == 800.0
        && approx(r.height, 51.2) && r.scroll_width == 800.0);
    let r = root_of("html{width:100px;height:50px}");
    check!("root-specified-size", r.width == 100.0 && r.height == 50.0
        && r.content_width == 100.0 && r.content_height == 50.0
        && r.scroll_width == 100.0 && approx(r.scroll_height, 51.2));
    let r = root_of("html{width:50%;height:50%}");
    check!("root-percent-size", r.width == 400.0 && r.height == 300.0);
    let r = root_of("html{width:100px;height:50px;padding:10px;border:5px solid red;margin:20px}");
    check!("root-content-box", r.width == 130.0 && r.height == 80.0
        && r.content_width == 100.0 && r.content_height == 50.0
        && r.x == 20.0 && r.y == 20.0 && r.margin.left == 20.0
        && r.padding.left == 10.0 && r.border.left == 5.0
        && r.scroll_width == 120.0 && approx(r.scroll_height, 71.2));
    let r = root_of("html{box-sizing:border-box;width:100px;height:50px;padding:10px;border:5px solid red}");
    check!("root-border-box", r.width == 100.0 && r.height == 50.0
        && r.content_width == 70.0 && r.content_height == 20.0);
    // FINDING: auto root margins evaluate to 0 (provisional
    // abspos origin in layout()); the root is not centred.
    let r = root_of("html{width:100px;height:10px;margin:0 auto}");
    check!("root-margin-auto-finding", r.width == 100.0 && r.x == 0.0
        && r.margin.left == 0.0 && r.margin.right == 0.0);
    let r = root_of("html{width:100px;min-width:200px;height:50px;max-height:5px}");
    check!("root-minmax-clamp", r.width == 200.0 && r.height == 5.0);
    // min wins over max on conflict (clamp order, slice 2).
    let r = root_of("html{width:100px;min-width:300px;max-width:200px}");
    check!("root-minmax-conflict", r.width == 300.0);
    let r = root_of("html{width:-50px;height:-10px}");
    check!("root-negative-size", r.width == 0.0 && r.height == 0.0);
    let r = root_of("html{width:100px;aspect-ratio:2}");
    check!("root-aspect-from-width", r.width == 100.0 && r.height == 50.0);
    // FINDING: aspect transfer does not shrink a block-fill
    // auto width: height:50px + ratio 2 stays 800 wide.
    let r = root_of("html{height:50px;aspect-ratio:2}");
    check!("root-aspect-no-width-transfer-finding", r.width == 800.0 && r.height == 50.0);
    // overflow:scroll reserves 10px gutters inside the box,
    // folded into padding; scroll extent is the scrollport.
    let r = root_of("html{overflow:scroll;width:100px;height:50px}");
    check!("root-overflow-scroll-gutter", r.width == 100.0 && r.height == 50.0
        && r.content_width == 90.0 && r.content_height == 40.0
        && r.gutter == [0.0, 10.0, 10.0, 0.0]
        && r.padding.right == 10.0 && r.padding.bottom == 10.0
        && r.scroll_width == 90.0 && approx(r.scroll_height, 51.2));
    // Slice 7: natural_height is real, so the estimate sees
    // p's collapsed margins + line = 51.2 > 50 and reserves
    // the vertical gutter (content 90, scrollport 90x50).
    let r = root_of("html{overflow:auto;width:100px;height:50px}");
    check!("root-overflow-auto-gutter", r.content_width == 90.0
        && r.gutter == [0.0, 10.0, 0.0, 0.0] && r.scroll_width == 90.0
        && approx(r.scroll_height, 51.2));
    let r = root_of("html{width:100px;height:50px;transform:translate(10px,20px)}");
    check!("root-transform-translate", r.visual_dx == 10.0 && r.visual_dy == 20.0
        && r.x == 0.0 && r.y == 0.0);
    let r = root_of("html{width:100px;height:50px;transform:translate(50%,50%)}");
    check!("root-transform-pct", r.visual_dx == 50.0 && r.visual_dy == 25.0);
    // Intrinsic keyword widths: all three collapse to the
    // same natural width here (body margin + one word).
    for kw in ["fit-content", "max-content", "min-content"] {
        let r = root_of(&format!("html{{width:{};height:10px}}", kw));
        check!(&format!("root-width-{}", kw), approx(r.width, 24.4) && r.height == 10.0);
    }
    // contain-intrinsic-size: height applies, but the
    // block-fill width still fills (FINDING-shaped pin).
    let r = root_of("html{contain:size;contain-intrinsic-size:120px 60px}");
    check!("root-contain-intrinsic", r.width == 800.0 && r.height == 60.0);
    // Slice 4: in-flow block child sized/positioned (x
    // relative to body); root auto height follows it.
    let t = tree("p{width:100px;height:50px}",
        vec![Node::Element(el("p", &[], vec![txt("x")]))]);
    let p = find(&t.root, "p").unwrap();
    check!("inflow-child-block", p.width == 100.0 && p.height == 50.0 && p.x == 0.0
        && t.root.height == 82.0);

    // Abspos placement: positioned root is the containing
    // block; relayout_abspos_descendants reaches p through
    // the static body. p margin zeroed (UA 1em otherwise).
    let abs_p = |css: &str| {
        let t = tree(css, vec![Node::Element(el("p", &[], vec![txt("x")]))]);
        let p = find(&t.root, "p").unwrap();
        (p.x, p.y, p.width, p.height, t.root.scroll_width, t.root.scroll_height)
    };
    let base = "html{position:relative;width:200px;height:100px} ";
    check!("abspos-left-top", abs_p(&format!(
        "{}p{{position:absolute;left:10px;top:20px;width:30px;height:40px;margin:0}}", base))
        == (2.0, 12.0, 30.0, 40.0, 200.0, 100.0));
    check!("abspos-right-bottom", abs_p(&format!(
        "{}p{{position:absolute;right:10px;bottom:20px;width:30px;height:40px;margin:0}}", base))
        == (152.0, 32.0, 30.0, 40.0, 200.0, 100.0));
    check!("abspos-stretch", abs_p(&format!(
        "{}p{{position:absolute;left:10px;right:10px;top:5px;bottom:5px;margin:0}}", base))
        == (2.0, -3.0, 180.0, 90.0, 200.0, 100.0));
    // Slice 4: static position recorded by block layout
    // ((0,0) in body coordinates), auto offsets land there.
    check!("abspos-auto-static", abs_p(&format!(
        "{}p{{position:absolute;width:30px;height:40px;margin:0}}", base))
        == (0.0, 0.0, 30.0, 40.0, 200.0, 100.0));
    check!("abspos-overconstrained-ltr", abs_p(&format!(
        "{}p{{position:absolute;left:10px;right:10px;width:30px;height:40px;margin:0}}", base))
        == (2.0, 0.0, 30.0, 40.0, 200.0, 100.0));
    check!("abspos-percent", abs_p(&format!(
        "{}p{{position:absolute;left:10%;top:10%;width:50%;height:50%;margin:0}}", base))
        == (12.0, 2.0, 100.0, 50.0, 200.0, 100.0));
    check!("abspos-margin-auto-centre", abs_p(&format!(
        "{}p{{position:absolute;left:0;right:0;top:0;bottom:0;width:30px;height:40px;margin:auto}}", base))
        == (77.0, 22.0, 30.0, 40.0, 200.0, 100.0));
    // Scroll extent unions the abspos margin box.
    check!("abspos-scroll-extent", abs_p(
        "html{position:relative;width:100px;height:50px} \
         p{position:absolute;left:150px;top:80px;width:30px;height:40px;margin:0}")
        == (142.0, 72.0, 30.0, 40.0, 180.0, 120.0));
    // Fixed resolves against the viewport; block layout
    // reaches it without a positioned ancestor too
    // (x parent-relative to body at 8).
    check!("fixed-viewport", abs_p(
        "html{position:relative} \
         p{position:fixed;right:10px;bottom:20px;width:30px;height:40px;margin:0}")
        == (752.0, 532.0, 30.0, 40.0, 800.0, 16.0));
    check!("fixed-reached-block", abs_p(
        "p{position:fixed;left:10px;top:20px;width:30px;height:40px;margin:0}")
        == (2.0, 12.0, 30.0, 40.0, 800.0, 16.0));
    // overflow_rect direct: abspos child outside the CB
    // chain does not propagate; inside it does.
    let t = tree(&format!(
        "{}p{{position:absolute;left:150px;top:80px;width:30px;height:40px;margin:0}}",
        "html{position:relative;width:100px;height:50px} "),
        vec![Node::Element(el("p", &[], vec![txt("x")]))]);
    // Slice 5: body margins sit inside the root BFC, so
    // overflow_rect no longer extends above the root top.
    check!("overflow-rect-abspos-inside",
        overflow_rect(&t.root, false, false) == (0.0, 0.0, 180.0, 120.0));
    // Slice 6: the p text line overflows the 50px root
    // (51.2 with collapsed margins), so the rect follows.
    let (ox, oy, ow, oh) =
        overflow_rect(&root_of("html{width:100px;height:50px}"), false, false);
    check!("overflow-rect-scrollport",
        (ox, oy, ow) == (0.0, 0.0, 100.0) && approx(oh, 51.2));

    // ---- slice 4: block + inline layout (12776-14763) ----
    let kids = |css: &str, body: Vec<Node>| -> Vec<(f32, f32, f32, f32)> {
        let t = tree(css, body);
        find(&t.root, "body").unwrap().children.iter()
            .map(|c| (c.x, c.y, c.width, c.height)).collect()
    };
    let dv = |cls: &str, kids_: Vec<Node>| {
        Node::Element(el("div", &[("class", cls)], kids_))
    };
    check!("block-stack-collapse", kids(
        "body{margin:0} .a{height:50px;margin:10px 0 20px} .b{height:30px;margin:5px 0 0}",
        vec![dv("a", vec![]), dv("b", vec![])])
        == vec![(0.0, 0.0, 800.0, 50.0), (0.0, 70.0, 800.0, 30.0)]);
    check!("block-collapse-negative", kids(
        "body{margin:0} .a{height:10px;margin-bottom:-20px} .b{height:10px;margin-top:5px}",
        vec![dv("a", vec![]), dv("b", vec![])])[1].1 == -5.0);
    check!("block-collapse-through-top", kids(
        "body{margin:0} .a{height:10px;margin-top:30px}",
        vec![dv("a", vec![])]) == vec![(0.0, 0.0, 800.0, 10.0)]);
    check!("block-padding-separates-margin", kids(
        "body{margin:0;padding:1px} .a{height:10px;margin-top:30px}",
        vec![dv("a", vec![])]) == vec![(1.0, 31.0, 798.0, 10.0)]);
    check!("block-margin-auto-centre", kids(
        "body{margin:0} .a{width:100px;height:50px;margin:0 auto}",
        vec![dv("a", vec![])])[0].0 == 350.0);
    check!("block-margin-auto-left", kids(
        "body{margin:0} .a{width:100px;height:50px;margin-left:auto}",
        vec![dv("a", vec![])])[0].0 == 700.0);
    check!("block-margin-auto-overwide", kids(
        "body{margin:0} .a{width:900px;height:50px;margin:0 auto}",
        vec![dv("a", vec![])])[0] == (0.0, 0.0, 900.0, 50.0));
    check!("block-rtl-pack-right", kids(
        "body{margin:0;direction:rtl} .a{width:100px;height:10px}",
        vec![dv("a", vec![])])[0].0 == 700.0);
    let t = tree("body{margin:0} .a{width:200px} .b{width:50%;height:10px;margin-left:10%}",
        vec![dv("a", vec![dv("b", vec![])])]);
    let b = &find(&t.root, "body").unwrap().children[0].children[0];
    check!("block-percent-width-margin", (b.x, b.width) == (20.0, 100.0));
    check!("block-percent-height-definite",
        tree("body{margin:0} .a{height:100px} .b{height:50%}",
            vec![dv("a", vec![dv("b", vec![])])])
            .root.children[0].children[0].children[0].height == 50.0);
    check!("block-percent-height-indefinite", kids(
        "body{margin:0} .b{height:50%}", vec![dv("b", vec![])])[0].3 == 0.0);
    // Floats: block sibling overlaps float box (line boxes
    // would shorten; inline runs are D3 stub); clear below.
    check!("float-left-clear", kids(
        "body{margin:0} .f{float:left;width:100px;height:50px} .b{height:30px} .c{clear:left;height:20px}",
        vec![dv("f", vec![]), dv("b", vec![]), dv("c", vec![])])
        == vec![(0.0, 0.0, 100.0, 50.0), (0.0, 0.0, 800.0, 30.0), (0.0, 50.0, 800.0, 20.0)]);
    check!("float-right-pack", kids(
        "body{margin:0} .f{float:right;width:100px;height:50px} .g{float:right;width:100px;height:20px}",
        vec![dv("f", vec![]), dv("g", vec![])])
        == vec![(700.0, 0.0, 100.0, 50.0), (600.0, 0.0, 100.0, 20.0)]);
    check!("float-wrap", kids(
        "body{margin:0} .f{float:left;width:500px;height:50px} .g{float:left;width:500px;height:20px}",
        vec![dv("f", vec![]), dv("g", vec![])])[1] == (0.0, 50.0, 500.0, 20.0));
    check!("float-wider-than-container", kids(
        "body{margin:0} .f{float:left;width:900px;height:50px} .b{height:10px}",
        vec![dv("f", vec![]), dv("b", vec![])])[0] == (0.0, 0.0, 900.0, 50.0));
    check!("clear-absorbs-margin", kids(
        "body{margin:0} .f{float:left;width:100px;height:50px} .c{clear:left;margin-top:20px;height:10px}",
        vec![dv("f", vec![]), dv("c", vec![])])[1].1 == 50.0);
    check!("float-margin-clear-both", kids(
        "body{margin:0} .f{float:left;width:100px;height:50px;margin:10px} .c{clear:both;height:10px}",
        vec![dv("f", vec![]), dv("c", vec![])])
        == vec![(10.0, 10.0, 100.0, 50.0), (0.0, 70.0, 800.0, 10.0)]);
    check!("float-escape-clear", kids(
        "body{margin:0} .f{float:left;width:100px;height:50px} .c{clear:left;height:10px}",
        vec![dv("outer", vec![dv("f", vec![])]), dv("c", vec![])])
        == vec![(0.0, 0.0, 800.0, 0.0), (0.0, 50.0, 800.0, 10.0)]);
    // Slice 5: establishes_bfc real -- overflow:hidden
    // contains its float.
    check!("bfc-float-contained", kids(
        "body{margin:0} .a{overflow:hidden} .f{float:left;width:100px;height:50px}",
        vec![dv("a", vec![dv("f", vec![])])])[0].3 == 50.0);
    // Slice 5: is_self_collapsing real -- empty block
    // margins collapse through it (b at 30, not 50).
    check!("self-collapsing-margins", kids(
        "body{margin:0} .a{height:10px} .e{margin:20px 0} .b{height:10px}",
        vec![dv("a", vec![]), dv("e", vec![]), dv("b", vec![])])[2].1 == 30.0);
    // Slice 6: inline-block is a real inline atom; its
    // line is 24.48 (baseline synthesised at the bottom
    // margin edge -- first/last baseline still D3 stubs),
    // so the following block starts there.
    let k = kids(
        "body{margin:0} .a{display:inline-block;width:50px;height:20px} .b{height:10px}",
        vec![dv("a", vec![]), dv("b", vec![])]);
    check!("inline-block-in-flow", k[0] == (0.0, 0.0, 50.0, 20.0)
        && approx(k[1].1, 24.48) && k[1].2 == 800.0 && k[1].3 == 10.0);
    check!("abspos-static-after-block", kids(
        "body{margin:0} .a{height:40px} .p{position:absolute;width:30px;height:10px;margin:0}",
        vec![dv("a", vec![]), dv("p", vec![])])[1] == (0.0, 40.0, 30.0, 10.0));
    let t = tree("body{margin:0} .a{position:relative;top:5px;left:7px;height:20px} .b{height:10px}",
        vec![dv("a", vec![]), dv("b", vec![])]);
    let body = find(&t.root, "body").unwrap();
    check!("relative-visual-offset", body.children[0].x == 0.0
        && body.children[0].visual_dx == 7.0 && body.children[0].visual_dy == 5.0
        && body.children[1].y == 20.0);
    let t = tree("body{margin:0} .a{height:200px;align-content:center} .b{height:50px}",
        vec![dv("a", vec![dv("b", vec![])])]);
    check!("align-content-centre",
        t.root.children[0].children[0].children[0].y == 75.0);
    let t = tree("body{margin:0} .a{height:200px;align-content:space-between} .b{height:50px} .c{height:50px}",
        vec![dv("a", vec![dv("b", vec![]), dv("c", vec![])])]);
    let a = &t.root.children[0].children[0];
    check!("align-content-space-between",
        a.children[0].y == 0.0 && a.children[1].y == 150.0);
    let t = tree("body{margin:0} .v{writing-mode:vertical-rl;width:200px;height:100px} .a{width:30px;height:40px} .b{width:20px;height:40px}",
        vec![dv("v", vec![dv("a", vec![]), dv("b", vec![])])]);
    let v = &t.root.children[0].children[0];
    check!("vertical-rl-block-progression",
        (v.children[0].x, v.children[1].x) == (170.0, 150.0));
    let t = tree("body{margin:0} .v{writing-mode:vertical-lr;width:200px;height:100px} .a{width:30px;height:40px} .b{width:20px;height:40px}",
        vec![dv("v", vec![dv("a", vec![]), dv("b", vec![])])]);
    let v = &t.root.children[0].children[0];
    check!("vertical-lr-block-progression",
        (v.children[0].x, v.children[1].x) == (0.0, 30.0));
    // Vertical inline run is real slice-4 code: text column
    // at the right in vertical-rl (boundary font metrics);
    // slice 5 splits it into hello/space/world atoms.
    let t = tree("body{margin:0} .v{writing-mode:vertical-rl;width:200px;height:100px;font-size:16px}",
        vec![dv("v", vec![txt("hello world")])]);
    let atoms = &t.root.children[0].children[0].children;
    check!("vertical-inline-column", atoms.len() == 3
        && approx(atoms[0].x, 180.8) && approx(atoms[0].width, 19.2)
        && approx(atoms[0].height, 42.0) && approx(atoms[1].y, 42.0)
        && approx(atoms[2].y, 50.4) && approx(atoms[2].height, 42.0));
    check!("vertical-auto-width", kids(
        "body{margin:0} .v{writing-mode:vertical-lr;height:100px} .a{width:30px}",
        vec![dv("v", vec![dv("a", vec![])])])[0] == (0.0, 0.0, 30.0, 100.0));
    check!("flex-container-in-block", kids(
        "body{margin:0} .a{display:flex;height:50px} .b{height:10px}",
        vec![dv("a", vec![]), dv("b", vec![])])
        == vec![(0.0, 0.0, 800.0, 50.0), (0.0, 50.0, 800.0, 10.0)]);
    let t = tree("body{margin:0} table{width:200px} td{height:20px}",
        vec![Node::Element(el("table", &[], vec![Node::Element(el("tr", &[],
            vec![Node::Element(el("td", &[], vec![txt("x")]))]))]))]);
    let table = find(&t.root, "table").unwrap();
    // Slice 12 re-pin: table layout real -- 200 wide, one
    // 22px row (20px cell height + padding) + spacing = 26.
    check!("table-container-in-block",
        table.width == 200.0 && table.height == 26.0
        && find(&t.root, "td").unwrap().height == 22.0);

    // ---- slice 5: multicol + margin/BFC + text (14764-16253) ----
    let geom = |css: &str| {
        let t = tree(css, vec![dv("", vec![])]);
        multicol_geometry(find(&t.root, "div").unwrap(), 320.0, &ctx)
    };
    check!("multicol-geom-count", geom("div{column-count:3}") == (3, 96.0, 16.0));
    check!("multicol-geom-width",
        geom("div{column-width:100px;column-gap:10px}") == (3, 100.0, 10.0));
    check!("multicol-geom-both",
        geom("div{column-count:2;column-width:100px;column-gap:10px}")
        == (2, 155.0, 10.0));
    // FINDING: gap wider than the box clamps column width
    // to 1px; columns overflow the container as written.
    check!("multicol-geom-gap-overflow",
        geom("div{column-count:3;column-gap:200px}") == (3, 1.0, 200.0));
    let mcols = |css: &str, body: Vec<Node>| -> (f32, Vec<(f32, f32, f32, f32)>) {
        let t = tree(css, body);
        let m = &t.root.children[0].children[0];
        (m.height, m.children.iter().map(|c| (c.x, c.y, c.width, c.height)).collect())
    };
    check!("multicol-balanced", mcols(
        "body{margin:0} .m{columns:2;column-gap:20px;width:420px} .a{height:50px}",
        vec![dv("m", vec![dv("a", vec![]), dv("a", vec![]),
            dv("a", vec![]), dv("a", vec![])])])
        == (100.0, vec![(0.0, 0.0, 200.0, 50.0), (0.0, 50.0, 200.0, 50.0),
            (220.0, 0.0, 200.0, 50.0), (220.0, 50.0, 200.0, 50.0)]));
    // FINDING: balance tolerance (+0.5 in the unbreakable
    // move test) settles ~0.5 short: height 119.51 for two
    // 60px items, third item starts at y=0.49 and its
    // bottom overflows the container.
    let (h, cols) = mcols(
        "body{margin:0} .m{columns:2;column-gap:0;width:200px} \
         .a{height:60px;break-inside:avoid}",
        vec![dv("m", vec![dv("a", vec![]), dv("a", vec![]), dv("a", vec![])])]);
    check!("multicol-balance-short-finding", approx(h, 119.51)
        && cols[2].0 == 100.0 && approx(cols[2].1, 0.49));
    check!("multicol-fill-auto", mcols(
        "body{margin:0} .m{columns:3;column-gap:0;width:300px;height:100px;column-fill:auto} .a{height:50px}",
        vec![dv("m", vec![dv("a", vec![]), dv("a", vec![]),
            dv("a", vec![]), dv("a", vec![])])])
        == (100.0, vec![(0.0, 0.0, 100.0, 50.0), (0.0, 50.0, 100.0, 50.0),
            (100.0, 0.0, 100.0, 50.0), (100.0, 50.0, 100.0, 50.0)]));
    // Spanner splits segments; the lone 50px block before
    // it fragments 25/25 across the two columns.
    check!("multicol-spanner", mcols(
        "body{margin:0} .m{columns:2;column-gap:0;width:200px} \
         .a{height:50px} .s{column-span:all;height:20px}",
        vec![dv("m", vec![dv("a", vec![]), dv("s", vec![]),
            dv("a", vec![]), dv("a", vec![])])])
        == (95.0, vec![(0.0, 0.0, 100.0, 25.0), (100.0, 0.0, 100.0, 25.0),
            (0.0, 25.0, 200.0, 20.0), (0.0, 45.0, 100.0, 50.0),
            (100.0, 45.0, 100.0, 50.0)]));
    let t = tree(
        "body{margin:0} .m{columns:2;column-gap:20px;width:420px;column-rule:4px solid red} .a{height:50px}",
        vec![dv("m", vec![dv("a", vec![]), dv("a", vec![]),
            dv("a", vec![]), dv("a", vec![])])]);
    let rule = find(&t.root, "#column-rule").unwrap();
    check!("multicol-rule", (rule.x, rule.y, rule.width, rule.height)
        == (208.0, 0.0, 4.0, 100.0));
    check!("multicol-break-before", mcols(
        "body{margin:0} .m{columns:2;column-gap:0;width:200px;height:100px;column-fill:auto} \
         .a{height:30px} .b{height:30px;break-before:column}",
        vec![dv("m", vec![dv("a", vec![]), dv("b", vec![]), dv("a", vec![])])]).1
        == vec![(0.0, 0.0, 100.0, 30.0), (100.0, 0.0, 100.0, 30.0),
            (100.0, 30.0, 100.0, 30.0)]);
    check!("multicol-rtl", mcols(
        "body{margin:0} .m{columns:2;column-gap:0;width:400px;direction:rtl;height:100px;column-fill:auto} \
         .a{height:60px;break-inside:avoid}",
        vec![dv("m", vec![dv("a", vec![]), dv("a", vec![])])]).1
        == vec![(200.0, 0.0, 200.0, 60.0), (0.0, 0.0, 200.0, 60.0)]);
    check!("multicol-tall-fragment", mcols(
        "body{margin:0} .m{columns:2;column-gap:0;width:200px} .a{height:150px}",
        vec![dv("m", vec![dv("a", vec![])])])
        == (75.0, vec![(0.0, 0.0, 100.0, 75.0), (100.0, 0.0, 100.0, 75.0)]));
    // FINDING: balance probe-down shrinks below the tallest
    // unbreakable item when sparse columns still fit the
    // count: two 50px items in 3 columns balance to a
    // 17.71px container, second item in column 3 at y=14.57,
    // both overflowing the container height.
    let (h, cols) = mcols(
        "body{margin:0} .m{columns:3;column-gap:0;width:300px} \
         .a{height:50px;break-inside:avoid}",
        vec![dv("m", vec![dv("a", vec![]), dv("a", vec![])])]);
    check!("multicol-balance-shrink-finding", approx(h, 17.71)
        && cols[0] == (0.0, 0.0, 100.0, 50.0)
        && cols[1].0 == 200.0 && approx(cols[1].1, 14.57));
    // Slice 6: multicol text lays out in both columns.
    // FINDING: balancing slices the two 19.2px lines to a
    // 10.2px container; second-column atoms start at y=9
    // and overflow it (balance probe-down, slice 5).
    let (h, cols) = mcols("body{margin:0} .m{columns:2;width:200px}",
        vec![dv("m", vec![txt("hello world foo bar")])]);
    check!("multicol-text", approx(h, 10.2) && cols.len() == 7
        && approx(cols[0].2, 42.0) && approx(cols[4].0, 108.0)
        && approx(cols[4].1, 9.0));
    // FINDING: fragment slicing caps at end_col+257; a
    // 1000px block in 1px columns emits 257 fragments
    // (257px of height) and drops the rest.
    let t = tree(
        "body{margin:0} .m{columns:2;column-gap:0;width:200px;height:1px;column-fill:auto} .a{height:1000px}",
        vec![dv("m", vec![dv("a", vec![])])]);
    let m = &t.root.children[0].children[0];
    check!("multicol-fragment-cap-finding", m.children.len() == 257
        && m.children.iter().map(|c| c.height).sum::<f32>() == 257.0);
    // BFC recognition (establishes_bfc direct).
    let bfc = |css: &str| {
        let t = tree(css, vec![dv("", vec![])]);
        establishes_bfc(find(&t.root, "div").unwrap())
    };
    check!("bfc-variants", bfc("div{overflow:hidden}")
        && !bfc("div{overflow:clip}") && bfc("div{display:flow-root}")
        && bfc("div{float:left}") && bfc("div{position:absolute}")
        && bfc("div{display:inline-block}") && bfc("div{columns:2}")
        && !bfc("div{}"));
    // FINDING: contain:layout does not establish a BFC here
    // (no containment arm in establishes_bfc).
    check!("bfc-contain-layout-finding", !bfc("div{contain:layout}"));
    // BFC margin does not collapse through; child's margin
    // stays inside. Non-BFC collapses through to the top.
    let t = tree("body{margin:0} .a{overflow:hidden;margin-top:10px} .b{margin-top:30px;height:10px}",
        vec![dv("a", vec![dv("b", vec![])])]);
    let a = &t.root.children[0].children[0];
    check!("bfc-margin-contained", a.y == 0.0 && a.height == 40.0
        && a.children[0].y == 30.0 && t.root.children[0].y == 10.0);
    let t = tree("body{margin:0} .a{margin-top:10px} .b{margin-top:30px;height:10px}",
        vec![dv("a", vec![dv("b", vec![])])]);
    check!("margin-collapse-through-top-real",
        t.root.children[0].y == 30.0
        && t.root.children[0].children[0].children[0].y == 0.0);
    check!("margin-collapse-through-bottom", kids(
        "body{margin:0} .b{height:10px;margin-bottom:40px} .c{height:10px;margin-top:10px}",
        vec![dv("a", vec![dv("b", vec![])]), dv("c", vec![])])[1].1 == 50.0);
    check!("bfc-beside-float", kids(
        "body{margin:0} .f{float:left;width:100px;height:50px} .b{overflow:hidden;height:20px} .c{height:20px}",
        vec![dv("f", vec![]), dv("b", vec![]), dv("c", vec![])])
        == vec![(0.0, 0.0, 100.0, 50.0), (100.0, 0.0, 700.0, 20.0),
            (0.0, 20.0, 800.0, 20.0)]);
    check!("bfc-too-wide-for-float", kids(
        "body{margin:0} .f{float:left;width:500px;height:50px} .b{overflow:hidden;width:400px;height:20px}",
        vec![dv("f", vec![]), dv("b", vec![])])[1] == (0.0, 50.0, 400.0, 20.0));
    check!("flow-root-contains-float", kids(
        "body{margin:0} .a{display:flow-root} .f{float:left;width:100px;height:50px}",
        vec![dv("a", vec![dv("f", vec![])])])[0].3 == 50.0);
    // Leading clearance inhibits collapse-through: the
    // cleared child is pushed below the float, margin
    // absorbed.
    let t = tree("body{margin:0} .f{float:left;width:100px;height:50px} .a{margin-top:30px} .c{clear:left;height:10px}",
        vec![dv("f", vec![]), dv("a", vec![dv("c", vec![])])]);
    let a = &t.root.children[0].children[1];
    check!("leading-clear-inhibits-collapse",
        a.y == 0.0 && a.children[0].y == 50.0 && a.height == 60.0);
    // Margins collapse through a leading empty box inside
    // a wrapper: max(5, 20, 30, 10) = 30 below the 10px box.
    check!("empty-box-collapse-through", kids(
        "body{margin:0} .a{height:10px} .o{margin-top:5px} .e{margin:20px 0 30px} .b{margin-top:10px;height:10px}",
        vec![dv("a", vec![]), dv("o", vec![dv("e", vec![]), dv("b", vec![])])])[1].1
        == 40.0);
    // Slice 7: natural_height real -- a min-height that
    // does not constrain (content 200 > min 100) no longer
    // separates the bottom margin estimate; sibling at
    // 200 + collapsed 40 = 240.
    check!("minheight-margin-natural", kids(
        "body{margin:0} .a{min-height:100px} .g{height:200px} .b{margin-bottom:40px} .c{height:10px}",
        vec![dv("a", vec![dv("b", vec![dv("g", vec![])])]), dv("c", vec![])])[1].1
        == 240.0);
    // is_self_collapsing direct: empty yes, padded no,
    // float-only child still yes.
    let t = tree("body{margin:0} .p{padding-top:1px} .f{float:left;width:10px;height:10px}",
        vec![dv("e", vec![]), dv("p", vec![]), dv("o", vec![dv("f", vec![])])]);
    let body = &t.root.children[0];
    check!("is-self-collapsing-direct",
        is_self_collapsing(&body.children[0], 800.0, None, &ctx)
        && !is_self_collapsing(&body.children[1], 800.0, None, &ctx)
        && is_self_collapsing(&body.children[2], 800.0, None, &ctx));
    // sanitize_text_styles: box model reset, font/colour kept.
    let t = tree(
        "div{width:100px;background:red;opacity:.5;color:blue;font-size:20px;border:2px solid green}",
        vec![dv("", vec![txt("hi")])]);
    let tx = &find(&t.root, "div").unwrap().children[0];
    check!("sanitize-text-styles", tx.styles.width.is_none()
        && tx.styles.background_color.is_none() && tx.styles.opacity == 1.0
        && rgba(tx.styles.color) == Some((0, 0, 255, 255))
        && tx.styles.font_size == 20.0
        && tx.styles.margin == ["0", "0", "0", "0"]
        && tx.styles.border_width == ["0", "0", "0", "0"]);
    // FINDING: sanitize does not reset grid/flex/break/rule
    // properties; text atoms carry them.
    let t = tree(
        "div{grid-column-start:main;flex-direction:column;break-before:column;column-rule:4px solid red}",
        vec![dv("", vec![txt("hi")])]);
    let tx = &find(&t.root, "div").unwrap().children[0];
    check!("sanitize-keeps-grid-flex-break-finding",
        tx.styles.grid_column_start.as_deref() == Some("main")
        && tx.styles.break_before == "column"
        && tx.styles.column_rule_width.as_deref() == Some("4px"));
    // split_text_children shapes (via tree; block layout
    // splits) and idempotence direct.
    let atoms = |css: &str, text: &str| -> Vec<Option<String>> {
        let t = tree(css, vec![Node::Element(el("p", &[], vec![txt(text)]))]);
        find(&t.root, "p").unwrap().children.iter()
            .map(|c| c.text.clone()).collect()
    };
    let some = |v: &[&str]| -> Vec<Option<String>> {
        v.iter().map(|s| Some(s.to_string())).collect()
    };
    check!("split-words-hyphen", atoms("", "hello   world-foo bar")
        == some(&["hello", " ", "world-", "foo", " ", "bar"]));
    check!("split-pre", atoms("p{white-space:pre}", "a\nb\n\nc")
        == vec![Some("a".into()), None, Some("b".into()), None, None,
            Some("c".into())]);
    check!("split-preline", atoms("p{white-space:pre-line}", "a  b\nc  d")
        == vec![Some("a b".into()), None, Some("c d".into())]);
    check!("split-nowrap-breakall",
        atoms("p{white-space:nowrap}", "a b") == some(&["a", " ", "b"])
        && atoms("p{word-break:break-all}", "ab cd")
            == some(&["a", "b", " ", "c", "d"]));
    check!("split-ws-nbsp-edge", atoms("", "   ") == some(&[" "])
        && atoms("", "a\u{a0}b c") == some(&["a\u{a0}b", " ", "c"])
        && atoms("", "  hi  ") == some(&[" ", "hi", " "]));
    let mut t = tree("", vec![Node::Element(el("p", &[], vec![txt("a b")]))]);
    split_text_children(&mut t.root.children[0].children[0]);
    check!("split-idempotent",
        t.root.children[0].children[0].children.len() == 3);
    // Inline-atom baseline/ascent helpers (16px font:
    // ascent 0.92em, normal line-height 1.2em).
    let mut t = tree("body{margin:0} div{font-size:16px}",
        vec![dv("", vec![txt("hi")])]);
    let tx = &mut t.root.children[0].children[0].children[0];
    let (asc, desc) = atom_ascent_descent(tx, &ctx);
    check!("atom-text-ascent-descent", approx(asc, 14.72) && approx(desc, 4.48)
        && approx(atom_baseline_offset(tx, &ctx), 14.72));
    tx.styles.vertical_align = VerticalAlign::Sub;
    let sub = va_baseline_shift(tx, &ctx);
    tx.styles.vertical_align = VerticalAlign::Super;
    let sup = va_baseline_shift(tx, &ctx);
    tx.styles.vertical_align = VerticalAlign::Baseline;
    tx.styles.vertical_align_len = Some("50%".into());
    check!("va-baseline-shift", approx(sub, 2.4) && approx(sup, -5.6)
        && approx(va_baseline_shift(tx, &ctx), -9.6));
    tx.styles.vertical_align = VerticalAlign::Middle;
    let mid = va_placement_rel_baseline(tx, 16.0, &ctx);
    tx.styles.vertical_align = VerticalAlign::TextTop;
    let tt = va_placement_rel_baseline(tx, 16.0, &ctx);
    tx.styles.vertical_align = VerticalAlign::TextBottom;
    check!("va-placement", approx(mid, -13.6) && approx(tt, -14.72)
        && approx(va_placement_rel_baseline(tx, 16.0, &ctx), -14.72));
    // Slice 7: first/last baseline real -- the inline-block
    // atom's baseline is its text baseline (14.72 at 16px),
    // not the bottom margin edge.
    let mut t = tree("body{margin:0} .a{display:inline-block}",
        vec![dv("a", vec![txt("x")])]);
    let a = &mut t.root.children[0].children[0];
    a.height = 20.0;
    a.margin.bottom = 5.0;
    check!("atom-inline-block-baseline",
        approx(atom_baseline_offset(a, &ctx), 14.72)
        && approx(atom_ascent_descent(a, &ctx).0, 14.72)
        && approx(atom_ascent_descent(a, &ctx).1, 5.28));

    // ---- slice 6: inline fragmentation (16254-17536) ----
    // Boundary font: 0.525em/char, so at 16px a char is
    // 8.4px, "hello"/"world" 42, "foo" 25.2, space 8.4;
    // normal line-height 19.2. Vectors pin line-breaking
    // arithmetic against that boundary, not glyph advances.
    let sp = |cls: &str, kids_: Vec<Node>| {
        Node::Element(el("span", &[("class", cls)], kids_))
    };
    let atoms = |css: &str, body: Vec<Node>| -> (f32, Vec<(f32, f32, f32, f32)>) {
        let t = tree(css, body);
        let a = &t.root.children[0].children[0];
        (a.height, a.children.iter()
            .map(|c| (c.x, c.y, c.width, c.height)).collect())
    };
    // Wrap: hello+space+world = 92.4 fits 100, foo wraps.
    let (h, a) = atoms("body{margin:0} .a{width:100px;font-size:16px}",
        vec![dv("a", vec![txt("hello world foo bar")])]);
    check!("inline-wrap", approx(h, 38.4) && approx(a[0].2, 42.0)
        && approx(a[2].0, 50.4) && a[4].0 == 0.0 && approx(a[4].1, 19.2)
        && approx(a[6].0, 33.6));
    // FINDING: a trimmed line-edge space keeps width 0 but
    // content_width 8.4 and stale 0,0 placement.
    let t = tree("body{margin:0} .a{width:100px;font-size:16px}",
        vec![dv("a", vec![txt("hello world foo")])]);
    let trimmed = &t.root.children[0].children[0].children[3];
    check!("inline-trimmed-space-finding", trimmed.text.as_deref() == Some(" ")
        && trimmed.width == 0.0 && approx(trimmed.content_width, 8.4)
        && (trimmed.x, trimmed.y) == (0.0, 0.0));
    // Alignment: centre/right/justify on a 200px line
    // (content 193.2, leftover 6.8; justify spreads it
    // over the 4 spaces, last line stays left).
    let (h, a) = atoms(
        "body{margin:0} .a{width:200px;font-size:16px;text-align:center}",
        vec![dv("a", vec![txt("hello world foo bar baz qux")])]);
    check!("inline-align-centre", approx(h, 38.4) && approx(a[0].0, 3.4)
        && approx(a[10].0, 87.4));
    let (_, a) = atoms(
        "body{margin:0} .a{width:200px;font-size:16px;text-align:right}",
        vec![dv("a", vec![txt("hello world foo bar baz qux")])]);
    check!("inline-align-right", approx(a[0].0, 6.8) && approx(a[10].0, 174.8));
    let (_, a) = atoms(
        "body{margin:0} .a{width:200px;font-size:16px;text-align:justify}",
        vec![dv("a", vec![txt("hello world foo bar baz qux")])]);
    check!("inline-justify", a[0].0 == 0.0 && approx(a[2].0, 52.1)
        && approx(a[8].0, 174.8) && a[10].0 == 0.0);
    let (_, a) = atoms(
        "body{margin:0} .a{width:200px;font-size:16px;text-align:justify;text-align-last:center}",
        vec![dv("a", vec![txt("hello world foo bar baz qux")])]);
    check!("inline-justify-last-centre", approx(a[10].0, 87.4));
    // Decorated span fragments across lines: padding/border/
    // margin extras on first/last fragment only, sides
    // [top,right,bottom,left] sliced.
    let t = tree(
        "body{margin:0} .a{width:100px;font-size:16px} \
         .s{padding:0 10px;border:2px solid red;margin:0 5px}",
        vec![dv("a", vec![txt("hello "), sp("s", vec![txt("world foo bar")]),
            txt(" baz")])]);
    let a = &t.root.children[0].children[0];
    let span = &a.children[2];
    check!("inline-span-fragments", approx(a.height, 57.6)
        && span.inline_fragments.len() == 2
        && approx(span.inline_fragments[0].w, 87.6)
        && span.inline_fragments[0].sides == [true, false, true, true]
        && approx(span.inline_fragments[1].x, -5.0)
        && approx(span.inline_fragments[1].y, 19.2)
        && approx(span.inline_fragments[1].w, 37.2)
        && span.inline_fragments[1].sides == [true, true, true, false]
        && approx(span.x, 5.0) && approx(span.children[0].x, 12.0));
    // Nested decorated spans both fragment.
    let t = tree(
        "body{margin:0} .a{width:100px;font-size:16px} \
         .s{padding:0 8px} .t{padding:0 4px;border:1px solid red}",
        vec![dv("a", vec![sp("s", vec![txt("hello "),
            sp("t", vec![txt("world foo")])])])]);
    let outer = &t.root.children[0].children[0].children[0];
    check!("inline-nested-span-fragments", outer.inline_fragments.len() == 2
        && outer.children[2].inline_fragments.len() == 1
        && approx(outer.children[2].children[0].x, 5.0));
    // inline_expandable eligibility (direct).
    let expandable = |css: &str| {
        let t = tree(css, vec![sp("s", vec![txt("hello world")])]);
        inline_expandable(&t.root.children[0].children[0], false)
    };
    check!("inline-expandable", expandable("body{margin:0} .s{padding:0 5px}")
        && !expandable("body{margin:0} .s{padding:0 5px;opacity:0.5}")
        && !expandable("body{margin:0} .s{padding:0 5px;white-space:nowrap}")
        && !expandable("body{margin:0} .s{padding:0 5px;width:50px}")
        && !expandable("body{margin:0} .s{padding:0 5px;vertical-align:top}"));
    // Forced break, line-height scaling.
    let (h, a) = atoms("body{margin:0} .a{font-size:16px}",
        vec![dv("a", vec![txt("hello"),
            Node::Element(el("br", &[], vec![])), txt("world")])]);
    check!("inline-br", approx(h, 38.4) && approx(a[1].0, 42.0)
        && a[2].0 == 0.0 && approx(a[2].1, 19.2));
    let lh = |v: &str| atoms(
        &format!("body{{margin:0}} .a{{font-size:16px;line-height:{v}}}"),
        vec![dv("a", vec![txt("hello")])]).0;
    check!("inline-line-height", lh("1") == 16.0 && lh("2") == 32.0
        && lh("10px") == 10.0 && approx(lh("normal"), 19.2));
    // Vertical align: 40px inline-blocks (middle/top/bottom
    // all at line top here), sub/super shift text atoms.
    let (h, a) = atoms(
        "body{margin:0} .a{font-size:16px} \
         .i{display:inline-block;width:20px;height:40px;vertical-align:middle} \
         .j{display:inline-block;width:20px;height:40px;vertical-align:top} \
         .k{display:inline-block;width:20px;height:40px;vertical-align:bottom} \
         .s{vertical-align:sub} .u{vertical-align:super}",
        vec![dv("a", vec![txt("hi "), sp("i", vec![]), sp("j", vec![]),
            sp("k", vec![]), sp("s", vec![txt("sub")]),
            sp("u", vec![txt("sup")])])]);
    check!("inline-vertical-align", h == 40.0 && approx(a[0].1, 9.28)
        && a[2].1 == 0.0 && a[3].1 == 0.0 && a[4].1 == 0.0
        && approx(a[5].1, 11.68) && approx(a[6].1, 3.68));
    // Inline-block with text: slice 7 real first baseline,
    // so the line is one 19.2 line height.
    let (h, a) = atoms(
        "body{margin:0} .a{font-size:16px} .i{display:inline-block}",
        vec![dv("a", vec![txt("hi "), sp("i", vec![txt("inside text")])])]);
    check!("inline-block-text-baseline", approx(h, 19.2)
        && approx(a[2].2, 92.4) && a[2].1 == 0.0);
    // Float shortens line boxes; full width resumes below it.
    let (h, a) = atoms(
        "body{margin:0} .a{width:200px;font-size:16px} \
         .f{float:left;width:60px;height:40px}",
        vec![dv("a", vec![dv("f", vec![]),
            txt("hello world foo bar baz qux hello world foo bar")])]);
    check!("inline-float-shortens-lines", approx(h, 76.8)
        && approx(a[1].0, 60.0) && approx(a[7].0, 60.0)
        && approx(a[7].1, 19.2) && a[19].0 == 0.0
        && approx(a[19].1, 57.6));
    // RTL paragraph: atoms in visual order (boundary bidi
    // stub), line right-aligned by start.
    let (_, a) = atoms(
        "body{margin:0} .a{width:200px;font-size:16px;direction:rtl}",
        vec![dv("a", vec![txt("hello world")])]);
    check!("inline-rtl-boundary", approx(a[0].0, 158.0)
        && approx(a[1].0, 149.6) && approx(a[2].0, 107.6));
    // Nowrap overflows on one line; pre breaks at newline
    // and keeps the rest of the line together.
    let (h, a) = atoms(
        "body{margin:0} .a{width:100px;font-size:16px;white-space:nowrap}",
        vec![dv("a", vec![txt("hello world foo")])]);
    check!("inline-nowrap", approx(h, 19.2) && approx(a[4].0, 100.8));
    let (h, a) = atoms(
        "body{margin:0} .a{width:100px;font-size:16px;white-space:pre}",
        vec![dv("a", vec![txt("hello\nworld foo")])]);
    check!("inline-pre", approx(h, 38.4) && approx(a[2].2, 75.6)
        && approx(a[2].1, 19.2));
    // Text indent applies to the first line only.
    let (_, a) = atoms(
        "body{margin:0} .a{width:200px;font-size:16px;text-indent:30px}",
        vec![dv("a", vec![txt("hello world foo bar baz")])]);
    check!("inline-text-indent", a[0].0 == 30.0 && a[8].0 == 0.0
        && approx(a[8].1, 19.2));
    // Hyphen is a break opportunity; a long word overflows
    // whole, overflow-wrap:anywhere breaks it per char
    // (break-word deliberately does not, per source).
    let (h, a) = atoms("body{margin:0} .a{width:80px;font-size:16px}",
        vec![dv("a", vec![txt("hello-world foo")])]);
    check!("inline-hyphen-break", approx(h, 38.4) && approx(a[0].2, 50.4)
        && a[1].0 == 0.0 && approx(a[1].1, 19.2));
    let (h, a) = atoms("body{margin:0} .a{width:50px;font-size:16px}",
        vec![dv("a", vec![txt("helloextraordinarily world")])]);
    check!("inline-long-word-overflow", approx(h, 38.4) && approx(a[0].2, 168.0));
    let (h, _) = atoms(
        "body{margin:0} .a{width:50px;font-size:16px;overflow-wrap:anywhere}",
        vec![dv("a", vec![txt("helloextraordinarily world")])]);
    check!("inline-overflow-wrap-anywhere", approx(h, 96.0));
    // FINDING: word-spacing is not implemented anywhere in
    // layout (no field); the space stays 8.4 at 10px.
    let (_, a) = atoms(
        "body{margin:0} .a{width:200px;font-size:16px;word-spacing:10px}",
        vec![dv("a", vec![txt("hello world")])]);
    check!("inline-word-spacing-finding", approx(a[1].2, 8.4)
        && approx(a[2].0, 50.4));
    // FINDING: ::first-line font-size applies to the strut
    // and atom styles after measurement: line is 38.4 but
    // atoms keep 16px width/height (42/19.2, fs now 32).
    let t = tree(
        "body{margin:0} .a{width:100px;font-size:16px} \
         .a::first-line{font-size:32px}",
        vec![dv("a", vec![txt("hello world foo")])]);
    let a = &t.root.children[0].children[0];
    check!("inline-first-line-finding", approx(a.height, 57.6)
        && a.children[0].styles.font_size == 32.0
        && approx(a.children[0].width, 42.0)
        && approx(a.children[0].height, 19.2)
        && approx(a.children[0].y, 14.72));
    // Empty inline atom (only an abspos child): zero-height
    // line, empty_inline_atom real.
    let t = tree(
        "body{margin:0} .a{font-size:16px} \
         .p{position:absolute;width:10px;height:10px}",
        vec![dv("a", vec![sp("", vec![sp("p", vec![])])])]);
    let a = &t.root.children[0].children[0];
    check!("inline-empty-atom", a.height == 0.0
        && empty_inline_atom(&a.children[0])
        && a.children[0].children[0].width == 10.0);
    // Negative inline margins pull the segment back inside
    // the line; owner/fragment width includes the margin
    // extent (136 for 126 of text + 10 padding).
    let t = tree(
        "body{margin:0} .a{width:100px;font-size:16px} \
         .s{margin:0 -20px;padding:0 5px}",
        vec![dv("a", vec![sp("s", vec![txt("hello world foo")])])]);
    let a = &t.root.children[0].children[0];
    let span = &a.children[0];
    check!("inline-negative-margin-span", approx(a.height, 19.2)
        && approx(span.x, -20.0) && approx(span.width, 136.0)
        && span.inline_fragments.len() == 1);
    // Multicol text now fragments across columns (full
    // geometry in the slice-5 re-pin above): two columns
    // of lines, container height from balancing.
    let (h, a) = atoms(
        "body{margin:0} .a{columns:2;column-gap:20px;width:320px;font-size:16px}",
        vec![dv("a", vec![txt(
            "hello world foo bar baz qux hello world foo bar baz qux")])]);
    check!("inline-multicol-text-columns", approx(h, 38.4)
        && approx(a[14].0, 170.0) && a[14].1 == 0.0);


    // ---- slice 7: flex layout + baselines + natural
    // height (17537-21052) ----
    // Item geometry helper: children of the body's first
    // child (the flex container), parent-relative.
    let items = |css: &str, body: Vec<Node>| -> Vec<(f32, f32, f32, f32)> {
        let t = tree(css, body);
        t.root.children[0].children[0].children.iter()
            .map(|c| (c.x, c.y, c.width, c.height)).collect()
    };
    let three = || vec![dv("i", vec![]), dv("i", vec![]), dv("i", vec![])];
    check!("flex-row", items(
        "body{margin:0} .f{display:flex;width:300px} .i{width:50px;height:20px}",
        vec![dv("f", three())])
        == vec![(0.0,0.0,50.0,20.0),(50.0,0.0,50.0,20.0),(100.0,0.0,50.0,20.0)]);
    check!("flex-grow", items(
        "body{margin:0} .f{display:flex;width:300px} .i{flex:1;height:20px} .j{flex:2;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("j", vec![])])])
        == vec![(0.0,0.0,100.0,20.0),(100.0,0.0,200.0,20.0)]);
    check!("flex-grow-max-clamp", items(
        "body{margin:0} .f{display:flex;width:300px} .i{flex:1;max-width:80px;height:20px} .j{flex:1;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("j", vec![])])])
        == vec![(0.0,0.0,80.0,20.0),(80.0,0.0,220.0,20.0)]);
    check!("flex-shrink", items(
        "body{margin:0} .f{display:flex;width:100px} .i{width:80px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])
        == vec![(0.0,0.0,50.0,20.0),(50.0,0.0,50.0,20.0)]);
    check!("flex-shrink-min-width", items(
        "body{margin:0} .f{display:flex;width:100px} .i{width:80px;min-width:60px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])
        == vec![(0.0,0.0,60.0,20.0),(60.0,0.0,60.0,20.0)]);
    check!("flex-shrink0-overflow", items(
        "body{margin:0} .f{display:flex;width:100px} .i{width:80px;height:20px;flex-shrink:0}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])[1].0 == 80.0);
    // Automatic minimum size: long unbreakable text floors
    // the item at min-content (126) and it overflows.
    let v = items(
        "body{margin:0} .f{display:flex;width:100px} .i{height:20px;font-size:16px}",
        vec![dv("f", vec![dv("i", vec![txt("hellohellohello")])])]);
    check!("flex-auto-min-content", approx(v[0].2, 126.0));
    check!("flex-basis", items(
        "body{margin:0} .f{display:flex;width:300px} .i{flex-basis:80px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])[1].0 == 80.0);
    check!("flex-basis-pct", items(
        "body{margin:0} .f{display:flex;width:200px} .i{flex-basis:25%;height:20px}",
        vec![dv("f", vec![dv("i", vec![])])])[0].2 == 50.0);
    check!("flex-justify-space-between", items(
        "body{margin:0} .f{display:flex;width:300px;justify-content:space-between} .i{width:50px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])[1].0 == 250.0);
    check!("flex-justify-center", items(
        "body{margin:0} .f{display:flex;width:300px;justify-content:center} .i{width:50px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])[0].0 == 100.0);
    check!("flex-gap", items(
        "body{margin:0} .f{display:flex;width:300px;gap:10px} .i{width:50px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])[1].0 == 60.0);
    check!("flex-gap-pct", items(
        "body{margin:0} .f{display:flex;width:200px;column-gap:10%} .i{width:50px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])[1].0 == 70.0);
    check!("flex-order", items(
        "body{margin:0} .f{display:flex;width:300px} .i{width:50px;height:20px} .o{order:-1}",
        vec![dv("f", vec![dv("i", vec![]), dv("i o", vec![])])])
        == vec![(50.0,0.0,50.0,20.0),(0.0,0.0,50.0,20.0)]);
    check!("flex-row-reverse", items(
        "body{margin:0} .f{display:flex;flex-direction:row-reverse;width:300px} .i{width:50px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])
        == vec![(250.0,0.0,50.0,20.0),(200.0,0.0,50.0,20.0)]);
    check!("flex-rtl-row", items(
        "body{margin:0} .f{display:flex;width:300px;direction:rtl} .i{width:50px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])[0].0 == 250.0);
    check!("flex-column", items(
        "body{margin:0} .f{display:flex;flex-direction:column;width:200px} .i{height:30px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])
        == vec![(0.0,0.0,200.0,30.0),(0.0,30.0,200.0,30.0)]);
    check!("flex-column-reverse", items(
        "body{margin:0} .f{display:flex;flex-direction:column-reverse;width:200px;height:100px} .i{height:30px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])
        == vec![(0.0,70.0,200.0,30.0),(0.0,40.0,200.0,30.0)]);
    check!("flex-column-grow", items(
        "body{margin:0} .f{display:flex;flex-direction:column;width:200px;height:300px} .i{flex:1}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])
        == vec![(0.0,0.0,200.0,150.0),(0.0,150.0,200.0,150.0)]);
    check!("flex-wrap", items(
        "body{margin:0} .f{display:flex;flex-wrap:wrap;width:120px} .i{width:50px;height:20px}",
        vec![dv("f", three())])[2] == (0.0, 20.0, 50.0, 20.0));
    check!("flex-wrap-reverse", items(
        "body{margin:0} .f{display:flex;flex-wrap:wrap-reverse;width:120px} .i{width:50px;height:20px}",
        vec![dv("f", three())])
        == vec![(0.0,20.0,50.0,20.0),(50.0,20.0,50.0,20.0),(0.0,0.0,50.0,20.0)]);
    check!("flex-align-center", items(
        "body{margin:0} .f{display:flex;width:300px;height:100px;align-items:center} .i{width:50px;height:20px}",
        vec![dv("f", vec![dv("i", vec![])])])[0].1 == 40.0);
    check!("flex-align-self-end", items(
        "body{margin:0} .f{display:flex;width:300px;height:100px} .i{width:50px;height:20px;align-self:flex-end}",
        vec![dv("f", vec![dv("i", vec![])])])[0].1 == 80.0);
    check!("flex-align-stretch", items(
        "body{margin:0} .f{display:flex;width:300px;height:80px} .i{width:50px}",
        vec![dv("f", vec![dv("i", vec![txt("x")])])])[0].3 == 80.0);
    check!("flex-align-content-between", items(
        "body{margin:0} .f{display:flex;flex-wrap:wrap;width:120px;height:100px;align-content:space-between} .i{width:50px;height:20px}",
        vec![dv("f", three())])[2].1 == 80.0);
    // Baseline alignment: 16px item drops 14.72 so its
    // baseline meets the 32px item's (29.44).
    let v = items(
        "body{margin:0} .f{display:flex;width:300px;align-items:baseline;font-size:16px} .big{font-size:32px}",
        vec![dv("f", vec![dv("", vec![txt("small")]), dv("big", vec![txt("big")])])]);
    check!("flex-align-baseline", approx(v[0].1, 14.72) && v[1].1 == 0.0
        && approx(v[0].3, 19.2) && approx(v[1].3, 38.4));
    // Last-baseline: single-line item aligns to the tall
    // item's last (third) line baseline.
    let v = items(
        "body{margin:0} .f{display:flex;width:300px;align-items:last baseline;font-size:16px} .i{width:80px}",
        vec![dv("f", vec![dv("i", vec![txt("one two three four five")]),
                          dv("", vec![txt("x")])])]);
    check!("flex-align-last-baseline", approx(v[1].1, 38.4));
    check!("flex-margin-auto", items(
        "body{margin:0} .f{display:flex;width:300px} .i{width:50px;height:20px;margin-left:auto}",
        vec![dv("f", vec![dv("i", vec![])])])[0].0 == 250.0);
    check!("flex-abspos-child", items(
        "body{margin:0} .f{display:flex;width:300px;position:relative} .i{width:50px;height:20px} .a{position:absolute;right:0;top:0;width:10px;height:10px}",
        vec![dv("f", vec![dv("i", vec![]), dv("a", vec![])])])[1].0 == 290.0);
    // Anonymous text item wraps the text run.
    let t = tree("body{margin:0} .f{display:flex;width:300px;font-size:16px}",
        vec![dv("f", vec![txt("hello world")])]);
    let f = &t.root.children[0].children[0];
    check!("flex-anonymous-text-item", f.children.len() == 1
        && f.children[0].tag == "#text-item"
        && approx(f.children[0].width, 92.4) && approx(f.height, 19.2));
    // Pure-whitespace text generates no item; empty flex
    // container is zero height.
    check!("flex-whitespace-no-item", kids(
        "body{margin:0} .f{display:flex;width:300px;font-size:16px}",
        vec![dv("f", vec![txt("   ")])])[0].3 == 0.0);
    check!("flex-empty", kids(
        "body{margin:0} .f{display:flex;width:300px}",
        vec![dv("f", vec![])])[0] == (0.0, 0.0, 300.0, 0.0));
    // Inline-flex shrink-to-fit width.
    check!("inline-flex-shrink", kids(
        "body{margin:0} .f{display:inline-flex} .i{width:50px;height:20px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])[0]
        == (0.0, 0.0, 100.0, 20.0));
    // Nested flex.
    let t = tree(
        "body{margin:0} .f{display:flex;width:300px} .n{display:flex;width:100px} .i{width:30px;height:20px}",
        vec![dv("f", vec![dv("n", vec![dv("i", vec![]), dv("i", vec![])])])]);
    let n = &t.root.children[0].children[0].children[0];
    check!("flex-nested", n.children[1].x == 30.0 && n.height == 20.0);
    // Vertical writing mode: row main axis is vertical,
    // items progress down the right side (vertical-rl).
    check!("flex-vertical-rl", items(
        "body{margin:0} .f{display:flex;writing-mode:vertical-rl;height:200px;width:100px} .i{width:30px;height:40px}",
        vec![dv("f", vec![dv("i", vec![]), dv("i", vec![])])])
        == vec![(70.0,0.0,30.0,40.0),(70.0,40.0,30.0,40.0)]);
    // distribute / balance_partition / flex_axes direct.
    check!("distribute", distribute(Justify::SpaceBetween, 100.0, 3) == (0.0, 50.0)
        && distribute(Justify::SpaceAround, 100.0, 2) == (25.0, 50.0)
        && distribute(Justify::SpaceEvenly, 90.0, 2) == (30.0, 30.0)
        && distribute(Justify::Center, 100.0, 2) == (50.0, 0.0)
        && distribute(Justify::SpaceBetween, 100.0, 1) == (0.0, 0.0)
        && distribute(Justify::SpaceBetween, -50.0, 3) == (0.0, 0.0));
    check!("balance-partition",
        balance_partition(&[50.0, 50.0, 50.0, 50.0], 0.0, 2)
            == vec![vec![0, 1], vec![2, 3]]
        && balance_partition(&[10.0, 20.0], 5.0, 5)
            == vec![vec![0], vec![1]]);
    let t = tree("body{margin:0} .f{display:flex;flex-direction:column-reverse}",
        vec![dv("f", vec![])]);
    check!("flex-axes", flex_axes(&t.root.children[0].children[0])
        == (false, true, false));
    // natural_height / first+last baseline direct: two
    // 19.2 lines at 100px; baselines 14.72 and 33.92.
    let t = tree("body{margin:0} .a{width:100px;font-size:16px}",
        vec![dv("a", vec![txt("hello world foo bar")])]);
    let a = &t.root.children[0].children[0];
    check!("natural-height-text", approx(natural_height(a, 800.0, &ctx), 38.4)
        && approx(first_baseline(a, &ctx).unwrap(), 14.72)
        && approx(last_baseline(a, &ctx).unwrap(), 33.92));
    check!("subtree-percent-height",
        !subtree_has_percent_height(a));
    let t = tree("body{margin:0} .a{height:50%}",
        vec![dv("a", vec![txt("x")])]);
    check!("subtree-percent-height-yes",
        subtree_has_percent_height(&t.root.children[0].children[0]));


    // ---- slice 8: grid tracks/placement/intrinsic
    // (21053-23844; layout_grid 23845 still a D3 stub) ----
    // parse_grid_line direct.
    check!("grid-line-auto", matches!(parse_grid_line(&None), LineSpec::Auto)
        && matches!(parse_grid_line(&Some("auto".into())), LineSpec::Auto)
        && matches!(parse_grid_line(&Some("0".into())), LineSpec::Auto)
        && matches!(parse_grid_line(&Some("".into())), LineSpec::Auto));
    check!("grid-line-numeric", matches!(parse_grid_line(&Some("2".into())),
            LineSpec::Line(Some(2), None))
        && matches!(parse_grid_line(&Some("-1".into())),
            LineSpec::Line(Some(-1), None)));
    check!("grid-line-named", matches!(parse_grid_line(&Some("main".into())),
            LineSpec::Line(None, Some(ref n)) if n == "main")
        && matches!(parse_grid_line(&Some("main 2".into())),
            LineSpec::Line(Some(2), Some(ref n)) if n == "main")
        && matches!(parse_grid_line(&Some("2 main".into())),
            LineSpec::Line(Some(2), Some(ref n)) if n == "main"));
    check!("grid-line-span", matches!(parse_grid_line(&Some("span 3".into())),
            LineSpec::Span(3))
        && matches!(parse_grid_line(&Some("span main".into())),
            LineSpec::SpanName(ref n, 1) if n == "main")
        && matches!(parse_grid_line(&Some("span main 2".into())),
            LineSpec::SpanName(ref n, 2) if n == "main")
        && matches!(parse_grid_line(&Some("span".into())), LineSpec::Span(1))
        && matches!(parse_grid_line(&Some("span 0".into())), LineSpec::Span(1)));
    // FINDING: non-integer tokens are line names, last name
    // wins, span -1 is a span to a line named "-1".
    check!("grid-line-quirks-finding",
        matches!(parse_grid_line(&Some("1.5".into())),
            LineSpec::Line(None, Some(ref n)) if n == "1.5")
        && matches!(parse_grid_line(&Some("a b".into())),
            LineSpec::Line(None, Some(ref n)) if n == "b")
        && matches!(parse_grid_line(&Some("span -1".into())),
            LineSpec::SpanName(ref n, 1) if n == "-1"));
    // resolve_grid_axis direct (3 tracks, lines a/[]/b,a/[]).
    let glines = vec![vec!["a".to_string()], vec![],
        vec!["b".to_string(), "a".to_string()], vec![]];
    let resolve = |s: Option<&str>, e: Option<&str>|
        resolve_grid_axis(&s.map(|x| x.to_string()),
            &e.map(|x| x.to_string()), &glines, 3, false);
    check!("grid-resolve-lines", resolve(Some("1"), Some("3")) == (Some(0), 2)
        && resolve(Some("-1"), None) == (Some(3), 1)
        && resolve(Some("a"), Some("b")) == (Some(0), 2));
    check!("grid-resolve-span", resolve(Some("2"), Some("span 2")) == (Some(1), 2)
        && resolve(None, Some("3")) == (Some(1), 1)
        && resolve(Some("span 2"), Some("4")) == (Some(1), 2)
        && resolve(Some("3"), Some("2")) == (Some(1), 1));
    // named_line ordinals; unknown name lands on the first
    // implicit line past the explicit grid (as documented
    // in the source for out-of-range ordinals).
    check!("grid-named-line", named_line(&glines, "a", 1, "-start", true, false, 3)
            == Some(0)
        && named_line(&glines, "a", 2, "-start", true, false, 3) == Some(2)
        && named_line(&glines, "a", -1, "-start", true, false, 3) == Some(2)
        && named_line(&glines, "zz", 1, "-start", true, false, 3) == Some(4));
    // Template tokens: bracket groups split from sizes.
    check!("grid-template-tokens",
        grid_template_tokens("[a] 100px [b c] 1fr []30px")
            == vec!["[a]", "100px", "[b c]", "1fr", "[]", "30px"]
        && grid_template_tokens("repeat(2, 50px) minmax(10px, 1fr)")
            == vec!["repeat(2, 50px)", "minmax(10px, 1fr)"]);
    // grid_tracks_named direct on a styled grid div.
    let t = tree("div{display:grid}", hello());
    let gd = find(&t.root, "div").unwrap();
    let (tracks, tlines) = grid_tracks_named(
        Some("[a] 100px 1fr [b]"), gd, Some(300.0), 0.0, &ctx);
    check!("grid-tracks-named", tracks.len() == 2
        && matches!(tracks[0].kind, TrackKind::Fixed(v) if v == 100.0)
        && matches!(tracks[1].kind, TrackKind::Fr(v) if v == 1.0)
        && tlines == vec![vec!["a".to_string()], vec![], vec!["b".to_string()]]);
    let (tracks, _) = grid_tracks_named(Some("repeat(3, 50px)"), gd, None, 0.0, &ctx);
    check!("grid-tracks-repeat", tracks.len() == 3
        && tracks.iter().all(|t| matches!(t.kind, TrackKind::Fixed(v) if v == 50.0)));
    let (tracks, _) = grid_tracks_named(
        Some("repeat(auto-fill, 50px)"), gd, Some(220.0), 10.0, &ctx);
    check!("grid-tracks-autofill", tracks.len() == 3);
    let (tracks, _) = grid_tracks_named(
        Some("repeat(auto-fit, 50px)"), gd, None, 0.0, &ctx);
    check!("grid-tracks-autofit-collapse", tracks.len() == 1 && tracks[0].collapse_empty);
    let (tracks, _) = grid_tracks_named(Some("minmax(50px, 100px)"), gd, None, 0.0, &ctx);
    check!("grid-tracks-minmax", tracks.len() == 1
        && matches!(tracks[0].kind, TrackKind::Fixed(v) if v == 100.0)
        && tracks[0].min == 50.0);
    let (tracks, _) = grid_tracks_named(Some("50%"), gd, Some(200.0), 0.0, &ctx);
    let (tracks_ind, _) = grid_tracks_named(Some("50%"), gd, None, 0.0, &ctx);
    check!("grid-tracks-percent", matches!(tracks[0].kind, TrackKind::Fixed(v) if v == 100.0)
        && matches!(tracks_ind[0].kind, TrackKind::Auto));
    let (tracks, _) = grid_tracks_named(Some("min-content"), gd, None, 0.0, &ctx);
    check!("grid-tracks-min-content", matches!(tracks[0].kind, TrackKind::Auto)
        && tracks[0].sizing_min_content && !tracks[0].stretchable);
    // FINDING: an invalid track token becomes a stretchable
    // auto track; the declaration is not dropped.
    let (tracks, _) = grid_tracks_named(Some("100px banana 50px"), gd, None, 0.0, &ctx);
    check!("grid-tracks-invalid-finding", tracks.len() == 3
        && matches!(tracks[1].kind, TrackKind::Auto) && tracks[1].stretchable);
    // Implicit pattern cycles backwards before the grid.
    let (pat, _) = grid_tracks_named(Some("2px 3px"), gd, None, 0.0, &ctx);
    check!("grid-implicit-pattern",
        matches!(implicit_pattern_track(&pat, 0).kind, TrackKind::Fixed(v) if v == 2.0)
        && matches!(implicit_pattern_track(&pat, -1).kind, TrackKind::Fixed(v) if v == 3.0));
    // grid_areas: rectangles kept, non-rectangle dropped.
    let (areas, nr, nc) = grid_areas(Some("\"head head\" \"side main\""));
    check!("grid-areas", (nr, nc) == (2, 2) && areas.len() == 3
        && areas[0].name == "head" && areas[0].col_span == 2
        && areas[2].name == "main" && (areas[2].row, areas[2].col) == (1, 1));
    let (areas, _, _) = grid_areas(Some("\"a b\" \"a a\""));
    check!("grid-areas-nonrect", areas.len() == 1 && areas[0].name == "b");
    // Align offsets (grid + lanes keyword families).
    check!("grid-align-offset",
        grid_align_offset(Align::Center, 100.0, 40.0, false, false, false) == 30.0
        && grid_align_offset(Align::End, 100.0, 40.0, false, false, false) == 60.0
        && grid_align_offset(Align::End, 100.0, 40.0, true, false, false) == 0.0
        && grid_align_offset(Align::Center, 30.0, 40.0, false, false, true) == 0.0
        && grid_align_offset(Align::Center, 30.0, 40.0, false, false, false) == -5.0);
    check!("lanes-align-offset",
        lanes_align_offset(Align::Start, 100.0, 40.0, false, false, false, false, false, false) == 0.0
        && lanes_align_offset(Align::End, 100.0, 40.0, false, false, false, false, false, false) == 60.0
        && lanes_align_offset(Align::Left, 100.0, 40.0, false, false, false, true, false, false) == 60.0);
    // grid_place: auto flow, definite first, span wrap,
    // dense backfills the hole sparse leaves.
    let spec = |row: Option<i32>, rs: usize, col: Option<i32>, cs: usize|
        GridSpec { row, row_span: rs, col, col_span: cs };
    check!("grid-place-auto", grid_place(
        &[spec(None,1,None,1), spec(None,1,None,1), spec(None,1,None,1)],
        false, false, 2, 0).0 == vec![(0,0),(0,1),(1,0)]);
    check!("grid-place-definite", grid_place(
        &[spec(Some(0),1,Some(1),1), spec(None,1,None,1), spec(None,1,None,1)],
        false, false, 2, 0).0 == vec![(0,1),(0,0),(1,0)]);
    check!("grid-place-span-wrap", grid_place(
        &[spec(None,1,None,2), spec(None,1,None,1)],
        false, false, 2, 0).0 == vec![(0,0),(1,0)]);
    check!("grid-place-dense-sparse", grid_place(
        &[spec(None,1,None,2), spec(None,1,None,2), spec(None,1,None,1)],
        false, true, 3, 0).0 == vec![(0,0),(1,0),(0,2)]
        && grid_place(
        &[spec(None,1,None,2), spec(None,1,None,2), spec(None,1,None,1)],
        false, false, 3, 0).0 == vec![(0,0),(1,0),(1,2)]);
    // Intrinsic width through natural_width: fixed tracks
    // + gap; fr tracks take content contributions (92.4
    // each here, so 1fr+2fr = 277.2); areas template.
    check!("grid-intrinsic-fixed-gap",
        nat("div{display:grid;grid-template-columns:100px 50px}", hello()) == 150.0
        && nat("div{display:grid;grid-template-columns:100px 50px;column-gap:10px}",
            hello()) == 160.0);
    check!("grid-intrinsic-fr",
        approx(nat("div{display:grid;grid-template-columns:1fr 2fr}", hello()), 277.2)
        && approx(minc("div{display:grid}", hello()), 42.0));
    check!("grid-intrinsic-areas",
        nat("div{display:grid;grid-template-areas:'a b';grid-template-columns:60px 70px}",
            hello()) == 130.0);
    // Natural height real: 3 items in 2 fixed columns of
    // 20px rows = 40.
    let t = tree("body{margin:0} .g{display:grid;grid-template-columns:100px 100px} .i{height:20px}",
        vec![dv("g", vec![dv("i", vec![txt("a")]), dv("i", vec![txt("b")]),
            dv("i", vec![txt("c")])])]);
    check!("grid-natural-height",
        natural_height(&t.root.children[0].children[0], 200.0, &ctx) == 40.0);
    // Slice 9 re-pin: layout_grid real -- container auto
    // height is the 20px row, items laid out (below).
    // Grid baselines direct: X synthesises at the inline-
    // start margin edge, Y is the real text baseline.
    let t = tree("body{margin:0} .i{width:50px;font-size:16px}",
        vec![dv("i", vec![txt("hi")])]);
    let gi = &t.root.children[0].children[0];
    check!("grid-baselines", grid_baseline_x(gi, false, false, None, &ctx)
            == Some((0.0, 50.0))
        && grid_baseline_y(gi, false, false, false, &ctx)
            .map(|(a, o)| approx(a, 14.72) && approx(o, 19.2)) == Some(true));
    // serialize_resolved_tracks formatting.
    check!("grid-serialize-tracks", serialize_resolved_tracks(
        &[vec!["a".to_string()], vec![], vec!["b".to_string()]],
        &[100.0, 33.33333]) == "[a] 100px 33.3333px [b]");


    // ---- slice 9: layout_grid (23845-27503) ----
    // Item rects of the first body child (the grid).
    let gitems = |css: &str, body: Vec<Node>| -> Vec<(f32, f32, f32, f32)> {
        let t = tree(css, body);
        find(&t.root, "body").unwrap().children[0].children.iter()
            .map(|c| (c.x, c.y, c.width, c.height)).collect()
    };
    let two_i = || vec![dv("g", vec![dv("i", vec![txt("a")]),
        dv("i", vec![txt("b")])])];
    check!("grid-container-in-block", kids(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .i{height:20px}",
        two_i()) == vec![(0.0, 0.0, 200.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .i{height:20px}",
            two_i()) == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 100.0, 20.0)]);
    check!("grid-gap-wrap", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;gap:10px;width:210px} .i{height:20px}",
        vec![dv("g", vec![dv("i", vec![]), dv("i", vec![]), dv("i", vec![])])])
        == vec![(0.0, 0.0, 100.0, 20.0), (110.0, 0.0, 100.0, 20.0),
            (0.0, 30.0, 100.0, 20.0)]);
    check!("grid-fr", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:1fr 2fr;width:300px} .i{height:20px}",
        two_i()) == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 200.0, 20.0)]);
    check!("grid-minmax-fr", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:minmax(50px,1fr) 1fr;width:300px} .i{height:20px}",
        two_i()) == vec![(0.0, 0.0, 150.0, 20.0), (150.0, 0.0, 150.0, 20.0)]);
    check!("grid-pct-tracks", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:25% 75%;width:200px} .i{height:10px}",
        two_i()) == vec![(0.0, 0.0, 50.0, 10.0), (50.0, 0.0, 150.0, 10.0)]);
    // Auto tracks stretch: content 42/16.8, leftover 141.2
    // split equally between the two auto tracks.
    let v = gitems("body{margin:0} .g{display:grid;grid-template-columns:auto auto;width:200px} .i{height:20px}",
        vec![dv("g", vec![dv("i", vec![txt("hello")]), dv("i", vec![txt("hi")])])]);
    check!("grid-auto-tracks-stretch",
        approx(v[0].2, 112.6) && approx(v[1].0, 112.6) && approx(v[1].2, 87.4));
    check!("grid-min-max-content-cols", {
        let v = gitems("body{margin:0} .g{display:grid;grid-template-columns:min-content max-content;width:200px} .i{height:10px}",
            vec![dv("g", vec![dv("i", vec![txt("hello world")]),
                dv("i", vec![txt("hi there")])])]);
        approx(v[0].2, 42.0) && approx(v[1].0, 42.0) && approx(v[1].2, 67.2)
    });
    check!("grid-fit-content", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:fit-content(60px) 50px;width:200px} .i{height:10px}",
        vec![dv("g", vec![dv("i", vec![txt("hello world")]), dv("i", vec![])])])
        == vec![(0.0, 0.0, 60.0, 10.0), (60.0, 0.0, 50.0, 10.0)]);
    check!("grid-items-centre", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;grid-template-rows:50px;width:200px;justify-items:center;align-items:center} .i{width:40px;height:20px}",
        two_i()) == vec![(30.0, 15.0, 40.0, 20.0), (130.0, 15.0, 40.0, 20.0)]);
    check!("grid-self-end", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .a{justify-self:end;align-self:end;width:30px;height:10px} .b{height:40px}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
        == vec![(70.0, 30.0, 30.0, 10.0), (100.0, 0.0, 100.0, 40.0)]);
    check!("grid-definite-placement", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;grid-template-rows:30px 40px;width:200px;height:70px} .a{grid-column:2;grid-row:2}",
        vec![dv("g", vec![dv("a", vec![])])])
        == vec![(100.0, 30.0, 100.0, 40.0)]);
    check!("grid-span-cols", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:repeat(3,50px);width:150px} .a{grid-column:span 2;height:10px} .b{height:10px}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
        == vec![(0.0, 0.0, 100.0, 10.0), (100.0, 0.0, 50.0, 10.0)]);
    check!("grid-span-rows", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:50px 50px;grid-template-rows:20px 20px;width:100px} .a{grid-row:span 2}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]), dv("c", vec![])])])
        == vec![(0.0, 0.0, 50.0, 40.0), (50.0, 0.0, 50.0, 20.0),
            (50.0, 20.0, 50.0, 20.0)]);
    check!("grid-negative-line", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:50px 50px 50px;width:150px} .a{grid-column:-2;height:10px}",
        vec![dv("g", vec![dv("a", vec![])])])
        == vec![(100.0, 0.0, 50.0, 10.0)]);
    check!("grid-named-line", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:[main] 50px [mid] 50px [end];width:100px} .a{grid-column:mid;height:10px}",
        vec![dv("g", vec![dv("a", vec![])])])
        == vec![(50.0, 0.0, 50.0, 10.0)]);
    check!("grid-areas-layout", gitems(
        "body{margin:0} .g{display:grid;grid-template-areas:'a b' 'a c';grid-template-columns:60px 70px;grid-template-rows:20px 30px;width:130px} .a{grid-area:a} .b{grid-area:b} .c{grid-area:c}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]), dv("c", vec![])])])
        == vec![(0.0, 0.0, 60.0, 50.0), (60.0, 0.0, 70.0, 20.0),
            (60.0, 20.0, 70.0, 30.0)]);
    check!("grid-justify-content-centre", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:300px;justify-content:center} .i{height:20px}",
        two_i()) == vec![(50.0, 0.0, 100.0, 20.0), (150.0, 0.0, 100.0, 20.0)]);
    check!("grid-align-content-end", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;grid-template-rows:50px;width:200px;height:100px;align-content:end} .i{height:20px}",
        two_i()) == vec![(0.0, 50.0, 100.0, 20.0), (100.0, 50.0, 100.0, 20.0)]);
    check!("grid-auto-rows-stretch", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px;grid-template-rows:auto auto;width:100px;height:100px} .i{height:10px}",
        two_i()) == vec![(0.0, 0.0, 100.0, 10.0), (0.0, 50.0, 100.0, 10.0)]);
    check!("grid-auto-rows-size", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px;grid-auto-rows:25px;width:100px} .i{height:10px}",
        two_i()) == vec![(0.0, 0.0, 100.0, 10.0), (0.0, 25.0, 100.0, 10.0)]);
    // Column flow: two 20px rows, third item wraps to a
    // second implicit column (stretched to 100 of 200).
    check!("grid-auto-flow-column", gitems(
        "body{margin:0} .g{display:grid;grid-auto-flow:column;grid-template-rows:20px 20px;width:200px} .i{width:30px}",
        vec![dv("g", vec![dv("i", vec![]), dv("i", vec![]), dv("i", vec![])])])
        == vec![(0.0, 0.0, 30.0, 20.0), (0.0, 20.0, 30.0, 20.0),
            (100.0, 0.0, 30.0, 20.0)]);
    check!("grid-order", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:50px 50px;width:100px} .a{order:2;height:10px} .b{order:1;height:10px}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
        == vec![(50.0, 0.0, 50.0, 10.0), (0.0, 0.0, 50.0, 10.0)]);
    check!("grid-rtl", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px;direction:rtl} .i{height:20px}",
        two_i()) == vec![(100.0, 0.0, 100.0, 20.0), (0.0, 0.0, 100.0, 20.0)]);
    check!("grid-item-margins", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .i{height:20px;margin:5px}",
        two_i()) == vec![(5.0, 5.0, 90.0, 20.0), (105.0, 5.0, 90.0, 20.0)]);
    // Baseline: 32px item sets the row (38.4); the 16px
    // item drops 14.72 so baselines coincide.
    check!("grid-baseline-align", {
        let v = gitems("body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px;align-items:baseline} .a{font-size:32px} .b{font-size:16px}",
            vec![dv("g", vec![dv("a", vec![txt("x")]), dv("b", vec![txt("y")])])]);
        v[0].1 == 0.0 && approx(v[0].3, 38.4)
            && approx(v[1].1, 14.72) && approx(v[1].3, 19.2)
    });
    check!("grid-anonymous-text-item", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px}",
        vec![dv("g", vec![txt("hello"), dv("i", vec![txt("x")])])])
        == vec![(0.0, 0.0, 100.0, 19.2), (100.0, 0.0, 100.0, 19.2)]);
    check!("grid-inline-grid", kids(
        "body{margin:0} .g{display:inline-grid;grid-template-columns:50px 50px} .i{height:20px}",
        two_i()) == vec![(0.0, 0.0, 100.0, 20.0)]);
    check!("grid-abspos-child", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px;width:100px} .i{height:20px} .x{position:absolute;left:5px;top:6px;width:10px;height:10px}",
        vec![dv("g", vec![dv("i", vec![]), dv("x", vec![])])])
        == vec![(0.0, 0.0, 100.0, 20.0), (5.0, 6.0, 10.0, 10.0)]);
    check!("grid-abspos-area", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:50px 50px;grid-template-rows:20px;width:100px;position:relative} .x{position:absolute;grid-column:2;grid-row:1;width:10px;height:10px}",
        vec![dv("g", vec![dv("x", vec![])])])
        == vec![(50.0, 0.0, 10.0, 10.0)]);
    // Vertical-rl: logical columns run down the physical
    // block axis from the right edge.
    check!("grid-vertical-rl", gitems(
        "body{margin:0} .g{display:grid;writing-mode:vertical-rl;grid-template-columns:50px 50px;grid-template-rows:30px;width:200px;height:100px}",
        two_i()) == vec![(170.0, 0.0, 30.0, 50.0), (170.0, 50.0, 30.0, 50.0)]);
    check!("grid-aspect-item", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px;width:100px} .a{aspect-ratio:2}",
        vec![dv("g", vec![dv("a", vec![])])])
        == vec![(0.0, 0.0, 100.0, 50.0)]);
    // Resolved tracks serialised onto the container.
    let t = tree("body{margin:0} .g{display:grid;grid-template-areas:'a b' 'a c';grid-template-columns:60px 70px;grid-template-rows:20px 30px;width:130px}",
        vec![dv("g", vec![dv("a", vec![])])]);
    let g = &find(&t.root, "body").unwrap().children[0];
    check!("grid-resolved-tracks",
        g.grid_resolved_cols.as_deref()
            == Some("[a-start] 60px [a-end b-start c-start] 70px [b-end c-end]")
        && g.grid_resolved_rows.as_deref()
            == Some("[a-start b-start] 20px [b-end c-start] 30px [a-end c-end]"));
    // Slice 11 re-pin: layout_grid_lanes real -- the two
    // items sit side by side in the two lanes and the
    // container height is one item (was 0, children not
    // laid out, while it was a D3 stub).
    check!("grid-lanes-container", kids(
        "body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .i{height:20px}",
        two_i()) == vec![(0.0, 0.0, 200.0, 20.0)]);
    // Slice 10 re-pin: subgrid helpers real -- the span-2
    // subgrid below inherits the parent's two 100px
    // columns (was one stretched 200px column, items
    // stacked, while the helpers were D3 stubs).


    // ---- slice 10: lanes sizing/intrinsic + subgrid
    // helpers (27506-30785) ----
    // Subgrid item rects (children of the first grid item).
    let sitems = |css: &str, body: Vec<Node>| -> Vec<(f32, f32, f32, f32)> {
        let t = tree(css, body);
        find(&t.root, "body").unwrap().children[0].children[0].children.iter()
            .map(|c| (c.x, c.y, c.width, c.height)).collect()
    };
    let sub2 = || vec![dv("g", vec![dv("s", vec![dv("i", vec![]),
        dv("i", vec![])])])];
    // LaneMode: keyword/definite/content/shrink arms;
    // block-axis min-content sizes as max-content.
    check!("lane-mode", {
        let mode = |css: &str, row: bool| {
            let t = tree(&format!("body{{margin:0}} {css}"),
                vec![dv("g", vec![])]);
            lane_mode(&t.root.children[0].children[0], row)
        };
        mode(".g{display:grid-lanes;width:min-content}", false)
            == LaneMode::MinContent
            && mode(".g{display:grid-lanes;width:max-content}", false)
                == LaneMode::MaxContent
            && mode(".g{display:grid-lanes;width:200px}", false)
                == LaneMode::Definite
            && mode(".g{display:grid-lanes}", false) == LaneMode::Definite
            && mode(".g{display:inline-grid}", false) == LaneMode::Shrink
            && mode(".g{display:grid-lanes}", true) == LaneMode::Content
            && mode(".g{display:grid-lanes;height:min-content}", true)
                == LaneMode::MaxContent
    });
    check!("lanes-running",
        lanes_running(&[vec![(0.0, 50.0)], vec![(0.0, 20.0), (30.0, 40.0)]],
            0, 10.0) == 60.0
        && lanes_running(&[vec![(0.0, 50.0)], vec![(0.0, 20.0), (30.0, 40.0)]],
            1, 10.0) == 50.0
        && lanes_running(&[vec![]], 0, 10.0) == 0.0);
    // Dense opening backfills the 47..92 gap for a 37px
    // item; a 50px item goes after the last interval.
    check!("lanes-dense-opening",
        lanes_dense_opening(&[vec![(0.0, 37.0), (92.0, 129.0)]],
            0, 1, 37.0, 10.0) == 47.0
        && lanes_dense_opening(&[vec![(0.0, 37.0), (92.0, 129.0)]],
            0, 1, 50.0, 10.0) == 139.0
        && lanes_dense_opening(&[vec![]], 0, 1, 50.0, 10.0) == 0.0);
    // Invalid lane template: intrinsic auto-repeat beside
    // intrinsic tracks outside it, and only then.
    check!("lanes-template-invalid", {
        let t = tree("body{margin:0} .g{display:grid-lanes}",
            vec![dv("g", vec![])]);
        let g = &t.root.children[0].children[0];
        lanes_template_invalid(Some("repeat(auto-fill, auto) auto"), g, &ctx)
            && !lanes_template_invalid(
                Some("repeat(auto-fill, 100px) auto"), g, &ctx)
            && !lanes_template_invalid(
                Some("repeat(auto-fill, auto) 100px"), g, &ctx)
            && !lanes_template_invalid(Some("auto auto"), g, &ctx)
            && !lanes_template_invalid(None, g, &ctx)
    });
    // Lanes intrinsic width real: fixed tracks + gap,
    // minmax (natural at max, min-content at min), repeat,
    // and one implicit lane with no template.
    check!("lanes-intrinsic-fixed-gap",
        nat("div{display:grid-lanes;grid-template-columns:100px 100px;column-gap:10px}",
            hello()) == 210.0
        && minc("div{display:grid-lanes;grid-template-columns:100px 100px;column-gap:10px}",
            hello()) == 210.0);
    check!("lanes-intrinsic-minmax",
        nat("div{display:grid-lanes;grid-template-columns:minmax(50px,100px) 50px}",
            hello()) == 150.0
        && minc("div{display:grid-lanes;grid-template-columns:minmax(50px,100px) 50px}",
            hello()) == 100.0);
    check!("lanes-intrinsic-repeat-none",
        nat(".g{display:grid-lanes;grid-template-columns:repeat(3,40px)}",
            vec![dv("g", vec![dv("i", vec![txt("hello")]),
                dv("i", vec![txt("hi")])])]) == 120.0
        && approx(nat(".g{display:grid-lanes}",
            vec![dv("g", vec![dv("i", vec![txt("hello")]),
                dv("i", vec![txt("hi")])])]), 42.0));
    // Slice 11 re-pin: lanes_is_row and
    // lanes_item_lane_contribution real. Row lanes (rows
    // template only): intrinsic width is the longest
    // flow extent, the 42px item. Auto column lanes:
    // each lane is sized by the largest item contribution
    // (42), so 84 -- same numbers the stubs produced,
    // now for the real reasons.
    check!("lanes-intrinsic-row-auto",
        approx(nat(".g{display:grid-lanes;grid-template-rows:30px 40px}",
            vec![dv("g", vec![dv("i", vec![txt("hello")]),
                dv("i", vec![txt("hi")])])]), 42.0)
        && approx(nat(".g{display:grid-lanes;grid-template-columns:auto auto}",
            vec![dv("g", vec![dv("i", vec![txt("hello")]),
                dv("i", vec![txt("hi")])])]), 84.0));
    check!("template-has-subgrid",
        template_has_subgrid(Some("subgrid"))
        && template_has_subgrid(Some("SUBGRID [a]"))
        && !template_has_subgrid(Some("[subgrid-start] 1fr"))
        && !template_has_subgrid(Some("subgridx"))
        && !template_has_subgrid(None));
    // Subgrid cols: items inherit the parent's two 100px
    // columns side by side; container height is one row.
    check!("grid-subgrid-cols",
        gitems("body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
            sub2()) == vec![(0.0, 0.0, 200.0, 20.0)]
        && sitems("body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
            sub2()) == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 100.0, 20.0)]);
    check!("grid-subgrid-gap", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:60px 90px;column-gap:10px;width:160px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
        sub2()) == vec![(0.0, 0.0, 60.0, 20.0), (70.0, 0.0, 90.0, 20.0)]);
    check!("grid-subgrid-rows", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px;grid-template-rows:30px 40px;width:100px} .s{display:grid;grid-template-rows:subgrid;grid-row:span 2}",
        sub2()) == vec![(0.0, 0.0, 100.0, 30.0), (0.0, 30.0, 100.0, 40.0)]);
    check!("grid-subgrid-both-axes", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:60px 90px;grid-template-rows:30px 40px;width:150px} .s{display:grid;grid-template-columns:subgrid;grid-template-rows:subgrid;grid-column:span 2;grid-row:span 2}",
        vec![dv("g", vec![dv("s", vec![dv("i", vec![]), dv("i", vec![]),
            dv("i", vec![]), dv("i", vec![])])])])
        == vec![(0.0, 0.0, 60.0, 30.0), (60.0, 0.0, 90.0, 30.0),
            (0.0, 30.0, 60.0, 40.0), (60.0, 30.0, 90.0, 40.0)]);
    // Offset span inherits tracks 2-3 (60/70), not 1-2.
    check!("grid-subgrid-offset",
        gitems("body{margin:0} .g{display:grid;grid-template-columns:50px 60px 70px;width:180px} .s{display:grid;grid-template-columns:subgrid;grid-column:2 / span 2} .i{height:20px}",
            sub2()) == vec![(50.0, 0.0, 130.0, 20.0)]
        && sitems("body{margin:0} .g{display:grid;grid-template-columns:50px 60px 70px;width:180px} .s{display:grid;grid-template-columns:subgrid;grid-column:2 / span 2} .i{height:20px}",
            sub2()) == vec![(0.0, 0.0, 60.0, 20.0), (60.0, 0.0, 70.0, 20.0)]);
    // Named lines in the subgrid template place items.
    check!("grid-subgrid-named-lines", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:[p] 100px [q] 100px [r];width:200px} .s{display:grid;grid-template-columns:subgrid [a] [b] [c];grid-column:span 2} .i{height:20px;grid-column:b}",
        vec![dv("g", vec![dv("s", vec![dv("i", vec![])])])])
        == vec![(100.0, 0.0, 100.0, 20.0)]);
    // Subgrid contents size the parent's auto tracks
    // (42/16.8 content, leftover split as plain grid).
    check!("grid-subgrid-auto-parent", {
        let v = sitems("body{margin:0} .g{display:grid;grid-template-columns:auto auto;width:200px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
            vec![dv("g", vec![dv("s", vec![dv("i", vec![txt("hello")]),
                dv("i", vec![txt("hi")])])])]);
        approx(v[0].2, 112.6) && approx(v[1].0, 112.6)
            && approx(v[1].2, 87.4)
    });
    check!("grid-subgrid-fr-parent", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:1fr 2fr;width:300px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
        sub2()) == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 200.0, 20.0)]);
    check!("grid-subgrid-nested", {
        let t = tree("body{margin:0} .g{display:grid;grid-template-columns:50px 50px 50px 50px;width:200px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 4} .t{display:grid;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
            vec![dv("g", vec![dv("s", vec![
                dv("t", vec![dv("i", vec![]), dv("i", vec![])]),
                dv("t", vec![dv("i", vec![]), dv("i", vec![])])])])]);
        let s = &t.root.children[0].children[0].children[0];
        s.children.len() == 2
            && (s.children[0].x, s.children[0].width) == (0.0, 100.0)
            && (s.children[1].x, s.children[1].width) == (100.0, 100.0)
            && s.children[0].children[1].x == 50.0
            && s.children[1].children[1].width == 50.0
    });
    check!("grid-subgrid-rtl", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:60px 90px;width:150px;direction:rtl} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
        sub2()) == vec![(90.0, 0.0, 60.0, 20.0), (0.0, 0.0, 90.0, 20.0)]);
    // Padding insets shrink the edge tracks; the second
    // item still starts on the parent line at 100.
    check!("grid-subgrid-padding", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2;padding:0 10px} .i{height:20px}",
        sub2()) == vec![(10.0, 0.0, 90.0, 20.0), (100.0, 0.0, 90.0, 20.0)]);
    // Own gap: tracks shrink by half the gap difference
    // per gutter (90/90 with a 20px gutter).
    check!("grid-subgrid-own-gap", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2;column-gap:20px} .i{height:20px}",
        sub2()) == vec![(0.0, 0.0, 90.0, 20.0), (110.0, 0.0, 90.0, 20.0)]);
    // Specified width/self-alignment ignored in the
    // subgridded axis: stretched to the spanned tracks.
    check!("grid-subgrid-width-ignored", gitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2;width:50px;justify-self:start} .i{height:20px}",
        sub2()) == vec![(0.0, 0.0, 200.0, 20.0)]);
    // FINDING: a track size after `subgrid` is accepted
    // and ignored; the declaration is not dropped.
    check!("grid-subgrid-extra-track-finding", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .s{display:grid;grid-template-columns:subgrid 30px;grid-column:span 2} .i{height:20px}",
        sub2()) == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 100.0, 20.0)]);
    // Abspos establishes an independent context: no
    // subgrid, ordinary one-column track path.
    check!("grid-subgrid-abspos-disabled",
        gitems("body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px;position:relative} .s{display:grid;grid-template-columns:subgrid;position:absolute;left:0;top:0;width:200px} .i{height:20px}",
            sub2()) == vec![(0.0, 0.0, 200.0, 40.0)]
        && sitems("body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px;position:relative} .s{display:grid;grid-template-columns:subgrid;position:absolute;left:0;top:0;width:200px} .i{height:20px}",
            sub2()) == vec![(0.0, 0.0, 200.0, 20.0), (0.0, 20.0, 200.0, 20.0)]);
    // Vertical-rl: logical subgrid columns run down the
    // physical block axis.
    check!("grid-subgrid-vertical-rl", sitems(
        "body{margin:0} .g{display:grid;writing-mode:vertical-rl;grid-template-columns:50px 50px;grid-template-rows:30px 40px;width:200px;height:100px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2}",
        sub2()) == vec![(0.0, 0.0, 30.0, 50.0), (0.0, 50.0, 30.0, 50.0)]);
    // Intrinsic: subgrid contents contribute per parent
    // track (42 + 16.8), natural and min-content.
    check!("grid-intrinsic-subgrid-item",
        approx(nat("div{display:grid;grid-template-columns:auto auto} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2}",
            vec![Node::Element(el("div", &[("class", "s")],
                vec![dv("i", vec![txt("hello")]),
                    dv("i", vec![txt("hi")])]))]), 58.8)
        && approx(minc("div{display:grid;grid-template-columns:auto auto} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2}",
            vec![Node::Element(el("div", &[("class", "s")],
                vec![dv("i", vec![txt("hello")]),
                    dv("i", vec![txt("hi")])]))]), 58.8));
    // Direct helpers on a laid-out subgrid box.
    let t = tree("body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
        vec![dv("g", vec![dv("s", vec![dv("i", vec![txt("hello")]),
            dv("i", vec![txt("hi")])])])]);
    let s = &t.root.children[0].children[0].children[0];
    check!("subgrid-template-helpers",
        is_subgrid_template(s, true) && !is_subgrid_template(s, false)
        && !subgrid_disabled(s) && subgrids_physical_axis(s, true)
        && !subgrids_physical_axis(s, false)
        && subgrid_span_fallback(s, true) == 2
        && !axis_start_at_end(s, true) && !axis_start_at_end(s, false));
    check!("subgrid-span-fallback", {
        let fb = |css: &str| {
            let t = tree(&format!("body{{margin:0}} {css}"),
                vec![dv("s", vec![])]);
            subgrid_span_fallback(&t.root.children[0].children[0], true)
        };
        fb(".s{display:grid;grid-template-columns:subgrid;grid-column:span 999}")
            == 512
            && fb(".s{display:grid;grid-template-columns:subgrid;grid-column:4 / 2}")
                == 2
            && fb(".s{display:grid;grid-template-columns:subgrid}") == 1
            && fb(".s{display:grid;grid-template-columns:subgrid;grid-column:span 0}")
                == 1
    });
    check!("axis-start-at-end-rtl-vertical", {
        let t = tree("body{margin:0} .s{display:grid;direction:rtl}",
            vec![dv("s", vec![])]);
        let rtl = &t.root.children[0].children[0];
        let t = tree("body{margin:0} .s{display:grid;writing-mode:vertical-rl}",
            vec![dv("s", vec![])]);
        let vert = &t.root.children[0].children[0];
        axis_start_at_end(rtl, true) && !axis_start_at_end(rtl, false)
            && axis_start_at_end(vert, false)
    });
    check!("subgrid-axis-insets", {
        let t = tree("body{margin:0} .s{display:grid;grid-template-columns:subgrid;padding:5px 10px;margin:0 3px;border:2px solid red}",
            vec![dv("s", vec![])]);
        let s = &t.root.children[0].children[0];
        axis_insets(s, true, &ctx) == (15.0, 15.0)
            && axis_insets(s, false, &ctx) == (7.0, 7.0)
            && edge_inset_estimate(s, 0, &ctx) == 7.0
            && edge_inset_estimate(s, 1, &ctx) == 15.0
    });
    // Area names outside the spanned range clamp to the
    // nearest edge line; wholly-outside areas drop.
    check!("subgrid-parent-lines", subgrid_parent_lines(
        &[vec!["a-start".to_string()], vec![],
            vec!["a-end".to_string()], vec!["b-start".to_string()],
            vec!["b-end".to_string()]], 1, 2)
        == vec![vec!["a-start".to_string()],
            vec!["a-end".to_string()],
            vec!["b-start".to_string(), "b-end".to_string()]]);
    check!("subgrid-adjust", {
        let fixed = |tr: &[Track]| tr.iter().map(|t| match t.kind {
            TrackKind::Fixed(v) => v, _ => -999.0,
        }).collect::<Vec<_>>();
        let (tr, gap) = subgrid_adjust(&[100.0, 100.0], 10.0, None, 0.0, 0.0);
        let (tr2, gap2) = subgrid_adjust(
            &[100.0, 100.0], 10.0, Some(20.0), 5.0, 5.0);
        // Insets larger than the track: negative adjusted
        // track, min pinned negative (not clamped to 0).
        let (tr3, _) = subgrid_adjust(
            &[30.0, 30.0], 0.0, Some(20.0), 25.0, 25.0);
        gap == 10.0 && fixed(&tr) == vec![100.0, 100.0]
            && gap2 == 20.0 && fixed(&tr2) == vec![90.0, 90.0]
            && fixed(&tr3) == vec![-5.0, -5.0]
            && tr3[0].min == -5.0
    });
    check!("subgrid-line-names",
        subgrid_line_names("subgrid [a] [b c] [d]", 2)
            == vec![vec!["a".to_string()],
                vec!["b".to_string(), "c".to_string()],
                vec!["d".to_string()]]
        && subgrid_line_names("subgrid [a]", 3)
            == vec![vec!["a".to_string()], vec![], vec![], vec![]]
        && subgrid_line_names(
            "subgrid [a] repeat(auto-fill, [b]) [c]", 4)
            == vec![vec!["a".to_string()], vec!["b".to_string()],
                vec!["b".to_string()], vec!["b".to_string()],
                vec!["c".to_string()]]);
    check!("subgrid-inherited-tracks", {
        let inh = SubgridInherit { cols_template: true,
            tracks: vec![80.0, 90.0], gap: 7.0,
            lines: vec![vec!["a".to_string()], vec![],
                vec!["b".to_string()]] };
        // Stamped tracks when no override; explicit
        // override wins; wrong-axis override falls back
        // to stamped (empty rows here, so None).
        inherited_tracks(s, true, None)
                .map(|(a, b, c)| (a, b, c.len()))
            == Some((vec![100.0, 100.0], 0.0, 3))
            && inherited_tracks(s, true, Some(&inh))
                == Some((vec![80.0, 90.0], 7.0, inh.lines.clone()))
            && inherited_tracks(s, false, Some(&inh)).is_none()
            && make_subgrid_inherit(s, true, &[80.0, 90.0], 7.0,
                vec![vec![], vec![], vec![]], false)
                .map(|h| (h.cols_template, h.tracks, h.gap))
                == Some((true, vec![80.0, 90.0], 7.0))
    });
    check!("subgrid-pass-tracks-reversed", {
        let mut t = tree("body{margin:0} .s{display:grid;grid-template-columns:subgrid;grid-column:span 2}",
            vec![dv("s", vec![])]);
        let sc = &mut t.root.children[0].children[0];
        pass_subgrid_tracks(sc, true, &[60.0, 90.0], 5.0,
            vec![vec!["a".to_string()], vec![],
                vec!["b".to_string()]], true);
        sc.grid_subgrid_cols == vec![90.0, 60.0]
            && sc.grid_subgrid_col_gap == 5.0
            && sc.grid_subgrid_col_lines
                == vec![vec!["b".to_string()], vec![],
                    vec!["a".to_string()]]
    });
    check!("subgrid-child-size-contributions",
        subgrid_child_width(s, true, &[100.0, 100.0], 0.0,
            vec![vec![], vec![], vec![]], false, false, None, &ctx)
            == Some(200.0)
        && subgrid_child_height(s, true, &[100.0, 100.0], 0.0,
            vec![vec![], vec![], vec![]], false, 200.0, &ctx)
            == Some(20.0)
        && subgrid_track_contributions(s, true, 2,
            &[vec![], vec![], vec![]], 0.0, false,
            &[true, true], &[0.0, 0.0], false, false, None, &ctx)
            .map(|v| approx(v[0], 42.0) && approx(v[1], 16.8))
            == Some(true));



    // ---- slice 11: remaining lanes placement helpers +
    // layout_grid_lanes (30787-33602); grid programme
    // complete ----
    // lanes_is_row: explicit direction wins; otherwise
    // row lanes only when rows alone are specified.
    check!("lanes-is-row", {
        let is_row = |css: &str| {
            let t = tree(&format!("body{{margin:0}} {css}"),
                vec![dv("g", vec![])]);
            lanes_is_row(&t.root.children[0].children[0])
        };
        !is_row(".g{display:grid-lanes}")
            && is_row(".g{display:grid-lanes;grid-template-rows:30px}")
            && !is_row(".g{display:grid-lanes;grid-template-rows:30px;grid-template-columns:30px}")
            && !is_row(".g{display:grid-lanes;grid-template-rows:none}")
            && is_row(".g{display:grid-lanes;grid-lanes-direction:row}")
            && !is_row(".g{display:grid-lanes;grid-lanes-direction:column;grid-template-rows:30px}")
    });
    // Placement order: track-reverse reverses lane sizes
    // and maps definite starts (span-aware); normal is a
    // no-op.
    check!("lanes-placement-order", {
        let mut specs = vec![(Some(0), 1), (Some(1), 1),
            (None, 2), (Some(0), 2)];
        let mut lw = vec![60.0, 140.0];
        lanes_placement_order(&mut specs, &mut lw, true);
        let mut specs2 = vec![(Some(0), 1)];
        let mut lw2 = vec![60.0, 140.0];
        lanes_placement_order(&mut specs2, &mut lw2, false);
        specs == vec![(Some(1), 1), (Some(0), 1), (None, 2),
                (Some(0), 2)]
            && lw == vec![140.0, 60.0]
            && specs2 == vec![(Some(0), 1)] && lw2 == vec![60.0, 140.0]
    });
    // Fit tolerance: normal = 1em, infinite, px/em, %
    // against the lane-axis size (width for column lanes,
    // height for row lanes), negative clamped to 0,
    // unparseable falls back to 1em.
    check!("lanes-fit-tolerance", {
        let tol = |v: &str, row: bool| {
            let t = tree(&format!(
                "body{{margin:0}} .g{{display:grid-lanes;fit-tolerance:{v};font-size:20px}}"),
                vec![dv("g", vec![])]);
            lanes_fit_tolerance(&t.root.children[0].children[0],
                row, 200.0, Some(100.0), &ctx)
        };
        tol("normal", false) == 20.0
            && tol("infinite", false).is_infinite()
            && tol("10px", false) == 10.0
            && tol("10%", false) == 20.0 && tol("10%", true) == 10.0
            && tol("-5px", false) == 0.0
            && tol("banana", false) == 20.0
            && tol("2em", false) == 40.0
    });
    // Item contribution/flow estimates direct: hello item
    // (42 wide, 20 high, 5px margins) contributes 52 to a
    // column lane and 30 to a row lane; flow estimates
    // are the outer sizes in the stacking axis.
    check!("lanes-item-estimates", {
        let t = tree("body{margin:0} .g{display:grid-lanes} .i{height:20px;margin:5px}",
            vec![dv("g", vec![dv("i", vec![txt("hello")])])]);
        let item = &t.root.children[0].children[0].children[0];
        approx(lanes_item_lane_contribution(item, false, false,
                None, None, &ctx), 52.0)
            && approx(lanes_item_lane_contribution(item, false,
                true, None, None, &ctx), 52.0)
            && lanes_item_lane_contribution(item, true, false,
                None, None, &ctx) == 30.0
            && lanes_item_flow_estimate(item, false, 100.0,
                200.0, None, &ctx) == 30.0
            && approx(lanes_item_flow_estimate(item, true, 100.0,
                200.0, None, &ctx), 52.0)
    });
    // Natural height direct: column lanes give the
    // longest lane extent (50), row lanes sum the lane
    // tracks (30+40); _inh with no inheritance agrees.
    check!("lanes-natural-height", {
        let nh = |css: &str| {
            let t = tree(&format!(
                "body{{margin:0}} {css} .a{{height:30px;width:50px}} .b{{height:50px;width:70px}} .c{{height:20px;width:20px}}"),
                vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
                    dv("c", vec![])])]);
            let g = &t.root.children[0].children[0];
            (lanes_natural_height(g, 200.0, &ctx),
             lanes_natural_height_inh(g, 200.0, &ctx, None))
        };
        nh(".g{display:grid-lanes;grid-template-columns:100px 100px;width:200px}")
                == (50.0, 50.0)
            && nh(".g{display:grid-lanes;grid-template-rows:30px 40px;width:200px}")
                == (70.0, 70.0)
    });
    // Masonry: third item stacks under the shorter lane.
    check!("grid-lanes-masonry", gitems(
        "body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .a{height:30px} .b{height:50px} .c{height:20px}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
            dv("c", vec![])])])
        == vec![(0.0, 0.0, 100.0, 30.0), (100.0, 0.0, 100.0, 50.0),
            (0.0, 30.0, 100.0, 20.0)]);
    check!("grid-lanes-gap", gitems(
        "body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:210px;gap:10px} .a{height:30px} .b{height:50px} .c{height:20px}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
            dv("c", vec![])])])
        == vec![(0.0, 0.0, 100.0, 30.0), (110.0, 0.0, 100.0, 50.0),
            (0.0, 40.0, 100.0, 20.0)]);
    // Fit tolerance geometry: lanes at 50/30, third item
    // takes the shorter lane unless the tolerance (25px,
    // infinite, or 10% of 200) covers the 20px difference
    // and the earlier lane wins; normal (1em=16) does not.
    check!("grid-lanes-fit-tolerance", {
        let third = |tol: &str| gitems(&format!(
            "body{{margin:0}} .g{{display:grid-lanes;grid-template-columns:100px 100px;width:200px;fit-tolerance:{tol}}} .a{{height:50px}} .b{{height:30px}} .c{{height:20px}}"),
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
                dv("c", vec![])])])[2];
        third("0px") == (100.0, 30.0, 100.0, 20.0)
            && third("10px") == (100.0, 30.0, 100.0, 20.0)
            && third("normal") == (100.0, 30.0, 100.0, 20.0)
            && third("25px") == (0.0, 50.0, 100.0, 20.0)
            && third("infinite") == (0.0, 50.0, 100.0, 20.0)
            && third("10%") == (0.0, 50.0, 100.0, 20.0)
    });
    // Definite lane and span: span-2 item waits for both
    // lanes (y=50), next item stacks below it.
    check!("grid-lanes-definite-span",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .a{height:30px;grid-column:2} .b{height:20px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
            == vec![(100.0, 0.0, 100.0, 30.0), (0.0, 0.0, 100.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .a{height:30px} .b{height:50px} .c{height:20px;grid-column:span 2} .d{height:10px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
                dv("c", vec![]), dv("d", vec![])])])
            == vec![(0.0, 0.0, 100.0, 30.0), (100.0, 0.0, 100.0, 50.0),
                (0.0, 50.0, 200.0, 20.0), (0.0, 70.0, 100.0, 10.0)]);
    check!("grid-lanes-order", gitems(
        "body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .a{height:30px;order:2} .b{height:50px;order:1}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
        == vec![(100.0, 0.0, 100.0, 30.0), (0.0, 0.0, 100.0, 50.0)]);
    // Row lanes inferred from a rows-only template:
    // items flow along X, third stacks after the first
    // (shorter flow extent) in lane 1.
    check!("grid-lanes-row", gitems(
        "body{margin:0} .g{display:grid-lanes;grid-template-rows:30px 40px;width:200px} .a{width:50px} .b{width:70px} .c{width:20px}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
            dv("c", vec![])])])
        == vec![(0.0, 0.0, 50.0, 30.0), (0.0, 30.0, 70.0, 40.0),
            (50.0, 0.0, 20.0, 30.0)]);
    // Explicit direction beats template inference.
    check!("grid-lanes-direction",
        gitems("body{margin:0} .g{display:grid-lanes;grid-lanes-direction:row;grid-template-rows:30px 40px;width:200px} .a{width:50px} .b{width:70px} .c{width:20px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
                dv("c", vec![])])])[2] == (50.0, 0.0, 20.0, 30.0)
        && gitems("body{margin:0} .g{display:grid-lanes;grid-lanes-direction:column;grid-template-rows:30px 40px;grid-template-columns:100px 100px;width:200px} .a{height:30px} .b{height:50px} .c{height:20px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
                dv("c", vec![])])])[2] == (0.0, 30.0, 100.0, 20.0));
    // Track-reverse: placement fills the 140px lane first
    // (at x=60); resolved tracks stay in template order.
    check!("grid-lanes-track-reverse", gitems(
        "body{margin:0} .g{display:grid-lanes;grid-lanes-direction:column track-reverse;grid-template-columns:60px 140px;width:200px} .a{height:30px} .b{height:50px}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
        == vec![(60.0, 0.0, 140.0, 30.0), (0.0, 0.0, 60.0, 50.0)]);
    // Fill-reverse: items stack from the flow end of a
    // definite-height container.
    check!("grid-lanes-fill-reverse", gitems(
        "body{margin:0} .g{display:grid-lanes;grid-lanes-direction:column fill-reverse;grid-template-columns:100px 100px;width:200px;height:100px} .a{height:30px} .b{height:50px}",
        vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
        == vec![(0.0, 70.0, 100.0, 30.0), (100.0, 50.0, 100.0, 50.0)]);
    // Dense packing backfills the 10..50 gap in lane 1
    // left by the span-2 item; normal packing stacks
    // below it (container 80 vs 60 high).
    check!("grid-lanes-dense-gap", {
        let run = |pack: &str| gitems(&format!(
            "body{{margin:0}} .g{{display:grid-lanes;{pack}grid-template-columns:100px 100px;width:200px;fit-tolerance:0px}} .a{{height:10px}} .b{{height:50px}} .c{{height:10px;grid-column:span 2}} .d{{height:20px}}"),
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![]),
                dv("c", vec![]), dv("d", vec![])])]);
        run("")[3] == (0.0, 60.0, 100.0, 20.0)
            && run("grid-lanes-pack:dense;")[3]
                == (0.0, 10.0, 100.0, 20.0)
    });
    // Self alignment in the lane axis (justify) and the
    // flow axis (align against the definite height).
    check!("grid-lanes-self-align",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .a{height:30px;width:40px;justify-self:end} .b{height:50px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])[0]
            == (60.0, 0.0, 40.0, 30.0)
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .a{height:30px;width:40px;justify-self:center} .b{height:50px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])[0]
            == (30.0, 0.0, 40.0, 30.0)
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px;height:100px} .a{height:30px;align-self:end} .b{height:50px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])[0]
            == (0.0, 70.0, 100.0, 30.0));
    // Content distribution: justify-content centres the
    // lanes; align-content centres the flow extent in a
    // definite height.
    check!("grid-lanes-content-distribution",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:50px 50px;width:200px;justify-content:center} .a{height:30px} .b{height:50px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
            == vec![(50.0, 0.0, 50.0, 30.0), (100.0, 0.0, 50.0, 50.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px;height:100px;align-content:center} .a{height:30px} .b{height:50px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
            == vec![(0.0, 25.0, 100.0, 30.0),
                (100.0, 25.0, 100.0, 50.0)]);
    check!("grid-lanes-anonymous-text-margins",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .i{height:20px}",
            vec![dv("g", vec![txt("hello"), dv("i", vec![])])])
            == vec![(0.0, 0.0, 100.0, 19.2), (100.0, 0.0, 100.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .i{height:20px;margin:5px}",
            vec![dv("g", vec![dv("i", vec![]), dv("i", vec![])])])
            == vec![(5.0, 5.0, 90.0, 20.0), (105.0, 5.0, 90.0, 20.0)]);
    check!("grid-lanes-abspos", gitems(
        "body{margin:0} .g{display:grid-lanes;grid-template-columns:100px;width:100px;position:relative} .i{height:20px} .x{position:absolute;left:5px;top:6px;width:10px;height:10px}",
        vec![dv("g", vec![dv("i", vec![]), dv("x", vec![])])])
        == vec![(0.0, 0.0, 100.0, 20.0), (5.0, 6.0, 10.0, 10.0)]);
    // Track sizing in lanes: fr, %, minmax.
    check!("grid-lanes-track-sizing",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:1fr 2fr;width:300px} .i{height:20px}",
            vec![dv("g", vec![dv("i", vec![]), dv("i", vec![])])])
            == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 200.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:25% 25%;width:200px} .i{height:20px}",
            vec![dv("g", vec![dv("i", vec![]), dv("i", vec![])])])
            == vec![(0.0, 0.0, 50.0, 20.0), (50.0, 0.0, 50.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:minmax(50px,100px) 50px;width:200px} .i{height:20px}",
            vec![dv("g", vec![dv("i", vec![]), dv("i", vec![])])])
            == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 50.0, 20.0)]);
    // Auto lanes stretch in a definite width; no template
    // is one lane; shrink-to-fit auto lanes size to the
    // largest contribution (42+42).
    check!("grid-lanes-auto-tracks",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:auto auto;width:200px} .a{height:20px} .b{height:20px}",
            vec![dv("g", vec![dv("a", vec![txt("hello")]),
                dv("b", vec![txt("hi")])])])
            == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 100.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;width:200px} .i{height:20px}",
            vec![dv("g", vec![dv("i", vec![]), dv("i", vec![])])])
            == vec![(0.0, 0.0, 200.0, 20.0), (0.0, 20.0, 200.0, 20.0)]
        && kids("body{margin:0} .g{display:inline-grid-lanes;grid-template-columns:auto auto} .a{height:20px} .b{height:20px}",
            vec![dv("g", vec![dv("a", vec![txt("hello")]),
                dv("b", vec![txt("hi")])])])
            .iter().all(|k| approx(k.2, 84.0) && k.3 == 20.0));
    // Implicit lanes (grid-auto-columns), named lines and
    // template areas place items.
    check!("grid-lanes-implicit-named-areas",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px;grid-auto-columns:50px;width:200px} .a{height:20px;grid-column:3}",
            vec![dv("g", vec![dv("a", vec![])])])
            == vec![(150.0, 0.0, 50.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:[a] 100px [b] 100px [c];width:200px} .i{height:20px;grid-column:b}",
            vec![dv("g", vec![dv("i", vec![])])])
            == vec![(100.0, 0.0, 100.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-areas:'a b';grid-template-columns:100px 100px;width:200px} .i{height:20px;grid-area:b}",
            vec![dv("g", vec![dv("i", vec![])])])
            == vec![(100.0, 0.0, 100.0, 20.0)]);
    // RTL lanes start at the right; vertical-rl
    // transposes (lanes run down Y, flow from the right).
    check!("grid-lanes-rtl-vertical",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:60px 90px;width:150px;direction:rtl} .i{height:20px}",
            vec![dv("g", vec![dv("i", vec![]), dv("i", vec![])])])
            == vec![(90.0, 0.0, 60.0, 20.0), (0.0, 0.0, 90.0, 20.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;writing-mode:vertical-rl;grid-template-columns:50px 50px;width:200px;height:100px} .i{width:30px}",
            vec![dv("g", vec![dv("i", vec![]), dv("i", vec![]),
                dv("i", vec![])])])
            == vec![(170.0, 0.0, 30.0, 50.0), (170.0, 50.0, 30.0, 50.0),
                (140.0, 0.0, 30.0, 50.0)]);
    // Inline lanes shrink-to-fit; a lanes container as a
    // flex item gets its natural size (200x40).
    check!("grid-lanes-inline-flex-item",
        kids("body{margin:0} .g{display:inline-grid-lanes;grid-template-columns:50px 50px} .i{height:20px}",
            vec![dv("g", vec![dv("i", vec![]), dv("i", vec![])])])
            == vec![(0.0, 0.0, 100.0, 20.0)]
        && gitems("body{margin:0} .f{display:flex;width:300px} .g{display:grid-lanes;grid-template-columns:100px 100px} .i{height:20px}",
            vec![dv("f", vec![dv("g", vec![dv("i", vec![]),
                dv("i", vec![]), dv("i", vec![])])])])
            == vec![(0.0, 0.0, 200.0, 40.0)]);
    // Subgridded lanes inherit the parent grid's tracks.
    check!("grid-lanes-subgrid", sitems(
        "body{margin:0} .g{display:grid;grid-template-columns:100px 100px;width:200px} .s{display:grid-lanes;grid-template-columns:subgrid;grid-column:span 2} .i{height:20px}",
        vec![dv("g", vec![dv("s", vec![dv("i", vec![]),
            dv("i", vec![]), dv("i", vec![])])])])
        == vec![(0.0, 0.0, 100.0, 20.0), (100.0, 0.0, 100.0, 20.0),
            (0.0, 20.0, 100.0, 20.0)]);
    check!("grid-lanes-repeat-autofill", gitems(
        "body{margin:0} .g{display:grid-lanes;grid-template-columns:repeat(auto-fill,50px);width:200px} .i{height:20px}",
        vec![dv("g", vec![dv("i", vec![]), dv("i", vec![]),
            dv("i", vec![]), dv("i", vec![]), dv("i", vec![])])])
        == vec![(0.0, 0.0, 50.0, 20.0), (50.0, 0.0, 50.0, 20.0),
            (100.0, 0.0, 50.0, 20.0), (150.0, 0.0, 50.0, 20.0),
            (0.0, 20.0, 50.0, 20.0)]);
    // Aspect-ratio item, empty container, over-wide span
    // clamped to the lane count.
    check!("grid-lanes-aspect-empty-spanclamp",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px;width:100px} .a{aspect-ratio:2}",
            vec![dv("g", vec![dv("a", vec![])])])
            == vec![(0.0, 0.0, 100.0, 50.0)]
        && kids("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px}",
            vec![dv("g", vec![])]) == vec![(0.0, 0.0, 200.0, 0.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-columns:100px 100px;width:200px} .a{height:20px;grid-column:span 5}",
            vec![dv("g", vec![dv("a", vec![])])])
            == vec![(0.0, 0.0, 200.0, 20.0)]);
    // Row lanes: fr tracks share a definite height;
    // percentage tracks against an indefinite height size
    // to content (20px items).
    check!("grid-lanes-row-fr-pct",
        gitems("body{margin:0} .g{display:grid-lanes;grid-template-rows:1fr 2fr;width:200px;height:90px} .a{width:50px} .b{width:50px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
            == vec![(0.0, 0.0, 50.0, 30.0), (0.0, 30.0, 50.0, 60.0)]
        && gitems("body{margin:0} .g{display:grid-lanes;grid-template-rows:50% 50%;width:200px} .a{width:50px;height:20px} .b{width:50px;height:20px}",
            vec![dv("g", vec![dv("a", vec![]), dv("b", vec![])])])
            == vec![(0.0, 0.0, 50.0, 20.0), (0.0, 20.0, 50.0, 20.0)]);
    // Resolved lane tracks serialised onto the container
    // (columns for column lanes, rows for row lanes).
    check!("grid-lanes-resolved-tracks", {
        let t = tree("body{margin:0} .g{display:grid-lanes;grid-template-columns:60px 140px;width:200px} .i{height:20px}",
            vec![dv("g", vec![dv("i", vec![])])]);
        let g = &t.root.children[0].children[0];
        let t2 = tree("body{margin:0} .g{display:grid-lanes;grid-template-rows:30px 40px;width:200px} .i{width:20px}",
            vec![dv("g", vec![dv("i", vec![])])]);
        let g2 = &t2.root.children[0].children[0];
        g.grid_resolved_cols.as_deref() == Some("60px 140px")
            && g2.grid_resolved_rows.as_deref() == Some("30px 40px")
    });

    // ---- slice 12: table + collapsing borders + MathML
    // (33603-35048; completes the layout programme) ----
    fn all_tag<'a>(b: &'a LayoutBox, tag: &str, out: &mut Vec<&'a LayoutBox>) {
        if b.tag == tag && b.text.is_none() {
            out.push(b);
        }
        for c in &b.children {
            all_tag(c, tag, out);
        }
    }
    let td = |s: &str| Node::Element(el("td", &[], vec![txt(s)]));
    let tr = |cells: Vec<Node>| Node::Element(el("tr", &[], cells));
    let tbl = |kids: Vec<Node>| Node::Element(el("table", &[], kids));
    let tds_of = |t: &LayoutTree| {
        let mut v = Vec::new();
        all_tag(&t.root, "td", &mut v);
        v.iter().map(|b| (b.x, b.y, b.width, b.height)).collect::<Vec<_>>()
    };
    // Basic auto table: UA td padding 1px, border-spacing 2;
    // columns 18.8/35.6, rows 21.2, natural = min = 60.4.
    let t = tree("body{margin:0}", vec![tbl(vec![
        tr(vec![td("aa"), td("bbbb")]), tr(vec![td("c"), td("d")])])]);
    let table = find(&t.root, "table").unwrap();
    check!("table-basic", approx(table.width, 60.4) && approx(table.height, 48.4)
        && approx(table_natural_width(table, &ctx), 60.4)
        && approx(table_min_width(table, &ctx), 60.4)
        && approx(tds_of(&t)[0].2, 18.8) && approx(tds_of(&t)[1].0, 22.8)
        && approx(tds_of(&t)[1].2, 35.6));
    // Colspan cell spans both columns plus spacing (196 of
    // 200); second row splits 97/97.
    let t = tree("body{margin:0} table{width:200px}", vec![tbl(vec![
        tr(vec![Node::Element(el("td", &[("colspan", "2")], vec![txt("aa")]))]),
        tr(vec![td("b"), td("c")])])]);
    check!("table-colspan", approx(tds_of(&t)[0].2, 196.0)
        && approx(tds_of(&t)[1].2, 97.0) && approx(tds_of(&t)[2].0, 101.0)
        && approx(find(&t.root, "table").unwrap().height, 48.4));
    // Rowspan cell is 44.4 tall (two rows + spacing), its
    // content centred (UA vertical-align:middle); the second
    // row's cell is placed in column 2 by occupancy.
    let t = tree("body{margin:0} table{width:200px}", vec![tbl(vec![
        tr(vec![Node::Element(el("td", &[("rowspan", "2")], vec![txt("aa")])), td("b")]),
        tr(vec![td("c")])])]);
    check!("table-rowspan", approx(tds_of(&t)[0].3, 44.4)
        && approx(tds_of(&t)[2].0, 105.2) && approx(tds_of(&t)[2].2, 92.8));
    // FINDING: rowspan="0" (spec: span to end of section)
    // clamps to 1 in span_attr, so the cell does not span.
    let t = tree("body{margin:0} table{width:200px}", vec![tbl(vec![
        tr(vec![Node::Element(el("td", &[("rowspan", "0")], vec![txt("aa")])), td("b")]),
        tr(vec![td("c"), td("d")])])]);
    check!("table-rowspan0-finding", approx(tds_of(&t)[0].3, 21.2)
        && tds_of(&t).len() == 4);
    // FINDING: spans clamp at 512; a colspan=9999 cell makes
    // 512 columns of spacing, table 1044.8 wide.
    let t = tree("body{margin:0}", vec![tbl(vec![
        tr(vec![Node::Element(el("td", &[("colspan", "9999")], vec![txt("aa")]))])])]);
    check!("table-span-clamp-finding",
        span_attr(find(&t.root, "td").unwrap(), "colspan") == 512
        && approx(find(&t.root, "table").unwrap().width, 1044.8));
    // Fixed layout: col width 50 honoured, remaining column
    // takes the rest (244) and long content overflows it;
    // natural width still counts the col hint (66.4).
    let fixed_body = || vec![tbl(vec![
        Node::Element(el("colgroup", &[], vec![
            Node::Element(el("col", &[("class", "a")], vec![])),
            Node::Element(el("col", &[], vec![]))])),
        tr(vec![td("aaaaaaaaaaaaaaaaaaaa"), td("b")])])];
    let t = tree("body{margin:0} table{table-layout:fixed;width:300px} col.a{width:50px}",
        fixed_body());
    check!("table-fixed-col", approx(tds_of(&t)[0].2, 50.0)
        && approx(tds_of(&t)[1].2, 244.0)
        && approx(table_natural_width(find(&t.root, "table").unwrap(), &ctx), 66.4));
    // Auto layout with the same col hint: hinted column stays
    // 50 (fixed), the flexible column absorbs the extra.
    let t = tree("body{margin:0} table{width:300px} col.a{width:50px}",
        vec![tbl(vec![
            Node::Element(el("colgroup", &[], vec![
                Node::Element(el("col", &[("class", "a")], vec![])),
                Node::Element(el("col", &[], vec![]))])),
            tr(vec![td("aa"), td("b")])])]);
    check!("table-auto-colhint", approx(tds_of(&t)[0].2, 50.0)
        && approx(tds_of(&t)[1].2, 244.0));
    // FINDING: <colgroup span=2> with no <col> children gives
    // no column hints in layout/natural width (only
    // table_cols expands it), so its 50px width is ignored
    // and the columns split by content (151.2/142.8).
    let t = tree("body{margin:0} table{width:300px} colgroup{width:50px}",
        vec![tbl(vec![
            Node::Element(el("colgroup", &[("span", "2")], vec![])),
            tr(vec![td("aa"), td("b")])])]);
    check!("table-colgroup-span-finding", approx(tds_of(&t)[0].2, 151.2)
        && approx(tds_of(&t)[1].2, 142.8)
        && approx(table_natural_width(find(&t.root, "table").unwrap(), &ctx), 35.2));
    // Caption below the grid (caption-side on the caption
    // itself; inheritance finding pinned in slice 1).
    let t = tree("body{margin:0} caption{caption-side:bottom}", vec![tbl(vec![
        Node::Element(el("caption", &[], vec![txt("cap")])),
        tr(vec![td("aa")])])]);
    let cap = find(&t.root, "caption").unwrap();
    check!("table-caption-bottom", approx(cap.y, 25.2) && approx(cap.height, 19.2)
        && approx(find(&t.root, "table").unwrap().height, 44.4));
    // Sections: thead/tbody rows stack; tr y is section-
    // relative (0 in each section here).
    let t = tree("body{margin:0} table{width:200px}", vec![tbl(vec![
        Node::Element(el("thead", &[], vec![tr(vec![td("h")])])),
        Node::Element(el("tbody", &[], vec![tr(vec![td("b")])]))])]);
    check!("table-sections", approx(find(&t.root, "table").unwrap().height, 48.4)
        && approx(find(&t.root, "thead").unwrap().height, 21.2)
        && approx(find(&t.root, "tbody").unwrap().y, 25.2));
    // Collapsing borders: 4px cell borders win every edge,
    // cells carry half-borders as insets (content at 3,3),
    // 12 winning segments, natural width counts halves.
    let t = tree("body{margin:0} table{border-collapse:collapse;width:200px} \
                  td{border:4px solid red}", vec![tbl(vec![
        tr(vec![td("aa"), td("bb")]), tr(vec![td("c"), td("d")])])]);
    let table = find(&t.root, "table").unwrap();
    check!("table-collapse", approx(table.height, 54.4)
        && approx(tds_of(&t)[0].2, 98.0) && approx(tds_of(&t)[0].3, 25.2)
        && table.collapsed_borders.len() == 12
        && table.suppress_border_paint
        && approx(table_natural_width(table, &ctx), 49.6));
    // Hidden border suppresses its edges entirely (rule 1):
    // only the left/top/bottom outer segments survive.
    let t = tree("body{margin:0} table{border-collapse:collapse} \
                  td{border:4px solid red} td.h{border-style:hidden}",
        vec![tbl(vec![tr(vec![td("aa"),
            Node::Element(el("td", &[("class", "h")], vec![txt("bb")]))])])]);
    let table = find(&t.root, "table").unwrap();
    check!("table-collapse-hidden", table.collapsed_borders.len() == 3
        && approx(table.width, 41.6) && approx(tds_of(&t)[1].2, 18.8));
    // Wider border wins over style/origin: the 10px dashed
    // left border of the second cell is the shared segment.
    let t = tree("body{margin:0} table{border-collapse:collapse} \
                  td{border:2px solid red} td.w{border-left:10px dashed blue}",
        vec![tbl(vec![tr(vec![td("aa"),
            Node::Element(el("td", &[("class", "w")], vec![txt("bb")]))])])]);
    let table = find(&t.root, "table").unwrap();
    check!("table-collapse-wide", table.collapsed_borders.iter()
        .any(|s| approx(s.w, 10.0) && s.style == "dashed" && approx(s.x, 20.8))
        && approx(table.width, 51.6));
    // Separate borders with 10px spacing.
    let t = tree("body{margin:0} table{border-spacing:10px} td{border:1px solid}",
        vec![tbl(vec![tr(vec![td("aa"), td("bb")])])]);
    let table = find(&t.root, "table").unwrap();
    check!("table-separate-spacing", approx(table.width, 71.6)
        && approx(table.height, 43.2) && approx(tds_of(&t)[1].0, 40.8));
    // Vertical alignment in a 62px row: UA default and
    // middle centre the text (21.4), bottom 41.8, top 1
    // (padding only)
    // (text-atom y inside the cell, padding included).
    let va = |css: &str| {
        let t = tree(css, vec![tbl(vec![tr(vec![
            Node::Element(el("td", &[("class", "t")], vec![txt("aa")])), td("b")])])]);
        let mut v = Vec::new();
        all_tag(&t.root, "td", &mut v);
        v[1].children[0].y
    };
    check!("table-valign",
        approx(va("body{margin:0} table{width:200px} td.t{height:60px}"), 21.4)
        && approx(va("body{margin:0} table{width:200px} td.t{height:60px} \
                      td{vertical-align:bottom}"), 41.8)
        && approx(va("body{margin:0} table{width:200px} td.t{height:60px} \
                      td{vertical-align:top}"), 1.0));
    // Definite table height distributes extra over auto rows
    // (47 each for height:100px, content centred).
    let t = tree("body{margin:0} table{width:200px;height:100px}",
        vec![tbl(vec![tr(vec![td("aa")]), tr(vec![td("b")])])]);
    check!("table-definite-height",
        approx(find(&t.root, "table").unwrap().height, 100.0)
        && approx(tds_of(&t)[0].3, 47.0) && approx(tds_of(&t)[1].3, 47.0));
    // Auto layout shrink stops at min-content: a 60px table
    // with 110.8 of min-content overflows its specified width.
    let t = tree("body{margin:0} table{width:60px}",
        vec![tbl(vec![tr(vec![td("aaaaaaaaaa"), td("bb")])])]);
    check!("table-shrink-min-floor",
        approx(find(&t.root, "table").unwrap().width, 110.8)
        && approx(tds_of(&t)[0].2, 86.0));
    // Empty table takes its definite height; natural width
    // is one border-spacing (2). A row with no cells is 0.
    let t = tree("body{margin:0} table{width:200px;height:50px}", vec![tbl(vec![])]);
    let table = find(&t.root, "table").unwrap();
    let t2 = tree("body{margin:0} table{width:200px}", vec![tbl(vec![tr(vec![])])]);
    check!("table-empty", approx(table.height, 50.0)
        && approx(table_natural_width(table, &ctx), 2.0)
        && find(&t2.root, "table").unwrap().height == 0.0);
    // FINDING: caption + a cell-less row: ncols == 0 returns
    // 0 height, losing the laid-out caption entirely.
    let t = tree("body{margin:0} table{width:200px}", vec![tbl(vec![
        Node::Element(el("caption", &[], vec![txt("cap")])),
        tr(vec![])])]);
    check!("table-caption-nocells-finding",
        find(&t.root, "table").unwrap().height == 0.0);
    // visibility:collapse on a col / a row zeroes that track
    // in the collapsing model; the other track takes all.
    let t = tree("body{margin:0} table{border-collapse:collapse;width:200px} \
                  col.h{visibility:collapse}", vec![tbl(vec![
        Node::Element(el("colgroup", &[], vec![
            Node::Element(el("col", &[("class", "h")], vec![])),
            Node::Element(el("col", &[], vec![]))])),
        tr(vec![td("aa"), td("bb")])])]);
    check!("table-vis-collapse-col", approx(tds_of(&t)[0].2, 0.0)
        && approx(tds_of(&t)[1].2, 200.0));
    let t = tree("body{margin:0} table{border-collapse:collapse;width:200px} \
                  tr.h{visibility:collapse}", vec![tbl(vec![
        Node::Element(el("tr", &[("class", "h")], vec![td("aa")])),
        tr(vec![td("bb")])])]);
    check!("table-vis-collapse-row", approx(tds_of(&t)[0].3, 0.0)
        && approx(tds_of(&t)[1].3, 21.2)
        && approx(find(&t.root, "table").unwrap().height, 21.2));
    // Percentage cell width: 25% of 200 = 50 content + 2
    // padding = 52 column; the auto column takes the rest.
    let t = tree("body{margin:0} table{width:200px} td.a{width:25%}",
        vec![tbl(vec![tr(vec![
            Node::Element(el("td", &[("class", "a")], vec![txt("a")])), td("b")])])]);
    check!("table-pct-cell", approx(tds_of(&t)[0].2, 52.0)
        && approx(tds_of(&t)[1].2, 142.0));
    // Direct helpers: rows/placement with rowspan occupancy.
    let t = tree("body{margin:0}", vec![tbl(vec![
        Node::Element(el("tbody", &[], vec![
            tr(vec![Node::Element(el("td",
                &[("colspan", "2"), ("rowspan", "2")], vec![txt("a")])), td("b")]),
            tr(vec![td("c")])]))])]);
    let table = find(&t.root, "table").unwrap();
    let rows = table_rows(table);
    let (placed, ncols) = table_placement(table, &rows, 0);
    check!("table-rows-placement", rows == vec![(Some(0), 0), (Some(0), 1)]
        && ncols == 3 && placed[0][0].col == 0 && placed[0][0].colspan == 2
        && placed[0][1].col == 2 && placed[1][0].col == 2);
    // table_cols expands colgroup span and col span, tracks
    // group ids and collapsed flags (contrast the hint
    // finding above: this helper does expand colgroup span).
    let t = tree("body{margin:0} colgroup{width:30px} \
                  col.b{width:40px;visibility:collapse}", vec![tbl(vec![
        Node::Element(el("colgroup", &[("span", "2")], vec![])),
        Node::Element(el("colgroup", &[], vec![
            Node::Element(el("col", &[("class", "b"), ("span", "2")], vec![]))])),
        tr(vec![td("a")])])]);
    let cols = table_cols(find(&t.root, "table").unwrap());
    check!("table-cols-direct", cols.len() == 4
        && cols[0].group.as_ref().map(|g| g.0) == Some(0)
        && cols[3].group.as_ref().map(|g| g.0) == Some(1)
        && !cols[0].collapsed && cols[2].collapsed && cols[3].collapsed
        && cols[0].styles.width.as_deref() == Some("30px"));
    // border_cand: hidden/none zeroed, empty style with a
    // width becomes solid.
    let mut st = LayoutStyles::default();
    st.border_width = ["4px".into(), "0".into(), "2px".into(), "".into()];
    st.border_style = ["solid".into(), "hidden".into(), "".into(), "none".into()];
    let cands: Vec<_> = (0..4).map(|s| border_cand(&st, s, 5, &ctx, None)).collect();
    check!("border-cand-direct", cands[0].width == 4.0 && cands[0].style == "solid"
        && cands[1].width == 0.0 && cands[1].style == "hidden"
        && cands[2].width == 2.0 && cands[2].style == "solid"
        && cands[3].width == 0.0 && cands[3].style == "none");
    // resolve_edge precedence: hidden > width > style >
    // origin; empty candidate list is none/0.
    let mk = |w: f32, s: &str, o: u8| BorderCand {
        width: w, style: s.into(), color: None, origin: o };
    check!("resolve-edge-direct",
        resolve_edge(vec![mk(10.0, "solid", 5), mk(0.0, "hidden", 0)]).style == "hidden"
        && resolve_edge(vec![mk(2.0, "double", 5), mk(4.0, "inset", 0)]).width == 4.0
        && resolve_edge(vec![mk(2.0, "inset", 5), mk(2.0, "double", 0)]).style == "double"
        && resolve_edge(vec![]).style == "none");
    // collapsed_grid direct: shared edge wins 4, outer
    // half-borders 2.
    let t = tree("body{margin:0} table{border-collapse:collapse} \
                  td{border:4px solid red}",
        vec![tbl(vec![tr(vec![td("aa"), td("bb")])])]);
    let table = find(&t.root, "table").unwrap();
    let rows = table_rows(table);
    let (placed, ncols) = table_placement(table, &rows, 0);
    let grid = collapsed_grid(table, &rows, &placed, ncols, &ctx);
    check!("collapsed-grid-direct", grid.win_v[0][1].width == 4.0
        && grid.left_half == 2.0 && grid.right_half == 2.0
        && grid.top_half == 2.0
        && cell_half_borders(&grid, 0, &placed[0][0]) == [2.0, 2.0, 2.0, 2.0]);
    // MathML: mrow lays children on a common midline; mo
    // gets operator padding (15.44 wide for one glyph).
    let m = |tag: &str, kids: Vec<Node>| Node::Element(el(tag, &[], kids));
    let t = tree("body{margin:0}", vec![m("math", vec![m("mrow", vec![
        m("mi", vec![txt("x")]), m("mo", vec![txt("+")]), m("mn", vec![txt("1")])])])]);
    let math = find(&t.root, "math").unwrap();
    check!("math-mrow", approx(math.width, 32.24) && approx(math.height, 19.2)
        && approx(find(&t.root, "mo").unwrap().width, 15.44));
    // mfrac: numerator centred over denominator, rule via
    // denominator top border; height 41.4.
    let t = tree("body{margin:0}", vec![m("math", vec![m("mfrac", vec![
        m("mrow", vec![txt("aa")]), m("mrow", vec![txt("bbbb")])])])]);
    let frac = find(&t.root, "mfrac").unwrap();
    check!("math-mfrac", approx(frac.width, 41.6) && approx(frac.height, 41.4)
        && approx(frac.children[0].x, 8.4) && approx(frac.children[1].y, 22.2)
        && frac.children[1].border.top == 1.0);
    // FINDING: a third mfrac child just stacks below (no
    // arity check); height 60.6.
    let t = tree("body{margin:0}", vec![m("math", vec![m("mfrac", vec![
        m("mrow", vec![txt("a")]), m("mrow", vec![txt("b")]),
        m("mrow", vec![txt("c")])])])]);
    check!("math-mfrac3-finding",
        approx(find(&t.root, "mfrac").unwrap().height, 60.6));
    // msup/msub: script shrunk by style computation (6.048
    // wide), base shifted by 0.35em / script dropped 0.2em.
    let t = tree("body{margin:0}", vec![m("math", vec![m("msup", vec![
        m("mi", vec![txt("x")]), m("mn", vec![txt("2")])])])]);
    let sup = find(&t.root, "msup").unwrap();
    check!("math-msup", approx(sup.height, 24.8)
        && approx(sup.children[0].y, 5.6) && approx(sup.children[1].x, 8.4)
        && approx(sup.children[1].width, 6.048));
    let t = tree("body{margin:0}", vec![m("math", vec![m("msub", vec![
        m("mi", vec![txt("x")]), m("mn", vec![txt("2")])])])]);
    let sub = find(&t.root, "msub").unwrap();
    check!("math-msub", approx(sub.height, 22.4)
        && approx(sub.children[1].y, 8.576));
    // FINDING: msubsup natural width counts both scripts
    // side by side (20.496) though layout stacks them in
    // one script column (extent 14.448).
    let t = tree("body{margin:0}", vec![m("math", vec![m("msubsup", vec![
        m("mi", vec![txt("x")]), m("mn", vec![txt("1")]),
        m("mn", vec![txt("2")])])])]);
    let ss = find(&t.root, "msubsup").unwrap();
    check!("math-msubsup-finding", approx(ss.height, 28.0)
        && approx(ss.width, 20.496)
        && approx(ss.children[2].x + ss.children[2].width, 14.448));
    // msqrt reserves 0.7em radical, overline via top border.
    let t = tree("body{margin:0}", vec![m("math", vec![m("msqrt", vec![
        m("mrow", vec![txt("aa")])])])]);
    let sq = find(&t.root, "msqrt").unwrap();
    check!("math-msqrt", approx(sq.width, 28.0) && approx(sq.height, 24.2)
        && approx(sq.children[0].x, 11.2) && sq.border.top == 1.0);
    // FINDING: mroot index is placed at the content origin,
    // overlapping the radical reserve.
    let t = tree("body{margin:0}", vec![m("math", vec![m("mroot", vec![
        m("mrow", vec![txt("aa")]), m("mn", vec![txt("3")])])])]);
    let root = find(&t.root, "mroot").unwrap();
    check!("math-mroot-finding", approx(root.width, 31.2)
        && root.children[1].x == 0.0 && root.children[1].y == 0.0
        && approx(root.children[0].x, 11.2));
    // mtable: columns sized by widest cell + 8 padding.
    let t = tree("body{margin:0}", vec![m("math", vec![m("mtable", vec![
        m("mtr", vec![m("mtd", vec![txt("aa")]), m("mtd", vec![txt("b")])]),
        m("mtr", vec![m("mtd", vec![txt("c")]), m("mtd", vec![txt("dddd")])])])])]);
    let mt = find(&t.root, "mtable").unwrap();
    check!("math-mtable", approx(mt.width, 66.4) && approx(mt.height, 38.4)
        && approx(mt.children[0].children[1].x, 24.8));
    // Whitespace-only MathML text generates no advance; an
    // empty msup is one line-height tall.
    let t = tree("body{margin:0}", vec![m("math", vec![m("mrow", vec![
        txt("  "), m("mi", vec![txt("x")])])])]);
    let t2 = tree("body{margin:0}", vec![m("math", vec![m("msup", vec![])])]);
    check!("math-ws-empty", approx(find(&t.root, "math").unwrap().width, 16.8)
        && approx(find(&t2.root, "msup").unwrap().height, 19.2));


    unsafe {
        println!("{}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 {
            std::process::exit(1);
        }
    }
}
