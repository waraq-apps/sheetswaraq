//! Follow-ups on what was just made: a chart or a PivotTable.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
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
