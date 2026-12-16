//! The actions the catalogue describes as data: commands, choices between commands, a formula in a
//! new column, or a window of the app.

use serde_json::{Map, Value as Json, json};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, RangeRef, Value, col_to_letters};
use waraq_advisor::{ActionDef, Answers, COLORS, Choice, Free, L, Proposal, Question, Slots};

use super::actions::column_label;
use super::data::{self, Col, Data, Kind, sample};
use super::plan::{Plan, failed, step, trial};

/// Commands that are not tried on a copy and can't be grouped into one undo: they touch files,
/// windows, the view or the history itself.
fn direct(command: &str) -> bool {
    ["file.", "ui.", "app.", "window.", "view.zoom", "view.theme", "view.darkMode"].iter().any(|p| command.starts_with(p))
        || matches!(command, "edit.undo" | "edit.redo" | "edit.copy" | "edit.cut" | "edit.goTo" | "edit.find" | "data.getData" | "data.dataTable" | "data.scenarioManager")
}

fn params(action: &ActionDef) -> Vec<&Json> {
    action.run.get("params").and_then(Json::as_array).map(|a| a.iter().collect()).unwrap_or_default()
}

fn name_of(p: &Json) -> &str {
    p["n"].as_str().unwrap_or_default()
}

fn label(v: &Json) -> L {
    L::new(v["ar"].as_str().unwrap_or_default(), v["en"].as_str().unwrap_or_default())
}

/// The columns a column parameter accepts, leaving out those other parameters already took.
fn candidates<'a>(d: &'a Data, action: &ActionDef, p: &Json, a: &Answers) -> Vec<&'a Col> {
    let taken: Vec<&str> = params(action)
        .iter()
        .filter(|q| q["type"] == "column" && name_of(q) != name_of(p))
        .filter_map(|q| a.get(name_of(q)).and_then(Json::as_str))
        .collect();
    let free = || d.cols.iter().filter(|c| !taken.contains(&c.key.as_str()));
    let kind = match p["kind"].as_str() {
        Some("number") => Some(Kind::Number),
        Some("date") => Some(Kind::Date),
        Some("text") => Some(Kind::Text),
        _ => None,
    };
    let fitting: Vec<&Col> = free().filter(|c| kind.is_none_or(|k| c.kind == k)).collect();
    // No column of that kind: let the user point at one anyway.
    if fitting.is_empty() { free().collect() } else { fitting }
}

/// The answers the sentence already gave, matched to this action's parameters.
pub(super) fn prefill(s: &Session, action: &ActionDef, slots: &Slots) -> Answers {
    let mut a = Answers::new();
    let d = data::read(s).ok();
    let mut columns = slots.columns.clone();
    if let (true, Some(one)) = (columns.is_empty(), &slots.column) {
        columns.push(one.clone());
    }
    let mut numbers = slots.numbers.iter();
    for p in params(action) {
        let name = name_of(p).to_string();
        let found = match p["type"].as_str() {
            Some("column") => d.as_ref().and_then(|d| {
                let fits = candidates(d, action, p, &a);
                let at = columns.iter().position(|k| fits.iter().any(|c| c.key == *k))?;
                Some(json!(columns.remove(at)))
            }),
            Some("number") => numbers.next().map(|n| json!(n)),
            Some("color") => slots.color.map(|c| json!(c)),
            Some("text") => slots.quoted.clone().map(Json::from),
            _ => None,
        };
        if let Some(v) = found {
            a.insert(name, v);
        }
    }
    a
}

