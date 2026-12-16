//! Every catalogue action, end to end: the sentence, the questions, the options, apply, undo.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::CellRef;
use waraq_advisor::{Advisor, Host, Stage};

use super::{SheetsHost, catalogue};
use crate::SheetApp;

fn app() -> SheetApp {
    let mut s = Session::new();
    s.new_workbook();
    let rows = json!([
        ["التاريخ", "العميل", "المبلغ"],
        ["2026-03-05", "سالم الأول", 1200],
        ["2026-01-12", "منى الثانية", 450],
        ["2026-02-20", "سالم الأول", 3100],
        ["2026-02-20", "سالم الأول", 3100],
        ["2026-01-02", "هدى الثالثة", 90]
    ]);
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).expect("sample data");
    s.execute("home.formatCells", json!({"range": "A2:A6", "style": {"num_fmt": "dd/mm/yyyy"}})).ok();
    s.execute("selection.set", json!({"cell": "B2"})).expect("select");
    SheetApp::new(s, Default::default())
}

/// What an action may change, in a form two states can be compared by.
fn snapshot(app: &SheetApp) -> String {
    let d = app.session.active().expect("a workbook");
    let sheets: Vec<String> = d
        .wb
        .sheets
        .iter()
        .map(|sh| {
            let mut cells: Vec<String> = sh.cells.iter().map(|(at, c)| format!("{}={:?}/{:?}/{:?}", at.a1(), c.value, c.formula.is_some(), c.style)).collect();
            cells.sort();
            let hidden: Vec<u32> = (0..20).filter(|r| sh.is_row_hidden(*r)).collect();
            format!(
                "{} {cells:?} {hidden:?} {:?} {:?} {:?} tables={} charts={} rules={}",
                sh.name,
                sh.cols,
                sh.rows,
                sh.freeze,
                sh.tables.len(),
                sh.charts.len(),
                sh.cond_formats.len()
            )
        })
        .collect();
    sheets.join("\n")
}

/// Asks, answers each question with its first choice, and returns the advisor at its options.
fn ask(app: &mut SheetApp, mark: &mut Option<super::Mark>, sentence: &str) -> Advisor {
    let mut advisor = Advisor::new();
    let mut host = SheetsHost { app, mark };
    advisor.ask(sentence, &mut host);
    for _ in 0..5 {
        let value = match &advisor.stage {
            Stage::Ask { question, .. } => question.choices.first().map(|c| c.value.clone()),
            Stage::Choose(matches) => {
                let first = matches[0].action;
                advisor.pick(first, &mut host);
                continue;
            }
            _ => None,
        };
        let Some(value) = value else { break };
        advisor.answer(value, &mut host);
    }
    advisor
}

/// Applies the first option and takes it back; the workbook must change and then return.
fn round_trip(sentence: &str, action: &str) {
    let mut app = app();
    let mut mark = None;
    let before = snapshot(&app);
    let mut advisor = ask(&mut app, &mut mark, sentence);
    match &advisor.stage {
        Stage::Options { action: found, proposals, .. } => {
            assert_eq!(found.id, action, "{sentence}");
            assert!(!proposals.is_empty(), "{sentence}: no options");
        }
        other => panic!("{sentence}: expected options, got {other:?} ({:?})", advisor.problem),
    }
    assert_eq!(snapshot(&app), before, "{sentence}: previewing must not change the workbook");
    advisor.apply(&mut SheetsHost { app: &mut app, mark: &mut mark });
    assert_eq!(advisor.problem, None, "{sentence}: apply");
    assert_ne!(snapshot(&app), before, "{sentence}: apply changed nothing");
    advisor.undo(&mut SheetsHost { app: &mut app, mark: &mut mark });
    assert_eq!(advisor.problem, None, "{sentence}: undo");
    assert_eq!(snapshot(&app), before, "{sentence}: one undo restores everything");
}

#[test]
fn sort_by_date() {
    round_trip("رتّب حسب التاريخ", "sort_by_date");
}

#[test]
fn sort_in_english_takes_the_direction_from_the_sentence() {
    let mut app = app();
    let mut advisor = ask(&mut app, &mut None, "sort by المبلغ descending");
    advisor.apply(&mut SheetsHost { app: &mut app, mark: &mut None });
    let sh = app.session.active().and_then(|d| d.wb.active()).expect("sheet");
    assert_eq!(sh.value(CellRef::new(1, 2)).as_f64(), Some(3100.0));
}

#[test]
fn filter_above_a_number() {
    round_trip("صفي المبلغ أكبر من 1000", "filter_data");
}

#[test]
fn remove_duplicates() {
    round_trip("احذف المكرر", "remove_duplicates");
}

#[test]
fn format_as_table() {
    round_trip("سوّ جدول من هذي الأرقام", "format_as_table");
}

#[test]
fn insert_chart() {
    round_trip("ارسم مخطط", "chart_create");
}

#[test]
fn pivot_summary() {
    round_trip("لخّص المبلغ حسب العميل", "summary_by_group");
}

#[test]
fn conditional_colours() {
    round_trip("لون المبلغ", "conditional_colors");
}

