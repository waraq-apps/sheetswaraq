//! One close request is enough: a saved workbook closes, and an unsaved one shows Save Changes on
//! the next passes, which the request itself asks for. The owner had to click X several times
//! because the question waited for the next mouse move to be drawn.

use egui_kittest::kittest::Queryable as _;
use serde_json::json;
use waraq_ui::shell::embed::CloseDecision;

#[test]
fn one_close_request_closes_a_saved_workbook() {
    let mut h = crate::support::blank_harness(4);
    let ctx = h.ctx.clone();
    assert!(matches!(h.state_mut().close_decision(&ctx), CloseDecision::Close), "a saved workbook closes at once");
}

#[test]
fn one_close_request_asks_about_unsaved_changes_on_the_next_pass() {
    let mut h = crate::support::blank_harness(4);
    h.state_mut().run("range.setValues", json!({"range": "A1", "values": [[1]]})).unwrap();
    h.run_steps(2);
    let ctx = h.ctx.clone();
    assert!(matches!(h.state_mut().close_decision(&ctx), CloseDecision::Hold));
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("saveChanges"), "the question is open after one request");
    assert!(ctx.has_requested_repaint(), "the close asks for the pass that draws the question");
    // A new window spends its first pass measuring itself, invisible: it is on screen by the third.
    h.run_steps(3);
    assert!(h.query_by_label("Don't Save").is_some(), "the question is on screen");
}
