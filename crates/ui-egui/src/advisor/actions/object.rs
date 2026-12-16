//! Follow-ups on what was just made: a chart or a PivotTable.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::model::ChartKind;
use waraq_advisor::{Answers, Choice, L, Proposal, Question};

use super::super::data;
use super::super::plan::{Plan, failed, step, trial};
use super::text_of;

/// Moves the last chart of this sheet to a sheet of its own, and goes there.
pub(super) fn chart_to_new_sheet(s: &Session) -> Result<Vec<Proposal>, L> {
    let doc = s.active().ok_or_else(data::no_data)?;
    let sheet = doc.wb.active().ok_or_else(data::no_data)?;
    if sheet.charts.is_empty() {
        return Err(L::new("ما فيه مخطط في هذي الورقة.", "There is no chart on this sheet."));
    }
    let name = (1..100).map(|n| format!("مخطط {n}")).find(|n| doc.wb.sheet_index(n).is_none()).ok_or_else(data::no_data)?;
    let steps = vec![
        step("home.insertSheet", json!({"name": name})),
        step("sheet.activate", json!({"sheet": sheet.name})),
        step("chart.move", json!({"sheet": name, "at": "B2"})),
        step("sheet.activate", json!({"sheet": name})),
    ];
    trial(s, &steps)?;
    let done = L::new(format!("نقلت المخطط إلى ورقة «{name}»."), format!("Moved the chart to the sheet “{name}”."));
    Ok(vec![Plan { title: L::new("ورقة جديدة للمخطط", "A sheet for the chart"), estimate: L::same(name), preview: None, steps, done }.proposal()])
}

/// The source fields of the PivotTable the cursor is in that are not used yet.
fn unused_fields(s: &mut Session) -> Result<Vec<String>, L> {
    let found = s.execute("pivot.fields", json!({})).map_err(|e| failed(&e.to_string()))?;
    let free = |f: &&Json| f["areas"].as_array().is_none_or(Vec::is_empty);
    let names: Vec<String> = found["fields"].as_array().into_iter().flatten().filter(free).filter_map(|f| f["name"].as_str().map(str::to_string)).collect();
    if names.is_empty() {
        return Err(L::new("كل الأعمدة مستخدمة في الجدول المحوري.", "Every column is already in the PivotTable."));
    }
    Ok(names)
}

pub(super) fn field_question(s: &mut Session, a: &Answers) -> Result<Option<Question>, L> {
    if a.contains_key("field") {
        return Ok(None);
    }
    let names = unused_fields(s)?;
    if names.len() == 1 {
        return Ok(None);
    }
    let choices = names.into_iter().map(|n| Choice::new(n.clone(), L::same(n))).collect();
    Ok(Some(Question { param: "field".into(), text: L::new("أي حقل أضيف؟", "Which field?"), choices, free: None }))
}

pub(super) fn add_field(s: &mut Session, a: &Answers) -> Result<Vec<Proposal>, L> {
    let field = match text_of(a, "field") {
        Some(f) => f,
        None => unused_fields(s)?.into_iter().next().ok_or_else(data::no_data)?,
    };
    let ways = [("rows", "في الصفوف", "As rows"), ("columns", "في الأعمدة", "As columns")];
    let out = ways.iter().map(|(area, ar, en)| {
        let steps = vec![step("pivot.addField", json!({"field": field, "area": area}))];
        let done = L::new(format!("أضفت «{field}» {ar}."), format!("Added “{field}”."));
        Plan { title: L::new(*ar, *en), estimate: L::same(field.clone()), preview: None, steps, done }.proposal()
    });
    Ok(out.collect())
}

/// The chart an action is about: the one asked for (the selected one), else the newest.
fn chart_of<'a>(s: &'a Session, a: &Answers) -> Result<&'a sheetswaraq_engine::model::Chart, L> {
    let sheet = s.active().and_then(|d| d.wb.active()).ok_or_else(data::no_data)?;
    let asked = a.get("chart").and_then(Json::as_u64);
    sheet
        .charts
        .iter()
        .find(|c| Some(u64::from(c.id)) == asked)
        .or_else(|| sheet.charts.last())
        .ok_or_else(|| L::new("ما فيه مخطط في هذي الورقة.", "There is no chart on this sheet."))
}

