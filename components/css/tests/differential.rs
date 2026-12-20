// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected values are hand-computed from CSS rules as this
// engine implements them (specificity tuples, cascade
// layering, shorthand expansion, unit arithmetic, colour
// conversion) plus as-is finding pins: parse never errors,
// invalid selector-list members dropped individually, no
// inheritance in this file, JS overrides lose to
// !important, custom-property name case mismatch, grid
// shorthands not expanded and @supports grid shape-only,
// @layer/@container/@scope skipped, media rem broken,
// lenient combinators, panics on hand-built empty selector
// / clamp min>max / #-hex slicing a multi-byte char,
// focus-within cache staleness, content_urls returning
// background URLs. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-css \
//     && timeout 60 /tmp/diff-css
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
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
fn el(tag: &str, attrs: &[(&str, &str)]) -> Element {
    let mut e = Element::new(tag);
    e.attributes = attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    e
}
fn doc(css: &str, root: Element) -> Document {
    Document {
        root,
        stylesheets: vec![StylesheetRef { href: None, content: css.to_string() }],
    }
}
fn ctx<'a>(e: &'a Element) -> ElemCtx<'a> {
    ElemCtx { element: e, index: 0, sibling_count: 1, type_index: 0, type_count: 1, path: "0" }
}
/// Cascade for `elem` under an <html> root, one sheet.
fn decls(css: &str, elem: &Element) -> Vec<(String, String)> {
    let root = el("html", &[]);
    let d = doc(css, root.clone());
    let c = Cascade::from_document(&d, 1024.0, 768.0);
    let anc = [ElemCtx::root(&root)];
    c.declarations_for(&anc, &ctx(elem), &[])
}
fn get(out: &[(String, String)], prop: &str) -> Option<String> {
    out.iter().rev().find(|(p, _)| p == prop).map(|(_, v)| v.clone())
}
fn spec(s: &str) -> Option<(u32, u32, u32)> {
    parse_selector(s).map(|x| x.specificity())
}
fn expand(p: &str, v: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    expand_declaration(p, v, &mut out);
    out
}
fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}
fn rgba(c: Option<Color>) -> Option<(u8, u8, u8, u8)> {
    c.map(|c| (c.r, c.g, c.b, c.a))
}

