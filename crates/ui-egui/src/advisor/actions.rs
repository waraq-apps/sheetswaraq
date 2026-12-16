//! Each catalogue action: what it asks and what it proposes. The actions that need code are here;
//! the rest are described by the catalogue and run by `generic`.

mod arrange;
mod edit;
mod file;
mod find;
mod object;
mod present;
mod summary;
mod values;

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use waraq_advisor::{ActionDef, Answers, Choice, L, Proposal, Question, Slots};

use super::data::{self, Col, Data, Kind};
use super::{generic, plan};

pub(super) fn text_of(a: &Answers, name: &str) -> Option<String> {
    a.get(name).and_then(Json::as_str).map(str::to_string)
}

pub(super) fn column_label(c: &Col) -> L {
    if c.name == format!("العمود {}", c.key) { L::new(c.name.clone(), format!("Column {}", c.key)) } else { L::same(c.name.clone()) }
}

/// Asks which column, unless it is known or only one fits.
pub(super) fn ask_column(d: &Data, a: &Answers, param: &'static str, text: L, fits: impl Fn(&Col) -> bool) -> Option<Question> {
    if a.contains_key(param) {
        return None;
    }
    let choices: Vec<Choice> = d.cols.iter().filter(|c| fits(c)).map(|c| Choice::new(c.key.clone(), column_label(c))).collect();
    (choices.len() != 1).then(|| Question { param: param.into(), text, choices, free: None })
}

/// The answered column, or the only one that fits.
pub(super) fn chosen<'a>(d: &'a Data, a: &Answers, param: &str, fits: impl Fn(&Col) -> bool) -> Result<&'a Col, L> {
    match text_of(a, param) {
        Some(key) => d.col(&key),
        None => d.cols.iter().find(|c| fits(c)),
    }
    .ok_or_else(data::no_data)
}

fn builtin(action: &ActionDef) -> Option<&str> {
    action.run.get("builtin").and_then(Json::as_str)
}

/// What the sentence already said, in this action's terms.
pub(super) fn prefill(s: &Session, action: &ActionDef, slots: &Slots) -> Answers {
    match builtin(action) {
        Some(name) => {
            let mut a = prefill_builtin(s, name, slots);
            // «ترتيب حسب التاريخ» has already said which column.
            if action.id == "sort_by_date"
                && !a.contains_key("column")
                && let Some(col) = data::read(s).ok().and_then(|d| d.cols.iter().find(|c| c.kind == Kind::Date).map(|c| c.key.clone()))
            {
                a.insert("column".to_string(), json!(col));
            }
            a
        }
        None => generic::prefill(s, action, slots),
    }
}

fn prefill_builtin(s: &Session, action: &str, slots: &Slots) -> Answers {
    let mut a = Answers::new();
    let d = data::read(s).ok();
    let col = d.as_ref().and_then(|d| slots.column.as_ref().and_then(|k| d.col(k).cloned()));
    let has = |words: &[&str]| slots.words.iter().any(|w| words.contains(&w.as_str()));
    let mut set = |name: &str, value: Json| {
        a.insert(name.to_string(), value);
    };
    // «لخّص المبلغ حسب العميل» names both: the number is added up, the other is what it is grouped by.
    if matches!(action, "pivot" | "summary" | "subtotals") {
        for c in slots.columns.iter().filter_map(|k| d.as_ref().and_then(|d| d.col(k))) {
            let name = if c.kind == Kind::Number { "value" } else { "group" };
            set(name, json!(c.key));
        }
    } else if let Some(col) = &col {
        let number = col.kind == Kind::Number;
        let name = match action {
            "sort" | "filter" | "dedupe" => Some("column"),
            "colors" | "numfmt" => number.then_some("column"),
            "datefmt" => (col.kind == Kind::Date).then_some("column"),
            "split" => (col.kind == Kind::Text).then_some("column"),
            "tafqit" | "vatColumns" => number.then_some("column"),
            "merge" => Some("first"),
            _ => None,
        };
        if let Some(name) = name {
            set(name, json!(col.key));
        }
    }
    match action {
        "sort" => {
            if let Some(descending) = slots.descending {
                set("descending", json!(descending));
            }
        }
        "filter" => {
            if let Some(n) = slots.number {
                if has(&["اكبر", "اكثر", "فوق", "اعلي", "over", "above", "greater"]) {
                    set("condition", json!({"gt": n}));
                } else if has(&["اقل", "اصغر", "تحت", "under", "below", "less"]) {
                    set("condition", json!({"lt": n}));
                }
            }
        }
        "chart" => {
            let kinds: [(&[&str], &str); 3] = [(&["دائري", "pie"], "pie"), (&["اعمده", "column", "bar"], "column"), (&["خطي", "line"], "line")];
            if let Some((_, kind)) = kinds.iter().find(|(words, _)| has(words)) {
                set("type", json!(kind));
            }
        }
        "shrink" => {
            if let Some(bytes) = slots.size_bytes {
                set("target", json!(bytes));
            }
        }
        _ => {}
    }
    a
}

