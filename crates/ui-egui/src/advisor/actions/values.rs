//! Cleaning and reshaping what cells hold: spaces, letter case, digits, dates, blanks, repeats of
//! rows and columns, serial numbers and amounts in words.

use std::collections::{BTreeMap, HashSet};

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, RangeRef, Value, col_to_letters};
use sheetswaraq_engine::display::cell_text;
use waraq_advisor::{Answers, L, Proposal};

use super::super::data::{Col, Data, Kind, sample};
use super::super::plan::{Plan, step, trial};
use super::super::tafqit;
use super::text_of;

/// Cells one change reads.
const MOST_CELLS: u32 = 50_000;

/// A cell's new content; `parse` lets "05" or a date become a number.
struct Change {
    at: CellRef,
    to: Json,
    parse: bool,
}

fn formulas(s: &Session) -> HashSet<(u32, u32)> {
    let Some(sheet) = s.active().and_then(|d| d.wb.active()) else { return HashSet::new() };
    sheet.cells.iter().filter(|(_, c)| c.formula.is_some()).map(|(at, _)| (at.row, at.col)).collect()
}

/// The block to work on: the named column, or the whole body.
fn target(d: &Data, a: &Answers) -> RangeRef {
    text_of(a, "column").or_else(|| text_of(a, "a")).and_then(|k| d.col(&k).map(|c| d.body_of(c))).unwrap_or_else(|| d.body())
}

fn cells(range: RangeRef) -> impl Iterator<Item = CellRef> {
    (range.start.col..=range.end.col).flat_map(move |col| (range.start.row..=range.end.row).map(move |row| CellRef::new(row, col))).take(MOST_CELLS as usize)
}

/// Text cells (never formulas) rewritten by `f`, where it gives something different.
fn retext(s: &Session, range: RangeRef, parse: bool, f: impl Fn(&str) -> Option<String>) -> Vec<Change> {
    let Some(sheet) = s.active().and_then(|d| d.wb.active()) else { return Vec::new() };
    let formula = formulas(s);
    cells(range)
        .filter(|c| !formula.contains(&(c.row, c.col)))
        .filter_map(|at| {
            let Value::Text(old) = sheet.value(at).clone() else { return None };
            let new = f(&old)?;
            (new != *old).then(|| Change { at, to: Json::from(new), parse })
        })
        .collect()
}

/// Changes as commands, neighbouring cells of a column written together.
fn writes(mut changes: Vec<Change>) -> Vec<Json> {
    changes.sort_by_key(|c| (c.parse, c.at.col, c.at.row));
    let mut runs: Vec<(CellRef, bool, Vec<Vec<Json>>)> = Vec::new();
    for c in changes {
        match runs.last_mut() {
            Some((start, parse, values)) if *parse == c.parse && start.col == c.at.col && start.row + values.len() as u32 == c.at.row => {
                values.push(vec![c.to]);
            }
            _ => runs.push((c.at, c.parse, vec![vec![c.to]])),
        }
    }
    runs.into_iter().map(|(start, parse, values)| step("range.setValues", json!({"range": start.a1(), "values": values, "parse": parse}))).collect()
}

fn nothing() -> L {
    L::new("ما فيه شيء يحتاج تعديل.", "Nothing needs changing.")
}

fn plan(s: &Session, title: L, count: usize, shown: RangeRef, steps: Vec<Json>) -> Result<Proposal, L> {
    let (after, _) = trial(s, &steps)?;
    let done = L::new(format!("تم تعديل {count} خلية."), format!("Changed {count} cells."));
    Ok(Plan { title, estimate: L::new(format!("يعدّل {count} خلية"), format!("Changes {count} cells")), preview: sample(&after, shown), steps, done }.proposal())
}

fn rewrite(s: &Session, d: &Data, title: L, changes: Vec<Change>) -> Result<Vec<Proposal>, L> {
    if changes.is_empty() {
        return Err(nothing());
    }
    let count = changes.len();
    Ok(vec![plan(s, title, count, d.range, writes(changes))?])
}

fn spaces(t: &str) -> String {
    t.replace('\u{00A0}', " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn western(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            '۰'..='۹' => char::from(b'0' + (c as u32 - '۰' as u32) as u8),
            '٫' => '.',
            _ => c,
        })
        .filter(|c| *c != '٬')
        .collect()
}

