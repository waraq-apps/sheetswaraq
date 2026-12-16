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

/// The twenty things people ask of a spreadsheet, said as a first-time user would: what the advisor
/// does with each. Printed, not asserted; `WALK` lines are the score sheet.
#[test]
fn walkthrough_of_common_tasks() {
    const TASKS: [(&str, &str); 20] = [
        ("اجمع العمود", "sum_column"),
        ("احسب المتوسط", "average_column"),
        ("رتب البيانات", "sort_data"),
        ("صف البيانات", "filter_data"),
        ("احذف المكرر", "remove_duplicates"),
        ("لون القيم العالية", "color_top10|color_above_average|color_greater_than"),
        ("ارسم مخطط", "chart_create"),
        ("سو جدول محوري", "pivot_table"),
        ("ثبت صف العناوين", "freeze_header"),
        ("نسق كجدول", "format_as_table"),
        ("دالة البحث", "lookup_value"),
        ("قسم النص", "split_column"),
        ("احسب العمر من تاريخ الميلاد", "age_from_date"),
        ("حول لأرقام بفاصلة وخانتين", "two_decimals|number_format|thousands_format"),
        ("حط صف المجموع", "totals_row"),
        ("ابحث واستبدل", "find_replace"),
        ("قائمة منسدلة", "dropdown_list"),
        ("احم الورقة", "protect_sheet"),
        ("جهز للطباعة", "print_ready"),
        ("اشرح المعادلة", "explain_formula|explain_formula_guide"),
    ];
    for (n, (sentence, wanted)) in TASKS.iter().enumerate() {
        let wanted: Vec<&str> = wanted.split('|').collect();
        let mut app = app();
        app.session.execute("range.setValues", json!({"range": "D2", "values": [["=SUM(C2:C6)"]]})).ok();
        if sentence.starts_with("اشرح") {
            app.session.execute("selection.set", json!({"cell": "D2"})).expect("select");
        }
        let mut mark = None;
        let before = snapshot(&app);
        let mut advisor = Advisor::new();
        let mut host = SheetsHost { app: &mut app, mark: &mut mark };
        advisor.ask(sentence, &mut host);
        let first = match &advisor.stage {
            Stage::Choose(m) => format!("asked-which {:?}", m.iter().map(|m| m.action.id.as_str()).collect::<Vec<_>>()),
            Stage::Ask { action, .. } => format!("question {}", action.id),
            Stage::Options { action, proposals, .. } => format!("options {} x{}", action.id, proposals.len()),
            Stage::Guide { action, .. } => format!("steps-only {}", action.id),
            Stage::Done { .. } => "done".to_string(),
            Stage::Idle => format!("stopped: {}", advisor.problem.as_ref().map_or("", |p| p.ar.as_str())),
        };
        for _ in 0..6 {
            match &advisor.stage {
                Stage::Choose(m) => {
                    let Some(pick) = m.iter().find(|m| wanted.contains(&m.action.id.as_str())).map(|m| m.action) else { break };
                    advisor.pick(pick, &mut host);
                }
                Stage::Ask { question, .. } => {
                    let Some(value) = question.choices.first().map(|c| c.value.clone()) else { break };
                    advisor.answer(value, &mut host);
                }
                _ => break,
            }
        }
        let reached = match &advisor.stage {
            Stage::Options { action, .. } | Stage::Guide { action, .. } => action.id.clone(),
            Stage::Ask { action, .. } => format!("{} (still asking)", action.id),
            _ => String::new(),
        };
        advisor.apply(&mut host);
        let applied = matches!(advisor.stage, Stage::Done { .. });
        let changed = snapshot(&app) != before;
        println!("WALK|{}|{sentence}|{first}|reached={reached}|right={}|applied={applied}|changed={changed}", n + 1, wanted.contains(&reached.as_str()));
    }
}

/// What the gallery offers must work: no «did you mean», no dead end.
#[test]
fn every_gallery_example_goes_straight_to_its_answer() {
    for (_, sentences) in super::discover::gallery() {
        for sentence in sentences {
            let mut app = app();
            app.session.execute("range.setValues", json!({"range": "D2", "values": [["=SUM(C2:C6)"]]})).ok();
            if sentence.ar.starts_with("اشرح") {
                app.session.execute("selection.set", json!({"cell": "D2"})).expect("select");
            }
            let mut mark = None;
            let mut advisor = Advisor::new();
            let mut host = SheetsHost { app: &mut app, mark: &mut mark };
            advisor.ask(&sentence.ar, &mut host);
            let straight = matches!(advisor.stage, Stage::Ask { .. } | Stage::Options { .. } | Stage::Guide { .. } | Stage::Explain { .. });
            assert!(straight, "{}: {:?} {:?}", sentence.ar, advisor.stage, advisor.problem);
        }
    }
}

/// Chips follow the selection, and a chip asks nothing the cursor already says.
#[test]
fn suggestions_follow_the_selection() {
    let mut app = app();
    let mut mark = None;
    app.session.execute("selection.set", json!({"cell": "C2"})).expect("select");
    let mut host = SheetsHost { app: &mut app, mark: &mut mark };
    let ids: Vec<&str> = host.suggestions().iter().map(|a| a.id.as_str()).collect();
    assert!(ids.contains(&"sum_column") && ids.len() >= 3, "{ids:?}");
    let mut advisor = Advisor::new();
    advisor.suggest(catalogue::CATALOGUE.get("sum_column").expect("sum"), &mut host);
    assert!(matches!(advisor.stage, Stage::Options { .. }), "{:?}", advisor.stage);
    advisor.apply(&mut host);
    assert!(matches!(&advisor.stage, Stage::Done { next, .. } if !next.is_empty()), "{:?}", advisor.stage);
    advisor.ask("وش تقدر", &mut host);
    assert!(matches!(&advisor.stage, Stage::Gallery(groups) if groups.len() > 3), "{:?}", advisor.stage);
}
