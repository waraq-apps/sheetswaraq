//! Every catalogue action, end to end: the sentence, the questions, the options, apply, undo.

use serde_json::{Value as Json, json};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::CellRef;
use waraq_advisor::{ActionDef, Advisor, Answers, Applied, Host, L, Proposal, Question, Slots, Stage};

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
fn ask(app: &mut SheetApp, done: &mut super::history::Done, sentence: &str) -> Advisor {
    let mut advisor = Advisor::new();
    let mut host = SheetsHost { app, done };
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
    let mut done = Default::default();
    let before = snapshot(&app);
    let mut advisor = ask(&mut app, &mut done, sentence);
    assert!(matches!(&advisor.stage, Stage::Done { action: found, .. } if found.id == action), "{sentence}: {:?} ({:?})", advisor.stage, advisor.problem);
    assert_ne!(snapshot(&app), before, "{sentence}: nothing changed");
    advisor.undo(&mut SheetsHost { app: &mut app, done: &mut done });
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
    let mut advisor = ask(&mut app, &mut Default::default(), "sort by المبلغ descending");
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
    let advisor = ask(&mut app, &mut Default::default(), "صدر PDF");
    assert!(matches!(&advisor.stage, Stage::Options { proposals, .. } if proposals.len() == 3 && proposals[0].payload["undoable"] == Json::Bool(false)));
}

#[test]
fn shrink_asks_the_size_and_measures() {
    let mut app = app();
    // Formatting left far below the data.
    app.run("home.formatCells", json!({"range": "A500:F900", "style": {"font": {"bold": true}}})).expect("format");
    let before = snapshot(&app);
    let mut advisor = ask(&mut app, &mut Default::default(), "أبغى أصغّر الملف");
    assert!(matches!(&advisor.stage, Stage::Done { action, .. } if action.id == "shrink_file"), "{:?} ({:?})", advisor.stage, advisor.problem);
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
        let mut done = Default::default();
        let mut advisor = Advisor::new();
        let mut host = DryHost(SheetsHost { app: &mut app, done: &mut done });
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

/// Answers as the real host does, but only pretends to run.
struct DryHost<'a>(SheetsHost<'a>);

impl Host for DryHost<'_> {
    fn catalogue(&self) -> &'static waraq_advisor::Catalogue {
        self.0.catalogue()
    }
    fn columns(&mut self) -> Vec<waraq_advisor::Column> {
        self.0.columns()
    }
    fn prefill(&mut self, action: &ActionDef, slots: &Slots) -> Answers {
        self.0.prefill(action, slots)
    }
    fn question(&mut self, action: &ActionDef, answers: &Answers) -> Result<Option<Question>, L> {
        self.0.question(action, answers)
    }
    fn proposals(&mut self, action: &ActionDef, answers: &Answers) -> Result<Vec<Proposal>, L> {
        self.0.proposals(action, answers)
    }
    fn apply(&mut self, _: &ActionDef, _: &Proposal) -> Result<Applied, L> {
        Ok(Applied { summary: L::same("dry"), undoable: false })
    }
    fn undo(&mut self) -> Result<(), L> {
        Ok(())
    }
}

/// What the data is, byte for byte.
fn bytes(app: &SheetApp) -> Vec<u8> {
    serde_json::to_vec(&*app.session.active().expect("a workbook").wb).expect("serialises")
}

fn three_actions(app: &mut SheetApp, done: &mut super::history::Done) -> Advisor {
    let mut advisor = Advisor::new();
    let mut host = SheetsHost { app, done };
    for action in ["remove_duplicates", "sort_by_date", "chart_create"] {
        advisor.suggest(catalogue::CATALOGUE.get(action).expect(action), &mut host);
        for _ in 0..4 {
            let value = match &advisor.stage {
                Stage::Ask { question, .. } => question.choices.first().map(|c| c.value.clone()),
                _ => None,
            };
            let Some(value) = value else { break };
            advisor.answer(value, &mut host);
        }
        assert!(matches!(advisor.stage, Stage::Done { .. }), "{action} runs at once: {:?} ({:?})", advisor.stage, advisor.problem);
    }
    assert_eq!(host.history().len(), 3);
    advisor
}

