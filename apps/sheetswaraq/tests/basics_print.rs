//! The basics of a release, on the build machine (design gate rule 14): open, edit, save, reopen,
//! undo, export, and print through the real Windows spooler to a printer whose port is a file,
//! with the printed page count equal to the one the engine laid out.
//!
//! Run by the Windows build job with `--ignored`, after it adds the file printer and names it in
//! `WARAQ_CI_PRINTER` and its output file in `WARAQ_CI_PRINT_FILE`. Elsewhere the spooler half is
//! skipped with a note, and the rest still runs.

use serde_json::json;
use sheetswaraq_engine::Session;

fn value(s: &mut Session, cell: &str) -> serde_json::Value {
    s.execute("cell.get", json!({"cell": cell})).unwrap()["value"].clone()
}

/// The pages of a PDF: its page objects, or else the largest `/Count` of a page tree.
fn pdf_pages(bytes: &[u8]) -> usize {
    let mut pages = 0;
    let mut at = 0;
    while let Some(i) = bytes[at..].windows(5).position(|w| w == b"/Type").map(|i| i + at) {
        let rest = &bytes[i + 5..];
        let rest = &rest[rest.iter().take_while(|b| b.is_ascii_whitespace()).count()..];
        if rest.starts_with(b"/Page") && !rest[5..].first().is_some_and(|b| b.is_ascii_alphanumeric()) {
            pages += 1;
        }
        at = i + 5;
    }
    if pages > 0 {
        return pages;
    }
    let mut count = 0;
    let mut at = 0;
    while let Some(i) = bytes[at..].windows(6).position(|w| w == b"/Count").map(|i| i + at) {
        let digits: String = bytes[i + 6..].iter().skip_while(|b| b.is_ascii_whitespace()).take_while(|b| b.is_ascii_digit()).map(|&b| b as char).collect();
        count = count.max(digits.parse().unwrap_or(0));
        at = i + 6;
    }
    count
}

