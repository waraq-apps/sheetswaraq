//! Flash Fill as Excel offers it: a grey suggestion while the second example is typed (Enter
//! fills, Esc puts it away), Ctrl+E, its options button, and Alt+Down's pick list on a plain cell.

use egui::{Event, Key, Modifiers};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, Value};
use sheetswaraq_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn names(at: &str) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["aaref"], ["hanan"], ["mohammed"], ["salman"]]})).unwrap();
    s.execute("cell.set", json!({"cell": "B1", "input": "a"})).unwrap();
    s.execute("selection.set", json!({"cell": at})).unwrap();
    s
}

fn key(h: &mut Harness, k: Key, m: Modifiers) {
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: m });
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: false, repeat: false, modifiers: m });
    h.run_steps(2);
}

fn text(h: &mut Harness, t: &str) {
    h.input_mut().events.push(Event::Text(t.into()));
    h.run_steps(2);
}

fn value(h: &Harness, a: &str) -> Value {
    h.state().session.active().and_then(|d| d.wb.active().map(|s| s.value(CellRef::parse(a).unwrap()))).unwrap_or_default()
}

fn flash(h: &Harness) -> Option<Vec<(String, String)>> {
    let ed = h.state().editor.as_ref()?;
    ed.flash.as_ref().map(|f| f.iter().map(|(c, t)| (c.a1(), t.clone())).collect())
}

#[test]
fn typing_the_second_example_previews_the_column_and_enter_fills_it() {
    let mut h = crate::support::harness(names("B2"), 4);
    text(&mut h, "h");
    assert_eq!(flash(&h), Some(vec![("B3".into(), "m".into()), ("B4".into(), "s".into())]), "the rest of the column in grey");
    assert_eq!(value(&h, "B3"), Value::Empty, "only a preview until Enter");
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(value(&h, "B2"), Value::from("h"));
    assert_eq!(value(&h, "B3"), Value::from("m"));
    assert_eq!(value(&h, "B4"), Value::from("s"));
    let tag = h.state().grid.flash_tag.clone().expect("the Flash Fill Options button");
    assert_eq!(tag.cells.iter().map(|c| c.a1()).collect::<Vec<_>>(), ["B3", "B4"]);
    // Undo Flash Fill takes back the filled cells and keeps the typed example.
    h.state_mut().run("edit.undo", json!({})).unwrap();
    assert_eq!(value(&h, "B3"), Value::Empty);
    assert_eq!(value(&h, "B2"), Value::from("h"));
}

#[test]
fn escape_puts_the_suggestion_away_and_keeps_the_edit() {
    let mut h = crate::support::harness(names("B2"), 4);
    text(&mut h, "h");
    assert!(flash(&h).is_some());
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(h.state().editor.is_some(), "the first Escape only dismisses the suggestion");
    assert_eq!(flash(&h), None);
    text(&mut h, "a");
    assert_eq!(flash(&h), None, "it stays away for the rest of this edit");
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(value(&h, "B2"), Value::from("ha"));
    assert_eq!(value(&h, "B3"), Value::Empty);
}

#[test]
fn a_typed_value_that_fits_no_pattern_shows_no_suggestion() {
    let mut h = crate::support::harness(names("B2"), 4);
    text(&mut h, "zz9");
    assert_eq!(flash(&h), None);
}

#[test]
fn ctrl_e_fills_from_one_example_and_offers_the_options_button() {
    let mut h = crate::support::harness(names("B2"), 4);
    key(&mut h, Key::E, Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: false, command: true });
    assert_eq!(value(&h, "B2"), Value::from("h"));
    assert_eq!(value(&h, "B4"), Value::from("s"));
    assert!(h.state().grid.flash_tag.is_some());
    // Anything else that changes the workbook puts the button away.
    h.state_mut().run("cell.set", json!({"cell": "D1", "input": "x"})).unwrap();
    h.run_steps(2);
    assert!(h.state().grid.flash_tag.is_none());
}

#[test]
fn alt_down_on_a_plain_cell_lists_the_column_entries() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["pear"], ["Apple"], [3], ["apple"], ["Fig"]]})).unwrap();
    s.execute("selection.set", json!({"cell": "A6"})).unwrap();
    let mut h = crate::support::harness(s, 4);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    assert_eq!(h.state().grid.list_picker, Some(CellRef::parse("A6").unwrap()));
    let items = h.state().grid.list_picker_items.as_ref().map(|l| l.source.items.clone()).unwrap_or_default();
    assert_eq!(items, ["apple", "Fig", "pear"], "text entries once each (as first met reading up), sorted, numbers left out");
}
