// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-built PDFs (builders below:
// object-scan documents, content streams, image/form
// XObjects, inline images, a stored-block zlib stream)
// with geometry/colours worked by hand, plus as-is
// behaviour. The strip recipe builds the image/vp8 and
// ai-math siblings as modules (as ttf builds image/vp8
// and pcm builds ai-math) and re-exports them at the
// crate root so `crate::image::unzlib` and
// `crate::ai_math::sqrt_f32` resolve unchanged.
// Findings pinned: the xref is logged, never used;
// count_pages is a substring count (/PageX counts,
// render_page disagrees); stream Length is ignored
// (endstream search truncates binary/text containing
// it, trailing CR/LF is stripped from raw data); a
// Contents array renders only its first stream (the
// "triples" chunking drops the R tokens); duplicate
// object ids are first-wins; text extraction counts
// comment text and needs no BT, Td always breaks a
// line, TJ kern -250 is the word-gap threshold;
// unsupported/lookalike filters silently drop streams;
// sc/scn colour is chosen by operand arity with cs
// ignored, NaN colour paints black, stroke brush
// clamps to 15px; Indexed colour space is read as
// RGB, 2/4/16 bpc images are unsupported, TIFF
// predictor 2 is ignored; bfrange array destinations
// are read as a contiguous range and ranges of 4096+
// are dropped whole; an unterminated array value in
// an inline-image dict panics (the module doc says
// never panics), and deeply nested content arrays
// recurse without a depth cap (pinned at 1,000 deep
// here; 50,000 aborts the stripped-Rust process with
// a stack overflow, so it is not run in-process); and
// (boundary, not source) the empty host glyph stub
// means text runs count/advance but paint no ink, so
// the in-source selftest is 10/11, and the
// uninitialised host framebuffer makes
// render_text_page draw 0 and
// render_page_to_framebuffer error. NOT run against
// Rattle.
//   { echo 'pub mod vp8 {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       ../vp8/src/lib.rt; echo '}'; \
//     echo 'pub mod image {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       ../image/src/lib.rt; echo '}'; \
//     echo 'pub mod ai_math {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       ../ai-math/src/lib.rt; echo '}'; \
//     echo 'pub mod pdf {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[total\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-pdf \
//     && timeout 60 /tmp/diff-pdf
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
pub use lib::{ai_math, image, pdf, vp8};
use lib::pdf::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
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

