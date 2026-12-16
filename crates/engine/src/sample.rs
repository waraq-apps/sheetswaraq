//! Sample workbooks built in code (original content), for the start screen, demos, README
//! screenshots and tests.

use std::sync::Arc;

use sheetswaraq_model::{Sheet, Workbook};
use serde_json::json;

use crate::{DocState, Session};

pub const SAMPLES: &[(&str, &str)] = &[("budget", "Household Budget"), ("sales", "Quarterly Sales Dashboard"), ("grades", "Gradebook")];

/// Arabic templates (right-to-left, Arabic content), shown when the interface is Arabic.
pub const SAMPLES_AR: &[(&str, &str)] = &[("budget-ar", "ميزانية"), ("attendance-ar", "جدول حضور"), ("sales-ar", "لوحة مبيعات"), ("grades-ar", "سجل الدرجات")];

pub fn title(name: &str) -> String {
    SAMPLES.iter().chain(SAMPLES_AR).find(|(n, _)| *n == name).map(|(_, t)| t.to_string()).unwrap_or_else(|| "Sample".into())
}

/// Builds a sample by replaying commands (so samples also exercise the command layer).
pub fn build(name: &str) -> Option<Workbook> {
    let mut s = Session::new();
    let mut wb = Workbook::new();
    if let Some(sh) = wb.sheet_mut(0) {
        sh.name = match name {
            "budget" => "Budget".into(),
            "sales" => "Sales".into(),
            "grades" => "Grades".into(),
            "budget-ar" => "الميزانية".into(),
            "attendance-ar" => "الحضور".into(),
            "sales-ar" => "المبيعات".into(),
            "grades-ar" => "الدرجات".into(),
            _ => return None,
        };
    }
    s.add_document(DocState::new(wb, None, title(name), crate::Trust::Local));
    let ok = match name {
        "budget" => budget(&mut s),
        "sales" => sales(&mut s),
        "grades" => grades(&mut s),
        "budget-ar" => budget_ar(&mut s),
        "attendance-ar" => attendance_ar(&mut s),
        "sales-ar" => sales_ar(&mut s),
        "grades-ar" => grades_ar(&mut s),
        _ => false,
    };
    if !ok {
        return None;
    }
    let mut wb = (*s.doc().ok()?.wb).clone();
    wb.set_active_sheet(0);
    if let Some(sh) = wb.sheet_mut(0) {
        sh.view_active = sheetswaraq_core::CellRef::default();
        sh.right_to_left = name.ends_with("-ar");
    }
    Some(wb)
}

fn run(s: &mut Session, id: &str, p: serde_json::Value) -> bool {
    match s.execute(id, p) {
        Ok(_) => true,
        Err(e) => {
            log::warn!("sample: {id} failed: {e}");
            false
        }
    }
}

