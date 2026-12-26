//! Tab and Shift+Tab as Excel moves with them, in English and Arabic sheets. The shared runtime gives a
//! document canvas Tab only when it asks for it (waraq-libs v1.0.37-menus): without that, Tab would move the
//! keyboard focus out of the grid, the cell editor or the formula bar instead of the active cell.

use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::{CellRef, Value};
use sheetswaraq_ui_egui::SheetApp;
use sheetswaraq_ui_egui::i18n::Language;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

/// A sheet with `input` in A1 and B2 selected, in `language`; an Arabic sheet also reads right to left.
fn harness(language: Language, selection: &str) -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": "tab text"})).unwrap();
    if language == Language::Ar {
        s.execute("view.rightToLeft", json!({"on": true})).unwrap();
    }
    s.execute("selection.set", json!({"range": selection})).unwrap();
    let mut app = crate::common::app(s);
    app.ui.language = language;
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    );
    h.run_steps(4);
    h
}

fn key(h: &mut Harness, k: Key, m: Modifiers) {
    h.input_mut().events.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m });
    h.input_mut().events.push(Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: m });
    h.run_steps(2);
}

fn text(h: &mut Harness, t: &str) {
    h.input_mut().events.push(Event::Text(t.into()));
    h.run_steps(2);
}

fn active(h: &Harness) -> String {
    h.state().session.active().unwrap().selection.active.a1()
}

fn value(h: &Harness, a: &str) -> Value {
    h.state().session.active().and_then(|d| d.wb.active().map(|s| s.value(CellRef::parse(a).unwrap()))).unwrap_or_default()
}

const LANGUAGES: [Language; 2] = [Language::En, Language::Ar];

#[test]
fn tab_and_shift_tab_move_the_active_cell_in_the_grid() {
    for language in LANGUAGES {
        let mut h = harness(language, "B2");
        key(&mut h, Key::Tab, Modifiers::NONE);
        assert_eq!(active(&h), "C2", "{language:?}: Tab moves to the next column");
        key(&mut h, Key::Tab, Modifiers::SHIFT);
        key(&mut h, Key::Tab, Modifiers::SHIFT);
        assert_eq!(active(&h), "A2", "{language:?}: Shift+Tab moves back a column");
        assert!(h.state().editor.is_none(), "{language:?}");
    }
}

#[test]
fn tab_and_shift_tab_commit_typing_and_move() {
    for language in LANGUAGES {
        let mut h = harness(language, "B2");
        text(&mut h, "one");
        key(&mut h, Key::Tab, Modifiers::NONE);
        assert_eq!(value(&h, "B2"), Value::from("one"), "{language:?}: Tab commits the cell");
        assert_eq!(active(&h), "C2", "{language:?}");
        text(&mut h, "two");
        key(&mut h, Key::Tab, Modifiers::SHIFT);
        assert_eq!(value(&h, "C2"), Value::from("two"), "{language:?}: Shift+Tab commits the cell");
        assert_eq!(active(&h), "B2", "{language:?}");
        assert!(h.state().editor.is_none(), "{language:?}");
    }
}

#[test]
fn tab_in_the_formula_bar_commits_and_moves_to_the_next_column() {
    for language in LANGUAGES {
        let mut h = harness(language, "A1");
        h.get_by_label("tab text").click();
        h.run_steps(2);
        assert!(h.state().editor.as_ref().is_some_and(|e| e.from_formula_bar), "{language:?}: the formula bar edits A1");
        text(&mut h, "!");
        key(&mut h, Key::Tab, Modifiers::NONE);
        assert_eq!(value(&h, "A1"), Value::from("tab text!"), "{language:?}: Tab commits the formula bar");
        assert_eq!(active(&h), "B1", "{language:?}");
        assert!(h.state().editor.is_none(), "{language:?}");
    }
}

#[test]
fn tab_moves_inside_a_selected_range_and_keeps_it() {
    // Excel: in B2:C3 Tab goes C2, then wraps to B3; Shift+Tab goes back to C2; the range stays selected.
    for language in LANGUAGES {
        let mut h = harness(language, "B2:C3");
        key(&mut h, Key::Tab, Modifiers::NONE);
        assert_eq!(active(&h), "C2", "{language:?}");
        key(&mut h, Key::Tab, Modifiers::NONE);
        assert_eq!(active(&h), "B3", "{language:?}: Tab wraps to the range's next row");
        key(&mut h, Key::Tab, Modifiers::SHIFT);
        assert_eq!(active(&h), "C2", "{language:?}: Shift+Tab wraps back");
        let sel = &h.state().session.active().unwrap().selection;
        assert_eq!((sel.current().start.a1(), sel.current().end.a1()), ("B2".into(), "C3".into()), "{language:?}: the range stays");
    }
}
