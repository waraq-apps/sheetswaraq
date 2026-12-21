//! Original border diagrams, painted with the same strokes as worksheet cells.

use egui::{Align2, Color32, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use sheetswaraq_engine::model::{BorderStyle, Borders, Theme};

use crate::grid::paint_border;
use crate::theme::{self, Tokens};

/// One row of the Borders menu: its drawing at the reading-start edge, then the translated label.
/// `label` stays the accessibility name.
pub(crate) fn menu_row(ui: &mut Ui, label: &str, paint: impl FnOnce(&Painter, Rect)) -> Response {
    let response = ui.add(egui::Button::new("").frame(false).min_size(vec2(254.0, 26.0)));
    // The name a screen reader says is the one on screen, in the interface's language.
    let text = crate::i18n::current(ui.ctx()).tr(label).to_owned();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &text));
    let t = Tokens::get(ui.ctx());
    if response.hovered() {
        ui.painter().rect_filled(response.rect, 4.0, t.hover);
    }
    let rtl = crate::rtl::on(ui.ctx());
    let y = response.rect.center().y;
    let (icon_x, text_x, align) = if rtl {
        (response.rect.right() - 16.0, response.rect.right() - 36.0, Align2::RIGHT_CENTER)
    } else {
        (response.rect.left() + 16.0, response.rect.left() + 36.0, Align2::LEFT_CENTER)
    };
    paint(ui.painter(), Rect::from_center_size(pos2(icon_x, y), vec2(16.0, 16.0)));
    ui.painter().text(pos2(text_x, y), align, text, theme::ui_font(12.5), t.text);
    response
}

/// Excel's drawing of a border preset: the chosen edges solid, the rest of a two-by-two grid dotted.
pub(crate) fn preset_icon(p: &Painter, rect: Rect, preset: &str, color: Color32, faint: Color32) {
    let edges = [
        [rect.left_top(), rect.right_top()],
        [rect.left_bottom(), rect.right_bottom()],
        [rect.left_top(), rect.left_bottom()],
        [rect.right_top(), rect.right_bottom()],
        [rect.left_center(), rect.right_center()],
        [rect.center_top(), rect.center_bottom()],
    ];
    use BorderStyle::{Double, None, Thick, Thin};
    let styles = match preset {
        "bottom" => [None, Thin, None, None, None, None],
        "top" => [Thin, None, None, None, None, None],
        "left" => [None, None, Thin, None, None, None],
        "right" => [None, None, None, Thin, None, None],
        "all" => [Thin; 6],
        "outside" => [Thin, Thin, Thin, Thin, None, None],
        "thickOutside" => [Thick, Thick, Thick, Thick, None, None],
        "doubleBottom" => [None, Double, None, None, None, None],
        "thickBottom" => [None, Thick, None, None, None, None],
        "topBottom" => [Thin, Thin, None, None, None, None],
        "topThickBottom" => [Thin, Thick, None, None, None, None],
        "topDoubleBottom" => [Thin, Double, None, None, None, None],
        "inside" => [None, None, None, None, Thin, Thin],
        _ => [None; 6],
    };
    // Dotted edges first, so a solid one is never broken by them.
    for (points, style) in edges.into_iter().zip(styles) {
        if style == None {
            p.extend(egui::Shape::dotted_line(&points, faint, 3.0, 0.6));
        }
    }
    for (points, style) in edges.into_iter().zip(styles) {
        if style != None {
            paint_border(p, points, style, color);
        }
    }
}

/// Preview only reads the dialog draft. A white worksheet surface keeps automatic
/// and explicit border colors faithful in both light and dark application themes.
pub(crate) fn sample(ui: &mut Ui, borders: &Borders, theme: &Theme) {
    ui.add_space(8.0);
    ui.label(crate::i18n::current(ui.ctx()).tr("Preview"));
    let (area, response) = ui.allocate_exact_size(vec2(248.0, 104.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, "Border preview"));
    let t = Tokens::get(ui.ctx());
    ui.painter().rect_filled(area, 4.0, t.grid_bg);
    ui.painter().rect_stroke(area, 4.0, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let rect = area.shrink2(vec2(30.0, 20.0));
    let edges = [
        (borders.top, [rect.left_top(), rect.right_top()]),
        (borders.bottom, [rect.left_bottom(), rect.right_bottom()]),
        (borders.left, [rect.left_top(), rect.left_bottom()]),
        (borders.right, [rect.right_top(), rect.right_bottom()]),
        (borders.diag_down, [rect.left_top(), rect.right_bottom()]),
        (borders.diag_up, [rect.left_bottom(), rect.right_top()]),
    ];
    for (line, points) in edges.iter().take(4) {
        if line.is_none() {
            ui.painter().extend(egui::Shape::dotted_line(points, Color32::from_gray(190), 4.0, 0.5));
        }
    }
    for (line, points) in edges {
        if !line.is_none() {
            let color = line.color.resolve(theme).map(theme::color32).unwrap_or(Color32::BLACK);
            paint_border(ui.painter(), points, line.style, color);
        }
    }
}