#[test]
#[ignore = "the release basics; run by the Windows build job"]
fn open_edit_save_reopen_undo_export_and_print() {
    // The shipped build embeds the Arabic faces (WARAQ_FONTS_DIR with WARAQ_FONTS_REQUIRED); a
    // build without them prints Arabic as boxes, so this test is meaningless there and stops.
    let mut probe = sheetswaraq_pdf::PdfDoc::new();
    probe.add_page(100.0, 100.0).text(0.0, 50.0, 10.0, sheetswaraq_pdf::Font::Helvetica, [0, 0, 0], "مرحبا");
    assert!(
        !probe.missing_arabic_font(),
        "built without the Arabic font bundle: set WARAQ_FONTS_DIR (and WARAQ_FONTS_REQUIRED=1) as the release build does"
    );
    let dir = std::env::temp_dir().join(format!("sheetswaraq-basics-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let book = dir.join("Basics.xlsx");
    let book_path = book.to_string_lossy().into_owned();

    // A workbook of more than one printed page.
    let mut s = Session::new();
    s.new_workbook();
    let rows: Vec<_> = (1..=150).map(|r| json!([format!("Row {r}"), r, format!("نص {r}")])).collect();
    s.execute("range.setValues", json!({"range": "A1:C150", "values": rows})).unwrap();
    s.execute("cell.set", json!({"cell": "D1", "input": "=SUM(B1:B150)"})).unwrap();
    // Arabic sentences with punctuation, a number and an English word: the order of their words on
    // screen and on paper is checked against an independent bidi reference
    // (ci/print-check/check-bidi.py reads these from the manifest).
    // Sheet1 is the right-to-left sheet: F1:F3 show on screen beside the numbers, A152:A154 stand
    // alone on their rows for the paper check.
    for (i, text) in BIDI_SENTENCES.iter().enumerate() {
        s.execute("cell.set", json!({"cell": format!("F{}", i + 1), "input": text})).unwrap();
        s.execute("cell.set", json!({"cell": format!("A{}", 152 + i), "input": text})).unwrap();
    }
    // Marks above and below the letters at the edges of a page: tanween on a page's first row and
    // kasra on its last, for the A4 print (pages break before rows 49, 97, 145) and the Letter
    // export (before 46, 91, 136). ci/print-check/check-marks.py fails when any of their glyphs
    // falls outside the clip it is drawn in. F1 holds «مرحباً», the first row of page 1.
    for (cell, text) in MARK_CELLS {
        s.execute("cell.set", json!({"cell": cell, "input": text})).unwrap();
    }
    assert_eq!(value(&mut s, "D1"), json!(11325.0), "the formula computes");

    // Edit, then undo.
    s.execute("cell.set", json!({"cell": "A1", "input": "Changed"})).unwrap();
    assert_eq!(value(&mut s, "A1"), json!("Changed"));
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(value(&mut s, "A1"), json!("Row 1"), "undo restores the cell");

    // Save, then reopen in a fresh session.
    s.execute("cell.set", json!({"cell": "A2", "input": "Saved"})).unwrap();
    s.execute("file.saveAs", json!({"path": book_path})).unwrap();
    assert!(std::fs::metadata(&book).unwrap().len() > 0, "the workbook was written");
    let mut again = Session::new();
    again.execute("file.open", json!({"path": book_path})).unwrap();
    assert_eq!(value(&mut again, "A2"), json!("Saved"), "the saved edit comes back");
    assert_eq!(value(&mut again, "C3"), json!("نص 3"), "Arabic text comes back");
    assert_eq!(value(&mut again, "D1"), json!(11325.0), "the formula comes back");

    // Export a PDF file, from the right-to-left sheet: its Arabic sentences in column A then start at
    // the page's right edge. Exported left to right they ran off the left edge (as in Excel), which
    // left «المجموع: 0» of «المجموع: 150» on the page, a misleading sample.
    again.execute("view.rightToLeft", json!({"on": true})).unwrap();
    let pdf_path = dir.join("Basics.pdf");
    let exported = again.execute("file.exportPdf", json!({"path": pdf_path.to_string_lossy()})).unwrap();
    let expected = exported["pages"].as_u64().unwrap() as usize;
    assert!(expected > 1, "the sample prints on several pages, not {expected}");
    let written = std::fs::read(&pdf_path).unwrap();
    assert!(written.starts_with(b"%PDF-"));
    assert_eq!(pdf_pages(&written), expected, "the exported PDF has every page");

    // Print: the PDFs the Print page hands to the spooler, one job per sheet: a right-to-left
    // Arabic sheet in portrait and a landscape sheet, each checked for its own paper.
    again.execute("pageLayout.pageSetup", json!({"orientation": "portrait", "paper": "A4"})).unwrap();
    again.execute("home.insertSheet", json!({"name": "Landscape"})).unwrap();
    again.execute("sheet.activate", json!({"sheet": "Landscape"})).unwrap();
    // Each cell names its own address («خلية B10»), so a reader can check every printed cell: an
    // address reads left to right even after Arabic, where «10-0» would show as «0-10» by the
    // Unicode bidi rules (digits after an Arabic letter are Arabic numbers; the hyphen between them
    // takes the paragraph's direction).
    let wide: Vec<_> = (1..=60).map(|r| (0..12u8).map(|c| json!(format!("خلية {}{r}", (b'A' + c) as char))).collect::<Vec<_>>()).collect();
    again.execute("range.setValues", json!({"range": "A1:L60", "values": wide})).unwrap();
    // The same sentences on this left-to-right sheet, alone on their rows: an Arabic-first sentence
    // still reads right to left (the cell's direction comes from its first letter, as in Excel), so
    // it stands at the cell's right edge and runs on into the empty cells to its left. In column A
    // it would run off the page's left edge, as it does in Excel; column G leaves it room (A:F empty).
    for (i, text) in BIDI_SENTENCES.iter().enumerate() {
        again.execute("cell.set", json!({"cell": format!("G{}", 62 + i), "input": text})).unwrap();
    }
    // Marks on landscape paper, in a larger font, in a wrapped cell and in a turned one (column N
    // still prints on page 1): ci/print-check/check-marks.py reads them as LANDSCAPE_MARKS.
    for (cell, text) in [("N1", LANDSCAPE_MARKS[0].1), ("N3", LANDSCAPE_MARKS[1].1), ("N7", LANDSCAPE_MARKS[4].1)] {
        again.execute("cell.set", json!({"cell": cell, "input": text})).unwrap();
    }
    // Wide enough that each wrapped line stays one line and the turned text stays inside its cell: the check is for
    // the marks, not for long text cut at a narrow column.
    again.execute("home.columnWidth", json!({"cols": "N:N", "width": 200})).unwrap();
    again.execute("home.fontSize", json!({"range": "N3", "size": 20})).unwrap();
    again.execute("home.rowHeight", json!({"rows": "3:3", "height": 30})).unwrap();
    again.execute("cell.set", json!({"cell": "N5", "input": format!("{}\n{}", LANDSCAPE_MARKS[2].1, LANDSCAPE_MARKS[3].1)})).unwrap();
    again.execute("home.wrapText", json!({"range": "N5", "on": true})).unwrap();
    again.execute("home.rowHeight", json!({"rows": "5:5", "height": 36})).unwrap();
    again.execute("home.orientation", json!({"range": "N7", "angle": 45})).unwrap();
    again.execute("home.rowHeight", json!({"rows": "7:7", "height": 72})).unwrap();
    again.execute("pageLayout.pageSetup", json!({"orientation": "landscape", "paper": "A4"})).unwrap();

    let printer = std::env::var("WARAQ_CI_PRINTER").ok();
    let out = std::env::var("WARAQ_CI_PRINT_FILE").ok();
    let mut manifest = vec![json!({"label": "export (the program's own PDF)", "file": pdf_path.to_string_lossy(), "pages": expected, "arabic": true})];
    for (sheet, label) in [("Sheet1", "print: right-to-left sheet, A4 portrait"), ("Landscape", "print: landscape sheet, A4 landscape")] {
        again.execute("sheet.activate", json!({"sheet": sheet})).unwrap();
        let preview = again.execute("file.printPreview", json!({})).unwrap();
        let first = &preview["pageList"][0];
        let size = [first["width"].as_f64().unwrap(), first["height"].as_f64().unwrap()];
        assert_eq!(size[0] > size[1], sheet == "Landscape", "{label}: the engine lays out the asked orientation ({size:?})");
        let printed = again.execute("file.print", json!({})).unwrap();
        let pages = printed["pages"].as_u64().unwrap() as usize;
        assert_eq!(pages as u64, preview["pages"].as_u64().unwrap(), "{label}: print and preview agree");
        let bytes = sheetswaraq_engine::io::base64_decode(printed["base64"].as_str().unwrap()).unwrap();
        assert_eq!(pdf_pages(&bytes), pages, "{label}: the print PDF has every page");
        let (Some(printer), Some(out)) = (printer.as_deref(), out.as_deref()) else {
            println!("BASICS: no CI file printer here; {label} not sent to a spooler ({pages} pages laid out)");
            continue;
        };
        let file = print_to_file(&bytes, printer, out);
        let source = dir.join(format!("source-{sheet}.pdf"));
        std::fs::write(&source, &bytes).unwrap();
        let kept = dir.join(format!("printed-{sheet}.pdf"));
        std::fs::write(&kept, &file).unwrap();
        println!("BASICS: {label}: {} pages came back from {printer}", pdf_pages(&file));
        // The job as sent (its Arabic is text), then what the printer made of it, page by page.
        manifest.push(json!({"label": format!("{label} (sent)"), "file": source.to_string_lossy(), "pages": pages, "page_size": size, "arabic": true}));
        manifest.push(json!({"label": label, "file": kept.to_string_lossy(), "pages": pages, "page_size": size, "arabic": true, "source": source.to_string_lossy()}));
    }
    // The workbook these jobs were laid out from, the right-to-left sheet active, for the shipped
    // exe to open and print with its own Print button (ci/print-check/press-print.ps1): its pages
    // are checked against the job sent above.
    if let Ok(path) = std::env::var("WARAQ_PRINT_WORKBOOK") {
        again.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
        again.execute("file.saveAs", json!({"path": path})).unwrap();
        println!("BASICS: workbook for the exe written to {path}");
    }
    // Part 2 of the shared print check (ci/print-check/check-pdf.py) reads this.
    if let Ok(path) = std::env::var("WARAQ_PRINT_MANIFEST") {
        let bidi: Vec<_> = BIDI_SENTENCES
            .iter()
            .enumerate()
            .flat_map(|(i, text)| {
                [
                    json!({"sheet": "Sheet1", "cell": format!("A{}", 152 + i), "text": text}),
                    json!({"sheet": "Landscape", "cell": format!("G{}", 62 + i), "text": text}),
                ]
            })
            .collect();
        let marks: Vec<_> = [("F1", BIDI_SENTENCES[0])]
            .into_iter()
            .chain(MARK_CELLS)
            .map(|(cell, text)| json!({"sheet": "Sheet1", "cell": cell, "text": text}))
            .chain(LANDSCAPE_MARKS.iter().map(|(cell, text)| json!({"sheet": "Landscape", "cell": cell, "text": text})))
            .collect();
        std::fs::write(&path, serde_json::to_string_pretty(&json!({"entries": manifest, "bidi": bidi, "marks": marks})).unwrap()).unwrap();
        println!("BASICS: manifest written to {path}");
    }
}

/// Arabic sentences with a colon, comma, full stop, dash, brackets, numbers and an English word,
/// for the word-order check of the print check (ci/print-check/check-bidi.py).
const BIDI_SENTENCES: [&str; 3] = [
    "عروض ورق: مرحباً بالعالم",
    "جداول ورق، الإصدار 2.5 (تجريبي) - Excel متوافق.",
    "المجموع: 150 صفاً، من (A1) إلى (C150).",
];

/// Marks on the landscape sheet: N1 on the first row, N3 at 20 points, the two lines of the wrapped N5 (each line is
/// its own text run), and N7 turned 45°. Each text is its own, so a cut glyph names its cell.
const LANDSCAPE_MARKS: [(&str, &str); 5] = [
    ("N1", "أهلاً وسهلاً"),
    ("N3", "بِلادٍ بَعيدةٍ"),
    ("N5", "كِتابٌ جَديدٌ"),
    ("N5", "قَلَمٌ أزرقُ"),
    ("N7", "سلاماً دائماً"),
];

/// Cells whose marks sit at a page edge (see where they are set): kasra on a last row, tanween on
/// a first row.
const MARK_CELLS: [(&str, &str); 4] = [
    ("F45", "مِن بِلادِ العِلمِ"),
    ("F46", "شكراً جزيلاً"),
    ("F48", "مِن بِلادِ العِلمِ"),
    ("F49", "شكراً جزيلاً"),
];

/// Sends `bytes` the way the desktop app's Print button does (apps/sheetswaraq/src/print.rs) and
/// returns the PDF the file printer wrote.
fn print_to_file(bytes: &[u8], printer: &str, out: &str) -> Vec<u8> {
    let _ = std::fs::remove_file(out);
    let job = waraq_print::Job {
        printer: Some(printer.to_owned()),
        copies: 1,
        collate: true,
        scaling: waraq_print::Scaling::ShrinkToFit,
        title: "SheetsWaraq document".into(),
        ..Default::default()
    };
    let receipt = waraq_print::submit(bytes, &job).unwrap_or_else(|e| panic!("the spooler refused the job on {printer}: {e}"));
    println!("BASICS: spooler accepted the job: {receipt}");
    // The driver writes the file after the job leaves the queue: wait until it is finished.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(180);
    let mut last = 0;
    loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let len = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
        if len > 0 && len == last
            && let Ok(file) = std::fs::read(out)
            && file.ends_with_eof()
        {
            assert!(file.starts_with(b"%PDF-"), "the printer's file is a PDF");
            return file;
        }
        last = len;
        assert!(std::time::Instant::now() < deadline, "the printer wrote no finished file at {out} in 3 minutes ({len} bytes)");
    }
}

trait EndsWithEof {
    fn ends_with_eof(&self) -> bool;
}

impl EndsWithEof for Vec<u8> {
    /// A finished PDF ends with `%%EOF` (trailing whitespace aside).
    fn ends_with_eof(&self) -> bool {
        let end = self.iter().rposition(|b| !b.is_ascii_whitespace()).map_or(0, |i| i + 1);
        self[..end].ends_with(b"%%EOF")
    }
}
