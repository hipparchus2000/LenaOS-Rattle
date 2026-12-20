// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected DOMs/serializations below are hand-computed from
// the source's stated rules (tokenizer -> DomBuilder ->
// normalize_head_body to html>head+body; serialize_element
// always quotes attrs, escapes &<> and " in attrs only).
// They encode as-is behaviour, findings included: parse
// never errors, unterminated start tag hangs (one case
// executed on a timed thread; "<", "<div a", "<div a=",
// "<div a=\"x" share the same loop and are NOT executed),
// selector unterminated-quote panic, stray '<' swallowing
// text, foreignObject namespace never switching, space
// before '=' in attributes, entity limits, raw-text
// prefix end, script/style capture misses. NOT run
// against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//     src/lib.rt > tests/lib.rs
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
fn head(d: &Document) -> &Element {
    match &d.root.children[0] { Node::Element(e) => e, _ => panic!("head") }
}
fn body(d: &Document) -> &Element {
    match &d.root.children[1] { Node::Element(e) => e, _ => panic!("body") }
}
fn body_html(s: &str) -> String { serialize_children(body(&doc(s))) }
fn head_html(s: &str) -> String { serialize_children(head(&doc(s))) }
fn body_text(s: &str) -> String { text_content(body(&doc(s))) }

