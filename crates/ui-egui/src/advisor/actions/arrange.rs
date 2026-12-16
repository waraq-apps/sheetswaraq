//! Sort, filter, remove duplicates, freeze headers.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, RangeRef};
use waraq_advisor::{Answers, Choice, Free, L, Proposal, Question};

use super::super::data::{Col, Data, Kind, sample};
use super::super::plan::{Plan, step, trial};
use super::{ask_column, column_label, text_of};

fn order_name(kind: Kind, descending: bool) -> L {
    match (kind, descending) {
        (Kind::Date, false) => L::new("من الأقدم إلى الأحدث", "Oldest to newest"),
        (Kind::Date, true) => L::new("من الأحدث إلى الأقدم", "Newest to oldest"),
        (Kind::Number, false) => L::new("من الأصغر إلى الأكبر", "Smallest to largest"),
        (Kind::Number, true) => L::new("من الأكبر إلى الأصغر", "Largest to smallest"),
        (Kind::Text, false) => L::new("أبجديًا: أ ← ي", "A to Z"),
        (Kind::Text, true) => L::new("أبجديًا: ي ← أ", "Z to A"),
    }
}

pub(super) fn sort_question(d: &Data, a: &Answers) -> Option<Question> {
    ask_column(d, a, "column", L::new("أرتّب حسب أي عمود؟", "Sort by which column?"), |_| true)
}

pub(super) fn sort(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let col = super::chosen(d, a, "column", |_| true)?;
    let first = a.get("descending").and_then(Json::as_bool).unwrap_or(false);
    [first, !first]
        .into_iter()
        .map(|descending| {
            let order = if descending { "desc" } else { "asc" };
            let params = json!({"range": d.range.a1(), "header": d.header, "keys": [{"column": col.key, "order": order}]});
            let steps = vec![step("data.sort", params)];
            let (after, _) = trial(s, &steps)?;
            let name = column_label(col);
            Ok(Plan {
                title: order_name(col.kind, descending),
                estimate: L::new(format!("يرتّب الصفوف حسب «{}»", name.ar), format!("Sorts the rows by “{}”", name.en)),
                preview: sample(&after, d.range),
                steps,
                done: L::new("تم الترتيب.", "Sorted."),
            }
            .proposal())
        })
        .collect()
}

/// The values a column holds most, for the filter's choices.
fn common_values(s: &Session, d: &Data, col: &Col) -> Vec<String> {
    let Some(doc) = s.active() else { return Vec::new() };
    let Some(sheet) = doc.wb.active() else { return Vec::new() };
    let mut seen: Vec<(String, u32)> = Vec::new();
    for row in d.first_row()..=d.range.end.row.min(d.first_row().saturating_add(2000)) {
        let shown = sheetswaraq_engine::display::cell_text(&doc.wb, sheet, CellRef::new(row, col.index));
        if shown.trim().is_empty() {
            continue;
        }
        if let Some(at) = seen.iter().position(|(v, _)| *v == shown) {
            if let Some((_, n)) = seen.get_mut(at) {
                *n += 1;
            }
        } else if seen.len() < 200 {
            seen.push((shown, 1));
        }
    }
    seen.sort_by(|a, b| b.1.cmp(&a.1));
    seen.into_iter().take(5).map(|(v, _)| v).collect()
}

pub(super) fn filter_question(s: &Session, d: &Data, a: &Answers) -> Result<Option<Question>, L> {
    if let Some(q) = ask_column(d, a, "column", L::new("أصفّي أي عمود؟", "Filter which column?"), |_| true) {
        return Ok(Some(q));
    }
    if a.contains_key("condition") {
        return Ok(None);
    }
    let col = super::chosen(d, a, "column", |_| true)?;
    let mut choices = Vec::new();
    if col.kind == Kind::Number {
        choices.push(Choice::new(json!({"above": true}), L::new("أكبر من المتوسط", "Above average")));
        choices.push(Choice::new(json!({"top": 10}), L::new("أعلى 10", "Top 10")));
    }
    for v in common_values(s, d, col) {
        choices.push(Choice::new(json!({"eq": v}), L::same(v)));
    }
    choices.push(Choice::new(json!({"filled": true}), L::new("غير الفاضي", "Not blank")));
    let text = L::new("وش تبغى تشوف؟ (أو اكتب قيمة، أو >500)", "What do you want to see? (or type a value, or >500)");
    Ok(Some(Question { param: "condition".into(), text, choices, free: Some(Free::Text) }))
}

