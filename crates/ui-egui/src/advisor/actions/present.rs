//! Table, chart, pivot summary, conditional colours.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use waraq_advisor::{Answers, Choice, L, Proposal, Question};

use super::super::data::{Data, Kind, sample};
use super::super::plan::{Plan, failed, step, trial};
use super::{ask_column, column_label, text_of};

pub(super) fn table(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let styles = [
        (L::new("أزرق، صفوف مظلّلة", "Blue, banded rows"), "TableStyleMedium2"),
        (L::new("أخضر، صفوف مظلّلة", "Green, banded rows"), "TableStyleMedium7"),
        (L::new("بسيط بخطوط خفيفة", "Plain, light lines"), "TableStyleLight1"),
    ];
    styles
        .into_iter()
        .map(|(title, style)| {
            let steps = vec![step("home.formatAsTable", json!({"range": d.range.a1(), "style": style, "header": d.header}))];
            trial(s, &steps)?;
            Ok(Plan {
                title,
                estimate: L::new(format!("جدول على {} بأزرار تصفية", d.range.a1()), format!("A table over {} with filter buttons", d.range.a1())),
                preview: sample(s, d.range),
                steps,
                done: L::new("صار جدولًا.", "Formatted as a table."),
            }
            .proposal())
        })
        .collect()
}

fn chart_name(kind: &str, sub: &str) -> L {
    match (kind, sub) {
        ("column", "stacked") => L::new("أعمدة مكدّسة", "Stacked columns"),
        ("column", _) => L::new("أعمدة", "Columns"),
        ("bar", _) => L::new("أشرطة أفقية", "Bars"),
        ("line", "markers") => L::new("خطي بنقاط", "Line with markers"),
        ("line", _) => L::new("خطي", "Line"),
        ("pie", _) => L::new("دائري", "Pie"),
        ("doughnut", _) => L::new("حلقي", "Doughnut"),
        ("area", _) => L::new("مساحي", "Area"),
        ("scatter", _) => L::new("نقاط مبعثرة", "Scatter"),
        _ => L::same(kind),
    }
}

pub(super) fn chart(s: &mut Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let found = s.execute("insert.chartRecommendations", json!({"range": d.range.a1()})).map_err(|e| failed(&e.to_string()))?;
    let mut kinds: Vec<(String, String)> = found
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| (c["type"].as_str().unwrap_or_default().to_string(), c["subtype"].as_str().unwrap_or_default().to_string()))
        .collect();
    // A kind named in the request comes first, whether or not it was recommended.
    if let Some(wanted) = text_of(a, "type") {
        match kinds.iter().position(|(k, _)| *k == wanted) {
            Some(i) => {
                let k = kinds.remove(i);
                kinds.insert(0, k);
            }
            None => kinds.insert(0, (wanted, String::new())),
        }
    }
    kinds
        .into_iter()
        .take(3)
        .enumerate()
        .map(|(i, (kind, sub))| {
            let mut params = json!({"range": d.range.a1(), "type": kind});
            if let (Some(map), false) = (params.as_object_mut(), sub.is_empty()) {
                map.insert("subtype".into(), json!(sub));
            }
            let steps = vec![step("insert.chart", params)];
            trial(s, &steps)?;
            Ok(Plan {
                title: chart_name(&kind, &sub),
                estimate: if i == 0 {
                    L::new("الأنسب لشكل بياناتك", "Suits your data best")
                } else {
                    L::new(format!("من {}", d.range.a1()), format!("From {}", d.range.a1()))
                },
                preview: sample(s, d.range),
                steps,
                done: L::new("أُضيف المخطط.", "Chart added."),
            }
            .proposal())
        })
        .collect()
}

pub(super) fn pivot_question(d: &Data, a: &Answers) -> Result<Option<Question>, L> {
    let numbers = d.cols.iter().filter(|c| c.kind == Kind::Number).count();
    if !d.header || numbers == 0 || numbers == d.cols.len() {
        return Err(L::new("الملخص يحتاج صف عناوين وعمود أسماء وعمود أرقام.", "A summary needs a header row, a text column and a number column."));
    }
    Ok(ask_column(d, a, "group", L::new("ألخّص لكل أي عمود؟", "Summarise for each what?"), |c| c.kind != Kind::Number)
        .or_else(|| ask_column(d, a, "value", L::new("وأجمع أي رقم؟", "Of which number?"), |c| c.kind == Kind::Number)))
}

