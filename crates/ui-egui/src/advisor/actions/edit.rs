//! Split and merge columns, number and date formats, totals, column widths, clearing formats.

use serde_json::json;
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, RangeRef, col_to_letters};
use sheetswaraq_engine::display::cell_text;
use waraq_advisor::{Answers, L, Proposal, Question};

use super::super::data::{Col, Data, Kind, sample};
use super::super::plan::{Plan, step, trial};
use super::{ask_column, column_label, text_of};

/// Rows a split looks at and a merge writes.
const MAX_ROWS_EDITED: u32 = 20_000;
/// Columns a split may make.
const MAX_PARTS: usize = 10;
const DELIMITERS: [(&str, &str, &str); 7] = [
    (" ", "عند المسافة", "At spaces"),
    (",", "عند الفاصلة ,", "At commas"),
    ("،", "عند الفاصلة ،", "At Arabic commas"),
    ("-", "عند الشرطة -", "At dashes"),
    ("/", "عند الشرطة المائلة /", "At slashes"),
    (";", "عند ;", "At semicolons"),
    ("|", "عند |", "At bars"),
];

fn body_texts(s: &Session, d: &Data, col: &Col) -> Vec<String> {
    let Some(doc) = s.active() else { return Vec::new() };
    let Some(sheet) = doc.wb.active() else { return Vec::new() };
    let last = d.range.end.row.min(d.first_row().saturating_add(MAX_ROWS_EDITED));
    (d.first_row()..=last).map(|r| cell_text(&doc.wb, sheet, CellRef::new(r, col.index))).collect()
}

fn parts(text: &str, delimiter: &str) -> usize {
    text.trim().split(delimiter).filter(|p| !p.is_empty()).count()
}