/// `data.filterBy` parameters for a chosen or typed condition, with a label.
fn criterion(condition: &Json) -> (Json, L) {
    if let Some(typed) = condition.as_str() {
        for op in [">=", "<=", "<>", ">", "<"] {
            if let Some(value) = typed.strip_prefix(op) {
                let value = value.trim();
                return (json!({"custom": {"op": op, "value": value}}), L::same(format!("{op} {value}")));
            }
        }
        return (json!({"values": [typed]}), L::same(typed));
    }
    if condition.get("above").is_some() {
        (json!({"aboveAverage": true}), L::new("أكبر من المتوسط", "Above average"))
    } else if let Some(n) = condition.get("top").and_then(Json::as_u64) {
        (json!({"top": {"count": n}}), L::new(format!("أعلى {n}"), format!("Top {n}")))
    } else if let Some(n) = condition.get("gt").and_then(Json::as_f64) {
        (json!({"custom": {"op": ">", "value": n.to_string()}}), L::new(format!("أكبر من {n}"), format!("Greater than {n}")))
    } else if let Some(n) = condition.get("lt").and_then(Json::as_f64) {
        (json!({"custom": {"op": "<", "value": n.to_string()}}), L::new(format!("أصغر من {n}"), format!("Less than {n}")))
    } else if let Some(v) = condition.get("eq").and_then(Json::as_str) {
        (json!({"values": [v]}), L::same(v))
    } else {
        (json!({"custom": {"op": "<>", "value": ""}}), L::new("غير الفاضي", "Not blank"))
    }
}

pub(super) fn filter(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let col = super::chosen(d, a, "column", |_| true)?;
    let condition = a.get("condition").cloned().unwrap_or_else(|| json!({"filled": true}));
    let (mut params, label) = criterion(&condition);
    if let Some(map) = params.as_object_mut() {
        map.insert("column".into(), json!(col.key));
    }
    let filtered = s.active().and_then(|d| d.wb.active()).is_some_and(|sh| sh.autofilter.is_some());
    let mut steps = Vec::new();
    if !filtered {
        steps.push(step("data.filter", json!({"range": d.range.a1()})));
    }
    steps.push(step("data.filterBy", params));
    let (after, _) = trial(s, &steps)?;
    let total = d.body().height();
    let shown = after.active().and_then(|x| x.wb.active()).map_or(total, |sh| {
        (d.first_row()..=d.range.end.row).filter(|r| !sh.is_row_hidden(*r)).count() as u32
    });
    let name = column_label(col);
    Ok(vec![
        Plan {
            title: L::new(format!("«{}»: {}", name.ar, label.ar), format!("“{}”: {}", name.en, label.en)),
            estimate: L::new(format!("يظهر {shown} من {total} صف، والباقي مخفي لا محذوف"), format!("Shows {shown} of {total} rows; the rest are hidden, not deleted")),
            preview: sample(&after, d.range),
            steps,
            done: L::new(format!("تمت التصفية: {shown} صف ظاهر."), format!("Filtered: {shown} rows shown.")),
        }
        .proposal(),
    ])
}

pub(super) fn dedupe(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let mut ways: Vec<(L, Option<String>)> = vec![(L::new("صفوف متطابقة بالكامل", "Rows that match entirely"), None)];
    let named = text_of(a, "column").and_then(|k| d.col(&k)).or_else(|| d.cols.first().filter(|_| d.cols.len() > 1));
    if let Some(col) = named {
        let name = column_label(col);
        ways.push((L::new(format!("تكرار في «{}» فقط", name.ar), format!("Repeats in “{}” only", name.en)), Some(col.key.clone())));
    }
    let mut out = Vec::new();
    for (title, column) in ways {
        let mut params = json!({"range": d.range.a1(), "header": d.header});
        if let (Some(map), Some(column)) = (params.as_object_mut(), column) {
            map.insert("columns".into(), json!([column]));
        }
        let steps = vec![step("data.removeDuplicates", params)];
        let (after, result) = trial(s, &steps)?;
        let removed = result.get("removed").and_then(Json::as_u64).unwrap_or(0);
        let remaining = result.get("remaining").and_then(Json::as_u64).unwrap_or(0);
        if removed == 0 {
            continue;
        }
        out.push(
            Plan {
                title,
                estimate: L::new(format!("يحذف {removed} صف ويبقى {remaining}"), format!("Removes {removed} rows, keeps {remaining}")),
                preview: sample(&after, d.range),
                steps,
                done: L::new(format!("حُذف {removed} صف مكرر."), format!("Removed {removed} duplicate rows.")),
            }
            .proposal(),
        );
    }
    if out.is_empty() {
        return Err(L::new("ما فيه صفوف مكررة.", "There are no duplicate rows."));
    }
    Ok(out)
}

pub(super) fn freeze(s: &Session) -> Result<Vec<Proposal>, L> {
    let used = s.active().and_then(|d| d.wb.active()).and_then(|sh| sh.used_range()).unwrap_or_else(|| RangeRef::cell(CellRef::new(0, 0)));
    let ways = [
        (L::new("الصف الأول (العناوين)", "Top row (headers)"), "view.freezeTopRow", json!({})),
        (L::new("العمود الأول", "First column"), "view.freezeFirstColumn", json!({})),
        (L::new("الصف الأول والعمود الأول", "Top row and first column"), "view.freezePanes", json!({"cell": "B2"})),
    ];
    Ok(ways
        .into_iter()
        .map(|(title, id, params)| {
            Plan {
                title,
                estimate: L::new("يبقى ظاهرًا أثناء التمرير", "Stays in view while you scroll"),
                preview: sample(s, used),
                steps: vec![step(id, params)],
                done: L::new("تم التثبيت.", "Frozen."),
            }
            .proposal()
        })
        .collect())
}
