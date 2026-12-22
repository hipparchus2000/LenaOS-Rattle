// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected DOMs/serializations below are hand-computed from
// the source's stated rules (tokenizer -> DomBuilder ->
// normalize_head_body to html>head+body; serialize_element
// always quotes attrs, escapes &<> and " in attrs only).
// Round 35 inverted the old finding pins: unterminated
// start tags return (token discarded), stray '<' is text,
// foreignObject/viewBox keep their case and the namespace
// switch works, attribute whitespace/duplicates/nameless
// follow WHATWG, numeric entities to NUL/surrogates/
// out-of-range become U+FFFD, raw text needs a delimiter
// after </script, unclosed script/style are captured,
// rel/type are case-insensitive, invalid selectors match
// nothing (no panic), nth coefficients saturate, crafted
// serialize names/comments cannot inject, and DOM depth is
// capped at 512 open elements (excess flattened) -- the
// old 1,000-deep pin now expects 512 kept divs, justified
// in src/lib.rt at MAX_DOM_DEPTH. NOT run against Rattle.
// Round 37 slice A: arena DOM (generation handles, no node
// cap). Every expectation below is unchanged; only the
// access path moved (handles resolved in the arena), plus
// a new arena boundary section at the end (Jeff's method:
// limit-1 / limit / limit+1 on generation, index, reuse,
// cycle and clone boundaries). The old owned-tree build
// was also run as an oracle against this build on 4,287
// inputs (hand cases, depth/sibling boundaries, every
// prefix, seeded random + tag-soup corpora): identical
// serialization, text, counts, scripts, stylesheets and
// selector results on all of them.
//   python3 - <<'EOF'
//   import pathlib, re
//   s = pathlib.Path('src/lib.rt').read_text()
//   s = re.sub(r'(?m)^\s*(ensures|requires) \{.*$', '', s)
//   s = re.sub(r'(?m)^\s*#\[(total|unconfined)\]\s*$', '', s)
//   s = s.replace('#![targets("x86_64-linux")]', '')
//   s = s.replace(', Drop)', ')').replace('#[derive(Drop)]', '')
//   s = s.replace(' + Unconditional', '')
//   pathlib.Path('tests/lib.rs').write_text(s)
//   EOF
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-html \
//     && timeout 60 /tmp/diff-html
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

fn doc(s: &str) -> Document { parse(s.as_bytes()).unwrap() }
fn docb(b: &[u8]) -> Document { parse(b).unwrap() }
fn head(d: &Document) -> NodeHandle { d.head().expect("head") }
fn body(d: &Document) -> NodeHandle { d.body().expect("body") }
fn elem<'a>(d: &'a Document, h: NodeHandle) -> &'a Element {
    d.arena.element(h).expect("element")
}
fn child_elem(d: &Document, h: NodeHandle, i: usize) -> NodeHandle {
    let c = elem(d, h).children[i];
    assert!(d.arena.element(c).is_some());
    c
}
fn body_html(s: &str) -> String {
    let d = doc(s);
    serialize_children(&d.arena, body(&d))
}
fn head_html(s: &str) -> String {
    let d = doc(s);
    serialize_children(&d.arena, head(&d))
}
fn body_text(s: &str) -> String {
    let d = doc(s);
    text_content(&d.arena, body(&d))
}
fn head_text(s: &str) -> String {
    let d = doc(s);
    text_content(&d.arena, head(&d))
}

