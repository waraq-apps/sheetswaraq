//! Waraq: render real Arabic in the grid, editor, formula bar and a chart, and save screenshots.

use egui::{Key, vec2};
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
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
        .with_context_setup(gridcraft_ui_egui::framework::install_headless)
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
    h.run_steps(8);
    h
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
