//! How a first-time user finds what the advisor does: suggestions for what is selected, a gallery
//! of example sentences, what usually comes next, and a formula explained in words.

use sheetswaraq_engine::core::{CellRef, col_to_letters};
use sheetswaraq_engine::{Session, display};
use waraq_advisor::{ActionDef, L, Slots};

use super::catalogue::CATALOGUE;
use super::data::{self, Kind};

fn actions(ids: &[&str]) -> Vec<&'static ActionDef> {
    ids.iter().filter_map(|id| CATALOGUE.get(id)).collect()
}

/// The cell the cursor is on: its formula (`=…`) when it has one, and its address.
fn formula_at(session: &Session) -> Option<(CellRef, String)> {
    let doc = session.active()?;
    let sheet = doc.wb.active()?;
    let at = doc.selection.active;
    let input = display::edit_text(&doc.wb, sheet, at);
    (input.starts_with('=') && !display::formula_hidden(&doc.wb, sheet, at)).then_some((at, input))
}

fn in_pivot(session: &Session) -> bool {
    let Some(doc) = session.active() else { return false };
    let at = doc.selection.active;
    doc.wb.active().is_some_and(|s| s.pivots.iter().any(|p| p.last_range.is_some_and(|r| r.contains(at))))
}

const CHART_NEXT: &[&str] = &["chart_change_type", "chart_title", "chart_colors", "chart_new_sheet"];
const PIVOT_NEXT: &[&str] = &["pivot_add_field", "pivot_average", "pivot_chart"];

/// Where the user is: a change of it brings the selection's own suggestions back.
pub(super) fn context(session: &Session) -> String {
    session.active().map_or_else(String::new, |d| format!("{} {} {:?} {}", d.uid, d.wb.active_sheet(), d.selection.ranges, d.selection.active.a1()))
}

/// Three to five things worth doing with what is selected.
pub(super) fn suggestions(session: &Session) -> Vec<&'static ActionDef> {
    if in_pivot(session) {
        return actions(PIVOT_NEXT);
    }
    if formula_at(session).is_some() {
        return actions(&["explain_formula_guide", "sum_column", "two_decimals", "chart_create"]);
    }
    let Ok(d) = data::read(session) else { return actions(&["protect_sheet", "print_ready", "dropdown_list"]) };
    let at = session.active().map(|x| x.selection.active.col);
    match d.cols.iter().find(|c| Some(c.index) == at).map(|c| c.kind) {
        Some(Kind::Number) => actions(&["sum_column", "average_column", "chart_create", "color_above_average", "number_format"]),
        Some(Kind::Date) => actions(&["sort_by_date", "date_format", "age_from_date", "filter_data"]),
        _ => actions(&["sort_data", "filter_data", "remove_duplicates", "pivot_table", "format_as_table"]),
    }
}

/// The column the cursor is on, so that a suggestion asks nothing it can see for itself.
pub(super) fn context_slots(session: &Session) -> Slots {
    let column = session.active().map(|d| col_to_letters(d.selection.active.col));
    let column = column.filter(|key| data::read(session).is_ok_and(|d| d.col(key).is_some()));
    Slots { column, ..Slots::default() }
}

/// What usually follows an action, seen from where it left the user.
pub(super) fn next_steps(session: &Session, action: &str) -> Vec<&'static ActionDef> {
    let pivoted = session.active().and_then(|d| d.wb.active()).is_some_and(|s| !s.pivots.is_empty());
    if in_pivot(session) || pivoted && (action.starts_with("pivot_") || action == "summary_by_group") {
        return actions(PIVOT_NEXT);
    }
    let charted = session.active().and_then(|d| d.wb.active()).is_some_and(|s| !s.charts.is_empty());
    if charted && (action.starts_with("chart_") || matches!(action, "summary_by_group" | "pivot_table")) {
        return actions(CHART_NEXT);
    }
    let ids: &[&str] = match action {
        "sum_column" | "average_column" | "max_column" | "min_column" => &["number_format", "chart_create"],
        "sort_data" | "sort_by_date" => &["filter_data", "remove_duplicates", "totals_row"],
        "filter_data" => &["sum_column", "sort_data", "chart_create"],
        "remove_duplicates" => &["totals_row", "format_as_table", "pivot_table"],
        "summary_by_group" | "subtotals" => &["chart_create", "number_format"],
        "format_as_table" => &["totals_row", "filter_data"],
        "totals_row" => &["number_format", "chart_create", "print_ready"],
        "freeze_header" => &["format_as_table", "filter_data"],
        "split_column" | "merge_columns" => &["format_as_table", "remove_duplicates"],
        "color_above_average" | "color_top10" | "color_greater_than" => &["sort_data", "chart_create"],
        _ => &[],
    };
    actions(ids)
}

