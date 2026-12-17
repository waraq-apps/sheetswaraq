//! Waraq design gate: the screenshot set every build comes with, checked against
//! `design-gate-checklist.md` before anything is published.
//!
//! Home, settings, account, About, the save prompt and the grid with the advisor open, each in
//! Arabic and English, light and dark, at 100% and 150%. Ignored by default; the build workflow
//! runs it with `WARAQ_OUT` set and uploads the PNGs.

use egui::{Key, vec2};
use serde_json::{Value, json};
use sheetswaraq_engine::Session;
use sheetswaraq_ui_egui::SheetApp;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn workbook(arabic: bool) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let rows: Value = if arabic {
        json!([
            ["التاريخ", "المدينة", "المبلغ"],
            ["2026-03-05", "الرياض", 1200],
            ["2026-01-12", "جدة", 450],
            ["2026-02-20", "الدمام", 3100],
            ["2026-02-02", "الرياض", 800],
            ["2026-01-02", "جدة", 90]
        ])
    } else {
        json!([
            ["Date", "City", "Amount"],
            ["2026-03-05", "Riyadh", 1200],
            ["2026-01-12", "Jeddah", 450],
            ["2026-02-20", "Dammam", 3100],
            ["2026-02-02", "Riyadh", 800],
            ["2026-01-02", "Jeddah", 90]
        ])
    };
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute("selection.set", json!({"cell": "B2"})).unwrap();
    s
}

fn harness(s: Session, scale: f32) -> Harness {
    let mut h = egui_kittest::Harness::builder()
        .with_context_setup(sheetswaraq_ui_egui::framework::install_headless)
        .with_size(vec2(1400.0, 820.0))
        .with_pixels_per_point(scale)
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
    std::fs::create_dir_all(&out).unwrap();
    h.render().expect("render").save(out.join(format!("{name}.png"))).expect("save");
}

#[test]
#[ignore = "writes screenshots; run by the build workflow"]
fn design_gate_screens() {
    // A folder under the user's home, shown as «~/Documents» (no build-machine path on screen).
    let home = std::env::var("HOME").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    let dir = home.join("Documents");
    std::fs::create_dir_all(&dir).unwrap();
    for arabic in [true, false] {
        for dark in [false, true] {
            for scale in [1.0_f32, 1.5] {
                let tag = format!("{}-{}-{}", if arabic { "ar" } else { "en" }, if dark { "dark" } else { "light" }, (scale * 100.0) as u32);
                let mut h = harness(workbook(arabic), scale);
                h.state_mut().run("app.language.set", json!({"language": if arabic { "ar" } else { "en" }})).unwrap();
                h.state_mut().run("view.theme", json!({"mode": if dark { "dark" } else { "light" }})).unwrap();
                if arabic {
                    h.state_mut().session.execute("view.rightToLeft", json!({"on": true})).unwrap();
                }
                h.run_steps(10);
                // Something on the Home page, and a signed-in subscriber on the Account page.
                let name = if arabic { "تقرير المبيعات.xlsx" } else { "Sales report.xlsx" };
                let there = dir.join(name).to_string_lossy().into_owned();
                std::fs::write(&there, b"not a workbook").unwrap();
                h.state_mut().ui.recent = vec![there.clone()];
                h.state_mut().ui.pinned = vec![there];
                h.state_mut().licence = Some(sheetswaraq_ui_egui::LicenceSummary {
                    name: if arabic { "عبدالرحمن بن عبدالله المحمدي" } else { "Abdulrahman Al-Mohammadi" }.into(),
                    email: "abdulrahman.almohammadi.long.address@example.com".into(),
                    signed_in: true,
                    owner: false,
                    days_left: Some(23),
                    end: Some("2027-01-08".into()),
                });
                for (page, id, params) in [
                    ("home", "ui.backstage", json!({"page": "home"})),
                    ("settings", "ui.backstage", json!({"page": "options"})),
                    ("account", "ui.backstage", json!({"page": "account"})),
                    ("about", "ui.dialog", json!({"name": "about"})),
                ] {
                    if let Err(e) = h.state_mut().run(id, params) {
                        println!("SCREEN SKIPPED {page}-{tag}: {e}");
                        continue;
                    }
                    h.run_steps(8);
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    h.run_steps(4);
                    shot(&mut h, &format!("{page}-{tag}"));
                    if id == "ui.backstage" {
                        let _ = h.state_mut().run("ui.backstage", json!({"page": "close"}));
                    } else {
                        h.key_press(Key::Escape);
                    }
                    h.run_steps(4);
                }
                // The save prompt: a changed workbook asked about on the way out.
                h.state_mut().session.execute("range.setValues", json!({"range": "E1", "values": [["x"]]})).unwrap();
                h.state_mut().open_dialog("saveChanges", json!({"title": "Book1", "quit": false}));
                h.run_steps(8);
                shot(&mut h, &format!("save-prompt-{tag}"));
                h.key_press(Key::Escape);
                h.run_steps(4);
                // The main tool panel: the grid under the ribbon with the advisor open.
                h.state_mut().toggle_advisor();
                h.run_steps(6);
                h.state_mut().ask_advisor(if arabic { "ماذا أستطيع أن أفعل؟" } else { "What can I do?" });
                h.run_steps(8);
                shot(&mut h, &format!("grid-advisor-{tag}"));
            }
        }
    }
}
