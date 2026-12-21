//! A workbook exported from Google Sheets opens like any other: Google's own custom data, which
//! Excel ignores, is left out silently, with no message box and no info bar. What a file really
//! loses is told in one plain sentence in the info bar under the ribbon, with the reader's own
//! wording behind Details: never a message box.

use egui_kittest::kittest::Queryable as _;
use serde_json::json;
use sheetswaraq_engine::core::{CellRef, Value};

use crate::support::blank_harness;

#[test]
fn a_google_sheets_export_opens_without_any_message() {
    let dir = std::env::temp_dir().join(format!("sheetswaraq-google-export-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("From Google Sheets.xlsx");
    std::fs::write(&path, sheetswaraq_xlsx::testing::google_sheets_export(&[&["City", "Amount"], &["Riyadh", "1200"]])).unwrap();
    let mut h = blank_harness(4);
    h.state_mut().open_path(&path.to_string_lossy());
    h.run_steps(4);
    assert!(h.state().message.is_none(), "no message box: {:?}", h.state().message);
    assert!(h.state().dialog.is_none());
    assert!(h.state().notice.is_none(), "nothing to tell: {:?}", h.state().notice);
    let wb = &h.state().session.active().unwrap().wb;
    assert_eq!(wb.active().unwrap().value(CellRef::parse("B2").unwrap()), Value::Number(1200.0));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_real_loss_is_one_sentence_in_the_info_bar_with_details() {
    let mut h = blank_harness(4);
    let reader = "the workbook: 1 Excel extension SheetsWaraq does not model was dropped ({FCE2AD5D-F65C-4FA6-A056-5C36A1767C68})";
    h.state_mut().show_open_warnings(&json!({"warnings": [reader]}));
    h.run_steps(3);
    assert!(h.state().message.is_none());
    let notice = h.state().notice.clone().expect("the info bar says it");
    assert_eq!(notice.text, "Some features from another app aren't supported and won't be saved.");
    assert!(!notice.text.contains("SheetsWaraq does not model"));
    h.get_by_label("Details").click();
    h.run_steps(3);
    assert!(h.state().message.is_none() && h.state().dialog.is_none(), "Details opens no box");
    assert!(h.state().notice.as_ref().is_some_and(|n| n.text.contains("{FCE2AD5D")), "{:?}", h.state().notice);
}