pub(super) fn question(s: &mut Session, action: &ActionDef, a: &Answers) -> Result<Option<Question>, L> {
    let Some(name) = builtin(action) else { return generic::question(s, action, a) };
    match name {
        "pdf" | "freeze" | "lookup" | "chartsheet" | "chartstyle" | "chartcolor" => return Ok(None),
        "pivotfield" => return object::field_question(s, a),
        "shrink" => return file::shrink_question(s, a),
        _ => {}
    }
    let d = data::read(s)?;
    match name {
        "sort" => Ok(arrange::sort_question(&d, a)),
        "find" => Ok(find::question(&d, a)),
        "filter" => arrange::filter_question(s, &d, a),
        "pivot" | "summary" | "subtotals" => present::pivot_question(&d, a),
        "colors" => Ok(present::colors_question(&d, a)),
        "split" => edit::split_question(s, &d, a),
        "merge" => edit::merge_question(&d, a),
        "numfmt" => edit::number_question(&d, a),
        "datefmt" => edit::date_question(&d, a),
        "tafqit" | "vatColumns" => Ok(ask_column(&d, a, "column", L::new("أي عمود المبلغ؟", "Which amount column?"), |c| c.kind == Kind::Number)),
        _ => Ok(None),
    }
}

fn built(s: &mut Session, name: &str, a: &Answers) -> Result<Vec<Proposal>, L> {
    match name {
        "pdf" => return file::pdf(s),
        "freeze" => return arrange::freeze(s),
        "shrink" => return file::shrink(s, a),
        "chartsheet" => return object::chart_to_new_sheet(s),
        "chartstyle" => return object::next_style(s, a),
        "chartcolor" => return object::next_colors(s, a),
        "pivotfield" => return object::add_field(s, a),
        "lookup" => {
            let payload = json!({"dialog": "insertFunction", "params": {}, "done_ar": "فتحت لك نافذة الدوال.", "done_en": "Opened the function window.", "undoable": false});
            let how = L::new("اختر XLOOKUP: القيمة، ثم عمود البحث، ثم عمود النتيجة", "Pick XLOOKUP: the value, the lookup column, then the result column");
            return Ok(vec![Proposal { title: L::new("دالة XLOOKUP", "XLOOKUP function"), estimate: how, preview: None, payload }]);
        }
        _ => {}
    }
    let d = data::read(s)?;
    match name {
        "sort" => arrange::sort(s, &d, a),
        "find" => find::proposals(s, &d, a),
        "filter" => arrange::filter(s, &d, a),
        "dedupe" => arrange::dedupe(s, &d, a),
        "table" => present::table(s, &d),
        "chart" => present::chart(s, &d, a),
        "pivot" | "summary" | "subtotals" => summary::proposals(s, &d, a, name),
        "colors" => present::colors(s, &d, a),
        "split" => edit::split(s, &d, a),
        "merge" => edit::merge(s, &d, a),
        "numfmt" => edit::number_format(s, &d, a),
        "datefmt" => edit::date_format(s, &d, a),
        "totals" => edit::totals(s, &d),
        "autofit" => edit::autofit(s, &d),
        "clear" => edit::clear(s, &d),
        other => values::run(s, &d, a, other).unwrap_or_else(|| Err(plan::failed(other))),
    }
}

/// Numbers typed as text in the data: they are left out of sums and sort wrongly.
fn text_numbers(s: &Session, action: &ActionDef) -> Option<(usize, Vec<Json>)> {
    let computes = action.run.get("formula").is_some() || matches!(builtin(action), Some("sort" | "summary" | "subtotals" | "pivot" | "totals"));
    let d = computes.then(|| data::read(s).ok()).flatten()?;
    let (count, steps) = values::number_fixes(s, d.body());
    (count > 0).then_some((count, steps))
}

pub(super) fn proposals(s: &mut Session, action: &ActionDef, a: &Answers) -> Result<Vec<Proposal>, L> {
    let mut out = match builtin(action) {
        Some(name) => built(s, name, a)?,
        None => generic::proposals(s, action, a)?,
    };
    if let Some((count, steps)) = text_numbers(s, action) {
        let payload = json!({"steps": steps, "done_ar": "صلّحت الأرقام؛ اطلب طلبك مرة ثانية.", "done_en": "Numbers fixed; ask again.", "undoable": true});
        let title = L::new("صلّح الأرقام المكتوبة كنص أولًا", "Fix numbers typed as text first");
        let estimate = L::new(format!("{count} خلية"), format!("{count} cells"));
        out.truncate(2);
        out.push(Proposal { title, estimate, preview: None, payload });
    }
    Ok(out)
}

/// What the advisor says above the proposals, when it has something to say.
pub(super) fn lead(s: &Session, action: &ActionDef, a: &Answers) -> Option<L> {
    if let Some((count, _)) = text_numbers(s, action) {
        return Some(L::new(
            format!("انتبه: {count} رقم مكتوب كنص ولن يُحسب. كيف تبغاه؟"),
            format!("Note: {count} numbers are typed as text and won't be counted. How do you want it?"),
        ));
    }
    match builtin(action) {
        Some("summary" | "subtotals" | "pivot") => summary::lead(s, &data::read(s).ok()?, a),
        _ => None,
    }
}
