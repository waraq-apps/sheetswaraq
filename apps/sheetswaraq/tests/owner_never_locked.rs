//! The licence lock never shuts the owner out: an owner token keeps the program fully editable at
//! any date, while an ended trial locks it (so the test would notice a gate that stopped asking).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use base64::{Engine, engine::general_purpose::STANDARD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use serde_json::{Value, json};
use sheetswaraq_engine::Session;
use sheetswaraq_ui_egui::i18n::Language;
use sheetswaraq_ui_egui::{Services, SheetApp};
use waraq_licence::token::{b64url, format_day};
use waraq_licence::ui::{AppName, Gate};
use waraq_licence::{Config, Licence, Mode};

const DAY: i64 = 86_400;
/// 2026-12-15, noon UTC.
const NOW: i64 = 1_797_336_000;

fn key() -> SigningKey {
    SigningKey::from_slice(&[7u8; 32]).unwrap()
}

fn sign(payload: &Value) -> String {
    let body = b64url(payload.to_string().as_bytes());
    let sig: Signature = key().sign(body.as_bytes());
    format!("{body}.{}", b64url(&sig.to_bytes()))
}

/// A licence for the `sheets` program with its own data folder, a throw-away key and a clock.
fn licence(clock: &'static AtomicU64) -> Licence {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!("sheetswaraq-licence-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    std::fs::create_dir_all(&dir).unwrap();
    let point = key().verifying_key().to_encoded_point(false);
    let mut cfg = Config::new("sheets", "0.0.0");
    cfg.data_dir = dir;
    // Nothing listens here: the test never talks to the real site.
    cfg.api_base = "http://127.0.0.1:9".into();
    cfg.public_key = STANDARD.encode(&point.as_bytes()[1..]);
    cfg.test_key = None;
    cfg.bypass = false;
    cfg.clock = Arc::new(move || clock.load(Ordering::SeqCst) as i64);
    Licence::new(cfg)
}

fn token(l: &Licence, plan: Value, owner: bool) -> String {
    sign(&json!({
        "v": 1, "sub": "owner@example.com", "name": "Owner", "deviceId": l.device_id(),
        "products": { "sheets": plan }, "iat": NOW,
        "checkBy": if owner { Value::Null } else { json!(NOW + 30 * DAY) },
    }))
}

#[test]
fn the_owner_can_always_edit_and_save() {
    static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
    let l = licence(&CLOCK);
    let t = token(&l, json!({"plan": "owner", "start": format_day(NOW / DAY), "end": null}), true);
    assert!(l.accept(&t), "the owner token is accepted");
    // Today, years later: never locked.
    for years in [0, 1, 5, 20] {
        CLOCK.store((NOW + years * 365 * DAY) as u64, Ordering::SeqCst);
        let s = l.evaluate();
        assert_eq!(s.mode, Mode::Full, "{years} years on");
        assert!(s.owner);
    }
    let gate = Gate::with_licence(Arc::new(l), AppName::new("SheetsWaraq", "جداول ورق"));
    assert!(gate.can_edit(), "the gate gives the owner full access");
}

#[test]
fn an_ended_plan_locks_a_normal_account() {
    static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
    let l = licence(&CLOCK);
    let t = token(&l, json!({"plan": "trial", "start": format_day(NOW / DAY - 40), "end": format_day(NOW / DAY - 10)}), false);
    assert!(l.accept(&t));
    let gate = Gate::with_licence(Arc::new(l), AppName::new("SheetsWaraq", "جداول ورق"));
    assert!(!gate.can_edit(), "an ended trial is read-only");
}

/// The app as the host runs it, with `gate` as its licence.
fn app_with(gate: Gate) -> SheetApp {
    let mut session = Session::new();
    session.new_workbook();
    let mut app = SheetApp::new(session, Services::default());
    app.ui.language = Language::Ar;
    app.locked = gate.is_read_only();
    app.gate = Some(gate);
    app
}

fn ended_trial(clock: &'static AtomicU64) -> Gate {
    let l = licence(clock);
    let t = token(&l, json!({"plan": "trial", "start": format_day(NOW / DAY - 40), "end": format_day(NOW / DAY - 10)}), false);
    assert!(l.accept(&t));
    Gate::with_licence(Arc::new(l), AppName::new("SheetsWaraq", "جداول ورق"))
}

#[test]
fn an_ended_licence_is_read_only_with_one_last_save_and_pdf_export() {
    static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
    let mut app = app_with(ended_trial(&CLOCK));
    assert!(app.locked, "the ended trial locks");
    assert!(app.gate.as_ref().is_some_and(|g| g.is_read_only()));
    assert!(app.run("cell.set", json!({"cell": "A1", "input": "x"})).is_err(), "editing is off");

    let dir = std::env::temp_dir().join(format!("sheetswaraq-ended-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let at = |name: &str| dir.join(name).to_string_lossy().into_owned();
    app.run("file.saveAs", json!({"path": at("once.xlsx")})).expect("one last save");
    assert!(app.run("file.save", json!({})).is_err(), "and no more");
    assert!(app.run("file.saveAs", json!({"path": at("twice.xlsx")})).is_err());
    assert!(!dir.join("twice.xlsx").exists());
    app.run("file.exportPdf", json!({"path": at("sheet.pdf")})).expect("PDF export stays");
    assert!(app.run("file.exportCsv", json!({"path": at("sheet.csv")})).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_owner_is_never_read_only() {
    static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
    let l = licence(&CLOCK);
    let t = token(&l, json!({"plan": "owner", "start": format_day(NOW / DAY), "end": null}), true);
    assert!(l.accept(&t));
    CLOCK.store((NOW + 20 * 365 * DAY) as u64, Ordering::SeqCst);
    l.evaluate();
    let mut app = app_with(Gate::with_licence(Arc::new(l), AppName::new("SheetsWaraq", "جداول ورق")));
    assert!(!app.locked);
    app.run("cell.set", json!({"cell": "A1", "input": "x"})).expect("the owner edits");
}

/// The licence-ended card, then the read-only workbook under it, as pictures for review.
#[test]
#[ignore = "writes screenshots; run by the build workflow"]
fn licence_ended_screens() {
    static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
    let out = std::path::PathBuf::from(std::env::var("WARAQ_OUT").expect("WARAQ_OUT"));
    // The app installs its Arabic fonts in the first pass; the gate draws once they are in.
    let mut passes = 0;
    let mut h = egui_kittest::Harness::builder()
        .with_context_setup(sheetswaraq_ui_egui::framework::install_headless)
        .with_size(egui::vec2(1400.0, 820.0))
        .wgpu()
        .build_ui_state(
            move |ui, app: &mut SheetApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                passes += 1;
                if passes < 4 {
                    ctx.request_repaint();
                    return;
                }
                if let Some(gate) = &mut app.gate {
                    let access = gate.show(ui, waraq_licence::ui::Lang::Ar);
                    app.locked = gate.is_read_only();
                    if access == waraq_licence::ui::Access::Blocked {
                        return;
                    }
                }
                app.ui(ui);
            },
            app_with(ended_trial(&CLOCK)),
        );
    h.run_steps(10);
    std::thread::sleep(std::time::Duration::from_millis(500));
    h.run_steps(6);
    h.render().expect("render").save(out.join("licence-ended-card.png")).expect("save");
    use egui_kittest::kittest::Queryable as _;
    h.get_by_label("افتح للقراءة فقط").click();
    h.run_steps(10);
    h.render().expect("render").save(out.join("licence-ended-read-only.png")).expect("save");
}
