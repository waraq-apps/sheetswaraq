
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