/// Deletions run at once too; three times Ctrl+Z puts every byte back.
#[test]
fn three_undos_restore_the_data() {
    let mut app = app();
    let original = bytes(&app);
    let mut done = Default::default();
    three_actions(&mut app, &mut done);
    assert_ne!(bytes(&app), original);
    for _ in 0..3 {
        app.run("edit.undo", json!({})).expect("undo");
    }
    assert!(bytes(&app) == original, "the data is not as it was");
    assert!(SheetsHost { app: &mut app, done: &mut done }.history().is_empty(), "nothing left to take back");
}

/// «تراجع» on an older entry takes back the ones after it as well, and no more.
#[test]
fn undoing_an_older_entry_takes_the_later_ones() {
    let mut app = app();
    let original = bytes(&app);
    let mut done = Default::default();
    let mut advisor = three_actions(&mut app, &mut done);
    let after_first = {
        app.run("edit.undo", json!({"steps": 2})).expect("undo");
        let b = bytes(&app);
        app.run("edit.redo", json!({"steps": 2})).expect("redo");
        b
    };
    let mut host = SheetsHost { app: &mut app, done: &mut done };
    advisor.undo_to(1, &mut host);
    assert_eq!(advisor.problem, None);
    assert_eq!(host.history().len(), 1);
    assert!(bytes(host.app) == after_first);
    advisor.undo_to(0, &mut host);
    assert!(bytes(host.app) == original);
}

/// The history shows ten; the program's undo stack keeps them all.
#[test]
fn the_history_shows_the_latest_ten() {
    let mut app = app();
    let original = bytes(&app);
    let mut done = Default::default();
    let mut advisor = Advisor::new();
    let mut host = SheetsHost { app: &mut app, done: &mut done };
    for _ in 0..12 {
        advisor.suggest(catalogue::CATALOGUE.get("sum_column").expect("sum"), &mut host);
        for _ in 0..3 {
            let value = match &advisor.stage {
                Stage::Ask { question, .. } => question.choices.first().map(|c| c.value.clone()),
                _ => None,
            };
            let Some(value) = value else { break };
            advisor.answer(value, &mut host);
        }
    }
    assert_eq!(host.history().len(), 10);
    app.run("edit.undo", json!({"steps": 12})).expect("undo");
    assert!(bytes(&app) == original);
}

/// Three steps, each offering what follows the one before; a new selection brings its own.
#[test]
fn suggestions_follow_the_work() {
    let mut app = app();
    let mut done = Default::default();
    app.session.execute("selection.set", json!({"cell": "C2"})).expect("select");
    let mut advisor = Advisor::new();
    let mut host = SheetsHost { app: &mut app, done: &mut done };
    let ids = |next: &[&ActionDef]| next.iter().map(|a| a.id.clone()).collect::<Vec<_>>();
    let step = |advisor: &mut Advisor, host: &mut SheetsHost, action: &str| {
        advisor.suggest(catalogue::CATALOGUE.get(action).expect(action), host);
        for _ in 0..4 {
            let value = match &advisor.stage {
                Stage::Ask { question, .. } => question.choices.first().map(|c| c.value.clone()),
                _ => None,
            };
            let Some(value) = value else { break };
            advisor.answer(value, host);
        }
        match &advisor.stage {
            Stage::Done { next, .. } => ids(next),
            other => panic!("{action}: {other:?} ({:?})", advisor.problem),
        }
    };
    let next = step(&mut advisor, &mut host, "chart_create");
    assert!(next.iter().any(|i| i == "chart_colors"), "{next:?}");
    let next = step(&mut advisor, &mut host, "chart_colors");
    assert!(next.iter().any(|i| i == "chart_new_sheet"), "{next:?}");
    step(&mut advisor, &mut host, "chart_new_sheet");
    assert_eq!(host.app.session.active().map(|d| d.wb.sheets.len()), Some(2));
    host.app.session.execute("sheet.activate", json!({"sheet": 0})).expect("back");
    let next = step(&mut advisor, &mut host, "pivot_table");
    assert!(next.iter().any(|i| i == "pivot_average"), "{next:?}");
    step(&mut advisor, &mut host, "pivot_average");
    let Stage::Done { context, .. } = &advisor.stage else { unreachable!() };
    assert_eq!(*context, host.context());
    host.app.session.execute("sheet.activate", json!({"sheet": 0})).expect("back");
    host.app.session.execute("selection.set", json!({"cell": "A2"})).expect("select");
    let Stage::Done { context, .. } = &advisor.stage else { unreachable!() };
    assert_ne!(*context, host.context(), "moving the selection brings back its own suggestions");
}