/// The gallery «ماذا أستطيع أن أفعل؟»: sentences said the way a user would, grouped.
pub(super) fn gallery() -> Vec<(L, Vec<L>)> {
    const GROUPS: &[(&str, &str, &[(&str, &str)])] = &[
        ("الحساب", "Calculate", &[("اجمع العمود", "sum the column"), ("احسب متوسط العمود", "average the column"), ("أضف صف المجموع", "add a totals row")]),
        (
            "الترتيب والتصفية",
            "Sort and filter",
            &[("رتب البيانات", "sort the data"), ("فلتر البيانات", "filter the data"), ("احذف المكرر", "remove duplicates")],
        ),
        ("التلخيص والرسم", "Summarise and chart", &[("سو جدول محوري", "pivot table"), ("ارسم مخطط", "insert a chart")]),
        (
            "الشكل",
            "Look",
            &[("نسق كجدول", "format as table"), ("لون القيم العالية", "highlight high values"), ("ثبت صف العناوين", "freeze the header row")],
        ),
        ("النصوص والتواريخ", "Text and dates", &[("قسم النص", "split the text"), ("ادمج العمودين", "merge the columns"), ("احسب العمر من تاريخ الميلاد", "age from birth date")]),
        (
            "الورقة والطباعة",
            "Sheet and print",
            &[("اعمل قائمة منسدلة", "make a drop-down list"), ("احم الورقة", "protect the sheet"), ("جهز للطباعة", "make it print ready"), ("ابحث واستبدل", "find and replace")],
        ),
        ("المعادلات", "Formulas", &[("دالة البحث", "look up a value"), ("اشرح المعادلة", "explain the formula")]),
    ];
    GROUPS.iter().map(|(ar, en, lines)| (L::new(*ar, *en), lines.iter().map(|(a, e)| L::new(*a, *e)).collect())).collect()
}

/// What each common function does.
const FUNCTIONS: &[(&str, &str, &str)] = &[
    ("SUM", "تجمع الأرقام", "adds the numbers"),
    ("AVERAGE", "تحسب المتوسط", "takes the average"),
    ("COUNT", "تعدّ الخلايا التي فيها أرقام", "counts the numbers"),
    ("COUNTA", "تعدّ الخلايا غير الفارغة", "counts filled cells"),
    ("MIN", "أصغر قيمة", "the smallest value"),
    ("MAX", "أكبر قيمة", "the largest value"),
    ("IF", "إذا تحقق الشرط أعطت قيمة وإلا أعطت غيرها", "one value if the condition holds, else another"),
    ("IFS", "تجرب عدة شروط بالترتيب", "tries several conditions in turn"),
    ("IFERROR", "إذا ظهر خطأ أعطت القيمة البديلة", "a fallback value on error"),
    ("AND", "صحيحة إذا تحققت كل الشروط", "true when every condition holds"),
    ("OR", "صحيحة إذا تحقق أي شرط", "true when any condition holds"),
    ("SUMIF", "تجمع ما يحقق شرطًا", "adds what meets a condition"),
    ("SUMIFS", "تجمع ما يحقق عدة شروط", "adds what meets several conditions"),
    ("COUNTIF", "تعدّ ما يحقق شرطًا", "counts what meets a condition"),
    ("COUNTIFS", "تعدّ ما يحقق عدة شروط", "counts what meets several conditions"),
    ("AVERAGEIF", "متوسط ما يحقق شرطًا", "averages what meets a condition"),
    ("VLOOKUP", "تبحث في العمود الأول وترجّع قيمة من نفس الصف", "finds a row by its first column"),
    ("XLOOKUP", "تبحث عن قيمة وترجّع ما يقابلها", "finds a value and returns its match"),
    ("HLOOKUP", "تبحث في الصف الأول وترجّع قيمة من نفس العمود", "finds a column by its first row"),
    ("INDEX", "ترجّع القيمة التي في موضع معين", "the value at a position"),
    ("MATCH", "ترجّع موضع القيمة", "the position of a value"),
    ("ROUND", "تقرّب الرقم", "rounds"),
    ("ROUNDUP", "تقرّب للأعلى", "rounds up"),
    ("ROUNDDOWN", "تقرّب للأسفل", "rounds down"),
    ("INT", "تأخذ الجزء الصحيح", "the whole part"),
    ("ABS", "القيمة بدون إشارة السالب", "the absolute value"),
    ("LEFT", "أول حروف من النص", "the first characters"),
    ("RIGHT", "آخر حروف من النص", "the last characters"),
    ("MID", "حروف من وسط النص", "characters from the middle"),
    ("LEN", "طول النص", "the text length"),
    ("TRIM", "تشيل المسافات الزائدة", "removes extra spaces"),
    ("CONCAT", "تدمج النصوص", "joins text"),
    ("TEXTJOIN", "تدمج النصوص بفاصل", "joins text with a separator"),
    ("TEXT", "تكتب الرقم أو التاريخ بصيغة معينة", "writes a number or date in a format"),
    ("TODAY", "تاريخ اليوم", "today's date"),
    ("NOW", "التاريخ والوقت الآن", "the date and time now"),
    ("DATEDIF", "الفرق بين تاريخين", "the difference between two dates"),
    ("YEAR", "سنة التاريخ", "the year of a date"),
    ("MONTH", "شهر التاريخ", "the month of a date"),
    ("DAY", "يوم التاريخ", "the day of a date"),
    ("UNIQUE", "القيم بدون تكرار", "the distinct values"),
    ("FILTER", "الصفوف التي تحقق الشرط", "the rows that meet a condition"),
    ("SORT", "ترتّب القيم", "sorts values"),
    ("SUBTOTAL", "مجموع فرعي للصفوف الظاهرة", "a subtotal of the visible rows"),
    ("PRODUCT", "تضرب الأرقام", "multiplies the numbers"),
    ("MOD", "باقي القسمة", "the remainder"),
];