/// The looks «نمط آخر» goes through: style number (which remembers the look showing), legend,
/// data labels, gridlines, colours. Most style numbers draw alike, so the rest is what shows.
const LOOKS: [(u32, &str, bool, bool, &str); 6] = [
    (2, "right", false, true, "colorful"),
    (3, "top", true, false, "colorful"),
    (4, "bottom", false, true, "monochrome"),
    (5, "right", true, false, "accent2"),
    (6, "bottom", true, false, "accent6"),
    (9, "top", false, true, "colorful"),
];

/// «نمط آخر»: the next look, and the two after it to swap to.
pub(super) fn next_style(s: &Session, a: &Answers) -> Result<Vec<Proposal>, L> {
    let chart = chart_of(s, a)?;
    let showing = LOOKS.iter().position(|look| look.0 == chart.style).unwrap_or(0);
    Ok((1..=3)
        .map(|n| {
            let k = (showing + n) % LOOKS.len();
            let (style, legend, labels, grid, palette) = LOOKS[k];
            let title = L::new(format!("النمط {}", k + 1), format!("Style {}", k + 1));
            let payload = json!({
                "steps": [
                    step("chart.set", json!({"chart": chart.id, "style": style, "legend": legend, "dataLabels": labels, "gridlines": grid})),
                    step("chart.changeColors", json!({"chart": chart.id, "palette": palette})),
                ],
                "done_ar": format!("غيّرت نمط المخطط إلى النمط {}.", k + 1),
                "done_en": format!("Changed the chart to style {}.", k + 1),
                "undoable": true,
            });
            Proposal { title: title.clone(), estimate: title, preview: None, payload }
        })
        .collect())
}

const PALETTES: [(&str, &str, &str); 5] = [
    ("colorful", "ملوّنة", "Colourful"),
    ("monochrome", "لون واحد", "One colour"),
    ("accent2", "تدرج برتقالي", "Second accent"),
    ("accent4", "تدرج ذهبي", "Fourth accent"),
    ("accent6", "تدرج أخضر", "Sixth accent"),
];

/// «غير اللون»: the palette after the one the chart shows now, and the others to swap to.
pub(super) fn next_colors(s: &Session, a: &Answers) -> Result<Vec<Proposal>, L> {
    let chart = chart_of(s, a)?;
    // Slices and tiles take their colours from the style alone: coloured or grey.
    if matches!(chart.kind, ChartKind::Pie | ChartKind::Doughnut | ChartKind::Funnel | ChartKind::Treemap | ChartKind::Sunburst) {
        let (style, ar, en) = if chart.style == 9 { (2, "ملوّنة", "Colourful") } else { (9, "رمادية", "Grey") };
        let payload = json!({
            "steps": [step("chart.set", json!({"chart": chart.id, "style": style}))],
            "done_ar": "غيّرت ألوان المخطط.",
            "done_en": "Changed the chart's colours.",
            "undoable": true,
        });
        return Ok(vec![Proposal { title: L::new(ar, en), estimate: L::new(ar, en), preview: None, payload }]);
    }
    let change = |palette: &str| step("chart.changeColors", json!({"chart": chart.id, "palette": palette}));
    // The palette that changes nothing is the one showing.
    let showing = PALETTES.iter().position(|(palette, ..)| {
        trial(s, &[change(palette)]).is_ok_and(|(copy, _)| {
            copy.active().and_then(|d| d.wb.active()).and_then(|sh| sh.charts.iter().find(|c| c.id == chart.id)).is_some_and(|c| c.series == chart.series)
        })
    });
    let first = showing.map_or(1, |i| i + 1);
    Ok((0..3)
        .map(|n| {
            let (palette, ar, en) = PALETTES[(first + n) % PALETTES.len()];
            let payload = json!({
                "steps": [change(palette)],
                "done_ar": "غيّرت ألوان المخطط.",
                "done_en": "Changed the chart's colours.",
                "undoable": true,
            });
            Proposal { title: L::new(ar, en), estimate: L::new(ar, en), preview: None, payload }
        })
        .collect())
}
