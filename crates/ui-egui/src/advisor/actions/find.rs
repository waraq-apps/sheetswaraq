//! «دالة البحث»: a box to type in, and the matching value beside it (XLOOKUP).

use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, RangeRef};
use sheetswaraq_engine::display;
use waraq_advisor::{Answers, L, Proposal, Question};

use super::super::data::{self, Data, sample};
use super::super::plan::{Plan, step, trial};
use super::{ask_column, chosen, column_label, text_of};

pub(super) fn question(d: &Data, a: &Answers) -> Option<Question> {
    let key = ask_column(d, a, "key", L::new("تبحث بأي عمود؟", "Search by which column?"), |_| true);
    key.or_else(|| {
        let taken = text_of(a, "key");
        ask_column(d, a, "result", L::new("وأرجّع لك أي عمود؟", "And return which column?"), |c| Some(&c.key) != taken.as_ref())
    })
}

pub(super) fn proposals(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    if d.cols.len() < 2 {
        return Err(L::new("البحث يحتاج عمودين على الأقل: واحد تبحث فيه وواحد ترجع منه.", "A lookup needs two columns: one to search, one to return."));
    }
    let key = chosen(d, a, "key", |_| true)?;
    let result = chosen(d, a, "result", |c| c.key != key.key)?;
    let doc = s.active().ok_or_else(data::no_data)?;
    let sheet = doc.wb.active().ok_or_else(data::no_data)?;
    // Two free columns to the right of the data, with a gap before them.
    let free = |col: u32| (d.range.start.row..=d.range.end.row).all(|r| sheet.value(CellRef::new(r, col)).is_empty());
    let first = (d.range.end.col + 2..d.range.end.col + 30).find(|c| free(*c) && free(*c + 1)).ok_or_else(data::no_data)?;
    let head = d.range.start.row;
    let row = head + 1;
    let (box_, answer) = (CellRef::new(row, first), CellRef::new(row, first + 1));
    let example = display::cell_text(&doc.wb, sheet, CellRef::new(d.first_row(), key.index));
    let formula = format!("=XLOOKUP({},{},{},\"غير موجود\")", box_.a1(), d.body_of(key).a1(), d.body_of(result).a1());
    let (from, to) = (column_label(key), column_label(result));
    let steps = vec![
        step("cell.set", serde_json::json!({"cell": CellRef::new(head, first).a1(), "input": format!("ابحث عن {}", from.ar)})),
        step("cell.set", serde_json::json!({"cell": CellRef::new(head, first + 1).a1(), "input": to.ar.clone()})),
        step("cell.set", serde_json::json!({"cell": box_.a1(), "input": example})),
        step("cell.set", serde_json::json!({"cell": answer.a1(), "input": formula})),
    ];
    let (after, _) = trial(s, &steps)?;
    let (typed, shown) = (box_.a1(), answer.a1());
    Ok(vec![
        Plan {
            title: L::new(format!("مربع بحث: «{}» ← «{}»", from.ar, to.ar), format!("Search box: “{}” → “{}”", from.en, to.en)),
            estimate: L::new(format!("تكتب في {typed} وتظهر النتيجة في {shown}"), format!("Type in {typed}, the result shows in {shown}")),
            preview: sample(&after, RangeRef::new(CellRef::new(head, first), answer)),
            steps,
            done: L::new(format!("اكتب في {typed} ما تبحث عنه، والنتيجة في {shown}."), format!("Type what you look for in {typed}; the result is in {shown}.")),
        }
        .proposal(),
    ])
}