#[test]
fn freeze_header() {
    round_trip("ثبت العنوان", "freeze_header");
}

#[test]
fn split_column() {
    round_trip("قسم العمود", "split_column");
}

#[test]
fn merge_columns() {
    round_trip("ادمج العمودين", "merge_columns");
}

#[test]
fn number_format() {
    round_trip("نسق الأرقام", "number_format");
}

#[test]
fn date_format() {
    round_trip("تنسيق التاريخ", "date_format");
}

#[test]
fn totals_row() {
    round_trip("صف المجموع", "totals_row");
    round_trip("اجمع المبلغ", "sum_column");
}

#[test]
fn fit_columns() {
    round_trip("وسع الأعمدة", "autofit_columns");
}

#[test]
fn clear_formatting() {
    round_trip("امسح التنسيق", "clear_formats");
}

#[test]
fn pdf_options_are_measured() {
    let mut app = app();
    let advisor = ask(&mut app, &mut None, "صدر PDF");
    assert!(matches!(&advisor.stage, Stage::Options { proposals, .. } if proposals.len() == 3 && proposals[0].payload["undoable"] == Json::Bool(false)));
}

#[test]
fn shrink_asks_the_size_and_measures() {
    let mut app = app();
    // Formatting left far below the data.
    app.run("home.formatCells", json!({"range": "A500:F900", "style": {"font": {"bold": true}}})).expect("format");
    let before = snapshot(&app);
    let mut advisor = ask(&mut app, &mut None, "أبغى أصغّر الملف");
    match &advisor.stage {
        Stage::Options { action, .. } => assert_eq!(action.id, "shrink_file"),
        other => panic!("expected options, got {other:?} ({:?})", advisor.problem),
    }
    let mut mark = None;
    advisor.apply(&mut SheetsHost { app: &mut app, mark: &mut mark });
    assert_ne!(snapshot(&app), before);
}

#[test]
fn the_catalogue_loads() {
    assert!(catalogue::CATALOGUE.actions.len() > 500);
}

/// Every action the app claims to run either asks a question or offers something on ordinary data,
/// and says why when it can't; none of them changes the workbook before Apply.
#[test]
fn every_runnable_action_answers_on_sample_data() {
    let mut app = app();
    let before = snapshot(&app);
    let mut broken = Vec::new();
    for action in catalogue::CATALOGUE.actions.iter().filter(|a| a.guide().is_none()) {
        let mut mark = None;
        let mut advisor = Advisor::new();
        let mut host = SheetsHost { app: &mut app, mark: &mut mark };
        advisor.pick(action, &mut host);
        for _ in 0..5 {
            let Stage::Ask { question, .. } = &advisor.stage else { break };
            let value = question.choices.first().map_or_else(|| if question.free == Some(waraq_advisor::Free::Text) { json!("x") } else { json!(2) }, |c| c.value.clone());
            advisor.answer(value, &mut host);
        }
        let internal = advisor.problem.as_ref().is_some_and(|p| p.en.contains("unknown command") || p.en.contains("missing"));
        if internal || matches!(advisor.stage, Stage::Ask { .. }) {
            broken.push(format!("{}: {:?}", action.id, advisor.problem));
        }
        assert!(host.columns().len() == 3, "{}: the data changed", action.id);
    }
    assert_eq!(snapshot(&app), before);
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// The demo: a summary by client, computed from the data, on the cards before anything changes.
#[test]
fn a_summary_shows_each_total() {
    let mut app = app();
    let advisor = ask(&mut app, &mut None, "لخّص المبلغ حسب العميل");
    let Stage::Options { proposals, lead, .. } = &advisor.stage else { panic!("{:?} {:?}", advisor.stage, advisor.problem) };
    assert_eq!(proposals.len(), 3);
    assert!(proposals[0].estimate.ar.contains("7,400"), "{}", proposals[0].estimate.ar);
    assert!(lead.as_ref().is_some_and(|l| l.ar.contains('3')));
}

#[test]
fn an_edit_after_applying_stops_one_click_undo() {
    let mut app = app();
    let mut mark = None;
    let mut advisor = ask(&mut app, &mut mark, "ثبت العنوان");
    advisor.apply(&mut SheetsHost { app: &mut app, mark: &mut mark });
    app.run("cell.set", json!({"cell": "E1", "input": "x"})).expect("edit");
    advisor.undo(&mut SheetsHost { app: &mut app, mark: &mut mark });
    assert!(advisor.problem.is_some());
}

/// Alt+Q opens and closes the panel; Ctrl+K is still Insert Link.
#[test]
fn alt_q_opens_and_closes_the_advisor() {
    let mut h = egui_kittest::Harness::builder()
        .with_context_setup(crate::framework::install_headless)
        .with_size(egui::vec2(1200.0, 800.0))
        .build_ui_state(
            |ui, app: &mut SheetApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app(),
        );
    h.run_steps(3);
    for open in [true, false] {
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::Q);
        h.run_steps(3);
        assert_eq!(h.state().advisor_open(), open);
    }
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run_steps(3);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name.as_str()), Some("insertLink"));
}
