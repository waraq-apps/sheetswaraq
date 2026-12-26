//! The mark over a first Arabic letter («مرحباً») stays whole in the first row a pane shows: at the top of the sheet,
//! after scrolling, and under frozen rows. The pane's edge is the row's own top there, so ink that rose above the row
//! was cut (0.20.28, row 1 on screen). Text whose ink rises above its row moves down as far as the room under it
//! allows; only where no room is left may the edge still cut it.

use egui::{Rect, Shape};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::CellRef;
use sheetswaraq_ui_egui::{SheetApp, grid::Geo};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

const WORD: &str = "مرحباً";

fn harness(setup: impl FnOnce(&mut Session)) -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    setup(&mut s);
    s.execute("selection.set", json!({"range": "H20"})).unwrap();
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        crate::common::app(s),
    );
    h.run_steps(4);
    h
}

fn cell_rect(h: &Harness, cell: &str) -> Rect {
    let app = h.state();
    let sheet = app.session.active().unwrap().wb.active().unwrap();
    let geo = Geo::new(sheet, app.grid.rect.unwrap(), app.view().scroll);
    geo.cell_rect(sheet, CellRef::parse(cell).unwrap())
}

/// Each painted copy of `WORD`: its ink and its clip.
fn word_shapes(h: &Harness) -> Vec<(Rect, Rect)> {
    h.output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.job.text == WORD => Some((t.visual_bounding_rect(), s.clip_rect)),
            _ => None,
        })
        .collect()
}

/// The ink of `WORD` in `cell` is inside its clip at the top, unless it already sits on the row's bottom.
fn assert_mark_whole(h: &Harness, cell: &str, case: &str) {
    let rect = cell_rect(h, cell);
    let shapes: Vec<_> = word_shapes(h).into_iter().filter(|(ink, _)| ink.center().y > rect.top() - 4.0 && ink.center().y < rect.bottom() + 4.0).collect();
    assert!(!shapes.is_empty(), "{case}: {cell} is painted");
    for (ink, clip) in shapes {
        let cut = clip.top() - ink.top();
        let room = rect.bottom() - ink.bottom();
        assert!(cut <= 0.5 || room <= 0.5, "{case}: {cut:.1} px of the mark cut at the pane's top with {room:.1} px free under the text (ink {ink:?}, clip {clip:?}, cell {rect:?})");
    }
}

/// Default height and rows a little lower than the text, where the mark rises above the row.
const HEIGHTS: [Option<f64>; 4] = [None, Some(14.0), Some(13.0), Some(12.0)];

fn set_height(s: &mut Session, rows: &str, height: Option<f64>) {
    if let Some(height) = height {
        s.execute("home.rowHeight", json!({"rows": rows, "height": height})).unwrap();
    }
}

#[test]
fn mark_over_the_first_letter_stays_whole_in_row_1() {
    for height in HEIGHTS {
        let h = harness(|s| {
            s.execute("cell.set", json!({"cell": "A1", "input": WORD})).unwrap();
            set_height(s, "1:1", height);
        });
        assert_mark_whole(&h, "A1", &format!("row 1, height {height:?}"));
    }
}

#[test]
fn mark_over_the_first_letter_stays_whole_in_the_first_row_after_scrolling() {
    for height in HEIGHTS {
        let mut h = harness(|s| {
            s.execute("cell.set", json!({"cell": "A40", "input": WORD})).unwrap();
            set_height(s, "40:40", height);
        });
        let app = h.state_mut();
        let y = app.session.active().unwrap().wb.active().unwrap().row_top(39) as f32;
        app.view_mut().unwrap().scroll.y = y;
        h.run_steps(4);
        assert_mark_whole(&h, "A40", &format!("scrolled to row 40, height {height:?}"));
    }
}

#[test]
fn mark_over_the_first_letter_stays_whole_under_frozen_rows() {
    for height in HEIGHTS {
        let h = harness(|s| {
            for cell in ["A1", "A3"] {
                s.execute("cell.set", json!({"cell": cell, "input": WORD})).unwrap();
            }
            set_height(s, "1:1", height);
            set_height(s, "3:3", height);
            s.execute("view.freezePanes", json!({"cell": "A3"})).unwrap();
        });
        assert_mark_whole(&h, "A1", &format!("frozen row 1, height {height:?}"));
        assert_mark_whole(&h, "A3", &format!("first row under the frozen ones, height {height:?}"));
    }
}