/// The delimiters found in a column, the most used first, with the most parts each makes.
fn delimiters(texts: &[String]) -> Vec<(&'static str, L, usize)> {
    let mut found: Vec<(usize, &'static str, L, usize)> = DELIMITERS
        .iter()
        .filter_map(|(d, ar, en)| {
            let rows = texts.iter().filter(|t| parts(t, d) > 1).count();
            let most = texts.iter().map(|t| parts(t, d)).max().unwrap_or(0);
            (rows > 0).then_some((rows, *d, L::new(*ar, *en), most.min(MAX_PARTS)))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, d, label, most)| (d, label, most)).collect()
}

fn splittable(s: &Session, d: &Data, c: &Col) -> bool {
    c.kind == Kind::Text && !delimiters(&body_texts(s, d, c)).is_empty()
}

pub(super) fn split_question(s: &Session, d: &Data, a: &Answers) -> Result<Option<Question>, L> {
    if !d.cols.iter().any(|c| splittable(s, d, c)) {
        return Err(L::new("ما لقيت عمودًا فيه نص يُقسم (مسافة أو فاصلة أو شرطة).", "I found no column with text to split (space, comma or dash)."));
    }
    Ok(ask_column(d, a, "column", L::new("أقسم أي عمود؟", "Split which column?"), |c| splittable(s, d, c)))
}

pub(super) fn split(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let col = super::chosen(d, a, "column", |c| splittable(s, d, c))?;
    let name = column_label(col);
    let mut out = Vec::new();
    for (delimiter, title, most) in delimiters(&body_texts(s, d, col)).into_iter().take(3) {
        let first_new = col.index + 1;
        let last_new = col.index + most as u32 - 1;
        let mut params = json!({"range": d.body_of(col).a1(), "delimiters": [], "other": delimiter, "treatConsecutive": true});
        if matches!(delimiter, " " | "," | ";")
            && let Some(map) = params.as_object_mut()
        {
            map.insert("delimiters".into(), json!([delimiter]));
            map.remove("other");
        }
        let cols = format!("{}:{}", col_to_letters(first_new), col_to_letters(last_new));
        // New columns first, so nothing beside the split column is written over.
        let mut steps = vec![step("home.insertColumns", json!({"cols": cols})), step("data.textToColumns", params)];
        if d.header {
            let titles: Vec<String> = (2..=most).map(|n| format!("{} {n}", col.name)).collect();
            let at = CellRef::new(d.range.start.row, first_new).a1();
            steps.push(step("range.setValues", json!({"range": at, "values": [titles], "parse": false})));
        }
        let (after, _) = trial(s, &steps)?;
        let shown = RangeRef::new(CellRef::new(d.range.start.row, col.index), CellRef::new(d.range.end.row, last_new));
        out.push(
            Plan {
                title,
                estimate: L::new(format!("«{}» يصير {most} أعمدة", name.ar), format!("“{}” becomes {most} columns", name.en)),
                preview: sample(&after, shown),
                steps,
                done: L::new("تم تقسيم العمود.", "Column split."),
            }
            .proposal(),
        );
    }
    Ok(out)
}

pub(super) fn merge_question(d: &Data, a: &Answers) -> Result<Option<Question>, L> {
    if d.cols.len() < 2 {
        return Err(L::new("الدمج يحتاج عمودين على الأقل.", "Merging needs at least two columns."));
    }
    let first = text_of(a, "first");
    Ok(ask_column(d, a, "first", L::new("العمود الأول؟", "First column?"), |_| true)
        .or_else(|| ask_column(d, a, "second", L::new("ومعه أي عمود؟", "Joined with which column?"), |c| Some(&c.key) != first.as_ref())))
}

pub(super) fn merge(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let first = super::chosen(d, a, "first", |_| true)?;
    let second = super::chosen(d, a, "second", |c| c.key != first.key)?;
    let target = d.range.end.col + 1;
    let letter = col_to_letters(target);
    let last = d.range.end.row.min(d.first_row().saturating_add(MAX_ROWS_EDITED));
    let ways = [(" ", "بمسافة بينهما", "With a space"), (" - ", "بشرطة بينهما", "With a dash"), ("، ", "بفاصلة بينهما", "With a comma")];
    ways.into_iter()
        .map(|(separator, ar, en)| {
            let formulas: Vec<Vec<String>> = (d.first_row()..=last)
                .map(|r| vec![format!("={}{}&\"{separator}\"&{}{}", first.key, r + 1, second.key, r + 1)])
                .collect();
            let mut steps = vec![step("home.insertColumns", json!({"cols": format!("{letter}:{letter}")}))];
            if d.header {
                let at = CellRef::new(d.range.start.row, target).a1();
                steps.push(step("range.setValues", json!({"range": at, "values": [[format!("{} {}", first.name, second.name)]], "parse": false})));
            }
            steps.push(step("range.setValues", json!({"range": CellRef::new(d.first_row(), target).a1(), "values": formulas})));
            let (after, _) = trial(s, &steps)?;
            let shown = RangeRef::new(d.range.start, CellRef::new(d.range.end.row, target));
            Ok(Plan {
                title: L::new(ar, en),
                estimate: L::new(format!("عمود جديد {letter}، والعمودان يبقيان"), format!("A new column {letter}; both columns stay")),
                preview: sample(&after, shown),
                steps,
                done: L::new("تم الدمج في عمود جديد.", "Merged into a new column."),
            }
            .proposal())
        })
        .collect()
}

/// One card per format that would change how the column looks.
fn apply_format(s: &Session, d: &Data, col: &Col, ways: Vec<(L, &str)>) -> Result<Vec<Proposal>, L> {
    let name = column_label(col);
    let shown = RangeRef::new(CellRef::new(d.range.start.row, col.index), CellRef::new(d.range.end.row, col.index));
    let now = sample(s, shown);
    let mut out = Vec::new();
    for (title, code) in ways {
        let steps = vec![step("home.numberFormat", json!({"range": d.body_of(col).a1(), "code": code}))];
        let (after, _) = trial(s, &steps)?;
        let preview = sample(&after, shown);
        if preview == now {
            continue;
        }
        out.push(
            Plan {
                title,
                estimate: L::new(format!("على «{}»؛ القيم لا تتغير", name.ar), format!("On “{}”; values don't change", name.en)),
                preview,
                steps,
                done: L::new("تم التنسيق.", "Formatted."),
            }
            .proposal(),
        );
    }
    if out.is_empty() {
        return Err(L::new("العمود منسّق كذا من قبل.", "The column already looks like that."));
    }
    Ok(out)
}

pub(super) fn number_question(d: &Data, a: &Answers) -> Result<Option<Question>, L> {
    if !d.cols.iter().any(|c| c.kind == Kind::Number) {
        return Err(L::new("ما فيه عمود أرقام في هذي البيانات.", "There is no number column in this data."));
    }
    Ok(ask_column(d, a, "column", L::new("أنسّق أي عمود؟", "Format which column?"), |c| c.kind == Kind::Number))
}

pub(super) fn number_format(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let col = super::chosen(d, a, "column", |c| c.kind == Kind::Number)?;
    let ways = vec![
        (L::new("بفواصل الآلاف", "Thousands separators"), "#,##0"),
        (L::new("بخانتين عشريتين", "Two decimals"), "#,##0.00"),
        (L::new("مبلغ بالريال", "Amount in riyals"), "#,##0.00 \"ر.س\""),
    ];
    apply_format(s, d, col, ways)
}

pub(super) fn date_question(d: &Data, a: &Answers) -> Result<Option<Question>, L> {
    if !d.cols.iter().any(|c| c.kind == Kind::Date) {
        return Err(L::new("ما فيه عمود تواريخ في هذي البيانات.", "There is no date column in this data."));
    }
    Ok(ask_column(d, a, "column", L::new("أي عمود تاريخ؟", "Which date column?"), |c| c.kind == Kind::Date))
}

pub(super) fn date_format(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let col = super::chosen(d, a, "column", |c| c.kind == Kind::Date)?;
    let ways = vec![
        (L::new("يوم/شهر/سنة", "Day/month/year"), "dd/mm/yyyy"),
        (L::new("سنة-شهر-يوم", "Year-month-day"), "yyyy-mm-dd"),
        (L::new("باسم الشهر", "With the month's name"), "d mmmm yyyy"),
    ];
    apply_format(s, d, col, ways)
}

pub(super) fn totals(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let numbers: Vec<&Col> = d.cols.iter().filter(|c| c.kind == Kind::Number).collect();
    if numbers.is_empty() {
        return Err(L::new("ما فيه عمود أرقام أجمعه.", "There is no number column to total."));
    }
    let row = d.range.end.row + 1;
    let taken = s.active().and_then(|x| x.wb.active()).is_some_and(|sh| (d.range.start.col..=d.range.end.col).any(|c| !sh.value(CellRef::new(row, c)).is_empty()));
    let ways = [("SUM", "المجموع", "Sum"), ("AVERAGE", "المتوسط", "Average"), ("MAX", "الأكبر", "Largest")];
    ways.into_iter()
        .map(|(function, ar, en)| {
            let mut steps = Vec::new();
            if taken {
                steps.push(step("home.insertRows", json!({"rows": format!("{}:{}", row + 1, row + 1)})));
            }
            for col in &numbers {
                let input = format!("={function}({})", d.body_of(col).a1());
                steps.push(step("cell.set", json!({"cell": CellRef::new(row, col.index).a1(), "input": input})));
            }
            if let Some(label) = d.cols.iter().find(|c| c.kind != Kind::Number) {
                steps.push(step("cell.set", json!({"cell": CellRef::new(row, label.index).a1(), "input": ar})));
            }
            let (after, _) = trial(s, &steps)?;
            let shown = RangeRef::new(CellRef::new(row, d.range.start.col), CellRef::new(row, d.range.end.col));
            Ok(Plan {
                title: L::new(format!("صف {ar}"), format!("{en} row")),
                estimate: L::new(format!("تحت البيانات في الصف {}", row + 1), format!("Under the data, in row {}", row + 1)),
                preview: sample(&after, shown),
                steps,
                done: L::new("أُضيف الصف.", "Row added."),
            }
            .proposal())
        })
        .collect()
}

pub(super) fn autofit(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let cols = format!("{}:{}", col_to_letters(d.range.start.col), col_to_letters(d.range.end.col));
    let steps = vec![step("home.autofitColumnWidth", json!({"cols": cols}))];
    trial(s, &steps)?;
    Ok(vec![
        Plan {
            title: L::new("على قد الكلام", "Fit to the content"),
            estimate: L::new(format!("الأعمدة {cols}"), format!("Columns {cols}")),
            preview: sample(s, d.range),
            steps,
            done: L::new("ضُبط عرض الأعمدة.", "Column widths fitted."),
        }
        .proposal(),
    ])
}

pub(super) fn clear(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let ways = [
        (L::new("ألوان الشرط فقط", "Conditional colours only"), "home.clearRules", json!({"range": d.range.a1()})),
        (L::new("كل التنسيق", "All formatting"), "edit.clearFormats", json!({"range": d.range.a1()})),
    ];
    let rules = s.active().and_then(|x| x.wb.active()).is_some_and(|sh| !sh.cond_formats.is_empty());
    ways.into_iter()
        .filter(|(_, id, _)| rules || *id != "home.clearRules")
        .map(|(title, id, params)| {
            let steps = vec![step(id, params)];
            let (after, _) = trial(s, &steps)?;
            Ok(Plan {
                title,
                estimate: L::new("القيم تبقى؛ التواريخ قد تظهر أرقامًا مع «كل التنسيق»", "Values stay; with all formatting, dates may show as numbers"),
                preview: sample(&after, d.range),
                steps,
                done: L::new("مُسح التنسيق.", "Formatting cleared."),
            }
            .proposal())
        })
        .collect()
}
