//! Playbook rule N5: no other vendor's product names anywhere in the interface, Arabic or
//! English. The program is «جداول ورق» / SheetsWaraq; a file is named by its kind («مصنّف»,
//! "workbook", ".xlsx"), never by another company's product.
//!
//! Every string literal of the code the app ships (the interface, its translations, the engine's
//! messages and the file readers' warnings, which reach the info bar's Details) is scanned.
//! Comments and test code are not interface text and are skipped. The count must be 0.

use std::path::{Path, PathBuf};

/// Names that must not reach the screen, in English and Arabic spellings.
const NAMES: &[&str] = &[
    "Excel", "Microsoft", "Google", "PowerPoint", "Outlook", "OneDrive", "WordArt", "SmartArt",
    "إكسل", "اكسل", "إكسيل", "اكسيل", "مايكروسوفت", "ميكروسوفت", "جوجل", "غوغل", "قوقل", "باوربوينت", "باور بوينت", "أوتلوك", "وورد آرت",
];

/// Literals that hold a vendor name but are never shown: file-format tokens and a system folder.
const ALLOWED: &[&str] = &[
    // LibreOffice's reference-syntax setting values, written in the file as they are.
    "ExcelA1",
    "ExcelR1C1",
    "CalcA1ExcelA1",
    // The per-user Windows fonts folder searched for installed fonts.
    "Microsoft\\\\Windows\\\\Fonts",
    "Microsoft/Windows/Fonts",
];

/// The source folders of what the app ships. Left out: `dax` (not linked into the app) and
/// `mcp` (the automation server's tool descriptions, read by programs, not shown on screen).
const SHIPPED: &[&str] = &[
    "crates/ui-egui/src",
    "crates/engine/src",
    "crates/xlsx/src",
    "crates/functions/src",
    "crates/formula/src",
    "crates/calc/src",
    "crates/chart/src",
    "crates/numfmt/src",
    "crates/pdf/src",
    "crates/model/src",
    "crates/core/src",
    "crates/math/src",
    "crates/waraq-advisor/src",
    "apps/sheetswaraq/src",
    "apps/sheetswaraq-web/src",
];

/// Whether `w` is a whole word in `s` (Latin names), or in it at all (Arabic ones).
fn mentions(s: &str, w: &str) -> bool {
    if !w.is_ascii() {
        return s.contains(w);
    }
    s.match_indices(w).any(|(i, _)| {
        let before = s[..i].chars().next_back();
        let after = s[i + w.len()..].chars().next();
        // "ExcelA1"-style tokens are caught by the allow list; a name glued to letters after it
        // still counts ("Excel's", "Excel-Arbeitsmappe"), only letters before it do not.
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(|c| c.is_ascii_lowercase())
    })
}

/// The string literals of `src` with their line numbers, outside comments and outside
/// `#[cfg(test)]` modules.
fn literals(src: &str) -> Vec<(usize, String)> {
    let b = src.as_bytes();
    let newlines: Vec<usize> = src.match_indices('\n').map(|(i, _)| i).collect();
    let line = |i: usize| newlines.partition_point(|&n| n < i) + 1;
    let mut out = Vec::new();
    let mut i = 0;
    let mut depth = 0usize;
    // Depth at which a test module ends, while one is being skipped.
    let mut skip_until: Option<usize> = None;
    let mut pending_test = false;
    while i < b.len() {
        let rest = &src[i..];
        if rest.starts_with("//") {
            i += rest.find('\n').unwrap_or(rest.len());
            continue;
        }
        if rest.starts_with("/*") {
            i += rest.find("*/").map_or(rest.len(), |e| e + 2);
            continue;
        }
        if rest.starts_with("#[cfg(test)]") {
            pending_test = true;
            i += "#[cfg(test)]".len();
            continue;
        }
        // Raw strings: r"…", r#"…"#, br"…".
        let raw = rest.strip_prefix("br").or_else(|| rest.strip_prefix('r'));
        let ident_before = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if let Some(r) = raw
            && !ident_before
        {
            let hashes = r.bytes().take_while(|&c| c == b'#').count();
            if r[hashes..].starts_with('"') {
                let start = i + (rest.len() - r.len()) + hashes + 1;
                let end_pat = format!("\"{}", "#".repeat(hashes));
                let end = start + src[start..].find(&end_pat).unwrap_or(src.len() - start);
                if skip_until.is_none() {
                    out.push((line(i), src[start..end].to_string()));
                }
                i = end + end_pat.len();
                continue;
            }
        }
        match b[i] {
            b'\'' => {
                // A char literal ('x', '\n', '\u{..}') or a lifetime ('a).
                let close = rest[1..].find('\'').map(|e| e + 1);
                match close {
                    Some(e) if e <= 12 && !rest[1..e].contains(char::is_whitespace) => i += e + 1,
                    _ => i += 1,
                }
            }
            b'"' => {
                let mut j = i + 1;
                while j < b.len() && b[j] != b'"' {
                    j += if b[j] == b'\\' { 2 } else { 1 };
                }
                if skip_until.is_none() {
                    out.push((line(i), src[i + 1..j.min(b.len())].to_string()));
                }
                i = j + 1;
            }
            b'{' => {
                depth += 1;
                if pending_test && skip_until.is_none() {
                    skip_until = Some(depth - 1);
                }
                pending_test = false;
                i += 1;
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                if skip_until == Some(depth) {
                    skip_until = None;
                }
                i += 1;
            }
            b';' => {
                // `#[cfg(test)] mod tests;` or a test-only `use`: nothing to skip.
                pending_test = false;
                i += 1;
            }
            _ => i += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if name != "tests" {
                rust_files(&p, out);
            }
        } else if name.ends_with(".rs") && !matches!(name, "tests.rs" | "testing.rs") && !name.ends_with("_tests.rs") {
            out.push(p);
        }
    }
}

#[test]
fn no_vendor_names_in_the_interface() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in SHIPPED {
        let d = root.join(dir);
        assert!(d.is_dir(), "{} is missing: update SHIPPED", d.display());
        rust_files(&d, &mut files);
    }
    assert!(files.len() > 100, "the scan found only {} files", files.len());
    let mut hits = Vec::new();
    for f in &files {
        let src = std::fs::read_to_string(f).unwrap();
        for (line, s) in literals(&src) {
            if ALLOWED.contains(&s.as_str()) {
                continue;
            }
            if let Some(w) = NAMES.iter().find(|w| mentions(&s, w)) {
                let shown: String = s.chars().take(100).collect();
                hits.push(format!("{}:{line}: {w}: {shown}", f.strip_prefix(&root).unwrap_or(f).display()));
            }
        }
    }
    assert!(hits.is_empty(), "{} interface strings name another vendor's product (rule N5):\n{}", hits.len(), hits.join("\n"));
}

#[test]
fn the_scanner_reads_literals_and_skips_comments_and_tests() {
    let src = "// Excel in a comment\nfn a() { let x = \"Workbook\"; let y = r#\"Excel raw\"#; let c = '\"'; }\n#[cfg(test)]\nmod tests { fn t() { \"Excel in a test\"; } }\nfn b() { \"after\"; }";
    let l: Vec<String> = literals(src).into_iter().map(|(_, s)| s).collect();
    assert_eq!(l, ["Workbook", "Excel raw", "after"]);
    assert!(mentions("Excel's Refresh", "Excel") && mentions("Excel-Arbeitsmappe", "Excel"));
    assert!(!mentions("Excelsior", "Excel") && !mentions("NotExcel", "Excel"));
    assert!(mentions("مصنف إكسل", "إكسل"));
}