fn main() {
    // ---- skeleton / normalize ----
    let d = doc("");
    check!("empty-skeleton", d.root.tag == "html" && d.root.children.len() == 2
        && head(&d).tag == "head" && body(&d).tag == "body"
        && head(&d).children.is_empty() && body(&d).children.is_empty()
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
        && body(&doc("<body class=a>one</body><body id=b class=z>two</body>"))
            .get_attr("class") == Some("a")
        && body(&doc("<body class=a>one</body><body id=b>two</body>"))
            .get_attr("id") == Some("b"));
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
    check!("text-nul-kept", body_text("<p>a\0b</p>") == "a\0b");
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
    check!("attr-duplicate-first-wins",
        doc("<p id=a id=b>x").root.children.len() == 2
        && body_html("<p id=a id=b>x") == "<p id=\"a\" id=\"b\">x</p>"
        && find_by_id(&doc("<p id=a id=b>x"), "a").is_some()
        && find_by_id(&doc("<p id=a id=b>x"), "b").is_none());
    check!("attr-space-before-eq-broken",
        body_html("<p class = \"x\">y") == "<p class=\"\" =\"x\">y</p>");
    check!("attr-space-after-eq-ok", body_html("<p class= \"x\">y")
        == "<p class=\"x\">y</p>");
    check!("attr-nameless-eq", body_html("<p =x>y") == "<p =\"x\">y</p>");
    check!("attr-dot-splits", body_html("<p data.x=1>y")
        == "<p data=\"\" x=\"1\">y</p>");
    check!("attr-at-sign", body_html("<p @click=go>y") == "<p click=\"go\">y</p>");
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
        == "<my _el=\"\">x</my>");
    check!("namespaced-tag-colon", body_html("<svg:rect>x</svg:rect>")
        == "<svg :rect=\"\">x</svg>");
    check!("stray-lt-space-makes-tag", body_html("a < b>c") == "a <b>c</b>");
    check!("stray-lt-digit-tag", body_html("a <3> b") .contains("<3"));
    check!("end-tag-spaces", body_html("<div>x</ div >y") == "<div>x</div>y");
    check!("end-tag-attrs-ignored", body_html("<div>x</div class=q>y")
        == "<div>x</div>y");
    check!("stray-end-tag-ignored", body_html("</p>hi</div>") == "hi");
    check!("selfclosing-nonvoid-closes", body_html("<div/>after")
        == "<div></div>after");
    check!("selfclosing-space-slash", body_html("<div / >x") == "<div></div> &gt;x");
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
    check!("entity-nul-inserted", decode_entities("a&#0;b") == "a\0b");
    check!("entity-surrogate-literal", decode_entities("&#xD800;") == "&#xD800;");
    check!("entity-out-of-range-literal",
        decode_entities("&#x110000;") == "&#x110000;");
    check!("entity-huge-literal", decode_entities("&#99999999;") == "&#99999999;");
    check!("entity-zero-padded-too-long",
        decode_entities("&#00000000065;") == "&#00000000065;");
    check!("entity-in-text", body_text("<p>fish &amp; chips &pound;5</p>")
        == "fish & chips \u{a3}5");
    check!("entity-bare-amp", body_text("<p>a & b &amp c</p>") == "a & b &amp c");
    check!("entity-no-amp-fastpath", decode_entities("plain") == "plain");

    // ---- raw text / RCDATA / pre ----
    // script/style are head-content: before body content they
    // land in head, not body
    check!("script-raw-lt", text_content(head(&doc(
        "<script>if (a<b) { go(); }</script>"))) == "if (a<b) { go(); }"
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
    check!("script-end-prefix",
        body_html("<div><script>code</scriptx>after</script>tail</div>")
            == "<div><script>codeafter</script>tail</div>");
    check!("script-capture-normal",
        doc("<body><script>var x=1;</script></body>").scripts.len() == 1
        && doc("<body><script>var x=1;</script></body>").scripts[0].content
            == b"var x=1;".to_vec());
    check!("script-sole-unclosed-not-captured",
        doc("<script>code").scripts.len() == 1
        && doc("<script>code").scripts[0].content.is_empty()
        && text_content(head(&doc("<script>code"))) == "code");
    // ancestor close (via the </scriptx> raw-end trick) also
    // misses capture; a plain </div> would be raw script text
    check!("script-ancestor-close-not-captured",
        doc("<div><script>code</scriptx></div>").scripts[0].content.is_empty()
        && doc("<div><script>code</div>").scripts[0].content
            == b"code</div>".to_vec());
    check!("style-sole-unclosed-not-captured",
        doc("<style>css").stylesheets.len() == 1
        && doc("<style>css").stylesheets[0].content.is_empty());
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
    check!("script-type-case", !doc("<script type=Module>x</script>")
        .scripts[0].is_module);
    check!("link-stylesheet-exact",
        doc("<link rel=stylesheet href=a.css>").stylesheets.len() == 1
        && doc("<link rel=Stylesheet href=a.css>").stylesheets.is_empty()
        && doc("<link rel=\"alternate stylesheet\" href=a.css>")
            .stylesheets.is_empty());

    // ---- namespaces ----
    check!("svg-namespace", {
        let d = doc("<svg><circle></circle></svg>");
        let svg = match &body(&d).children[0] { Node::Element(e) => e, _ => panic!() };
        svg.namespace.as_deref() == Some("http://www.w3.org/2000/svg")
            && match &svg.children[0] { Node::Element(e) =>
                e.namespace.as_deref() == Some("http://www.w3.org/2000/svg"),
                _ => false }
    });
    check!("foreignobject-never-switches", {
        let d = doc("<svg><foreignObject><div>x</div></foreignObject></svg>");
        let svg = match &body(&d).children[0] { Node::Element(e) => e, _ => panic!() };
        let fo = match &svg.children[0] { Node::Element(e) => e, _ => panic!() };
        fo.tag == "foreignobject"
            && match &fo.children[0] { Node::Element(e) =>
                e.namespace.as_deref() == Some("http://www.w3.org/2000/svg"),
                _ => false }
    });
    check!("math-namespace", {
        let d = doc("<math><mi>x</mi></math>");
        match &body(&d).children[0] { Node::Element(e) =>
            e.namespace.as_deref()
                == Some("http://www.w3.org/1998/Math/MathML"), _ => false }
    });

    // ---- DOM helpers ----
    let d = doc("<html><body><p id=a>one</p>text<p class=\"x y\">two</p></body></html>");
    check!("element-at-root", element_at(&d, "").map(|e| e.tag.as_str()) == Some("html"));
    check!("element-at-path", element_at(&d, "1/0").map(|e| e.tag.as_str()) == Some("p"));
    check!("element-at-text-node-none", element_at(&d, "1/1").is_none());
    check!("element-at-plus-index", element_at(&d, "1/+2").is_some());
    check!("element-at-space-index-none", element_at(&d, "1/ 2").is_none());
    check!("element-at-oob", element_at(&d, "9/9").is_none()
        && element_at(&d, "a").is_none());
    check!("text-content-recursive",
        text_content(body(&doc("<div>a<span>b</span><!--c--><script>d</script></div>")))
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
        let mut e = Element::new("p");
        set_text_content(&mut e, "hi");
        let a = text_content(&e) == "hi";
        set_text_content(&mut e, "");
        a && e.children.is_empty()
    });
    check!("serialize-escapes", {
        let mut e = Element::new("p");
        set_attr(&mut e, "title", "a\"b<c>&d'e");
        set_text_content(&mut e, "x<y>&z\"w");
        serialize_element(&e)
            == "<p title=\"a&quot;b&lt;c&gt;&amp;d'e\">x&lt;y&gt;&amp;z\"w</p>"
    });
    check!("serialize-script-escaped",
        body_html("<div><script>a<b</script></div>")
            == "<div><script>a&lt;b</script></div>");
    check!("serialize-void-children", {
        let mut e = Element::new("br");
        e.children.push(Node::Text("x".into()));
        serialize_element(&e) == "<br>x"
    });
    check!("parse-fragment", {
        let nodes = parse_fragment("<p>a</p>text<b>c</b>");
        nodes.len() == 3
    });
    check!("parse-fragment-empty", parse_fragment("").is_empty());
    check!("parse-fragment-title-in-body", {
        let nodes = parse_fragment("<title>t</title><p>x</p>");
        nodes.len() == 2
    });
    check!("create-test-document", {
        let d = create_test_document();
        d.doctype.as_deref() == Some("html") && d.element_count() == 6
            && body_text_doc(&d) == "Welcome to LenaOS!This is a test page."
    });
    check!("clone-element", {
        let d = doc("<div id=a><span>x</span></div>");
        let div = element_at(&d, "1/0").unwrap().clone();
        let shallow = clone_element(&div, false);
        let deep = clone_element(&div, true);
        shallow.children.is_empty() && deep.children.len() == 1
            && shallow.get_attr("id") == Some("a")
    });
    check!("clone-carries-styles-drops-iframe", {
        let mut e = Element::new("iframe");
        e.computed_styles.push(("color".into(), "red".into()));
        e.iframe_content = Some(("body".into(), "text/html".into()));
        let c = clone_element(&e, true);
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
        query_all_from(div, "1/0", ":scope > p").len() == 2
            && query_all_from(div, "1/0", "body p").is_empty()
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
    check!("sel-unterminated-quote-panics", {
        std::panic::catch_unwind(|| { let _ = query_all(&d, "[href=\"x]"); })
            .is_err()
    });
    check!("get-by-tag-case", get_by_tag(&d, "P").len() == 3
        && find_first_tag(&d, "P").is_none()
        && find_first_tag(&d, "p").is_some());
    check!("get-by-class-id", get_by_class(&d, "sel").len() == 1
        && find_by_id(&d, "foot").is_some()
        && find_by_id(&d, "nope").is_none());

    // ---- scale / depth (bounded) ----
    check!("deep-nesting-1000", {
        let s = "<div>".repeat(1000) + "x" + &"</div>".repeat(1000);
        let d = doc(&s);
        d.element_count() == 1003 && body_text(&s) == "x"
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
        element_at(&doc(&s), "1/0").unwrap().attributes.len() == 500
    });
    check!("selector-deep-not-bounded", {
        let mut sel = String::from("p");
        for _ in 0..50 { sel = format!(":not({})", sel); }
        // even number of negations of p, applied to p elements
        query_all(&d, &sel).len() == 3
    });

    // ---- hang pin (executed once, timed thread) ----
    check!("unterminated-start-tag-hangs", {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = parse(b"<div");
            let _ = tx.send(());
        });
        rx.recv_timeout(std::time::Duration::from_millis(300)).is_err()
    });
    // EOF cases that DO finish (contrast):
    check!("eof-end-tag-finishes", body_html("<div>x</div") == "<div>x</div>");
    check!("eof-comment-doctype-finish",
        parse(b"<!DOCTYPE html").is_ok() && parse(b"<!-- x").is_ok()
        && parse(b"<?pi x").is_ok() && parse(b"</").is_ok());

    println!("html: {}/{} passed",
        unsafe { std::ptr::addr_of!(PASS).read() },
        unsafe { std::ptr::addr_of!(PASS).read()
            + std::ptr::addr_of!(FAIL).read() });
    // process::exit also kills the spinning hang-pin thread.
    if unsafe { std::ptr::addr_of!(FAIL).read() } > 0 {
        std::process::exit(1);
    }
    std::process::exit(0);
}

fn body_text_bytes() -> String { text_content(body(&docb(b"<p>\xff\xfe</p>"))) }
fn body_text_doc(d: &Document) -> String { text_content(body(d)) }