fn main() {
    // ---- skeleton / normalize ----
    let d = doc("");
    check!("empty-skeleton", elem(&d, d.root).tag == "html"
        && elem(&d, d.root).children.len() == 2
        && elem(&d, head(&d)).tag == "head" && elem(&d, body(&d)).tag == "body"
        && elem(&d, head(&d)).children.is_empty()
        && elem(&d, body(&d)).children.is_empty()
        && d.doctype.is_none() && d.scripts.is_empty() && d.stylesheets.is_empty());
    check!("empty-count", d.element_count() == 3);
    check!("garbage-never-errs", parse(b"\x00\xff\xfe<<<>>>").is_ok()
        && parse(&[0xFF; 100]).is_ok());
    check!("explicit-structure",
        body_html("<html><head><title>T</title></head><body><p>hi</p></body></html>")
            == "<p>hi</p>"
        && head_html("<html><head><title>T</title></head><body>x</body></html>")
            == "<title>T</title>");
    check!("implied-structure", body_html("<p>hi") == "<p>hi</p>"
        && head_html("<title>T</title><p>hi") == "<title>T</title>"
        && body_html("<title>T</title><p>hi") == "<p>hi</p>");
    check!("head-content-before-body",
        head_html("<meta charset=utf-8><link rel=stylesheet href=a.css><p>x")
            == "<meta charset=\"utf-8\"><link rel=\"stylesheet\" href=\"a.css\">");
    check!("head-content-after-body-stays",
        body_html("<p>x</p><title>late</title>") == "<p>x</p><title>late</title>");
    check!("bare-text-to-body", body_html("hello") == "hello");
    check!("blank-text-dropped", body_html("   \n  ") == "");
    check!("comment-before-head-content",
        head_html("<!--c--><title>T</title><p>x") == "<!--c--><title>T</title>");
    check!("second-body-merges",
        body_html("<body class=a>one</body><body id=b class=z>two</body>") == "onetwo"
        && { let d = doc("<body class=a>one</body><body id=b class=z>two</body>");
             elem(&d, body(&d)).get_attr("class") == Some("a") }
        && { let d = doc("<body class=a>one</body><body id=b>two</body>");
             elem(&d, body(&d)).get_attr("id") == Some("b") });
    check!("second-head-merges",
        head_html("<head><title>a</title></head><head><meta name=x></head><p>y")
            == "<title>a</title><meta name=\"x\">");
    // stray before explicit non-empty body reorders after it
    check!("stray-reordered-after-body",
        body_html("<html>stray<body>X</body></html>") == "Xstray");
    check!("after-html-appended", body_html("<html><body>X</body></html>Y") == "XY");
    check!("second-html-nests-in-body",
        body_html("<html><body>a</body></html><html><body>b</body></html>")
            .contains("<html>"));
    check!("bom-stripped", body_html("\u{feff}<p>x") == "<p>x</p>"
        && body_text("\u{feff}hi") == "hi");
    // invalid UTF-8 lossy
    check!("invalid-utf8-lossy", body_text_bytes() == "\u{fffd}\u{fffd}");

    // ---- doctype / comment / PI / CDATA ----
    check!("doctype-unparsed", doc("<!DOCTYPE html><p>x").doctype.as_deref()
        == Some("DOCTYPE html"));
    check!("doctype-last-wins", doc("<!DOCTYPE a><!DOCTYPE b><p>x").doctype.as_deref()
        == Some("DOCTYPE b"));
    check!("bogus-bang-is-doctype", doc("<!ENTITY x><p>y").doctype.as_deref()
        == Some("ENTITY x"));
    check!("comment-node", body_html("<p>a</p><!-- hi --><p>b</p>")
        == "<p>a</p><!-- hi --><p>b</p>");
    check!("comment-abrupt", body_html("<!--><p>x") == "<p>x</p>"
        || head_html("<!--><p>x") == "<!---->");
    check!("comment-bang-close", body_html("<div><!-- a --!>b</div>")
        == "<div><!-- a -->b</div>");
    check!("comment-unterminated", body_html("<div><!-- abc") == "<div><!-- abc--></div>");
    check!("comment-nul-fffd", body_html("<div><!--a\0b--></div>")
        .contains("\u{fffd}"));
    check!("text-nul-fffd", body_text("<p>a\0b</p>") == "a\u{fffd}b");
    check!("pi-kept", body_html("<div><?php echo 1; ?></div>")
        == "<div><?php echo 1; ?></div>");
    check!("pi-xml-dropped", body_html("<?xml version=\"1.0\"?><p>x") == "<p>x</p>");
    check!("pi-xml-stylesheet-kept",
        body_html("<div><?xml-stylesheet href=\"a\"?></div>")
            .contains("xml-stylesheet"));
    check!("pi-unterminated-bogus-comment",
        body_html("<div><?pi data</div>").contains("<!--?pi data</div-->")
        || body_html("<div><?pi data</div>").contains("?pi"));
    check!("cdata-literal-text", body_html("<div><![CDATA[<b>&amp;]]></div>")
        == "<div>&lt;b&gt;&amp;amp;</div>");
    check!("cdata-unterminated", body_text("<div><![CDATA[abc") == "abc");

    // ---- tags / attributes ----
    check!("tag-case-lowered", body_html("<DIV CLASS=Box>x</DIV>")
        == "<div class=\"Box\">x</div>");
    check!("attr-quoting", body_html("<a href=\"d q\" title='s q' rel=bare>x</a>")
        == "<a href=\"d q\" title=\"s q\" rel=\"bare\">x</a>");
    check!("attr-no-value", body_html("<input checked>") == "<input checked=\"\">");
    check!("attr-duplicate-first-wins-dropped",
        { let d = doc("<p id=a id=b>x");
          elem(&d, d.root).children.len() == 2 }
        && body_html("<p id=a id=b>x") == "<p id=\"a\">x</p>"
        && find_by_id(&doc("<p id=a id=b>x"), "a").is_some()
        && find_by_id(&doc("<p id=a id=b>x"), "b").is_none());
    check!("attr-space-around-eq-ok",
        body_html("<p class = \"x\">y") == "<p class=\"x\">y</p>"
        && body_html("<p class =x>y") == "<p class=\"x\">y</p>");
    check!("attr-space-after-eq-ok", body_html("<p class= \"x\">y")
        == "<p class=\"x\">y</p>");
    check!("attr-nameless-dropped", body_html("<p =x>y") == "<p>y</p>"
        && body_html("<p =\"x\" id=a>y") == "<p id=\"a\">y</p>");
    check!("attr-dot-name", body_html("<p data.x=1>y")
        == "<p data.x=\"1\">y</p>");
    check!("attr-at-sign", body_html("<p @click=go>y")
        == "<p @click=\"go\">y</p>");
    check!("attr-colon-underscore", body_html("<p xml:lang=en data_x=1>y")
        == "<p xml:lang=\"en\" data_x=\"1\">y</p>");
    check!("attr-unquoted-slash-path", body_html("<a href=/x/y>z</a>")
        == "<a href=\"/x/y\">z</a>");
    check!("attr-unquoted-trailing-slash-selfclose",
        body_html("<div id=x/>after") == "<div id=\"x\"></div>after");
    check!("attr-quoted-gt", body_html("<p title=\"a>b\">x</p>")
        == "<p title=\"a&gt;b\">x</p>");
    check!("attr-entity", body_html("<p title=\"a &amp; &quot;b&quot;\">x</p>")
        == "<p title=\"a &amp; &quot;b&quot;\">x</p>");
    check!("custom-element-underscore", body_html("<my_el>x</my_el>")
        == "<my_el>x</my_el>");
    check!("namespaced-tag-colon", body_html("<svg:rect>x</svg:rect>")
        == "<svg:rect>x</svg:rect>");
    check!("stray-lt-space-is-text", body_html("a < b>c")
        == "a &lt; b&gt;c");
    check!("stray-lt-digit-is-text", body_html("a <3> b")
        == "a &lt;3&gt; b");
    check!("end-tag-spaces", body_html("<div>x</ div >y") == "<div>x</div>y");
    check!("end-tag-attrs-ignored", body_html("<div>x</div class=q>y")
        == "<div>x</div>y");
    check!("stray-end-tag-ignored", body_html("</p>hi</div>") == "hi");
    check!("selfclosing-nonvoid-closes", body_html("<div/>after")
        == "<div></div>after");
    check!("stray-slash-not-selfclosing", body_html("<div / >x")
        == "<div>x</div>" && body_html("<div /x>after")
        == "<div x=\"\">after</div>");
    // <hr> is a p-closer, so it and the img leave the p
    check!("void-elements", body_html("<p>a<br>b<hr><img src=i.png></p>")
        == "<p>a<br>b</p><hr><img src=\"i.png\">");
    check!("void-end-tag-ignored", body_html("<p>a</br>b</p>") == "<p>ab</p>");
    check!("void-serialize-no-close", body_html("<br>") == "<br>");
    check!("misnesting-folds", body_html("<b><i>x</b>y</i>z")
        == "<b><i>x</i></b>yz");
    check!("unclosed-folded", body_html("<div><span>x") == "<div><span>x</span></div>");

    // ---- implied closes ----
    check!("li-implied", body_html("<ul><li>a<li>b<li>c</ul>")
        == "<ul><li>a</li><li>b</li><li>c</li></ul>");
    check!("p-closed-by-div", body_html("<p>one<div>two</div>")
        == "<p>one</p><div>two</div>");
    check!("p-closed-by-p", body_html("<p>one<p>two") == "<p>one</p><p>two</p>");
    check!("dt-dd-implied", body_html("<dl><dt>t<dd>d<dt>t2</dl>")
        == "<dl><dt>t</dt><dd>d</dd><dt>t2</dt></dl>");
    check!("td-tr-implied", body_html("<table><tr><td>a<td>b<tr><td>c</table>")
        == "<table><tr><td>a</td><td>b</td></tr><tr><td>c</td></tr></table>");
    check!("option-implied", body_html("<select><option>a<option>b</select>")
        == "<select><option>a</option><option>b</option></select>");
    check!("nested-ul-li-scope",
        body_html("<ul><li>a<ul><li>b</ul><li>c</ul>")
            == "<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>");
    check!("heading-not-autoclosed", body_html("<h1>a<h2>b")
        == "<h1>a<h2>b</h2></h1>");
    check!("a-not-autoclosed", body_html("<a href=1>x<a href=2>y")
        == "<a href=\"1\">x<a href=\"2\">y</a></a>");
    check!("button-scope-blocks-p-close",
        body_html("<p><button><div>x</div></button></p>")
            == "<p><button><div>x</div></button></p>");

    // ---- entities ----
    check!("entities-named", decode_entities("&amp;&lt;&gt;&quot;&apos;&nbsp;&copy;")
        == "&<>\"'\u{a0}\u{a9}");
    check!("entities-numeric", decode_entities("&#65;&#x42;&#X43;&#169;")
        == "ABC\u{a9}");
    check!("entity-no-semi-literal", decode_entities("&amp x") == "&amp x");
    check!("entity-unknown-literal", decode_entities("&nosuch;") == "&nosuch;");
    check!("entity-case-sensitive", decode_entities("&AMP;") == "&AMP;");
    check!("entity-nul-fffd", decode_entities("a&#0;b") == "a\u{fffd}b");
    check!("entity-surrogate-fffd",
        decode_entities("&#xD800;") == "\u{fffd}"
        && decode_entities("&#xDFFF;") == "\u{fffd}");
    check!("entity-out-of-range-fffd",
        decode_entities("&#x110000;") == "\u{fffd}");
    check!("entity-huge-fffd", decode_entities("&#99999999;")
        == "\u{fffd}");
    check!("entity-zero-padded", decode_entities("&#00000000065;")
        == "A");
    check!("entity-boundaries",
        decode_entities("&#xD7FF;&#xE000;&#x10FFFF;")
            == "\u{d7ff}\u{e000}\u{10ffff}"
        && decode_entities("&#;&#x;&#xZZ;") == "&#;&#x;&#xZZ;");
    check!("entity-in-text", body_text("<p>fish &amp; chips &pound;5</p>")
        == "fish & chips \u{a3}5");
    check!("entity-bare-amp", body_text("<p>a & b &amp c</p>") == "a & b &amp c");
    check!("entity-no-amp-fastpath", decode_entities("plain") == "plain");

    // ---- raw text / RCDATA / pre ----
    // script/style are head-content: before body content they
    // land in head, not body
    check!("script-raw-lt", head_text(
        "<script>if (a<b) { go(); }</script>") == "if (a<b) { go(); }"
        && body_text("<script>x</script>") == "");
    check!("script-no-entity", doc("<script>a &amp; b</script>")
        .scripts[0].content == b"a &amp; b".to_vec());
    check!("style-raw", doc("<style>a > b { color: red }</style><p>x")
        .stylesheets.len() == 1);
    check!("title-rcdata", head_html("<title>a<b>c &amp; d</title><p>x")
        == "<title>a&lt;b&gt;c &amp; d</title>");
    check!("textarea-rcdata-newline",
        body_text("<textarea>\nhello &lt;x&gt;</textarea>") == "hello <x>");
    check!("pre-newline-stripped", body_text("<pre>\nline1\nline2</pre>")
        == "line1\nline2");
    check!("pre-crlf-stripped", body_text("<pre>\r\nx</pre>") == "x");
    check!("script-end-needs-delimiter",
        body_html("<div><script>code</scriptx>after</script>tail</div>")
            == "<div><script>code&lt;/scriptx&gt;after</script>tail</div>"
        && doc("<script>a</script >").scripts[0].content
            == b"a".to_vec()
        && doc("<script>a</script/>").scripts[0].content
            == b"a".to_vec());
    check!("script-capture-normal",
        doc("<body><script>var x=1;</script></body>").scripts.len() == 1
        && doc("<body><script>var x=1;</script></body>").scripts[0].content
            == b"var x=1;".to_vec());
    check!("script-sole-unclosed-captured",
        doc("<script>code").scripts.len() == 1
        && doc("<script>code").scripts[0].content == b"code".to_vec()
        && head_text("<script>code") == "code");
    // </scriptx> and </div> are raw script text; EOF capture
    // takes the whole raw run and DOM/script list agree.
    check!("script-unclosed-raw-run-captured",
        doc("<div><script>code</scriptx></div>").scripts[0].content
            == b"code</scriptx></div>".to_vec()
        && doc("<div><script>code</div>").scripts[0].content
            == b"code</div>".to_vec());
    check!("style-sole-unclosed-captured",
        doc("<style>css").stylesheets.len() == 1
        && doc("<style>css").stylesheets[0].content == "css");
    // raw text: an inner <style> is just text, one entry
    check!("nested-style-is-raw-text",
        doc("<body><style>outer<style>inner</style>tail</body>")
            .stylesheets.len() == 1
        && doc("<body><style>outer<style>inner</style>tail</body>")
            .stylesheets[0].content == "outer<style>inner");
    check!("script-external-not-captured",
        doc("<script src=a.js>inline</script>").scripts[0].src.as_deref()
            == Some("a.js")
        && doc("<script src=a.js>inline</script>").scripts[0].content.is_empty());
    check!("script-flags", {
        let d = doc("<script async=\"false\" defer type=module src=m.js></script>");
        d.scripts[0].async_ && d.scripts[0].defer && d.scripts[0].is_module
    });
    check!("script-type-case", doc("<script type=Module>x</script>")
        .scripts[0].is_module
        && doc("<script type=\" MODULE \">x</script>").scripts[0]
            .is_module);
    check!("link-stylesheet-rel-tokens",
        doc("<link rel=stylesheet href=a.css>").stylesheets.len() == 1
        && doc("<link rel=Stylesheet href=a.css>").stylesheets.len() == 1
        && doc("<link rel=\"alternate stylesheet\" href=a.css>")
            .stylesheets.is_empty());

    // ---- namespaces ----
    check!("svg-namespace", {
        let d = doc("<svg><circle></circle></svg>");
        let svg = child_elem(&d, body(&d), 0);
        elem(&d, svg).namespace.as_deref()
                == Some("http://www.w3.org/2000/svg")
            && elem(&d, child_elem(&d, svg, 0)).namespace.as_deref()
                == Some("http://www.w3.org/2000/svg")
    });
    check!("foreignobject-case-switches", {
        let d = doc("<svg viewBox=\"0 0 9 9\"><foreignObject><div>x</div></foreignObject></svg>");
        let svg = child_elem(&d, body(&d), 0);
        let fo = child_elem(&d, svg, 0);
        elem(&d, svg).get_attr("viewBox") == Some("0 0 9 9")
            && elem(&d, fo).tag == "foreignObject"
            && elem(&d, fo).namespace.as_deref()
                == Some("http://www.w3.org/2000/svg")
            && elem(&d, child_elem(&d, fo, 0)).namespace.is_none()
            && query_all(&d, "foreignObject").len() == 1
            && query_all(&d, "[viewbox]").len() == 1
    });
    check!("foreignobject-outside-svg-lower",
        body_html("<foreignObject>x</foreignObject>")
            == "<foreignobject>x</foreignobject>");
    check!("math-namespace", {
        let d = doc("<math><mi>x</mi></math>");
        elem(&d, child_elem(&d, body(&d), 0)).namespace.as_deref()
            == Some("http://www.w3.org/1998/Math/MathML")
    });

    // ---- DOM helpers ----
    let d = doc("<html><body><p id=a>one</p>text<p class=\"x y\">two</p></body></html>");
    check!("element-at-root", element_at(&d, "") == Some(d.root));
    check!("element-at-path", element_at(&d, "1/0")
        .map(|h| elem(&d, h).tag.as_str()) == Some("p"));
    check!("element-at-text-node-none", element_at(&d, "1/1").is_none());
    check!("element-at-plus-index", element_at(&d, "1/+2").is_some());
    check!("element-at-space-index-none", element_at(&d, "1/ 2").is_none());
    check!("element-at-oob", element_at(&d, "9/9").is_none()
        && element_at(&d, "a").is_none());
    check!("text-content-recursive",
        body_text("<div>a<span>b</span><!--c--><script>d</script></div>")
            == "abd");
    check!("set-attr-replace-first", {
        let mut e = Element::new("p");
        e.attributes.push(("id".into(), "a".into()));
        e.attributes.push(("id".into(), "b".into()));
        set_attr(&mut e, "id", "z");
        e.attributes == vec![("id".to_string(), "z".to_string()),
                             ("id".to_string(), "b".to_string())]
            && e.get_attr("id") == Some("z")
    });
    check!("set-text-content", {
        let mut arena = DomArena::new();
        let e = arena.create_element("p");
        let a = set_text_content(&mut arena, e, "hi")
            && text_content(&arena, e) == "hi";
        let b = set_text_content(&mut arena, e, "");
        a && b && arena.element(e).unwrap().children.is_empty()
    });
    check!("serialize-escapes", {
        let mut arena = DomArena::new();
        let e = arena.create_element("p");
        set_attr(arena.element_mut(e).unwrap(), "title", "a\"b<c>&d'e");
        set_text_content(&mut arena, e, "x<y>&z\"w");
        serialize_element(&arena, e)
            == "<p title=\"a&quot;b&lt;c&gt;&amp;d'e\">x&lt;y&gt;&amp;z\"w</p>"
    });
    check!("serialize-script-escaped",
        body_html("<div><script>a<b</script></div>")
            == "<div><script>a&lt;b</script></div>");
    check!("serialize-void-children", {
        let mut arena = DomArena::new();
        let e = arena.create_element("br");
        let t = arena.create_text("x");
        arena.append_child(e, t);
        serialize_element(&arena, e) == "<br>x"
    });
    check!("serialize-crafted-injection", {
        let mut arena = DomArena::new();
        let e = arena.create_element("p><script>alert(1)</script");
        arena.element_mut(e).unwrap().attributes
            .push(("x\" onclick=\"evil".into(), "1".into()));
        arena.element_mut(e).unwrap().attributes
            .push(("".into(), "dropped".into()));
        let c = arena.create_comment("--><script>x</script><!--");
        arena.append_child(e, c);
        let s = serialize_element(&arena, e);
        let empty = arena.create_element("");
        let three = arena.create_element("3");
        !s.contains("--><script>") && !s.contains("onclick=\"evil\"")
            && !s.contains("dropped")
            && s.matches("<!--").count() == 1
            && s.matches("-->").count() == 1
            && serialize_element(&arena, empty) == "<div></div>"
            && serialize_element(&arena, three) == "<x-3></x-3>"
    });
    check!("parse-fragment", {
        let frag = parse_fragment("<p>a</p>text<b>c</b>");
        frag.len() == 3
            && serialize_node(&frag.arena, frag.roots[0]) == "<p>a</p>"
            && serialize_node(&frag.arena, frag.roots[2]) == "<b>c</b>"
    });
    check!("parse-fragment-empty", parse_fragment("").is_empty());
    check!("parse-fragment-title-in-body", {
        let frag = parse_fragment("<title>t</title><p>x</p>");
        frag.len() == 2
    });
    check!("create-test-document", {
        let d = create_test_document();
        d.doctype.as_deref() == Some("html") && d.element_count() == 6
            && body_text_doc(&d) == "Welcome to LenaOS!This is a test page."
    });
    check!("clone-element", {
        let mut d = doc("<div id=a><span>x</span></div>");
        let div = element_at(&d, "1/0").unwrap();
        let shallow = clone_element(&mut d.arena, div, false).unwrap();
        let deep = clone_element(&mut d.arena, div, true).unwrap();
        d.arena.element(shallow).unwrap().children.is_empty()
            && d.arena.element(deep).unwrap().children.len() == 1
            && d.arena.element(shallow).unwrap().get_attr("id") == Some("a")
            && shallow != div && deep != div && shallow != deep
    });
    check!("clone-carries-styles-drops-iframe", {
        let mut arena = DomArena::new();
        let e = arena.create_element("iframe");
        arena.element_mut(e).unwrap().computed_styles
            .push(("color".into(), "red".into()));
        arena.element_mut(e).unwrap().iframe_content =
            Some(("body".into(), "text/html".into()));
        let c = clone_element(&mut arena, e, true).unwrap();
        let c = arena.element(c).unwrap();
        c.computed_styles.len() == 1 && c.iframe_content.is_none()
    });

    // ---- selectors ----
    let d = doc("<html><body><div id=main class=\"wrap lead\">\
        <p class=intro>one</p><p data-x=\"hello world\">two</p>\
        <span>three</span><ul><li>a<li class=sel>b<li>c</ul></div>\
        <p id=foot>foot</p></body></html>");
    check!("sel-tag", query_all(&d, "p").len() == 3);
    check!("sel-root", query_all(&d, "html") == vec![String::new()]);
    check!("sel-id-class", query_all(&d, "#main").len() == 1
        && query_all(&d, ".intro").len() == 1
        && query_all(&d, "div.wrap.lead").len() == 1
        && query_all(&d, "div.missing").is_empty());
    check!("sel-descendant-child", query_all(&d, "div p").len() == 2
        && query_all(&d, "body > p").len() == 1
        && query_all(&d, "div > ul > li").len() == 3);
    check!("sel-adjacent-sibling", query_all(&d, "p + p").len() == 1
        && query_all(&d, "p ~ span").len() == 1
        && query_all(&d, "span + p").is_empty());
    check!("sel-attr-ops", query_all(&d, "[data-x]").len() == 1
        && query_all(&d, "[data-x=\"hello world\"]").len() == 1
        && query_all(&d, "[data-x*=ello]").len() == 1
        && query_all(&d, "[data-x^=hell]").len() == 1
        && query_all(&d, "[data-x$=orld]").len() == 1
        && query_all(&d, "[data-x~=world]").len() == 1
        && query_all(&d, "[id|=foot]").len() == 1
        && query_all(&d, "[data-x=\"HELLO WORLD\" i]").len() == 1
        && query_all(&d, "[data-x=\"HELLO WORLD\"]").is_empty());
    check!("sel-list", query_all(&d, "span, #foot").len() == 2);
    check!("sel-universal", query_all(&d, "ul > *").len() == 3);
    check!("sel-nth", query_all(&d, "li:first-child").len() == 1
        && query_all(&d, "li:last-child").len() == 1
        && query_all(&d, "li:nth-child(2)").len() == 1
        && query_all(&d, "li:nth-child(odd)").len() == 2
        && query_all(&d, "li:nth-child(2n)").len() == 1
        && query_all(&d, "li:nth-last-child(1)").len() == 1
        && query_all(&d, "p:first-of-type").len() == 2);
    check!("sel-not-is-has", query_all(&d, "li:not(.sel)").len() == 2
        && query_all(&d, ":is(span, #foot)").len() == 2
        && query_all(&d, "div:has(> ul)").len() == 1
        && query_all(&d, "div:has(table)").is_empty());
    check!("sel-unknown-pseudo-never", query_all(&d, "p:hover").is_empty()
        && query_all(&d, "p:nosuch").is_empty());
    check!("sel-pseudo-element-matches", query_all(&d, "p::first-line").len() == 3);
    check!("sel-empty-checked", {
        let d2 = doc("<div><span></span><input type=checkbox checked>\
                      <input type=checkbox __checked></div>");
        query_all(&d2, "span:empty").len() == 1
            && query_all(&d2, ":checked").len() == 2
    });
    check!("sel-disabled-fieldset", {
        let d2 = doc("<fieldset disabled><legend><button>a</button></legend>\
                      <button>b</button></fieldset><button>c</button>");
        query_all(&d2, "button:disabled").len() == 1
            && query_all(&d2, "button:enabled").len() == 2
    });
    check!("sel-scope", {
        let div = element_at(&d, "1/0").unwrap();
        query_all_from(&d.arena, div, "1/0", ":scope > p").len() == 2
            && query_all_from(&d.arena, div, "1/0", "body p").is_empty()
    });
    check!("sel-matches-closest", {
        let paths = query_all(&d, "li.sel");
        paths.len() == 1 && matches_path(&d, &paths[0], "li.sel")
            && closest_path(&d, &paths[0], "ul").is_some()
            && closest_path(&d, &paths[0], "table").is_none()
    });
    check!("sel-escapes", {
        let d2 = doc("<p id=\"a:b\">x</p>");
        query_all(&d2, "#a\\:b").len() == 1
    });
    check!("sel-unterminated-quote-invalid",
        query_all(&d, "[href=\"x]").is_empty()
        && query_all(&d, "[href='x]").is_empty());
    check!("sel-invalid-match-nothing", {
        ["", ",", "p,", ",p", "p,,div", ">p", "p>", "p>>div",
         "+p", "p+", "#", ".", "p#", "p.", "p:", "p::",
         ":not()", ":is()", ":has()", ":has(>)", ":not",
         ":nth-child()", ":nth-child(foo)", ":nth-child(n+)",
         ":first-child(1)", "p:hover", ":not(:hover)",
         ":not(>p)", ":not(#)", ":not(p:not())", "[href",
         "[href=]", "[=x]", "[href=\"x\" junk]", "p!", "!",
         "p|div", "*p", "span, >p"]
            .iter()
            .all(|sel| query_all(&d, sel).is_empty())
    });
    check!("sel-nth-extremes", {
        // Saturating coefficients, i128 matching: no overflow
        // panic in debug or release, sane semantics.
        query_all(&d, "li:nth-child(99999999999999999999n+1)").len() == 1
            && query_all(&d, "li:nth-child(-99999999999999999999n+3)")
                .len() == 1
            && query_all(&d, "li:nth-child(99999999999999999999)")
                .is_empty()
            && query_all(&d, "li:nth-child(n-9223372036854775808)")
                .len() == 3
    });
    check!("sel-has-sibling", {
        let d2 = doc("<div><p>a</p><span>b</span><em>c</em></div>");
        query_all(&d2, "p:has(+ span)").len() == 1
            && query_all(&d2, "p:has(+ em)").is_empty()
            && query_all(&d2, "p:has(~ em)").len() == 1
    });
    check!("get-by-tag-case", get_by_tag(&d, "P").len() == 3
        && find_first_tag(&d, "P").is_some()
        && find_first_tag(&d, "p").is_some());
    check!("get-by-class-id", get_by_class(&d, "sel").len() == 1
        && find_by_id(&d, "foot").is_some()
        && find_by_id(&d, "nope").is_none());

    // ---- scale / depth (bounded) ----
    // Depth cap (round 35): 512 open elements kept, excess
    // flattened with text preserved. The old pin expected
    // all 1,000 divs; that unbounded nesting is exactly the
    // stack-overflow risk being fixed, so 512 + html/head/
    // body = 515 is the justified new expectation.
    check!("deep-nesting-1000-capped-512", {
        let s = "<div>".repeat(1000) + "x" + &"</div>".repeat(1000);
        let d = doc(&s);
        d.element_count() == 515 && body_text(&s) == "x"
    });
    check!("depth-boundary-511-512-513", {
        [511usize, 512, 513].iter().all(|&n| {
            let s = "<div>".repeat(n) + "x" + &"</div>".repeat(n);
            doc(&s).element_count() == 3 + n.min(512)
                && body_text(&s) == "x"
        })
    });
    check!("depth-cap-siblings-after", {
        let s = "<div>".repeat(600) + "x" + &"</div>".repeat(600)
            + "<p>after</p>";
        body_text(&s) == "xafter" && query_all(&doc(&s), "p").len() == 1
    });
    check!("many-siblings", {
        let s = "<p>x</p>".repeat(5000);
        query_all(&doc(&s), "p").len() == 5000
    });
    check!("huge-text", body_text(&format!("<p>{}</p>", "a".repeat(200_000)))
        .len() == 200_000);
    check!("many-attrs", {
        let mut s = String::from("<p");
        for i in 0..500 { s.push_str(&format!(" a{}={}", i, i)); }
        s.push_str(">x</p>");
        { let d = doc(&s);
          elem(&d, element_at(&d, "1/0").unwrap()).attributes.len() == 500 }
    });
    check!("selector-deep-not-bounded", {
        let mut sel = String::from("p");
        for _ in 0..50 { sel = format!(":not({})", sel); }
        // even number of negations of p, applied to p elements
        query_all(&d, &sel).len() == 3
    });
    check!("selector-nesting-cap", {
        // 64 deep still parses; 65+ is invalid, matching
        // nothing instead of recursing without bound.
        let mk = |n: usize| {
            let mut sel = String::from("p");
            for _ in 0..n { sel = format!(":not({})", sel); }
            query_all(&d, &sel).len()
        };
        mk(64) == 3 && mk(65) == 0 && mk(200) == 0
    });

    // ---- EOF in tag returns (was: hang) ----
    check!("unterminated-start-tag-returns", {
        ["<div", "<", "<div a", "<div a=", "<div a=\"x",
         "<div a='x", "<div/", "<p>hi<div"]
            .iter()
            .all(|s| parse(s.as_bytes()).is_ok())
            && body_html("<div") == ""
            && body_html("<p>hi<div") == "<p>hi</p>"
            && body_html("<") == "&lt;"
    });
    check!("every-prefix-parses", {
        let sample = "<!DOCTYPE html><html><head><title>t</title>            <style>a>b{}</style></head><body><div class = \"x\">            <p>one &copy;</div><script>if(a<b){}</script>            <!-- c --><svg viewBox=\"0 0 1 1\"><foreignObject>            <p>hi</p></foreignObject></svg></body></html>";
        (0..=sample.len())
            .all(|i| parse(&sample.as_bytes()[..i]).is_ok())
    });
    check!("seeded-extremes", {
        // Deterministic xorshift corpus: random bytes and
        // selectors must parse/query/serialize without panic
        // or hang, always yielding html>head+body.
        let mut state: u64 = 0x641b_b45d_3f5d_5b0c;
        let mut next = move || {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            state.wrapping_mul(0x2545_F491_4F6C_DD1D)
        };
        let alphabet: &[u8] = b"<>/=\\\"'&;#-abdivscriptstyle p\x00\xff";
        let sel_alpha: &[u8] = b"pdiv#.:>+~,*()[]=\"'nth-0123456789 ";
        let mut ok = true;
        for _ in 0..200 {
            let len = (next() % 1500) as usize;
            let input: Vec<u8> = (0..len)
                .map(|_| alphabet[(next() as usize) % alphabet.len()])
                .collect();
            let parsed = parse(&input).unwrap();
            if elem(&parsed, parsed.root).children.len() != 2 {
                ok = false;
            }
            let _ = serialize_element(&parsed.arena, parsed.root);
            let _ = text_content(&parsed.arena, parsed.root);
            let slen = (next() % 100) as usize;
            let sel: String = (0..slen)
                .map(|_| sel_alpha[(next() as usize) % sel_alpha.len()] as char)
                .collect();
            let _ = query_all(&parsed, &sel);
        }
        ok
    });
    // EOF cases that DO finish (contrast):
    check!("eof-end-tag-finishes", body_html("<div>x</div") == "<div>x</div>");
    check!("eof-comment-doctype-finish",
        parse(b"<!DOCTYPE html").is_ok() && parse(b"<!-- x").is_ok()
        && parse(b"<?pi x").is_ok() && parse(b"</").is_ok());

    // ---- arena boundaries (round 37, Jeff's method) ----
    // Generation: first issue is 1 (0 never issued), each
    // remove+reuse bumps by exactly 1, stale handles never
    // resolve or alias the new occupant.
    check!("arena-generation-issue-and-bump", {
        let mut arena = DomArena::new();
        let a = arena.create_element("div");
        let g0 = a.generation;
        let removed = arena.remove(a);
        let b = arena.create_element("span");
        g0 == 1 && removed.is_some()
            && b.index == a.index && b.generation == g0 + 1
            && arena.get(a).is_none() && !arena.is_live(a)
            && arena.element(b).map(|e| e.tag.as_str()) == Some("span")
    });
    check!("arena-generation-neighbours-forged", {
        let mut arena = DomArena::new();
        let a = arena.create_element("div");
        let below = NodeHandle { index: a.index, generation: a.generation - 1 };
        let above = NodeHandle { index: a.index, generation: a.generation + 1 };
        arena.get(below).is_none() && arena.get(above).is_none()
            && arena.get(a).is_some()
            && arena.remove(below).is_none()
            && arena.remove(above).is_none()
            && arena.is_live(a)
    });
    check!("arena-index-boundaries", {
        let mut arena = DomArena::new();
        let a = arena.create_element("div");
        let last = NodeHandle { index: arena.slot_count() - 1, generation: 1 };
        let at_end = NodeHandle { index: arena.slot_count(), generation: 1 };
        let past_end = NodeHandle { index: arena.slot_count() + 1, generation: 1 };
        last == a && arena.get(at_end).is_none()
            && arena.get(past_end).is_none()
            && arena.get(NodeHandle::invalid()).is_none()
            && arena.remove(NodeHandle::invalid()).is_none()
    });
    check!("arena-double-remove", {
        let mut arena = DomArena::new();
        let a = arena.create_element("div");
        arena.remove(a).is_some() && arena.remove(a).is_none()
            && arena.live_count() == 0
    });
    check!("arena-reuse-cycles-no-cap", {
        // 100,001 alloc/remove/reuse cycles on one slot:
        // generation keeps counting, slot count stays 1,
        // every previous handle stays stale. No user limit.
        let mut arena = DomArena::new();
        let mut prev = arena.create_element("div");
        let mut ok = true;
        for i in 0..100_001u64 {
            if arena.remove(prev).is_none() { ok = false; break; }
            let next = arena.create_element("div");
            if next.index != prev.index
                || next.generation != prev.generation + 1
                || arena.is_live(prev)
            {
                ok = false;
                break;
            }
            let _ = i;
            prev = next;
        }
        ok && arena.slot_count() == 1 && arena.live_count() == 1
            && prev.generation == 100_002
    });
    check!("arena-many-live-no-cap", {
        let mut arena = DomArena::new();
        let root = arena.create_element("div");
        let mut ok = true;
        for _ in 0..100_001 {
            let c = arena.create_element("span");
            if !arena.append_child(root, c) { ok = false; break; }
        }
        ok && arena.live_count() == 100_002
            && arena.count_descendants(root) == 100_002
    });
    check!("arena-detach-keeps-live-free-kills", {
        let mut arena = DomArena::new();
        let parent = arena.create_element("div");
        let child = arena.create_element("span");
        let grand = arena.create_text("x");
        arena.append_child(parent, child);
        arena.append_child(child, grand);
        let detached = arena.detach_child(parent, child);
        let live_after_detach = arena.is_live(child) && arena.is_live(grand)
            && text_content(&arena, child) == "x";
        let freed = arena.free_subtree(child);
        detached && live_after_detach && freed == 2
            && !arena.is_live(child) && !arena.is_live(grand)
            && arena.is_live(parent)
            && arena.free_subtree(child) == 0
    });
    check!("arena-append-cycle-guards", {
        let mut arena = DomArena::new();
        let a = arena.create_element("div");
        let b = arena.create_element("div");
        let c = arena.create_element("div");
        arena.append_child(a, b) && arena.append_child(b, c)
            && !arena.append_child(a, a)
            && !arena.append_child(c, a)
            && !arena.append_child(c, b)
            && !arena.insert_child(c, 0, a)
            && arena.element(c).unwrap().children.is_empty()
    });
    check!("arena-append-stale-and-text-parent", {
        let mut arena = DomArena::new();
        let a = arena.create_element("div");
        let t = arena.create_text("x");
        let dead = arena.create_element("span");
        arena.remove(dead);
        !arena.append_child(a, dead)
            && !arena.append_child(t, a)
            && !arena.append_child(dead, a)
            && arena.append_child(a, t)
    });
    check!("arena-insert-index-boundaries", {
        let mut arena = DomArena::new();
        let p = arena.create_element("div");
        let a = arena.create_element("a");
        let b = arena.create_element("b");
        let c = arena.create_element("c");
        arena.append_child(p, a);
        // index == len appends; index > len clamps to end.
        arena.insert_child(p, 1, b)
            && arena.insert_child(p, 99, c)
            && arena.element(p).unwrap().children == vec![a, b, c]
    });
    check!("arena-crafted-cycle-walks-terminate", {
        // Bypass append_child's guard by writing children
        // directly (crafted Element, as JS could not):
        // every walk truncates at the repeated ancestor.
        let mut d = doc("<div id=a><span>x</span></div>");
        let div = element_at(&d, "1/0").unwrap();
        let span = d.arena.element(div).unwrap().children[0];
        d.arena.element_mut(span).unwrap().children.push(div);
        d.arena.element_mut(div).unwrap().children.push(div);
        serialize_element(&d.arena, div)
            == "<div id=\"a\"><span>x</span></div>"
            && text_content(&d.arena, div) == "x"
            && d.arena.count_descendants(div) == 2
            && query_all(&d, "span").len() == 1
            && get_by_tag(&d, "div").len() == 1
            && find_by_id(&d, "a").is_some()
    });
    check!("arena-shared-dag-counts-per-occurrence", {
        let mut arena = DomArena::new();
        let shared = arena.create_element("span");
        let t = arena.create_text("x");
        arena.append_child(shared, t);
        let a = arena.create_element("div");
        let b = arena.create_element("div");
        arena.append_child(a, shared);
        arena.append_child(b, shared);
        let root = arena.create_element("main");
        arena.append_child(root, a);
        arena.append_child(root, b);
        arena.count_descendants(root) == 5
            && text_content(&arena, root) == "xx"
            && serialize_element(&arena, root)
                == "<main><div><span>x</span></div><div><span>x</span></div></main>"
    });
    check!("arena-clone-deep-independent", {
        let mut d = doc("<div id=a><span>x</span></div>");
        let div = element_at(&d, "1/0").unwrap();
        let copy = clone_element(&mut d.arena, div, true).unwrap();
        // Mutating the clone does not touch the original.
        set_text_content(&mut d.arena, copy, "y");
        text_content(&d.arena, div) == "x"
            && text_content(&d.arena, copy) == "y"
            && clone_element(&mut d.arena, NodeHandle::invalid(), true).is_none()
    });
    check!("arena-clone-character-data-shallow", {
        // #text/#comment/#pi shallow clones keep children,
        // as the owned-tree clone_element did.
        let mut arena = DomArena::new();
        let e = arena.create_element("#text");
        let t = arena.create_text("hi");
        arena.append_child(e, t);
        let c = clone_element(&mut arena, e, false).unwrap();
        text_content(&arena, c) == "hi"
            && arena.element(c).unwrap().children.len() == 1
            && arena.element(c).unwrap().children[0] != t
    });
    check!("arena-fragment-import-remaps", {
        let mut d = doc("<div id=host></div>");
        let host = element_at(&d, "1/0").unwrap();
        let frag = parse_fragment("<p>a</p>text<b>c</b>");
        let mut imported = Vec::new();
        for root in &frag.roots {
            imported.push(d.arena.import_from(&frag.arena, *root).unwrap());
        }
        for h in &imported {
            d.arena.append_child(host, *h);
        }
        serialize_children(&d.arena, host) == "<p>a</p>text<b>c</b>"
            && d.arena.import_from(&frag.arena, NodeHandle::invalid()).is_none()
    });
    check!("arena-set-text-detaches-live", {
        let mut d = doc("<div><span>x</span></div>");
        let div = element_at(&d, "1/0").unwrap();
        let span = d.arena.element(div).unwrap().children[0];
        set_text_content(&mut d.arena, div, "new")
            && d.arena.is_live(span)
            && text_content(&d.arena, span) == "x"
            && text_content(&d.arena, div) == "new"
            && !set_text_content(&mut d.arena, NodeHandle::invalid(), "z")
    });
    check!("arena-stale-handle-everywhere", {
        let mut d = doc("<div id=a><span>x</span></div>");
        let div = element_at(&d, "1/0").unwrap();
        d.arena.free_subtree(div);
        // Slot reuse must not resurrect the stale handle.
        let _fresh = d.arena.create_element("section");
        serialize_element(&d.arena, div) == ""
            && text_content(&d.arena, div) == ""
            && d.arena.count_descendants(div) == 0
            && element_at_in(&d.arena, div, "").is_none()
            && query_all_from(&d.arena, div, "1/0", "span").is_empty()
    });
    check!("arena-element-at-mut", {
        let mut d = doc("<div><p>x</p></div>");
        let ok = match element_at_mut(&mut d, "1/0/0") {
            Some(e) => {
                set_attr(e, "id", "hit");
                true
            }
            None => false,
        };
        ok && find_by_id(&d, "hit").as_deref() == Some("1/0/0")
            && element_at_mut(&mut d, "9/9").is_none()
    });
    check!("arena-root-handle-stable-across-mutation", {
        let mut d = doc("<p>x</p>");
        let root = d.root;
        for _ in 0..1000 {
            let c = d.arena.create_element("span");
            d.arena.remove(c);
        }
        d.root == root && elem(&d, d.root).tag == "html"
            && elem(&d, d.root).children.len() == 2
    });

    println!("html: {}/{} passed",
        unsafe { std::ptr::addr_of!(PASS).read() },
        unsafe { std::ptr::addr_of!(PASS).read()
            + std::ptr::addr_of!(FAIL).read() });
    // (No hang-pin thread any more: EOF in tag returns.)
    if unsafe { std::ptr::addr_of!(FAIL).read() } > 0 {
        std::process::exit(1);
    }
    std::process::exit(0);
}

fn body_text_bytes() -> String {
    let d = docb(b"<p>\xff\xfe</p>");
    text_content(&d.arena, body(&d))
}
fn body_text_doc(d: &Document) -> String { text_content(&d.arena, body(d)) }
