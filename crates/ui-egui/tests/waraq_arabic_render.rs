//! Waraq: render real Arabic in the grid, editor, formula bar and a chart, and save screenshots.

use egui::{Key, vec2};
use sheetswaraq_engine::Session;
use sheetswaraq_ui_egui::SheetApp;
use serde_json::{Value, json};

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn session(font: Option<&str>, sheet_rtl: bool) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let steps = include_str!("../../../tools/waraq/arabic.jsonl");
    for line in steps.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let step: Value = serde_json::from_str(line).unwrap();
        let id = step["command"].as_str().unwrap();
        if let Err(e) = s.execute(id, step["params"].clone()) {
            println!("STEP FAILED {id}: {e}");
        }
    }
    if let Some(name) = font {
        s.execute("home.formatCells", json!({"range": "A1:D14", "style": {"font": {"name": name, "size": 14}}})).unwrap();
    }
    if sheet_rtl {
        s.execute("view.rightToLeft", json!({"on": true})).unwrap();
    }
    s
}

fn harness(s: Session) -> Harness {
    let mut h = egui_kittest::Harness::builder()
        .with_context_setup(sheetswaraq_ui_egui::framework::install_headless)
        .with_size(vec2(1400.0, 820.0))
        .wgpu()
        .build_ui_state(
            |ui, app: &mut SheetApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            SheetApp::new(s, Default::default()),
        );
    root_env(&mut h);
    h.run_steps(8);
    h
}

/// The root values the desktop app gives the shared components between frames (direction, theme),
/// as its `raw_input_hook` does; without them a language switch leaves egui's own widgets (check
/// boxes, combo arrows) laid out for the old direction. The design gate does the same.
fn root_env(h: &mut Harness) {
    h.run_steps(1);
    let ctx = h.ctx.clone();
    h.state_mut().before_input(&ctx);
}

fn shot(h: &mut Harness, name: &str) {
    let out = std::path::PathBuf::from(std::env::var("WARAQ_OUT").expect("WARAQ_OUT"));
    h.render().expect("render").save(out.join(format!("{name}.png"))).expect("save");
}

#[test]
#[ignore = "writes screenshots; run by the Waraq Arabic workflow"]
fn waraq_arabic_screens() {
    for (name, font, rtl) in [("ltr-default", None, false), ("rtl-default", None, true), ("rtl-plex", Some("IBM Plex Sans Arabic"), true)] {
        let mut h = harness(session(font, rtl));
        h.state_mut().session.execute("selection.set", json!({"cell": "A2"})).unwrap();
        h.run_steps(4);
        shot(&mut h, name);
        h.key_press(Key::F2);
        h.run_steps(4);
        shot(&mut h, &format!("{name}-editing"));
    }
}