fn proper(t: &str) -> String {
    let mut start = true;
    t.chars()
        .flat_map(|c| {
            let out: Vec<char> = if start { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
            start = !c.is_alphanumeric();
            out
        })
        .collect()
}

/// The hamza, alef, yaa and taa marbuta forms people mix, made one; diacritics dropped.
fn arabic_names(t: &str) -> String {
    spaces(t)
        .chars()
        .filter(|c| !matches!(c, '\u{064B}'..='\u{065F}' | '\u{0640}'))
        .map(|c| match c {
            'أ' | 'إ' | 'آ' => 'ا',
            'ى' => 'ي',
            _ => c,
        })
        .collect()
}

/// "5/3/2026", "05-03-2026" or "2026.3.5" (day first) as yyyy-mm-dd.
fn date(t: &str) -> Option<String> {
    let t = western(t.trim());
    let parts: Vec<&str> = t.split(['/', '-', '.', '\\']).map(str::trim).collect();
    let [a, b, c] = parts.as_slice() else { return None };
    let n = |x: &str| x.parse::<u32>().ok();
    let (year, month, day) = if a.len() == 4 { (n(a)?, n(b)?, n(c)?) } else { (n(c)?, n(b)?, n(a)?) };
    let year = if year < 100 { 2000 + year } else { year };
    // Hijri years are left as they are.
    (1900..=2200).contains(&year).then_some(())?;
    (1..=12).contains(&month).then_some(())?;
    (1..=31).contains(&day).then_some(())?;
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// A number typed as text ("١٬٢٠٠", " 45 ", "1,200").
pub(super) fn number_in(t: &str) -> Option<String> {
    let t: String = western(t).chars().filter(|c| !c.is_whitespace() && *c != ',' && *c != '\u{00A0}').collect();
    // A leading zero is a code (a phone or staff number), not a number.
    let code = t.len() > 1 && t.starts_with('0') && !t.starts_with("0.");
    (!code && t.parse::<f64>().is_ok_and(f64::is_finite)).then_some(t)
}

/// The commands that turn numbers typed as text in `range` into numbers, and how many cells.
pub(super) fn number_fixes(s: &Session, range: RangeRef) -> (usize, Vec<Json>) {
    let changes = retext(s, range, true, number_in);
    (changes.len(), writes(changes))
}

fn blank_rows(s: &Session, d: &Data) -> Vec<u32> {
    let Some(sheet) = s.active().and_then(|x| x.wb.active()) else { return Vec::new() };
    let Some(used) = sheet.used_range() else { return Vec::new() };
    let top = d.range.start.row;
    (top..=used.end.row.min(top + MOST_CELLS))
        .filter(|r| (used.start.col..=used.end.col).all(|c| sheet.value(CellRef::new(*r, c)).is_empty()))
        .collect()
}

fn delete_blank_rows(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let rows = blank_rows(s, d);
    if rows.is_empty() {
        return Err(L::new("ما فيه صفوف فاضية.", "There are no empty rows."));
    }
    // From the bottom up, so the numbers of the rows above stay right.
    let steps: Vec<Json> = rows.iter().rev().map(|r| step("home.deleteRows", json!({"rows": format!("{}:{}", r + 1, r + 1)}))).collect();
    let (after, _) = trial(s, &steps)?;
    let n = rows.len();
    Ok(vec![
        Plan {
            title: L::new("احذف الصفوف الفاضية", "Delete the empty rows"),
            estimate: L::new(format!("{n} صف فاضي"), format!("{n} empty rows")),
            preview: sample(&after, d.range),
            steps,
            done: L::new(format!("حُذف {n} صف فاضي."), format!("Deleted {n} empty rows.")),
        }
        .proposal(),
    ])
}

/// Blanks filled from the cell above, or with 0 / a dash.
fn fill_blanks(s: &Session, d: &Data, a: &Answers, name: &str) -> Result<Vec<Proposal>, L> {
    let Some(sheet) = s.active().and_then(|x| x.wb.active()) else { return Err(nothing()) };
    let range = target(d, a);
    let blanks: Vec<CellRef> = cells(range).filter(|c| sheet.value(*c).is_empty()).collect();
    if blanks.is_empty() {
        return Err(L::new("ما فيه خلايا فاضية.", "There are no empty cells."));
    }
    let above = || {
        let mut last: BTreeMap<u32, String> = BTreeMap::new();
        let mut out = Vec::new();
        for c in cells(range) {
            if sheet.value(c).is_empty() {
                if let Some(v) = last.get(&c.col) {
                    out.push(Change { at: c, to: Json::from(v.clone()), parse: true });
                }
            } else if let Some(doc) = s.active() {
                last.insert(c.col, cell_text(&doc.wb, sheet, c));
            }
        }
        out
    };
    let with = |text: &str| blanks.iter().map(|c| Change { at: *c, to: Json::from(text), parse: true }).collect::<Vec<_>>();
    let mut ways = Vec::new();
    if name == "fillBlanks" {
        ways.push((L::new("من الخلية اللي فوقها", "From the cell above"), above()));
    }
    ways.push((L::new("بصفر", "With 0"), with("0")));
    ways.push((L::new("بشرطة -", "With a dash"), with("-")));
    ways.into_iter()
        .filter(|(_, c)| !c.is_empty())
        .map(|(title, changes)| {
            let count = changes.len();
            plan(s, title, count, d.range, writes(changes))
        })
        .collect()
}

fn transpose(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let Some(doc) = s.active() else { return Err(nothing()) };
    let Some(sheet) = doc.wb.active() else { return Err(nothing()) };
    let range = d.range;
    let (rows, cols) = (range.height(), range.end.col - range.start.col + 1);
    if rows.saturating_mul(cols) > MOST_CELLS || rows > 1000 {
        return Err(L::new("البيانات أكبر من أن تُقلب هنا.", "The data is too large to transpose here."));
    }
    let values: Vec<Vec<String>> = (range.start.col..=range.end.col)
        .map(|c| (range.start.row..=range.end.row).map(|r| cell_text(&doc.wb, sheet, CellRef::new(r, c))).collect())
        .collect();
    let at = CellRef::new(range.end.row + 2, range.start.col);
    let steps = vec![step("range.setValues", json!({"range": at.a1(), "values": values}))];
    let (after, _) = trial(s, &steps)?;
    let shown = RangeRef::new(at, CellRef::new(at.row + cols - 1, at.col + rows - 1));
    Ok(vec![
        Plan {
            title: L::new("الصفوف أعمدة، تحت البيانات", "Rows as columns, under the data"),
            estimate: L::new(format!("نسخة تبدأ من {}", at.a1()), format!("A copy starting at {}", at.a1())),
            preview: sample(&after, shown),
            steps,
            done: L::new("تم قلب البيانات في نسخة تحتها.", "Transposed into a copy below."),
        }
        .proposal(),
    ])
}

/// Writes a new column beside the data: a header and one value per row.
fn new_column(s: &Session, d: &Data, header: &str, values: Vec<Json>, title: L, estimate: L) -> Result<Proposal, L> {
    let target = d.range.end.col + 1;
    let mut steps = vec![step("home.insertColumns", json!({"cols": format!("{0}:{0}", col_to_letters(target))}))];
    if d.header {
        steps.push(step("range.setValues", json!({"range": CellRef::new(d.range.start.row, target).a1(), "values": [[header]], "parse": false})));
    }
    let rows: Vec<Vec<Json>> = values.into_iter().map(|v| vec![v]).collect();
    steps.push(step("range.setValues", json!({"range": CellRef::new(d.first_row(), target).a1(), "values": rows, "parse": false})));
    let (after, _) = trial(s, &steps)?;
    let shown = RangeRef::new(d.range.start, CellRef::new(d.range.end.row, target));
    let done = L::new(format!("أضفت عمود «{header}»."), format!("Added the column “{header}”."));
    Ok(Plan { title, estimate, preview: sample(&after, shown), steps, done }.proposal())
}

fn serial(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let count = d.body().height();
    let mut out = Vec::new();
    for (title, prefix) in [(L::new("1، 2، 3…", "1, 2, 3…"), ""), (L::new("001، 002…", "001, 002…"), "000")] {
        let values = (1..=count).map(|n| if prefix.is_empty() { json!(n) } else { Json::from(format!("{n:03}")) }).collect();
        out.push(new_column(s, d, "م", values, title, L::new(format!("{count} صف في عمود جديد"), format!("{count} rows in a new column")))?);
    }
    Ok(out)
}

fn amounts_in_words(s: &Session, d: &Data, col: &Col) -> Result<Vec<Proposal>, L> {
    let Some(sheet) = s.active().and_then(|x| x.wb.active()) else { return Err(nothing()) };
    let mut out = Vec::new();
    for (currency, small, ar, en) in [("ريال", "هللة", "بالريال", "In riyals"), ("دينار", "فلس", "بالدينار", "In dinars"), ("درهم", "فلس", "بالدرهم", "In dirhams")] {
        let values: Vec<Json> = (d.first_row()..=d.range.end.row)
            .map(|r| sheet.value(CellRef::new(r, col.index)).as_f64().and_then(|v| tafqit::amount(v, currency, small)).map_or(json!(""), Json::from))
            .collect();
        let first = values.iter().filter_map(Json::as_str).find(|v| !v.is_empty()).unwrap_or_default().to_string();
        out.push(new_column(s, d, "المبلغ كتابةً", values, L::new(ar, en), L::same(first))?);
    }
    Ok(out)
}

fn to_values(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let Some(sheet) = s.active().and_then(|x| x.wb.active()) else { return Err(nothing()) };
    let formula = formulas(s);
    let changes: Vec<Change> = cells(d.range)
        .filter(|c| formula.contains(&(c.row, c.col)))
        .filter_map(|at| {
            let to = match sheet.value(at).clone() {
                Value::Number(n) => json!(n),
                Value::Bool(b) => json!(b),
                Value::Text(t) => json!(t.as_ref()),
                _ => return None,
            };
            Some(Change { at, to, parse: false })
        })
        .collect();
    rewrite(s, d, L::new("المعادلات تصير قيمًا", "Turn formulas into values"), changes)
}

/// Every formula in the data wrapped so an error shows nothing, or a dash.
fn wrap_errors(s: &Session, d: &Data) -> Result<Vec<Proposal>, L> {
    let Some(sheet) = s.active().and_then(|x| x.wb.active()) else { return Err(nothing()) };
    let failing: Vec<CellRef> = cells(d.range).filter(|c| matches!(sheet.value(*c).clone(), Value::Error(_))).collect();
    if failing.is_empty() {
        return Err(L::new("ما فيه خلايا تطلع خطأ.", "No cell shows an error."));
    }
    let mut sources = Vec::new();
    for at in failing.into_iter().take(2000) {
        let (_, got) = trial(s, &[step("cell.get", json!({"cell": at.a1()}))])?;
        if let Some(f) = got["input"].as_str().and_then(|i| i.strip_prefix('=')) {
            sources.push((at, f.to_string()));
        }
    }
    if sources.is_empty() {
        return Err(L::new("الأخطاء ليست من معادلات.", "The errors don't come from formulas."));
    }
    [("\"\"", L::new("تظهر فاضية", "Show as empty")), ("\"-\"", L::new("تظهر شرطة", "Show a dash"))]
        .into_iter()
        .map(|(instead, title)| {
            let changes = sources.iter().map(|(at, f)| Change { at: *at, to: Json::from(format!("=IFERROR({f},{instead})")), parse: true }).collect::<Vec<_>>();
            let count = changes.len();
            plan(s, title, count, d.range, writes(changes))
        })
        .collect()
}

fn clean_steps(s: &Session, d: &Data, a: &Answers, name: &str) -> Result<Vec<Proposal>, L> {
    let range = target(d, a);
    let (title, changes) = match name {
        "trim" => (L::new("شيل المسافات الزايدة", "Trim extra spaces"), retext(s, range, false, |t| Some(spaces(t)))),
        "clean" => (
            L::new("نظّف النصوص", "Clean the text"),
            retext(s, range, false, |t| Some(spaces(&t.chars().filter(|c| !c.is_control() && !matches!(c, '\u{200B}'..='\u{200F}' | '\u{FEFF}')).collect::<String>()))),
        ),
        "arabicNormalize" => (L::new("وحّد الهمزات والياء", "Unify hamza and yaa"), retext(s, range, false, |t| Some(arabic_names(t)))),
        "westernDigits" => (L::new("أرقام 123", "Western digits"), retext(s, range, true, |t| Some(western(t)).filter(|w| w != t))),
        "fixDates" => (L::new("حوّلها تواريخ حقيقية", "Make them real dates"), retext(s, range, true, date)),
        "upper" => (L::new("حروف كبيرة", "UPPER CASE"), retext(s, range, false, |t| Some(t.to_uppercase()))),
        "lower" => (L::new("حروف صغيرة", "lower case"), retext(s, range, false, |t| Some(t.to_lowercase()))),
        "proper" => (L::new("أول حرف كبير", "Proper Case"), retext(s, range, false, |t| Some(proper(t)))),
        "digitsOnly" => (
            L::new("أبقِ الأرقام فقط", "Keep digits only"),
            retext(s, range, false, |t| Some(western(t).chars().filter(char::is_ascii_digit).collect::<String>()).filter(|x| !x.is_empty())),
        ),
        _ => return Err(nothing()),
    };
    rewrite(s, d, title, changes)
}

/// The built-ins that change cell contents; `None` for a name that isn't one of them.
pub(super) fn run(s: &Session, d: &Data, a: &Answers, name: &str) -> Option<Result<Vec<Proposal>, L>> {
    Some(match name {
        "trim" | "clean" | "arabicNormalize" | "westernDigits" | "fixDates" | "upper" | "lower" | "proper" | "digitsOnly" => clean_steps(s, d, a, name),
        "deleteBlankRows" => delete_blank_rows(s, d),
        "fillBlanks" | "fillBlanksValue" => fill_blanks(s, d, a, name),
        "transpose" => transpose(s, d),
        "serial" => serial(s, d),
        "toValues" => to_values(s, d),
        "vatColumns" => vat_columns(s, d, a),
        "wrapErrors" => wrap_errors(s, d),
        "tafqit" => match text_of(a, "column").and_then(|k| d.col(&k)).or_else(|| d.cols.iter().find(|c| c.kind == Kind::Number)) {
            Some(col) => amounts_in_words(s, d, col),
            None => Err(L::new("ما فيه عمود أرقام.", "There is no number column.")),
        },
        _ => return None,
    })
}

/// The tax and the total with tax, in two new columns.
fn vat_columns(s: &Session, d: &Data, a: &Answers) -> Result<Vec<Proposal>, L> {
    let col = super::chosen(d, a, "column", |c| c.kind == Kind::Number)?;
    let (tax, total) = (d.range.end.col + 1, d.range.end.col + 2);
    let (tax_name, total_name) = (col_to_letters(tax), col_to_letters(total));
    let first = d.first_row() + 1;
    let body = |c: u32| RangeRef::new(CellRef::new(d.first_row(), c), CellRef::new(d.range.end.row, c));
    [15u32, 5, 10]
        .into_iter()
        .map(|rate| {
            let mut steps = vec![step("home.insertColumns", json!({"cols": format!("{tax_name}:{total_name}")}))];
            if d.header {
                let at = CellRef::new(d.range.start.row, tax).a1();
                steps.push(step("range.setValues", json!({"range": at, "values": [[format!("ضريبة {rate}%"), "شامل الضريبة"]], "parse": false})));
            }
            steps.push(step("range.fill", json!({"range": body(tax).a1(), "input": format!("=ROUND({}{first}*{rate}/100,2)", col.key)})));
            steps.push(step("range.fill", json!({"range": body(total).a1(), "input": format!("={}{first}+{tax_name}{first}", col.key)})));
            let (after, _) = trial(s, &steps)?;
            let shown = RangeRef::new(d.range.start, CellRef::new(d.range.end.row, total));
            Ok(Plan {
                title: L::new(format!("ضريبة {rate}%"), format!("{rate}% tax")),
                estimate: L::new("عمود للضريبة وعمود للإجمالي", "A tax column and a total column"),
                preview: sample(&after, shown),
                steps,
                done: L::new("أضفت عمودي الضريبة والإجمالي.", "Added the tax and total columns."),
            }
            .proposal())
        })
        .collect()
}