// Hand-built PDF builders. Page is 100x100, /F1 is
// Helvetica-BoldOblique, /Im1 and /Fm1 are objects 4/5.
fn page(content: &[u8], extra: &[u8]) -> Vec<u8> {
    let mut p = Vec::new();
    p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page /MediaBox [0 0 100 100] /Contents 2 0 R /Resources << /Font << /F1 3 0 R >> /XObject << /Im1 4 0 R /Fm1 5 0 R >> >> >> endobj\n");
    p.extend(format!("2 0 obj << /Length {} >> stream\n", content.len()).as_bytes());
    p.extend(content);
    p.extend(b"\nendstream endobj\n3 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica-BoldOblique /Encoding /WinAnsiEncoding >> endobj\n");
    p.extend(extra);
    p.extend(b"%%EOF\n");
    p
}
fn imgobj(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend(format!(
        "4 0 obj << /Type /XObject /Subtype /Image {} /Length {} >> stream\n",
        dict,
        data.len()
    )
    .as_bytes());
    v.extend(data);
    v.extend(b"\nendstream endobj\n");
    v
}
fn px(r: &PdfRaster, x: u32, y: u32) -> u32 {
    r.pixels[(y * r.width + x) as usize]
}
fn render(content: &[u8], extra: &[u8]) -> PdfRaster {
    render_page(&page(content, extra), 0, 100, 100).unwrap()
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));

    // In-source selftest whole: 10/11 under the D3 host
    // glyph stub (only "pdf text rendered" fails).
    check!("selftest 10/11 (host glyph stub)", selftest() == (10, 1));

    // parse: version/pages/objects/text/lines.
    let doc = parse(&page(b"BT /F1 24 Tf 72 720 Td (Hello LenaOS) Tj 0 -30 Td [(PDF) -300 (viewer)] TJ ET", b"")).unwrap();
    check!(
        "parse basic",
        doc.version == "1.4"
            && doc.page_count == 1
            && doc.object_count == 3
            && doc.text == "Hello LenaOS\nPDF viewer\n"
            && doc.lines == ["Hello LenaOS", "PDF viewer"]
    );
    // Header quirks: version is bytes 5..8 whatever they
    // are; no objects is an error; leading junk rejected.
    check!(
        "header quirks",
        parse(b"%PDF-x\n1 obj <<>> endobj").map(|d| (d.version, d.object_count))
            == Ok(("x\n1".to_string(), 1))
            && parse(b"%PDF-").is_err()
            && parse(b" %PDF-1.4\n1 0 obj <<>> endobj").is_err()
            && parse(b"not a pdf at all").is_err()
    );
    // xref is never used: bogus startxref still parses.
    let mut p = page(b"BT (Hi) Tj ET", b"");
    p.extend(b"startxref\n999999\n%%EOF\n");
    check!("bogus xref ignored", parse(&p).map(|d| d.text) == Ok("Hi\n".to_string()));
    // count_pages substring count vs render_page pages.
    check!(
        "count_pages /PageX disagrees with render",
        count_pages(b"/Type /PageX /Type /Pages /Type/Page /Type /Page") == 3
            && render_page(
                String::from_utf8_lossy(&page(b"0 0 100 100 re f", b""))
                    .replace("/Type /Page", "/Type /PageX")
                    .as_bytes(),
                0, 100, 100,
            )
            .is_err()
    );
    // Object cap.
    let mut p = Vec::new();
    p.extend(b"%PDF-1.4\n");
    for i in 1..5000 {
        p.extend(format!("{} 0 obj <<>> endobj\n", i).as_bytes());
    }
    check!("object cap 4096", parse(&p).map(|d| d.object_count) == Ok(4096));

    // Text extraction variants.
    let text_of = |c: &[u8]| parse(&page(c, b"")).unwrap().text;
    check!(
        "extract hex/TJ-kern/Td/quote",
        text_of(b"BT <48656C6C6F> Tj ET") == "Hello\n"
            && text_of(b"BT [(A) -249 (B) -250 (C)] TJ ET") == "AB C\n"
            && text_of(b"BT (A) Tj 10 0 Td (B) Tj ET") == "A\nB\n"
            && text_of(b"BT (A) Tj (B) ' ET") == "A\nB\n"
    );
    check!(
        "extract needs no BT, counts comments, escapes",
        text_of(b"(A) Tj") == "A\n"
            && text_of(b"% (Fake) Tj\nBT (Real) Tj ET") == "FakeReal\n"
            && text_of(b"BT (A\\101\\nB) Tj ET") == "AA\nB\n"
    );
    // Length ignored: "endstream" inside a string ends
    // the stream, so the Tj is never seen.
    check!("endstream in text truncates", text_of(b"BT (aendstreamb) Tj ET") == "");

    // FlateDecode via the real image sibling: zlib stored
    // block, and raw-deflate fallback.
    let content = b"BT (Flated) Tj ET";
    let mut z = vec![0x78, 0x01, 0x01];
    z.extend((content.len() as u16).to_le_bytes());
    z.extend((!(content.len() as u16)).to_le_bytes());
    z.extend(content);
    z.extend([0, 0, 0, 1]);
    let flate_doc = |data: &[u8]| {
        let mut p = Vec::new();
        p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page /Contents 2 0 R >> endobj\n");
        p.extend(format!("2 0 obj << /Filter /FlateDecode >> stream\n").as_bytes());
        p.extend(data);
        p.extend(b"\nendstream endobj\n");
        parse(&p).map(|d| d.text)
    };
    check!(
        "flate zlib + raw inflate fallback",
        flate_doc(&z) == Ok("Flated\n".to_string())
            && flate_doc(&z[2..z.len() - 4]) == Ok("Flated\n".to_string())
    );
    // Unsupported filter and lookalike /FilterX both drop
    // the stream silently (substring filter check).
    let filtered = |f: &str| {
        let mut p = Vec::new();
        p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page >> endobj\n");
        p.extend(format!("2 0 obj << {} >> stream\nBT (Hi) Tj ET\nendstream endobj\n", f).as_bytes());
        parse(&p).map(|d| d.text)
    };
    check!(
        "unsupported/lookalike filter drops stream",
        filtered("/Filter /ASCIIHexDecode") == Ok(String::new())
            && filtered("/FilterX /FlateDecode") == Ok(String::new())
    );

    // Rendering: fill, nonzero vs even-odd, clip.
    let r = render(b"1 0 0 rg 10 10 50 50 re f", b"");
    check!("fill rect", px(&r, 35, 65) == 0xFFFF0000 && r.stats.paths_filled == 1);
    let nz = render(b"1 0 0 rg 10 10 50 50 re 20 20 10 10 re f", b"");
    let eo = render(b"1 0 0 rg 10 10 50 50 re 20 20 10 10 re f*", b"");
    check!(
        "nonzero vs even-odd overlap",
        px(&nz, 25, 75) == 0xFFFF0000
            && px(&eo, 25, 75) == 0xFFFFFFFF
            && px(&eo, 15, 85) == 0xFFFF0000
    );
    let r = render(b"10 10 20 20 re W n 1 0 0 rg 0 0 100 100 re f", b"");
    check!(
        "clip W n",
        px(&r, 15, 85) == 0xFFFF0000 && px(&r, 50, 50) == 0xFFFFFFFF
    );
    // Colour: gray truncates, CMYK, sc by arity, clamp,
    // NaN paints black.
    let centre = |c: &[u8]| px(&render(c, b""), 50, 50);
    check!(
        "colour gray/cmyk/sc/clamp/NaN",
        centre(b"0.5 g 0 0 100 100 re f") == 0xFF7F7F7F
            && centre(b"0 1 1 0 k 0 0 100 100 re f") == 0xFFFF0000
            && centre(b"1 0 sc 0 0 100 100 re f") == 0xFF000000
            && centre(b"0 1 0 sc 0 0 100 100 re f") == 0xFF00FF00
            && centre(b"2 -1 0.5 rg 0 0 100 100 re f") == 0xFFFF007F
            && centre(b"NaN 0 0 rg 0 0 100 100 re f") == 0xFF000000
    );
    // Stroke brush clamps to 15px; unknown and
    // under-operanded operators count as unsupported.
    let r = render(b"0 0 1 RG 100 w 0 50 m 100 50 l S", b"");
    let u = render(b"1 0 0 rg 0 0 100 100 re f ZZZ 1 2 rg", b"");
    check!(
        "stroke clamp + unsupported count",
        px(&r, 50, 50) == 0xFF0000FF
            && px(&r, 50, 5) == 0xFFFFFFFF
            && u.stats.unsupported_ops == 2
    );
    // Contents array: only the first stream renders.
    let mut p = Vec::new();
    p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page /MediaBox [0 0 100 100] /Contents [2 0 R 3 0 R] >> endobj\n2 0 obj << >> stream\n1 0 0 rg 0 0 50 100 re f\nendstream endobj\n3 0 obj << >> stream\n0 0 1 rg 50 0 50 100 re f\nendstream endobj\n");
    let r = render_page(&p, 0, 100, 100).unwrap();
    check!(
        "contents array first stream only (finding)",
        px(&r, 25, 50) == 0xFFFF0000
            && px(&r, 75, 50) == 0xFFFFFFFF
            && r.stats.paths_filled == 1
    );
    // Duplicate object id: first wins.
    let mut p = page(b"1 0 0 rg 0 0 100 100 re f", b"");
    p.extend(b"2 0 obj << >> stream\n0 1 0 rg 0 0 100 100 re f\nendstream endobj\n");
    check!(
        "duplicate object first-wins",
        px(&render_page(&p, 0, 100, 100).unwrap(), 50, 50) == 0xFFFF0000
    );
    // MediaBox quirks: degenerate box still renders at
    // max size, NaN/inf collapse an axis, 0x0 request
    // is 1x1, missing page/content error.
    let mb = |box_: &str| {
        let mut p = Vec::new();
        p.extend(format!("%PDF-1.4\n1 0 obj << /Type /Page /MediaBox {} /Contents 2 0 R >> endobj\n2 0 obj << >> stream\n1 0 0 rg 0 0 100 100 re f\nendstream endobj\n", box_).as_bytes());
        render_page(&p, 0, 100, 100).map(|r| (r.width, r.height))
    };
    check!(
        "mediabox degenerate/NaN/inf, 0x0, errors",
        mb("[0 0 0 0]") == Ok((100, 100))
            && mb("[0 0 NaN 100]") == Ok((1, 100))
            && mb("[0 0 inf 100]") == Ok((1, 1))
            && render_page(&page(b"0 0 100 100 re f", b""), 0, 0, 0)
                .map(|r| (r.width, r.height))
                == Ok((1, 1))
            && render_page(&page(b"0 0 100 100 re f", b""), 1, 100, 100).is_err()
            && render_page(&page(b"", b""), 0, 100, 100).is_err()
    );

    // Images: gray, CMYK, Indexed-as-RGB, 16bpc
    // unsupported, mask + inverted mask, PNG predictor,
    // TIFF predictor ignored.
    let img = |dict: &str, data: &[u8]| {
        render(b"q 100 0 0 100 0 0 cm /Im1 Do Q", &imgobj(dict, data))
    };
    let gray = img("/Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceGray", &[128]);
    let cmyk = img("/Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceCMYK", &[0, 255, 255, 0]);
    let indexed = img("/Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /Indexed", &[7, 8, 9]);
    let bpc16 = img("/Width 1 /Height 1 /BitsPerComponent 16 /ColorSpace /DeviceGray", &[255, 255]);
    check!(
        "image gray/cmyk/indexed-as-rgb/bpc16",
        px(&gray, 50, 50) == 0xFF808080
            && px(&cmyk, 50, 50) == 0xFFFF0000
            && px(&indexed, 50, 50) == 0xFF070809
            && bpc16.stats.images == 0
            && bpc16.stats.unsupported_ops == 1
    );
    let mask = img("/Width 2 /Height 1 /BitsPerComponent 1 /ImageMask true", &[0b1000_0000]);
    let maskinv = img(
        "/Width 2 /Height 1 /BitsPerComponent 1 /ImageMask true /Decode [1 0]",
        &[0b1000_0000],
    );
    check!(
        "image mask + decode invert",
        px(&mask, 25, 50) == 0xFF000000
            && px(&mask, 75, 50) == 0xFFFFFFFF
            && px(&maskinv, 25, 50) == 0xFFFFFFFF
            && px(&maskinv, 75, 50) == 0xFF000000
    );
    let pred = img(
        "/Width 2 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceRGB /DecodeParms << /Predictor 12 /Columns 2 >>",
        &[1, 255, 0, 0, 0, 255, 0],
    );
    let tiff = img(
        "/Width 2 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceRGB /DecodeParms << /Predictor 2 /Columns 2 >>",
        &[255, 0, 0, 0, 255, 0],
    );
    check!(
        "PNG predictor undone, TIFF predictor ignored",
        px(&pred, 25, 50) == 0xFFFF0000
            && px(&pred, 75, 50) == 0xFFFFFF00
            && px(&tiff, 75, 50) == 0xFF00FF00
    );
    // Raw image data ending in CR/LF loses those bytes
    // to the trailing-EOL strip and fails to decode.
    let nl = img("/Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceRGB", &[255, 0, 10]);
    check!(
        "trailing newline byte stripped from image",
        nl.stats.images == 0 && nl.stats.unsupported_ops == 1
    );
    // Inline image and form XObject recursion cap.
    let r = render(b"q 100 0 0 100 0 0 cm BI /W 1 /H 1 /CS /RGB /BPC 8 ID \xff\x00\x00 EI Q", b"");
    let form = b"5 0 obj << /Type /XObject /Subtype /Form /Matrix [1 0 0 1 0 0] >> stream\n1 0 0 rg 0 0 50 50 re f /Fm1 Do\nendstream endobj\n";
    let f = render(b"/Fm1 Do", form);
    check!(
        "inline image + form recursion cap",
        px(&r, 50, 50) == 0xFFFF0000
            && r.stats.images == 1
            && px(&f, 25, 75) == 0xFFFF0000
            && f.stats.paths_filled == 4
            && f.stats.unsupported_ops == 1
    );
    // Text stats/fonts; unknown font still runs; no ink
    // under the host glyph stub (boundary).
    let r = render(b"BT /F1 24 Tf (Hi) Tj [(A) -100 (B)] TJ ET BT /Nope 12 Tf (X) Tj ET", b"");
    check!(
        "text runs/fonts, no ink (host stub)",
        r.stats.text_runs == 4
            && r.stats.fonts == ["Helvetica-BoldOblique"]
            && r.pixels.iter().all(|&p| p == 0xFFFFFFFF)
    );

    // ToUnicode CMap and WinAnsi.
    check!(
        "cmap bfchar/bfrange/surrogate",
        parse_cmap(b"beginbfchar\n<0001> <0041>\n<0002> <D83DDE00>\nendbfchar\nbeginbfrange\n<0010> <0012> <0061>\nendbfrange\n")
            == [(1, "A".to_string()), (2, "\u{1F600}".to_string()),
                (0x10, "a".to_string()), (0x11, "b".to_string()), (0x12, "c".to_string())]
    );
    check!(
        "cmap array dest contiguous, 4096 range dropped",
        parse_cmap(b"beginbfrange\n<0001> <0003> [<0041> <005A> <0043>]\nendbfrange\n")
            == [(1, "A".to_string()), (2, "B".to_string()), (3, "C".to_string())]
            && parse_cmap(b"beginbfrange\n<0000> <1000> <0041>\nendbfrange\n").is_empty()
    );
    check!(
        "winansi undefined slot is space",
        winansi_char(0x93) == '\u{201C}'
            && winansi_char(0x81) == ' '
            && winansi_char(b'A') == 'A'
    );

    // Host boundary: no framebuffer in the component.
    check!(
        "host framebuffer boundary",
        render_text_page(&["hi".to_string()], 0) == 0
            && render_page_to_framebuffer(&page(b"0 0 100 100 re f", b""))
                .err()
                == Some("pdf: framebuffer not initialized")
    );

    // Panic finding: unterminated array value in an
    // inline-image dict walks past the end.
    let bad = page(b"BI /W [1 ID abc EI", b"");
    check!(
        "inline-image unterminated array panics (finding)",
        catch_unwind(AssertUnwindSafe(|| render_page(&bad, 0, 10, 10))).is_err()
    );
    // Nested content arrays recurse; 1,000 deep is fine
    // here (50,000 aborts -- see header, not run).
    let mut c = vec![b'['; 1000];
    c.extend(vec![b']'; 1000]);
    c.extend(b" TJ");
    check!(
        "nested arrays 1000 deep",
        render_page(&page(&c, b""), 0, 10, 10).map(|r| r.stats.text_runs) == Ok(0)
    );
    // Truncation/single-byte-flip sweep over render
    // (parse prints per run, so render only): the only
    // panics are the inline-image array walk above.
    let base = page(
        b"BT /F1 24 Tf (Hi) Tj ET 1 0 0 rg 10 10 50 50 re f q 40 0 0 40 0 0 cm /Im1 Do Q BI /W 1 /H 1 ID \xff\x00\x00 EI",
        &imgobj(
            "/Width 2 /Height 2 /BitsPerComponent 8 /ColorSpace /DeviceRGB",
            &[255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255],
        ),
    );
    let mut panics = 0;
    let mut runs = 0;
    for cut in 0..base.len() {
        runs += 1;
        let d = &base[..cut];
        if catch_unwind(AssertUnwindSafe(|| render_page(d, 0, 50, 50))).is_err() {
            panics += 1;
        }
    }
    for i in 0..base.len() {
        for v in [0u8, 255, b'/', b'[', b'9'] {
            runs += 1;
            let mut d = base.clone();
            d[i] = v;
            if catch_unwind(AssertUnwindSafe(|| render_page(&d, 0, 50, 50))).is_err() {
                panics += 1;
            }
        }
    }
    println!("sweep {} runs, {} panics", runs, panics);
    check!("sweep panics only inline-image array", panics == 3);

    unsafe {
        println!("{}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 {
            std::process::exit(1);
        }
    }
}
