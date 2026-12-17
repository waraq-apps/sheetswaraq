//! Design gate, rule 11: every clickable control shows the hand cursor on hover. The pointer is
//! moved onto each button, check box and tab the accessibility tree lists, and the cursor the
//! frame asks for must be the pointing hand.

use egui::accesskit::Role;
use egui::{CursorIcon, Event, Pos2, Rect, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use sheetswaraq_engine::Session;
use sheetswaraq_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness() -> Harness {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("range.setValues", json!({"range": "A1", "values": [["A", "B"], [1, 2]]})).unwrap();
    let mut h = crate::common::builder().with_size(vec2(1400.0, 820.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        crate::common::app(session),
    );
    h.run_steps(6);
    h
}

fn hover(h: &mut Harness, pos: Pos2) {
    h.input_mut().events.push(Event::PointerMoved(pos));
    h.run_steps(3);
}

/// The clickable controls on screen: (name, centre).
fn targets(h: &Harness, screen: Rect) -> Vec<(String, Pos2)> {
    let mut out = Vec::new();
    for role in [Role::Button, Role::CheckBox, Role::Tab, Role::RadioButton] {
        for node in h.query_all_by_role(role) {
            let node_rect = node.rect();
            let at = node_rect.center();
            // Resize handles ask for their resize cursors, which is right.
            let label = node.accesskit_node().label().unwrap_or_default();
            if ["Resize formula bar", "Split tabs"].contains(&label.as_str()) {
                continue;
            }
            if node_rect.width() < 4.0 || node_rect.height() < 4.0 || !screen.shrink(2.0).contains(at) || node.accesskit_node().is_disabled() {
                continue;
            }
            out.push((format!("{role:?} {:?}", node.accesskit_node().label().unwrap_or_default()), at));
        }
    }
    out
}

fn check(h: &mut Harness, screen_name: &str, limit: usize) {
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1400.0, 820.0));
    let mut wrong = Vec::new();
    let found = targets(h, screen);
    assert!(!found.is_empty(), "{screen_name}: no controls found");
    for (name, at) in found.into_iter().take(limit) {
        hover(h, at);
        let cursor = h.output().platform_output.cursor_icon;
        if cursor != CursorIcon::PointingHand {
            wrong.push(format!("{name} → {cursor:?}"));
        }
    }
    assert!(wrong.is_empty(), "{screen_name}: no hand cursor on: {wrong:#?}");
}

#[test]
fn clickable_controls_show_the_hand_cursor() {
    let mut h = harness();
    check(&mut h, "ribbon", 400);
    for page in ["home", "options", "account"] {
        h.state_mut().run("ui.backstage", json!({"page": page})).unwrap();
        h.run_steps(6);
        check(&mut h, &format!("File ▸ {page}"), 400);
        h.state_mut().run("ui.backstage", json!({"page": "close"})).unwrap();
        h.run_steps(4);
    }
}