/// The function names and the cell references in a formula, each once, in order of appearance.
fn parts(formula: &str) -> (Vec<String>, Vec<String>) {
    let (mut names, mut refs, mut word, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    for ch in formula.chars().chain([' ']) {
        if ch == '"' {
            quoted = !quoted;
        }
        if quoted || ch == '"' {
            continue;
        }
        if ch.is_alphanumeric() || matches!(ch, '$' | ':' | '!' | '.' | '_') {
            word.push(ch);
            continue;
        }
        let is_ref = word.chars().any(|c| c.is_ascii_alphabetic()) && word.chars().any(|c| c.is_ascii_digit());
        if ch == '(' && !word.is_empty() {
            let name = word.to_uppercase();
            if !names.contains(&name) {
                names.push(name);
            }
        } else if (is_ref || word.contains(':')) && !refs.contains(&word) {
            refs.push(word.clone());
        }
        word.clear();
    }
    (names, refs)
}

/// The formula under the cursor, in words.
pub(super) fn explain(session: &Session) -> Result<Vec<L>, L> {
    let Some((at, formula)) = formula_at(session) else {
        return Err(L::new("اختر خلية فيها معادلة (تبدأ بعلامة =) ثم أعد الطلب.", "Click a cell with a formula (it starts with =) and ask again."));
    };
    let doc = session.active().ok_or_else(data::no_data)?;
    let sheet = doc.wb.active().ok_or_else(data::no_data)?;
    let shown = display::cell_text(&doc.wb, sheet, at);
    let cell = at.a1();
    let mut lines = vec![
        L::new(format!("الخلية {cell}: {formula}"), format!("Cell {cell}: {formula}")),
        L::new(format!("نتيجتها الآن: {shown}"), format!("It shows: {shown}")),
    ];
    let (names, refs) = parts(&formula);
    for name in names.iter().take(6) {
        if let Some((_, ar, en)) = FUNCTIONS.iter().find(|(f, _, _)| f == name) {
            lines.push(L::new(format!("{name}: {ar}"), format!("{name}: {en}")));
        } else {
            lines.push(L::new(format!("{name}: دالة؛ اكتب اسمها في «إدراج دالة» لتقرأ شرحها"), format!("{name}: a function; look it up in Insert Function")));
        }
    }
    if names.is_empty() {
        lines.push(L::new("عملية حسابية مباشرة بدون دوال", "Plain arithmetic, no functions"));
    }
    if !refs.is_empty() {
        let list = refs.join(" , ");
        lines.push(L::new(format!("تقرأ من: {list}"), format!("It reads: {list}")));
    }
    Ok(lines)
}

#[cfg(test)]
mod parts_tests {
    #[test]
    fn a_formula_is_split_into_functions_and_references() {
        let (names, refs) = super::parts("=IF(SUM($A$1:A5)>10,\"over B2\",ROUND(C3,0))");
        assert_eq!(names, ["IF", "SUM", "ROUND"]);
        assert_eq!(refs, ["$A$1:A5", "C3"]);
    }
}
