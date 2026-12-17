//! Waraq design gate: the update control in its states (a newer version, checking, up to date),
//! Arabic and English, light and dark, at 100% and 150%, over the real sheet window.
//! Ignored by default; the build workflow runs it with `WARAQ_OUT` set.

use egui::vec2;
use serde_json::json;
use sheetswaraq_engine::Session;
use sheetswaraq_ui_egui::SheetApp;
use waraq_licence::ui::Lang;
use waraq_update_notice::{
    Config, Notice,
    ui::{CheckStatus, UpdateBar},
};

#[test]
#[ignore = "writes screenshots; run by the build workflow"]
fn design_gate_update_control() {
    let out = std::path::PathBuf::from(std::env::var("WARAQ_OUT").expect("WARAQ_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    for arabic in [true, false] {
        for dark in [false, true] {
            for scale in [1.0_f32, 1.5] {
                for (state, notice, status) in [
                    ("available", true, CheckStatus::Idle),
                    ("checking", false, CheckStatus::Checking),
                    ("uptodate", false, CheckStatus::UpToDate),
                ] {
                    let lang = if arabic { Lang::Ar } else { Lang::En };
                    let mut s = Session::new();
                    s.new_workbook();
                    s.execute("range.setValues", json!({"range": "A1", "values": [["A", "B"], [1, 2]]})).unwrap();
                    let mut cfg = Config::new("sheets", "0.20.10");
                    cfg.data_dir = std::env::temp_dir().join("waraq-gate-update");
                    let mut bar = UpdateBar::with_notice(cfg, notice.then(|| Notice { version: "0.20.11".into() })).with_hub(true);
                    bar.set_status(status.clone());
                    let mut app = SheetApp::new(s, Default::default());
                    app.update_icon = match state {
                        "available" => sheetswaraq_ui_egui::UpdateIcon::Available(1),
                        "checking" => sheetswaraq_ui_egui::UpdateIcon::Checking,
                        _ => sheetswaraq_ui_egui::UpdateIcon::Idle,
                    };
                    app.run("app.language.set", json!({"language": if arabic { "ar" } else { "en" }})).unwrap();
                    app.run("view.theme", json!({"mode": if dark { "dark" } else { "light" }})).unwrap();
                    let mut h = egui_kittest::Harness::builder()
                        .with_context_setup(sheetswaraq_ui_egui::framework::install_headless)
                        .with_size(vec2(1400.0, 520.0))
                        .with_pixels_per_point(scale)
                        .wgpu()
                        .build_ui_state(
                            move |ui, app: &mut (SheetApp, UpdateBar)| {
                                let ctx = ui.ctx().clone();
                                app.0.logic(&ctx);
                                let _ = app.1.show(ui, lang);
                                app.0.ui(ui);
                            },
                            (app, bar),
                        );
                    h.run_steps(10);
                    let tag = format!("{}-{}-{}", if arabic { "ar" } else { "en" }, if dark { "dark" } else { "light" }, (scale * 100.0) as u32);
                    h.render().expect("render").save(out.join(format!("update-{state}-{tag}.png"))).expect("save");
                }
            }
        }
    }
}
