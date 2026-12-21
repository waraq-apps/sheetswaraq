//! The keys the shortcut parity table (docs/shortcut-parity.md) lists as added in 0.20.21: each
//! is looked up as Excel binds it and does what Excel does.

use egui::{Event, Key, Modifiers};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, Value};
use sheetswaraq_ui_egui::SheetApp;
use sheetswaraq_ui_egui::keymap::{Shortcut, lookup};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

const CTRL: Modifiers = Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: false, command: true };
const CTRL_SHIFT: Modifiers = Modifiers { shift: true, ..CTRL };
const CTRL_ALT: Modifiers = Modifiers { alt: true, ..CTRL };
const ALT_SHIFT: Modifiers = Modifiers { shift: true, ..Modifiers::ALT };

fn win(k: Key, m: Modifiers) -> Option<Shortcut> {
    lookup(k, Some(k), m, false)
}

fn run(id: &'static str) -> Option<Shortcut> {
    Some(Shortcut::Run(id, json!({})))
}

fn special(kind: &str) -> Option<Shortcut> {
    Some(Shortcut::Run("edit.goToSpecial", json!({"kind": kind})))
}

fn book(selected: &str) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1, 1, 2], [3, 4, 3], [5, 5, 5]]})).unwrap();
    s.execute("selection.set", json!({"range": selected})).unwrap();
    s
}

fn key(h: &mut Harness, k: Key, m: Modifiers) {
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: m });
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: false, repeat: false, modifiers: m });
    h.run_steps(2);
}

fn selection(h: &Harness) -> String {
    h.state().session.active().unwrap().selection.a1()
}

#[test]
fn the_added_keys_are_bound_as_in_excel() {
    assert_eq!(win(Key::F4, Modifiers::NONE), Some(Shortcut::Repeat), "F4");
    assert_eq!(win(Key::F4, Modifiers::SHIFT), Some(Shortcut::FindNext), "Shift+F4");
    assert_eq!(win(Key::Backspace, Modifiers::SHIFT), Some(Shortcut::CollapseSelection), "Shift+Backspace");
    assert_eq!(win(Key::Backspace, CTRL), Some(Shortcut::ShowActive), "Ctrl+Backspace");
    assert_eq!(win(Key::Tab, CTRL), Some(Shortcut::NextWindow(1)), "Ctrl+Tab");
    assert_eq!(win(Key::Tab, CTRL_SHIFT), Some(Shortcut::NextWindow(-1)), "Ctrl+Shift+Tab");
    assert_eq!(win(Key::F6, CTRL), Some(Shortcut::NextWindow(1)), "Ctrl+F6");
    assert_eq!(win(Key::Backslash, CTRL), special("rowDifferences"), "Ctrl+\\");
    assert_eq!(win(Key::Backslash, CTRL_SHIFT), special("columnDifferences"), "Ctrl+Shift+|");
    assert_eq!(win(Key::O, CTRL_SHIFT), special("notes"), "Ctrl+Shift+O");
    assert_eq!(win(Key::Semicolon, Modifiers::ALT), special("visible"), "Alt+;");
    assert_eq!(win(Key::Num8, CTRL), run("view.showOutlineSymbols"), "Ctrl+8");
    assert_eq!(win(Key::L, CTRL_ALT), run("data.reapply"), "Ctrl+Alt+L");
    assert_eq!(win(Key::F2, CTRL), run("file.print"), "Ctrl+F2");
    assert_eq!(win(Key::F2, Modifiers::ALT), run("file.saveAs"), "Alt+F2");
    assert_eq!(win(Key::F2, ALT_SHIFT), run("file.save"), "Alt+Shift+F2");
    assert_eq!(win(Key::F11, Modifiers::NONE), run("insert.chart"), "F11");
    assert_eq!(win(Key::F11, Modifiers::ALT), Some(Shortcut::Dialog("macroEditor", json!({}))), "Alt+F11");
    assert_eq!(win(Key::F12, CTRL), run("file.open"), "Ctrl+F12");
    assert_eq!(win(Key::F12, Modifiers::SHIFT), run("file.save"), "Shift+F12");
    assert_eq!(win(Key::P, CTRL_SHIFT), Some(Shortcut::Dialog("formatCells", json!({"tab": "Font"}))), "Ctrl+Shift+P");
    // Keys that were already bound keep their meaning.
    assert_eq!(win(Key::F11, Modifiers::SHIFT), run("home.insertSheet"), "Shift+F11");
    assert_eq!(win(Key::F12, Modifiers::NONE), run("file.saveAs"), "F12");
    assert_eq!(win(Key::Num8, CTRL_SHIFT), run("selection.currentRegion"), "Ctrl+Shift+8");
    // Excel for Mac repeats with Command+Y.
    let cmd = Modifiers { alt: false, ctrl: false, shift: false, mac_cmd: true, command: true };
    assert_eq!(lookup(Key::Y, Some(Key::Y), cmd, true), Some(Shortcut::Repeat), "Command+Y");
}

#[test]
fn f4_repeats_the_last_formatting_on_the_new_selection() {
    let mut h = crate::support::harness(book("A1"), 4);
    key(&mut h, Key::F4, Modifiers::NONE);
    assert!(h.state().message.is_none(), "nothing to repeat yet: no alert");
    key(&mut h, Key::B, CTRL);
    h.state_mut().session.run("selection.set", json!({"range": "C3"})).unwrap();
    key(&mut h, Key::F4, Modifiers::NONE);
    let d = h.state().session.active().unwrap();
    let sh = d.wb.active().unwrap();
    assert!(d.wb.styles.get(sh.style_id(CellRef::parse("C3").unwrap())).font.bold, "F4 made C3 bold too");
}

#[test]
fn shift_backspace_keeps_only_the_active_cell() {
    let mut h = crate::support::harness(book("A1:C3"), 4);
    key(&mut h, Key::Backspace, Modifiers::SHIFT);
    assert_eq!(selection(&h), "A1");
    assert_eq!(h.state().session.active().unwrap().wb.active().unwrap().value(CellRef::parse("A1").unwrap()), Value::Number(1.0), "nothing cleared");
}

#[test]
fn ctrl_backslash_selects_the_row_differences() {
    let mut h = crate::support::harness(book("A1:C3"), 4);
    key(&mut h, Key::Backslash, CTRL);
    // Against column A: B2 (4 ≠ 3) and C1 (2 ≠ 1) differ.
    let sel = selection(&h);
    assert!(sel.contains("C1") && sel.contains("B2") && !sel.contains("B1") && !sel.contains("C3"), "{sel}");
}

#[test]
fn shift_f4_finds_the_next_match_of_the_last_search() {
    let mut h = crate::support::harness(book("A1"), 4);
    key(&mut h, Key::F4, Modifiers::SHIFT);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("find"), "no search yet: Find opens");
    h.state_mut().dialog = None;
    h.run_steps(2);
    h.state_mut().grid.last_find = Some(json!({"what": "5", "matchCase": false, "wholeCell": true, "within": "sheet"}));
    key(&mut h, Key::F4, Modifiers::SHIFT);
    let first = h.state().session.active().unwrap().selection.active.a1();
    key(&mut h, Key::F4, Modifiers::SHIFT);
    let second = h.state().session.active().unwrap().selection.active.a1();
    assert!(first.ends_with('3') && second.ends_with('3') && first != second, "{first} then {second}");
}
