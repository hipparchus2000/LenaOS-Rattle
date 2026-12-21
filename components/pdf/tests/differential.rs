// Differential vectors for src/lib.rt (49 checks;
// attempt 3 added cubic/huge-cancel/cmyk identity).
// UNVERIFIED as
// Rattle (image/vp8 deps unproved, so the proved build
// is likely blocked this round; prep/fix only). Round
// 35 (21 Dec 2026) bug fixes pinned below, each
// reproduced pre-fix by the audit/differential pins:
// inline-image unterminated array/ID-at-EOF panics,
// lone '[' content panic, /Length ignored + inline
// /L f32 overflow, unbounded nested-array recursion,
// ToUnicode bfrange u32 overflow + array-destination
// corruption, PNG predictor Columns/Colors/BPC
// overflow, render_page unbounded raster, q-stack
// clip-clone exhaustion, path/fill/stroke DoS on
// huge/infinite coordinates, form-XObject branching,
// aggregate decoded streams (4096 x 4 MiB), contents
// repetition, MAX_TEXT blown by one string, Contents
// array rendering only its first stream, substring
// dict/filter matching, NaN/inf numbers, count_pages
// counting /PageX, CMap invalid-hex corruption.
// Kept as-is pins: xref logged never used, duplicate
// object ids first-wins, extraction needs no BT and
// counts comment text, Td always breaks a line, TJ
// kern -250 word gap, sc/scn by arity, stroke brush
// clamps to 15px, Indexed read as RGB, 2/4/16 bpc
// unsupported, TIFF predictor ignored, degenerate
// MediaBox renders at max size, host glyph stub
// paints no ink (selftest 10/11), uninitialised host
// framebuffer errors. Jeff boundary method:
// limit-1/limit/limit+1 (array depth 16/17, q stack
// 64/65, contents refs 1024/1025, raster pixels
// 8,388,608, cmap range 4095/4096, image dim
// 4096/4097, aggregate streams 7/8 x 4 MiB), seeded-
// random mutation + token soup, type extremes
// (u32::MAX raster request, 1e30 coordinates).
// Strip recipe (siblings are image-merged + ai-math;
// ensures/requires/total/unconfined/targets/Drop out,
// sibling spellings imported into the pdf module):
//   python3 - <<'PY'
//   import re, pathlib
//   root = pathlib.Path('..')
//   def strip(path):
//       out = []
//       for l in path.read_text().splitlines():
//           if re.match(r'\s*(ensures|requires) \{', l): continue
//           if re.match(r'\s*#\[(total|unconfined)\]', l): continue
//           if l.startswith('//!') or l.startswith('#![targets'): continue
//           out.append(l.replace(', Drop)', ')')
//                        .replace('#[derive(Drop)]', ''))
//       return '\n'.join(out)
//   parts = [
//     'pub mod image_merged {\n'
//       + strip(root/'image-merged/src/lib.rt') + '\n}',
//     'pub mod image { pub use super::image_merged::image::*; }',
//     'pub mod vp8 { pub use super::image_merged::vp8::*; }',
//     'pub mod ai_math {\n' + strip(root/'ai-math/src/lib.rt') + '\n}',
//     'pub mod pdf { use super::{ai_math, image};\n'
//       + strip(pathlib.Path('src/lib.rt')) + '\n}',
//   ]
//   pathlib.Path('tests/lib.rs').write_text('\n'.join(parts) + '\n')
//   PY
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-pdf && timeout 120 /tmp/diff-pdf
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
    // count_pages: exact /Page token only (round 35:
    // /PageX and /Pages do not count).
    check!(
        "count_pages /PageX not counted",
        count_pages(b"/Type /PageX /Type /Pages /Type/Page /Type /Page") == 2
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
    // /Length honoured (round 35): "endstream" inside a
    // string no longer truncates the stream.
    check!(
        "Length honoured over endstream in text",
        text_of(b"BT (aendstreamb) Tj ET") == "aendstreamb\n"
    );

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
    // Exact filter matching (round 35): unsupported
    // filters drop the stream; /FilterX is not a filter
    // key and "(FlateDecode)" in a string is not a
    // filter, so those streams decode raw.
    let filtered = |f: &str| {
        let mut p = Vec::new();
        p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page >> endobj\n");
        p.extend(format!("2 0 obj << {} >> stream\nBT (Hi) Tj ET\nendstream endobj\n", f).as_bytes());
        parse(&p).map(|d| d.text)
    };
    check!(
        "exact filter matching, lookalikes raw",
        filtered("/Filter /ASCIIHexDecode") == Ok(String::new())
            && filtered("/Filter /FlateDecodeX") == Ok(String::new())
            && filtered("/Filter [/FlateDecode /ASCIIHexDecode]")
                == Ok(String::new())
            && filtered("/FilterX /FlateDecode") == Ok("Hi\n".to_string())
            && filtered("/Info (FlateDecode)") == Ok("Hi\n".to_string())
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
    // Contents array: every stream renders (round 35).
    let mut p = Vec::new();
    p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page /MediaBox [0 0 100 100] /Contents [2 0 R 3 0 R] >> endobj\n2 0 obj << >> stream\n1 0 0 rg 0 0 50 100 re f\nendstream endobj\n3 0 obj << >> stream\n0 0 1 rg 50 0 50 100 re f\nendstream endobj\n");
    let r = render_page(&p, 0, 100, 100).unwrap();
    check!(
        "contents array renders all streams",
        px(&r, 25, 50) == 0xFFFF0000
            && px(&r, 75, 50) == 0xFF0000FF
            && r.stats.paths_filled == 2
    );
    // Duplicate object id: first wins.
    let mut p = page(b"1 0 0 rg 0 0 100 100 re f", b"");
    p.extend(b"2 0 obj << >> stream\n0 1 0 rg 0 0 100 100 re f\nendstream endobj\n");
    check!(
        "duplicate object first-wins",
        px(&render_page(&p, 0, 100, 100).unwrap(), 50, 50) == 0xFFFF0000
    );
    // MediaBox: degenerate box still renders at max
    // size; NaN/inf/extreme boxes reject the array and
    // fall back to the default 612x792 (round 35);
    // 0x0 request is 1x1, missing page/content error.
    let mb = |box_: &str| {
        let mut p = Vec::new();
        p.extend(format!("%PDF-1.4\n1 0 obj << /Type /Page /MediaBox {} /Contents 2 0 R >> endobj\n2 0 obj << >> stream\n1 0 0 rg 0 0 100 100 re f\nendstream endobj\n", box_).as_bytes());
        render_page(&p, 0, 100, 100).map(|r| (r.width, r.height))
    };
    check!(
        "mediabox degenerate/NaN/inf, 0x0, errors",
        mb("[0 0 0 0]") == Ok((100, 100))
            && mb("[0 0 NaN 100]") == Ok((77, 99))
            && mb("[0 0 inf 100]") == Ok((77, 99))
            && mb("[0 0 1000000 1000000]") == Ok((100, 100))
            && mb("[0 0 1000001 100]") == Ok((77, 99))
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
    // Raw image data ending in CR/LF decodes (round 35:
    // /Length honoured, only one separator EOL stripped).
    let nl = img("/Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceRGB", &[255, 0, 10]);
    check!(
        "trailing newline byte kept in image",
        nl.stats.images == 1 && px(&nl, 50, 50) == 0xFFFF000A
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
        "cmap array dest per-entry, range cap boundary",
        parse_cmap(b"beginbfrange\n<0001> <0003> [<0041> <005A> <0043>]\nendbfrange\n")
            == [(1, "A".to_string()), (2, "Z".to_string()), (3, "C".to_string())]
            && parse_cmap(b"beginbfrange\n<0000> <1000> <0041>\nendbfrange\n").is_empty()
            && parse_cmap(b"beginbfrange\n<0000> <0FFF> <0041>\nendbfrange\n").len() == 4096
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

    // Round 35: unterminated inline-image array no
    // longer panics.
    let bad = page(b"BI /W [1 ID abc EI", b"");
    check!(
        "inline-image unterminated array no panic",
        catch_unwind(AssertUnwindSafe(|| render_page(&bad, 0, 10, 10)))
            .map(|r| r.is_ok())
            .unwrap_or(false)
    );

    // ---- Round 35 regressions ----
    // EOF/lone-token content never panics.
    let eof_cases: Vec<&[u8]> = vec![
        b"[", b"[1 2", b"BI", b"BI /W", b"BI /W [1", b"BI /W 1 ID",
        b"BI /W 1 ID ", b"<<", b"<", b"(", b"BT (abc Tj", b"1 0 0 rg [",
    ];
    check!(
        "EOF/lone-token content no panic",
        eof_cases.iter().all(|c| {
            catch_unwind(AssertUnwindSafe(|| {
                render_page(&page(c, b""), 0, 10, 10)
            }))
            .is_ok()
        })
    );
    // Nested arrays: depth cap 16, 50,000 deep safe.
    let nested = |n: usize| {
        let mut c = vec![b'['; n];
        c.extend(vec![b']'; n]);
        c.extend(b" TJ");
        render_page(&page(&c, b""), 0, 10, 10)
            .map(|r| r.stats.text_runs)
    };
    check!(
        "nested arrays depth 16/17/50000",
        nested(16) == Ok(0) && nested(17) == Ok(0) && nested(50_000) == Ok(0)
    );
    // Inline /L overflow/invalid falls back to EI search;
    // exact /L honoured.
    let inline_len = |l: &str| {
        let mut content = Vec::new();
        content.extend(format!(
            "q 100 0 0 100 0 0 cm BI /W 1 /H 1 /CS /RGB /BPC 8 /L {} ID ",
            l
        ).as_bytes());
        content.extend([255u8, 0, 0]);
        content.extend(b" EI Q");
        px(&render(&content, b""), 50, 50)
    };
    check!(
        "inline Length overflow/invalid/exact",
        inline_len("1e999") == 0xFFFF0000
            && inline_len("999999999") == 0xFFFF0000
            && inline_len("-1") == 0xFFFF0000
            && inline_len("3") == 0xFFFF0000
    );
    // q stack cap 64/65 and Q balance past the cap.
    let qdoc = |n: usize| {
        let mut c = String::from("1 0 0 rg ");
        for _ in 0..n { c.push_str("q "); }
        c.push_str("0 0 1 rg ");
        for _ in 0..n { c.push_str("Q "); }
        c.push_str("0 0 100 100 re f");
        render(c.as_bytes(), b"")
    };
    check!(
        "q stack cap 64/65 balanced",
        qdoc(64).stats.unsupported_ops == 0
            && qdoc(65).stats.unsupported_ops == 1
            && px(&qdoc(65), 50, 50) == 0xFFFF0000
    );
    // Path point cap.
    let mut c = String::from("0 0 m ");
    for _ in 0..40_000 { c.push_str("1 1 l "); }
    c.push_str("f");
    let r = render(c.as_bytes(), b"");
    check!(
        "path point cap",
        r.stats.paths_filled == 1 && r.stats.unsupported_ops >= 1
    );
    // Huge finite coordinates fill/stroke clipped, not
    // looped; inf/NaN operands rejected as unsupported.
    let huge_fill = render(b"1 0 0 rg -1e30 -1e30 2e30 2e30 re f", b"");
    let huge_stroke = render(b"0 0 1 RG 5 w -1e30 50 m 1e30 50 l S", b"");
    let inf_fill = render(b"inf 0 0 rg 0 0 100 100 re f", b"");
    check!(
        "huge coords clipped, inf rejected",
        px(&huge_fill, 50, 50) == 0xFFFF0000
            && px(&huge_stroke, 50, 50) == 0xFF0000FF
            && px(&inf_fill, 50, 50) == 0xFF000000
            && inf_fill.stats.unsupported_ops >= 1
    );
    // Raster cap: u32::MAX request, pixel-cap boundary.
    let big = render_page(&page(b"0 0 100 100 re f", b""), 0, u32::MAX, u32::MAX)
        .unwrap();
    let edge = render_page(&page(b"0 0 100 100 re f", b""), 0, 8192, 1024)
        .unwrap();
    check!(
        "raster cap u32::MAX and pixel boundary",
        big.width <= 8192
            && big.height <= 8192
            && (big.width as u64) * (big.height as u64) <= 8_388_608
            && big.width > 2000
            && (edge.width, edge.height) == (1024, 1024)
    );
    // Predictor geometry overflow/invalid rejected.
    let pred_bad = |parms: &str| {
        img(
            &format!(
                "/Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceRGB /DecodeParms << {} >>",
                parms
            ),
            &[0, 255, 0, 0],
        )
        .stats
        .images
    };
    check!(
        "predictor geometry invalid rejected",
        pred_bad("/Predictor 12 /Columns 1e30") == 0
            && pred_bad("/Predictor 12 /Columns 1048577") == 0
            && pred_bad("/Predictor 12 /Colors 5") == 0
            && pred_bad("/Predictor 12 /BitsPerComponent 3") == 0
            && pred_bad("/Predictor 16") == 0
            && pred_bad("/Predictor 12 /Columns 1") == 1
    );
    // CMap corruption: invalid hex, odd/lone-surrogate
    // destinations skipped; last-unit overflow stops.
    check!(
        "cmap invalid entries skipped, overflow stops",
        parse_cmap(b"beginbfchar\n<ZZZZ> <0041>\n<0001> <041>\n<0002> <D83D>\n<0003> <0042>\nendbfchar\n")
            == [(3, "B".to_string())]
            && parse_cmap(b"beginbfrange\n<0000> <0002> <FFFE>\nendbfrange\n")
                == [(0, "\u{FFFE}".to_string()), (1, "\u{FFFF}".to_string())]
            && parse_cmap(b"beginbfrange\n<0000> <0002> <FFFFFFFE>\nendbfrange\n")
                == [(0, "\u{FFFF}\u{FFFE}".to_string()),
                    (1, "\u{FFFF}\u{FFFF}".to_string())]
            && parse_cmap(b"beginbfrange\n<0001> <0002> [<0041> <0042> <0043>]\nendbfrange\n")
                == [(1, "A".to_string()), (2, "B".to_string())]
    );
    // MAX_TEXT: one huge string capped exactly.
    let mut c = vec![b'('];
    c.extend(vec![b'A'; 300_000]);
    c.extend(b") Tj");
    check!(
        "MAX_TEXT single string capped",
        parse(&page(&c, b"")).map(|d| d.text.len()) == Ok(256 * 1024)
    );
    // Contents repetition: refs capped at 1024.
    let contents_doc = |refs: usize| {
        let mut p = Vec::new();
        p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page /MediaBox [0 0 100 100] /Contents [");
        for _ in 0..refs { p.extend(b"2 0 R "); }
        p.extend(b"] >> endobj\n2 0 obj << >> stream\n1 0 0 rg 0 0 100 100 re f\nendstream endobj\n%%EOF\n");
        render_page(&p, 0, 100, 100).unwrap()
    };
    check!(
        "contents refs cap 1024/1025",
        contents_doc(1024).stats.paths_filled == 1024
            && contents_doc(1025).stats.paths_filled == 1024
            && contents_doc(100_000).stats.paths_filled == 1024
    );
    // Form XObject branching bounded by budgets.
    let mut form = Vec::new();
    form.extend(b"5 0 obj << /Type /XObject /Subtype /Form /Matrix [1 0 0 1 0 0] >> stream\n1 0 0 rg 0 0 50 50 re f ");
    for _ in 0..100 { form.extend(b"/Fm1 Do "); }
    form.extend(b"\nendstream endobj\n");
    let f = render(b"/Fm1 Do", &form);
    check!(
        "form branching budget bounded",
        f.stats.paths_filled > 100
            && f.stats.paths_filled <= 2000
            && f.stats.unsupported_ops >= 1
    );
    // Aggregate decoded streams: 7 x 4 MiB junk leaves
    // room for the content stream, 8 x 4 MiB exhausts
    // the 32 MiB budget and the content is dropped.
    let junk_hex = "78daedc101010000008220ffaf6e484001000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000007c1b03c00001";
    let junk: Vec<u8> = (0..junk_hex.len() / 2)
        .map(|i| u8::from_str_radix(&junk_hex[i * 2..i * 2 + 2], 16).unwrap())
        .collect();
    let aggregate_doc = |junk_count: usize| {
        let mut p = Vec::new();
        p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page /MediaBox [0 0 100 100] /Contents 2 0 R >> endobj\n");
        for n in 0..junk_count {
            p.extend(format!(
                "{} 0 obj << /Filter /FlateDecode /Length {} >> stream\n",
                10 + n,
                junk.len()
            ).as_bytes());
            p.extend(&junk);
            p.extend(b"\nendstream endobj\n");
        }
        p.extend(b"2 0 obj << >> stream\n1 0 0 rg 0 0 100 100 re f\nendstream endobj\n%%EOF\n");
        render_page(&p, 0, 100, 100)
    };
    check!(
        "aggregate decoded stream budget 7/8 x 4MiB",
        aggregate_doc(7).is_ok() && aggregate_doc(8).is_err()
    );
    // Image dimension boundaries.
    check!(
        "image dims 4096/4097, fractional, inf",
        img("/Width 4097 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceGray", &[0])
            .stats.images == 0
            && img("/Width 1.5 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceGray", &[0])
                .stats.images == 0
            && img("/Width inf /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceGray", &[0])
                .stats.images == 0
            && img("/Width 1024 /Height 1024 /BitsPerComponent 8 /ColorSpace /DeviceGray", &[0])
                .stats.images == 0
    );
    // Wrong/indirect Length: past-EOF falls back to
    // endstream search; short Length truncates by spec.
    let length_doc = |len: &str| {
        let mut p = Vec::new();
        p.extend(b"%PDF-1.4\n1 0 obj << /Type /Page /Contents 2 0 R >> endobj\n");
        p.extend(format!("2 0 obj << /Length {} >> stream\nBT (Hi) Tj ET\nendstream endobj\n", len).as_bytes());
        parse(&p).map(|d| d.text)
    };
    check!(
        "Length past-EOF fallback, short truncates",
        length_doc("999999") == Ok("Hi\n".to_string())
            && length_doc("5") == Ok(String::new())
    );
    // Repeated full-page fills exhaust the work budget
    // (counted unsupported) instead of painting forever.
    let mut c = String::new();
    for _ in 0..10_000 { c.push_str("1 0 0 rg 0 0 100 100 re f "); }
    let r = render(c.as_bytes(), b"");
    check!(
        "painting work budget",
        px(&r, 50, 50) == 0xFFFF0000 && r.stats.unsupported_ops > 0
    );
    // Attempt 3 tactic shaping identity: cubic c/v/y
    // through cubic_point, huge-coordinate cancellation
    // in fadd (-1e30 + 2e30), cmyk through fsub/fmul.
    let cubic = render(
        b"1 0 0 rg 10 10 m 10 90 90 90 90 10 c h f \
          0 0 1 RG 3 w 10 50 m 50 90 90 50 v S \
          0 1 0 RG 10 20 m 50 60 90 20 y S",
        b"",
    );
    let huge_cancel = render(b"1 0 0 rg -1e30 -1e30 2e30 2e30 re f", b"");
    let cmyk = render(b"0 1 1 0 k 0 0 100 100 re f", b"");
    check!(
        "attempt3 cubic/huge-cancel/cmyk identity",
        px(&cubic, 50, 80) == 0xFFFF0000
            && cubic.stats.paths_filled >= 1
            && cubic.stats.paths_stroked == 2
            && px(&huge_cancel, 50, 50) == 0xFFFF0000
            && px(&cmyk, 50, 50) == 0xFFFF0000
    );

    // Seeded-random mutation + token soup: no panics.
    let mut seed = 0x2545F491u32;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let base = page(
        b"BT /F1 24 Tf (Hi) Tj ET 1 0 0 rg 10 10 50 50 re f q 40 0 0 40 0 0 cm /Im1 Do Q BI /W 1 /H 1 ID \xff\x00\x00 EI",
        &imgobj(
            "/Width 2 /Height 2 /BitsPerComponent 8 /ColorSpace /DeviceRGB",
            &[255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255],
        ),
    );
    let mut panics = 0;
    for _ in 0..3000 {
        let mut d = base.clone();
        for _ in 0..(rnd() % 8 + 1) {
            let i = (rnd() as usize) % d.len();
            d[i] = rnd() as u8;
        }
        if catch_unwind(AssertUnwindSafe(|| render_page(&d, 0, 50, 50)))
            .is_err()
        {
            panics += 1;
        }
    }
    let pieces: Vec<&[u8]> = vec![
        b"BT", b"(Hi) Tj", b"[", b"]", b"q", b"Q", b"1e30", b"NaN",
        b"/F1 12 Tf", b"0 0 100 100 re f", b"BI /W 1 ID x EI", b"<<>>",
        b"<4869> Tj", b"/Im1 Do", b"1 0 0 1 0 0 cm", b"TJ", b"'",
        b"inf", b"-1e30 50 m 1e30 50 l S", b"/Fm1 Do",
    ];
    for _ in 0..1000 {
        let mut c = Vec::new();
        for _ in 0..40 {
            c.extend(pieces[(rnd() as usize) % pieces.len()]);
            c.push(b' ');
        }
        if catch_unwind(AssertUnwindSafe(|| {
            render_page(&page(&c, b""), 0, 50, 50)
        }))
        .is_err()
        {
            panics += 1;
        }
    }
    check!("seeded random mutation/token soup no panics", panics == 0);

    // Truncation/single-byte-flip sweep over render
    // (parse prints per run, so render only): zero
    // panics since round 35.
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
    check!("sweep zero panics (round 35)", panics == 0);

    unsafe {
        println!("{}/{} passed", PASS, PASS + FAIL);
        if FAIL > 0 {
            std::process::exit(1);
        }
    }
}