pub(super) fn question(s: &Session, action: &ActionDef, a: &Answers) -> Result<Option<Question>, L> {
    let mut a = a.clone();
    for p in params(action) {
        let name = name_of(p).to_string();
        if a.contains_key(&name) {
            continue;
        }
        let text = label(&p["ask"]);
        let preset = || -> Vec<Choice> {
            p["choices"].as_array().into_iter().flatten().map(|c| Choice::new(c["value"].clone(), label(&c["label"]))).collect()
        };
        let (choices, free) = match p["type"].as_str() {
            Some("column") => {
                let d = data::read(s)?;
                let fits = candidates(&d, action, p, &a);
                // One column fits: nothing to ask.
                if let [only] = fits.as_slice() {
                    a.insert(name, json!(only.key));
                    continue;
                }
                (fits.iter().map(|c| Choice::new(c.key.clone(), column_label(c))).collect(), None)
            }
            Some("number") => (preset(), Some(Free::Number)),
            Some("color") => (COLORS.iter().map(|c| Choice::new(c.0, L::new(c.1, c.2))).collect(), None),
            Some("choice") => (preset(), None),
            _ => (preset(), Some(Free::Text)),
        };
        return Ok(Some(Question { param: name, text, choices, free }));
    }
    Ok(None)
}

/// The values the catalogue's `{…}` placeholders stand for.
pub(super) struct Context<'a> {
    data: Option<Data>,
    session: &'a Session,
    answers: Answers,
}

fn plain_number(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", n as i64) } else { n.to_string() }
}

/// Today (UTC) as yyyy-mm-dd.
fn today() -> String {
    let days = (crate::clock::now_ms() / 86_400_000.0) as i64;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn show(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        Json::Number(n) => n.as_f64().map_or_else(|| n.to_string(), plain_number),
        other => other.to_string(),
    }
}

