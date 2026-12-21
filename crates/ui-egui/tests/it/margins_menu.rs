//! Page Layout › Margins is a gallery like Size: each preset with its margins under its name,
//! and the sheet's own preset marked.

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::json;

fn open_margins(h: &mut egui_kittest::Harness<'static, sheetswaraq_ui_egui::SheetApp>) {
    h.state_mut().run("ui.ribbonTab", json!({"tab": "Page Layout"})).unwrap();
    h.run_steps(6);
    let at = h.get_all_by_label("Margins").next().expect("the Margins button").rect().center();
    h.hover_at(at);
    h.run_steps(2);
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
        h.step();
    }
    h.run_steps(6);
}

#[test]
fn a_margins_preset_sets_the_sheet_and_is_marked_next_time() {
    let mut h = crate::support::blank_harness(4);
    open_margins(&mut h);
    h.get_by_label("Wide").click();
    h.run_steps(6);
    let margins = h.state().session.active().unwrap().wb.active().unwrap().print.margins;
    assert_eq!(margins, [1.0, 1.0, 1.0, 1.0, 0.5, 0.5]);
    open_margins(&mut h);
    assert_eq!(h.get_by_label("Wide").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True), "the sheet's preset is marked");
    assert_eq!(h.get_by_label("Narrow").accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
}
