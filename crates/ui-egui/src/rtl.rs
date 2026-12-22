//! Right-to-left mirroring for the Arabic interface: egui lays widgets out left to right unless
//! the parent layout asks otherwise, so panels, windows and menus open a scope whose layout
//! prefers right to left, and rows that sit at the "end" of a bar move to the other side.

use egui::{Align, Context, InnerResponse, Layout, Ui, UiBuilder};

use crate::i18n::Language;

/// Whether the interface language reads right to left.
pub fn on(ctx: &Context) -> bool {
    crate::i18n::current(ctx) == Language::Ar
}

/// One line of text laid out in the interface's reading direction, so the neutral marks in it (brackets, a dot
/// before a file extension, an LRM) fall where a reader of that language expects: «(‎.xlsx)», not «(xlsx.)».
pub fn line(ui: &egui::Ui, text: &str) -> std::sync::Arc<egui::Galley> {
    line_as(ui, text, waraq_ui::style::TypeRole::Body)
}

/// [`line`] in the face of `role` (a row's bold title: `BodyStrong`).
pub fn line_as(ui: &egui::Ui, text: &str, role: waraq_ui::style::TypeRole) -> std::sync::Arc<egui::Galley> {
    // The shared layout of a menu row's label: a paragraph in the interface's direction with the
    // text isolated (FSI/PDI), so a file type's ".xlsx" keeps its dot and brackets in Arabic.
    let direction = if on(ui.ctx()) { waraq_i18n::Direction::Rtl } else { waraq_i18n::Direction::Ltr };
    waraq_ui::text_layout::layout(ui, text, role, direction, f32::INFINITY).galley
}

/// Paints a line from [`line`] with its reading start at `x`: its left edge in English, its right edge in Arabic.
pub fn paint_line(painter: &egui::Painter, x: f32, y: f32, galley: std::sync::Arc<egui::Galley>, color: egui::Color32) {
    let size = galley.size();
    let left = if on(painter.ctx()) { x - size.x } else { x };
    painter.galley(egui::pos2(left, y - size.y / 2.0), galley, color);
}

/// The rows of a drop-down list, full width, their text from the reading start: the right edge in Arabic.
pub fn list<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let align = if on(ui.ctx()) { Align::Max } else { Align::Min };
    ui.with_layout(Layout::top_down_justified(align), add).inner
}

/// The layout of a column of widgets: they start at the left, or at the right in Arabic.
pub fn column(ctx: &Context) -> Layout {
    if on(ctx) { Layout::top_down(Align::Max) } else { Layout::top_down(Align::Min) }
}

/// A row that starts at the reading start: left to right, or right to left in Arabic.
pub fn start(ctx: &Context, valign: Align) -> Layout {
    if on(ctx) { Layout::right_to_left(valign) } else { Layout::left_to_right(valign) }
}

/// A row that sits at the reading end (the OK / Cancel row): the right edge, or the left in Arabic.
pub fn end(ctx: &Context) -> Layout {
    if on(ctx) { Layout::left_to_right(Align::Center) } else { Layout::right_to_left(Align::Center) }
}

/// Runs `add_contents` in a column whose rows (`ui.horizontal`) follow the reading direction.
pub fn scope<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    // A layout that hugs the right edge needs an edge: in unbounded space (a horizontal scroll
    // strip) it would have none, so the column keeps the left-to-right anchor there.
    let layout = if ui.available_width().is_finite() { column(ui.ctx()) } else { Layout::top_down(Align::Min) };
    ui.scope_builder(UiBuilder::new().layout(layout), add_contents)
}

/// `ui.vertical` that keeps the reading direction for the rows inside it.
pub fn vertical<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    scope(ui, add_contents)
}

/// Makes egui's own chrome (scroll bars, collapsing arrows, window buttons) follow the language.
pub fn sync_style(ctx: &Context) {
    let want = on(ctx);
    if ctx.global_style().right_to_left != want {
        ctx.all_styles_mut(|style| style.right_to_left = want);
    }
}

/// Runs `add_contents` left to right, for a scroll area of unbounded width that a right-to-left
/// layout could not anchor to.
pub fn ltr<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.scope_builder(UiBuilder::new().layout(Layout::top_down(Align::Min)), add_contents)
}