fn sales(s: &mut Session) -> bool {
    let rows = json!([
        ["Region", "Q1", "Q2", "Q3", "Q4", "Total", "Growth", "Trend"],
        ["North", 48200, 51340, 56010, 61870],
        ["South", 39150, 37980, 42400, 45120],
        ["East", 55300, 58910, 57230, 63480],
        ["West", 61020, 64400, 70150, 76390],
        ["Central", 28740, 31260, 33980, 36510],
        ["Online", 72410, 81630, 95220, 112840],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "B4", "values": rows}));
    ok &= run(s, "range.setValues", json!({"range": "B2", "values": [["Quarterly Sales Dashboard"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "B3", "values": [["Fiscal year 2026 · all figures in USD"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B3", "name": "Explanatory Text"}));
    for r in 5..=10 {
        ok &= run(s, "cell.set", json!({"cell": format!("G{r}"), "input": format!("=SUM(C{r}:F{r})")}));
        ok &= run(s, "cell.set", json!({"cell": format!("H{r}"), "input": format!("=F{r}/C{r}-1")}));
        ok &= run(s, "insert.sparkline", json!({"range": format!("C{r}:F{r}"), "location": format!("I{r}"), "type": "line", "markers": true}));
    }
    ok &= run(s, "insert.table", json!({"range": "B4:I10", "style": "TableStyleMedium2", "name": "Sales"}));
    ok &= run(s, "table.totalRow", json!({"table": "Sales", "on": true}));
    for col in ["Q1", "Q2", "Q3", "Q4", "Total"] {
        ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": col, "function": "sum"}));
    }
    ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": "Growth", "function": "average"}));
    ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": "Trend", "function": "none"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C5:G11", "code": "\"$\"#,##0"}));
    ok &= run(s, "home.numberFormat", json!({"range": "H5:H11", "code": "0.0%"}));
    ok &= run(s, "home.conditionalFormat", json!({"range": "G5:G10", "rule": {"type": "dataBar", "color": "#5B9BD5"}}));
    ok &= run(s, "home.conditionalFormat", json!({"range": "H5:H10", "rule": {"type": "iconSet", "set": "3Arrows"}}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 20}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 132}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:G", "width": 84}));
    ok &= run(s, "home.columnWidth", json!({"cols": "H:I", "width": 76}));
    ok &= run(s, "selection.set", json!({"range": "B4:F10"}));
    ok &= run(s, "insert.chart", json!({"type": "column", "title": "Revenue by Region", "at": "K3", "width": 460, "height": 270}));
    ok &= run(s, "selection.set", json!({"range": "B4:B10"}));
    // Pie of totals.
    ok &=
        run(s, "insert.chart", json!({"range": "B4:B10", "type": "pie", "title": "Share of Annual Total", "at": "K19", "width": 460, "height": 260}));
    if let Ok(d) = s.doc_mut() {
        let wb = Arc::make_mut(&mut d.wb);
        if let Some(sh) = wb.sheet_mut(0)
            && let Some(c) = sh.charts.last_mut()
        {
            c.series = vec![sheetswaraq_model::Series {
                name: Some("Sales!$G$4".into()),
                categories: Some("Sales!$B$5:$B$10".into()),
                values: "Sales!$G$5:$G$10".into(),
                bubble_sizes: None,
                color: None,
                secondary: false,
                kind: None,
                quartiles: Default::default(),
                smooth: false,
                trendlines: Vec::new(),
                number_format: None,
                innermost_categories: false,
            }];
        }
    }
    ok &= run(s, "range.setValues", json!({"range": "B14", "values": [["Best region"], ["Average quarter"], ["Online share"], ["Year-over-year"]]}));
    ok &= run(s, "cell.set", json!({"cell": "C14", "input": "=INDEX(Sales[Region],MATCH(MAX(Sales[Total]),Sales[Total],0))"}));
    ok &= run(s, "cell.set", json!({"cell": "C15", "input": "=AVERAGE(C5:F10)"}));
    ok &= run(s, "cell.set", json!({"cell": "C16", "input": "=G10/SUM(G5:G10)"}));
    ok &= run(s, "cell.set", json!({"cell": "C17", "input": "=SUM(F5:F10)/SUM(C5:C10)-1"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C15", "code": "\"$\"#,##0"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C16:C17", "code": "0.0%"}));
    ok &= run(s, "home.bold", json!({"range": "B14:B17", "on": true}));
    ok &= run(s, "home.borders", json!({"range": "B14:C17", "preset": "outside"}));
    ok &= run(s, "home.fillColor", json!({"range": "B14:C17", "color": "#F2F7FC"}));
    ok &= run(s, "review.newNote", json!({"cell": "H4", "text": "Q4 vs Q1 growth for each region."}));
    ok &= run(s, "selection.set", json!({"cell": "B2"}));
    ok
}

fn budget(s: &mut Session) -> bool {
    let rows = json!([
        ["Category", "Budget", "Actual", "Difference", "% Used"],
        ["Rent", 1850, 1850],
        ["Groceries", 620, 684.35],
        ["Utilities", 240, 212.8],
        ["Transport", 180, 203.5],
        ["Internet & phone", 95, 95],
        ["Insurance", 210, 210],
        ["Dining out", 200, 265.9],
        ["Entertainment", 120, 88.25],
        ["Savings", 600, 600],
        ["Art supplies", 150, 172.4],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "B2", "values": [["Monthly Budget — October 2026"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "B4", "values": rows}));
    for r in 5..=14 {
        ok &= run(s, "cell.set", json!({"cell": format!("E{r}"), "input": format!("=C{r}-D{r}")}));
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=D{r}/C{r}")}));
    }
    ok &= run(s, "range.setValues", json!({"range": "B15", "values": [["Total"]]}));
    for c in ["C", "D", "E"] {
        ok &= run(s, "cell.set", json!({"cell": format!("{c}15"), "input": format!("=SUM({c}5:{c}14)")}));
    }
    ok &= run(s, "cell.set", json!({"cell": "F15", "input": "=D15/C15"}));
    ok &= run(s, "home.cellStyle", json!({"range": "B4:F4", "name": "Heading 3"}));
    ok &= run(s, "home.cellStyle", json!({"range": "B15:F15", "name": "Total"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C5:E15", "format": "Accounting"}));
    ok &= run(s, "home.numberFormat", json!({"range": "F5:F15", "code": "0%"}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "E5:E14", "rule": {"type": "cellIs", "operator": "less", "value": 0, "preset": "lightRedFillDarkRedText"}}),
    );
    ok &= run(s, "home.conditionalFormat", json!({"range": "F5:F14", "rule": {"type": "colorScale", "colors": ["#63BE7B", "#FFEB84", "#F8696B"]}}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 130}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:E", "width": 90}));
    ok &= run(s, "selection.set", json!({"range": "B4:D14"}));
    ok &= run(s, "insert.chart", json!({"type": "bar", "title": "Budget vs Actual", "at": "H3", "width": 440, "height": 300}));
    ok &= run(s, "view.freezePanes", json!({"cell": "A5"}));
    ok &= run(s, "selection.set", json!({"cell": "B2"}));
    ok
}

fn grades(s: &mut Session) -> bool {
    let rows = json!([
        ["Student", "Essay", "Midterm", "Project", "Final", "Average", "Grade"],
        ["Amara Okafor", 92, 88, 95, 91],
        ["Bruno Silva", 78, 82, 74, 80],
        ["Chen Wei", 85, 91, 89, 94],
        ["Dana Kowalski", 67, 72, 80, 70],
        ["Elif Yılmaz", 98, 95, 97, 99],
        ["Farid Haddad", 74, 69, 71, 77],
        ["Grace Mensah", 88, 84, 90, 86],
        ["Hiro Tanaka", 59, 64, 70, 62],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "A1", "values": rows}));
    for r in 2..=9 {
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=AVERAGE(B{r}:E{r})")}));
        ok &= run(
            s,
            "cell.set",
            json!({"cell": format!("G{r}"), "input": format!("=IFS(F{r}>=90,\"A\",F{r}>=80,\"B\",F{r}>=70,\"C\",F{r}>=60,\"D\",TRUE,\"F\")")}),
        );
    }
    ok &= run(s, "home.numberFormat", json!({"range": "F2:F9", "code": "0.0"}));
    ok &= run(s, "insert.table", json!({"range": "A1:G9", "style": "TableStyleLight9", "name": "Grades"}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 120}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "G2:G9", "rule": {"type": "cellIs", "operator": "equal", "value": "A", "preset": "greenFillDarkGreenText"}}),
    );
    ok &= run(s, "home.conditionalFormat", json!({"range": "F2:F9", "rule": {"type": "dataBar", "color": "#63BE7B"}}));
    ok
}

fn budget_ar(s: &mut Session) -> bool {
    let rows = json!([
        ["البند", "المخطط", "الفعلي", "الفرق", "نسبة الصرف"],
        ["الإيجار", 3000, 3000],
        ["المؤونة", 1800, 1954],
        ["الكهرباء والماء", 450, 410],
        ["المواصلات", 500, 560],
        ["الاتصالات والإنترنت", 300, 300],
        ["الصحة", 250, 190],
        ["التعليم", 700, 700],
        ["الترفيه", 400, 325],
        ["الادخار", 1500, 1500],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "A1", "values": [["الميزانية الشهرية"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "A1", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "A3", "values": rows}));
    for r in 4..=12 {
        ok &= run(s, "cell.set", json!({"cell": format!("D{r}"), "input": format!("=B{r}-C{r}")}));
        ok &= run(s, "cell.set", json!({"cell": format!("E{r}"), "input": format!("=C{r}/B{r}")}));
    }
    ok &= run(s, "range.setValues", json!({"range": "A13", "values": [["الإجمالي"]]}));
    for c in ["B", "C", "D"] {
        ok &= run(s, "cell.set", json!({"cell": format!("{c}13"), "input": format!("=SUM({c}4:{c}12)")}));
    }
    ok &= run(s, "cell.set", json!({"cell": "E13", "input": "=C13/B13"}));
    ok &= run(s, "home.cellStyle", json!({"range": "A3:E3", "name": "Heading 3"}));
    ok &= run(s, "home.cellStyle", json!({"range": "A13:E13", "name": "Total"}));
    ok &= run(s, "home.numberFormat", json!({"range": "B4:D13", "code": "#,##0"}));
    ok &= run(s, "home.numberFormat", json!({"range": "E4:E13", "code": "0%"}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 150}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:E", "width": 90}));
    ok &= run(s, "selection.set", json!({"range": "A3:C12"}));
    ok &= run(s, "insert.chart", json!({"type": "bar", "title": "المخطط مقابل الفعلي", "at": "G3", "width": 440, "height": 300}));
    ok &= run(s, "view.freezePanes", json!({"cell": "A4"}));
    ok &= run(s, "selection.set", json!({"cell": "A1"}));
    ok
}

fn attendance_ar(s: &mut Session) -> bool {
    let names = ["أحمد علي", "سارة محمد", "خالد يوسف", "نورة حسن", "مريم إبراهيم", "عمر فهد", "ليلى ناصر", "ياسر سالم"];
    let mut ok = run(s, "range.setValues", json!({"range": "A1", "values": [["جدول الحضور الأسبوعي"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "A1", "name": "Title"}));
    ok &= run(
        s,
        "range.setValues",
        json!({"range": "A3", "values": [["الاسم", "الأحد", "الاثنين", "الثلاثاء", "الأربعاء", "الخميس", "أيام الحضور"]]}),
    );
    for (i, name) in names.iter().enumerate() {
        let r = i + 4;
        let marks: Vec<&str> = (0..5).map(|d| if (i * 3 + d) % 7 == 0 { "غائب" } else { "حاضر" }).collect();
        ok &= run(s, "range.setValues", json!({"range": format!("A{r}"), "values": [[name, marks[0], marks[1], marks[2], marks[3], marks[4]]]}));
        ok &= run(s, "cell.set", json!({"cell": format!("G{r}"), "input": format!("=COUNTIF(B{r}:F{r},\"حاضر\")")}));
    }
    ok &= run(s, "home.cellStyle", json!({"range": "A3:G3", "name": "Heading 3"}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "B4:F11", "rule": {"type": "cellIs", "operator": "equal", "value": "غائب", "preset": "lightRedFillDarkRedText"}}),
    );
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 140}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:G", "width": 80}));
    ok &= run(s, "view.freezePanes", json!({"cell": "B4"}));
    ok &= run(s, "selection.set", json!({"cell": "A1"}));
    ok
}

fn sales_ar(s: &mut Session) -> bool {
    let rows = json!([
        ["المنطقة", "الربع الأول", "الربع الثاني", "الربع الثالث", "الربع الرابع", "الإجمالي"],
        ["الشمال", 48200, 51340, 56010, 61870],
        ["الجنوب", 39150, 37980, 42400, 45120],
        ["الشرق", 55300, 58910, 57230, 63480],
        ["الغرب", 61020, 64400, 70150, 76390],
        ["الوسط", 28740, 31260, 33980, 36510],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "A1", "values": [["لوحة المبيعات الفصلية"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "A1", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "A3", "values": rows}));
    for r in 4..=8 {
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=SUM(B{r}:E{r})")}));
    }
    ok &= run(s, "range.setValues", json!({"range": "A9", "values": [["الإجمالي"]]}));
    for c in ["B", "C", "D", "E", "F"] {
        ok &= run(s, "cell.set", json!({"cell": format!("{c}9"), "input": format!("=SUM({c}4:{c}8)")}));
    }
    ok &= run(s, "home.cellStyle", json!({"range": "A3:F3", "name": "Heading 3"}));
    ok &= run(s, "home.cellStyle", json!({"range": "A9:F9", "name": "Total"}));
    ok &= run(s, "home.numberFormat", json!({"range": "B4:F9", "code": "#,##0"}));
    ok &= run(s, "home.conditionalFormat", json!({"range": "F4:F8", "rule": {"type": "dataBar", "color": "#63BE7B"}}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 130}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:F", "width": 100}));
    ok &= run(s, "selection.set", json!({"range": "A3:E8"}));
    ok &= run(s, "insert.chart", json!({"type": "column", "title": "المبيعات حسب المنطقة", "at": "H3", "width": 460, "height": 290}));
    ok &= run(s, "selection.set", json!({"cell": "A1"}));
    ok
}

fn grades_ar(s: &mut Session) -> bool {
    let rows = json!([
        ["الطالب", "الواجب", "الاختبار النصفي", "المشروع", "النهائي", "المعدل", "التقدير"],
        ["أحمد علي", 92, 88, 95, 91],
        ["سارة محمد", 98, 95, 97, 99],
        ["خالد يوسف", 78, 82, 74, 80],
        ["نورة حسن", 85, 91, 89, 94],
        ["مريم إبراهيم", 88, 84, 90, 86],
        ["عمر فهد", 67, 72, 80, 70],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "A1", "values": rows}));
    for r in 2..=7 {
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=AVERAGE(B{r}:E{r})")}));
        ok &= run(
            s,
            "cell.set",
            json!({"cell": format!("G{r}"), "input": format!("=IFS(F{r}>=90,\"ممتاز\",F{r}>=80,\"جيد جدا\",F{r}>=70,\"جيد\",TRUE,\"مقبول\")")}),
        );
    }
    ok &= run(s, "home.numberFormat", json!({"range": "F2:F7", "code": "0.0"}));
    ok &= run(s, "home.cellStyle", json!({"range": "A1:G1", "name": "Heading 3"}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 130}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:G", "width": 100}));
    ok
}

/// A blank sheet (for callers that need one without a session).
pub fn blank_sheet(name: &str) -> Sheet {
    Sheet::new(name)
}