/// The demo: a summary by client, computed from the data, on the cards before anything changes.
#[test]
fn a_summary_shows_each_total() {
    let mut app = app();
    let advisor = ask(&mut app, &mut Default::default(), "لخّص المبلغ حسب العميل");
    let Stage::Done { proposals, lead, .. } = &advisor.stage else { panic!("{:?} {:?}", advisor.stage, advisor.problem) };
    assert_eq!(proposals.len(), 3);
    assert!(proposals[0].estimate.ar.contains("7,400"), "{}", proposals[0].estimate.ar);
    assert!(lead.as_ref().is_some_and(|l| l.ar.contains('3')));
}

/// «تراجع» goes back to before the action, so an edit made after it goes too (the panel says so).
#[test]
fn undo_after_a_later_edit_takes_both() {
    let mut app = app();
    let original = bytes(&app);
    let mut done = Default::default();
    let mut advisor = ask(&mut app, &mut done, "ثبت العنوان");
    app.run("cell.set", json!({"cell": "E1", "input": "x"})).expect("edit");
    advisor.undo(&mut SheetsHost { app: &mut app, done: &mut done });
    assert_eq!(advisor.problem, None);
    assert!(bytes(&app) == original);
    advisor.undo_to(0, &mut SheetsHost { app: &mut app, done: &mut done });
    assert!(advisor.problem.is_some(), "there is nothing left");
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
        ("اعمل قائمة منسدلة", "dropdown_list"),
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
        let mut done = Default::default();
        let before = snapshot(&app);
        let mut advisor = Advisor::new();
        let mut host = SheetsHost { app: &mut app, done: &mut done };
        advisor.ask(sentence, &mut host);
        let first = match &advisor.stage {
            Stage::Choose(m) => format!("asked-which {:?}", m.iter().map(|m| m.action.id.as_str()).collect::<Vec<_>>()),
            Stage::Ask { action, .. } => format!("question {}", action.id),
            Stage::Options { action, proposals, .. } => format!("options {} x{}", action.id, proposals.len()),
            Stage::Explain { action, .. } => format!("explained {}", action.id),
            Stage::Gallery(_) => "gallery".to_string(),
            Stage::Tool(found) => format!("tool {:?}", found.opened.as_ref().map(|t| &t.id)),
            Stage::Guide { action, .. } => format!("steps-only {}", action.id),
            Stage::Done { action, .. } => format!("done {}", action.id),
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
            Stage::Options { action, .. } | Stage::Guide { action, .. } | Stage::Done { action, .. } | Stage::Explain { action, .. } => action.id.clone(),
            Stage::Ask { action, .. } => format!("{} (still asking)", action.id),
            _ => String::new(),
        };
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
            let mut done = Default::default();
            let mut advisor = Advisor::new();
            let mut host = SheetsHost { app: &mut app, done: &mut done };
            advisor.ask(&sentence.ar, &mut host);
            let straight = matches!(advisor.stage, Stage::Ask { .. } | Stage::Options { .. } | Stage::Done { .. } | Stage::Guide { .. } | Stage::Explain { .. }) || matches!(&advisor.stage, Stage::Tool(found) if found.opened.is_some());
            assert!(straight, "{}: {:?} {:?}", sentence.ar, advisor.stage, advisor.problem);
        }
    }
}

/// Chips follow the selection, and a chip asks nothing the cursor already says.
#[test]
fn suggestions_follow_the_selection() {
    let mut app = app();
    let mut done = Default::default();
    app.session.execute("selection.set", json!({"cell": "C2"})).expect("select");
    let mut host = SheetsHost { app: &mut app, done: &mut done };
    let ids: Vec<&str> = host.suggestions().iter().map(|a| a.id.as_str()).collect();
    assert!(ids.contains(&"sum_column") && ids.len() >= 3, "{ids:?}");
    let mut advisor = Advisor::new();
    advisor.suggest(catalogue::CATALOGUE.get("sum_column").expect("sum"), &mut host);
    assert!(matches!(&advisor.stage, Stage::Done { next, .. } if !next.is_empty()), "{:?}", advisor.stage);
    advisor.ask("وش تقدر", &mut host);
    assert!(matches!(&advisor.stage, Stage::Gallery(groups) if groups.len() > 3), "{:?}", advisor.stage);
}

