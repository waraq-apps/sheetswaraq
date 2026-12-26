//! The marks over Arabic letters stay whole in the first row a pane shows: at the top of the sheet, after scrolling,
//! and under frozen rows. The pane's edge is the row's own top there, so ink that rose above the row was cut (0.20.28,
//! F1 «عروض ورق: مرحباً بالعالم» on screen). A colon or space puts the cell font's own line in the text, and the Arabic
//! face's marks can rise above it. Text whose ink rises above its row moves down as far as the room under it allows;
//! only where no room is left may the edge still cut it.
//!
//! The test fonts are not the screen's, so a second text stacks marks («كلًّا»: shadda and tanween over lam-alef) to
//! rise above the line in them too; the first test shows the cut with the move turned off.

use egui::{Rect, Shape};
use sheetswaraq_engine::Session;
use sheetswaraq_engine::core::CellRef;
use sheetswaraq_ui_egui::{SheetApp, grid::Geo};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

/// The 0.20.28 text, and one with stacked marks.
const WORDS: [&str; 2] = ["عروض ورق: مرحباً بالعالم", "ملاحظة: كلًّا"];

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

/// For each painted copy of `word` in `cell`'s row: how far the clip cuts its ink at the top, and the room left
/// under the ink in the cell.
fn cuts(h: &Harness, cell: &str, word: &str, case: &str) -> Vec<(f32, f32)> {
    let rect = cell_rect(h, cell);
    let found: Vec<_> = h
        .output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.job.text == word => Some((t.visual_bounding_rect(), s.clip_rect)),
            _ => None,
        })
        .filter(|(ink, _)| ink.center().y > rect.top() - 4.0 && ink.center().y < rect.bottom() + 4.0)
        .map(|(ink, clip)| (clip.top() - ink.top(), rect.bottom() - ink.bottom()))
        .collect();
    assert!(!found.is_empty(), "{case}: {cell} is painted");
    found
}

/// The ink of `word` in `cell` is inside its clip at the top, unless it already sits on the row's bottom.
fn assert_mark_whole(h: &Harness, cell: &str, word: &str, case: &str) {
    for (cut, room) in cuts(h, cell, word, case) {
        assert!(cut <= 0.5 || room <= 0.5, "{case}, «{word}»: {cut:.1} px of the marks cut at the pane's top with {room:.1} px free under the text");
    }
}

/// Turns the move off for this test's process and back on when dropped.
struct WithoutTheMove;

impl WithoutTheMove {
    fn new() -> Self {
        sheetswaraq_ui_egui::grid::keep_marks_in_row(false);
        Self
    }
}

impl Drop for WithoutTheMove {
    fn drop(&mut self) {
        sheetswaraq_ui_egui::grid::keep_marks_in_row(true);
    }
}

#[test]
fn without_the_move_the_pane_cuts_the_marks_in_row_1() {
    let _off = WithoutTheMove::new();
    let mut seen = Vec::new();
    for word in WORDS {
        for height in HEIGHTS {
            let h = harness(|s| {
                s.execute("cell.set", json!({"cell": "A1", "input": word})).unwrap();
                set_height(s, "1:1", height);
            });
            seen.extend(cuts(&h, "A1", word, "row 1").into_iter().map(|(cut, room)| (word, height, cut, room)));
        }
    }
    assert!(
        seen.iter().any(|&(_, _, cut, room)| cut > 0.5 && room > 0.5),
        "the cases show the cut this file guards against: {seen:?}"
    );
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
    for word in WORDS {
        for height in HEIGHTS {
            let h = harness(|s| {
                s.execute("cell.set", json!({"cell": "A1", "input": word})).unwrap();
                set_height(s, "1:1", height);
            });
            assert_mark_whole(&h, "A1", word, &format!("row 1, height {height:?}"));
        }
    }
}

#[test]
fn mark_over_the_first_letter_stays_whole_in_the_first_row_after_scrolling() {
    for word in WORDS {
        for height in HEIGHTS {
            let mut h = harness(|s| {
                s.execute("cell.set", json!({"cell": "A40", "input": word})).unwrap();
                set_height(s, "40:40", height);
            });
            let app = h.state_mut();
            let y = app.session.active().unwrap().wb.active().unwrap().row_top(39) as f32;
            app.view_mut().unwrap().scroll.y = y;
            h.run_steps(4);
            assert_mark_whole(&h, "A40", word, &format!("scrolled to row 40, height {height:?}"));
        }
    }
}

#[test]
fn mark_over_the_first_letter_stays_whole_under_frozen_rows() {
    for word in WORDS {
        for height in HEIGHTS {
            let h = harness(|s| {
                for cell in ["A1", "A3"] {
                    s.execute("cell.set", json!({"cell": cell, "input": word})).unwrap();
                }
                set_height(s, "1:1", height);
                set_height(s, "3:3", height);
                s.execute("view.freezePanes", json!({"cell": "A3"})).unwrap();
            });
            assert_mark_whole(&h, "A1", word, &format!("frozen row 1, height {height:?}"));
            assert_mark_whole(&h, "A3", word, &format!("first row under the frozen ones, height {height:?}"));
        }
    }
}