impl<'a> Context<'a> {
    pub(super) fn new(session: &'a Session, action: &ActionDef, a: &Answers) -> Context<'a> {
        let data = data::read(session).ok();
        let mut answers = a.clone();
        // A column left unasked because only one fits.
        if let Some(d) = &data {
            for p in params(action) {
                if p["type"] == "column" && !answers.contains_key(name_of(p)) {
                    if let Some(c) = candidates(d, action, p, &answers).first() {
                        answers.insert(name_of(p).to_string(), json!(c.key));
                    }
                }
            }
        }
        Context { data, session, answers }
    }

    fn column(&self, param: &str) -> Option<(&Data, &Col)> {
        let d = self.data.as_ref()?;
        let key = self.answers.get(param)?.as_str()?;
        Some((d, d.col(key)?))
    }

    fn lookup(&self, key: &str) -> Option<String> {
        if let Some(v) = self.answers.get(key).filter(|_| !matches!(key, "a" | "b" | "c")) {
            return Some(show(v));
        }
        if let Some((_, c)) = self.column(key) {
            return Some(c.key.clone());
        }
        if let Some(param) = key.strip_prefix("body:") {
            return self.column(param).map(|(d, c)| d.body_of(c).a1());
        }
        if let Some(param) = key.strip_prefix("body$:") {
            return self.column(param).map(|(d, c)| format!("${}${}:${}${}", c.key, d.first_row() + 1, c.key, d.range.end.row + 1));
        }
        let selection = self.session.active().and_then(|x| x.selection.ranges.last().copied().map(|r| (r, x.selection.active)));
        match key {
            "sel" => return selection.map(|(r, _)| r.a1()),
            "cell" => return selection.map(|(_, c)| c.a1()),
            "sel_rows" => return selection.map(|(r, _)| format!("{}:{}", r.start.row + 1, r.end.row + 1)),
            "sel_cols" => return selection.map(|(r, _)| format!("{}:{}", col_to_letters(r.start.col), col_to_letters(r.end.col))),
            "today" => return Some(today()),
            _ => {}
        }
        let d = self.data.as_ref()?;
        let row = d.first_row() + 1;
        Some(match key {
            "range" => d.range.a1(),
            "range_plus" => RangeRef::new(d.range.start, CellRef::new(d.range.end.row, d.range.end.col + 1)).a1(),
            "body_all" | "body_range" | "range_data" => d.body().a1(),
            "header_range" => RangeRef::new(d.range.start, CellRef::new(d.range.start.row, d.range.end.col)).a1(),
            "header" => d.header.to_string(),
            "r" | "row1" => row.to_string(),
            "r-1" => row.saturating_sub(1).max(1).to_string(),
            "hrow" => (d.range.start.row + 1).to_string(),
            "last" => (d.range.end.row + 1).to_string(),
            "new" => col_to_letters(d.range.end.col + 1),
            _ => return None,
        })
    }

    /// Fills the placeholders of `text`. Braces that name nothing stay as they are.
    pub(super) fn text(&self, text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{') {
            out.push_str(before);
            match after.split_once('}').and_then(|(key, tail)| self.lookup(key).map(|v| (v, tail))) {
                Some((value, tail)) => {
                    out.push_str(&value);
                    rest = tail;
                }
                None => {
                    out.push('{');
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }

    fn value(&self, key: &str, v: &Json) -> Json {
        match v {
            // A criterion stays text; a width or a count is a number.
            Json::String(s) if matches!(s.as_str(), "{n}" | "{m}" | "{amount}") && !matches!(key, "value" | "value2" | "input") => {
                let filled = self.text(s);
                filled.parse::<f64>().map_or_else(|_| Json::from(filled), Json::from)
            }
            Json::String(s) if s == "{header}" => Json::Bool(self.data.as_ref().is_some_and(|d| d.header)),
            Json::String(s) => Json::from(self.text(s)),
            Json::Array(items) => Json::Array(items.iter().map(|x| self.value(key, x)).collect()),
            Json::Object(map) => Json::Object(map.iter().map(|(k, x)| (k.clone(), self.value(k, x))).collect::<Map<_, _>>()),
            other => other.clone(),
        }
    }

    fn steps(&self, list: &Json) -> Vec<Json> {
        list.as_array()
            .into_iter()
            .flatten()
            .map(|s| step(s[0].as_str().unwrap_or_default(), self.value("", &s[1])))
            .collect()
    }
}

fn once(title: L, estimate: L, payload: Json) -> Proposal {
    Proposal { title, estimate, preview: None, payload }
}

/// A proposal made of commands: tried on a copy unless they can't be.
fn commands(s: &Session, title: L, estimate: L, shown: Option<RangeRef>, steps: Vec<Json>) -> Result<Proposal, L> {
    let done = L::new(format!("تم: {}.", title.ar), format!("Done: {}.", title.en));
    if steps.iter().any(|x| x["id"].as_str().is_some_and(direct)) {
        return Ok(once(title, estimate, json!({"steps": steps, "done_ar": done.ar, "done_en": done.en, "undoable": false})));
    }
    let (after, _) = trial(s, &steps)?;
    let preview = shown.and_then(|r| sample(&after, r));
    Ok(Plan { title, estimate, preview, steps, done }.proposal())
}

/// The first values a column of the trial copy shows, for a card's line.
fn glimpse(after: &Session, at: RangeRef) -> String {
    let Some(doc) = after.active() else { return String::new() };
    let Some(sheet) = doc.wb.active() else { return String::new() };
    at.iter()
        .take(3)
        .map(|c| sheetswaraq_engine::display::cell_text(&doc.wb, sheet, c))
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn occupied(s: &Session, c: CellRef) -> bool {
    s.active().and_then(|d| d.wb.active()).is_some_and(|sh| !matches!(sh.value(c), Value::Empty))
}

fn formula(s: &Session, action: &ActionDef, cx: &Context<'_>) -> Result<Vec<Proposal>, L> {
    let spec = &action.run["formula"];
    let d = data::read(s)?;
    let input = cx.text(spec["f"].as_str().unwrap_or_default());
    let header = L::new(cx.text(spec["header"]["ar"].as_str().unwrap_or_default()), cx.text(spec["header"]["en"].as_str().unwrap_or_default()));
    // The new column is headed in the language of the sheet's own headers.
    let arabic = d.cols.iter().any(|c| c.name.chars().any(|x| ('\u{0600}'..='\u{06FF}').contains(&x)));
    let title_cell = if arabic { header.ar.clone() } else { header.en.clone() };
    let format = spec["format"].as_str();
    // The first column to the right that is free all the way down.
    let mut target = d.range.end.col + 1;
    while (d.range.start.row..=d.range.end.row).any(|r| occupied(s, CellRef::new(r, target))) && target < d.range.end.col + 20 {
        target += 1;
    }
    let mut steps = Vec::new();
    let result = match spec["place"].as_str() {
        Some("total") => {
            let param = params(action).iter().find(|p| p["type"] == "column").map(|p| name_of(p).to_string()).unwrap_or_default();
            let col = cx.column(&param).map(|(_, c)| c.clone()).ok_or_else(data::no_data)?;
            let mut row = d.range.end.row + 1;
            while occupied(s, CellRef::new(row, col.index)) && row < d.range.end.row + 10 {
                row += 1;
            }
            let at = CellRef::new(row, col.index);
            steps.push(step("cell.set", json!({"cell": at.a1(), "input": input})));
            if let Some(label) = d.cols.iter().find(|c| c.index != col.index && c.kind == Kind::Text) {
                let beside = CellRef::new(row, label.index);
                if !occupied(s, beside) {
                    steps.push(step("cell.set", json!({"cell": beside.a1(), "input": title_cell})));
                }
            }
            RangeRef::cell(at)
        }
        Some("cell") => {
            let at = CellRef::new(d.first_row(), target);
            if d.header {
                steps.push(step("cell.set", json!({"cell": CellRef::new(d.range.start.row, target).a1(), "input": title_cell})));
            }
            steps.push(step("cell.set", json!({"cell": at.a1(), "input": input})));
            RangeRef::cell(at)
        }
        _ => {
            if d.header {
                steps.push(step("cell.set", json!({"cell": CellRef::new(d.range.start.row, target).a1(), "input": title_cell})));
            }
            let body = RangeRef::new(CellRef::new(d.first_row(), target), CellRef::new(d.range.end.row, target));
            steps.push(step("range.fill", json!({"range": body.a1(), "input": input})));
            body
        }
    };
    if let Some(code) = format {
        steps.push(step("home.numberFormat", json!({"range": result.a1(), "code": code})));
    }
    let (after, _) = trial(s, &steps)?;
    let values = glimpse(&after, result);
    let place = result.start.a1();
    let shown = RangeRef::new(CellRef::new(d.range.start.row, d.range.start.col), CellRef::new(result.end.row.max(d.range.end.row), target.max(d.range.end.col)));
    let done = L::new(format!("تم: «{}» في {place}.", header.ar), format!("Done: “{}” in {place}.", header.en));
    let title = L::new(format!("«{}» ({})", header.ar, result.a1()), format!("“{}” ({})", header.en, result.a1()));
    let estimate = L::new(format!("النتيجة: {values}"), format!("Result: {values}"));
    Ok(vec![Plan { title, estimate, preview: sample(&after, shown), steps, done }.proposal()])
}

pub(super) fn proposals(s: &Session, action: &ActionDef, a: &Answers) -> Result<Vec<Proposal>, L> {
    let cx = Context::new(s, action, a);
    let run = &action.run;
    let range = cx.data.as_ref().map(|d| d.range);
    if run.get("formula").is_some() {
        return formula(s, action, &cx);
    }
    if let Some(dialog) = run["dialog"].as_str() {
        let payload = json!({"dialog": dialog, "params": cx.value("", run.get("dialogParams").unwrap_or(&json!({}))), "done_ar": "فتحت لك النافذة.", "done_en": "Opened the window.", "undoable": false});
        return Ok(vec![once(action.title.clone(), L::new("يفتح نافذتها لتكمل", "Opens its window to finish"), payload)]);
    }
    let over = || match range {
        Some(r) => L::new(format!("على {}", r.a1()), format!("On {}", r.a1())),
        None => L::new("على المحدد", "On the selection"),
    };
    if let Some(options) = run["options"].as_array() {
        let mut out = Vec::new();
        let mut why = None;
        for option in options {
            match commands(s, label(&option["title"]), over(), range, cx.steps(&option["steps"])) {
                Ok(p) => out.push(p),
                Err(e) => why = Some(e),
            }
        }
        return match why {
            Some(why) if out.is_empty() => Err(why),
            _ => Ok(out),
        };
    }
    if run.get("steps").is_some() {
        return Ok(vec![commands(s, action.title.clone(), over(), range, cx.steps(&run["steps"]))?]);
    }
    Err(failed(&action.id))
}