fn main() {
    // ---- parse: recovery, never errors ----
    check!("parse-empty", parse("").map(|s| s.rules.len()) == Ok(0));
    check!("parse-garbage-ok", parse("{{{ ;;; }}}").map(|s| s.rules.len()) == Ok(0));
    check!("parse-unterminated", parse("div { color: red").map(|s| s.rules.len()) == Ok(1));
    let s = parse("div { color: red; bogus; width: } .a, >> { top: 1px } span { margin: 0 }").unwrap();
    check!("parse-recovery-rules", s.rules.len() == 3);
    check!("parse-invalid-member-dropped", s.rules[1].selectors.len() == 1);
    check!("parse-empty-rule-vanishes", parse("div{} p{color:red}").unwrap().rules.len() == 1);
    check!("parse-unknown-prop-kept",
        get(&decls("div{banana: yes}", &el("div", &[])), "banana").as_deref() == Some("yes"));
    let d = parse_declarations("COLOR: red !IMPORTANT; --x:; --y: 1px ! important; bad; 9bad: x; top: 0");
    check!("decl-parse", d.len() == 5
        && d[0].property == "color" && d[0].important
        && d[1].property == "--x" && value_to_string(&d[1].value).is_empty()
        && d[2].property == "--y" && d[2].important
        && d[3].property == "9bad"
        && d[4].property == "top" && !d[4].important);
    check!("decl-value-is-keyword",
        matches!(parse_declarations("width: 10px")[0].value, Value::Keyword(_)));
    check!("comment-stripped", parse("/* c */ div{color/*x*/:red}").unwrap().rules.len() == 1);
    check!("unterminated-comment", parse("p{color:red} /* span{top:0}").unwrap().rules.len() == 1);
    // Non-ASCII inside a string is mangled byte-by-byte (pin).
    let s = parse("div{content: \"é\"}").unwrap();
    check!("string-nonascii-mangled",
        value_to_string(&s.rules[0].declarations[0].value) == "\"Ã©\"");
    check!("cdata-and-html-comment",
        parse("<!-- div{color:red} --> <![CDATA[ p{top:0} ]]>").unwrap().rules.len() == 2);

    // ---- at-rules ----
    let s = parse("@layer a { div{color:red} } @container (min-width:1px){div{color:red}} \
                   @scope { div{color:red} } @keyframes k { from{top:0} } \
                   @font-face { font-family: x } @import 'x.css'; span{left:0}").unwrap();
    check!("at-rules-skipped", s.rules.len() == 1);
    check!("media-matching-entered",
        parse("@media screen {div{color:red}}").unwrap().rules.len() == 1);
    check!("media-nonmatching-discarded",
        parse("@media print {div{color:red}}").unwrap().rules.len() == 0);
    check!("media-viewport-param",
        parse_viewport("@media (min-width: 2000px){div{color:red}}", 2560.0, 1440.0)
            .unwrap().rules.len() == 1);
    check!("supports-entered",
        parse("@supports (display: grid){div{color:red}}").unwrap().rules.len() == 1);
    check!("supports-rejected",
        parse("@supports (display: banana){div{color:red}}").unwrap().rules.len() == 0);
    // Nesting: & and descendant.
    let s = parse(".a { color: red; &:hover { color: blue } .b { top: 0 } }").unwrap();
    check!("nesting-rules", s.rules.len() == 3);

    // ---- selectors: specificity ----
    check!("spec-universal", spec("*") == Some((0, 0, 0)));
    check!("spec-type", spec("div") == Some((0, 0, 1)));
    check!("spec-compound", spec("div.c#i[a]:hover::before") == Some((1, 3, 2)));
    check!("spec-where-zero", spec(":where(#i)") == Some((0, 0, 0)));
    check!("spec-is-max", spec(":is(#i, .c)") == Some((1, 0, 0)));
    check!("spec-not-max", spec(":not(div.c)") == Some((0, 1, 1)));
    check!("spec-has-max", spec(":has(> .c)") == Some((0, 1, 0)));
    check!("spec-unknown-pseudo-counts", spec("div:banana") == Some((0, 1, 1)));
    check!("spec-descendant-sum", spec("div p.c") == Some((0, 1, 2)));
    // Leniency pins.
    check!("sel-leading-combinator", spec("> div") == Some((0, 0, 1)));
    check!("sel-trailing-combinator", spec("div >") == Some((0, 0, 1)));
    check!("sel-double-combinator", parse_selector("div > > span")
        .map(|s| s.combinators) == Some(vec![Combinator::Child]));
    check!("sel-second-type-wins", parse_selector("div*span")
        .map(|s| s.compounds[0].tag.clone()) == Some(Some("span".to_string())));
    check!("sel-comma-invalid", parse_selector("div,span").is_none());
    check!("sel-empty", parse_selector("").is_none());
    check!("sel-escapes", parse_selector(".a\\:b")
        .map(|s| s.compounds[0].classes.clone()) == Some(vec!["a:b".to_string()]));
    check!("sel-nth-invalid", matches!(
        parse_selector(":nth-child(banana)").map(|s| s.compounds[0].pseudos.clone()),
        Some(p) if matches!(p[0], Pseudo::NthChild(0, 0))));

    // ---- cascade: specificity, order, important, layers ----
    let e = el("div", &[("id", "i"), ("class", "c")]);
    check!("cascade-specificity",
        get(&decls("div{color:red} .c{color:green} #i{color:blue}", &e), "color").as_deref()
            == Some("blue"));
    check!("cascade-source-order",
        get(&decls(".c{color:green} .c{color:gold}", &e), "color").as_deref() == Some("gold"));
    check!("cascade-important-beats-id",
        get(&decls("#i{color:blue} div{color:red !important}", &e), "color").as_deref()
            == Some("red"));
    let e_inline = el("div", &[("id", "i"), ("style", "color: pink")]);
    check!("cascade-inline-beats-id",
        get(&decls("#i{color:blue}", &e_inline), "color").as_deref() == Some("pink"));
    check!("cascade-important-beats-inline",
        get(&decls("div{color:red !important}", &e_inline), "color").as_deref() == Some("red"));
    let mut e_js = el("div", &[("style", "color: pink; top: 1px !important")]);
    e_js.computed_styles = vec![("color".into(), "black".into()), ("top".into(), "9px".into())];
    let out = decls("div{color:red}", &e_js);
    check!("cascade-js-beats-inline", get(&out, "color").as_deref() == Some("black"));
    check!("cascade-js-loses-to-important-inline", get(&out, "top").as_deref() == Some("1px"));
    // Empty JS value removes the inline declaration.
    let mut e_rm = el("div", &[("style", "color: pink; margin: 1px 2px")]);
    e_rm.computed_styles = vec![("color".into(), "".into()), ("margin-top".into(), "".into())];
    let out = decls("div{color:red}", &e_rm);
    check!("cascade-js-empty-removes-inline", get(&out, "color").as_deref() == Some("red"));
    check!("cascade-js-empty-partial-shorthand",
        get(&out, "margin-top").is_none()
            && get(&out, "margin-right").as_deref() == Some("2px"));
    // No inheritance in this file.
    let out = decls("html{color:red} div{width:1px}", &el("div", &[]));
    check!("no-inheritance", get(&out, "color").is_none()
        && get(&out, "width").as_deref() == Some("1px"));
    // Selector-list rule uses best matching specificity.
    check!("cascade-list-best-spec",
        get(&decls("div, #i {color:blue} .c{color:green}",
                   &el("div", &[("id", "i"), ("class", "c")])), "color").as_deref()
            == Some("blue"));

    // ---- matching: combinators, nth, attr, has, state ----
    let mut parent = el("div", &[]);
    parent.children = vec![
        Node::Element(el("p", &[("class", "a")])),
        Node::Text("x".into()),
        Node::Element(el("p", &[("class", "b"), ("data-x", "Hello-World")])),
        Node::Element(el("span", &[])),
    ];
    let root = el("html", &[]);
    let css = "p + p{color:red} p ~ span{color:blue} p:nth-of-type(2){top:0} \
               div:has(> span){left:0} [data-x='hello-world' i]{right:0} \
               p:first-child{bottom:0} span:last-child{margin-top:0}";
    let d = doc(css, root.clone());
    let c = Cascade::from_document(&d, 1024.0, 768.0);
    let anc = [ElemCtx::root(&root),
               ElemCtx { element: &parent, index: 0, sibling_count: 1,
                         type_index: 0, type_count: 1, path: "0" }];
    let sibs = element_siblings(&parent);
    check!("siblings-shape", sibs.len() == 3 && sibs[1].index == 1
        && sibs[1].type_index == 1 && sibs[1].type_count == 2);
    let out0 = c.declarations_for(&anc, &sibs[0], &[]);
    let out1 = c.declarations_for(&anc, &sibs[1], &[]);
    let out2 = c.declarations_for(&anc, &sibs[2], &[]);
    check!("match-first-child", get(&out0, "bottom").as_deref() == Some("0")
        && get(&out0, "color").is_none());
    check!("match-adjacent-nth-attr", get(&out1, "color").as_deref() == Some("red")
        && get(&out1, "top").as_deref() == Some("0")
        && get(&out1, "right").as_deref() == Some("0"));
    check!("match-general-sibling-last", get(&out2, "color").as_deref() == Some("blue")
        && get(&out2, "margin-top").as_deref() == Some("0"));
    check!("match-has-child",
        get(&c.declarations_for(&anc[..1], &anc[1], &[]), "left").as_deref() == Some("0"));
    check!("match-not-empty-list",
        get(&decls("div:not(){color:red}", &el("div", &[])), "color").as_deref() == Some("red"));
    check!("match-is-empty-list",
        get(&decls("div:is(){color:red}", &el("div", &[])), "color").is_none());
    check!("match-unknown-pseudo-never",
        get(&decls("div:banana{color:red}", &el("div", &[])), "color").is_none());
    check!("match-pseudo-element-not-element",
        get(&decls("div::before{color:red}", &el("div", &[])), "color").is_none());
    // ::before via declarations_for_pseudo.
    let d = doc("div::before{content:'x'} div{color:red}", root.clone());
    let c = Cascade::from_document(&d, 1024.0, 768.0);
    let div = el("div", &[]);
    let anc = [ElemCtx::root(&root)];
    check!("pseudo-before",
        get(&c.declarations_for_pseudo(&anc, &ctx(&div), &[], "before"), "content")
            .as_deref() == Some("'x'"));
    check!("pseudo-after-absent",
        c.declarations_for_pseudo(&anc, &ctx(&div), &[], "after").is_empty());
    // :root, :empty, :checked, :disabled/:enabled, :lang/:dir.
    check!("match-root",
        get(&decls(":root{color:red}", &el("div", &[])), "color").is_none());
    let mut e_empty = el("div", &[]);
    e_empty.children = vec![Node::Comment("c".into()), Node::Text("".into())];
    check!("match-empty-comment-text",
        get(&decls("div:empty{color:red}", &e_empty), "color").as_deref() == Some("red"));
    check!("match-checked",
        get(&decls("input:checked{color:red}",
                   &el("input", &[("checked", "")])), "color").as_deref() == Some("red"));
    check!("match-disabled-enabled",
        get(&decls("button:disabled{color:red} button:enabled{top:0}",
                   &el("button", &[("disabled", "")])), "color").as_deref() == Some("red"));
    let root_lang = el("html", &[("lang", "en-GB"), ("dir", "rtl")]);
    let d = doc("div:lang(en){color:red} div:dir(rtl){top:0}", root_lang.clone());
    let c = Cascade::from_document(&d, 1024.0, 768.0);
    let out = c.declarations_for(&[ElemCtx::root(&root_lang)], &ctx(&div), &[]);
    check!("match-lang-dir", get(&out, "color").as_deref() == Some("red")
        && get(&out, "top").as_deref() == Some("0"));

    // ---- custom properties / var() ----
    let s = parse(":root{--MyVar: 10px; --x: 1px; --x: 2px} div{width:1px}").unwrap();
    check!("vars-collected-lowercased-dupes", s.vars
        == pairs(&[("--myvar", "10px"), ("--x", "1px"), ("--x", "2px")]));
    let out = decls(":root{--MyVar: 10px; --x: 1px} div{width: var(--MyVar); \
                     height: var(--myvar); top: VAR(--x); left: var(--nope, 3px); \
                     right: var(--nope)}", &el("div", &[]));
    check!("var-case-mismatch-empty", get(&out, "width").as_deref() == Some(""));
    check!("var-lowercase-resolves", get(&out, "height").as_deref() == Some("10px"));
    check!("var-uppercase-fn-unresolved", get(&out, "top").as_deref() == Some("VAR(--x)"));
    check!("var-fallback", get(&out, "left").as_deref() == Some("3px"));
    check!("var-unknown-empty", get(&out, "right").as_deref() == Some(""));
    check!("var-cycle-left-after-8",
        resolve_vars("var(--a)", &pairs(&[("--a", "var(--a)")])).contains("var(--a)"));
    check!("var-nested-fallback",
        resolve_vars("var(--a, var(--b, 4px))", &[]) == "4px");
    check!("var-own-decl-wins",
        get(&decls(":root{--x: 1px} div{--x: 5px; width: var(--x)}", &el("div", &[])),
            "width").as_deref() == Some("5px"));

    // ---- shorthand expansion (incl. grid pass-through) ----
    check!("expand-margin-2", expand("margin", "1px 2px") == pairs(&[
        ("margin-top", "1px"), ("margin-right", "2px"),
        ("margin-bottom", "1px"), ("margin-left", "2px")]));
    check!("expand-margin-5-truncates",
        get(&expand("margin", "1px 2px 3px 4px 5px"), "margin-left").as_deref() == Some("4px"));
    check!("expand-border", expand("border", "2px solid red").len() == 12
        && get(&expand("border", "red"), "border-top-style").as_deref() == Some("none")
        && get(&expand("border", "red"), "border-top-color").as_deref() == Some("red"));
    check!("expand-border-radius-first-only",
        expand("border-radius", "1px 2px / 3px") == pairs(&[("border-radius", "1px")]));
    check!("expand-background", expand("background", "url(x.png) red") == pairs(&[
        ("background", "url(x.png) red"), ("background-color", "red")]));
    check!("expand-font", get(&expand("font", "italic bold 12px/1.5 serif"), "font-size")
            .as_deref() == Some("12px")
        && get(&expand("font", "italic bold 12px/1.5 serif"), "line-height")
            .as_deref() == Some("1.5")
        && get(&expand("font", "italic bold 12px/1.5 serif"), "font-family")
            .as_deref() == Some("serif"));
    check!("expand-flex-1", expand("flex", "1") == pairs(&[
        ("flex-grow", "1"), ("flex-shrink", "1"), ("flex-basis", "0%")]));
    check!("expand-flex-invalid-basis-partial",
        expand("flex", "0 0 4") == pairs(&[("flex-grow", "0"), ("flex-shrink", "0")]));
    check!("expand-flex-negative-nothing", expand("flex", "-1").is_empty());
    check!("expand-gap", expand("gap", "1px") == pairs(&[
        ("row-gap", "1px"), ("column-gap", "1px")]));
    check!("expand-grid-gap-not-expanded",
        expand("grid-gap", "1px 2px") == pairs(&[("grid-gap", "1px 2px")]));
    check!("expand-grid-column-passthrough",
        expand("grid-column", "1 / 3") == pairs(&[("grid-column", "1 / 3")]));
    check!("expand-grid-template-passthrough",
        expand("grid-template-columns", "1fr 2fr")
            == pairs(&[("grid-template-columns", "1fr 2fr")]));
    check!("expand-place-items",
        expand("place-items", "safe center start") == pairs(&[
            ("align-items", "safe center"), ("justify-items", "start")]));
    check!("expand-overflow", expand("overflow", "hidden auto") == pairs(&[
        ("overflow-x", "hidden"), ("overflow-y", "auto")]));

    // ---- @supports / CSS.supports ----
    check!("supports-display-grid", supports_declaration("display", "grid"));
    check!("supports-grid-tracks", supports_declaration("grid-template-columns", "1fr 2fr"));
    check!("supports-grid-subgrid-no",
        !supports_declaration("grid-template-columns", "subgrid"));
    check!("supports-grid-repeat-shape-only",
        supports_declaration("grid-template-columns", "repeat(foo)"));
    check!("supports-grid-line-names",
        supports_declaration("grid-template-columns", "[a] 1fr [b]"));
    check!("supports-grid-slash-no",
        !supports_declaration("grid-template-columns", "1fr / 2fr"));
    check!("supports-grid-area", supports_declaration("grid-area", "1 / 2 / 3 / 4"));
    check!("supports-grid-auto-flow", supports_declaration("grid-auto-flow", "dense row"));
    check!("supports-unknown-no", !supports_declaration("banana", "red"));
    check!("supports-unknown-csswide-no", !supports_declaration("banana", "inherit"));
    check!("supports-known-csswide", supports_declaration("color", "inherit"));
    check!("supports-var-garbage-yes",
        supports_declaration("color", "var(--x) garbage !!!"));
    check!("supports-unitless-width-no", !supports_declaration("width", "5"));
    check!("supports-zero-width", supports_declaration("width", "0"));
    check!("supports-transform-3d-no", !supports_declaration("transform", "rotateX(1deg)"));
    check!("supports-transform-2d", supports_declaration("transform", "rotate(1deg)"));
    check!("supports-cond-basic", supports_condition("(display: grid)"));
    check!("supports-cond-not", !supports_condition("not (display: grid)"));
    check!("supports-cond-mixed-malformed",
        !supports_condition("(display: grid) and (color: red) or (width: 1px)"));
    check!("supports-cond-selector", supports_condition("selector(div.c)"));
    check!("supports-cond-selector-unknown",
        !supports_condition("selector(div:banana)"));
    check!("supports-cond-font-tech", !supports_condition("font-tech(color-COLRv1)"));
    check!("supports-cond-trailing-garbage",
        !supports_condition("(display: grid) trailing"));

    // ---- media queries ----
    check!("media-empty", media_matches_str(""));
    check!("media-screen", media_matches_str("screen"));
    check!("media-print-no", !media_matches_str("print"));
    check!("media-not-print", media_matches_str("not print"));
    check!("media-min-width", media_matches_str("only screen and (min-width: 100px)"));
    check!("media-em", media_matches_str("(min-width: 10em)"));
    check!("media-rem-broken", media_matches_str("(min-width: 100rem)"));
    check!("media-range-syntax-no", !media_matches_str("(width >= 100px)"));
    check!("media-orientation-invalid-landscape",
        media_matches_str("(orientation: banana)"));
    check!("media-dark-no", !media_matches_str("(prefers-color-scheme: dark)"));
    check!("media-reduced-motion", media_matches_str("(prefers-reduced-motion: reduce)"));
    check!("media-comma-or", media_matches_str("print, screen"));
    check!("media-unknown-type", !media_matches_str("tv"));
    check!("media-vp", media_matches_str_vp("(max-width: 500px)", 400.0, 800.0));

    // ---- colours ----
    check!("color-named", rgba(Color::parse("rebeccapurple")) == Some((102, 51, 153, 255)));
    check!("color-transparent", rgba(Color::parse("transparent")) == Some((0, 0, 0, 0)));
    check!("color-hex3", rgba(Color::parse("#f00")) == Some((255, 0, 0, 255)));
    check!("color-hex8", rgba(Color::parse("#ff000080")) == Some((255, 0, 0, 128)));
    check!("color-hex5-none", Color::parse("#12345").is_none());
    check!("color-rgb-clamp-extra",
        rgba(Color::parse("rgb(300, -5, 0, 0.5, 99)")) == Some((255, 0, 0, 255)));
    check!("color-rgb-space-alpha",
        rgba(Color::parse("rgba(255 0 0 / 50%)")) == Some((255, 0, 0, 127)));
    check!("color-rgb-percent",
        rgba(Color::parse("rgb(100%, 0%, 0%)")) == Some((255, 0, 0, 255)));
    check!("color-hsl", rgba(Color::parse("hsl(120, 100%, 50%)")) == Some((0, 255, 0, 255)));
    check!("color-hsl-turn-none", Color::parse("hsl(0.5turn, 100%, 50%)").is_none());
    check!("color-currentcolor-none", Color::parse("currentcolor").is_none());
    check!("color-hex-multibyte-panics",
        std::panic::catch_unwind(|| Color::parse("#éx")).is_err());

    // ---- lengths ----
    let lctx = LengthCtx { percent_basis: 200.0, font_size: 16.0, root_font_size: 10.0,
                           viewport_width: 1024.0, viewport_height: 768.0 };
    check!("len-px", eval_length("5px", &lctx) == Some(5.0));
    check!("len-unitless-px", eval_length("5", &lctx) == Some(5.0));
    check!("len-em-rem-percent", eval_length("1em", &lctx) == Some(16.0)
        && eval_length("2rem", &lctx) == Some(20.0)
        && eval_length("50%", &lctx) == Some(100.0));
    check!("len-vw", eval_length("10vw", &lctx).map(|v| (v - 102.4).abs() < 0.01) == Some(true));
    check!("len-calc", eval_length("calc(1px + 2px * 3)", &lctx) == Some(7.0));
    check!("len-calc-percent", eval_length("calc(100% - 10px)", &lctx) == Some(190.0));
    check!("len-calc-div-zero", eval_length("calc(10px / 0)", &lctx).is_none());
    check!("len-min-max", eval_length("min(3px, 1px)", &lctx) == Some(1.0)
        && eval_length("max(3px, 1px)", &lctx) == Some(3.0));
    check!("len-clamp", eval_length("clamp(0px, 5px, 3px)", &lctx) == Some(3.0));
    check!("len-clamp-min-gt-max-panics",
        std::panic::catch_unwind(|| eval_length("clamp(10px, 5px, 0px)", &lctx)).is_err());
    check!("len-unknown-unit", eval_length("5zz", &lctx).is_none());
    check!("len-auto-none", eval_length("auto", &lctx).is_none());
    check!("len-thin-medium-thick", eval_length("thin", &lctx) == Some(1.0)
        && eval_length("medium", &lctx) == Some(3.0)
        && eval_length("thick", &lctx) == Some(5.0));
    // Boundary ch: stub prop_advance('0')=7 -> 0.525em (D2c).
    check!("len-ch-boundary",
        eval_length("1ch", &lctx).map(|v| (v - 8.4).abs() < 0.001) == Some(true));
    check!("len-ex", eval_length("1ex", &lctx) == Some(8.0));
    check!("plt-exponent-not-parsed",
        parse_length_token("1e2px") == Some((1.0, "e2px".to_string())));
    check!("plt-space-before-unit",
        parse_length_token("5 px") == Some((5.0, "px".to_string())));

    // ---- splitting / urls / misc ----
    check!("split-top-level", split_top_level("a,(b,c),\"d,e\"", ',')
        == vec!["a", "(b,c)", "\"d,e\""]);
    check!("split-value-tokens",
        split_value_tokens("calc(100% - 10px) solid 'a b'")
            == vec!["calc(100% - 10px)", "solid", "'a b'"]);
    check!("image-urls-grouped-dedup-data",
        image_urls("a{background: url(b.png)} b{content: url(a.png)} \
                    c{background-image: url(c.png); background: url(data:x)} \
                    d{content: url(a.png)}")
            == vec!["a.png", "c.png", "b.png"]);
    check!("content-urls-returns-background-too",
        content_urls("a{background: url(b.png)}") == vec!["b.png"]);
    check!("value-to-string-color-drops-alpha",
        value_to_string(&Value::Color(Color::rgba(1, 2, 3, 4))) == "#010203");

    // ---- panics from hand-built selectors (pub fields) ----
    let root = el("html", &[]);
    let d = doc("div{color:red}", root.clone());
    let c = Cascade::from_document(&d, 1024.0, 768.0);
    let div = el("div", &[]);
    let anc = [ElemCtx::root(&root)];
    let empty = Selector { compounds: vec![], combinators: vec![] };
    check!("matches-empty-selector-panics", std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| c.matches(&empty, &anc, &ctx(&div)))).is_err());
    let bad = Selector {
        compounds: vec![parse_selector("div").unwrap().compounds[0].clone(),
                        parse_selector("span").unwrap().compounds[0].clone()],
        combinators: vec![],
    };
    check!("matches-missing-combinator-panics", std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| c.matches(&bad, &anc, &ctx(&el("span", &[]))))).is_err());

    // ---- cache staleness: :focus-within descendant autofocus ----
    let mut child = el("p", &[]);
    child.children = vec![Node::Element(el("span", &[]))];
    let mut div3 = el("div", &[]);
    div3.children = vec![Node::Element(child)];
    let d = doc("div:focus-within{color:red} div{color:blue}", root.clone());
    let c = Cascade::from_document(&d, 1024.0, 768.0);
    check!("focus-within-before",
        get(&c.declarations_for(&anc, &ctx(&div3), &[]), "color").as_deref() == Some("blue"));
    if let Node::Element(ch) = &mut div3.children[0] {
        ch.children = vec![Node::Element(el("span", &[("autofocus", "")]))];
    }
    check!("focus-within-cache-stale",
        get(&c.declarations_for(&anc, &ctx(&div3), &[]), "color").as_deref() == Some("blue"));

    // ---- order overflow: >4096 declarations in one rule ----
    let many = format!("div{{{}}} div{{color:blue}}",
        (0..4100).map(|i| format!("--p{i}: {i};")).collect::<Vec<_>>().join(""));
    let out = decls(&many, &el("div", &[]));
    check!("order-4096-overflow", out.len() == 4101
        && out.iter().position(|(p, _)| p == "color").map(|i| i < 4100) == Some(true));

    // ---- apply_styles / from_document dedup ----
    let mut d2 = doc("div{color:red}", el("html", &[]));
    check!("apply-styles-ok", apply_styles(&mut d2) == Ok(()));
    let mut root2 = el("html", &[]);
    let mut style_el = el("style", &[]);
    style_el.children = vec![Node::Text("p{color:red}".into())];
    root2.children = vec![Node::Element(style_el)];
    let d3 = Document { root: root2, stylesheets: vec![
        StylesheetRef { href: None, content: "p{color:red}".into() },
        StylesheetRef { href: None, content: "p{color:red}".into() },
    ]};
    check!("from-document-dedups-sheets",
        Cascade::from_document(&d3, 1024.0, 768.0).sheet.rules.len() == 1);

    unsafe { println!("PASS {} FAIL {}", PASS, FAIL) };
    unsafe { std::process::exit(if FAIL == 0 { 0 } else { 1 }) };
}
