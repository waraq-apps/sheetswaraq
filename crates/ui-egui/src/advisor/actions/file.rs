//! Export to PDF and reducing the file size, both measured on a copy.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, MAX_ROWS, RangeRef, col_to_letters};
use sheetswaraq_engine::model::{ObjKind, Sheet};
use waraq_advisor::{Answers, Choice, Free, L, Proposal, Question};

use super::super::plan::{Plan, failed, step, trial};

/// "340 KB" or "1.8 MB".
fn size(bytes: u64) -> String {
    if bytes < 1024 * 1024 { format!("{} KB", bytes.div_ceil(1024)) } else { format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0)) }
}

pub(super) fn pdf(s: &Session) -> Result<Vec<Proposal>, L> {
    let ways = [
        (L::new("هذي الورقة على عرض الصفحة", "This sheet, fitted to the page"), json!({"fitToPage": true})),
        (L::new("هذي الورقة بإعداد الصفحة الحالي", "This sheet, with its page setup"), json!({})),
        (L::new("كل الأوراق", "The whole workbook"), json!({"sheets": "all"})),
    ];
    ways.into_iter()
        .map(|(title, params)| {
            let steps = vec![step("file.exportPdf", params)];
            let (_, result) = trial(s, &steps)?;
            let pages = result["pages"].as_u64().unwrap_or(0);
            let bytes = size(result["bytes"].as_u64().unwrap_or(0));
            Ok(Plan {
                title,
                estimate: L::new(format!("{pages} صفحة، حوالي {bytes}"), format!("{pages} pages, about {bytes}")),
                preview: None,
                steps,
                done: L::new("تم التصدير.", "Exported."),
            }
            .proposal_once())
        })
        .collect()
}

/// The size the workbook would be saved at, as .xlsx.
fn saved_size(s: &mut Session) -> Result<u64, L> {
    let result = s.execute("file.saveBytes", json!({"format": "xlsx"})).map_err(|e| failed(&e.to_string()))?;
    let text = result["base64"].as_str().unwrap_or_default();
    Ok(text.trim_end_matches('=').len() as u64 * 3 / 4)
}

pub(super) fn shrink_question(s: &mut Session, a: &Answers) -> Result<Option<Question>, L> {
    if a.contains_key("target") {
        return Ok(None);
    }
    let now = size(saved_size(s)?);
    let target = |kb: u64, label: &str| Choice::new(kb * 1024, L::same(label));
    let mut choices = vec![target(500, "500 KB"), target(1024, "1 MB"), target(2048, "2 MB"), target(5120, "5 MB")];
    choices.push(Choice::new(0, L::new("أصغر ما يمكن", "As small as possible")));
    let text = L::new(format!("حجمه الآن حوالي {now}. كم تبغى يصير؟"), format!("It is about {now} now. What size do you want?"));
    Ok(Some(Question { param: "target".into(), text, choices, free: Some(Free::Size) }))
}

/// Formatting left on empty cells below and beside the data.
fn tidy_steps(sheet: &Sheet) -> Vec<Json> {
    let (mut last_row, mut last_col, mut any) = (0, 0, false);
    let (mut styled_row, mut styled_col) = (0, 0);
    for (at, cell) in sheet.cells.iter() {
        if cell.value.is_empty() && cell.formula.is_none() {
            styled_row = styled_row.max(at.row);
            styled_col = styled_col.max(at.col);
        } else {
            any = true;
            last_row = last_row.max(at.row);
            last_col = last_col.max(at.col);
        }
    }
    let mut steps = Vec::new();
    if any && styled_row > last_row {
        steps.push(step("edit.clearFormats", json!({"range": RangeRef::rows(last_row + 1, styled_row.min(MAX_ROWS - 1)).a1()})));
    }
    if any && styled_col > last_col {
        let cols = format!("{}:{}", col_to_letters(last_col + 1), col_to_letters(styled_col));
        steps.push(step("edit.clearFormats", json!({"range": cols})));
    }
    steps
}

/// Every formula replaced by the value it shows.
fn value_steps(sheet: &Sheet) -> Vec<Json> {
    use sheetswaraq_engine::core::Value;
    sheet
        .cells
        .iter()
        .filter(|(_, c)| c.formula.is_some())
        .take(20_000)
        .filter_map(|(at, c)| {
            let value = match &c.value {
                Value::Number(n) => json!(n),
                Value::Bool(b) => json!(b),
                Value::Text(t) => json!(t.as_ref()),
                _ => return None,
            };
            Some(step("range.setValues", json!({"range": CellRef::new(at.row, at.col).a1(), "values": [[value]], "parse": false})))
        })
        .collect()
}

fn picture_steps(sheet: &Sheet) -> Vec<Json> {
    sheet.images.iter().map(|i| step("object.delete", json!({"kind": ObjKind::Image, "id": i.id}))).collect()
}

pub(super) fn shrink(s: &mut Session, a: &Answers) -> Result<Vec<Proposal>, L> {
    let target = a.get("target").and_then(Json::as_u64).unwrap_or(0);
    let now = saved_size(s)?;
    let ways = {
        let Some(sheet) = s.active().and_then(|d| d.wb.active()) else { return Err(super::super::data::no_data()) };
        let tidy = tidy_steps(sheet);
        let with = |extra: Vec<Json>| if extra.is_empty() { Vec::new() } else { tidy.iter().cloned().chain(extra).collect() };
        [
            (L::new("تنظيف التنسيق الزائد", "Clear leftover formatting"), L::new("لا يغيّر أي قيمة", "Changes no value"), tidy.clone()),
            (L::new("المعادلات تصير قيمًا", "Turn formulas into values"), L::new("المعادلات تُستبدل بنتائجها", "Formulas are replaced by their results"), with(value_steps(sheet))),
            (L::new("حذف الصور", "Remove pictures"), L::new("تُحذف صور هذي الورقة", "This sheet's pictures are deleted"), with(picture_steps(sheet))),
        ]
    };
    let mut out = Vec::new();
    for (title, what, steps) in ways {
        if steps.is_empty() {
            continue;
        }
        let (mut after, _) = trial(s, &steps)?;
        let new = saved_size(&mut after)?;
        if new >= now {
            continue;
        }
        let (before, then) = (size(now), size(new));
        let reaches = if target == 0 {
            L::default()
        } else if new <= target {
            L::new(" ✓ يحقق الحجم المطلوب", " ✓ reaches your size")
        } else {
            L::new(" (ما يوصل للمطلوب)", " (short of your size)")
        };
        out.push(
            Plan {
                title,
                estimate: L::new(format!("{}: {before} ← {then}{}", what.ar, reaches.ar), format!("{}: {before} → {then}{}", what.en, reaches.en)),
                preview: None,
                steps,
                done: L::new(format!("صغر الملف إلى حوالي {then}."), format!("The file is now about {then}.")),
            }
            .proposal(),
        );
    }
    if out.is_empty() {
        let now = size(now);
        return Err(L::new(
            format!("الملف حوالي {now}، وما فيه تنسيق زائد ولا صور ولا معادلات أقدر أخففها."),
            format!("The file is about {now}, and there is no leftover formatting, picture or formula to take out."),
        ));
    }
    Ok(out)
}
