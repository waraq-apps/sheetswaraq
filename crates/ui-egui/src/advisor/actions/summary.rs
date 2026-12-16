//! «لخّص المبيعات حسب المدينة»: a summary table on a new sheet, with a chart, or totals under each
//! group. The cards' lines are computed from the data.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, col_to_letters};
use sheetswaraq_engine::display::cell_text;
use waraq_advisor::{Answers, L, Proposal};

use super::super::data::{Col, Data, Kind, sample};
use super::super::plan::{Plan, step, trial};
use super::{chosen, column_label};

fn grouped<'a>(d: &'a Data, a: &Answers) -> Result<(&'a Col, &'a Col), L> {
    Ok((chosen(d, a, "group", |c| c.kind == Kind::Text)?, chosen(d, a, "value", |c| c.kind == Kind::Number)?))
}

/// Each group's total, in the order the groups first appear.
fn totals(s: &Session, d: &Data, group: &Col, value: &Col) -> Vec<(String, f64)> {
    let Some(doc) = s.active() else { return Vec::new() };
    let Some(sheet) = doc.wb.active() else { return Vec::new() };
    let mut out: Vec<(String, f64)> = Vec::new();
    for row in d.first_row()..=d.range.end.row.min(d.first_row().saturating_add(50_000)) {
        let name = cell_text(&doc.wb, sheet, CellRef::new(row, group.index)).trim().to_string();
        let Some(n) = sheet.value(CellRef::new(row, value.index)).as_f64() else { continue };
        if name.is_empty() {
            continue;
        }
        match out.iter_mut().find(|(g, _)| *g == name) {
            Some((_, total)) => *total += n,
            None => out.push((name, n)),
        }
    }
    out
}

fn thousands(n: f64) -> String {
    let rounded = (n * 100.0).round() / 100.0;
    let text = if rounded.fract() == 0.0 { format!("{:.0}", rounded.abs()) } else { format!("{:.2}", rounded.abs()) };
    let (whole, part) = text.split_once('.').map_or((text.as_str(), ""), |(w, p)| (w, p));
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if !part.is_empty() {
        out.push('.');
        out.push_str(part);
    }
    if rounded < 0.0 { format!("-{out}") } else { out }
}

/// «الرياض 1,500 · جدة 760 · الدمام 1,450».
fn line(totals: &[(String, f64)]) -> String {
    let mut parts: Vec<String> = totals.iter().take(3).map(|(g, n)| format!("{g} {}", thousands(*n))).collect();
    if totals.len() > 3 {
        parts.push("…".into());
    }
    parts.join(" · ")
}

/// What the advisor says above the options.
pub(super) fn lead(s: &Session, d: &Data, a: &Answers) -> Option<L> {
    let (group, value) = grouped(d, a).ok()?;
    let n = totals(s, d, group, value).len();
    let (g, v) = (column_label(group), column_label(value));
    Some(L::new(
        format!("وجدت {n} في «{}» وعمود «{}». كيف تبغاه؟", g.ar, v.ar),
        format!("I found {n} in “{}” and the column “{}”. How do you want it?", g.en, v.en),
    ))
}

fn pivot_steps(d: &Data, group: &Col, value: &Col, func: &str) -> Json {
    json!({"source": d.range.a1(), "rows": [group.name], "values": [{"field": value.name, "func": func}]})
}

/// Sorted by the group, then a total under each one.
fn subtotal_steps(d: &Data, group: &Col, value: &Col) -> Vec<Json> {
    let range = d.range.a1();
    vec![
        step("data.sort", json!({"range": range, "header": d.header, "keys": [{"column": group.key, "order": "asc"}]})),
        step("data.subtotal", json!({"range": range, "groupBy": group.key, "function": "sum", "columns": [value.key], "header": d.header})),
    ]
}

