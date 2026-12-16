//! Each catalogue action: what it asks and what it proposes.

mod arrange;
mod edit;
mod file;
mod present;

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use waraq_advisor::{Answers, Choice, L, Proposal, Question, Slots};

use super::data::{self, Col, Data, Kind};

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
    (choices.len() != 1).then(|| Question { param, text, choices, free: None })
}

/// The answered column, or the only one that fits.
pub(super) fn chosen<'a>(d: &'a Data, a: &Answers, param: &str, fits: impl Fn(&Col) -> bool) -> Result<&'a Col, L> {
    match text_of(a, param) {
        Some(key) => d.col(&key),
        None => d.cols.iter().find(|c| fits(c)),
    }
    .ok_or_else(data::no_data)
}

/// What the sentence already said, in this action's terms.
pub(super) fn prefill(s: &Session, action: &str, slots: &Slots) -> Answers {
    let mut a = Answers::new();
    let col = data::read(s).ok().and_then(|d| slots.column.as_ref().and_then(|k| d.col(k).cloned()));
    let has = |words: &[&str]| slots.words.iter().any(|w| words.contains(&w.as_str()));
    let mut set = |name: &str, value: Json| {
        a.insert(name.to_string(), value);
    };
    if let Some(col) = &col {
        let number = col.kind == Kind::Number;
        let name = match action {
            "sort" | "filter" | "dedupe" => Some("column"),
            "colors" | "numfmt" => number.then_some("column"),
            "datefmt" => (col.kind == Kind::Date).then_some("column"),
            "split" => (col.kind == Kind::Text).then_some("column"),
            "pivot" => Some(if number { "value" } else { "group" }),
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

pub(super) fn question(s: &mut Session, action: &str, a: &Answers) -> Result<Option<Question>, L> {
    match action {
        "pdf" | "freeze" => return Ok(None),
        "shrink" => return file::shrink_question(s, a),
        _ => {}
    }
    let d = data::read(s)?;
    match action {
        "sort" => Ok(arrange::sort_question(&d, a)),
        "filter" => arrange::filter_question(s, &d, a),
        "pivot" => present::pivot_question(&d, a),
        "colors" => Ok(present::colors_question(&d, a)),
        "split" => edit::split_question(s, &d, a),
        "merge" => edit::merge_question(&d, a),
        "numfmt" => edit::number_question(&d, a),
        "datefmt" => edit::date_question(&d, a),
        _ => Ok(None),
    }
}

pub(super) fn proposals(s: &mut Session, action: &str, a: &Answers) -> Result<Vec<Proposal>, L> {
    match action {
        "pdf" => return file::pdf(s),
        "freeze" => return arrange::freeze(s),
        "shrink" => return file::shrink(s, a),
        _ => {}
    }
    let d = data::read(s)?;
    match action {
        "sort" => arrange::sort(s, &d, a),
        "filter" => arrange::filter(s, &d, a),
        "dedupe" => arrange::dedupe(s, &d, a),
        "table" => present::table(s, &d),
        "chart" => present::chart(s, &d, a),
        "pivot" => present::pivot(s, &d, a),
        "colors" => present::colors(s, &d, a),
        "split" => edit::split(s, &d, a),
        "merge" => edit::merge(s, &d, a),
        "numfmt" => edit::number_format(s, &d, a),
        "datefmt" => edit::date_format(s, &d, a),
        "totals" => edit::totals(s, &d),
        "autofit" => edit::autofit(s, &d),
        "clear" => edit::clear(s, &d),
        other => Err(super::plan::failed(other)),
    }
}
