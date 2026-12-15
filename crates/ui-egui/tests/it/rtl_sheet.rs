//! Right-to-left sheets in an Arabic interface: new sheets default to it, and the grid works
//! mirrored: column A sits at the right, clicks, drags, typing, freezing and scrolling follow.

use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Rect, TouchPhase, Vec2, vec2};
use serde_json::json;
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::CellRef;
use sheetswaraq_ui_egui::SheetApp;
use sheetswaraq_ui_egui::i18n::Language;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn arabic_harness() -> Harness {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("view.rightToLeft", json!({"on": true})).unwrap();
    session.execute("range.setValues", json!({"range": "A1", "values": [["A", "B", "C"], [1, 2, 3]]})).unwrap();
    let mut app = crate::common::app(session);
    app.ui.language = Language::Ar;
    let mut h = crate::common::builder().with_step_dt(1.0 / 60.0).with_size(vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    );
    h.run_steps(4);
    h
}

fn cell(h: &Harness, a1: &str) -> Rect {
    let sh = h.state().session.active().unwrap().wb.active().unwrap();
    h.state().grid.geo.clone().unwrap().screen_cell_rect(sh, CellRef::parse(a1).unwrap())
}

fn selection(h: &Harness) -> String {
    h.state().session.active().unwrap().selection.current().a1()
}

fn press(h: &mut Harness, pos: egui::Pos2, pressed: bool) {
    h.input_mut().events.push(Event::PointerMoved(pos));
    h.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    h.run_steps(2);
}

fn click(h: &mut Harness, a1: &str) {
    let at = cell(h, a1).center();
    press(h, at, true);
    press(h, at, false);
}

#[test]
fn new_sheets_follow_the_interface_direction() {
    for rtl in [true, false] {
        let mut s = Session::new();
        s.prefs.new_sheets_rtl = rtl;
        s.new_workbook();
        assert_eq!(s.active().unwrap().wb.active().unwrap().right_to_left, rtl, "a new workbook");
        s.execute("home.insertSheet", json!({})).unwrap();
        assert_eq!(s.active().unwrap().wb.active().unwrap().right_to_left, rtl, "a sheet added with +");
    }
}

#[test]
fn column_a_is_at_the_right_and_a_click_selects_the_cell_under_the_pointer() {
    let mut h = arabic_harness();
    assert!(cell(&h, "A1").center().x > cell(&h, "B1").center().x, "column A is right of column B");
    assert!(cell(&h, "B1").center().x > cell(&h, "C1").center().x);
    click(&mut h, "B2");
    assert_eq!(selection(&h), "B2");
    click(&mut h, "A1");
    assert_eq!(selection(&h), "A1");
}

#[test]
fn dragging_selects_across_the_mirrored_columns() {
    let mut h = arabic_harness();
    let (from, to) = (cell(&h, "A1").center(), cell(&h, "C2").center());
    press(&mut h, from, true);
    for i in 1..=6 {
        h.input_mut().events.push(Event::PointerMoved(from + (to - from) * (i as f32 / 6.0)));
        h.run_steps(1);
    }
    press(&mut h, to, false);
    assert_eq!(selection(&h), "A1:C2");
}

#[test]
fn typing_enters_the_value_in_the_clicked_cell() {
    let mut h = arabic_harness();
    click(&mut h, "C3");
    h.input_mut().events.push(Event::Text("42".into()));
    h.run_steps(2);
    h.input_mut().events.push(Event::Key { key: Key::Enter, physical_key: Some(Key::Enter), pressed: true, repeat: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
    let d = h.state().session.active().unwrap();
    assert_eq!(d.wb.active().unwrap().cell(CellRef::parse("C3").unwrap()).map(|c| c.input_text()).as_deref(), Some("42"));
}

#[test]
fn frozen_columns_stay_at_the_right_edge_while_scrolling() {
    let mut h = arabic_harness();
    h.state_mut().session.execute("view.freezePanes", json!({"cell": "B1"})).unwrap();
    h.run_steps(3);
    let before = cell(&h, "A1");
    let at = cell(&h, "E5").center();
    h.input_mut().events.push(Event::PointerMoved(at));
    h.run_steps(2);
    // The wheel's sideways direction follows the sheet's mirroring: try both.
    for dx in [-400.0, 400.0] {
        if h.state().view().scroll.x > 0.0 {
            break;
        }
        h.input_mut().events.push(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: Vec2::new(dx, 0.0),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(30);
    }
    assert!(h.state().view().scroll.x > 0.0, "the wheel scrolled sideways");
    let after = cell(&h, "A1");
    assert!((after.center().x - before.center().x).abs() < 1.0, "the frozen column A did not move: {before:?} {after:?}");
}

/// A double click opens the in-cell editor; Arabic then English text and Enter land in that cell.
#[test]
fn the_in_cell_editor_takes_arabic_then_english_text_in_the_clicked_cell() {
    let mut h = arabic_harness();
    let at = cell(&h, "B3").center();
    for _ in 0..2 {
        press(&mut h, at, true);
        press(&mut h, at, false);
    }
    assert!(h.state().editor.is_some(), "a double click starts editing");
    assert_eq!(selection(&h), "B3");
    h.input_mut().events.push(Event::Text("مرحبا ".into()));
    h.run_steps(2);
    h.input_mut().events.push(Event::Text("hello".into()));
    h.run_steps(2);
    h.input_mut().events.push(Event::Key { key: Key::Enter, physical_key: Some(Key::Enter), pressed: true, repeat: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
    assert!(h.state().editor.is_none(), "Enter ends the edit");
    let d = h.state().session.active().unwrap();
    let text = |a1: &str| d.wb.active().unwrap().cell(CellRef::parse(a1).unwrap()).map(|c| c.input_text());
    assert_eq!(text("B3").as_deref(), Some("مرحبا hello"));
    assert_ne!(text("A3").as_deref(), Some("مرحبا hello"));
}