/// The requests of tools_requests.tsv: each must end on its tool, and no other.
#[test]
fn every_tool_request_opens_its_tool() {
    let cases: Vec<(&str, &str)> = include_str!("tools_requests.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).collect();
    assert!(cases.len() >= 150, "{}", cases.len());
    let mut failed = Vec::new();
    for (request, want) in &cases {
        let mut app = app();
        let mut done = Default::default();
        let mut advisor = Advisor::new();
        advisor.ask(request, &mut SheetsHost { app: &mut app, done: &mut done });
        let got = match &advisor.stage {
            Stage::Tool(found) => found.opened.as_ref().map(|t| t.id.clone()),
            _ => None,
        };
        if got.as_deref() != Some(format!("tool:{want}").as_str()) {
            failed.push(format!("{request}: {got:?}, not {want}"));
        }
    }
    println!("TOOLS| {} of {} requests opened the right tool", cases.len() - failed.len(), cases.len());
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Every tool of the index, opened in a window: its button is there to be pointed at, and a
/// dropdown really opens.
#[test]
fn every_tool_is_found_on_its_tab() {
    let mut failed = Vec::new();
    for tool in super::tools::TOOLS.iter().filter(|t| !t.anchor.is_empty() && !t.open.starts_with("N:")) {
        let mut app = app();
        if tool.tab == "Table Design" {
            app.session.execute("home.formatAsTable", json!({"range": "A1:C6"})).expect("a table");
        }
        if tool.tab == "Chart Design" {
            app.session.execute("insert.chart", json!({"range": "B1:C6", "type": "column"})).expect("a chart");
            let id = app.session.active().and_then(|d| d.wb.active()).and_then(|s| s.charts.first()).map(|c| c.id);
            app.select_object_id(id);
        }
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let frame = |app: &mut SheetApp| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            });
            out.textures_delta.clear();
        };
        // The first frames only set the fonts up.
        for _ in 0..3 {
            frame(&mut app);
        }
        super::tools::open(&mut app, &format!("tool:{}", tool.name_en));
        for _ in 0..3 {
            frame(&mut app);
        }
        let spot = ctx.data(|d| d.get_temp::<crate::widgets::Spot>(crate::widgets::spot_id()));
        // Dialog tools close the pointer's popup but the button is still marked.
        if !spot.is_some_and(|s| s.hit) {
            failed.push(format!("{}: «{}» not on {}", tool.name_en, tool.anchor, tool.tab));
        } else if tool.open == "P" && !egui::Popup::is_any_open(&ctx) {
            failed.push(format!("{}: its list did not open", tool.name_en));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// «غير الجارت», «اختار نمط اخر» and the other follow-ups of followups.tsv.
#[test]
fn follow_ups_act_on_what_is_there() {
    let cases: Vec<Vec<&str>> = include_str!("followups.tsv").lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    assert!(cases.len() >= 52, "{}", cases.len());
    let mut failed = Vec::new();
    for case in &cases {
        let &[there, sentence, want] = case.as_slice() else { panic!("{case:?}") };
        let mut app = app();
        let mut done = Default::default();
        let mut advisor = Advisor::new();
        let mut host = SheetsHost { app: &mut app, done: &mut done };
        match there {
            "chart" => advisor.ask("ارسم مخطط", &mut host),
            "table" => {
                host.app.session.execute("home.formatAsTable", json!({"range": "A1:C6"})).expect("a table");
            }
            _ => {}
        }
        advisor.ask(sentence, &mut host);
        let got = match &advisor.stage {
            Stage::Done { action, .. } => action.id.clone(),
            Stage::Tool(found) => found.opened.as_ref().map(|t| t.id.clone()).unwrap_or_default(),
            other => format!("{other:?}").chars().take(60).collect(),
        };
        let wanted = match want {
            "type" => "tool:Change Chart Type",
            "style" => "chart_next_style",
            "color" => "chart_next_color",
            "table" => "tool:Table Styles",
            _ => "tool:Fill Color",
        };
        if got != wanted {
            failed.push(format!("{sentence}: {got}, not {wanted} ({:?})", advisor.problem));
        }
    }
    println!("FOLLOW| {} of {} follow-ups did what was meant", cases.len() - failed.len(), cases.len());
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// «نمط آخر» again and again keeps changing the chart, and each is taken back.
#[test]
fn another_style_keeps_cycling_and_undoes() {
    let mut app = app();
    let mut done = Default::default();
    let mut advisor = Advisor::new();
    let mut host = SheetsHost { app: &mut app, done: &mut done };
    advisor.ask("ارسم مخطط", &mut host);
    let style = |host: &SheetsHost<'_>| host.app.session.active().and_then(|d| d.wb.active()).and_then(|s| s.charts.first()).map(|c| c.style).expect("a chart");
    let look = |host: &SheetsHost<'_>| {
        let chart = host.app.session.active().and_then(|d| d.wb.active()).and_then(|s| s.charts.first()).expect("a chart");
        format!("{:?} {} {} {:?}", chart.legend, chart.data_labels, chart.gridlines, chart.series.iter().map(|s| &s.color).collect::<Vec<_>>())
    };
    let drawn = look(&host);
    let first = style(&host);
    advisor.ask("اختار نمط اخر", &mut host);
    let second = style(&host);
    assert_ne!(look(&host), drawn, "another style has to be seen");
    advisor.ask("غيره", &mut host);
    let third = style(&host);
    assert!(first != second && second != third, "{first} {second} {third}");
    advisor.undo(&mut host);
    assert_eq!(style(&host), second);
}

/// Suggestions come quickly, and what was asked for is among them.
#[test]
fn suggestions_are_quick_and_on_the_mark() {
    let index: &waraq_advisor::Index = &super::hints::INDEX;
    let requests: Vec<(&str, &str)> = include_str!("tools_requests.tsv").lines().filter_map(|l| l.split_once('\t')).collect();
    let mut slowest = std::time::Duration::ZERO;
    let mut missed = Vec::new();
    for (request, tool) in &requests {
        let began = std::time::Instant::now();
        let hints = index.suggest(request, waraq_advisor::LIMIT);
        slowest = slowest.max(began.elapsed());
        assert!(hints.len() <= waraq_advisor::LIMIT);
        if !hints.iter().any(|h| h.name.en == *tool) {
            missed.push(format!("{request} -> {tool}"));
        }
    }
    let found = requests.len() - missed.len();
    println!("HINTS| {found} of {} requests list the tool; slowest {slowest:?}", requests.len());
    println!("HINTS missed| {}", missed.join(" ; "));
    assert!(slowest < std::time::Duration::from_millis(50), "{slowest:?}");
    assert!(found * 10 >= requests.len() * 8, "{found}: {}", missed.join("\n"));
}

#[test]
fn borders_bring_their_relatives() {
    let hints = super::hints::INDEX.suggest("حدود", waraq_advisor::LIMIT);
    let names: Vec<&str> = hints.iter().map(|h| h.name.en.as_str()).collect();
    for wanted in ["Borders", "Line Style", "Line Color", "Cell Styles"] {
        assert!(names.contains(&wanted), "{wanted}: {names:?}");
    }
}

/// Down and Enter run the line, Tab writes it in the box.
#[test]
fn the_list_is_driven_from_the_keyboard() {
    let mut app = app();
    let mut done = Default::default();
    let mut advisor = Advisor::new();
    let mut host = SheetsHost { app: &mut app, done: &mut done };
    advisor.input = "حدود".to_string();
    assert!(advisor.typing.follow(&advisor.input, 0.0, host.index()).is_some(), "it waits for a pause");
    assert!(advisor.typing.follow(&advisor.input, 0.2, host.index()).is_none());
    assert!(!advisor.typing.hints.is_empty());
    advisor.typing.step(true);
    advisor.take_hint(0, &mut host);
    assert!(matches!(&advisor.stage, Stage::Tool(found) if found.opened.is_some()), "{:?}", advisor.stage);
    assert!(advisor.input.is_empty() && advisor.typing.hints.is_empty());
}