fn summary_table(d: &Data, group: &Col, value: &Col, names: &[(String, f64)]) -> Vec<Json> {
    // A formula table beside the data, so the chart can stand on it.
    let start = d.range.end.col + 2;
    let top = d.range.start.row;
    let (g, v) = (col_to_letters(start), col_to_letters(start + 1));
    let body = |c: &Col| format!("${k}${}:${k}${}", d.first_row() + 1, d.range.end.row + 1, k = c.key);
    let mut rows: Vec<Vec<Json>> = vec![vec![Json::from(group.name.clone()), Json::from(value.name.clone())]];
    for (i, (name, _)) in names.iter().take(50).enumerate() {
        let at = top + i as u32 + 2;
        rows.push(vec![Json::from(name.clone()), Json::from(format!("=SUMIFS({},{},{g}{at})", body(value), body(group)))]);
    }
    let end = top + rows.len() as u32;
    let range = format!("{g}{}:{v}{end}", top + 1);
    vec![
        step("range.setValues", json!({"range": CellRef::new(top, start).a1(), "values": rows})),
        step("insert.chart", json!({"range": range, "type": "column"})),
    ]
}

pub(super) fn proposals(s: &Session, d: &Data, a: &Answers, name: &str) -> Result<Vec<Proposal>, L> {
    if !d.header {
        return Err(L::new("الملخص يحتاج صف عناوين فوق البيانات.", "A summary needs a header row above the data."));
    }
    let (group, value) = grouped(d, a)?;
    let found = totals(s, d, group, value);
    if found.is_empty() {
        return Err(L::new("ما لقيت أرقامًا أجمعها لكل مجموعة.", "I found no numbers to total per group."));
    }
    let line = line(&found);
    let (g, v) = (column_label(group), column_label(value));
    let mut out = Vec::new();
    let card = |title: L, steps: Vec<Json>, done: L| -> Result<Proposal, L> {
        let (after, _) = trial(s, &steps)?;
        let report = after.active().and_then(|x| x.wb.active()).and_then(|sh| sh.used_range());
        Ok(Plan { title, estimate: L::same(line.clone()), preview: report.and_then(|r| sample(&after, r)), steps, done }.proposal())
    };
    let pivot = vec![step("insert.pivotTable", pivot_steps(d, group, value, "sum"))];
    let table = (
        L::new("جدول ملخّص في ورقة جديدة", "A summary table on a new sheet"),
        pivot,
        L::new("أُنشئ الملخص في ورقة جديدة.", "Summary created on a new sheet."),
    );
    let chart = (
        L::new("جدول + رسم أعمدة", "Table and column chart"),
        summary_table(d, group, value, &found),
        L::new("أضفت الجدول والرسم بجانب بياناتك.", "Added the table and chart beside your data."),
    );
    let subtotals = (
        L::new(format!("مجاميع تحت كل «{}»", g.ar), format!("Totals under each “{}”", g.en)),
        subtotal_steps(d, group, value),
        L::new(format!("رتّبت حسب «{}» وأضفت المجاميع.", g.ar), format!("Sorted by “{}” and added totals.", g.en)),
    );
    let ways = if name == "subtotals" { [subtotals, table, chart] } else { [table, chart, subtotals] };
    let mut why = None;
    for (title, steps, done) in ways {
        match card(title, steps, done) {
            Ok(p) => out.push(p),
            Err(e) => why = Some(e),
        }
    }
    if name == "pivot" {
        for (func, ar, en) in [("average", "متوسط", "Average"), ("count", "عدد", "Count")] {
            let steps = vec![step("insert.pivotTable", pivot_steps(d, group, value, func))];
            let title = L::new(format!("{ar} «{}» لكل «{}»", v.ar, g.ar), format!("{en} of “{}” per “{}”", v.en, g.en));
            match card(title, steps, L::new("أُنشئ الملخص في ورقة جديدة.", "Summary created on a new sheet.")) {
                Ok(p) => out.push(p),
                Err(e) => why = Some(e),
            }
        }
    }
    match why {
        Some(why) if out.is_empty() => Err(why),
        _ => {
            out.truncate(3);
            Ok(out)
        }
    }
}