/// The Arabic interface: ribbon tabs, a menu, File pages and the About window.
#[test]
#[ignore = "writes screenshots; run by the build workflow"]
fn waraq_arabic_interface_screens() {
    let mut h = harness(session(None, false));
    shot(&mut h, "ui-home-en");
    // An English workbook stays left to right; a sheet set to right-to-left by hand is mirrored.
    h.state_mut().session.execute("view.rightToLeft", json!({"on": true})).unwrap();
    h.run_steps(6);
    shot(&mut h, "ui-home-en-rtl-sheet");
    h.state_mut().session.execute("view.rightToLeft", json!({"on": false})).unwrap();
    h.run_steps(4);
    h.state_mut().run("app.language.set", json!({"language": "ar"})).unwrap();
    root_env(&mut h);
    // A new workbook in an Arabic interface is a right-to-left sheet.
    h.state_mut().session.execute("view.rightToLeft", json!({"on": true})).unwrap();
    h.run_steps(10);
    shot(&mut h, "ui-home");
    h.state_mut().session.execute("selection.set", json!({"range": "A2:B4", "active": "A2"})).unwrap();
    h.state_mut().session.execute("view.freezePanes", json!({"cell": "B2"})).unwrap();
    h.run_steps(6);
    shot(&mut h, "ui-rtl-grid-selected-frozen");
    h.state_mut().session.execute("view.freezePanes", json!({"cell": null})).ok();
    h.state_mut().session.execute("view.unfreezePanes", json!({})).ok();
    h.run_steps(4);
    // Something to show on the Home page: two recent workbooks (one gone) and a pinned one, and
    // the account of a signed-in subscriber.
    let dir = std::env::temp_dir().join("waraq-home-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let there = dir.join("تقرير المبيعات.xlsx").to_string_lossy().into_owned();
    std::fs::write(&there, b"not a workbook").unwrap();
    let gone = dir.join("خطة قديمة.xlsx").to_string_lossy().into_owned();
    h.state_mut().ui.recent = vec![there.clone(), gone];
    h.state_mut().ui.pinned = vec![there];
    h.state_mut().licence = Some(sheetswaraq_ui_egui::LicenceSummary {
        name: "مستخدم تجريبي".into(),
        email: "user@example.com".into(),
        signed_in: true,
        owner: false,
        days_left: Some(23),
        end: Some("2027-01-08".into()),
    });
    for (name, id, params) in [
        ("ui-insert", "ui.ribbonTab", json!({"tab": "Insert"})),
        ("ui-page-layout", "ui.ribbonTab", json!({"tab": "Page Layout"})),
        ("ui-formulas", "ui.ribbonTab", json!({"tab": "Formulas"})),
        ("ui-data", "ui.ribbonTab", json!({"tab": "Data"})),
        ("ui-review", "ui.ribbonTab", json!({"tab": "Review"})),
        ("ui-view", "ui.ribbonTab", json!({"tab": "View"})),
        ("ui-format-cells", "ui.dialog", json!({"name": "formatCells"})),
        ("ui-about", "ui.dialog", json!({"name": "about"})),
        ("ui-notices", "ui.dialog", json!({"name": "notices"})),
        ("ui-file-home", "ui.backstage", json!({"page": "home"})),
        ("ui-file-options", "ui.backstage", json!({"page": "options"})),
        ("ui-file-new", "ui.backstage", json!({"page": "new"})),
        ("ui-file-account", "ui.backstage", json!({"page": "account"})),
    ] {
        match h.state_mut().run(id, params) {
            Ok(_) => {
                h.run_steps(8);
                // The recent list hears from the file system on a thread of its own.
                std::thread::sleep(std::time::Duration::from_millis(300));
                h.run_steps(4);
                shot(&mut h, name);
            }
            Err(e) => println!("SCREEN SKIPPED {name}: {e}"),
        }
        if id == "ui.backstage" {
            let _ = h.state_mut().run("ui.backstage", json!({"page": "close"}));
        } else {
            h.key_press(Key::Escape);
        }
        h.run_steps(4);
    }
}

/// «المستشار»: the panel idle, asking, offering options with a preview, and after applying.
#[test]
#[ignore = "writes screenshots; run by the advisor workflow"]
fn waraq_advisor_screens() {
    use egui_kittest::kittest::Queryable;

    let mut s = Session::new();
    s.new_workbook();
    let rows = json!([
        ["التاريخ", "المدينة", "المبلغ"],
        ["2026-03-05", "الرياض", 1200],
        ["2026-01-12", "جدة", 450],
        ["2026-02-20", "الدمام", 3100],
        ["2026-02-02", "الرياض", 800],
        ["2026-01-02", "جدة", 90],
        ["2026-03-05", "الرياض", 1200]
    ]);
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute("home.formatCells", json!({"range": "A2:A7", "style": {"num_fmt": "dd/mm/yyyy"}})).ok();
    s.execute("selection.set", json!({"cell": "B2"})).unwrap();
    let mut h = harness(s);
    h.state_mut().run("app.language.set", json!({"language": "ar"})).unwrap();
    root_env(&mut h);
    h.state_mut().session.execute("view.rightToLeft", json!({"on": true})).unwrap();
    h.run_steps(8);
    h.state_mut().toggle_advisor();
    h.run_steps(6);
    shot(&mut h, "advisor-idle");
    h.state_mut().ask_advisor("ماذا أستطيع أن أفعل؟");
    h.run_steps(8);
    shot(&mut h, "advisor-gallery");
    h.state_mut().session.execute("range.setValues", json!({"range": "E2", "values": [["=SUM(C2:C6)"]]})).unwrap();
    h.state_mut().session.execute("selection.set", json!({"cell": "E2"})).unwrap();
    h.state_mut().ask_advisor("اشرح المعادلة");
    h.run_steps(8);
    shot(&mut h, "advisor-explain");
    h.state_mut().session.execute("range.setValues", json!({"range": "E2", "values": [[""]]})).unwrap();
    h.state_mut().session.execute("selection.set", json!({"cell": "C2"})).unwrap();
    // Said once, done at once: «تراجع» and what follows, no Apply.
    let ask = |h: &mut Harness, sentence: &str| {
        h.state_mut().ask_advisor(sentence);
        h.run_steps(8);
    };
    let press = |h: &mut Harness, label: &str| {
        h.query_all_by_label(label).next().unwrap_or_else(|| panic!("«{label}» is on screen")).click();
        h.run_steps(10);
    };
    // A chain of three, each run at once, then the history takes two back.
    ask(&mut h, "رتّب حسب التاريخ");
    shot(&mut h, "advisor-chain-1-sorted");
    press(&mut h, "حذف التكرار");
    shot(&mut h, "advisor-chain-2-removed");
    press(&mut h, "صف المجاميع");
    shot(&mut h, "advisor-chain-3-totals");
    h.query_all_by_label("تراجع").last().expect("an older entry").click();
    h.run_steps(10);
    shot(&mut h, "advisor-history-undone");
    h.state_mut().session.execute("selection.set", json!({"cell": "B2"})).unwrap();
    h.run_steps(8);
    shot(&mut h, "advisor-text-selected");
    // A chart and its own follow-ups.
    h.state_mut().session.execute("selection.set", json!({"cell": "C2"})).unwrap();
    ask(&mut h, "ارسم مخطط");
    shot(&mut h, "advisor-chart-done");
    press(&mut h, "ألوان المخطط");
    shot(&mut h, "advisor-chart-colours");
    ask(&mut h, "لخّص المبيعات حسب المدينة");
    shot(&mut h, "advisor-summary-done");
    ask(&mut h, "أبغى أصغّر الملف");
    shot(&mut h, "advisor-shrink-question");
    h.state_mut().run("app.language.set", json!({"language": "en"})).unwrap();
    root_env(&mut h);
    ask(&mut h, "filter المبلغ over 1000");
    shot(&mut h, "advisor-en-filter");
    // Asking for a tool: it is found, its tab shown and its list opened.
    h.state_mut().run("app.language.set", json!({"language": "ar"})).unwrap();
    root_env(&mut h);
    h.run_steps(10);
    for (sentence, name) in [("أداة البوردر", "advisor-tool-borders"), ("وين الفلتر تيبل", "advisor-tool-table"), ("وين التجميد", "advisor-tool-freeze"), ("zxqv", "advisor-tool-unsure")] {
        h.key_press(Key::Escape);
        h.run_steps(4);
        ask(&mut h, sentence);
        shot(&mut h, name);
    }
    // The list under the box, while typing.
    for (name, typed) in [("advisor-hints-borders", "حدود"), ("advisor-hints-typing", "شارت"), ("advisor-hints-slip", "تجمبد")] {
        h.key_press(Key::Escape);
        h.run_steps(4);
        h.state_mut().advisor_type(typed);
        h.run_steps(12);
        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        shot(&mut h, name);
    }
    h.state_mut().advisor_type("");
    h.run_steps(4);
    // «it»: the chart made above, changed without saying what.
    h.key_press(Key::Escape);
    h.run_steps(4);
    ask(&mut h, "ارسم مخطط");
    ask(&mut h, "اختار نمط اخر");
    shot(&mut h, "advisor-follow-style");
    ask(&mut h, "غير الجارت");
    shot(&mut h, "advisor-follow-type");
}

/// The Borders menu in English and Arabic, and the button's face after picking Thick Bottom Border.
#[test]
#[ignore = "writes screenshots; run by the build workflow"]
fn waraq_borders_screens() {
    use egui_kittest::kittest::Queryable as _;
    for lang in ["en", "ar"] {
        let mut h = harness(session(None, false));
        h.state_mut().run("app.language.set", json!({"language": lang})).unwrap();
        root_env(&mut h);
        h.run_steps(10);
        h.get_by_label("Border presets").click();
        h.run_steps(6);
        shot(&mut h, &format!("borders-menu-{lang}"));
        let thick = if lang == "ar" { sheetswaraq_ui_egui::i18n::Language::Ar.tr("Thick Bottom Border") } else { "Thick Bottom Border" };
        h.get_by_label(thick).click();
        h.run_steps(8);
        shot(&mut h, &format!("borders-face-{lang}"));
    }
}
