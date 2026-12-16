//! What must be asked about before it is done: a change that would delete or overwrite data.
//! The steps are tried on a copy and the two workbooks compared, so no list of commands has to be
//! kept up to date.

use std::collections::{HashMap, HashSet};

use serde_json::Value as Json;
use sheetswaraq_engine::Session;
use sheetswaraq_engine::model::Workbook;
use waraq_advisor::{L, Proposal};

use super::plan::trial;

#[derive(Default)]
struct Held {
    /// Every typed value (formulas are counted apart: inserting rows rewrites their text).
    values: HashMap<String, usize>,
    formulas: usize,
    rows: usize,
    sheets: usize,
    charts: usize,
    pivots: usize,
}

fn held(wb: &Workbook) -> Held {
    let mut h = Held { sheets: wb.sheets.len(), ..Held::default() };
    for sheet in &wb.sheets {
        h.charts += sheet.charts.len();
        h.pivots += sheet.pivots.len();
        let mut rows = HashSet::new();
        for (at, cell) in sheet.cells.iter() {
            if cell.formula.is_some() {
                h.formulas += 1;
            } else if !cell.value.is_empty() {
                *h.values.entry(format!("{:?}", cell.value)).or_default() += 1;
            } else {
                continue;
            }
            rows.insert(at.row);
        }
        h.rows += rows.len();
    }
    h
}

fn rows_word(n: usize) -> String {
    match n {
        1 => "صف واحد".to_string(),
        2 => "صفّان".to_string(),
        3..=10 => format!("{n} صفوف"),
        _ => format!("{n} صفًا"),
    }
}

/// The line to ask with, when `after` holds less than `before`.
fn loss(before: &Workbook, after: &Workbook) -> Option<L> {
    let (b, a) = (held(before), held(after));
    let lost: usize = b.values.iter().map(|(k, n)| n.saturating_sub(a.values.get(k).copied().unwrap_or(0))).sum();
    let formulas = b.formulas.saturating_sub(a.formulas);
    let rows = b.rows.saturating_sub(a.rows);
    let ask = |ar: String, en: String| Some(L::new(format!("{ar} — نفّذ؟"), format!("{en} — go ahead?")));
    if a.sheets < b.sheets {
        ask("ستُحذف ورقة كاملة".to_string(), "A whole sheet will be deleted".to_string())
    } else if a.charts < b.charts {
        ask("سيُحذف المخطط".to_string(), "The chart will be deleted".to_string())
    } else if a.pivots < b.pivots {
        ask("سيُحذف الجدول المحوري".to_string(), "The PivotTable will be deleted".to_string())
    } else if rows > 0 && (lost > 0 || formulas > 0) {
        ask(format!("سيُحذف {}", rows_word(rows)), format!("{rows} row(s) will be deleted"))
    } else if lost > 0 {
        ask(format!("ستُستبدل أو تُمسح قيم {lost} خلية"), format!("{lost} value(s) will be replaced or cleared"))
    } else if formulas > 0 {
        ask(format!("ستتحول {formulas} معادلة إلى قيم ثابتة"), format!("{formulas} formula(s) will become fixed values"))
    } else {
        None
    }
}

pub(super) fn confirm(session: &Session, proposal: &Proposal) -> Option<L> {
    let steps = proposal.payload.get("steps").and_then(Json::as_array)?;
    let (after, _) = trial(session, steps).ok()?;
    loss(&session.active()?.wb, &after.active()?.wb)
}