pub(super) fn pivot(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let group = super::chosen(d, a, "group", |c| c.kind != Kind::Number)?;
    let value = super::chosen(d, a, "value", |c| c.kind == Kind::Number)?;
    let (g, v) = (column_label(group), column_label(value));
    let ways = [("sum", "المجموع", "Sum"), ("average", "المتوسط", "Average"), ("count", "العدد", "Count")];
    ways.into_iter()
        .map(|(func, ar, en)| {
            let params = json!({"source": d.range.a1(), "rows": [group.name], "values": [{"field": value.name, "func": func}]});
            let steps = vec![step("insert.pivotTable", params)];
            let (after, _) = trial(s, &steps)?;
            // The report goes on a new sheet, which becomes the active one.
            let report = after.active().and_then(|x| x.wb.active()).and_then(|sh| sh.used_range());
            Ok(Plan {
                title: L::new(format!("{ar} «{}» لكل «{}»", v.ar, g.ar), format!("{en} of “{}” per “{}”", v.en, g.en)),
                estimate: L::new("في ورقة جديدة، وبياناتك كما هي", "On a new sheet; your data stays as it is"),
                preview: report.and_then(|r| sample(&after, r)),
                steps,
                done: L::new("أُنشئ الملخص في ورقة جديدة.", "Summary created on a new sheet."),
            }
            .proposal())
        })
        .collect()
}

pub(super) fn colors_question(d: &Data, a: &Answers) -> Option<Question> {
    let mut q = ask_column(d, a, "column", L::new("ألوّن أي عمود؟", "Colour which column?"), |c| c.kind == Kind::Number)?;
    // Without a number column every column can still have its repeats marked.
    if q.choices.is_empty() {
        q.choices = d.cols.iter().map(|c| Choice::new(c.key.clone(), column_label(c))).collect();
    }
    Some(q)
}

pub(super) fn colors(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let col = match text_of(a, "column").and_then(|k| d.col(&k)) {
        Some(c) => c,
        None => d.cols.iter().find(|c| c.kind == Kind::Number).or_else(|| d.cols.first()).ok_or_else(super::super::data::no_data)?,
    };
    let range = d.body_of(col);
    let rules: Vec<(L, L, Json)> = if col.kind == Kind::Number {
        vec![
            (L::new("تدرّج ألوان", "Colour scale"), L::new("أحمر للأقل وأخضر للأكبر", "Red for low, green for high"),
                json!({"type": "colorScale", "colors": ["#F8696B", "#FFEB84", "#63BE7B"]})),
            (L::new("أشرطة داخل الخلايا", "Data bars"), L::new("طول الشريط بقدر الرقم", "Bar length follows the number"),
                json!({"type": "dataBar", "color": "#63BE7B"})),
            (L::new("أعلى 10", "Top 10"), L::new("تظليل أخضر لأكبر عشرة", "Green fill on the ten largest"),
                json!({"type": "top10", "rank": 10, "style": {"fill": "#C6EFCE"}})),
        ]
    } else {
        vec![
            (L::new("ميّز المكرر", "Mark repeats"), L::new("تظليل أحمر للقيم المكررة", "Red fill on repeated values"),
                json!({"type": "duplicate", "style": {"fill": "#FFC7CE"}})),
            (L::new("ميّز الفريد", "Mark unique values"), L::new("تظليل أخضر لما ظهر مرة", "Green fill on values seen once"),
                json!({"type": "unique", "style": {"fill": "#C6EFCE"}})),
        ]
    };
    rules
        .into_iter()
        .map(|(title, estimate, rule)| {
            let steps = vec![step("home.conditionalFormat", json!({"range": range.a1(), "rule": rule}))];
            trial(s, &steps)?;
            let preview = sample(s, d.range);
            Ok(Plan { title, estimate, preview, steps, done: L::new("تم التلوين.", "Coloured.") }.proposal())
        })
        .collect()
}
